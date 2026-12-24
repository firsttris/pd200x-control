//! Scenes.

use super::*;

#[test]
fn a_scene_brings_everything_back_and_is_recognised() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let hub = hub_on(tmp.path(), &sim);
    assert_eq!(hub.save_scene("Meeting").unwrap_err().kind, "notFound");
    hub.connect();
    hub.refresh_source();
    hub.apply(Change::Gain(80)).unwrap();
    hub.apply_eq("natural").unwrap();
    hub.apply(Change::RgbColor(RgbColor::Red)).unwrap();
    assert!(hub.save_scene(" ").is_err());
    hub.set_boost(12.0).unwrap();
    assert_eq!(hub.save_scene("Meeting").unwrap().boost_db, Some(12.0));
    assert_eq!(hub.snapshot().scene.as_deref(), Some("meeting"));

    hub.apply(Change::Gain(30)).unwrap();
    hub.set_boost(0.0).unwrap();
    hub.apply_eq("deep").unwrap();
    hub.apply(Change::RgbColor(RgbColor::Blue)).unwrap();
    assert_eq!(hub.scene_list(), [("meeting".to_string(), "Meeting".to_string(), false)]);

    hub.apply_scene("meeting").unwrap();
    let snap = hub.snapshot();
    assert_eq!((snap.live.unwrap().gain, snap.boost_db), (80, Some(12.0)));
    assert_eq!(snap.tone.unwrap().source.as_deref(), Some("natural"));
    assert_eq!(snap.lighting.unwrap().color, RgbColor::Red);
    assert_eq!(snap.scene.as_deref(), Some("meeting"));
    // "Send again when plugged in" sends the scene's sound
    assert_eq!(store::load(tmp.path()).unwrap().tone.unwrap().source.as_deref(), Some("natural"));

    let scene = hub.settings().scenes[0].clone();
    hub.delete_scene("meeting").unwrap();
    assert!(hub.apply_scene("meeting").is_err());
    hub.restore_scene(scene.clone(), 5).unwrap();
    assert!(hub.restore_scene(scene, 0).is_err());
    assert_eq!(hub.settings().scenes.len(), 1);
}

#[test]
fn a_scene_sets_on_a_pd300x_what_it_knows() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::pd300x_with_defaults();
    let open: Opener = Box::new(move || Ok(Device::with_model(Box::new(sim.clone()), MicModel::Pd300x)));
    let hub = Hub::new(tmp.path().to_path_buf(), native(), Box::new(FakePipeWire), Box::new(FakeSpawner), open);
    hub.connect();
    hub.apply(Change::Gain(80)).unwrap();
    assert_eq!(hub.save_scene("Loud").unwrap().tone, None);
    hub.apply(Change::Gain(10)).unwrap();
    hub.apply_scene("loud").unwrap();
    assert_eq!(hub.snapshot().live.unwrap().gain, 80);
}

#[test]
fn a_scene_from_the_tray_sets_the_volume_of_a_source_that_came_later() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let window = hub_on(tmp.path(), &sim);
    window.connect();
    window.refresh_source();
    window.set_boost(12.0).unwrap();
    window.save_scene("Meeting").unwrap();
    // Started hidden before PipeWire had the microphone: nobody looks, so its volume was not read.
    let tray = hub_on(tmp.path(), &sim);
    tray.connect();
    tray.apply_scene("meeting").unwrap();
    assert_eq!(tray.snapshot().boost_db, Some(12.0));
}

/// Another program set the system volume beyond what this app does.
struct VeryLoud;

impl Runner for VeryLoud {
    fn run(&self, program: &str, args: &[&str]) -> std::io::Result<pipewire::Output> {
        let out = FakePipeWire.run(program, args)?;
        Ok(pipewire::Output { stdout: out.stdout.replace("Volume: 1.0", "Volume: 2.5"), ..out })
    }
}

#[test]
fn a_scene_saved_at_a_very_high_volume_can_be_applied() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let open: Opener = Box::new(move || Ok(Device::new(Box::new(sim.clone()))));
    let hub = Hub::new(tmp.path().to_path_buf(), native(), Box::new(VeryLoud), Box::new(FakeSpawner), open);
    hub.connect();
    hub.refresh_source();
    hub.save_scene("Loud").unwrap();
    assert_eq!(hub.snapshot().scene.as_deref(), Some("loud"));
    hub.apply_scene("loud").unwrap();
}
