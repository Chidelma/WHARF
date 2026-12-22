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
  echo "${KWYCKR_BIN:-$HOME/Developer/AnvilTargets/kwyckr-builds/3d50a0165cc8a961826d76c524d83d7d2a62f5a1/macos-arm64/kwyckr}"
}

image_kwyckr_bin() {
  local commit
  commit="$(sed -n 's/^ARG KWYCKR_COMMIT=//p' "$1/Dockerfile")"
  echo "${IMAGE_KWYCKR_BIN:-$(dirname "$(kwyckr_bin)")/../../${commit}/macos-arm64/kwyckr}"
}

bundle_copy() {
  local web="$1" kwyckr="$2" copy status=0
  copy="$(mktemp -d)"
  rsync -a --exclude-from=- "${web}/" "${copy}/" || return 1
  (cd "${copy}" && "${kwyckr}" bundle --target web) || status=$?
  rm -rf "${copy}"
  return "${status}"
}

web_bundle() {
  local root="$1"
  printf '%s\n' /dist/ /node_modules/ /.tachyon/ /coverage/ /server/workers/ |
    bundle_copy "${root}/web" "$(kwyckr_bin)"
}

image_web_bundle() {
  local root="$1"
  sed -n 's#^web/#/#p' "${root}/.dockerignore" |
    bundle_copy "${root}/web" "$(image_kwyckr_bin "${root}")"
}

kyckr_bin() {
  echo "${KYCKR_BIN:-$HOME/Developer/AnvilTargets/kyckr-builds/248f4f6bb31c7c3b05dab81cb11eb1982a3ad178/macos-arm64/kyckr}"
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
