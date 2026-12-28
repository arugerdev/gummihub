**English** · [Español](../mods.md)

# Mods and profiles

The code is in `crates/contents` (what is inside), `crates/library` (files) and `crates/storage/src/catalog.rs` (data).

## Library

It is outside the game, in the application data or in the folder you choose in Settings:

| Item         | Use                                                                       |
| ------------ | ------------------------------------------------------------------------- |
| `library.db` | Mods, versions, the files each one contains, profiles and their order     |
| `files`      | The mod files. The name is their SHA-256 hash, so they are not duplicated |
| `incoming`   | Copy in progress. It is emptied when the next one starts                  |

Importing copies the files, checks the copy and only then records them. The original is not touched and nothing is run. From a ZIP, what is useful is kept, not the ZIP.

If the chosen library is not there, for example because its drive is disconnected, GummiHub does not create another empty one in its place: applying it would remove all the mods from the game. Nor does it if `library.db` is missing but mods remain in `files`. Starting an empty one is always an explicit choice.

It cannot be inside the game, because the game would load all the mods.

## What is accepted

The games of the 1.5+2.5 collection are different: see [their page](kh15-25-steam.md), and [this one](kh28-steam.md) for those of 2.8. In Kingdom Hearts III, PAK, ZIP and folders. They can contain PAKs, Lua scripts, DLLs and UE4SS: see [mods with code](code-mods.md).

A PAK has to be an Unreal one, with a readable index, intact and version 4 or earlier. Encrypted ones, ones from newer versions and Blueprint-type ones (they contain `ModActor`) are rejected. If it contains nothing in the KH3 folder, it is accepted with a warning.

The hash checks that the file has not changed. It does not say who made it or whether it is safe.

## Profiles

- Each profile has its own mods and versions. What is added to one does not appear in the others, and taking it out of one does not affect the rest. The file of a mod that is in several is kept only once, and is deleted when none uses it.
- Each entry stores the mod, exact version, order and whether it is on.
- The one at the top has priority. When installed it gets the highest number: `0002-nombre-7_P.pak` goes ahead of `0001-otro-3_P.pak`. The last number identifies the mod.
- Choosing or editing a profile does not change the game. It is applied when you play, with [reversible deployment](deployment.md).
- A profile can have mods whose file is missing, after importing or restoring it. They keep their place, block playing with that profile and complete themselves when the exact file enters the library.
- They are shared as a [GummiPack](gummipack.md).

### Previous states

GummiHub saves the mods that are on, their version and their order every time the profile is installed, and also before replacing it when importing, restoring or carrying on without the missing files. It keeps the last 10 of each profile and does not repeat two identical ones.

While a state uses a version, that version cannot be deleted on its own. Taking the whole mod out of the profile is still possible: if its file is gone when restoring, it will be asked for. Saves are not part of these states: they have [their own backups](saves.md).

## Conflicts

GummiHub shows the files that two mods that are on have in common. That is verified. It does not detect incompatible mods that change different files, or which originals they replace, because the game's index is encrypted.

## Files changed by others

If another program alters an installed mod, you are asked before it is touched. Leaving it as it is turns that mod off in the profile; continuing saves the other version in `.gummihub\preserved` and does not put it back. A change that keeps the same size is only detected when there is another change to apply.
