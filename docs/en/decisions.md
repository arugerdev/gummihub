**English** · [Español](../decisiones.md)

# Decisions

A short record. A decision is replaced by another entry, never deleted.

## 001 · Technical base (2026-12-25)

- **Tauri 2.13, not 3.** Version 3 is still in alpha.
- **TypeScript 6.0, not 7.** `typescript-eslint` 8 declares support up to 6.0. This will be reviewed when it supports 7.
- **Stable Rust with MSVC**, selected in `rust-toolchain.toml`. It has to be installed first: rustup does not download on its own a channel that includes the platform. It is the build environment Tauri recommends on Windows, and it avoids depending on each computer's default.
- **pnpm** as the only package manager for the frontend.
- **Our own CSS and Windows typefaces.** Two views do not justify a component library, and no third-party fonts are distributed.

## 002 · Three crates (2026-12-25)

`gummi-core` depends on nothing. `games` isolates the Windows registry and Steam's formats. `storage` isolates SQLite. There is no adapter trait: with only one game there is no way to know what has to vary. It will be extracted with the second.

## 003 · The interface does not send paths (2026-12-25)

The folder picker is opened from Rust and the chosen path does not pass through JavaScript. So the interface cannot ask for an arbitrary location to be read, and there are no round-trip conversions. SQLite stores paths as UTF-16 without converting them, so it accepts Windows names that are not valid Unicode. The current picker (`rfd` 0.18) does not: it treats those folders as a cancellation. It is a very rare case and will be reviewed when updating it. Each of our own commands requires an explicit permission and no other permission is granted.

## 004 · A chosen folder always wins (2026-12-25)

If the chosen folder stops being valid, GummiHub explains it and offers to go back to automatic detection. It does not change location on its own: in later phases that could deploy mods to another installation.

## 005 · Unreadable settings (2026-12-25)

If the file is damaged or comes from a later version, the application opens with initial values, warns and offers to create another one. The original is renamed, never deleted. A locked file or a full disk does not offer that way out, because they are temporary problems.

## 006 · "Version not verified" (2026-12-25)

The list of verified builds is empty. A complete installation is shown as "not verified" until someone tests that build inside the game.

Opening the game is not enough to verify it: it will be necessary to check that it accepts mods and returns to its original state (phases 3 and 4).

## 007 · The journal lives in the installation (2026-12-25)

The journal, backups and lock are in `.gummihub`, inside the game, and not in the application's data. So everything is on the same disk and is moved without copying, it follows the folder if the folder changes place, and it is not lost when the settings are reset. Details in [deployment](deployment.md).

## 008 · Recovery always undoes (2026-12-25)

Completing what was missing would require trusting files that may have changed since then. Going back only needs what is already saved.

## 009 · Launching locks the installation (2026-12-25)

Steam does not report what it does between accepting the order and opening the game. In the first real run 2 min 6 s went by, with no signal at all in the Windows registry. During that time GummiHub holds the lock, for up to 15 minutes, so that nobody changes files with the game about to open. It is lost if GummiHub is closed.

## 010 · A single "Play" button (2026-12-25)

"Play without mods" will appear when GummiHub can install mods; today it would do the same as "Play". Files that do not come with the game are shown as "unrecognised", without claiming they are mods.

## 011 · Its own folder for mods (2026-12-25)

They are installed in `Content\Paks\~GummiHub`, not in `~mods`. So they are not mixed with the ones someone put there by hand, and everything from GummiHub is recognised and removed without doubt.

## 012 · Our own PAK reader (2026-12-25)

It only reads the index, with size limits, to reject what the game would not open and to find files repeated between mods. It is about 200 lines. The `unpak` library covers extraction, compression and encryption, which are not needed here. Nothing is extracted or run.

## 013 · Profiles point to exact versions (2026-12-25)

Updating a mod only affects the profile in use. A version cannot be deleted while any profile uses it. Going back to the previous one means choosing it.

## 014 · The game changes on play (2026-12-25)

Enabling mods or switching profile only changes preferences. Home shows what is going to change, and it is applied with "Play". It replaces 010: "Play without mods" removes GummiHub's mods without altering the profile. If there are files from elsewhere, it warns that they will keep working.

## 015 · Mods on a version that is not verified (2026-12-25)

The paths have been checked in the real installation, but no mods have been tested in the game. Installing them is allowed with a warning, once per build. Preventing it would leave GummiHub with no function.

## 016 · Share references, not files (2026-12-25)

A [GummiPack](gummipack.md) carries names, sizes and hashes. Including the PAKs is not offered: GummiHub cannot know whether their author allows them to be distributed. Since phase 7 it also states where each mod is downloaded from, if known.

## 017 · Only the enabled mods (2026-12-25)

Disabled ones do not affect the game and would reveal what else the person has. When a profile is updated or restored, those not in the list are kept, disabled.

## 018 · A profile can be incomplete (2026-12-25)

Requiring every file on import would force people to gather them before anything could be saved. The profile is created, says what is missing, and cannot be played with until it is completed or you explicitly carry on without those mods.

## 019 · Automatic previous states (2026-12-25)

They are saved on installing and before replacing, without anyone having to remember. They are the same kind of list as a GummiPack, so comparing, importing and restoring share the rules. The limit of 10 avoids holding on to old versions forever.

## 020 · A ZIP is split into mods (2026-12-25)

A mod's identity is its content, not the ZIP. So a loose PAK and the same one inside a ZIP are a single one, shared profiles stay valid and the GummiPack schema does not change. The ZIP is not kept: it would take up twice the space. Consequence: the original file cannot be recovered from GummiHub.

## 021 · Only one UE4SS (2026-12-25)

It is one more mod in the library, with versions, and there cannot be two. The one that another mod brings is saved, but it does not replace the one in use. GummiHub does not include it. How it arrives: [078](#078--ue4ss-comes-by-itself-2026-12-27).

## 022 · Accept code, version by version (2026-12-25)

The question is asked on enabling and not on importing, because importing runs nothing. The check is in the library, so no screen can skip it.

## 023 · Edited settings are respected without asking (2026-12-25)

Editing a UE4SS `.ini` is normal. Treating it as a conflict would ask every time and would put the changes at risk. Consequence: after it has been edited, that file does not receive the changes from a new version of the mod.

## 024 · Our own manifest, optional (2026-12-25)

There is no common format in KH3 mods for declaring dependencies. [`gummihub.json`](manifest.md) is optional and is generated by [GummiForge](gummiforge.md). Without it only what can be seen in the files is checked.

## 025 · Save backups before playing with mods (2026-12-25)

They are automatic because damage is discovered late. Restoring is always manual, shows the dates and first saves what is there. They are not separated by profile until Steam Cloud has been checked.

## 026 · A project is a folder with fixed places (2026-12-25)

GummiForge does not keep settings of its own or ask you to choose files one by one. What is in `pak` and `code` is published and the rest is not, and it says so. That way a source file or a private file does not end up in the package by accident.

## 027 · GummiForge creates the PAK (2026-12-25)

The person only places files and does not need UnrealPak. Version 4 without compression is the simplest one that Unreal 4.17 reads. The result was compared byte by byte with that of [repak](https://github.com/trumank/repak), which is not included because it is only distributed from Git.

## 028 · Reproducible with the same version (2026-12-25)

The ZIP is identical for the same version of GummiForge. Promising it forever would force us never to update the compressor or not to compress. A mod's identity does not depend on the ZIP, so nothing breaks if it changes.

## 029 · The terminal does not create the library (2026-12-25)

`install` uses the application's library and fails if it does not find it. Creating another, empty one in its place, for example with a disk disconnected, would remove the mods from the game on the next play.

## 030 · Nexus Mods and GameBanana, only their page (2026-12-25)

Their terms ask for the application to be registered or for an agreement, and that is up to the owner. Meanwhile the page is opened and the mod is imported by hand, without extracting data from their websites. The details and sources are in [downloads](downloads.md). The consequence is that GummiHub cannot announce new versions of those mods.

## 031 · GitHub and open catalogues (2026-12-25)

GitHub allows downloading without an account and is where UE4SS is published. The [catalogue](catalogue.md) is a file that anyone can host, so no server is needed. GummiHub does not come with any set up: choosing one would be recommending mods that nobody has checked.

## 032 · No automatic connections (2026-12-25)

GummiHub only connects when asked to. In return, new versions are not seen until "Check for news" is pressed. Since 2026-12-26 it can be turned on in Settings to check for them on opening. It is off by default and never downloads.

## 033 · A file is the same one or it is no good (2026-12-25)

If the size or the SHA-256 do not match, it is deleted and there is no option to carry on. On resuming, the identifier given by the server is also compared, because GitHub's file server does not check by itself whether the file has changed.

## 034 · `ureq` with Windows security (2026-12-25)

It is a small client with no task runtime of its own. It uses the Windows certificates and proxy, which is what a work computer or one with antivirus expects. The version is pinned because the part that prevents connecting to the local network is not yet stable in `ureq`.

## 035 · What is downloaded is added by itself, with conditions (2026-12-25)

Asking for a download is already asking for the mod. It is added once, only if the profile in use is the same as when it was asked for, and its state is saved first. If it is rejected, it is not tried again.

## 036 · Interface with a sidebar (2026-12-26)

The owner asked for it to be redone and gave reference images: an almost black background, a cyan accent and a dominant "Play" button. The style and layout were taken. What they showed with no real function (other games, community, account and hours played) does not appear. The reference rules on looks, not on scope.

Mods live inside their profile, because enabling and ordering them depends on it.

## 037 · The game's artwork is not included (2026-12-26)

The background, logo and icon of Kingdom Hearts III are read from the Steam cache on the computer and are not copied. So no third-party material is distributed. If they are not there, a plain background is used. The covers: [088](#088--official-logos-and-covers-read-from-the-computer-2026-12-29). The person can choose their own images.

## 038 · Our own title bar (2026-12-26)

The search box and notices share a line with the window buttons. The consequence is that moving, maximising and closing depend on GummiHub and have to be tested with every change.

## 039 · Lucide icons (2026-12-26)

`lucide-react` has an ISC licence and only the icons used are included. A button that carries only an icon has a name for screen readers.

## 040 · GummiNet with Axum and SQLite (2026-12-26)

> The SQLite part is replaced by 051.

The brief proposed Axum and PostgreSQL "where appropriate". Axum is kept and PostgreSQL is swapped for SQLite: the server comes down to one program and one file, with the same engine GummiHub already uses, and it can be tested on any computer. The limit is a single server. If a community outgrows it, it will have to migrate.

## 041 · Accounts without email (2026-12-26)

Username, password and a recovery key that is shown once. Not storing email addresses avoids the most sensitive piece of data and depending on a sending service. In return, whoever loses both things loses the account.

## 042 · The server does not store mods (2026-12-26)

Only GummiPacks, text and images, for the same reason as in decision 016. A mod with no known source cannot be downloaded by whoever imports the profile, and a warning is given before publishing.

## 043 · Everything is reviewed before it is seen (2026-12-26)

Every version, including later ones. Nobody decides on their own work, so a community needs at least two people. Comments are moderated afterwards, because reviewing them first would prevent conversation.

## 044 · A published profile belongs to whoever published it first (2026-12-26)

It is recognised by its identifier. So nobody publishes a "new version" of someone else's profile. To share a variant, you duplicate the profile, which gets another one.

## 045 · No server set up (2026-12-26)

There is no official one, so the person types the address. The session is stored with `keyring` in the Windows credentials and the interface never receives it.

## 046 · The person decides conflicts (2026-12-26)

Revisions are compared and not dates, because a computer's clock can be wrong. The two lists are not merged: the order of mods matters and a mix might not work. Keeping both is offered.

## 047 · The cloud is not encrypted against the server (2026-12-26)

A list of mods is not very sensitive, and encrypting it would require another key which, if lost, would make it unrecoverable. This is said clearly, and no paths, saves or files are sent.

## 048 · The profile name belongs to each computer (2026-12-26)

All installations start with a "Principal" profile. If the name were synchronised, bringing over the one from another computer would always clash or would rename both.

## 049 · Deleting the account is immediate and survives a restore (2026-12-26)

The server keeps a hash of deleted names for 90 days and backups last 30, so restoring one does not bring back whoever left. The hash is not anonymous: anyone who has the data can check a specific name.

## 050 · Backups with SQLite, without another program (2026-12-26)

> Replaced by 053.

`VACUUM INTO` gives a consistent copy with the server running, with no new dependencies. Scheduling it is the job of whoever maintains the server.

## 051 · PostgreSQL on the server (2026-12-26)

Vercel does not keep files and can have several copies of the server at once, so SQLite does not work. There was no real data to convert, and keeping both databases would duplicate every query.

Changes are made one at a time, as before, so that what is checked is still true when it is saved. Reading does not wait. If one day there are too many changes at once, this is the first place to look.

## 052 · Files, outside the database (2026-12-26)

The free database has only 1 GB. The server does not hand them out: it checks the permission and gives an address that expires. GummiHub does not send its session to that address.

A file is noted as a leftover before it is uploaded and stops being one when it is published. If something fails halfway, the daily clean-up deletes it.

## 053 · Our own backups (2026-12-26)

`pg_dump` would have to be the same version as the database, and on Vercel it cannot be installed. The server writes the tables with `COPY`, a hash and the list of images. A test fails if a table is added and nobody decides whether it goes into the backup.

Restoring moves what was there somewhere else instead of deleting it.

## 054 · Vercel, in a separate piece (2026-12-26)

`apps/vercel` only starts the server from `apps/server`, which knows nothing about Vercel. Its Rust support is in beta: if it fails, `gumminet serve` works on any VPS with the same data.

## 055 · A Rust toolchain without a system name (2026-12-26)

`rust-toolchain.toml` asked for the Windows one, which does not exist on Linux. Vercel builds on Linux. On Windows, `stable` is still the same one if `rustup` was installed with the normal option.

## 056 · Files, in Neon for now (2026-12-26)

The owner prefers not to give a card, and Cloudflare R2 may ask for one. Neon's storage gives 5 GB without it, sits next to the database and does not add another account.

**Its limit is downloads**: 5 GB a month, shared with the database. Once that is exceeded, everything stops until the following month. It is enough for images and tests, not for handing out mods to the public: it would be about 100 downloads of a 50 MB mod. Another one has to be chosen before opening it (065). Changing only requires copying the files and other keys.

## 057 · A ship made of blocks (2026-12-26)

The owner chose between two rounds of proposals. The logo is a ship assembled from cubes, with its own drawing and lettering, with no fonts or material from Kingdom Hearts. The originals are in `assets/brand`. Below 48 pixels a ship with fewer cubes is used, because the full one cannot be made out.

The repository's screenshots use a simulated game and made-up mods. On a real computer, the cover shows the images that Steam stores on it. GummiHub does not distribute them, so they cannot appear in the screenshots either.

## 058 · GPL-3.0 (2026-12-26)

Whoever distributes a modified version has to publish its code. It fits with the licences of the dependencies, which `cargo-deny` checks. Whoever only runs a modified server, without distributing it, is not obliged: that would be required by the AGPL.

## 059 · README in English and documentation in two languages (2026-12-26)

The README that GitHub opens is in English, because the modding community uses it, and it links to the Spanish one at the top. `docs` is in Spanish and `docs/en` in English, with the same pages. If they do not match, the Spanish one prevails.

## 060 · The server and the application look inside with the same code (2026-12-26)

Reading PAKs, ZIPs and manifests moves from `crates/library` to `crates/contents`, which also works on Linux. That way the server rejects the same things GummiHub would not install, and both recognise a mod by the same hash. A test checks that they match.

## 061 · Mods are uploaded to the storage and checked afterwards (2026-12-26)

Vercel accepts 4.5 MB per request, so the file cannot go through the server. The server gives an address signed for an exact size and, when it is done, reads what was uploaded. Until then the version does not exist for anyone else. What never gets checked is deleted the next day.

The limits (200 MB, 50 MB for newcomers and three quarters of the space) are for the free plan. With another storage they can be raised.

## 062 · The scan, on the reviewer's computer (2026-12-26)

An antivirus on the server would require another paid machine or sending the mods to a third party. The Windows one is already on the reviewer's computer. If it cannot be used, GummiHub says so instead of taking the file as clean.

The confirmation of having tried it is the reviewer's word: the server cannot check it, only require it and record who approved.

## 063 · Warning without knowing who has what (2026-12-26)

To warn about a harmful mod, the server publishes the whole list of hashes and each GummiHub compares. The alternative, asking about one's own mods, would tell the server what each person has. The list survives restoring an earlier backup.

## 064 · Second factor with an app of codes (2026-12-26)

TOTP works without e-mail, SMS or another service. `qrcode` is added to draw the code in the application, and `hmac` and `sha1` on the server because the standard uses them. Accounts with a role from before this change cannot use it until they turn it on.

The server stores the key in a way that can be read, because it needs it. Encrypting it with another key stored next to it would protect little.

## 065 · The mods, in a separate storage (2026-12-26)

Neon's free plan is not enough to distribute mods (056). One option is a server of one's own at home with a Cloudflare tunnel. It is possible, so reviewed mods can go to another storage. Pictures, backups and the quarantine stay where they were, and without setting it up nothing changes.

- **A tunnel needs no public IP**, because it goes out from home. Free Cloudflare [cuts each upload at 100 MB](https://developers.cloudflare.com/support/troubleshooting/http-status-codes/4xx-client-error/error-413/), so the server sends large files in parts of 64 MiB.
- **Cloudflare may limit** a free account that mostly distributes large files. [Its terms](https://www.cloudflare.com/service-specific-terms-application-services/) give no figure.
- **If the home goes down there are no downloads**, but the rest works. What is pending deletion there waits, and the daily backup is made all the same.
- **A program that speaks S3 is needed.** The free edition of MinIO is no longer maintained. [Garage](https://garagehq.deuxfleurs.fr/documentation/reference-manual/s3-compatibility/) is, although it warns that a single computer does not protect from losing the disk.

Other options without a card: Tigris (5 GB) and GitHub releases, whose rules allow excessive use to be slowed down. Changing from one to another means copying the files and setting other keys.

## 066 · The network is one more provider (2026-12-26)

A mod of the network is stored with its code and the version number, like one from GitHub with its project and tag. That way it uses the same queue, the same checks and the same way of going back.

The interface sends a code, not an address. The server says at that moment which file, size and hash correspond to it. A withdrawn mod can no longer be installed, even if the list on screen is old.

Having been reviewed skips no step: code still asks for permission.

## 067 · New versions, without asking about one's own (2026-12-26)

As with the warnings (063), the server gives the whole list of versions and each GummiHub compares. Mods that are only found with their code are not in it, so as not to reveal them: they are updated from their sheet. The answer can take 4 MB, a few thousand mods. If it gets close, it will have to be asked for in parts.

## 068 · The server says where each mod of a profile is (2026-12-26)

When a profile is asked for by its code, the server compares the hashes with the approved versions and corrects the origin. It works even if whoever shared it had the mod from elsewhere or lied, and it is worked out again each time. An unlisted mod is only pointed out if the profile already had its code.

## 069 · Mods in Explore, not in Community (2026-12-26)

There were two places to look for mods. Those of the network are now the first thing in Explore. GitHub and catalogues stay in other tabs until phase 13.

## 070 · A single network, on from the start (2026-12-26)

The address is inside GummiHub and is not asked for. It can be turned off in Settings, and then no request goes out to it. It is on without asking because that is where the mods come from. No account is needed, and the only thing requested without the person doing anything is the list of harmful mods, without saying which ones they have.

If someone had another address saved, it is ignored along with its session: that account is not one of this network.

## 071 · Other sources depend on the role (2026-12-26)

GitHub and catalogues are kept because the review team uses them to bring mods. GummiHub remembers whether the server said that the account reviews, and without that it refuses those actions, not just hides them. Whoever modifies their copy can get past it and only affects themselves: what is handed out is decided by the server.

Mods already installed from there stay. Removing them would break profiles that work.

## 072 · The website, inside the server and without JavaScript (2026-12-26)

Another web project would have to ask the server for the data, and there would be two things to maintain and publish. The pages are few and only to be read, so the server itself writes them.

`maud` is added, which checks the HTML when compiling and neutralises all text written by people. Doing it by hand in each place is how attacks get in. As a second barrier, the pages forbid any script.

The website does not give out the file of a mod. Outside GummiHub nobody would check its hash or ask for permission for code.

## 073 · Telling about the new version, without installing it (2026-12-27)

A safe automatic update needs a signing key that someone has to keep and not lose: whoever steals it can install anything on everyone. For the beta, telling is enough. The number comes from the server of the network and the download address is fixed in the program, so a false number would only lead to the official website.

## 074 · Publishing in two steps (2026-12-27)

The workflow builds and leaves a draft, and a person publishes it. The part that runs the project's code cannot write to the repository, and the part that can write does not run the project's code. GitHub signs the provenance, without keys of our own.

## 075 · Rules and privacy, on the website (2026-12-27)

The server writes them, like the rest, and GummiHub links to them when creating an account. They say what the code does today, and have to change with it. The owner approved the texts on 2026-12-27 and chose the private GitHub form as the contact. Issues will not do, because they are public. If a name other than `arugerdev` is needed, it is set in `GUMMINET_RESPONSIBLE` and does not stay in the repository.

## 076 · A fix in `tao` before it is published (2026-12-27)

GummiHub stayed alive without windows when another program closed it. `tao`, the window library of Tauri, has an invisible window that drives the application. If another program asks that window to close, it disappears, and when the visible one is closed later nothing ends the process. Those two steps always reproduce it.

`tao` already [ignores that request](https://github.com/tauri-apps/tao/pull/1485), but no published version has the fix. That exact change is used, pinned by its identifier. Ending the process ourselves would leave the visible window broken after the first step. When a version after 0.38.0 comes out, the patch in `Cargo.toml` and the permission in `deny.toml` are removed.

## 077 · The storage for mods, at home (2026-12-27)

The server at home of decision 065 is chosen, with Garage and a tunnel. `deploy/mods-store.sh` installs it, and checks the hash of Garage because its website does not publish any. Neither program can connect to the other computers of the house, in case someone got into them.

The speed depends on the connection of the house. If it falls short, changing the storage is copying the files and setting other keys.

## 078 · UE4SS comes by itself (2026-12-27)

Looking for a loader on GitHub was the hardest step of using a mod with code. Now it is downloaded when accepting the first one that needs it. The version and its SHA-256 are fixed in the program, so that accepting a mod does not mean running whatever is published later on another page. Consequence: updating UE4SS takes a new version of GummiHub. The settings for KH3 are inside GummiHub, because [the published ones close the game](code-mods.md#why-the-settings-are-from-gummihub). It does not contradict [032](#032--no-automatic-connections-2026-12-25): it only happens after something that the person does, never when opening.

## 079 · Friends, in the game (2026-12-27)

GummiMulti needs the list of GummiNet friends. GummiHub leaves it in a file when playing, instead of giving it the session: that way the mod cannot act on behalf of the account. Only that mod receives it, by its `id`. A permission that any mod can ask for will be made when another one needs it. Consequence: the list is the one of the moment when Play is pressed. It does not contradict [032](#032--no-automatic-connections-2026-12-25). It is in [code-mods.md](code-mods.md#friends-in-the-game).

## 080 · Invitations go through Steam (2026-12-27)

To play together with GummiMulti, people have to find each other. GummiNet only gives each person the Steam account of their friends; the invitation goes from one game to the other through Steam's network. That way there is no need to ask the server every few seconds, which would use up its free plan, and Steam guarantees who is calling. The mod does not answer anyone who is not in the list. Consequence: the network keeps one more piece of personal data, which only friends see and which is deleted after 90 days without playing. It completes [079](#079--friends-in-the-game-2026-12-27).

## 081 · One library for each game (2026-12-28)

GummiHub gets ready for more games, although for now it only knows Kingdom Hearts III. Each game will have its own library, with its mods and its profiles, instead of sharing one: that way nothing that is already there is moved or converted, and a mod cannot end up in a game that is not its own. The library, the downloads, the profiles in the cloud and the publications in the network have their game written down; what was there before is left as Kingdom Hearts III's. What is particular to each game is in an adapter in `gummi-games`. Consequences: an earlier version of GummiHub does not open the data that this one has already used, and the versions already published only see what is for Kingdom Hearts III in the network.

## 082 · Kingdom Hearts II with whole files and scripts (2026-12-28)

The second game uses [Panacea and LuaBackend](kh15-25-steam.md), the loaders that its community already uses, instead of one of our own: they read the mods from a folder and do not touch the files of the game. GummiHub fixes a version of each and only downloads it when a button is pressed, because they are programs by other people. Mods that replace whole files and scripts are accepted; those that change parts of a file are rejected with an explanation instead of being half installed. `serde-saphyr` is added, without its writing features, to read the `mod.yml` files: it is how these mods are published, and it limits what a malicious file can use up. Consequence: each game remembers its library, and the network, friends and GummiForge do not appear with this one until they know it.

## 083 · The 1.5+2.5 collection is one adapter with four games (2026-12-28)

[Kingdom Hearts, Re:Chain of Memories, Kingdom Hearts II and Birth by Sleep](kh15-25-steam.md) are installed in the same folder and use the same loaders, so they share the code and only the names change. Each one keeps its library, but the folder only has mods of one at a time: that way it is always known what is in place, and taking it all out is still a single step. Consequence: going from one game to another copies its mods again, and nothing changes while any of the four is open.

## 084 · 0.2 Birth by Sleep only takes PAKs (2026-12-28)

[Dream Drop Distance](kh28-steam.md) reuses what was made for 1.5+2.5. 0.2 Birth by Sleep shares a folder with it, but it is an Unreal game and has its own adapter, which places PAKs in the same way as Kingdom Hearts III. UE4SS is not offered because it publishes no settings for this game, and wrong ones close it when it opens. Consequence: a mod with code is rejected when it is added, instead of being installed without working.

## 085 · Combining changes without extracting the game (2026-12-28)

To [combine changes](kh15-25-steam.md#mods-that-combine-changes), OpenKH first extracts the whole game, which takes tens of gigabytes in Kingdom Hearts II. GummiHub reads from the packages only the files that are needed, when you play. It is written in Rust, in `gummi-mixing`, instead of including OpenKH, which needs .NET: so there is no other program to install, and damaged files are rejected like any other. It begins with what published mods use the most, and the rest is rejected when it is added. What is kept of each mod is the recipe and not the result, because that depends on the other mods and on the version of the game. `md-5` is added, because that is how the packages identify each file. Consequence: if OpenKH adds kinds of change, they have to be added here too.

## 086 · Each profile has its own mods (2026-12-29)

A downloaded mod used to appear in every profile, turned off. The owner asked for what CurseForge does: a mod is installed in the chosen profile and is only there. When Explore is opened from a profile, everything goes to it; from outside, it asks. Repeated files are still kept only once. On updating, each profile keeps the mods that it had on, and those that none used stay off in the profile in use so as not to lose them.

## 087 · The games of a collection open without its menu (2026-12-29)

The menu of Square Enix lets people enter a game other than the chosen one, with the mods of another. GummiHub [starts the program of the game directly](kh15-25-steam.md), which has no protection of its own and checks the account with Steam. If Steam is not ready, the menu is used again. Consequence: Steam takes no part in the opening, so what it does with the cloud and the time played is still to be checked.

## 088 · Official logos and covers, read from the computer (2026-12-29)

The drawn scenes did not resemble Kingdom Hearts and are removed. The selector and the covers use the official illustrations that the computer already has: those in the Steam cache and those of the menu of 1.5+2.5, inside `Image\Mare.pkg`. They are read at that moment and neither copied nor distributed, as in 037. `png` is added to cut them out. Consequence: the two games of 2.8 share a logo, and without the games installed an icon is shown.

## Pending on the owner

- Official network: before opening it, confirm with someone who knows the law which name has to be in the privacy text and decide who else reviews.
- Register GummiHub on Nexus Mods and GameBanana, if downloading from there is wanted.
- Definitive identifier for the application. It is now `dev.gummihub.launcher`. Changing it after publishing would move the data folder.
- Decide whether the installer is signed. Without a signature, Windows warns when it is opened.
