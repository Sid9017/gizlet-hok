use super::matchplay::{Footman, P, Unit};
use crate::geometry::{draw_model, load_model, release_model};
use crate::render::WHITE;
use raylib_sys as r;
use std::{cell::RefCell, path::Path};

pub fn water(p: P) -> bool {
    let along = p.dot(P(0.76, 0.65)) / 1.0001;
    let width = 66. + 7. * (along * 0.023).sin() + 3. * (along * 0.047).cos();
    p.dot(P(0.65, -0.76)).abs() < width
}

pub struct Plant {
    pub pos: P,
    pub tree: bool,
    pub bend: P,
    pub flatten: f32,
    velocity: P,
}
#[derive(Clone, Copy)]
pub struct Ripple {
    pub at: P,
    pub age: f32,
    pub size: f32,
    pub axis: P,
}

pub struct Habitat {
    pub plants: Vec<Plant>,
    pub ripples: Vec<Ripple>,
    next: f32,
}
impl Habitat {
    pub fn new() -> Self {
        let plants = include_str!("roots.txt")
            .lines()
            .map(|l| {
                let mut data = l.split_whitespace();
                let x = data.next().unwrap().parse().unwrap();
                let z = data.next().unwrap().parse().unwrap();
                Plant {
                    pos: P(x, z),
                    tree: data.next() == Some("1"),
                    bend: P::default(),
                    flatten: 0.,
                    velocity: P::default(),
                }
            })
            .collect();
        Self {
            plants,
            ripples: vec![],
            next: 0.,
        }
    }
    pub fn update(&mut self, dt: f32, time: f32, units: &[Unit; 4], army: &[Footman]) {
        if dt <= 0. {
            return;
        }
        for wave in &mut self.ripples {
            wave.age += dt;
        }
        self.ripples.retain(|w| w.age < 0.65);
        self.next -= dt;
        let emit = self.next <= 0.;
        if emit {
            self.next += 0.155;
        }
        let walkers = units
            .iter()
            .filter(|u| u.hp > 0.)
            .map(|u| (u.pos, u.face, 1., u.walking))
            .chain(
                army.iter()
                    .filter(|m| m.hp > 0.)
                    .map(|m| (m.pos, m.velocity.unit(), 0.5, m.velocity.len() > 0.01)),
            );
        if emit {
            for (pos, dir, size, moving) in walkers.clone() {
                if moving && water(pos) && self.ripples.len() < 52 {
                    self.ripples.push(Ripple {
                        at: pos,
                        age: 0.,
                        size,
                        axis: dir,
                    });
                }
            }
        }
        for plant in &mut self.plants {
            let p = plant.pos;
            let wind = (time * 2.6 + p.0 * 0.021 + p.1 * 0.012).sin()
                + 0.4 * (time * 4.7 - p.1 * 0.044).sin();
            let mut flat = 0_f32;
            let mut push = P::default();
            for (pos, dir, size, moving) in walkers.clone() {
                let d = p - pos;
                let radius = if plant.tree {
                    70. + size * 38.
                } else {
                    11. + size * 20.
                };
                let distance = d.dot(d);
                if distance >= radius * radius {
                    continue;
                }
                let proximity = (1. - distance.sqrt() / radius).min(1.);
                let strength = if plant.tree {
                    proximity * if moving { 1. } else { 0.26 }
                } else {
                    (proximity * 1.8).min(1.)
                };
                flat = flat.max(strength);
                push = push + (d.unit() + dir * 0.5) * strength;
            }
            plant.flatten +=
                (flat - plant.flatten) * (dt * if plant.flatten < flat { 24. } else { 5. }).min(1.);
            let rest = P(wind, 0.42 * wind) * if plant.tree { 3.1 } else { 2.4 };
            let strength = if plant.tree { 17. } else { 8. };
            let target = rest + push.unit() * (plant.flatten * strength);
            if plant.tree {
                // A damped trunk springs past its resting point on release.
                plant.velocity =
                    plant.velocity + ((target - plant.bend) * 85. - plant.velocity * 8.) * dt;
                plant.bend = plant.bend + plant.velocity * dt;
            } else {
                plant.bend = plant.bend + (target - plant.bend) * (dt * 23.).min(1.);
            }
        }
    }
}

// One vertex upload per foliage batch. UV.x encodes root-to-tip weight,
// UV.y selects the independent plant. Never overwrite the bind positions.
pub struct Foliage {
    model: r::Model,
    offsets: Vec<(usize, f32)>,
    scratch: RefCell<Vec<[f32; 3]>>,
}
impl Foliage {
    pub fn load(path: &Path) -> Self {
        let model = load_model(path);
        assert_eq!(model.meshCount, 1);
        let mesh = unsafe { *model.meshes };
        let count = mesh.vertexCount as usize;
        let coords = unsafe { std::slice::from_raw_parts(mesh.texcoords, count * 2) };
        let offsets = coords
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[weight, id]| ((0.5 - id).round() as usize, *weight))
            .collect();
        Self {
            model,
            offsets,
            scratch: RefCell::new(vec![[0.; 3]; count]),
        }
    }
    pub fn draw(&self, habitat: &Habitat) {
        let mesh = unsafe { *self.model.meshes };
        let mut data = self.scratch.borrow_mut();
        let base = unsafe { std::slice::from_raw_parts(mesh.vertices, data.len() * 3) }
            .as_chunks::<3>()
            .0;
        for ((dst, p), &(id, w)) in data.iter_mut().zip(base).zip(&self.offsets) {
            let plant = &habitat.plants[id];
            let h = if plant.tree {
                p[1]
            } else {
                p[1] * (1. - plant.flatten * 0.83)
            };
            *dst = [p[0] + plant.bend.0 * w, h, p[2] + plant.bend.1 * w];
        }
        unsafe {
            r::UpdateMeshBuffer(
                mesh,
                0,
                data.as_ptr().cast(),
                std::mem::size_of_val(&data[..]) as i32,
                0,
            );
            r::rlDisableBackfaceCulling();
            draw_model(self.model, P::default(), 0., 0., 1., WHITE);
            r::rlEnableBackfaceCulling();
        }
    }
}
impl Drop for Foliage {
    fn drop(&mut self) {
        release_model(self.model);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matchplay::{Input, Match};

    #[test]
    fn traversal_bends_nearby_plants_then_restores_them() {
        let mut g = Match::new(false);
        g.army.clear();
        for u in &mut g.units[1..] {
            u.hp = 0.;
            u.respawn = 100.;
        }
        g.units[0].pos = P(-54., 18.);
        let mut peak = 0_f32;
        let mut tree = 0_f32;
        let mut wake = false;
        let mut control = Habitat::new();
        let mut idle = g.units;
        idle[0].hp = 0.;
        for frame in 0..140 {
            let direction = match frame {
                0..=28 => P(-1., 0.2),
                29..=46 => P::default(),
                47..=116 => P(1., -0.20),
                _ => P::default(),
            };
            g.step(
                1. / 30.,
                Input {
                    motion: direction,
                    ..Input::default()
                },
            );
            control.update(1. / 30., g.time, &idle, &[]);
            for (p, q) in g.habitat.plants.iter().zip(&control.plants) {
                if p.pos.0 < -95. {
                    if p.tree {
                        tree = tree.max((p.bend - q.bend).len());
                    } else {
                        peak = peak.max(p.flatten);
                        if frame == 139 {
                            assert!(p.flatten < 0.01);
                        }
                    }
                }
            }
            if frame > 65 && !g.habitat.ripples.is_empty() {
                wake = true;
            }
        }
        assert!(peak > 0.95 && tree > 3. && wake, "{peak}, {tree}, {wake}");
        assert!(g.habitat.ripples.is_empty());
    }

    #[test]
    fn soldiers_leave_ripples_only_when_crossing_water() {
        let mut g = Match::new(false);
        for u in &mut g.units {
            u.hp = 0.;
        }
        g.army.truncate(1);
        g.army[0].pos = P(0., 0.);
        g.army[0].velocity = P(0.5, 0.);
        g.habitat.update(1. / 30., 0., &g.units, &g.army);
        assert_eq!(g.habitat.ripples.len(), 1);
        g.army[0].pos = P(-108., 107.);
        for i in 0..30 {
            g.habitat
                .update(1. / 30., i as f32 / 30., &g.units, &g.army);
        }
        assert!(g.habitat.ripples.is_empty());
        assert!(g.habitat.plants.iter().any(|p| p.bend.len() > 1.));
    }
}
