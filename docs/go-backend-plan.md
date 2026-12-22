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

- `scripts/gates-web.sh`: `kwyckr test --coverage` and the bundle.
- `scripts/gates-go.sh`: gofmt, go vet, go test at 100% coverage in
  `web/server/packages`, and `kyckr test --coverage`.
- Today each tool's coverage check lists both halves but sees only its own
  tests, so each would fail on the other half. `scripts/own_coverage.py`
  runs one tool and fails on a failed case or on any untested method in its
  own half (`client/` for `kwyckr`, `server/` for `kyckr`). It goes away
  when KYCKR and KWYCKR share one coverage record.

## Who is calling

KYCKR is the first proxy in front of every handler. It sets `X-Real-IP` to
the client and appends the peer to `X-Forwarded-For`. So in Go:

- one `X-Forwarded-For` hop means a direct connection; only a direct
  connection from an `admin_from` address, without the VPN header, is the
  admin (role `Admin`);
- the last hop is the proxy; when it is in `people_from.proxies`, the one
  value of the VPN header names the person (role `Person`).
- G1 and G2a do not yet check the name against the people setup (who has a
  vault, who is refused). That check comes with G2b, before any route uses
  the name. Until then a person sees no drives in Go.
- A caller who is not signed in gets 401 from Go, but with KYCKR's own text
  body, not Wharf's `{"message":"sign in first"}`. KYCKR documents error
  shapes for `NotSignedIn` and `RoleMissing`, but `kyckr test` (f7fe8dc4)
  does not know those types yet. The handler comes back when it does.

## Slices

| Slice | What | Status |
| --- | --- | --- |
| G1 Shell | Project shell, health, session view, identity provider, the address and settings rules | Done |
| G2a Drives for the admin | `GET /api/drives` (network drives) and `GET /api/drives/{id}/items` (folders of a shared drive, Vaults hidden), same JSON as Rust | Done |
| G2b People | Accounts, a vault on the first visit, My files and Shared places, share marks | |
| G2c Containers and the computer | Zip files and disk images as folders, the computer's own drives | |
| G3 Downloads | Files through `@FileAnswer` | |
| G4 Uploads | Uploads through `@FromBodyFile` | |
| G5 Changes | Write routes: new folder, rename, move, delete, share | |
| G6 Jobs | Mirrors and long work through `@Job` and `@Schedule` | |
| G7 Watch | Folder changes as streams that reconnect | |
| G8 Zip | Zip and archive downloads, after KYCKR streams bodies | Needs KYCKR |
| G9 S3 | The S3 server, after KYCKR has a second port or a prefix | Needs KYCKR |
| G10 Switch | Production moves from the Rust server to KYCKR. The image then builds `kyckr` too, and the Dockerfile's KWYCKR pin (still 1915353 for the Rust-served page) moves to the gates' pin | Needs the owner's yes |

The KYCKR features that G8, G9 and parts of G6 and G7 need are listed in the
request sent to the KYCKR team on 2026-12-21.
