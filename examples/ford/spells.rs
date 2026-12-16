use super::{matchplay::*, render::*};
use r::{Color, Texture2D};
use raylib_sys as r;
use std::f32::consts::{PI, TAU};

// One texture for additive highlights, ellipses, shadows, sparks and beam edges.
pub fn light_atlas() -> Texture2D {
    let mut pixels = Vec::with_capacity(512 * 512);
    for y in 0..512 {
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
                7=>1., // solid cloth ribbon
                _=>0.,

            };
            let index=4*(y/128)+x/128;
            let glyph=if index<8 {fade(WHITE,weight)} else {crate::particles::glyph(index,u,v)};
            pixels.push(glyph);
        }
    }
    unsafe {
        let atlas = r::LoadTextureFromImage(r::Image {
            data: pixels.as_mut_ptr().cast(),
            width: 512,
            height: 512,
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
        self.patch(3, p + P(3., 1.), P(3.3, 1.65) * radius, 0., fade(INK, 0.64));
    }
    pub fn disc(&self, p: P, radius: f32, tint: Color) {
        self.patch(4, p, P(radius * 2., radius * 2.), 0., tint);
    }
    pub(super) fn beam(&self, a: P, b: P, width: f32, tint: Color) {
        let delta = b - a;
        self.patch(
            5,
            (a + b) * 0.5,
            P(delta.len(), width),
            delta.1.atan2(delta.0).to_degrees(),
            tint,
        );
    }
    pub(super) fn shock(&self, p: P, radius: f32, tint: Color) {
        self.patch(6, p, P(2.32, 1.74) * radius, 0., tint);
    }
}

