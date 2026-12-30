---
description: >-
  Install pd200x-control on Linux: AppImage, .deb, .rpm, Flatpak or the command line tool, the udev rule for the microphone and how to uninstall.
---

# Installation

Download the file for your system from the
[latest release](https://github.com/firsttris/pd200x-control/releases/latest) and install it:

| Your system | File | [udev rule](#the-udev-rule) |
|---|---|---|
| Debian, Ubuntu, Linux Mint | [.deb](#deb-debian-ubuntu-linux-mint) | included |
| Fedora, openSUSE | [.rpm](#rpm-fedora-opensuse) | included |
| any distribution | [AppImage](#appimage-any-distribution) | set it up once |
| any distribution | [Flatpak](#flatpak) | set it up once |

pd200x-control runs on Linux with PipeWire (Fedora, Ubuntu 22.10 and later, Debian 12, Arch, openSUSE,
Bazzite, …) under KDE, GNOME or any other desktop.

## AppImage (any distribution)

```sh
chmod +x pd200x-control_*_amd64.AppImage
./pd200x-control_*_amd64.AppImage
```

Set up the [udev rule](#the-udev-rule) once, so your user may talk to the microphone.

## .deb (Debian, Ubuntu, Linux Mint)

```sh
sudo apt install ./pd200x-control_*_amd64.deb
```

The package installs the udev rule; plug the microphone in again afterwards.

## .rpm (Fedora, openSUSE)

```sh
sudo dnf install ./pd200x-control-*.x86_64.rpm
```

The package installs the udev rule; plug the microphone in again afterwards.

## Flatpak

1. Add Flathub once, for the GNOME runtime:

    ```sh
    flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    ```

2. Install and start:

    ```sh
    flatpak install --user ./pd200x-control_*_x86_64.flatpak
    flatpak run io.github.firsttris.pd200x-control
    ```

3. Set up the [udev rule](#the-udev-rule): a Flatpak cannot install it.

The command line tool is inside: `flatpak run --command=pd200x io.github.firsttris.pd200x-control status`.

What is different in the sandbox:

- **Settings** live in `~/.var/app/io.github.firsttris.pd200x-control/config/pd200x-control/`. The
  settings of a native installation (`~/.config/pd200x-control/`) are not taken over; the
  microphone keeps its own settings anyway.
- **Protect from apps** writes its file to the host's `~/.config/pipewire/pipewire-pulse.conf.d/`
  as the native app does, but cannot restart `pipewire-pulse` from the sandbox. The app shows the
  command, `systemctl --user restart pipewire-pulse`; logging in again does the same.
- **The system microphone volume** needs WirePlumber 0.5 or newer on the host (Fedora 40, Ubuntu
  24.10, Debian 13, Arch, Bazzite and later). With WirePlumber 0.4 (Ubuntu 24.04, Debian 12) the
  volume stays where it is when set from the Flatpak; use the `.deb` there.

## The udev rule

The `.deb` and `.rpm` install it; with everything else, set it up yourself. The app talks to the microphone through its `/dev/hidraw*`
device, which many systems only let root open. The rule gives the logged-in user access to the PD200X
and nothing else.

1. Install it:

    ```sh
    curl -LO https://raw.githubusercontent.com/firsttris/pd200x-control/main/packaging/70-pd200x.rules
    sudo cp 70-pd200x.rules /etc/udev/rules.d/
    sudo udevadm control --reload-rules && sudo udevadm trigger
    ```

2. Unplug the microphone and plug it in again.

Without the rule the app shows "No permission for the microphone" with these commands.

> [!IMPORTANT]
> Up to v0.1.9 the rule was called `99-pd200x.rules`, which did nothing on some systems (Arch, CachyOS,
> Ubuntu-based ones). If you installed that one, run `sudo rm /etc/udev/rules.d/99-pd200x.rules` and the
> commands above.

The rule's number has to stay below 73: `TAG+="uaccess"` only takes effect when it is set before
`73-seat-late.rules` grants the access.

> [!NOTE]
> **Immutable systems (Bazzite, Silverblue, Kinoite):** `/etc/udev/rules.d/` is writable here too; the
> commands above work as they are. Use the Flatpak or the AppImage, or build in a toolbox
> (see [Development](development.md)).

## The command line tool

The CLI `pd200x` does everything the app does, from a terminal or a script:

```sh
tar -xzf pd200x-cli-*-x86_64-linux.tar.gz
install -m 755 pd200x ~/.local/bin/
pd200x status
```

See [Command line](command-line.md).

## What else is needed

- **PipeWire tools** for the system microphone volume and the test recording: `wpctl`, `pw-record`,
  `pw-play` (and `pw-dump`, which is optional). They come with PipeWire and WirePlumber on every
  distribution that uses PipeWire; the Flatpak brings its own.
- **A tray** is optional. On desktops with a StatusNotifier tray (KDE, GNOME with the AppIndicator
  extension) the app adds an icon with mute, open and quit; it needs `libayatana-appindicator3`,
  which the AppImage brings along. Without it, closing the window quits the app.

## Building from source

See [Development](development.md): `just setup && just build`, or `just install` to put the AppImage
and the CLI into `~/.local/bin` with a desktop entry.

## Uninstalling

1. Remove the app: delete the AppImage, or run `sudo apt remove pd200x-control`,
   `sudo dnf remove pd200x-control` or `flatpak uninstall --delete-data io.github.firsttris.pd200x-control`.
2. Delete the settings in `~/.config/pd200x-control/`.
3. If you installed the udev rule by hand, delete `/etc/udev/rules.d/70-pd200x.rules`
   (`99-pd200x.rules` up to v0.1.9).

The microphone keeps its settings.
