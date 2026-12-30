---
description: >-
  Short answers about pd200x-control and the Maono PD200X on Linux, and what to do when the microphone, PipeWire or the tray does not work.
---

# FAQ and troubleshooting

## Is there a Linux version of MAONO Link?

No, MAONO Link runs on Windows only. pd200x-control is an independent open-source app that speaks the
same USB protocol and sets the same things on Linux: gain, monitoring, noise cancellation, EQ
profiles and bands, compressor, limiter and the ring light.

It does not update the firmware; use MAONO Link on Windows for that.

## Can I import EQ presets from Maono's website?

Yes: **Sound → Import** reads MAONO Link's `.cfg` and `.equ` files, see
[Sound](app.md#sound).

## Does it work with the PD200XS?

Yes. The PD200X and PD200XS have the same USB id (`352f:0104`) and the same firmware interface.

## Does it work with the PD300X?

Partly, experimentally. The PD300X (`352f:0008`) is from the same family, with the same HID interface and
packets, but it keeps its settings in other registers.

| Setting | On the PD300X |
|---|---|
| Mute, gain, headphone volume | works |
| Live level and **Find my level** | works; the microphone does not send its level on its own, so the app asks ten times a second |
| Monitoring, noise cancellation, EQ, compressor, limiter, light | not mapped yet: switched off in the app, *unknown on this model* in `pd200x status` |

The registers were mapped with read-only sweeps before and after using the knob and tap-to-mute (thanks
to the tester in [issue #28](https://github.com/firsttris/pd200x-control/issues/28)). The EQ looks like
it is stored as computed filter coefficients rather than as bands.

**You have a PD300X and Windows?** A
[USB capture of MAONO Link](development.md#a-usb-capture-of-maono-link) would settle the rest. The udev
rule covers the PD300X.

## Does it work with the PD100X?

Experimentally, like the PD300X. The PD100X (`352f:0108`, and `352f:010c`, probably the PD100X RGB) speaks
the same protocol.

- **Works:** mute, gain (0–100), light on/off, colour and *Light follows mute*, with the same packets and
  registers as on the PD200X.
- **Not confirmed yet:** monitoring, EQ and the level. Tell us in
  [issue #25](https://github.com/firsttris/pd200x-control/issues/25) what works.

The udev rule covers both ids.

<details>
<summary>What is different inside</summary>

- [rgbman](https://github.com/Gr0niec/rgbman) drives its light with the same packets and registers. Its
  colours are numbered differently at the ends (0 is rainbow, 8 is white), and the app takes care of that.
- A USB capture of MAONO Link (thanks to the tester in issue #25) shows it writing those settings, so the
  app changes gain and mute on the PD100X again (it held back from v0.1.9 on).
- Unlike the PD200X, it acknowledges every command, and MAONO Link waits for that before it sends the next
  one. Since v0.1.14 the app does too, because commands crossing its state queries made the PD100X drop off
  USB while dragging the gain slider.

</details>

## Why is my microphone so quiet on Linux?

Because it is a dynamic microphone; over USB it is quiet on every system, even at full gain. Speak close
into the top, set the gain to 100 and the system volume above 100 %, or let **Find my level** do it:
[A quiet microphone](quiet-microphone.md).

## Is "Microphone volume (system)" the same as the volume in KDE or GNOME?

Yes. It is the volume of the microphone's PipeWire input, which every desktop's sound settings show.
The app only goes further than KDE's 150 %, up to 200 %.

## Why is my microphone volume back at 80 % after a call?

Teams, Slack and browsers use WebRTC's automatic gain control, which turns the system microphone volume
down during a call and does not restore it.

1. Turn on **Protect from apps** on the basics page (or run `pd200x protect on`): PulseAudio clients may
   then no longer change it. Your level inside the call stays fine, the apps adjust it internally.
2. Restart running browsers and call apps once: the restart of `pipewire-pulse` cuts their audio
   connection.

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

The system volume and the test recording use the PipeWire source of the PD200X. Check that it
appears under *Sources* in `wpctl status`. On a fresh plug-in it can take a second.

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

The microphone reports this setting with values that do not match what was written, so the app
remembers it itself. If you changed it in MAONO Link on Windows, set it once in the app.

### Where are the settings?

`~/.config/pd200x-control/settings.json`: your own profiles, the last EQ, dynamics and light the app
set, and the options. Delete the file to start fresh; the microphone keeps its own settings.
