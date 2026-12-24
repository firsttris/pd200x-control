//! How the desktop starts the app: at login in the tray, and once to toggle the mute, which the
//! user binds to a key in the desktop's settings.

use std::path::{Path, PathBuf};

use pd200x_core::Error;

use super::{CmdError, CmdResult, Hub};

/// The command that starts this app again, for desktop entries and shortcuts.
pub fn command_from(
    var: impl Fn(&str) -> Option<String>,
    flatpak_id: Option<&str>,
    exe: Option<PathBuf>,
) -> Option<String> {
    if let Some(id) = flatpak_id {
        return Some(format!("flatpak run {id}"));
    }
    // An AppImage runs from a temporary mount; its file is in $APPIMAGE.
    let file = var("APPIMAGE").filter(|p| !p.is_empty()).or_else(|| Some(exe?.to_str()?.to_string()))?;
    Some(quoted(&file))
}

/// In double quotes where needed; both the shell and desktop entries read it that way.
fn quoted(path: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-+".contains(c);
    if path.chars().all(plain) {
        return path.to_string();
    }
    let escaped: String =
        path.chars().flat_map(|c| if "\"\\$`".contains(c) { vec!['\\', c] } else { vec![c] }).collect();
    format!("\"{escaped}\"")
}

/// The entry that starts the app hidden at login. In `Exec` a `%` is a field code and a backslash
/// an escape already in the value itself (Desktop Entry Specification).
fn entry(command: &str) -> String {
    let exec = command.replace('\\', "\\\\").replace('%', "%%");
    format!("[Desktop Entry]\nType=Application\nName=pd200x-control\nExec={exec} --hidden\nTerminal=false\n")
}

fn file(config_home: &Path) -> PathBuf {
    config_home.join("autostart/pd200x-control.desktop")
}

impl Hub {
    /// Whether the app starts at login; `None` where it cannot arrange that itself: the Flatpak has
    /// no access to the autostart folder.
    pub(super) fn autostart(&self) -> Option<bool> {
        let home = self.host.config_home.as_deref().filter(|_| !self.host.sandboxed && self.host.command.is_some())?;
        let text = std::fs::read_to_string(file(home)).ok();
        // Desktops switch an entry off with Hidden or their own key instead of deleting it.
        Some(text.is_some_and(|t| !t.contains("Hidden=true") && !t.contains("X-GNOME-Autostart-enabled=false")))
    }

    pub fn set_autostart(&self, on: bool) -> CmdResult<()> {
        let (Some(home), Some(command), false) = (&self.host.config_home, &self.host.command, self.host.sandboxed)
        else {
            return Err(CmdError::other("no autostart from here"));
        };
        let path = file(home);
        if on {
            std::fs::create_dir_all(home.join("autostart")).map_err(Error::from)?;
            std::fs::write(&path, entry(command)).map_err(Error::from)?;
        } else if path.exists() {
            std::fs::remove_file(&path).map_err(Error::from)?;
        }
        Ok(())
    }

    /// What to bind to a key to mute and unmute.
    pub(super) fn mute_command(&self) -> Option<String> {
        self.host.command.as_ref().map(|c| format!("{c} --toggle-mute"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_is_the_file_the_user_started() {
        let exe = || Some(PathBuf::from("/usr/bin/pd200x-control"));
        assert_eq!(command_from(|_| None, None, exe()).unwrap(), "/usr/bin/pd200x-control");
        let appimage = |k: &str| (k == "APPIMAGE").then(|| "/home/u/My Apps/pd200x.AppImage".to_string());
        assert_eq!(command_from(appimage, None, exe()).unwrap(), "\"/home/u/My Apps/pd200x.AppImage\"");
        assert_eq!(command_from(|_| None, Some("io.example.App"), exe()).unwrap(), "flatpak run io.example.App");
        assert_eq!(command_from(|_| None, None, None), None);
    }

    #[test]
    fn special_characters_are_escaped() {
        assert_eq!(quoted("/a$b"), "\"/a\\$b\"");
        assert!(entry("\"/a\\$b 5%\"").contains("Exec=\"/a\\\\$b 5%%\" --hidden\n"));
    }
}
