<div align="center">

<h1>Your Maono microphone, at home on Linux.</h1>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-basics.png">
  <img src="docs/screenshot-basics-light.png" alt="pd200x-control on Linux: live level meter, microphone gain at 100, system microphone volume at 175 %, headphone monitoring, noise cancellation and a test recording of the Maono PD200X" width="900">
</picture>

**The Maono PD200X and PD200XS on Linux: a MAONO Link alternative for gain, EQ and the RGB ring light.**

Set everything MAONO Link sets, see your live level and hear yourself as others hear you. Finds the right level for a
quiet dynamic microphone in five seconds. Free, open source, written in Rust; experimentally also the PD100X and PD300X.

[![CI](https://github.com/firsttris/pd200x-control/actions/workflows/ci.yml/badge.svg)](https://github.com/firsttris/pd200x-control/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/firsttris/pd200x-control?logo=github&label=release)](https://github.com/firsttris/pd200x-control/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/firsttris/pd200x-control/total?logo=github&label=downloads)](https://github.com/firsttris/pd200x-control/releases)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
[![Docs](https://img.shields.io/badge/docs-firsttris.github.io-16181c?logo=astro&logoColor=white)](https://firsttris.github.io/pd200x-control/)
[![Linux](https://img.shields.io/badge/Linux-PipeWire-4f46e5?logo=linux&logoColor=white)](https://firsttris.github.io/pd200x-control/installation.html)

[Why?](#why-pd200x-control) •
[Features](#features) •
[Quick start](#quick-start) •
[FAQ](#faq) •
[Documentation](https://firsttris.github.io/pd200x-control/) •
[Development](#development)

🖼️ **[Tour in pictures](https://firsttris.github.io/pd200x-control/)**: level finder, test recording, EQ and the ring light, without installing anything

🤖 **Let an agent set it up**: give Claude Code or another coding agent this repository and access to your Linux computer, see [Quick start](#quick-start)

<sub>Deutsch: Linux-App für die USB-Mikrofone Maono PD200X und PD200XS, eine Alternative zu MAONO Link: Gain, EQ, Kompressor, Limiter, RGB-Licht, Live-Pegel und Testaufnahme. Die App gibt es auf Deutsch und Englisch, die [Dokumentation](https://firsttris.github.io/pd200x-control/de/) auf Englisch, Startseite und Übersicht auch auf Deutsch.</sub>

</div>

## Why pd200x-control?

**MAONO Link runs on Windows only. Your microphone doesn't have to.** 🐧

The PD200X and PD200XS are popular USB/XLR dynamic microphones, but MAONO Link, the app that sets their EQ, noise
cancellation and RGB light, runs on Windows only. On Linux the microphone works, but it is quiet, and its settings are
out of reach. pd200x-control sets them through the same USB protocol.

**For whom?** Anyone with a PD200X or PD200XS on Linux with PipeWire: Fedora, Ubuntu, Debian, Arch, openSUSE,
Bazzite, under KDE, GNOME or any other desktop. The PD100X and PD300X speak the same protocol and work experimentally.

- **Every setting, on Linux**: gain, mute, headphone monitoring, noise cancellation, the eight EQ profiles, a 7-band
  parametric EQ, compressor, limiter and the ring light, the same things MAONO Link sets
- **A quiet microphone, solved**: the live meter shows where your voice peaks, the system microphone volume goes up
  to 200 %, and **Find my level** sets gain and volume from five seconds of speech
- **Hear what others hear**: the test recording comes from PipeWire, with the system volume in it, exactly what
  Discord, OBS or a browser get
- **Shows the real state**: the app reads the settings from the microphone and recognises the active EQ profile; the
  microphone keeps everything itself, so close the app when you are done

## Features

Short per area; the details are on the linked page of the [documentation](https://firsttris.github.io/pd200x-control/).

| Area | What pd200x-control does |
|---|---|
| 🎚️ [Level](https://firsttris.github.io/pd200x-control/app.html#basics) | Live level meter in dBFS with the target zone for speech (−12 to −6 dB) and the peak, microphone gain with MAONO's distance hints, mute like the button on the microphone |
| 🔊 [System volume](https://firsttris.github.io/pd200x-control/quiet-microphone.html) | The PipeWire microphone volume up to 200 %, the same control as your desktop's sound settings; **Protect from apps** stops Teams, Slack and browsers from turning it down in a call |
| 🎯 [Find my level](https://firsttris.github.io/pd200x-control/how-it-works.html#the-level-finder) | Five seconds of speech, a proposal for gain and volume, applied when you agree |
| ⏺️ [Test recording](https://firsttris.github.io/pd200x-control/app.html#test-recording) | Up to 30 seconds with waveform, peak, average and a verdict, recorded from PipeWire as apps hear you; a second one to compare A with B |
| 🎛️ [Sound](https://firsttris.github.io/pd200x-control/app.html#sound) | The eight MAONO profiles (Flat, Low cut, Mid boost, Bright, Natural, Classic, Deep, …) with their curves, your own profiles, **import of MAONO Link EQ files** (`.cfg`, `.equ`) and export, a 7-band EQ to drag, scroll or type, high-pass and low-pass, compressor and limiter |
| 🎧 [Monitoring](https://firsttris.github.io/pd200x-control/app.html#basics) | Headphone monitoring and its volume, noise cancellation and its strength |
| 🌈 [Light](https://firsttris.github.io/pd200x-control/app.html#light) | Ring light on or off, nine colours including rainbow, brightness, **light off while muted** to see at a glance whether people can hear you |
| 🎬 [Scenes](https://firsttris.github.io/pd200x-control/app.html#scenes) | Gain, volume, noise cancellation, sound and light under one name, for meetings, streaming, …; switched in the window, in the tray or with `pd200x scene meeting` |
| ⌨️ [Command line](https://firsttris.github.io/pd200x-control/command-line.html) | `pd200x status`, `pd200x eq natural`, `pd200x light cyan`, `pd200x calibrate`, … for scripts and hotkeys |

Also: reads the microphone on connect and detects the active profile, plug it in at any time;
[tray](https://firsttris.github.io/pd200x-control/app.html#tray) that shows and toggles mute, start in the tray at login,
a command to [mute with a key](https://firsttris.github.io/pd200x-control/app.html#mute-with-a-key);
German and English, light and dark theme; no daemon, no cloud, no account, no driver: it talks to the microphone
through hidraw.

### A quiet microphone

Dynamic microphones are quiet over USB on every system, even at full gain. Speak close into the top, set the gain to
100 and raise the system microphone volume above 100 %, or let **Find my level** do it. Why, and what helps in which
order: [A quiet microphone](https://firsttris.github.io/pd200x-control/quiet-microphone.html).

## Screenshots

<table>
  <tr>
    <td colspan="2"><a href="docs/screenshot-basics.png?raw=true"><picture><source media="(prefers-color-scheme: light)" srcset="docs/screenshot-basics-light.png"><img src="docs/screenshot-basics.png" alt="pd200x-control on Linux: live level meter, microphone gain at 100, system microphone volume at 175 %, headphone monitoring, noise cancellation and a test recording of the Maono PD200X"></picture></a><br><sub><b>Basics</b>: live level, gain, system volume, monitoring and the test recording</sub></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/screenshot-sound.png?raw=true"><picture><source media="(prefers-color-scheme: light)" srcset="docs/screenshot-sound-light.png"><img src="docs/screenshot-sound.png" alt="The sound page: the eight Maono EQ profiles with their curves, the Natural profile on a 7-band EQ graph, compressor and limiter"></picture></a><br><sub><b>Sound</b>: the eight MAONO profiles and the 7-band EQ</sub></td>
    <td width="50%"><a href="docs/screenshot-light.png?raw=true"><picture><source media="(prefers-color-scheme: light)" srcset="docs/screenshot-light-light.png"><img src="docs/screenshot-light.png" alt="The light page: a drawing of the PD200X on its boom arm with the RGB ring in cyan, nine colours and brightness"></picture></a><br><sub><b>Light</b>: the RGB ring, nine colours and brightness</sub></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/screenshot-calibrate.png?raw=true"><picture><source media="(prefers-color-scheme: light)" srcset="docs/screenshot-calibrate-light.png"><img src="docs/screenshot-calibrate.png" alt="Find my level: the proposal for microphone gain and system volume for speech peaks at −9 dB"></picture></a><br><sub><b>Find my level</b>: a proposal from five seconds of speech</sub></td>
    <td width="50%"><a href="docs/screenshot-recording.png?raw=true"><picture><source media="(prefers-color-scheme: light)" srcset="docs/screenshot-recording-light.png"><img src="docs/screenshot-recording.png" alt="A test recording playing: waveform, peak −8.9 dB, average −24.9 dB, well balanced"></picture></a><br><sub><b>Test recording</b>: waveform, peak, average and a verdict</sub></td>
  </tr>
</table>

## pd200x-control and the alternatives

pd200x-control sets what is stored in the microphone and the PipeWire volume next to it. The microphone keeps its
settings, so they also apply on a Windows PC afterwards.

| | What it is | Next to pd200x-control |
|---|---|---|
| MAONO Link | MAONO's app for the PD200X, Windows only | Sets the same things; still needed for firmware updates |
| [pd200x](https://github.com/advnpzn/pd200x) | Rust driver for the PD200X by advnpzn | The USB protocol of pd200x-control follows it; a library for your own programs, without app or PipeWire |
| KDE or GNOME sound settings | The desktop's input volume | The same control as "Microphone volume (system)"; nothing is in the way, both stay in sync |
| EasyEffects | Software effects on the PC, through PipeWire | Works on top of it; pd200x-control uses the microphone's own EQ, compressor and limiter, without extra CPU |

## Quick start

pd200x-control runs on any x86_64 Linux with PipeWire. The microphone needs a udev rule once, so that your user may
talk to it; the .deb and .rpm install it for you. Download from the
[latest release](https://github.com/firsttris/pd200x-control/releases/latest) and pick the way that fits your system:

- **Debian, Ubuntu, Mint:** `sudo apt install ./pd200x-control_*_amd64.deb`
- **Fedora, openSUSE:** `sudo dnf install ./pd200x-control-*.x86_64.rpm`
- **Any distribution:** the Flatpak (`flatpak install --user ./pd200x-control_*_x86_64.flatpak`) or the AppImage
  (`chmod +x` and run it), plus the udev rule:

  ```bash
  curl -LO https://raw.githubusercontent.com/firsttris/pd200x-control/main/packaging/70-pd200x.rules
  sudo cp 70-pd200x.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger
  ```

- **Command line only:** the `pd200x` tool is in the release too, see
  [The command line tool](https://firsttris.github.io/pd200x-control/installation.html#the-command-line-tool).
- **From source:** see [Building from source](https://firsttris.github.io/pd200x-control/installation.html#building-from-source).
- **From an agent:** Give Claude Code or another coding agent this repository and access to your computer (a
  terminal, or SSH) and say: "Install pd200x-control with the udev rule for my Maono microphone, following the
  [installation guide](https://firsttris.github.io/pd200x-control/installation.html)." Installing the package or the
  rule needs `sudo`, which you confirm yourself.

Then plug the microphone in (again) and the app finds it. To keep it in the tray at login, start it with `--hidden`
([Start in the tray](https://firsttris.github.io/pd200x-control/app.html#start-in-the-tray)). Everything else is in
the [installation guide](https://firsttris.github.io/pd200x-control/installation.html).

> [!IMPORTANT]
> Without the udev rule the app finds the microphone but may not talk to it ("No permission for the microphone").
> After installing the rule, unplug the microphone and plug it in again, see
> [The udev rule](https://firsttris.github.io/pd200x-control/installation.html#the-udev-rule).

## FAQ

<details>
<summary><b>Is there a Linux version of MAONO Link?</b></summary>

No, MAONO Link is Windows only. pd200x-control is an independent app that sets the same things on Linux through the
same USB protocol. Firmware updates still need MAONO Link.
</details>

<details>
<summary><b>Why is my Maono PD200X so quiet on Linux?</b></summary>

Because it is a dynamic microphone; over USB it is quiet on every system. Speak close into the top, set the gain to 100
and raise the system microphone volume above 100 %, or press **Find my level**. More in
[A quiet microphone](https://firsttris.github.io/pd200x-control/quiet-microphone.html).
</details>

<details>
<summary><b>Does it work with the PD200XS?</b></summary>

Yes. The PD200X and PD200XS have the same USB id (`352f:0104`) and the same settings.
</details>

<details>
<summary><b>Does it work with the PD300X?</b></summary>

Partly, experimentally. The PD300X (`352f:0008`) keeps its settings in other registers: mute, gain, the headphone
volume and the live level are mapped and work; monitoring, noise cancellation, EQ, compressor, limiter and the light
are not mapped yet and show as switched off. A USB capture of MAONO Link with a PD300X would help, see the
[FAQ](https://firsttris.github.io/pd200x-control/faq.html#does-it-work-with-the-pd300x) and
[issue #28](https://github.com/firsttris/pd200x-control/issues/28).
</details>

<details>
<summary><b>Does it work with the PD100X?</b></summary>

Experimentally, the same way: it speaks the same protocol (`352f:0108` and `352f:010c`). Tell us in
[issue #25](https://github.com/firsttris/pd200x-control/issues/25) what works.
</details>

<details>
<summary><b>Does the app have to keep running?</b></summary>

No. The microphone stores its settings itself, and WirePlumber keeps the system volume.
</details>

More answers and troubleshooting: [FAQ](https://firsttris.github.io/pd200x-control/faq.html).

## Documentation

Everything in detail, with search: **https://firsttris.github.io/pd200x-control/**. To start,
[Installation](https://firsttris.github.io/pd200x-control/installation.html) and
[The app](https://firsttris.github.io/pd200x-control/app.html) with every page and control; for scripts the
[Command line](https://firsttris.github.io/pd200x-control/command-line.html); for the background
[How it works](https://firsttris.github.io/pd200x-control/how-it-works.html) with the USB protocol, PipeWire and what
is stored where.

## Development

[![Rust](https://img.shields.io/badge/Rust-dea584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)](https://tauri.app/)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178c6?logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![React](https://img.shields.io/badge/React-149eca?logo=react&logoColor=white)](https://react.dev/)
[![TanStack](https://img.shields.io/badge/TanStack-Router%20%7C%20Query-ff4154?logo=reactquery&logoColor=white)](https://tanstack.com/)
[![Bun](https://img.shields.io/badge/Bun-000000?logo=bun&logoColor=white)](https://bun.sh/)

Requirements: Rust, [Bun](https://bun.sh/) 1.4, `just` and WebKitGTK 4.1, or a toolbox with all of it:
`bash packaging/toolbox.sh`.

```bash
git clone https://github.com/firsttris/pd200x-control && cd pd200x-control
just setup
just dev           # the desktop app against the real microphone
just               # lint and every test
```

Or without a microphone: `just dev-mock` starts the UI in the browser against an in-memory mock backend with demo
data, the same one Vitest, Playwright and the screenshots use.

How the pieces fit is on [How it works](https://firsttris.github.io/pd200x-control/how-it-works.html), tests,
screenshots and releases on [Development](https://firsttris.github.io/pd200x-control/development.html).

| Path | Content |
|---|---|
| `crates/core` | The logic: USB protocol, device, level meter, presets, PipeWire, calibration, recording, settings, simulator |
| `crates/cli` | The `pd200x` command, a thin layer over the core |
| `app/src-tauri` | Tauri commands, the app logic over the core (`hub/`), the tray |
| `app/src` | React frontend: pages, components, typed bindings, EQ math, mock backend |
| `app/messages` | The German and English texts (Paraglide JS) |
| `packaging` · `flatpak` | udev rule, desktop entry, icon, toolbox script; the Flatpak manifest |

## Contributing

Issues and pull requests are welcome. For a bug, say which microphone (PD200X, PD200XS, PD100X or PD300X), the
distribution and desktop, and add the output of `pd200x status`. You own a PD100X or PD300X? Tell us in
[issue #25](https://github.com/firsttris/pd200x-control/issues/25) or
[issue #28](https://github.com/firsttris/pd200x-control/issues/28) what works. Please run `just` before opening a pull
request.

---

<div align="center">

⭐ **Like pd200x-control?** A [star on GitHub](https://github.com/firsttris/pd200x-control) helps others find it.

[Report a bug](https://github.com/firsttris/pd200x-control/issues/new) &nbsp;·&nbsp; [Request a feature](https://github.com/firsttris/pd200x-control/issues/new) &nbsp;·&nbsp; [Documentation](https://firsttris.github.io/pd200x-control/)

<sub>License: <a href="LICENSE">GPL-3.0</a> · © Tristan Teufel and contributors<br>
Changed versions you pass on must offer their source code under the GPL; a commercial license without these obligations is available via <a href="https://teufel-it.de">teufel-it.de</a>.<br>
The USB protocol follows <a href="https://github.com/advnpzn/pd200x">pd200x</a> by advnpzn (MIT).<br>
pd200x-control is not affiliated with MAONO. MAONO and PD200X are trademarks of their owner.</sub>

</div>
