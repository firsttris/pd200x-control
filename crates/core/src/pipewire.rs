//! The system volume of the microphone: its PipeWire source, above 100 % (the
//! software boost) and below. WirePlumber keeps it across restarts by itself.
//!
//! `wpctl` volumes are cubic: 1.75 means an amplitude of 1.75³ ≈ 5.36, that is
//! +14.6 dB (`pw-dump` shows the cube as `channelVolumes`).

use std::io;
use std::path::Path;
use std::process::Command;

use crate::model::round1;
use crate::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs a program; tests pass a fake.
pub trait Runner: Send + Sync {
    fn run(&self, program: &str, args: &[&str]) -> io::Result<Output>;
}

pub struct SystemRunner;

impl Runner for SystemRunner {
    fn run(&self, program: &str, args: &[&str]) -> io::Result<Output> {
        let out = Command::new(program).args(args).output()?;
        Ok(Output {
            success: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}

/// The boost never goes beyond this (2.0 = +18 dB).
pub const MAX_BOOST_DB: f32 = 18.0;
/// Volume 0 (1 % is −120 dB): a finite number, so it survives JSON.
pub const SILENT_DB: f32 = -120.0;

pub fn volume_to_db(volume: f32) -> f32 {
    if volume <= 0.0 {
        return SILENT_DB;
    }
    (60.0 * volume.log10()).max(SILENT_DB)
}

pub fn db_to_volume(db: f32) -> f32 {
    if db <= SILENT_DB {
        return 0.0;
    }
    10f32.powf(db / 60.0)
}

/// The microphone's capture node as PipeWire has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Source {
    pub id: u32,
    /// The volume in dB: 0 is 100 %, above is the software boost.
    pub volume_db: f32,
    /// Muted in the system, whatever the microphone's own mute says.
    pub muted: bool,
    /// The node is in the `error` state, as when another program opened the ALSA device directly
    /// ("Device or resource busy", #40): recordings and what apps hear stay silent.
    pub failed: bool,
}

/// A capture node of the microphone: Maono (its vendor id, or the name when the device reports
/// one) and the model, from the product (`PD200X_Podcast_Microphone`) or, for the PD300X that
/// calls itself "Maono Dynamic Microphone", from the serial (`PD300X…`).
fn is_microphone(name: &str) -> bool {
    (name.contains("352f") || name.contains("maono"))
        && ["pd100x", "pd200x", "pd300x"].iter().any(|model| name.contains(model))
}

/// The microphone's capture node in `pw-dump` output.
fn find_source_node(pw_dump: &str) -> Option<serde_json::Value> {
    let objects: Vec<serde_json::Value> = serde_json::from_str(pw_dump).ok()?;
    objects.into_iter().find(|o| {
        let props = o.pointer("/info/props");
        let class = props.and_then(|p| p.get("media.class")).and_then(|c| c.as_str());
        let name = props.and_then(|p| p.get("node.name")).and_then(|n| n.as_str()).map(str::to_ascii_lowercase);
        class == Some("Audio/Source") && name.is_some_and(|n| is_microphone(&n))
    })
}

fn node_id(node: &serde_json::Value) -> Option<u32> {
    u32::try_from(node.get("id")?.as_u64()?).ok()
}

/// The id of the microphone's capture node in `pw-dump` output.
pub fn find_source(pw_dump: &str) -> Option<u32> {
    node_id(&find_source_node(pw_dump)?)
}

/// Volume and mute from the node's `Props`; `channelVolumes` are amplitudes, the cube of `wpctl`'s volume.
fn node_volume(node: &serde_json::Value) -> Option<(f32, bool)> {
    let props = node.pointer("/info/params/Props")?.as_array()?;
    props.iter().find_map(|p| {
        let volumes = p.get("channelVolumes")?.as_array()?;
        let loudest = volumes.iter().filter_map(|v| v.as_f64()).reduce(f64::max)?;
        let muted = p.get("mute").and_then(|m| m.as_bool()).unwrap_or(false);
        Some((round1(volume_to_db(loudest.cbrt() as f32)), muted))
    })
}

/// The id from `wpctl status -n`, for systems without `pw-dump`:
/// ` │  *  105. alsa_input.usb-352f_PD200X_…mono-fallback [vol: 1.75]`.
pub fn find_source_in_status(status: &str) -> Option<u32> {
    status.lines().find_map(|line| {
        let lower = line.to_ascii_lowercase();
        let name_at = lower.find("alsa_input.")?;
        if !is_microphone(&lower[name_at..]) {
            return None;
        }
        let before = line[..name_at].trim_end().strip_suffix('.')?;
        let digits: String = before.chars().rev().take_while(char::is_ascii_digit).collect();
        digits.chars().rev().collect::<String>().parse().ok()
    })
}

/// `Volume: 1.75` or `Volume: 1.75 [MUTED]`.
fn parse_volume(wpctl: &str) -> Option<(f32, bool)> {
    let volume = wpctl.split_whitespace().skip_while(|w| *w != "Volume:").nth(1)?.parse().ok()?;
    Some((round1(volume_to_db(volume)), wpctl.contains("[MUTED]")))
}

fn run(runner: &dyn Runner, program: &str, args: &[&str]) -> Result<String> {
    match runner.run(program, args) {
        Ok(out) if out.success => Ok(out.stdout),
        Ok(out) => Err(Error::ToolFailed { tool: program.into(), message: out.stderr.trim().to_string() }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(Error::ToolMissing(program.into())),
        Err(e) => Err(e.into()),
    }
}

/// From `pw-dump`, or from `wpctl status -n` where `pw-dump` is not installed.
pub fn source_id(runner: &dyn Runner) -> Result<u32> {
    match run(runner, "pw-dump", &[]) {
        Ok(dump) => find_source(&dump).ok_or(Error::NoAudioSource),
        Err(Error::ToolMissing(_)) => {
            find_source_in_status(&run(runner, "wpctl", &["status", "-n"])?).ok_or(Error::NoAudioSource)
        }
        Err(e) => Err(e),
    }
}

/// The microphone's source with its volume, from a single `pw-dump`; `wpctl` is only asked when
/// the dump does not have the volume.
pub fn source(runner: &dyn Runner) -> Result<Source> {
    let node = match run(runner, "pw-dump", &[]) {
        Ok(dump) => Some(find_source_node(&dump).ok_or(Error::NoAudioSource)?),
        Err(Error::ToolMissing(_)) => None,
        Err(e) => return Err(e),
    };
    let id = match &node {
        Some(node) => node_id(node).ok_or(Error::NoAudioSource)?,
        None => source_id(runner)?,
    };
    let (volume_db, muted) = match node.as_ref().and_then(node_volume) {
        Some(found) => found,
        None => {
            let out = run(runner, "wpctl", &["get-volume", &id.to_string()])?;
            parse_volume(&out).ok_or_else(|| Error::ToolFailed {
                tool: "wpctl".into(),
                message: format!("unexpected output: {out}"),
            })?
        }
    };
    let state = node.as_ref().and_then(|n| n.pointer("/info/state")).and_then(|s| s.as_str());
    Ok(Source { id, volume_db, muted, failed: state == Some("error") })
}

/// Sets the volume (0 = 100 %, above is the boost, [`SILENT_DB`] is 0 %).
pub fn set_volume(runner: &dyn Runner, db: f32) -> Result<()> {
    if !(SILENT_DB..=MAX_BOOST_DB).contains(&db) {
        return Err(Error::InvalidValue(format!("volume up to +{MAX_BOOST_DB} dB")));
    }
    let id = source_id(runner)?.to_string();
    let volume = format!("{:.4}", db_to_volume(db));
    run(runner, "wpctl", &["set-volume", &id, &volume]).map(|_| ())
}

/// Mutes the source in the system, or lifts that.
pub fn set_muted(runner: &dyn Runner, muted: bool) -> Result<()> {
    let id = source_id(runner)?.to_string();
    run(runner, "wpctl", &["set-mute", &id, if muted { "1" } else { "0" }]).map(|_| ())
}

/// The drop-in that keeps apps from changing microphone volumes, relative to
/// the config folder (`~/.config`).
pub const PROTECT_FILE: &str = "pipewire/pipewire-pulse.conf.d/90-pd200x-control.conf";

/// Every PulseAudio client (Teams, Slack, browsers, the desktop's sound
/// settings) gets pipewire-pulse's `block-source-volume` quirk: their
/// automatic gain control can no longer turn the input down. Native PipeWire
/// clients such as `wpctl` (and this app) are not affected. Arrays in conf.d
/// files are appended to `pulse.rules` of pipewire-pulse.conf.
const PROTECT_CONF: &str = "\
# Written by pd200x-control (\"Protect from apps\"): PulseAudio clients such as Teams,
# Slack and browsers may no longer change microphone volumes; their automatic gain
# control kept turning the input down. Delete this file and restart pipewire-pulse
# (systemctl --user restart pipewire-pulse) to undo it.
pulse.rules = [
    {
        matches = [ { application.name = \"~.*\" } { application.process.binary = \"~.*\" } ]
        actions = { quirks = [ block-source-volume ] }
    }
]
";

pub fn is_protected(config_home: &Path) -> bool {
    config_home.join(PROTECT_FILE).exists()
}

/// What the user runs when the app cannot restart pipewire-pulse itself.
pub const RESTART_COMMAND: &str = "systemctl --user restart pipewire-pulse";

/// Writes or removes the drop-in, then restarts pipewire-pulse so it applies
/// (sound from PulseAudio apps stops for a moment). Without `restart` (the
/// Flatpak, which has no `systemctl` and may not reach the host's systemd)
/// it applies once the user runs [`RESTART_COMMAND`] or logs in again.
pub fn set_protected(runner: &dyn Runner, config_home: &Path, on: bool, restart: bool) -> Result<()> {
    let path = config_home.join(PROTECT_FILE);
    if on {
        std::fs::create_dir_all(path.parent().expect("PROTECT_FILE has a folder"))?;
        std::fs::write(&path, PROTECT_CONF)?;
    } else if path.exists() {
        std::fs::remove_file(&path)?;
    }
    if !restart {
        return Ok(());
    }
    run(runner, "systemctl", &["--user", "restart", "pipewire-pulse.service"]).map(|_| ())
}

/// The host's config folder (`$XDG_CONFIG_HOME`, else `~/.config`; the
/// host's in a Flatpak, see [`crate::flatpak::host_config_home_from`]).
pub fn system_config_home() -> Option<std::path::PathBuf> {
    crate::flatpak::host_config_home_from(|k| std::env::var(k).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const DUMP: &str = r#"[
      {"id": 43, "type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Sink", "node.name": "alsa_output.pci"}}},
      {"id": 106, "type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Source", "node.name": "alsa_input.usb-046d_Logitech_StreamCam"}}},
      {"id": 105, "type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Source", "node.name": "alsa_input.usb-352f_PD200X_Podcast_Microphone_214b206000000178-00.mono-fallback"}}},
      {"id": 7, "type": "PipeWire:Interface:Core", "info": {}}
    ]"#;

    struct Fake {
        calls: Mutex<Vec<String>>,
        volume: &'static str,
    }

    impl Runner for Fake {
        fn run(&self, program: &str, args: &[&str]) -> io::Result<Output> {
            self.calls.lock().unwrap().push(format!("{program} {}", args.join(" ")));
            let stdout = match program {
                "pw-dump" => DUMP.to_string(),
                "wpctl" if args[0] == "get-volume" => self.volume.to_string(),
                _ => String::new(),
            };
            Ok(Output { success: true, stdout, stderr: String::new() })
        }
    }

    fn fake(volume: &'static str) -> Fake {
        Fake { calls: Mutex::new(Vec::new()), volume }
    }

    #[test]
    fn cubic_volume_and_db() {
        assert!((volume_to_db(1.75) - 14.58).abs() < 0.01);
        assert!((db_to_volume(14.58) - 1.75).abs() < 0.001);
        assert_eq!(volume_to_db(1.0), 0.0);
        assert_eq!((volume_to_db(0.0), db_to_volume(SILENT_DB)), (SILENT_DB, 0.0));
    }

    #[test]
    fn finds_the_pd200x_source() {
        assert_eq!(find_source(DUMP), Some(105));
        assert_eq!(find_source("[]"), None);
        assert_eq!(find_source("not json"), None);
    }

    #[test]
    fn finds_the_pd100x_source() {
        // As in the hardware dump of vidhanio/vidhanix (#25)
        let dump = r#"[{"id": 52, "info": {"props": {"media.class": "Audio/Source", "node.name": "alsa_input.usb-352f_PD100X_Podcast_Microphone_000000000000-00.mono-fallback"}}}]"#;
        assert_eq!(find_source(dump), Some(52));
    }

    #[test]
    fn finds_the_pd300x_source_by_its_serial() {
        // The PD300X calls itself "Maono Dynamic Microphone"; the model is in its serial (#28)
        let dump = r#"[{"id": 61, "info": {"props": {"media.class": "Audio/Source", "node.name": "alsa_input.usb-ShenZhen_Maono_Technology_Co.__Ltd._Maono_Dynamic_Microphone_PD300X0123-00.mono-fallback"}}}]"#;
        assert_eq!(find_source(dump), Some(61));
        // Another maker's microphone with a similar serial is not it
        assert_eq!(find_source(&dump.replace("Maono", "Other")), None);
    }

    fn dump_with(info: &str) -> String {
        format!(
            r#"[{{"id": 61, "info": {{{info}, "props": {{"media.class": "Audio/Source", "node.name": "alsa_input.usb-352f_PD200X_Podcast_Microphone-00.mono-fallback"}}}}}}]"#
        )
    }

    /// Answers `pw-dump` alone: `wpctl` must not be needed.
    struct Dump(String);

    impl Runner for Dump {
        fn run(&self, program: &str, _: &[&str]) -> io::Result<Output> {
            assert_eq!(program, "pw-dump");
            Ok(Output { success: true, stdout: self.0.clone(), stderr: String::new() })
        }
    }

    #[test]
    fn one_dump_tells_volume_mute_and_state() {
        let props = |volume: f64, mute: bool| {
            format!(
                r#""state": "running", "params": {{"Props": [{{"device": "x"}}, {{"mute": {mute}, "channelVolumes": [{volume}]}}]}}"#
            )
        };
        let read = |info: String| source(&Dump(dump_with(&info))).unwrap();
        // 175 % is an amplitude of 5.36; Teams at 30 % is 0.027
        let loud = Source { id: 61, volume_db: 14.6, muted: false, failed: false };
        assert_eq!(read(props(5.359_375, false)), loud);
        assert_eq!(read(props(0.027, true)), Source { volume_db: -31.4, muted: true, ..loud });
        // As pw-dump showed it while another program held the ALSA device (#40)
        assert!(read(props(1.0, false).replace("running", "error")).failed);
    }

    #[test]
    fn finds_the_source_in_wpctl_status() {
        let status = " │     100. alsa_card.usb-352f_PD200X_Podcast_Microphone_214b206000000178-00 [alsa]\n \
                      │  *  105. alsa_input.usb-352f_PD200X_Podcast_Microphone_214b206000000178-00.mono-fallback [vol: 1.75]\n \
                      │     106. alsa_input.usb-046d_Logitech_StreamCam [vol: 1.00]\n";
        assert_eq!(find_source_in_status(status), Some(105));
        assert_eq!(find_source_in_status("nothing"), None);
    }

    #[test]
    fn parses_wpctl_volume() {
        assert_eq!(parse_volume("Volume: 1.75\n"), Some((14.6, false)));
        assert_eq!(parse_volume("Volume: 0.40 [MUTED]"), Some((-23.9, true)));
        assert_eq!(parse_volume("garbage"), None);
    }

    #[test]
    fn reads_and_sets_the_volume_with_wpctl() {
        let f = fake("Volume: 1.75\n");
        assert_eq!(source(&f).unwrap(), Source { id: 105, volume_db: 14.6, muted: false, failed: false });
        set_volume(&f, 12.0).unwrap();
        assert_eq!(f.calls.lock().unwrap().last().unwrap(), "wpctl set-volume 105 1.5849");
        set_volume(&f, -31.4).unwrap();
        assert_eq!(f.calls.lock().unwrap().last().unwrap(), "wpctl set-volume 105 0.2997");
        assert!(set_volume(&f, 30.0).is_err());
        set_muted(&f, false).unwrap();
        assert_eq!(f.calls.lock().unwrap().last().unwrap(), "wpctl set-mute 105 0");
    }

    #[test]
    fn protection_writes_the_quirk_and_restarts_pipewire_pulse() {
        let tmp = tempfile::tempdir().unwrap();
        let f = fake("Volume: 1.75");
        assert!(!is_protected(tmp.path()));
        set_protected(&f, tmp.path(), true, true).unwrap();
        assert!(is_protected(tmp.path()));
        let conf = std::fs::read_to_string(tmp.path().join(PROTECT_FILE)).unwrap();
        assert!(conf.contains("quirks = [ block-source-volume ]"));
        assert!(conf.contains("application.name = \"~.*\""));
        assert_eq!(f.calls.lock().unwrap().last().unwrap(), "systemctl --user restart pipewire-pulse.service");
        set_protected(&f, tmp.path(), false, true).unwrap();
        assert!(!is_protected(tmp.path()));
        // Switching off twice is fine
        set_protected(&f, tmp.path(), false, true).unwrap();
    }

    #[test]
    fn protection_without_restart_only_writes_the_drop_in() {
        // The Flatpak: no systemctl in the sandbox, the user restarts pipewire-pulse.
        let tmp = tempfile::tempdir().unwrap();
        let f = fake("Volume: 1.75");
        set_protected(&f, tmp.path(), true, false).unwrap();
        assert!(is_protected(tmp.path()));
        set_protected(&f, tmp.path(), false, false).unwrap();
        assert!(!is_protected(tmp.path()));
        assert!(f.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn missing_tools_are_named() {
        struct Missing;
        impl Runner for Missing {
            fn run(&self, _: &str, _: &[&str]) -> io::Result<Output> {
                Err(io::ErrorKind::NotFound.into())
            }
        }
        assert!(matches!(source(&Missing), Err(Error::ToolMissing(t)) if t == "wpctl"));
    }
}
