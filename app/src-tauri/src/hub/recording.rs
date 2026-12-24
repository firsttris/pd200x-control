//! The test recordings: two files in a private temporary directory, A and B to compare, recorded
//! with pw-record and played with pw-play.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use specta::Type;

use pd200x_core::recording::{self, Process, RecordingInfo};
use pd200x_core::{pipewire, Error};

use super::{CmdResult, Hub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum RecordingState {
    Idle,
    Recording,
    Playing,
}

/// Which of the two recordings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Slot {
    A,
    B,
}

/// The test recordings, polled while their card is on screen.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecordingStatus {
    pub state: RecordingState,
    /// The one that is recorded or played.
    pub slot: Option<Slot>,
    /// Since the recording or the playback started.
    pub elapsed_ms: u32,
    /// What is recorded in A.
    pub a: Option<RecordingInfo>,
    pub b: Option<RecordingInfo>,
}

pub(super) struct Running {
    pub(super) recording: bool,
    pub(super) slot: Slot,
    pub(super) process: Box<dyn Process>,
    pub(super) started: Instant,
}

#[derive(Default)]
pub(super) struct Rec {
    pub(super) running: Option<Running>,
    takes: [Option<RecordingInfo>; 2],
}

impl Rec {
    fn take(&mut self, slot: Slot) -> &mut Option<RecordingInfo> {
        &mut self.takes[slot as usize]
    }
}

impl Hub {
    /// Starts a test recording from the microphone's PipeWire source; stops what runs first.
    pub fn start_recording(&self, slot: Slot) -> CmdResult<()> {
        let mut rec = self.rec.lock().unwrap();
        self.stop(&mut rec)?;
        let source = pipewire::source_id(self.runner.as_ref())?;
        let path = self.rec_path(slot).map_err(Error::from)?;
        *rec.take(slot) = None;
        let _ = std::fs::remove_file(&path);
        let process = recording::start_recording(self.spawner.as_ref(), source, &path)?;
        rec.running = Some(Running { recording: true, slot, process, started: Instant::now() });
        Ok(())
    }

    /// Stops the recording or the playback, whichever runs.
    pub fn stop_recording(&self) -> CmdResult<RecordingStatus> {
        let mut rec = self.rec.lock().unwrap();
        self.stop(&mut rec)?;
        Ok(status_of(&rec))
    }

    fn stop(&self, rec: &mut Rec) -> CmdResult<()> {
        let Some(running) = end(rec) else { return Ok(()) };
        if running.recording {
            let path = self.rec_path(running.slot).map_err(Error::from)?;
            *rec.take(running.slot) = Some(recording::analyze_file(&path)?);
        }
        Ok(())
    }

    /// Plays a recording from its start; a playback of the other one makes way for it.
    pub fn play_recording(&self, slot: Slot) -> CmdResult<()> {
        let mut rec = self.rec.lock().unwrap();
        self.stop(&mut rec)?;
        if rec.take(slot).is_none() {
            return Err(Error::InvalidValue("no recording".into()).into());
        }
        let path = self.rec_path(slot).map_err(Error::from)?;
        let process = recording::start_playback(self.spawner.as_ref(), &path)?;
        rec.running = Some(Running { recording: false, slot, process, started: Instant::now() });
        Ok(())
    }

    /// Where the recordings stand; stops one at the time limit and notices
    /// when a playback has ended. The watcher thread asks too, so the limit holds
    /// while the card is not on screen.
    pub fn recording_status(&self) -> CmdResult<RecordingStatus> {
        let mut rec = self.rec.lock().unwrap();
        let limit = Duration::from_secs(recording::MAX_SECONDS.into());
        let over = rec.running.as_mut().is_some_and(|r| {
            if r.recording {
                r.started.elapsed() >= limit
            } else {
                r.process.finished()
            }
        });
        if over {
            self.stop(&mut rec)?;
        }
        Ok(status_of(&rec))
    }

    /// Stops what runs and deletes the files (when the app quits).
    pub fn cleanup(&self) {
        let mut rec = self.rec.lock().unwrap();
        end(&mut rec);
        rec.takes = [None, None];
        // Dropping the guard removes the directory with the recordings in it.
        self.rec_dir.lock().unwrap().take();
    }

    /// The recording's file, in a private (0700) directory made on first use:
    /// not a predictable name in the shared temporary folder, and a temporary
    /// folder that cannot be written only fails the recording, not the start.
    pub(super) fn rec_path(&self, slot: Slot) -> std::io::Result<PathBuf> {
        let mut dir = self.rec_dir.lock().unwrap();
        if dir.is_none() {
            *dir = Some(
                tempfile::Builder::new()
                    .prefix("pd200x-control-")
                    .permissions(std::fs::Permissions::from_mode(0o700))
                    .tempdir_in(&self.temp_dir)?,
            );
        }
        let name = match slot {
            Slot::A => "recording-a.wav",
            Slot::B => "recording-b.wav",
        };
        Ok(dir.as_ref().unwrap().path().join(name))
    }
}

/// Ends the running process, if there is one.
fn end(rec: &mut Rec) -> Option<Running> {
    let mut running = rec.running.take()?;
    running.process.interrupt();
    running.process.wait();
    Some(running)
}

fn status_of(rec: &Rec) -> RecordingStatus {
    let [a, b] = rec.takes.clone();
    let running = rec.running.as_ref();
    RecordingStatus {
        state: running.map_or(RecordingState::Idle, |r| {
            if r.recording {
                RecordingState::Recording
            } else {
                RecordingState::Playing
            }
        }),
        slot: running.map(|r| r.slot),
        elapsed_ms: running.map_or(0, |r| r.started.elapsed().as_millis().min(u128::from(u32::MAX)) as u32),
        a,
        b,
    }
}
