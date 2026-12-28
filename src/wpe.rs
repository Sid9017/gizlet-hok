//! World Physics Engine (WPE) & Game Design Invariant Gates (headless `cargo test`).

#[cfg(test)]
mod tests {
    use crate::heroes::{HEROES_50, Role, starter_heroes};
    use crate::sim::{Controls, StealthState, WorldSim};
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
            assert!((3.50..=4.10).contains(&h.speed_mps));
            assert!((1.80..=2.10).contains(&h.full_stride_m));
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
        let y_blue_nexus = terrain_y(-47.0, 47.0);
        let y_red_nexus = terrain_y(47.0, -47.0);
        assert!((y_blue_nexus - HIGH_GROUND_Y).abs() < 0.05);
        assert!((y_blue_nexus - y_red_nexus).abs() < 0.01);

        // High-ground ramp continuity: Mid-lane ramp rises monotonically without cliff steps
        let mut prev = terrain_y(-30.0, 30.0);
        for i in 1..=20 {
            let t = i as f32 / 20.0;
            let p = -30.0 - t * 14.0;
            let y = terrain_y(p, -p);
            assert!(
                y >= prev - 0.02 && (y - prev) <= 0.28,
                "Mid ramp discontinuous at step {i}: {prev} -> {y}"
            );
            prev = y;
        }
        assert!(high_ground_factor(-46.0, 46.0) > 0.99);
        assert!(river_depth(0.0, 0.0) > 0.25);
        assert_eq!(MERC_CAMPS.len(), 6);
    }

    #[test]
    fn tall_grass_22_bushes_symmetric_tall_and_stealth_rules_work() {
        let bushes = bush_zones();
        assert_eq!(bushes.len(), 22);

        for b in bushes {
            // Exact central symmetry
            let m = b.center.mirror();
            assert!(
                bushes.iter().any(|o| o.center.distance(m) < 0.05),
                "Bush {} at {:?} missing mirror",
                b.id,
                b.center
            );
            // Tall grass blade height inside every stealth bush must reach >= 1.20m
            let h = grass_height_at(b.center.x, b.center.z);
            assert!(
                (1.20..=1.65).contains(&h),
                "Bush {} center grass height {} outside tall-grass range",
                b.id,
                h
            );
        }

        // Enter bush -> immediate HiddenInBush; attack -> RevealedInBush for 2.0s -> back to Hidden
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

        // Mount increases ground speed by +30%
        sim.step(
            0.05,
            Controls {
                toggle_mount: true,
                movement: Vec2::new(1.0, -1.0).normalized(),
                ..Default::default()
            },
        );
        assert!(sim.mounted);
        assert!((sim.current_speed - hero.speed_mps * 1.30).abs() < 0.15);
    }

    #[test]
    fn all_31_reused_element_assets_exist_and_props_are_grounded() {
        let props_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/scene/props");
        for kind in AssetKind::ALL_ELEMENT_REUSE {
            let stem = kind.file_stem();
            assert!(
                props_dir.join(format!("{stem}.glb")).is_file(),
                "Missing reused element GLB: {stem}.glb"
            );
            assert!(
                props_dir.join(format!("{stem}_rgba.png")).is_file(),
                "Missing reused element RGBA AO texture: {stem}_rgba.png"
            );
        }

        let placed = build_scene_props();
        let used_kinds: HashSet<AssetKind> = placed.iter().map(|p| p.kind).collect();
        for kind in AssetKind::ALL_ELEMENT_REUSE {
            assert!(
                used_kinds.contains(&kind),
                "Reused element asset {:?} ({}) is imported but unused in world_spec!",
                kind,
                kind.file_stem()
            );
        }

        // Grounding gate: every non-floating prop sits within <= 0.06m of terrain_y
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
