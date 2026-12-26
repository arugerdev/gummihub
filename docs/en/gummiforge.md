**English** · [Español](../gummiforge.md)

# GummiForge

A tool for people who make mods. It turns a folder into a package that GummiHub can import, and first says what would fail and how to fix it. It is in the application, under "Make mods", which is turned on in Settings, and in the terminal, as `gummiforge`. Both use the same engine (`crates/forge`) and create the same file.

It does not prepare Unreal assets or compile code: it starts from what you have already made with your tools. **It cannot know whether a mod works inside the game.**

## First mod

```powershell
gummiforge new "Espada dorada" --id autora.espada-dorada
```

Copy into `pak` the files you change, with the same path as in the game. Then:

```powershell
gummiforge check "Espada dorada"
```

```powershell
gummiforge build "Espada dorada"
```

The result is `autora.espada-dorada-1.0.0.zip`, next to the project. `install` also adds it to your library. Until there are released versions, the program is obtained by compiling the repository (`cargo build --release -p gummiforge`) and ends up in `target\release`.

## Commands

| Command                         | What it does                                                                          |
| ------------------------------- | ------------------------------------------------------------------------------------- |
| `new <folder>`                  | Creates a project with the `content`, `lua` or `cpp` template. The folder must be new |
| `describe <project>`            | Shows or changes `gummihub.json`. It also creates it in a folder you already have     |
| `check <project>`               | Looks for errors                                                                      |
| `conflicts <project> <others…>` | Compares with other projects, ZIPs or PAKs                                            |
| `try <project> [--in <folder>]` | Simulates the installation                                                            |
| `build <project> [-o <file>]`   | Creates the package. Only replaces another one with `--force`                         |
| `install <project>`             | Adds it to your GummiHub library                                                      |

`gummiforge --help` has all the options. With `--lang en`, messages come out in English. The program ends with `0` if all goes well, `1` if there are errors or it cannot be completed and `2` if the command is written wrong.

`conflicts`, `try` and `install` also accept a finished ZIP or PAK. A folder is always a project, except among the `others` of `conflicts`, where it can be an extracted mod.

The application looks for conflicts with the mods turned on in your profile. The terminal, with the ones you give it.

## The project

| In the folder                                                      | In the package                                                      |
| ------------------------------------------------------------------ | ------------------------------------------------------------------- |
| `gummihub.json`                                                    | The same. It is the [description of the mod](manifest.md)           |
| `pak/KINGDOM HEARTS III/Content/…`                                 | A PAK, `<id>_P.pak`, with those files                               |
| `code/Scripts/main.lua` or `code/dlls/main.dll`, and what they use | A UE4SS mod folder                                                  |
| Loose `.pak` files                                                 | The same. For those who already create the PAK with another tool    |
| `LEEME`, `LICENCIA`, `CAMBIOS`, `CREDITOS`… as `.txt` or `.md`     | The same. Also with their English names                             |
| Everything else: sources, images, hidden files                     | Does not go in. `check` says what is left out, so it is no surprise |

GummiForge only writes inside the project when creating it and when saving the description. The package cannot be saved inside it.

## What it checks

- **Errors**, which stop the package from being created: incomplete description, paths the game would not read, assets not prepared or without their `.uexp`, PAKs that are damaged or too new, code that UE4SS would not start, 32-bit DLLs, UE4SS included in the mod, links and names that Windows does not allow.
- **Warnings**, which do not stop it: for example, an asset that seems to have been made with another version of Unreal.
- **Notes**: what is left out or that the mod needs UE4SS.

Each one shows the files and the solution. Nothing from the mod is run: DLLs and scripts are only read. Having no errors does not mean either that the mod is safe.

## Simulation

`try` creates the package, imports it into a temporary library and installs it in a test folder with the same code used for the game. Then it removes it and checks that nothing is left. With `--in` it installs it again in an empty folder you choose, so you can look at it. The game is not opened or touched.

## Reproducible packages

The same files always give the same ZIP, byte for byte, on any computer with the same version of GummiForge. Dates, order and folder make no difference. So another person can repeat the package and compare its SHA-256, which shows that the file is the same, not who made it.

A future version might compress differently and change the SHA-256. GummiHub recognises the mod by its contents and not by the ZIP, so it would keep treating it as the same one.

## Package specification

Any program can create one. GummiForge adds nothing of its own.

- ZIP without a password, with files stored as they are or with Deflate. The [same rules](code-mods.md#safe-import) as for any import apply.
- `gummihub.json` in the root, following its [schema](../schemas/gummihub-1.schema.json).
- PAKs, in any folder. GummiForge creates them in version 4 of the format, uncompressed, with mount point `../../../`, because that is what Unreal 4.17 uses.
- Code, in `<name>/Scripts/main.lua` or `<name>/dlls/main.dll`. The name is the `id` with underscores instead of dots, because UE4SS does not allow dots.
- To be reproducible as well: sorted names, date 1980-01-01, permissions 0644 and a fixed compression level.

## Not tested

- No package has been loaded in the game.
- The rules about Unreal assets come from its public format and from community guides. They have not been checked against real KH3 files.
