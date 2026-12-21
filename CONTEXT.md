# Wharf Domain Context

## Terms

- **Local side**: the folder, volume or disk on this computer that a sync pair
  keeps in sync.
- **Remote side**: an S3-compatible endpoint, bucket and optional prefix.
- **Sync pair**: one local side and one remote side.
- **Relative path**: a file's path inside the local side, with `/` between
  parts. It is also the object key after the prefix.
- **Local file**: a file's size and modified time on disk.
- **Remote object**: an object's size and ETag in the bucket.
- **Sync record**: for each path, the local file and remote object as they were
  the last time both sides matched. One plain file per sync pair.
- **Change**: how one side differs from the record: Missing, New, Unchanged,
  Edited or Removed.
- **Sync action**: what Wharf does for one path: nothing, upload, download,
  delete on one side, forget the record line, compare content, or record a
  conflict.
- **Conflict copy**: the remote version of a file saved beside the local file
  when both sides changed.
- **Sync pass**: one full round of scanning, listing, deciding and acting for a
  sync pair.

- **Drive** (also **network drive**): an NFS, SMB or other network share that
  is mounted on the server. Disks inside the server or plugged into it are not
  drives in Wharf; they are **computer drives**.
- **Shared drive**: a drive listed in the server's `server.json`, by hand or
  with the **Share this drive** button. The web page opens it.
- **Admin**: a browser at an address in `admin_from`, a person who was made an
  admin, the computer login, or a request with the machine key. Admins see
  every shared drive and change settings. The server itself is not an admin.
- **Person**: someone whose name the VPN sends, who is not an admin. There are
  no Wharf accounts and no passwords.
- **Computer login**: a sign-in on `/signin` with the name and password of the
  account that runs Wharf on its computer. The computer checks the password.
  It makes an admin who can also read the **computer drives**. Off in a
  container.
- **Admin view**: what a person gets after the computer login. The button
  **Admin View** opens the sign-in page; the person stays named, so they keep
  their **My files**. **Leave admin view** signs out.
- **Computer drive**: a disk inside the server or plugged into it, shown under
  **This computer** to the computer login only, and only for reading.
- **Open drive** (**open for people**): a shared drive that people find in their
  list of drives. An admin opens and closes it in **Settings**.
- **Vault**: the folder that belongs to one person on one open drive,
  `Vaults/<name>`. They see it as **My files**.
- **All files**: the whole drive, as an admin sees it, without the `Vaults`
  folder.
- **Share**: the right that an owner gives to a file or folder of their vault:
  **view** or **edit**, for everyone on the drive, for single people, or both.
- **Shared**: the place on an open drive that lists what others share with the
  visitor. It is a view of shares, not a folder on the drive. Do not confuse
  it with a shared drive.
- **Limit for people**: the largest size of one file that a person may upload.
  There is no limit on the total size of a vault.
- **Person from the network**: a person whose name a trusted proxy sends in a
  header (`people_from`). They have a vault, but no password.
- **App**: a program that keeps its files on a shared drive through the S3 API.
  An app is not a person: it has no account and no vault.
- **Security group**: everything about one app, under the app's name: its
  folder `Apps/<name>`, which it sees as one bucket, one main access key and
  secret key, any limited keys, the addresses it may come from, and its limits
  (largest file and space). There is one group per app; the code calls it
  `App`.
- **Limited key**: one more named key of a security group, limited to a folder
  of the bucket (a prefix), to reading, or to both (`LimitedKey`, `KeyLimit`).
  The main key has no limit. Addresses and space limits belong to the group,
  not to a key.
- **Machine key**: the key in `admin.key` next to `server.json`. Wharf makes
  it once. Whoever sends it is an admin. Only the user that runs Wharf can
  read the file.
- **Connected bucket**: a bucket on another S3 service that the server can
  open, copy to and from, and mirror to.
- **Mirror**: what the web page calls a sync pair: one shared drive copied in
  one direction to one connected bucket.
- **Archive**: a compressed file that opens like a read-only folder. Its files
  are read in place and never unpacked to disk.
- **Virtual disk**: a disk image or a sparse bundle that opens like a
  read-only folder. A **volume** is one file system on it.

## Rules that must always hold

- An edit is never lost; a delete never removes an edit from the other side.
- A conflict keeps both versions.
- Timestamps alone never choose a winner.
- A lost or missing sync record never causes a delete.
- Every path is a valid relative path before it touches the disk or the
  bucket.
- AWS credentials live only in the server's AWS credentials file
  (`~/.aws/credentials` or `AWS_SHARED_CREDENTIALS_FILE`); Wharf stores
  only profile names and never shows or logs a key. The keys that Wharf makes
  for apps are in `apps.json`, for the user of Wharf only; a secret is shown
  once and never logged.
- A drive is for people or for apps, never both: an open drive holds no app
  folder, and a drive with an app folder is never opened for people.
- An app never reads, changes or learns the name of anything outside its own
  folder. A request without a right signature, or from an address that its
  security group does not allow, gets nothing.
- The machine key is never shown, logged or sent anywhere by Wharf; only its
  hash is kept in memory.
- Wharf writes nothing on a disk of the server, and opens one only for the
  computer login, for reading.
  The check runs each time a drive is opened, because a network drive can drop
  out and leave an empty local folder behind.
- A person never reads, changes or learns the name of anything outside their
  vaults and the shares they were given. What has no rule is refused.
- An admin never sees, reads or changes anything in a `Vaults` folder, through
  **All files** or **This computer**, or in the bucket of a mirror. A mirror
  still copies it, as a backup.
- A share ends before the item at its path is replaced or deleted, so another
  item that gets the same name is never shared by accident.
- The name header is believed only from an address in `proxies`, and a request
  that carries it is never an admin because of its address.
- The password of the computer login is never stored or logged; Wharf keeps
  only a hash of each sign-in code, in memory.
- An unknown record format is refused.
