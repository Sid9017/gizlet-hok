#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-}
if (($#)); then shift; fi
case "$mode" in
  run) exec cargo run --locked "$@" ;;
  build) exec cargo build --locked "$@" ;;
  test) exec cargo test --locked "$@" ;;
  web) exec scripts/web.sh "$@" ;;
  package) exec scripts/package.sh "$@" ;;
  *) echo 'Usage: scripts/dev.sh {run|build|test|web|package} [args]' >&2; exit 2 ;;
esac
