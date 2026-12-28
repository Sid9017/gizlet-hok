# Emerald Gorge (gizlet-hok)

Rebooted handheld-first 5v5 MOBA built in Rust + `raylib-sys 6.0` + `gizlet-device-input`, following `Sid9017/element`'s pure-matte storybook gouache visual pipeline (`ZERO` specular, Cycles AO baked in texture alpha, warm sunlit planes & cool cerulean shadows).

## Architecture Rules

- **Pure Simulation Decoupling**: `src/world_spec.rs`, `src/heroes.rs`, `src/sim/`, and `src/wpe.rs` contain zero `raylib-sys` calls and must pass headless `cargo test --locked` on every platform.
- **Single Source of Truth**: Terrain elevation, `+1.8m` high-ground ramps, 18 towers (`8.2m` range), 22 symmetric tall-grass stealth bushes (`SoftFoliage`, `1.35–1.65m`), and prop placements all derive from `src/world_spec.rs`.
- **Element Reuse & Tripo Drop-in**: 31 Tripo GLB props + 6 seamless gouache terrain textures are reused directly from `Sid9017/element`. The 21 Milestone 1 custom building/Red-Industry props use `assets/scene/catalog.json` slots so dropping in finalized Tripo `.glb` + `_rgba.png` files replaces greybox stand-ins with zero code changes.
- **Input & Handheld Ergonomics**: Always read input through `gizlet-device-input`. Verify readability at 640×480 (4:3 R36S) and 1280×720 (16:9 desktop).
- **Commands**: Use `./scripts/dev.sh {run|build|test|shots|web|package}`.
