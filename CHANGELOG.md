# Changelog

## [Unreleased]

## [26.51.07] - 2026-12-20

The first release. Sluice is cloud storage for your own network: people open
its address, sign in and store their files, with nothing to set up. The files
are on your network drives and in S3 buckets. It runs as a container, on
Docker or K3s, behind your VPN or on your private network.

### Browse and work with files

- Admins see the network drives (NFS, SMB and others) that the server is
  connected to, with their free space. A drive opens after an admin shares it,
  **Read only** or **Read and write**. The server's own disks never show and
  never open.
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

- **My files**: every person has a folder that other people cannot open.
  **Shared**: one folder that everyone can read and change. **Recent** shows
  the newest files in both. People see no drives and no buckets.
- A new person chooses a name and a password on the first visit, and uses them
  on every device.
- Or your network names the person: with `people_from`, a proxy such as
  Tailscale Serve, Authelia, authentik or oauth2-proxy tells Sluice who the
  visitor is, and the first visit makes their folder.
- Admins are the server itself, the addresses in `admin_from`, and people who
  are made an admin in **Settings**. Admins see all network drives and buckets,
  and have **My files** too, after they sign in.
- **Settings** chooses the network drive that holds the folders of the people,
  makes a person an admin, gives a new password, or removes a person.

### Buckets, mirrors and S3

- Every bucket of the AWS profiles on the server shows in the page. Other S3
  services, such as RustFS, work through a profile with an `endpoint_url`.
  Files can be copied between a drive and a bucket.
- A mirror copies a drive to one bucket and keeps copying its changes. Deleted
  files stay in the bucket for 30 days, and a large delete waits for your
  approval. A mirror can be restored to a new, empty drive.
- Shared drives answer the S3 API on port 9000, one bucket per drive, for admins
  only. Checked with the AWS CLI and rclone.
- Sluice stores no secret keys. It reads the AWS credentials file of the
  server.

### Limits of this release

- Everyone with an account can change everything in **Shared**. Sharing with
  chosen people is not possible yet, and there is no size limit per person.
- Folders are not encrypted, and admins can open them.
- Folders cannot be dropped on the page for upload; drop the files inside them.
- Sluice does not encrypt its own traffic. Use a VPN, or put it behind
  `https://`.
