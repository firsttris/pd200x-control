---
description: >-
  Install pd200x-control on Linux: AppImage, .deb, .rpm, Flatpak or the command line tool, the udev rule for the microphone and how to uninstall.
---

# Installation

Download the file for your system from the
[latest release](https://github.com/firsttris/pd200x-control/releases/latest). You need Linux with PipeWire
(Fedora, Ubuntu 22.10 and later, Debian 12, Arch, openSUSE, Bazzite, …); any desktop works.

| Your system | File | [udev rule](#the-udev-rule) |
|---|---|---|
| Debian, Ubuntu, Linux Mint | [.deb](#deb-debian-ubuntu-linux-mint) | included |
| Fedora, openSUSE | [.rpm](#rpm-fedora-opensuse) | included |
| any distribution | [AppImage](#appimage-any-distribution) | set it up once |
| any distribution | [Flatpak](#flatpak) | set it up once |

On immutable systems (Bazzite, Silverblue, Kinoite), take the Flatpak or the AppImage.

## AppImage (any distribution)

```sh
chmod +x pd200x-control_*_amd64.AppImage
./pd200x-control_*_amd64.AppImage
```

Then set up the [udev rule](#the-udev-rule).

## .deb (Debian, Ubuntu, Linux Mint)

```sh
sudo apt install ./pd200x-control_*_amd64.deb
```

Plug the microphone in again afterwards.

## .rpm (Fedora, openSUSE)

```sh
sudo dnf install ./pd200x-control-*.x86_64.rpm
```

Plug the microphone in again afterwards.

## Flatpak

```sh
# once, for the GNOME runtime
flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user ./pd200x-control_*_x86_64.flatpak
flatpak run io.github.firsttris.pd200x-control
```

Then set up the [udev rule](#the-udev-rule). The command line tool is inside:
`flatpak run --command=pd200x io.github.firsttris.pd200x-control status`.

What is different from the other packages:

- **Settings** are in `~/.var/app/io.github.firsttris.pd200x-control/config/pd200x-control/`; those in
  `~/.config/pd200x-control/` are not taken over.
- **Protect from apps**: after switching it, restart `pipewire-pulse` yourself with
  `systemctl --user restart pipewire-pulse` (or log in again).
- **The system microphone volume** needs WirePlumber 0.5 or newer (Fedora 40, Ubuntu 24.10, Debian 13,
  Arch, Bazzite and later). With 0.4 (Ubuntu 24.04, Debian 12) the volume
  stays unchanged; use the `.deb` there.

## The udev rule

Without it, the app shows "No permission for the microphone". The `.deb` and `.rpm` install it; otherwise:

1. Install it:

    ```sh
    curl -LO https://raw.githubusercontent.com/firsttris/pd200x-control/main/packaging/70-pd200x.rules
    sudo cp 70-pd200x.rules /etc/udev/rules.d/
    sudo udevadm control --reload-rules && sudo udevadm trigger
    ```

2. Plug the microphone in again.

It gives the logged-in user access to these Maono microphones (PD200X, PD200XS, PD300X, PD100X) and
nothing else. This works on immutable systems
(Bazzite, Silverblue, Kinoite) too.

> [!IMPORTANT]
> Up to v0.1.9 the rule was called `99-pd200x.rules`, which did nothing on some systems (Arch, CachyOS,
> Ubuntu-based ones). If you installed it, run `sudo rm /etc/udev/rules.d/99-pd200x.rules`, then the steps
> above.

<details>
<summary>If you rename the rule</summary>

Its number has to stay below 73: `TAG+="uaccess"` only takes effect before `73-seat-late.rules`.

</details>

## The command line tool

```sh
tar -xzf pd200x-cli-*-x86_64-linux.tar.gz
install -m 755 pd200x ~/.local/bin/
pd200x status
```

It does everything the app does, see [Command line](command-line.md).

## What else is needed

- **PipeWire tools** for the system volume and the test recording: `wpctl`, `pw-record`, `pw-play`,
  optionally `pw-dump`. Distributions with PipeWire and WirePlumber have them; the Flatpak brings its own.
- **A tray** (optional): StatusNotifier, as on KDE or GNOME with the AppIndicator extension. It needs
  `libayatana-appindicator3`, which the AppImage brings.

## Building from source

`just setup && just build`, or `just install` to put the AppImage and the CLI into `~/.local/bin` with a
desktop entry; see [Development](development.md), also for a toolbox on immutable systems.

## Uninstalling

1. Delete the AppImage, or run `sudo apt remove pd200x-control`, `sudo dnf remove pd200x-control` or
   `flatpak uninstall --delete-data io.github.firsttris.pd200x-control`.
2. Delete the settings in `~/.config/pd200x-control/`.
3. If you installed the udev rule by hand, delete `/etc/udev/rules.d/70-pd200x.rules`
   (`99-pd200x.rules` up to v0.1.9).

The microphone keeps its settings.
