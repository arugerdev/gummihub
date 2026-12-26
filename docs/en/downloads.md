**English** · [Español](../descargas.md)

# Sources and downloads

GummiHub searches for and downloads mods with `crates/providers`. It only connects for that when the person asks: when searching, checking for news or downloading. In Settings you can have it check for news when it opens, without downloading anything. There are no accounts, keys or usage data.

## Where mods come from

| Source                           | What GummiHub does                                                                                                 |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| A file or folder on the computer | Imports them. No internet needed.                                                                                  |
| The [network](gumminet.md#mods)  | Shows the reviewed mods and installs them with one click, with what they need. No account is needed.               |
| GitHub                           | Searches projects, shows their releases and downloads ZIPs and PAKs. It uses the public API, with no account.      |
| A [catalogue](catalogue.md)      | Shows and downloads what someone publishes in a JSON file.                                                         |
| Nexus Mods and GameBanana        | Opens the page in the browser. The person downloads the file and imports it, and the page it came from is recorded |

For every imported version its origin is stored: provider, project, release, file and page. It is shown in each mod's details, when accepting code and in [shared profiles](gummipack.md). If it is only claimed by whoever shared a profile, that is indicated.

**GitHub and catalogues are for the review team**, who use them to bring mods to the network. They appear in Explore when signing in with an account that reviews or administers. Mods that someone installed from there keep working, but without that role they get no new versions. What someone imports from their computer carries the warning that nobody has reviewed it.

### Why there are no downloads from Nexus Mods

Reviewed on 2026-12-25:

- A public application has to register with Nexus Mods first. Personal keys are for your own use and testing ([API acceptable use](https://help.nexusmods.com/article/114-api-acceptable-use-policy)).
- The terms forbid extracting data from the website ([terms](https://help.nexusmods.com/article/18-terms-of-service)).
- The "Mod Manager Download" button also needs that API and the person's account.
- Limits: 20,000 requests a day and, after that, 500 per hour.

Registering GummiHub is up to its owner. Until then, manual import is used, which the terms allow.

On GameBanana, one-click installation requires an agreement, and its current API is not documented ([1-Click](https://gamebanana.com/wikis/1999)). It is treated the same way.

### GitHub

- 60 requests per hour per connection. When the limit is reached it is explained and not retried.
- A release marked as a pre-release is not offered as an update.
- GitHub publishes the SHA-256 of files uploaded since June 2025. If it is missing, this is said and only the size is checked.

## What happens with a download

1. It is added to the queue, stored in `downloads.db`. There are at most two at once.
2. It is received in `downloads`, inside the library. That is kept apart from mods already checked.
3. The published size and SHA-256 are checked. If something does not match, it is deleted.
4. It is imported with the same rules as a file chosen by hand: nothing is run and code asks for permission.
5. The downloaded file is deleted. If it cannot be imported, it is kept until the person discards it.

A correct SHA-256 says it is the published file. It does not say who made it or that it is safe.

### Pause, dropped connections and retries

- Pausing and cancelling take effect at once, even if the server does not respond.
- If the connection drops there are up to five retries, further apart each time. If the server asks to wait more than a minute, the person decides.
- On resuming, only what is missing is requested. If the server cannot do that, or the file has changed, it starts again.
- When GummiHub is closed, whatever was in progress is left paused. It does not resume by itself.
- With two windows open, only the first one downloads.

### Updating without losing what you had

"Check for news" compares the installed versions with the published ones. When updating, the new version is added next to the old one and the state of the profile is saved first. If the download, the check or the import fails, the profile does not change. To go back, choose the previous version in the mod's details or restore the state in "Previous states", inside the profile. The game does not change until you press "Play", and that step is also [reversible](deployment.md).

If it is not clear which file replaces the installed one, it asks. When a download brings several mods, each one updates the one with the same name, and those that were turned off stay that way.

### Mods of the network

- They are asked for by their code. The server answers with the approved version, its size and its hash. If it has been withdrawn, it is not installed.
- What a mod needs is downloaded first, if it is in the network and not in the library. The rest is mentioned, to look for it by hand.
- "Check for news" asks for the whole list of versions and compares on the computer: the server does not know which mods each person has. Those only found with their code are updated from their sheet.
- After going back to a previous version, the one left behind is not offered again.

### Shared profiles

When a profile is created from a code, all that is in the network is downloaded by itself, and its size is shown beforehand. Those that are not there have to be found.

An incomplete profile can have what is missing downloaded from the network. The review team can also get it from GitHub or a catalogue, if whoever shared it said so. Everyone else can open the page and choose the file by hand. Only the exact file works: another version does not complete it. The source is written by whoever shares, so it is shown for the person to decide.

What is downloaded goes only into the profile that was in use when it was requested. If the profile is changed afterwards, it waits for the person to add it.

## Security

- Only `https`, with the Windows certificates and its proxy.
- Addresses with a username or password are not accepted, nor are those that lead to the computer itself or to the local network, not even after a redirect. The exception is a community server on the computer itself, for testing.
- The name of a downloaded file does not decide where it is saved.
- Responses have a maximum size. A web page instead of the file is rejected.
- The interface does not send addresses to Windows: it asks to open the page of a known source.
- Files do not carry the Windows internet mark. It would not protect: the game loads DLLs even if they have it. What protects is accepting the code before using it.

## Limits

- No provider confirms that a mod works with the current build of the game. "Tested" is its author's word.
- The category and the tested builds only exist in catalogues.
- The GitHub search finds projects that mention Kingdom Hearts III, including those that are not mods.

To test without internet, a development build accepts `GUMMIHUB_GITHUB_API` with an `http://127.0.0.1` address. The released version ignores it.
