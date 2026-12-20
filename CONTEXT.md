# Sluice Domain Context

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
- **Sync action**: what Sluice does for one path: nothing, upload, download,
  delete on one side, forget the record line, compare content, or record a
  conflict.
- **Conflict copy**: the remote version of a file saved beside the local file
  when both sides changed.
- **Sync pass**: one full round of scanning, listing, deciding and acting for a
  sync pair.

- **Drive** (also **network drive**): an NFS, SMB or other network share that
  is mounted on the server. Disks inside the server or plugged into it are not
  drives in Sluice.
- **Shared drive**: a drive listed in the server's `server.json`, by hand or
  with the **Share this drive** button. The web page opens it, and S3 apps reach it as one bucket.
- **Admin**: a browser on the server itself, at an address in `admin_from`, or
  signed in with an admin account. Admins see every place and change settings.
  An admin by address has no name until they sign in; signing in adds their
  vault and changes nobody's rights.
- **Person**: someone with an account who is not an admin.
- **Vault**: the folder that belongs to one person. They see it as **My
  files**.
- **Shared**: the one folder that every person can read and change. With the
  vault it is all that a person can see. Do not confuse it with a shared
  drive, which only admins see.
- **Person from the network**: a person whose name a trusted proxy sends in a
  header (`people_from`). They have an account and a vault, but no password.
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
- Credentials live only in the server's AWS credentials file
  (`~/.aws/credentials` or `AWS_SHARED_CREDENTIALS_FILE`); Sluice stores
  only profile names and never shows or logs a key.
- Sluice opens nothing, and writes no person's file, on a disk of the server.
  The check runs each time a drive is opened, because a network drive can drop
  out and leave an empty local folder behind.
- A person never reads, changes or learns the name of anything outside their
  vault and Shared. What has no rule is refused.
- The name header is believed only from an address in `proxies`, and a request
  that carries it is never an admin because of its address.
- Passwords and session codes are stored only as hashes and never logged.
- An unknown record format is refused.
