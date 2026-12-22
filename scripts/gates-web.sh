#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  local root
  root="$(repository_root)"
  cd "${root}/web"
  run_step web-test "$(kwyckr_bin)" test --coverage
  run_step web-bundle "$(kwyckr_bin)" bundle --target web
  run_step image-web-bundle image_web_bundle "${root}"
}

main "$@"
