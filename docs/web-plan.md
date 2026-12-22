# Wharf on the web

Wharf is becoming a web app: a file manager in the browser, like Finder on
macOS and File Explorer on Windows, for the drives of the machine it runs on.
The same drives are also reachable through the S3 API, so apps can use any S3
SDK. It takes ideas from File Browser (a web file manager) and RustFS (an S3
server); it copies no code from either.

## Owner decisions (2026-12-18)

- "this web app is going to have S3 Capabilties and show all drive/volumes
  (internal, external and network) on were the web app backend is running";
  "it will also have S3 Buckets you can connect to too".
- The UI uses DuVay web components from DuVay's `develop` branch, and
  KWYCKR's `develop` branch builds the pages.
- "No databases as the the volumes/drive is what we're representing".
- "just write the backend in Rust, the buckets and the drive are 1:1. we're
  not going to be using folders in the drives/volumes as buckets." The
  backend is a standalone Rust server (KYCKR's 12 MiB request and 16 MiB
  answer limits do not fit a file server).
- "people on my network, so a sign-in page is not required. it will be
  behind the VPN -- only accessible by them". (Changed on 2026-12-19: "all
  other users should have their own vault ... and should not see anything
  else".)
- "the user will not know the drive/volumes are S3 buckets, but only through
  the S3 SDK. the users should be able to drag'n'drop while apps should be
  able to use the S3 SDK to interact with it."
- "the mirror feature will come later within the app". Until the web app
  replaces them, the native apps and the mirror stay on `develop`.

## Words

- **Drive**: a network share (NFS, SMB) that is mounted on the server. Until
  W26 also the internal and external disks of the server machine. Admins see
  drives; other people see My files and Shared.
- **Shared drive**: a drive the server's config lets people reach. Nothing
  else is visible.
- **Bucket**: the S3 name of one shared drive. A bucket is the whole drive,
  and an object key is a file's path on the drive. Only S3 clients see
  buckets; the web pages never say "bucket" for a drive.
- **Connected bucket**: a bucket on another S3 service that people add in
  the web app. The pages show it as a place in the sidebar, next to the
  drives.

## Shape

One program, `wharf-server` (Rust, axum on tokio), with two ports:

| Port | Serves |
|---|---|
| Web (default 8080) | The KWYCKR web build (static files), the JSON API under `/api/`, and live updates as server-sent events under `/api/events`. |
| S3 (default 9000) | The S3 API, path style (`/<bucket>/<key>`): one bucket per shared drive. |

It reuses the Rust core: the drive lists of each system, the drive id file
`.wharf-drive` (so a renamed drive keeps its bucket), the S3 client, Test
Connection and bucket creation.

## Where state lives (no database)

| State | Where |
|---|---|
| Shared drives (read-only or read-write), bucket names, connected buckets, ports, allowed host names | `server.json` in the Wharf settings folder (`--config` names another file). |
| Keys of connected buckets and mirrors | Not stored by Wharf: the server's AWS credentials file; `server.json` keeps only the profile name (owner's request in W14, 2026-12-19). |
| Names, password hashes, sessions | `accounts.json` next to `server.json`, mode 0600. |
| Drive identity | `.wharf-drive` at the drive's root (as today). |
| S3 ETag and user metadata | Extended attributes of the file; the content type comes from the extension. |
| Unfinished multipart uploads | `.wharf/multipart/` on the same drive, so the last step is a rename. |
| Trash (web deletes) | `.wharf-trash/` at the drive's root with a JSON Lines list; kept 30 days. |
| Activity and audit log | JSON Lines files. |
| Thumbnails | A cache folder that can be rebuilt. |
| Search | A live walk of the folder tree with limits; results stream as found. |

## Who sees what

Three kinds of visitor (`Visitor` in `wharf-server`):

| Visitor | How | Sees |
|---|---|---|
| Admin | An address in `admin_from`, a person made an admin, or the machine key | Every drive and bucket, and the settings |
| Computer login | Signed in on `/signin` with the login of the account that runs Wharf | What an admin sees, and **This computer** for reading |
| Person | Named by the network's proxy (`people_from`) | The open drives; on each, My files (their own vault) and Shared (what others share with them) |
| Nobody | Anyone else, also the server itself | The computer login page |

`VisitorGuard` finds the visitor before each request, and `AccessRule` refuses
every API path that has no rule for that visitor. The S3 port serves admins by
address only. People and admin marks are in `accounts.json` (no database).
The computer login is an `HttpOnly`, `SameSite=Lax` cookie whose hash is kept
in memory only.

KWYCKR's page calls send no cookies, and it has no setting for that. So
`SignedInCalls.js` sends the cookie with calls to this server's own `/api/`
and with no other call. Remove the script when KWYCKR has the setting.

## Security

The VPN keeps strangers out and names the people, and the vaults keep people apart. The server also protects against mistakes and against
harmful web pages in a VPN user's browser:

- It listens only on loopback, private (RFC 1918, ULA) or VPN (CGNAT
  `100.64.0.0/10`) addresses and refuses to start on a public address.
- It answers only `Host` names from its allowed list (stops DNS rebinding).
- It refuses any request whose `Origin` is not its own, and sends no CORS
  headers, so another site cannot make the browser act on the files.
- Every path stays inside its drive: no `..`, no links that lead out of the
  drive, no device files.
- It runs as a normal user, never root or SYSTEM.
- S3 requests may be unsigned (`aws --no-sign-request`, rclone anonymous);
  a shared access key can be required later in the config.

## The interface

Finder and File Explorer together, built from DuVay components:

- Sidebar: My files, Shared, Recent and Trash, and the storage. With
  more than one open drive, each drive is a heading with its own My files and
  Shared. Admins choose the drive in a list instead, and also see All files and
  Buckets.
- Toolbar: back, forward, path bar (breadcrumbs; click to type a path), one
  View menu (every Finder and File Explorer view), search, new folder, upload.
- Main area: virtual table (list), icon grid, columns (split panels), tabs.
- Details panel: preview, size, dates, kind.
- Status bar: item count, selection, free space.
- Right-click menus, drag and drop (in the page and from the desktop),
  cut/copy/paste (Cmd or Ctrl with X, C, V), Enter to open, F2 to rename,
  Space for preview, Delete (or Cmd+Backspace) to trash, Option or Alt while
  dropping to copy,
  Replace / Keep Both / Skip on name clashes, a Transfers panel with progress
  and Cancel.
- Each page imports only the DuVay components it uses, to stay inside
  KWYCKR's script budget (200 KB per route).

## Slices

| Slice | Done when |
|---|---|
| W1 Skeleton | `wharf-server` serves the empty layout (DuVay and KWYCKR pinned at `develop` commits) with the host, origin and address checks; tests pass on macOS, Linux and Windows. |
| W2 Drives | The sidebar lists the server's drives with kind and free space; shared drives and their bucket names come from the config. |
| W3 Browse | List and icon views, path bar, back and forward, details panel, live refresh. |
| W4 File actions | New folder, rename, move, copy, trash and restore, drag and drop, clashes, progress and cancel. |
| W5 Views | Every Finder and File Explorer view: icons in four sizes, list, details, columns, gallery, tiles and content; sort and group by name, date, kind and size; show or hide hidden files; a details pane. The toolbar uses icon buttons. |
| W6 Preview | Preview in the browser: images, video, audio, PDF and text, as a Quick Look window (Space), in a preview pane and in the gallery and column views; thumbnails for icons. |
| W7 Transfers | Resumable uploads (also dropped from the desktop), range downloads, folder as zip, Transfers panel. |

W7 notes: KWYCKR's `Files.upload` sends a whole file in one request with no
progress events, and `Files.read` reads at most 32 KB a call. So the page
sends each file once, with its SHA-256 hash; the server streams it to a
hidden `.<key>.wharf-upload` file, shows progress as a transfer, skips the
bytes it already holds when the page sends again after a broken connection,
and checks the hash before the file takes its name. The bytes travel again
on a resend; only the disk writes resume. KWYCKR stops one upload after 15
minutes, so a very large file on a slow link may not finish. A dropped
folder fails in the page with a clear message, because KWYCKR gives the
page files only.
| W8 Search | Name search in a folder tree with filters, streamed results. |
| W9 S3 read | ListBuckets, ListObjectsV2, HeadObject, GetObject with ranges. Done: also ListObjects (version 1), HeadBucket and GetBucketLocation; only `/` as delimiter; the ETag is a hash of size and change time with a `-1` ending, so no tool takes it for an MD5. |
| W10 S3 write | PutObject (also aws-chunked), DeleteObject(s), CopyObject, multipart; tested with the AWS CLI and rclone. Done: deletes and overwrites go to the Trash; signatures are not checked, so any SDK keys work; metadata in extended attributes (on a Mac only APFS and HFS+, to avoid `._` files). |
| W11 Connected buckets | Add, browse and copy between a drive and a connected bucket. Done: connect and disconnect only from the server computer; the secret key in the system's secret store; copy and paste in both directions with clash choices; buckets are read-only otherwise; tested against rclone's S3 server. |
| W12 Mirror | Drive to connected bucket mirror in the web app; then the native apps are removed. Done in the web app: start, live state, Check now, pause, stop, allow deletes, use this drive, restore; tested against rclone's S3 server. The native apps, their bridge, updater, packages and CI jobs are removed (the owner's yes, 2026-12-19). |
| W13 Polish and packaging | Right-click menus, tabs, accessibility, small screens; one package per system that installs a service; first release with the owner's yes. Done: right-click menus (also Shift+F10 and the Menu key), tabs with their own history, keyboard focus in dialogs, a phone layout (one pane at a time, bottom-sheet menus, 44-pixel touch targets), a button that hides the sidebar; secret keys in a protected `secrets.json` (owner's choice, 2026-12-19); `listen`, `s3_listen` and `hosts` in `server.json`; packages that start the server at boot under its own account (owner's choice): `.deb` with systemd, Windows zip with `install.ps1` and the service `Wharf` (`--service`), macOS `.pkg` with a LaunchDaemon; the Linux and Windows packages are installed, run, stopped and removed in the lanes. Left: signing the packages and the first release, both need the owner's yes. |
| W14 Server ready | AWS profiles instead of stored keys, a clear answer when an unshared drive is clicked, a container image instead of packages, resizable columns. Done: buckets and mirrors name an AWS profile from the server's `~/.aws/credentials` (the form lists profiles and explains what to add when there are none); clicking an unshared drive shows how to share it in `server.json`; the `.deb`, Windows zip and `.pkg` replaced by a `Dockerfile` and a K3s example; `admin_from` in `server.json` names the addresses that may change settings (owner's choice); every column of the list and search tables, the column view and the sidebar can be resized with the mouse, touch or arrow keys (double-click resets). Left: the first release, with the owner's yes. |
| W15 Account buckets | Show every bucket of every AWS profile without a connect step (owner's choice "Show all automatically", 2026-12-19). Done: the server lists each profile's buckets at start, every minute and on **Check again** (`POST /api/buckets/refresh`), with the profile's `region` and `endpoint_url`; these buckets open, copy and mirror like connected ones but cannot be disconnected; a bucket connected by hand wins over the same bucket from a profile; a profile that fails is shown with the reason. |
| W16 Sidebar by kind | Sidebar sections Internal, External, Network and Buckets; no Mirrors section, the mirror shows on its drive and bucket (owner's request, 2026-12-19). Done: drives grouped by kind (empty kinds hidden); a mirrored drive reads `HAVEN (Mirrored - <bucket>)` with the mirror state and its buttons under it; the bucket reads `<bucket> (Mirror of HAVEN)` and carries **Restore…** when the drive is gone; **Mirror to a bucket** on each shared drive without a mirror starts one.; the empty Favorites section is removed (owner's request, 2026-12-19) |
| W17 Full right-click menu | Every option in the right-click menu, with the ones that do not apply greyed out (owner's request, 2026-12-19). Done: one menu for items and the empty area; Paste on a file pastes into the current folder, on a folder into that folder; the arrow keys and the first focus skip greyed-out options; the menu stays inside the window and scrolls when the window is very short. |
| W19 Share this drive | Share a drive from the page without a restart (owner's request, 2026-12-19). Done: `POST /api/drives/{id}/share` with `access` shares a listed drive or changes its access, and `DELETE` stops sharing (refused while a mirror uses the drive); both only from the server itself or `admin_from`; the change is saved in `server.json` first and keeps entries added to the file by hand; the bucket name is made from the drive name; internal disks show a warning. |
| W20 Compressed files | A compressed file opens like a folder (owner's request, 2026-12-19). Done: a path may go through an archive file (`Docs/photos.zip/2024/a.jpg`) for items, file (with ranges), text, zip and copying out (`CopySource`); everything that changes files is refused inside; a real folder named `x.zip` stays a folder; an archive inside an archive only downloads; S3 apps still see the archive as one file. |
| W21 Virtual disks | Disk images and sparse bundles open like folders, read only (owner's request, 2026-12-19). Done: 12 image endings (dmg, iso, img, raw, cdr, sparseimage, sparsebundle, qcow2, vmdk, vdi, vhd, vhdx) with APFS, HFS+, NTFS, FAT, exFAT, ext4, ISO and UDF; several volumes show as folders; locked disks say so; a path that leads into the parts of a sparse bundle is refused for every change, and a whole bundle still copies, moves, renames and downloads as it is stored; search does not look inside. Not supported: disks that need a second file, old ADC-packed dmg files, ASIF, XFS, Btrfs, ZFS and LVM. |
| W22 Accounts and vaults | The server itself and `admin_from` stay admin. Everyone else signs in with a name and a password of their own, on any device and any network; the first visit makes the account and its vault, one folder that is all they can see, without the sidebar (owner's request and "Vault made by itself", 2026-12-19). Done: crate `wharf-accounts` (Argon2id, sessions of 30 days, a wait after five wrong passwords); `vaults_folder` in `server.json`; pages `/signin` and `/account`; a person's jobs are their own; nothing about drives, buckets or mirrors reaches a person's page; a request through a proxy is never an admin. |
| W23 Settings | A Settings view for the admin: where the vaults live, the people, the shared drives and buckets (owner's request, 2026-12-19). Done: page `/settings` with the vaults and the people; API `/api/settings`, admins only; the vaults move only when every vault is already in the new place. Sharing a drive stays on the main page, next to its warnings. The shared types of the page are TypeScript, so they add no bytes to the scripts. |
| W24 People from the network, My files and Shared | A person on the network visits for the first time and their folder is there; a folder for personal items and one for shared items, kept at the top of a drive but shown like drives; a sidebar like Google Drive, OneDrive, Dropbox and iCloud (owner's requests, 2026-12-19 and 2026-12-20). Done: `people_from` in `server.json` (a header from a listed proxy, any VPN or sign-in service); **Settings** makes `Vaults` and `Shared` on the chosen drive; copy and move between two places; the sidebar has New, My files, Shared, Recent, Trash and the storage, and admins keep the drives and buckets below; `/api/recent`. Later, if asked for: a storage limit per person, sharing with chosen people, starred files, and opening a vault as a network drive. |
| W25 My files for admins | An admin on the server itself also has **My files** (owner's choice, 2026-12-20). Done: the rights come from the address and the name from the sign-in; **My files · Sign in** in the sidebar and the round person button open the sign-in page, which has a way back to the drives; the name gets no admin rights on other devices. Also (owner's requests, 2026-12-20): the **Almost full** mark is below the storage bar, and every icon button shows a pop-up with its name (`HintService`, one pop-up for the whole page; `PopupService` since W27). |
| W26 Network drives only | Remove the internal and external drives; only network drives and buckets stay (owner's request, 2026-12-20: "this app is suppose to be like a clone of Cloud Storage providers, where user go to their address ... they can store their files without connecting to the network drive (everything is already configured)"). Done: the server lists network mounts only, on every system; `NetworkFolders` checks each drive, vault and Shared folder when it is opened, for the page and for S3 apps; a disk of the server named in `server.json` stays closed and is named at start; the sidebar has **Network** and **Buckets**; the Docker and K3s examples use an NFS share. |
| W27 Drives for everyone, sharing with rights, limits | One list of network drives for all people, with My files and Shared on each; every shared item has its own rights; a limit so that no person can fill a drive (owner's request, 2026-12-20). Done: `people` in `server.json` (open drives and limits) and in **Settings**; `Places` turns each place and path into one `Spot` with the right, so every route has the same check; `shares.json` keeps who shares what (`ShareBook`), and `ShareKeeper` moves or ends a share together with its file; view and edit for everyone or for chosen people; the space of a person is counted on the vault, with its Trash; **Empty the Trash**; **All files** for admins. The common `Shared` folder of W24 is gone: its files stay on the drive, and admins find them in All files. Later, if asked for: links for people without an account, starred files, and opening a vault as a network drive. |
| W28 Apps | Apps on the same server get their own folders, and use an S3 SDK (owner's request, 2026-12-20). One place for people and apps, in place of File Browser and RustFS: for example one drive for people and one for apps. Done: **Apps** in **Settings** (add, limits, new key, remove); `Apps/<name>` as one bucket per app; every S3 request needs a signature (Signature Version 4, signed links, signed chunks); the `bucket` name of a shared drive is gone; content headers and metadata are kept, also on NFS; the server itself is an admin only until there is an admin account; tested with the AWS CLI, the AWS SDK for Rust and rclone. Later, if asked for: writes with a condition, keys that can only read, and more than one key per app. |
| W29 Security groups | The addresses that an app may come from, as in AWS security groups (owner's request, 2026-12-20). Done: a request from another address is refused before the signature is checked, also with the right key; **Settings** shows the last refused address. |
| W30 Command line | AI agents change the settings through a command line (owner's request, 2026-12-20). Done: `wharf` with drives, people, limits, network, groups, show and apply; every command can run twice and has `--dry-run` and `--json`; key files with mode 0600; the network setting changes while Wharf runs and shows the headers of the last visit. |
| W31 One security group per app | Owner's request, 2026-12-20: "remove the Space per person on each drive"; "Security Groups was suppose to replace Apps"; "if the AI has access to the machine the app its on then it should have access to the app itself". Done: people have only the largest file as a limit; **Apps** and **Security groups** are one card, one group per app with its name, drive, addresses, key and limits; admin keys are gone, and Wharf writes its own key into `admin.key` (mode 0600) next to `server.json`. Old `apps.json` files with `groups` and old `server.json` files with `person_bytes` still open. |
| W32 One use per drive | Owner's request, 2026-12-20: "a drive/volume cannot be used for both users and apps, only one". Done: a security group cannot be made on a drive that is open for people (409), a drive with an app folder cannot be opened for people (409), drives open for people are not offered for apps, **Settings** names the group on such a drive, `wharf apply` refuses a file that names one drive for both before it changes anything, and the server does not start when `server.json` and `apps.json` mix one drive. |
| W33 Computer login | Owner's request, 2026-12-20: "the admins can use it when they want access to the internal/external drives. they'll have to provide the username/password of the machine"; answers "Remove all Wharf accounts", "Account running Wharf", "Read only". Done: Wharf accounts, passwords and the account page are gone, and people come in only through the VPN; `/signin` takes the name and password of the account that runs Wharf, checked by PAM or the Windows logon, and makes an admin who sees **This computer** (the computer's own disks) for reading only; off in a container; the server itself is no longer an admin, and the command line on the server uses `admin.key`. |
| W38 Choose many items | Owner's report, 2026-12-21: "we can't select multiple items in wharf". Done: Shift-click chooses a range from the last plain click (Cmd/Ctrl+Shift adds the range), Cmd/Ctrl-click adds or removes one item, a check box on each item in the details and icon views (always shown on touch screens) adds or removes it, Cmd/Ctrl+A and **Select all** in the right-click menu choose everything, Escape and **Clear selection** choose nothing; the status bar says "N of M selected", the details pane sums up several items (files and folders, size of the files), and Rename works on one item only. After a click the keyboard stays in the list. In a narrow details list only the name and size columns show. |
| W39 Download many items as one zip | Follows W38. Done: with several items chosen, **Download as zip** (details pane, right-click menu) posts a form to `POST /api/drives/{id}/zip` (`path`, `names` joined by `/`, at most 10,000) into a hidden frame, so the browser saves `<folder>.zip` and the page stays. Each name is checked like a single read (Places, DriveFolder, no archive items: 422). Folder listings now carry `archive`, so the page turns the button off inside an archive or a bucket. The Origin rule also accepts `Origin: null` with `Sec-Fetch-Site: same-origin` (the form post under `no-referrer`). |
| W40 Share many items | Owner's choice, 2026-12-21 ("Share many items"). Done: **Share…** (toolbar, right-click menu) opens for any choice; the page always sends paths to `POST /api/drives/{id}/sharing/look` (shows the common setting, or `mixed: true` with a note) and `POST /api/drives/{id}/sharing/many` (checks every path with `share_place` and `DriveRoot::item`, then sets all shares in one `ShareStore::change`; at most 10,000 paths, duplicates once). The single-item `GET/POST /sharing` routes stay for other clients. The share window now takes the focus when it opens and gives it back when it closes. |

Not in the first version: storage spread over several disks, object
versions, policy files, `bucket.host` addresses, mounting new network
shares, public share links.
