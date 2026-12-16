//! Short deterministic percussion and brush sounds, shared by the portable
//! player and the fixed-step review export. No sound files or mixer thread
//! are needed until the user starts playing.
use crate::matchplay::Cue;
use raylib_sys as r;
use std::f32::consts::TAU;

const RATE: usize = 24_000;
fn sample(cue: Cue) -> Vec<i16> {
    let mut seed = 49193_u32;
    let mut low = 0.;
    let mut phase = 0.;
    let (duration, base, sweep, noise, decay) = match cue {
        Cue::Wind => (0.32, 340., -220., 0.78, 7.),
        Cue::Chime => (0.52, 855., 23., 0.03, 6.),
        Cue::Rush => (0.22, 225., -145., 0.81, 11.),
        Cue::Rise => (0.68, 180., 580., 0.31, 0.7),
        Cue::Tap => (0.12, 200., -85., 0.29, 36.),
        Cue::Crack => (0.24, 159., -84., 0.37, 14.),
        Cue::Drum => (0.42, 128., -78., 0.26, 9.),
        Cue::Mend => (0.48, 620., 5., 0.01, 7.),
        Cue::Roll => (0.64,142.,-76.,0.48,1.6),
        Cue::Water => (0.56,365.,475.,0.18,3.4),
        Cue::Thorn => (0.78,215.,-106.,0.74,1.8),
        Cue::Cast => (0.135,510.,-300.,0.29,16.),
    };
    let mut pcm = Vec::with_capacity((RATE as f32 * duration) as usize);
    for k in 0..(RATE as f32 * duration) as usize {
        let t = k as f32 / RATE as f32;
        let f = t / duration;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = seed as f32 / 2147483648. - 1.;
        low += 0.34 * (white - low);
        let hit = matches!(cue, Cue::Drum | Cue::Tap | Cue::Crack);
        let freq = base + sweep * f + if hit { 245. * (-115. * t).exp() } else { 0. };
        phase += freq * TAU / RATE as f32;
        let pitched = phase.sin() + 0.33 * (phase * 1.502).sin() + 0.16 * (phase * 2.04).sin();
        let envelope = if hit {
            (t * 1200.).min(1.)
        } else {
            (t * 36.).min(1.)
        } * (-decay * t).exp()
            * ((1. - f) * 8.).min(1.);
        let texture = if hit { white * (-42. * t).exp() } else { low };
        let envelope = envelope * match cue{
            Cue::Roll=> (-5.*(f*4.).fract()).exp(),
            Cue::Water=> 0.7+0.3*(f*TAU*5.).sin(),
            Cue::Thorn=> 0.32+f*2.,
            _=>1.,
        };
        let gain = match cue {
            Cue::Tap => 0.075,
            Cue::Drum => 0.44,
            Cue::Crack => 0.24,
            Cue::Rise => 0.11,
            _ => 0.19,
        };
        pcm.push(
            ((pitched * (1. - noise) + texture * noise * 2.4) * gain * envelope * 32767.) as i16,
        );
    }
    pcm
}

#[derive(Default)]
pub struct Engine {
    sounds: Vec<r::Sound>,
    attempted: bool,
}
impl Engine {
    pub fn play(&mut self, mask: u16, unlock: bool) {
        unsafe {
            if !self.attempted && unlock {
                self.attempted = true;
                r::InitAudioDevice();
                if r::IsAudioDeviceReady() {
                    for cue in Cue::ALL {
                        let mut pcm = sample(cue);
                        self.sounds.push(r::LoadSoundFromWave(r::Wave {
                            frameCount: pcm.len() as u32,
                            sampleRate: RATE as u32,
                            sampleSize: 16,
                            channels: 1,
                            data: pcm.as_mut_ptr().cast(),
                        }));
                    }
                }
            }
            for (cue, audio) in Cue::ALL.iter().zip(&self.sounds) {
                if mask & cue.bit() != 0 && audio.frameCount > 0 {
                    r::PlaySound(*audio);
                }
            }
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        if !self.sounds.is_empty() {
            unsafe {
                for clip in self.sounds.drain(..) {
                    r::UnloadSound(clip);
                }
                r::CloseAudioDevice();
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub struct Review(Vec<i16>);
#[cfg(target_os = "macos")]
impl Review {
    pub fn new(seconds: usize) -> Self {
        Self(vec![0; seconds * RATE])
    }
    pub fn add(&mut self, frame: usize, mask: u16) {
        for cue in Cue::ALL {
            if mask & cue.bit() != 0 {
                for (dst, v) in self.0[frame * RATE / 30..].iter_mut().zip(sample(cue)) {
                    *dst = dst.saturating_add(v);
                }
            }
        }
    }
    pub fn write(&self, path: &std::path::Path) {
        let bytes: Vec<u8> = self.0.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(path, bytes).unwrap();
    }
}
