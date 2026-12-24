//! What the hub hands to the frontend: errors, the snapshot and the presets.

use serde::{Deserialize, Serialize};
use specta::Type;

use pd200x_core::model::{Lighting, LiveState, Settings, Tone};
use pd200x_core::registers::Features;
use pd200x_core::{presets, Error};

/// Error as the frontend sees it: a stable kind it translates, plus the
/// English text for details.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CmdError {
    pub kind: String,
    pub message: String,
}

impl From<Error> for CmdError {
    fn from(e: Error) -> Self {
        CmdError { kind: e.kind().to_string(), message: e.to_string() }
    }
}

impl CmdError {
    pub fn other(detail: impl Into<String>) -> Self {
        CmdError { kind: "other".into(), message: detail.into() }
    }
}

pub type CmdResult<T> = Result<T, CmdError>;

/// The plugged-in model and what the app knows how to change on it.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    /// `PD200X`, `PD300X` or `PD100X`.
    pub model: String,
    pub features: Features,
}

/// What the window shows; polled about once a second.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// `None` while no microphone is open.
    pub live: Option<LiveState>,
    /// `None` while no microphone is open.
    pub device: Option<DeviceInfo>,
    /// Why there is no microphone (an error kind), `None` when connected.
    pub problem: Option<String>,
    /// The system volume in dB: 0 is 100 %, above is the software boost, below an app or the user
    /// turned it down; `None` when PipeWire has no source for it.
    pub boost_db: Option<f32>,
    /// PipeWire's capture node failed, mostly because another program holds the microphone:
    /// recordings and what apps hear stay silent.
    pub source_failed: bool,
    /// The microphone is muted in the system, whatever its own mute button says.
    pub source_muted: bool,
    /// Apps (Teams, Slack, browsers) may not change the microphone volume.
    pub protected: bool,
    /// The app runs in the Flatpak sandbox: the user restarts pipewire-pulse
    /// after switching `protected`.
    pub sandboxed: bool,
    /// The app starts in the tray at login; `None` where it cannot arrange that (Flatpak).
    pub autostart: Option<bool>,
    /// The command that mutes and unmutes, for a keyboard shortcut of the desktop.
    pub mute_command: Option<String>,
    /// EQ and dynamics as the microphone has them (read when it connects).
    pub tone: Option<Tone>,
    /// The ring light as the microphone has it.
    pub lighting: Option<Lighting>,
    /// The id of the scene that is set now, if any.
    pub scene: Option<String>,
    pub settings: Settings,
}

/// A built-in EQ preset; the frontend shows a translated name for the id.
#[derive(Debug, Clone, Serialize, Type)]
pub struct PresetInfo {
    pub id: String,
    pub eq: Vec<pd200x_core::model::EqBand>,
}

pub fn presets_info() -> Vec<PresetInfo> {
    presets::ALL.iter().map(|(id, eq)| PresetInfo { id: (*id).to_string(), eq: eq.to_vec() }).collect()
}
