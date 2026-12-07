//! A simulated microphone behind the [`Transport`] trait: it keeps registers,
//! answers queries and sends level reports like the real device. Used by the
//! tests and by `PD200X_SIMULATOR=1` (CLI and app without hardware; `=pd300x` simulates a PD300X).

use std::collections::{HashMap, VecDeque};
use std::io;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::model::MicModel;
use crate::protocol::{self, reg, Packet};
use crate::registers::pd300x;
use crate::transport::Transport;

/// The device reports its level about every 55 ms.
const LEVEL_EVERY: Duration = Duration::from_millis(55);

struct State {
    registers: HashMap<u16, u16>,
    /// Packets for the host, each with the moment it is due.
    outbox: VecDeque<(Instant, Vec<u8>)>,
    level_db: f32,
    next_level: Instant,
    plugged: bool,
    answering: bool,
    /// `false`: packets without the leading report id, each answer twice, like the PD300X.
    report_id: bool,
    /// `true`: the level is never sent, only answered at [`pd300x::LEVEL`] as an amplitude (PD300X).
    polled_level: bool,
    /// `true`: every command is acknowledged, like the PD100X (#25).
    acks: bool,
    /// How long answers and acknowledgements take.
    delay: Duration,
    /// Until the answer or acknowledgement of the last packet is out.
    busy_until: Instant,
    /// Packets that arrived while an answer or acknowledgement was still due.
    overlaps: usize,
    sent: Vec<Packet>,
}

#[derive(Clone)]
pub struct Simulator {
    state: Arc<Mutex<State>>,
}

impl Default for Simulator {
    fn default() -> Self {
        Simulator::new()
    }
}

impl Simulator {
    /// All registers zero, silence.
    pub fn new() -> Simulator {
        Simulator {
            state: Arc::new(Mutex::new(State {
                registers: HashMap::new(),
                outbox: VecDeque::new(),
                level_db: -60.0,
                next_level: Instant::now(),
                plugged: true,
                answering: true,
                report_id: true,
                polled_level: false,
                acks: false,
                delay: Duration::ZERO,
                busy_until: Instant::now(),
                overlaps: 0,
                sent: Vec::new(),
            })),
        }
    }

    /// Registers as a microphone fresh out of the box, someone speaking softly.
    pub fn with_defaults() -> Simulator {
        let sim = Simulator::new();
        for (r, v) in [
            (reg::GAIN, 70),
            (reg::MONITOR, 1),
            (reg::HEADPHONE_VOLUME, 50),
            (reg::NC_STRENGTH, protocol::encode_nc_strength(20)),
            (reg::NOISE_GATE, 3000),
        ] {
            sim.set(r, v);
        }
        sim.speak(-24.0);
        sim
    }

    /// A PD300X (#28): answers without the report id, each twice, and its level only when asked.
    pub fn pd300x() -> Simulator {
        let sim = Simulator::new();
        {
            let mut s = sim.state.lock().unwrap();
            s.report_id = false;
            s.polled_level = true;
        }
        sim
    }

    /// A PD100X (#25): acknowledges every command about 20 ms later, as in the capture of MAONO Link.
    pub fn pd100x() -> Simulator {
        let sim = Simulator::new();
        {
            let mut s = sim.state.lock().unwrap();
            s.acks = true;
            s.delay = Duration::from_millis(20);
        }
        sim
    }

    /// How long answers and acknowledgements take from now on.
    pub fn set_delay(&self, delay: Duration) {
        self.state.lock().unwrap().delay = delay;
    }

    /// How many packets the host sent while the answer or acknowledgement of the one before was
    /// still due. MAONO Link never does that.
    pub fn overlaps(&self) -> usize {
        self.state.lock().unwrap().overlaps
    }

    /// A PD300X with the values its read-only sweep in #28 showed.
    pub fn pd300x_with_defaults() -> Simulator {
        let sim = Simulator::pd300x();
        for (r, v) in [(0x2022, 2), (pd300x::GAIN, 45), (pd300x::HEADPHONE_VOLUME, 66), (0x202F, 48_000)] {
            sim.set(r, v);
        }
        sim.speak(-24.0);
        sim
    }

    /// `PD200X_SIMULATOR`: `1` for a PD200X, `pd300x` for a PD300X; `None` for the real microphone.
    pub fn from_env() -> Option<(Simulator, MicModel)> {
        match std::env::var("PD200X_SIMULATOR").ok()?.as_str() {
            "1" => Some((Simulator::with_defaults(), MicModel::Pd200x)),
            "pd300x" => Some((Simulator::pd300x_with_defaults(), MicModel::Pd300x)),
            _ => None,
        }
    }

    pub fn set(&self, register: u16, value: u16) {
        self.state.lock().unwrap().registers.insert(register, value);
    }

    pub fn get(&self, register: u16) -> u16 {
        self.state.lock().unwrap().registers.get(&register).copied().unwrap_or(0)
    }

    /// The level the device reports from now on.
    pub fn speak(&self, db: f32) {
        self.state.lock().unwrap().level_db = db;
    }

    pub fn unplug(&self) {
        self.state.lock().unwrap().plugged = false;
    }

    /// `false`: queries stay unanswered (a hung device).
    pub fn set_answering(&self, on: bool) {
        self.state.lock().unwrap().answering = on;
    }

    /// Answers like the PD300X (#28): without the report id `0x4B` in front, and every answer twice.
    pub fn without_report_id(&self) {
        self.state.lock().unwrap().report_id = false;
    }

    /// Every packet the host sent, oldest first.
    pub fn sent(&self) -> Vec<Packet> {
        self.state.lock().unwrap().sent.clone()
    }
}

fn report(register: u16, value: u16, report_id: bool) -> Vec<u8> {
    let p = protocol::command(register, value);
    if report_id { &p[..64] } else { &p[1..] }.to_vec()
}

/// `C4 09 00 00 02 00 00 31 FF`, the PD100X's answer to a command (#25).
fn acknowledge(s: &mut State, due: Instant) {
    if !s.acks {
        return;
    }
    let mut ack = vec![0x4B, 0xC4, 0x09, 0x00, 0x00, 0x02, 0x00, 0x00, 0x31, 0xFF];
    ack.resize(64, 0);
    if !s.report_id {
        ack.remove(0);
    }
    s.outbox.push_back((due, ack));
    s.busy_until = due;
}

fn amplitude(db: f32) -> u16 {
    (32768.0 * 10f32.powf(db / 20.0)).round().min(32767.0) as u16
}

fn u16_at(p: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([p[at], p[at + 1]])
}

impl Transport for Simulator {
    fn send(&self, packet: &Packet) -> io::Result<()> {
        let mut s = self.state.lock().unwrap();
        if !s.plugged {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "unplugged"));
        }
        s.sent.push(*packet);
        let now = Instant::now();
        if now < s.busy_until {
            s.overlaps += 1;
        }
        let due = now + s.delay;
        match (packet[2], packet[5]) {
            (0x09, 0x04) => {
                let register = u16_at(packet, 6);
                if s.answering {
                    let value = if s.polled_level && register == pd300x::LEVEL {
                        amplitude(s.level_db)
                    } else {
                        s.registers.get(&register).copied().unwrap_or(0)
                    };
                    let answer = report(register, value, s.report_id);
                    if !s.report_id {
                        s.outbox.push_back((due, answer.clone()));
                    }
                    s.outbox.push_back((due, answer));
                    s.busy_until = due;
                }
            }
            (0x0B, 0x03) => {
                let (register, value) = (u16_at(packet, 6), u16_at(packet, 8));
                s.registers.insert(register, value);
                acknowledge(&mut s, due);
            }
            (0x1B, 0x03) => {
                for i in 0..5 {
                    let at = 6 + i * 4;
                    let (register, value) = (u16_at(packet, at), u16_at(packet, at + 2));
                    s.registers.insert(register, value);
                }
                acknowledge(&mut s, due);
            }
            _ => {}
        }
        Ok(())
    }

    fn recv(&self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        let deadline = Instant::now() + timeout;
        loop {
            {
                let mut s = self.state.lock().unwrap();
                if !s.plugged {
                    return Err(io::Error::new(io::ErrorKind::BrokenPipe, "unplugged"));
                }
                let now = Instant::now();
                if s.outbox.front().is_some_and(|(due, _)| *due <= now) {
                    return Ok(s.outbox.pop_front().map(|(_, p)| p));
                }
                if !s.polled_level && now >= s.next_level {
                    s.next_level = now + LEVEL_EVERY;
                    return Ok(Some(report(reg::LEVEL, protocol::encode_db(s.level_db), s.report_id)));
                }
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}
