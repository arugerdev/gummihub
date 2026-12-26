**English** · [Español](../codigo.md)

# Mods with code

A PAK only contains data that the game reads. A Lua script or a DLL is a program. In KH3 they are run by [UE4SS](https://docs.ue4ss.com), a loader that starts with the game.

## What GummiHub recognises

When you import a ZIP or a folder, `crates/contents/src/package.rs` looks at the names and separates what is there:

| Content                              | Result                                                                             | Destination in the game            |
| ------------------------------------ | ---------------------------------------------------------------------------------- | ---------------------------------- |
| A `.pak`                             | One mod. Several PAKs are several mods                                             | `Content\Paks\~GummiHub`           |
| `<name>\Scripts\main.lua`            | A Lua mod, with its whole folder                                                   | `Binaries\Win64\ue4ss\Mods`        |
| `<name>\dlls\*.dll`                  | A C++ mod, with its whole folder                                                   | `Binaries\Win64\ue4ss\Mods`        |
| `dwmapi.dll` and `ue4ss\UE4SS.dll`   | UE4SS, with the mods it ships with                                                 | `Binaries\Win64`                   |
| `Kingdom Hearts 3\VTableLayout.ini`… | The settings that UE4SS publishes for this game. They take precedence over its own | `Binaries\Win64\ue4ss`             |
| `gummihub.json`                      | Everything inside is a single mod, described by its author ([format](manifest.md)) | Whichever corresponds to each file |

PAKs from the same download that change the same files are variants: they are left disabled so that you can choose one.

Everything else (screenshots, text files, installers) is ignored. Nothing is run on import. The files are stored in the library with the `.pak` extension, DLLs too, so that they cannot be opened by mistake.

## Safe import

The whole archive is rejected, without extracting anything, if it has:

- absolute paths, paths with `..`, with reserved Windows names or with alternate data streams;
- symbolic links or reparse points;
- repeated names, also if only the letter case differs;
- more than 20,000 files or too many folder levels;
- a password or a compression method other than the usual one.

Space is checked beforehand using the declared size, and reading is cut off if a file contains more than it says.

Only ZIP is opened. A RAR or 7z is extracted by hand and added with "Add mods", "From a folder": the result is the same mod.

## Consent

A mod with code can do the same as any program. GummiHub cannot know whether it is safe. That is why:

- it is imported disabled;
- when you enable it, you are shown which file it came from, which page if known, and which scripts and DLLs it runs;
- acceptance applies to that exact version and on that computer. An update or a shared profile asks again;
- while acceptance is missing, it does not go into the game;
- when you use a library that already existed in another folder, you are asked again, because someone else may have accepted it;
- if `ue4ss` still has code that is not from your profile, you are warned before playing: UE4SS would start it.

## There is only one UE4SS

- The library has a single UE4SS with several versions. Importing another one adds a version.
- If a mod brings its own, it is stored as another version and the existing one stays in use. GummiHub warns you if a DLL came with a different one.
- `mods.txt`, the list of what UE4SS starts, is written by GummiHub from the original: it adds your mods by priority and always before `Keybinds`. The ones that others need go first.
- A mod can replace one of those that come with UE4SS, such as `Keybinds`.
- `enabled.txt` is not copied, because it starts a mod even if the list says otherwise.
- Folder names are reduced to letters without accents, numbers, `_` and `-`. If they had other letters, a code is added so that they do not clash. UE4SS does not find other names in its list.
- Versions 2 and 3 are not accepted. Version 2 replaces `xinput1_3.dll`, which is an original file in KH3.

## Settings that you edit

The `.ini`, `.json`, `.txt` and similar files in `ue4ss` are meant to be edited. If you change one, GummiHub leaves it as it is and does not delete it when you disable the mod. Home shows which ones they are, and they can be replaced with the profile's. If you have not touched it, it follows the mod's version. Altered scripts and DLLs are a conflict, and you are asked.

## Limits

- **UE4SS has not been tested with GummiHub inside the game.** There is also no public confirmation that version 4 works with the current Steam build. There are reports of crashes with [3.0.1](https://github.com/UE4SS-RE/RE-UE4SS/issues/700) and of [signatures that are not found](https://github.com/UE4SS-RE/RE-UE4SS/issues/1380).
- A C++ mod only works with the UE4SS version it was compiled for. GummiHub cannot check this.
- UE4SS starts C++ mods before Lua mods, whatever the order.
- Blueprint mods (`ModActor`) are rejected. They need `BPModLoaderMod`, and nobody has confirmed that it works here.
- Two mods can be incompatible without sharing files. That is not detected.
