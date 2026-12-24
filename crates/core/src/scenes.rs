//! Scenes: what is set on the microphone and its system volume, saved together and sent together.
//! Pure; the app and the CLI read and send.

use crate::changes::{lighting_changes, tone_changes};
use crate::model::{Dynamics, Lighting, LiveState, Scene, Tone};
use crate::{pipewire, presets, Change};

/// What is set now, as a scene without an id. A system volume above what this app sets (another
/// program did) becomes its maximum, or the scene could not be applied.
pub fn capture(
    name: &str,
    live: &LiveState,
    tone: Option<Tone>,
    lighting: Option<Lighting>,
    boost_db: Option<f32>,
) -> Scene {
    Scene {
        id: String::new(),
        name: name.trim().to_string(),
        gain: live.gain,
        noise_cancellation: live.noise_cancellation,
        nc_strength: live.nc_strength,
        boost_db: boost_db.map(|db| db.min(pipewire::MAX_BOOST_DB)),
        tone,
        lighting,
    }
}

/// Everything a scene sets on the microphone; the system volume is not among it. Mute, monitoring
/// and the headphones stay as they are.
pub fn changes(scene: &Scene) -> Vec<Change> {
    let mut out = vec![
        Change::Gain(scene.gain),
        Change::NoiseCancellation(scene.noise_cancellation),
        Change::NcStrength(scene.nc_strength),
    ];
    out.extend(scene.tone.iter().flat_map(tone_changes));
    out.extend(scene.lighting.iter().flat_map(lighting_changes));
    out
}

/// Saves `scene`: one with the same name is replaced and keeps its place, else it is added.
pub fn save(scenes: &mut Vec<Scene>, scene: Scene) -> Scene {
    if let Some(old) = scenes.iter_mut().find(|s| s.name.to_lowercase() == scene.name.to_lowercase()) {
        *old = Scene { id: old.id.clone(), ..scene };
        return old.clone();
    }
    let id = presets::unique_id(&scene.name, |id| scenes.iter().any(|s| s.id == id));
    let scene = Scene { id, ..scene };
    scenes.push(scene.clone());
    scene
}

/// The scene that sets what `now` has, if any.
pub fn active<'a>(scenes: &'a [Scene], now: &Scene) -> Option<&'a Scene> {
    scenes.iter().find(|s| same(s, now))
}

/// Two scenes set the same: what is switched off does not count, nor what one of them lacks.
fn same(a: &Scene, b: &Scene) -> bool {
    a.gain == b.gain
        && a.noise_cancellation == b.noise_cancellation
        && (!a.noise_cancellation || a.nc_strength == b.nc_strength)
        && both(a.boost_db, b.boost_db, |a, b| (a - b).abs() < 0.2)
        && both(a.tone.as_ref(), b.tone.as_ref(), same_tone)
        && both(a.lighting, b.lighting, same_lighting)
}

fn both<T>(a: Option<T>, b: Option<T>, same: impl Fn(T, T) -> bool) -> bool {
    a.zip(b).is_none_or(|(a, b)| same(a, b))
}

fn same_tone(a: &Tone, b: &Tone) -> bool {
    let dynamics = |a: Dynamics, b: Dynamics| {
        a.enabled == b.enabled && (!a.enabled || (a.threshold_db - b.threshold_db).abs() < 0.05)
    };
    presets::same_eq(&a.eq, &b.eq) && dynamics(a.compressor, b.compressor) && dynamics(a.limiter, b.limiter)
}

fn same_lighting(a: Lighting, b: Lighting) -> bool {
    a == b || (!a.enabled && !b.enabled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RgbColor;
    use crate::sim::Simulator;
    use crate::Device;

    fn scene(name: &str) -> Scene {
        let live = LiveState {
            mute: false,
            gain: 80,
            monitor: false,
            headphone: 50,
            noise_cancellation: true,
            nc_strength: 12,
        };
        let tone = Tone { eq: presets::NATURAL.to_vec(), source: Some("natural".into()), ..Tone::default() };
        let light = Lighting { color: RgbColor::Red, ..Lighting::default() };
        capture(name, &live, Some(tone), Some(light), Some(12.0))
    }

    #[test]
    fn what_is_sent_reads_back_as_the_same_scene() {
        let device = Device::new(Box::new(Simulator::new()));
        let meeting = scene("Meeting");
        device.apply_all(&changes(&meeting)).unwrap();
        let now = |boost| {
            let live = device.read_live().unwrap();
            capture("", &live, device.read_tone().ok(), device.read_lighting(false).ok(), Some(boost))
        };
        let scenes = [Scene { gain: 10, ..scene("Other") }, meeting.clone()];
        assert_eq!(active(&scenes, &now(12.04)).map(|s| s.name.as_str()), Some("Meeting"));
        assert_eq!(active(&scenes, &now(0.0)), None);
        device.apply(&Change::RgbBrightness(5)).unwrap();
        assert_eq!(active(&scenes, &now(12.0)), None);
    }

    #[test]
    fn what_is_off_or_unknown_does_not_count() {
        let a = Scene { noise_cancellation: false, boost_db: None, ..scene("A") };
        let mut b = Scene { nc_strength: 40, boost_db: Some(3.0), lighting: None, ..a.clone() };
        b.tone.as_mut().unwrap().compressor.threshold_db = -33.0;
        assert!(same(&a, &b));
        b.tone.as_mut().unwrap().compressor.enabled = true;
        assert!(!same(&a, &b));
    }

    #[test]
    fn the_same_name_replaces() {
        let mut scenes = Vec::new();
        assert_eq!(save(&mut scenes, scene(" Meeting ")).id, "meeting");
        save(&mut scenes, scene("Meeting!"));
        let again = save(&mut scenes, Scene { gain: 33, ..scene("MEETING") });
        assert_eq!((again.id.as_str(), again.gain), ("meeting", 33));
        assert_eq!(scenes.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["meeting", "meeting-2"]);
        assert_eq!(scenes[0].gain, 33);
    }
}
