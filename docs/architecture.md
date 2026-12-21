# Architecture

## What Wharf does

Wharf is a web server, `wharf-server`. It shows the drives of its computer
in the browser, gives each app its own folder through the S3 API, opens
connected buckets on other S3 services, and mirrors a shared drive to a
connected bucket in one direction only: the drive is the truth, and the
bucket is its mirror. You choose both ends:

- the **drive**: a whole drive listed in the server's `server.json`;
- the **bucket**: an S3-compatible endpoint and a whole bucket, with your own
  credentials, connected in the web page.

One drive and one bucket together are a **mirror** (a **sync pair** in the
code). Each drive has its own bucket, and one server can run many mirrors.
Only the server computer itself can start, change or stop a mirror.

## The right bucket for the right drive

A drive's place changes: renaming a drive turns `/Volumes/Photos` into
`/Volumes/Family`, a second drive with the same name comes back as
`/Volumes/Photos 1`, and `E:` can become `F:`. So Wharf never depends on the
drive's name or place. The name shown in Wharf is the user's own label for
the pair; it is taken from the drive's name once, when the drive is added.

- **Drive id.** Pairing writes `.wharf-drive` to the root of the drive. It
  holds a random id. A drive that already has the file keeps its id.
- **Bucket claim.** Pairing writes an object with the same name and id to the
  root of the bucket. Pairing needs an empty bucket, or a bucket whose claim
  holds this drive's id (the same drive, paired again). A bucket with other
  files, or with another drive's claim, is refused.
- **New bucket.** When the storage service answers that the bucket does not
  exist (HeadBucket 404), **Test Connection** says so and creates nothing.
  **Add** then creates the bucket before it writes the claim: in the
  entered region, with no location setting for `us-east-1` and `auto`. A
  bucket that this account already owns counts as created. A name another
  account owns is refused by the storage service, and its message is shown.
- **Disk id.** Wharf also saves the disk's own id with the pair: the
  volume UUID on macOS, the file system UUID on Linux and the volume serial
  number on Windows. Formatting a disk changes this id. A network share
  usually has none.
- **Before every pass** Wharf looks for the drive id: first at the saved
  place, then beside it (the other folders in `/Volumes` or `/media/<user>`,
  or on Windows every drive letter that is a local, removable or network
  drive; CD drives are skipped, and Windows' "no disk in the drive" message
  is turned off while Wharf looks). When it finds the drive at a new place,
  it saves that place and watches the drive there. When no drive has the id,
  the pair shows "Drive not connected" and checks again every 15 seconds;
  nothing is deleted. When the bucket's claim no longer holds the id, the
  pass stops.
- **A lost id file.** When no drive has the id but a connected disk without
  any `.wharf-drive` has the saved disk id, the pair shows "Check the
  drive". Nothing syncs until the user chooses **Use This Drive**, which
  writes `.wharf-drive` again; the delete guard still asks before large
  deletes.
- Removing a pair keeps `.wharf-drive` on the drive and the claim in the
  bucket, so the same drive can pair with its bucket again.

## Restore to a new drive

When a drive breaks, the user connects a new, empty drive and chooses
**Restore to a New Drive…** for the pair. Wharf then:

1. checks that the new drive is a shared drive people can change, is empty (system files
   such as `.Spotlight-V100` or `System Volume Information` do not count) and
   is not used by another pair, and writes `.wharf-restore` with the pair's
   id to it;
2. copies every object to the new drive, except the deleted area, ignored
   names and names that differ only in case; each file goes to a
   `.wharf-part` file first and is renamed when it is whole. The pair shows
   "Restoring" with the count of copied files;
3. writes a new sync record from the copied files, so the next pass uploads
   nothing;
4. gives the new drive a new id in `.wharf-drive`, writes that id to the
   bucket claim, saves the new place in the pair settings and removes
   `.wharf-restore`. From then on the old drive is never synced again, even
   if it comes back, because its id no longer matches the claim.

The worker for the pair does the restore itself, so no sync pass runs at the
same time. A restore that stops halfway (the app quits, the drive is pulled,
the network drops) can start again on the same drive: `.wharf-restore`
marks it, and files that are already there with the right size are kept.

## Plain objects in the bucket

Each file becomes one ordinary object. Its key is the file's path on the
drive, with `/` between folders: `/Volumes/Photos/2026/beach.jpg` becomes
`2026/beach.jpg`. Any other S3 tool can read these objects.

## The deleted area

A file deleted from the drive is not deleted from the bucket at once. It
moves to `.wharf-deleted/<day>/<path>` (the day is the UTC date, such as
`2026-12-17`), with a copy inside the bucket and then a delete. Each pass
removes the days that are more than 30 days old. An object that appears in
the bucket but is not on the drive moves to the deleted area in the same way.

## Why Wharf keeps a sync record

Wharf needs no database. It does need to remember one small fact per file:
what the file looked like on both sides **the last time they matched**. With
it, Wharf uploads only what changed, and tells a file deleted from the drive
(it is in the record) from a drive that was never synced.

The **sync record** holds one line per file: the path, the drive's size and
modified time, and the object's size and ETag (the object's version tag from
S3). It is one plain text file per sync pair, in the app's own data folder
(never on the drive):

- macOS: `~/Library/Application Support/Wharf/pairs/<pair>/sync-record.jsonl`
- Windows: `%APPDATA%\Wharf\pairs\<pair>\sync-record.jsonl`
- Linux: `~/.local/share/Wharf/pairs/<pair>/sync-record.jsonl`

The pair settings sit beside them in `pairs.json`.

The file is JSON Lines: a header line with the format and version, then one
JSON object per file. Wharf writes a new copy next to it and renames it into
place, so a crash leaves either the old record or the new one, never half of
one. A record from another format version is refused, never guessed at.

If the record is lost, every file looks new on both sides: Wharf compares
them and uploads only the files that differ.

## Sync decisions

For each path, Wharf compares each side with the record and gets one change
per side: **Missing** (absent now and before), **New**, **Unchanged**,
**Edited** or **Removed**. The pair of changes decides the action
(`SyncDecision` in `wharf-core`):

| Drive | Bucket | Action |
|---|---|---|
| Missing | Missing | Nothing |
| Unchanged | Unchanged | Nothing |
| New | New | Compare the content; upload when it differs |
| Removed | Removed | Forget the record line |
| Missing or Removed | anything else | Move the object to the deleted area |
| anything else | | Upload |

So the drive always wins: an edit or a delete made in the bucket is replaced
by the drive's file on the next pass, and nothing is ever written to the
drive except `.wharf-drive`. Timestamps alone never pick a winner. A file
that is on both sides at the first pass is compared by its MD5 when the ETag
is a plain MD5; otherwise it is uploaded again.

## Delete guard

An emptied drive or a wrong drive can look like "every file was deleted". If
one pass would move at least 20 files and at least half of the synced files
to the deleted area, Wharf stops and asks the user to allow it
(`PassOptions::allow_mass_delete`). A drive that is missing altogether stops
the pass with an error, before anything is planned.

## Names that differ only in case

Names that differ only in letter case (`A.txt` and `a.txt`) cannot both live
in one folder on the usual macOS and Windows disks. Wharf syncs neither of
them, and lists them in the pass report so the user can rename one.

## Safe paths

Every path, whether it comes from the disk, from a bucket listing or from the
record, becomes a `RelativePath` before Wharf uses it. A `RelativePath` is
relative, uses `/` between parts, and has no empty, `.` or `..` part, no
backslash and no null character. So a crafted object key such as
`../../.ssh/authorized_keys` can never point outside the drive.

## Layers

Each layer depends only on the layers below it.

| Layer | Where | Language | Job |
|---|---|---|---|
| Core | `crates/wharf-core` | Rust | Safe paths, the sync record, sync decisions. No I/O except the record file. |
| Remote | `crates/wharf-s3` | Rust | Lists, reads, writes and deletes objects on any S3-compatible service. |
| Local | `crates/wharf-local` | Rust | Scans a drive, applies ignore rules, watches for changes. |
| Test server | `crates/wharf-test-server` | Rust | Runs `s3s-fs` as an S3 server on 127.0.0.1 for tests. Never shipped. |
| Service | `crates/wharf-service` | Rust | Pair settings with their AWS profile, drive ids and bucket claims, drive watching, a worker per pair, and each pair's status. |
| Engine | `crates/wharf-engine` | Rust | Runs sync passes: scan, list, decide, upload or move to the deleted area with a limit on parallel work, update the record, empty old days. |
| Archives | `crates/wharf-archives` | Rust | Reads a compressed file as a tree of folders and files (`ReadTree`: list, find, copy a part), without unpacking it to disk. The file list of the last 8 archives stays in memory, until the file's size or date changes; an archive may hold at most 500,000 items. Links, and paths that lead out of the archive, are left out. |
| Disks | `crates/wharf-disks` | Rust | Reads a virtual disk as the same `ReadTree`. Three layers: the image format gives the bytes of the disk (`DiskImage`, `BlockMap`), the partition table gives the parts (GPT, MBR, Apple), and the file system gives the files. Nothing is written, no other file is followed (a disk that needs a parent disk is refused), and a packed block may be at most 64 MB. Links, and volumes that only start or repair a computer, are left out. A volume that cannot be opened shows as a folder that says why. |
| Files | `crates/wharf-files` | Rust | File actions on a shared drive: names, the drive's Trash, safe writes. |
| Accounts | `crates/wharf-accounts` | Rust | Names and admin marks in one JSON file (old files with passwords still load), the wait after wrong passwords and sign-in codes; the shares; the apps and their keys. |
| Volumes | `crates/wharf-volumes` | Rust | Lists the network drives that are mounted on the computer, with their free space. |
| Server | `crates/wharf-server` | Rust (axum) | The web API, the S3 API for apps, connected buckets, copies between drives and buckets, and mirrors (it runs the service in `server-mirrors/`). |
| Web page | `web/` | KWYCKR, DuVay web components | The Finder-style page in the browser. |
| Container | `Dockerfile`, `deploy/k3s/` | Docker, K3s | The image runs `wharf-server` as the user `wharf` (10001) with `WHARF_IN_CONTAINER=1`, which lets it listen on `0.0.0.0`; the build argument `WHARF_VERSION` is the version that the page shows; `deploy/k3s/wharf.yaml` is an example for one node. The build has four stages: KWYCKR at a pinned commit from GitHub, the web page, the server, and a slim runtime. `release.yml` builds amd64 and arm64 on native runners, pushes each by digest, joins them as `ghcr.io/chidelma/wharf:<version>` and `:latest`, and only then makes the GitHub release; `ci.yml` builds and starts both on release pull requests. SIGTERM or Ctrl-C trips a `StopSignal` that stops both listeners. |

AWS credentials are never stored by Wharf. Each connected bucket and each mirror
names an AWS profile, and `AwsFiles` (in `wharf-s3`) reads the server's AWS
credentials and config files (`~/.aws/credentials`, `~/.aws/config`, or
`AWS_SHARED_CREDENTIALS_FILE` and `AWS_CONFIG_FILE`) each time it connects,
through the AWS SDK's profile provider. The page sees profile names only. A
missing profile is an error that names the section to add.

Every profile's buckets show without a connect step (W15). `AccountBuckets`
in `wharf-server` lists them with `RemoteStore::account_buckets` (S3
ListBuckets) at start, every 60 seconds and on `POST /api/buckets/refresh`,
using the profile's `region` and `endpoint_url` from the AWS config file
(`AwsFiles::setting`), else `https://s3.<region>.amazonaws.com`. The list
lives in memory only; `BucketBoard` adds it after the buckets connected by
hand, skips a bucket already connected, and refuses to disconnect one. Each
account bucket's place id is `bucket-aws-<profile as hex>-<bucket>`, so it
stays the same across refreshes and mirrors can use it. W14 replaced the
`secrets.json` of W13 (owner's request, 2026-12-19): apps that use the S3 SDK
already keep their keys there.

Who may change settings: a request with the machine key, a browser whose
address is in `admin_from` in `server.json` (addresses or networks,
`AdminNetwork`), a person from the network who was made an admin, and the
computer login (W33). The server itself is nobody special, so a program on
the server is not an admin. `Caller` checks them in this order: the machine
key, a computer login cookie (`MachineDoor::knows`), the address, then the
name header. Everyone else sees the computer login page (W22, see "Who sees
what" in `docs/web-plan.md`).

The computer login (W33, owner's request, 2026-12-20) replaces the Wharf
accounts. `MachineLogin` knows the one user that runs Wharf and asks the
computer to check a password: PAM through `PamLogin` on macOS (service
`checkpw`) and Linux (service `login`), loaded at run time with `dlopen`, and
`LogonUserW` through `WindowsLogin` on Windows. The name must be that user's.
`MachineDoor` keeps the sign-ins in memory as SHA-256 fingerprints for 12
hours, with the `AttemptLimit` of five tries a minute per address; a restart
signs everyone out. In a container (`WHARF_IN_CONTAINER`) the login is off.
A computer login sees the computer's own disks (`MachineDrives`, from
`VolumeList::read_machine`) as places `computer-<key>`; `Places` gives them
only to a `Visitor::Machine` and refuses every change with
`BrowseError::MachineReadOnly`. The admin view (W37) is a computer login made
from a person's own browser: `Visitor::Machine` keeps the name that the VPN
header gives (`Caller::machine`), so `Places` still finds that person's
vault. The page shows **Admin View** (`AdminViewService.canOpen`: the login is
possible and the visitor is not an admin) and **Leave admin view** (a named
computer login), which deletes the session.

A proxy in front of Wharf can name the person (`people_from`, `PeopleSource`,
W24). The name comes from one header, only from a listed proxy address, and
only when it is there once. `Caller` then finds or makes the account
(`AccountStore::from_network`) and its vault. Wharf talks to no VPN: a header
is what Tailscale Serve, Authelia, authentik and oauth2-proxy have in common.

The vaults are normal folders, `Vaults/<name>`, at the top of each drive that
is open for people (W27). **Shared** is not a folder. `Places` reads the place
id of a request (`mine-<drive>`, `shared-<drive>` or the drive itself for
admins) and gives a `Spot`: the real path, the right (view or edit) and whose
room it counts for. Every file route starts there, so no route has a check of
its own. For the admin places (a drive and **This computer**), `Places` also
refuses any path in a `Vaults` folder of a drive open for people (W36,
`PrivateFolders`, matched without case and also through links), and puts the
same folders in the `Spot`, so the folder listing, search and zip leave them
out. The bucket copy checks each path with `Places::check_open`. A mirror still
copies the vaults; `BucketPrivacy` hides the top folder `Vaults` of a bucket
that a mirror uses, in the bucket listing, file, text and copy routes. Shares are in `shares.json`, per drive and owner. `ShareKeeper` ends
the share of a path before a job puts another item there, and moves it along
with a rename or a move. It works on every drive that Wharf knows, also while
the drive is closed for people. When two names may be
one name on some drives (capital letters, accents), it ends the share: a share
that ends too early is better than a private file that is shared by accident.

`TransferRunner` never writes over an item without a copy in the Trash. It
looks at the target again right before it places the item, and stops with a
clash when something new is there. An item that leaves a shared folder, or
that moves to another drive, is copied, and the original goes to the Trash
where it was. So nothing is lost that somebody adds during a long copy.

`SpaceRule` checks the limits (`SpaceLimits`) before an upload or a copy
starts, and refuses with `413` (file too large) or `507` (no room). For people
only the largest file counts. For apps the space counts too: `SpaceBook` counts
the folder of the app and remembers the total for at most 5 minutes, only in
memory. It holds the room of each running upload, so two uploads at the same
time cannot pass the limit together. After an upload that failed, it counts
again.

Apps (W28) reach only the S3 port. `AppGuard` runs before every S3 route: it
reads the signature (`SignatureClaim`, from the header or from a signed link),
rebuilds the request text (`CanonicalRequest`), finds the app by its access key
(`AppStore`) and checks the HMAC (`SigningKey`) and the time. The `host` header
and every `x-amz-*` header must be signed, so nobody can add a copy source to a
signed link. `CheckedBody` compares the body with its signed hash and
`ChunkCheck` checks each signed chunk before the file takes its name. The
result is an `AppPlace`: the bucket name, the folder `Apps/<name>`, and the
room of the app (`AppRoom`, the same `SpaceRule` as for people). The S3 routes
know nothing else, so no route can reach the rest of the drive. The secret keys
must be readable to check a signature, so `apps.json` holds them as text, in a
file for the user of Wharf only (owner's choice, 2026-12-20). Each app is one
security group (W29, merged into one in W31): `App::admits` checks the address
of the connection against the group's list before the signature is checked,
and `AppBoard` keeps the last refused address of each app in memory. A drive
is for people or for apps, not both (W32): `AppBoard::add` refuses a drive
that is open for people, `ServerState::open_for_people` refuses a drive that
`AppBoard::group_on` names, and `ServerProgram` checks `server.json` against
`apps.json` before it starts.

Limited keys (W35): an `App` may hold `LimitedKey`s, each with a `KeyLimit`
(a prefix and a read-only flag). `AppStore::pass_for` finds the main key or a
limited key and returns an `AppPass` with the secret to check and the limit.
The limit travels in the `AppPlace`: `AppPlace::check_key` refuses an object
key, a list prefix, a copy source or a key in a delete-many request outside
the prefix, and `AppPlace::writable_root`, which every write uses, refuses a
read-only key first. `S3UploadLists` answers `GET ?uploads` and
`GET <key>?uploadId=`, which the storage driver of Zot uses to go on with an
upload, from `MultipartStore::uploads` and `MultipartStore::parts`.

The command line `wharf` (W30, crate `wharf-cli`) talks to the same
`/api/settings/...` routes as the web page. It plans every change first
(`Plan`, `Step`), so a second run changes nothing and `--dry-run` only prints.
`MachineKey` makes `admin.key` next to `server.json` once, with mode 0600, and
keeps only the SHA-256 of the key; `Caller` makes a request with this key in
`Authorization: Bearer` an admin. There are no other admin keys (owner's
decision, 2026-12-20: whoever can use the computer as the user of Wharf may
change Wharf).

A sparse bundle per person was looked at and not used:
only macOS can write one, one damaged part can lose every file of a person,
and it hides nothing from the owner of the server.

`GET /api/recent` (`RecentWalk`) reads only the visitor's own places, never
the drives. It stops after 5 seconds or 200,000 items and gives the 50 newest
files. Nothing is indexed, so there is no database.

## Slices

Slices 6 to 9, 16 to 18 and 20 to 22 below built the native apps (macOS,
Windows, Linux), their packages and their updater. W12 removed them on
2026-12-19 (the owner's decision); the web page replaces them, and git
history keeps the old code.

The web app has its own plan and slices (W1 to W12) in
[web-plan.md](web-plan.md).


0. Rust workspace, `wharf-core` (safe paths, sync decisions, sync record
   file), and the gates. (Done.)
1. Remote: `wharf-s3` lists a prefix, uploads, downloads and deletes, tested
   against a local S3-compatible server. (Done. `RemoteStore` uses the
   official AWS SDK with path-style addressing and checksums only when the
   service requires them, which most S3-compatible services need. Files over
   64 MiB upload in parts of at least 16 MiB, never more than 10,000 parts; a
   failed multipart upload is aborted. A listing that gives no ETag is
   completed with a HEAD request per object. Keys that are not safe relative
   paths, such as folder markers, are skipped and named in the listing. The
   tests run `s3s-fs` as an S3 server on 127.0.0.1.)
2. Local: `wharf-local` scans a folder or volume into `LocalFile` values, with
   default ignore rules (`.git`, `node_modules`, build folders, system files).
   (Done. `LocalRoot` scans without following links, and names every entry it
   skips with a reason: a link, a special file, a name that is not Unicode, a
   name that is not a safe path, or a folder it could not read. Empty folders
   are not synced. `IgnoreRules` ignores names such as `.git`, `node_modules`,
   `.DS_Store`, `Thumbs.db` and `System Volume Information`, Office and
   LibreOffice lock files (`~$`, `.~lock.`), macOS `._` files, and Wharf's own
   unfinished downloads (`.wharf-part`). `stat` reads one file again before
   the engine acts on it.)
3. Engine: one full sync pass for one pair, with conflict copies, a limit on
   parallel transfers, and the record saved as work completes. Content
   comparison for the first sync. (Done. `SyncPass::run` scans, lists, loads
   the record, plans one step per path (`PassPlan`), checks the delete guard,
   then runs transfers four at a time and local deletes last. Before each
   action it reads the file or object again and skips it if it changed since
   the scan; the next pass picks it up. Downloads go to a `.wharf-part` file
   that is renamed into place only if the local file is still as expected.
   The record is saved every 200 steps and at the end.)
4. Watching: file system events start a pass; a full scan on a timer catches
   missed events. (Done, in `wharf-service`. Each pair has its own worker
   task. A change in the folder starts a pass once the folder has been quiet
   for 2 seconds; a pass also runs every 5 minutes (the pair's
   `check_minutes`) to see changes made in the bucket, and when the user asks.
   Read-only events and `.wharf-part` files are not changes. If the folder
   cannot be watched, the pair says so and relies on the timer.)
5. Credentials and pair settings, stored per system. (Done, in
   `wharf-service`. `SyncService` adds a pair only after it reached the
   bucket, refuses a folder that is missing or inside, or around, another
   synced folder or Wharf's data folder, and keeps each pair's status: Starting,
   Syncing, Idle, Paused, Needs approval (the delete guard) or Failed. Settings
   are `pairs.json` in the data folder, written in one rename; secret keys are
   in the system's secret store under the service name `Wharf` (keyring 3:
   Keychain, Credential Manager, Secret Service), never in a file. Pause,
   resume, "sync now" and "allow the deletes" are commands to the pair's
   worker.)
6. macOS app (UniFFI bridge, SwiftUI). (Done. `wharf-ffi` is the one bridge
   for every app: `WharfBridge` opens the service in the system's data
   folder (`dirs::data_dir()/Wharf`) with the system secret store, and gives
   each pair as a `PairView` with its headline and detail text already
   written in plain English (`StatusText`), plus one overall state for the
   menu bar or tray. `FormCheck` checks the "add a folder" form the same way
   on every system. Reads take a shared lock, so the status keeps updating
   while a slow connection check runs. The macOS app in `apps/macos`
   (XcodeGen, `scripts/gates-macos.sh`) is a menu bar app: the menu shows the
   overall state, each folder with its state and last sync, conflict copies
   and problems, and a menu per folder (sync now, pause or resume, allow the
   deletes, show in Finder, remove with a confirmation). "Add Folder" opens a
   window that checks the form, can test the connection, and adds the
   folder; slow calls run off the main thread. Open at Login uses
   `SMAppService`.)
7. Linux app (GTK 4). (Done. `crates/wharf-gtk`, binary `wharf`, built
   only on Linux: a window with the same list and per-folder menu, an "Add a
   Folder" dialog, a tray icon through StatusNotifierItem (`ksni`) with Open,
   Sync All and Quit, and Open at Login through an autostart desktop file.
   Without a tray, closing the window quits Wharf. Replaced by an Avalonia
   app in slice 20.)
8. Windows app (WinUI 3). (Done. `apps/windows`: `WharfBridge` holds the C#
   bindings made by `uniffi-bindgen-cs` (`scripts/windows-bridge.ps1`),
   `WharfKit` the tested model (`SyncModel`, `StateLook`), and `Wharf` the
   WinUI 3 app: a window with the same list and per-folder menu, an "Add a
   Folder" dialog with a folder picker and a connection test, and a
   notification area icon (H.NotifyIcon) whose colour shows the overall
   state. Closing the window hides it; Quit stops the sync service first.
   Open at Sign-in uses the user's Run key. Gates: `scripts/gates-windows.ps1`
   in the Windows lane.)
9. Packaging and release CI. (Done. `scripts/package-macos.sh` builds a
   universal (Apple silicon and Intel) app and an installer package,
   `scripts/package-linux.sh` a `.deb` and a `.tar.gz` with a desktop file and
   icon, and `scripts/package-windows.ps1` a self-contained `.zip` for x64 or
   ARM64. The version comes from the newest `## [YY.MM.WW.DD] - YYYY-MM-DD`
   heading in `CHANGELOG.md` (`scripts/release-changelog.mjs`).
   `.github/workflows/ci.yml` runs every gate and package on GitHub's
   machines for release pull requests; `release.yml` builds the packages on
   `main` and publishes a GitHub release with `SHA256SUMS.txt` when the
   changelog names a version that has no tag yet. The packages are not
   signed: signing needs an Apple Developer ID and a Windows code-signing
   certificate, which the owner must provide.)

Later: files that stay in the bucket until opened (File Provider on macOS,
Cloud Files on Windows), client-side encryption, Android and iOS.

10. External drives only. (Done. A pair is one external drive and one whole
    bucket: there is no folder inside the bucket, and a bucket can belong to
    only one drive. `ExternalDrives` in `wharf-service` refuses anything that
    is not a mounted volume in the system's drive place (`/Volumes/<name>` on
    macOS, `/media`, `/run/media` or `/mnt` on Linux, a drive root other than
    the system drive on Windows); the apps list only local, writable,
    external drives (`DriveList` on macOS and Windows, the GIO volume monitor
    on Linux). Adding a pair writes `.wharf-drive` with the pair's id to the
    drive. Before each pass the worker checks that file: when the drive is
    unplugged, or another drive sits at the same place, the pair shows "Drive
    not connected" and checks again every 15 seconds instead of syncing an
    empty folder. The owner decided on 2026-12-17 that Wharf becomes a
    one-way mirror from the drive to the bucket; the next slices replace the
    two-way engine.)
11. One-way mirror. (Done. The drive is the truth: new and changed files
    upload, and the bucket's own edits are replaced. A file deleted on the
    drive moves to `.wharf-deleted/<day>/` in the bucket and is removed from
    there after 30 days (`TrashBin`, `CalendarDay`); large deletes still wait
    for approval. Pairing writes a random drive id to `.wharf-drive` and the
    same id to a claim object in the bucket (`BucketClaim`); it needs an empty
    bucket or this drive's own claim. Each pass finds the drive by its id
    (`DriveFinder`) and checks the claim first. The download, conflict and
    delete-on-the-drive code is gone.)
12. Browser sign-in for Amazon S3. (Not now: the owner chose on 2026-12-17 to
    keep access keys for every provider. The AWS browser sign-in ends after
    at most 12 hours unless the account raises its "Sign-in duration", which
    does not suit a program that syncs all day.)

13. Restore to a new drive. (Done. `RestorePass` and `RestoreStep` in
    `wharf-engine`; `EmptyDrive`, `RestoreMark`, `PairBook` and the
    `Restore` command of the pair worker in `wharf-service`;
    `restore_pair` in the bridge; a "Restore to a New Drive…" item and dialog
    in all three apps, with the drive list shared with "Add Drive" in each
    app.)

14. Drive care. (Done. Network shares can be paired. On Windows the drive
    search reads only local, removable and network drive letters and turns
    off the "no disk" message (`DriveLetters`, `QuietErrors`). The disk id
    (`VolumeId`) is saved with each pair, and a disk that lost its
    `.wharf-drive` shows "Check the drive" with a **Use This Drive** item.
    More short-lived files are ignored: browser downloads in progress
    (`.crdownload`, `.download`, `.part`, `.partial`, `.opdownload`), `.tmp`,
    `.temp` and `.~tmp` files in any letter case, LibreOffice `.~` files,
    Excel's temporary files (eight letters and digits, 0-9 and A-F, with at
    least one letter and no extension), Google Drive's temporary folders,
    and on Windows files marked temporary or system and hidden system
    folders. These ideas came from reading Proton Drive's Windows sync
    engine; no code was copied.)
15. Recent activity. (Done. Each sync pass keeps its last 50 file changes
    (`FileChange`: uploaded, copied to the drive, moved to the deleted area,
    or failed). The service keeps the newest 50 per pair in memory, with the
    time of the pass (`Activity`), and the bridge gives them newest first
    (`recent_activity`, `ActivityView`). Each app has a **Recent
    Activity…** item in the drive's menu. The list is not saved: it starts
    empty after a restart.)
16. App icon. (Done. The owner chose logo concept 2d, "Rising Steps": a
    drive at the bottom with chevrons climbing to a bucket at the top. The
    sources are `packaging/icons/wharf.svg` (full color) and
    `wharf-mono.svg` (one color). The macOS app icon set, the menu bar
    template image, the Windows `.ico` files and the Linux icon are made from
    them. The macOS menu bar draws the logo and adds a small SF Symbol for
    syncing, paused, waiting for the drive and needs attention
    (`MenuBarImage`, `StatusSymbol.badge`). The Windows tray shows the logo
    with a dot in the tone's color (`AppIcons`). The Linux tray keeps the
    theme's status icons, because a custom icon name only works once the
    package is installed.)
17. Interface polish from Swarx. (Done. The owner asked to use Swarx as the
    UI/UX reference. The Windows window is sized for the display's scaling
    (`Utils/WindowDpi`). Windows and GTK keep one row per drive and update it
    in place, so a sync no longer closes an open row menu or moves screen
    reader focus; the list is rebuilt only when drives are added, removed or
    reordered. Only the status icon is colored; the headline uses the
    normal text color. The row's action button is named "Actions for
    <drive>". Cmd+Q quits on macOS and Ctrl+Q on Linux. The macOS menu bar
    checks every 2 seconds while a drive syncs and every 10 seconds
    otherwise, with a wake tolerance. macOS has a Settings window with Open
    at Login.)
18. Pop-up windows. (Done. On Windows the window has no title bar, stays on
    top, is left out of Alt+Tab and opens in the corner next to the taskbar
    (bottom right, or the taskbar's corner when it is at the top or left).
    A tray click opens or closes it; it hides when another app comes to the
    front. Menus, drop-down lists and dialogs belong to the Wharf process,
    so they keep it open. A tray click that hides it is not undone by the
    same click: a 400 ms wait (`ReopenGuard`) stops it from opening again
    at once. On GTK a tray click opens or closes the window, and it hides
    when no Wharf window is active 150 ms after a focus change, so its own
    dialogs keep it open. GTK 4 cannot place or raise a window, so the
    desktop chooses where it opens. Without a tray icon both stay normal
    windows. Shared spacing and card values, and one string table, come
    later.)
19. Create a missing bucket. (Done. Adding a drive creates the named bucket
    when the storage service says it does not exist, then claims it.
    **Test Connection** only reports that it will be created.)
20. Linux app in Avalonia. (Done. The owner chose OrchardScreen's stack:
    the GTK app (`crates/wharf-gtk`) is replaced by an Avalonia 12 app in
    C# (`apps/linux`, Fluent theme), so Windows and Linux share one C# code
    base. `WharfBridge` and `WharfKit` moved to `apps/shared`; both apps
    use the same `SyncModel`, `WharfText` string table, `ReopenGuard`,
    `CrashLog` and row comparer. Linux-only pieces that need no interface,
    the drive list from `/proc/self/mountinfo` (`LinuxDriveList`), the
    tray host check over D-Bus (`TrayHost`) and Open at Login
    (`AutostartEntry`), live in `WharfKit` with tests. The tray uses
    Avalonia's StatusNotifierItem icon: the logo with a dot in the tone's color;
    without a tray host the window stays open and closing it quits. A
    second start shows the running window (`SingleInstance`, a socket in
    `$XDG_RUNTIME_DIR`). `scripts/linux-bridge.sh` makes the bindings and
    `libwharf_ffi.so`, `scripts/gates-linux.sh` checks the C# code, and
    `scripts/package-linux.sh` publishes a self-contained app into
    `/usr/lib/wharf`. The Linux CI image has .NET 10. The macOS app and the
    Rust core do not change.)
21. Update core. (Done. The owner asked for an Update button that installs
    the newest version. Owner decisions: check at start and once a day,
    install only when the user clicks, and trust a download when it matches
    the release's `SHA256SUMS.txt` (no separate signing key).
    `crates/wharf-update` reads
    `https://api.github.com/repos/Chidelma/WHARF/releases/latest`, compares
    the tag (`vYY.MM.WW.DD[-N]`, or `vYY.WW.DD[-N]` before 2026-12-21) with the running version, and offers the asset
    whose name ends with the app's suffix (`macos-universal.pkg`,
    `win-<arch>.zip`, `linux-<arch>.deb` or `.tar.gz`). A missing release
    means up to date; a development build (`0.1.0`) is older than any
    release. Every request and redirect must go to `api.github.com`,
    `github.com`, `objects.githubusercontent.com` or
    `release-assets.githubusercontent.com` over HTTPS; a download is capped
    at 1 GiB, written as `.part`, hashed while it is written, and deleted
    when the hash does not match. The bridge's `WharfUpdater` gives the
    apps `check()` and `download()`; the running version comes from
    `WHARF_VERSION` at build time. Files go to the system cache folder
    (`Wharf/updates`), which is emptied before each download.)
22. Update button. (Done. Each app checks at start and then once a day,
    shows "Update to vX" as a button in its window and as a menu item in
    its tray or menu bar menu, and installs only on click. A click with no
    update offered checks now and says "Wharf is up to date". macOS opens
    the downloaded package in Installer and quits (the Settings window shows
    the running version and a **Check for Updates** button). Windows unpacks
    the zip into a new folder next to the running copy, starts the new copy
    with `--after <pid>` and quits; the new copy waits for the old one to
    exit before it opens the sync record, and points the login item at
    itself. Linux installs a `.deb` with `pkexec apt-get install` when it
    runs from `/usr/lib/wharf`, else unpacks the `.tar.gz` the same way as
    Windows. The update steps, the daily timer, the folder installer and the
    `--after` wait are in the shared `WharfKit` (C#) and the macOS
    `WharfKit` (Swift), with tests. The button has nothing to offer until
    the first release is published.)

## Open questions

- The same accented name can be stored in two Unicode forms (composed and
  decomposed). Keys are kept exactly as the disk gives them for now.
- A large file uploaded in parts has an ETag that is not an MD5, so after a
  lost record it is uploaded again. Storing a SHA-256 in the object's
  metadata at upload would avoid that.
- A restore does not check first that the new drive has room for the whole
  bucket; a full drive shows up as failed files.
- A file that Windows marks as temporary or system after it was uploaded is
  moved to the deleted area, because the bucket side cannot see that mark.
- Signing the container image, and the first release (both need the owner's
  yes).
