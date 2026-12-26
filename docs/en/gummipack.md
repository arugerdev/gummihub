**English** · [Español](../gummipack.md)

# GummiPack

A GummiPack is a profile saved in a `.gummipack` file so that it can be shared. It says which exact files it uses and in what order. **It does not contain the mods**: whoever receives it gets them from where they were published. GummiHub can download them if the file says from where and that source allows it.

- Schema: [gummipack-1.schema.json](../schemas/gummipack-1.schema.json)
- Example: [ejemplo.gummipack](../schemas/ejemplo.gummipack), with made-up mods

## Format

It is JSON in UTF-8, 1 MiB at most.

| Field             | Content                                                                                                     |
| ----------------- | ----------------------------------------------------------------------------------------------------------- |
| `schema`          | Version of the format. It is currently `1`.                                                                 |
| `id`              | 32 random hexadecimal digits. It does not change when you export again, so the profile can be updated.      |
| `name`            | Name of the profile, 1 to 60 characters.                                                                    |
| `game.id`         | `kh3`.                                                                                                      |
| `game.steamBuild` | Optional. Steam build it was exported from. It is only used to warn if it is different.                     |
| `mods`            | Mods that are on, from highest to lowest priority.                                                          |
| `mods[].name`     | Name of the mod.                                                                                            |
| `mods[].file`     | File name, without folder. It helps to find it, but is not used to check it.                                |
| `mods[].size`     | Size in bytes. For information only.                                                                        |
| `mods[].sha256`   | SHA-256 hash of the file. It is what decides whether it is the same one.                                    |
| `mods[].source`   | Optional. Where it came from: `provider`, `project`, `release`, `file` and `page`. The schema describes it. |

The source is only shared if it is public: never an address with parameters, which could carry a key. When reading it, one that is unknown or not valid is ignored, and the mod is treated as if it had none. If the profile comes from a code, the server points out the mods that the network has, comparing the hashes. GummiHub always works out the GitHub, Nexus Mods and GameBanana page from the project, so nobody can put a different one in their name.

It does not include paths, personal data, saves or mods that are off. The names of the profile, the mods and the files are shared as they are.

The hash proves that a file is the same one, not who made it or that it is safe. The `.gummipack` itself is not signed: anyone can edit it.

## When importing

1. Anything that does not follow the format, is for another game or uses a newer schema is rejected.
2. The files already in the library are read in full. An altered one counts as missing and is set aside with the name `.damaged` until there is a good copy.
3. It shows what is missing and, if the profile already exists, what would change. No profile is modified until you confirm.
4. The profile can be created even if files are missing. Those in the [network](gumminet.md#mods) are downloaded by themselves. The others can be [downloaded](downloads.md), if it is known from where, or chosen by hand. Only the exact ones are accepted. While any is missing, you cannot play with it.

If two files in the pack are versions of the same mod in the destination library, it is rejected and explained, because a profile can only use one version of each mod.

## Format changes

- The `schema` number goes up when an old reader would install something different from what the file says. A reader that does not know the number does not open it.
- A new field that only gives information does not raise the number. Readers ignore the fields they do not know.
- GummiHub will keep reading the earlier schemas.

## Mods with several files

If the mod is a single PAK, `sha256` is the hash of that PAK, whether it comes on its own or in a ZIP. In all other cases it is the hash of this text in UTF-8, with `\n` at the end of each line:

```text
gummihub-mod-1
id autora.espada-dorada 1.2.0
requires autora.base ^2.0
incompatible otro-autor.espada-roja *
<sha256> <size> script/Menus/Scripts/main.lua
```

The `id`, `requires` and `incompatible` lines are only there if the mod comes with [`gummihub.json`](manifest.md). Then there is one line per file, in `StoredPath` order: by type (`pak`, `script`, `loader`, `loader-settings`) and path. That way the same mod is identical even if it is compressed again.

Dependencies travel with the mod, not with the profile. The settings each person edits are not shared: they are local and could contain private data. Accepting a mod's code is not shared either.
