# Go back end plan

The owner's decision, 2026-12-21: the back end moves from the Rust server to
KYCKR controllers written in Go. The page stays JavaScript on KWYCKR. The
Rust server stays in production until the Go back end does everything it
does, and each slice keeps the page's API (paths and JSON) the same.

## Layout

The page and the back end are one project, `web/`: `kwyckr` finds the
back-end routes by reading `web/server/controllers`, and forwards those
paths to `kyckr`. They run as two processes: `kyckr serve` and `kwyckr
serve` (or `kwyckr start` in production) with `--backend` and the same
`--key-file`.

- `web/client/`: the KWYCKR page, as before.
- `web/server/application.json`: KYCKR settings. Handlers see only the
  `WHARF_*` environment variables, and `127.0.0.1` and `::1` are the trusted
  proxies (Tailscale's local proxy and `kwyckr`).
- `web/server/controllers/`, `models/`, `roles/`: KYCKR roles. Controllers
  stay thin and call the packages.
- `web/server/packages/`: one Go module named `wharf`, with Wharf's own code.
  It has no outside modules; if one is needed it must be vendored.
- `web/server/tests/`: KYCKR test units, one test for each public method of
  a role.

## Gates

- `scripts/gates-web.sh`: `kwyckr test --coverage`, the bundle, and the bundle
  the container image makes: without `web/server` (`.dockerignore`), with the
  KWYCKR that the `Dockerfile` pins. The first bundle leaves out
  `server/workers`: workers are not pages or routes, and the pinned KWYCKR
  cannot read one that starts a job. KYCKR checks them in `gates-go.sh`. The
  switch (G10) needs a KWYCKR that can, or a page build without `web/server`.
- `scripts/gates-go.sh`: gofmt, go vet, go test at 100% coverage in
  `web/server/packages`, and `kyckr test --coverage`.
- Each tool judges the coverage of its own half only (`client/` for
  `kwyckr`, `server/` for `kyckr`), so the two scripts run alone and in any
  order. Each one says when the other half has no current record.

## Who is calling

KYCKR is the first proxy in front of every handler. It sets `X-Real-IP` to
the client and appends the peer to `X-Forwarded-For`. So in Go:

- one `X-Forwarded-For` hop means a direct connection; only a direct
  connection from an `admin_from` address, without the VPN header, is the
  admin (role `Admin`);
- the last hop is the proxy; when it is in `people_from.proxies`, the one
  value of the VPN header names the person (role `Person`).
- G2b checks the name against the people setup (who has a vault, who is
  refused). Go handlers run in warm processes that KYCKR may replace, and
  several may run at once, so Go reads `accounts.json` on each visit and
  takes a file lock (`accounts.lock`) to add a person. The Rust server keeps
  the accounts in memory instead.
- A header value that is not valid UTF-8 is refused with 400 before it
  reaches the Go code (checked on 2026-12-22 through KWYCKR and KYCKR), so a
  bad VPN name header cannot look like no header.
- A caller who is not signed in gets 401 with `{"message":"sign in first"}`,
  and a person on an admin route gets 403 with `{"message":"only an admin can
  do this"}`, as in Rust. `WharfErrorHandler` shapes KYCKR's `NotSignedIn`
  and `RoleMissing` for every route since G6d1.
- G2d: a `Bearer wharf_...` key in `Authorization` is checked against
  `admin.key` next to `server.json` before any address rule, as in the Rust
  server: the right key is the admin from any address, a wrong one is nobody
  even on the server itself, and other bearer values are ignored. The Rust
  server makes the file at start; Go handlers have no start hook, so Go makes
  it (mode 0600, one exclusive create) on the first visit when it is missing.

## Archives

- The owner chose Go's standard library only (2026-12-21). The Go back end
  opens zip (stored and deflate), tar, tar.gz and tar.bz2 files as folders.
  7z, tar.xz and tar.zst files and every disk image stay plain files after
  the switch: `opens` is false, and asking for one as a folder answers 400
  "this is not a folder" where the Rust server answers 422.
- A broken archive answers 422 in both servers, but the text after "this file
  cannot be opened:" comes from each library, so it differs.
- The Rust server keeps the last 8 archive indexes in memory. Go handlers may
  run in several short-lived processes, so the Go back end reads the archive
  again for every listing. A large tar.gz is slower to browse there.

## Downloads

- `GET /api/drives/{id}/text` answers as the Rust server does, for drive
  files and for files inside a zip or tar: same JSON, status codes and
  messages (only a broken archive's library text differs).
- `GET /api/drives/{id}/file` answers with a native `*http.Response` that Go
  streams (KYCKR develop eadb749, ADR 0159). `preview.FileAnswer` uses the
  standard library's `http.ServeContent` for ranges (206, 416) and
  `If-Modified-Since` (304). `preview.FileHeaders` sets the type, `inline` or
  `attachment`, `SAMEORIGIN` and the sandbox. Refusals have the Rust status
  and message. This replaces `@FileAnswer` and its limits: names with a colon
  and names such as `con.txt` now work.
- A file that ends too early breaks the download; it never looks complete.
- Speed on this Mac, 300 MB over loopback: a drive file 0.6 s (Rust 0.4 s), a
  bucket file 0.5 s (Rust 0.8 s).
- Differences:
  - A zip is made while it is sent, so it has no `Content-Length`, as in
    Rust. Files send their size since KYCKR 14e5179 (ADR 0159).
  - A PDF gets the rule `frame-ancestors 'self'`. Without a rule of its own,
    KWYCKR adds one that blocks the page's PDF preview.
  - A refused range (416) has a short text body; the Rust one is empty.
- `GET` and `POST /api/drives/{id}/zip` and files inside a zip or tar (G8)
  answer as Rust does, with the same names, contents and times in the zip and
  the same byte ranges. The vaults stay out of the admin's zip. The `POST`
  form from another site is refused by KYCKR (403, with KYCKR's text).
- A download is checked before it starts: a locked file in the chosen archive
  folder gives a refusal, not a broken download.
- Where Go differs from Rust: a zip of one of Wharf's own names answers 404,
  and a zip of a single file inside an archive answers "this is not a folder"
  (Rust sends a broken download).

## Changes

G5a ports the Rust write routes `POST /folders`, `POST /rename`,
`POST /trash`, `GET /trash`, `DELETE /trash` and `POST /restore` with the
same rules: who may write where (read-only drives, view-only shares, the
shared item itself, the trash of a shared item, the admin's whole-drive
trash), the same messages and status codes, the trash format
(`.wharf-trash/items.jsonl`, 30 days) and the same changes to `shares.json`
when an item is renamed, deleted or restored. A live run of 32 steps against
the Rust server on an NFS share gave the same answers, files and shares,
except:

- A rename that only changes letter case (`b.txt` to `B.txt`) works in Go.
  The Rust server refuses it on NFS, because it compares resolved names;
  Go compares the files themselves.
- Names are compared without Unicode normalization when shares make way
  (Go has no normalization in its standard library), so a share whose name
  differs only in composed and decomposed accents is kept.
- Locks are files: the trash lock is in the local temp folder (network
  drives here have no file locks) and the shares lock is next to
  `shares.json`. The Rust server keeps both in memory.
- `NotSaved` errors are now the 500 `Unreadable` type, so the error handler
  stays under KYCKR's duplicate-code limit.

## Uploads

G4 ports `POST /uploads/check` and `PUT /uploads`. KYCKR first saves the whole
body in a private file on the server's own disk (`@FromBodyFile`). Then Go
checks who may write, the size and the name clash, copies the file to the
drive as a hidden `.wharf-upload` part file while it checks the SHA-256, and
renames it into place. A replaced file goes to the trash. The rules, messages
and status codes are the same as in the Rust server. A live run of 34 steps
against the Rust server on an NFS share gave the same answers, files and trash,
except:

- An upload that stops halfway is not kept, so `offset` in the check answer is
  always 0 and an `offset` in the address is ignored. The page always sends the
  whole file, so nothing changes for people.
- `server/application.json` has the settings. The body files go in `/var/tmp`
  (`handlers.bodyfile.folder`), which exists on macOS and Linux. KYCKR needs a
  local folder that exists before it starts. A machine can name another one in a
  profile file, `server/application.<name>.json`, that `kyckr serve --profile
  <name>` reads (tested; the same setting in `web/.env` had no effect). The disk of that folder
  needs room for the whole file plus 5 GiB (KYCKR's default). A file may have up
  to 1 TiB.
- KYCKR stops every handler after 300 seconds at most
  (`handlers.deadlineseconds`). Go stops the copy to the drive after 280
  seconds, removes the part file and says so. At 100 MB a second this is about
  28 GB. Request 11 to the KYCKR team asks for a longer time.
- KYCKR's own refusals (the disk is full, too many uploads at once) are plain
  text, and the page shows that text.
- An upload does not show in the job list yet. That comes with G6b.
- An unknown answer to a name clash gets Wharf's own message with status 400.

## Folder changes

G7 ports `GET /api/drives/{id}/watch`, the live events that make an open
folder reload. It is a streamed answer (ADR 0159), like the live mirror list,
and both use the same `live.Feed`. KYCKR gives the handler's place back when
the answer starts, and the stream has no time limit.

The Rust server listens to the file events of the operating system. The Go
standard library has no such listener, so Go compares the folder view (what
the page would show) once a second. When a look takes longer, the pause is 20
times as long, up to 15 seconds. A live run of 14 checks on an NFS share gave
the same status codes and events. A change showed after about half a second
(Rust: at once). The differences:

- Go also sees changes that another computer makes on a network drive, new
  shares in the shared list, and a drive that goes away or comes back.
- A part file of an upload that is still running is not a change.
- When a person loses the right to a folder, the page gets one `changed` event
  and its reload is refused. The Rust server ends the stream instead.

Archives and buckets stay quiet, as in Rust: only the heartbeat every 15
seconds.

Each open stream keeps one handler process of about 13 MB. In a test, 40 open
streams did not slow other requests, and closed streams stopped within 11
seconds.

## Sharing

G5c ports the four routes that read and change how a person's items are
shared, with the Rust rules: only items in My files can be shared (other
places answer "only an admin can do this"), every item must exist, every
chosen person must have an account, at most 10000 items at once, names are
stored as account keys without the owner, a new share gets a free label on
its drive, a changed share keeps its id and label and moves to the end of
`shares.json`, and a share with nobody left is removed. The answer lists the
full names, and says "mixed" when the chosen items are shared differently. A
live run of 23 steps against the Rust server on an NFS share gave the same
answers and the same `shares.json`, except:

- A share level other than `view` or `edit` answers 422 with the JSON
  message "this share level is not allowed". The Rust server answers 422
  with a plain-text parse error.
- Unknown fields in the request body are ignored. The Rust server refuses
  them.
- The single-item routes (`GET` and `POST /sharing`) run the many-item
  routes with one path, which the Rust server answers the same way. This
  keeps the controller under KYCKR's duplicate-code limit.

Sharing a whole network drive (`POST` and `DELETE /share`) moves to G6,
because stopping must check that no mirror uses the drive.

The slice also fixed a G5a difference: an empty item path (the drive
itself) now answers "this path is not allowed", as in Rust, for rename and
trash too.

## Drive sharing

G6a ports `POST /api/drives/{id}/share` (`{"access": "read-only" |
"read-write"}`) and `DELETE /api/drives/{id}/share` for the admin. A share
adds the connected network drive to `shared_drives` in `server.json`, or
changes its access in place. A stop refuses with 409 while a mirror in
`server-mirrors/pairs.json` uses the drive, then removes the drive from
`shared_drives` and from the people drives (and drops `people` when only
default limits are left). Every other field of `server.json` is kept. A
live run against the Rust server on an NFS drive gave the same answers and
the same `server.json`, except:

- An access other than the two above answers 422 with a JSON message; the
  Rust server answers 422 with a plain-text parse error.
- `server.json` is written with mode 0600 and the keys in sorted order.
  The Rust server writes mode 0644 in its own field order.

## Buckets

G6c1 ports the bucket routes. `wharf/remote` is a small S3 client in the Go
standard library: AWS Signature Version 4 (checked against AWS's published
example), check bucket, create bucket and list buckets. It sends requests
through `http.DefaultTransport`, so KYCKR's outgoing guard sees them.
`wharf/buckets` reads the AWS profile files (`AWS_SHARED_CREDENTIALS_FILE`,
`AWS_CONFIG_FILE`, else `~/.aws`), keeps the connected buckets in
`server.json` (`connected_buckets`) and the account listing in
`server-buckets/account.json` beside it (mode 0600). The worker
`server/workers/AccountBuckets.go` refreshes the listing every 60 seconds.

Outgoing hosts (ADR 0149): Amazon addresses are on the fixed list
(`*.amazonaws.com`). Every other bucket and profile endpoint goes on the
run-time group `buckets` in `server/application.json` (ports 80, 443, 8080,
9000 and 15811; loopback entries are marked `local`). The server must start
with `kyckr serve --allow-runtime-hosts buckets`; production needs that flag
at the switch (G10). KYCKR accepts only a plain list from a
`@ChangesOutgoingHosts` route, so "Check again" (`POST /api/buckets/refresh`)
is the route that sends the new list; add and remove are normal routes.

A live run against the Rust server, with `rclone serve s3` as the storage
service, gave the same answers for the settings, the list, every form
error, wrong keys, removing an account bucket and removing an unknown id,
and the same `connected_buckets`. The differences:

- A bucket at an address that KYCKR does not allow yet is saved without a
  check (the owner's choice, 2026-12-22, "Save now, check later"): the
  guard's refusal counts as "could not reach", and only that is forgiven,
  never wrong keys or a refused bucket. The address becomes reachable after
  the next "Check again". Amazon buckets are always checked first, as in
  Rust.
- Until the first "Check again" after a start with a new profile endpoint,
  that profile shows "could not reach".
- An endpoint on another port gets 400 with the allowed ports; the Rust
  server tried it. `localhost` gets 400 ("Write 127.0.0.1"), because KYCKR
  refuses a host list that names it.
- Add answers 200 with the bucket (Rust 201), and "Check again" answers the host list instead of the
  buckets. The page reads none of these bodies.

G6c2 adds `/items`, `/text` and `/file` for places that start with `bucket-`
(admin only). `remote.ObjectStore` lists a folder (up to 50,000 items over all
pages), reads a size and opens an object, whole or in part. Object bytes are
never held in memory; the 30-second limit covers only the wait for the first
answer. `BucketPrivacy` hides the top folder `Vaults` of a bucket that a
mirror uses, in any letter case.

## Mirrors

G6d1 ports the mirror list and its settings: `GET` and `POST /api/mirrors`,
`DELETE /{id}`, `POST /{id}/sync`, `/allow-deletes`, `/use-drive` and
`/pause`, and the live list `GET /api/mirrors/watch`. The checks before a
mirror is made are the Rust ones, in the same order and with the same
messages: the drive is shared and connected, the profile has keys, the bucket
answers, no other mirror uses the drive (or a folder inside or around it) or
the bucket, and the bucket is empty or carries this drive's mark. The mark is
the file `.wharf-drive` on the drive and in the bucket. `pairs.json` has the
Rust format, so both servers read the same file.

Go requests run in separate processes, so nothing is kept in memory:

- A pair's state is in `server-mirrors/pairs/<id>/status.json`. A mirror
  without that file shows "starting".
- "Sync now", "allow deletes" and "use this drive" leave an empty file
  `wanted-<wish>` in the pair's folder. The sync worker (G6d2) takes it.
- `pairs.json` changes under a file lock in the local temp folder.

The live list is a streamed answer (KYCKR ADR 0159), not a `@StreamRoute`:
the page listens for events named `mirrors`, and KYCKR's own streams have no
event names. It sends the list when it changes and a heartbeat every 15
seconds. Each open page holds one handler process, which ends at most 15
seconds after the page closes.

A live run against the Rust server gave the same answers, `pairs.json` and
marks, except:

- `web/server/packages/passes/` copies one drive to one bucket: it reads the
  drive, lists the bucket, compares both with the sync record, uploads, and
  moves deleted files to `.wharf-deleted/<day>/` for 30 days. It keeps the
  Rust record file, so it can take over a mirror that the Rust server made.
- `MirrorTurn` in `web/server/packages/mirrors/` does one pass for one mirror:
  it takes the wishes, finds a drive that moved, checks the bucket's mark,
  copies, and writes the status. Two turns of one mirror never run together,
  and a turn stops within about a second when its mirror is removed.
- Three differences from Rust, all on the safe side. A folder that cannot be
  read keeps its copies in the bucket. The drive's mark is checked again
  before every delete. When only the bucket's tag changed, the content is
  compared before anything is sent again.
- A drive that lost its mark is shown as missing. The Rust server can also
  know a drive by its volume id and then offers "use this drive". Network
  drives have no volume id, so this is a small follow-up after G2c2. Until
  then the wish only starts a turn.
- `POST /{id}/restore` (G6d3) checks the new drive as Rust does (shared,
  writable, empty, not part of another mirror) and leaves the wish
  `wanted-restore.json`. The next turn copies the bucket to the drive and then
  switches the mirror to it, also when the mirror is paused. The wish stays
  until the switch, so a stopped restore goes on in the next turn.
- The mirror switches only when every file came back. A file that failed would
  otherwise look deleted, and the next pass would move its backup to
  `.wharf-deleted/`. Go tries again in the next turn; Rust asks the admin to
  start the restore again.
- The file `.wharf-restore` marks the new drive. Go checks it before every
  download, so an unmounted drive does not fill the disk below it. When the
  mark is gone, the restore stops and the old drive goes on.
- Turns start by themselves (G6d2b). A schedule looks every 5 seconds and
  starts the job `mirror` for one mirror that is due: a new one, a wish from
  the page, 10 seconds after a change made through Wharf, a drive that came
  back, a turn that was cut off, or the mirror's check time (5 minutes). Up to
  4 mirrors copy at once. The one that waited longest goes first.
- Rust starts a turn 2 seconds after any change in the folder. Go sees only the
  changes made through Wharf. It finds other changes (another computer on the
  network, the Finder) at the next check.
- One run of the job lasts one day at most (KYCKR's limit). A server stop kills
  a running copy without notice (request 14). In both cases the next turn
  compares what is already in the bucket and sends only what differs.
- KYCKR keeps the records of the last 1000 job runs in `data/jobs` inside the
  project. The switch (G10) must keep that folder writable.
- The schedule and the job are in `web/server/workers`. KYCKR tests cannot call
  a worker, so both only call tested package code.
- Add answers 200 (Rust 201). The page reads only the body.
- A request body with a missing or wrong field answers 400 with KYCKR's text;
  the Rust server answers 422 with a plain-text parse error.
- Go does not read a drive's volume id, so `volume_id` keeps the value the
  file has. Network drives have none.

## App keys

`/api/settings/apps` in Go works like the Rust server: the admin makes a
security group on a shared drive, renews its key, adds and removes keys for one
folder, sets its limits and allowed addresses, and removes it. Both servers
keep the groups in `apps.json` next to `server.json`, in the same shape, so
either one can read what the other wrote.

Differences from the Rust server:

- The last refused address of a group is kept in `app_refusals.json` next to
  `server.json`. The Rust server keeps it in memory, so it forgets it on a
  restart.
- A request body with a missing or an unknown field gets 400 with the KYCKR
  message, not 422.
- KYCKR turns a negative number for an unsigned field into 0, so Go reads the
  limits (and upload sizes) as signed numbers and refuses a negative one with
  422.
- The address for apps comes from `s3_listen` in `server.json`
  (`127.0.0.1:9000` if it is missing). The KYCKR listener for S3 must use the
  same port.
- The Rust server refuses to start when a drive is open for people and also
  holds a security group. Go does not check this at the start.

## S3 reading

G9b serves the S3 reads on a second KYCKR listener (`listeners.s3` in
`server/application.json`): list the bucket, list objects (both kinds), bucket
place, `HEAD` and `GET` of a file, and the signature in a header or in a link.
`wharf/s3` holds it. The routes are `@Public`, and the code checks the
signature. The identity provider does not treat an S3 request as a person.

A live run against the Rust server (`aws`, `rclone` and plain links, on a
network drive) sent 72 requests to each.

- **Error answers do not work yet (KYCKR request 16).** KYCKR refuses an error
  answer that is not JSON when its status is one that the app's error handler
  declares. So 400, 403 and 404 reach an S3 client as 500. Listing and
  downloading work. 13 of the 72 requests differ for this reason only.
- With that rule switched off in a throwaway copy, 70 of 72 were identical,
  errors included.
- The other 2: Go honors `If-Match` and `If-None-Match` on a read (412 and
  304), as Amazon S3 does. The Rust server ignores them.
- The listener gives no client address (KYCKR request 15). A group's allowed
  addresses can be checked only behind a proxy in `server.proxies`. A request
  with no address is refused.
- The listener's `port` must be the port of `s3_listen` in `server.json`, and
  its `hosts` must hold every name that S3 clients use. Both are set for local
  use now (`9000`, `localhost`); G10 sets the production values.
- KYCKR refuses a key with `%2F`, `//` or a `.` or `..` part before Wharf sees
  it, with a JSON answer. `OPTIONS` is answered by KYCKR, and `PATCH` gets 405.

## S3 writing

G9c adds the writes on the same listener: `PUT` (also folders, keys that end
with `/`), copy, delete, delete many and uploads in parts, with copying a part
from another file. `wharf/s3` holds them, and they keep the Rust server's notes,
upload folders and error texts, so either server can finish what the other
started.

- **The key is checked before the file is received.** The write routes are
  `@Allow(S3Key)`. The identity provider checks the signature, the time and the
  address, and only then does KYCKR take the body. A forged or unsigned upload
  is refused with no byte read.
- KYCKR gives the identity step the method `GET` for every request. The real
  method is in the header `yckr-request-method`, which the step uses for the
  signature.
- Every route for a person now says `@Allow(Person, Admin)` instead of
  `@SignedIn`, so an app key can never reach them. A test fails if a controller
  says `@SignedIn`.
- KYCKR keeps the body in a temporary file (`handlers.bodyfile`, up to 1 TiB,
  2 hours for a call) before Wharf copies it into place. An upload needs twice
  its size in free disk for a moment, and `folder` is `/var/tmp` now. G10 must
  choose a folder with room.
- The space an app uses is kept in `rooms/<app>/` next to `server.json`, with
  one hold file for each upload that runs.

Differences from the Rust server:

- A wrong signature on a write gets KYCKR's JSON 401, not the 403 XML answer.
- KYCKR refuses a key with `%2F`, `//` or a `.` or `..` part with JSON 400,
  also on delete.
- A copy range past the end of a file is `InvalidArgument`. The Rust server
  answers `InternalError` (500).
- Half-written uploads do not count against an app's space. The Rust server
  counts them.

## Search and recent

G13 ports `GET /api/drives/{id}/search` and `GET /api/recent` with the Rust
rules and limits: the same walk order and filters, at most 1000 hits, 500,000
items and 30 seconds for a search, and the 50 newest files from at most
200,000 items in 5 seconds for recent. Recent leaves out hidden files, links
are not followed, disk images are not opened, and the admin never sees the
vaults. A live run of 39 checks against the Rust server on an NFS share gave
the same events and lists, except:

- A wrong search number, and recent without `drive`, answer 400 with a JSON
  message. The Rust server answers 400 with a plain-text parse error.
- While one folder read takes over 15 seconds, Go sends no heartbeat. The
  Rust server does.

## People settings

G11 ports the five `/api/settings` routes of the People settings with the Rust
server's rules (admins only). The Go server saves the same three files
(`server.json`, `accounts.json`, `shares.json`) in the same form.

- Removing a person also removes what they shared and their place in what
  others shared with them. Their vault folder stays on the drive.
- A drive that keeps files of a security group cannot be opened for people.
- A request body that does not fit gets KYCKR's own 400 answer (the Rust
  server answers 422 with plain text). The Go server also refuses an unknown
  field in the limits call, which the Rust server ignores.

## Network setting

- `GET`, `POST` and `DELETE /api/settings/network`, for admins only. They read,
  save and remove `people_from` in the settings file.
- The answer also shows the headers of the last visit that could name a person,
  so an admin can see which header the VPN adds. Headers that look like a
  secret, are long or are not plain text are hidden.
- Go runs in several processes, so the last visit is kept in `last_visit.json`
  beside the settings file, readable by the server's user only. The Rust server
  keeps it in memory. The file is written when the visit changes, or once a
  minute.
- Headers that KYCKR and KWYCKR add themselves (`yckr-`, `x-yckr-`,
  `x-forwarded-port`, `x-forwarded-prefix`) are not listed.
- A refused header or address gets the same 400 answer as the Rust server, with
  slightly different words.

## Jobs

Person jobs (G6b) wait for KYCKR. A probe on KYCKR 14e5179 (ADR 0164) showed
that a Go job has an owner, a title and a failure text, that a `@SignedIn`
route lists and stops only the caller's own jobs, and that `@ClearsJobs`
clears finished ones. Two things are missing:

- A Go route that starts a job cannot refuse the request (request 13): it
  must return the job's input and nothing else, so it cannot answer 409 for a
  name clash.
- A Go job cannot see that it was stopped (request 14): it is killed after 5
  seconds and cannot remove its part file.

## Slices

| Slice | What | Status |
| --- | --- | --- |
| G1 Shell | Project shell, health, session view, identity provider, the address and settings rules | Done |
| G2a Drives for the admin | `GET /api/drives` (network drives) and `GET /api/drives/{id}/items` (folders of a shared drive, Vaults hidden), same JSON as Rust | Done |
| G2b1 People | Accounts, a vault on the first visit, My files and Shared places | Done |
| G2b2 Sharing | The shared list, shared folders and share marks from `shares.json` | Done |
| G2c1 Archives | Zip, tar, tar.gz and tar.bz2 files as read-only folders, Go standard library only | Done |
| G2c2 The computer | Signing in on the computer and the computer's own drives | Done, with the notes under Computer sign-in |
| G2d Admin key | The command line's `admin.key` (a `wharf_` bearer key) | Done |
| G3 Downloads | Text previews and files | Done, with the limits under Downloads |
| G4 Uploads | Uploads through `@FromBodyFile` | Done, with the notes under Uploads |
| G5a Changes | New folder, rename, trash, trash list, restore and empty trash, with shares kept in step | Done, with the notes under Changes |
| G5b Copy and move | Copy and move between folders and drives (a job) | Needs KYCKR (request 13) |
| G5c Share settings | How items are shared: `GET` and `POST /sharing`, `/sharing/look` and `/sharing/many` | Done, with the notes under Sharing |
| G6a Drive sharing | Sharing and unsharing a whole network drive (`POST` and `DELETE /share`), with the mirror check | Done, with the notes under Drive sharing |
| G6b Person jobs | The job list, cancel and clear (`/api/jobs`), with copy and move (G5b) as the first jobs | Needs KYCKR (request 13) |
| G6c1 Connected buckets | The bucket list, settings, add, remove and "Check again" (`/api/buckets`), account buckets from the AWS profiles every 60 seconds, and an S3 client in the Go standard library | Done, with the notes under Buckets |
| G6c2 Bucket files | Browsing, opening and reading files inside a bucket; every file answer is now streamed by Go | Done, with the notes under Downloads and Buckets |
| G6d1 Mirror list | The mirror list, its settings and the live list (`/api/mirrors`) | Done, with the notes under Mirrors |
| G6d2a Mirror copy work | The plan, the uploads, the delete guard, the finder for a moved drive and one turn for one mirror | Done, with the notes under Mirrors |
| G6d2b Mirror runner | What starts the turns without a person: after a start, every 5 minutes, on a wish, and when a drive comes back | Done, with the notes under Mirrors |
| G6d3 Restore | `POST /api/mirrors/{id}/restore`, the download and the switch to the new drive | Done, with the notes under Mirrors |
| G7 Watch | Live folder changes (`GET /watch`) | Done, with the notes under Folder changes |
| G8 Zip | Zip downloads of folders, chosen items and archive folders, and files inside a zip or tar | Done, with the notes under Downloads |
| G9a App keys | Security groups and their keys (`/api/settings/apps`) | Done, with the notes under App keys |
| G9b S3 reading | The S3 server on a second KYCKR listener: signature check, list, `HEAD` and `GET`, and the refused address in the settings report | Done, with the notes under S3 reading; error answers wait for KYCKR (request 16) |
| G9c S3 writing | `PUT`, copy, delete, delete many and multipart uploads | Done, with the notes under S3 writing; error answers wait for KYCKR (request 16) |
| G11 People settings | The settings page for people (`/api/settings`, drives open for people, limits, admins and removing a person) | Done, with the notes under People settings |
| G12 Network setting | The VPN header that names people (`/api/settings/network`), used by the `network` commands | Done, with the notes under Network setting |
| G13 Search and recent | Search on a drive (`/search`) and the recent files (`/api/recent`) | Done, with the notes under Search and recent |
| G10 Switch | Waits for KYCKR requests 15 and 16. Production moves from the Rust server to KYCKR. The image then builds `kyckr` too, and the Dockerfile's KWYCKR pin (still 1915353 for the Rust-served page) moves to the gates' pin | Needs the owner's yes |

The KYCKR features that G8, G9 and parts of G6 and G7 need are listed in the
request sent to the KYCKR team on 2026-12-21.

### Computer sign-in (G2c2)

G2c2 waited for KYCKR, because Go reaches PAM only through cgo. KYCKR now
builds Go handlers with cgo when `handlers.go.cgo` is set in
`server/application.json` (KYCKR ADR 0161, pin 248f4f6bb).

- Go asks PAM with the service `checkpw` on macOS and `login` on Linux. The
  PAM library is opened while the server runs, so a computer without it only
  has no sign-in.
- macOS needs the password set on the PAM handle before the check. Linux-PAM
  refuses that call and asks the program for the password instead. The code
  does both. The Rust server stops at the refused call, so **the computer
  sign-in never worked in the Rust server on Linux**. In Go it works: a
  throwaway account in an Ubuntu container accepted the right password and
  refused a wrong one (2026-12-22).
- A right password on a real Mac account has not been tried. The account
  service answers inside KYCKR's macOS sandbox, and the trial checked
  everything that follows a sign-in with a session made for the test.
- An empty password is always refused. The Rust server accepts it when the
  account has no password.
- A session lasts 12 hours. Wrong tries are counted for each client address:
  after 5, the next ones wait for one minute.
- The computer's drives are read only. The `Vaults` folder of every network
  drive, every shared drive, every drive kept for people and the top of each
  computer drive stays closed, also when macOS reaches it by another path.
- Windows has no computer sign-in in Go. The Go back end does not build for
  Windows at all, because it uses Unix file locks.
- G10 must keep `server.proxies` naming the proxy in front of the server.
  Without it the client address and `X-Forwarded-Proto` are lost, so the
  cookie would not be marked for HTTPS only.

Mirrors can now ask for "use this drive" (G8). That needs an id for each
volume, which the Go back end does not have yet. It is a small follow-up.
