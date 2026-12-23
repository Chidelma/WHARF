# Wharf

Wharf is cloud storage for your own network. People open its address in the
web browser through your VPN, and store their files. They do not connect to a network
drive and have nothing to set up. Behind the page, the files are on your own
network drives (NFS or SMB shares, such as a NAS) and in S3 buckets. Wharf
finds the network drives of its server, gives your apps their own folders
with any S3 SDK, and can keep a copy of a drive in a bucket on any
S3-compatible storage service that you choose and pay for yourself.

So people and apps use one place for their files. For example, one drive can
be for people and another one for apps.

People choose a network drive from a list. On each drive they see two places:
**My files**, a folder that is only theirs, and **Shared**, the files and
folders that other people share with them or with everyone. The person who runs
the server chooses which drives are in the list, and how large a file each
person may upload. Your VPN or sign-in service tells Wharf who people are, so
there are no Wharf accounts and no passwords. Run Wharf behind your VPN or on
your private network.

A wharf is a controlled channel between two bodies of water. Wharf is a
controlled, visible channel between your files and your buckets.

## Status

Wharf is a web server, `wharf-server`. The web page, the S3 API, connected
buckets and mirrors are built. It runs in a container, on Docker or K3s (see
**Running in a container**). The image is for Linux servers with an x86-64 or
arm64 processor. The code is also built and tested on macOS and Windows (see
**Building**). The
[newest release](https://github.com/Chidelma/WHARF/releases/latest) and all
others are on the [Releases](https://github.com/Chidelma/WHARF/releases) page,
and [CHANGELOG.md](CHANGELOG.md) says what is in them. A version is a date:
year, month, week of the month and day of the week.

A new back end in Go is being written in `web/server`. It is not in the image
yet; the plan is in [docs/go-backend-plan.md](docs/go-backend-plan.md).

The plan and its slices are in [docs/web-plan.md](docs/web-plan.md); the parts
are described in [docs/architecture.md](docs/architecture.md).

## Using Wharf

1. Start `wharf-server`.
2. Open the address it prints in a browser. At the top of the sidebar, choose
   the **Network drive**. Below it are **My files**, **Shared**, **Recent**
   (the newest files in both) and **Trash**, with the storage at the bottom.
   The list has the drives that an admin opened for people in **Settings**.
   To share a file or a folder, right-click it in My files and choose
   **Share…** (see **Sharing** below). Admins see every network drive in the
   list, with **All files** for the whole drive, and the buckets under
   **Buckets**. The disks inside the server and the disks plugged into it
   show only after the **computer login**, and only for reading. A drive that
   is not shared has **Share this drive…**, which opens it to the admins (see **Building** below). Shared drives open like folders in
   Finder or File Explorer. Drag files in to upload them, and use the menus to copy, move,
   rename, preview, search and download. Right-click an item, or the empty
   area, for the menu: Open, Open in new tab, Download, New folder, Cut,
   Copy, Paste, Rename, Move to Trash, Show hidden items and Open Trash.
   Options that do not apply there are greyed out (Shift+F10 or the Menu key
   opens it from the keyboard; the arrow keys skip greyed-out options). **Open in new tab** in a folder's menu opens it in
   a tab of its own.
3. A compressed file opens like a folder: double-click it to see, preview,
   play and download what is inside, or copy files out of it with **Copy**
   and **Paste**. Nothing is unpacked on the server's disk, and nothing inside
   can be changed. This works on drives for `.zip`, `.7z`, `.tar`, `.tar.gz`
   (`.tgz`), `.tar.bz2` (`.tbz2`), `.tar.xz` (`.txz`) and `.tar.zst`
   (`.tzst`). Files locked with a password show in the list but do not open,
   and `.rar` files only download. In a large `.7z` or `.tar.*` file the last
   items take longer to open, because Wharf must read what is before them.
4. A virtual disk opens like a folder too, read only: `.dmg`, `.iso`, `.img`,
   `.raw`, `.cdr`, `.sparseimage`, `.sparsebundle`, `.qcow2`, `.vmdk`, `.vdi`,
   `.vhd` and `.vhdx`. Wharf reads the disk formats of macOS (APFS, HFS+),
   Windows (NTFS, FAT, exFAT), Linux (ext4) and discs (ISO 9660, UDF). A disk
   with several volumes shows one folder per volume. A disk or a volume that
   is locked with a password (an encrypted image, BitLocker, FileVault, LUKS)
   says so and does not open. Do not open a disk that a running virtual
   machine is using: its files may look wrong until the machine stops.
5. Apps keep their files on a drive with any S3 SDK. An admin adds each app in
   **Settings**, and the app gets its own key and its own folder (see **Apps**).

## Running in a container

Wharf is made for a server on your own network, such as a home lab. It runs
as a container image. Each release publishes the image for x86-64 and arm64
servers as `ghcr.io/chidelma/wharf:<version>` and
`ghcr.io/chidelma/wharf:latest`:

```sh
docker pull ghcr.io/chidelma/wharf:latest
```

To build it yourself, run `scripts/docker-build.sh` (image
`wharf:<version>`) or `docker build -t wharf .`. The build needs only
Docker and the network: it builds the pinned KWYCKR version from GitHub,
then the web page, then the server.

The image runs `wharf-server` as the user `wharf` (id 10001), never as
root. It listens on port 8080 for the web page and port 9000 for apps (S3). It
reads its settings from `/config/server.json` and writes them there.

```sh
docker run -d --name wharf \
  -p 8080:8080 -p 9000:9000 \
  -v wharf-config:/config \
  -v ~/.aws:/home/wharf/.aws:ro \
  --mount 'type=volume,src=photos,dst=/drives/photos,volume-driver=local,volume-opt=type=nfs,volume-opt=device=:/photos,"volume-opt=o=addr=192.168.1.30,nfsvers=4"' \
  ghcr.io/chidelma/wharf:latest
```

Put the address of your NAS and the path of its share there. A share that the
server has already mounted works too: `-v /mnt/photos:/drives/photos`.

Then write `/config/server.json` (for example with `docker cp`) and restart
the container:

```json
{
  "shared_drives": [
    { "path": "/drives/photos", "access": "read-write" }
  ],
  "hosts": ["wharf.home.example", "192.168.1.10"],
  "admin_from": ["192.168.1.20"],
  "people": {
    "drives": ["/drives/photos"],
    "limits": { "file_bytes": 5000000000 }
  }
}
```

- Wharf opens network drives only: NFS, SMB, AFP, WebDAV, SSHFS and rclone
  mounts. A disk of the server stays closed, also when it is named in
  `shared_drives` or in `people`; Wharf says so when it starts. When a network drive drops out, Wharf closes it until it is back,
  so no file lands on the server's own disk by mistake.
- Mount each drive to share into the container, and list it in
  `shared_drives` by its path inside the container, or share it with the
  **Share this drive** button. The user `wharf` (id
  10001) must be able to read it, and write to a read-write drive.
- `hosts` lists the names and addresses you type in the browser to reach
  Wharf. Wharf refuses other names, which protects it from DNS rebinding.
- `admin_from` lists the addresses or networks (such as `192.168.1.0/24`)
  whose browsers may change settings: share drives, connect and disconnect
  buckets, and start, pause, stop or restore mirrors. They see every shared
  drive. Everyone else sees only My files and Shared. The server itself is
  not an admin, so that an app on the server is not one. Tools on the server
  use the key in `admin.key` (see **The command line**), and a person at the
  server uses the **computer login**. Wharf does not start when an entry is
  not an address or a network.
- `people` lists the drives that are open for people, and the limits. Both can
  be set in **Settings** too. See **People and their files**.
- `people_from` lets your VPN or sign-in service name the people. See
  **People from your network**.
- Inside the container, Wharf listens on every address (`0.0.0.0`). Outside
  a container it still refuses a public address. Keep Wharf on your own
  network or VPN.
- The container stops cleanly on `docker stop`.

K3s: [deploy/k3s/wharf.yaml](deploy/k3s/wharf.yaml) is an example. It runs
one pod with the share of a NAS as an `nfs` volume, keeps
`server.json` on a small volume, mounts the AWS credentials from a Secret, and
runs with a read-only root file system and no extra privileges. It uses
`ghcr.io/chidelma/wharf:latest` and fetches it again each time the pod
starts, so restarting the pod updates Wharf; put a version in place of
`latest` to stay on one release. Replace the names in capitals, then
`kubectl apply -f deploy/k3s/wharf.yaml`.

## People and their files

People come in through your VPN or sign-in service (see **People from your
network**). There are no Wharf accounts and no passwords. On every drive that
is open for people they get **My files**, their own folder, and **Shared**.
They see nothing else of the drive, no buckets and no mirrors. The same person
gets the same files on every device.

- To open a drive, go to **Settings** (the gear at the top right) and press
  **Open for people…** next to the drive. Wharf makes a folder `Vaults` at the
  top of that drive, with one folder per person in it, and may then change
  files on the drive. People see **My files** and **Shared** at once. With more
  than one open drive, each drive is a heading in the sidebar with its own
  **My files** and **Shared**. **Close for people** hides the drive again and
  deletes nothing. Until a drive is open, people see a note that says so.
- A drive is either for people or for apps, never both (see **Apps and
  security groups**).
- The folder `Vaults` is private to the people. Admins do not see it in
  **All files** or on **This computer**, and cannot open, search, download,
  change or copy anything in it, also not by typing its path. A zip, a search
  or a bucket copy of the whole drive leaves it out. The mirror of a drive
  (see **Mirrors in the web page**) still copies it, so that a lost drive can
  come back whole, but Wharf hides `Vaults` in the mirror bucket too. Whoever
  has the keys of that bucket can still read it with other S3 tools.
- When you remove a person, their folders in `Vaults` stay. The next visit
  through the VPN adds them again: to keep a person out, remove them from the
  VPN or the sign-in service.
- When a drive is not connected, it leaves the list, and Wharf writes nothing
  to another disk.
- In **Settings** an admin can make a person an admin, or remove them. An admin
  sees every drive from any device.
- Names and who is an admin are in `accounts.json` next to `server.json`,
  readable only by the user that runs Wharf. Back it up with `server.json`.
  Files from older versions with passwords still open: their names now come in
  through the VPN, and the passwords are no longer used.
- The folders of the people are normal folders, and they are not encrypted.
  Anyone who can open the network drive without Wharf can read them.

### The computer login

The page `/signin` (the screen button at the top right) is for the person who
runs the server. They sign in with the name and password of the account that
runs Wharf on that computer. Only that one account works, and only while
Wharf runs directly on the computer.

- A person who comes in through the VPN sees an **Admin View** button at the
  top right while the computer login is possible. It opens this page. After
  the sign-in they are an admin and keep their own **My files**. **Leave admin
  view** signs out and makes them a person again.
- After the sign-in you are an admin, and the sidebar shows **This computer**:
  the computer's own disks, such as the start disk and USB drives. You can
  open, preview, download and copy from them, but not upload, rename, move or
  delete there.
- Wharf asks the computer to check the password (PAM on macOS and Linux, the
  Windows logon on Windows) and never stores it. The sign-in lasts 12 hours,
  or until you sign out or Wharf restarts.
- Five wrong passwords from one address mean a wait of one minute.
- In a container the computer login is off, because the container has no such
  account.
- Over plain `http://` the password can be read on the way. Use the computer
  login through a VPN or over `https://`.

### Sharing

Choose an item in **My files**, then **Share** (in the toolbar or the
right-click menu). Choose **Can view** or **Can edit** for everyone on the
drive, for single people, or for both. The item stays in your My files with
the mark **Shared**, and the others find it under **Shared** on the same drive,
with your name and what they may do.

- **Can view**: open, preview, download and copy.
- **Can edit** on a folder: also add, change, rename and delete what is inside.
  On a single file: upload a new version of it. The shared item itself can only
  be renamed, moved or deleted by its owner.
- What others delete, replace or move out of a shared folder goes to the Trash
  of the owner.
- When two people share items with the same name, the second one shows a
  number, such as `plan 2.txt`.
- Sharing ends when you choose **No access**, when the item is deleted or
  replaced by another item, or when you are removed. It goes along when
  you rename or move the item. Names that differ only in capital letters or in
  the way accents are written count as one name here, because many network
  drives treat them so.
- The server checks the right at every action. Who shares what is in
  `shares.json` next to `server.json`; back it up too.

### Moving between drives

When you move something to another drive, Wharf copies it and puts the
original in the Trash of the first drive. Empty that Trash when you need the
room.

### Limits

In **Settings** an admin sets the **largest file** that a person may upload.
An empty field means no limit. A person sees how full the drive is.

- A new limit stops new files only. Files that are there already stay, also
  when they are bigger.
- The limit does not count for admins in **All files** and for files that are
  put on the drive in another way. Each app has its own limits (see **Apps and
  security groups**).

**Behind a proxy.** A request that comes through a proxy on the server, such
as `tailscale serve`, nginx or a K3s ingress, is never taken for an address in
`admin_from`, because it can come from anyone. To manage Wharf through the
proxy, be a person that is an admin, or use the computer login. To make the
first admin, use the computer login, open **Settings** from an address in
`admin_from`, or run `wharf people admin <name>` on the server.

## People from your network

With `people_from`, a person on your network opens the page and is in: no
account to make, no password. On the first visit Wharf makes their folders.
The same person gets the same files on every device.

Wharf does not ask the network itself. It stands behind a proxy that knows
who the visitor is, and reads the name from one request header. So it works
with any VPN or sign-in service that has such a proxy:

| In front of Wharf | `header` |
|---|---|
| Tailscale Serve | `Tailscale-User-Login` |
| Authelia | `Remote-User` |
| authentik | `X-authentik-username` |
| oauth2-proxy (`--set-xauthrequest`, with nginx `auth_request`) | `X-Auth-Request-Email` |

Add it to `server.json` and start Wharf again:

```json
{
  "hosts": ["files.example.ts.net"],
  "people_from": {
    "header": "Tailscale-User-Login",
    "proxies": ["127.0.0.1"]
  }
}
```

- `proxies` lists the addresses or networks of the proxy. Wharf believes the
  header only from there. A request from any other address that carries the
  header gets no name and is never an admin.
- Every program that can send requests from an address in `proxies` can name
  any person, also an admin. So with a proxy at `127.0.0.1`, run your apps in
  containers and not directly on the server. On Docker or K3s, list the one address of the proxy if you can:
  a pod network such as `10.42.0.0/16` trusts every pod in it.
- The proxy must remove this header from what the visitor sends and write its
  own. Tailscale Serve does this by itself. With nginx, Caddy or Traefik it
  is part of the setup of the sign-in service.
- The proxy must keep the `Host` header and send `X-Forwarded-For`. Put the
  name that people type in the browser in `hosts`.
- Let people reach Wharf only through the proxy. Someone who opens it
  directly has no name, and sees the computer login page.
- A VPN that knows only devices, such as plain WireGuard or OpenVPN, cannot
  say who a person is. Put a sign-in service such as Authelia or authentik
  behind it. People then sign in there once per device.
- Tailscale sends no name for a device with a tag, or for visits through
  Funnel.
- Without `people_from`, people cannot come in at all; only admins can.
- In **Settings** people from the network can be made admins. Removing one
  takes them off the list, but the next visit adds them again: to keep a
  person out, remove them from the network or the sign-in service. Their files
  stay either way.

For Tailscale, on the computer that runs Wharf:

```sh
tailscale serve --bg 8080
```

This gives an `https://` address and needs HTTPS certificates to be on in
Tailscale. A certificate puts the name of the computer in a public list. To
keep the name out of it, use `tailscale serve --bg --http=80 8080` and open the
`http://` address: Tailscale encrypts the traffic between the devices in both
cases.

To be an admin on your own devices, open the page through Tailscale once. Then
use the computer login, open **Settings** and choose **Make admin** next to
your name, or run `wharf people admin <your name>` on the server.

## Connected buckets in the web page

The web page also shows S3 buckets next to the drives. Wharf never asks for
an access key or a secret key: it uses the AWS profiles already set up on
the server, as the AWS command line and the AWS SDKs do.

Every bucket of every profile shows by itself under **Buckets**.
Wharf asks each account for its buckets when it starts and then once a
minute (**Check again** asks at once). A profile uses its `region` and, for
a service other than AWS (MinIO, RustFS, Backblaze B2 and others), its
`endpoint_url` from the AWS config file:

```ini
[profile home-lab]
region = us-east-1
endpoint_url = http://192.168.1.30:9000
```

When a profile's buckets cannot be listed (wrong keys, no network), the
sidebar names the profile and the reason. These buckets cannot be
disconnected; they show while the account has them. Only admins see
them.

To show a bucket that no profile's account lists, connect it by hand:

1. On the server, put the keys in the AWS credentials file,
   `~/.aws/credentials` of the account that runs Wharf
   (`/home/wharf/.aws/credentials` in the container). Another place can be
   given with `AWS_SHARED_CREDENTIALS_FILE`; `AWS_CONFIG_FILE` names the
   config file. Each profile is one section:

   ```ini
   [default]
   aws_access_key_id = YOUR_ACCESS_KEY_ID
   aws_secret_access_key = YOUR_SECRET_ACCESS_KEY

   [backups]
   aws_access_key_id = ...
   aws_secret_access_key = ...
   ```

2. Open the web page as an admin. Choose **+** next to **Buckets**, enter a name,
   the endpoint, the bucket and the region, pick the AWS profile, and choose
   **Connect**. Wharf checks the keys and creates the bucket if it does not
   exist. When the server has no profiles yet, the form says what to add and
   where; add them, then choose **Check again**.
3. Open the bucket in the sidebar. Choose items on a drive and **Copy**, then
   open the bucket (or a folder in it) and **Paste**. It works the other way
   too. Each copy runs as a transfer, shown under **Transfers**.

Notes:

- `server.json` keeps each bucket connected by hand in `connected_buckets`
  with the name of its profile, never the keys. A bucket that is both
  connected by hand and in a profile's account shows once. The page shows only profile names. Wharf reads
  the keys each time it connects, so a changed key works without a restart.
- When a profile is removed from the credentials file, the bucket and its
  mirror show an error that names the profile to add back.
- Copy and Paste between a drive and a bucket always copy. **Cut** and
  **Paste** keep the originals too, and Wharf says so.
- A replaced file on a drive goes to the drive's Trash. A replaced object in
  a bucket is overwritten and cannot be restored by Wharf.
- In a bucket you can open, preview, download and copy. Rename, delete, new
  folder, upload, search and folder zips work on drives only for now.

## Mirrors in the web page

A mirror keeps a copy of a shared drive in a connected bucket. One drive goes
to one bucket, and the bucket must be empty the first time.

1. Open the web page as an admin, and connect an empty bucket (see above).
2. Point at a shared drive in the sidebar and choose its **Mirror to a
   bucket** button (top right of the drive), pick the bucket, and choose
   **Start mirror**. Wharf copies every file, then watches the drive and
   copies each change. It also checks the whole drive every few minutes.
3. The drive then shows as `HAVEN (Mirrored - <bucket>)`, and the bucket as
   `<bucket> (Mirror of HAVEN)`. Under the drive, the mirror shows its
   state: **Up to date**, **Copying changes**, **Paused**, **Drive not
   connected**, **Waiting for your OK** or **Stopped by a problem** with the
   reason.

Buttons on a mirror:

- **Check now** (the round arrow) runs a check at once.
- **Pause** and **Resume**, and **Stop the mirror** (the cross). Stopping
  keeps the files on the drive and in the bucket.
- **Allow the deletes** shows when many files left the drive at once. Wharf
  waits for this OK before it removes them from the bucket.
- **Use this drive** shows when a drive at the mirror's place has no Wharf
  mark yet, for example after the drive was formatted.
- **Restore…** shows on the bucket when the drive is gone. Pick an empty shared drive that
  people can change; Wharf copies the bucket to it, and the mirror goes on
  with the new drive.

Notes:

- Files deleted from the drive move to `.wharf-deleted/<date>/` in the
  bucket and are removed from there after 30 days.
- The drive's own Trash (`.wharf-trash`) and Wharf's work files are not
  copied.
- When the drive is unplugged, the mirror waits for it. You can rename the
  drive: Wharf knows it by its `.wharf-drive` id file, not by its name. A
  restore that stops can be started again and goes on where it stopped.
- A bucket that holds a mirror cannot be disconnected, and Paste into it is
  refused: copy to the drive instead.
- Only an admin can start, check, pause, stop or restore a mirror.
- The mirror uses the bucket's AWS profile. Mirror state lives in
  `server-mirrors/` next to `server.json`.

## Apps and security groups

An app keeps its files on one of your network drives with any S3 SDK, as it
would in a cloud bucket. Each app has one **security group**, named after the
app. The group holds the folder of the app, its key, the addresses it may come
from and its limits. The app never sees the files of people, of other apps or
the rest of the drive. Without a key, the S3 port (9000) answers nothing.

To add an app:

1. Open **Settings** as an admin and press **Add a security group…** under
   **Security groups**.
2. Give it the name of the app (3 to 32 small letters, numbers or dashes) and
   choose a drive that Wharf can change and that is not open for people.
   A drive is for people or for apps, not both: drives that are open for
   people are not in the list, and a drive that holds the folder of an app
   cannot be opened for people. If `server.json` and `apps.json` ever name the
   same drive for both, Wharf does not start and names the drive and the
   group.
3. List the addresses that the app may come from, one on each line: an
   address such as `192.168.1.20` or a network such as `10.42.0.0/16` (the pod
   network of K3s). A request from any other address is refused, also with the
   right key, and **Settings** shows the last refused address, so you can add
   it. Without an address, every request is refused.
4. Copy the endpoint, the bucket, the access key and the secret key into the
   app. The secret key is shown only once.

Wharf uses the address that the connection comes from. A proxy header such as
`X-Forwarded-For` does not change it.

**More keys for one app.** A group can have more keys besides its main key,
each with a name. A key can be limited to a folder of the bucket (every key
it uses, lists or copies from must start with that text, such as
`production/`), to reading and listing, or to both. Make them with the command
line (see **The command line**):

```sh
wharf groups add-key tachyon tachyon-staging --prefix staging/ --key-file staging.env
wharf groups add-key terrakube backup --prefix tfstate/one/ --read-only --key-file backup.env
wharf groups remove-key terrakube backup
```

A limited key gets `AccessDenied` for anything outside its folder, a list of
the whole bucket included, and a read-only key for every write. The addresses
and limits of the group apply to all its keys. Removing a key stops it at
once.

The files are in the folder `Apps/<name>` on that drive. The app sees the
folder as one bucket with its own name. Admins see it under **Apps** in
**All files**. In **Settings** an admin can also change the addresses, set the
largest file and the space of an app, give it a new key (the old one stops at
once), or remove the group. Removing a group keeps its files.

In the SDK, set the endpoint, any region, and **path-style** addresses:

```js
const s3 = new S3Client({
  endpoint: 'http://wharf:9000',
  region: 'us-east-1',
  forcePathStyle: true,
  credentials: { accessKeyId: process.env.WHARF_KEY, secretAccessKey: process.env.WHARF_SECRET },
})
await s3.send(new PutObjectCommand({ Bucket: 'photo-app', Key: 'a/b.txt', Body: 'hello' }))
```

```python
s3 = boto3.client("s3", endpoint_url="http://wharf:9000", region_name="us-east-1",
                  config=Config(s3={"addressing_style": "path"}))
```

```sh
aws s3 ls s3://photo-app/ --endpoint-url http://wharf:9000
```

Wharf checks every request with AWS Signature Version 4, also signed links
(up to 7 days) and signed uploads in chunks. The clock of the app and of the
server may differ by at most 15 minutes. It was checked with the AWS CLI, the
AWS SDK for Rust and rclone.

**Keep apps apart from the drive.** Wharf can protect only what goes through
Wharf. An app that can open the network drive itself, because it runs directly
on the server, can read everything on it. Run apps in containers that do not
have the drive. The keys are in `apps.json` next to `server.json`, which only
the user of Wharf can read. Traffic on port 9000 is not encrypted: keep it on
your own network or VPN.

What works: list buckets, list objects (versions 1 and 2, with `/` as the only
delimiter), head, get (with byte ranges), put, copy, delete, delete many,
multipart uploads (also part copies, the list of unfinished uploads and the
list of the parts of one upload), signed links, `x-amz-meta-*` metadata,
and `Content-Type`, `Cache-Control`, `Content-Disposition`, `Content-Encoding`,
`Content-Language` and `Expires`.

How a folder differs from a cloud bucket:

- A delete or an overwrite through S3 is final, as in a cloud bucket. It does
  not go to the Trash.
- A key is a path, so `a/b.txt` and a file `a` cannot both exist; Wharf
  answers `409 XWharfNameInUse`. A key ending in `/` makes a folder. A folder
  goes away with its last object.
- The limits answer `400 EntityTooLarge` and `403 QuotaExceeded`. An app with a
  limit must send `Content-Length`, which SDKs do. A full drive answers
  `507 XWharfDriveFull`.
- While the drive is not connected, Wharf answers `503 ServiceUnavailable`,
  and SDKs try again.
- Unfinished multipart uploads count for the space. They are removed after 7
  days, when the app starts a new one.
- Wharf keeps the metadata and the ETag of an object in an extended attribute
  of the file, or in `.wharf/notes` in the folder of the app when the drive
  has no attributes, such as NFS. A file that is put there in another way has a
  stand-in ETag that ends in `-1`. A mirror does not copy this metadata.
- A mirror of the drive copies the files of apps too, but leaves out names that
  look like temporary or system files, such as `.git`, `node_modules`, names
  that end in `.tmp` or `.part`, and names of exactly 8 hexadecimal letters.
- Writes with a condition (`If-Match`, `If-None-Match`) answer
  `NotImplemented`, and so do ACLs, versions, object lock, bucket settings and
  keys for encryption. Wharf keeps no tags: a tag request gets an empty list.

## The command line

The program `wharf` changes the same settings as the **Settings** page, for
scripts and AI agents. It is in the container image next to `wharf-server`.

```sh
wharf drives share ATLAS
wharf drives close ATLAS
wharf groups create photo-app --drive ATLAS --allow 10.42.0.0/16 --space 50GB --key-file photo-app.env
wharf groups list
wharf groups add-key photo-app reader --prefix public/ --read-only --key-file reader.env
wharf limits --file-size 5GB
wharf network set --header Tailscale-User-Login --from 127.0.0.1
wharf show > settings.json
wharf apply settings.json --keys ./keys
```

- Every command can run twice: the second run changes nothing. `--dry-run`
  shows what would change. `--json` answers in JSON. `wharf --help` lists the
  exit codes.
- The key of a new group goes to the file of `--key-file` (only you can read
  it), as `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_REGION`,
  `AWS_ENDPOINT_URL_S3`, `WHARF_BUCKET` and `WHARF_PREFIX` (the folder of a
  limited key, empty for the main key). Without the option it is shown once.
- `apply` reads a settings file with `drives`, `limits`, `network` and
  `groups`, such as the one `show` prints. It never removes anything, and
  `show` prints no secret.

**Who may change Wharf.** When it starts, Wharf writes its own key into the
file `admin.key` next to `server.json`, which only the user that runs Wharf
can read. The command line sends this key:

```sh
wharf --admin-key-file /config/admin.key groups list
```

So whoever can log in to the computer as that user, or as root, can change
Wharf, and nobody else needs a key. Programs in other containers and pods
cannot read the file. In the container image `WHARF_KEY_FILE` already names
it, so `kubectl exec deploy/wharf -- wharf groups list` works. Without the
key, the command line is an admin only from an address in `admin_from`.

## Principles

1. You control the endpoint, bucket, region, credentials and cost.
2. Files are stored as plain objects, readable by any S3 tool.
3. The drive is the truth: nothing is written to it, and deleted files stay
   in the bucket for 30 days.
4. Folders that can be rebuilt (`.git`, `node_modules`, build output) are
   ignored by default.
5. One Rust server does everything; the browser is the only app.

## Stack

- Rust for the server, the S3 API, the sync core and the S3 client.
- The web page is built with KWYCKR (`web/`) from DuVay web components,
  pinned at a `develop` commit in `web/vendor/duvay.json`.

## Building

```sh
./scripts/gates.sh
```

This needs Rust 1.97 or newer and [cargo-nextest](https://nexte.st). It runs
`cargo fmt`, `cargo clippy`, the tests (`cargo nextest`) and
`cargo doc`. On Windows, `scripts/gates.ps1` runs the same steps.

The web page: `scripts/gates-web.sh` runs its tests and builds it with
KWYCKR (`KWYCKR_BIN` names the `kwyckr` program). It also builds the page the
way the container image does, with the KWYCKR that the `Dockerfile` pins
(`IMAGE_KWYCKR_BIN` names that program). `scripts/web-duvay.sh`
rebuilds the DuVay files from the pinned commit.

`scripts/gates-web.sh` builds in a temporary folder and keeps nothing. To try
the server without a container, let Docker build the page, copy it out, and
start the server with it:

```sh
docker build --target web -t wharf-web .
docker create --name wharf-web wharf-web
mkdir -p web/dist
docker cp wharf-web:/web/dist/web web/dist/web
docker rm wharf-web
cargo run -p wharf-server -- --web web/dist/web --listen 127.0.0.1:8080
```

The server lists the network drives of its machine. To share one, open the page
and sign in with the **computer login** (or come from an address in
`admin_from`), click the drive,
choose **Read only** or **Read and write**, and press **Share this drive**.
It opens at once for the admins.
The **Sharing** button on a shared drive changes the access or stops
sharing; a mirrored drive must have its mirror stopped first.

The shared drives are saved in `server.json` in the Wharf settings folder
(`--config` names another file). You can also edit the file by hand and
restart the server:

```json
{
  "shared_drives": [
    { "path": "/Volumes/Photos", "access": "read-write" }
  ]
}
```

`access` is `read-only` or `read-write`. The server refuses to start when
the file is not valid.

Three more settings choose where the server listens, so it needs no
command-line options:

```json
{
  "listen": "192.168.1.20:8080",
  "s3_listen": "192.168.1.20:9000",
  "hosts": ["files.home"]
}
```

Without them the server listens on 127.0.0.1:8080 and 127.0.0.1:9000, so
only this computer can open it. `--listen` and `--s3-listen` win over the
file, and `--host` adds to `hosts`. The server refuses a public address: use
a loopback, private network or VPN address (in the container image,
`WHARF_IN_CONTAINER=1` also allows `0.0.0.0` and `[::]`). `admin_from` is
described in **Running in a container**; it works the same outside one.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to send a change and which checks
to run. Report a security problem privately, as [SECURITY.md](SECURITY.md)
says. [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) says how we treat each other.

## License

MIT. See [LICENSE](LICENSE).
