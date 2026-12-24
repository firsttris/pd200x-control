//! The test recording: one file in a private temporary directory, recorded with pw-record and
//! played with pw-play.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;
use specta::Type;

use pd200x_core::recording::{self, Process, RecordingInfo};
use pd200x_core::{pipewire, Error};

use super::{CmdResult, Hub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum RecordingState {
    Idle,
    Recording,
    Ready,
    Playing,
}

/// The test recording, polled while its card is on screen.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecordingStatus {
    pub state: RecordingState,
    /// Since the recording or the playback started.
    pub elapsed_ms: u32,
    /// The last finished recording.
    pub info: Option<RecordingInfo>,
}

pub(super) enum Rec {
    Idle,
    Recording { process: Box<dyn Process>, started: Instant },
    Ready(RecordingInfo),
    Playing { process: Box<dyn Process>, started: Instant, info: RecordingInfo },
}

impl Hub {
    /// Starts a test recording from the microphone's PipeWire source; stops a playback first.
    pub fn start_recording(&self) -> CmdResult<()> {
        let mut rec = self.rec.lock().unwrap();
        finish(&mut rec);
        let source = pipewire::source_id(self.runner.as_ref())?;
        let path = self.rec_path().map_err(Error::from)?;
        let _ = std::fs::remove_file(&path);
        let process = recording::start_recording(self.spawner.as_ref(), source, &path)?;
        *rec = Rec::Recording { process, started: Instant::now() };
        Ok(())
    }

    /// Stops the recording or the playback, whichever runs.
    pub fn stop_recording(&self) -> CmdResult<RecordingStatus> {
        let mut rec = self.rec.lock().unwrap();
        self.stop(&mut rec)?;
        Ok(status_of(&rec))
    }

    fn stop(&self, rec: &mut Rec) -> CmdResult<()> {
        match std::mem::replace(rec, Rec::Idle) {
            Rec::Recording { mut process, .. } => {
                process.interrupt();
                process.wait();
                *rec = Rec::Ready(recording::analyze_file(&self.rec_path().map_err(Error::from)?)?);
            }
            Rec::Playing { mut process, info, .. } => {
                process.interrupt();
                process.wait();
                *rec = Rec::Ready(info);
            }
            other => *rec = other,
        }
        Ok(())
    }

    pub fn play_recording(&self) -> CmdResult<()> {
        let mut rec = self.rec.lock().unwrap();
        self.stop(&mut rec)?;
        let Rec::Ready(info) = &*rec else {
            return Err(Error::InvalidValue("no recording".into()).into());
        };
        let info = info.clone();
        let path = self.rec_path().map_err(Error::from)?;
        let process = recording::start_playback(self.spawner.as_ref(), &path)?;
        *rec = Rec::Playing { process, started: Instant::now(), info };
        Ok(())
    }

    /// Where the recording stands; stops it at the time limit and notices
    /// when a playback has ended. The watcher thread asks too, so the limit holds
    /// while the card is not on screen.
    pub fn recording_status(&self) -> CmdResult<RecordingStatus> {
        let mut rec = self.rec.lock().unwrap();
        let over = match &mut *rec {
            Rec::Recording { started, .. } => started.elapsed() >= Duration::from_secs(recording::MAX_SECONDS.into()),
            Rec::Playing { process, .. } => process.finished(),
            _ => false,
        };
        if over {
            self.stop(&mut rec)?;
        }
        Ok(status_of(&rec))
    }

    /// Stops what runs and deletes the file (when the app quits).
    pub fn cleanup(&self) {
        let mut rec = self.rec.lock().unwrap();
        finish(&mut rec);
        // Dropping the guard removes the directory with the recording in it.
        self.rec_dir.lock().unwrap().take();
    }

    /// The recording's file, in a private (0700) directory made on first use:
    /// not a predictable name in the shared temporary folder, and a temporary
    /// folder that cannot be written only fails the recording, not the start.
    pub(super) fn rec_path(&self) -> std::io::Result<PathBuf> {
        let mut dir = self.rec_dir.lock().unwrap();
        if dir.is_none() {
            *dir = Some(
                tempfile::Builder::new()
                    .prefix("pd200x-control-")
                    .permissions(std::fs::Permissions::from_mode(0o700))
                    .tempdir_in(&self.temp_dir)?,
            );
        }
        Ok(dir.as_ref().unwrap().path().join("recording.wav"))
    }
}

/// Ends a running process without analysing; a finished recording stays.
fn finish(rec: &mut Rec) {
    match std::mem::replace(rec, Rec::Idle) {
        Rec::Recording { mut process, .. } => {
            process.interrupt();
            process.wait();
        }
        Rec::Playing { mut process, info, .. } => {
            process.interrupt();
            process.wait();
            *rec = Rec::Ready(info);
        }
        other => *rec = other,
    }
}

fn status_of(rec: &Rec) -> RecordingStatus {
    let ms = |t: &Instant| t.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
    match rec {
        Rec::Idle => RecordingStatus { state: RecordingState::Idle, elapsed_ms: 0, info: None },
        Rec::Recording { started, .. } => {
            RecordingStatus { state: RecordingState::Recording, elapsed_ms: ms(started), info: None }
        }
        Rec::Ready(info) => RecordingStatus { state: RecordingState::Ready, elapsed_ms: 0, info: Some(info.clone()) },
        Rec::Playing { started, info, .. } => {
            RecordingStatus { state: RecordingState::Playing, elapsed_ms: ms(started), info: Some(info.clone()) }
        }
    }
}
