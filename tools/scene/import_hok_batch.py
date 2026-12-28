#!/usr/bin/env python3
"""
Batch pure-matte Cycles-AO importer for `gizmodel` 3D assets into `gizlet-hok`.

Takes raw 40K GLBs produced by local `gizmodel` (`triposg+hy2.1`), runs `import_prop.py`
via Blender 5.1 (Cycles Metal GPU) to weld seams, decimate to Gizlet OS / Desktop triangle
budgets, normalize Y-up meter bounds & bottom-center pivot `(0, 0, 0)`, and bake delighted
pure-matte albedo + raytraced Cycles Ambient Occlusion into `<stem>_rgba.png` + `<stem>.glb`.

Usage:
  python3 tools/scene/import_hok_batch.py --gizmodel-out <batch_out_dir>
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
IMPORT_PROP = REPO_ROOT / "tools" / "scene" / "import_prop.py"
OUT_PROPS = REPO_ROOT / "assets" / "scene" / "props"

# (asset_stem, target_tris, axis, size_m, rot_y_deg, tex_size, sink_z_m)
HOK_ASSET_SPECS = [
    ("bb01_blue_tower_obelisk", 5400, "y", 7.00, 0.0, 1024, 0.0),
    ("bb02_blue_nexus_monolith", 6000, "max_xz", 6.80, 0.0, 1024, 1.42),
    ("bb03_blue_fountain_shrine", 5400, "max_xz", 7.40, 0.0, 1024, 0.0),
    ("bb04_blue_highground_gate", 3200, "y", 4.00, 0.0, 1024, 0.0),
    ("rb01_red_tower_steam", 5400, "y", 7.00, 0.0, 1024, 0.0),
    ("rb02_red_nexus_furnace", 6000, "max_xz", 6.80, 0.0, 1024, 1.54),
    ("rb03_red_forge_fountain", 5400, "max_xz", 7.40, 0.0, 1024, 0.0),
    ("rb04_red_highground_gate", 3200, "y", 4.00, 0.0, 1024, 0.0),
    ("re01_red_brick_wall_segment", 2800, "max_xz", 4.60, 0.0, 1024, 0.0),
    ("re02_red_iron_stair_ramp", 3000, "max_xz", 5.00, 0.0, 1024, 0.0),
    ("re03_red_truss_river_bridge", 4400, "max_xz", 11.20, 90.0, 1024, 0.0),
    ("re04_red_steam_chimney_tower", 4000, "y", 8.40, 0.0, 1024, 0.0),
    ("re05_red_slag_cliff_buttress", 3000, "max_xz", 3.90, 0.0, 1024, 0.0),
    ("re06_red_iron_pipe_arch", 4000, "max_xz", 4.20, 0.0, 1024, 0.0),
    ("re07_red_coal_slag_boulder", 2400, "max_xz", 1.85, 0.0, 512, 0.0),
    ("re09_red_furnace_lamp_post", 2600, "y", 2.15, 0.0, 512, 0.0),
    ("re10_red_charred_ironwood_tree", 4800, "y", 5.20, 0.0, 1024, 0.0),
    ("pr01_red_steam_healing_valve", 2800, "y", 1.45, 0.0, 512, 0.0),
]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--gizmodel-out", required=True, type=Path, help="gizmodel batch output directory")
    ap.add_argument("--blender", default="/Applications/Blender.app/Contents/MacOS/Blender")
    ap.add_argument("--only", default="", help="Comma-separated asset stems to import")
    ap.add_argument("--force", action="store_true", help="Re-import even if output already exists")
    args = ap.parse_args()

    blender = args.blender if Path(args.blender).is_file() else "blender"
    only = {s.strip() for s in args.only.split(",") if s.strip()}
    imported = 0
    skipped = 0

    for stem, tris, axis, size_m, rot_y, tex_size, sink_z in HOK_ASSET_SPECS:
        if only and stem not in only:
            continue
        raw_glb = args.gizmodel_out / "glb_40k" / f"{stem}.glb"
        if not raw_glb.is_file():
            raw_glb = args.gizmodel_out / "glb_lowpoly" / f"{stem}.glb"
        if not raw_glb.is_file():
            print(f"[SKIP] Missing gizmodel output for {stem}", flush=True)
            skipped += 1
            continue
        dst_glb = OUT_PROPS / f"{stem}.glb"
        dst_png = OUT_PROPS / f"{stem}_rgba.png"
        if not args.force and dst_glb.is_file() and dst_png.is_file():
            print(f"[KEEP] {stem} already imported", flush=True)
            continue

        cmd = [
            blender,
            "--background",
            "--python-exit-code",
            "1",
            "--python",
            str(IMPORT_PROP),
            "--",
            "--id",
            stem,
            "--input",
            str(raw_glb),
            "--tris",
            str(tris),
            "--axis",
            axis,
            "--size",
            str(size_m),
            "--rot-y",
            str(rot_y),
            "--tex-size",
            str(tex_size),
            "--cull-interior",
            "--sink-z",
            str(sink_z),
            "--out-dir",
            str(OUT_PROPS),
        ]
        print(f"[IMPORT] {stem} ({raw_glb.name}) -> {tris} tris, {axis}={size_m}m", flush=True)
        subprocess.run(cmd, check=True)
        imported += 1

    print(f"Done: imported={imported}, missing={skipped}", flush=True)


if __name__ == "__main__":
    main()
