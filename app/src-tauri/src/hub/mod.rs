//! Everything the app does, over a [`Hub`]: the open microphone, the
//! settings and PipeWire. The Tauri commands and the tray are thin wrappers,
//! so this is testable with the simulator and a fake PipeWire.

mod onboard;
mod profiles;
mod recording;
mod scenes;
mod startup;
#[cfg(test)]
mod tests;
mod types;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pd200x_core::calibrate::{self, Proposal};
use pd200x_core::changes::supported_on;
use pd200x_core::level::Level;
use pd200x_core::model::{Lighting, Settings, Tone};
use pd200x_core::pipewire::{self, Runner, Source};
use pd200x_core::recording::Spawner;
use pd200x_core::registers::Features;
use pd200x_core::{flatpak, store, Change, Device};

use onboard::{read_onboard, saved_changes};
use recording::Rec;
pub use recording::{RecordingState, RecordingStatus, Slot};
pub use types::{presets_info, CmdError, CmdResult, DeviceInfo, PresetInfo, Snapshot};

pub type Opener = Box<dyn Fn() -> pd200x_core::Result<Device> + Send + Sync>;

/// The system around the app: where PipeWire reads its drop-ins and whether
/// the app runs in the Flatpak sandbox.
#[derive(Debug, Clone)]
pub struct Host {
    /// The host's `~/.config`.
    pub config_home: Option<PathBuf>,
    pub sandboxed: bool,
    /// The command that starts the app.
    pub command: Option<String>,
}

impl Host {
    pub fn system() -> Host {
        let id = flatpak::id();
        let command = startup::command_from(|k| std::env::var(k).ok(), id.as_deref(), std::env::current_exe().ok());
        Host { config_home: pipewire::system_config_home(), sandboxed: id.is_some(), command }
    }
}

/// The window asks for a snapshot every second while it is on screen.
const WATCHED: Duration = Duration::from_secs(3);

pub struct Hub {
    device: Mutex<Option<Arc<Device>>>,
    problem: Mutex<Option<String>>,
    settings: Mutex<Settings>,
    /// Which `settings.json` `settings` came from.
    stamp: Mutex<store::Stamp>,
    /// Someone else saved the settings, so `onboard` may not be what the microphone has.
    outdated: AtomicBool,
    /// The microphone in PipeWire; `None` when there is none.
    source: Mutex<Option<Source>>,
    /// When the window last asked for a snapshot: PipeWire is only read while someone looks.
    looked: Mutex<Option<Instant>>,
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
    /// Held while a microphone is opened and read, so only one is.
    connecting: Mutex<()>,
}

impl Hub {
    pub fn new(
        config_dir: PathBuf,
        host: Host,
        runner: Box<dyn Runner>,
        spawner: Box<dyn Spawner>,
        open: Opener,
    ) -> Hub {
        let stamp = store::stamp(&config_dir);
        let settings = store::load(&config_dir).unwrap_or_default();
        Hub {
            device: Mutex::new(None),
            problem: Mutex::new(None),
            settings: Mutex::new(settings),
            stamp: Mutex::new(stamp),
            outdated: AtomicBool::new(false),
            source: Mutex::new(None),
            looked: Mutex::new(None),
            onboard: Mutex::new(None),
            config_dir,
            host,
            runner,
            spawner,
            rec: Mutex::new(Rec::default()),
            temp_dir: std::env::temp_dir(),
            rec_dir: Mutex::new(None),
            open,
            connecting: Mutex::new(()),
        }
    }

    /// Opens the microphone if it is not open (or was unplugged); after
    /// connecting, sends the saved tone and lighting when enabled. Called by
    /// the watcher thread every second. The device lock is only held to look and
    /// to store, not while the microphone is read: the level command waits for it.
    pub fn connect(&self) {
        let _connecting = self.connecting.lock().unwrap();
        if self.device.lock().unwrap().as_ref().is_some_and(|d| d.is_alive()) {
            self.follow_settings();
            return;
        }
        *self.device.lock().unwrap() = None;
        match (self.open)() {
            Ok(d) => {
                self.reload_settings();
                self.outdated.store(false, Ordering::SeqCst);
                let settings = self.settings();
                if settings.restore_on_connect {
                    let changes: Vec<Change> =
                        saved_changes(&settings).into_iter().filter(|c| supported_on(c, d.model())).collect();
                    // A failed restore is not worth losing the connection over.
                    let _ = d.apply_all(&changes);
                }
                *self.onboard.lock().unwrap() = read_onboard(&d, &settings);
                *self.device.lock().unwrap() = Some(Arc::new(d));
                *self.problem.lock().unwrap() = None;
            }
            Err(e) => *self.problem.lock().unwrap() = Some(e.kind().to_string()),
        }
    }

    /// Reads the system volume from PipeWire again (the desktop and apps change it too), and
    /// whether the capture node failed.
    pub fn refresh_source(&self) {
        let source = pipewire::source(self.runner.as_ref()).ok();
        *self.source.lock().unwrap() = source;
    }

    /// Whether the window asked for a snapshot in the last seconds. Hidden in the tray it does not.
    pub fn is_watched(&self) -> bool {
        self.looked.lock().unwrap().is_some_and(|t| t.elapsed() < WATCHED)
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

    /// Changes the settings as they are in the file: the CLI writes it too.
    fn change_settings<T>(&self, f: impl FnOnce(&mut Settings) -> CmdResult<T>) -> CmdResult<T> {
        let mut settings = self.settings.lock().unwrap();
        if store::stamp(&self.config_dir) != *self.stamp.lock().unwrap() {
            self.outdated.store(true, Ordering::SeqCst);
        }
        let (next, out) = store::update(&self.config_dir, f)?;
        *settings = next;
        *self.stamp.lock().unwrap() = store::stamp(&self.config_dir);
        Ok(out)
    }

    /// Takes over what someone else (the CLI) saved.
    fn reload_settings(&self) {
        let mut settings = self.settings.lock().unwrap();
        let now = store::stamp(&self.config_dir);
        if now == *self.stamp.lock().unwrap() {
            return;
        }
        let Ok(loaded) = store::load(&self.config_dir) else { return };
        *settings = loaded;
        *self.stamp.lock().unwrap() = now;
        self.outdated.store(true, Ordering::SeqCst);
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn snapshot(&self) -> Snapshot {
        *self.looked.lock().unwrap() = Some(Instant::now());
        let source = *self.source.lock().unwrap();
        let live = self.with_device(Device::read_live).ok();
        let device = self
            .current()
            .ok()
            .filter(|_| live.is_some())
            .map(|d| DeviceInfo { model: d.model().name().to_string(), features: Features::of(d.model()) });
        let onboard = self.onboard.lock().unwrap().clone();
        Snapshot {
            scene: live.as_ref().and_then(|l| self.active_scene(l)),
            live,
            device,
            source_failed: source.is_some_and(|s| s.failed),
            source_muted: source.is_some_and(|s| s.muted),
            problem: self.problem.lock().unwrap().clone(),
            boost_db: source.map(|s| s.volume_db),
            protected: self.host.config_home.as_deref().is_some_and(pipewire::is_protected),
            sandboxed: self.host.sandboxed,
            autostart: self.autostart(),
            mute_command: self.mute_command(),
            tone: onboard.as_ref().map(|(t, _)| t.clone()),
            lighting: onboard.map(|(_, l)| l),
            settings: self.settings(),
        }
    }

    /// The level as apps get it: after the system volume. The microphone itself reports it before.
    pub fn level(&self) -> Level {
        let level = self.current().map_or(Level::SILENT, |d| d.level());
        match *self.source.lock().unwrap() {
            Some(source) if source.muted => Level::SILENT,
            Some(source) => level.with_volume(source.volume_db),
            None => level,
        }
    }

    /// The mute of the microphone, which its button changes too; `None` without one.
    pub fn is_muted(&self) -> Option<bool> {
        self.with_device(Device::read_mute).ok()
    }

    /// Mute on or off, whatever it is now (tray menu).
    pub fn toggle_mute(&self) -> CmdResult<bool> {
        let mute = !self.with_device(Device::read_mute)?;
        self.apply(Change::Mute(mute))?;
        Ok(mute)
    }

    /// Sets the system volume (0 dB = 100 %); a boost is remembered for switching it on again.
    pub fn set_boost(&self, db: f32) -> CmdResult<()> {
        pipewire::set_volume(self.runner.as_ref(), db)?;
        if let Some(source) = self.source.lock().unwrap().as_mut() {
            source.volume_db = db;
        }
        if db > 0.0 {
            self.change_settings(|s| {
                s.boost_db = db;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Mutes the microphone in the system or lifts that; its own mute button is another switch.
    pub fn set_source_muted(&self, muted: bool) -> CmdResult<()> {
        pipewire::set_muted(self.runner.as_ref(), muted)?;
        if let Some(source) = self.source.lock().unwrap().as_mut() {
            source.muted = muted;
        }
        Ok(())
    }

    /// Records `seconds` of speech and proposes gain and boost; changes nothing.
    pub fn calibrate(&self, seconds: u64) -> CmdResult<Proposal> {
        let device = self.current()?;
        let gain = device.read_live()?.gain;
        let boost = self.source.lock().unwrap().map_or(0.0, |s| s.volume_db);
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
