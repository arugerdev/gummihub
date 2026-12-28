**English** · [Español](../kh2-steam.md)

# Kingdom Hearts II on Steam

Steam sells it inside "KINGDOM HEARTS -HD 1.5+2.5 ReMIX-" (application 2552430). The adapter is `crates/games/src/kh2.rs` and mods are recognised in `crates/contents/src/openkh.rs`.

> **It has not been tested inside the game.** What follows comes from the code of OpenKH and LuaBackend and from tests with made-up files.

## What is accepted

| Mod                                   | Result                                                                                      |
| ------------------------------------- | ------------------------------------------------------------------------------------------- |
| Whole files of the game               | Installed. They are recognised by the `kh2` folder or by the folders that the game has      |
| Lua scripts                           | Installed. They ask for permission before being turned on, because they are code            |
| OpenKH mods, with a `mod.yml`         | Installed if they only copy whole files or scripts                                          |
| Mods that change parts of a game file | **Rejected.** They have to be combined with the original, and GummiHub does not do that yet |
| DLLs and programs                     | Rejected, except Panacea and LuaBackend                                                     |

In a `mod.yml`, what is for another game, for the console version or to be chosen one by one in a collection, which OpenKH leaves off, is left out. If a single file needs combining, the whole mod is rejected, because half of it could close the game.

## How they are loaded

GummiHub does not change the files of the game. [Panacea](https://github.com/OpenKH/OpenKh), from OpenKH, reads those of the mods instead of the original ones, and [LuaBackend](https://github.com/Sirius902/LuaBackend) runs the scripts.

| In the game folder                           | What it is                                            |
| -------------------------------------------- | ----------------------------------------------------- |
| `GummiHub\kh2`                               | The files of the mods, and their scripts in `scripts` |
| `DBGHELP.dll`, `dependencies`                | Panacea and what it needs for sound                   |
| `LuaBackend.dll`                             | LuaBackend, which Panacea starts                      |
| `panacea_settings.txt` and `LuaBackend.toml` | Where the mods are. GummiHub writes them              |

All of it is taken out when playing without mods. If two mods have the same file, the one higher up in the profile wins.

The two programs are downloaded by pressing a button in the page of the profile, never by themselves: always the same versions, checked with their hash. They can also be imported by hand.

## Launch

Steam opens the menu of the collection. With mods, GummiHub adds `quick_launch=kh2` to the settings of Panacea right before opening, and Panacea goes straight to the game and deletes the line. Without mods nothing does that, and the menu appears.

## Saved games

All the games of the collection save in the same account folder. GummiHub only backs up and restores the files that start with `KHII`. The name has been seen in Epic saves; it still has to be confirmed on Steam.

## What is missing

- Testing it inside the game, with and without mods.
- The network, friends and GummiForge: they are still only for Kingdom Hearts III, and GummiHub does not show them with this game.
- Mods that combine changes.
