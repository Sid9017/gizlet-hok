use crate::matchplay::{P, SITES, along, normal};
use std::sync::OnceLock;

// Round up the widest ground-plane projections of the exported models,
// including their clothing and equipment, at the scales used in combat.
pub const HERO: f32 = 39.;
pub const SOLDIER: f32 = 10.;
const TOWER: f32 = 32.;

// Trunks and solid architecture sit inside the bank outlines. Keep
// explicit radii for trunks that grow out toward the edge of a ledge.
fn trunks() -> &'static [(P, f32)] {
    static DATA: OnceLock<Vec<(P, f32)>> = OnceLock::new();
    DATA.get_or_init(|| {
        include_str!("grove.txt")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
            .map(|line| {
                let mut row = line
                    .split_whitespace()
                    .skip(1)
                    .map(|v| v.parse::<f32>().unwrap());
                (
                    P(row.next().unwrap(), row.next().unwrap()),
                    row.next().unwrap() * 15.,
                )
            })
            .collect()
    })
}
fn banks() -> &'static [Vec<P>] {
    static DATA: OnceLock<Vec<Vec<P>>> = OnceLock::new();
    DATA.get_or_init(|| {
        include_str!("banks.txt")
            .lines()
            .map(|line| {
                let points: Vec<f32> = line
                    .split_whitespace()
                    .map(|x| x.parse().unwrap())
                    .collect();
                assert!(points.len() >= 6 && points.len().is_multiple_of(2));
                points
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| P(p[0], p[1]))
                    .collect()
            })
            .collect()
    })
}

fn edges(points: &[P]) -> impl Iterator<Item = (P, P)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

fn blocking_normal(p: P, radius: f32) -> Option<P> {
    if p.0.abs() > 284. - radius {
        return Some(P(-p.0.signum(), 0.));
    }
    if p.1.abs() > 212. - radius {
        return Some(P(0., -p.1.signum()));
    }
    for site in SITES {
        let d = p - site;
        if d.dot(d) < (TOWER + radius).powi(2) {
            return Some(d.unit());
        }
    }
    for &(center, r) in trunks() {
        let d = p - center;
        if d.dot(d) < (r + radius).powi(2) {
            return Some(d.unit());
        }
    }
    for bank in banks() {
        let mut inside = false;
        for (a, b) in edges(bank) {
            let axis = b - a;
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) * axis.0 / axis.1 {
                inside = !inside;
            }
            let nearest = a + axis * ((p - a).dot(axis) / axis.dot(axis)).clamp(0., 1.);
            let dist = p - nearest;
            if dist.dot(dist) < radius * radius {
                return Some(dist.unit());
            }
        }
        if inside {
            return Some(P::default());
        }
    }
    None
}

// The swept disc must also miss the rounded tips of walls. Endpoint tests
// alone let a fast diagonal movement clip a corner even with substeps.
fn clear_segment(a: P, b: P, radius: f32) -> bool {
    if blocking_normal(b, radius).is_some() {
        return false;
    }
    if SITES.iter().any(|&s| along(a, b, s) < TOWER + radius) {
        return false;
    }
    if trunks().iter().any(|&(p, r)| along(a, b, p) < radius + r) {
        return false;
    }
    for polygon in banks() {
        for (x, y) in edges(polygon) {
            let opposite = |p: P, q: P, r: P, s: P| {
                let n = normal(q - p);
                n.dot(r - p) * n.dot(s - p) < 0.
            };
            if along(a, b, x) < radius || opposite(a, b, x, y) && opposite(x, y, a, b) {
                return false;
            }
        }
    }
    true
}

pub fn motion(from: P, delta: P, radius: f32, slide: bool) -> P {
    let mut current = from;
    let count = (delta.len() / 4.).ceil().max(1.);
    let step = delta * (1. / count);
    for _ in 0..count as usize {
        let next = current + step;
        if clear_segment(current, next, radius) {
            current = next;
            continue;
        }
        if slide && let Some(n) = blocking_normal(next, radius) {
            let tangent = current + (step - n * step.dot(n));
            if clear_segment(current, tangent, radius) {
                current = tangent;
                continue;
            }
        }
        let mut high = next;
        for _ in 0..7 {
            let middle = (current + high) * 0.5;
            if clear_segment(current, middle, radius) {
                current = middle;
            } else {
                high = middle;
            }
        }
        break;
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neither_unit_type_can_cross_a_bank_or_clip_an_endcap() {
        for radius in [HERO, SOLDIER] {
            for bank in banks() {
                for (a, b) in edges(bank) {
                    let middle = (a + b) * 0.5;
                    let dir = normal((b - a).unit());
                    for sign in [-1., 1.] {
                        let origin = middle + dir * (sign * (radius + 8.));
                        if blocking_normal(origin, radius).is_some() {
                            continue;
                        }
                        let hit = motion(origin, dir * (-sign * 140.), radius, false);
                        assert!(blocking_normal(hit, radius).is_none());
                        assert!((hit - origin).len() < 8.1);
                    }
                }
            }
            for i in 0..180 {
                let angle = i as f32 * 0.034906585;
                let end = motion(
                    P::default(),
                    P(angle.cos(), angle.sin()) * 580.,
                    radius,
                    false,
                );
                assert!(clear_segment(P::default(), end, radius));
            }
        }
    }
    #[test]
    fn tower_and_wall_have_clearance_for_heroes_and_soldiers() {
        for r in [HERO, SOLDIER] {
            for axis in [P(1., 0.), P(-1., 0.), P(0., 1.), P(0., -1.)] {
                let at = motion(P::default(), axis * 480., r, false);
                assert!(at.len() > 70. && at.len() < 172.);
                assert!(blocking_normal(at, r).is_none());
            }
            for tower in SITES {
                let end = motion(P::default(), tower * 1.4, r, false);
                assert!((end - tower).len() >= TOWER + r - 0.001);
                assert!((end - tower).len() < TOWER + r + 1.);
            }
        }
    }
    #[test]
    fn all_agents_survive_collision_checks_through_a_match() {
        let mut g = crate::matchplay::Match::new(false);
        for i in 0..2702 {
            let a = i as f32 * 0.012;
            let input = crate::matchplay::Input {
                motion: P(a.cos(), a.sin()),
                press: [false, false, i % 122 == 0, false],
                ..Default::default()
            };
            g.step(1. / 30., input);
            for unit in g.units {
                assert!(
                    blocking_normal(unit.pos, HERO).is_none(),
                    "{i} {:?}",
                    unit.pos
                );
            }
            for m in &g.army {
                assert!(blocking_normal(m.pos, SOLDIER).is_none(), "{i} {:?}", m.pos);
            }
        }
        assert!(g.over.is_some());
    }
}
