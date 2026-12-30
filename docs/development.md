---
description: >-
  Develop pd200x-control: setup, just recipes, tests, the mock backend, screenshots, Flatpak, AUR and releases.
---

# Development

## Setup

Rust (stable, 1.89 or newer), [Bun](https://bun.sh/) (the version in `packageManager` of
`app/package.json`), `just`, and for the desktop app WebKitGTK 4.1,
libayatana-appindicator and librsvg. On Fedora-based systems (also Bazzite and Silverblue) a toolbox
keeps the host untouched:

```sh
git clone https://github.com/firsttris/pd200x-control && cd pd200x-control
bash packaging/toolbox.sh           # creates the toolbox "pd200x-dev"
toolbox enter pd200x-dev
just setup                          # bun install
just                                # lint and every test
```

On Debian/Ubuntu: `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev
libayatana-appindicator3-dev pipewire-bin`.

## `just` recipes

| Recipe | |
|---|---|
| `just dev` | the desktop app with hot reload, against the real microphone |
| `just dev-sim` | the same against a simulated microphone (`PD200X_SIMULATOR=1`; `=pd300x` for a PD300X) |
| `just dev-mock` | only the frontend in the browser, against the in-memory mock backend |
| `just lint` | `cargo fmt --check`, clippy with `-D warnings`, Biome, TypeScript |
| `just test` | Rust tests, Vitest with coverage, Playwright |
| `just bindings` | regenerate `app/src/lib/bindings.ts` after changing a Tauri command |
| `just screenshots` | the pictures in `docs/` from the mock backend's demo data |
| `just docs` | this documentation on http://localhost:4321/pd200x-control/, built with [Astro Starlight](https://starlight.astro.build/) (`index.md` is the home page with the pictures, `overview.md` lists every page; both also in `docs/de/`) |
| `just build` / `just install` | CLI and AppImage; `install` puts them into `~/.local/bin` with a desktop entry |

## Layout

| Path | |
|---|---|
| `crates/core` | protocol, device, level meter, presets, PipeWire, calibration, recording, settings, simulator |
| `crates/cli` | the `pd200x` command |
| `app/src-tauri` | Tauri commands (`commands.rs`), the app logic over the core (`hub/`), the tray |
| `app/src` | React frontend: `routes/` (pages), `components/`, `lib/` (bindings, queries, EQ math, mock backend) |
| `app/messages` | the German and English texts (Paraglide JS) |
| `packaging` | udev rule, desktop entry, icon, toolbox script, the AppImage's AppStream metadata |
| `flatpak` | the Flatpak manifest, its desktop entry and metainfo, the offline sources |
| `docs` | this documentation and its pictures |
| `website` | builds `docs/` into the website ([@speicherstadt/docs](https://github.com/Speicherstadt/bausteine)) |

How the pieces fit is on [How it works](how-it-works.md).

## Tests

`just test` runs all of them.

| Layer | What it covers |
|---|---|
| **Rust** | protocol, value encodings, presets and preset detection, calibration, WAV analysis and settings as unit tests; the device against the simulator (`sim.rs`, the same `Transport` trait as the real hidraw device); the CLI end to end against the simulator with its own config folder; the app's hub with a fake PipeWire and fake `pw-record`/`pw-play` |
| **Vitest** | the EQ curve against known biquad responses, number formatting, the optimistic snapshot updates, the mock backend, every page clicked through against the mock backend |
| **Playwright** | the frontend in Chromium (and WebKit in CI, like Tauri's WebKitGTK) against the mock backend: level meter, dragging sliders and EQ points, the level finder, profiles, light, the test recording, English and German |
| **Bindings** | fails when `bindings.ts` no longer matches the Rust commands |

The mock backend (`app/src/lib/mock/backend.ts`) must behave like `hub/`: what one does, the other does
too.

- **Shared cases** (`app/shared-cases/commands.json`) are sequences of commands with what they answer. The
  hub's tests and the mock backend's both run them; add a case when a command changes.
- Presets, defaults and limits come from Rust as constants in the bindings, so neither side repeats them.

Playwright's runner runs on Bun (`bun --bun playwright test`), as do Vite and Vitest, so Node is not
needed; `app/package.json` is `"type": "module"`, since under Bun a CommonJS spec would stop at the
TypeScript syntax.

## Translations

Every text the UI shows is in `app/messages/de.json` and `app/messages/en.json`; components call
`m.key()`. A test fails when the two files do not have the same keys. Numbers are formatted for the
UI language (`−6,4 dB` / `−6.4 dB`).

## Screenshots

`app/scripts/screenshots.mjs` takes the pictures in `docs/` from the mock backend: English UI, fixed clock,
dark and light (`screenshot-<name>-light.png`). After a change to the look run **Actions → Update
screenshots → Run workflow**, which commits the changed ones; `just screenshots` does the same locally.

## Flatpak

pd200x-control is also built as a Flatpak, `io.github.firsttris.pd200x-control`, on the GNOME 51
runtime, the same way as [Prefixr](https://github.com/firsttris/prefixr):

```sh
git submodule update --init flatpak/shared-modules
flatpak run org.flatpak.Builder --user --install --force-clean --disable-rofiles-fuse \
  flatpak/build-dir flatpak/io.github.firsttris.pd200x-control.yml
```

(`flatpak-builder` instead of `flatpak run org.flatpak.Builder` where it is installed on the host.)

### Offline sources

The manifest builds without network access, from `flatpak/cargo-sources.json` and
`flatpak/node-sources.json`. After changing `Cargo.lock` or `app/bun.lock`:

1. Run `flatpak/update-sources.sh` (with
   [flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools) in `FBT`).
2. Commit the results.

The **Flatpak** workflow checks them and builds the bundle; on Renovate's branches `renovate-flatpak.yml`
does both steps and the Bun sha256.

### Versions and metadata

- Renovate (`.github/renovate.json5`) proposes new GNOME runtimes, shared-modules, WirePlumber, Bun and
  Tauri, each with what to check.
- The metainfo's `<release>` is set from `Cargo.toml` at build time.
- Edit the Flatpak's metainfo for the AppImage too (`packaging/appimage-metainfo.sh`); the
  [AppImage catalog](https://appimage.github.io/pd200x-control/) takes its text from it.
- The desktop entry of AppImage, .deb and .rpm is `app/src-tauri/linux/pd200x-control.desktop`.

### In the sandbox

With `FLATPAK_ID` set (`crates/core/src/flatpak.rs`):

- "Protect from apps" writes to the host's config folder (`$HOST_XDG_CONFIG_HOME`, else `~/.config`) and
  leaves the restart to the user.
- The D-Bus name is below the app ID, the GTK program name is the app ID, and the tray icon goes to
  `$XDG_RUNTIME_DIR/app/<app ID>`, which the host's tray can read.
- The system volume works with WirePlumber 0.5.18 and not with 0.4.17.

### Flathub

Still open: a test with the real microphone on GNOME and KDE, and a
[Flathub submission](https://docs.flathub.org/docs/for-app-authors/submission):

- Its [requirements](https://docs.flathub.org/docs/for-app-authors/requirements) allow no
  AI-generated or AI-assisted content in the manifest, want AI-generated parts of the app disclosed,
  and want the pull request, its commits and its answers written by a person. The manifest here has
  to be written anew by a person for that.
- There the app comes from a git source with the release's tag and commit instead of `type: dir`.
- The pull request has to explain `--device=all` (hidraw has no narrower permission) and
  `xdg-config/pipewire/pipewire-pulse.conf.d:create` ("Protect from apps"); the
  [linter](https://docs.flathub.org/docs/for-app-authors/linter) may want exceptions for them.

## AUR

`packaging/aur` holds the package `pd200x-control-bin`: the app, the udev rule and the CLI from the
release's `.deb` and archive. It is not published yet; that takes an AUR account with an SSH key.
After a release:

```sh
packaging/aur/update.sh 0.1.18
```

writes the version and the checksums from the release into `PKGBUILD` and `.SRCINFO`. On Arch, check
it with `makepkg -si` and `namcap`, then push both files to
`ssh://aur@aur.archlinux.org/pd200x-control-bin.git` (branch `master`).

## Releases

**Actions → Bump version** raises the version in `Cargo.toml` and `app/package.json`, tags `vX.Y.Z`
and starts `release.yml`, which builds the CLI, the AppImage, the `.deb`, the `.rpm` and the
Flatpak bundle and creates the GitHub release with checksums.

## A USB capture of MAONO Link

The quickest way to map a model's registers is a capture of MAONO Link on Windows. For the PD300X,
monitoring, noise cancellation, EQ, compressor, limiter and the light are still open
([#28](https://github.com/firsttris/pd200x-control/issues/28)).

1. Install [Wireshark](https://www.wireshark.org/) with USBPcap and start a capture on the USB hub
   the microphone is plugged into.
2. In MAONO Link, change **one setting at a time** (gain 50 → 60, mute on and off, one light colour,
   one EQ band) and write down the time of each change.
3. Filter on the microphone's device address, save as `pcapng` and attach it to the issue together
   with the list of changes.

One setting per change makes the packets easy to tell apart. On Linux, a read-only register sweep
before and after using a control on the microphone shows the same for what the microphone itself can
change.
