# Changelog

## [Unreleased]

## [26.12.04.03] - 2026-12-23

Two security fixes for the private `Vaults` folders, two fixes that keep files
safe, and choosing many items: download them as one zip, or share them
together. Update if people sign in with the computer's password.

The Go back end sections below describe work that is not part of this image
yet.

### Fixed

- A person signed in with the computer's password can no longer reach the
  private Vaults folders through the computer's own drives. macOS has other
  paths to the same folder (for example under `/System/Volumes/Data`), and the
  check looked only at the path text. The server now also compares the folder
  itself, and closes `/dev`, `/proc`, `/sys`, `/.vol`, `/.nofollow` and
  `/.resolve` on those drives.
- The computer's own drives also close the `Vaults` folder of every network
  drive and of every drive kept for people. Before, they closed it only for
  drives that were shared and connected, so the vaults of a drive you stopped
  sharing could be opened.
- The admin can no longer replace the private Vaults folder of a drive by
  accident. Before, an upload, a copy or a move of an item named `Vaults` to the
  top of the drive, with "Replace", put everyone's vaults in the trash. The
  server now refuses it. (The trash of the drive keeps such a folder for 30
  days.)
- A restore from a mirror switches to the new drive only when every file came
  back. Before, a file that failed was missing on the new drive, and the next
  copy moved its backup to `.wharf-deleted/` in the bucket (kept for 30 days).
- The container image can be built again. Since the S3 reading work, its page
  builder also read the Go server, which it does not understand. The image now
  leaves that folder out, and a local check builds the page the way the image
  does.

### Go back end: signing in with the computer's password

- The Go back end now has the computer sign-in and the computer's own drives,
  read only, on macOS and Linux. It works on Linux, where the Rust server's
  sign-in never did.
- An empty password is refused.

### Go back end: mirrors run by themselves

- Mirrors now copy without anyone asking: when added, after a change made
  through Wharf, when a drive comes back, on "sync now", and every 5 minutes.
  Restores run too.

### Go back end: S3 writing

- The Go back end now answers S3 writes: upload, copy, delete, delete many and
  uploads in parts, with the limits of each app. The key is checked before the
  file is received. Error answers still show as 500 until KYCKR allows answers
  that are not JSON.

### Go back end: S3 reading

- The Go back end now answers S3 reads on a second port: list, `HEAD` and
  download, with app keys. Error answers still show as 500 until KYCKR allows
  answers that are not JSON.
- The security group settings now show the last address that was refused.

### Go back end: the network setting

- The Go back end now serves `/api/settings/network`: the VPN header that names
  people, and the headers of the last visit, for the `network` commands.

### Go back end: people settings

- The Go back end now answers the People settings: which drives are open for
  people, the largest file, who is an admin, and removing a person.

### Go back end: search and recent files

- The Go back end now answers search on a drive and the recent files, with the
  same rules and limits as the Rust server.

### Go back end: app keys

- The Go back end now answers `/api/settings/apps`: security groups, their
  keys, limits and allowed addresses. It keeps them in the same `apps.json` as
  the Rust server.
- The Go back end refuses a negative upload size or limit.

### Go back end, first slice

- `web/server/` starts the Go back end that will replace the Rust server one
  slice at a time. It is the KYCKR half of the `web/` project, next to the
  KWYCKR page in `web/client/`. The Rust server stays the production server until the Go
  back end does everything it does.
- `GET /api/health` and `GET /api/session` answer from Go with the same JSON
  as the Rust server. Signing in with a machine account is not in Go yet, so
  `can_sign_in` is always false there.
- The Go back end reads the same `server.json` as the Rust server, from
  `WHARF_CONFIG`. It finds the admin by address (`admin_from`, direct
  connections only) and people by the VPN header (`people_from`), with the
  same rules and the same error messages.
- `web/server/packages/` holds Wharf's own Go code (addresses, settings, who
  is calling), with plain Go tests at 100% coverage.
- `scripts/gates-go.sh` checks the Go side: gofmt, go vet, go test at full
  coverage and `kyckr test --coverage`. The KWYCKR pin moves to KWYCKR
  develop 4280953, which links to today's `kyckr`.
- `GET /api/drives` and `GET /api/drives/{id}/items` answer from Go for the
  admin, with the same JSON, status codes and error messages as the Rust
  server: the network drives with their space, and the folders of a shared
  drive in the same order, without Wharf's own files and without the private
  Vaults folder. Zip files and the computer's own drives come in a later
  slice.
- People in the Go back end: the VPN name is checked like in the Rust server,
  a person's vault folder is made on the first visit, and `accounts.json` is
  written in the same format. A person sees "My files" and "Shared"; My files
  list like the Rust server, with the marks of the items the person shared.
  "Shared" lists what other people shared with the person, with the owner
  and the right, and shared folders open without a way out through links.
- Archives in the Go back end: zip, tar, tar.gz (`.tgz`) and tar.bz2
  (`.tbz2`) files open as read-only folders, for the admin, in My files and in
  Shared, with the same JSON as the Rust server (names, sizes, times, links
  and `..` names left out, at most 500,000 entries). The Go back end uses
  only Go's standard library, so 7z, tar.xz and tar.zst files and disk images
  do not open as folders there: their `opens` flag is false and they show as
  plain files.
- The Go back end shows, previews and downloads the files in a bucket, and
  streams every file with its real type, ranges and refusal messages (G6c2).
- The Go back end connects, lists and disconnects buckets, lists the
  buckets of the AWS profiles every minute, and checks or creates a bucket
  with its own S3 client (G6c1). A bucket at an address the server does not
  reach yet is saved and checked on first use.
- The Go back end shares and unshares a whole network drive for the admin,
  and refuses to unshare a drive that a mirror uses, as the Rust server
  does (G6a).
- The Go back end lists, adds, removes and pauses mirrors, keeps "sync now",
  "allow deletes" and "use this drive" for the sync worker, and streams the
  live list (G6d1). It writes the same `pairs.json` and drive marks as the
  Rust server. The copy work comes in G6d2.
- The Go back end can copy a mirrored drive to its bucket, with the Rust
  server's record file, delete guard and 30-day deleted area. It also keeps
  the bucket's copies of a folder that it cannot read, and does not send a
  file again when only its tag in the bucket changed. Nothing starts these
  copies yet: that waits for a KYCKR schedule that can start a job.
- A caller who is not signed in, and a person on an admin route, now get
  Wharf's own JSON message from the Go back end, as in Rust.
- The Go back end shows and changes how items are shared, one item or many
  at once, as the Rust server does (G5c). An empty item path now answers
  "this path is not allowed", as in Rust.
- The Go back end makes folders, renames, moves items to the trash, lists,
  restores and empties the trash, and keeps shares in step, as the Rust
  server does (G5a). Copy, move and share writes come in G5b and G5c.
- The Go back end accepts the command line's admin key (`Authorization:
  Bearer wharf_...`, checked against `admin.key` next to `server.json`) with
  the same rules as the Rust server, and makes `admin.key` on the first visit
  when it is missing.
- Text previews and file downloads in the Go back end:
  `GET /api/drives/{id}/text` answers with the same JSON as the Rust server
  (the first 256 KiB, bad bytes shown as the replacement mark), also for a
  file inside a zip or tar. `GET /api/drives/{id}/file` sends drive files
  through KYCKR's file answers, with byte ranges, from the folder `/`
  (`handlers.files.drives` in `web/server/application.json`), after Wharf's
  own checks. The gates' `kyckr` pin moves to KYCKR develop 2c42977, which
  serves drives that are mounted after the start.
  `accounts.lock` next to `accounts.json` keeps two first visits at
  once from making two accounts.
- Uploads in the Go back end: KYCKR receives the file into a private local
  file, and Go checks its size and SHA-256, copies it to the drive and handles
  name clashes (ask, replace, keep both, skip) with the same answers as the Rust
  server. The file size limit for people is kept. A handler may now run for up
  to 300 seconds.
- Live folder changes in the Go back end: an open folder reloads within about a
  second, also when another computer changed the network drive or somebody
  shared an item.
- Restoring a mirror to a new, empty drive in the Go back end. It goes on after
  a stop, and it notices when the new drive is unplugged. Like the other mirror
  work, it starts by itself only after slice G6d2b.
- Downloading a folder or several items as one zip, and downloading a file
  from inside a zip or tar, in the Go back end.

### Choose many items

- Shift-click chooses every item between the last click and this one.
  Cmd-click (Ctrl-click on Windows and Linux) adds or removes one item, and
  Cmd+Shift-click adds a range.
- Each item in the details and icon views has a check box. It shows when the
  pointer is over the item, when something is chosen, and always on touch
  screens. A click on it adds or removes the item.
- Cmd+A (Ctrl+A) and **Select all** in the right-click menu choose every item;
  Escape and **Clear selection** choose nothing.
- The status bar says how many items are chosen, and the details pane sums up
  several items: how many files and folders, and the size of the files.
- **Rename** works only when one item is chosen.
- In a narrow window the details list shows only the name and size.

### Download many items as one zip

- When several items are chosen, **Download as zip** in the details pane and
  in the right-click menu downloads them all in one zip file, named after the
  folder they are in. Folders come with everything inside them.
- Items inside an archive or a bucket still download one at a time.
- The server takes the chosen names in a form post
  (`POST /api/drives/{id}/zip` with `path` and `names`), so a large choice
  (up to 10,000 names) fits. It checks every name like any other request:
  no `..`, no links out of the drive, no vaults the visitor may not open.
- A form post from Wharf's own page is accepted when the browser hides its
  address (`Origin: null`, because Wharf sends no referrer) only when the
  browser also says the request comes from the same site
  (`Sec-Fetch-Site: same-origin`).

### Share many items

- **Share…** in the toolbar and the right-click menu works when several items
  are chosen. The window says how many ("Share 3 items"), and Save gives every
  chosen item the same choices.
- When the chosen items are shared in different ways, the window says so and
  starts from "No access".
- The server checks every item before it changes anything, and saves them all
  in one write: if one item is missing or not yours, none is shared. New
  routes `POST /api/drives/{id}/sharing/look` and
  `POST /api/drives/{id}/sharing/many` take `paths` (at most 10,000); answers
  now carry `mixed`.
- The share window takes the keyboard focus when it opens, so Escape closes
  it, and gives the focus back to the chosen items when it closes.

## [26.12.04.02] - 2026-12-21

Admin view for people, private vaults that admins cannot open, and app keys
limited to a folder or to reading, so Wharf can hold the buckets of apps such
as Terrakube and Zot. Versions now read `YY.MM.WW.DD`: year, month, week of
the month and weekday.

### Admin view

- A person who comes in through the VPN can press **Admin View** at the top
  right. It opens the computer login; after the sign-in they are an admin and
  keep their own **My files**. **Leave admin view** makes them a person again.

### People and privacy

- Admins no longer see the folder `Vaults` and cannot open it. The files of
  people stay out of **All files**, **This computer**, search, zip downloads
  and bucket copies. The mirror of a drive still copies them, as a backup,
  and Wharf hides them in the mirror bucket too.

### Apps and security groups

- A security group can have more keys besides its main key. Each one can be
  limited to a folder of the bucket, to reading, or to both, such as a backup
  key that may only read one folder. Make and remove them with
  `wharf groups add-key` and `wharf groups remove-key`. Key files name the
  folder as `WHARF_PREFIX`.
- The S3 port lists unfinished multipart uploads and the parts of one upload,
  so storage drivers such as Zot's can go on with an upload.

### Fixes

- The server now stops cleanly when it is told to stop right after it
  starts.

## [26.52.01] - 2026-12-21

The first release. Wharf is cloud storage for your own network: people open
its address through the VPN and store their files, with nothing to set up. The files
are on your network drives and in S3 buckets. Apps on your network keep their
files there too, with any S3 SDK. It runs as a container, on
Docker or K3s, behind your VPN or on your private network.

### Browse and work with files

- Admins see the network drives (NFS, SMB and others) that the server is
  connected to, with their free space. A drive opens after an admin shares it,
  **Read only** or **Read and write**. The server's own disks show only to
  the computer login, for reading.
- Ten views, such as icons, list, details, columns and gallery, with sort and
  group. Columns and the sidebar can be made wider or narrower. Folders open in
  tabs, and an open folder updates by itself.
- New folder, rename, cut, copy, paste, drag and drop, and a right-click menu.
  Copies and moves show their progress and can be cancelled. Deleted files stay
  in the Trash for 30 days.
- Uploads are checked with SHA-256 before a file takes its name, and go on
  after a lost connection. Files and whole folders (as a zip) can be
  downloaded.
- Quick Look shows pictures, video, sound, PDF and text.
- Search by name in a folder or a whole drive, narrowed by kind, date and size.
- Compressed files (zip, 7z and tar) and virtual disks (such as dmg, iso,
  sparsebundle, qcow2, vmdk, vdi and vhdx) open like read-only folders.
- A phone layout, full keyboard use, light and dark mode, and a pop-up with the
  name of every icon button.

### People

- On each network drive that an admin opens, every person has **My files**,
  which other people cannot open, and **Shared**, with what others share.
  **Recent** shows the newest files in both. People see nothing else of the
  drive, and no buckets.
- Share a file or a folder with everyone on the drive or with chosen people, as
  **Can view** or **Can edit**. The item stays in the owner's My files, and
  what others delete goes to the owner's Trash.
- A limit for people, set in **Settings**: the largest file that a person may
  upload.
- Your network names the person: with `people_from`, a proxy such as
  Tailscale Serve, Authelia, authentik or oauth2-proxy tells Wharf who the
  visitor is, and the first visit makes their folder. There are no Wharf
  accounts and no passwords.
- Admins are the addresses in `admin_from`, the people who are made an admin
  in **Settings**, and the **computer login**. The server itself is not an
  admin. Admins see all network drives and buckets.
- **Settings** opens and closes drives for people, sets the limits, makes a
  person an admin, or removes a person.

### The computer login

- The person who runs the server signs in on `/signin` with the name and
  password of the account that runs Wharf. The computer checks the password
  (PAM on macOS and Linux, the Windows logon on Windows); Wharf never stores
  it. Five wrong tries from one address mean a wait of one minute.
- After the sign-in they are an admin and see **This computer**: the
  computer's own disks, which they can open, preview, download and copy from,
  but never change.
- Off in a container. The sign-in lasts 12 hours, or until sign-out or a
  restart.

### Apps and security groups

- An admin adds a **security group** for each app in **Settings**. The app gets
  its own folder on the chosen drive, which it sees as one S3 bucket, and its
  own key. It sees nothing else.
- The group lists the addresses that the app may come from. A request from
  another address is refused, also with the right key, and **Settings** shows
  the last refused address.
- Every request to the S3 port (9000) must be signed with the key of the app.
  Signed links work for up to 7 days.
- Each group has its own limits: the largest file and the space. An admin can
  change its addresses, give it a new key or remove it; its files stay.
- A drive is for people or for apps, not both. A drive that is open for
  people is not offered for apps, a drive that holds an app's folder cannot be
  opened for people, and Wharf does not start when its settings name one
  drive for both.
- Checked with the AWS CLI, the AWS SDK for Rust and rclone.

### Command line

- The program `wharf` changes drives, people, limits, the network setting and
  security groups, for scripts and AI agents. `show` prints all settings
  without secrets, and `apply` sets what a settings file names. Every command
  can run twice, and `--dry-run` shows what would change.
- Wharf writes its own key into `admin.key` next to `server.json`, for the
  user that runs Wharf only. Whoever can log in to the computer as that user
  can change Wharf with the command line; programs in containers and pods
  cannot.
- The network setting (`people_from`) can be changed while Wharf runs, and
  `wharf network show` lists the headers of the last visit through a proxy,
  without their secrets.

### Buckets and mirrors

- Every bucket of the AWS profiles on the server shows in the page. Other S3
  services, such as RustFS, work through a profile with an `endpoint_url`.
  Files can be copied between a drive and a bucket.
- A mirror copies a drive to one bucket and keeps copying its changes. Deleted
  files stay in the bucket for 30 days, and a large delete waits for your
  approval. A mirror can be restored to a new, empty drive.
- Wharf stores no AWS keys. It reads the AWS credentials file of the
  server.

### Limits of this release

- Items are shared with people whom the VPN names. There are no links for
  people outside it.
- Deletes and overwrites by apps are final; they do not go to the Trash.
- Folders are not encrypted, and admins can open them.
- Folders cannot be dropped on the page for upload; drop the files inside them.
- Wharf does not encrypt its own traffic. Use a VPN, or put it behind
  `https://`.
