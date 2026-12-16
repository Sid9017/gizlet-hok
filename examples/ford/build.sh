#!/usr/bin/env bash
set -euo pipefail

mode=${1:-run}
if (($#)); then shift; fi
case "$mode" in
  run) exec cargo run --locked --example ford -- "$@" ;;
  test) exec cargo test --locked --example ford "$@" ;;
  package) FORD_DEMO=1 exec scripts/package.sh aarch64-unknown-linux-gnu ;;
  web)
    : "${EMSDK:?Activate emsdk_env.sh first}"
    target=wasm32-unknown-emscripten
    export CMAKE_TOOLCHAIN_FILE_wasm32_unknown_emscripten="$EMSDK/upstream/emscripten/cmake/Modules/Platform/Emscripten.cmake"
    export BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten="--sysroot=$EMSDK/upstream/emscripten/cache/sysroot"
    export EMCC_CFLAGS="-sUSE_GLFW=3"
    python=${PYTHON:-python3}
    input=$(cargo metadata --locked --format-version=1 --filter-platform "$target" | "$python" -c \
      'import json, pathlib, sys; print(next(pathlib.Path(p["manifest_path"]).parent for p in json.load(sys.stdin)["packages"] if p["name"]=="gizlet-device-input"))')
    out="$PWD/dist/ford"
    mkdir -p "$out/licenses"
    cargo rustc --example ford --release --locked --target "$target" -- \
      -C link-arg=--js-library -C "link-arg=$input/web/src/emscripten.js" \
      -C link-arg=--js-library -C "link-arg=$PWD/web/runtime.js" \
      -C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sSTACK_SIZE=4194304 \
      -C link-arg=-sGL_ENABLE_GET_PROC_ADDRESS=1 -C link-arg=-sUSE_GLFW=3 \
      -C link-arg=-sSINGLE_FILE=1 -C link-arg=--embed-file -C link-arg=examples/ford/assets@/assets
    artifact=${CARGO_TARGET_DIR:-target}/$target/release/examples/ford.js
    cp "$artifact" "$out/ford.js"
    cp "$input/LICENSE" "$out/licenses/device-input.txt"
    cp licenses/*.txt "$out/licenses/"
    "${ESBUILD:-esbuild}" "$input/web/src/index.js" --bundle --format=iife --global-name=MoonInput --outfile="$out/input.js"
    "$python" examples/ford/page.py "$out"
    "$python" scripts/pack.py "$target" "$out" examples/ford/gizlet.toml
    ;;
  *) echo "Usage: scripts/dev.sh ford [run|test|package|web]" >&2; exit 2 ;;
esac
