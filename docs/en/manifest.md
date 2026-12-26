**English** · [Español](../manifiesto.md)

# gummihub.json

An optional file with which the author of a mod describes it. It goes at the root of the ZIP, or inside its only folder. With it, everything inside is a single mod.

- Schema: [gummihub-1.schema.json](../schemas/gummihub-1.schema.json)
- Example: [ejemplo-gummihub.json](../schemas/ejemplo-gummihub.json), with made-up mods

[GummiForge](gummiforge.md) creates it and checks it, without writing it by hand.

| Field          | Content                                                                                                                                                                                                                                            |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `schema`       | Format version. It is now `1`.                                                                                                                                                                                                                     |
| `id`           | Identifier that does not change between versions, 3 to 64 lowercase letters, numbers, `.` and `-`. It starts with a letter or number and does not end in a dot. A reserved Windows name, such as `con` or `aux`, cannot come before the first dot. |
| `name`         | Visible name, up to 60 characters.                                                                                                                                                                                                                 |
| `version`      | [Semantic version](https://semver.org/): `1.2.0`.                                                                                                                                                                                                  |
| `requires`     | Optional. Mods it needs, by identifier, with the versions that work: `"^2.0"`, `">=1.4"`.                                                                                                                                                          |
| `incompatible` | Optional. Identifiers of mods it does not work with.                                                                                                                                                                                               |

There is no need to declare UE4SS: it is required of any mod with code.

## What GummiHub does

- A ZIP with a known `id` is a new version of that mod.
- It does not let you play with a profile if a required mod is missing, its version does not work, there are two incompatible ones, they need each other in a circle or two put different code in the same place. It explains this in the profile.
- It starts scripts after the ones they need.
- It does not download missing mods: it says which they are. Nobody checks that an `id` belongs to who it claims to.

The `schema` number goes up when an old reader would misinterpret the file. Unknown fields are ignored.
