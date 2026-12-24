//! An open microphone: a reader thread takes every packet from the device,
//! feeds level reports into the [`LevelMeter`] and hands answers to waiting
//! queries and acknowledgements. Only one packet is in flight at a time: a
//! query waits for its answer and, on a microphone that acknowledges commands
//! (PD100X), a command waits for that before anything else is sent, as MAONO
//! Link does (#25: the PD100X dropped off USB when commands and queries
//! crossed). For a model that does not send its level on its own (PD300X), a
//! second thread asks for it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::changes::{self, Change, Step};
use crate::level::{Level, LevelMeter};
use crate::model::{Dynamics, EqBand, FilterType, Lighting, LiveState, MicModel, RgbColor, Tone, EQ_BANDS};
use crate::protocol::{self, reg};
use crate::registers::{self, LevelReport, Setting};
use crate::transport::Transport;
use crate::{Error, Result};

const QUERY_TIMEOUT: Duration = Duration::from_millis(1000);
const POLL: Duration = Duration::from_millis(100);
/// How often the level is asked for where it is not sent (10 Hz, as tried on the PD300X in #28).
const LEVEL_POLL: Duration = Duration::from_millis(100);
/// How long a command waits for its acknowledgement; the PD100X sends it after about 20 ms (#25).
const ACK_TIMEOUT: Duration = Duration::from_millis(200);
/// How long a level query of the poller waits for its answer.
const LEVEL_TIMEOUT: Duration = Duration::from_millis(150);

#[derive(Default)]
struct Answers {
    values: HashMap<u16, u16>,
    /// Acknowledgements received so far.
    acks: u64,
    /// Polled level answers received so far.
    levels: u64,
}

struct Shared {
    transport: Box<dyn Transport>,
    answers: Mutex<Answers>,
    answered: Condvar,
    meter: Mutex<LevelMeter>,
    level: LevelReport,
    alive: AtomicBool,
    stop: AtomicBool,
    /// Held while a packet is in flight, so commands, queries and level polls never cross; it also
    /// keeps the packets of one change together (the monitor needs two writes).
    io: Mutex<()>,
    /// The device acknowledged a command at least once, so later commands wait for theirs.
    seen_ack: AtomicBool,
}

pub struct Device {
    shared: Arc<Shared>,
    model: MicModel,
    threads: Vec<JoinHandle<()>>,
}

impl Device {
    /// A PD200X behind `transport`.
    pub fn new(transport: Box<dyn Transport>) -> Device {
        Device::with_model(transport, MicModel::Pd200x)
    }

    pub fn with_model(transport: Box<dyn Transport>, model: MicModel) -> Device {
        let shared = Arc::new(Shared {
            transport,
            answers: Mutex::new(Answers::default()),
            answered: Condvar::new(),
            meter: Mutex::new(LevelMeter::default()),
            level: registers::level_report(model),
            alive: AtomicBool::new(true),
            stop: AtomicBool::new(false),
            io: Mutex::new(()),
            seen_ack: AtomicBool::new(model == MicModel::Pd100x),
        });
        let mut threads = Vec::new();
        let reader = shared.clone();
        threads.extend(thread::Builder::new().name("pd200x-reader".into()).spawn(move || read_loop(&reader)).ok());
        if let LevelReport::Polled { register } = shared.level {
            let poller = shared.clone();
            threads.extend(
                thread::Builder::new().name("pd200x-level".into()).spawn(move || poll_level(&poller, register)).ok(),
            );
        }
        Device { shared, model, threads }
    }

    /// Opens the microphone on this system.
    pub fn open_system() -> Result<Device> {
        let (hidraw, model) = crate::transport::Hidraw::open_system()?;
        Ok(Device::with_model(Box::new(hidraw), model))
    }

    pub fn model(&self) -> MicModel {
        self.model
    }

    /// `false` once the device was unplugged; the handle is useless then.
    pub fn is_alive(&self) -> bool {
        self.shared.alive.load(Ordering::SeqCst)
    }

    fn ensure_alive(&self) -> Result<()> {
        if self.is_alive() {
            Ok(())
        } else {
            Err(Error::Disconnected)
        }
    }

    pub fn query(&self, register: u16) -> Result<u16> {
        self.ensure_alive()?;
        let _io = self.shared.io.lock().unwrap();
        let mut answers = self.shared.answers.lock().unwrap();
        answers.values.remove(&register);
        self.shared.transport.send(&protocol::query(register)).map_err(|_| Error::Disconnected)?;
        let deadline = Instant::now() + QUERY_TIMEOUT;
        loop {
            if let Some(v) = answers.values.remove(&register) {
                return Ok(v);
            }
            let now = Instant::now();
            if now >= deadline {
                return Err(Error::Timeout(register));
            }
            self.ensure_alive()?;
            answers = self.shared.answered.wait_timeout(answers, (deadline - now).min(POLL)).unwrap().0;
        }
    }

    pub fn apply(&self, change: &Change) -> Result<()> {
        changes::validate_on(change, self.model)?;
        self.ensure_alive()?;
        let _io = self.shared.io.lock().unwrap();
        for step in changes::steps_on(change, self.model) {
            match step {
                Step::Send(p) => self.send_command(&p)?,
                Step::Pause(d) => thread::sleep(d),
            }
        }
        Ok(())
    }

    /// Sends a command and, where the device acknowledges commands, waits for that (at most
    /// [`ACK_TIMEOUT`]; a missing one is not an error). Call with the io lock held.
    fn send_command(&self, packet: &protocol::Packet) -> Result<()> {
        let before = self.shared.answers.lock().unwrap().acks;
        self.shared.transport.send(packet).map_err(|_| Error::Disconnected)?;
        if self.shared.seen_ack.load(Ordering::SeqCst) {
            wait_for(&self.shared, ACK_TIMEOUT, |a| a.acks > before);
        }
        self.ensure_alive()
    }

    pub fn apply_all(&self, changes: &[Change]) -> Result<()> {
        changes.iter().try_for_each(|c| self.apply(c))
    }

    /// The value of `setting`'s register, `None` where the model's map does not know it.
    fn read(&self, setting: Setting) -> Result<Option<u16>> {
        registers::register(self.model, setting).map(|r| self.query(r)).transpose()
    }

    fn ensure_supported(&self, setting: Setting) -> Result<()> {
        if registers::supports(self.model, setting) {
            Ok(())
        } else {
            Err(Error::Unsupported(format!("{setting:?} on the {}", self.model.name())))
        }
    }

    /// Only the mute, for the tray, which asks every second.
    pub fn read_mute(&self) -> Result<bool> {
        Ok(self.read(Setting::Mute)?.is_some_and(|v| v != 0))
    }

    /// Everything the device can be asked for. What the model's map does not know reads as off / 0;
    /// [`registers::Features`] tells which values are real.
    pub fn read_live(&self) -> Result<LiveState> {
        let nc = self.read(Setting::NoiseCancellation)?;
        let nc_strength = match nc {
            Some(_) => protocol::decode_nc_strength(self.query(reg::NC_STRENGTH)?),
            None => 0,
        };
        Ok(LiveState {
            mute: self.read_mute()?,
            gain: self.read(Setting::Gain)?.unwrap_or(0).min(100) as u8,
            monitor: self.read(Setting::Monitor)? == Some(0),
            headphone: self.read(Setting::Headphone)?.unwrap_or(0).min(100) as u8,
            noise_cancellation: nc.is_some_and(|v| v != 0),
            nc_strength,
        })
    }

    /// EQ, compressor and limiter as the device has them. Which preset they
    /// came from is not stored on the device (`source` stays `None`).
    pub fn read_tone(&self) -> Result<Tone> {
        for s in [Setting::Eq, Setting::Compressor, Setting::Limiter] {
            self.ensure_supported(s)?;
        }
        let eq = (0..EQ_BANDS)
            .map(|i| {
                let base = reg::EQ_BASE + (i as u16) * 5;
                Ok(EqBand {
                    enabled: self.query(base)? != 0,
                    filter: FilterType::from_code(self.query(base + 1)?),
                    frequency: self.query(base + 2)?,
                    gain_db: protocol::decode_db(self.query(base + 3)?),
                    q: f32::from(self.query(base + 4)?) / 100.0,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let dynamics = |enable: u16, threshold: u16| -> Result<Dynamics> {
            Ok(Dynamics {
                enabled: self.query(enable)? != 0,
                threshold_db: protocol::decode_db(self.query(threshold)?),
            })
        };
        Ok(Tone {
            source: None,
            eq,
            compressor: dynamics(reg::COMPRESSOR_ENABLE, reg::COMPRESSOR_THRESHOLD)?,
            limiter: dynamics(reg::LIMITER_ENABLE, reg::LIMITER_THRESHOLD)?,
        })
    }

    /// The ring light as the device has it. The linkage register answers
    /// with values that do not match what was written (16 after writing 0),
    /// so `linkage` is passed in from the settings.
    pub fn read_lighting(&self, linkage: bool) -> Result<Lighting> {
        self.ensure_supported(Setting::Lighting)?;
        Ok(Lighting {
            enabled: self.query(reg::RGB_ENABLE)? != 0,
            brightness: self.query(reg::RGB_BRIGHTNESS)?.min(100) as u8,
            color: RgbColor::from_code_on(self.model, self.query(reg::RGB_COLOR)?),
            linkage,
        })
    }

    pub fn level(&self) -> Level {
        if !self.is_alive() {
            return Level::SILENT;
        }
        self.shared.meter.lock().unwrap().snapshot(Instant::now())
    }

    /// Records the level for `duration` and returns every value (dBFS).
    pub fn capture(&self, duration: Duration) -> Result<Vec<f32>> {
        self.ensure_alive()?;
        let capture = self.shared.meter.lock().unwrap().start_capture();
        thread::sleep(duration);
        let values = self.shared.meter.lock().unwrap().take_capture(capture);
        self.ensure_alive()?;
        Ok(values)
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

fn read_loop(shared: &Shared) {
    while !shared.stop.load(Ordering::SeqCst) {
        match shared.transport.recv(POLL) {
            Ok(Some(raw)) => {
                if protocol::is_ack(&raw) {
                    shared.seen_ack.store(true, Ordering::SeqCst);
                    shared.answers.lock().unwrap().acks += 1;
                    shared.answered.notify_all();
                    continue;
                }
                let Some(report) = protocol::parse(&raw) else { continue };
                let level = match shared.level {
                    LevelReport::Pushed { register } if register == report.register => {
                        Some(protocol::decode_db(report.value))
                    }
                    LevelReport::Polled { register } if register == report.register => {
                        shared.answers.lock().unwrap().levels += 1;
                        shared.answered.notify_all();
                        Some(protocol::decode_amplitude(report.value))
                    }
                    _ => None,
                };
                if let Some(db) = level {
                    shared.meter.lock().unwrap().push(db, Instant::now());
                } else {
                    shared.answers.lock().unwrap().values.insert(report.register, report.value);
                    shared.answered.notify_all();
                }
            }
            Ok(None) => {}
            Err(_) => {
                shared.alive.store(false, Ordering::SeqCst);
                shared.answered.notify_all();
                return;
            }
        }
    }
}

/// Waits until `done` holds for the answers, at most `timeout`; `false` on timeout or unplugging.
fn wait_for(shared: &Shared, timeout: Duration, done: impl Fn(&Answers) -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    let mut answers = shared.answers.lock().unwrap();
    loop {
        if done(&answers) {
            return true;
        }
        let now = Instant::now();
        if now >= deadline || !shared.alive.load(Ordering::SeqCst) {
            return false;
        }
        answers = shared.answered.wait_timeout(answers, deadline - now).unwrap().0;
    }
}

/// Asks for the level until the device is dropped or unplugged; the reader takes the answers.
/// Each query waits for its answer under the io lock, like every other packet.
fn poll_level(shared: &Shared, register: u16) {
    let query = protocol::query(register);
    while !shared.stop.load(Ordering::SeqCst) && shared.alive.load(Ordering::SeqCst) {
        {
            let _io = shared.io.lock().unwrap();
            let before = shared.answers.lock().unwrap().levels;
            if shared.transport.send(&query).is_err() {
                return;
            }
            wait_for(shared, LEVEL_TIMEOUT, |a| a.levels > before);
        }
        thread::sleep(LEVEL_POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RgbColor;
    use crate::sim::Simulator;

    fn open() -> (Device, Simulator) {
        let sim = Simulator::new();
        (Device::new(Box::new(sim.clone())), sim)
    }

    #[test]
    fn reads_the_live_state() {
        let (dev, sim) = open();
        sim.set(reg::GAIN, 100);
        sim.set(reg::MONITOR, 0);
        sim.set(reg::NC_STRENGTH, 1410);
        let s = dev.read_live().unwrap();
        assert_eq!((s.gain, s.monitor, s.nc_strength, s.mute), (100, true, 21, false));
    }

    #[test]
    fn reads_tone_and_lighting_back() {
        let (dev, _sim) = open();
        let natural = crate::Change::EqBand { index: 2, band: crate::presets::NATURAL[2] };
        dev.apply(&natural).unwrap();
        dev.apply(&Change::Compressor(Dynamics { enabled: true, threshold_db: -9.0 })).unwrap();
        dev.apply(&Change::RgbColor(RgbColor::Cyan)).unwrap();
        dev.apply(&Change::RgbBrightness(70)).unwrap();
        let tone = dev.read_tone().unwrap();
        assert_eq!(tone.eq[2], crate::presets::NATURAL[2]);
        assert_eq!(tone.compressor, Dynamics { enabled: true, threshold_db: -9.0 });
        let light = dev.read_lighting(true).unwrap();
        assert_eq!((light.color, light.brightness, light.linkage), (RgbColor::Cyan, 70, true));
    }

    #[test]
    fn applies_changes_to_registers() {
        let (dev, sim) = open();
        dev.apply(&Change::Gain(42)).unwrap();
        dev.apply(&Change::RgbColor(RgbColor::Cyan)).unwrap();
        assert_eq!(sim.get(reg::GAIN), 42);
        assert_eq!(sim.get(reg::RGB_COLOR), 5);
        assert!(dev.apply(&Change::Gain(150)).is_err());
    }

    #[test]
    fn a_pd100x_gets_its_colour_numbers_and_gain() {
        let sim = Simulator::new();
        let dev = Device::with_model(Box::new(sim.clone()), MicModel::Pd100x);
        dev.apply(&Change::RgbColor(RgbColor::White)).unwrap();
        assert_eq!(sim.get(reg::RGB_COLOR), 8);
        assert_eq!(dev.read_lighting(false).unwrap().color, RgbColor::White);
        dev.apply(&Change::Gain(20)).unwrap();
        dev.apply(&Change::Mute(true)).unwrap();
        assert_eq!((sim.get(reg::GAIN), sim.get(reg::MUTE)), (20, 1));
        assert_eq!(dev.read_live().unwrap().gain, 20);
    }

    #[test]
    fn reads_a_microphone_without_report_id() {
        let sim = Simulator::new();
        sim.without_report_id();
        let dev = Device::new(Box::new(sim.clone()));
        sim.set(reg::GAIN, 64);
        sim.set(reg::HEADPHONE_VOLUME, 30);
        let s = dev.read_live().unwrap();
        assert_eq!((s.gain, s.headphone), (64, 30));
        sim.set(reg::GAIN, 65);
        assert_eq!(dev.query(reg::GAIN).unwrap(), 65);
    }

    fn pd300x() -> (Device, Simulator) {
        let sim = Simulator::pd300x();
        (Device::with_model(Box::new(sim.clone()), MicModel::Pd300x), sim)
    }

    /// Values from the register sweeps in #28: mute and gain at 0x2025/0x2026, the headphone volume
    /// at 0x202C, while 0x2022 (2) and 0x2023 (0) mean something else there.
    #[test]
    fn the_pd300x_is_read_and_written_at_its_registers() {
        let (dev, sim) = pd300x();
        for (r, v) in [(0x2022, 2), (0x2023, 0), (0x2025, 0), (0x2026, 45), (0x202C, 66)] {
            sim.set(r, v);
        }
        let s = dev.read_live().unwrap();
        assert_eq!((s.mute, s.gain, s.headphone, s.monitor, s.noise_cancellation), (false, 45, 66, false, false));
        dev.apply(&Change::Gain(60)).unwrap();
        dev.apply(&Change::Mute(true)).unwrap();
        dev.apply(&Change::Headphone(20)).unwrap();
        assert_eq!((sim.get(0x2026), sim.get(0x2025), sim.get(0x202C)), (60, 1, 20));
        assert_eq!((sim.get(0x2022), sim.get(0x2023)), (2, 0));
        assert!(matches!(dev.apply(&Change::Monitor(true)), Err(Error::Unsupported(_))));
        assert!(matches!(dev.read_tone(), Err(Error::Unsupported(_))));
        assert!(matches!(dev.read_lighting(false), Err(Error::Unsupported(_))));
    }

    #[test]
    fn the_pd300x_level_is_polled() {
        let (dev, sim) = pd300x();
        sim.speak(-12.0);
        thread::sleep(Duration::from_millis(400));
        let l = dev.level();
        assert!((l.peak_db - -12.0).abs() < 0.1, "{l:?}");
        assert!(sim.sent().iter().filter(|p| p[5] == 0x04 && u16::from_le_bytes([p[6], p[7]]) == 0x2029).count() >= 2);
    }

    /// The video in #25: dragging the gain slider while the app polls the state made the PD100X drop
    /// off USB. Commands and queries from two threads must still go out one at a time, each after
    /// the answer or acknowledgement of the one before, as MAONO Link sends them.
    #[test]
    fn a_pd100x_never_gets_a_packet_while_one_is_unanswered() {
        let sim = Simulator::pd100x();
        let dev = Arc::new(Device::with_model(Box::new(sim.clone()), MicModel::Pd100x));
        let poller = {
            let dev = dev.clone();
            thread::spawn(move || {
                for _ in 0..8 {
                    dev.read_live().unwrap();
                }
            })
        };
        for gain in 0..15 {
            dev.apply(&Change::Gain(gain * 5)).unwrap();
        }
        poller.join().unwrap();
        assert_eq!(sim.overlaps(), 0);
        assert_eq!(sim.get(reg::GAIN), 70);
    }

    #[test]
    fn a_missing_acknowledgement_is_no_error() {
        let sim = Simulator::new();
        let dev = Device::with_model(Box::new(sim.clone()), MicModel::Pd100x);
        let start = Instant::now();
        dev.apply(&Change::Gain(30)).unwrap();
        assert_eq!(sim.get(reg::GAIN), 30);
        assert!(start.elapsed() >= ACK_TIMEOUT);
    }

    #[test]
    fn a_pd200x_without_acknowledgements_is_not_slowed_down() {
        let (dev, sim) = open();
        let start = Instant::now();
        for gain in 0..10 {
            dev.apply(&Change::Gain(gain)).unwrap();
        }
        assert!(start.elapsed() < ACK_TIMEOUT, "{:?}", start.elapsed());
        assert_eq!(sim.get(reg::GAIN), 9);
    }

    #[test]
    fn the_pd300x_level_poll_does_not_cross_other_packets() {
        let (dev, sim) = pd300x();
        sim.set_delay(Duration::from_millis(15));
        for _ in 0..5 {
            dev.read_live().unwrap();
            dev.apply(&Change::Gain(50)).unwrap();
        }
        assert_eq!(sim.overlaps(), 0);
    }

    #[test]
    fn level_reports_reach_the_meter() {
        let (dev, sim) = open();
        sim.speak(-12.0);
        thread::sleep(Duration::from_millis(300));
        let l = dev.level();
        assert!((l.peak_db - -12.0).abs() < 0.11, "{l:?}");
    }

    #[test]
    fn capture_collects_values() {
        let (dev, sim) = open();
        sim.speak(-20.0);
        let values = dev.capture(Duration::from_millis(250)).unwrap();
        assert!(!values.is_empty());
        assert!(values.iter().all(|v| (*v - -20.0).abs() < 0.11));
    }

    /// The level finder was cancelled and started again: the first one still listens.
    #[test]
    fn overlapping_captures_each_get_their_values() {
        let (dev, sim) = open();
        sim.speak(-20.0);
        let (first, second) = thread::scope(|s| {
            let first = s.spawn(|| dev.capture(Duration::from_millis(400)).unwrap());
            thread::sleep(Duration::from_millis(200));
            let second = s.spawn(|| dev.capture(Duration::from_millis(600)).unwrap());
            (first.join().unwrap().len(), second.join().unwrap().len())
        });
        assert!(first >= 3 && second > first, "{first} and {second} values");
    }

    #[test]
    fn unplugging_ends_the_handle() {
        let (dev, sim) = open();
        sim.unplug();
        thread::sleep(Duration::from_millis(250));
        assert!(!dev.is_alive());
        assert!(matches!(dev.query(reg::GAIN), Err(Error::Disconnected)));
        assert!(matches!(dev.apply(&Change::Mute(true)), Err(Error::Disconnected)));
        assert_eq!(dev.level(), Level::SILENT);
    }

    #[test]
    fn a_silent_device_times_out() {
        let (dev, sim) = open();
        sim.set_answering(false);
        assert!(matches!(dev.query(reg::GAIN), Err(Error::Timeout(r)) if r == reg::GAIN));
    }
}
