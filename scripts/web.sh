#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${EMSDK:?Activate Emscripten 7.0.1 with emsdk_env.sh first}"
target=wasm32-unknown-emscripten
export CMAKE_TOOLCHAIN_FILE_wasm32_unknown_emscripten="$EMSDK/upstream/emscripten/cmake/Modules/Platform/Emscripten.cmake"
export BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten="--sysroot=$EMSDK/upstream/emscripten/cache/sysroot"
export EMCC_CFLAGS="-sUSE_GLFW=3"
mkdir -p dist/web/licenses
device_input=$(cargo metadata --locked --format-version=1 --filter-platform "$target" | "${PYTHON:-python3}" -c \
  'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "gizlet-device-input"))')
device_input=$(dirname "$device_input")
cargo rustc --release --locked --target "$target" --bin riftwatch -- \
  -C link-arg=--js-library -C "link-arg=$device_input/web/src/emscripten.js" \
  -C link-arg=--js-library -C "link-arg=$PWD/web/runtime.js" \
  -C 'link-arg=-sEXPORTED_FUNCTIONS=["_main","_riftwatch_resize"]' \
  -C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sSTACK_SIZE=4194304 \
  -C link-arg=-sGL_ENABLE_GET_PROC_ADDRESS=1 -C link-arg=-sUSE_GLFW=3 \
  -C link-arg=--preload-file -C link-arg=assets/kite.glb@/assets/kite.glb \
  -C link-arg=--preload-file -C link-arg=assets/anvil.glb@/assets/anvil.glb \
  -C link-arg=--preload-file -C link-arg=assets/spire.glb@/assets/spire.glb
artifacts="${CARGO_TARGET_DIR:-target}/$target/release"
cp "$artifacts/riftwatch.js" "$artifacts/riftwatch.wasm" dist/web/
bundle=$(find "$artifacts" -name '*.data' -print -quit)
cp "$bundle" dist/web/
cp web/handheld.css web/handheld.js web/player.js dist/web/
sed "s|\"/sdk/input/1.js\"|\"${GIZLET_INPUT_URL:-/sdk/input/1.js}\"|" web/index.html > dist/web/index.html
cp "$device_input/LICENSE" dist/web/licenses/gizlet-device-input-MIT.txt
cp licenses/*.txt dist/web/licenses/
