//! Moonford battle effects. All positions, including previews, stay in the
//! simulation's ground coordinates. Only actual Hit records emit hit debris.
use crate::abilities::Art::{self, *};
use crate::matchplay::*;
use crate::particles::{Brush, Form, Palette, at};
use crate::render::{INK, polar, rgb};
use crate::terrain::{TOWERS, map};
use std::f32::consts::PI;

const MOON: Palette = Palette(rgb(35, 13, 99), rgb(125, 86, 255), rgb(250, 245, 255));
const TIDE: Palette = Palette(rgb(0, 55, 104), rgb(18, 206, 191), rgb(207, 255, 227));
const ICE: Palette = Palette(rgb(15, 42, 125), rgb(34, 182, 255), rgb(227, 255, 255));
const LAMP: Palette = Palette(rgb(82, 58, 37), rgb(248, 202, 128), rgb(255, 252, 224));
const SUN: Palette = Palette(rgb(131, 38, 5), rgb(255, 157, 16), rgb(255, 255, 185));
const ROSE: Palette = Palette(rgb(97, 11, 104), rgb(255, 74, 179), rgb(255, 232, 221));
const COAL: Palette = Palette(rgb(28, 11, 32), rgb(145, 42, 24), rgb(255, 135, 22));
const FLAME: Palette = Palette(rgb(161, 17, 15), rgb(255, 81, 3), rgb(255, 243, 104));
const ROOT: Palette = Palette(rgb(45, 12, 41), rgb(144, 20, 74), rgb(255, 108, 87));
const FERN: Palette = Palette(rgb(6, 67, 51), rgb(104, 187, 22), rgb(242, 255, 136));
const JADE: Palette = Palette(rgb(0, 70, 59), rgb(62, 228, 131), rgb(247, 255, 164));
const EAST: P = P(1., 0.);

fn sat(x: f32) -> f32 {
    x.clamp(0., 1.)
}
fn bell(u: f32) -> f32 {
    (PI * sat(u)).sin().max(0.)
}
// The same seed gives the same placement when replayed or paused.
fn noise(k: usize) -> f32 {
    let mut n = (k as u32).wrapping_mul(747796405).wrapping_add(2891336453);
    n = ((n >> ((n >> 28) + 4)) ^ n).wrapping_mul(277803737);
    ((n >> 22) ^ n) as f32 / u32::MAX as f32
}
fn spread(k: usize) -> P {
    polar(k as f32 * 2.39996 + noise(k) * 0.73)
}
fn direction(fx: Fx) -> P {
    let v = (fx.to - fx.from).unit();
    if v.dot(v) < 0.1 { EAST } else { v }
}
fn team_color(team: usize) -> Palette {
    if team == 0 { ICE } else { FLAME }
}
fn palette(spell: Spell) -> Palette {
    match spell {
        Spell::Return | Spell::Orbit | Spell::Bolt(Source::Hero(0)) => MOON,
        Spell::Helix => ROSE,
        Spell::Fire | Spell::Bolt(Source::Hero(1)) => FLAME,
        Spell::Blast => ROOT,
        Spell::Ward | Spell::Bolt(Source::Hero(2)) => TIDE,
        Spell::Bolt(Source::Hero(3)) => FERN,
        Spell::Art(Drum | Rush | Taunt) | Spell::Bolt(Source::Hero(9)) => FLAME,
        Spell::Art(Seal | Wall | Guard | Summit) | Spell::Bolt(Source::Hero(4)) => JADE,
        Spell::Art(Seed | Vine | Blossom) => FERN,
        Spell::Art(Cleanse | Wave | Dome) => TIDE,
        Spell::Art(Ink | Decoy | Swap | Execute) | Spell::Bolt(Source::Hero(8)) => MOON,
        Spell::Art(Shuttle | Link | Bridge | Cocoon | Tail | Leap | Reflect | Twins)
        | Spell::Bolt(Source::Hero(7)) => ROSE,
        Spell::Art(_) | Spell::Bolt(Source::Hero(5 | 6)) => SUN,
        _ => ICE,
    }
}

pub fn battle(b: &mut Brush<'_>, g: &Match, obscured: [bool; TOWERS]) {
    environment(b, g, obscured);
    if let Some(aim) = g.aim {
        let p = g.units[0].pos;
        let end = aim.point(p);
        let fx = Fx::new(aim.spell, p, end, 0);
        b.preview(|b| forecast(b, fx, g.time, 0.76));
        if !aim.manual
            && fx.spell != Spell::Blink
            && let Some(lock) = aim.target.and_then(|t| g.position(t))
        {
            // A pair of gold pinions flanks the locked unit, clear of its name.
            for s in [-1., 1.] {
                let a = at(lock + P(s * 28., -6.), 46. + (g.time * 5.).sin() * 3.);
                b.mesh(Form::Leaf, a, P(-s, 0.), [9., 10., 14.], SUN, 1.);
                b.shard(a.offset(P(s * 4., 0.), 6.), EAST, 3., SUN, 0.93);
            }
        }
    }
    for &fx in &g.spells {
        if along(fx.from, fx.to, g.camera) > 660. {
            continue;
        }
        let t = fx.phase();
        if t < 0. {
            let charge = sat(fx.age / fx.spell.windup());
            forecast(b, fx, g.time, charge);
            gather(b, fx, charge);
            continue;
        }
        let a = sat((fx.spell.lifetime() - fx.age) * 4.8);
        match fx.spell {
            Spell::Return => moonblade(b, fx, t, a),
            Spell::Orbit => starfall(b, fx, t, a),
            Spell::Blink => dash(b, fx, t, a),
            Spell::Helix => twins(b, fx, t, a),
            Spell::Fire => fissure(b, fx, t, a),
            Spell::Blast => brambles(b, fx, t, a),
            Spell::Ward => spring(b, fx, t, a),
            Spell::Bolt(source) => bolt(b, fx, t, source),
            Spell::Art(art) => weave(b, fx, art, t, a, false),
        }
    }
    for hit in &g.hits {
        if (hit.at - g.camera).len() < 524. {
            contact(b, hit)
        }
    }
}

fn environment(b: &mut Brush<'_>, g: &Match, obscured: [bool; TOWERS]) {
    let clock = g.time;
    // Contact shadows, no team badges at the feet. The player carries a
    // small lunar familiar; the other actors use the existing team health bars.
    for (i, u) in g.units.iter().enumerate() {
        if u.hp <= 0. || (u.pos - g.camera).len() > 540. {
            continue;
        }
        let p = u.pos;
        b.spill(at(p, 2.3), P(0.86, 0.51), P(28., 15.), INK, 0.83, false);
        b.spill(
            at(p + P(9., 5.), 2.2),
            P(0.86, 0.51),
            P(23., 12.),
            INK,
            0.34,
            false,
        );
        if u.shell > 0. || u.shield > 0. || u.guard > 0. {
            let c = if u.shell > 0. { ROSE } else { SUN };
            for j in 0..3 {
                let d = polar(clock * 2.8 + j as f32 * 2.094);
                b.mesh(
                    Form::Leaf,
                    at(p + d * 24., 22. + 6. * (clock * 6. + j as f32).sin()),
                    normal(d),
                    [10., 5., 19.],
                    c,
                    0.86,
                );
            }
        }
        if let Some(q) = u.anchor {
            let (form, c) = if u.hero == 5 {
                (Form::Swallow, SUN)
            } else {
                (Form::Spirit, MOON)
            };
            b.mesh(
                form,
                at(q, 22. + (clock * 6.).sin() * 4.),
                u.face,
                [22., 19., 18.],
                c,
                0.97,
            );
        }
        for &q in u.seeds.iter().flatten() {
            b.mesh(Form::Leaf, at(q, 13.), EAST, [14., 15., 17.], JADE, 1.);
        }
        if let Some(focus) = u.mark.and_then(|t| g.position(t)) {
            b.mesh(
                Form::Lantern,
                at(focus, 61.),
                polar(clock),
                [7., 7., 10.],
                if u.hero == 6 { SUN } else { MOON },
                0.97,
            );
        }
        if i == 0 && g.aim.is_none() {
            let wisp = at(
                p + P(-22. + 2. * (clock * 3.).sin(), 3.),
                40. + 3. * (clock * 3.7).sin(),
            );
            b.mesh(
                Form::Swallow,
                wisp,
                P(0.87, (clock * 2.1).cos() * 0.43),
                [5.4, 6.6, 6.],
                ICE,
                0.94,
            );
            b.spill(wisp, EAST, P(11., 9.), ICE.1, 0.42, true);
        }
    }
    for soldier in &g.army {
        if (soldier.pos - g.camera).len() > 514. {
            continue;
        }
        b.spill(
            at(soldier.pos, 2.4),
            EAST,
            if soldier.vanguard {
                P(18., 12.)
            } else {
                P(11., 7.)
            },
            INK,
            0.65,
            false,
        );
    }
    for (i, site) in map().towers.into_iter().enumerate() {
        if g.tower[i] <= 0. || (site - g.camera).len() > 526. {
            continue;
        }
        b.spill(
            at(site + P(9., 4.), 2.3),
            P(0.86, 0.51),
            P(47., 31.),
            INK,
            0.69,
            false,
        );
        if obscured[i] {
            continue;
        }
        let c = LAMP;
        let height = if crate::terrain::high_tower(i) {
            99.
        } else {
            86.
        };
        let peak = at(site, height + (clock * 2.5).sin() * 3.2);
        b.mesh(
            Form::Lantern,
            peak,
            polar(0.25 * (clock * 2.).sin()),
            [14., 14., 17.],
            c,
            1.,
        );
        b.spill(peak, EAST, P(24., 21.), c.1, 0.43, true);
        for j in 0..5 {
            let u = (noise(j) + clock * 0.47).fract();
            let p = peak.offset(spread(j) * ((1. - u) * 13.), u * 21. - 9.);
            b.shard(p, polar(j as f32 + clock), 1.45 * bell(u), c, 0.95);
        }
    }
    // Short broken wakes follow the direction of motion, not concentric decals.
    for w in &g.habitat.ripples {
        let t = w.age / 0.65;
        for i in 0..6 {
            let u = t + noise(i) * 0.22;
            if u >= 1. {
                continue;
            }
            let ray = spread(i + 7);
            let p = w.at + (ray * (6. + 22. * u) - w.axis * (9. + 16. * u)) * w.size;
            let h = 1.8 + bell(u) * w.size * (4. + 8. * noise(i));
            b.shard(
                at(p, h),
                ray,
                (1. - u) * w.size * 3.2,
                TIDE,
                (1. - u) * 0.84,
            );
        }
    }
}
fn gather(b: &mut Brush<'_>, fx: Fx, power: f32) {
    let c = palette(fx.spell);
    let center = at(fx.from + direction(fx) * 13., 27.);
    for j in 0..10 {
        let u = (power + noise(j) * 0.72).fract();
        let p = center.offset(
            polar(j as f32 * 2.4 + 1.6 * u) * (39. * (1. - u)),
            (u - 1.) * 17. + bell(u) * 12.,
        );
        b.shard(p, spread(j), 1. + u * 3., c, bell(u));
    }
    b.spill(center, EAST, P(33., 22.), c.1, 0.53 * power, true);
}

// Before release, show the spell's silhouette at its real contact points.
// Short preview copies travel toward the endpoint; they never deal damage.
fn forecast(b: &mut Brush<'_>, fx: Fx, time: f32, power: f32) {
    let d = direction(fx);
    let n = normal(d);
    let r = fx.spell.radius();
    let a = 0.52 + power * 0.44;
    match fx.spell {
        Spell::Return => {
            for j in 0..3 {
                let u = (time * 0.73 + j as f32 / 3.).fract();
                let point = fx.head(u * 0.445);
                let axis = (d + n * (0.84 * (u * PI).cos())).unit();
                let pulse = bell(u);
                let center = at(point, 10. + pulse * 11.);
                b.spill(at(point, 3.), d, P(29., r), INK, 0.5 * pulse, false);
                b.mesh(Form::Moon, center, axis, [14., 21., 15.], MOON, a * pulse);
                b.spill(center, axis, P(18., r), MOON.1, 0.52 * pulse, true);
            }
            let mark = at(fx.to, 11. + (time * 4.).sin() * 2.);
            b.mesh(Form::Moon, mark, d, [19., r * 0.77, 17.], MOON, a);
            for s in [-1., 1.] {
                b.shard(mark.offset(n * (s * r * 0.74), 4.), d, 4.5, SUN, a);
            }
        }
        Spell::Blink => {
            let blocked = (fx.to - fx.from).len() < 1.;
            let color = if blocked { FLAME } else { ICE };
            let p = at(fx.to, 14. + (time * 4.).sin() * 2.);
            b.spill(at(fx.to, 3.), d, P(38., 29.), INK, 0.87, false);
            b.mesh(Form::Swallow, p, d, [21., r, 24.], color, 0.96);
            // The two outriders remain visible beside an occupied landing.
            for s in [-1., 1.] {
                let q = p.offset(n * (r * 0.87 * s), 13.);
                b.mesh(
                    Form::Swallow,
                    q,
                    d + n * (0.57 * s),
                    [12., 13., 11.],
                    SUN,
                    a,
                );
                b.spill(q, d, P(19., 15.), SUN.1, 0.5, true);
                for k in 0..3 {
                    let u = (time * 1.4 + k as f32 / 3.).fract();
                    let m = at(
                        mix(fx.from, fx.to, u) + n * (s * bell(u) * r * 0.72),
                        7. + 12. * bell(u),
                    );
                    b.mesh(
                        Form::Leaf,
                        m,
                        d + n * s,
                        [7., 6., 4.],
                        color,
                        bell(u) * 0.87,
                    );
                }
            }
        }
        Spell::Helix => {
            for (s, c) in [(-1., ICE), (1., ROSE)] {
                for j in 0..3 {
                    let f = (time * 0.49 + j as f32 / 3.).fract();
                    let pulse = bell(f);
                    let travel = |u: f32| {
                        let side = s * (u * PI * 2.65).sin();
                        at(
                            mix(fx.from, fx.to, u) + n * (side * r * 0.72),
                            8. + pulse * 6.,
                        )
                    };
                    let p = travel(f);
                    let heading = (p.p - travel(f - 0.023).p).unit();
                    b.spill(p, heading, P(32., 23.), c.0, pulse * 0.78, false);
                    b.mesh(Form::Spirit, p, heading, [17., 14., 18.], c, a * pulse);
                    for k in 1..4 {
                        let tail = travel(sat(f - k as f32 * 0.021));
                        b.shard(tail, spread(k), 5.4 - k as f32, c, pulse);
                    }
                }
                let p = at(fx.to + n * (s * r * 0.36), 14. + s * (time * 4.).sin() * 5.);
                b.mesh(Form::Spirit, p, d + n * (s * 0.35), [23., 16., 19.], c, a);
                b.spill(p, d, P(22., 17.), c.1, 0.42 * a, true);
            }
        }
        Spell::Orbit | Spell::Blast | Spell::Ward => {
            let c = palette(fx.spell);
            let hostile = fx.spell == Spell::Blast;
            // Irregular patches fill the footprint, leaving the middle clear
            // enough to see a target's pose and the incoming attack.
            for j in 0..16 {
                let u = (j as f32 + 0.5) / 16.;
                let ray = spread(j);
                let site = at(fx.to + ray * (r * 0.91 * u.sqrt()), 3.);
                let h = power * (12. + noise(j + 3) * 14.) + (time * 6. + j as f32).sin() * 2.;
                b.spill(site, ray, P(28., 22.), c.0, 0.55, false);
                b.spill(site, ray, P(20., 14.), c.1, 0.44, true);
                if hostile {
                    b.mesh(Form::Thorn, site, ray, [13., 9., (h + 3.).max(2.)], ROOT, a);
                    b.shard(site.offset(ray * 3., h + 5.), ray, 3.1, FLAME, a);
                } else if fx.spell == Spell::Orbit {
                    b.mesh(
                        Form::Spear,
                        site.offset(P::default(), h * 0.54),
                        ray,
                        [11., 11., 10. + h * 0.39],
                        MOON,
                        a,
                    );
                    if j % 2 == 1 {
                        b.shard(site.offset(ray * 5., h + 10.), ray, 3.3, SUN, a);
                    }
                } else {
                    b.mesh(
                        Form::Leaf,
                        site.offset(P::default(), h * 0.37),
                        ray,
                        [12., 12., 11.],
                        JADE,
                        a,
                    );
                }
            }
        }
        Spell::Fire => faults(b, fx, power, 0., a),
        Spell::Art(art) => weave(b, fx, art, time, a, true),
        Spell::Bolt(_) => {}
    }
}

fn moonblade(b: &mut Brush<'_>, fx: Fx, t: f32, a: f32) {
    let d = direction(fx);
    let center = |age: f32| at(fx.head(age), 19. + (age * 9.).sin() * 4.5);
    let angle = |age: f32| d.1.atan2(d.0) + age * 16.7;
    let p = center(t);
    b.spill(at(p.p, 3.3), d, P(34., 27.), MOON.0, 0.68 * a, false);
    for j in [3, 2, 1, 0] {
        let f = j as f32;
        let age = t - 0.031 * f;
        if age < 0. {
            continue;
        }
        let origin = center(age);
        let size = 1. - 0.14 * f;
        let axis = polar(angle(age));
        let c = if j == 0 { MOON } else { ICE };
        b.mesh(
            Form::Moon,
            origin,
            axis,
            [29. * size, 30. * size, 22. * size],
            c,
            if j == 0 { a } else { a * 0.42 * size },
        );
        if j == 0 {
            b.plume(10, axis, ICE, 0.84 * a, |u| {
                let curl = polar(angle(t) + u * 2.35 - 1.12);
                (origin.offset(curl * 24., bell(u) * 6.), 4.8 * bell(u))
            });
        }
    }
    b.spill(p, d, P(37., 29.), MOON.1, 0.54 * a, true);
    for j in 0..11 {
        let u = (t * 3. + noise(j)).fract();
        let pos = center((t - u * 0.121).max(0.)).offset(spread(j) * (12. + u * 15.), u * 16.);
        b.shard(pos, spread(j), 4.7 * (1. - u), ICE, a);
    }
}

// A crystal garden blooms in staggered volleys rather than a static boundary.
fn starfall(b: &mut Brush<'_>, fx: Fx, t: f32, a: f32) {
    let r = fx.spell.radius();
    let pulse = fx
        .pulses()
        .iter()
        .copied()
        .rfind(|&beat| beat <= t)
        .unwrap_or(0.);
    let phase = sat((t - pulse) / 0.54);
    for j in 0..15 {
        let ray = spread(j);
        let q = fx.to + ray * (r * (0.17 + 0.67 * ((j + 1) as f32 / 15.).sqrt()));
        let foot = at(q, 3.);
        let charge = (1. - phase + noise(j + 31) * 0.18).min(1.);
        b.spill(foot, ray, P(32., 26.), MOON.0, a * 0.57, false);
        b.spill(
            foot,
            ray,
            P(25., 18.),
            MOON.1,
            a * (0.18 + 0.41 * charge),
            true,
        );
        let height = (9. + noise(j + 29) * 34.) * (0.26 + charge * 0.74);
        let shard = foot.offset(ray * 3., height * 0.47);
        b.mesh(Form::Spear, shard, ray, [12., 11., height], MOON, a * 0.93);
        if j % 3 == 0 {
            let f = (phase + noise(j) * 0.72).fract();
            let fall = |u: f32| foot.offset(ray * (28. * u * u), 8. + 79. * u);
            let top = fall(1. - f);
            b.plume(
                9,
                ray,
                if j % 2 == 0 { MOON } else { ROSE },
                a * bell(f),
                |v| {
                    let p = fall(sat(1. - f + v * 0.45));
                    (p.offset(normal(ray) * (11. * bell(v)), 0.), 5.5 * (1. - v))
                },
            );
            b.mesh(Form::Spear, top, ray, [8., 8., 10.], SUN, a * bell(f));
            b.spill(top, ray, P(11., 16.), ROSE.1, 0.63 * a * bell(f), true);
        }
        b.shard(
            foot.offset(ray * (phase * 11.), phase * 35.),
            ray,
            (4. + noise(j) * 3.) * bell(phase),
            ROSE,
            a,
        );
    }
}

fn dash(b: &mut Brush<'_>, fx: Fx, t: f32, a: f32) {
    let d = direction(fx);
    let n = normal(d);
    let f = sat(t / fx.spell.lifetime());
    let arrival = sat(t / fx.pulses()[0]);
    for (j, s) in [1., -1., 1., -1., 1.].into_iter().enumerate() {
        let u = (j as f32 + 0.26) / 5.;
        let q = mix(fx.from, fx.to, u * arrival) + n * (s * bell(u) * fx.spell.radius() * 0.84);
        let origin = at(q, 10. + bell(u) * 16. + f * 22.);
        let c = if j % 2 == 0 { ICE } else { MOON };
        b.spill(at(q, 2.8), d, P(28., 25.), c.0, 0.72 * a, false);
        b.mesh(
            Form::Swallow,
            origin,
            d + n * (s * 0.48),
            [18., 20., 20.],
            c,
            a * (1. - f * 0.72),
        );
        b.spill(origin, d, P(24., 18.), ICE.1, 0.44 * a, true);
        for k in 0..4 {
            let ray = spread(4 * j + k);
            let p = origin.offset(ray * (7. + f * 23.), bell(f) * noise(j + k) * 18.);
            b.mesh(
                Form::Leaf,
                p,
                ray,
                [6., 4., 4.],
                if k % 2 == 0 { SUN } else { ICE },
                a * (1. - f),
            );
        }
    }
    for sign in [-1., 1.] {
        let p = fx.to + n * (sign * fx.spell.radius() * 0.83);
        let v = sat((t - 0.03) / 0.33);
        b.mesh(
            Form::Swallow,
            at(p, 12. + v * 43.),
            d + n * sign,
            [18., 16., 21.],
            SUN,
            a * bell(v),
        );
    }
}

// The two flying spirits trade places on every pass. Their tails are
// portions of the preceding flight, rather than a persistent ray.
fn twins(b: &mut Brush<'_>, fx: Fx, t: f32, a: f32) {
    let d = direction(fx);
    let n = normal(d);
    let reach = (fx.to - fx.from).len();
    let wing = fx.spell.radius() * 0.70;
    for (s, c) in [(-1., ICE), (1., ROSE)] {
        for (beat, &due) in fx.pulses().iter().enumerate() {
            let f = (t - due) / 0.32;
            if !(-0.5..1.).contains(&f) {
                continue;
            }
            let front = sat(1. + (t - due) / due.min(0.16));
            let tail = sat(f + 0.03).max(front - 0.69);
            let intensity = a * (1. - sat(f).powi(2)) * sat(front * 5.);
            let path = |u: f32| {
                let u = sat(u);
                let w = u * PI * 3.19 - beat as f32 * 1.14;
                let size = (u * 8.).min(1.);
                let p = fx.from + d * (reach * u) + n * (size * s * (w.sin() * wing));
                at(p, 21. + size * (s * w.cos() * 15. + bell(u) * 9.))
            };
            if front > tail + 0.015 {
                b.plume(24, d, c, 0.81 * intensity, |u| {
                    let v = tail + (front - tail) * u;
                    (path(v), (0.36 + 13. * u.sqrt()) * (0.51 + 0.49 * bell(u)))
                });
                // Fold paired fins into the moving crests. Each fin tracks the
                // tangent of its own spirit so it banks as the two cross.
                let density = (reach * (front - tail) / 25.).ceil().clamp(1., 9.) as usize;
                for j in 0..density {
                    let u = (j as f32 + 0.42) / density as f32;
                    let phase = tail + (front - tail) * u;
                    let p = path(phase);
                    let axis = (path(phase + 0.013).p - path(phase - 0.013).p).unit();
                    let span = bell(u).sqrt() * sat((front - tail) * 5.);
                    let feather = normal(axis) * s;
                    let anchor = p.offset(feather * (9. * span), 5.);
                    b.mesh(
                        Form::Leaf,
                        anchor,
                        feather - axis * 1.6,
                        [15. * span, 6. * span, 7. * span],
                        c,
                        intensity * 0.85,
                    );
                    b.spill(
                        p.offset(P::default(), 4.),
                        axis,
                        P(24., 15.),
                        c.1,
                        span * intensity * 0.55,
                        true,
                    );
                }
                for j in 0..7 {
                    let v = tail + (front - tail) * noise(j + beat * 7);
                    let p = path(v);
                    b.spill(at(p.p, 3.), d, P(35., 21.), c.1, 0.20 * intensity, true);
                    b.shard(
                        p.offset(spread(j) * 12., 5.),
                        spread(9 + j),
                        3.,
                        c,
                        intensity,
                    );
                }
            }
            let pos = path(front);
            let forward = (pos.p - path(front - 0.04).p).unit();
            if f < 0.62 {
                let scale = 1. - sat(f * 1.62);
                b.mesh(
                    Form::Spirit,
                    pos,
                    forward,
                    [32. * scale, 26. * scale, 27. * scale],
                    c,
                    intensity,
                );
                b.spill(pos, d, P(34., 22.), c.1, 0.68 * intensity, true);
            }
        }
    }
}

// Broken plates push apart along a shifting fault. A ridge does not
// connect the individual cracks. The same sites open for both eruptions.
fn faults(b: &mut Brush<'_>, fx: Fx, charge: f32, pulse: f32, alpha: f32) {
    let d = direction(fx);
    let n = normal(d);
    let r = fx.spell.radius();
    for j in 0..13 {
        let u = (j as f32 + 0.38) / 13.;
        let v = if noise(j + 4) > 0.5 { 1. } else { -1. };
        let bend = (noise(j) * 2. - 1.) * r * 0.47;
        let center = mix(fx.from, fx.to, u) + n * bend;
        let site = at(center, 3.);
        let extent = 7. + r * (0.23 + noise(j + 9) * 0.18);
        let dir = (d + n * (v * (0.69 + noise(j + 7)))).unit();
        b.spill(site, dir, P(29., 21.), COAL.0, 0.89 * alpha, false);
        let heat = charge * 0.57 + pulse * 0.43;
        b.spill(site, dir, P(22., 17.), FLAME.1, heat * 0.63 * alpha, true);
        b.plume(6, dir, FLAME, alpha, |z| {
            let p = site.offset(
                dir * ((z - 0.5) * extent * 1.65) + normal(dir) * (bell(z) * v * 4.),
                2. + pulse * 4.,
            );
            (p, (3.3 + heat * 5.8) * bell(z))
        });
        for side in [-1., 1.] {
            let k = side * (7. + noise(3 * j) * 5. + pulse * 5.);
            let p = at(center + n * k, 1.5 + pulse * (2. + noise(j) * 6.));
            let size = 4. + noise(j * 3 + 2) * 5.;
            b.mesh(
                Form::Basalt,
                p,
                dir,
                [size, size * 0.72, 3. + charge * 3. + pulse * 9.],
                COAL,
                alpha,
            );
        }
        if pulse > 0.06 && j % 3 == 1 {
            let scatter = normal(dir) * v;
            let rock = site.offset(scatter * (7. + 15. * (1. - pulse)), 6. + bell(pulse) * 26.);
            b.mesh(
                Form::Basalt,
                rock,
                dir + scatter * (3. * pulse),
                [4., 5., 6.],
                COAL,
                alpha * pulse,
            );
        }
        if charge > 0.33 {
            let p = site.offset(n * (v * extent), 0.9 + charge * 11. * noise(j + 2));
            b.shard(p, dir, 2.6 * charge, SUN, alpha);
        }
    }
}

fn fissure(b: &mut Brush<'_>, fx: Fx, t: f32, a: f32) {
    let d = direction(fx);
    let n = normal(d);
    let age = fx
        .pulses()
        .iter()
        .map(|&beat| t - beat)
        .rfind(|&age| age >= -0.1)
        .unwrap_or(t);
    let pulse = sat(1. - age.abs() / 0.37);
    faults(b, fx, 0.94, pulse, a);
    for j in 0..17 {
        let u = (j as f32 + 0.5) / 17.;
        let center = mix(fx.from, fx.to, u) + n * ((noise(j + 6) - 0.5) * fx.spell.radius() * 0.92);
        let e = age - (noise(j + 2) - 0.5) * 0.104;
        let blaze = sat(1. - e.abs() / 0.39);
        let shift = spread(j + 17);
        let h = (10. + blaze * (19. + noise(j) * 29.)) * (0.96 + 0.14 * (t * 18. + u * 11.).sin());
        let tilt = d * (6. + noise(j) * 8.) + shift * 8.;
        let p = at(center, 4.);
        b.plume(9, d, FLAME, a, |v| {
            let offset = tilt * (v * v) + n * ((v * 6. + j as f32 + t * 12.).sin() * 5. * v);
            (
                p.offset(offset, h * v),
                (7. + blaze * 5.) * (1. - v).powf(0.71) * (0.45 + 0.81 * bell(v)),
            )
        });
        b.plume(6, n, SUN, a * 0.84, |v| {
            (p.offset(shift * (v * v * 7.), h * 0.59 * v), (1. - v) * 5.7)
        });
        b.spill(
            p.offset(P::default(), h * 0.24),
            d,
            P(21., 23.),
            FLAME.1,
            a * blaze * 0.47,
            true,
        );
        for k in 0..3 {
            let index = j * 3 + k;
            let f = (t * (2. + noise(index)) + noise(index + 2)).fract();
            b.shard(
                p.offset(spread(index) * (2. + 17. * f), h * 0.61 + f * 24.),
                shift,
                2.7 * (1. - f),
                SUN,
                a * blaze,
            );
        }
    }
}

fn brambles(b: &mut Brush<'_>, fx: Fx, t: f32, a: f32) {
    let r = fx.spell.radius();
    for j in 0..11 {
        let dir = spread(j);
        let s = if j % 2 == 0 { 1. } else { -1. };
        let life = sat((t + 0.046 * noise(j)) / 0.14);
        let growth = (1.24 * life).min(1.) + 0.21 * bell(life);
        let len = r * (0.5 + 0.45 * noise(j + 12));
        let hook = normal(dir) * (s * len * 0.42);
        let path = |f: f32| {
            at(
                fx.to + dir * (len * f) + hook * bell(f),
                4. + (6. + 8. * noise(j)) * bell(f),
            )
        };
        let end = path(growth);
        b.spill(end, dir, P(28., 21.), ROOT.0, a * 0.71, false);
        b.plume(9, dir, ROOT, a, |u| {
            (path(u * growth), (1. + bell(u)) * 4.3 * (1. - u * 0.59))
        });
        let height = (22. + noise(j + 4) * 35.) * (1. - 0.51 * sat((t - 0.28) * 2.8));
        b.mesh(
            Form::Thorn,
            end,
            dir * (-1.),
            [22., 18., height * growth],
            ROOT,
            a,
        );
        b.spill(end, dir, P(16., 18.), ROSE.1, 0.43 * a, true);
        for k in 0..3 {
            let lead = spread(3 * j + k);
            let leaf = end.offset(lead * 7., 4. + k as f32 * 2.);
            b.mesh(
                Form::Leaf,
                leaf,
                lead,
                [14., 10., 8.],
                if k == 0 { ROOT } else { FERN },
                a * growth,
            );
            let f = sat(t * 1.52 + noise(3 * j + k) * 0.28);
            b.shard(
                end.offset(lead * (25. * f), bell(f) * (21. + 18. * noise(j))),
                lead,
                3.4,
                ROSE,
                a * bell(f),
            );
        }
    }
}

fn spring(b: &mut Brush<'_>, fx: Fx, t: f32, a: f32) {
    let r = fx.spell.radius();
    let life = sat(t / (fx.spell.lifetime() - fx.spell.windup()));
    // Open the leaves of a river lotus around the caster. Water spirits
    // breach in opposite directions, then dive back through the leaves.
    for j in 0..13 {
        let dir = polar(j as f32 * 2.39996 + t * 0.47);
        let relief = if j % 2 == 0 { 0.71 } else { 0.51 };
        let petal = fx.to + dir * (r * relief * (0.78 + 0.22 * bell(life)));
        let p = at(petal, 8. + (t * 7. + j as f32).sin() * 3.);
        b.spill(at(petal, 3.), dir, P(30., 21.), TIDE.0, 0.61 * a, false);
        b.spill(p, dir, P(22., 21.), JADE.1, 0.43 * a, true);
        b.mesh(Form::Leaf, p, dir, [18., 17., 20.], JADE, 0.93 * a);
        let rise = (t * 1.23 + noise(j)).fract();
        let tip = p.offset(dir * (9. * rise), 47. * rise);
        b.mesh(
            Form::Leaf,
            tip,
            normal(dir),
            [5., 5., 4.],
            SUN,
            bell(rise) * a,
        );
    }
    for s in [-1., 1.] {
        let phase = sat(life * 1.15 + if s < 0. { -0.12 } else { 0.045 });
        let flight = |u: f32| {
            let v = bell(u);
            let p = fx.to + P(s * (24. + v * 32.), s * (u - 0.5) * 72.);
            at(p, 6. + 72. * v)
        };
        let pos = flight(phase);
        let dir = (pos.p - flight(sat(phase - 0.05)).p).unit();
        let show = a * sat(bell(phase) * 4.);
        b.plume(12, dir, TIDE, show * 0.82, |v| {
            let p = flight(sat(phase * (1. - v)));
            (p.offset(P(6. * bell(v), 0.), -3.), (1. - v).sqrt() * 10.)
        });
        b.mesh(
            Form::Spirit,
            pos,
            dir,
            [20., 16., 17.],
            if s < 0. { JADE } else { SUN },
            show,
        );
        b.spill(pos, EAST, P(24., 25.), JADE.1, 0.48 * show, true);
        for j in 0..8 {
            let f = (life * 2. + noise(j)).fract();
            let dot = pos.offset(spread(j) * (7. + f * 16.), 12. * bell(f) - f * 20.);
            b.shard(dot, spread(j), 3.5, TIDE, show * (1. - f));
        }
    }
}

fn bolt(b: &mut Brush<'_>, fx: Fx, t: f32, source: Source) {
    let f = sat(t / fx.pulses()[0]);
    if f >= 1. {
        return;
    }
    let d = direction(fx);
    let (form, c, size, height) = match source {
        Source::Hero(0) => (Form::Moon, MOON, 9., 29.),
        Source::Hero(1) => (Form::Basalt, FLAME, 8., 24.),
        Source::Hero(2) => (Form::Spirit, TIDE, 9., 22.),
        Source::Hero(3) => (Form::Leaf, FERN, 10., 24.),
        Source::Hero(id) => (
            [
                Form::Basalt,
                Form::Swallow,
                Form::Lantern,
                Form::Spear,
                Form::Thorn,
                Form::Spirit,
            ][id - 4],
            palette(fx.spell),
            9.,
            26.,
        ),
        Source::Tower => (Form::Lantern, LAMP, 11., 87.),
        Source::Troop => (Form::Spear, team_color(fx.team), 5., 14.),
    };
    let path = |u: f32| {
        at(
            fx.head(u * fx.pulses()[0]),
            height + (12. - height) * u + bell(u) * size * 1.9,
        )
    };
    let head = path(f);
    let axis = if form_is_spinning(source) {
        polar(t * 24.)
    } else {
        d
    };
    b.mesh(form, head, axis, [size, size * 0.83, size * 0.78], c, 1.);
    b.spill(head, d, P(size * 2.1, size * 1.4), c.1, 0.55, true);
    for j in 0..4 {
        let ray = spread(j);
        let p = path((f - j as f32 * 0.059).max(0.)).offset(ray * (size * 0.67), size * noise(j));
        b.shard(p, ray, size * (0.36 - j as f32 * 0.067), c, 0.87);
    }
}
fn form_is_spinning(source: Source) -> bool {
    matches!(source, Source::Hero(0) | Source::Hero(1))
}

// Hits have their own short, directional envelope. The whiff path never
// calls this routine, even for a large eruption or a full-distance cast.
fn contact(b: &mut Brush<'_>, hit: &Hit) {
    let age = if hit.value == 0 {
        0.31 - hit.left
    } else {
        0.55 - hit.left
    };
    let power = if hit.heavy {
        1.
    } else if hit.value == 0 {
        0.36
    } else if matches!(hit.spell, Spell::Bolt(_)) {
        0.51
    } else {
        0.74
    };
    let t = age / (0.14 + 0.24 * power);
    if !(0.0..1.).contains(&t) {
        return;
    }
    let c = palette(hit.spell);
    let center = at(hit.at, hit.height / 0.661);
    let axis = if hit.axis.len() < 0.1 {
        EAST
    } else {
        hit.axis.unit()
    };
    if hit.healed {
        for j in 0..6 {
            let ray = spread(j);
            let pos = at(
                hit.at + ray * (13. + bell(t) * 7.),
                9. + t * (43. + noise(j) * 25.),
            );
            b.mesh(Form::Leaf, pos, ray, [6., 7., 8.], TIDE, bell(t));
            b.shard(pos.offset(ray * 3., 12.), ray, 3., SUN, 1. - t);
        }
        return;
    }
    let k = power * (1. - t);
    b.spill(center, axis, P(42., 33.) * k, c.1, k, true);
    for j in 0..if hit.heavy { 13 } else { 8 } {
        let ray = spread(j + 2);
        let offset =
            (ray * (14. + noise(j) * 29.) + axis * 18.) * (power * (1. - (1. - t).powi(2)));
        let pos = center.offset(offset, power * (t * (66. + noise(j) * 57.) - t * t * 113.));
        b.shard(
            pos,
            polar(j as f32 * 2. + t * 6.),
            (3. + 4. * noise(j + 7)) * k,
            c,
            1. - t,
        );
    }
}

// The held pose samples the same volume as the cast. Each family uses a
// different silhouette, path and rhythm, with its own mesh at the cursor.
fn weave(b: &mut Brush<'_>, fx: Fx, art: Art, time: f32, alpha: f32, preview: bool) {
    let d = direction(fx);
    let n = normal(d);
    let c = palette(fx.spell);
    let r = fx.spell.radius();
    let life = fx.spell.lifetime() - fx.spell.windup();
    let u = if preview {
        (time * 1.35).fract()
    } else {
        sat(time / life)
    };
    let f = if preview { u } else { sat(time * 3.9) };
    let power = if preview {
        0.68 + 0.24 * bell(u)
    } else {
        0.42 + 0.58 * bell(f)
    };
    let size = if preview { 11. } else { 8. + 11. * power };
    let mut piece = |form, pos, h, axis, stretch, color| {
        let p = at(pos, h);
        b.mesh(
            form,
            p,
            axis,
            [size, size * 0.75, size * stretch],
            color,
            alpha,
        );
        b.shard(
            p.offset(axis * (-size), 2.),
            axis,
            size * 0.3,
            color,
            alpha * 0.87,
        );
    };
    match art {
        Wall | Seal | Summit => {
            let count = if art == Wall { 5 } else { 3 };
            for j in 0..count {
                let k = j as f32;
                let axis = polar(k * 2.094);
                let at = match art {
                    Wall => fx.to + n * ((k - 2.) * r * 0.41),
                    Seal => fx.to + axis * 19.,
                    _ => fx.to + axis * r * (0.86 - 0.32 * f),
                };
                let height = if art == Seal {
                    (1. - f) * 57. + 13.
                } else {
                    10. + 17. * power
                };
                piece(
                    Form::Basalt,
                    at,
                    height,
                    axis,
                    if art == Seal { 1.12 } else { 2.3 },
                    c,
                );
            }
        }
        Flock | Rush | Kite | Glide | Reel | Wave | Bridge => {
            let tracks = match art {
                Flock => 3,
                Wave => 5,
                Kite => 1,
                _ => 2,
            };
            for k in 0..tracks {
                let step = k as f32 - (tracks as f32 - 1.) * 0.5;
                let angle = if art == Flock { step * 0.32 } else { 0. };
                let axis = d * angle.cos() + n * angle.sin();
                let form = match art {
                    Flock | Kite => Form::Swallow,
                    Rush => Form::Basalt,
                    Wave => Form::Spirit,
                    _ => Form::Leaf,
                };
                let offset = if art == Flock { 0. } else { step * 19. };
                let distance = (fx.to - fx.from).len();
                let origin = fx.from + n * offset;
                for j in 0..if art == Bridge { 8 } else { 3 } {
                    let v = if art == Bridge {
                        (j as f32 + 0.5) / 8.
                    } else {
                        sat(f - j as f32 * 0.13)
                    };
                    let h = if art == Bridge {
                        5. + 2. * (v * 12. - time * 8.).sin()
                    } else {
                        14. + 19. * bell(v)
                    };
                    let bend = if art == Reel || art == Glide {
                        14. * (v * 6. + time * 4.).sin()
                    } else {
                        0.
                    };
                    piece(
                        form,
                        origin + axis * (distance * v) + n * bend,
                        h,
                        axis,
                        0.78,
                        if k % 2 == 0 { c } else { SUN },
                    );
                }
            }
        }
        Guard | Shuttle | Link | Cleanse | Swap | Twins | Chain | Leap => {
            for side in [-1., 1.] {
                let t = if art == Swap && side > 0. { 1. - f } else { f };
                let p = mix(fx.from, fx.to, t) + n * (side * bell(t) * 26.);
                let z = match art {
                    Guard | Leap => 67.,
                    Twins => 37.,
                    _ => 22.,
                };
                let form = if matches!(art, Link | Shuttle) {
                    Form::Spear
                } else {
                    Form::Spirit
                };
                piece(
                    form,
                    p,
                    21. + bell(t) * z,
                    d,
                    1.26,
                    if side < 0. { c } else { SUN },
                );
            }
        }
        Tail | Ink | Execute => {
            let phase = if art == Execute {
                (time * 5.).fract()
            } else {
                f
            };
            for j in 0..6 {
                let a = (sat(phase - j as f32 * 0.052) - 0.5) * 2.18;
                let axis = d * a.cos() + n * a.sin();
                let p = if art == Execute {
                    fx.to + normal(axis) * 23.
                } else {
                    fx.from + axis * (fx.spell.reach() * 0.8)
                };
                piece(
                    if art == Ink { Form::Thorn } else { Form::Moon },
                    p,
                    14. + bell(phase) * 21.,
                    normal(axis),
                    0.82,
                    c,
                );
            }
        }
        Drum | Taunt | Reflect | Dome | Cocoon | Split => {
            let count = match art {
                Split => 2,
                Reflect | Drum => 3,
                Taunt => 6,
                _ => 9,
            };
            for i in 0..count {
                let v = i as f32 / count as f32;
                let ray = polar(v * PI * 2. + time * 3.6);
                let width = match art {
                    Taunt => (time * 2.2).fract() * r,
                    Dome => r * 0.73,
                    Cocoon => 17.,
                    _ => 29.,
                };
                let z = match art {
                    Cocoon => v * 54. + 4.,
                    Dome => 26. + bell(v) * 46.,
                    _ => 18. + 10. * bell(u),
                };
                let form = if matches!(art, Drum | Taunt | Split) {
                    Form::Lantern
                } else {
                    Form::Leaf
                };
                piece(
                    form,
                    fx.to + ray * width,
                    z,
                    ray,
                    if art == Cocoon { 1.7 } else { 1. },
                    c,
                );
            }
        }
        Blossom | Seed | Vine | Beacon | Swarm | Decoy => {
            let count = match art {
                Swarm => 10,
                Seed | Beacon | Decoy => 2,
                _ => 6,
            };
            for i in 0..count {
                let v = (u + noise(i)).fract();
                let ray = polar(i as f32 * 2.4 + time * 1.72);
                let q = match art {
                    Vine => 1. - f,
                    Swarm => bell(v),
                    Blossom => f,
                    _ => 0.21,
                };
                let form = match art {
                    Vine => Form::Thorn,
                    Blossom | Seed => Form::Leaf,
                    Decoy => Form::Spirit,
                    _ => Form::Lantern,
                };
                let origin = if art == Seed {
                    mix(fx.from, fx.to, f)
                } else {
                    fx.to
                };
                piece(
                    form,
                    origin + ray * (q * r * 0.78),
                    9. + bell(v) * 31.,
                    ray,
                    1.15,
                    if art == Blossom && i % 2 == 1 {
                        ROSE
                    } else {
                        c
                    },
                );
            }
        }
    }
    if preview {
        b.mesh(Form::Spear, at(fx.to, 13.), d, [12., 13., 15.], c, alpha);
    }
}
