//! The app, the CLI and the microphone agree on what is set.

use super::*;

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

/// As the CLI does: the microphone first, then the file.
fn cli_sets(dir: &std::path::Path, sim: &Simulator, tone: &Tone) {
    Device::new(Box::new(sim.clone())).apply_all(&tone_changes(tone)).unwrap();
    store::update(dir, |s| {
        s.tone = Some(tone.clone());
        Ok::<_, Error>(())
    })
    .unwrap();
}

#[test]
fn a_change_right_after_the_cli_keeps_its_sound() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let hub = hub_on(tmp.path(), &sim);
    hub.connect();
    cli_sets(tmp.path(), &sim, &Tone { source: Some("deep".into()), eq: presets::DEEP.to_vec(), ..Tone::default() });
    // The watcher has not looked yet
    hub.apply(Change::Compressor(Dynamics { enabled: true, threshold_db: -9.0 })).unwrap();
    let saved = store::load(tmp.path()).unwrap().tone.unwrap();
    assert!(presets::same_eq(&saved.eq, &presets::DEEP), "saved {:?}", saved.source);
    assert!(saved.compressor.enabled);
}

#[test]
fn a_preset_right_after_the_cli_keeps_its_compressor() {
    let tmp = tempfile::tempdir().unwrap();
    let sim = Simulator::new();
    let hub = hub_on(tmp.path(), &sim);
    hub.connect();
    let compressor = Dynamics { enabled: true, threshold_db: -9.0 };
    cli_sets(tmp.path(), &sim, &Tone { compressor, ..Tone::default() });
    hub.apply_eq("natural").unwrap();
    assert_eq!(sim.get(reg::COMPRESSOR_ENABLE), 1, "on the microphone");
    assert_eq!(hub.snapshot().tone.unwrap().compressor, compressor);
}
