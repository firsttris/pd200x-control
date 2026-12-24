//! EQ presets and the user's own profiles.

use pd200x_core::changes::tone_changes;
use pd200x_core::model::{Profile, Tone};
use pd200x_core::{maono_preset, presets, Error};

use super::{CmdError, CmdResult, Hub};

impl Hub {
    /// A built-in preset (`flat`, `natural`, …) or the id of an own profile.
    pub fn apply_eq(&self, id: &str) -> CmdResult<()> {
        let eq = match presets::find(id) {
            Some(eq) => eq.to_vec(),
            None => self
                .settings()
                .profiles
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.eq.clone())
                .ok_or_else(|| CmdError::from(Error::InvalidValue(format!("profile {id}"))))?,
        };
        let tone = Tone { source: Some(id.to_string()), eq, ..self.current_tone() };
        self.with_device(|d| d.apply_all(&tone_changes(&tone)))?;
        if let Some((t, _)) = self.onboard.lock().unwrap().as_mut() {
            *t = tone.clone();
        }
        self.change_settings(|s| {
            s.tone = Some(tone);
            Ok(())
        })
    }

    /// Saves the current EQ under `name`.
    pub fn save_profile(&self, name: &str) -> CmdResult<Profile> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::InvalidValue("empty name".into()).into());
        }
        let tone = self.current_tone();
        let id = self.change_settings(|s| {
            let id = unique_id(name, &s.profiles);
            s.profiles.push(Profile { id: id.clone(), name: name.to_string(), eq: tone.eq.clone() });
            s.tone = Some(Tone { source: Some(id.clone()), ..tone.clone() });
            Ok(id)
        })?;
        if let Some((t, _)) = self.onboard.lock().unwrap().as_mut() {
            t.source = Some(id.clone());
        }
        Ok(Profile { id, name: name.to_string(), eq: tone.eq })
    }

    /// Adds the EQ of a MAONO Link file (its `text`) to the own profiles; the microphone keeps its
    /// EQ until the profile is picked. `fallback_name` is for files without a name of their own.
    pub fn import_profile(&self, text: &str, fallback_name: &str) -> CmdResult<Profile> {
        let preset = maono_preset::parse(text)?;
        let name = [preset.name.as_str(), fallback_name.trim(), "MAONO"].into_iter().find(|n| !n.is_empty());
        let name = name.unwrap_or_default().to_string();
        self.change_settings(|s| {
            let profile = Profile { id: unique_id(&name, &s.profiles), name, eq: preset.eq };
            s.profiles.push(profile.clone());
            Ok(profile)
        })
    }

    /// An own profile as a file for MAONO Link and [`Hub::import_profile`]: a name for it and its text.
    pub fn export_profile(&self, id: &str) -> CmdResult<(String, String)> {
        let profile = self.settings().profiles.into_iter().find(|p| p.id == id);
        let profile = profile.ok_or_else(|| CmdError::from(Error::InvalidValue(format!("profile {id}"))))?;
        let file: String = profile.name.chars().map(|c| if c == '/' || c.is_control() { '-' } else { c }).collect();
        // A leading dot would hide the file.
        let file = file.trim_start_matches(|c: char| c == '.' || c.is_whitespace()).trim_end();
        let file = format!("{}.cfg", if file.is_empty() { "EQ" } else { file });
        Ok((file, maono_preset::to_cfg(&profile.name, &profile.eq)))
    }

    pub fn rename_profile(&self, id: &str, name: &str) -> CmdResult<()> {
        let name = name.trim().to_string();
        self.change_settings(|s| {
            let p = s.profiles.iter_mut().find(|p| p.id == id);
            match p {
                Some(p) if !name.is_empty() => {
                    p.name = name;
                    Ok(())
                }
                _ => Err(Error::InvalidValue(format!("profile {id}")).into()),
            }
        })
    }

    pub fn delete_profile(&self, id: &str) -> CmdResult<()> {
        self.change_settings(|s| {
            s.profiles.retain(|p| p.id != id);
            if let Some(t) = s.tone.as_mut().filter(|t| t.source.as_deref() == Some(id)) {
                t.source = None;
            }
            Ok(())
        })?;
        self.detect_source_unless(|source| source != id);
        Ok(())
    }

    /// Takes a deletion back: the profile returns to its place with its id.
    pub fn restore_profile(&self, profile: Profile, index: u32) -> CmdResult<()> {
        self.change_settings(|s| {
            if s.profiles.iter().any(|p| p.id == profile.id) || presets::find(&profile.id).is_some() {
                return Err(Error::InvalidValue(format!("profile {}", profile.id)).into());
            }
            let at = s.profiles.len().min(index as usize);
            s.profiles.insert(at, profile);
            Ok(())
        })?;
        self.detect_source_unless(|_| true);
        Ok(())
    }

    /// Looks again which profile the microphone's EQ is, unless it has a source that `keeps`:
    /// another one may sound the same.
    fn detect_source_unless(&self, keeps: impl Fn(&str) -> bool) {
        if let Some((t, _)) = self.onboard.lock().unwrap().as_mut() {
            if !t.source.as_deref().is_some_and(keeps) {
                t.source = presets::detect(&t.eq, &self.settings());
            }
        }
    }
}

fn unique_id(name: &str, profiles: &[Profile]) -> String {
    presets::unique_id(name, |id| profiles.iter().any(|p| p.id == id))
}
