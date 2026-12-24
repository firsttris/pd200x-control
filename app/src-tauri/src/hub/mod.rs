//! Everything the app does, over a [`Hub`]: the open microphone, the
//! settings and PipeWire. The Tauri commands and the tray are thin wrappers,
//! so this is testable with the simulator and a fake PipeWire.

mod profiles;
mod recording;
#[cfg(test)]
mod tests;
mod types;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pd200x_core::calibrate::{self, Proposal};
use pd200x_core::changes::{lighting_changes, supported_on, tone_changes};
use pd200x_core::level::Level;
use pd200x_core::model::{Lighting, Settings, Tone, EQ_BANDS};
use pd200x_core::pipewire::{self, Runner};
use pd200x_core::recording::Spawner;
use pd200x_core::registers::Features;
use pd200x_core::{flatpak, presets, store, Change, Device};

use recording::Rec;
pub use recording::{RecordingState, RecordingStatus};
pub use types::{presets_info, CmdError, CmdResult, DeviceInfo, PresetInfo, Snapshot};

pub type Opener = Box<dyn Fn() -> pd200x_core::Result<Device> + Send + Sync>;

/// The system around the app: where PipeWire reads its drop-ins and whether
/// the app runs in the Flatpak sandbox.
#[derive(Debug, Clone)]
pub struct Host {
    /// The host's `~/.config`.
    pub config_home: Option<PathBuf>,
    pub sandboxed: bool,
}

impl Host {
    pub fn system() -> Host {
        Host { config_home: pipewire::system_config_home(), sandboxed: flatpak::is_sandboxed() }
    }
}

pub struct Hub {
    device: Mutex<Option<Arc<Device>>>,
    problem: Mutex<Option<String>>,
    settings: Mutex<Settings>,
    boost: Mutex<Option<f32>>,
    source_failed: Mutex<bool>,
    /// Tone and lighting on the device: read on connect, kept up to date by `apply`.
    onboard: Mutex<Option<(Tone, Lighting)>>,
    config_dir: PathBuf,
    host: Host,
    runner: Box<dyn Runner>,
    spawner: Box<dyn Spawner>,
    rec: Mutex<Rec>,
    /// Where the private recording directory goes; the system's temporary folder.
    temp_dir: PathBuf,
    rec_dir: Mutex<Option<tempfile::TempDir>>,
    open: Opener,
}

impl Hub {
    pub fn new(
        config_dir: PathBuf,
        host: Host,
        runner: Box<dyn Runner>,
        spawner: Box<dyn Spawner>,
        open: Opener,
    ) -> Hub {
        let settings = store::load(&config_dir).unwrap_or_default();
        Hub {
            device: Mutex::new(None),
            problem: Mutex::new(None),
            settings: Mutex::new(settings),
            boost: Mutex::new(None),
            source_failed: Mutex::new(false),
            onboard: Mutex::new(None),
            config_dir,
            host,
            runner,
            spawner,
            rec: Mutex::new(Rec::Idle),
            temp_dir: std::env::temp_dir(),
            rec_dir: Mutex::new(None),
            open,
        }
    }

    /// Opens the microphone if it is not open (or was unplugged); after
    /// connecting, sends the saved tone and lighting when enabled. Called by
    /// the watcher thread every second.
    pub fn connect(&self) {
        let mut device = self.device.lock().unwrap();
        if device.as_ref().is_some_and(|d| d.is_alive()) {
            return;
        }
        *device = None;
        match (self.open)() {
            Ok(d) => {
                let settings = self.settings.lock().unwrap().clone();
                if settings.restore_on_connect {
                    let changes: Vec<Change> =
                        saved_changes(&settings).into_iter().filter(|c| supported_on(c, d.model())).collect();
                    // A failed restore is not worth losing the connection over.
                    let _ = d.apply_all(&changes);
                }
                let linkage = settings.lighting.is_some_and(|l| l.linkage);
                let onboard = d.read_tone().and_then(|mut tone| {
                    tone.source = presets::detect(&tone.eq, &settings);
                    Ok((tone, d.read_lighting(linkage)?))
                });
                *self.onboard.lock().unwrap() = onboard.ok();
                *device = Some(Arc::new(d));
                *self.problem.lock().unwrap() = None;
            }
            Err(e) => *self.problem.lock().unwrap() = Some(e.kind().to_string()),
        }
    }

    /// Reads the boost from PipeWire again (it can change in KDE's settings too), and whether the
    /// capture node failed.
    pub fn refresh_boost(&self) {
        let boost = pipewire::get_boost(self.runner.as_ref()).ok();
        *self.boost.lock().unwrap() = boost;
        *self.source_failed.lock().unwrap() = pipewire::is_source_failed(self.runner.as_ref());
    }

    /// The open microphone; the lock is released right away, so a long
    /// capture does not block the level or the snapshot.
    fn current(&self) -> CmdResult<Arc<Device>> {
        self.device.lock().unwrap().clone().ok_or_else(|| {
            let kind = self.problem.lock().unwrap().clone().unwrap_or_else(|| "notFound".into());
            CmdError { kind, message: "no microphone".into() }
        })
    }

    fn with_device<T>(&self, f: impl FnOnce(&Device) -> pd200x_core::Result<T>) -> CmdResult<T> {
        let device = self.current()?;
        f(&device).map_err(CmdError::from)
    }

    fn change_settings<T>(&self, f: impl FnOnce(&mut Settings) -> CmdResult<T>) -> CmdResult<T> {
        let mut settings = self.settings.lock().unwrap();
        let mut next = settings.clone();
        let out = f(&mut next)?;
        store::save(&self.config_dir, &next)?;
        *settings = next;
        Ok(out)
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn snapshot(&self) -> Snapshot {
        let live = self.with_device(Device::read_live).ok();
        let device = self
            .current()
            .ok()
            .filter(|_| live.is_some())
            .map(|d| DeviceInfo { model: d.model().name().to_string(), features: Features::of(d.model()) });
        let onboard = self.onboard.lock().unwrap().clone();
        Snapshot {
            live,
            device,
            source_failed: *self.source_failed.lock().unwrap(),
            problem: self.problem.lock().unwrap().clone(),
            boost_db: *self.boost.lock().unwrap(),
            protected: self.host.config_home.as_deref().is_some_and(pipewire::is_protected),
            sandboxed: self.host.sandboxed,
            tone: onboard.as_ref().map(|(t, _)| t.clone()),
            lighting: onboard.map(|(_, l)| l),
            settings: self.settings(),
        }
    }

    pub fn level(&self) -> Level {
        self.current().map_or(Level::SILENT, |d| d.level())
    }

    /// Applies a change and remembers what the device cannot report.
    pub fn apply(&self, change: Change) -> CmdResult<()> {
        self.with_device(|d| d.apply(&change))?;
        if let Some((tone, lighting)) = self.onboard.lock().unwrap().as_mut() {
            let mut s = Settings { tone: Some(tone.clone()), lighting: Some(*lighting), ..Settings::default() };
            remember(&mut s, &change);
            *tone = s.tone.unwrap_or_default();
            *lighting = s.lighting.unwrap_or_default();
        }
        self.change_settings(|s| {
            remember(s, &change);
            Ok(())
        })
    }

    /// The tone as it is now: on the device, else as saved, else the default.
    fn current_tone(&self) -> Tone {
        let onboard = self.onboard.lock().unwrap().as_ref().map(|(t, _)| t.clone());
        onboard.or_else(|| self.settings().tone).unwrap_or_default()
    }

    /// Mute on or off, whatever it is now (tray menu).
    pub fn toggle_mute(&self) -> CmdResult<bool> {
        let mute = !self.with_device(Device::read_live)?.mute;
        self.apply(Change::Mute(mute))?;
        Ok(mute)
    }

    /// Sets the software boost; values above 0 are remembered for switching it on again.
    pub fn set_boost(&self, db: f32) -> CmdResult<()> {
        pipewire::set_boost(self.runner.as_ref(), db)?;
        *self.boost.lock().unwrap() = Some(db);
        if db > 0.0 {
            self.change_settings(|s| {
                s.boost_db = db;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Records `seconds` of speech and proposes gain and boost; changes nothing.
    pub fn calibrate(&self, seconds: u64) -> CmdResult<Proposal> {
        let device = self.current()?;
        let gain = device.read_live()?.gain;
        let boost = self.boost.lock().unwrap().unwrap_or(0.0);
        let values = device.capture(Duration::from_secs(seconds))?;
        Ok(calibrate::propose(&values, gain, boost)?)
    }

    /// Keeps apps (their automatic gain control) from changing the microphone
    /// volume. The drop-in goes to the host's config folder, also from the
    /// Flatpak, whose own `~/.config` is not the one PipeWire reads.
    pub fn set_protected(&self, on: bool) -> CmdResult<()> {
        let home = self.host.config_home.as_deref().ok_or_else(|| CmdError::other("no config folder"))?;
        pipewire::set_protected(self.runner.as_ref(), home, on, !self.host.sandboxed)?;
        Ok(())
    }

    pub fn apply_calibration(&self, gain: u8, boost_db: f32) -> CmdResult<()> {
        self.apply(Change::Gain(gain))?;
        self.set_boost(boost_db)
    }

    pub fn set_restore_on_connect(&self, on: bool) -> CmdResult<()> {
        self.change_settings(|s| {
            s.restore_on_connect = on;
            Ok(())
        })
    }
}

impl Drop for Hub {
    fn drop(&mut self) {
        self.cleanup();
    }
}
/// Tone and lighting as saved, as device changes.
fn saved_changes(s: &Settings) -> Vec<Change> {
    let mut out = Vec::new();
    if let Some(t) = &s.tone {
        out.extend(tone_changes(t));
    }
    if let Some(l) = &s.lighting {
        out.extend(lighting_changes(l));
    }
    out
}

/// Keeps tone and lighting in the settings.
fn remember(s: &mut Settings, change: &Change) {
    match *change {
        Change::EqBand { index, band } => {
            let tone = s.tone.get_or_insert_with(Tone::default);
            tone.eq.resize(EQ_BANDS, band);
            tone.eq[usize::from(index)] = band.clamped();
            tone.source = None;
        }
        Change::Compressor(d) => s.tone.get_or_insert_with(Tone::default).compressor = d,
        Change::Limiter(d) => s.tone.get_or_insert_with(Tone::default).limiter = d,
        Change::RgbEnabled(on) => s.lighting.get_or_insert_with(Default::default).enabled = on,
        Change::RgbBrightness(v) => s.lighting.get_or_insert_with(Default::default).brightness = v,
        Change::RgbColor(c) => s.lighting.get_or_insert_with(Default::default).color = c,
        Change::Linkage(on) => s.lighting.get_or_insert_with(Default::default).linkage = on,
        _ => {}
    }
}
