---
description: >-
  Short answers about pd200x-control and the Maono PD200X on Linux, and what to do when the microphone, PipeWire or the tray does not work.
---

# FAQ and troubleshooting

## Is there a Linux version of MAONO Link?

No, MAONO Link is Windows only. pd200x-control is an independent open-source app that sets the same things
on Linux. Firmware updates still need MAONO Link on Windows.

## Can I import EQ presets from Maono's website?

Yes: **Sound → Import** reads MAONO Link's `.cfg` and `.equ` files, see
[Sound](app.md#sound).

## Does it work with the PD200XS?

Yes. The PD200X and PD200XS have the same USB id (`352f:0104`) and the same firmware interface.

## Does it work with the PD300X?

Partly, experimentally (`352f:0008`).

| Setting | On the PD300X |
|---|---|
| Mute, gain, headphone volume, live level, **Find my level** | works |
| Monitoring, noise cancellation, EQ, compressor, limiter, light | not supported yet: switched off in the app, *unknown on this model* in `pd200x status` |

**You have a PD300X and Windows?** A [USB capture of MAONO Link](development.md#a-usb-capture-of-maono-link)
would settle the rest ([issue #28](https://github.com/firsttris/pd200x-control/issues/28)). Details:
[registers](how-it-works.md#the-pd300xs-registers).

## Does it work with the PD100X?

Experimentally (`352f:0108`, and `352f:010c`, probably the PD100X RGB).

- **Works:** mute, gain, light on/off, colour and light off while muted. Use v0.1.14 or newer: before,
  dragging the gain slider could make the PD100X drop off USB.
- **udev rule:** covers both ids, and the PD300X.
- **Not confirmed yet:** monitoring, EQ and the level. Tell us in
  [issue #25](https://github.com/firsttris/pd200x-control/issues/25) what works.

## Why is my microphone so quiet on Linux?

It is a dynamic microphone, quiet over USB on every system. What helps:
[A quiet microphone](quiet-microphone.md).

## Is "Microphone volume (system)" the same as the volume in KDE or GNOME?

Yes. It is the volume of the microphone's PipeWire input, which every desktop's sound settings show.
The app only goes further than KDE's 150 %, up to 200 %.

## Why is my microphone volume back at 80 % after a call?

Teams, Slack and browsers turn the system volume down in a call and do not restore it.

1. Turn on **Protect from apps** on the basics page, or run `pd200x protect on`.
2. Restart running browsers and call apps once.

## Does the app have to keep running?

No. The microphone stores its settings itself; the system volume is kept by WirePlumber. Close the
app when you are done.

## Does it work with XLR?

The app's settings apply to the USB connection only. Over XLR the microphone is a plain dynamic
microphone for your audio interface.

## Does it work with PulseAudio?

The microphone settings, EQ and light work everywhere. The system microphone volume and the test
recording need PipeWire (`wpctl`, `pw-record`, `pw-play`); without them the app says so next to the
control.

## Troubleshooting

### "No PD200X found"

- Is the microphone connected over **USB** (not only XLR)?
- `lsusb | grep 352f` should list `PD200X Podcast Microphone`. If not, try another cable or port.

### "No permission for the microphone"

The [udev rule](installation.md#the-udev-rule) is missing or the microphone was not plugged in again
after installing it. Check with `ls -l /dev/hidraw*` and
`grep -l PD200X /sys/class/hidraw/*/device/uevent`.

### "PipeWire does not know the microphone as an input"

Check that the PD200X appears under *Sources* in `wpctl status`. On a fresh plug-in it can take a second.

### "wpctl or pw-dump is missing"

Install your distribution's PipeWire tools (`pipewire-utils` on Fedora, `pipewire-bin` and
`wireplumber` on Debian/Ubuntu).

### The test recording fails

`pw-record` and `pw-play` must be installed (they come with the PipeWire tools). The recording uses
the PD200X directly, not the default microphone.

### The tray icon is missing

The desktop needs a StatusNotifier tray (KDE has one; on GNOME install the AppIndicator extension).
Without one, the app runs without a tray and closing the window quits it.

### "Light off while muted" shows the wrong state

The microphone cannot report this setting reliably, so the app remembers it. If you changed it in MAONO
Link, set it once in the app.

### Where are the settings?

`~/.config/pd200x-control/settings.json`: your own profiles, the last EQ, dynamics and light the app
set, and the options. Delete the file to start fresh; the microphone keeps its own settings.
