#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

image_name() {
  echo "${WHARF_IMAGE:-wharf}"
}

main() {
  local version
  version="$(release_version)"
  cd "$(repository_root)"
  run_step docker-build docker build \
    --build-arg "WHARF_VERSION=${version}" \
    --build-arg "WHARF_REVISION=$(git rev-parse HEAD)" \
    --tag "$(image_name):${version}" \
    --tag "$(image_name):latest" \
    .
}

main "$@"
