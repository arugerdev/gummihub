**English** · [Español](../encargo.md)

# GummiHub · Development brief

> Original brief for the project. The installation path is a generic example.

Act as technical lead and senior Rust developer. I want you to build **GummiHub**, an open source desktop launcher to manage Kingdom Hearts, its mods and its community. Read the whole document, inspect the environment and **start implementing the first delivery in this session**. The last section defines what you must leave working. Keep this document as the project's reference.

## 1. Priority and limits

The first supported game will be **Kingdom Hearts III + Re Mind on Steam for Windows x64**. My planned installation is `D:\SteamLibrary\steamapps\common\KINGDOM HEARTS III`. When we started the project it was still downloading. Do not infer that the game is installed because the directory exists. The application must work without the game, without a connection and without an account for local operations that do not depend on them.

I want to finish **all of GummiHub** before starting GummiLink, the future online co-op mod. This includes the engine, the interface, the mod manager, profiles, development tools, downloads, modpacks, community, synchronisation and public distribution. A demo of the launcher is not enough.

**Until I expressly accept the complete version, any multiplayer work is out of scope.** Do not do connection tests between players, combat prototypes, memory analysis, game plugins, lobby integration or tests with KH Arena. Do not create empty modules, disabled buttons or dependencies for GummiLink either. The community web services do belong to GummiHub.

## 2. Product and identity

**GummiHub** will be the visible name. The reference to Gummi ships inspires the idea of putting pieces together, customising an experience and sharing it. Use an original visual identity, with a modular symbol recognisable at icon size, night blue, cyan, white and gold reserved for highlighted actions. Avoid saturating the interface with glows, cards and decoration. Do not include material extracted from the game in the repository.

Design for desktop first, in Spanish, with externalised texts and English before the stable version. Support Windows scaling, keyboard, visible focus, legible contrast and reduced motion. The window must remain usable at 1280 × 720 and with high scaling. Loading, error, no-data and recovery states are part of the design.

| View                     | Main task                                                                                                                  |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| Home                     | See the detected game, active profile, pending problems and the "Play" and "Play without mods" actions. Explain any block. |
| Library                  | Detect or locate installations, validate the version and switch games when another real adapter exists.                    |
| My mods                  | Import, search, filter, enable, order, update, uninstall and resolve conflicts. Include texture packs.                     |
| Profiles                 | Create, duplicate, compare, rename, export, import and restore configurations.                                             |
| Explore                  | Search mods and collections by game, version, author, category, compatibility and source.                                  |
| Downloads                | Show queue, size, progress, source, verification, pause, cancel and retry.                                                 |
| GummiForge               | Create and validate packages, review their contents and prepare publications.                                              |
| Community                | Discover public authors and profiles, share creations and manage publications and reports.                                 |
| Settings and diagnostics | Paths, language, updates, privacy, backups, logs and recovery.                                                             |

Implement each view when it has a real function. The everyday flow must be short. I open GummiHub, select a profile and play. If something fails, I must understand what happened, which files are affected and how to get back to a known state.

## 3. Architecture and engineering style

Use **stable Rust, 2024 edition**, a Cargo workspace and a monorepo. I propose **Tauri 2, React and strict TypeScript** for the application, **SQLite** for local state and, where appropriate, **Axum and PostgreSQL** for the web services. Use a single frontend package tool and version the lock files. Check compatible versions before pinning them. Document any significant change of stack with a specific reason.

Choose a **modular monolith** for the client and, in due course, another for the server. Do not turn every module into a service. The planned responsibilities are as follows. Extract crates when there is a real boundary of dependencies, tests or reuse.

| Area                    | Responsibility                                                                                                 |
| ----------------------- | -------------------------------------------------------------------------------------------------------------- |
| GummiCore               | Model, rules, use cases, change plans, validation and recovery. No dependency on Tauri or React.               |
| Game adapters           | Detection, verification, capabilities, allowed destinations and launching per platform. KH3 Steam comes first. |
| Storage                 | SQLite with migrations, artifact library, configurations and operation journal.                                |
| GummiPacks              | Versioned manifests, dependency resolution, version locking and exchange.                                      |
| Providers               | Local import, authorised links, own catalogue and external connectors.                                         |
| Desktop                 | Interface, small typed Tauri commands, progress events and error presentation.                                 |
| GummiForge              | CLI and visual author tools that reuse the engine's same validator.                                            |
| GummiNet and GummiCloud | Community, publishing, moderation and optional profile synchronisation.                                        |

Indicative structure as it grows, without generating empty directories at the start.

```text
apps/desktop/             React and Tauri host in src-tauri/
apps/forge/               CLI for authors
apps/server/              community and synchronisation API
crates/gummi-core/        domain and use cases
crates/games/             KH3 Steam adapter
crates/storage/           persistence and recovery
crates/packages/          manifests, resolution and packaging
crates/providers/         sources and downloads
docs/                     decisions, formats, contributing and operation
.github/                  reviews, issues and automation
```

### Rust with encapsulation and composition

- Apply the useful part of OOP in Rust. Keep invariants in types with private fields and validated constructors. Use methods for behaviour, enums for mutually exclusive states, distinct types for identifiers and composition to share behaviour.
- Use traits at variable boundaries, for example a download provider or a game adapter. Introduce dynamic dispatch only where needed. Avoid artificial hierarchies, repetitive factories, unnecessary getters, generic repositories and layers that only forward calls.
- Prefer safe code, clear ownership and typed errors in the library. Add context at the application's boundaries. Avoid panics on external data. Any use of unsafe requires justification and specific review.
- Keep the business logic in Rust. The interface requests actions by identifier and displays results. Do not expose arbitrary shell commands, SQL or free file system writes to the frontend. Restrict Tauri capabilities per window.
- Avoid blocking the interface with disk, hashing, extraction or network operations. Limit concurrency, allow cancellation at safe points and measure before optimising. Do not hold locks while waiting on the network.
- I want concise, maintainable code. Names and identifiers in English. Few comments, for decisions, invariants or risks that are hard to deduce. Remove dead code, speculative abstractions, generic messages, filler documentation and fictitious examples in production.

## 4. Contracts the engine must guarantee

### Installation and launch

Detect Steam and its libraries, consult the corresponding manifests and check the path against the real files. Support alternative libraries and manual selection. Verify the KH3-specific data against the real installation before enabling writes. Do not embed my path as a universal value. Distinguish absence, incomplete download, valid installation, update, insufficient permissions and unverified version.

Launch through Steam. Before changing the deployed state, check that the game is not running or updating. Bear in mind that the process that opens Steam may end before the game starts. Do not restore files until you have confirmed that the session has ended. If you cannot determine it, keep the journal and offer safe recovery.

### Library, profiles and versions

Keep the library outside the game folder. Separate downloaded files, validated content, deployed state, cache and backups. Allow the location to be chosen. Identify artifacts by SHA-256 hash and avoid duplicating them. Keep old versions while any profile or restore depends on them.

A profile defines game, target version, enabled mods, priorities and settings. Distinguish the editable preferences from the lock file that pins exact versions, source, file identifiers and hashes. Keep the actually installed state separately. Changing a preference must not modify the installation immediately.

Minimum logical model as it is needed: installation, artifact, mod version, profile, profile entry, locked resolution, deployment, managed file, backup and pending operation. Use migrations compatible with real updates. Preserve Windows paths without assuming that all names are UTF-8.

### Reversible deployment and vanilla mode

1. Calculate a change plan and show additions, replacements, conflicts, unknown files and required space before writing.
2. Block simultaneous operations on the same installation. Validate destinations, permissions, space and hashes. Record the previous state and save the necessary backups before each modification.
3. Prepare the files in a temporary area on the destination volume. Start with controlled copies. Consider links only when they cannot alter the library or break isolation between profiles.
4. Apply changes with a persistent journal. A SQLite transaction does not by itself roll back the file system. After an interruption, reconcile the journal with the disk before allowing another deployment.
5. Verify the result and record ownership of each file. If another program modified it, keep the external version and ask for an explicit resolution. Do not delete by extension or empty whole folders.
6. To play without mods, revert only the managed changes. Detect known external mods and leftover loaders. If you cannot confirm a clean state, show the uncertainty before launching. Offer import or a reversible backup with consent.

Saved games require separate treatment. Start with verifiable backups and explicit restore. Per-profile isolation will only be enabled after validating paths, game shutdown and behaviour with Steam Cloud. Never silently overwrite a more recent save.

### Mods and security

- Start with PAK files and texture packs. Add ZIP and later other formats according to demand. For UE4SS, distinguish the shared loader from the Lua and C++ mods. Detect incompatible versions and prevent several packages from replacing the loader among themselves.
- Validate paths and contents before extracting. Reject directory escapes, absolute paths, reserved Windows names, alternate data streams and redirections through links or reparse points. Limit entries, expanded size and disk use. Check duplicates and letter case collisions.
- Distinguish data from executable code. Clearly identify scripts, DLLs and loaders, show provenance and ask for informed consent before enabling them. Never run a package's installers or scripts during its import. A hash checks integrity, not authorship or harmlessness.
- Detect missing dependencies, cycles, incompatible constraints and duplicate destinations. Distinguish proven collisions from possible internal conflicts between PAKs. Do not promise to detect every conflict or to order content that the game does not allow to be controlled.
- Updating must be reversible. Keep the previous profile if the download, validation or deployment fails. Test game version changes before declaring loaders compatible.

### Exchange, community and tools

**GummiPacks.** Define a JSON format with schema version, stable identifier, game, constraints, dependencies, order, allowed configurations and references to artifacts. Publish the schema, an original example and migration rules. The shared format must not contain personal paths, credentials or saves. By default it shares references and hashes. Include files only when their distribution is authorised. If a source is missing, allow the file to be located and verified without swapping the version behind the user's back.

**Downloads.** Implement the local provider first. Add a persistent queue, cancellation, verification, limited retries and resuming when the server supports it. Before integrating Nexus Mods, review its API, authentication, permissions, limits and current download methods. Support opening the official page and importing manually where appropriate. Do not depend on scraping or redistribute other people's files without permission.

**GummiForge.** The CLI and the interface must allow creating a manifest, validating structure and declared compatibility, inspecting conflicts, generating a reproducible package and simulating its installation in a test directory. It offers original templates, a public specification and diagnostics with path and solution. An external author must be able to produce a valid package without touching the launcher's code.

**GummiNet.** Implement optional accounts, voluntary public profiles, following authors, friendships, a catalogue with search, versions, screenshots, favourites, ratings, comments, notifications and exchange codes. Include voluntary statistics, screenshots and community challenges with no integration with the game process. Define permissions for authors, reviewers and administrators. Publications go through validation, quarantine and prior review. Include reports, version withdrawal, blocking, auditing and abuse limits. Separate repository code review from content moderation.

**GummiCloud.** Synchronise configurations and profile manifests with consent. Store credentials in the system's secure store. Use revisions to detect concurrent edits and allow the two versions to be compared or duplicated. Local mode keeps working if the service goes down. Include account export and deletion, a retention policy and server backups with a tested restore. Do not synchronise saves or commercial files in this feature.

## 5. Open source and review

The goal is a public repository that anyone can contribute to through forks and pull requests. If there is no repository, prepare a local one in a dedicated folder. Do not publish under someone else's account, choose an organisation or contract infrastructure without authorisation. Before opening it to the public, confirm with me the holder, available name and licence. I propose MIT or Apache-2.0 for our own code. Check the dependency licences and treat graphic assets separately.

- Include a README with reproducible instructions for Windows, CONTRIBUTING, SECURITY with a private reporting channel, a code of conduct, short issue and PR templates, and real owners in CODEOWNERS when they are known.
- Protect the main branch against direct pushes and enforce independent reviews, passing checks and renewed approvals when the code changes. Require review from the corresponding owner for changes to deployment, updates, credentials, automation or permissions. Document the pending remote settings without presenting them as active.
- Run CI with minimum privileges, actions pinned by revision and no secrets for external contributions. Do not run code from external PRs with publishing permissions. Review dependency and licence changes. Separate building, approval and signing of releases.
- Distribute tagged releases, with release notes, checksums, installer and signed updates. Protect the keys outside the repository. Test clean install, update, recovery and uninstall while preserving saves and personal data.
- Exclude game binaries, third-party mods without authorisation, generated files, private data, personal paths and secrets. This document contains my local path. Replace it with a generic example before including it in a public repository.

## 6. Execution plan

Work in usable vertical deliveries. Each phase must be demonstrable with our own data or legitimate test files. Keep a short decision log and a list of criteria met, with evidence. Move on with independent tasks if the installation, a credential or an external service blocks a check.

| Phase | Delivery                   | Criterion to close it                                                                                                                                            |
| ----- | -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0     | Environment and repository | A clean clone can be built with documented instructions. There is basic CI and contribution rules.                                                               |
| 1     | Desktop and detection      | The application opens, identifies KH3 or explains its state, lets you choose the path, saves preferences and checks again on restart.                            |
| 2     | GummiCore and launch       | It can be launched through Steam with a validated installation. Reversible planning, session locking and recovery exist and are tested in temporary directories. |
| 3     | Mods and textures          | Importing, enabling, disabling, updating and removing a PAK works. You can switch between a modified profile and vanilla without losing external files.          |
| 4     | Profiles and GummiPacks    | Two profiles with different versions coexist. An export is reproduced in another library and detects missing or altered files.                                   |
| 5     | Advanced compatibility     | Compressed archives, UE4SS, Lua, C++, priorities, dependencies and save backups are handled. Verified limitations are left visible.                              |
| 6     | GummiForge                 | A contributor can create, validate, package and install original content from CLI and interface with the same result.                                            |
| 7     | Providers and downloads    | Searching, downloading or importing, verifying, cancelling, resuming and updating is possible without losing the previous profile.                               |
| 8     | GummiNet                   | An author publishes, a reviewer approves and another person discovers and imports a pack by code. Social actions, moderation and withdrawal work.                |
| 9     | GummiCloud                 | Two computers synchronise profiles, resolve a conflict and keep working offline. Recovery of a server backup is verified.                                        |
| 10    | Public beta and 1.0        | The acceptance matrix is completed on real Windows, contributions are reviewed, a verifiable release is distributed and blocking defects are fixed.              |

### Quality without excessive testing

I prefer few, high-value tests. Prioritise one integration test per real risk, with temporary directories and small synthetic packages. Do not chase coverage percentages or generate repetitive tests of getters, trivial visual components or implementation details.

Keep regression cases for dangerous paths, recovery of an interrupted deployment, preservation of external files, profile reproduction and rejection of altered packages. Add permission checks when the server exists. Run formatting, Clippy, relevant tests, type checking and the frontend build. Walk through the visual flows by hand and record specific results.

### Final acceptance of GummiHub

Version 1.0 needs evidence of all these points.

- [ ] Installation, update and uninstall checked on Windows with a standard account. Interface reviewed in Spanish and English, keyboard, scaling and empty states.
- [ ] Real KH3 Steam tested with the game absent, partial download, game closed, active session and update. Vanilla and modded launch checked inside the game.
- [ ] Repeated switching between profiles, complete deactivation, lack of space, unexpected shutdown and external modifications without losing files or saves.
- [ ] Import, downloads, advanced management, GummiForge and modpacks validated by another person on a second computer.
- [ ] Catalogue, community, review, privacy, synchronisation and recovery operational. Local operations work without a server.
- [ ] Public repository, approved licence, reproducible documentation, real branch protections and reviewed publishing flow.
- [ ] Performance measured on a distribution build. Record computer, library size, cold start, memory at rest and profile switch time. Set reasoned budgets from the first measurement and fix regressions.
- [ ] No open issues of data loss, serious security or blocking of main flows. Minor limitations documented and accepted. No filler features.
- [ ] Present an acceptance report and wait for my explicit approval to close GummiHub. **Do not start GummiLink automatically.**

## 7. Reserved future context

The later goal is co-op PvE for two people, each from their own home with their own PC, Steam copy and independent camera. Future priority for Limitcut, Data Battles and Yozora. The full campaign will be left for a later assessment. The mod would be developed in-house, with C++ as a candidate for its integration with Unreal. The network architecture is still undecided.

The [KH Arena page](https://www.nexusmods.com/kingdomhearts3/mods/2654) describes PvP, Steam invitations, rollback and UE4SS. We do not know its internal protocol, nor have we verified PvE synchronisation. Do not copy its files or take for granted that we can use the same services. This note keeps the context for the future and does not create a current task.

## 8. First executable instruction

Start now with the first delivery of phases 0 and 1. Do not reply with just another plan.

1. Read the local instructions, check the current folder, the Git status and the available tools. Respect existing changes. If you are in a generic folder, create a `GummiHub` subfolder. Do not initialise Git in the game directory or in a shared personal folder.
2. Check stable Rust, Cargo, Windows build tools, WebView2, Node and the chosen manager. Do not change global settings unnecessarily. If a requirement is missing, say which and carry on with what you can build.
3. Create the minimal workspace, GummiCore, the Tauri application with React and TypeScript, settings persistence and the first detection adapter. Set up formatting, lint, CI and a short run guide. Avoid generating the rest of the architecture before it is needed.
4. Deliver a polished first window with GummiHub identity, working navigation between Home and Settings, Steam detection, folder picker, explained result and a button to check again. Persist the choice and validate it again on opening. If the game is missing, the window is still useful. Do not show made-up statistics.
5. All reading of the game in this first delivery will be read-only. Do not launch KH3, do not install mods, do not change Steam, do not download KH Arena and do not write to the installation. Check the detector with an empty path and a synthetic temporary structure. Clearly distinguish what was validated with simulated data from what was tested on the machine.
6. Build, run the relevant checks and open the application if the environment allows it. Review the window visually and fix faults. If something cannot be verified, leave a precise record of it. Do not publish yet or push.
7. Finish with a summary of what was implemented, location, exact commands to run it, check results, pending decisions and next delivery. Keep the plan up to date with evidence. The first session must leave usable software and a small base that another developer can understand.
