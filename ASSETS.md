# Riftwatch art and sources

The selection illustrations, dual portrait, ability atlas, bridge paving and brocade textures are original generated artwork for Riftwatch. The character designs, tailored accessories, skeletons and motion, sentries, towers, lotus fountains and three-lane environment were built for this game. In the lobby, X toggles between an illustration and the animated GLB used in combat.

## Editable models

Open the packed Blender 4.5 sources in `art/` directly. The hero timeline contains idle frames 1–31, running frames 32–48 and attack frames 49–61. The engine draws the lane mesh at three offsets and places each team's structures independently. It culls scenery in sections along the road.

To regenerate the models, place the following CC0 source files in a local input directory. Downloads were checked on 2026-12-15.

- Blender Studio and contributors, [Human Base Meshes 1.4.1](https://www.blender.org/download/demo-files/). Extract `human_base_meshes_bundle.blend` from the [official archive](https://mirror.blender.org/demo/asset-bundles/human-base-meshes/human-base-meshes-bundle-v1.4.1.zip). The two adult realistic meshes are simplified, dressed, painted, UV mapped and rigged.
- Rico Cilliers, [Boulder 01](https://polyhaven.com/a/boulder_01), [CC0](https://polyhaven.com/license). Save the [1K Blender file](https://dl.polyhaven.org/file/ph-assets/Models/blend/1k/boulder_01/boulder_01_1k.blend) as `boulder.blend`. A reduced version of LOD3 forms the riverbanks.

Run `blender --background --factory-startup --python-exit-code 1 --python scripts/models.py -- /path/to/inputs all` from the project root. Replace `all` with `heroes` or `world` to rebuild just those files. The command regenerates the corresponding .blend and .glb files.

## Moonford spring scene

Open `examples/ford/art/valley.blend` to edit the spring crossing. The source retains 487 mesh objects including 15 trees, 382 grass and flower clusters, the stream, riverbed, roads, banks, gate, stone lanterns, fences and pebbles. The two towers and the marching troops use separate `tower.blend` and `guard.blend` models. The map uses vertex colors, flowing water and procedural shading. It has no image backdrop. The render pass applies an edge filter to the world before drawing the HUD.

The four original heroes use the CC0 Human Base Meshes above for their underlying body topology. `faces.py` constructs their faces, eyes, ears, hair and accessories and animates the facial rig and hand props. The gallery uses the full meshes, while combat uses reduced copies with the same gesture tracks. The runtime renders portraits from the full models and draws its own ability emblems. The launcher icon is exported from the star caster. The fonts are subsets of Inter and Droid Sans Fallback. All combat sounds are synthesized in Rust.

Run `blender --background --factory-startup --python-exit-code 1 --python examples/ford/sculpt.py -- /path/to/inputs` from the repository root with the human mesh bundle in the input folder. The script uses Blender 4.5 and the geometry helpers in `scripts/models.py`. Append `ground` or `cast` to rebuild only the map or only characters and structures. To refresh the launcher icon, copy `icon.png` from a macOS review export into `examples/ford/assets/`.

Blender and Rust read the same solid bank outlines and tree placements from `banks.txt` and `grove.txt`. The builder checks raised wall and architecture vertices against the movement boundaries. It saves the editable scene before merging meshes into four draw batches. The canopy and grass store an anchor ID and a bend weight per vertex. Rebuild `roots.txt`, `rushes.glb` and `boughs.glb` together when changing vegetation. Each plant reacts to nearby units and recovers independently. Ripples and splash droplets are transient effects placed at moving feet, while the water surface is a separate animated mesh.

## Fonts and code

The [Inter and Droid Sans Fallback fonts in rayui](https://github.com/gizlet/rayui/tree/d1dc73ae36a016e53b2c6fff47f6e6becdaeac22/fonts) were subset for the HUD and Chinese text. The brush title uses a subset of [Ma Shan Zheng](https://github.com/google/fonts/tree/main/ofl/mashanzheng). The game loads Gizlet Sans from the active Runtime when present. Font notices, the raylib license and the Gizlet web shell notice are in `licenses/`. The package scripts include the device-input license.
