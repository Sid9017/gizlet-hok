#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-run}
if (($#)); then shift; fi
case "$mode" in
  run) exec cargo run --locked --release -- "$@" ;;
  build) exec cargo build --locked --release "$@" ;;
  test) exec cargo test --locked "$@" ;;
  shots)
    out=${1:-dist/shots}
    mkdir -p "$out"
    exec cargo run --locked --release -- --shots "$out" ;;
  web) exec scripts/web.sh "$@" ;;
  package) exec scripts/package.sh "$@" ;;
  *) echo 'Usage: scripts/dev.sh {run|build|test|shots [dir]|web|package} [args]' >&2; exit 2 ;;
esac
