---
description: >-
  Every page and control of the pd200x-control app: basics, test recording, sound and EQ, light, scenes, menu and tray.
---

# The app

Three pages, switched at the top: **Basics**, **Sound** and **Light**. Changes go to the microphone at
once, and it keeps them itself, also without the app and after unplugging.

The chip next to the name says which model is connected. Plug it in at any time; the app finds it within a
second and reads its settings, also what you changed with MAONO Link on Windows or with the knob on the
microphone.

> [!NOTE]
> **PD300X:** monitoring, noise cancellation, EQ, compressor, limiter and the light are not known yet.
> These controls are switched off with a short note instead of showing a value that means something else;
> see the [FAQ](faq.md#does-it-work-with-the-pd300x).

> [!WARNING]
> When another program holds the microphone, PipeWire cannot record from it, and calls and test
> recordings stay silent. A note at the top says so until that program lets go of it.

## Basics

![The basics page with the live level, gain, system microphone volume, headphones, noise cancellation and the test recording](screenshot-basics.png)

### Live level

The small window on the left shows how loud apps hear you, in dBFS: the level the microphone reports
about 18 times a second, moved by the system volume. The lone segment is the peak of the last one and a
half seconds.

| Colour | Speech peaks |
|---|---|
| Blue | quieter than the target |
| Green | in the target zone, −12 to −6 dB: loud enough for every call and recording, with room before it clips |
| Yellow | louder |
| Red | about to clip |

### Mute

The same as the button on the microphone; its LED turns red. On the other pages the button is at the top.

### Microphone gain

The preamp in the microphone, 0 to 100 (about 0 to +42 dB). The distances under the slider are MAONO's
rule of thumb: the closer you speak, the less gain you need. At 100 the app reminds you that only the
system volume gives more.

### Microphone volume (system)

The volume of the microphone's input in PipeWire, the same control your desktop's sound settings show
(KDE, GNOME, …). Change it here or there, both show the same value. Above 100 % it amplifies in software;
175 % is +14.6 dB. See [A quiet microphone](quiet-microphone.md).

- Below 100 %, because an app turned it down, a note says so and puts it back to 100 %.
- Muted in the system's sound settings, a note on every page says so and lifts it. That is another switch
  than the mute button on the microphone.

### Protect from apps

Teams, Slack and browsers (WebRTC's automatic gain control) turn the system microphone volume down during
a call and leave it there, so afterwards you are quiet everywhere else. With this switch on they cannot
change it any more; they adjust your level inside the call as before.

- The control in the system's sound settings cannot change the volume then either, only this app.
- Switching writes `~/.config/pipewire/pipewire-pulse.conf.d/90-pd200x-control.conf` and restarts
  `pipewire-pulse`, so sound stops for a moment; the app asks first. The Flatpak cannot restart it and
  names the command in that question instead.

> [!IMPORTANT]
> Restart running browsers and call apps (Teams, Slack, Discord) once after switching, or they will not
> find the microphone.

### Find my level

1. Press **Find my level** and speak for five seconds the way you usually do.
2. The app measures your peaks and proposes gain and system volume so they land near −9 dB. It raises the
   hardware gain first (it adds less noise) and only then the system volume.
3. Press **Apply**. Nothing changes before.

![The level finder's proposal: gain 100, system volume 175 %, peaks after at −9 dB](screenshot-calibrate.png)

### Headphones and noise

- **Monitoring** routes the microphone straight to the headphone jack on the microphone, without delay.
  The switch on the bottom of the microphone turns it on and off as well.
- **Volume** is the headphone level; the knob on the microphone changes it too.
- **Noise** is the microphone's own noise cancellation and its strength, 0 to 40.

### Test recording

![A test recording playing: its waveform, peak −8.9 dB, average −24.9 dB, "well balanced"](screenshot-recording.png)

Record up to 30 seconds and hear it on your normal output. The recording comes from PipeWire, so it
contains the system volume and sounds like what others get in Discord, OBS or a browser. The microphone's
own monitoring cannot do that: it comes from the microphone before the computer.

- Afterwards you see the peak and the average in dB and a verdict: *rather quiet*, *well balanced* or
  *very loud*.
- The waveform is scaled to the loudest part, so quiet recordings show their shape too.
- The recordings are temporary files that are deleted when the app quits.

**Compare two:** to hear what a change does, pick **B**, change the EQ, the noise cancellation or the
distance, say the same again, and switch between **A** and **B** while it plays.

## Sound

![The sound page: eight profiles with their curves, the "Natural" profile on the EQ graph with band 3 selected, compressor and limiter](screenshot-sound.png)

### Sound profiles

The eight profiles MAONO Link offers (Flat, Low cut, Mid boost, Low cut + mid boost, Bright, Natural,
Classic, Deep), each with its curve, and your own. A click sends one to the microphone. When the app
connects, it recognises which profile the microphone has.

### Own profiles

**Own profile** saves the current EQ under a name. Its buttons:

- save it as a `.cfg` file like MAONO Link's, for a backup, another computer or somebody else; **Import**
  reads it again
- rename it
- delete it; **Undo** brings it back for a few seconds

### Import MAONO Link EQ files

**Import** adds EQ files of MAONO Link as own profiles, several at once if you like; click a new profile to
send it to the microphone.

| File | Where Maono offers it | What happens |
|---|---|---|
| `.cfg` | with its [EQ guide for the PD200W](https://faq.maono.com/docs/PD200W-microphone-eq) (unzip the package first) | the same seven bands as the PD200X |
| `.equ` | for the PD300X in its [download center](https://www.maono.com/pages/maono-software-download-center) | ten bands plus the filters; imported when at most five of the ten do something, otherwise the app says so and leaves them out |

Levels beyond ±12 dB are limited to what the microphone takes. A preset made for another microphone sounds
different on yours; use it as a starting point.

### Equalizer

Five parametric bands, a high-pass (HP) and a low-pass (LP). The curve is computed from them the way the
microphone's DSP applies them.

| To change | Do this |
|---|---|
| frequency and level | drag a point left/right and up/down, or use the arrow keys on a focused point |
| Q | turn the mouse wheel over a point |
| exact values | pick a band below the graph and type: type (peak, low shelf, high shelf), frequency, level, Q |

- Points of bands at the same frequency stand side by side.
- HP and LP only have a frequency to change.
- Once you change a band, the EQ is a "custom setting". **Reset** then sets Flat (on a profile it sends the
  profile again).

### Compressor and limiter

**Compressor** evens out loud and quiet; **Limiter** stops peaks above its ceiling. Both take a threshold
in dB, like in MAONO Link.

![The sound page in the light theme with the "Natural" profile](screenshot-sound-light.png)

The app follows the system's light or dark theme.

## Light

![The light page: a drawing of the microphone on its arm with the ring in cyan, colour choice, brightness and "light off while muted"](screenshot-light.png)

- The ring light on or off, nine colours (including a rainbow) and the brightness.
- **Light off while muted** turns the ring dark whenever the microphone is muted, so you see at a glance
  whether people can hear you.

## Scenes

A scene keeps a set of settings under a name, say *Meeting* and *Stream*:

- **Part of a scene:** gain, system volume, noise cancellation, sound (EQ, compressor, limiter) and light
- **Not part:** mute, monitoring and headphone volume

**Scenes** at the top saves the current settings and switches between the saved ones; so does the tray
menu, and `pd200x scene` on the [command line](command-line.md). The button shows the name of the scene
that is set. Saving under a name that exists replaces that scene; **Undo** brings back a deleted one.

## Menu

| Entry | What it does |
|---|---|
| **Send sound and light again when plugged in** | Off by default, because the microphone keeps its settings. Turn it on if yours forgets them; the app then sends the EQ, compressor, limiter and light it last set whenever the microphone is plugged in. |
| **Start in the tray at login** | Off by default. See [Start in the tray](#start-in-the-tray). |
| **Keyboard shortcut for mute** | Shows the command to bind to a key, see [Mute with a key](#mute-with-a-key). |
| **Language** | Like the system, German or English. |
| **About** | Version, license and source. |

## Tray

Where the desktop has a tray, the app adds an icon with **Muted**, the [scenes](#scenes),
**Open window** and **Quit**.

- While the microphone is muted, by the app or by its own button, the icon has a red bar and **Muted**
  a check mark.
- Closing the window keeps the app in the tray; quit it from there.

### Start in the tray

The menu's **Start in the tray at login** writes `~/.config/autostart/pd200x-control.desktop`, which the
desktop's autostart settings show too. By hand, start the app with `--hidden`:

| Installed as | Command |
|---|---|
| native package | `pd200x-control --hidden` |
| `just install` | `pd200x-control.AppImage --hidden` |
| Flatpak | `flatpak run io.github.firsttris.pd200x-control --hidden` |

The Flatpak cannot write the autostart file; add its command to your desktop's startup applications.

> [!WARNING]
> The app cannot tell whether the desktop shows tray icons. GNOME shows them only with the AppIndicator
> extension (Ubuntu ships it, Fedora Workstation does not); without it a `--hidden` start runs with neither
> window nor icon. Start the app normally from the launcher to open its window.

- The window stays invisible while the tray is created; a saved window state does not reopen it.
- **Open window** in the tray or a normal start shows the running app; a second start with `--hidden`
  leaves it as it is.
- If the tray library is missing or the tray cannot be created, the app shows its window.

### Mute with a key

Keyboard shortcuts belong to the desktop, so bind a key there to this command, which the menu's
**Keyboard shortcut for mute** shows for your installation:

```sh
pd200x-control --toggle-mute
```

It mutes and unmutes, whether the window is open, the app is in the tray or it is not running.

- **KDE**: System Settings → Keyboard → Shortcuts → Add New → Command. The app's entry in the launcher
  also has **Toggle mute** in its context menu.
- **GNOME**: Settings → Keyboard → Keyboard Shortcuts → Custom Shortcuts.

With the command line tool installed, `pd200x mute toggle` does the same.
