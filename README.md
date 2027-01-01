<p align="center">
  <img src="assets/banner-en.svg" alt="Aymur: set up your Redragon Griffin on Linux. Independent project. DPI, color and light of the M602-RGB, with backup." width="100%">
</p>

# Aymur

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 1.97+](https://img.shields.io/badge/rust-1.97%2B-orange.svg)
![Linux](https://img.shields.io/badge/platform-Linux-informational.svg)

**English** · [Português (Brasil)](README.pt-BR.md)

Aymur sets the DPI and the RGB light of the Redragon M602 Griffin gaming mouse (M602-RGB, USB `04d9:fc38`) on Linux. It is an unofficial desktop app in Rust: it saves a backup before each change, and reads the whole mouse again after it.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark-en.png">
    <img src="assets/screenshot-light-en.png" alt="The main screen: a drawing of the mouse, the five DPI levels of the active profile and a ruler to choose the DPI." width="800">
  </picture>
</p>

## Is this your mouse?

```sh
lsusb -d 04d9:fc38
```

If this prints a line, the USB id is the one Aymur opens. Before writing, it also checks that it understands the whole memory of the mouse, and refuses to write if it does not. Other tools list this id as M607.

## What it does

| | |
|---|---|
| DPI | each of the five levels of the active profile, from 100 to 4300, and 7200 |
| Light | color, brightness and mode: fixed, breathing, rainbow, wave or off |
| Backup | saved before every change; compare with the mouse or restore at any time |
| Profiles | all five side by side, with buttons and polling rate (read only) |
| Language | English or Brazilian Portuguese, changed at the top of the window |

The settings stay in the mouse, so they work on any computer, without Aymur running.

## Install

Download `aymur-<version>-x86_64-linux.tar.gz` from the [latest release](https://github.com/The-Hades-Organization/Aymur/releases/latest). It needs a 64-bit Intel or AMD computer, glibc 2.39 and GTK 4.14 or newer: Ubuntu 24.04, Debian 13, or a more recent system (`libgtk-4-1` on Debian and Ubuntu, `gtk4` on Arch and Fedora).

```sh
tar -xzf aymur-*-x86_64-linux.tar.gz
cd aymur-*-x86_64-linux
scripts/install.sh                # installs for your user; no sudo
sudo scripts/install-access.sh    # once: opens the mouse without sudo. Then replug the mouse
```

Then run `aymur` in any folder, or open Aymur from the applications menu. The installer puts the program in `~/.local/bin` and, if that folder is not on your `PATH`, adds it to the configuration of your shell (fish, zsh or bash). `scripts/install.sh --remove` uninstalls it and keeps the backups.

With the access rule, any program in your session can also set up the mouse.

To try it without a mouse: `AYMUR_SAMPLE=1 aymur`. Aymur starts in the language of the system; `AYMUR_LANG=en` or `AYMUR_LANG=pt-BR` picks one for that run.

### From the source

You need [rustup](https://rustup.rs), which brings the Rust version the project uses, and GTK 4.14 or newer with its development files (`libgtk-4-dev` and `libudev-dev` on Debian and Ubuntu, `gtk4` on Arch).

```sh
git clone https://github.com/The-Hades-Organization/Aymur
cd Aymur
scripts/install.sh                # builds and installs; run it again to update
sudo scripts/install-access.sh    # once, as above
```

## How it writes

1. It reads the whole mouse, and goes on only if it recognizes everything.
2. It saves a backup of the current state.
3. It writes only what you asked for, always with the same value on both axes.
4. It reads everything again and warns if anything else changed.
5. After you replug the cable, it compares again to prove that the change stayed.

Closing the window or pressing Ctrl+C halfway waits for the write to finish. `kill -9` and a power cut do not.

Backups are in `~/m602-dpi-backups`.

## Limits

- It writes to the memory of the mouse in an unofficial way. The mouse may malfunction, and the manufacturer may refuse the warranty. Use it at your own risk.
- It changes only the active profile. Buttons, polling rate, light speed and turning levels on or off are shown, but not changed.
- The DPI is estimated from the scale of the factory codes; it was not measured.
- This model only. Others of the same family have similar addresses, and Aymur does not open them.

## Where things are

| Folder | What it is |
|---|---|
| `crates/aymur-core` | protocol, writing rules, backups and the choices of the screen. No interface |
| `nsh` | the app, with [Native Shell](https://nsh.dev). It has its own `Cargo.lock` |
| `nsh/theme.json` | every color, light and dark |
| [`docs/PROTOCOL.md`](docs/PROTOCOL.md) | the HID protocol of the mouse, split into measured and assumed |

How to run the tests and send a change is in [CONTRIBUTING.md](CONTRIBUTING.md). What changed is in [CHANGELOG.md](CHANGELOG.md).

## The name

In the myths of Ugarit, in ancient Syria, the craftsman god Kothar makes two clubs for Baal and names each one. Aymur is the one that beats the sea.

## Credits and license

The protocol was understood with the help of [mouse_m908](https://github.com/dokutan/mouse_m908) (GPL-3.0), of USB captures published in its [issue 25](https://github.com/dokutan/mouse_m908/issues/25), and of readings of a real mouse. None of its code is included.

Independent project, not affiliated with, sponsored or approved by Redragon. Redragon and Griffin are mentioned only to say what it works with; the trademarks belong to their owners.

The code is under the [MIT](LICENSE) license. Fonts: Commissioner in the app (`nsh/assets/fonts/OFL.txt`) and Marcellus SC in the name on the banner, both under the OFL.
