**English** · [Español](../plan.md)

# Plan

The criteria of the [original brief](original-brief.md) with the evidence available. "Simulated" means synthetic temporary folders or simulated responses in the interface. "Real" means tested on a computer with Steam.

## Phase 0 · Environment and repository

- [x] Workspace, formatting, lint and type checking.
- [ ] A clean clone builds by following the README.
- [x] Basic CI written, with read-only permissions and actions pinned by revision. **Not run**: it needs the remote repository.
- [x] Contribution, security and conduct rules, and templates.
- [x] Owner, name, licence, contacts and maintainers. Decided in phase 10B.
- [x] On GitHub: `main` protected (no direct push, mandatory CI, owner approval for changes by others, renewed if the code changes), private vulnerability reporting and approval to run CI for outside contributors. While a single person maintains the project, their own changes go through CI but not an independent review: GitHub does not let people approve themselves.

## Phase 1 · Desktop and detection

Evidence from 2026-12-25, on Windows 11 with WebView2 159:

| Criterion                              | Evidence                                                                                                                                                                         |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The application opens                  | **Real.** With the production content policy and no errors in the console.                                                                                                       |
| Identifies KH3 or explains its state   | **Real:** Steam, two libraries and the first download in progress, with the folder empty. **Simulated:** the other engine states, and the texts of all of them in the interface. |
| Lets you choose the path               | **Real**, with the Windows picker, a synthetic folder, spaces and "ñ".                                                                                                           |
| Saves preferences and rechecks on open | **Real.** Folder and language are kept after a restart. When the folder is moved, it explains it and lets you go back to automatic detection.                                    |
| Recovery from damaged settings         | **Real.** It warns, creates a new file and keeps the old one.                                                                                                                    |
| Interface permissions                  | **Real.** A command that has not been granted is denied.                                                                                                                         |
| Window sizes                           | **Simulated:** 1120×700, 853×480 (1280×720 at 150%) and 640×420.                                                                                                                 |

Not tested yet:

- KH3 while it is updating and without read permissions.
- Real Windows scaling, screen reader and contrast theme. Visible focus, labels and style rules were reviewed, not full use.
- Installer, updating and uninstalling. They belong to phase 10.

Known limitation: if GummiHub is force-closed and opened again within the next few seconds, WebView2 may still be busy and the window does not appear. Opening it again is enough. A warning should be shown before publishing.

## Phase 2 · GummiCore and launching

Evidence from 2026-12-25:

| Criterion                              | Evidence                                                                                                                                            |
| -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Launch through Steam with KH3 verified | **Real.** "Play" opened KH3, the window changed to "The game is open" and, on closing it, went back to "Play".                                      |
| The game folder is not altered         | **Real.** After launching, the only new thing was `.gummihub\lock`.                                                                                 |
| Reversible planning                    | **Simulated.** Switching between two profiles and the original game leaves the files identical and keeps other people's files.                      |
| Lock                                   | **Simulated.** A second operation on the same installation is rejected.                                                                             |
| Recovery                               | **Simulated.** The process is killed at every point of a change, and again at every point of the recovery. It always returns to the previous state. |
| Recovery from the window               | **Real**, with a synthetic folder: warning, conflict with someone else's file and restore.                                                          |
| Independent review                     | 19 defects confirmed and fixed, with tests for the engine ones.                                                                                     |

Not tested yet:

- A second real launch. The test was done before the fixes from the review, which changed how the lock is held while Steam starts.
- Steam set up to open as administrator.
- A real power cut and a full disk.
- A Steam update in progress with the game already installed.

## Phase 3 · Local mods and profiles

Evidence from 2026-12-25. All the test mods are synthetic PAKs:

| Criterion                                    | Evidence                                                                                                                                           |
| -------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| Import a PAK                                 | **Real**, with the Windows picker: several at once, and an explained rejection of a fake one and one from a newer Unreal. The game is not touched. |
| Turn on, order, update and remove            | **Simulated**, with a synthetic game folder: automated from start to finish, and in the real application except ordering and uninstalling.         |
| Switch between profile and game without mods | **Simulated.** The game files and other people's files stay identical byte for byte.                                                               |
| Bring in a mod installed by hand             | **Simulated.** It is copied to the library and from then on depends on the profile.                                                                |
| Profiles with different versions             | **Simulated.** Each one installs its own, also after moving the library to another folder.                                                         |
| Warning before writing to the real game      | **Real.** "Play" shows the changes and asks for confirmation. It was cancelled and the folder stayed the same.                                     |
| Independent review                           | Two rounds: 29 findings confirmed, some repeated across reviewers, all fixed. The main ones have been repeated in the real application.            |

Not tested yet:

- **No mod has been loaded in the game.** It still has to be confirmed that KH3 reads `~GummiHub` and which mod wins when two overlap.
- "Play" and "Play without mods" all the way to opening the game with this version of GummiHub.
- Moving the library between different drives. Within the same one, and with the folder gone, it has been tested.
- The warning that Steam may still be opening the game.
- A game drive in exFAT, where ordering mods copies them instead of renaming them.
- Libraries with hundreds of mods.

Outside this phase: compressed archives, loaders, Lua and C++ (phase 5). Exporting and comparing profiles was done in phase 4.

## Phase 4 · Profiles and GummiPacks

Evidence from 2026-12-25. Everything with synthetic mods and game folders:

| Criterion                                | Evidence                                                                                                                                        |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Profiles with different versions coexist | **Simulated.** Updating a mod in one profile does not change the other, and the comparison shows the difference.                                |
| Reproduce in another library             | **Simulated**, in the real application with two data folders: export, import, add the files and apply. The installed PAKs have the same hashes. |
| Detect missing files                     | **Simulated.** They are listed with name and size, they block playing with that profile and no other version is accepted in their place.        |
| Detect altered files                     | **Simulated.** A single changed bit is detected when importing and when checking the profile.                                                   |
| Restore a previous state                 | **Simulated.** Mods, versions and order come back, and the state there was is saved.                                                            |
| Upgrade a phase 3 library                | **Real**, with the earlier test library. It keeps profiles, mods and order.                                                                     |
| Published format                         | The example and a real export comply with the schema.                                                                                           |
| Independent review                       | 8 distinct defects confirmed, all fixed, with tests for the engine ones.                                                                        |

Not tested yet:

- **No mod has been loaded in the game**, as in phase 3.
- Sharing a profile between two different computers.
- Profiles with hundreds of mods or with several GB of files to check.

Outside this phase: dependencies, restrictions and configurations (phase 5), download links (phase 7) and sync (phase 9).

## Phase 5 · ZIP, UE4SS, code, dependencies and saves

Evidence from 2026-12-25. Everything with synthetic mods, game and saves, in a separate folder:

| Criterion           | Evidence                                                                                                                                                              |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Compressed archives | **Simulated**, in the real application: six archives at once, three correct and three rejected with their reason. The dangerous ones leave nothing on disk.           |
| UE4SS, Lua and C++  | **Simulated.** They are separated, installed in their place and removed without leaving code behind. A UE4SS included in another mod does not replace the one in use. |
| Consent             | **Simulated.** No version with code reaches the game without accepting it.                                                                                            |
| Priorities          | **Simulated.** `mods.txt` follows the profile order and the dependencies, with `Keybinds` at the end.                                                                 |
| Dependencies        | **Simulated.** Missing ones, versions that do not fit, incompatible ones, cycles and code in the same place block playing and are explained.                          |
| Save backups        | **Simulated.** Back up, warn about a newer save, restore and undo. A restore that fails does not touch the saves.                                                     |
| Visible limitations | In the application and in [code-mods.md](code-mods.md) and [saves.md](saves.md).                                                                                      |

The independent review raised 27 problems and confirmed 26. One is a repeat. All the confirmed ones were fixed. The most serious could delete a UE4SS installed by hand after you had chosen to keep it. The most serious engine defects have a test.

Not tested yet:

- **UE4SS and mods with code inside the game.** Nobody has confirmed that version 4 works with the current build.
- Backing up and restoring real saves, and how Steam Cloud responds.
- The warning about other people's code next to UE4SS has been tested in the engine, not on screen.
- ZIPs of several GB.

Outside this phase: RAR and 7z, Blueprint mods, saves per profile, creating manifests (done in phase 6) and downloading UE4SS or dependencies (phase 7).

## Phase 6 · GummiForge

Evidence from 2026-12-25. Everything with synthetic projects, game and library:

| Criterion                                               | Evidence                                                                                                                                                                                                                                                           |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Create, validate, package and install from the terminal | **Simulated**, with the real program and the three templates. The C++ one first asks for the DLL, which its author compiles.                                                                                                                                       |
| The same from the application                           | **Simulated**, in the real application, including the Windows dialogs for choosing a folder and a file.                                                                                                                                                            |
| Same result                                             | The package created in the application and the one from the terminal have the same SHA-256. Importing both gives only one mod.                                                                                                                                     |
| Reproducible package                                    | Two identical projects, in different folders and created in a different order, give the same ZIP byte for byte.                                                                                                                                                    |
| Correct PAK                                             | Identical byte for byte to the one created by [repak](https://github.com/trumank/repak), an independent tool.                                                                                                                                                      |
| Diagnostics with path and fix                           | The usual errors have a test, in Spanish and in English.                                                                                                                                                                                                           |
| Simulation                                              | Installs and removes with the real engine in a test folder, and checks that nothing is left.                                                                                                                                                                       |
| Without touching the launcher code                      | The [guide](gummiforge.md) includes the public specification of the package.                                                                                                                                                                                       |
| Independent review                                      | It confirmed its 32 findings, several repeated. A second review, of the fixes only, found 11 more. All are fixed. The most serious deleted parts of the description when saving it, confused which project was open or installed code that was not in the package. |

Not tested yet:

- **No package has been loaded in the game.**
- The rules about Unreal assets, with real KH3 files.
- That UE4SS starts the Lua and C++ templates.
- That another person can follow the guide without help.
- Projects of several GB, and the same package created on two different computers.

Outside this phase: publishing or downloading mods (phase 7), compiling code and preparing Unreal assets.

## Phase 7 · Providers and downloads

Evidence from 2026-12-26. Everything with a fake GitHub, catalogue and files served on the computer itself:

| Criterion                 | Evidence                                                                                                |
| ------------------------- | ------------------------------------------------------------------------------------------------------- |
| Search and download       | **Simulated**, in the real application: search, releases, catalogue, download and import.               |
| Pause, drops and retries  | **Simulated.** It carries on where it was after a pause and after a drop halfway through the file.      |
| Altered file              | **Simulated.** If the SHA-256 does not match, it is deleted, explained and the profile stays as it was. |
| Update                    | **Simulated.** It keeps the previous version and saves the state of the profile first.                  |
| Source and security       | Engine tests: local addresses, redirects, sizes and pages instead of files.                             |
| Nexus Mods and GameBanana | Only their page. The reason and the sources, in [downloads](downloads.md).                              |
| Independent review        | Its findings are fixed. The on-screen ones were resolved when the interface was redone.                 |

Not tested yet:

- **A real download from GitHub.**
- Slow servers, a company proxy and files of several GB.
- The warning that another window is already downloading has been tested in the engine, not on screen.

Outside this phase: downloading from Nexus Mods or GameBanana.

## New interface

Requested by the owner on 2026-12-26. The reasons are in [decisions 036 to 039](decisions.md). Checked in the real application, with synthetic data:

| Criterion                    | Evidence                                                                                                                                                                                           |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| User journeys                | Profiles, adding mods, accepting code, exploring, downloading, updating, comparing, sharing and importing a profile, restoring a save, creating a mod and settings, with no errors in the console. |
| Keyboard                     | The order is logical and focus returns to its place when menus and dialogs close. The arrow keys work in menus, tabs and the search box.                                                           |
| Contrast                     | No active text below 4.5:1 in My profiles, a profile, Explore, Downloads and Settings, in both themes.                                                                                             |
| Large text and narrow window | Checked by eye. At 620 pixels the sidebar shrinks to icons.                                                                                                                                        |
| Languages                    | Spanish throughout the whole journey. In English only Settings and My profiles have been seen.                                                                                                     |

Not tested yet:

- **A real screen reader** and the Windows high contrast mode.
- The text over the Home illustration, whose contrast depends on the image.
- Pressing "Play" in the new interface: it would open the game.

## Phase 8 · GummiNet

Evidence from 2026-12-26. A real server on the computer itself, used from the real application with made-up accounts. How it works and its limits, in [GummiNet](gumminet.md):

| Criterion                   | Evidence                                                                                                                                                                  |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Publish, approve and import | One person publishes, another approves and a third, with another data folder, opens the code and imports. They see what they are missing and where it is downloaded from. |
| Versions                    | The new one starts from the previous one, with its text and images. It can be cancelled while it is in review.                                                            |
| Taking part                 | Favourites, "I use it", rating, comments, following, friendship, blocking, notifications, screenshots and challenges.                                                     |
| Moderating                  | Rejection with a reason, report, suspension, roles and log. The server tests cover that nobody decides on their own content or does what their role does not allow.       |
| Withdraw                    | The code stops working, the author receives the reason and imported profiles remain.                                                                                      |
| Accounts                    | Create, sign in, wrong password, recover, change password and sign out. On signing out, the session does not stay in Windows.                                             |
| Interface                   | Keyboard, minimum contrast of 4.5:1 in both themes and 620 pixels, with no errors in the console. With the server down it is explained and you can retry.                 |

Not tested yet:

- **A server on the internet**, behind a proxy with HTTPS, and with many people at once.
- The English texts of Community, on screen, except My account and Cloud.
- An independent security review of the server. It should be done before opening it to the public.

## Phase 9 · GummiCloud

Evidence from 2026-12-26, with two real applications at once, each with its own data folder as if it were another computer, and a server on the computer itself. How it works in [GummiCloud](gummicloud.md):

| Criterion                     | Evidence                                                                                                                                                                                          |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Two computers sync            | A profile and the settings go from one to the other in both directions. On receiving a profile a restore point is saved and you can see which files are missing.                                  |
| They resolve a conflict       | With changes on both sides neither is touched and the differences are shown. All three ways out tested: keep both, use this computer's and use the cloud's.                                       |
| They work offline             | With the server stopped, profiles are changed just the same and stay pending. When it comes back, they are sent.                                                                                  |
| Server recovery               | Backup with the server running, deletion of an account and restore. Everything comes back except the deleted account. A damaged backup and restoring with the server running are rejected.        |
| Export and delete the account | The export creates its folder with the data and the images. Deleting requires the password, and afterwards you cannot sign in. A test checks that no publications, comments or cloud data remain. |
| Retention                     | The server applies it on start-up and every day. A test checks what expires and what stays.                                                                                                       |
| Interface                     | Keyboard, minimum contrast of 4.5:1 in both themes, 620 pixels and the new screens in English.                                                                                                    |

Not tested yet:

- **Two different computers** and a server on the internet.
- An independent security review, pending since phase 8.

## Phase 10 · Official network server

Phases 10 to 14 are those of [the official network](official-network.md#plan), which replace the end of the original brief.

Evidence from 2026-12-26, on one computer, with PostgreSQL 17 and a test store that checks signatures like S3:

| Criterion             | Evidence                                                                                                                                                                                                      |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust on Vercel        | `vercel build`, without an account, creates the function, the routes and the daily task. The program responds on Linux.                                                                                       |
| PostgreSQL            | All the server tests, each with its own tables. With two servers at once on the same data, the limits are enforced across both.                                                                               |
| Files kept separately | An image is not visible before it is approved, its temporary address does not work for another one and it disappears when the account is deleted. GummiHub shows it without sending its session to the store. |
| Backups               | Daily backup in the store and full backup to a folder. A damaged one is rejected. Restoring with 12 clients reading and writing gave no errors.                                                               |
| Encrypted connections | With real Neon and Amazon S3 and made-up keys, the connection is encrypted and they reject the key. A certificate that is not trusted is not accepted.                                                        |
| Application           | Two real applications sync, publish a screenshot, moderate it, see it and sign in again after a restore.                                                                                                      |

On the internet, since the same day: the server responds at `gummihub.aruger.dev`, closed to the public, with database and files on Neon. What has been checked and what is missing is in the [guide](network-setup.md#6-what-has-been-checked).

## Phase 10B · Identity and public repository

It comes before pushing the code to GitHub, and nothing is pushed until the owner approves it.

- [x] Identity: logo, application icon, header and sharing image. Two rounds of proposals; the owner chose the block ship.
- [x] Repository details: `arugerdev/gummihub`, GPL-3.0 and private reports through GitHub.
- [x] Visual README in Spanish and English, with real screenshots without game material, status and roadmap.
- [x] Documentation in Spanish and English, linked to each other.
- [x] Review of keys, personal paths, links and dependency licences.
- [x] Approval, first commit and push.
- [x] On GitHub: private vulnerability reporting, `main` protected and sharing image.

## Phase 11 · Mods on the network

- [x] A sheet for each mod and sending it from GummiHub, with authors, permission and dependencies.
- [x] Automatic check, the same on the server and in the application.
- [x] Quarantine and review, with the Windows antivirus.
- [x] Mods with code only from authorised people.
- [x] Urgent withdrawal, warning whoever has it.
- [x] Two-step verification, required to review and administer.
- [x] Put on the internet server on 2026-12-27, closed to the public.

Evidence from 2026-12-26, on one computer, with PostgreSQL 17, a test storage that checks signatures as S3 does, a simulated game and made-up mods. Two real applications at once, one of whoever sends and one of whoever administers:

| Criterion         | Evidence                                                                                                                                                    |
| ----------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Sending           | A ZIP reaches the storage without going through the server and without giving it the session. One with a program is rejected before it leaves the computer. |
| Quarantine        | Nobody else sees it until it is approved. The reviewer downloads it separately, Windows scans it, and it goes to their library only when asked.             |
| Approval          | It cannot be approved without confirming the three checks. What its own author approves is recorded separately.                                             |
| Code              | It cannot be sent without authorisation. With it, the report shows the file and the line that opens other files.                                            |
| Urgent withdrawal | It is no longer seen, and the other application warns when opened, with the reason and the option to uninstall it.                                          |
| Second factor     | A role is of no use until it is turned on. Signing in again asks for the code, and a false or repeated one is rejected.                                     |
| Tampered files    | Automatic tests: one that is not the one announced is not accepted, and one altered while downloading is deleted.                                           |

Not checked: large files on the real storage, a mod that the antivirus detects, and codes from a real phone app.

Sometimes the GummiHub process did not end when the window was closed. The cause was found on 2026-12-27 and is in [decision 076](decisions.md).

## Phase 12 · Explore and install

- [x] Explore opens with the mods of the network, to search them and install them with one click along with what they need.
- [x] "Check for news" and updating, without telling the server what each person has.
- [x] A code brings a profile and downloads by itself all that is in the network.
- [x] Reviewed mods can be kept in a separate storage, with its own space limit.
- [ ] Choosing and setting up that storage. The owner decides.
- [x] Put on the internet server on 2026-12-27, closed to the public.

Evidence from 2026-12-26, on one computer, with PostgreSQL 17, two test storages that check signatures as S3 does, a simulated game and made-up mods. Two real applications at once:

| Criterion        | Evidence                                                                                                                                         |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Installing       | One click brings the mod and the other one that it needs, and warns about what is not in the network. It works without an account.               |
| Code             | A mod with code comes in turned off and asks for permission, even if it has been reviewed.                                                       |
| Updating         | "Check for news" finds the new version. When updating, the previous one is kept.                                                                 |
| Profile by code  | In the second application, three mods are downloaded and turned on with nothing else to do. The one withdrawn from the network shows as missing. |
| Separate storage | A 73 MB mod reaches the storage for mods in two parts. What is in quarantine stays in the other one.                                             |
| Storage off      | Explore works and the download retries. When the storage is back, it goes on.                                                                    |
| Tampered file    | One changed inside the storage is rejected and does not enter the library.                                                                       |

Not checked: a storage on a server of one's own, a Cloudflare tunnel, and many downloads at once.

## Phase 13 · A single network and the website

- [x] GummiHub comes with the official network set up. It asks for no address, and it can be turned off in Settings.
- [x] GitHub, links and catalogues are left for the review team.
- [x] When importing a file of one's own, it warns that nobody has reviewed it.
- [x] "Make mods" is hidden until it is turned on in Settings.
- [x] The server shows a website in Spanish and English, with the sheets of the mods and the download button.
- [x] Put on the internet server on 2026-12-27, closed to the public.

Evidence of 2026-12-26, on one computer, with PostgreSQL 17, the real application and made-up mods:

| Criterion     | Evidence                                                                                                                                                           |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| First start   | With nothing set up, Explore shows the mods of the network and one click installs one with what it needs. No account.                                              |
| Network off   | Explore and Community say so and let you turn it on. No request is made to the network.                                                                            |
| Other sources | Without an account they are not seen, and asking for them without the screen is refused. With an administration account they appear, and without the role they go. |
| Own files     | The warning shows when adding two PAKs.                                                                                                                            |
| Website       | Seen on a computer and at the width of a phone, with light and dark themes. It does not show withdrawn, unapproved or unlisted mods, nor run a title with code.    |

On 2026-12-27 the website answered on Vercel, in both languages and with the owner's session. Without it, it does not let anyone in.

Not checked: downloading the installer, which was not published then.

## Phase 14 · Public beta and 1.0

- [x] A workflow builds the installer when a tag is created, signs its provenance and leaves it as a draft.
- [x] The installer includes the licences of everything inside it.
- [x] GummiHub tells when there is a new version. It does not update itself.
- [x] Installing, updating over it and uninstalling keeps the data.
- [x] Performance measured in the release build, with budgets.
- [x] The website has rules and a privacy text. The owner approved them on 2026-12-27, with GitHub as the contact.
- [x] Network open and first installer published (0.1.1), by decision of the owner.
- [x] A PAK mod checked inside the game. Mods with code and the order between two mods are still missing.
- [ ] Another person, on another computer.
- [ ] Express acceptance of version 1.0.

The measurements and the acceptance report are in [publishing a version](release.md). The workflow ran for the first time with the tag `v0.1.0`, which was left as a draft. Multiplayer stays out until the full version is accepted.

## More games

- [x] A library, profiles and saves for each game.
- [x] [Kingdom Hearts II](kh15-25-steam.md) with whole files and scripts. **Not tested inside the game.**
- [x] Kingdom Hearts, Re:Chain of Memories and Birth by Sleep, the same way. **Not tested inside the games.**
- [x] [Dream Drop Distance and 0.2 Birth by Sleep](kh28-steam.md), the latter only with PAKs. **Not tested with the game.**
- [x] [Mods that combine changes](kh15-25-steam.md#mods-that-combine-changes) inside a file: texts, tables and pieces. **Not tried inside the game.**
