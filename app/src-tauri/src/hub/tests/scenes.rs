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
