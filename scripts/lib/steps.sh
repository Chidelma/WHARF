run_step() {
  local name="$1"
  shift
  local status=0
  echo "=== ${name} $(date '+%F %T')"
  "$@" || status=$?
  echo "=== ${name} rc=${status}"
  return "${status}"
}

workspace_version() {
  sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1
}

repository_root() {
  cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd
}

release_version() {
  echo "${WHARF_VERSION:-$(workspace_version)}"
}

kwyckr_bin() {
  echo "${KWYCKR_BIN:-$HOME/Developer/AnvilTargets/kwyckr-builds/4280953de59742a3e305e69e3de2b6f08e0c2281/macos-arm64/kwyckr}"
}

kyckr_bin() {
  echo "${KYCKR_BIN:-$HOME/Developer/AnvilTargets/kyckr-builds/14e5179b07149e1cbb8b529d5268f6db8e56f7a3/macos-arm64/kyckr}"
}

go_format_check() {
  local unformatted
  unformatted="$(gofmt -l .)"
  echo "${unformatted}"
  test -z "${unformatted}"
}

go_full_coverage() {
  local profile
  profile="$(mktemp)"
  go test -coverprofile="${profile}" $(go list ./... | grep -v /testkit) || return 1
  go tool cover -func="${profile}" | tee /dev/stderr | awk '$NF != "100.0%" { missed = 1 } END { exit missed }'
}
