**English** · [Español](../kh28-steam.md)

# Kingdom Hearts 2.8 on Steam

"KINGDOM HEARTS HD 2.8 Final Chapter Prologue" (application 2552440) has two games that can be played, made in very different ways. Back Cover is only video and has no mods here.

| Game                | Code   | Saved games | Mods                      | Adapter                          |
| ------------------- | ------ | ----------- | ------------------------- | -------------------------------- |
| Dream Drop Distance | `kh3d` | `KH3D`      | Whole files and Lua       | `crates/games/src/collection.rs` |
| 0.2 Birth by Sleep  | `kh02` | `KH0.2BbS`  | Unreal PAKs, without code | `crates/games/src/kh02.rs`       |

> **It has not been tested with the game.** There was no installation of the collection at hand when this was written. What follows comes from public projects and from tests with made-up files.

## Dream Drop Distance

It works like [the games of 1.5+2.5](kh15-25-steam.md): it accepts the same mods, Panacea and LuaBackend load them and, with mods, it opens directly. The folders that are recognised come from the list of names of OpenKH.

## 0.2 Birth by Sleep

It uses Unreal, like Kingdom Hearts III. GummiHub puts the PAKs in `KINGDOM HEARTS 0.2 Birth by Sleep\Content\Paks\~GummiHub`, and the order of the profile decides which one wins. No program is needed.

- **No mods with code.** UE4SS needs settings for each game and publishes none for this one. One project uses a modified version, but it has not been checked here. GummiHub rejects a file that has scripts, DLLs or UE4SS, even if it also has a PAK.
- **It opens from the menu.** Steam shows that of the collection and 0.2 has to be chosen, also with mods.
- **PAKs of another game.** One of Kingdom Hearts III changes nothing here. GummiHub says so.

## One folder for the two

Only one can have its mods in place. When one is played, GummiHub takes out those of the other, which stay in its library. While either of them is open, it changes nothing in the folder.

## What is not confirmed

- **The name of the saved game of Dream Drop Distance on Steam.** The known one, `KH3DHD.png`, is from the Epic version. If it were different on Steam, GummiHub would find no saved games and would open the game without copying them or saying so. It has to be checked before publishing this.
- **The names of the original PAKs of 0.2.** Any in `Paks` with `-WindowsNoEditor` in its name is taken as original, so a mod with such a name in that folder would go unnoticed.
- **The PAK version that 0.2 reads.** The same ones as in Kingdom Hearts III are accepted.
- **The files that it ships next to the executable.** GummiHub only warns about the names that loaders usually have.

## Where it comes from

- [OpenKH](https://github.com/OpenKH/OpenKh): folder, direct start and names of Dream Drop Distance.
- [LuaBackend](https://github.com/Sirius902/LuaBackend): executable and documents folder.
- [PCGamingWiki](https://www.pcgamingwiki.com/wiki/Kingdom_Hearts_HD_2.8_Final_Chapter_Prologue): folder of the saved games on Steam and executable of 0.2.
- [KH02-Archipelago](https://github.com/ibidy9/KH02-Archipelago) and [02-GoA](https://github.com/ashandarei/02-GoA): folder of the PAKs, saved games and content of 0.2 on Steam.
- [KH-3D-SAVE-PNG](https://github.com/eggyc17/KH-3D-SAVE-PNG): name of the saved game of Dream Drop Distance on Epic.
