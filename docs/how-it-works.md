---
description: >-
  How pd200x-control works: the USB HID protocol and registers of the microphone, PipeWire, the level finder and what is stored where.
---

# How it works

## The pieces

```mermaid
flowchart LR
  subgraph App["Desktop app (Tauri 2)"]
    UI["React UI<br/>Basics · Sound · Light"] -- "typed commands" --> Hub["hub/<br/>device, settings, PipeWire, recording"]
  end
  CLI["pd200x (CLI)"] --> Core
  Hub --> Core["pd200x-core"]
  Core -- "USB HID<br/>/dev/hidraw*" --> Mic["PD200X / PD200XS"]
  Core -- "wpctl, pw-dump" --> PW["PipeWire<br/>system volume"]
  Core -- "pw-record, pw-play" --> PW
  Core --> S["~/.config/pd200x-control/settings.json"]
```

- **`crates/core`** is the logic: the USB protocol, the live level, the system volume, the
  calibration, the recording analysis and the settings. Most of it is pure functions with tests; the
  hardware and the programs it runs are behind small traits, so the tests use a simulated microphone
  and fake programs.
- **`crates/cli`** is the `pd200x` command, a thin layer over the core.
- **`app/src-tauri`** exposes the core to the frontend as typed Tauri commands (tauri-specta writes
  `app/src/lib/bindings.ts`), watches for the microphone, and adds the tray.
- **`app/src`** is the React frontend: TanStack Router and Query, Tailwind, components in the
  shadcn/ui style, texts in German and English through Paraglide JS. Outside Tauri it runs against an
  in-memory mock backend.

## Startup visibility

The desktop app creates its main window invisible (`tauri.conf.json`) and decides after the tray setup
whether to show it:

- `--hidden` keeps it in the tray; without a tray, it opens the window.
- Window-state restoration keeps size and position but excludes visibility.
- The single-instance callback shows the existing window for normal launches and leaves it unchanged for
  `--hidden` launches.

## The USB protocol

The microphone is a USB audio device plus a HID interface for its settings (`352f:0104`). The app writes
and reads that HID interface through `/dev/hidraw*` – no driver, no libusb, no libudev.

### Packets

Every setting is a 16-bit **register**. A packet of 65 bytes either writes a value or asks for one:

| Packet | Bytes |
|---|---|
| write | `4B C4 0B 00 00 03 <register> <value> <checksum>` |
| query | `… 09 00 00 04 <register>` |

- The microphone answers queries with the same layout.
- The checksum is the negated sum of the bytes.
- The microphone also sends its level on its own, register `0x2034`, about 18 times a second; that is the
  live meter.

### One packet at a time

The PD100X acknowledges every command about 20 ms later (`C4 09 00 00 02 00 00 31 FF`), and MAONO Link
sends the next packet only after that. The app does the same: only one packet is in flight at a time, a
query waits for its answer and a command for its acknowledgement where the microphone sends one.

Commands crossing the state queries made the PD100X drop off USB while the gain slider was dragged
([#25](https://github.com/firsttris/pd200x-control/issues/25)).

### The PD300X's answers

Its HID report descriptor declares no report id, so its answers arrive without the leading `4B`
(`C4 0B 00 00 04 <register> …`), each one twice; the app reads both forms. It keeps its settings in other
registers (see [below](#the-pd300xs-registers)) and does not send its level on its own.

### Registers

| Registers | Meaning | Encoding |
|---|---|---|
| `0x2022` | mute | 0/1 |
| `0x2023` | gain | 0–100 |
| `0x2026`, `0x2027` | compressor on, threshold | 0/1, `2000 + dB × 10` |
| `0x202C`, `0x202D` | limiter on, threshold | 0/1, `2000 + dB × 10` |
| `0x2030` | headphone volume | 0–100 |
| `0x2031`, `0x2070` | monitoring (written together) | 2000/3000, 0 = on |
| `0x2034` | level (sent by the microphone) | `2000 + dB × 10` |
| `0x2036`–`0x2039` | light on, brightness, colour, linkage | 0/1, 0–100, 0–8, 0/1 |
| `0x203A`, `0x203B` | noise cancellation on, strength | 0/1, `(s + 120) × 10` |
| `0x204D`… | 7 EQ bands × (on, type, Hz, gain, Q) | gain `2000 + dB × 10`, Q × 100 |

### The PD300X's registers

Which register holds which setting is a table per model in `crates/core/src/registers.rs`. A setting that
is not mapped on a model is neither read nor written there, and the app shows it switched off.

For the PD300X, read-only sweeps of `0x2000`–`0x20FF` before and after using the knob and tap-to-mute
([#28](https://github.com/firsttris/pd200x-control/issues/28)) showed:

| Register | Meaning | Encoding |
|---|---|---|
| `0x2025` | mute (tap) | 0/1 |
| `0x2026` | gain (knob) | 0–100 |
| `0x2029` | level, only when asked; the app asks ten times a second | linear amplitude 0–32767 |
| `0x202C` | headphone volume (knob in headphone mode) | 0–100 |
| `0x2035` | knob mode | 0 = gain, 1 = headphone, 2 seen after muting |

- `0x2022` and `0x2023` (mute and gain on the PD200X) read 2 and 0 and never change there.
- From `0x2098` on the registers look like float32 biquad coefficients (high word first), so the PD300X
  probably keeps its EQ as computed filters rather than as bands.
- Monitoring, noise cancellation, EQ, compressor, limiter and light are not mapped yet.

### Where this comes from

[pd200x](https://github.com/advnpzn/pd200x) (advnpzn, MIT) worked out the packet layout, the registers and
the eight EQ presets from USB captures of MAONO Link. pd200x-control adds reading back the EQ, dynamics
and light (the microphone answers those queries too) and detects which preset the microphone has. The
linkage register reads back values that do not match what was written, so the app remembers that one
itself.

## MAONO Link's EQ files

The import (`crates/core/src/maono_preset.rs`) follows the files Maono offers for download.

- A `.cfg` is JSON. Its `curve_contains` is JSON text with `HPF`, `LPF` and the parametric `map_points`,
  each again JSON text with `frequence`, `Gain`, `Q`, `blnBypass` and `type` (0 peak, 1 low shelf, 2 high
  shelf; not the numbers of the firmware).
- A `.equ` is that curve alone, XORed with a fixed key and Base64-encoded.
- In `HPF` and `LPF` the type differs from file to file, so their place decides.

The export of an own profile writes a `.cfg`. It is checked against the import here, not against MAONO
Link itself.

## The system microphone volume

- **Find the source:** `pw-dump` (or `wpctl status -n` where `pw-dump` is missing), by its name,
  `alsa_input.usb-352f_PD200X…`.
- **Set it:** `wpctl set-volume <id> <volume>`. WirePlumber keeps it across restarts.
- **Scale:** PipeWire volumes are cubic. 1.75 means an amplitude of 1.75³ ≈ 5.36, that is +14.6 dB, which
  the desktops show as 175 %.

While the window is on screen, one `pw-dump` every two seconds gives the volume (`channelVolumes` of the
node, amplitudes), whether the source is muted and its state; in the tray PipeWire is left alone.

The microphone reports its level before this volume, so the app adds it: the live level and its target
zone are what apps get. `pd200x level` shows the microphone's own level.

When another program opens the microphone's ALSA device directly, PipeWire's node for it goes to the
`error` state ("Device or resource busy") and records silence. The app reads the node's state from the
same `pw-dump` and then says that another program is using the microphone.

### Protection from apps

WebRTC clients (Teams, Slack, browsers) change the source volume through the PulseAudio interface of
PipeWire.

- The switch writes a `pipewire-pulse` drop-in that gives every PulseAudio client the
  `block-source-volume` quirk, and restarts `pipewire-pulse`; drop-ins append to `pulse.rules`.
- `wpctl` talks to PipeWire directly and is not affected, so the app can still change the volume.
- The Flatpak writes the same file to the host's config folder but cannot restart `pipewire-pulse`; it
  shows the command instead (see [Installation](installation.md#flatpak)).

## The level finder

From five seconds of the microphone's level reports the app takes the 98th percentile as the speech peak
(a single bump or click does not count). The difference to −9 dB goes:

1. to the hardware gain first (0.42 dB per step, up to 100),
2. the rest to the system volume (up to +18 dB).

When it is too loud, the system volume comes down first.

## Dragging

While a slider or an EQ point is dragged the app shows the new value at once and sends one value at a
time, at most a dozen a second and always the last one (`app/src/lib/draft.ts`). It reads the state
back once the dragging has stopped.

## The app and the command line together

Both write `settings.json`, each time from what is in the file at that moment and under a lock
(`settings.lock`), so neither loses the other's changes. EQ, dynamics and light are saved as the
microphone has them, never filled up with defaults.

The app looks at the file once a second and before it changes or saves one of these. When someone else
saved it, it reads EQ, dynamics and light from the microphone again.

## The test recording

- `pw-record --target <PD200X source> --format s16 --rate 48000 --channels 1` writes a WAV file, one for A
  and one for B.
- They go to a private directory (mode 0700, made on the first recording) in the temporary folder.
- SIGINT stops it, after 30 seconds at the latest (the watcher checks that, also with another page open),
  so the WAV header is complete.
- The core reads it back for the peak, the RMS average and a 120-point waveform. `pw-play` plays it on the
  default output.

## What is stored where

| Where | What |
|---|---|
| The microphone | everything it can be set to; it keeps it without power |
| WirePlumber | the system microphone volume |
| `~/.config/pipewire/pipewire-pulse.conf.d/` | "Protect from apps", when it is on |
| `~/.config/pd200x-control/settings.json` | own EQ profiles, the last EQ, dynamics and light the app set, "light off while muted", the options (the Flatpak: below `~/.var/app/io.github.firsttris.pd200x-control/config/`) |
| The temporary folder | the test recordings A and B, until the app quits |
