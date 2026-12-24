//! `pd200x scene`: save what is set under a name and set it again.

use anyhow::{bail, Context, Result};
use pd200x_core::changes::supported_on;
use pd200x_core::model::{Scene, Tone};
use pd200x_core::pipewire::{self, SystemRunner};
use pd200x_core::registers::Features;
use pd200x_core::{presets, scenes, store, Change, Device};

use crate::commands::{config_dir, open_device, remember_boost, update_settings};

fn find<'a>(scenes: &'a [Scene], name: &str) -> Result<&'a Scene> {
    scenes
        .iter()
        .find(|s| s.name.to_lowercase() == name.to_lowercase() || s.id == name)
        .with_context(|| format!("no scene `{name}`; see `pd200x scene list`"))
}

fn save(device: &Device, name: &str) -> Result<()> {
    let settings = store::load(&config_dir()?)?;
    let features = Features::of(device.model());
    let tone = if features.eq && features.dynamics {
        let tone = device.read_tone()?;
        Some(Tone { source: presets::detect(&tone.eq, &settings), ..tone })
    } else {
        None
    };
    let linkage = settings.lighting.is_some_and(|l| l.linkage);
    let lighting = features.lighting.then(|| device.read_lighting(linkage)).transpose()?;
    let boost_db = pipewire::source(&SystemRunner).ok().map(|s| s.volume_db);
    let scene = scenes::capture(name, &device.read_live()?, tone, lighting, boost_db);
    update_settings(|s| {
        scenes::save(&mut s.scenes, scene);
    })
}

fn apply(device: &Device, scene: Scene) -> Result<()> {
    let changes: Vec<Change> =
        scenes::changes(&scene).into_iter().filter(|c| supported_on(c, device.model())).collect();
    device.apply_all(&changes)?;
    // Without PipeWire the microphone still has its part.
    if let (Some(db), Ok(_)) = (scene.boost_db, pipewire::source(&SystemRunner)) {
        pipewire::set_volume(&SystemRunner, db)?;
        remember_boost(db)?;
    }
    update_settings(|s| {
        s.tone = scene.tone.or(s.tone.take());
        s.lighting = scene.lighting.or(s.lighting);
    })
}

pub fn run(args: &[String]) -> Result<()> {
    let scenes = store::load(&config_dir()?)?.scenes;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["list"] => {
            if scenes.is_empty() {
                println!("No scenes yet; `pd200x scene save <name>` saves what is set now.");
            }
            scenes.iter().for_each(|s| println!("{}", s.name));
            Ok(())
        }
        ["save", name] if !name.trim().is_empty() => save(&open_device()?, name),
        ["delete", name] => {
            let id = find(&scenes, name)?.id.clone();
            update_settings(|s| s.scenes.retain(|scene| scene.id != id))
        }
        [name] if !["save", "delete"].contains(name) => apply(&open_device()?, find(&scenes, name)?.clone()),
        _ => bail!("usage: pd200x scene list|<name>|save <name>|delete <name>"),
    }
}
