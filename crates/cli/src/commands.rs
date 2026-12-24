//! The subcommands. Each opens what it needs: the microphone, PipeWire, the
//! settings (shared with the app, so both show the same tone and lighting).

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use pd200x_core::changes::{lighting_changes, supported_on, tone_changes};
use pd200x_core::model::{Dynamics, Lighting, RgbColor, Settings, Tone, COMPRESSOR_MIN_DB, LIMITER_MIN_DB};
use pd200x_core::pipewire::{self, SystemRunner};
use pd200x_core::registers::{self, Features, Setting};
use pd200x_core::{calibrate, flatpak, presets, sim, store, Change, Device};

use crate::{scene, ui, Cmd, Toggle};

/// `PD200X_SIMULATOR=1` (or `=pd300x`) uses a simulated microphone (tests, trying without hardware).
pub fn open_device() -> Result<Device> {
    if let Some((sim, model)) = sim::Simulator::from_env() {
        return Ok(Device::with_model(Box::new(sim), model));
    }
    Ok(Device::open_system()?)
}

pub fn config_dir() -> Result<PathBuf> {
    store::system_config_dir().context("neither XDG_CONFIG_HOME nor HOME is set")
}

pub fn update_settings(f: impl FnOnce(&mut Settings)) -> Result<()> {
    store::update(&config_dir()?, |s| {
        f(s);
        Ok::<_, pd200x_core::Error>(())
    })?;
    Ok(())
}

/// For switching the boost on again; as in the app, 0 is off and not remembered.
pub fn remember_boost(db: f32) -> Result<()> {
    if db > 0.0 {
        update_settings(|s| s.boost_db = db)?;
    }
    Ok(())
}

/// Fails before anything is saved when the model is not known to have `setting`.
fn require(device: &Device, setting: Setting) -> Result<()> {
    if !registers::supports(device.model(), setting) {
        bail!("not supported yet on the {}: {setting:?}", device.model().name());
    }
    Ok(())
}

/// Changes EQ, compressor or limiter, starting from what the microphone has, and saves the result.
/// Sent before it is saved: the app reads the microphone again when the file changes.
fn apply_and_save_tone(device: &Device, change: impl FnOnce(&mut Tone)) -> Result<()> {
    require(device, Setting::Eq)?;
    require(device, Setting::Compressor)?;
    let mut tone = device.read_tone()?;
    tone.source = presets::detect(&tone.eq, &store::load(&config_dir()?)?);
    change(&mut tone);
    device.apply_all(&tone_changes(&tone))?;
    update_settings(|s| s.tone = Some(tone))
}

/// Like [`apply_and_save_tone`] for the ring light.
fn apply_and_save_light(device: &Device, change: impl FnOnce(&mut Lighting)) -> Result<()> {
    require(device, Setting::Lighting)?;
    let linkage = store::load(&config_dir()?)?.lighting.is_some_and(|l| l.linkage);
    let mut light = device.read_lighting(linkage)?;
    change(&mut light);
    device.apply_all(&lighting_changes(&light))?;
    update_settings(|s| s.lighting = Some(light))
}

/// `off` (`None`) or a threshold in dB.
fn parse_threshold(value: &str, min_db: f32) -> Result<Option<f32>> {
    if value == "off" {
        return Ok(None);
    }
    let db: f32 = value.parse().map_err(|_| anyhow!("expected `off` or a threshold in dB, got `{value}`"))?;
    if !(min_db..=0.0).contains(&db) {
        bail!("the threshold must be between {min_db} and 0 dB");
    }
    Ok(Some(db))
}

/// Switching off keeps the threshold for the next time.
fn with_threshold(now: Dynamics, threshold: Option<f32>) -> Dynamics {
    Dynamics { enabled: threshold.is_some(), threshold_db: threshold.unwrap_or(now.threshold_db) }
}

fn parse_color(name: &str) -> Option<RgbColor> {
    RgbColor::ALL.into_iter().find(|c| format!("{c:?}").eq_ignore_ascii_case(name))
}

fn light(device: &Device, args: &[String]) -> Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["on"] => apply_and_save_light(device, |l| l.enabled = true),
        ["off"] => apply_and_save_light(device, |l| l.enabled = false),
        ["brightness", v] => {
            let v: u8 = v.parse().ok().filter(|v| *v <= 100).context("brightness is 0–100")?;
            apply_and_save_light(device, |l| l.brightness = v)
        }
        ["linkage", v] => {
            let on = match *v {
                "on" => true,
                "off" => false,
                _ => bail!("linkage takes `on` or `off`"),
            };
            apply_and_save_light(device, |l| l.linkage = on)
        }
        [name] if parse_color(name).is_some() => {
            let c = parse_color(name).expect("checked");
            apply_and_save_light(device, |l| {
                l.color = c;
                l.enabled = true;
            })
        }
        _ => bail!(
            "usage: pd200x light on|off|<colour>|brightness <0–100>|linkage on|off\ncolours: white, red, orange, yellow, green, cyan, blue, purple, rainbow"
        ),
    }
}

fn eq(device: &Device, name: &str) -> Result<()> {
    let settings = store::load(&config_dir()?)?;
    if name == "list" {
        println!("Presets: {}", presets::ALL.map(|(id, _)| id).join(", "));
        if !settings.profiles.is_empty() {
            let names: Vec<_> = settings.profiles.iter().map(|p| p.name.as_str()).collect();
            println!("Profiles: {}", names.join(", "));
        }
        return Ok(());
    }
    let (source, bands) = if let Some(eq) = presets::find(name) {
        (name.to_string(), eq.to_vec())
    } else if let Some(p) = settings.profiles.iter().find(|p| p.name.eq_ignore_ascii_case(name) || p.id == name) {
        (p.id.clone(), p.eq.clone())
    } else {
        bail!("no preset or profile `{name}`; see `pd200x eq list`");
    };
    apply_and_save_tone(device, |t| {
        t.source = Some(source);
        t.eq = bands;
    })
}

fn level(device: &Device, seconds: u64) -> Result<()> {
    let end = Instant::now() + Duration::from_secs(seconds);
    let mut out = std::io::stdout();
    while Instant::now() < end {
        write!(out, "\r{}", ui::meter(&device.level(), 40))?;
        out.flush()?;
        std::thread::sleep(Duration::from_millis(60));
    }
    writeln!(out)?;
    Ok(())
}

fn boost(value: Option<&str>) -> Result<()> {
    match value {
        None => println!("Boost: {}", ui::volume(&pipewire::source(&SystemRunner)?)),
        Some("off") => pipewire::set_volume(&SystemRunner, 0.0)?,
        Some(v) => {
            let db: f32 = v.trim_start_matches('+').parse().map_err(|_| anyhow!("expected dB or `off`, got `{v}`"))?;
            pipewire::set_volume(&SystemRunner, db)?;
            remember_boost(db)?;
        }
    }
    Ok(())
}

fn calibrate_cmd(device: &Device, seconds: u64, apply: bool) -> Result<()> {
    let live = device.read_live()?;
    let boost = pipewire::source(&SystemRunner).map_or(0.0, |s| s.volume_db);
    println!("Speak normally into the microphone for {seconds} seconds …");
    let values = device.capture(Duration::from_secs(seconds))?;
    let p = calibrate::propose(&values, live.gain, boost)?;
    println!("{}", ui::proposal(&p));
    if apply {
        device.apply(&Change::Gain(p.gain))?;
        pipewire::set_volume(&SystemRunner, p.boost_db)?;
        remember_boost(p.boost_db)?;
        println!("Applied.");
    } else {
        println!("Run with --apply to use it.");
    }
    Ok(())
}

fn restore(device: &Device) -> Result<()> {
    let s = store::load(&config_dir()?)?;
    let mut changes = Vec::new();
    if let Some(t) = &s.tone {
        changes.extend(tone_changes(t));
    }
    if let Some(l) = &s.lighting {
        changes.extend(lighting_changes(l));
    }
    changes.retain(|c| supported_on(c, device.model()));
    if changes.is_empty() {
        println!("Nothing saved yet.");
        return Ok(());
    }
    device.apply_all(&changes)?;
    println!("Restored tone and lighting.");
    Ok(())
}

pub fn run(cmd: Cmd) -> Result<()> {
    match cmd {
        Cmd::Status { json } => {
            let device = open_device();
            let live = device.as_ref().ok().map(|d| d.read_live()).transpose()?;
            let source = pipewire::source(&SystemRunner).ok();
            let mut settings = store::load(&config_dir()?)?;
            // Show what the microphone has, not only what was saved.
            if let Ok(d) = &device {
                let features = Features::of(d.model());
                if features.eq && features.dynamics {
                    let mut tone = d.read_tone()?;
                    tone.source = presets::detect(&tone.eq, &settings);
                    settings.tone = Some(tone);
                }
                if features.lighting {
                    let linkage = settings.lighting.is_some_and(|l| l.linkage);
                    settings.lighting = Some(d.read_lighting(linkage)?);
                }
            }
            let model = device.as_ref().ok().map(|d| d.model());
            if json {
                let v = serde_json::json!({
                    "model": model.map(|m| m.name()),
                    "features": model.map(Features::of),
                    "live": live,
                    "boostDb": source.map(|s| s.volume_db),
                    "sourceMuted": source.map(|s| s.muted),
                    "settings": settings,
                });
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                let connected = model.zip(live.as_ref()).map(|(m, live)| ui::Connected {
                    model: m.name(),
                    features: Features::of(m),
                    live,
                });
                println!("{}", ui::status(connected.as_ref(), source.as_ref(), &settings));
            }
            Ok(())
        }
        Cmd::Boost { value } => boost(value.as_deref()),
        Cmd::Scene { args } => scene::run(&args),
        Cmd::Protect { state } => {
            let home = pipewire::system_config_home().context("neither XDG_CONFIG_HOME nor HOME is set")?;
            match state {
                None => println!("Protected from apps: {}", if pipewire::is_protected(&home) { "on" } else { "off" }),
                Some(s) => {
                    let sandboxed = flatpak::is_sandboxed();
                    pipewire::set_protected(&SystemRunner, &home, s.is_on(), !sandboxed)?;
                    if sandboxed {
                        println!("Applies after `{}` on the host, or the next login.", pipewire::RESTART_COMMAND);
                    }
                }
            }
            Ok(())
        }
        cmd => {
            let d = open_device()?;
            match cmd {
                Cmd::Level { seconds } => level(&d, seconds),
                Cmd::Gain { value } => Ok(d.apply(&Change::Gain(value))?),
                Cmd::Mute { state } => {
                    let on = match state {
                        Toggle::On => true,
                        Toggle::Off => false,
                        Toggle::Toggle => !d.read_live()?.mute,
                    };
                    Ok(d.apply(&Change::Mute(on))?)
                }
                Cmd::Monitor { state } => Ok(d.apply(&Change::Monitor(state.is_on()))?),
                Cmd::Headphone { value } => Ok(d.apply(&Change::Headphone(value))?),
                Cmd::Nc { value } => match value.as_str() {
                    "on" => Ok(d.apply(&Change::NoiseCancellation(true))?),
                    "off" => Ok(d.apply(&Change::NoiseCancellation(false))?),
                    v => {
                        let s: u8 = v.parse().map_err(|_| anyhow!("expected on, off or a strength 0–40"))?;
                        d.apply(&Change::NoiseCancellation(true))?;
                        Ok(d.apply(&Change::NcStrength(s))?)
                    }
                },
                Cmd::Eq { name } => eq(&d, &name),
                Cmd::Compressor { value } => {
                    let c = parse_threshold(&value, COMPRESSOR_MIN_DB)?;
                    apply_and_save_tone(&d, |t| t.compressor = with_threshold(t.compressor, c))
                }
                Cmd::Limiter { value } => {
                    let l = parse_threshold(&value, LIMITER_MIN_DB)?;
                    apply_and_save_tone(&d, |t| t.limiter = with_threshold(t.limiter, l))
                }
                Cmd::Light { args } => light(&d, &args),
                Cmd::Calibrate { seconds, apply } => calibrate_cmd(&d, seconds, apply),
                Cmd::Restore => restore(&d),
                Cmd::Status { .. } | Cmd::Boost { .. } | Cmd::Scene { .. } | Cmd::Protect { .. } => {
                    unreachable!("handled above")
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamics_values() {
        assert_eq!(parse_threshold("-9", COMPRESSOR_MIN_DB).unwrap(), Some(-9.0));
        assert_eq!(parse_threshold("off", LIMITER_MIN_DB).unwrap(), None);
        assert!(parse_threshold("-50", COMPRESSOR_MIN_DB).is_err());
        assert!(parse_threshold("loud", COMPRESSOR_MIN_DB).is_err());
        let now = Dynamics { enabled: true, threshold_db: -9.0 };
        assert_eq!(with_threshold(now, None), Dynamics { enabled: false, threshold_db: -9.0 });
        assert_eq!(with_threshold(now, Some(-3.0)).threshold_db, -3.0);
    }

    #[test]
    fn one_setting_leaves_the_others_on_the_microphone_alone() {
        let tmp = tempfile::tempdir().unwrap();
        std::env::set_var("XDG_CONFIG_HOME", tmp.path());
        let device = Device::new(Box::new(sim::Simulator::new()));
        device.apply_all(&tone_changes(&Tone { eq: presets::NATURAL.to_vec(), ..Tone::default() })).unwrap();
        device.apply(&Change::RgbBrightness(20)).unwrap();
        apply_and_save_tone(&device, |t| t.compressor = with_threshold(t.compressor, Some(-9.0))).unwrap();
        light(&device, &["cyan".into()]).unwrap();
        let tone = device.read_tone().unwrap();
        assert!(presets::same_eq(&tone.eq, &presets::NATURAL));
        assert!(tone.compressor.enabled);
        assert_eq!(device.read_lighting(false).unwrap().brightness, 20);
        let saved = store::load(&config_dir().unwrap()).unwrap();
        assert_eq!(saved.tone.unwrap().source.as_deref(), Some("natural"));
        assert_eq!(saved.lighting.unwrap().color, RgbColor::Cyan);
    }

    #[test]
    fn colours_by_name() {
        assert_eq!(parse_color("Cyan"), Some(RgbColor::Cyan));
        assert_eq!(parse_color("rainbow"), Some(RgbColor::Rainbow));
        assert_eq!(parse_color("pink"), None);
    }
}
