# Contributing to Wharf

Thank you for helping. Bug reports, ideas, documentation and code are welcome.
By sending a change you agree that it is under the [MIT license](LICENSE).

## Before you start

- Open an [issue](https://github.com/Chidelma/WHARF/issues) before a large
  change, so that you do not write something that does not fit.
- Do not open an issue for a security problem. See [SECURITY.md](SECURITY.md).
- Read [CONTEXT.md](CONTEXT.md) for the words and the rules of Wharf, and
  [docs/architecture.md](docs/architecture.md) for the parts.
- The back end is moving from Rust to Go. The Rust server is the one in use.
  See [docs/go-backend-plan.md](docs/go-backend-plan.md).

## Making a change

1. Fork the repository and make a branch from `develop`, named `feat/<name>`
   or `fix/<name>`. `main` holds the releases.
2. Write a test for the change. The Rust tests are in the `tests` folder of
   each crate.
3. Run the checks below.
4. Say what changed for the user under `[Unreleased]` in
   [CHANGELOG.md](CHANGELOG.md).
5. Open a pull request into `develop`. Say what it does and how you checked it.

Accepted commits are added to `develop` without the merge button of GitHub.
Commits are public, with their email address: use the no-reply address that
GitHub gives you if you want to keep yours private.

Never put keys, passwords, or the names and addresses of your own network in
code, tests, issues or logs.

## Checks

For the Rust code you need Rust 1.97 or newer with `clippy` and `rustfmt`, and
[cargo-nextest](https://nexte.st):

```sh
./scripts/gates.sh
```

On Windows, run `./scripts/gates.ps1`. GitHub runs the same checks on Linux,
macOS and Windows for every pull request, and builds the container image.

For the web page and the Go code you also need programs that are built from
source. Each script takes the path of the program from a variable:

| Script | Checks | Needs |
|---|---|---|
| `scripts/gates-web.sh` | The web page | `KWYCKR_BIN` and `IMAGE_KWYCKR_BIN`, from [KWYCKR](https://github.com/d31ma/KWYCKR) |
| `scripts/gates-go.sh` | The Go back end | Go, and `KYCKR_BIN`, from [KYCKR](https://github.com/d31ma/KYCKR) |

The commit of KWYCKR for `KWYCKR_BIN` and of KYCKR for `KYCKR_BIN` is in
[scripts/lib/steps.sh](scripts/lib/steps.sh). The commit for
`IMAGE_KWYCKR_BIN` is in the [Dockerfile](Dockerfile). GitHub does not run
these two scripts. If you cannot run them, say so in the pull request.
