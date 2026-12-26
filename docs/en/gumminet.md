**English** · [Español](../gumminet.md)

# GummiNet

The community part: sharing profiles and screenshots, finding other people's and taking part. It is optional. Without choosing a server, GummiHub does not connect to any.

**There is no public server.** There will be only one, the [official network](official-network.md). The program is ready for it and has been tested on one computer. Putting it on the internet is explained in [Setting up the network](network-setup.md).

## What the server stores

| Stores                                                           | Does not store                                        |
| ---------------------------------------------------------------- | ----------------------------------------------------- |
| Username, display name and description                           | Email or other contact details                        |
| Password transformed with Argon2id, which cannot be read         | The password or the recovery key                      |
| [GummiPacks](gummipack.md): names, hashes and where they're from | Mod files                                             |
| WebP pictures with no hidden information                         | Videos or other formats                               |
| The [cloud](gummicloud.md) of those who turn it on               | Saves                                                 |
| Comments, ratings, follows, reports and the log                  | Internet addresses. For the limits, only a hash of it |

The title that is published replaces the name of the profile, which can be private.

## Roles

| Role           | Can                                                                                     |
| -------------- | --------------------------------------------------------------------------------------- |
| No account     | See what is published and import                                                        |
| Member         | Publish, comment, rate, follow, send friend requests, block and report                  |
| Review         | Also: approve, reject, withdraw, handle reports, suspend members and propose challenges |
| Administration | Also: change roles, suspend reviewers and read the log                                  |

The server checks the permission on every request. The interface only hides what cannot be used.

Reviewing content has nothing to do with the repository: someone who reviews publications gains no permissions over the code, and someone who maintains the code does not review publications because of that.

## From publishing to withdrawal

1. **Validation.** The GummiPack has to be readable and have mods. Pictures are checked and lose their metadata.
2. **Quarantine.** Every version stays under review. Only its author and the review team can see it.
3. **Decision.** Another person takes it: nobody decides on their own work. Rejecting requires a reason, which the author receives.
4. **Publication** with a code such as `ABCD-2345`. If there was an earlier approved version, it stays visible until this moment. It can be published without appearing in the lists, only for whoever has the code.
5. **Withdrawal** of one version or of everything, by its author or by review. It can no longer be seen or imported, and whoever was using it is told. Profiles already imported are not touched.

Approving means someone has looked at the content, not that the mods are safe. The interface says so.

Comments appear at once and are moderated afterwards. A report keeps what the content said, even if it changes later. The log of decisions cannot be edited, and each entry is kept for a year.

Suspending an account closes its sessions and hides its things. It can be undone.

## Accounts

- When the account is created, a recovery key is shown only once. It works once, and using it gives you another one. Without the password or the key, the account is lost.
- The session is stored in Windows credentials and lasts 90 days without use. Changing the password closes the others.
- The profile is private until its owner makes it public. What is published always carries their name.
- "I use it" is a voluntary statistic. Challenges are proven with a screenshot. GummiHub reads nothing from the game for this.

## Taking your data and deleting the account

In My account, "Export my data" creates a folder with `account.json` and the pictures. It includes everything there is about the person, except the password, the key and the sessions, which are not stored in readable form. It does not include reports other people have made about them.

"Delete the account" asks for the password and immediately deletes the account, its publications, comments, ratings, relationships, reports, notices and cloud. It cannot be undone. Someone who lost access can ask the server's maintainer, who does it with `gumminet erase <user>`.

## How long things are kept

The server applies this every day:

| What                                                      | How long                    |
| --------------------------------------------------------- | --------------------------- |
| Account, approved publications, participation and cloud   | Until the person deletes it |
| Rejected or withdrawn versions and removed comments       | 90 days                     |
| Notices and unused sessions                               | 90 days                     |
| Hash of a deleted account's name, so that nobody takes it | 90 days                     |
| Resolved reports and the log of decisions                 | 1 year                      |
| Backups                                                   | 30 days                     |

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

They are counted in the database, with a hash of the address or account that is deleted within a day or two. That way they hold even if there are several copies of the server at once. The exception is requests per minute, which each copy counts in memory.

The pictures of all publications take up at most 4 GB. When that is reached, the server accepts no more, so as not to go beyond what is free.

## Where the data is

- **PostgreSQL**: everything except the files.
- **File storage**: pictures and daily backups. It can be a folder or an S3-compatible service. The network uses Neon's. It is private: the server checks the permission and gives an address that expires in 5 minutes.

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

In GummiHub, open Community and type `http://127.0.0.1:8790`. Create two accounts, because nobody can approve their own work.

GummiHub rejects an unencrypted address that is not the computer's own. On a VPS, there has to be a proxy with HTTPS in front. The same goes for the database: outside the computer itself, encryption and a valid certificate are required.

## Roles and maintenance

The first role can only be given like this:

```powershell
cargo run -p gumminet -- role <user> admin
```

`gumminet` on its own shows all the commands and settings.

## Backups

**Every day** the server leaves a backup of the database in the storage and deletes those older than 30 days. It does not include the pictures, which are already there. It protects against a mistake, but not against losing the storage.

**On another computer**, to have the pictures too:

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
- A cloud that goes back does not overwrite what is on the computers: it is shown as a conflict.

## Protocol

JSON over HTTP, with the structures in `crates/community`, shared by the server and the application.

| Request                | What it is for                                                            |
| ---------------------- | ------------------------------------------------------------------------- |
| `GET /v1`              | Knowing that it is a community and what it is called                      |
| `POST /v1/account`     | Create an account, sign in, recover, change password, delete and sign out |
| `POST /v1/call`        | Everything else: search, take part and moderate                           |
| `POST /v1/publish`     | Send a version for review. Replies with its code                          |
| `GET /v1/packs/{code}` | The approved GummiPack                                                    |
| `GET /v1/images/{id}`  | A picture, or the temporary address where it is                           |
| `POST /v1/cloud`       | Save to the cloud, if it starts from the last revision                    |
| `GET /v1/cloud/{id}`   | Read something from your own cloud                                        |
| `GET /v1/keep`         | Daily clean-up and backup. Requires `CRON_SECRET`                         |

The session goes in `Authorization: Bearer`. A refusal replies `{"refusal": "…"}` with a fixed reason, which the application translates.
