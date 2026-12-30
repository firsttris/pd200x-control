---
description: >-
  Every page and control of the pd200x-control app: basics, test recording, sound and EQ, light, scenes, menu and tray.
---

# The app

Three pages, switched at the top: **Basics**, **Sound** and **Light**. The chip next to the name says
which model is connected. Plug it in at any time; the app finds it within a second and
reads its settings.

On a model whose register for a setting is not known yet (on the PD300X: monitoring, noise
cancellation, EQ, compressor, limiter and the light), that control is switched off with a short note
instead of showing a value that means something else; see the
[FAQ](faq.md#does-it-work-with-the-pd300x).

When another program holds the microphone, PipeWire cannot record from it and calls and test
recordings stay silent; a note at the top says so until that program lets go of it.

Changes go to the microphone at once, and it keeps them itself, also without the app and after
unplugging.

## Basics

![The basics page with the live level, gain, system microphone volume, headphones, noise cancellation and the test recording](screenshot-basics.png)

**Live level** (left, in a small window on top): how loud apps hear you, in dBFS. That is the level
the microphone reports about 18 times a second, moved by the system volume. The lone segment is the
peak of the last one and a half seconds. Speech peaks belong in the green target zone, −12 to −6 dB:
loud enough for every call and recording, with room before it clips. Blue is quieter than that,
yellow louder, red about to clip.

**Mute**: the same as the button on the microphone; its LED turns red. On the other pages the button
is at the top.

**Microphone gain** is the preamp in the microphone, 0 to 100 (about 0 to +42 dB). The distances
under the slider are MAONO's rule of thumb: the closer you speak, the less gain you need. At 100 the
app reminds you that only the system volume gives more.

**Microphone volume (system)** is the volume of the microphone's input in PipeWire, the same control
your desktop's sound settings show (KDE, GNOME, …). Above 100 % it amplifies in software; 175 % is
+14.6 dB. Change it here or there, both show the same value. When it is below 100 %, because an app
turned it down, a note says so and puts it back to 100 %. When the microphone is muted in the
system's sound settings, a note on every page says that and lifts it; that is another switch than
the mute button on the microphone. See [A quiet microphone](quiet-microphone.md).

**Protect from apps**: Teams, Slack and browsers (WebRTC's automatic gain control) turn the system
microphone volume down during a call and leave it there, so after a call you are quiet again
everywhere else. With this switch on they cannot change it any more; they adjust your level inside
the call as before. The control in the system's sound settings cannot change it then either, only
this app. It writes `~/.config/pipewire/pipewire-pulse.conf.d/90-pd200x-control.conf` and restarts
`pipewire-pulse`, so sound stops for a moment when switching; the app asks first. The Flatpak cannot
restart it and names the command in that question instead. Restart running
browsers and call apps (Teams, Slack, Discord) once afterwards, or they will not find the microphone.

**Find my level**: speak for five seconds the way you usually do. The app measures your peaks and
proposes gain and system volume so they land near −9 dB. It raises the hardware gain first (it adds
less noise) and only then the system volume. Nothing changes until you press **Apply**.

![The level finder's proposal: gain 100, system volume 175 %, peaks after at −9 dB](screenshot-calibrate.png)

**Headphones**: *Monitoring* routes the microphone straight to the headphone jack on the microphone,
without delay; *Volume* is the headphone level (the knob on the microphone changes it too). The
switch on the bottom of the microphone turns monitoring on and off as well.

**Noise**: the microphone's own noise cancellation and its strength, 0 to 40.

### Test recording

![A test recording playing: its waveform, peak −8.9 dB, average −24.9 dB, "well balanced"](screenshot-recording.png)

Records up to 30 seconds and plays it back on your normal output. The recording comes from PipeWire,
so it contains the system volume and sounds like what others get in Discord, OBS or a browser. The
microphone's own monitoring cannot do that: it comes from the microphone before the computer.

After recording you see the peak and the average in dB and a short verdict: *rather quiet*, *well
balanced* or *very loud*. The waveform is scaled to the loudest part, so quiet recordings show their
shape too. The recordings are temporary files that are deleted when the app quits.

To hear what a change does, make a second recording: pick **B**, change the EQ, the noise
cancellation or the distance, say the same again, and switch between **A** and **B** while it
plays.

## Sound

![The sound page: eight profiles with their curves, the "Natural" profile on the EQ graph with band 3 selected, compressor and limiter](screenshot-sound.png)

**Sound profile**: the eight profiles MAONO Link offers (Flat, Low cut, Mid boost, Low cut + mid boost,
Bright, Natural, Classic, Deep), each with its curve, and your own profiles. A click sends it to the
microphone. When the app connects, it recognises which profile the microphone has.

**Own profile** saves the current EQ under a name. The buttons on an own profile save it as a
file, rename and delete it; a deleted one can be taken back with **Undo** for a few seconds. The file
is a `.cfg` like MAONO Link's, for a backup, another computer or somebody else; **Import** reads it
again.

**Import** adds EQ files of MAONO Link as own profiles, several at once if you like; click a new
profile to send it to the microphone. It reads:

- `.cfg`, which Maono offers with its [EQ guide for the PD200W](https://faq.maono.com/docs/PD200W-microphone-eq)
  (unzip the package first). These have the same seven bands as the PD200X.
- `.equ`, which Maono offers for the PD300X in its
  [download center](https://www.maono.com/pages/maono-software-download-center). These
  have ten bands plus the filters; they are imported when at most five of the ten do
  something, otherwise the app says so and leaves them out.

Levels beyond ±12 dB are limited to what the microphone takes. A preset made for another microphone
sounds different on yours; use it as a starting point.

**Equalizer**: the curve is computed from the bands the way the microphone's DSP applies them. Drag a
point: left and right changes the frequency, up and down the level; the mouse wheel over a
point changes its Q. Points of bands at the same frequency stand side by side. The arrow keys move a
point that has the focus. Below the graph, pick a band and type exact
values: type (peak, low shelf, high shelf), frequency, level and Q. HP and LP are the high-pass and
low-pass filters; only their frequency can be changed. Once you change a band, the EQ is a
"custom setting"; **Reset** then sets Flat (on a profile it sends the profile again).

**Compressor** evens out loud and quiet; **Limiter** stops peaks above its ceiling. Both take a
threshold in dB, like in MAONO Link.

![The sound page in the light theme with the "Natural" profile](screenshot-sound-light.png)

The app follows the system's light or dark theme.

## Light

![The light page: a drawing of the microphone on its arm with the ring in cyan, colour choice, brightness and "light off while muted"](screenshot-light.png)

The ring light on or off, nine colours (including a rainbow) and the brightness. **Light off while
muted** turns the ring dark whenever the microphone is muted, so you see at a glance whether people
can hear you.

## Scenes

A scene keeps the gain, the system volume, noise cancellation, the sound (EQ, compressor, limiter)
and the light under a name, say *Meeting* and *Stream*. **Scenes** at the top saves the current
settings and switches between the saved ones; so does the tray menu, and `pd200x scene` on the
[command line](command-line.md). The button shows the name of the scene that is set. Saving under a
name that exists replaces that scene; a deleted one can be taken back with **Undo**. Mute,
monitoring and the headphone volume are not part of a scene.

## Menu

- **Send sound and light again when plugged in**: off by default, because the microphone keeps its
  settings. Turn it on if yours forgets them; the app then sends the EQ, compressor, limiter and
  light it last set whenever the microphone is plugged in.
- **Start in the tray at login**: off by default. It writes
  `~/.config/autostart/pd200x-control.desktop`, which the desktop's autostart settings show too. The
  Flatpak cannot write there; add the app in the system's autostart settings instead, with the
  command under [Start in the tray](#start-in-the-tray).
- **Keyboard shortcut for mute**: shows the command to bind to a key, see [below](#mute-with-a-key).
- **Language**: like the system, German or English.
- **About**: version, license and source.

## Tray

Where the desktop has a tray, the app adds an icon with **Muted**, the [scenes](#scenes),
**Open window** and **Quit**.
While the microphone is muted, by the app or by its own button, the icon has a red bar and **Muted**
a check mark. Closing the window then keeps the app in the tray; quit it from there.

### Start in the tray

Use `pd200x-control --hidden` with a native package, `pd200x-control.AppImage --hidden` after
`just install`, or `flatpak run io.github.firsttris.pd200x-control --hidden`. The menu's **Start in
the tray at login** sets this up; for the Flatpak, add the command to your desktop's startup
applications.

The initial window stays invisible while the tray is created. Saved window visibility does not
reopen it. **Open window** in the tray or a normal application launch shows the existing instance;
a second launch with `--hidden` leaves it as it is. If the tray library is unavailable or tray
creation fails, the app shows its window so it remains accessible.

The app cannot tell whether the desktop shows tray icons. GNOME shows them only with the
AppIndicator extension (Ubuntu ships it, Fedora Workstation does not); without it a `--hidden` start
runs with neither window nor icon. Start the app normally from the launcher to open its window.

### Mute with a key

Keyboard shortcuts belong to the desktop, so bind a key there to this command, which the menu's
**Keyboard shortcut for mute** shows for your installation:

```sh
pd200x-control --toggle-mute
```

It mutes the microphone and unmutes it again, whether the window is open, the app is in the tray or
it is not running.

- **KDE**: System Settings → Keyboard → Shortcuts → Add New → Command. The app's entry in the launcher
  also has **Toggle mute** in its context menu.
- **GNOME**: Settings → Keyboard → Keyboard Shortcuts → Custom Shortcuts.

With the command line tool installed, `pd200x mute toggle` does the same.
