**English** · [Español](../lanzamiento.md)

# Publishing a version

GitHub builds the installer and leaves a **draft**. Nobody sees it until a person tries it and publishes it.

## Steps

1. In a pull request, raise the version number in `Cargo.toml` and in `apps/desktop/package.json`. It has to be the same.
2. Once it is merged and green, create the tag from `main`:

   ```powershell
   git tag v0.1.0
   ```

   ```powershell
   git push origin v0.1.0
   ```

3. The `Release` workflow checks that the tag is the version, builds, works out the hash and signs the provenance. It uses no stored key.
4. In **Releases**, open the draft. Download the installer, try it and review the notes.
5. Publish it.
6. Set that version in `GUMMINET_APP_VERSION`, in Vercel, and deploy the server again. The website then shows the download and GummiHub tells whoever has an earlier one.

To build it on a computer, `pnpm build` is enough. It leaves the installer in `target/release/bundle/nsis`.

## Checking an installer

`SHA256SUMS.txt` says the hash of the file. The provenance says which code it came from and which workflow built it:

```powershell
gh attestation verify GummiHub_0.1.0_x64-setup.exe --repo arugerdev/gummihub
```

That does not prove that the program is harmless, only where it comes from.

**The installer does not have a Windows signature.** When it is opened, Windows may warn that it does not know the publisher. A certificate costs money every year or needs an organisation to accept the project.

## Updates

GummiHub does not update itself. At most once an hour, when it opens, it asks the network which is the last version. If it is later, it says so in Home and leads to the download page. With the network off it does not ask. The new installer goes over the old one and keeps the data.

## Licences

The installer includes `licences.txt`, with the licence of GummiHub and those of everything inside it. `scripts/licences.mjs` writes it and it is opened from Settings. If something does not bring the text of its licence, the build stops.

## Performance

Measured on 2026-12-27 with the release build, on a Ryzen 5 5600G with 60 GB of usable memory and a SATA disk (Samsung 870 QVO), with a library of 100 made-up mods of 5 MB:

| What                                                  | Measured          | Budget                                  |
| ----------------------------------------------------- | ----------------- | --------------------------------------- |
| Size of the installer                                 | 4.7 MB            | 15 MB                                   |
| From opening it to seeing Home                        | 0.8 to 0.9 s      | 2 s                                     |
| Idle memory, with the WebView2 processes              | 212 MB            | 350 MB                                  |
| Idle processor                                        | 0.2 % of one core | 1 %                                     |
| Importing 100 mods, 500 MB                            | 20 s              | Twice what the disk takes to write them |
| Changing from a profile of 50 mods to another, 250 MB | 7.4 to 7.9 s      | Twice what the disk takes to write them |
| Applying a profile that is already in place, 250 MB   | 0.4 s             | 1 s                                     |

That disk takes about 5 s to write 250 MB, so almost all of the change of profile is the disk. GummiHub waits for each file to be really saved so that it can recover from a power cut.

The start was measured with the computer already on and the program opened before. It is not the first one after turning it on. The measurement of the profiles is repeated with:

```powershell
cargo test -p gummi-library --release -- --ignored --nocapture
```

## Acceptance report

State of what the [brief](original-brief.md) asks for in version 1.0. **It cannot be accepted yet.**

| Point                       | Checked                                                                                                                                                                            | Missing                                                                                         |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Installation and interface  | Installing, updating over it and uninstalling without administrator rights, keeping the data. Interface in both languages, with the keyboard and with scaling, during development. | An account that is not an administrator, and downloading from GitHub, with the Windows warning. |
| KH3 on Steam                | Detection of the real installation. Absent, half downloaded, open and updated, with simulated games.                                                                               | **Starting it without mods and with mods, and seeing the mods inside the game.**                |
| Changes and recovery        | Repeated changes, full disk, unexpected close and files of others, in test folders.                                                                                                | Repeating it in the real game.                                                                  |
| Another person and computer | Two libraries and two accounts on the same computer.                                                                                                                               | **Another person using it on another computer.**                                                |
| Network                     | Community, review, cloud and backups, with the server running locally. The current version answers on the internet, closed. Without a server, what is local works.                 | Opening it, using it from GummiHub over the internet and recovering a backup there.             |
| Repository                  | Public, with a licence, documentation, a protected branch and a release workflow.                                                                                                  | Another person to review, and trying the workflow with the first tag.                           |
| Performance                 | Measured, with budgets.                                                                                                                                                            | A modest computer and the first start after turning it on.                                      |
| Issues                      | None known of data loss. Once the program got stuck closing, and it has not been possible to repeat it.                                                                            | Whatever comes out of the beta.                                                                 |

Multiplayer is not started until the owner expressly accepts this version.
