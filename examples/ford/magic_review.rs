//! Fixed-camera skill checks use the live renderer and simulation timings.
//! Isolate each cast from unrelated AI actions for the review sequence.
use super::{matchplay::*, render::Renderer, sound};
use std::path::Path;

pub fn export(renderer: &Renderer, output: &Path, stills: bool) {
    const DT: f32 = 1. / 30.;
    const RELEASE: usize = 18;
    let mut audio = sound::Review::new(21);
    for (slot, (caster, spell)) in [
        (0, Spell::Return),
        (0, Spell::Orbit),
        (0, Spell::Blink),
        (0, Spell::Helix),
        (1, Spell::Fire),
        (2, Spell::Ward),
        (3, Spell::Blast),
    ]
    .into_iter()
    .enumerate()
    {
        let mut game = Match::new(false);
        game.army.clear();
        game.camera = P::default();
        let target = if caster == 0 { 1 } else { 0 };
        let from = match spell {
            Spell::Helix => P(-149., 87.),
            Spell::Blink => P(-57., 46.),
            Spell::Ward => P(8., -9.),
            _ if caster == 0 => P(-101., 77.),
            _ => P(118., -70.),
        };
        let dir = if caster == 0 {
            P(0.836, -0.549).unit()
        } else {
            P(-0.836, 0.549).unit()
        };
        let distance = match spell {
            Spell::Orbit | Spell::Blast => 172.,
            Spell::Ward => 0.,
            _ => spell.reach(),
        };
        let victim = match spell {
            Spell::Orbit | Spell::Blast => distance,
            Spell::Ward => 55.,
            Spell::Blink => 84.,
            _ => 174.,
        };
        for (i, u) in game.units.iter_mut().enumerate() {
            if i != caster && i != target {
                u.hp = 0.;
                u.respawn = 10.;
            }
        }
        game.units[caster].pos = from;
        game.units[caster].face = dir;
        game.units[target].pos = from + dir * victim;
        game.units[target].face = dir * (-1.);
        if spell == Spell::Ward {
            game.units[target].hp = 121.;
            game.units[caster].hp = 166.;
        }
        let aim = Aim {
            slot,
            spell,
            dir,
            distance,
            target: Some(Target::Hero(target)),
            manual: false,
        };
        if slot < 4 {
            game.aim = Some(aim);
        }
        game.preview = Some(slot);
        for frame in 0..90 {
            game.time = frame as f32 * DT;
            game.cues = 0;
            game.shake = (game.shake - DT).max(0.);
            game.advance_units(DT);
            if frame == RELEASE {
                game.aim = None;
                let dest = if slot < 4 {
                    aim.point(from)
                } else {
                    from + dir * distance
                };
                if spell == Spell::Blink {
                    game.units[caster].pos = dest;
                }
                game.units[caster].attack = 0.39;
                game.launch(spell, from, dest, side(caster));
            }
            game.effects(DT);
            game.habitat.update(DT, game.time, &game.units, &game.army);
            let index = slot * 90 + frame;
            audio.add(index, game.cues);
            let shot = match slot {
                0 => [10, 25, 32, 41],
                1 => [11, 26, 33, 44],
                2 => [12, 19, 22, 28],
                3 => [11, 29, 44, 52],
                4 => [31, 38, 46, 54],
                5 => [25, 32, 37, 43],
                _ => [30, 42, 46, 52],
            };
            if stills && !shot.contains(&frame) {
                continue;
            }
            renderer.draw(&game, false, false);
            if shot.contains(&frame) {
                renderer.capture(&output.join(format!("spell-{slot}-{frame:02}.png")));
            }
            if !stills {
                renderer.capture(&output.join(format!("cast-{index:04}.png")));
            }
        }
    }
    if !stills {
        audio.write(&output.join("casts.pcm"));
    }
}
