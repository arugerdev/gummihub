**English** · [Español](../gummicloud.md)

# GummiCloud

It keeps GummiHub's profiles and settings the same across several computers. It is optional, uses the [GummiNet](gumminet.md) account and does nothing until the person turns something on in Community, Cloud.

## What is sent

| Sent                                                                            | Not sent                                               |
| ------------------------------------------------------------------------------- | ------------------------------------------------------ |
| For each enabled profile, its [GummiPack](gummipack.md): enabled mods and order | Mod files, saves or anything from the game             |
| The profile name, to recognise it in the cloud                                  | Covers, restore points and disabled mods               |
| If turned on: GummiHub's language, appearance and behaviour                     | Folders on the computer, added sources or chosen image |

Other people cannot see anyone's cloud, not even those who review or administer from the application. It is not encrypted against whoever maintains the server, and the interface says so.

## When it syncs

When GummiHub opens, a few seconds after a change, when you enter Cloud and with "Sync now". With nothing turned on, it does not connect on its own.

What arrives changes the profile, not the game folder: that happens when you play, as always. A restore point is saved first. If files are missing, the profile says so and tells you where to download them from.

## Conflicts

Each change in the cloud gets a new revision, and the server only accepts the next one if it starts from the latest. Each computer remembers which content and which revision it had when it was up to date.

| Here        | In the cloud              | What happens                                    |
| ----------- | ------------------------- | ----------------------------------------------- |
| Same        | Same                      | Nothing                                         |
| Has changed | Same                      | It is sent                                      |
| Same        | Has changed               | It is received, with a restore point            |
| Has changed | Has changed               | **Conflict**: the person decides                |
| Same        | Is older than what's here | **Conflict**: the server has gone back          |
| Exists      | No longer there           | You are told. Nothing is deleted here           |
| Not there   | Exists                    | It appears under "Only in the cloud", to get it |

In a conflict the differences are shown, and you can keep both, use this computer's or use the cloud's. With "Keep both", what is on this computer moves to another profile. Until you decide, neither changes.

Only the files and their order are compared. Each computer can call the profile something different, and renaming is not synced.

Deleting a profile from a computer does not delete it from the cloud, and deleting it from the cloud does not remove it from any computer.

## Offline

The profiles are always the ones on the computer. If the server does not respond, everything works the same and what is pending is marked until it can be sent.

## Limits

100 items and 5 MiB per account, 1 MiB per profile and 400 changes per hour.
