<div align="center">

<img src="assets/brand/banner-en.webp" alt="GummiHub. Your Kingdom Hearts mods, profiles and saves, all in one place." width="100%">

**English** · [Español](README.es.md)

[![CI](https://github.com/arugerdev/gummihub/actions/workflows/ci.yml/badge.svg)](https://github.com/arugerdev/gummihub/actions/workflows/ci.yml)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-27b4ff)](LICENSE)
![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20and%2011-1c62e8)
![Status: public beta](https://img.shields.io/badge/status-public%20beta-ffae12)

[What it does](#what-it-does) · [Status](#status) · [Roadmap](#roadmap) · [Build](#build-on-windows) · [Documentation](#documentation) · [Contribute](CONTRIBUTING.md)

</div>

GummiHub is an open source launcher and mod manager for Kingdom Hearts on Windows. It keeps your mods, combines them into profiles and starts the Steam game with the ones you choose. It takes out of the game what it put in, and backs up your saves before you play with mods.

It works with the Steam versions. **Kingdom Hearts III + Re Mind** is the most tested one. Since 0.2.0 it also supports, **experimentally**:

- From [HD 1.5+2.5 ReMIX](docs/en/kh15-25-steam.md): Kingdom Hearts, Re:Chain of Memories, Kingdom Hearts II and Birth by Sleep.
- From [HD 2.8 Final Chapter Prologue](docs/en/kh28-steam.md): Dream Drop Distance and 0.2 Birth by Sleep.

The community network and GummiForge are only for Kingdom Hearts III for now.

> [!IMPORTANT]
> **GummiHub is a beta.** [Download it](https://gummihub.aruger.dev/en) from its website. It has been tested on one computer, and with one mod inside the game. Keep your own copy of your saves and check the [status](#status) before using it.

## What it looks like

<img src="assets/screenshots/profiles-en.webp" alt="My profiles: four profiles with a cover, the number of mods and a Play button" width="100%">

| A profile                                                                                                                 | Make mods                                                                                                      |
| ------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| <img src="assets/screenshots/profile-en.webp" alt="A profile with its table of mods, versions and priority" width="100%"> | <img src="assets/screenshots/create-en.webp" alt="GummiForge: check, simulate and package a mod" width="100%"> |
| Turn mods on, change their priority and see which ones share files.                                                       | Look for errors and conflicts, simulate the installation and create the package.                               |

<sub>Screenshots of version 0.1, with a simulated game and made-up mods.</sub>

## What it does

|     | Feature                       | What it does                                                                                                                                         |
| --- | ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| 🎮  | **Play with or without mods** | Finds the game, prepares the profile and starts it. [How](docs/en/kh3-steam.md)                                                                      |
| 🧩  | **Mod library**               | PAK, ZIP, Lua scripts, C++ mods and the UE4SS loader, with their versions and dependencies. [How](docs/en/mods.md)                                   |
| 🗂️  | **Profiles**                  | Each one with its own mods and versions, with priority, comparison and a way back to a previous state. Shared as a file. [How](docs/en/gummipack.md) |
| ↩️  | **Reversible changes**        | Records every file it puts in the game. If something is cut off halfway, it recovers the next time you open it. [How](docs/en/deployment.md)         |
| 💾  | **Save backups**              | Backs up your saves before you play with mods, and warns before replacing a newer one. [How](docs/en/saves.md)                                       |
| ⬇️  | **Downloads**                 | Brings the reviewed mods of the network, checks each file and resumes interrupted downloads. [How](docs/en/downloads.md)                             |
| 🔨  | **GummiForge**                | Checks and packages your own mods, from the application or the terminal. [How](docs/en/gummiforge.md)                                                |
| 🌐  | **Community and cloud**       | Profiles, screenshots and challenges with prior review, and the same profiles on several computers. [How](docs/en/gumminet.md)                       |

The interface is in English and Spanish, with light and dark themes, larger text and keyboard control.

## Status

| Part                                                 | Situation                                                                             |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Detecting KH3 on Steam                               | Tested with the real game                                                             |
| The other six games                                  | Experimental: tested with simulated files, without mods inside the game               |
| Library, profiles, downloads, backups and GummiForge | Done and tested with simulated files                                                  |
| Mods working **inside the game**                     | Tested with one PAK mod. Mods with code and the order between two mods are not tested |
| Community network                                    | Open since 2026-12-27. With few mods                                                  |
| Installer                                            | Published as a beta, not signed: Windows may warn when it is opened                   |

The [plan](docs/en/plan.md) details what has been checked, how, and with what result.

> [!CAUTION]
> GummiHub accepting a mod does not mean it is safe. Mods with code (Lua, C++) can do on your computer whatever any program can. Only install those from people you trust.

## Roadmap

- [x] Detect the game, start it and undo the changes
- [x] Mods, profiles, shared profiles and save backups
- [x] GummiForge, for people who make mods
- [x] Downloads from GitHub and catalogues
- [x] Community and cloud, with their server
- [x] Server of the official network
- [x] Mods on the network: submission, quarantine and review before publication
- [x] **Explore and install with one click**: updates and complete profiles from a code
- [x] **A single network, already set up**, with no addresses to type, and a website to download GummiHub
- [x] **Public beta**
- [ ] Version 1.0

There are no dates. The design of the network is in [the official network](docs/en/official-network.md). Multiplayer is out of scope for version 1.0.

## Build on Windows

You need 64-bit Windows 10 or 11 and:

- [Rust](https://rustup.rs), with the stable version for MSVC (first command below).
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++".
- [Node.js](https://nodejs.org) 22.12 or later and [pnpm](https://pnpm.io/installation) 12.
- WebView2, included in Windows 11.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal -c rustfmt -c clippy
pnpm install
pnpm dev
```

The first build takes several minutes. To create the executable and the installer, unsigned, in `target\release`:

```powershell
pnpm build
```

<details>
<summary><b>Try it without touching your settings or your saves</b></summary>

Set another data folder before starting:

```powershell
$env:GUMMIHUB_DATA_DIR = "$env:TEMP\gummihub-dev"
```

And another documents folder. To use a test server instead of the network, see [GummiNet](docs/en/gumminet.md#trying-a-server-on-your-computer):

```powershell
$env:GUMMIHUB_DOCUMENTS_DIR = "$env:TEMP\gummihub-documents"
```

</details>

## Checks

```powershell
pnpm check
pnpm format:check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The tests of the server need an empty PostgreSQL and only run when asked for:

```powershell
$env:GUMMINET_TEST_DATABASE = "postgres://user:password@127.0.0.1:5432/database"
cargo test -p gumminet -- --include-ignored
```

## How it is made

The logic is in Rust. The interface only asks for actions and shows results: it does not touch files or run commands.

```mermaid
flowchart LR
  UI["Interface<br>React and TypeScript"] --> APP["Application<br>Tauri 2"]
  CLI["gummiforge<br>terminal"] --> FORGE
  APP --> LIB["Library<br>and profiles"]
  APP --> DEP["Reversible<br>deployment"]
  APP --> SAVES["Save<br>backups"]
  APP --> FORGE["GummiForge"]
  APP --> PROV["Sources<br>and downloads"]
  DEP --> GAME[("Game<br>folder")]
  PROV --> NET["GummiNet<br>server"]
  NET --> DB[("PostgreSQL<br>and files")]
```

<details>
<summary><b>Folders of the project</b></summary>

| Folder                   | Contents                                                         |
| ------------------------ | ---------------------------------------------------------------- |
| `crates/gummi-core`      | Model and rules. No interface, database or Windows.              |
| `crates/games`           | Steam and the adapter for Kingdom Hearts III.                    |
| `crates/community`       | What the application and the community server say to each other. |
| `crates/contents`        | Looks at what is inside a mod. Both use it.                      |
| `crates/deployment`      | Reversible changes, locking and recovery.                        |
| `crates/library`         | Library of mods and profiles.                                    |
| `crates/mixing`          | Combines changes with the original files of the game.            |
| `crates/forge`           | Checks, packages and tries the mods of an author.                |
| `crates/packages`        | Format of shared profiles.                                       |
| `crates/providers`       | Mod sources and download queue.                                  |
| `crates/saves`           | Save backups.                                                    |
| `crates/storage`         | Settings, catalogue and change journal in SQLite.                |
| `apps/forge`             | GummiForge for the terminal.                                     |
| `apps/server`            | GummiNet, the community server.                                  |
| `apps/vercel`            | The same server, for Vercel.                                     |
| `apps/desktop`           | Interface in React and TypeScript.                               |
| `apps/desktop/src-tauri` | Window and commands that the interface uses.                     |
| `assets`                 | Logo, images and screenshots.                                    |

</details>

**What it puts in the game folder:** `.gummihub`, its working folder; `~GummiHub`, with the PAK files; and, if you use UE4SS, `ue4ss` and `dwmapi.dll` next to the executable.

## Documentation

| To play                                       | To make mods                                | To develop                                          |
| --------------------------------------------- | ------------------------------------------- | --------------------------------------------------- |
| [Mods and profiles](docs/en/mods.md)          | [GummiForge](docs/en/gummiforge.md)         | [Decisions](docs/en/decisions.md)                   |
| [Mods with code](docs/en/code-mods.md)        | [Description of a mod](docs/en/manifest.md) | [Plan and checks](docs/en/plan.md)                  |
| [Shared profiles](docs/en/gummipack.md)       | [Catalogues](docs/en/catalogue.md)          | [Reversible deployment](docs/en/deployment.md)      |
| [Save backups](docs/en/saves.md)              |                                             | [KH3 on Steam](docs/en/kh3-steam.md)                |
| [Sources and downloads](docs/en/downloads.md) |                                             | [The official network](docs/en/official-network.md) |
| [Community](docs/en/gumminet.md)              |                                             | [Setting up the network](docs/en/network-setup.md)  |
| [Cloud](docs/en/gummicloud.md)                |                                             | [Original brief](docs/en/original-brief.md)         |
|                                               |                                             | [Publishing a version](docs/en/release.md)          |

## Contribute

Bugs, ideas and code are welcome: start with the [guide](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). If you find a security flaw, [report it in private](SECURITY.md).

## License

[GPL-3.0](LICENSE). You can use it, study it and change it. If you distribute a modified version, publish its code too.

GummiHub is a fan project. **It is not affiliated with Square Enix, Disney or Valve**, and it includes no material from their games. Kingdom Hearts is a trademark of its owners.
