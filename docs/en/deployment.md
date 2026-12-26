**English** · [Español](../despliegue.md)

# Reversible deployment

How GummiHub changes a game's files without losing anything, even if the process dies halfway. The code is in `crates/deployment`; the rules, in `crates/gummi-core/src/deployment.rs`.

Which files are wanted at any given moment is decided by the [profiles](mods.md).

## Where it is stored

In the installation itself, in `.gummihub`:

| Item            | Use                                                                             |
| --------------- | ------------------------------------------------------------------------------- |
| `lock`          | Stops two windows from working at once. Windows releases it if the process dies |
| `deployment.db` | Journal: operation in progress, own files and saved originals                   |
| `staging`       | Verified copies, ready to go in                                                 |
| `backup`        | Replaced originals                                                              |
| `preserved`     | Other people's versions that had to be set aside. GummiHub never deletes them   |

## Steps

1. **Plan.** Compares what is wanted, what GummiHub put there and what is on disk. Shows additions, replacements, conflicts and space. Writes nothing.
2. **Preparation.** Copies the new files to `staging` and checks their hash. If the content is already in the installation under another name, it creates a second name for it (hard link) instead of copying it.
3. **Announcement.** Writes all the moves in the journal before making any.
4. **Moves.** Only changes names within the same drive: the original goes to `backup` and the new one takes its place.
5. **Verification** of the result.
6. **Commit** in the journal. It is the point of no return: before it, everything is undone; after it, it is done.
7. **Clean-up** of what is left over. If it fails, it is repeated next time.

Before steps 1 and 3 it checks that the game is not open and that Steam is not changing its files.

## Recovery

It always returns to the previous state. It does not need to know at which step it was cut off: it works it out from where each file is, so it can be interrupted and repeated. While an operation is half done, no other one is allowed and the game is not started.

## Files changed by others

- If one of its own files is no longer as GummiHub left it, it stops and asks: keep it or continue. On continuing, the other version goes to `preserved`.
- If someone has already put exactly the wanted content there, it is adopted without losing the original.
- A damaged or missing backup is reported before anything is touched.
- Links are not followed, nothing is deleted by extension and only empty folders that GummiHub created are removed.

## Limits

- Protection against a power cut depends on the drive carrying out write orders. The tests kill the process, not the computer.
- The lock is only respected by other copies of GummiHub, not by Steam or other managers.
- Uninstalling the game from Steam may leave the `.gummihub` folder behind.
