//! World Physics Engine (WPE) & MOBA Spatial / Camera Invariant Gates (headless `cargo test`).

#[cfg(test)]
mod tests {
    use crate::heroes::{HEROES_50, Role, starter_heroes};
    use crate::sim::{CameraMode, Controls, StealthState, WorldSim};
    use crate::world_spec::{
        AssetKind, HIGH_GROUND_Y, MERC_CAMPS, PLAYABLE_HALF, StructureKind, TOWER_RANGE, Team,
        Vec2, build_scene_props, bush_at, bush_zones, grass_height_at, high_ground_factor,
        river_depth, structures, terrain_y,
    };
    use std::collections::HashSet;
    use std::path::Path;

    #[test]
    fn heroes_50_invariants_and_10_mirror_free_starters() {
        assert_eq!(HEROES_50.len(), 50);
        let mut ids = HashSet::new();
        for role in Role::ALL {
            let count = HEROES_50.iter().filter(|h| h.role == role).count();
            assert_eq!(count, 10, "Role {role:?} must have exactly 10 heroes");
            let s_count = HEROES_50
                .iter()
                .filter(|h| h.role == role && h.starter_10)
                .count();
            assert_eq!(s_count, 2, "Role {role:?} must have 2 launch starters");
        }
        assert_eq!(starter_heroes().len(), 10);

        for h in HEROES_50 {
            assert!(ids.insert(h.id), "Duplicate hero id {}", h.id);
            assert_eq!(h.passive_count, 1, "{} must have 1 passive", h.id);
            assert!(
                (3..=4).contains(&h.active_count),
                "{} must have 3-4 actives, got {}",
                h.id,
                h.active_count
            );
            assert!(
                h.aa_range_m < TOWER_RANGE,
                "{} AA range {} must be strictly less than tower range {}",
                h.id,
                h.aa_range_m,
                TOWER_RANGE
            );
            assert!((1.75..=2.45).contains(&h.height_m));
            assert!((5.00..=5.85).contains(&h.speed_mps));
            assert!((2.15..=2.55).contains(&h.full_stride_m));
            let cadence = h.speed_mps / h.full_stride_m;
            assert!(
                (2.00..=2.65).contains(&cadence),
                "{} running cadence {:.2} Hz outside crisp athletic range",
                h.id,
                cadence
            );
        }
    }

    #[test]
    fn map_structures_and_highground_are_strictly_symmetric() {
        let all = structures();
        let blue_towers: Vec<_> = all
            .iter()
            .filter(|s| s.team == Team::Blue && matches!(s.kind, StructureKind::Tower(_, _)))
            .collect();
        let red_towers: Vec<_> = all
            .iter()
            .filter(|s| s.team == Team::Red && matches!(s.kind, StructureKind::Tower(_, _)))
            .collect();
        assert_eq!(blue_towers.len(), 9);
        assert_eq!(red_towers.len(), 9);

        for bt in &blue_towers {
            let mirror = bt.pos.mirror();
            assert!(
                red_towers.iter().any(|rt| rt.pos.distance(mirror) < 0.01),
                "Blue tower {} at {:?} missing Red mirror at {:?}",
                bt.id,
                bt.pos,
                mirror
            );
            assert!((bt.range - TOWER_RANGE).abs() < 1e-4);
        }

        // High-ground plateau height symmetry across Blue & Red bases
        let y_blue_nexus = terrain_y(-76.5, 76.5);
        let y_red_nexus = terrain_y(76.5, -76.5);
        assert!((y_blue_nexus - HIGH_GROUND_Y).abs() < 0.05);
        assert!((y_blue_nexus - y_red_nexus).abs() < 0.01);

        // High-ground ramp continuity: Mid-lane ramp rises monotonically without cliff steps
        let mut prev = terrain_y(-46.0, 46.0);
        for i in 1..=24 {
            let t = i as f32 / 24.0;
            let p = -46.0 - t * 18.0;
            let y = terrain_y(p, -p);
            assert!(
                y >= prev - 0.02 && (y - prev) <= 0.34,
                "Mid ramp discontinuous at step {i}: {prev} -> {y}"
            );
            prev = y;
        }
        // Sunken Dota 2 mid-river stairway continuity (descends smoothly from 0.0m to -2.2m!)
        let mut r_prev = terrain_y(-18.0, 18.0);
        for i in 1..=24 {
            let t = i as f32 / 24.0;
            let p = -18.0 + t * 18.0;
            let y = terrain_y(p, -p);
            assert!(
                (y - r_prev).abs() <= 0.28,
                "Mid river stair discontinuous at step {i}: {r_prev} -> {y}"
            );
            r_prev = y;
        }
        assert!(high_ground_factor(-70.0, 70.0) > 0.99);
        assert!(river_depth(0.0, 0.0) > 0.30);
        assert_eq!(MERC_CAMPS.len(), 6);
    }

    /// Mathematical camera-projection gate: in a real MOBA (LoL / HoK / Dota 2),
    /// NO TWO TOWERS may ever appear inside the same 16:9 `MobaPlay` viewport!
    #[test]
    fn never_two_towers_in_one_moba_screen() {
        let all_towers: Vec<_> = structures()
            .into_iter()
            .filter(|s| matches!(s.kind, StructureKind::Tower(_, _)))
            .collect();

        // Project a 3D world point into 16:9 NDC [-1..1] using the exact `MobaPlay` camera
        let in_viewport = |eye: [f32; 3], target: [f32; 3], fovy_deg: f32, pt: [f32; 3]| -> bool {
            let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
            let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let cross = |a: [f32; 3], b: [f32; 3]| {
                [
                    a[1] * b[2] - a[2] * b[1],
                    a[2] * b[0] - a[0] * b[2],
                    a[0] * b[1] - a[1] * b[0],
                ]
            };
            let norm = |v: [f32; 3]| {
                let l = dot(v, v).sqrt();
                [v[0] / l, v[1] / l, v[2] / l]
            };
            let fwd = norm(sub(target, eye));
            let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
            let up = cross(right, fwd);
            let rel = sub(pt, eye);
            let z = dot(rel, fwd);
            if z <= 0.5 {
                return false;
            }
            let tan_half_y = (fovy_deg.to_radians() * 0.5).tan();
            let aspect = 16.0 / 9.0;
            let ndc_y = dot(rel, up) / (z * tan_half_y);
            let ndc_x = dot(rel, right) / (z * tan_half_y * aspect);
            ndc_x.abs() <= 1.0 && ndc_y.abs() <= 1.0
        };

        let mut sim = WorldSim::new();
        sim.camera_mode = CameraMode::MobaPlay;

        // Sweep every 2m along Mid lane, Top lane, and Bot lane!
        let mut samples = Vec::new();
        for k in -34..=34 {
            let p = k as f32 * 2.0;
            samples.push(Vec2::new(p, -p)); // Mid diagonal
            samples.push(Vec2::new(-75.0, p)); // Top West
            samples.push(Vec2::new(p, -75.0)); // Top North
            samples.push(Vec2::new(p, 75.0)); // Bot South
            samples.push(Vec2::new(75.0, p)); // Bot East
        }

        for pos in samples {
            sim.set_hero_pos(pos, 0.0);
            let (eye, target, fovy) = sim.camera_pose();
            let visible: Vec<&str> = all_towers
                .iter()
                .filter(|t| {
                    let ty = terrain_y(t.pos.x, t.pos.z) + 1.5;
                    in_viewport(eye, target, fovy, [t.pos.x, ty, t.pos.z])
                })
                .map(|t| t.id)
                .collect();
            assert!(
                visible.len() <= 1,
                "Two towers simultaneously visible in 16:9 MOBA screen at ({:.1}, {:.1}): {:?}",
                pos.x,
                pos.z,
                visible
            );
        }
    }

    #[test]
    fn tall_grass_22_bushes_symmetric_tall_and_stealth_rules_work() {
        let bushes = bush_zones();
        assert_eq!(bushes.len(), 22);

        for b in bushes {
            let m = b.center.mirror();
            assert!(
                bushes.iter().any(|o| o.center.distance(m) < 0.05),
                "Bush {} at {:?} missing mirror",
                b.id,
                b.center
            );
            let h = grass_height_at(b.center.x, b.center.z);
            assert!(
                (1.25..=1.75).contains(&h),
                "Bush {} center grass height {} outside tall-grass range",
                b.id,
                h
            );
        }

        let mut sim = WorldSim::new();
        let target_bush = bushes[0];
        sim.set_hero_pos(target_bush.center, 0.0);
        assert_eq!(bush_at(target_bush.center.x, target_bush.center.z), Some(0));
        assert_eq!(sim.stealth, StealthState::HiddenInBush(0));

        sim.step(
            0.016,
            Controls {
                attack_pulse: true,
                ..Default::default()
            },
        );
        assert_eq!(sim.stealth, StealthState::RevealedInBush(0));

        for _ in 0..45 {
            sim.step(0.05, Controls::default());
        }
        assert_eq!(sim.stealth, StealthState::HiddenInBush(0));
    }

    #[test]
    fn stride_lock_zero_slippage_and_mount_speed() {
        let mut sim = WorldSim::new();
        sim.set_hero_pos(Vec2::new(0.0, 0.0), 0.0);
        let hero = sim.hero();
        let mut total_dist = 0.0;
        let mut total_phase = 0.0;
        for _ in 0..20 {
            let before = sim.hero_pos;
            let p_before = sim.stride_phase;
            sim.step(
                0.05,
                Controls {
                    movement: Vec2::new(1.0, -1.0).normalized(),
                    ..Default::default()
                },
            );
            total_dist += before.distance(sim.hero_pos);
            let mut dp = sim.stride_phase - p_before;
            if dp < 0.0 {
                dp += 1.0;
            }
            total_phase += dp;
        }
        let expected_phase = total_dist / hero.full_stride_m;
        assert!(
            (total_phase - expected_phase).abs() < 0.02,
            "Stride phase drift: got {total_phase}, expected {expected_phase}"
        );

        sim.step(
            0.05,
            Controls {
                toggle_mount: true,
                movement: Vec2::new(1.0, -1.0).normalized(),
                ..Default::default()
            },
        );
        assert!(sim.mounted);
        assert!((sim.current_speed - hero.speed_mps * 1.30).abs() < 0.18);
    }

    #[test]
    fn battlefield_has_no_chime_disc_clutter_and_props_are_grounded() {
        let props_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/scene/props");
        let placed = build_scene_props();

        // Chime discs must NEVER appear on the playable battlefield (Hero Select stage renders its pedestal dynamically)
        assert!(
            !placed.iter().any(|p| p.kind == AssetKind::Elem56ChimePad),
            "56_pentatonic_chime_pad must not be placed on the playable MOBA battlefield"
        );

        // EVERY placed prop on the entire battlefield (31 reused element + 18 local gizmodel GLBs)
        // must have both `.glb` and Cycles AO `_rgba.png` on disk — ZERO procedural stand-ins!
        for p in &placed {
            let stem = p.kind.file_stem();
            assert!(
                props_dir.join(format!("{stem}.glb")).is_file(),
                "Missing battlefield GLB: {stem}.glb"
            );
            assert!(
                props_dir.join(format!("{stem}_rgba.png")).is_file(),
                "Missing battlefield Cycles RGBA AO texture: {stem}_rgba.png"
            );
        }

        for p in &placed {
            if !p.floating && p.x.abs() <= PLAYABLE_HALF && p.z.abs() <= PLAYABLE_HALF {
                let ground = terrain_y(p.x, p.z);
                assert!(
                    (p.y - ground).abs() <= 0.06,
                    "Prop {:?} at ({}, {}) ungrounded: y={} vs ground={}",
                    p.kind,
                    p.x,
                    p.z,
                    p.y,
                    ground
                );
            }
        }
    }
}
