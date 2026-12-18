use super::*;
use crate::showcase::HEROES;

fn press(slot: usize) -> Input {
    let mut i = Input::default();
    i.press[slot] = true;
    i.down[slot] = true;
    i
}

#[test]
fn pick_any_hero_and_preview_all_forty_moves_without_ticking_the_game() {
    let mut icons = std::collections::HashSet::new();
    for (pick, kit) in KITS.iter().enumerate() {
        let mut g = Match::new(true);
        g.step(
            0.05,
            Input {
                inspect: true,
                ..Input::default()
            },
        );
        for _ in 0..pick {
            g.step(
                0.05,
                Input {
                    change: 1,
                    ..Input::default()
                },
            );
        }
        assert_eq!(g.chosen, pick);
        for (slot, s) in kit.iter().enumerate() {
            assert!(icons.insert(s.icon));
            g.step(0.03, press(slot));
            let trial = g.trial.as_ref().unwrap();
            assert_eq!(trial.units[0].hero, pick);
            assert_eq!(trial.spells[0].spell, s.spell, "{pick} / {slot}");
            assert_eq!(trial.units[0].cooldown[slot], s.cooldown);
            for _ in 0..88 {
                g.step(1. / 30., Input::default());
            }
            assert!(g.trial.is_none() && g.gallery && g.time == 0.);
        }
        g.step(
            0.01,
            Input {
                start: true,
                ..Input::default()
            },
        );
        assert_eq!(g.units[0].hero, pick);
        assert!(!g.auto && !g.gallery);
        let mut roster = g.units.map(|u| u.hero);
        roster.sort();
        assert_eq!(roster, std::array::from_fn(|i| i));
        for team in 0..2 {
            let mut roles = std::collections::HashSet::new();
            for u in g.units.iter().skip(team).step_by(2) {
                assert!(roles.insert(HEROES[u.hero].role));
                assert!((u.pos - map().well[team]).len() < 100.);
                assert!(terrain::open(u.pos, HERO));
            }
            assert_eq!(roles.len(), 5);
        }
    }
    assert_eq!(icons.len(), 40);
}

#[test]
fn both_teams_meet_on_every_lane_without_hitting_a_wall() {
    let mut g = Match::new(false);
    let mut met = [false; 3];
    for _ in 0..705 {
        g.update_army(1. / 30.);
        g.effects(1. / 30.);
        for m in &g.army {
            assert!(terrain::open(m.pos, terrain::SOLDIER), "{:?}", m.pos);
            if m.hp < m.max_hp() {
                met[m.lane] = true;
            }
        }
    }
    assert_eq!(met, [true; 3]);
}

#[test]
fn a_tower_focuses_soldiers_and_stops_shooting_when_destroyed() {
    let mut g = Match::new(false);
    g.army.truncate(1);
    let site = map().towers[1];
    g.units[0].pos = site + P(0., 82.);
    g.army[0].pos = site + P(0., 123.);
    g.update_army(0.);
    let target = g.spells.iter().find(|f| f.from == site).unwrap().target;
    assert_eq!(target, Some(Target::Soldier(g.army[0].serial)));
    g.spells.clear();
    g.tower[1] = 0.;
    g.update_army(1.);
    assert!(!g.spells.iter().any(|f| f.from == site));
}

#[test]
fn layered_gates_timeout_and_rematch_reset() {
    for team in 0..2 {
        let mut g = Match::start(9, false);
        let outer = team + terrain::PER_LANE;
        let inner = outer + 2;
        let gate = inner + 2;
        assert!(!g.exposed(inner) && !g.vulnerable(team));
        g.launch(
            Spell::Blast,
            map().towers[inner],
            map().towers[inner],
            1 - team,
        );
        g.launch(Spell::Blast, map().core[team], map().core[team], 1 - team);
        g.effects(0.8);
        assert_eq!(g.tower[inner], BASE_HP);
        assert_eq!(g.core[team], CORE_HP);
        g.tower[outer] = 0.;
        g.step(0.03, Input::default());
        assert!(g.exposed(inner) && !g.vulnerable(team) && g.over.is_none());
        assert!(!g.exposed(gate));
        g.tower[inner] = 0.;
        assert!(g.exposed(gate) && !g.vulnerable(team));
        g.launch(Spell::Blast, map().core[team], map().core[team], 1 - team);
        g.effects(0.9);
        assert_eq!(g.core[team], CORE_HP);
        g.tower[gate] = 0.;
        assert!(g.vulnerable(team));
        g.core[team] = 1.;
        g.launch(Spell::Blast, map().core[team], map().core[team], 1 - team);
        g.effects(0.84);
        g.step(0.03, Input::default());
        assert_eq!(g.over, Some(if team == 0 { -1 } else { 1 }));
        g.step(
            0.03,
            Input {
                start: true,
                ..Input::default()
            },
        );
        assert_eq!(g.units[0].hero, 9);
        assert_eq!(g.core, [CORE_HP; 2]);
        assert_eq!(g.tower, [BASE_HP; TOWERS]);
        assert_eq!(g.units[0].cooldown, [0.; 4]);
        assert!(g.over.is_none() && g.time == 0. && g.army.len() == 18);
    }
    for (core, tower, kills, result) in [
        (1., 0., 2, -1),
        (0., 1., 2, -1),
        (0., 0., 2, 1),
        (0., 0., 0, 0),
    ] {
        let mut g = Match::new(false);
        g.core[0] -= core;
        g.tower[0] -= tower;
        g.score[0] = kills;
        g.time = TIME;
        g.step(0., Input::default());
        assert_eq!(g.over, Some(result));
    }
}

#[test]
fn fountain_heals_only_its_allies_and_respawns_the_same_pick() {
    let mut g = Match::start(7, false);
    for u in &mut g.units[..2] {
        u.pos = map().well[0];
        u.hp = 100.;
    }
    g.advance_units(0.5);
    assert!(g.units[0].hp > 100. && g.units[1].hp == 100.);
    g.units[0].hp = 0.;
    g.units[0].respawn = 0.21;
    g.units[0].pos = map().core[1];
    g.advance_units(0.25);
    assert_eq!(g.units[0].hero, 7);
    assert!((g.units[0].pos - map().well[0]).len() < 100.);
    assert_eq!(g.units[0].hp, PLAYER_HP);
}

#[test]
fn invalid_friend_target_and_missing_anchors_cost_nothing() {
    let mut g = Match::start(7, false);
    g.control(press(0), 0.01);
    let Some(Target::Hero(i)) = g.aim.unwrap().target else {
        panic!()
    };
    assert_eq!(side(i), 0);
    g.units[i].pos = map().core[1];
    g.control(Input::default(), 0.01);
    assert!(g.spells.is_empty() && g.units[0].cooldown[0] == 0.);
    for (pick, slot) in [(5, 1), (8, 2)] {
        let mut g = Match::start(pick, false);
        g.control(press(slot), 0.01);
        g.control(Input::default(), 0.01);
        assert!(g.spells.is_empty() && g.units[0].cooldown[slot] == 0.);
        let origin = P(-58., 54.);
        let anchor = P(76., -37.);
        g.units[0].pos = origin;
        g.units[0].anchor = Some(anchor);
        g.control(press(slot), 0.01);
        g.control(Input::default(), 0.01);
        assert!(g.units[0].anchor.is_none());
        assert_eq!(g.spells[0].from, anchor);
        assert_eq!(g.spells[0].to, origin);
        assert_eq!(g.units[0].pos, if pick == 8 { anchor } else { origin });
    }
}
#[test]
fn camp_leash_last_hit_rewards_and_one_wave_shield() {
    let mut g = Match::new(false);
    g.units[0].hp = 95.;
    for i in [0, 2, 8] {
        let p = g.camps[i].pos;
        g.units[0].pos = p;
        g.fire(Source::Hero(0), p, Target::Camp(i), 0, Some(0), 31.);
        g.effects(0.21);
        assert!(g.camps[i].hp < g.camps[i].max);
        g.units[0].pos = map().well[0];
        g.update_camps(0.2);
        assert_eq!(g.camps[i].hp, g.camps[i].max);
        g.units[0].pos = p;
        for id in [0, 1] {
            g.fire(
                Source::Hero(id),
                p,
                Target::Camp(i),
                side(id),
                Some(id),
                400.,
            );
        }
        g.effects(0.21);
        assert!(g.camps[i].hp == 0. && g.camps[i].respawn > 0.);
        g.update_camps(66.);
        assert_eq!(g.camps[i].hp, g.camps[i].max);
    }
    assert!(g.units[0].hp > 95. && g.units[0].sprint > 0.);
    g.army.clear();
    g.spawn();
    assert_eq!(
        g.army
            .iter()
            .filter(|m| m.shield > 0. && m.team == 0)
            .count(),
        9
    );
    assert_eq!(
        g.army
            .iter()
            .filter(|m| m.shield > 0. && m.team == 1)
            .count(),
        0
    );
    g.army.clear();
    g.spawn();
    assert!(g.army.iter().all(|m| m.shield == 0.));
}

#[test]
fn distant_heavy_impacts_do_not_shake_the_players_screen() {
    let mut g = Match::new(false);
    g.units[1].pos = P::default();
    let mut f = Fx::new(Spell::Blast, P(23., 22.), P::default(), 0);
    f.owner = Some(2);
    g.spells.push(f);
    g.effects(0.81);
    assert!(g.units[1].hp < PLAYER_HP && g.hit_stop == 0. && g.shake == 0.);
}

#[test]
fn five_positions_complete_a_match_with_nine_bots() {
    for pick in [0, 1, 2, 5, 8] {
        let mut g = Match::start(pick, false);
        let mut advanced = [false; COUNT];
        let mut max_army = 0;
        let mut cleared = false;
        for tick in 0..6400 {
            let dt = 1. / 15.;
            let u = g.units[0];
            let dir = terrain::along_lane(u.lane(), 0, u.pos, 112.) - u.pos;
            let mut input = Input {
                motion: dir.unit(),
                attack: true,
                ..Input::default()
            };
            if tick % 21 == 0 {
                input.press[(tick / 21) % 4] = true;
            }
            g.time += dt;
            g.simulate(input, dt);
            max_army = max_army.max(g.army.len());
            cleared |= g.camps.iter().any(|c| c.hp == 0.);
            if tick % 15 == 0 {
                for (i, u) in g.units.iter().enumerate() {
                    advanced[i] |= (u.pos - map().well[side(i)]).len() > 420.;
                    assert!(
                        terrain::open(u.pos, HERO),
                        "pick {pick} tick {tick} actor {i} at {:?}",
                        u.pos
                    );
                }
            }
            if g.over.is_some() {
                break;
            }
        }
        println!(
            "pick {pick} result {:?} at {:.1}s kills {:?} cores {:?} towers {:?} peak troops {max_army} advanced {advanced:?} jungle {cleared}",
            g.over, g.time, g.score, g.core, g.tower
        );
        assert!(g.over.is_some() && g.time <= TIME + 0.1);
        assert!(advanced[1..].iter().all(|&v| v));
        assert!(g.tower.contains(&0.) && cleared);
        assert!(max_army < 135);
    }
}

#[test]
fn a_shared_shield_only_copies_once_and_breaks_out_of_range() {
    let mut g = Match::start(7, false);
    g.units[0].pos = P(-53., 24.);
    g.units[2].pos = P(56., -21.);
    for slot in [1, 0] {
        let aim = g.aim_at(0, slot, Some(Target::Hero(2)), P::default());
        assert!(g.cast(0, aim));
        g.effects(0.2);
    }
    assert_eq!(g.units[2].shield, 47.);
    assert_eq!(g.units[0].shield, 47. * 0.45);
    assert_eq!(g.units[2].link, Some(0));
    g.units[2].pos = map().well[0];
    g.advance_units(0.1);
    assert!(g.units[2].link.is_none() && g.units[0].link.is_none());
}

#[test]
fn the_wall_only_intercepts_incoming_projectiles() {
    let mut g = Match::start(4, false);
    g.units[0].pos = P(-91., 0.);
    g.units[1].pos = P(85., 0.);
    let aim = g.aim_at(0, 1, None, P(1., 0.));
    assert!(g.cast(0, aim));
    g.effects(0.21);
    for i in [0, 1] {
        g.fire(
            Source::Hero(g.units[i].hero),
            g.units[i].pos,
            Target::Hero(1 - i),
            side(i),
            Some(i),
            25.,
        );
    }
    g.effects(0.2);
    assert_eq!(g.units[0].hp, PLAYER_HP);
    assert_eq!(g.units[1].hp, PLAYER_HP - 25.);
}

#[test]
fn healing_and_ally_only_spells_respect_team_and_full_health() {
    let mut g = Match::start(2, false);
    for i in 0..3 {
        g.units[i].pos = P(0., i as f32 * 23.);
        g.units[i].hp = 156.;
    }
    let aim = g.aim_at(0, 0, None, P::default());
    assert!(g.cast(0, aim));
    g.effects(0.46);
    assert_eq!(g.units[0].hp, 174.);
    assert_eq!(g.units[1].hp, 156.);
    assert_eq!(g.units[2].hp, 174.);
    let aim = g.aim_at(0, 1, Some(Target::Hero(1)), P::default());
    assert!(!g.cast(0, aim));
    assert_eq!(g.units[0].cooldown[1], 0.);
}

#[test]
fn dash_preview_and_release_use_the_same_obstacle_for_every_hero() {
    for (pick, slot) in [(0, 2), (1, 2), (5, 2), (9, 1)] {
        let mut g = Match::start(pick, false);
        g.units[0].pos = P(78., 0.);
        let aim = g.aim_at(0, slot, None, P(1., 0.));
        let expected = aim.point(g.units[0].pos);
        assert!(g.cast(0, aim));
        assert_eq!(g.units[0].pos, expected);
        assert!(terrain::open(expected, HERO));
        assert!(expected.0 < 135.);
    }
}

#[test]
fn losing_a_lock_with_stick_held_does_not_redirect_to_another_ally() {
    let mut g = Match::start(7, false);
    let mut input = press(0);
    input.look = P(0., 1.);
    g.control(input, 0.02);
    let Some(Target::Hero(i)) = g.aim.unwrap().target else {
        panic!()
    };
    g.units[i].hp = 0.;
    input.press = [false; 4];
    g.control(input, 0.02);
    input.down = [false; 4];
    g.control(input, 0.02);
    assert!(g.aim.is_none() && g.spells.is_empty());
    assert_eq!(g.units[0].cooldown[0], 0.);
}

#[test]
fn only_the_lane_with_a_broken_gate_sends_a_vanguard_on_the_next_wave() {
    for team in 0..2 {
        for lane in 0..3 {
            let mut g = Match::new(false);
            let start = lane * terrain::PER_LANE + team;
            for tier in 0..3 {
                let current = start + 2 * tier;
                assert!(g.exposed(current));
                for next in (current + 2..start + terrain::PER_LANE).step_by(2) {
                    assert!(!g.exposed(next));
                    assert!(g.position(Target::Tower(next)).is_none());
                }
                assert!(!g.vulnerable(team));
                // Drive the actual damage path for every tier.
                let p = map().towers[current];
                g.tower[current] = 1.;
                g.fire(Source::Troop, p, Target::Tower(current), 1 - team, None, 9.);
                g.effects(0.23);
                assert_eq!(g.tower[current], 0.);
            }
            assert!(g.breached(team, lane) && g.vulnerable(team));
            assert!(!g.vulnerable(1 - team));
            assert!(!g.army.iter().any(|m| m.vanguard));
            for _ in 0..2 {
                g.army.clear();
                g.spawn();
                assert_eq!(g.army.len(), 18);
                let v: Vec<_> = g.army.iter().filter(|m| m.vanguard).collect();
                assert_eq!(v.len(), 1);
                assert_eq!((v[0].team, v[0].lane), (1 - team, lane));
                assert!(v[0].hp > SOLDIER_HP && v[0].damage() > 9.);
            }
            g.over = Some(1);
            g.step(
                0.01,
                Input {
                    start: true,
                    ..Default::default()
                },
            );
            assert!(!g.army.iter().any(|m| m.vanguard));
            assert!(!g.vulnerable(team));
        }
    }
}

#[test]
fn both_forts_have_room_to_fight_outside_the_fountain() {
    let g = Match::new(false);
    let reach = g.units.iter().map(Unit::range).fold(0., f32::max);
    for t in 0..2 {
        let w = map().well[t];
        let c = map().core[t];
        let gap = (w - c).len();
        assert!((350. ..=380.).contains(&gap));
        assert!(gap - 107. > reach + 49.);
        for j in 0..10 {
            let theta = TAU * j as f32 / 10.;
            let p = c + P(theta.cos(), theta.sin()) * 154.;
            assert!(terrain::open(p, HERO));
            assert_eq!(terrain::elevation(p), terrain::elevation(c));
            assert!((w - p).len() > 107.);
        }
    }
}

#[test]
fn each_captain_walks_through_the_opposite_gate_and_hits_the_core() {
    for team in 0..2 {
        for lane in 0..3 {
            let mut g = Match::new(false);
            g.tower.fill(0.);
            for u in &mut g.units {
                u.hp = 0.;
            }
            g.army.clear();
            g.spawn();
            g.army
                .retain(|m| m.team == team && m.lane == lane && m.vanguard);
            assert_eq!(g.army.len(), 1);
            let mut crossed = false;
            for _ in 0..1750 {
                g.update_army(1. / 30.);
                g.effects(1. / 30.);
                let p = g.army[0].pos;
                crossed |= terrain::elevation(p) == 0.;
                if g.core[1 - team] < CORE_HP {
                    break;
                }
            }
            assert!(crossed);
            assert!(
                g.core[1 - team] < CORE_HP,
                "lane {lane} team {team} at {:?}",
                g.army[0].pos
            );
            assert!(terrain::elevation(g.army[0].pos) > 0.);
        }
    }
}
