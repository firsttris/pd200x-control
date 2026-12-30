---
title: Overview
description: >-
  All pages of the pd200x-control documentation at a glance: installation, the app, a quiet microphone,
  command line, FAQ, how it works and development.
---

# Overview

pd200x-control controls the **Maono PD200X and PD200XS** USB microphones on Linux, and
experimentally the [PD100X and PD300X](faq.md#does-it-work-with-the-pd100x). MAONO's own app,
MAONO Link, runs on Windows only.

Also as a website with search: **https://firsttris.github.io/pd200x-control/**

![The basics page: live level meter, microphone gain at 100, the system microphone volume at 175 %, headphone monitoring, noise cancellation and a test recording that is playing](screenshot-basics.png)

| | |
|---|---|
| [Installation](installation.md) | AppImage, .deb, .rpm, Flatpak, the CLI, the udev rule, building from source |
| [The app](app.md) | every page: basics, sound, light, the menu and the tray |
| [A quiet microphone](quiet-microphone.md) | why the PD200X is quiet on Linux and how to get a good level |
| [Command line](command-line.md) | every `pd200x` command |
| [FAQ and troubleshooting](faq.md) | short answers and what to do when something does not work |
| [How it works](how-it-works.md) | the USB protocol, PipeWire, what is stored where, the architecture |
| [Development](development.md) | setup, `just` recipes, tests, the mock backend, screenshots, releases |

## In one minute

- **Everything MAONO Link sets:** gain, mute, headphone monitoring and volume, noise cancellation,
  the microphone's eight EQ profiles, a 7-band EQ (five parametric bands, high-pass, low-pass),
  compressor, limiter and the ring light.
- **Shows the real state:** the app asks the microphone for its settings when it is plugged in, also
  after you changed something with MAONO Link on Windows or with the knob on the microphone.
- **For a quiet dynamic microphone:** it shows where your voice peaks, raises the system's microphone
  volume above 100 % and finds the right setting from five seconds of speech.
- **Hear what others hear:** the test recording contains the system volume, which the microphone's
  headphone monitoring does not.
- **Nothing in the background:** the microphone keeps its settings itself. There is no daemon and no
  cloud.
