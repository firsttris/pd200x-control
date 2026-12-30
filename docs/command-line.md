---
description: >-
  Every command of pd200x, the command line tool for the Maono PD200X: gain, EQ, light, scenes, calibration, JSON status and exit codes.
---

# Command line

`pd200x` does everything the app does. [Install it](installation.md#the-command-line-tool), then:

```console
$ pd200x status
PD200X  connected
  Mute          off
  Gain          100 / 100
  Monitor       on
  Headphone     41 / 100
  Noise cancel  off (strength 34 / 40)
  Boost         +14.6 dB (PipeWire)
  Tone          natural, compressor off, limiter -3 dB
  Light         cyan, 70 %
```

It shares the settings with the app (`~/.config/pd200x-control/settings.json`), so both show the same
profiles, and a running app follows what `pd200x` changes within a second. A command changes only its own
setting: `pd200x compressor -9` leaves the EQ on the microphone as it is.

## Commands

### Status and level

```text
pd200x status [--json]            what the microphone reports and has, the system volume
pd200x level [--seconds 10]       live level meter in the terminal (before the system volume)
pd200x calibrate [--seconds 5] [--apply]
                                  measure your speech, propose gain and system volume
```

### Microphone and volume

```text
pd200x gain <0-100>               hardware gain
pd200x mute on|off|toggle
pd200x monitor on|off             headphone monitoring
pd200x headphone <0-100>          headphone volume
pd200x nc on|off|<0-40>           noise cancellation, or its strength (turns it on)
pd200x boost [<0-18>|off]         system microphone volume above 100 %, in dB; without a value shows it
pd200x protect [on|off]           keep apps (Teams, Slack, browsers) from changing the volume
```

### Sound and light

```text
pd200x eq list                    the presets and your own profiles
pd200x eq <preset|profile>        apply one: flat, low_cut, mid_boost, low_cut_mid_boost,
                                  bright, natural, classic, deep, or a profile name
pd200x compressor off|<-40…0>     compressor threshold in dB
pd200x limiter off|<-80…0>        limiter threshold in dB
pd200x light on|off|<colour>      white, red, orange, yellow, green, cyan, blue, purple, rainbow
pd200x light brightness <0-100>
pd200x light linkage on|off       light off while muted
pd200x restore                    send the saved sound and light to the microphone again
```

### Scenes

```text
pd200x scene list|<name>          the scenes, or set one (gain, volume, noise, sound and light)
pd200x scene save|delete <name>   save what is set now under a name, or delete that scene
```

## Examples

```console
$ pd200x calibrate
Speak normally into the microphone for 5 seconds …
Speech peaks at -21.5 dB.
Proposal: gain 100 / 100, boost +12.5 dB → peaks at about -9.0 dB.
Run with --apply to use it.

$ pd200x boost 14.6        # the 175 % from the desktop's sound settings
$ pd200x light cyan && pd200x light brightness 70
```

For scripts, `status --json` gives the live state, the system volume in dB (0 is 100 %), whether the
system muted the microphone and the settings:

```sh
pd200x status --json | jq '.live.gain'
```

## Exit codes and errors

`pd200x` exits with 0, or with 1 and a message on stderr:

- no microphone
- no permission (the [udev rule](installation.md#the-udev-rule) is missing)
- PipeWire tools missing
- a value out of range

## Without hardware

For trying it out and for the tests:

- `PD200X_SIMULATOR=1 pd200x status` runs against a simulated microphone.
- `PD200X_SIMULATOR=pd300x` simulates a PD300X.

On a PD300X, `pd200x status` names it and shows *unknown on this model* for what is not mapped there yet;
commands for those settings fail without changing anything.
