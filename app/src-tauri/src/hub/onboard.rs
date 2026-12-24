//! EQ, dynamics and light as the microphone has them: read when it connects, kept up to date by
//! every change, and saved for "send again when plugged in".

use std::sync::atomic::Ordering;

use pd200x_core::changes::{lighting_changes, tone_changes};
use pd200x_core::model::{Lighting, Settings, Tone, EQ_BANDS};
use pd200x_core::registers::Features;
use pd200x_core::{presets, Change, Device};

use super::{CmdResult, Hub};

impl Hub {
    /// Applies a change and remembers what the device cannot report.
    pub fn apply(&self, change: Change) -> CmdResult<()> {
        if !is_remembered(&change) {
            return self.with_device(|d| d.apply(&change));
        }
        // Saved is the whole tone or light: the rest has to be what the CLI may just have set.
        self.follow_settings();
        self.with_device(|d| d.apply(&change))?;
        let onboard = self.onboard.lock().unwrap().as_mut().map(|(tone, lighting)| {
            remember(tone, lighting, &change);
            (tone.clone(), *lighting)
        });
        self.change_settings(|s| {
            save_change(s, onboard.as_ref(), &change);
            Ok(())
        })
    }

    /// The tone as it is now: on the device, else as saved, else the default.
    pub(super) fn current_tone(&self) -> Tone {
        self.follow_settings();
        let onboard = self.onboard.lock().unwrap().as_ref().map(|(t, _)| t.clone());
        onboard.or_else(|| self.settings().tone).unwrap_or_default()
    }

    /// Reads tone and light from the open microphone again when the CLI changed something, or when
    /// that failed before.
    pub(super) fn follow_settings(&self) {
        self.reload_settings();
        let Ok(device) = self.current() else { return };
        // The lock is held while reading, so a change made meanwhile is remembered after it, and
        // nobody who sees `outdated` cleared gets the old values.
        let mut onboard = self.onboard.lock().unwrap();
        let changed = self.outdated.swap(false, Ordering::SeqCst);
        let missing = Features::of(device.model()).eq && onboard.is_none();
        if changed || missing {
            if let Some(read) = read_onboard(&device, &self.settings()) {
                *onboard = Some(read);
            }
        }
    }
}

/// `None` where the model's registers are not known, or it did not answer.
pub(super) fn read_onboard(device: &Device, settings: &Settings) -> Option<(Tone, Lighting)> {
    let mut tone = device.read_tone().ok()?;
    tone.source = presets::detect(&tone.eq, settings);
    let lighting = device.read_lighting(settings.lighting.is_some_and(|l| l.linkage)).ok()?;
    Some((tone, lighting))
}

/// Tone and lighting as saved, as device changes.
pub(super) fn saved_changes(s: &Settings) -> Vec<Change> {
    let tone = s.tone.iter().flat_map(tone_changes);
    let lighting = s.lighting.iter().flat_map(lighting_changes);
    tone.chain(lighting).collect()
}

fn is_tone(change: &Change) -> bool {
    matches!(change, Change::EqBand { .. } | Change::Compressor(_) | Change::Limiter(_))
}

fn is_lighting(change: &Change) -> bool {
    matches!(change, Change::RgbEnabled(_) | Change::RgbBrightness(_) | Change::RgbColor(_) | Change::Linkage(_))
}

fn is_remembered(change: &Change) -> bool {
    is_tone(change) || is_lighting(change)
}

/// Saves the whole tone or light the change belongs to as the microphone has it. Filling the rest
/// with defaults would send a flat EQ the next time the saved sound is restored.
pub(super) fn save_change(s: &mut Settings, onboard: Option<&(Tone, Lighting)>, change: &Change) {
    match onboard {
        Some((tone, _)) if is_tone(change) => s.tone = Some(tone.clone()),
        Some((_, lighting)) if is_lighting(change) => s.lighting = Some(*lighting),
        Some(_) => {}
        None => {
            // Not read from the microphone: only what was saved before can be kept up to date.
            let (mut tone, mut lighting) = (s.tone.clone().unwrap_or_default(), s.lighting.unwrap_or_default());
            remember(&mut tone, &mut lighting, change);
            s.tone = s.tone.take().map(|_| tone);
            s.lighting = s.lighting.map(|_| lighting);
        }
    }
}

/// Keeps tone and lighting up to date with a change.
fn remember(tone: &mut Tone, lighting: &mut Lighting, change: &Change) {
    match *change {
        Change::EqBand { index, band } => {
            tone.eq.resize(EQ_BANDS, band);
            tone.eq[usize::from(index)] = band.clamped();
            tone.source = None;
        }
        Change::Compressor(d) => tone.compressor = d,
        Change::Limiter(d) => tone.limiter = d,
        Change::RgbEnabled(on) => lighting.enabled = on,
        Change::RgbBrightness(v) => lighting.brightness = v,
        Change::RgbColor(c) => lighting.color = c,
        Change::Linkage(on) => lighting.linkage = on,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pd200x_core::model::{Dynamics, RgbColor};

    #[test]
    fn a_change_saves_the_tone_as_the_microphone_has_it() {
        let onboard = (Tone { eq: presets::NATURAL.to_vec(), ..Tone::default() }, Lighting::default());
        let mut s = Settings::default();
        save_change(&mut s, Some(&onboard), &Change::Compressor(onboard.0.compressor));
        assert_eq!(s.tone.unwrap().eq, presets::NATURAL.to_vec());
        assert_eq!(s.lighting, None);
    }

    #[test]
    fn without_a_read_only_what_was_saved_follows() {
        let mut s = Settings { tone: Some(Tone::default()), ..Settings::default() };
        save_change(&mut s, None, &Change::RgbColor(RgbColor::Blue));
        save_change(&mut s, None, &Change::Compressor(Dynamics { enabled: true, threshold_db: -9.0 }));
        let band = presets::NATURAL[2];
        save_change(&mut s, None, &Change::EqBand { index: 2, band });
        save_change(&mut s, None, &Change::Gain(10));
        assert_eq!(s.lighting, None);
        let tone = s.tone.unwrap();
        assert_eq!(tone.compressor.threshold_db, -9.0);
        assert_eq!((tone.eq[2], tone.source), (band, None));
    }
}
