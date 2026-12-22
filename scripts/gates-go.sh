#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  local root
  root="$(repository_root)"
  cd "${root}/api/server/packages"
  run_step go-format go_format_check
  run_step go-vet go vet ./...
  run_step go-test go_full_coverage
  cd "${root}/api"
  run_step api-test "$(kyckr_bin)" test --coverage .
}

main "$@"
