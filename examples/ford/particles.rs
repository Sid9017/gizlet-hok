//! Mesh-only spell drawing. No UV coordinates, image samples or screen-facing sprites.
//! Static silhouettes come from Blender; changing volumes use swept cross sections.
use crate::geometry::{load_model, release_model};
use crate::matchplay::{P, normal};
use crate::render::{fade, rgb};
use raylib_sys::{self as r, Color};
use std::{cell::RefCell, path::Path};

#[derive(Clone, Copy)]
pub struct At {
    pub p: P,
    pub h: f32,
}
pub fn at(p: P, h: f32) -> At {
    At { p, h }
}
impl At {
    pub fn offset(self, p: P, h: f32) -> Self {
        at(self.p + p, self.h + h)
    }
}

#[derive(Clone, Copy)]
pub struct Palette(pub Color, pub Color, pub Color);
pub fn blend(a: Color, b: Color, t: f32) -> Color {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    rgb(f(a.r, b.r), f(a.g, b.g), f(a.b, b.b))
}
impl Palette {
    fn tone(self, k: f32, opacity: f32) -> Color {
        let color = if k < 0.5 {
            blend(self.0, self.1, k * 2.)
        } else {
            blend(self.1, self.2, k * 2. - 1.)
        };
        fade(color, opacity)
    }
}

#[derive(Clone, Copy)]
struct Vertex(At, Color);
struct Shape {
    vertices: Vec<(At, f32)>,
    indices: Vec<usize>,
}

#[derive(Clone, Copy)]
pub enum Form {
    Moon,
    Swallow,
    Spirit,
    Basalt,
    Spear,
    Leaf,
    Thorn,
    Lantern,
}

impl Shape {
    // Keep only the index list, offsets and palette weights. Instances with
    // different transforms can then share one draw call and one shader.
    fn read(path: &Path) -> Self {
        let model = load_model(path);
        assert_eq!(model.meshCount, 1);
        let mesh = unsafe { *model.meshes };
        let n = mesh.vertexCount as usize;
        assert!(n > 0 && !mesh.colors.is_null() && !mesh.vertices.is_null());
        let coords = unsafe { std::slice::from_raw_parts(mesh.vertices, n * 3) };
        let colors = unsafe { std::slice::from_raw_parts(mesh.colors, n * 4) };
        let vertices = coords
            .as_chunks::<3>()
            .0
            .iter()
            .zip(colors.as_chunks::<4>().0.iter())
            .map(|(v, c)| (at(P(v[0], v[2]), v[1]), c[0] as f32 / 255.))
            .collect();
        let indices = if mesh.indices.is_null() {
            (0..n).collect()
        } else {
            let ids = unsafe {
                std::slice::from_raw_parts(mesh.indices, mesh.triangleCount as usize * 3)
            };
            ids.iter().map(|&i| i as usize).collect::<Vec<_>>()
        };
        release_model(model);
        assert!(indices.len().is_multiple_of(3) && indices.iter().all(|&i| i < n));
        Self { vertices, indices }
    }
}

pub struct Magic {
    forms: [Shape; 8],
    shader: r::Shader,
    batch: RefCell<Batch>,
}
impl Magic {
    pub fn load(folder: &Path, shader: r::Shader) -> Self {
        let forms = [
            "moon", "swallow", "spirit", "basalt", "spear", "leaf", "thorn", "lantern",
        ]
        .map(|name| Shape::read(&folder.join(format!("{name}.glb"))));
        assert_ne!(shader.id, unsafe { r::rlGetShaderIdDefault() });
        Self {
            forms,
            shader,
            batch: RefCell::new(Batch::default()),
        }
    }

    // Must be called inside the same 3D camera as the actors. The solid
    // cores write depth; light and vapor can be occluded but never write it.
    pub fn draw(&self, compose: impl FnOnce(&mut Brush<'_>)) {
        let mut batch = self.batch.borrow_mut();
        batch.solid.clear();
        batch.soft.clear();
        batch.light.clear();
        batch.cues.clear();
        compose(&mut Brush {
            forms: &self.forms,
            batch: &mut batch,
            aiming: false,
        });
        unsafe {
            r::BeginShaderMode(self.shader);
            r::rlDisableBackfaceCulling();
            submit(&batch.solid);
            r::rlDisableDepthMask();
            submit(&batch.soft);
            r::BeginBlendMode(r::BlendMode::BLEND_ADDITIVE as i32);
            submit(&batch.light);
            r::EndBlendMode();
            // Only the held cast gets a visible-through-cover preview.
            if !batch.cues.is_empty() {
                r::rlDisableDepthTest();
                submit(&batch.cues);
                r::rlEnableDepthTest();
            }
            r::rlEnableDepthMask();
            r::rlEnableBackfaceCulling();
            r::EndShaderMode();
        }
    }
}
impl Drop for Magic {
    fn drop(&mut self) {
        unsafe {
            r::UnloadShader(self.shader);
        }
    }
}

fn submit(vertices: &[Vertex]) {
    debug_assert!(vertices.len().is_multiple_of(3));
    if vertices.is_empty() {
        return;
    }
    unsafe {
        // Reserve entire triangles across rlgl's smaller ES batch boundary.
        for block in vertices.chunks(1536) {
            r::rlCheckRenderBatchLimit(block.len() as i32);
            r::rlBegin(r::RL_TRIANGLES as i32);
            for &Vertex(pos, c) in block {
                r::rlColor4ub(c.r, c.g, c.b, c.a);
                r::rlVertex3f(pos.p.0, pos.h + crate::terrain::elevation(pos.p), pos.p.1);
            }
            r::rlEnd();
        }
        r::rlDrawRenderBatchActive();
    }
}

#[derive(Default)]
struct Batch {
    solid: Vec<Vertex>,
    soft: Vec<Vertex>,
    light: Vec<Vertex>,
    cues: Vec<Vertex>,
    transformed: Vec<Vertex>,
}
pub struct Brush<'a> {
    forms: &'a [Shape; 8],
    batch: &'a mut Batch,
    aiming: bool,
}
impl Brush<'_> {
    pub fn preview(&mut self, compose: impl FnOnce(&mut Self)) {
        self.aiming = true;
        compose(self);
        self.aiming = false;
    }
    pub fn mesh(
        &mut self,
        form: Form,
        origin: At,
        direction: P,
        scale: [f32; 3],
        colors: Palette,
        alpha: f32,
    ) {
        if alpha < 0.012 {
            return;
        }
        let axis = if direction.dot(direction) < 0.001 {
            P(1., 0.)
        } else {
            direction.unit()
        };
        let side = normal(axis);
        let shape = &self.forms[form as usize];
        let buf = &mut self.batch.transformed;
        buf.clear();
        for &(v, k) in &shape.vertices {
            let pt = origin.offset(
                axis * (v.p.0 * scale[0]) + side * (v.p.1 * scale[1]),
                v.h * scale[2],
            );
            buf.push(Vertex(
                pt,
                colors.tone(k, if self.aiming { alpha * 0.73 } else { alpha }),
            ));
        }
        let dst = if self.aiming {
            &mut self.batch.cues
        } else if alpha >= 0.995 {
            &mut self.batch.solid
        } else {
            &mut self.batch.soft
        };
        dst.extend(shape.indices.iter().map(|&i| buf[i]));
    }
    // Broken, soft edged light falloff. Width, rake and depth follow the
    // source (or its shadow); there is no stroked boundary or circular rim.
    pub fn spill(&mut self, origin: At, axis: P, span: P, color: Color, opacity: f32, lit: bool) {
        if opacity < 0.005 {
            return;
        }
        let dst = if lit {
            &mut self.batch.light
        } else {
            &mut self.batch.soft
        };
        let centre = Vertex(origin, fade(color, opacity));
        let edge = fade(color, 0.);
        let across = normal(axis);
        const PROFILE: [P; 9] = [
            P(-1., 0.12),
            P(-0.68, -0.64),
            P(-0.19, -0.86),
            P(0.44, -0.95),
            P(0.82, -0.51),
            P(1., 0.07),
            P(0.56, 0.79),
            P(0.07, 0.96),
            P(-0.57, 0.75),
        ];
        let outside = |v: P| {
            Vertex(
                origin.offset(axis * (v.0 * span.0) + across * (v.1 * span.1), -0.12),
                edge,
            )
        };
        let mut prev = outside(PROFILE[8]);
        for d in PROFILE {
            let next = outside(d);
            dst.extend([centre, prev, next]);
            prev = next;
        }
    }

    // Each cross-section has a dark keel, bright ridge and two different
    // edges. The spine and radius may both change over the lifetime.
    pub fn plume(
        &mut self,
        steps: usize,
        facing: P,
        palette: Palette,
        alpha: f32,
        path: impl Fn(f32) -> (At, f32),
    ) {
        if alpha < 0.015 {
            return;
        }
        let dst = &mut self.batch.soft;
        let mut prev = None;
        let mut side = normal(facing);
        let mut sample = path(0.);
        for i in 0..=steps {
            let (p, w) = sample;
            if i < steps {
                sample = path((i + 1) as f32 / steps as f32);
                let d = sample.0.p - p.p;
                if d.dot(d) > 0.22 {
                    let n = normal(d.unit());
                    side = (side + n * (if n.dot(side) < 0. { -0.73 } else { 0.73 })).unit();
                }
            }
            let v = |dx: f32, h: f32, k: f32, opacity: f32| {
                Vertex(
                    p.offset(side * (w * dx), h * w),
                    palette.tone(k, alpha * opacity),
                )
            };
            let row = [
                v(-1., 0., 0.08, 0.44),
                v(-0.55, 0.42, 0.5, 0.82),
                v(0.06, 0.77, 0.99, 0.98),
                v(0.61, 0.24, 0.65, 0.83),
                v(1., 0., 0.15, 0.24),
                v(0., -0.32, 0.25, 0.62),
            ];
            if let Some(old) = prev {
                let old: [Vertex; 6] = old;
                for j in 0..6 {
                    let k = (j + 1) % 6;
                    dst.extend([old[j], row[j], old[k], old[k], row[j], row[k]]);
                }
            }
            prev = Some(row);
        }
    }
    // A tumbling tetrahedral fleck with a bright facet, never a sprite.
    pub fn shard(&mut self, o: At, axis: P, r: f32, c: Palette, alpha: f32) {
        if r < 0.18 || alpha < 0.015 {
            return;
        }
        let a = Vertex(o.offset(axis * r, 0.34 * r), fade(c.2, alpha));
        let b = Vertex(
            o.offset(normal(axis) * (0.68 * r), -0.37 * r),
            fade(c.1, alpha),
        );
        let d = Vertex(o.offset(axis * (-r), -0.19 * r), fade(c.0, alpha));
        let e = Vertex(
            o.offset(normal(axis) * (-0.4 * r), 0.9 * r),
            fade(c.2, alpha),
        );
        self.batch.soft.extend([a, b, e, b, d, e, d, a, e, a, d, b]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matchplay::{Aim, Fx, Match, Source, Spell};

    // Use a tiny reference triangle in place of the loaded GLBs. All actual
    // motion, palette, timing and pass selection still run without a GPU.
    fn compose(game: &Match) -> Batch {
        let forms = std::array::from_fn(|_| Shape {
            vertices: vec![
                (at(P(-1., 0.), 0.), 0.),
                (at(P(1., 0.), 0.), 1.),
                (at(P(0., 1.), 1.), 0.5),
            ],
            indices: vec![0, 1, 2],
        });
        let mut batch = Batch::default();
        crate::spells::battle(
            &mut Brush {
                forms: &forms,
                batch: &mut batch,
                aiming: false,
            },
            game,
            [false; crate::terrain::TOWERS],
        );
        for layer in [&batch.solid, &batch.soft, &batch.light, &batch.cues] {
            assert!(layer.len().is_multiple_of(3));
            assert!(layer.iter().all(|Vertex(pos, _)| pos.p.0.is_finite()
                && pos.p.1.is_finite()
                && pos.h.is_finite()));
        }
        batch
    }

    #[test]
    fn releasing_a_skill_drops_the_through_cover_preview() {
        let mut game = Match::new(false);
        assert!(compose(&game).cues.is_empty());
        for (slot, spell) in crate::abilities::KITS[0]
            .map(|s| s.spell)
            .into_iter()
            .enumerate()
        {
            let aim = Aim {
                slot,
                spell,
                dir: P(1., 0.),
                distance: spell.reach(),
                target: None,
                manual: true,
            };
            game.aim = Some(aim);
            assert!(!compose(&game).cues.is_empty());
            game.aim = None;
            let from = game.units[0].pos;
            game.spells = vec![Fx::new(spell, from, aim.point(from), 0)];
            assert!(compose(&game).cues.is_empty());
        }
    }

    #[test]
    fn all_casts_and_projectiles_have_finite_geometry_through_expiry() {
        let mut game = Match::new(false);
        for spell in crate::abilities::KITS
            .into_iter()
            .flatten()
            .map(|s| s.spell)
            .into_iter()
            .chain([
                Spell::Fire,
                Spell::Ward,
                Spell::Blast,
                Spell::Bolt(Source::Tower),
                Spell::Bolt(Source::Troop),
            ])
            .chain((0..10).map(|id| Spell::Bolt(Source::Hero(id))))
        {
            for point in [P(0., 0.), P(spell.reach(), 0.)] {
                let mut fx = Fx::new(spell, P::default(), point, 0);
                for age in [
                    0.,
                    spell.windup(),
                    spell.windup() + fx.pulses()[0],
                    spell.lifetime() - 0.001,
                    spell.lifetime(),
                ] {
                    fx.age = age;
                    game.spells = vec![fx];
                    assert!(compose(&game).cues.is_empty());
                }
            }
        }
    }
}
