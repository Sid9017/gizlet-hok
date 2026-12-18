//! The Blender generator and simulation read the same ground coordinates.
use crate::matchplay::{P, along, mix, normal};
use std::{collections::BinaryHeap, sync::OnceLock};

pub const HERO: f32 = 39.;
pub const SOLDIER: f32 = 10.;
pub const PER_LANE: usize = 6;
pub const TOWERS: usize = 3 * PER_LANE;
pub const fn high_tower(i: usize) -> bool {
    i % PER_LANE >= PER_LANE - 2
}

#[derive(Clone, Copy)]
struct Wall {
    a: P,
    b: P,
    radius: f32,
    axis: P,
}
impl Wall {
    fn new(a: P, b: P, radius: f32) -> Self {
        Self {
            a,
            b,
            radius,
            axis: normal((b - a).unit()),
        }
    }
}

pub struct Citadel {
    pub gates: [P; 3],
    height: f32,
    run: f32,
    half: f32,
    walls: Vec<Wall>,
}

impl Citadel {
    fn new(bounds: P, gates: [P; 3], ramp: [P; 2]) -> Self {
        let [north, mid, east] = gates;
        let [P(height, run), P(half, rail)] = ramp;
        let corners = [
            P(-bounds.0 - 57., north.1),
            P(mid.0 - mid.1 + north.1, north.1),
            P(east.0, mid.1 - mid.0 + east.0),
            P(east.0, bounds.1 + 57.),
        ];
        let mut walls = vec![];
        for sign in [1., -1.] {
            for (i, edge) in corners.windows(2).enumerate() {
                let axis = (edge[1] - edge[0]).unit();
                let exit = P(axis.1, -axis.0);
                let left = gates[i] - axis * half;
                let right = gates[i] + axis * half;
                for (a, b) in [(edge[0], left), (right, edge[1])] {
                    walls.push(Wall::new(a * sign, b * sign, rail));
                }
                for p in [left, right] {
                    let start = p * sign - axis * ((p - gates[i]).dot(axis).signum() * sign * 6.);
                    walls.push(Wall::new(start, start + exit * (run * sign), 11.));
                }
            }
        }
        Self {
            gates,
            height,
            run,
            half,
            walls,
        }
    }
    // Transform both forts into the southwest court's local coordinates.
    // Only the three graded approaches interpolate between the two levels.
    pub fn elevation(&self, p: P) -> f32 {
        let p = if p.0 < 0. { p } else { p * (-1.) };
        let [north, mid, east] = self.gates;
        if p.0 > east.0 + self.run || p.1 < north.1 - self.run {
            return 0.;
        }
        if p.0 <= east.0 && p.1 >= north.1 && p.0 - p.1 <= mid.0 - mid.1 {
            return self.height;
        }
        for (gate, axis) in self.gates.into_iter().zip([
            P(0., -1.),
            P(1., -1.) * std::f32::consts::FRAC_1_SQRT_2,
            P(1., 0.),
        ]) {
            let d = p - gate;
            let along = d.dot(axis);
            if along >= 0. && along <= self.run && d.dot(normal(axis)).abs() <= self.half {
                return self.height * (1. - along / self.run);
            }
        }
        0.
    }
}

pub fn elevation(p: P) -> f32 {
    map().citadel.elevation(p)
}

pub const CAMPS: usize = 9;
pub struct Battlefield {
    pub bounds: P,
    pub bridge: P,
    pub citadel: Citadel,
    pub well: [P; 2],
    pub core: [P; 2],
    pub roads: [[P; 9]; 3],
    pub towers: [P; TOWERS],
    pub camps: [P; CAMPS],
    solids: Vec<(P, f32)>,
}
pub fn map() -> &'static Battlefield {
    static FIELD: OnceLock<Battlefield> = OnceLock::new();
    FIELD.get_or_init(|| {
        fn points<const N: usize>(key: &str) -> [P; N] {
            let values: Vec<f32> = include_str!("battlefield.txt")
                .lines()
                .filter(|l| l.split_whitespace().next() == Some(key))
                .flat_map(|l| l.split_whitespace().skip(1))
                .map(|v| v.parse().unwrap())
                .collect();
            assert_eq!(values.len(), N * 2);
            std::array::from_fn(|i| P(values[2 * i], values[2 * i + 1]))
        }
        let towers = points("towers");
        let mut solids: Vec<_> = towers.iter().map(|&p| (p, 32.)).collect();
        for (source, skip, scale) in [
            (include_str!("banks.txt"), 0, 1.),
            (include_str!("grove.txt"), 1, 15.),
        ] {
            for line in source
                .lines()
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
            {
                let mut numbers = line
                    .split_whitespace()
                    .skip(skip)
                    .map(|v| v.parse::<f32>().unwrap());
                let p = P(numbers.next().unwrap(), numbers.next().unwrap());
                let radius = numbers.next().unwrap() * scale;
                if !solids.iter().any(|&(q, r)| (q - p).len() + radius <= r) {
                    solids.push((p, radius));
                }
            }
        }
        let bounds = points::<1>("bounds")[0];
        let citadel = Citadel::new(bounds, points("gates"), points("ramp"));
        // Round caps complete the swept side tests at the ends of the walls.
        for w in &citadel.walls {
            solids.extend([(w.a, w.radius), (w.b, w.radius)]);
        }
        Battlefield {
            bounds,
            bridge: points::<1>("bridge")[0],
            citadel,
            well: points("well"),
            core: points("core"),
            roads: [points("top"), points("mid"), points("bot")],
            towers,
            camps: points("camps"),
            solids,
        }
    })
}

pub fn route(lane: usize, team: usize) -> [P; 9] {
    let mut path = map().roads[lane];
    if team == 1 {
        path.reverse();
    }
    path
}

// Rejoin the nearest section after a fight instead of walking back to spawn.
pub fn along_lane(lane: usize, team: usize, p: P, ahead: f32) -> P {
    let road = route(lane, team);
    let mut distance = f32::MAX;
    let mut result = road[8];
    for path in road.windows(2) {
        let d = path[1] - path[0];
        let f = ((p - path[0]).dot(d) / d.dot(d)).clamp(0., 1.);
        let here = mix(path[0], path[1], f);
        let gap = (here - p).len();
        if gap <= distance + 0.2 {
            result = here + d.unit() * ahead.min((path[1] - here).len());
            distance = gap;
        }
    }
    result
}

fn sweep(a: P, delta: P, r: f32) -> (f32, P) {
    let l = delta.dot(delta);
    let mut t = 1.;
    let mut n = P::default();
    let bounds = map().bounds;
    for (x, d, b, axis) in [
        (a.0, delta.0, bounds.0, P(1., 0.)),
        (a.1, delta.1, bounds.1, P(0., 1.)),
    ] {
        if (x + d).abs() > b - r && d.abs() > 0.00001 {
            let hit = ((b - r) * d.signum() - x) / d;
            if hit < t {
                t = hit;
                n = axis * (-d.signum());
            }
        }
    }
    let end = a + delta;
    // Test the side of each wall as a continuous segment, including for
    // displacements longer than the entire ramp.
    for wall in &map().citadel.walls {
        let half = wall.radius + r;
        let edge = wall.b - wall.a;
        let axis = wall.axis;
        let distance = (a - wall.a).dot(axis);
        let speed = delta.dot(axis);
        if speed * distance >= 0. || distance.abs() > half + speed.abs() {
            continue;
        }
        let hit = (distance.abs() - half).max(0.) / speed.abs();
        if hit < t {
            let u = (a + delta * hit - wall.a).dot(edge);
            if u >= 0. && u <= edge.dot(edge) {
                t = hit;
                n = axis * distance.signum();
            }
        }
    }
    for &(center, radius) in &map().solids {
        let limit = radius + r;
        if center.0 < a.0.min(end.0) - limit
            || center.0 > a.0.max(end.0) + limit
            || center.1 < a.1.min(end.1) - limit
            || center.1 > a.1.max(end.1) + limit
        {
            continue;
        }
        let v = a - center;
        let approach = -v.dot(delta);
        if approach <= 0. {
            continue;
        }
        let disc = approach * approach - l * (v.dot(v) - limit * limit);
        if disc <= 0. {
            continue;
        }
        let hit = (approach - disc.sqrt()) / l;
        if hit < t {
            t = hit.max(0.);
            n = (v + delta * t).unit();
        }
    }
    (t, n)
}

pub fn open(p: P, r: f32) -> bool {
    let b = map().bounds;
    p.0.abs() <= b.0 - r
        && p.1.abs() <= b.1 - r
        && map()
            .citadel
            .walls
            .iter()
            .all(|w| along(w.a, w.b, p) >= r + w.radius - 0.002)
        && map().solids.iter().all(|&(c, v)| {
            let d = p - c;
            d.dot(d) >= (r + v).powi(2) - 0.01
        })
}
pub fn motion(from: P, delta: P, r: f32, slide: bool) -> P {
    if delta.dot(delta) < 0.000001 {
        return from;
    }
    let (t, n) = sweep(from, delta, r);
    if t >= 1. {
        return from + delta;
    }
    let stop = from + delta * (t - 0.025 / delta.len()).max(0.);
    if slide {
        let tangent = (delta - n * delta.dot(n)) * (1. - t);
        return motion(stop, tangent, r, false);
    }
    stop
}

// A small precomputed passability graph handles retreats and cross-lane support.
// Direct line of sight and lane followers don't pay for a search.
const ROW: usize = 71;
const GRID: f32 = 40.;
const ORIGIN: f32 = ((ROW - 1) / 2) as f32 * GRID;
const SIZE: usize = ROW * ROW;
fn center(i: usize) -> P {
    P(
        (i % ROW) as f32 * GRID - ORIGIN,
        (i / ROW) as f32 * GRID - ORIGIN,
    )
}
fn graph() -> &'static [Vec<(usize, i32)>] {
    static GRAPH: OnceLock<Vec<Vec<(usize, i32)>>> = OnceLock::new();
    GRAPH.get_or_init(|| {
        let pass: Vec<_> = (0..SIZE).map(|i| open(center(i), HERO + 1.)).collect();
        (0..SIZE)
            .map(|i| {
                let mut edges = vec![];
                if pass[i] {
                    let stride = ROW as isize;
                    for step in [
                        -stride - 1,
                        -stride,
                        1 - stride,
                        -1,
                        1,
                        stride - 1,
                        stride,
                        stride + 1,
                    ] {
                        if let Some(j) = i.checked_add_signed(step).filter(|&j| j < SIZE && pass[j])
                        {
                            let d = center(j) - center(i);
                            if d.len() < 60. && sweep(center(i), d, HERO).0 >= 1. {
                                edges.push((j, d.len() as i32));
                            }
                        }
                    }
                }
                edges
            })
            .collect()
    })
}
pub fn navigate(from: P, dest: P) -> P {
    if sweep(from, dest - from, HERO).0 >= 1. {
        return dest;
    }
    let edges = graph();
    let nearest = |p: P| {
        let x = ((p.0 + ORIGIN) / GRID).round() as i32;
        let y = ((p.1 + ORIGIN) / GRID).round() as i32;
        let mut best = None;
        let mut dist = f32::MAX;
        for row in (y - 4).max(0)..=(y + 4).min(ROW as i32 - 1) {
            for col in (x - 4).max(0)..=(x + 4).min(ROW as i32 - 1) {
                let i = row as usize * ROW + col as usize;
                if edges[i].is_empty() {
                    continue;
                }
                let d = center(i) - p;
                if d.dot(d) < dist && sweep(p, d, HERO).0 >= 1. {
                    best = Some(i);
                    dist = d.dot(d);
                }
            }
        }
        best
    };
    let (Some(start), Some(goal)) = (nearest(from), nearest(dest)) else {
        return dest;
    };
    let mut queue = BinaryHeap::from([(0, start)]);
    let mut cost = [i32::MAX; SIZE];
    let mut previous = [start; SIZE];
    cost[start] = 0;
    while let Some((_, i)) = queue.pop() {
        if i == goal {
            let mut j = i;
            while j != start && sweep(from, center(j) - from, HERO).0 < 1. {
                j = previous[j];
            }
            return center(j);
        }
        for &(j, w) in &edges[i] {
            if cost[i] + w < cost[j] {
                cost[j] = cost[i] + w;
                previous[j] = i;
                queue.push((-cost[j] - (center(goal) - center(j)).len() as i32, j));
            }
        }
    }
    dest
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_six_ramps_are_continuous_and_the_parapets_block_dashes() {
        let fort = &map().citadel;
        for sign in [1., -1.] {
            for (&crest, out) in fort
                .gates
                .iter()
                .zip([P(0., -1.), P(1., -1.).unit(), P(1., 0.)])
            {
                let p = crest * sign;
                let d = out * sign;
                let start = p + d * (fort.run + 32.);
                let end = p - d * 58.;
                assert!(open(start, HERO) && open(end, HERO));
                assert!((motion(start, end - start, HERO, false) - end).len() < 0.1);
                assert!((motion(end, start - end, HERO, false) - start).len() < 0.1);
                assert_eq!(elevation(start), 0.);
                assert_eq!(elevation(end), fort.height);
                for i in 0..=12 {
                    let f = i as f32 / 12.;
                    assert!(
                        (elevation(p + d * (fort.run * f)) - fort.height * (1. - f)).abs() < 0.01
                    );
                }
                let middle = p + d * (fort.run * 0.5);
                for s in [-1., 1.] {
                    let stop = motion(middle, normal(d) * (s * 245.), HERO, false);
                    assert!((stop - middle).len() < fort.half - HERO);
                    assert!(open(stop, HERO));
                }
            }
        }
        let mut checked = 0;
        for w in &fort.walls {
            let axis = normal((w.b - w.a).unit());
            let mid = (w.a + w.b) * 0.5;
            for sign in [-1., 1.] {
                let from = mid + axis * (sign * 81.);
                if !open(from, HERO) {
                    continue;
                }
                let to = motion(from, axis * (-sign * 256.), HERO, false);
                assert!(open(to, HERO));
                assert!((to - mid).dot(axis) * sign >= HERO + w.radius - 0.01);
                checked += 1;
            }
        }
        assert!(checked >= 24);
    }

    #[test]
    fn lanes_in_both_directions_and_jungle_are_open() {
        for team in 0..2 {
            for lane in 0..3 {
                let path = route(lane, team);
                assert_eq!(path[0], map().core[team]);
                assert_eq!(path[8], map().core[1 - team]);
                for pair in path.windows(2) {
                    for radius in [HERO, SOLDIER] {
                        assert!(open(pair[0], radius));
                        let end = motion(pair[0], pair[1] - pair[0], radius, false);
                        assert!((end - pair[1]).len() < 0.1, "{pair:?} blocked at {end:?}");
                    }
                }
            }
            for p in map().camps.into_iter().chain(map().well) {
                assert!(open(p, HERO));
                let mut pos = map().well[team];
                for _ in 0..80 {
                    if (p - pos).len() < 2. {
                        break;
                    }
                    let via = navigate(pos, p);
                    pos = motion(pos, via - pos, HERO, false);
                }
                assert!((pos - p).len() < 2., "{team} {p:?} {pos:?}");
            }
        }
    }
    #[test]
    fn walls_towers_and_map_edge_stop_swept_discs() {
        for radius in [HERO, SOLDIER] {
            for origin in [P::default(), map().well[0], map().well[1]] {
                for i in 0..360 {
                    let a = (i as f32).to_radians();
                    let delta = P(a.cos(), a.sin()) * 2600.;
                    let p = motion(origin, delta, radius, false);
                    assert!(open(p, radius), "{origin:?} {p:?}");
                    assert!((p - origin).len() < 2600.);
                }
            }
        }
    }
}
