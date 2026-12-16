# Riftwatch art and sources

The selection illustrations, dual portrait, ability atlas, bridge paving and brocade textures are original generated artwork for Riftwatch. The character designs, tailored accessories, skeletons and motion, sentries, towers, lotus fountains and three-lane environment were built for this game. In the lobby, X toggles between an illustration and the animated GLB used in combat.

## Editable models

Open the packed Blender 4.5 sources in `art/` directly. The hero timeline contains idle frames 1–31, running frames 32–48 and attack frames 49–61. The engine draws the lane mesh at three offsets and places each team's structures independently. It culls scenery in sections along the road.

To regenerate the models, place the following CC0 source files in a local input directory. Downloads were checked on 2026-12-15.

- Blender Studio and contributors, [Human Base Meshes 1.4.1](https://www.blender.org/download/demo-files/). Extract `human_base_meshes_bundle.blend` from the [official archive](https://mirror.blender.org/demo/asset-bundles/human-base-meshes/human-base-meshes-bundle-v1.4.1.zip). The two adult realistic meshes are simplified, dressed, painted, UV mapped and rigged.
- Rico Cilliers, [Boulder 01](https://polyhaven.com/a/boulder_01), [CC0](https://polyhaven.com/license). Save the [1K Blender file](https://dl.polyhaven.org/file/ph-assets/Models/blend/1k/boulder_01/boulder_01_1k.blend) as `boulder.blend`. A reduced version of LOD3 forms the riverbanks.

Run `blender --background --factory-startup --python-exit-code 1 --python scripts/models.py -- /path/to/inputs all` from the project root. Replace `all` with `heroes` or `world` to rebuild just those files. The command regenerates the corresponding .blend and .glb files.

## Moonford review scene

The editable Blender files live in `examples/ford/art/` beside the original generated river painting and fabric atlas. The four portraits in `examples/ford/assets/cast.png`, the skill icons in `powers.png` and the launcher icon were also created for the demo. The characters use the CC0 Human Base Meshes listed above with new proportions, painted faces, costumes and accessories. The foot soldier reuses Riftwatch’s sentry from `art/sentry.blend`. The fonts are subsets of Inter and Droid Sans Fallback.

Run `blender --background --factory-startup --python-exit-code 1 --python examples/ford/sculpt.py -- /path/to/inputs` with the human mesh bundle in the input folder to regenerate the heroes, tower and landscape. The script uses Blender 4.5 and the geometry helpers in `scripts/models.py`. Copy `assets/sentry.glb` to `examples/ford/assets/guard.glb` if rebuilding the soldier.

The fixed camera projects the river painting over a height field. Distant foliage, lamps and paving are part of the image. Faceted rocks, walls, some plants and crystals have their own geometry. Blender and Rust read the same ground outlines from `examples/ford/banks.txt`. The export checks raised vertices and triangle centers against these outlines. The Rust renderer handles water movement, character animation, shadows and skill effects in real time.

## Fonts and code

The [Inter and Droid Sans Fallback fonts in rayui](https://github.com/gizlet/rayui/tree/d1dc73ae36a016e53b2c6fff47f6e6becdaeac22/fonts) were subset for the HUD and Chinese text. The brush title uses a subset of [Ma Shan Zheng](https://github.com/google/fonts/tree/main/ofl/mashanzheng). The game loads Gizlet Sans from the active Runtime when present. Font notices, the raylib license and the Gizlet web shell notice are in `licenses/`. The package scripts include the device-input license.
