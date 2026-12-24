//! The test recordings.

use super::*;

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
    let (first, second) = (first.rec_path(Slot::A).unwrap(), second.rec_path(Slot::A).unwrap());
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
    assert_eq!(hub.start_recording(Slot::A).unwrap_err().kind, "io");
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
    hub.start_recording(Slot::A).unwrap();
    let path = hub.rec_path(Slot::A).unwrap();
    let directory = path.parent().unwrap().to_path_buf();
    assert!(path.exists());
    hub.cleanup();
    assert_eq!(watcher.recording_status().unwrap().state, RecordingState::Idle);
    assert!(!path.exists());
    assert!(!directory.exists());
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
    hub.start_recording(Slot::A).unwrap();
    assert_eq!(hub.recording_status().unwrap().state, RecordingState::Recording);
    let done = hub.stop_recording().unwrap();
    assert_eq!(done.state, RecordingState::Idle);
    let info = done.a.unwrap();
    assert_eq!(info.duration_ms, 1000);
    assert!((info.peak_db - -6.0).abs() < 0.2);

    hub.play_recording(Slot::A).unwrap();
    // The fake playback has ended by now; the status notices.
    assert_eq!(hub.recording_status().unwrap().state, RecordingState::Idle);
    let path = hub.rec_path(Slot::A).unwrap();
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
    assert_eq!(hub.play_recording(Slot::A).unwrap_err().kind, "invalidValue");
}

#[test]
fn a_recording_ends_at_the_limit() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = hub_on(tmp.path(), &Simulator::new());
    hub.start_recording(Slot::A).unwrap();
    if let Some(running) = &mut hub.rec.lock().unwrap().running {
        running.started -= Duration::from_secs(u64::from(pd200x_core::recording::MAX_SECONDS));
    }
    crate::check(&hub);
    assert!(hub.rec.lock().unwrap().running.is_none());
    assert!(hub.recording_status().unwrap().a.is_some());
}

#[test]
fn two_recordings_to_compare() {
    let tmp = tempfile::tempdir().unwrap();
    let hub = hub_on(tmp.path(), &Simulator::new());
    hub.start_recording(Slot::A).unwrap();
    // Going on with B finishes A
    hub.start_recording(Slot::B).unwrap();
    let status = hub.recording_status().unwrap();
    assert_eq!((status.state, status.slot), (RecordingState::Recording, Some(Slot::B)));
    assert!(status.a.is_some() && status.b.is_none());
    let done = hub.stop_recording().unwrap();
    assert!(done.a.is_some() && done.b.is_some());
    assert_ne!(hub.rec_path(Slot::A).unwrap(), hub.rec_path(Slot::B).unwrap());
    hub.play_recording(Slot::A).unwrap();
    assert_eq!(hub.rec.lock().unwrap().running.as_ref().unwrap().slot, Slot::A);
    hub.play_recording(Slot::B).unwrap();
    assert_eq!(hub.rec.lock().unwrap().running.as_ref().unwrap().slot, Slot::B);
}
