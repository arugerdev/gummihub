**English** · [Español](../despliegue-red.md)

# Setting up the official network

A guide for the owner. At the end there will be a server on the internet **that only its owner can open**. Opening it to the public is phase 14.

**Status on 2026-12-26:** working at `gummihub.aruger.dev`, closed to the public, with the database and the files on Neon.

## Before you start

- Create the accounts yourself and accept their terms yourself. Turn on two-step verification on both.
- The keys go **only** in Vercel. Do not paste them into a chat, a document or the repository.
- The names of the buttons may change a little.

## 1. Database: Neon

It is created from Vercel, after step 3, so the key passes from one service to the other without anyone copying it. It also stays separate from other databases you have on Neon.

```powershell
npx vercel integration add neon --name gumminet --billing-plan free_v3 --meta region=fra1 --meta auth=false -e production --no-env-pull
```

## 2. Files: also on Neon

The same command leaves the keys for Neon's storage in place, which does not ask for a card. All that is left is to create inside it a **private** _bucket_ called `gumminet`, on Neon's **Object storage** page.

Any other S3-compatible storage works just as well, by changing the `AWS_…` variables and `GUMMINET_BUCKET`.

## 3. Server: Vercel

1. Create an account at [vercel.com](https://vercel.com) with the **Hobby** plan. It is for non-commercial use only.
2. Create a project called `gumminet`. In its settings, set `apps/vercel` as the **Root Directory**.
3. In **Deployment Protection**, turn on **Vercel Authentication** for **all** deployments. It is what keeps it closed. Do it before uploading anything.
4. In **Environment Variables**, add as sensitive:

| Name                     | Value                    |
| ------------------------ | ------------------------ |
| `GUMMINET_BUCKET`        | `gumminet`               |
| `GUMMINET_CLIENT_HEADER` | `x-vercel-forwarded-for` |

The password for the daily task is made up and saved on its own with this command, without showing it:

```powershell
[guid]::NewGuid().ToString('N') + [guid]::NewGuid().ToString('N') | npx vercel env add CRON_SECRET production --sensitive
```

## 4. Uploading it

There is no need to publish the code on GitHub. It is uploaded from this computer, in the project folder. First you sign in, and the browser opens:

```powershell
npx vercel login
```

Then you choose the `gumminet` project:

```powershell
npx vercel link
```

And upload it:

```powershell
npx vercel deploy --prod
```

## 5. Domain

The network uses `gummihub.aruger.dev`. In Vercel it is added under **Domains**, which shows a DNS record that is created in Cloudflare, inside `aruger.dev`, with the proxy turned off (**DNS only**). No other record needs to be touched.

## 6. What has been checked

| Check                                                                                    | Result                                        |
| ---------------------------------------------------------------------------------------- | --------------------------------------------- |
| Without your Vercel session, the domain does not let you in                              | Correct                                       |
| Where it runs and how long it takes to respond                                           | Frankfurt, about 75 ms from Spain             |
| The server's tests against the real database                                             | Passed, in separate tables                    |
| The real storage saves, delivers with a temporary address and rejects anyone without one | Correct                                       |
| A backup saved from this computer                                                        | Correct                                       |
| The daily task on Vercel, with the protection on                                         | Correct, launched by hand. Leaves its backup  |
| The first request after about 7 minutes without use                                      | 0.9 seconds                                   |
| Publishing a screenshot from GummiHub to the server on the internet                      | Pending: with the protection it cannot get in |

The first administration role is given from this computer, with the Vercel keys, which are not saved to disk:

```powershell
npx vercel env run -e production -- cargo run -p gumminet -- role <user> admin
```

That account cannot moderate until it turns on [two-step verification](gumminet.md#two-step-verification) in My account. The same goes for those that already had a role before phase 11.

## If it gets too small

The same server works as a normal program on a VPS with `gumminet serve`, with the same database and the same files, or moving them with a backup.
