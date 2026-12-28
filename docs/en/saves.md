**English** · [Español](../partidas.md)

# Save backups

The code is in `crates/saves`. The screens are in Settings.

## Where they are

`Documents\My Games\KINGDOM HEARTS III\Steam\<account>\SaveGames`. Windows says where the Documents folder is, so it works even if it is on OneDrive or on another disk. GummiHub only looks at Steam saves. Those of the 1.5+2.5 collection are in [their page](kh15-25-steam.md#saved-games), and those of 2.8 in [this one](kh28-steam.md).

Each save is tied to the Steam account of its folder. There are players who, on copying saves from another account or from Epic, saw the game treat them as damaged and delete them. That is why a backup **is only restored to the same account**.

## Backups

- Automatic, before playing with mods, if the saves have changed. The last 10 for each account are kept. If the backup fails, you are asked before carrying on.
- Manual, from Settings. GummiHub does not delete them. If the same content is already in an automatic one, another is made, because the automatic one expires.
- Each one is an ordinary folder in `saves`, next to the settings, with `backup.json` (date, account and SHA-256 hashes) and `files`. It appears in the list once it is complete and checked.
- They do not include photos or slideshows, which take up a lot of space and are not progress.

## Restoring

1. The whole backup is checked.
2. It shows which save comes back and which one it replaces, with the dates. If the current one is more recent, it warns.
3. On confirming, the game has to be closed and the saves have to be the same ones that were shown. If not, nothing is touched.
4. A backup of the current ones is saved and then they are replaced, one by one.

The backup being restored does not expire even if the restore fails. The dates shown are those of when the game saved each save, also after restoring it.

A save that is not in the backup stays as it is. Restoring never deletes.

## Steam Cloud

Steam synchronises the account folder when the game is opened and closed. Valve does not document how it decides between the cloud and the computer. If it asks after a restore, choose the save on this computer. Backups are outside that folder so that they are not uploaded. During a restore there are `.gummihub` files next to the saves, for a few moments; they only remain if the computer is switched off right then.

## Limits

- **It has not been tested with real Steam saves.** The path comes from Steam's public configuration and from what other players report. On the development computer the account folder exists, but has no saves.
- There are known cases in which the game uses an account folder of all zeros. GummiHub treats it as another account and does not mix saves.
- There are no separate saves per profile. Before that, how Steam Cloud behaves has to be checked.
