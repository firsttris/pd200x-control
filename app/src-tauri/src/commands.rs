//! Tauri commands: thin wrappers around [`Hub`]; work that waits on the
//! device runs off the main thread.

use std::sync::Arc;

use tauri::State;

use pd200x_core::calibrate::Proposal;
use pd200x_core::level::Level;
use pd200x_core::model::{Profile, Scene};
use pd200x_core::Change;

use crate::hub::{CmdError, CmdResult, Hub, RecordingStatus, Slot, Snapshot};

pub type AppState = Arc<Hub>;

async fn blocking<T: Send + 'static>(
    hub: &AppState,
    f: impl FnOnce(&Hub) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    let hub = hub.clone();
    tauri::async_runtime::spawn_blocking(move || f(&hub)).await.map_err(|e| CmdError::other(e.to_string()))?
}

#[tauri::command]
pub async fn snapshot(state: State<'_, AppState>) -> CmdResult<Snapshot> {
    blocking(&state, |hub| Ok(hub.snapshot())).await
}

#[tauri::command]
pub fn level(state: State<'_, AppState>) -> Level {
    state.level()
}

#[tauri::command]
pub async fn apply_change(state: State<'_, AppState>, change: Change) -> CmdResult<()> {
    blocking(&state, move |hub| hub.apply(change)).await
}

#[tauri::command]
pub async fn apply_eq(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    blocking(&state, move |hub| hub.apply_eq(&id)).await
}

#[tauri::command]
pub async fn save_profile(state: State<'_, AppState>, name: String) -> CmdResult<Profile> {
    blocking(&state, move |hub| hub.save_profile(&name)).await
}

#[tauri::command]
pub fn import_profile(state: State<'_, AppState>, text: String, fallback_name: String) -> CmdResult<Profile> {
    state.import_profile(&text, &fallback_name)
}

/// Asks where to save an own profile as a file; `false` when the dialog was cancelled.
#[tauri::command]
pub async fn export_profile(window: tauri::WebviewWindow, state: State<'_, AppState>, id: String) -> CmdResult<bool> {
    let (file, text) = state.export_profile(&id)?;
    blocking(&state, move |_| crate::save_dialog::save(&window, &file, &text)).await
}

#[tauri::command]
pub fn rename_profile(state: State<'_, AppState>, id: String, name: String) -> CmdResult<()> {
    state.rename_profile(&id, &name)
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    state.delete_profile(&id)
}

#[tauri::command]
pub fn restore_profile(state: State<'_, AppState>, profile: Profile, index: u32) -> CmdResult<()> {
    state.restore_profile(profile, index)
}

#[tauri::command]
pub async fn save_scene(state: State<'_, AppState>, name: String) -> CmdResult<Scene> {
    blocking(&state, move |hub| hub.save_scene(&name)).await
}

#[tauri::command]
pub async fn apply_scene(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    blocking(&state, move |hub| hub.apply_scene(&id)).await
}

#[tauri::command]
pub fn delete_scene(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    state.delete_scene(&id)
}

#[tauri::command]
pub fn restore_scene(state: State<'_, AppState>, scene: Scene, index: u32) -> CmdResult<()> {
    state.restore_scene(scene, index)
}

#[tauri::command]
pub async fn set_boost(state: State<'_, AppState>, db: f32) -> CmdResult<()> {
    blocking(&state, move |hub| hub.set_boost(db)).await
}

#[tauri::command]
pub async fn set_source_muted(state: State<'_, AppState>, muted: bool) -> CmdResult<()> {
    blocking(&state, move |hub| hub.set_source_muted(muted)).await
}

#[tauri::command]
pub async fn calibrate(state: State<'_, AppState>, seconds: u32) -> CmdResult<Proposal> {
    blocking(&state, move |hub| hub.calibrate(u64::from(seconds.clamp(2, 15)))).await
}

#[tauri::command]
pub async fn apply_calibration(state: State<'_, AppState>, gain: u8, boost_db: f32) -> CmdResult<()> {
    blocking(&state, move |hub| hub.apply_calibration(gain, boost_db)).await
}

#[tauri::command]
pub fn set_restore_on_connect(state: State<'_, AppState>, on: bool) -> CmdResult<()> {
    state.set_restore_on_connect(on)
}

#[tauri::command]
pub fn set_autostart(state: State<'_, AppState>, on: bool) -> CmdResult<()> {
    state.set_autostart(on)
}

#[tauri::command]
pub async fn set_protected(state: State<'_, AppState>, on: bool) -> CmdResult<()> {
    blocking(&state, move |hub| hub.set_protected(on)).await
}

#[tauri::command]
pub async fn start_recording(state: State<'_, AppState>, slot: Slot) -> CmdResult<()> {
    blocking(&state, move |hub| hub.start_recording(slot)).await
}

#[tauri::command]
pub async fn stop_recording(state: State<'_, AppState>) -> CmdResult<RecordingStatus> {
    blocking(&state, |hub| hub.stop_recording()).await
}

#[tauri::command]
pub async fn play_recording(state: State<'_, AppState>, slot: Slot) -> CmdResult<()> {
    blocking(&state, move |hub| hub.play_recording(slot)).await
}

#[tauri::command]
pub async fn recording_status(state: State<'_, AppState>) -> CmdResult<RecordingStatus> {
    blocking(&state, |hub| hub.recording_status()).await
}
