**English** · [Español](../kh15-25-steam.md)

# Kingdom Hearts 1.5+2.5 on Steam

"KINGDOM HEARTS -HD 1.5+2.5 ReMIX-" (application 2552430) has four games that can be played. GummiHub treats them separately, each one with its library, its profiles and its copies of saved games. The adapter is `crates/games/src/collection.rs` and mods are recognised in `crates/contents/src/openkh.rs`.

| Game                 | Code    | Saved games |
| -------------------- | ------- | ----------- |
| Kingdom Hearts       | `kh1`   | `KHFM_WW`   |
| Re:Chain of Memories | `recom` | `KHReCoM`   |
| Kingdom Hearts II    | `kh2`   | `KHII`      |
| Birth by Sleep       | `bbs`   | `KHBbSFM`   |

358/2 Days and Re:coded are only video and have no mods here.

> **It has not been tested inside any of the four.** What follows comes from the code of OpenKH and LuaBackend, from the names in the files of Steam and from tests with made-up files.

## What is accepted

| Mod                                   | Result                                                                                                     |
| ------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Whole files of the game               | Installed. They are recognised by the folder with the code of the game or by the folders that the game has |
| Lua scripts                           | Installed. They ask for permission before being turned on, because they are code                           |
| OpenKH mods, with a `mod.yml`         | Installed if they only copy whole files or scripts                                                         |
| Mods that change parts of a game file | **Rejected.** They have to be combined with the original, and GummiHub does not do that yet                |
| DLLs and programs                     | Rejected, except Panacea and LuaBackend                                                                    |

In a `mod.yml`, what is for another game, for the console version or to be chosen one by one in a collection, which OpenKH leaves off, is left out. If a single file needs combining, the whole mod is rejected, because half of it could close the game.

In Kingdom Hearts almost everything is outside folders, so a mod without a description is also recognised by the kinds of file that only that game has, such as `.mdls` or `.ard`.

## One folder for the four

The four games are in the same folder, and only one can have its mods in place. When another one is played, GummiHub takes out those of the previous one, which stay in its library, and says so in Home. While any of them or Theater is open, it changes nothing in the folder and restores no saved games.

## How they are loaded

GummiHub does not change the files of the game. [Panacea](https://github.com/OpenKH/OpenKh), from OpenKH, reads those of the mods instead of the original ones, and [LuaBackend](https://github.com/Sirius902/LuaBackend) runs the scripts.

| In the game folder                           | What it is                                            |
| -------------------------------------------- | ----------------------------------------------------- |
| `GummiHub\<code>`                            | The files of the mods, and their scripts in `scripts` |
| `DBGHELP.dll`, `dependencies`                | Panacea and what it needs for sound                   |
| `LuaBackend.dll`                             | LuaBackend, which Panacea starts                      |
| `panacea_settings.txt` and `LuaBackend.toml` | Where the mods are. GummiHub writes them              |

All of it is taken out when playing without mods. If two mods have the same file, the one higher up in the profile wins.

The two programs are downloaded by pressing a button in the page of the profile, never by themselves: always the same versions, checked with their hash. They can also be imported by hand.

## Launch

Steam opens the menu of the collection. With mods, GummiHub adds `quick_launch` with the game to the settings of Panacea right before opening, and Panacea goes straight to the game and deletes the line. Without mods nothing does that, and the menu appears.

## Saved games

All the games of the collection save in the same account folder. GummiHub only backs up and restores the files that start as the table at the beginning says. Those names are in the programs that Steam installs.

## What is missing

- Testing it inside each game, with and without mods.
- Sharing the download of Panacea and LuaBackend between the four: now each library asks for its own.
- The network, friends and GummiForge: they are still only for Kingdom Hearts III, and GummiHub does not show them with these games.
- Mods that combine changes.
