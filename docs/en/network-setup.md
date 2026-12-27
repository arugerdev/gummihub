**English** · [Español](../despliegue-red.md)

# Setting up the official network

A guide for the owner. At the end there will be a server on the internet **that only its owner can open**. It is opened by changing the protection of step 3 to **Standard Protection**: its own address becomes public and the internal ones of Vercel stay closed.

**Status on 2026-12-27:** open at `gummihub.aruger.dev`, with the database and the files on Neon.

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

When the installer is published on GitHub, add `GUMMINET_APP_VERSION` with its version, for example `0.1.0`, and the [website](gumminet.md#the-website) will show the download button.

The privacy page says that `arugerdev` is responsible. If the law asks for another name, set it in `GUMMINET_RESPONSIBLE` before opening it. Everyone will see it.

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

## 7. Storage for the mods

**Done on 2026-12-27**, on a server at home. It is optional: without it, mods go with the rest. With it, only those already reviewed are there. Any S3-compatible storage works if it accepts the name of the bucket in the path (`https://server/bucket/file`). In Vercel, add:

| Name                     | Value                                   |
| ------------------------ | --------------------------------------- |
| `GUMMINET_MODS_ENDPOINT` | Address, with `https`                   |
| `GUMMINET_MODS_REGION`   | The one that the storage says           |
| `GUMMINET_MODS_BUCKET`   | Name of the bucket, private             |
| `GUMMINET_MODS_KEY_ID`   | Identifier of the key                   |
| `GUMMINET_MODS_SECRET`   | Key, as secret                          |
| `GUMMINET_MODS_ROOM_GIB` | How much the mods can take up. Required |

If there are approved mods already, the `mods` folder has to be copied there first, with the same names.

**On a server at home:**

1. Create a container or a virtual machine with **Debian 13** only for this: 2 cores, 1 GB of memory and the disk that you want to give to the mods. If it is a container, make it unprivileged. Ideally it does not reach the rest of the home network: going out to the internet is enough.
2. Copy [`deploy/mods-store.sh`](../../deploy/mods-store.sh) into it and run it as `root`. It installs [Garage](https://garagehq.deuxfleurs.fr/documentation/quick-start/), which keeps the files, and `cloudflared`, and creates a private bucket with a key that only works for it. Garage cannot be seen from the home network:

   ```bash
   bash mods-store.sh install
   ```

3. In Cloudflare, in **Networking → Tunnels**, create a tunnel and copy only its token, the long text of the command that it shows. The program asks for it without showing it:

   ```bash
   bash mods-store.sh tunnel
   ```

4. In that tunnel, add a **Published application** route with a new address, for example `mods.example.dev`, and `http://127.0.0.1:3900` as the service.
5. Do not put Cloudflare Access or another sign-in page in front: GummiHub could not get in. What protects it is that each download needs a signed address, which expires in 5 minutes. In **Caching → Cache Rules**, that address must not be cached.
6. This command shows the values that go in Vercel. Do not paste them anywhere else:

   ```bash
   bash mods-store.sh key
   ```

7. Keep backups of that disk. `gumminet backup` also takes the mods.

Tried on 2026-12-27 with the code of the server and through the tunnel: a file of 150 MB is kept in parts and comes back the same, a download that was cut off can go on and a changed address is refused. The download took 66 seconds, about 18 Mbit/s, shared among all those going on at once. It has yet to be measured from another network.

## If it gets too small

The same server works as a normal program on a VPS with `gumminet serve`, with the same database and the same files, or moving them with a backup.
