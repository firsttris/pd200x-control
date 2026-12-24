//! Scenes: gain, noise cancellation, sound, light and system volume saved and switched together.

use pd200x_core::changes::supported_on;
use pd200x_core::model::{LiveState, Scene, Settings, Tone};
use pd200x_core::{presets, scenes, Change, Device, Error};

use super::{CmdResult, Hub};

fn unknown(id: &str) -> Error {
    Error::InvalidValue(format!("scene {id}"))
}

impl Hub {
    fn scene_now(&self, name: &str, live: &LiveState) -> Scene {
        let (tone, lighting) = self.onboard.lock().unwrap().clone().unzip();
        let boost_db = self.source.lock().unwrap().map(|s| s.volume_db);
        scenes::capture(name, live, tone, lighting, boost_db)
    }

    /// Saves what is set now; a scene of the same name is replaced.
    pub fn save_scene(&self, name: &str) -> CmdResult<Scene> {
        if name.trim().is_empty() {
            return Err(Error::InvalidValue("empty name".into()).into());
        }
        self.follow_settings();
        let scene = self.scene_now(name, &self.with_device(Device::read_live)?);
        self.change_settings(|s| Ok(scenes::save(&mut s.scenes, scene)))
    }

    pub fn apply_scene(&self, id: &str) -> CmdResult<()> {
        let settings = self.settings();
        let scene = settings.scenes.iter().find(|s| s.id == id).cloned().ok_or_else(|| unknown(id))?;
        self.with_device(|d| {
            let changes: Vec<Change> =
                scenes::changes(&scene).into_iter().filter(|c| supported_on(c, d.model())).collect();
            d.apply_all(&changes)
        })?;
        // The profile the EQ came from may be gone by now.
        let tone = scene.tone.map(|tone| {
            let known = Settings { tone: Some(tone.clone()), ..settings };
            Tone { source: presets::detect(&tone.eq, &known), ..tone }
        });
        if let Some((t, l)) = self.onboard.lock().unwrap().as_mut() {
            *t = tone.clone().unwrap_or_else(|| t.clone());
            *l = scene.lighting.unwrap_or(*l);
        }
        self.change_settings(|s| {
            s.tone = tone.or(s.tone.take());
            s.lighting = scene.lighting.or(s.lighting);
            Ok(())
        })?;
        if scene.boost_db.is_some() {
            // With the window hidden nobody reads it: the microphone may have come later.
            self.refresh_source();
        }
        let has_source = self.source.lock().unwrap().is_some();
        match scene.boost_db.filter(|_| has_source) {
            Some(db) => self.set_boost(db),
            None => Ok(()),
        }
    }

    pub fn delete_scene(&self, id: &str) -> CmdResult<()> {
        self.change_settings(|s| {
            s.scenes.retain(|scene| scene.id != id);
            Ok(())
        })
    }

    /// Takes a deletion back.
    pub fn restore_scene(&self, scene: Scene, index: u32) -> CmdResult<()> {
        self.change_settings(|s| {
            if s.scenes.iter().any(|other| other.id == scene.id) {
                return Err(unknown(&scene.id).into());
            }
            let at = s.scenes.len().min(index as usize);
            s.scenes.insert(at, scene);
            Ok(())
        })
    }

    /// The scene that is set now, if any.
    pub(super) fn active_scene(&self, live: &LiveState) -> Option<String> {
        let saved = self.settings().scenes;
        scenes::active(&saved, &self.scene_now("", live)).map(|s| s.id.clone())
    }

    /// Id, name and whether it is set now, for the tray.
    pub fn scene_list(&self) -> Vec<(String, String, bool)> {
        let saved = self.settings().scenes;
        if saved.is_empty() {
            return Vec::new();
        }
        let active = self.with_device(Device::read_live).ok().and_then(|live| self.active_scene(&live));
        saved.into_iter().map(|s| (s.id.clone(), s.name, active.as_ref() == Some(&s.id))).collect()
    }
}
