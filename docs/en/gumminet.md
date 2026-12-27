**English** · [Español](../gumminet.md)

# GummiNet

The community part: sharing profiles and screenshots, finding other people's and taking part. It is optional: it can be turned off in Settings, and then GummiHub does not connect to it.

**Open since 2026-12-27.** There is only one, the [official network](official-network.md), and GummiHub already comes with its address. What is described here has been tested on one computer. Putting it on the internet is explained in [Setting up the network](network-setup.md).

## What the server stores

| Stores                                                               | Does not store                                        |
| -------------------------------------------------------------------- | ----------------------------------------------------- |
| Username, display name and description                               | Email or other contact details                        |
| Password transformed with Argon2id, which cannot be read             | The password or the recovery key                      |
| Key of the [two-step verification](#two-step-verification), readable | The codes                                             |
| [GummiPacks](gummipack.md): names, hashes and where they're from     | Mod files that nobody has sent                        |
| Sheets and files of the [mods someone sends](#mods)                  | Which mods each person has                            |
| WebP pictures with no hidden information                             | Videos or other formats                               |
| The [cloud](gummicloud.md) of those who turn it on                   | Saves                                                 |
| Comments, ratings, follows, reports and the log                      | Internet addresses. For the limits, only a hash of it |

The title that is published replaces the name of the profile, which can be private.

## Roles

| Role           | Can                                                                                                          |
| -------------- | ------------------------------------------------------------------------------------------------------------ |
| No account     | See what is published and import                                                                             |
| Member         | Publish, comment, rate, follow, send friend requests, block and report                                       |
| Review         | Also: approve, reject, withdraw, handle reports, suspend members and propose challenges                      |
| Administration | Also: change roles, allow mods with code, approve something of their own, suspend reviewers and read the log |

Review and administration cannot use their role until they sign in with [two-step verification](#two-step-verification).

The server checks the permission on every request. The interface only hides what cannot be used.

Reviewing content has nothing to do with the repository: someone who reviews publications gains no permissions over the code, and someone who maintains the code does not review publications because of that.

## From publishing to withdrawal

1. **Validation.** The GummiPack has to be readable and have mods. Pictures are checked and lose their metadata.
2. **Quarantine.** Every version stays under review. Only its author and the review team can see it.
3. **Decision.** Another person takes it. Only administration can decide on something of its own, and it is recorded separately. Rejecting requires a reason, which the author receives.
4. **Publication** with a code such as `ABCD-2345`. If there was an earlier approved version, it stays visible until this moment. It can be published without appearing in the lists, only for whoever has the code.
5. **Withdrawal** of one version or of everything, by its author or by review. It can no longer be seen or imported, and whoever was using it is told. Profiles already imported are not touched.

Mods have [steps of their own](#mods).

Approving means someone has looked at the content, not that the mods are safe. The interface says so.

Comments appear at once and are moderated afterwards. A report keeps what the content said, even if it changes later. The log of decisions cannot be edited, and each entry is kept for a year.

Suspending an account closes its sessions and hides its things. It can be undone.

## Mods

They are sent, reviewed and installed from Explore, also without an account. [What happens with each download](downloads.md#mods-of-the-network).

**The sheet** gives name, version, description, authors, permission, page, what it needs and up to 4 pictures. The permission is one of these:

| Permission                          | What is published                                           |
| ----------------------------------- | ----------------------------------------------------------- |
| The mod belongs to whoever sends it | Sheet and file                                              |
| Its author allows distributing it   | Sheet and file. Where it is allowed has to be stated        |
| Not known, or not allowed           | Only the sheet, with a link to its page. No file is sent up |

**The path of a file:**

1. GummiHub looks inside before sending it and shows what it has.
2. It uploads it straight to the storage, to a place that only accepts that size and expires in 15 minutes.
3. The server checks that it is the one announced and looks inside without running anything.
4. If it is accepted, it stays in quarantine. Only its author and the review team can see it.

**Not accepted:** programs, installers, other archives inside, what cannot be read, what cannot be installed, a file that is already in another sheet, and content withdrawn as harmful. They are recognised by how they begin, not only by their name.

**Code.** Someone who is not authorised cannot send mods with Lua, C++ or UE4SS. Administration authorises them, from each person's page. The report lists the files with code and the lines worth reading, such as those that open files or connections. Pointing out nothing does not prove it is safe.

**The review.** To approve a file, three things have to be confirmed: that it has been scanned, that it has been tried in the game, and that authors and permission have been checked. GummiHub helps like this:

- It downloads it to a separate folder and checks that it is exactly the one about to be approved.
- It scans it with the Windows antivirus. If that is not available, it says so and does not take it as clean.
- It warns if it sees something different inside from what the server saw.
- It adds it to the reviewer's library, only when asked, to try it.
- It deletes the download once decided.

**Urgent withdrawal.** Besides withdrawing it, it warns whoever has it. The server publishes the hash of what is harmful and each GummiHub compares the list with its own library, so nobody says which mods they have. It is asked for when opening, once an hour at most, and only if you are in a community. GummiHub warns and offers to uninstall it: it removes nothing by itself. Administration and review can remove the warning if it was a mistake.

## Two-step verification

Besides the password, it asks for a code from an app on the phone. It is turned on in My account. It is optional for members and required to use a role.

- Each code works once, and there are 10 attempts an hour.
- The recovery key turns the verification off, except on accounts with a role: otherwise stealing that key would be enough.
- If someone with a role loses their phone, it is removed from the console with `gumminet forget-code <user>`.
- The server has to be able to read the key to check the codes. It is in the database and in the backups, which have to be protected.

## Accounts

- When the account is created, a recovery key is shown only once. It works once, and using it gives you another one. Without the password or the key, the account is lost.
- The session is stored in Windows credentials and lasts 90 days without use. Changing the password closes the others.
- The profile is private until its owner makes it public. What is published always carries their name.
- "I use it" is a voluntary statistic. Challenges are proven with a screenshot. GummiHub reads nothing from the game for this.

## Taking your data and deleting the account

In My account, "Export my data" creates a folder with `account.json`, the pictures and the files of your mods. It includes everything there is about the person, except the password, the key and the sessions, which are not stored in readable form. It does not include reports other people have made about them.

"Delete the account" asks for the password and immediately deletes the account, its publications, comments, ratings, relationships, reports, notices and cloud. It cannot be undone. Someone who lost access can ask the server's maintainer, who does it with `gumminet erase <user>`.

## How long things are kept

The server applies this every day:

| What                                                      | How long                     |
| --------------------------------------------------------- | ---------------------------- |
| Account, approved publications, participation and cloud   | Until the person deletes it  |
| Rejected or withdrawn versions and removed comments       | 90 days                      |
| Files of rejected or withdrawn mods                       | 7 days                       |
| Unfinished mod submissions                                | 1 day                        |
| List of mods withdrawn as harmful                         | Until the warning is removed |
| Notices and unused sessions                               | 90 days                      |
| Hash of a deleted account's name, so that nobody takes it | 90 days                      |
| Resolved reports and the log of decisions                 | 1 year                       |
| Backups                                                   | 30 days                      |

The log may name a deleted account until it expires.

## Limits

| Action                  | Limit                                       |
| ----------------------- | ------------------------------------------- |
| Requests                | 600 per minute and address                  |
| Creating accounts       | 10 per hour and address                     |
| Signing in              | 20 every 10 minutes, by address and account |
| Publishing              | 20 a day, with 5 under review at once       |
| Commenting              | 30 per hour                                 |
| Reporting               | 20 a day                                    |
| Following, rating, etc. | 200 per hour                                |
| Cloud changes           | 400 per hour                                |
| Exporting data          | 10 per hour                                 |
| Pictures                | 4 per version, of 700 KiB and 2560 pixels   |
| File of a mod           | 200 MB. Unpacked, 1 GB and 250 MB per PAK   |
| Until a mod is approved | 50 MB and one mod under review              |
| Checking files          | 60 a day                                    |

They are counted in the database, with a hash of the address or account that is deleted within a day or two. That way they hold even if there are several copies of the server at once. The exception is requests per minute, which each copy counts in memory.

Pictures and mods take up at most 4 GB, and mods three quarters of that. When that is reached, the server accepts no more, so as not to go beyond what is free. `GUMMINET_ROOM_GIB` changes that figure. With a separate storage, reviewed mods only count towards theirs.

## Where the data is

- **PostgreSQL**: everything except the files.
- **Separate storage for mods**, optional: only those already reviewed. It is explained in [Setting up the network](network-setup.md#7-storage-for-the-mods).
- **File storage**: pictures, mods and daily backups. It can be a folder or an S3-compatible service. The network uses Neon's. It is private: the server checks the permission and gives an address that expires in 5 minutes.

There are two ways to run it, with the same code: `gumminet serve`, a normal program, and `apps/vercel`, for Vercel.

## Trying a server on your computer

A PostgreSQL is needed. These variables apply to all the commands:

```powershell
$env:DATABASE_URL = "postgres://user:password@127.0.0.1:5432/database"
```

```powershell
$env:GUMMINET_FILES = "$env:TEMP\gumminet-archivos"
```

```powershell
cargo run -p gumminet -- serve
```

The website is at `http://127.0.0.1:8790`. To make GummiHub use that server instead of the network, start it like this. It only works in a development build:

```powershell
$env:GUMMIHUB_NETWORK = "http://127.0.0.1:8790"; pnpm dev
```

Create two accounts, because a member cannot approve anything.

GummiHub rejects an unencrypted address that is not the computer's own. On a VPS, there has to be a proxy with HTTPS in front. The same goes for the database: outside the computer itself, encryption and a valid certificate are required.

## Roles and maintenance

The first role can only be given like this:

```powershell
cargo run -p gumminet -- role <user> admin
```

The first time, that account has to turn on two-step verification in My account.

`gumminet` on its own shows all the commands and settings.

## Backups

**Every day** the server leaves a backup of the database in the storage and deletes those older than 30 days. It does not include the pictures or the mods, which are already there. It protects against a mistake, but not against losing the storage.

**On another computer**, to have the pictures and the mods too:

```powershell
gumminet backup D:\copias
```

The backup is checked in full before it is accepted as good. It contains everything on the server, so protect it just as well.

```powershell
gumminet check D:\copias\gumminet-20261226-030000.copy
```

**To go back to one**, from a folder or from those shown by `gumminet copies`:

```powershell
gumminet restore gumminet-20261226-030000.copy
```

When restoring:

- There is no need to stop the server. Everything is changed at once or nothing is.
- What was there is kept for 7 more days inside the database. During that time it takes up space.
- Accounts deleted after the backup **do not come back**, unless it is restored into a new database. In that case they have to be deleted by hand with `gumminet erase`.
- Everyone has to sign in again.
- Warnings about harmful mods that came after the backup are kept.
- A cloud that goes back does not overwrite what is on the computers: it is shown as a conflict.

## The website

The same server shows a website in Spanish and English: what GummiHub is, how to download it and the published mods, with search and sheets. It shows the same as anyone without an account would see.

- The address `/mods/ABCD-2345` opens the sheet in the language of the browser. It is the one to share.
- It hands out no files: it gives the code to install the mod from GummiHub.
- An unlisted mod opens with its code, and asks search engines not to include it.
- It has no scripts, cookies or anything from other sites, except the pictures, which come from the storage.
- Each page can be kept for a minute in front of the server. That is how long a withdrawn mod can take to disappear. Installing always checks at that moment.

The download button appears with `GUMMINET_APP_VERSION`, for example `0.1.0`, and leads to the installer of that version on GitHub. Without that variable, the website says that it cannot be downloaded yet.

## Protocol

JSON over HTTP, with the structures in `crates/community`, shared by the server and the application.

| Request                    | What it is for                                                                             |
| -------------------------- | ------------------------------------------------------------------------------------------ |
| `GET /v1`                  | Knowing that it is a GummiNet server                                                       |
| `POST /v1/account`         | Create an account, sign in, recover, change password, delete and sign out                  |
| `POST /v1/call`            | Everything else: search, versions, take part and moderate                                  |
| `POST /v1/publish`         | Send a version for review. Replies with its code and, if it has a file, where to upload it |
| `GET /v1/packs/{code}`     | The approved GummiPack, with the mods that the network has                                 |
| `GET /v1/images/{id}`      | A picture, or the temporary address where it is                                            |
| `PUT /v1/files/{version}`  | Upload the file of a mod, if the server stores in a folder                                 |
| `POST /v1/files/{version}` | Check what was uploaded and send it for review                                             |
| `GET /v1/files/{version}`  | The file, or the temporary address where it is                                             |
| `POST /v1/cloud`           | Save to the cloud, if it starts from the last revision                                     |
| `GET /v1/cloud/{id}`       | Read something from your own cloud                                                         |
| `GET /v1/keep`             | Daily clean-up and backup. Requires `CRON_SECRET`                                          |

The session goes in `Authorization: Bearer`. A refusal replies `{"refusal": "…"}` with a fixed reason, which the application translates.
