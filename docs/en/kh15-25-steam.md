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

| Mod                                   | Result                                                                                                          |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Whole files of the game               | Installed. They are recognised by the folder with the code of the game or by the folders that the game has      |
| Lua scripts                           | Installed. They ask for permission before being turned on, because they are code                                |
| OpenKH mods, with a `mod.yml`         | Installed. They can have whole files, scripts and changes inside files of the game                              |
| Mods that change parts of a game file | [Combined](#mods-that-combine-changes) with the original if GummiHub knows the kind of change. If not, rejected |
| DLLs and programs                     | Rejected, except Panacea and LuaBackend                                                                         |

In a `mod.yml`, what is for another game, for the console version or to be chosen one by one in a collection, which OpenKH leaves off, is left out. If a single change is of an unknown kind, or a file that it needs is missing, the whole mod is rejected, because half of it could close the game.

In Kingdom Hearts almost everything is outside folders, so a mod without a description is also recognised by the kinds of file that only that game has, such as `.mdls` or `.ard`.

## Mods that combine changes

Many mods of Kingdom Hearts II do not bring the whole file, but what changes in it. So two mods can touch the same file. When you play, GummiHub reads the original from the packages of the game, without modifying them, applies the changes and puts the result in its folder. This is done by `crates/mixing`, from the formats that [OpenKH](https://openkh.dev) has documented.

| Change                     | In `mod.yml`                               | Combined                                                                                                                              |
| -------------------------- | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| Pieces of a file           | `binarc`                                   | Yes                                                                                                                                   |
| Texts                      | `kh2msg`                                   | Yes, except in Japanese and Turkish                                                                                                   |
| Tables of data             | `listpatch`                                | `atkp`, `bons`, `cmd`, `enmp`, `fmlv`, `item`, `lvup`, `magc`, `objentry`, `plrp`, `przt`, `sklt` and `trsr`. Others, like `shop`, no |
| Another file of the game   | internal `copy`                            | Yes                                                                                                                                   |
| Areas, enemies and scripts | `areadatascript`, `spawnpoint`, `bdscript` | No                                                                                                                                    |
| Images                     | `imd`, `imgd`, `fac`                       | No                                                                                                                                    |

The changes are applied from the bottom up, in the order of the profile. If two mods change the same thing, like a row of a table, the one higher up counts. A mod with the whole file erases what those below it had changed.

- What a mod changes in a file that the game does not have, like the one of another language, is left out. If none of them exist, GummiHub says so and changes nothing.
- The name of the file has to have the same capitals as in the game, because the packages do not keep the names.
- The better images that come with a file of the game are neither read nor changed.

It has been checked with the packages from Steam: 13 tables are read and written without changing a byte, and the changes of 17 of the 21 published mods looked at are applied. One of those 17 is still rejected, because it brings a DLL. It is still to be seen inside the game.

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

When you play from Steam, the menu of the collection opens. GummiHub skips it, with and without mods: it starts the program of the chosen game from its folder, with `SteamAppId` and `SteamGameId` in its environment. That is how `steam_api64.dll` lets a game run without asking Steam to open it again. Nothing is written in the folder and no protection is touched: the game still needs Steam open with the account that owns it.

If Steam is closed, GummiHub opens it and waits up to 45 seconds for the session. If that fails, it asks Steam to open the collection, as before. In that case, with mods, it adds `quick_launch` to the settings of Panacea so that it goes from the menu to the game; without mods, the menu appears.

> Still to be checked with the games: that Steam counts the time played, shows its overlay and syncs the cloud when they are opened this way.

## Saved games

All the games of the collection save in the same account folder. GummiHub only backs up and restores the files that start as the table at the beginning says. Those names are in the programs that Steam installs.

## What is missing

- Testing it inside each game, with and without mods.
- Sharing the download of Panacea and LuaBackend between the four: now each library asks for its own.
- The network, friends and GummiForge: they are still only for Kingdom Hearts III, and GummiHub does not show them with these games.
