//! Which register holds which setting on which model. The PD200X map is the one the protocol was
//! captured from (pd200x `src/protocol.rs`); the PD100X follows it (USB capture of MAONO Link, #25).
//! The PD300X answers every query but keeps its settings elsewhere: its map comes from read-only
//! register sweeps before and after using the knob and tap-to-mute (#28), and every setting not
//! mapped there yet is `None`, so it is neither shown nor written.

use serde::Serialize;

use crate::model::MicModel;
use crate::protocol::reg;

/// A setting, or a group of registers that belong together (an EQ band, the ring light).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Mute,
    Gain,
    Monitor,
    Headphone,
    NoiseCancellation,
    Eq,
    Compressor,
    Limiter,
    Lighting,
    Level,
}

/// Registers of the PD300X, from the sweeps in #28.
pub mod pd300x {
    /// 0 = live, 1 = muted (tap-to-mute).
    pub const MUTE: u16 = 0x2025;
    /// 0–100, the knob in gain mode.
    pub const GAIN: u16 = 0x2026;
    /// The live level as a linear amplitude, 0–32767; answered when asked, never sent on its own.
    pub const LEVEL: u16 = 0x2029;
    /// 0–100, the knob in headphone mode.
    pub const HEADPHONE_VOLUME: u16 = 0x202C;
}

/// The register of `setting` on `model`; the first one for a group. `None`: not known on this model.
pub fn register(model: MicModel, setting: Setting) -> Option<u16> {
    match model {
        MicModel::Pd200x | MicModel::Pd100x => Some(match setting {
            Setting::Mute => reg::MUTE,
            Setting::Gain => reg::GAIN,
            Setting::Monitor => reg::MONITOR,
            Setting::Headphone => reg::HEADPHONE_VOLUME,
            Setting::NoiseCancellation => reg::NC_ENABLE,
            Setting::Eq => reg::EQ_BASE,
            Setting::Compressor => reg::COMPRESSOR_ENABLE,
            Setting::Limiter => reg::LIMITER_ENABLE,
            Setting::Lighting => reg::RGB_ENABLE,
            Setting::Level => reg::LEVEL,
        }),
        MicModel::Pd300x => match setting {
            Setting::Mute => Some(pd300x::MUTE),
            Setting::Gain => Some(pd300x::GAIN),
            Setting::Headphone => Some(pd300x::HEADPHONE_VOLUME),
            Setting::Level => Some(pd300x::LEVEL),
            // No monitoring switch was found on the knob; noise cancellation, compressor and
            // limiter are not mapped; the EQ looks like computed biquad coefficients from 0x2098 on.
            // The light registers read 0 and no write was tried.
            _ => None,
        },
    }
}

pub fn supports(model: MicModel, setting: Setting) -> bool {
    register(model, setting).is_some()
}

/// How the model reports its level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelReport {
    /// Sent on its own about 18 times a second, as `2000 + dB × 10` (PD200X, PD100X).
    Pushed { register: u16 },
    /// Only answered when asked, as a linear amplitude 0–32767 (PD300X).
    Polled { register: u16 },
}

pub fn level_report(model: MicModel) -> LevelReport {
    match model {
        MicModel::Pd300x => LevelReport::Polled { register: pd300x::LEVEL },
        MicModel::Pd200x | MicModel::Pd100x => LevelReport::Pushed { register: reg::LEVEL },
    }
}

/// What the app shows for the plugged-in model; a control whose flag is `false` is not known on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Features {
    pub mute: bool,
    pub gain: bool,
    pub monitor: bool,
    pub headphone: bool,
    pub noise_cancellation: bool,
    pub eq: bool,
    /// Compressor and limiter.
    pub dynamics: bool,
    pub lighting: bool,
}

impl Features {
    pub fn of(model: MicModel) -> Features {
        let has = |s| supports(model, s);
        Features {
            mute: has(Setting::Mute),
            gain: has(Setting::Gain),
            monitor: has(Setting::Monitor),
            headphone: has(Setting::Headphone),
            noise_cancellation: has(Setting::NoiseCancellation),
            eq: has(Setting::Eq),
            dynamics: has(Setting::Compressor) && has(Setting::Limiter),
            lighting: has(Setting::Lighting),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pd200x_and_pd100x_share_the_captured_map() {
        for model in [MicModel::Pd200x, MicModel::Pd100x] {
            assert_eq!(register(model, Setting::Mute), Some(0x2022));
            assert_eq!(register(model, Setting::Gain), Some(0x2023));
            assert_eq!(register(model, Setting::Headphone), Some(0x2030));
            assert_eq!(level_report(model), LevelReport::Pushed { register: 0x2034 });
            assert!(Features::of(model).eq);
        }
    }

    #[test]
    fn the_pd300x_has_only_what_its_sweeps_showed() {
        let m = MicModel::Pd300x;
        assert_eq!(register(m, Setting::Mute), Some(0x2025));
        assert_eq!(register(m, Setting::Gain), Some(0x2026));
        assert_eq!(register(m, Setting::Headphone), Some(0x202C));
        assert_eq!(level_report(m), LevelReport::Polled { register: 0x2029 });
        let f = Features::of(m);
        assert!(f.mute && f.gain && f.headphone);
        assert!(!f.monitor && !f.noise_cancellation && !f.eq && !f.dynamics && !f.lighting);
    }
}
