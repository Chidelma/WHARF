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
  echo "${KWYCKR_BIN:-$HOME/Developer/AnvilTargets/kwyckr-builds/1915353e003d0505c35222a37246be66de12de0b/macos-arm64/kwyckr}"
}
