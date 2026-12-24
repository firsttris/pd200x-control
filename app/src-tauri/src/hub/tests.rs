//! The hub against the simulator, a fake PipeWire and fake recording programs.

use std::os::unix::fs::PermissionsExt;

use super::profiles::unique_id;
use super::*;
use pd200x_core::changes::tone_changes;
use pd200x_core::model::Profile;
use pd200x_core::model::{Dynamics, MicModel, RgbColor};
use pd200x_core::protocol::reg;
use pd200x_core::recording::{self, Process};
use pd200x_core::sim::Simulator;
use pd200x_core::{presets, Error};

#[test]
fn ids_from_names() {
    let p = |id: &str| Profile { id: id.into(), name: id.into(), eq: vec![] };
    assert_eq!(unique_id("Podcast (eigen)", &[]), "podcast-eigen");
    assert_eq!(unique_id("Podcast", &[p("podcast")]), "podcast-2");
    assert_eq!(unique_id("Natural", &[]), "profile-natural");
    assert_eq!(unique_id("!!!", &[]), "profile-");
}

struct FakeProcess {
    done: bool,
}

impl Process for FakeProcess {
    fn interrupt(&mut self) {
        self.done = true;
    }
    fn finished(&mut self) -> bool {
        self.done
    }
    fn wait(&mut self) {}
}

/// pw-record writes a second of a −6 dB tone to its file; pw-play ends at once.
struct FakeSpawner;

impl Spawner for FakeSpawner {
    fn spawn(&self, program: &str, args: &[String]) -> std::io::Result<Box<dyn Process>> {
        if program == "pw-record" {
            let samples: Vec<i16> = (0..48_000).map(|i| ((i as f32 * 0.05).sin() * 16_384.0) as i16).collect();
            std::fs::write(args.last().unwrap(), recording::wav(48_000, &samples))?;
        }
        Ok(Box::new(FakeProcess { done: program == "pw-play" }))
    }
}

struct FakePipeWire;

impl Runner for FakePipeWire {
    fn run(&self, program: &str, _: &[&str]) -> std::io::Result<pipewire::Output> {
        let stdout = if program == "pw-dump" {
            r#"[{"id": 105, "info": {"props": {"media.class": "Audio/Source", "node.name": "alsa_input.usb-352f_PD200X"}}}]"#
        } else {
            "Volume: 1.0"
        };
        Ok(pipewire::Output { success: true, stdout: stdout.into(), stderr: String::new() })
    }
}

fn native() -> Host {
    Host { config_home: None, sandboxed: false, command: Some("/usr/bin/pd200x-control".into()) }
}

#[test]
fn recording_directories_are_private_and_unique() {
    let config = tempfile::tempdir().unwrap();
    let make = || {
        Hub::new(
            config.path().to_path_buf(),
            native(),
            Box::new(NoPrograms),
            Box::new(FakeSpawner),
            Box::new(|| Err(Error::NotFound)),
        )
    };
    let (first, second) = (make(), make());
    let (first, second) = (first.rec_path().unwrap(), second.rec_path().unwrap());
    assert_ne!(first.parent(), second.parent());
    let mode = std::fs::metadata(first.parent().unwrap()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
}

#[test]
fn an_unwritable_temporary_folder_only_fails_the_recording() {
    let config = tempfile::tempdir().unwrap();
    let mut hub = Hub::new(
        config.path().to_path_buf(),
        native(),
        Box::new(FakePipeWire),
        Box::new(FakeSpawner),
        Box::new(|| Err(Error::NotFound)),
    );
    hub.temp_dir = config.path().join("missing");
    assert_eq!(hub.start_recording().unwrap_err().kind, "io");
    assert_eq!(hub.recording_status().unwrap().state, RecordingState::Idle);
}

#[test]
fn cleanup_removes_the_recording_directory_while_hub_is_shared() {
    let config = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::new(
        config.path().to_path_buf(),
        native(),
        Box::new(FakePipeWire),
        Box::new(FakeSpawner),
        Box::new(|| Err(Error::NotFound)),
    ));
    let watcher = hub.clone();
    hub.start_recording().unwrap();
    let path = hub.rec_path().unwrap();
    let directory = path.parent().unwrap().to_path_buf();
    assert!(path.exists());
    hub.cleanup();
    assert_eq!(watcher.recording_status().unwrap().state, RecordingState::Idle);
    assert!(!path.exists());
    assert!(!directory.exists());
}

/// Every program fails, so a test notices when one is run.
struct NoPrograms;

impl Runner for NoPrograms {
    fn run(&self, program: &str, _: &[&str]) -> std::io::Result<pipewire::Output> {
        Err(std::io::Error::other(format!("{program} must not run")))
    }
}

#[test]
fn protection_in_the_flatpak_writes_to_the_host_config_without_restarting() {
    let app_config = tempfile::tempdir().unwrap();
    let host_config = tempfile::tempdir().unwrap();
    let host = Host {
        config_home: Some(host_config.path().to_path_buf()),
        sandboxed: true,
        command: Some("/usr/bin/pd200x-control".into()),
    };
    let hub = Hub::new(
        app_config.path().join("pd200x-control"),
        host,
        Box::new(NoPrograms),
        Box::new(recording::SystemSpawner),
        Box::new(|| Err(pd200x_core::Error::NotFound)),
    );
    hub.set_protected(true).unwrap();
    assert!(host_config.path().join(pipewire::PROTECT_FILE).exists());
    assert!(!app_config.path().join(pipewire::PROTECT_FILE).exists());
    let snap = hub.snapshot();
    assert!(snap.protected && snap.sandboxed);
}

#[test]
fn protection_natively_restarts_pipewire_pulse() {
    let host_config = tempfile::tempdir().unwrap();
    let host = Host {
        config_home: Some(host_config.path().to_path_buf()),
        sandboxed: false,
        command: Some("/usr/bin/pd200x-control".into()),
    };
    let hub = Hub::new(
        host_config.path().join("pd200x-control"),
        host,
        Box::new(NoPrograms),
        Box::new(recording::SystemSpawner),
        Box::new(|| Err(pd200x_core::Error::NotFound)),
    );
    // The file is written, then the restart is tried (and fails here).
    assert_eq!(hub.set_protected(true).unwrap_err().kind, "io");
    assert!(host_config.path().join(pipewire::PROTECT_FILE).exists());
}

#[test]
fn records_analyses_and_plays_back() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = Hub::new(
        tmp.path().to_path_buf(),
        native(),
        Box::new(FakePipeWire),
        Box::new(FakeSpawner),
        Box::new(|| Ok(Device::new(Box::new(Simulator::new())))),
    );
    assert_eq!(hub.recording_status().unwrap().state, RecordingState::Idle);
    hub.start_recording().unwrap();
    assert_eq!(hub.recording_status().unwrap().state, RecordingState::Recording);
    let done = hub.stop_recording().unwrap();
    assert_eq!(done.state, RecordingState::Ready);
    let info = done.info.unwrap();
    assert_eq!(info.duration_ms, 1000);
    assert!((info.peak_db - -6.0).abs() < 0.2);

    hub.play_recording().unwrap();
    // The fake playback has ended by now; the status notices.
    assert_eq!(hub.recording_status().unwrap().state, RecordingState::Ready);
    let path = hub.rec_path().unwrap();
    let directory = path.parent().unwrap().to_path_buf();
    assert!(path.exists());
    drop(hub);
    assert!(!path.exists());
    assert!(!directory.exists());
}

#[test]
fn playing_without_a_recording_fails() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = Hub::new(
        tmp.path().to_path_buf(),
        native(),
        Box::new(FakePipeWire),
        Box::new(FakeSpawner),
        Box::new(|| Ok(Device::new(Box::new(Simulator::new())))),
    );
    assert_eq!(hub.play_recording().unwrap_err().kind, "invalidValue");
}

#[test]
fn reads_the_device_state_on_connect() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    sim.set(reg::RGB_COLOR, RgbColor::Cyan.code());
    sim.set(reg::RGB_BRIGHTNESS, 70);
    let s2 = sim.clone();
    let hub = Hub::new(
        tmp.path().to_path_buf(),
        native(),
        Box::new(pipewire::SystemRunner),
        Box::new(recording::SystemSpawner),
        Box::new(move || Ok(Device::new(Box::new(s2.clone())))),
    );
    hub.connect();
    let snap = hub.snapshot();
    let light = snap.lighting.unwrap();
    assert_eq!((light.color, light.brightness), (RgbColor::Cyan, 70));
    assert_eq!(snap.tone.unwrap().source.as_deref(), Some("flat"));
    hub.apply(Change::RgbColor(RgbColor::Red)).unwrap();
    assert_eq!(hub.snapshot().lighting.unwrap().color, RgbColor::Red);
    hub.apply_eq("deep").unwrap();
    assert_eq!(hub.snapshot().tone.unwrap().source.as_deref(), Some("deep"));
}

#[test]
fn a_pd300x_shows_its_model_and_features() {
    let tmp = tempfile::tempdir().unwrap();
    let mut settings = Settings { restore_on_connect: true, ..Settings::default() };
    settings.lighting = Some(Lighting { color: RgbColor::Green, ..Lighting::default() });
    store::save(tmp.path(), &settings).unwrap();
    let sim = Simulator::pd300x_with_defaults();
    let s2 = sim.clone();
    let hub = Hub::new(
        tmp.path().to_path_buf(),
        native(),
        Box::new(FakePipeWire),
        Box::new(FakeSpawner),
        Box::new(move || Ok(Device::with_model(Box::new(s2.clone()), MicModel::Pd300x))),
    );
    hub.connect();
    let snap = hub.snapshot();
    let device = snap.device.unwrap();
    assert_eq!(device.model, "PD300X");
    assert!(device.features.gain && !device.features.eq && !device.features.lighting);
    assert_eq!(snap.live.unwrap().gain, 45);
    assert!(snap.tone.is_none() && snap.lighting.is_none());
    // The saved light was not sent: the PD300X's light registers are not mapped.
    assert!(sim.sent().iter().all(|p| p[5] != 0x03));
    hub.apply(Change::Gain(60)).unwrap();
    assert_eq!(sim.get(0x2026), 60);
    assert_eq!(hub.apply(Change::Monitor(true)).unwrap_err().kind, "unsupported");
}

#[test]
fn a_failed_source_shows_in_the_snapshot() {
    struct Busy;
    impl Runner for Busy {
        fn run(&self, program: &str, _: &[&str]) -> std::io::Result<pipewire::Output> {
            let stdout = if program == "pw-dump" {
                r#"[{"id": 105, "info": {"state": "error", "error": "Device or resource busy", "props": {"media.class": "Audio/Source", "node.name": "alsa_input.usb-352f_PD200X"}}}]"#
            } else {
                "Volume: 1.0"
            };
            Ok(pipewire::Output { success: true, stdout: stdout.into(), stderr: String::new() })
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let open: Opener = Box::new(|| Ok(Device::new(Box::new(Simulator::new()))));
    let hub = Hub::new(tmp.path().to_path_buf(), native(), Box::new(Busy), Box::new(FakeSpawner), open);
    assert!(!hub.snapshot().source_failed);
    hub.refresh_source();
    assert!(hub.snapshot().source_failed);
    let open: Opener = Box::new(|| Ok(Device::new(Box::new(Simulator::new()))));
    let fine = Hub::new(tmp.path().to_path_buf(), native(), Box::new(FakePipeWire), Box::new(FakeSpawner), open);
    fine.refresh_source();
    assert!(!fine.snapshot().source_failed);
}

#[test]
fn restores_saved_settings_on_connect() {
    let tmp = tempfile::tempdir().unwrap();
    let mut settings = Settings { restore_on_connect: true, ..Settings::default() };
    settings.lighting = Some(Lighting { color: RgbColor::Green, ..Lighting::default() });
    store::save(tmp.path(), &settings).unwrap();
    let sim = Simulator::new();
    let s2 = sim.clone();
    let hub = Hub::new(
        tmp.path().to_path_buf(),
        native(),
        Box::new(pipewire::SystemRunner),
        Box::new(recording::SystemSpawner),
        Box::new(move || Ok(Device::new(Box::new(s2.clone())))),
    );
    hub.connect();
    assert_eq!(sim.get(reg::RGB_COLOR), RgbColor::Green.code());
}

#[test]
fn imports_maono_files_as_own_profiles_without_a_microphone() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = Hub::new(
        tmp.path().to_path_buf(),
        native(),
        Box::new(FakePipeWire),
        Box::new(FakeSpawner),
        Box::new(|| Err(Error::NotFound)),
    );
    let point = r#"{"Gain": 3, "Q": 1, "blnBypass": false, "frequence": 120, "type": 0}"#;
    let curve = serde_json::json!({ "HPF": point, "LPF": point, "map_points": [point] }).to_string();
    assert_eq!(hub.import_profile(&curve, " Warm ").unwrap().id, "warm");
    assert_eq!(hub.import_profile(&curve, "Warm").unwrap().id, "warm-2");
    assert_eq!(hub.import_profile(&curve, "").unwrap().name, "MAONO");
    assert_eq!(hub.import_profile("no preset", "x").unwrap_err().kind, "presetFormat");

    let saved = store::load(tmp.path()).unwrap();
    assert_eq!(saved.profiles.len(), 3);
    assert_eq!(saved.profiles[0].eq.len(), pd200x_core::model::EQ_BANDS);
    assert_eq!(saved.tone, None);
}

/// A hub on the simulator, whose registers outlive it like the microphone's.
fn hub_on(dir: &std::path::Path, sim: &Simulator) -> Hub {
    let sim = sim.clone();
    let open: Opener = Box::new(move || Ok(Device::new(Box::new(sim.clone()))));
    Hub::new(dir.to_path_buf(), native(), Box::new(FakePipeWire), Box::new(FakeSpawner), open)
}

fn source(hub: &Hub) -> Option<String> {
    hub.snapshot().tone.unwrap().source
}

#[test]
fn deleting_the_active_profile_forgets_it_as_the_source() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = hub_on(tmp.path(), &Simulator::new());
    hub.connect();
    hub.apply(Change::EqBand { index: 2, band: presets::NATURAL[2] }).unwrap();
    hub.save_profile("Podcast").unwrap();
    assert_eq!(source(&hub).as_deref(), Some("podcast"));
    hub.save_profile("Second").unwrap();
    hub.apply_eq("podcast").unwrap();
    let podcast = hub.settings().profiles[0].clone();
    hub.delete_profile("second").unwrap();
    hub.delete_profile("podcast").unwrap();
    assert_eq!(source(&hub), None);
    // Taken back, it is recognised again
    hub.save_profile("Third").unwrap();
    hub.delete_profile("third").unwrap();
    hub.restore_profile(podcast.clone(), 0).unwrap();
    assert_eq!(source(&hub).as_deref(), Some("podcast"));
    assert!(hub.restore_profile(podcast, 0).is_err());
}

#[test]
fn restoring_does_not_flatten_an_eq_the_app_only_read() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let changes = tone_changes(&Tone { eq: presets::NATURAL.to_vec(), ..Tone::default() });
    Device::new(Box::new(sim.clone())).apply_all(&changes).unwrap();
    let hub = hub_on(tmp.path(), &sim);
    hub.connect();
    hub.apply(Change::Compressor(Dynamics { enabled: true, threshold_db: -9.0 })).unwrap();
    hub.set_restore_on_connect(true).unwrap();
    drop(hub);
    let replugged = hub_on(tmp.path(), &sim);
    replugged.connect();
    assert_eq!(source(&replugged).as_deref(), Some("natural"));
}

#[test]
fn follows_what_the_cli_changes_and_keeps_it() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let hub = hub_on(tmp.path(), &sim);
    hub.connect();
    assert_eq!(source(&hub).as_deref(), Some("flat"));
    // As the CLI does: send, then save
    let deep = Tone { source: Some("deep".into()), eq: presets::DEEP.to_vec(), ..Tone::default() };
    Device::new(Box::new(sim.clone())).apply_all(&tone_changes(&deep)).unwrap();
    store::update(tmp.path(), |s| {
        s.tone = Some(deep.clone());
        s.boost_db = 17.0;
        Ok::<_, Error>(())
    })
    .unwrap();
    // Even before the watcher looks, a change of the app does not lose the CLI's
    hub.set_restore_on_connect(true).unwrap();
    assert_eq!(store::load(tmp.path()).unwrap().boost_db, 17.0);
    hub.connect();
    assert_eq!(source(&hub).as_deref(), Some("deep"));
    assert!(presets::same_eq(&hub.save_profile("Mine").unwrap().eq, &deep.eq));
}

#[test]
fn the_level_does_not_wait_for_a_connecting_microphone() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    sim.set_delay(Duration::from_millis(5));
    let hub = Arc::new(hub_on(tmp.path(), &sim));
    let connecting = hub.clone();
    let thread = std::thread::spawn(move || connecting.connect());
    std::thread::sleep(Duration::from_millis(20));
    let asked = std::time::Instant::now();
    hub.level();
    assert!(asked.elapsed() < Duration::from_millis(50), "{:?}", asked.elapsed());
    thread.join().unwrap();
    assert!(hub.snapshot().live.is_some());
}

#[test]
fn a_recording_ends_at_the_limit() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = hub_on(tmp.path(), &Simulator::new());
    hub.start_recording().unwrap();
    if let Rec::Recording { started, .. } = &mut *hub.rec.lock().unwrap() {
        *started -= Duration::from_secs(u64::from(recording::MAX_SECONDS));
    }
    crate::check(&hub);
    assert!(matches!(*hub.rec.lock().unwrap(), Rec::Ready(_)));
}

#[test]
fn shows_and_lifts_what_apps_did_to_the_system_volume() {
    /// Teams at 30 %, muted in the desktop's sound settings
    struct TurnedDown;
    impl Runner for TurnedDown {
        fn run(&self, program: &str, args: &[&str]) -> std::io::Result<pipewire::Output> {
            if program == "wpctl" && args[0] == "get-volume" {
                let stdout = "Volume: 0.30 [MUTED]".into();
                return Ok(pipewire::Output { success: true, stdout, stderr: String::new() });
            }
            FakePipeWire.run(program, args)
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::with_defaults();
    let open: Opener = Box::new(move || Ok(Device::new(Box::new(sim.clone()))));
    let hub = Hub::new(tmp.path().to_path_buf(), native(), Box::new(TurnedDown), Box::new(FakeSpawner), open);
    hub.connect();
    assert!(!hub.is_watched());
    hub.refresh_source();
    let snap = hub.snapshot();
    assert_eq!((snap.boost_db, snap.source_muted), (Some(-31.4), true));
    assert!(hub.is_watched());
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(hub.level(), Level::SILENT);
    hub.set_source_muted(false).unwrap();
    // The simulated voice at −24 dB, after 30 %
    assert_eq!(hub.level().current_db, -55.4);
    hub.set_boost(14.6).unwrap();
    assert_eq!(hub.level().current_db, -9.4);
}

#[test]
fn starts_at_login_when_switched_on() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = |sandboxed| {
        let host = Host { config_home: Some(tmp.path().into()), sandboxed, command: Some("/usr/bin/app".into()) };
        let open: Opener = Box::new(|| Err(Error::NotFound));
        Hub::new(tmp.path().join("own"), host, Box::new(FakePipeWire), Box::new(FakeSpawner), open)
    };
    let native = hub(false);
    assert_eq!(native.snapshot().autostart, Some(false));
    assert_eq!(native.snapshot().mute_command.as_deref(), Some("/usr/bin/app --toggle-mute"));
    native.set_autostart(true).unwrap();
    assert_eq!(native.snapshot().autostart, Some(true));
    let file = tmp.path().join("autostart/pd200x-control.desktop");
    let entry = std::fs::read_to_string(&file).unwrap();
    assert!(entry.contains("Exec=/usr/bin/app --hidden\n"), "{entry}");
    // As the desktop's settings switch it off
    std::fs::write(&file, entry + "Hidden=true\n").unwrap();
    assert_eq!(native.snapshot().autostart, Some(false));
    native.set_autostart(false).unwrap();
    assert!(!file.exists());
    assert_eq!(hub(true).snapshot().autostart, None);
    assert!(hub(true).set_autostart(true).is_err());
}

#[test]
fn knows_the_mute_for_the_tray() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let hub = hub_on(tmp.path(), &sim);
    assert_eq!(hub.is_muted(), None);
    hub.connect();
    assert_eq!(hub.is_muted(), Some(false));
    assert!(hub.toggle_mute().unwrap());
    assert_eq!(hub.is_muted(), Some(true));
}
