//! The tray icon with its menu: mute, scenes, open the window, quit. A native menu,
//! because a popup window cannot be placed next to the tray on Wayland.
//! Icon and menu show what is set on the microphone; the watcher keeps them up to date.

use std::sync::{Arc, Mutex};

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, Runtime};

use pd200x_core::flatpak;

use crate::hub::Hub;

struct Labels {
    mute: &'static str,
    muted: &'static str,
    scenes: &'static str,
    open: &'static str,
    quit: &'static str,
}

/// German for a `de*` locale, English otherwise (the tray cannot ask the web view).
fn labels(locale: &str) -> Labels {
    if locale.to_ascii_lowercase().starts_with("de") {
        Labels {
            mute: "Stummgeschaltet",
            muted: "pd200x-control – stumm",
            scenes: "Szenen",
            open: "Fenster öffnen",
            quit: "Beenden",
        }
    } else {
        Labels { mute: "Muted", muted: "pd200x-control – muted", scenes: "Scenes", open: "Open window", quit: "Quit" }
    }
}

fn system_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty()))
        .unwrap_or_default()
}

pub fn show_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Whether a start asks to stay in the tray (`--hidden`, for a login autostart).
pub fn asks_hidden(args: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
    args.into_iter().any(|arg| arg.as_ref() == "--hidden")
}

/// Whether a start only mutes or unmutes (`--toggle-mute`, for a keyboard shortcut).
pub fn asks_toggle_mute(args: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
    args.into_iter().any(|arg| arg.as_ref() == "--toggle-mute")
}

/// `--hidden` keeps the window closed only with a tray, or nothing would show the app.
pub fn shows_window_at_start(hidden: bool, has_tray: bool) -> bool {
    !hidden || !has_tray
}

/// The tray needs libayatana-appindicator (or libappindicator) at run time;
/// tauri panics when neither loads, so look before creating it.
#[cfg(target_os = "linux")]
fn appindicator_available() -> bool {
    ["libayatana-appindicator3.so.1", "libappindicator3.so.1", "libayatana-appindicator3.so", "libappindicator3.so"]
        .iter()
        .any(|name| {
            let c = std::ffi::CString::new(*name).expect("no NUL in library names");
            // SAFETY: dlopen with a valid C string; the handle is closed right away.
            unsafe {
                let handle = libc::dlopen(c.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
                if handle.is_null() {
                    false
                } else {
                    libc::dlclose(handle);
                    true
                }
            }
        })
}

#[cfg(not(target_os = "linux"))]
fn appindicator_available() -> bool {
    true
}

/// Id, name and whether it is set now ([`Hub::scene_list`]).
type SceneItem = (String, String, bool);

/// The menu ids of the scenes start with this.
const SCENE: &str = "scene:";

/// What the tray needs to follow the microphone.
pub struct Tray<R: Runtime> {
    icon: TrayIcon<R>,
    mute: CheckMenuItem<R>,
    scenes: Submenu<R>,
    /// Id, name and whether it is set, as in the menu.
    listed: Mutex<Vec<SceneItem>>,
    normal: Image<'static>,
    muted: Image<'static>,
    muted_tooltip: &'static str,
    /// What is on show; `None` before the first look.
    shown: Mutex<Option<Option<bool>>>,
}

/// Shows whether the microphone is muted (`None` without one), when that changed.
pub fn show_mute<R: Runtime>(app: &AppHandle<R>, muted: Option<bool>) {
    let Some(tray) = app.try_state::<Tray<R>>() else { return };
    let mut shown = tray.shown.lock().unwrap();
    if *shown == Some(muted) {
        return;
    }
    *shown = Some(muted);
    let on = muted == Some(true);
    let _ = tray.mute.set_checked(on);
    let _ = tray.mute.set_enabled(muted.is_some());
    let _ = tray.icon.set_icon(Some(if on { tray.muted.clone() } else { tray.normal.clone() }));
    let _ = tray.icon.set_tooltip(Some(if on { tray.muted_tooltip } else { "pd200x-control" }));
}

/// Lists the scenes in the submenu, when they or the one that is set changed.
pub fn show_scenes<R: Runtime>(app: &AppHandle<R>, scenes: Vec<SceneItem>) {
    let Some(tray) = app.try_state::<Tray<R>>() else { return };
    let mut listed = tray.listed.lock().unwrap();
    if *listed == scenes {
        return;
    }
    for item in tray.scenes.items().unwrap_or_default() {
        let _ = tray.scenes.remove(&item);
    }
    for (id, name, set) in &scenes {
        // `&` marks a shortcut letter in a menu; doubled it is itself.
        let name = name.replace('&', "&&");
        if let Ok(item) = CheckMenuItem::with_id(app, format!("{SCENE}{id}"), name, true, *set, None::<&str>) {
            let _ = tray.scenes.append(&item);
        }
    }
    let _ = tray.scenes.set_enabled(!scenes.is_empty());
    *listed = scenes;
}

fn apply_scene<R: Runtime>(app: &AppHandle<R>, id: String) {
    let app = app.clone();
    std::thread::spawn(move || {
        let hub = app.state::<Arc<Hub>>().inner().clone();
        let _ = hub.apply_scene(&id);
        // As with the mute, GTK has moved the check mark by itself.
        if let Some(tray) = app.try_state::<Tray<R>>() {
            tray.listed.lock().unwrap().clear();
        }
        show_scenes(&app, hub.scene_list());
    });
}

/// Mutes or unmutes, off the main thread since it waits for the microphone.
pub fn toggle_mute<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    std::thread::spawn(move || {
        let hub = app.state::<Arc<Hub>>().inner().clone();
        let _ = hub.toggle_mute();
        // GTK has switched the check mark by itself, also when muting failed: show it anew.
        if let Some(tray) = app.try_state::<Tray<R>>() {
            *tray.shown.lock().unwrap() = None;
        }
        show_mute(&app, hub.is_muted());
    });
}

/// The icon with a red bar across it.
fn muted_rgba(rgba: &[u8], width: u32) -> Vec<u8> {
    let width = width.max(1) as usize;
    let height = rgba.len() / 4 / width;
    let size = width.min(height) as f32;
    let mut out = rgba.to_vec();
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        // The distance to the diagonal from the top left to the bottom right.
        let across = (x - y).abs() / std::f32::consts::SQRT_2;
        let inside = [x, y].iter().all(|v| (size * 0.1..=size * 0.9).contains(v));
        if inside && across <= size * 0.045 {
            px.copy_from_slice(&[0xF0, 0x44, 0x44, 0xFF]);
        } else if inside && across <= size * 0.075 {
            // A gap, so the bar stands out from the icon.
            px[3] = 0;
        }
    }
    out
}

/// Creates the tray icon; `false` when the system has no tray library.
pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<bool> {
    if !appindicator_available() {
        return Ok(false);
    }
    let l = labels(&system_locale());
    let mute = CheckMenuItem::with_id(app, "mute", l.mute, false, false, None::<&str>)?;
    let scenes = Submenu::with_id(app, "scenes", l.scenes, false)?;
    let open = MenuItem::with_id(app, "open", l.open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", l.quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&mute, &scenes, &open, &PredefinedMenuItem::separator(app)?, &quit])?;
    let mut tray =
        TrayIconBuilder::with_id("main").tooltip("pd200x-control").menu(&menu).on_menu_event(|app, event| match event
            .id
            .as_ref()
        {
            "mute" => toggle_mute(app),
            "open" => show_window(app),
            "quit" => app.exit(0),
            id => {
                if let Some(id) = id.strip_prefix(SCENE) {
                    apply_scene(app, id.to_string());
                }
            }
        });
    let normal = app.default_window_icon().map_or_else(
        || Image::new_owned(vec![0; 4], 1, 1),
        |i| Image::new_owned(i.rgba().to_vec(), i.width(), i.height()),
    );
    let muted = Image::new_owned(muted_rgba(normal.rgba(), normal.width()), normal.width(), normal.height());
    tray = tray.icon(normal.clone());
    // The tray host on the desktop reads the icon from a file by path; from the
    // Flatpak only this folder has the same path on the host.
    if let Some(dir) = flatpak::shared_runtime_dir_from(|k| std::env::var(k).ok()) {
        tray = tray.temp_dir_path(dir.join("tray-icon"));
    }
    let icon = tray.build(app)?;
    app.manage(Tray {
        icon,
        mute,
        scenes,
        listed: Mutex::new(Vec::new()),
        normal,
        muted,
        muted_tooltip: l.muted,
        shown: Mutex::new(None),
    });
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_follow_the_locale() {
        assert_eq!(labels("de_DE.UTF-8").quit, "Beenden");
        assert_eq!(labels("en_US.UTF-8").quit, "Quit");
        assert_eq!(labels("").open, "Open window");
    }

    #[test]
    fn the_muted_icon_has_a_red_bar() {
        let icon: Vec<u8> = [0x20, 0x80, 0xF0, 0xFF].repeat(32 * 32);
        let muted = muted_rgba(&icon, 32);
        let px = |x: usize, y: usize| &muted[(y * 32 + x) * 4..][..4];
        assert_eq!(px(16, 16), [0xF0, 0x44, 0x44, 0xFF]);
        assert_eq!(px(28, 4), &icon[..4]);
        assert_eq!(muted.len(), icon.len());
    }

    #[test]
    fn hidden_is_asked_by_its_own_argument() {
        assert!(asks_hidden(["pd200x-control", "--hidden"]));
        assert!(!asks_hidden(["pd200x-control"]));
        assert!(asks_toggle_mute(["pd200x-control", "--toggle-mute"]));
        assert!(!asks_toggle_mute(["pd200x-control", "--hidden"]));
        assert!(!asks_hidden(vec!["pd200x-control".to_string(), "--hidden=false".to_string()]));
    }

    #[test]
    fn the_window_stays_closed_only_hidden_with_a_tray() {
        assert!(!shows_window_at_start(true, true));
        assert!(shows_window_at_start(true, false));
        assert!(shows_window_at_start(false, true));
        assert!(shows_window_at_start(false, false));
    }
}
