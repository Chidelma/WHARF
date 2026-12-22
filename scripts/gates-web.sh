#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  local root
  root="$(repository_root)"
  cd "${root}/web"
  run_step web-test python3 -I -B "${root}/scripts/own_coverage.py" client -- "$(kwyckr_bin)" test --coverage
  run_step web-bundle "$(kwyckr_bin)" bundle --target web
}

main "$@"
