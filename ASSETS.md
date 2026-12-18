# Riftwatch art and sources

The selection illustrations, dual portrait, ability atlas, bridge paving and brocade textures are original generated artwork for Riftwatch. The character designs, tailored accessories, skeletons and motion, sentries, towers, lotus fountains and three-lane environment were built for this game. In the lobby, X toggles between an illustration and the animated GLB used in combat.

## Editable models

Open the packed Blender 4.5 sources in `art/` directly. The hero timeline contains idle frames 1–31, running frames 32–48 and attack frames 49–61. The engine draws the lane mesh at three offsets and places each team's structures independently. It culls scenery in sections along the road.

To regenerate the models, place the following CC0 source files in a local input directory. Downloads were checked on 2026-12-15.

- Blender Studio and contributors, [Human Base Meshes 1.4.1](https://www.blender.org/download/demo-files/). Extract `human_base_meshes_bundle.blend` from the [official archive](https://mirror.blender.org/demo/asset-bundles/human-base-meshes/human-base-meshes-bundle-v1.4.1.zip). The two adult realistic meshes are simplified, dressed, painted, UV mapped and rigged.
- Rico Cilliers, [Boulder 01](https://polyhaven.com/a/boulder_01), [CC0](https://polyhaven.com/license). Save the [1K Blender file](https://dl.polyhaven.org/file/ph-assets/Models/blend/1k/boulder_01/boulder_01_1k.blend) as `boulder.blend`. A reduced version of LOD3 forms the riverbanks.

Run `blender --background --factory-startup --python-exit-code 1 --python scripts/models.py -- /path/to/inputs all` from the project root. Replace `all` with `heroes` or `world` to rebuild just those files. The command regenerates the corresponding .blend and .glb files.

## Moonford spring scene

Open `examples/ford/art/valley.blend` in Blender 4.5 to edit the crossing. The orthographic camera matches the combat view. The macOS review export also renders the whole map from above. The meshes are organized into four collections for the banks and paving, channel, orchard and meadow. The Workbench view displays painted vertex colors. The game adds moving shadows, foam, ripples, petal drift and wind. The towers and soldiers use separate `tower.blend` and `guard.blend` files.

Run this from the repository root to regenerate the scene and matching game data.

```sh
blender --background --factory-startup --python-exit-code 1 --python examples/ford/sculpt.py -- . ground
```

The meadow in the Elements prototype informed the shared color field, contact shading and layered grass. Moonford builds its own meshes in Blender. `meadow.py` samples the same color and height functions for the ground and the blades, with gaps for stonework. `crossing.py` places the paving stones, lanterns, curved lintels and lilies. `garden.py` builds the terrain and canopy from the bluffs in `banks.txt` and the trees in `grove.txt`. Both `lanes.py` and `terrain.rs` read `battlefield.txt`. Coordinates are east and south. Lanes run from teal to vermilion. Each lane lists three tower pairs (outer, inner and high ground), alternating teal and vermilion. The ground build uses `sanctuaries.py` to export the two lotus structures, the three neutral creatures and the armoured siege leader (`vanguard.blend` and `vanguard.glb`).

`citadel.py` builds a continuous meadow on both raised bases. Footpaths wear through the turf between the fountain, crystal and three earthen approaches. The parapets use staggered courses of individually modelled fieldstones with chipped edges and patches of moss. Both bases share the same materials for wood, stone, water and crystal. Team identity appears in the HUD. The `gates` row gives the three southwest crests. The opposite court is rotated 180 degrees. The `ramp` row sets deck height, ramp length, half width and wall radius. The game uses the same coordinates for movement, swept dashes, pathfinding, actor heights, effect vertices and screen-space health bars. Change the layout in `battlefield.txt` and regenerate the Blender assets together. The `bridge` row holds the bridge distance along the river and the half width of its dry deck.

Keep `roots.txt`, `assets/rushes.glb` and `assets/boughs.glb` together. Each crown and grass patch has an entry in a 128 × 128 RGBA motion texture. Red and green encode horizontal displacement, blue encodes flattening, and alpha stores the grass root elevation in half units. Alpha 255 marks a tree. The shader bends grass relative to its root on either plateau. The U coordinate controls bend strength and the exported V coordinate selects the entry. The renderer projects tile bounds for culling and sends the motion texture to `wind.vert` once per frame. All tiles use 16-bit indices. `terrain.glsl` casts shared patches of moving shade on turf and blades. `water.glsl` uses coordinates along and across the channel for the current and shore foam.

### Moonford heroes

The ten characters are original Blender 4.5 assets. Their sources are under `examples/ford/art/`. The character generator uses the mesh helpers in `scripts/models.py`. Its geometry, including bodies and faces, is constructed in Blender without a base-mesh download. `actors.py` builds the armature, animations, vertex lighting and portrait camera. `faces.py` sculpts facial features and hair. `wardrobe.py` constructs each body, costume and prop.

Run the following commands from the repository root. The first rebuilds the entire roster. The second rebuilds just the named characters.

```sh
blender --background --factory-startup --python-exit-code 1 --python examples/ford/sculpt.py -- . roster
blender --background --factory-startup --python-exit-code 1 --python examples/ford/sculpt.py -- . roster lilac ink
```

The gallery uses `assets/<name>.glb` and `assets/<name>.png` from the same rig, camera framing and first pose. Press F12 in the corresponding Blender file to see the transparent illustration with contour lines and cel shading. The animation timeline uses frames 1–31 for idle, 32–48 for running and 49–61 for the attack. Each `assets/<name>-field.glb` comes from a disposable decimated mesh with the same bones and motion. Regeneration overwrites the matching sources and exports, so keep manual edits separately or incorporate them in the generator.

The file stems, localized names and maximum horizontal reach of each pose live in `showcase.rs`. All ten combat models are selected by hero identity independently of their team or controller. The macOS review command checks the animated extents against the gallery framing and active combat collision discs. Use the review export's `icon.png` to refresh the launcher icon. The original `abilities.png` is a 4 × 3 atlas. The three 4 × 3 sheets `abilities-a.png`, `abilities-b.png` and `abilities-c.png` are the Moonford handoff artwork from `Sid9017/workdb` revision `ed6c2fb`, embedded in `tbd/2026-12-16-gizlet-hok-moonford.html` as `sheet-a` through `sheet-c`. They were converted to 640 × 480 PNGs for the HUD. The four sheets use row-major indices in `abilities.rs`. The last column of sheet A contains the camp markers. Character thumbnails are rendered from the full meshes at startup.

The `cast` argument rebuilds heroes, guards and towers. The `ground` argument rebuilds the landscape, the tower, both shrines, wildlife and the vanguard. It leaves the ten heroes and ordinary guard untouched.

### Moonford spell meshes

The eight original untextured meshes in `examples/ford/art/spellcraft.blend` provide silhouettes for the moon blade, swallow, river spirit, basalt, shard, leaf, thorn and tower lantern. The grey vertex values select colors from the runtime palette. The generator exports each object before placing it on the Blender inspection shelf.

```sh
blender --background --factory-startup --python-exit-code 1 --python examples/ford/spellcraft.py -- .
```

The field renderer reads `assets/magic/*.glb` and draws colored triangles in the same camera as the fighters. The spell shader consumes only interpolated vertex colors. Solid cores write depth, transparent trails and additive highlights respect world depth, and held previews remain visible behind actors. `spells.rs` samples the simulation's destination, path and pulse timings. The ability atlas is confined to the HUD and journal.

## Fonts and code

The [Inter and Droid Sans Fallback fonts in rayui](https://github.com/gizlet/rayui/tree/d1dc73ae36a016e53b2c6fff47f6e6becdaeac22/fonts) were subset for the HUD and Chinese text. The brush title uses a subset of [Ma Shan Zheng](https://github.com/google/fonts/tree/main/ofl/mashanzheng). The game loads Gizlet Sans from the active Runtime when present. Font notices, the raylib license and the Gizlet web shell notice are in `licenses/`. The package scripts include the device-input license.
