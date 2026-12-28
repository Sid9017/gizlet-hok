# Emerald Gorge (`gizlet-hok` · 翠灵峡谷)

Rebooted handheld-first 5v5 MOBA built in Rust + `raylib-sys 6.0` + `gizlet-device-input`, targeting Desktop OpenGL 3.3 (60 FPS), Gizlet OS R36S/R36Max2 GLES 3.0 (30 FPS, 640×480), and WebGL 2.

## Milestone 1 Scope (Implemented)

- **128m × 128m Playable (+ 168m × 168m Scenic) Big Map**: Southwest Blue Primal Ancient Forest Nature vs Northeast Red Steam-Forge Industrial Machinery, central 11.0m jade river with animated caustics & shoreline foam, three 10.5m lanes, `+1.8m` high-ground bases with 3 ramps each, 18 symmetrical towers (`8.2m` range), 4 mercenary camps, and 2 river boss pits.
- **Pure-Matte Storybook Gouache Pipeline (`Sid9017/element` Reuse)**: Zero specular highlights, Cycles AO in alpha, warm sunlit planes & cool cerulean shadows, 31 directly reused `element` Tripo GLB props + 6 seamless gouache terrain textures, plus 21 catalog-driven Milestone 1 architectural stand-ins ready for zero-code Tripo GLB drop-in.
- **Reused Grass System & 22 MOBA Tall-Grass Stealth Bushes**: Ordinary ankle-high meadow (`0.25–0.42m`) + 22 symmetrical shoulder-high stealth bushes (`1.35–1.65m`, `SoftFoliage` zero collision, live hero-foot grass parting, instant stealth entry/reveal state machine).
- **Stride-Locked Walkable Explorer & Live 3D Hero Select Stage**: `stride_phase += (speed / full_stride) * dt`, `Y` Mount (`+30%`), `X` camera cycle (`48.7°` MOBA Play / Full Map Overview / Live 3D Hero Select Stage / Red Forge Close-up), `Start` 4:3 R36S viewport overlay.
- **Automated WPE & Headless Unit Tests**: Validates map symmetry, ramp continuity, 22-bush stealth rules, prop grounding, and 50-hero / 10-starter data invariants.

## Commands

```bash
./scripts/dev.sh test        # Run all headless simulation, hero, and WPE tests
./scripts/dev.sh run         # Launch live 3D Emerald Gorge explorer
./scripts/dev.sh shots       # Render 6 real 3D verification screenshots to dist/shots/
./scripts/dev.sh build       # Release build
```
