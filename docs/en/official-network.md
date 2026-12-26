**English** · [Español](../red-oficial.md)

# The official network

**Status: accepted on 2026-12-26. Phase 10 working on the internet, closed to the public**, with some [checks pending](network-setup.md#6-what-has-been-checked). Phase 11 is done in the code and [how it works](gumminet.md#mods) is described, and so are phases 12 and 13. They have yet to be put on that server. The rest is not implemented. Data looked up on 2026-12-26. Prices and limits change: they must be checked again before opening accounts.

## What changes

| Now                                                             | With the official network                                                      |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| Each community runs its own server and you type the address     | A single network, already set up. No address is asked for                      |
| The server only stores lists of mods                            | It also stores the approved mods                                               |
| Mods are searched for on GitHub or in other people's catalogues | They are searched for in the network and installed with one click              |
| A code brings a profile and each mod comes from its own place   | The code brings the profile and downloads by itself all that is in the network |
| Nobody decides on their own work                                | Administration can approve its own work, and it is recorded                    |

Accounts, roles, review, reports, codes, the cloud, the download queue and reversible installation are reused.

## Where it is hosted

| Piece          | Proposal      | Free per month                                        | On reaching the limit                                                                   |
| -------------- | ------------- | ----------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Server and web | Vercel        | 100 GB of traffic, 1 million requests, 4 h of compute | It may be stopped for up to 30 days                                                     |
| Database       | Neon          | 1 GB, 100 compute hours, 5 GB of traffic              | Without space it does not save; without hours or traffic, it stops until the next month |
| Pictures       | Neon          | 5 GB stored. Downloads come out of the same 5 GB      | The database also stops until the next month                                            |
| Mods           | To be decided | [The options](#where-to-keep-the-mods)                | It depends on which                                                                     |

- **Neon and not Supabase.** Supabase's free plan stops after a week without use, includes no backups and limits each file to 50 MB, with 1 GB in total and 5 GB of downloads. A 50 MB mod would use up those downloads with about 100 people.
- **Files do not go through Vercel**, which accepts 4.5 MB per request. The server gives a permission that expires and GummiHub uploads or downloads directly. The storage is private.
- **Cost as it grows.** R2 charges $0.0185 per GB per month above 10 GB: about $1.70 a month with 100 GB and about $9 with 500 GB.
- **No nasty surprises.** The server stops accepting files before reaching the space limit. R2 may ask for a card and the owner prefers not to give one, so the pictures and, for now, the mods are on Neon ([decision 056](decisions.md)).
- **Free Vercel is only for personal, non-commercial use.** With adverts or income it would have to be paid for. It is not clear what happens with donations.
- **Rust on Vercel is in beta.** The server already works there. The alternative is other hosting for the same program.
- **Moving to a VPS.** The server is still a normal program with PostgreSQL and an S3-compatible storage, so it can be moved whole.

Free does not guarantee "always on". If the network goes down, profiles and mods already downloaded keep working.

### Where to keep the mods

The server supports a separate storage for them ([decision 065](decisions.md)).

| Option                    | Free                            | Keep in mind                                                                                         |
| ------------------------- | ------------------------------- | ---------------------------------------------------------------------------------------------------- |
| Server at home, by tunnel | Whatever fits on the disk       | If it goes down, there are no downloads. It uses the home upload. Cloudflare may limit distribution  |
| Tigris                    | 5 GB and downloads at no cost   | No card to start. It does not say what happens at the limit. This connection has yet to be confirmed |
| Cloudflare R2             | 10 GB and downloads at no cost  | It may ask for a card. Whatever goes over is charged                                                 |
| Neon, as now              | 5 GB a month, with the pictures | Only for tests: about 100 downloads of a 50 MB mod                                                   |

It is possible to start with one and change later.

## How a mod gets in

1. **It is uploaded** with name, description, screenshots, version, authorship, permission and dependencies.
2. **Automatic check.** It rejects programs, installers, duplicates and files that cannot be read. It flags code.
3. **Quarantine.** Nobody else can see it or download it.
4. **Review.** The moderator downloads it to a separate area, runs it through the Windows antivirus, looks at the report and tries it in the game.
5. **It is approved or rejected** with a reason. Every new version goes through the same.
6. **Urgent withdrawal.** It can no longer be downloaded and GummiHub warns whoever has it.

GummiHub only installs the exact file that was approved.

| Type of mod                 | Who can submit it                            |
| --------------------------- | -------------------------------------------- |
| Content (`.pak`)            | Any account, with limits for new ones        |
| With code (Lua, C++, UE4SS) | Only authorised people, with thorough review |

CurseForge combines antivirus, rejection of executables, analysis and people. Even so, in 2023 malware was distributed from the accounts of known authors and the antivirus did not detect it. Two rules come from that: review updates too and require a second factor for moderation and administration.

Approving reduces the risk, it does not remove it. Whoever downloads is warned, but passing the responsibility on to them does not free the network from handling reports and withdrawing what is harmful or copied.

## Making and importing

| Function                              | How it is                                                                 |
| ------------------------------------- | ------------------------------------------------------------------------- |
| Searching GitHub, URLs and catalogues | Removed for the public. Moderation uses them to bring mods to the network |
| Importing a file from the computer    | Kept, with a warning that nobody has reviewed it                          |
| Make mods                             | Hidden until turned on in Settings. To share it, it has to be submitted   |

GummiHub is open source: anyone who wants to can modify their copy and get past a hidden button. That is why what protects everyone else is on the server, which only hands out what has been approved.

## Nexus mods

A mod being safe is not enough to copy it. Nexus forbids redistributing files without their author's permission, and also copying its website automatically. Crediting the author does not replace permission.

1. **Invite authors** to publish on the network. This is the best way.
2. **Bring over by hand** those that allow redistribution, recording the permission and the authorship.
3. **Link to the rest**: a page with the link to Nexus, download there and import of the file.
4. **Register GummiHub with Nexus** to make that download easier. Direct download seems to require a Premium account. This has to be confirmed with Nexus.

## Plan

| Phase | Result                                                                                                    |
| ----- | --------------------------------------------------------------------------------------------------------- |
| 10    | Trial of Rust on Vercel, server with PostgreSQL and a file store, tested without opening it to the public |
| 10B   | Identity and public repository on GitHub                                                                  |
| 11    | Mod pages, submission, quarantine, moderation panel and second factor                                     |
| 12    | Explore the network, install with one click, update and complete profiles by code                         |
| 13    | GummiHub without addresses or outside sources, and a website with mod pages and the application download  |
| 14    | Public beta and 1.0                                                                                       |

## What the owner provides

- Vercel and Neon accounts, and the one for the mod storage. The keys are kept in those services, never in the repository.
- The domain: `gummihub.aruger.dev`. Because it is their own, the network can be moved without changing GummiHub.
- Rules, privacy text and a contact for reports, reviewed by someone who knows European law.
- Someone else they trust to moderate when it grows. With a single person, reviews stop if that person is not around.

## Sources

- Hosting: [Vercel](https://vercel.com/docs/plans/hobby), [Vercel limits](https://vercel.com/docs/functions/limitations), [Rust on Vercel](https://vercel.com/docs/functions/runtimes/rust), [Neon](https://neon.com/pricing), [Supabase](https://supabase.com/pricing), [R2](https://developers.cloudflare.com/r2/pricing/), [R2 temporary permissions](https://developers.cloudflare.com/r2/api/s3/presigned-urls/), [Tigris](https://www.tigrisdata.com/pricing/).
- CurseForge: [moderation](https://docs.curseforge.com/docs/capabilities/moderation/overview), [2023 incident](https://blog.curseforge.com/safeguarding-our-community-curseforge-fighting-malware-incident-report/).
- Nexus Mods: [terms](https://help.nexusmods.com/article/18-terms-of-service), [file submission](https://help.nexusmods.com/article/28-file-submission-guidelines), [API use](https://help.nexusmods.com/article/114-api-acceptable-use-policy).
