use crate::abilities::{Art, KITS, Shape, Skill};
use crate::terrain::{self, CAMPS, HERO, TOWERS, map, motion};
pub use riftwatch::battle::Point as P;
use std::f32::consts::TAU;
#[path = "combat.rs"]
mod combat;
#[path = "strategy.rs"]
mod strategy;

pub const DIRECTION: P = P(0.773, -0.634);
pub const HELIX_TRAVEL: f32 = 0.08;
pub const TIME: f32 = riftwatch::battle::MATCH_SECONDS;
pub const BASE_HP: f32 = riftwatch::battle::GATES;
pub const CORE_HP: f32 = riftwatch::battle::CORES;
pub const PLAYER_HP: f32 = 240.;
pub const COUNT: usize = crate::showcase::HEROES.len();
const ROSTER: [usize; COUNT] = [0, 1, 2, 3, 4, 6, 5, 7, 8, 9];

pub fn side(id: usize) -> usize {
    id % 2
}
pub fn forward(team: usize) -> P {
    DIRECTION * if team == 0 { 1. } else { -1. }
}
pub fn normal(p: P) -> P {
    P(-p.1, p.0)
}
pub fn mix(a: P, b: P, t: f32) -> P {
    a + (b - a) * t.clamp(0., 1.)
}
pub fn along(origin: P, end: P, position: P) -> f32 {
    let line = end - origin;
    let closest = (position - origin).dot(line) / line.dot(line).max(0.0001);
    (position - mix(origin, end, closest)).len()
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub motion: P,
    pub look: P,
    pub down: [bool; 4],
    pub press: [bool; 4],
    pub attack: bool,
    pub start: bool,
    pub cancel: bool,
    pub pause: bool,
    pub replay: bool,
    pub switch: bool,
    pub inspect: bool,
    pub change: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Hero(usize),
    Camp(usize),
    Soldier(u32),
    Tower(usize),
    Core(usize),
}

#[derive(Default, Clone, Copy)]
pub struct Unit {
    pub hero: usize,
    pub pos: P,
    pub face: P,
    pub hp: f32,
    pub respawn: f32,
    pub stride: f32,
    pub walking: bool,
    pub attack: f32,
    pub flash: f32,
    pub recoil: P,
    pub basic: f32,
    pub cooldown: [f32; 4],
    pub slow: f32,
    pub root: f32,
    pub shield: f32,
    shield_time: f32,
    absorbed: f32,
    pub shell: f32,
    pub guard: f32,
    pub link: Option<usize>,
    pub protected: Option<usize>,
    pub anchor: Option<P>,
    pub seeds: [Option<P>; 2],
    anchor_time: f32,
    haste: f32,
    immunity: f32,
    sprint: f32,
    pub mark: Option<Target>,
    marks: u8,
    mark_time: f32,
    split: u8,
    taunt: Option<usize>,
    taunt_time: f32,
    combat: f32,
    recall: bool,
    via: P,
    think: f32,
    next_skill: usize,
    recovery: f32,
}
impl Unit {
    fn new(id: usize, hero: usize) -> Self {
        let team = side(id);
        let f = forward(team);
        // Five clear silhouettes around the lotus, mirrored at the far spring.
        let offset = [
            P(57., -57.),
            P(-32., -75.),
            P(79., 29.),
            P(-79., -5.),
            P(0., 64.),
        ][id / 2];
        Self {
            hero,
            pos: map().well[team] + offset * if team == 0 { 1. } else { -1. },
            face: f,
            hp: PLAYER_HP,
            basic: 0.4,
            recovery: 0.28 + id as f32 * 0.1,
            ..Self::default()
        }
    }
    pub fn kit(&self) -> &'static [Skill; 4] {
        &KITS[self.hero]
    }
    pub fn lane(&self) -> usize {
        match self.hero {
            1 | 4 => 0,
            2 | 5 | 6 | 7 => 2,
            _ => 1,
        }
    }
    fn range(&self) -> f32 {
        match self.hero {
            1 | 4 | 8 | 9 => 103.,
            5 | 6 => 189.,
            _ => 166.,
        }
    }
    pub fn ready(&self, slot: usize) -> bool {
        self.cooldown[slot] <= 0.
            && self.shell <= 0.
            && match self.kit()[slot].shape {
                Shape::Swap if self.root > 0. => false,
                Shape::Return | Shape::Swap => self
                    .anchor
                    .is_some_and(|p| (p - self.pos).len() <= self.kit()[slot].reach),
                Shape::Dash => self.root <= 0.,
                _ => true,
            }
    }
    fn walk(&mut self, motion: P, speed: f32, dt: f32) {
        let motion = if self.root > 0. || self.shell > 0. {
            P::default()
        } else {
            motion
        };
        let speed = if self.sprint > 0. && self.combat <= 0. {
            speed * 1.44
        } else {
            speed
        };
        let speed = if self.slow > 0. { speed * 0.32 } else { speed };
        self.walking = motion.len() > 0.1;
        if self.walking {
            let shift = motion.unit() * (dt * speed * motion.len().min(1.));
            let old = self.pos;
            self.pos = crate::terrain::motion(old, shift, HERO, true);
            let distance = (self.pos - old).len();
            self.walking = distance > 0.01;
            self.face = motion.unit();
            self.stride = (self.stride + distance / 47.).fract();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Hero(usize),
    Tower,
    Troop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spell {
    Return,
    Orbit,
    Blink,
    Helix,
    Fire,
    Blast,
    Ward,
    Bolt(Source),
    Art(Art),
}

#[derive(Clone, Copy)]
pub struct Aim {
    pub slot: usize,
    pub spell: Spell,
    pub dir: P,
    pub distance: f32,
    pub target: Option<Target>,
    pub manual: bool,
}
impl Aim {
    pub fn point(&self, from: P) -> P {
        let delta = self.dir * self.distance;
        if self.spell.spec().shape == Shape::Dash
            || matches!(self.spell, Spell::Art(Art::Decoy | Art::Bridge))
        {
            motion(from, delta, HERO, false)
        } else {
            from + delta
        }
    }
}
#[derive(Clone, Copy)]
pub struct Fx {
    pub spell: Spell,
    pub from: P,
    pub to: P,
    pub team: usize,
    pub age: f32,
    pulses: u8,
    owner: Option<usize>,
    target: Option<Target>,
    power: f32,
}
impl Fx {
    pub fn new(spell: Spell, from: P, to: P, team: usize) -> Self {
        Self {
            spell,
            from,
            to,
            team,
            age: 0.,
            pulses: 0,
            owner: None,
            target: None,
            power: spell.spec().power,
        }
    }

    pub fn phase(self) -> f32 {
        self.age - self.spell.windup()
    }
    pub fn head(self, t: f32) -> P {
        match self.spell {
            Spell::Return => {
                let t = (t / 0.89).clamp(0., 1.);
                let axis = (self.to - self.from).unit();
                mix(self.from, self.to, 1. - (1. - t * 2.).abs())
                    + normal(axis) * ((t * TAU).sin() * 14.)
            }
            Spell::Bolt(_) => mix(self.from, self.to, t / 0.19),
            _ => self.to,
        }
    }

    fn damage(self, p: P) -> f32 {
        let d = self.to - self.from;
        let distance = match self.spell {
            Spell::Return => (p - self.head(self.phase())).len(),
            Spell::Blink | Spell::Art(Art::Rush) => along(self.from, self.to, p),
            Spell::Art(Art::Flock) => [-0.32_f32, 0., 0.32]
                .into_iter()
                .map(|a| along(self.from, self.from + d * a.cos() + normal(d) * a.sin(), p))
                .fold(f32::MAX, f32::min),
            Spell::Art(Art::Tail | Art::Ink) => {
                let relative = p - self.from;
                if relative.len() <= d.len() && relative.unit().dot(d.unit()) >= 0.44 {
                    0.
                } else {
                    f32::MAX
                }
            }
            _ if matches!(self.spell.spec().shape, Shape::Line | Shape::Return) => {
                along(self.from, self.to, p)
            }
            _ => (p - self.to).len(),
        };
        if distance < self.spell.radius() {
            self.power
        } else {
            0.
        }
    }
    pub fn pulses(self) -> &'static [f32] {
        match self.spell {
            Spell::Return => &[0.09, 0.20, 0.30, 0.42, 0.55, 0.66, 0.76, 0.87],
            Spell::Orbit => &[0., 0.53, 1.06, 1.59],
            Spell::Helix => &[HELIX_TRAVEL, 0.32, 0.57, 0.77],
            Spell::Blink => &[0.08],
            Spell::Fire => &[0.1, 0.57],
            Spell::Bolt(_) => &[0.19],
            Spell::Art(Art::Taunt) => &[0., 0.45, 0.9],
            Spell::Art(Art::Swarm) => &[0., 0.47, 0.94, 1.41, 1.88],
            Spell::Art(Art::Execute) => &[0., 0.18, 0.4],
            Spell::Art(Art::Twins) => &[0., 0.36],
            _ => &[0.],
        }
    }
    fn due(&self) -> bool {
        self.pulses()
            .get(self.pulses as usize)
            .is_some_and(|&time| self.phase() >= time)
    }
}

pub const SOLDIER_HP: f32 = 52.;
pub const VANGUARD_HP: f32 = 148.;
pub struct Footman {
    pub vanguard: bool,
    pub lane: usize,
    serial: u32,
    waypoint: usize,
    pub shield: f32,
    pub velocity: P,
    pub pos: P,
    pub team: usize,
    pub hp: f32,
    pub next: f32,
}
impl Footman {
    pub fn max_hp(&self) -> f32 {
        if self.vanguard {
            VANGUARD_HP
        } else {
            SOLDIER_HP
        }
    }
    pub fn damage(&self) -> f32 {
        if self.vanguard { 21. } else { 9. }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Wind,
    Chime,
    Rush,
    Rise,
    Tap,
    Crack,
    Drum,
    Mend,
    Roll,
    Water,
    Thorn,
    Cast,
}
impl Cue {
    pub const ALL: [Self; 12] = [
        Self::Wind,
        Self::Chime,
        Self::Rush,
        Self::Rise,
        Self::Tap,
        Self::Crack,
        Self::Drum,
        Self::Mend,
        Self::Roll,
        Self::Water,
        Self::Thorn,
        Self::Cast,
    ];
    pub fn bit(self) -> u16 {
        1 << (self as u8)
    }
}

pub struct Hit {
    pub spell: Spell,
    pub axis: P,
    pub height: f32,
    pub heavy: bool,
    pub at: P,
    pub value: i32,
    pub left: f32,
    pub healed: bool,
}

#[derive(Clone, Copy)]
pub struct Camp {
    pub pos: P,
    pub hp: f32,
    pub max: f32,
    pub respawn: f32,
    pub kind: usize,
    pub face: P,
    target: Option<usize>,
    next: f32,
    pub warning: f32,
}
impl Camp {
    fn new(i: usize) -> Self {
        let kind = if i == 8 { 2 } else { i % 4 / 2 };
        let hp = [80., 135., 320.][kind];
        Self {
            pos: map().camps[i],
            hp,
            max: hp,
            kind,
            face: P(-0.28, 0.96),
            respawn: 0.,
            target: None,
            next: 0.8,
            warning: 0.,
        }
    }
}
pub struct Match {
    pub habitat: crate::nature::Habitat,
    pub units: [Unit; COUNT],
    pub army: Vec<Footman>,
    pub spells: Vec<Fx>,
    pub hits: Vec<Hit>,
    pub tower: [f32; TOWERS],
    pub core: [f32; 2],
    pub score: [u16; 2],
    pub camps: [Camp; CAMPS],
    pub time: f32,
    pub aim: Option<Aim>,
    pub auto: bool,
    pub paused: bool,
    pub over: Option<i8>,
    pub quit: bool,
    pub camera: P,
    pub shake: f32,
    pub hit_stop: f32,
    pub cues: u16,
    pub gallery: bool,
    pub illustration: bool,
    pub preview: Option<usize>,
    pub chosen: usize,
    pub yaw: f32,
    pub inspect_time: f32,
    pub pose: f32,
    pub trial: Option<Box<Match>>,
    wave: f32,
    serial: u32,
    tower_cd: [f32; TOWERS],
    escort: [bool; 2],
    demo_step: usize,
}

impl Match {
    pub fn new(auto: bool) -> Self {
        Self::start(0, auto)
    }

    fn start(hero: usize, auto: bool) -> Self {
        // Even slots are allies. Swap the two candidates for the same job first,
        // then move the player's pick into slot zero without changing either team.
        let mut roster = ROSTER;
        let pick = roster.iter().position(|&v| v == hero).unwrap();
        let index = if side(pick) == 1 {
            let partner = (0..COUNT)
                .step_by(2)
                .find(|&i| {
                    crate::showcase::HEROES[roster[i]].role == crate::showcase::HEROES[hero].role
                })
                .unwrap();
            roster.swap(pick, partner);
            partner
        } else {
            pick
        };
        roster.swap(0, index);
        let mut units = std::array::from_fn(|i| Unit::new(i, roster[i]));
        if auto {
            for (i, p) in [P(-69., 24.), P(93., -81.), P(-132., 129.), P(156., -114.)]
                .into_iter()
                .enumerate()
            {
                units[i].pos = p;
                units[i].recovery = 1.25 + i as f32;
            }
        }
        let mut battle = Self {
            habitat: crate::nature::Habitat::new(),
            units,
            army: vec![],
            spells: vec![],
            hits: vec![],
            tower: [BASE_HP; TOWERS],
            core: [CORE_HP; 2],
            score: [0; 2],
            camps: std::array::from_fn(Camp::new),
            time: 0.,
            aim: None,
            auto,
            paused: false,
            over: None,
            quit: false,
            camera: if auto { P::default() } else { units[0].pos },
            shake: 0.,
            hit_stop: 0.,
            cues: 0,
            gallery: false,
            illustration: false,
            preview: None,
            chosen: hero,
            yaw: 0.,
            inspect_time: 0.,
            pose: 0.,
            trial: None,
            wave: 12.,
            serial: 0,
            tower_cd: [0.; TOWERS],
            escort: [false; 2],
            demo_step: 0,
        };
        battle.spawn();
        battle
    }
    pub fn suspend(&mut self) {
        self.aim = None;
        if !self.gallery && !self.auto && self.over.is_none() {
            self.paused = true;
        }
    }
    pub fn step(&mut self, dt: f32, input: Input) {
        self.cues = 0;
        if input.replay {
            *self = Self::new(true);
            return;
        }
        if input.inspect && !self.paused {
            self.gallery = !self.gallery;
            self.trial = None;
            if self.gallery && !self.auto {
                self.chosen = self.units[0].hero;
            }
            self.aim = None;
            return;
        }
        if self.gallery {
            if let Some(game) = &mut self.trial {
                game.time += dt;
                game.cues = 0;
                game.advance_units(dt);
                game.effects(dt);
                self.cues = game.cues;
                if game.time > 2.8 || input.cancel || input.start {
                    self.trial = None;
                }
                return;
            }
            if let Some(slot) = input.press.iter().position(|&v| v) {
                self.preview_skill(slot);
                return;
            }
            if input.start && (self.auto || self.over.is_some()) {
                *self = Self::start(self.chosen, false);
                return;
            }
            self.inspect_time += dt;
            self.pose = (self.pose - 1.75 * dt).max(0.);
            if input.change != 0 {
                self.chosen = (self.chosen as i32 + input.change)
                    .rem_euclid(crate::showcase::HEROES.len() as i32)
                    as usize;
                self.yaw = 0.;
                self.pose = 0.;
                self.inspect_time = 0.;
            }
            if input.switch {
                self.illustration = !self.illustration;
                self.yaw = 0.;
                self.pose = 0.;
                self.inspect_time = 0.;
            }
            if input.start || input.look.len() > 0.2 {
                self.illustration = false;
                self.yaw += (input.look.0 + input.look.1) * dt * 140.;
            }
            if input.start {
                self.pose = 1.;
            }
            if input.cancel || input.pause {
                self.gallery = false;
            }
            return;
        }
        if self.auto && self.time >= 15. && !self.paused {
            let chosen = self.chosen;
            *self = Self::new(true);
            self.chosen = chosen;
            return;
        }
        if input.start && (self.over.is_some() || (self.auto && !self.paused)) {
            *self = Self::start(
                if self.auto {
                    self.chosen
                } else {
                    self.units[0].hero
                },
                false,
            );
            return;
        }
        if self.over.is_some() {
            self.quit = input.cancel;
            return;
        }
        if self.paused {
            if input.cancel {
                self.quit = true;
            }
            if input.pause || input.start {
                self.paused = false;
            }
            return;
        }
        if input.pause {
            self.paused = true;
            self.aim = None;
            return;
        }
        if self.auto
            && (input.motion.len() > 0.1
                || input.press.contains(&true)
                || input.attack
                || input.look.len() > 0.1
                || input.cancel)
        {
            *self = Self::start(
                if self.auto {
                    self.chosen
                } else {
                    self.units[0].hero
                },
                false,
            );
        }
        // Consume only time beyond the impact hold. Keep reading input
        // throughout it, so a short button tap cannot disappear.
        self.time += dt;
        let hold = self.hit_stop.min(dt);
        self.hit_stop -= hold;
        let dt = dt - hold;

        self.simulate(input, dt);
        self.habitat.update(dt, self.time, &self.units, &self.army);
        let focus = self.units[0].pos + self.aim.map_or(P::default(), |aim| aim.dir * 42.);
        let bound = map().bounds;
        let follow = P(
            focus.0.clamp(-bound.0 + 220., bound.0 - 220.),
            focus.1.clamp(-bound.1 + 206., bound.1 - 206.),
        );
        self.camera = mix(self.camera, follow, dt * 6.);
    }
    fn simulate(&mut self, input: Input, dt: f32) {
        self.wave -= dt;
        if self.wave <= 0. {
            self.spawn();
            self.wave += 12.;
        }
        self.shake = (self.shake - dt).max(0.);
        self.advance_units(dt);
        for id in 0..COUNT {
            if self.units[id].hp <= 0. || self.units[id].shell > 0. {
                if id == 0 {
                    self.aim = None;
                }
                continue;
            }
            if let Some(foe) = self.units[id].taunt {
                if id == 0 {
                    self.aim = None;
                }
                self.units[id].walking = false;
                if self.units[foe].hp > 0. {
                    self.units[id].face = (self.units[foe].pos - self.units[id].pos).unit();
                    self.basic(id, Some(Target::Hero(foe)));
                } else {
                    self.units[id].taunt = None;
                }
            } else if id > 0 {
                self.bot(id, dt);
            } else if self.auto {
                self.choreography(dt);
            } else {
                self.control(input, dt);
            }
        }
        self.update_army(dt);
        self.update_camps(dt);
        self.effects(dt);
        self.army.retain(|m| m.hp > 0.);
        if self.time >= TIME || self.core.contains(&0.) {
            let towers = |team| self.tower.iter().skip(team).step_by(2).sum::<f32>();
            self.over = Some(
                self.core[0]
                    .total_cmp(&self.core[1])
                    .then_with(|| towers(0).total_cmp(&towers(1)))
                    .then_with(|| self.score[0].cmp(&self.score[1])) as i8,
            );
        }
    }

    pub(super) fn advance_units(&mut self, dt: f32) {
        for (i, u) in self.units.iter_mut().enumerate() {
            if u.hp <= 0. {
                u.respawn -= dt;
                if u.respawn <= 0. {
                    *u = Unit::new(i, u.hero);
                }
                continue;
            }
            for value in &mut u.cooldown {
                *value = (*value - dt).max(0.);
            }
            for timer in [
                &mut u.flash,
                &mut u.attack,
                &mut u.basic,
                &mut u.recovery,
                &mut u.slow,
                &mut u.root,
                &mut u.shield_time,
                &mut u.guard,
                &mut u.shell,
                &mut u.anchor_time,
                &mut u.haste,
                &mut u.sprint,
                &mut u.immunity,
                &mut u.mark_time,
                &mut u.taunt_time,
                &mut u.combat,
                &mut u.think,
            ] {
                *timer = (*timer - dt).max(0.);
            }
            if u.taunt_time <= 0. {
                u.taunt = None;
            }
            if u.shield_time <= 0. {
                u.shield = 0.;
            }
            if u.guard <= 0. {
                u.protected = None;
            }
            if u.anchor_time <= 0. {
                u.anchor = None;
            }
            if u.mark_time <= 0. {
                u.mark = None;
                u.marks = 0;
            }
            if u.flash > 0. && u.shell <= 0. {
                u.pos = motion(u.pos, u.recoil * (dt * u.flash * 58.), HERO, true);
            }
            if (u.pos - map().well[side(i)]).len() <= 107. {
                u.hp = (u.hp + 72. * dt).min(PLAYER_HP);
            }
            if u.shell > 0. {
                u.walking = false;
            }
        }
        for i in 0..COUNT {
            if let Some(j) = self.units[i].link
                && (self.units[j].hp <= 0.
                    || self.units[i].hp <= 0.
                    || (self.units[i].pos - self.units[j].pos).len() > 335.)
            {
                self.units[i].link = None;
            }
        }
    }
    fn choreography(&mut self, dt: f32) {
        const CUES: [(f32, usize); 9] = [
            (1.15, 1),
            (1.56, 3),
            (3.31, 0),
            (3.82, 2),
            (6.1, 1),
            (6.62, 0),
            (10.2, 1),
            (10.66, 3),
            (12.59, 0),
        ];
        let t = self.time;
        let motion = if t < 1.02 {
            DIRECTION
        } else if (4.45..5.82).contains(&t) {
            P(-1., 0.18)
        } else if (7.2..9.8).contains(&t) {
            P(-0.65, 0.7)
        } else {
            P::default()
        };
        self.units[0].walk(motion, 43., dt);
        if let Some(&(when, slot)) = CUES.get(self.demo_step) {
            let target = self.closest(0, false, 395., None);
            let mut aim = self.aim_at(0, slot, target, P::default());
            if slot == 2 {
                aim.dir = P(0.97, 0.24);
            }
            if t >= when {
                self.aim = None;
                self.cast(0, aim);
                self.demo_step += 1;
            } else if when - t < 0.24 {
                self.aim = Some(aim);
            }
        }
        if self.aim.is_none() && self.units[0].basic <= 0. && t > 4.5 {
            self.basic(0, None);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_contact_pauses_motion_but_not_the_clock_or_input() {
        let mut g = Match::new(false);
        g.camera = P::default();
        g.army.clear();
        g.units[1].pos = P(0., 0.);
        g.launch(Spell::Helix, P(-70., 0.), P(120., 0.), 0);
        g.effects(0.67);
        assert!(g.cues & Cue::Drum.bit() != 0 && g.hit_stop > 0.);
        let at = g.units[1].pos;
        let input = Input {
            press: [true, false, false, false],
            down: [true, false, false, false],
            ..Input::default()
        };
        g.step(0.02, input);
        assert_eq!(at, g.units[1].pos);
        assert_eq!(g.time, 0.02);
        assert_eq!(g.cues, 0);
        assert!(g.aim.is_some());
    }

    #[test]
    fn whiff_has_no_hit_sparks_recoil_or_percussion() {
        let mut g = Match::new(false);
        g.camera = P::default();
        g.launch(Spell::Helix, P(-255., -200.), P(-240., -150.), 0);
        assert_eq!(g.cues, Cue::Rise.bit());
        g.cues = 0;
        for _ in 0..60 {
            g.effects(1. / 30.);
        }
        assert!(g.hits.is_empty() && g.cues == 0 && g.hit_stop == 0. && g.shake == 0.);
    }
    #[test]
    fn blink_preview_and_destination_agree_at_each_bank() {
        for dir in [P(1., 0.), P(-1., 0.), P(0., 1.), P(0., -1.)] {
            let mut g = Match::new(false);
            let start = dir * 66.;
            g.units[0].pos = start;
            let aim = g.aim_at(0, 2, None, dir);
            let end = aim.point(start);
            assert!((end - start).len() < Spell::Blink.reach());
            g.cast(0, aim);
            assert_eq!(g.units[0].pos, end);
            assert_eq!(g.spells[0].to, end);
            g.units[0].cooldown[2] = 0.;
            g.cast(0, aim);
            assert_eq!(g.units[0].cooldown[2], 0.);
            assert_eq!(g.spells.len(), 1);
        }
    }

    #[test]
    fn target_can_be_switched_and_a_lost_lock_is_free() {
        let mut g = Match::new(false);
        g.units[0].pos = P::default();
        g.units[1].pos = P(85., 0.);
        g.units[3].pos = P(102., -55.);
        let mut held = Input::default();
        held.press[1] = true;
        held.down[1] = true;
        g.control(held, 0.03);
        assert_eq!(g.aim.unwrap().target, Some(Target::Hero(1)));
        held.press[1] = false;
        held.switch = true;
        g.control(held, 0.03);
        assert_eq!(g.aim.unwrap().target, Some(Target::Hero(3)));
        g.units[3].hp = 0.;
        g.control(Input::default(), 0.03);
        assert!(g.aim.is_none() && g.spells.is_empty());
        assert_eq!(g.units[0].cooldown[1], 0.);
    }

    #[test]
    fn manual_direction_survives_release_and_cancel_does_not_cast() {
        let mut g = Match::new(false);
        let mut hold = Input {
            look: P(-0.5, 0.),
            ..Default::default()
        };
        hold.press[1] = true;
        hold.down[1] = true;
        g.control(hold, 0.03);
        g.control(
            Input {
                cancel: true,
                ..Default::default()
            },
            0.03,
        );
        assert!(g.aim.is_none() && g.spells.is_empty());
        g.control(hold, 0.03);
        g.control(Input::default(), 0.03);
        assert_eq!(
            g.spells[0].to,
            g.units[0].pos + P(-Spell::Orbit.reach() * 0.5, 0.)
        );
    }

    #[test]
    fn helix_pulses_after_windup_and_only_inside_its_path() {
        let mut g = Match::new(false);
        g.units[1].pos = P(335., 0.);
        g.units[3].pos = P(56., 43.);
        g.launch(Spell::Helix, P::default(), P(347., 0.), 0);
        for i in 1..=180 {
            g.effects(0.01);
            if i < 66 {
                assert_eq!(g.units[1].hp, PLAYER_HP);
            }
        }
        assert_eq!(g.units[1].hp, PLAYER_HP - 4. * 23.);
        assert_eq!(g.units[3].hp, PLAYER_HP);
        assert!(g.spells.is_empty());
    }

    #[test]
    fn gallery_cycles_all_designs_without_changing_the_match() {
        let count = crate::showcase::HEROES.len();
        let mut m = Match::new(false);
        let clock = m.time;
        m.step(
            0.01,
            Input {
                inspect: true,
                ..Default::default()
            },
        );
        assert!(m.gallery);
        m.step(
            0.01,
            Input {
                switch: true,
                ..Default::default()
            },
        );
        for slot in 0..count {
            assert!(m.illustration);
            assert_eq!(m.chosen, slot);
            m.step(
                0.01,
                Input {
                    change: 1,
                    ..Default::default()
                },
            );
        }
        assert_eq!(m.chosen, 0);
        m.step(
            0.01,
            Input {
                change: -1,
                ..Default::default()
            },
        );
        assert_eq!(m.chosen, count - 1);
        m.step(
            0.01,
            Input {
                start: true,
                ..Default::default()
            },
        );
        assert!(!m.illustration && m.pose > 0.);
        m.step(
            0.01,
            Input {
                switch: true,
                ..Default::default()
            },
        );
        m.step(
            0.01,
            Input {
                look: P(1., 0.),
                ..Default::default()
            },
        );
        assert!(!m.illustration && m.yaw > 0.);
        m.step(
            0.01,
            Input {
                cancel: true,
                ..Default::default()
            },
        );
        assert!(!m.gallery);
        assert_eq!(m.time, clock);
        assert_eq!(m.units.len(), 10);
    }

    #[test]
    fn pause_freezes_play_and_replay_leaves_gallery() {
        let mut g = Match::new(false);
        g.step(
            0.033,
            Input {
                pause: true,
                ..Default::default()
            },
        );
        g.step(0.033, Input::default());
        assert!(g.paused && g.time == 0.);
        g.step(
            0.033,
            Input {
                start: true,
                ..Default::default()
            },
        );
        g.step(
            0.033,
            Input {
                inspect: true,
                ..Default::default()
            },
        );
        assert!(g.gallery);
        g.step(
            0.033,
            Input {
                replay: true,
                ..Default::default()
            },
        );
        assert!(g.auto && !g.gallery);
    }
}
#[cfg(test)]
#[path = "campaign_tests.rs"]
mod campaign_tests;
