**English** · [Español](../catalogo.md)

# Catalogues

A catalogue is a list of mods in a `.json` file. Anyone can publish one at an `https` address, without asking GummiHub for permission. The review team of the network can paste the link in "Explore", "Sources", to bring its mods. Nobody else sees that part.

- Schema: [gummihub-catalog-1.schema.json](../schemas/gummihub-catalog-1.schema.json)
- Example: [ejemplo-catalogo.json](../schemas/ejemplo-catalogo.json), with made-up mods

The catalogue does not contain the mods. It says where they are, how big they are and their SHA-256. **Include only files you have permission to distribute.** For the rest, put only the page, without `versions`: GummiHub will open it and each person will download the mod there.

## Publishing it

1. Copy the example and change it. The schema describes each field.
2. Work out the SHA-256 and size of each file. [GummiForge](gummiforge.md) shows them when it creates the package. You can also use PowerShell:

   ```powershell
   Get-FileHash mi-mod.zip; (Get-Item mi-mod.zip).Length
   ```

3. Upload it to a fixed address, for example to a GitHub repository, and share the link to the raw file (`raw.githubusercontent.com`).

## Rules

- A mod's `id` never changes. New versions are detected with it.
- Versions go from newest to oldest. Those with `preview` are not offered as an update.
- Do not change a file that is already published: publish another version. Anyone with the previous catalogue would see that it does not match and would reject it.
- An error anywhere invalidates the whole catalogue. The last correct copy is kept.
- 4 MiB and 5000 mods at most.

The `schema` number goes up when an old reader would misinterpret the file. Unknown fields are ignored.

GummiHub does not review catalogues or include any. Adding one means trusting whoever publishes it to know what there is, not to run code: that is still asked for each mod.
