#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if (($# == 0)); then set -- aarch64-unknown-linux-gnu; fi
python=${PYTHON:-python3}
for target; do
  case "$target" in
    wasm32-unknown-emscripten)
      scripts/web.sh
      "$python" scripts/pack.py "$target" dist/web
      ;;
    aarch64-unknown-linux-gnu)
      if [[ -z ${GIZLET_RAYLIB_LIB:-} ]]; then
        echo "Point GIZLET_RAYLIB_LIB at the Gizlet Runtime 1 raylib 6.0 directory" >&2
        exit 2
      fi
      test -f "$GIZLET_RAYLIB_LIB/libraylib.so"
      zig_lib=$(zig env | sed -n -e 's/.*\.lib_dir = "\(.*\)".*/\1/p' -e 's/.*"lib_dir": *"\([^"]*\)".*/\1/p')
      inc=$zig_lib/libc/include
      test -d "$inc/generic-glibc"
      export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="$PWD/scripts/zig-cc"
      export CC_aarch64_unknown_linux_gnu="$PWD/scripts/zig-cc"
      export BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu="-isystem $inc/aarch64-linux-gnu -isystem $inc/generic-glibc -isystem $inc/any-linux-any"
      binary=riftwatch
      entry=riftwatch
      manifest=gizlet.toml
      build_args=(--release --locked --target "$target" --features gizlet-os)
      if [[ ${FORD_DEMO:-0} == 1 ]]; then
        binary=examples/ford
        entry=ford
        manifest=examples/ford/gizlet.toml
        build_args+=(--example ford)
      fi
      cargo build "${build_args[@]}"
      mkdir -p dist
      tmp=$(mktemp -d "$PWD/dist/stage.XXXXXXXX")
      trap 'rm -rf -- "$tmp"' EXIT
      mkdir -p "$tmp/bin" "$tmp/assets" "$tmp/licenses"
      cp "${CARGO_TARGET_DIR:-target}/$target/release/$binary" "$tmp/bin/$entry"
      if [[ $entry == ford ]]; then
        cp -R examples/ford/assets/. "$tmp/assets/"
      else
        cp -R assets/*.glb assets/ui "$tmp/assets/"
      fi
      cp licenses/*.txt "$tmp/licenses/"
      device_input=$(cargo metadata --locked --format-version=1 --filter-platform "$target" | "$python" -c \
        'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "gizlet-device-input"))')
      cp "$(dirname "$device_input")/LICENSE" "$tmp/licenses/gizlet-device-input-MIT.txt"
      "$python" scripts/pack.py "$target" "$tmp" "$manifest"
      rm -rf -- "$tmp"
      trap - EXIT
      ;;
    *) echo "Unsupported Gizlet package target: $target" >&2; exit 2 ;;
  esac
done
