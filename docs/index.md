---
title: Linux app for the Maono PD200X and PD200XS microphone
og_title: "pd200x-control: Linux app for the Maono PD200X and PD200XS microphone"
description: >-
  pd200x-control sets gain, monitoring, noise cancellation, EQ, compressor, limiter and the RGB ring
  light of the Maono PD200X and PD200XS on Linux, a MAONO Link alternative with a live level meter, a
  test recording and a level finder for quiet dynamic microphones.
hide:
  - navigation
  - toc
---

<!-- The page to pass on: what pd200x-control does, in pictures. Installing and the details are on
     the linked pages; the pictures come from the mock backend's demo data with just screenshots
     (development.md), each in the app's dark theme and as name-light.png in its light one. -->

<div class="showcase-hero" markdown>

<p class="showcase-kicker">Maono PD200X and PD200XS on Linux</p>

# Your Maono microphone, at home on Linux.

<p class="showcase-claim">Everything MAONO Link sets, on Linux: gain, monitoring, noise cancellation,
EQ, compressor, limiter and the RGB ring light. With a live level meter, a test recording and the right
level for a quiet dynamic microphone in five seconds.</p>

[Get started](installation.md){ .md-button .md-button--primary } [Source on GitHub](https://github.com/firsttris/pd200x-control){ .md-button }

<p class="showcase-hinweis" markdown>Free, open source, no daemon, no cloud. [All pages at a glance](overview.md)</p>

</div>

<div class="showcase-shot showcase-shot--hero" markdown>
![pd200x-control on Linux: live level meter, microphone gain at 100, system microphone volume at 175 %, headphone monitoring, noise cancellation and a test recording of the Maono PD200X](screenshot-basics-light.png#only-light){ width="1920" height="1290" }
![pd200x-control on Linux: live level meter, microphone gain at 100, system microphone volume at 175 %, headphone monitoring, noise cancellation and a test recording of the Maono PD200X](screenshot-basics.png#only-dark){ width="1920" height="1290" }
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Find my level</span>

## A quiet microphone, solved

Dynamic microphones are quiet over USB, even at full gain. Speak for five seconds, and the app
proposes the microphone gain and the system microphone volume (up to 200 %) that put your voice in
the target zone; it applies them when you agree.

[A quiet microphone](quiet-microphone.md)
</div>
<div class="showcase-shot showcase-shot--ganz" markdown>
![Find my level: the proposal for microphone gain and system volume for speech peaks at −9 dB](screenshot-calibrate-light.png#only-light){ width="690" height="432" loading="lazy" }
![Find my level: the proposal for microphone gain and system volume for speech peaks at −9 dB](screenshot-calibrate.png#only-dark){ width="690" height="432" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Test recording</span>

## Hear what others hear

Up to 30 seconds with waveform, peak, average and a verdict, recorded from PipeWire with the system
volume in it: exactly what Discord, OBS or a browser get, which the microphone's own monitoring
does not include.

[Test recording](app.md#test-recording)
</div>
<div class="showcase-shot showcase-shot--ganz" markdown>
![A test recording playing: waveform, peak −8.9 dB, average −24.9 dB, well balanced](screenshot-recording-light.png#only-light){ width="1464" height="368" loading="lazy" }
![A test recording playing: waveform, peak −8.9 dB, average −24.9 dB, well balanced](screenshot-recording.png#only-dark){ width="1464" height="368" loading="lazy" }
</div>
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Sound</span>

## The microphone's own EQ

The eight MAONO profiles with their curves, your own profiles, import of MAONO Link EQ files, a 7-band EQ
to drag, scroll or type, high-pass and low-pass, compressor and limiter. It all runs in the
microphone, without extra CPU.

[Sound](app.md#sound)
</div>
<div class="showcase-shot" markdown>
![The sound page: the eight Maono EQ profiles with their curves, the Natural profile on a 7-band EQ graph, compressor and limiter](screenshot-sound-light.png#only-light){ width="1920" height="1290" loading="lazy" }
![The sound page: the eight Maono EQ profiles with their curves, the Natural profile on a 7-band EQ graph, compressor and limiter](screenshot-sound.png#only-dark){ width="1920" height="1290" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Light</span>

## See at a glance whether people hear you

The RGB ring on or off, nine colours including rainbow, brightness, and **light off while muted**,
so a dark ring means nobody hears you.

[Light](app.md#light)
</div>
<div class="showcase-shot" markdown>
![The light page: a drawing of the PD200X on its boom arm with the RGB ring in cyan, nine colours and brightness](screenshot-light-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![The light page: a drawing of the PD200X on its boom arm with the RGB ring in cyan, nine colours and brightness](screenshot-light.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-center" markdown>

<span class="showcase-kicker">More</span>

## Everything around it

</div>

<div class="showcase-cards" markdown>
<div markdown>
**Command line**

`pd200x status`, `pd200x eq natural`, `pd200x light cyan` for scripts and hotkeys.
[Command line](command-line.md)
</div>
<div markdown>
**Tray**

Mute from the tray, and start hidden in the tray at login with `--hidden`.
[Tray](app.md#tray)
</div>
<div markdown>
**Protect from apps**

Stops Teams, Slack and browsers from turning the microphone volume down in a call.
[A quiet microphone](quiet-microphone.md)
</div>
<div markdown>
**More models**

PD200X and PD200XS; the PD100X and PD300X experimentally.
[FAQ](faq.md)
</div>
</div>

<div class="showcase-center" markdown>

## And why pd200x-control?

<p class="showcase-claim">MAONO Link runs on Windows only. Your microphone doesn't have to.</p>

</div>

<div class="showcase-cards showcase-cards--sechs" markdown>
<div markdown>
**Shows the real state**

Reads the settings from the microphone and recognises the active EQ profile.
</div>
<div markdown>
**Nothing in the background**

The microphone keeps its settings itself; close the app when you are done.
</div>
<div markdown>
**No driver**

Talks to the microphone through hidraw; a udev rule once, the packages bring it.
[Installation](installation.md)
</div>
<div markdown>
**Any distribution**

AppImage, .deb, .rpm and Flatpak for x86_64 Linux with PipeWire.
</div>
<div markdown>
**German and English**

Interface in both languages, light and dark theme.
</div>
<div markdown>
**Open source**

GPL-3.0; issues and pull requests welcome. [Development](development.md)
</div>
</div>

<div class="showcase-hero" markdown>

## Your microphone. <span class="showcase-akzent">Finally on Linux.</span>

<p class="showcase-claim">Download the package for your distribution from the <a href="https://github.com/firsttris/pd200x-control/releases/latest">latest release</a>, for example on Fedora:</p>

```bash
sudo dnf install ./pd200x-control-*.x86_64.rpm
```

[Install](installation.md){ .md-button .md-button--primary } [Source on GitHub](https://github.com/firsttris/pd200x-control){ .md-button }

</div>
