//! "Save as": GTK's dialog of the desktop, in the Flatpak the one of the portal, which lets the app
//! write that one file and nothing else.

use std::cell::RefCell;
use std::sync::mpsc;

use gtk::prelude::*;
use pd200x_core::Error;

use crate::hub::CmdResult;

fn failed(e: impl std::fmt::Display) -> Error {
    Error::Io(std::io::Error::other(e.to_string()))
}

/// Asks for a place and writes `text` there; `false` when cancelled. Blocks: not for the main thread.
pub fn save(window: &tauri::WebviewWindow, file: &str, text: &str) -> CmdResult<bool> {
    let (answer, chosen) = mpsc::channel();
    let (parent, name) = (window.clone(), file.to_string());
    window
        .run_on_main_thread(move || {
            let parent = parent.gtk_window().ok();
            let action = gtk::FileChooserAction::Save;
            // Without labels GTK uses its own, in the desktop's language.
            let dialog = gtk::FileChooserNative::new(None, parent.as_ref(), action, None, None);
            dialog.set_current_name(&name);
            dialog.set_do_overwrite_confirmation(true);
            // GTK does not hold on to a native dialog: its own handler does, until the answer.
            let kept = RefCell::new(Some(dialog.clone()));
            dialog.connect_response(move |dialog, response| {
                let path = (response == gtk::ResponseType::Accept).then(|| dialog.filename()).flatten();
                let _ = answer.send(path);
                dialog.destroy();
                kept.take();
            });
            dialog.show();
        })
        .map_err(failed)?;
    match chosen.recv().map_err(failed)? {
        Some(path) => std::fs::write(path, text).map(|()| true).map_err(|e| Error::from(e).into()),
        None => Ok(false),
    }
}
