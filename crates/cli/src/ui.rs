//! Text output of the CLI, kept pure so it can be tested.

use pd200x_core::calibrate::Proposal;
use pd200x_core::level::{Level, FLOOR_DB};
use pd200x_core::model::{LiveState, Settings};
use pd200x_core::pipewire::{self, Source};
use pd200x_core::registers::Features;

/// The plugged-in microphone, for [`status`].
pub struct Connected<'a> {
    pub model: &'static str,
    pub features: Features,
    pub live: &'a LiveState,
}

fn on(b: bool) -> &'static str {
    if b {
        "on"
    } else {
        "off"
    }
}

/// A meter like `[#########-------|----]  -18.0 dB` with the peak as `|`.
pub fn meter(level: &Level, width: usize) -> String {
    let pos = |db: f32| (((db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0) * width as f32).round() as usize;
    let filled = pos(level.current_db);
    let peak = pos(level.peak_db).min(width.saturating_sub(1));
    let bar: String = (0..width)
        .map(|i| {
            if i < filled {
                '#'
            } else if i == peak && level.peak_db > FLOOR_DB {
                '|'
            } else {
                '-'
            }
        })
        .collect();
    let clip = if level.clipping { "  CLIP" } else { "" };
    format!("[{bar}] {:>6.1} dB  peak {:>6.1} dB{clip}", level.current_db, level.peak_db)
}

/// `value` where the model is known to have it, else that it is not known yet.
fn known(has: bool, value: String) -> String {
    if has {
        value
    } else {
        UNKNOWN.to_string()
    }
}

const UNKNOWN: &str = "unknown on this model";

/// The system volume: `+14.6 dB (PipeWire)`, `off`, or how far an app turned it down.
pub fn volume(source: &Source) -> String {
    let percent = (pipewire::db_to_volume(source.volume_db) * 100.0).round();
    let volume = match source.volume_db {
        db if db > 0.0 => format!("+{db:.1} dB (PipeWire)"),
        db if db < 0.0 => format!("turned down to {percent:.0} % ({db:.1} dB)"),
        _ => "off".to_string(),
    };
    format!("{volume}{}", if source.muted { ", muted in the system" } else { "" })
}

pub fn status(device: Option<&Connected>, source: Option<&Source>, settings: &Settings) -> String {
    let mut out = Vec::new();
    match device {
        Some(Connected { model, features: f, live: s }) => {
            out.push(format!("{model}  connected"));
            out.push(format!("  Mute          {}", known(f.mute, on(s.mute).into())));
            out.push(format!("  Gain          {}", known(f.gain, format!("{} / 100", s.gain))));
            out.push(format!("  Monitor       {}", known(f.monitor, on(s.monitor).into())));
            out.push(format!("  Headphone     {}", known(f.headphone, format!("{} / 100", s.headphone))));
            out.push(format!(
                "  Noise cancel  {}",
                known(f.noise_cancellation, format!("{} (strength {} / 40)", on(s.noise_cancellation), s.nc_strength))
            ));
        }
        None => out.push("PD200X  not connected".to_string()),
    }
    let features = device.map(|d| d.features);
    out.push(match source {
        Some(source) => format!("  Boost         {}", volume(source)),
        None => "  Boost         unavailable (no PipeWire source)".to_string(),
    });
    out.push(match &settings.tone {
        _ if features.is_some_and(|f| !f.eq) => format!("  Tone          {UNKNOWN}"),
        Some(t) => format!(
            "  Tone          {}, compressor {}, limiter {}",
            t.source.as_deref().unwrap_or("custom EQ"),
            dynamics(t.compressor.enabled, t.compressor.threshold_db),
            dynamics(t.limiter.enabled, t.limiter.threshold_db),
        ),
        None => "  Tone          not set in the app".to_string(),
    });
    out.push(match &settings.lighting {
        _ if features.is_some_and(|f| !f.lighting) => format!("  Light         {UNKNOWN}"),
        Some(l) if l.enabled => format!(
            "  Light         {}, {} %{}",
            format!("{:?}", l.color).to_lowercase(),
            l.brightness,
            if l.linkage { ", off while muted" } else { "" }
        ),
        Some(_) => "  Light         off".to_string(),
        None => "  Light         not set in the app".to_string(),
    });
    out.join("\n")
}

fn dynamics(enabled: bool, db: f32) -> String {
    if enabled {
        format!("{db:.0} dB")
    } else {
        "off".into()
    }
}

pub fn proposal(p: &Proposal) -> String {
    format!(
        "Speech peaks at {:.1} dB.\nProposal: gain {} / 100, boost +{:.1} dB → peaks at about {:.1} dB.",
        p.measured_peak_db, p.gain, p.boost_db, p.expected_peak_db
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use pd200x_core::model::{Lighting, MicModel, RgbColor, Tone};

    #[test]
    fn meter_shows_level_and_peak() {
        let l = Level { current_db: -30.0, peak_db: -12.0, clipping: false };
        assert_eq!(meter(&l, 10), "[#####---|-]  -30.0 dB  peak  -12.0 dB");
        let silent = meter(&Level::SILENT, 4);
        assert!(silent.starts_with("[----]"));
        assert!(meter(&Level { current_db: 0.0, peak_db: 0.0, clipping: true }, 4).ends_with("CLIP"));
    }

    fn source(volume_db: f32, muted: bool) -> Source {
        Source { id: 105, volume_db, muted, failed: false }
    }

    #[test]
    fn volume_below_100_percent_and_muted_is_named() {
        assert_eq!(volume(&source(0.0, false)), "off");
        assert_eq!(volume(&source(-31.4, true)), "turned down to 30 % (-31.4 dB), muted in the system");
    }

    #[test]
    fn status_lists_everything() {
        let live = LiveState {
            mute: false,
            gain: 100,
            monitor: true,
            headphone: 41,
            noise_cancellation: false,
            nc_strength: 34,
        };
        let settings = Settings {
            tone: Some(Tone::default()),
            lighting: Some(Lighting { color: RgbColor::Cyan, brightness: 62, enabled: true, linkage: true }),
            ..Settings::default()
        };
        let pd200x = Connected { model: "PD200X", features: Features::of(MicModel::Pd200x), live: &live };
        let text = status(Some(&pd200x), Some(&source(14.6, false)), &settings);
        assert!(text.contains("PD200X  connected"));
        assert!(text.contains("Gain          100 / 100"));
        assert!(text.contains("Boost         +14.6 dB"));
        assert!(text.contains("Tone          flat, compressor off, limiter off"));
        assert!(text.contains("Light         cyan, 62 %, off while muted"));
    }

    #[test]
    fn status_of_a_pd300x_says_what_is_not_known() {
        let live = LiveState {
            mute: true,
            gain: 45,
            monitor: false,
            headphone: 66,
            noise_cancellation: false,
            nc_strength: 0,
        };
        let pd300x = Connected { model: "PD300X", features: Features::of(MicModel::Pd300x), live: &live };
        let settings = Settings { tone: Some(Tone::default()), ..Settings::default() };
        let text = status(Some(&pd300x), None, &settings);
        assert!(text.contains("PD300X  connected"));
        assert!(text.contains("Mute          on"));
        assert!(text.contains("Gain          45 / 100"));
        assert!(text.contains("Headphone     66 / 100"));
        assert!(text.contains("Monitor       unknown on this model"));
        assert!(text.contains("Noise cancel  unknown on this model"));
        assert!(text.contains("Tone          unknown on this model"));
        assert!(text.contains("Light         unknown on this model"));
    }

    #[test]
    fn status_without_device_and_pipewire() {
        let text = status(None, None, &Settings::default());
        assert!(text.contains("not connected"));
        assert!(text.contains("unavailable"));
        assert!(text.contains("not set in the app"));
    }
}
