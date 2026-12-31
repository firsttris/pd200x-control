---
description: >-
  Every page and control of the pd200x-control app: basics, test recording, sound and EQ, light, scenes, menu and tray.
---

# The app

Three pages, switched at the top: **Basics**, **Sound** and **Light**. Changes go to the microphone at
once, and it keeps them, also without the app and unplugged.

The app finds the microphone when you plug it in and shows its settings as they are. The chip next to the
name says which model is connected.

> [!NOTE]
> **PD300X:** monitoring, noise cancellation, EQ, compressor, limiter and the light are switched off, as
> they are not supported yet ([FAQ](faq.md#does-it-work-with-the-pd300x)).

> [!WARNING]
> While another program holds the microphone, calls and test recordings stay silent. A note at the top
> says so.

## Basics

![The basics page with the live level, gain, system microphone volume, headphones, noise cancellation and the test recording](screenshot-basics.png)

### Live level

How loud apps hear you, in dBFS, system volume included. The single segment is the recent peak.

| Colour | Speech peaks |
|---|---|
| Blue | too quiet |
| Green | on target: −12 to −6 dB |
| Yellow | loud |
| Red | about to clip |

### Mute

The same as the button on the microphone, whose LED turns red. On the other pages the button is at the top.

### Microphone gain

The preamp in the microphone, 0 to 100 (about 0 to +42 dB). The closer you speak, the less you need; the
distances under the slider are MAONO's rule of thumb.

### Microphone volume (system)

The same control as in your desktop's sound settings. Above 100 % it amplifies in software
(175 % is +14.6 dB), see [A quiet microphone](quiet-microphone.md).

- If an app turned it below 100 %, a note puts it back.
- If the microphone is muted in the system's sound settings (not the mute button), a note unmutes it.

### Protect from apps

Stops Teams, Slack and browsers from turning your volume down in a call and leaving it there. They still
adjust your level inside the call.

- The system's sound settings cannot change the volume then either, only this app.
- Switching restarts `pipewire-pulse`, so sound stops for a moment; the app asks first. The Flatpak shows
  the command to run instead.
- It writes `~/.config/pipewire/pipewire-pulse.conf.d/90-pd200x-control.conf`.

> [!IMPORTANT]
> Restart running browsers and call apps (Teams, Slack, Discord) once after switching, or they will not
> find the microphone.

### Find my level

1. Press **Find my level** and speak as usual for five seconds.
2. The app proposes gain and system volume for peaks near −9 dB, gain first as it adds less noise.
3. Press **Apply**. Nothing changes before.

![The level finder's proposal: gain 100, system volume 175 %, peaks after at −9 dB](screenshot-calibrate.png)

### Headphones and noise

- **Monitoring**: the microphone in its own headphone jack, without delay. The switch on the bottom of the
  microphone does the same.
- **Volume**: the headphone level, also on the microphone's knob.
- **Noise**: the microphone's noise cancellation, strength 0 to 40.

### Test recording

![A test recording playing: its waveform, peak −8.9 dB, average −24.9 dB, "well balanced"](screenshot-recording.png)

Record up to 30 seconds and hear it as Discord, OBS or a browser get you, system volume included (the
monitoring on the microphone leaves it out).

- You see peak, average and a verdict: *rather quiet*, *well balanced* or *very loud*.
- The waveform is scaled to the loudest part.
- Recordings are deleted when the app quits.

**Compare two:** pick **B**, change something, say the same again, and switch between **A** and **B** while
it plays.

## Sound

![The sound page: eight profiles with their curves, the "Natural" profile on the EQ graph with band 3 selected, compressor and limiter](screenshot-sound.png)

### Sound profiles

MAONO Link's eight profiles (Flat, Low cut, Mid boost, Low cut + mid boost, Bright, Natural, Classic,
Deep) and your own. Click one to send it to the microphone.

### Own profiles

**Own profile** saves the current EQ under a name. You can rename it, delete it (**Undo** for a few
seconds) or save it as a `.cfg` file for a backup or another computer.

### Import MAONO Link EQ files

**Import** adds these files as own profiles, several at once if you like:

| File | From | Note |
|---|---|---|
| `.cfg` | your own export, or Maono's [EQ guide for the PD200W](https://faq.maono.com/docs/PD200W-microphone-eq) (unzip first) | same seven bands as the PD200X |
| `.equ` | Maono's [download center](https://www.maono.com/pages/maono-software-download-center), for the PD300X | ten bands; imported only if at most five of them do something |

Levels are limited to ±12 dB. A preset for another microphone sounds different on yours.

### Equalizer

Five parametric bands, a high-pass (HP) and a low-pass (LP).

| To change | Do this |
|---|---|
| frequency and level | drag a point, or use the arrow keys |
| Q | mouse wheel over a point |
| exact values or type (peak, low shelf, high shelf) | pick a band below the graph |

HP and LP only have a frequency. A changed EQ is a "custom setting"; **Reset** sets Flat (on a profile: the
profile again).

### Compressor and limiter

**Compressor** evens out loud and quiet, **Limiter** stops peaks above its ceiling. Both have a threshold
in dB.

![The sound page in the light theme with the "Natural" profile](screenshot-sound-light.png)

The app follows the system's light or dark theme.

## Light

![The light page: a drawing of the microphone on its arm with the ring in cyan, colour choice, brightness and "light off while muted"](screenshot-light.png)

- Ring light on or off, nine colours (including rainbow) and brightness.
- **Light off while muted**: a dark ring means nobody hears you.

## Scenes

A scene is a set of settings under a name, say *Meeting* and *Stream*.

- **In it:** gain, system volume, noise cancellation, EQ, compressor, limiter and light
- **Not in it:** mute, monitoring and headphone volume

Save and switch with **Scenes** at the top, the tray menu or `pd200x scene` ([command line](command-line.md)).
Saving under an existing name replaces that scene; **Undo** brings back a deleted one.

## Menu

| Entry | What it does |
|---|---|
| **Send sound and light again when plugged in** | Off by default. Turn it on if your microphone forgets them. |
| **Start in the tray at login** | Off by default, see [Start in the tray](#start-in-the-tray). |
| **Keyboard shortcut for mute** | Shows the command for [Mute with a key](#mute-with-a-key). |
| **Language** | Like the system, German or English. |
| **About** | Version, license and source. |

## Tray

Where the desktop has a tray, the app adds an icon with **Muted**, the [scenes](#scenes), **Open window**
and **Quit**. While muted, the icon has a red bar. Closing the window keeps the app in the tray.

### Start in the tray

Use the menu's **Start in the tray at login** (it writes
`~/.config/autostart/pd200x-control.desktop`), or start the app with `--hidden`:

| Installed as | Command |
|---|---|
| native package | `pd200x-control --hidden` |
| `just install` | `pd200x-control.AppImage --hidden` |
| Flatpak | `flatpak run io.github.firsttris.pd200x-control --hidden` |

With the Flatpak, add the command to your desktop's startup applications yourself.

> [!WARNING]
> GNOME shows tray icons only with the AppIndicator extension (Ubuntu ships it, Fedora Workstation does
> not). Without it, `--hidden` leaves neither window nor icon: start the app from the launcher to open it.

A normal start shows the running app. If the tray cannot be created, the window opens.

### Mute with a key

Bind this command to a key in your desktop. The menu's **Keyboard shortcut for mute** shows it for your
installation:

```sh
pd200x-control --toggle-mute
```

It mutes and unmutes, also while the app is not running.

- **KDE**: System Settings → Keyboard → Shortcuts → Add New → Command. The launcher entry also has
  **Toggle mute** in its context menu.
- **GNOME**: Settings → Keyboard → Keyboard Shortcuts → Custom Shortcuts.

With the command line tool, `pd200x mute toggle` does the same.
