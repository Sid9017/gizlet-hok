use crate::terrain::{HERO, SOLDIER, motion};
pub use riftwatch::battle::Point as P;
use std::f32::consts::TAU;

pub const DIRECTION: P = P(0.773, -0.634);
pub const HELIX_TRAVEL: f32 = 0.08;
pub const TIME: f32 = 90.;
pub const BASE_HP: f32 = 300.;
pub const RADIUS: f32 = 67.;
pub const PLAYER_HP: f32 = 240.;
const START: [P; 4] = [P(-69., 24.), P(93., -81.), P(-132., 129.), P(156., -114.)];
pub const COOLDOWNS: [f32; 4] = [2.3, 4.0, 3.6, 8.0];
pub const SITES: [P; 2] = [P(-211., 166.), P(211., -166.)];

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

#[derive(Clone, Copy)]
pub struct Unit {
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
    pub skill: f32,
    pub slow: f32,
}
impl Unit {
    fn new(id: usize) -> Self {
        Self {
            pos: START[id],
            face: forward(side(id)),
            hp: PLAYER_HP,
            respawn: 0.,
            stride: 0.,
            walking: false,
            attack: 0.,
            flash: 0.,
            recoil: P::default(),
            basic: 0.6,
            skill: [0., 3.65, 4.5, 6.3][id],
            slow: 0.,
        }
    }
    fn walk(&mut self, motion: P, speed: f32, dt: f32) {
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
}
impl Spell {
    pub const KIT: [Spell; 4] = [Self::Return, Self::Orbit, Self::Blink, Self::Helix];
    pub const fn radius(self)->f32 {
        match self{
            Self::Return=>36., Self::Orbit=>RADIUS,Self::Blink=>26.,Self::Helix=>41.,
            Self::Fire=>29.,Self::Blast=>78.,Self::Ward=>68.,Self::Bolt(_)=>24.
        }
    }
    pub fn reach(self) -> f32 {
        match self {
            Self::Return => 232.,
            Self::Blink => 109.,
            Self::Orbit => 225.,
            Self::Helix => 347.,
            Self::Fire => 265.,
            Self::Blast => 220.,
            Self::Ward => 150.,
            Self::Bolt(_) => 166.,
        }
    }
    pub fn lifetime(self) -> f32 {
        match self {
            Self::Return => 1.12,
            Self::Orbit => 2.18,
            Self::Blink => 0.49,
            Self::Helix => 1.73,
            Self::Fire => 1.62,
            Self::Blast => 1.58,
            Self::Ward => 1.48,
            Self::Bolt(_) => 0.31,
        }
    }
    pub fn windup(self) -> f32 {
        match self {
            Self::Return => 0.10,
            Self::Orbit => 0.18,
            Self::Blink => 0.,
            Self::Helix => 0.58,
            Self::Fire => 0.64,
            Self::Blast => 0.78,
            Self::Ward => 0.44,
            Self::Bolt(_) => 0.,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Aim {
    pub slot: usize,
    pub dir: P,
    pub distance: f32,
    pub target: Option<usize>,
    pub manual: bool,
}
impl Aim {
    pub fn point(&self, from: P) -> P {
        let delta = self.dir * self.distance;
        if self.slot == 2 {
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
}
impl Fx {
    pub fn new(spell: Spell, from: P, to: P, team: usize) -> Self {
        Self { spell, from, to, team, age: 0., pulses: 0 }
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

    // Pulse geometry is shared with the renderer, in ground coordinates.
    fn damage(self,p:P)->f32{
        let distance=match self.spell{
            Spell::Return=>(p-self.head(self.phase())).len(),
            Spell::Blink|Spell::Helix|Spell::Fire=>along(self.from,self.to,p),
            _=>(p-self.to).len(),
        };
        if distance>=self.spell.radius(){return 0.;}
        match self.spell {
            Spell::Return|Spell::Ward=>18.,Spell::Orbit=>10.,
            Spell::Blink|Spell::Fire=>22.,Spell::Helix=>23.,
            Spell::Blast=>30.,Spell::Bolt(_)=>13.,
        }
    }
    pub fn pulses(self)->&'static [f32] {
        match self.spell {
            Spell::Return => &[0.09, 0.20, 0.30, 0.42, 0.55, 0.66, 0.76, 0.87],
            Spell::Orbit => &[0., 0.53, 1.06, 1.59],
            Spell::Helix => &[HELIX_TRAVEL, 0.32, 0.57, 0.77],
            Spell::Blink => &[0.08],
            Spell::Fire => &[0.1, 0.57],
            Spell::Bolt(_) => &[0.19],
            _ => &[0.],
        }
    }
    fn due(&self)->bool{
        self.pulses()
            .get(self.pulses as usize)
            .is_some_and(|&time| self.phase() >= time)
    }
}

pub struct Footman {
    pub velocity: P,
    pub pos: P,
    pub team: usize,
    pub hp: f32,
    pub next: f32,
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
    Mend, Roll, Water, Thorn, Cast,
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
        Self::Mend, Self::Roll, Self::Water, Self::Thorn, Self::Cast,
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
pub struct Match {
    pub habitat: crate::nature::Habitat,
    pub units: [Unit; 4],
    pub army: Vec<Footman>,
    pub spells: Vec<Fx>,
    pub hits: Vec<Hit>,
    pub tower: [f32; 2],
    pub score: [u8; 2],
    pub time: f32,
    pub cooldown: [f32; 4],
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
    pub preview:Option<usize>,
    pub chosen: usize,
    pub yaw: f32,
    pub inspect_time: f32,
    pub pose: f32,
    wave: f32,
    tower_cd: [f32; 2],
    demo_step: usize,
}

impl Match {
    pub fn new(auto: bool) -> Self {
        let mut battle = Self {
            habitat: crate::nature::Habitat::new(),
            units: std::array::from_fn(Unit::new),
            army: vec![],
            spells: vec![],
            hits: vec![],
            tower: [BASE_HP; 2],
            score: [0; 2],
            time: 0.,
            cooldown: [0.; 4],
            aim: None,
            auto,
            paused: false,
            over: None,
            quit: false,
            camera: P(-15., 6.),
            shake: 0.,
            hit_stop: 0.,
            cues: 0,
            gallery: false,
            illustration: false,
            preview:None,
            chosen: 0,
            yaw: 0.,
            inspect_time: 0.,
            pose: 0.,
            wave: 7.,
            tower_cd: [1.; 2],
            demo_step: 0,
        };
        battle.spawn(55.);
        battle
    }
    fn spawn(&mut self, d: f32) {
        for team in 0..2 {
            let axis = forward(team);
            for j in -1..=1 {
                self.army.push(Footman {
                    velocity: P::default(),
                    pos: axis * (-d - 12. * (j as f32).abs()) + normal(axis) * (j as f32 * 20.),
                    hp: 52.,
                    team,
                    next: 0.2,
                });
            }
        }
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
            self.aim = None;
            return;
        }
        if self.gallery {
            self.inspect_time += dt;
            self.pose = (self.pose - 1.75 * dt).max(0.);
            if input.change != 0 {
                self.chosen = (self.chosen as i32 + input.change)
                    .rem_euclid(crate::showcase::HEROES.len() as i32) as usize;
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
            *self = Self::new(true);
            return;
        }
        if input.start && (self.over.is_some() || (self.auto && !self.paused)) {
            *self = Self::new(false);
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
            *self = Self::new(false);
        }
        // Consume only time beyond the impact hold. Keep reading input
        // throughout it, so a short button tap cannot disappear.
        self.time += dt;
        let hold = self.hit_stop.min(dt);
        self.hit_stop -= hold;
        let dt = dt - hold;
        self.wave -= dt;
        if self.wave <= 0. {
            self.spawn(204.);
            self.wave += 8.;
        }
        for left in &mut self.cooldown {
            *left = (*left - dt).max(0.);
        }
        self.shake = (self.shake - dt).max(0.);
        self.advance_units(dt);
        if self.units[0].hp > 0. {
            if self.auto {
                self.choreography(dt);
            } else {
                self.control(input, dt);
            }
        } else {
            self.aim = None;
        }
        for id in 1..4 {
            self.bot(id, dt);
        }
        self.update_army(dt);
        self.effects(dt);
        self.army.retain(|m| m.hp > 0.);
        self.habitat.update(dt, self.time, &self.units, &self.army);
        let player = self.units[0];
        let focus = player.pos * 0.48 + self.aim.map_or(P::default(), |aim| aim.dir * 28.);
        // Keep the whole 640x480 orthographic footprint on the landscape
        // (810 wide, 375.84 north of the origin), even with impact shake.
        let follow = P(focus.0.clamp(-82., 82.), focus.1.clamp(-52., 70.));
        self.camera = mix(self.camera, follow, dt * 5.);
        if self.time >= TIME || self.tower.contains(&0.) {
            let value = |i: usize| self.tower[i] + self.score[i] as f32 * 30.;
            self.over = Some(if self.tower[1] <= 0. {
                1
            } else if self.tower[0] <= 0. {
                -1
            } else {
                value(0).total_cmp(&value(1)) as i8
            });
        }
    }

    pub(super) fn advance_units(&mut self,dt:f32){
        for (id, u) in self.units.iter_mut().enumerate() {
            u.flash = (u.flash - dt).max(0.);
            if u.flash > 0. {
                // Slide the reaction along a wall, never displace into it.
                u.pos = motion(u.pos, u.recoil * (dt * u.flash * 58.), HERO, true);
            }
            u.attack = (u.attack - dt).max(0.);
            u.basic -= dt;
            u.skill -= dt;
            u.slow -= dt;
            if u.hp <= 0. {
                u.respawn -= dt;
                if u.respawn <= 0. {
                    *u = Unit::new(id);
                    u.pos = SITES[side(id)]
                        + forward(side(id)) * 76.
                        + normal(forward(side(id))) * if id < 2 { 21. } else { -21. };
                }
            }
        }
    }
    fn nearest_hero(&self, team: usize, from: P) -> Option<usize> {
        (0..4)
            .filter(|&i| side(i) != team && self.units[i].hp > 0.)
            .min_by(|&a, &b| {
                (self.units[a].pos - from)
                    .len()
                    .total_cmp(&(self.units[b].pos - from).len())
            })
    }

    fn aim_at(&self, slot: usize, target: Option<usize>, look: P) -> Aim {
        let u = self.units[0];
        let spell = Spell::KIT[slot];
        let manual = look.len() > 0.2;
        let delta = target.map(|i| self.units[i].pos - u.pos);
        let dir = if manual {
            look.unit()
        } else if slot == 2 {
            u.face
        } else {
            delta.map_or(u.face, P::unit)
        };
        let distance = if spell == Spell::Orbit {
            if manual {
                spell.reach() * look.len().min(1.)
            } else {
                delta.map_or(118., P::len).min(spell.reach())
            }
        } else {
            spell.reach()
        };
        Aim {
            dir,
            distance,
            slot,
            target,
            manual,
        }
    }

    fn control(&mut self, input: Input, dt: f32) {
        self.units[0].walk(input.motion, 107., dt);
        if input.cancel {
            self.aim = None;
            return;
        }
        let player = self.units[0];
        if self.aim.is_none()
            && let Some(slot) = input
                .press
                .iter()
                .enumerate()
                .position(|(i, p)| *p && self.cooldown[i] <= 0.)
        {
            let target = self.nearest_hero(0, player.pos);
            self.aim = Some(self.aim_at(slot, target, input.look));
        }
        if let Some(mut aim) = self.aim.take() {
            let slot = aim.slot;
            if input.switch && slot != 2 {
                let target = (1..4)
                    .step_by(2)
                    .find(|i| Some(*i) != aim.target && self.units[*i].hp > 0.);
                if target.is_some() {
                    aim = self.aim_at(slot, target, P::default());
                }
            } else if input.look.len() > 0.20 {
                aim = self.aim_at(slot, None, input.look);
            } else if !aim.manual
                && let Some(target) = aim.target
                && slot != 2
            {
                if self.units[target].hp <= 0. {
                    return;
                }
                aim = self.aim_at(slot, Some(target), P::default());
            }
            self.units[0].face = aim.dir;
            if input.down[slot] {
                self.aim = Some(aim);
            } else {
                self.cast(aim);
            }
        } else if input.attack && player.basic <= 0. {
            self.basic(0);
        }
    }
    fn cast(&mut self, aim: Aim) {
        if self.cooldown[aim.slot] > 0. {
            return;
        }
        let from = self.units[0].pos;
        let dest = aim.point(from);
        let spell = Spell::KIT[aim.slot];
        if spell == Spell::Blink {
            // A completely blocked dash neither deals damage nor spends cooldown.
            if (dest - from).len() < 1. {
                return;
            }
            self.units[0].pos = dest;
        }
        self.units[0].attack = 0.39;
        self.units[0].face = aim.dir;
        self.cooldown[aim.slot] = COOLDOWNS[aim.slot];
        self.launch(spell, from, dest, 0);
    }
    pub(super) fn launch(&mut self, spell: Spell, from: P, to: P, team: usize) {
        let cue=match spell{
            Spell::Return=>Cue::Wind,Spell::Orbit=>Cue::Chime,
            Spell::Blink=>Cue::Rush,Spell::Helix=>Cue::Rise,
            Spell::Blast=>Cue::Thorn,Spell::Ward=>Cue::Water,Spell::Fire=>Cue::Roll,
            Spell::Bolt(_)=>Cue::Cast,
        };
        if !matches!(spell,Spell::Bolt(_)) || self.preview.is_some() { self.cues|=cue.bit(); }
        self.spells.push(Fx::new(spell, from, to, team));
    }
    fn basic(&mut self, id: usize) {
        let from = self.units[id].pos;
        let team = side(id);
        let enemy = 1 - team;
        let reach = Spell::Bolt(Source::Hero(id)).reach();
        let priority = (id == 0 && (SITES[enemy] - from).len() < 112.).then_some(SITES[enemy]);
        let target = priority
            .or_else(|| {
                self.nearest_hero(team, from)
                    .map(|i| self.units[i].pos)
                    .filter(|p| (*p - from).len() <= reach)
            })
            .or_else(|| {
                self.army
                    .iter()
                    .filter(|m| m.team == enemy && (m.pos - from).len() <= reach)
                    .min_by_key(|m| (m.pos - from).len() as i32)
                    .map(|m| m.pos)
            })
            .or_else(|| ((SITES[enemy] - from).len() <= reach).then_some(SITES[enemy]));
        if let Some(to) = target {
            self.units[id].basic = if id == 0 { 0.52 } else { 1.23 };
            self.units[id].attack = 0.28;
            self.units[id].face = (to - from).unit();
            self.launch(Spell::Bolt(Source::Hero(id)), from, to, team);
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
            let target = self.nearest_hero(0, self.units[0].pos);
            let mut aim = self.aim_at(slot, target, P::default());
            if slot == 2 {
                aim.dir = P(0.97, 0.24);
            }
            if t >= when {
                self.aim = None;
                self.cast(aim);
                self.demo_step += 1;
            } else if when - t < 0.24 {
                self.aim = Some(aim);
            }
        }
        if self.aim.is_none() && self.units[0].basic <= 0. && t > 4.5 {
            self.basic(0);
        }
    }

    fn bot(&mut self, id: usize, dt: f32) {
        let unit = self.units[id];
        if unit.hp <= 0. {
            return;
        }
        let team = side(id);
        let target = self
            .nearest_hero(team, unit.pos)
            .map_or(SITES[1 - team], |i| self.units[i].pos);
        let delta = target - unit.pos;
        let ideal = match id {
            1 => 122.,
            2 => 91.,
            _ => 169.,
        };
        let direction = delta.unit();
        let orbit = normal(direction) * ((self.time * 0.98 + id as f32 * 2.).sin() * 0.74);
        let mut movement = if unit.hp < 52. && (unit.pos - SITES[team]).len() > 44. {
            (SITES[team] - unit.pos).unit()
        } else {
            direction * ((delta.len() - ideal) * 0.035).clamp(-0.72, 1.) + orbit
        };
        // Steer toward the open ford if a direct chase runs into a headland.
        if motion(unit.pos, movement * 12., HERO, false) == unit.pos {
            movement = (P::default() - unit.pos).unit();
        }
        self.units[id].walk(movement, 42., dt);
        self.units[id].face = direction;
        if unit.basic <= 0. && self.time > 1.4 {
            self.basic(id);
        }
        if unit.skill <= 0. && delta.len() <= 235. {
            self.units[id].skill = 5.6;
            self.units[id].attack = 0.38;
            let (spell, end) = match id {
                1 => (Spell::Fire, unit.pos + direction * Spell::Fire.reach()),
                2 => (Spell::Ward, unit.pos),
                _ => (Spell::Blast, target),
            };
            self.launch(spell, unit.pos, end, team);
        }
    }

    fn update_army(&mut self, dt: f32) {
        for i in 0..self.army.len() {
            let p = self.army[i].pos;
            let team = self.army[i].team;
            let enemy = 1 - team;
            self.army[i].velocity = P::default();
            self.army[i].next -= dt;
            let foe = self
                .army
                .iter()
                .enumerate()
                .filter(|(_, m)| m.team == enemy && m.hp > 0. && (m.pos - p).len() < 49.)
                .min_by_key(|(_, m)| (m.pos - p).len() as i32)
                .map(|(j, _)| j);
            let tower = (SITES[enemy] - p).len() < 46.;
            if foe.is_some() || tower {
                if self.army[i].next <= 0. {
                    self.army[i].next = 1.15;
                    let at = if let Some(j) = foe {
                        self.army[j].hp -= 9.;
                        self.army[j].pos
                    } else {
                        self.tower[enemy] = (self.tower[enemy] - 8.).max(0.);
                        SITES[enemy]
                    };
                    self.launch(Spell::Bolt(Source::Troop), p, at, team);
                    // Small minion missiles are cosmetic after their direct strike.
                    self.spells.last_mut().unwrap().pulses = 1;
                }
            } else {
                let dir = (SITES[enemy] - p).unit();
                self.army[i].pos = motion(p, dir * (29. * dt), SOLDIER, true);
                self.army[i].velocity = self.army[i].pos - p;
            }
        }
        for (team, &base) in SITES.iter().enumerate() {
            self.tower_cd[team] -= dt;
            if self.tower_cd[team] > 0. {
                continue;
            }
            let target = self
                .army
                .iter()
                .find(|m| m.team != team && m.hp > 0. && (m.pos - base).len() < 103.)
                .map(|m| m.pos)
                .or_else(|| {
                    self.nearest_hero(team, base)
                        .map(|i| self.units[i].pos)
                        .filter(|q| (*q - base).len() < 103.)
                });
            if let Some(q) = target {
                self.tower_cd[team] = 1.2;
                self.launch(Spell::Bolt(Source::Tower), base, q, team);
            }
        }
    }

    pub(super) fn effects(&mut self, dt: f32) {
        for hit in &mut self.hits {
            hit.left -= dt;
        }
        self.hits.retain(|h| h.left > 0.);
        for k in 0..self.spells.len() {
            self.spells[k].age += dt;
            let fx = self.spells[k];
            if !fx.due() {
                continue;
            }
            self.spells[k].pulses += 1;
            let mut contact = false;
            let mut primary = false;
            let mut axis = (fx.to - fx.from).unit();
            if fx.spell == Spell::Return && fx.phase() > 0.445 {
                axis = axis * -1.;
            }
            let heavy = matches!(fx.spell, Spell::Blink | Spell::Blast)
                || fx.spell == Spell::Helix && matches!(fx.pulses, 0 | 3);
            for (id, u) in self.units.iter_mut().enumerate() {
                if u.hp <= 0. {
                    continue;
                }
                let heal = fx.spell == Spell::Ward;
                if heal != (side(id) == fx.team) {
                    continue;
                }
                let amount = fx.damage(u.pos);
                if amount <= 0. {
                    continue;
                }
                if heal {
                    if u.hp >= PLAYER_HP {
                        continue;
                    }
                    self.cues |= Cue::Mend.bit();
                    u.hp = (u.hp + amount).min(PLAYER_HP);
                } else {
                    u.hp = (u.hp - amount).max(0.);
                    contact = true;
                    primary = primary || id == 0 || fx.team == 0;
                    u.flash = if heavy { 0.15 } else { 0.105 };
                    u.recoil = axis
                        * if heavy {
                            8.
                        } else if fx.spell == Spell::Return {
                            4.
                        } else {
                            0.
                        };
                    if fx.spell == Spell::Orbit {
                        u.slow = 0.88;
                    }
                    if u.hp <= 0. {
                        u.respawn = 3.2;
                        self.score[fx.team] += 1;
                    }
                }
                self.hits.push(Hit {
                    spell: fx.spell,
                    axis,
                    height: 24.,
                    heavy,
                    at: u.pos,
                    value: amount as i32,
                    left: 0.55,
                    healed: heal,
                });
            }
            if fx.spell == Spell::Ward {
                continue;
            }
            for m in &mut self.army {
                if m.team != fx.team && m.hp > 0. {
                    let damage = fx.damage(m.pos);
                    if damage > 0. {
                        m.hp -= damage;
                        contact = true;
                        self.hits.push(Hit {
                            at: m.pos,
                            height: 9.,
                            axis,
                            spell: fx.spell,
                            heavy: false,
                            value: 0,
                            left: 0.31,
                            healed: false,
                        });
                    }
                }
            }
            let enemy = 1 - fx.team;
            let scale = if self
                .army
                .iter()
                .any(|m| m.team == fx.team && (m.pos - SITES[enemy]).len() < 110.)
            {
                1.
            } else {
                0.22
            };
            let amount = fx.damage(SITES[enemy]) * scale;
            if amount > 0. && self.tower[enemy] > 0. {
                contact = true;
                self.tower[enemy] = (self.tower[enemy] - amount).max(0.);
                self.hits.push(Hit {
                    at: SITES[enemy],
                    height: 33.,
                    axis,
                    spell: fx.spell,
                    heavy: false,
                    value: 0,
                    left: 0.31,
                    healed: false,
                });
            }
            if contact {
                let cue = if heavy && primary {
                    Cue::Drum
                } else if primary && !matches!(fx.spell,Spell::Bolt(_)) {
                    Cue::Crack
                } else {
                    Cue::Tap
                };
                self.cues |= cue.bit();
                if primary && heavy {
                    self.hit_stop = 0.045;
                    self.shake = 0.105;
                } else if primary && fx.spell == Spell::Return {
                    self.shake = self.shake.max(0.05);
                }
            }
        }
        self.spells.retain(|fx| fx.age < fx.spell.lifetime());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_contact_pauses_motion_but_not_the_clock_or_input() {
        let mut g = Match::new(false);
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
        g.launch(Spell::Helix, P(-255., -200.), P(-240., -150.), 0);
        assert_eq!(g.cues,Cue::Rise.bit());
        g.cues=0;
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
            let aim = g.aim_at(2, None, dir);
            let end = aim.point(start);
            assert!((end - start).len() < Spell::Blink.reach());
            g.cast(aim);
            assert_eq!(g.units[0].pos, end);
            assert_eq!(g.spells[0].to, end);
            g.cooldown[2] = 0.;
            g.cast(aim);
            assert_eq!(g.cooldown[2], 0.);
            assert_eq!(g.spells.len(), 1);
        }
    }

    #[test]
    fn target_can_be_switched_and_a_lost_lock_is_free() {
        let mut g = Match::new(false);
        let mut held = Input::default();
        held.press[1] = true;
        held.down[1] = true;
        g.control(held, 0.03);
        assert_eq!(g.aim.unwrap().target, Some(1));
        held.press[1] = false;
        held.switch = true;
        g.control(held, 0.03);
        assert_eq!(g.aim.unwrap().target, Some(3));
        g.units[3].hp = 0.;
        g.control(Input::default(), 0.03);
        assert!(g.aim.is_none() && g.spells.is_empty());
        assert_eq!(g.cooldown[1], 0.);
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
        assert_eq!(m.units.len(), 4);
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
