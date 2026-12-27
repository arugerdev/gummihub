**English** · [Español](../kh3-steam.md)

# Kingdom Hearts III on Steam

## Detection

1. The Windows registry says where Steam is. It is accepted if `steam.exe` exists there.
2. `steamapps\libraryfolders.vdf` lists the libraries. Those that cannot be accessed are shown as such.
3. In each library `appmanifest_2552450.acf` is read. The `apps` list in the previous file is not used, because it can lag behind the manifests.
4. If Steam considers the game installed, it is checked that the executable and the first PAK exist, have content and can be opened for reading.

A folder chosen by hand goes through steps 3 and 4 without depending on Steam.

## Launch and session

- It is started with `steam.exe -applaunch 2552450`, only if the folder is in a library of that Steam. If Windows requires administrator permissions to open Steam, `steam://rungameid/2552450` is used.
- The game is **open** if the process `KINGDOM HEARTS III.exe` exists. It is **starting** if it does not exist but Steam indicates `RunningAppID` 2552450. That value does not count if Steam is closed, because it can be left stale.
- If the processes cannot be read, the state is "unknown" and changing files is not allowed.

## Finished installation

Observed on 2026-12-25 with build `14790811` and `StateFlags` 4:

- Confirmed paths: `KINGDOM HEARTS III\Binaries\Win64\KINGDOM HEARTS III.exe` and `KINGDOM HEARTS III\Content\Paks`.
- 140 PAKs: block 0 with parts 1 to 7 and block 1 with parts 1 to 61, each with its `_0_P` patch.
- `xinput1_3.dll` **comes with the game**. It does not indicate a mod loader.
- First launch: order at 17:23:31, prerequisite components until 17:25:34 and process at 17:25:37.
- When asked to close, the game asks "Quit the game?" and waits for an answer.

## Mods inside the game

Seen on 2026-12-27 with build `14790811` and GummiHub 0.1.0:

- The game reads `~GummiHub`. With the [GoA Randomizer](https://github.com/Water-and-Critic/KH3-Rando-GoA) 1.3.5, from 2022, the menu shows its version and a new game starts on its map. It is a PAK of version 3 of the format, not encrypted.
- "Play without mods" brings back the original game.
- With that mod, the game saved in the account folder made of zeros. The saves of the account did not change, but from the game they seem to be missing. Its authors warn that it can delete them.

## PAK files

Read from the real installation, without modifying it, on 2026-12-25:

- The game's PAKs are **version 4** of the format and their index is **encrypted**. There is no way to know which original files a mod replaces.
- Mods are placed in `Content\Paks` or in any of its subfolders. The custom is to use [`~mods`](https://www.nexusmods.com/kingdomhearts3/mods/4).
- Names ending in `_P` take priority over the rest ([Epic](https://dev.epicgames.com/community/learning/knowledge-base/D7nL/unreal-engine-primer-loading-content-and-pak-files-at-runtime)).
- Between two mods with `_P`, GummiHub assumes that the name later in alphabetical order wins. The [sources](https://buckminsterfullerene02.github.io/dev-guide/Basis/PakPatching.html) do not agree for this version of Unreal. **It still has to be checked in the game.**

## UE4SS and saves

- The UE4SS destinations and mods with code are in [code-mods.md](code-mods.md). GummiHub can only write to `~GummiHub`, `Binaries\Win64\ue4ss` and `Binaries\Win64\dwmapi.dll`.
- What UE4SS leaves in `ue4ss` (logs, settings) does nothing without its DLL, so no warning is given about it when playing without mods. Scripts and DLLs from elsewhere are shown.
- Saves are in [saves.md](saves.md).

## First download

Observed the same day, before it finished:

- Application `2552450`, "KINGDOM HEARTS III + Re Mind (DLC)", folder `KINGDOM HEARTS III`, target build `14790811`.
- The final folder exists and is **empty** during the download. The files are prepared in `steamapps\downloading\2552450`.
- The manifest had `StateFlags` 1026 and `BytesDownloaded` 0 with about 67 GB already reserved. That is why a zero is treated as "no data" and not as 0%.
- The staging area holds `KINGDOM HEARTS III\Binaries\Win64\KINGDOM HEARTS III.exe` and `KINGDOM HEARTS III\Content\Paks\pakchunk0-WindowsNoEditor.pak`.

## Limits

- Valve does not document `StateFlags`. The values come from community references ([game-scanner](https://docs.rs/crate/game-scanner/1.0.0/source/src/steam/types.rs)). 4 (installed), 6 (update pending) and 1026 (download) have been seen in real manifests. The value during an update (1030) is deduced from the latter; it has yet to be observed.
- The integrity of the files is not checked. Steam does that.
- The list of original files corresponds to a single build. Another version of the game may show its own files as unrecognised.
