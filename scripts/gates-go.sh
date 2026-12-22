#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  local root
  root="$(repository_root)"
  cd "${root}/web/server/packages"
  run_step go-format go_format_check
  run_step go-vet go vet ./...
  run_step go-test go_full_coverage
  cd "${root}/web"
  run_step server-test "$(kyckr_bin)" test --coverage .
}

main "$@"
