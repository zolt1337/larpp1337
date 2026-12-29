<div align="center">
  <img src="docs/assets/larpp1337-banner.svg" alt="larpp1337 Launcher — Windows x64 runtime shell for Xbox Series (GDK) titles" width="100%">
</div>

<div align="center">

![Platform](https://img.shields.io/badge/Platform-Windows%20x64-67f4ed?style=for-the-badge&labelColor=201c33)
![License](https://img.shields.io/badge/License-GPL--3.0--or--later-ff94b8?style=for-the-badge&labelColor=201c33)
![Base](https://img.shields.io/badge/Base-v0.9.0%20Moonshot-ffc573?style=for-the-badge&labelColor=201c33)
![Fork](https://img.shields.io/badge/Fork-Personal%20Experimental-9892b2?style=for-the-badge&labelColor=201c33)

**A personal, experimental Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.**

[Fork notes](FORK_NOTES.md) · [Setup guide](docs/setup-and-quickstart.md) · [FAQ](docs/faq.md) · [Environment variables](docs/environment-variables.md)

</div>

---

> [!WARNING]
> **No proprietary title files or copyrighted game assets are included.** This project does not host, link to, or endorse pirated copies, cracked builds, leaked developer builds, or pre-modded game dumps. You must supply your own legally owned Xbox Series (GDK) title directory. Help with pirated or unauthorized copies is not supported.

> [!CAUTION]
> Using this runtime with pirated, leaked, or otherwise unauthorized game files is against the project's intent and may violate copyright law. Do not do it.

> [!NOTE]
> **Not affiliated with any game publisher.** This is a personal, unofficial fork and is not affiliated with, sponsored by, or endorsed by Rockstar Games, Take-Two Interactive, Microsoft, or any other publisher or platform holder. All game titles and trademarks belong to their respective owners.

## About this fork

**larpp1337** is a personal, experimental fork of **Larp More Better v0.9.0 — Moonshot**, a general-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.

Upstream project: [larp-more-better/larp-more-better](https://github.com/larp-more-better/larp-more-better). See [FORK_NOTES.md](FORK_NOTES.md) for what this fork adds and what has been tested.

The fork keeps the runtime and launcher from v0.9.0, brands the build as `larpp1337`, and adds focused performance, memory and fidelity improvements. FPS and memory gains are not claimed until tested in-game on real hardware.

## Quick start

1. **Extract** the package to a new folder on an NTFS drive.
2. **Open** `larpp1337 Launcher` (`larp-launcher.exe`). Native Setup opens when the game files are not ready yet.
3. **Choose your source folder** and pick the title files you legally own.
4. **Check the install folder and free space**, then select **Prepare to Play**. Setup creates `larp.exe` in the install folder.
5. **Let setup finish the texture packs**, then press **Play**. Settings unlock once the game files are ready.

## Documentation

| Guide | What it covers |
| --- | --- |
| [Setup & quick start](docs/setup-and-quickstart.md) | Package layout, first run and setup flow |
| [FAQ](docs/faq.md) | Fullscreen, launchers, NVIDIA profile and common questions |
| [Environment variables](docs/environment-variables.md) | Runtime switches and tuning options |
| [Troubleshooting & crashes](docs/troubleshooting-and-crashes.md) | Crash codes, logs and recovery steps |
| [Controls & input](docs/controls-and-input.md) | Keyboard, mouse, controller and flight bindings |
| [Releases](docs/releases.md) | Download layout, upgrades and checksum verification |
| [Fork notes](FORK_NOTES.md) | Every fork change, upstream PR port and test status |
| [Credits](CREDITS.md) | Upstream lineage and contributors |

## Downloads and upstream

**Fork release (v1.0.1):**

- [larpp1337 v1.0.1 — Windows x64 package](https://github.com/zolt1337/larpp1337/releases/download/v1.0.1/larpp1337-v1.0.1-windows-x64.zip)
- [v1.0.1 release page and checksums](https://github.com/zolt1337/larpp1337/releases/tag/v1.0.1)
- [Release layout, upgrades and verification](docs/releases.md)

**Upstream base (v0.9.0 — Moonshot):**

- [Upstream v0.9.0 download for Windows x64](https://github.com/larp-more-better/larp-more-better/releases/download/v0.9.0/LarpMoreBetter-0.9.0-Moonshot.zip)
- [Release notes](https://git.gtahub.st/larp-more-better/larp-more-better/releases/tag/v0.9.0)
- [GitHub mirror](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.9.0)
- [GPL-3.0 corresponding source](https://git.gtahub.st/larp-more-better/larp-more-better/archive/v0.9.0.zip)
- [Credits and build lineage](CREDITS.md)

## Source

The root workspace contains the runtime and shader baker. The desktop launcher is in [launcher](launcher/). The converter, texture baker, HAL and setup tools are in [tools](tools/). Run `git submodule update --init --recursive` before building the texture baker.

## Legal and responsible use

- **Bring your own legally owned title files.** You must own the Xbox Series (GDK) title you convert and play.
- **No piracy support.** This project does not provide game files, decryption keys, DRM circumvention, or links to pirated, cracked, leaked or pre-modded builds. Issues or pull requests asking for help with pirated copies will be closed.
- **Unofficial fork.** This repository is not affiliated with, sponsored by, or endorsed by Rockstar Games, Take-Two Interactive, Microsoft, or any other game publisher or platform holder.
- **Provided as-is.** The code is licensed under GPL-3.0-or-later, without warranty. You are responsible for how you use it.

## Credits and license

`larp-frontier` is the base repository for `larp-more-better` and was built by [CuddlyBlanket](https://git.gtahub.st/cuddlyblanket/larp-frontier) under GPL-3.0-or-later. Additional v0.8.0 and v0.8.1 credits include **skodar** (NVIDIA Streamline Frame Generation), **Beer** (varied weather & raw reflection RR), **Vodka** (shader optimizations, fixes, KBM preset), **dualsense-ps5-compatibility / DualSense PS5 Parity / SAxense**, **RenoDX (`clshortfuse`)**, and community contributors (`alfredhermesthethird`, `EmanuelErnesto`, `plt-ops`, `Feroz`, `@Phantom`, `moistman7`, `clank`, `reium`, `dabiin`, `pawl`, `zecadinha`).

See [LICENSE](LICENSE), [CREDITS.md](CREDITS.md) and [THIRD-PARTY.txt](packaging/frontier-launcher/THIRD-PARTY.txt).
