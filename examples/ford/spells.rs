use super::{matchplay::*, render::*};
use r::{Color, Texture2D};
use raylib_sys as r;
use std::f32::consts::{PI, TAU};

// One texture for additive highlights, ellipses, shadows, sparks and beam edges.
pub fn light_atlas() -> Texture2D {
    let mut pixels = Vec::with_capacity(512 * 256);
    for y in 0..256 {
        for x in 0..512 {
            let (u, v) = (
                ((x % 128) as f32 - 63.5) / 63.5,
                ((y % 128) as f32 - 63.5) / 63.5,
            );
            let radius = u.hypot(v);
            let weight = match 4 * (y / 128) + x / 128 {
                0 => (1. - radius).max(0.).powf(2.3),
                1 => (1. - (radius - 0.91).abs() * 30.).clamp(0., 1.),
                2 => {
                    let ray = |a: f32, b: f32| {
                        (1. - a.abs()).max(0.).powi(2) * (1. - b.abs() * 16.).max(0.)
                    };
                    ray(u, v) + ray(v, u) + (1. - radius * 2.).max(0.).powi(2)
                }
                3 => (1. - radius * radius).max(0.).powi(2),
                4 => ((1. - radius) * 36.).clamp(0., 1.),
                5 => (1. - v.abs()).max(0.).powi(2),
                6 => ((1. - (radius - 0.85).abs() * 7.).max(0.)).powi(2),
                _ => 1.,
            };
            pixels.push(fade(WHITE, weight));
        }
    }
    unsafe {
        let atlas = r::LoadTextureFromImage(r::Image {
            data: pixels.as_mut_ptr().cast(),
            width: 512,
            height: 256,
            mipmaps: 1,
            format: r::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        });
        r::SetTextureFilter(atlas, r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
        atlas
    }
}

impl Renderer {
    pub fn patch(&self, index: i32, p: P, size: P, rotation: f32, color: Color) {
        let source = rect(
            (index % 4 * 128 + 1) as f32,
            (index / 4 * 128 + 1) as f32,
            126.,
            126.,
        );
        unsafe {
            r::DrawTexturePro(
                self.icons,
                source,
                rect(p.0, p.1, size.0, size.1),
                v(size * 0.5),
                rotation,
                color,
            );
        }
    }
    pub fn bloom(&self, p: P, radius: f32, tint: Color) {
        self.patch(0, p, P(radius * 2., radius * 2.), 0., tint);
    }
    pub fn halo(&self, p: P, radius: f32, tint: Color) {
        self.patch(1, p, P(2.17, 1.63) * radius, 0., tint);
    }
    pub fn star(&self, p: P, size: f32, tint: Color) {
        self.patch(2, p, P(size, size), 0., tint);
    }
    pub fn shadow(&self, p: P, radius: f32) {
        self.patch(3, p + P(3., 1.), P(3.3, 1.65) * radius, 0., fade(INK, 0.92));
    }
    pub fn disc(&self, p: P, radius: f32, tint: Color) {
        self.patch(4, p, P(radius * 2., radius * 2.), 0., tint);
    }
    fn beam(&self, a: P, b: P, width: f32, tint: Color) {
        let delta = b - a;
        self.patch(
            5,
            (a + b) * 0.5,
            P(delta.len(), width),
            delta.1.atan2(delta.0).to_degrees(),
            tint,
        );
    }
    fn shock(&self, p: P, radius: f32, tint: Color) {
        self.patch(6, p, P(2.32, 1.74) * radius, 0., tint);
    }
}

// A continuous strip with a narrow white crest and a translucent colored edge.
fn silk(
    path: impl Fn(f32) -> P,
    width: impl Fn(f32) -> f32,
    steps: usize,
    color: Color,
    opacity: f32,
) {
    let mut prev = path(0.);
    let mut tangent = normal((path(1. / steps as f32) - prev).unit());
    let mut radius = width(0.);
    unsafe {
        r::rlSetTexture(r::rlGetTextureIdDefault());
        r::rlDisableBackfaceCulling();
        r::rlBegin(r::RL_QUADS as i32);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let next = path(t);
            let new_normal = normal((path((t + 1. / steps as f32).min(1.)) - prev).unit());
            let next_width = width(t);
            let rim = fade(WHITE, opacity * 0.92);
            let top = fade(color, opacity * 0.76);
            let low = fade(color, opacity * 0.06);
            let vertex = |p: P, c: Color| {
                r::rlColor4ub(c.r, c.g, c.b, c.a);
                r::rlVertex2f(p.0, p.1);
            };
            for (outer, inner, first, last) in [
                (1.15, 0.82, low, rim),
                (0.82, 0.30, rim, top),
                (0.30, -1., top, low),
            ] {
                vertex(prev + tangent * (outer * radius), first);
                vertex(next + new_normal * (outer * next_width), first);
                vertex(next + new_normal * (inner * next_width), last);
                vertex(prev + tangent * (inner * radius), last);
            }
            prev = next;
            tangent = new_normal;
            radius = next_width;
        }
        r::rlEnd();
        r::rlSetTexture(0);
        r::rlEnableBackfaceCulling();
    }
}

fn guide(vw: &Renderer, a: P, to: P, range: f32, c: Color) {
    let off = flat(normal((to - a).unit()) * range);
    let b = a + flat(to - a);
    vw.beam(a, b, off.len() * 2.15, fade(c, 0.28));
    for dir in [1., -1.] {
        line(a + off * dir, b + off * dir, 1.1, fade(c, 0.86));
        line(b + off * dir, b + (b - a).unit() * 6., 1., fade(c, 0.79));
    }
}

pub fn floor(vw: &Renderer, g: &Match, lens: &Lens) {
    let player = g.units[0].pos;
    if let Some(aim) = g.aim {
        let start = lens.at(player);
        let end = aim.point(player);
        if !aim.manual
            && aim.slot != 2
            && let Some(id) = aim.target
        {
            let p = lens.at(g.units[id].pos);
            vw.halo(p, 24., GOLD);
            for i in 0..4 {
                let ray = polar(g.time * 2. + i as f32 * PI * 0.5);
                line(p + flat(ray) * 21., p + flat(ray) * 29., 2., GOLD);
            }
        }
        if aim.slot == 1 {
            vw.halo(lens.at(end), RADIUS, BLUE);
            vw.shock(lens.at(end), RADIUS, fade(LILAC, 0.6));
            line(start, lens.at(end), 1., fade(BLUE, 0.52));
        } else {
            guide(
                vw,
                start,
                start + end - player,
                [19., 0., 24., 41.][aim.slot],
                BLUE,
            );
            if aim.slot == 2 {
                for i in 1..=5 {
                    vw.halo(
                        lens.at(mix(player, end, i as f32 / 5.)),
                        16.,
                        fade(BLUE, 0.68),
                    );
                }
            }
        }
    }
    for fx in &g.spells {
        let p = lens.at(fx.from);
        let q = lens.at(fx.to);
        let t = fx.phase();
        let a = ((fx.spell.lifetime() - fx.age) * 3.1).clamp(0., 1.);
        match fx.spell {
            Spell::Orbit | Spell::Blast | Spell::Ward => {
                let (rad, ink) = match fx.spell {
                    Spell::Orbit => (RADIUS, LILAC),
                    Spell::Ward => (68., rgb(99, 255, 189)),
                    _ => (78., rgb(255, 110, 46)),
                };
                vw.halo(q, rad, fade(ink, 0.96 * a));
                vw.halo(q, rad - 4., fade(ink, 0.72 * a));
                vw.shock(q, rad, fade(ink, 0.37 * a));
                if t < 0. {
                    vw.halo(q, rad * (-t / fx.spell.windup()), fade(WHITE, 0.7));
                    continue;
                }
                if fx.spell == Spell::Orbit {
                    for j in 0..3 {
                        let angle = t * 4.7 + TAU * j as f32 / 3.;
                        let path = |u: f32| {
                            q + flat(polar(angle + u * 1.81) * (55. - u * 24.))
                                - P(0., 6. * (u * PI).sin())
                        };
                        silk(
                            path,
                            |u| 1. + 8. * (u * PI).sin(),
                            12,
                            rgb(163, 102, 255),
                            a,
                        );
                        vw.star(path(0.87), 13., fade(WHITE, a));
                    }
                } else if fx.spell == Spell::Ward {
                    for i in 0..6 {
                        let node = q + flat(polar(t * 1.7 + i as f32 * TAU / 6.) * 57.);
                        vw.halo(node, 8., fade(ink, a));
                        vw.star(node, 12., fade(WHITE, a));
                    }
                    vw.shock(q, rad * (t * 1.7).fract(), fade(ink, a));
                } else {
                    vw.shock(q, rad * (t * 4.).min(1.), fade(GOLD, a));
                    for k in 0..11 {
                        let axis = polar(k as f32 * 2.4);
                        let peak = q + flat(axis * (42. + (k as f32).sin() * 18.));
                        let knee = mix(q, peak, 0.58) + normal(axis) * 6.;
                        vw.beam(q, knee, 8., fade(RED, a));
                        line(q, knee, 1.5, fade(GOLD, a));
                        line(knee, peak, 1., fade(GOLD, a));
                    }
                }
            }
            Spell::Fire => {
                if t < 0. {
                    guide(vw, p, p + fx.to - fx.from, 29., RED);
                } else {
                    for j in 0..13 {
                        let at = mix(p, q, j as f32 / 12.);
                        let angle = fx.age * 12. + j as f32 * 15.74;
                        let tip = at + P(angle.cos() * 11., -12. - angle.sin() * 8.);
                        let root = at + P(-9., 6. * angle.sin());
                        line(root, at, 1.5, fade(GOLD, a));
                        line(at, tip, 1., fade(RED, a));
                        vw.beam(at, tip, 17., fade(rgb(255, 89, 24), a));
                        vw.star(tip, 9., fade(GOLD, a));
                    }
                    vw.beam(p, q, 9., fade(GOLD, a));
                }
            }
            Spell::Helix => {
                guide(vw, p, p + fx.to - fx.from, 41., fade(LILAC, a));
                if t < 0. {
                    vw.halo(p, 26. + 19. * (-t), fade(LILAC, a));
                }
            }
            Spell::Blink => {
                for j in 0..6 {
                    let f = j as f32 / 6.;
                    vw.halo(
                        mix(p, q, f),
                        17. + t * 9.,
                        fade(BLUE, a * (1. - t * 1.7).max(0.)),
                    );
                }
            }
            _ => {}
        }
    }
}

pub fn above(vw: &Renderer, g: &Match, lens: &Lens) {
    for fx in &g.spells {
        let t = fx.phase();
        let p = lens.at(fx.from) - P(0., 18.);
        let q = lens.at(fx.to) - P(0., 13.);
        let a = ((fx.spell.lifetime() - fx.age) * 3.1).clamp(0., 1.);
        if t < 0. {
            let f = (1. + t / fx.spell.windup()).clamp(0., 1.);
            vw.bloom(
                p,
                15. + f * 25.,
                fade(if fx.team == 0 { LILAC } else { GOLD }, 0.74),
            );
            vw.star(p, 30. * f, WHITE);
            continue;
        }
        match fx.spell {
            Spell::Helix => {
                let axis = normal((q - p).unit());
                let portion = (t / HELIX_TRAVEL).min(1.);
                let phase = t * 7.;
                let strands = |u: f32, sgn: f32| {
                    let step = portion * u;
                    let angle = TAU * step * 2.52 - phase;
                    let twist = sgn * angle.sin() * 26. * (step * 6.).min(1.);
                    let lift = sgn * angle.cos() * 8.;
                    mix(p, q, step) + axis * twist + P(0., lift)
                };
                for strand in [-1., 1.] {
                    let path = |u| strands(u, strand);
                    let radius = |u: f32| {
                        (2. + 8. * (u * PI).sin().max(0.).sqrt())
                            * (1. + strand * (u * TAU * 2.52 - phase).cos() * 0.26)
                    };
                    silk(
                        path,
                        radius,
                        36,
                        if strand < 0. {
                            rgb(127, 74, 254)
                        } else {
                            rgb(218, 120, 255)
                        },
                        a,
                    );
                    for i in 1..8 {
                        let pt = path((i as f32 / 8. + t * 0.4).fract());
                        vw.bloom(pt, 19., fade(LILAC, a * 0.45));
                        vw.star(pt, 12., fade(WHITE, a));
                    }
                }
                let tip = mix(p, q, portion);
                vw.bloom(tip, 39., fade(LILAC, a));
                vw.star(tip, 30., fade(WHITE, a));
            }
            Spell::Return => {
                let sample = |at: f32| lens.at(fx.head(at)) - P(0., 17.);
                let head = sample(t);
                silk(
                    |u| sample((t - 0.25 * (1. - u)).max(0.)),
                    |u| u * 6.,
                    13,
                    LILAC,
                    a,
                );
                for j in [0., PI] {
                    silk(
                        |u| head + polar(t * 18. + u * 2.72 + j) * 13.,
                        |u| u * 5. + 1.,
                        9,
                        LILAC,
                        a,
                    );
                }
                vw.bloom(head, 23., fade(LILAC, a * 0.84));
            }
            Spell::Blink => {
                silk(
                    |u| mix(p, q, u) + P(0., -12. * (u * PI).sin()),
                    |u| u * 12.,
                    10,
                    BLUE,
                    a,
                );
                vw.star(q, 36., fade(WHITE, a));
            }
            Spell::Bolt => {
                let tip = mix(p, q, t / 0.19);
                let c = team(fx.team);
                vw.beam(mix(p, q, (t - 0.08) / 0.19), tip, 6., fade(c, a));
                vw.star(tip, 13., fade(WHITE, a));
                vw.bloom(tip, 11., fade(c, a));
            }
            Spell::Blast | Spell::Ward => {
                let color = if fx.spell == Spell::Blast { GOLD } else { BLUE };
                for j in 0..9 {
                    let pos =
                        q + polar(j as f32 * 2.39) * (12. + t * 75.) - P(0., (t * 3.).sin() * 21.);
                    vw.star(pos, 14., fade(color, a));
                }
            }
            _ => {}
        }
    }
    for unit in &g.units {
        if unit.flash > 0. {
            let pt = lens.at(unit.pos) - P(0., 17.);
            vw.bloom(pt, 31., fade(GOLD, unit.flash * 5.));
            vw.star(pt, 38., fade(WHITE, unit.flash * 7.));
        }
    }
}
