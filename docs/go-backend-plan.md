# Go back end plan

The owner's decision, 2026-12-21: the back end moves from the Rust server to
KYCKR controllers written in Go. The page stays JavaScript on KWYCKR. The
Rust server stays in production until the Go back end does everything it
does, and each slice keeps the page's API (paths and JSON) the same.

## Layout

The page and the back end are two project roots. Each tool then checks only
its own half: today neither `kwyckr test --coverage` nor `kyckr test
--coverage` can see the other tool's tests, so one root with both halves
fails both checks. They run as two processes, as KYCKR production always
does: `kyckr serve --production --key-file <file>` in `api/`, then
`kwyckr start --backend <url> --key-file <file>` in `web/`.

- `web/`: the KWYCKR page, as before.
- `api/server/application.json`: KYCKR settings. Handlers see only the
  `WHARF_*` environment variables, and `127.0.0.1` and `::1` are the trusted
  proxies (Tailscale's local proxy).
- `api/server/controllers/`, `models/`, `roles/`: KYCKR roles. Controllers
  stay thin and call the packages.
- `api/server/packages/`: one Go module named `wharf`, with Wharf's own code.
  It has no outside modules; if one is needed it must be vendored.
- `api/server/tests/`: KYCKR test units, one test for each public method of
  a role.

## Who is calling

KYCKR is the first proxy in front of every handler. It sets `X-Real-IP` to
the client and appends the peer to `X-Forwarded-For`. So in Go:

- one `X-Forwarded-For` hop means a direct connection; only a direct
  connection from an `admin_from` address, without the VPN header, is the
  admin (role `Admin`);
- the last hop is the proxy; when it is in `people_from.proxies`, the one
  value of the VPN header names the person (role `Person`).
- G1 does not yet check the name against the people setup (who has a
  vault, who is refused). That check comes with G2, before any route uses
  the name.

## Slices

| Slice | What | Status |
| --- | --- | --- |
| G1 Shell | Project shell, health, session view, identity provider, the address and settings rules | Done |
| G2 Drives | Read-only JSON routes: drives, folders, details | |
| G3 Downloads | Files through `@FileAnswer` | |
| G4 Uploads | Uploads through `@FromBodyFile` | |
| G5 Changes | Write routes: new folder, rename, move, delete, share | |
| G6 Jobs | Mirrors and long work through `@Job` and `@Schedule` | |
| G7 Watch | Folder changes as streams that reconnect | |
| G8 Zip | Zip and archive downloads, after KYCKR streams bodies | Needs KYCKR |
| G9 S3 | The S3 server, after KYCKR has a second port or a prefix | Needs KYCKR |
| G10 Switch | Production moves from the Rust server to KYCKR | Needs the owner's yes |

The KYCKR features that G8, G9 and parts of G6 and G7 need are listed in the
request sent to the KYCKR team on 2026-12-21.
