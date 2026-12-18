use super::matchplay::{Footman, P, Unit};
use crate::geometry::{load_model, release_model};
use raylib_sys as r;
use std::{cell::RefCell, path::Path};

pub fn water(p: P) -> bool {
    let along = p.dot(P(0.76, 0.65)) / 1.0001;
    let width = 66. + 7. * (along * 0.023).sin() + 3. * (along * 0.047).cos();
    let bridge = crate::terrain::map().bridge;
    p.dot(P(0.65, -0.76)).abs() < width && (along.abs() - bridge.0).abs() > bridge.1
}

pub struct Plant {
    pub pos: P,
    pub tree: bool,
    ground: u8,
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
                    ground: (crate::terrain::elevation(P(x, z)) * 2.).round() as u8,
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
    pub fn update(&mut self, dt: f32, time: f32, units: &[Unit], army: &[Footman]) {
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

// One RGBA texel per independent bend cell. Keep the dense geometry in
// static vertex buffers and stream a small motion table, even on a full lane.
const SIDE: usize = 128;
fn motion(p: &Plant) -> r::Color {
    let encode = |offset: f32| (128. + 4. * offset).round() as u8;
    r::Color {
        r: encode(p.bend.0),
        g: encode(p.bend.1),
        b: (p.flatten * 255.).round() as u8,
        // Alpha stores the grass root elevation in half units. Trees only sway.
        a: if p.tree { 255 } else { p.ground },
    }
}

struct Tile {
    mesh: r::Mesh,
    transform: r::Matrix,
    bounds: r::BoundingBox,
}
pub struct Foliage {
    models: [r::Model; 2],
    tiles: Vec<Tile>,
    material: r::Material,
    clock: i32,
    texels: RefCell<Vec<r::Color>>,
}
impl Foliage {
    pub fn load(root: &Path, shader: r::Shader) -> Self {
        let models = ["boughs.glb", "rushes.glb"].map(|file| load_model(&root.join(file)));
        let mut texels = vec![
            r::Color {
                r: 128,
                g: 128,
                b: 0,
                a: 0
            };
            SIDE * SIDE
        ];
        let count = include_str!("roots.txt").lines().count();
        assert!(count <= texels.len());
        let mut tiles = Vec::new();
        unsafe {
            let mut material = r::LoadMaterialDefault();
            material.shader = shader;
            let map = r::LoadTextureFromImage(r::Image {
                data: texels.as_mut_ptr().cast(),
                width: SIDE as i32,
                height: SIDE as i32,
                mipmaps: 1,
                format: r::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            });
            assert!(map.id != 0);
            r::SetTextureFilter(map, r::TextureFilter::TEXTURE_FILTER_POINT as i32);
            (*material.maps).texture = map;
            let clock = r::GetShaderLocation(shader, c"elapsed".as_ptr());
            for model in &models {
                for i in 0..model.meshCount as usize {
                    let mesh = *model.meshes.add(i);
                    assert!(!mesh.texcoords.is_null() && mesh.vertexCount <= 65535);
                    let coords =
                        std::slice::from_raw_parts(mesh.texcoords, mesh.vertexCount as usize * 2);
                    assert!(
                        coords
                            .as_chunks::<2>()
                            .0
                            .iter()
                            .all(|[_, v]| (0.5 - v) >= 0. && (0.5 - v) < count as f32),
                        "plant outside motion table"
                    );
                    tiles.push(Tile {
                        mesh,
                        transform: model.transform,
                        bounds: r::GetMeshBoundingBox(mesh),
                    });
                }
            }
            Self {
                models,
                tiles,
                material,
                clock,
                texels: RefCell::new(texels),
            }
        }
    }
    pub fn draw(&self, habitat: &Habitat, center: P, elapsed: f32, overview: bool) {
        let mut texels = self.texels.borrow_mut();
        for (pixel, plant) in texels.iter_mut().zip(&habitat.plants) {
            *pixel = motion(plant);
        }
        unsafe {
            r::UpdateTexture((*self.material.maps).texture, texels.as_ptr().cast());
            r::SetShaderValue(
                self.material.shader,
                self.clock,
                (&elapsed as *const f32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
            r::rlDisableBackfaceCulling();
            for tile in &self.tiles {
                // Project the full height range onto the fixed 3/4 camera.
                // Include a 40px guard for gusts and contact displacement.
                let b = tile.bounds;
                if !overview
                    && (b.min.x > center.0 + 360.
                        || b.max.x < center.0 - 360.
                        || (b.min.z - center.1) * 0.75 - b.max.y * 0.662 > 280.
                        || (b.max.z - center.1) * 0.75 - b.min.y * 0.662 < -280.)
                {
                    continue;
                }
                r::DrawMesh(tile.mesh, self.material, tile.transform);
            }
            r::rlEnableBackfaceCulling();
        }
    }
}
impl Drop for Foliage {
    fn drop(&mut self) {
        for model in self.models {
            release_model(model);
        }
        // The material owns the wind program and the single motion texture.
        unsafe {
            r::UnloadMaterial(self.material);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matchplay::{Input, Match};

    #[test]
    fn motion_table_fits_all_roots_and_preserves_rest_and_contact() {
        let mut field = Habitat::new();
        assert!(field.plants.len() <= SIDE * SIDE);
        let tree = field.plants.iter().find(|p| p.tree).unwrap();
        assert_eq!(motion(tree).a, 255);
        let grass = field
            .plants
            .iter_mut()
            .find(|p| !p.tree && p.ground == 0)
            .unwrap();
        let rest = motion(grass);
        assert_eq!((rest.r, rest.g, rest.b, rest.a), (128, 128, 0, 0));
        grass.bend = P(-4., 7.25);
        grass.flatten = 1.;
        let bent = motion(grass);
        assert_eq!((bent.r, bent.g, bent.b, bent.a), (112, 157, 255, 0));
    }

    #[test]
    fn flattening_uses_the_grass_roots_on_both_raised_courts() {
        let mut field = Habitat::new();
        for team in 0..2 {
            let core = crate::terrain::map().core[team];
            let grass = field
                .plants
                .iter_mut()
                .find(|p| !p.tree && (p.pos - core).len() < 200.)
                .unwrap();
            grass.flatten = 1.;
            let sample = motion(grass);
            assert!(sample.a > 0 && sample.a < 128);
            assert_eq!(sample.a as f32 * 0.5, crate::terrain::elevation(core));
            assert_eq!(sample.b, 255);
        }
    }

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

#[test]
fn stone_bridges_keep_feet_out_of_water() {
    for side in [-1., 1.] {
        assert!(!water(
            P(0.76, 0.65) * (side * crate::terrain::map().bridge.0)
        ));
    }
    assert!(water(P::default()));
}
