# Changelog

## [Unreleased]

### Added

- People from your network: with `people_from` in `server.json`, a proxy that
  knows the visitor (Tailscale Serve, Authelia, authentik, oauth2-proxy) tells
  Sluice the name. The first visit makes the person's folder, with no account
  to make and no password.
- **My files** and **Shared**: every person has a folder of their own and one
  folder that everyone can read and change. Both look like drives in the page
  and are normal folders at the top of one drive. Files can be copied and
  moved between them, and between two drives.
- Admins have **My files** too: an admin on the server itself signs in from
  the sidebar, sees their own files, and keeps all the drives.
- Every icon button shows a pop-up with its name, for the mouse and for the
  keyboard.
- The **Almost full** and **Full** marks are below the storage bar, so the
  **Sharing** and **Mirror** buttons no longer cover them.
- A new sidebar, like the cloud drives have: **New**, **My files**,
  **Shared**, **Recent**, **Trash** and the storage. Admins see the drives and
  the buckets below it.
- **Settings** (the gear at the top right, for admins): choose the drive that
  holds the vaults, and make a person an admin, give them a new password or
  remove them. Changes work at once, with no restart.
- People and vaults: a visitor who is not an admin signs in with a name and a
  password, and sees only their own files and the shared files. A new person
  makes their account and their vault on the first visit. The same name opens
  the same vault on any device. Choose a drive for the vaults in **Settings** to
  turn it on. Accounts are in `accounts.json`, with hashed passwords.
- A virtual disk on a drive opens like a read-only folder: `.dmg`, `.iso`,
  `.img`, `.raw`, `.cdr`, `.sparseimage`, `.sparsebundle`, `.qcow2`, `.vmdk`,
  `.vdi`, `.vhd` and `.vhdx`, with APFS, HFS+, NTFS, FAT, exFAT, ext4, ISO and
  UDF volumes. Nothing is written to the disk, and nothing can change the
  parts of a sparse bundle from inside.
- A compressed file on a drive opens like a read-only folder: `.zip`, `.7z`,
  `.tar`, `.tar.gz`, `.tar.bz2`, `.tar.xz` and `.tar.zst`. Files inside can be
  previewed, played, downloaded and copied out to the same drive, and a
  folder inside downloads as a zip. Nothing is unpacked on the server's disk.
- **Share this drive**: click a drive that is not shared, choose **Read
  only** or **Read and write**, and it opens at once, with no restart. The
  **Sharing** button on a shared drive changes the access or stops sharing.
  Only a browser on the server itself, or at an address in `admin_from`, can
  do this; other browsers see how to share the drive. The choice is saved in
  `server.json`.
- Each release publishes the container image for x86-64 and arm64 as
  `ghcr.io/chidelma/sluice:<version>` and `:latest`, before the GitHub
  release is made. The image builds the web page itself, so `docker build`
  needs nothing but Docker. The K3s example uses the published image, and
  release pull requests build and start the image on both processor types.
- The right-click menu always lists every option (Open, Open in new tab,
  Download, New folder, Cut, Copy, Paste, Rename, Move to Trash, Show hidden
  items, Open Trash) and greys out the ones that do not apply. **Paste** is
  now in an item's menu too: on a file it pastes into the current folder.
- The sidebar groups the drives under **Internal**, **External** and
  **Network**, then **Buckets**. The empty **Favorites** section is gone. The **Mirrors** section is gone: a mirrored
  drive shows as `HAVEN (Mirrored - <bucket>)` with its state and buttons,
  and the bucket as `<bucket> (Mirror of HAVEN)`. A mirror starts from the
  drive's **Mirror to a bucket** button.
- Every bucket of every AWS profile on the server shows in the web page by
  itself, with no connect step. Sluice lists them at start and once a
  minute, uses each profile's `region` and `endpoint_url`, and names a
  profile whose buckets cannot be listed, with a **Check again** button.
- A container image (`Dockerfile`, built by `scripts/docker-build.sh`) that
  runs the server as the user `sluice`, and a K3s example in
  `deploy/k3s/sluice.yaml`. Inside the image the server listens on every
  address and stops cleanly on `docker stop`.
- `admin_from` in `server.json`: the addresses or networks whose browsers may
  connect buckets and start or stop mirrors, besides the server itself.
- Connected buckets and mirrors use an AWS profile from the server's
  `~/.aws/credentials`. The connect form lists the profiles, never the keys,
  and says what to add when the server has none.
- Every column of the list and search tables, the column view and the
  sidebar can be made wider or narrower with the mouse, touch or the arrow
  keys; a double-click on the edge resets it.
- `listen`, `s3_listen` and `hosts` in `server.json` choose where the server
  listens, so it needs no command-line options. The command-line options
  still win.
- A sidebar button at the start of the toolbar hides and shows the side menu,
  so the files can use the whole width.
- A phone layout for the web page: the drive list shows first, opening a
  drive shows only its files, and **Places** goes back. The commands stay in
  one row you can swipe, Sort and View open as sheets from the bottom, and
  rows, buttons and menu items are at least 44 pixels high on touch screens.
- Tabs in the web page. **Open in new tab** (a folder's right-click menu)
  and **New tab** (the empty area's menu) add a tab; the tab bar shows when
  there are two or more. Each tab keeps its own folder and its own Back and
  Forward history. The arrow keys move between tabs.
- Right-click menus in the web page. An item's menu has Open, Download, Cut,
  Copy, Paste into folder, Rename and Move to Trash; the empty area's menu has
  New folder, Paste, Download this folder as zip, Show hidden items and Open
  Trash. Shift+F10 or the Menu key opens it from the keyboard, the arrow keys
  move through it, and Escape closes it and returns to the item.
- A first web version: `sluice-server` shows an empty Finder-style page in the
  browser. It listens only on loopback, private network or VPN addresses,
  answers only its own host names and refuses requests from other web sites.
- The web page lists every drive of the server's machine (internal, external
  and network) with its free space. Shared drives come from the server's
  settings file.
- Shared drives open in the web page: a path bar, Back and Forward, a list
  view and an icon view, and a details panel for the chosen item. The open
  folder updates by itself when its files change.
- File actions on drives shared for reading and writing: new folder, rename,
  cut, copy and paste, drag and drop (hold Option or Alt to copy), Move to
  Trash and Put back. Trashed items stay in the drive's `.sluice-trash`
  folder for 30 days. A name clash asks for Replace, Keep both or Skip, and
  a replaced item goes to the Trash. Copies and moves run as transfers with
  progress and Cancel.
- Every Finder and File Explorer view: icons in four sizes, list, details,
  tiles, content, columns and gallery. Sort by name, date, kind or size
  (click a column heading in details), group by date, kind or size, and
  show hidden items, from the Sort and View menus. Files show their kind
  (for example "PDF document") with a matching coloured icon. The details
  pane can be hidden.
- Previews in the browser. Press Space or double-click a file to open Quick
  Look: pictures, video, sound, PDF (in the browser's own viewer) and text
  (the first 256 KB). The details pane, the gallery and the column view show
  the chosen picture or video, and icon and tile views show small pictures
  of image files up to 25 MB. Every file has a Download button. Files are
  sent with byte ranges, so video can skip ahead, and web pages and pictures
  from a drive open in a locked sandbox so they cannot run code as the
  Sluice page.
- Uploads. Drop files from the desktop into the open folder or onto a
  folder, or use the Upload button. Each file is checked with its SHA-256
  hash before it takes its name, so a broken or changed upload never
  replaces a file. If the connection breaks, Sluice sends the file again
  (up to three times) and the server skips the bytes it already saved. A
  name clash asks for Replace, Keep both or Skip, with "Do this for the
  other files too". Uploads show in the Transfers panel with progress and
  Cancel. Folders cannot be dropped yet: drop the files inside them.
- Folders download as a zip file, from the details pane or the toolbar. The
  zip is built while it downloads, keeps each file's date, and leaves out
  the drive's Trash and unfinished uploads.
- Connected buckets in the web page. On the server computer, choose **+**
  next to Connected buckets and enter a name, the endpoint, the bucket, the
  region and an access key. Sluice checks the keys and creates the bucket
  when it does not exist. The secret key goes to the system's secret store;
  `server.json` keeps only the other settings. Buckets open like drives
  (list, icons, columns, preview and download), and Copy and Paste copy
  files and folders between a drive and a bucket as transfers with progress
  and Cancel. A name clash asks for Replace, Keep both or Skip. Only the
  server computer itself can connect or disconnect a bucket.
- Mirrors in the web page. On the server computer, choose **+** next to
  Mirrors and pick a shared drive and an empty connected bucket. Sluice
  copies every file, then copies each change. Files deleted from the drive
  stay in the bucket's `.sluice-deleted` area for 30 days. Each mirror shows
  its state live, with Check now, Pause, Resume and Stop, Allow the deletes
  after a large delete, Use this drive for a drive without a Sluice mark,
  and Restore to an empty drive when the drive is gone. A bucket that holds
  a mirror cannot be disconnected or pasted into.
- Write to drives through the S3 API: PutObject (also `aws-chunked` bodies
  and `Content-MD5`), CopyObject (also between drives and with `REPLACE`
  metadata), DeleteObject, DeleteObjects, multipart uploads (also part
  copies), and empty tag lists. Deleted and replaced files go to the drive's
  Trash for 30 days. The ETag and `x-amz-meta-*` metadata live in an
  extended attribute of each file. Requests may be unsigned or signed with
  any keys. A full drive answers `507 XSluiceDriveFull`. Checked with the
  AWS CLI and rclone.
- Read drives through the S3 API. `sluice-server` answers S3 requests on a
  second port (`--s3-listen`, default `127.0.0.1:9000`), one bucket per
  shared drive: ListBuckets, HeadBucket, GetBucketLocation, ListObjects and
  ListObjectsV2, HeadObject and GetObject with byte ranges. Tested with the
  AWS CLI and rclone. Writes answer `NotImplemented` for now.
- Search. Type in the search box to find files and folders by name in the
  open folder or the whole drive; every word must be part of the name.
  Results arrive while the server looks, with how many items it has looked
  at, and can be narrowed by kind, date modified and size. Double-click a
  result to open its folder, or to see the file in Quick Look. A search
  stops after 1,000 results, 500,000 items or 30 seconds and says so. It
  never looks in the Trash and never follows links out of the drive.

### Fixed

- After an update of the server, browsers use the new page at once. Before,
  a browser could keep old scripts for a while, and buttons did nothing.
- The server stops within about 5 seconds when a browser page is still open.
  Before, the open page kept it running until the system ended it by force.
- A folder that cannot be opened says so in place of its old file list.
- The sidebar's small buttons are easy to see in dark mode.
- Keyboard use of the web page's dialogs: opening one moves the focus to its
  first field (the name is selected in New folder and Rename), and closing
  it gives the focus back to the item or button it came from. Escape closes
  the name clash and upload warnings wherever the focus is.
- Deleted files now leave the bucket on S3 services that send the ETag
  without quote marks in file lists (for example rclone's S3 server).
  Before, Sluice treated such files as changed and kept them.
- The web page sidebar scrolls by itself when it is taller than the window,
  so the file list no longer moves with it.

### Changed

- Only admins (the server itself and `admin_from`) see the shared drives
  without signing in, and only they may use the S3 port. Before, everyone on
  the network could browse the shared drives and use the S3 port.
- A request that comes through a proxy on the server is no longer an admin.
- Sluice no longer keeps any secret key. Connected buckets and mirrors
  name an AWS profile from the server's AWS credentials file instead of the
  system secret store. Buckets connected before this change must be
  connected again.
- The server is shipped as a container image instead of a `.deb`, a Windows
  zip and a macOS `.pkg`, and the `--service` option is gone. It is made to
  run on a home server or in K3s.

- Sluice is now a web server with a Finder-style web page. The native apps
  (the macOS menu bar app and the Windows and Linux tray apps), their
  updater and their packages are removed; mirrors in the web page replace
  them.
- Sluice saves each disk's own id. If a drive's `.sluice-drive` file is lost,
  the mirror shows "Check the drive" and **Use this drive** puts it back.
- More short-lived files are ignored: downloads in progress, `.tmp` and
  `.temp` files, LibreOffice and Excel temporary files, Google Drive's
  temporary folders, and on Windows files marked temporary or system.
- Started again from scratch: a Rust core and a web server replace the Go and
  Fyne code.
- Sluice is now a one-way mirror from the drive to the bucket. Files deleted
  from the drive move to `.sluice-deleted/` in the bucket and are removed
  after 30 days. Nothing is downloaded, and there are no conflict copies.
- A mirror needs an empty bucket, or the bucket this drive used before. The
  drive and the bucket share an id, so a drive is found again under a new
  name, and a bucket is never synced from the wrong drive.
- A mirror is one shared drive and one whole bucket. Folders inside a bucket
  can no longer be chosen, and a bucket can belong to only one drive.

### Added

- Restore to a new drive: copy the backup from the bucket to a new, empty
  drive, which then takes the old drive's place. A restore that stops can
  start again where it stopped.
- A missing drive shows "Drive not connected" instead of syncing, found by the
  `.sluice-drive` file Sluice writes to each paired drive.
- `sluice-core`: safe relative paths, sync decisions for each path, and the
  sync record file.
- `sluice-local`: folder and volume scanning with default ignore rules for
  rebuildable folders, system files and lock files.
- `sluice-engine`: sync passes with a delete guard, case-clash detection, change checks before every action, and a
  limit on parallel transfers.
- A release workflow driven by this changelog.
- `sluice-service`: pairs of folder and bucket with saved settings, secret keys
  in the system's secret store, syncing on folder changes and on a timer,
  pause and resume, and approval for large deletes.
- `sluice-s3`: list, upload (in parts for large files), copy, delete, small
  text objects and a connection check for any S3-compatible service.
