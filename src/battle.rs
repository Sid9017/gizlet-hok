use std::ops::{Add, Mul, Sub};

pub const MATCH_SECONDS: f32 = 420.0;
pub const LANE_END: f32 = 48.0;
pub const GATE_X: f32 = 24.0;
pub const LANE_SIDE: f32 = 9.0;
pub const CORES: f32 = 440.0;
pub const GATES: f32 = 300.0;
const WAVE_INTERVAL: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point(pub f32, pub f32);

impl Point {
    pub fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
    pub fn dot(self, other: Self) -> f32 {
        self.0 * other.0 + self.1 * other.1
    }
    pub fn unit(self) -> Self {
        let length = self.len();
        if length > 0.001 {
            self * (1.0 / length)
        } else {
            Self::default()
        }
    }
    fn bounded(self) -> Self {
        Self(
            self.0.clamp(-LANE_END, LANE_END),
            self.1.clamp(-LANE_SIDE, LANE_SIDE),
        )
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }
}
impl Sub for Point {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0, self.1 - other.1)
    }
}
impl Mul<f32> for Point {
    type Output = Self;
    fn mul(self, number: f32) -> Self {
        Self(self.0 * number, self.1 * number)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hero {
    Kite,
    Anvil,
}

impl Hero {
    pub const ALL: [Self; 2] = [Self::Kite, Self::Anvil];
    pub fn name(self) -> &'static str {
        match self {
            Self::Kite => "Kite",
            Self::Anvil => "Anvil",
        }
    }
    pub fn other(self) -> Self {
        match self {
            Self::Kite => Self::Anvil,
            Self::Anvil => Self::Kite,
        }
    }
    pub fn health(self) -> f32 {
        match self {
            Self::Kite => 104.0,
            Self::Anvil => 150.0,
        }
    }
    fn speed(self) -> f32 {
        match self {
            Self::Kite => 9.2,
            Self::Anvil => 7.5,
        }
    }
    pub fn skill(self, slot: Slot) -> Skill {
        use Style::*;
        match (self, slot) {
            (Self::Kite, Slot::Attack) => Skill::new("Attack", Lock, 8.2, 9., 0.47, 0.),
            (Self::Kite, Slot::First) => Skill::new("Wind Lance", Line, 14., 27., 4., 0.85),
            (Self::Kite, Slot::Second) => Skill::new("Signal Tag", Lock, 10.5, 19., 6., 0.),
            (Self::Kite, Slot::Ultimate) => Skill::new("Storm Rail", Line, 17., 46., 20., 1.6),
            (Self::Anvil, Slot::Attack) => Skill::new("Attack", Lock, 3.7, 15., 0.58, 0.),
            (Self::Anvil, Slot::First) => Skill::new("Breakwater", Dash, 7.2, 27., 5., 1.15),
            (Self::Anvil, Slot::Second) => Skill::new("Anchor Seal", Lock, 7.8, 23., 6.5, 0.),
            (Self::Anvil, Slot::Ultimate) => Skill::new("Fault Sweep", Line, 10.8, 49., 20., 2.4),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Attack,
    First,
    Second,
    Ultimate,
}
impl Slot {
    pub const ALL: [Self; 4] = [Self::Attack, Self::First, Self::Second, Self::Ultimate];
}

#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Lock,
    Line,
    Dash,
}

#[derive(Clone, Copy)]
pub struct Skill {
    pub name: &'static str,
    pub style: Style,
    pub range: f32,
    pub damage: f32,
    cooldown: f32,
    pub width: f32,
}
impl Skill {
    const fn new(
        name: &'static str,
        style: Style,
        range: f32,
        damage: f32,
        cooldown: f32,
        width: f32,
    ) -> Self {
        Self {
            name,
            style,
            range,
            damage,
            cooldown,
            width,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Team {
    Blue,
    Ember,
}
impl Team {
    pub const BOTH: [Self; 2] = [Self::Blue, Self::Ember];
    pub fn sign(self) -> f32 {
        if self == Self::Blue { 1.0 } else { -1.0 }
    }
    pub fn other(self) -> Self {
        if self == Self::Blue {
            Self::Ember
        } else {
            Self::Blue
        }
    }
}

#[derive(Clone, Copy)]
pub struct Fighter {
    pub hero: Hero,
    pub team: Team,
    pub pos: Point,
    pub facing: Point,
    pub hp: f32,
    pub respawn: f32,
    pub cooldown: [f32; 4],
    slow: f32,
    retreating: bool,
}
impl Fighter {
    fn spawn(hero: Hero, team: Team, offset: f32) -> Self {
        Self {
            hero,
            team,
            pos: Point(-team.sign() * 40.0, offset),
            facing: Point(team.sign(), 0.),
            hp: hero.health(),
            respawn: 0.,
            cooldown: [0.; 4],
            slow: 0.,
            retreating: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Hero(usize),
    Drone(u32),
    Gate(Team),
    Core(Team),
}

pub struct Drone {
    id: u32,
    pub pos: Point,
    pub hp: f32,
    pub team: Team,
    cooldown: f32,
}

#[derive(Clone, Copy)]
pub struct Cast {
    pub slot: Slot,
    pub direction: Point,
    pub target: Option<Target>,
}

#[derive(Clone, Copy)]
pub struct Trace {
    pub from: Point,
    pub to: Point,
    pub team: Team,
    pub remaining: f32,
    pub heavy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Result {
    Win,
    Loss,
    Draw,
}

pub struct Battle {
    pub time: f32,
    pub fighters: [Fighter; 4],
    pub drones: Vec<Drone>,
    pub gates: [f32; 2],
    pub cores: [f32; 2],
    pub score: [u16; 2],
    pub outcome: Option<Result>,
    pub traces: Vec<Trace>,
    pub next_wave: f32,
    gate_cooldown: [f32; 2],
    next_drone: u32,
}

impl Battle {
    pub fn new(hero: Hero) -> Self {
        let mut battle = Self {
            time: 0.,
            fighters: [
                Fighter::spawn(hero, Team::Blue, -2.7),
                Fighter::spawn(hero.other(), Team::Blue, 3.4),
                Fighter::spawn(Hero::Anvil, Team::Ember, 1.4),
                Fighter::spawn(Hero::Kite, Team::Ember, -3.5),
            ],
            drones: Vec::new(),
            gates: [GATES; 2],
            cores: [CORES; 2],
            score: [0; 2],
            outcome: None,
            traces: Vec::new(),
            next_wave: WAVE_INTERVAL,
            gate_cooldown: [0.; 2],
            next_drone: 0,
        };
        battle.spawn_wave();
        battle
    }

    pub fn gate(team: Team) -> Point {
        Point(-team.sign() * GATE_X, 0.)
    }
    pub fn core(team: Team) -> Point {
        Point(-team.sign() * 43.0, 0.)
    }
    pub fn drone_target(drone: &Drone) -> Target {
        Target::Drone(drone.id)
    }

    pub fn target_position(&self, target: Target) -> Option<Point> {
        match target {
            Target::Hero(id) => self.fighters.get(id).filter(|f| f.hp > 0.).map(|f| f.pos),
            Target::Drone(id) => self
                .drones
                .iter()
                .find(|d| d.id == id && d.hp > 0.)
                .map(|d| d.pos),
            Target::Gate(team) => (self.gates[team as usize] > 0.).then(|| Self::gate(team)),
            Target::Core(team) => (self.gates[team as usize] <= 0.
                && self.cores[team as usize] > 0.)
                .then(|| Self::core(team)),
        }
    }

    fn targets(&self, team: Team) -> impl Iterator<Item = (Target, Point)> + '_ {
        let enemy = team.other();
        self.fighters
            .iter()
            .enumerate()
            .filter(move |(_, f)| f.team == enemy && f.hp > 0.)
            .map(|(id, f)| (Target::Hero(id), f.pos))
            .chain(
                self.drones
                    .iter()
                    .filter(move |d| d.team == enemy && d.hp > 0.)
                    .map(|d| (Self::drone_target(d), d.pos)),
            )
            .chain(
                [Target::Gate(enemy), Target::Core(enemy)]
                    .into_iter()
                    .filter_map(|target| self.target_position(target).map(|pos| (target, pos))),
            )
    }

    pub fn select(
        &self,
        team: Team,
        origin: Point,
        range: f32,
        direction: Option<Point>,
        current: Option<Target>,
    ) -> Option<Target> {
        self.targets(team)
            .filter_map(|(target, pos)| {
                let offset = pos - origin;
                let distance = offset.len();
                if distance > range + target_radius(target) {
                    return None;
                }
                let alignment = direction.map_or(1., |aim| {
                    if distance < 0.01 {
                        1.
                    } else {
                        offset.unit().dot(aim)
                    }
                });
                if alignment < 0.70 {
                    return None;
                }
                let priority = if direction.is_none() && !matches!(target, Target::Hero(_)) {
                    1.5
                } else {
                    0.
                };
                let sticky = if current == Some(target) { 0.50 } else { 0. };
                Some((
                    target,
                    (1. - alignment) * range * 3.0 + distance * 0.55 + priority - sticky,
                ))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(target, _)| target)
    }

    pub fn cycle_target(
        &self,
        origin: Point,
        range: f32,
        current: Option<Target>,
        step: i32,
    ) -> Option<Target> {
        let mut nearby: Vec<_> = self
            .targets(Team::Blue)
            .filter(|(target, pos)| (*pos - origin).len() <= range + target_radius(*target))
            .collect();
        nearby.sort_by(|a, b| {
            (a.1.1 - origin.1)
                .atan2(a.1.0 - origin.0)
                .total_cmp(&(b.1.1 - origin.1).atan2(b.1.0 - origin.0))
        });
        let count = nearby.len() as i32;
        if count == 0 {
            return None;
        }
        let index = nearby
            .iter()
            .position(|(target, _)| Some(*target) == current)
            .map_or(-step, |i| i as i32);
        Some(nearby[(index + step).rem_euclid(count) as usize].0)
    }

    pub fn endpoint(&self, direction: Point, range: f32) -> Point {
        (self.fighters[0].pos + direction * range).bounded()
    }

    pub fn can_lock(&self, player: usize, slot: Slot, target: Target) -> bool {
        let actor = self.fighters[player];
        self.targets(actor.team).any(|(candidate, pos)| {
            candidate == target
                && (pos - actor.pos).len() <= actor.hero.skill(slot).range + target_radius(target)
        })
    }

    pub fn move_player(&mut self, dt: f32, motion: Point, aim: Point) {
        let player = &mut self.fighters[0];
        if player.hp <= 0. {
            return;
        }
        advance(player, motion, dt);
        if aim.len() > 0. {
            player.facing = aim.unit();
        }
        if (player.pos - Self::core(Team::Blue)).len() < 3.6 {
            player.hp = (player.hp + dt * 24.).min(player.hero.health());
        }
    }

    pub fn cast(&mut self, actor_id: usize, cast: Cast) -> bool {
        let actor = self.fighters[actor_id];
        if actor.hp <= 0. || actor.cooldown[cast.slot as usize] > 0. {
            return false;
        }
        let skill = actor.hero.skill(cast.slot);
        let from = actor.pos;
        let direction = if cast.direction.len() > 0. {
            cast.direction.unit()
        } else {
            actor.facing
        };
        let endpoint;
        let mut hits = Vec::new();
        match skill.style {
            Style::Lock => {
                let Some(target) = cast
                    .target
                    .filter(|target| self.can_lock(actor_id, cast.slot, *target))
                else {
                    return false;
                };
                endpoint = self.target_position(target).unwrap();
                hits.push(target);
            }
            Style::Line | Style::Dash => {
                endpoint = (from + direction * skill.range).bounded();
                let segment = endpoint - from;
                let travel = segment.len();
                let axis = segment.unit();
                for (target, pos) in self.targets(actor.team) {
                    let projection = (pos - from).dot(axis).clamp(0., travel);
                    let distance = (pos - (from + axis * projection)).len();
                    if distance <= skill.width + target_radius(target) {
                        hits.push(target);
                    }
                }
                if skill.style == Style::Dash {
                    self.fighters[actor_id].pos = endpoint;
                }
            }
        }
        self.fighters[actor_id].cooldown[cast.slot as usize] = skill.cooldown;
        for target in hits {
            self.damage(target, skill.damage, actor.team);
            if let Target::Hero(other) = target
                && cast.slot == Slot::Second
            {
                self.fighters[other].slow = 1.8;
            }
        }
        self.traces.push(Trace {
            from,
            to: endpoint,
            team: actor.team,
            remaining: if cast.slot == Slot::Attack {
                0.16
            } else {
                0.36
            },
            heavy: cast.slot != Slot::Attack,
        });
        true
    }

    pub fn tick(&mut self, dt: f32) {
        if self.outcome.is_some() {
            return;
        }
        self.time += dt;
        for (id, fighter) in self.fighters.iter_mut().enumerate() {
            fighter.slow = (fighter.slow - dt).max(0.);
            for timer in &mut fighter.cooldown {
                *timer = (*timer - dt).max(0.);
            }
            if fighter.hp <= 0. {
                fighter.respawn -= dt;
                if fighter.respawn <= 0. {
                    *fighter = Fighter::spawn(
                        fighter.hero,
                        fighter.team,
                        if id == 0 { -2.7 } else { 2.8 },
                    );
                }
            }
        }
        for trace in &mut self.traces {
            trace.remaining -= dt;
        }
        self.traces.retain(|trace| trace.remaining > 0.);
        if self.time >= self.next_wave {
            self.spawn_wave();
            self.next_wave += WAVE_INTERVAL;
        }
        for id in 1..self.fighters.len() {
            self.bot(id, dt);
        }
        self.update_drones(dt);
        self.update_gates(dt);
        self.drones.retain(|drone| drone.hp > 0.);
        if self.cores[Team::Ember as usize] <= 0. {
            self.outcome = Some(Result::Win);
        } else if self.cores[Team::Blue as usize] <= 0. {
            self.outcome = Some(Result::Loss);
        } else if self.time >= MATCH_SECONDS {
            let value = |team: Team| {
                let i = team as usize;
                self.cores[i] + self.gates[i] * 0.13 + self.score[i] as f32 * 0.35
            };
            self.outcome = Some(match value(Team::Blue).total_cmp(&value(Team::Ember)) {
                std::cmp::Ordering::Greater => Result::Win,
                std::cmp::Ordering::Less => Result::Loss,
                std::cmp::Ordering::Equal => Result::Draw,
            });
        }
    }

    fn spawn_wave(&mut self) {
        for team in Team::BOTH {
            for lane in [-2.1, 0., 2.1] {
                self.drones.push(Drone {
                    id: self.next_drone,
                    pos: Point(-team.sign() * 37., lane),
                    hp: 36.,
                    team,
                    cooldown: 0.,
                });
                self.next_drone += 1;
            }
        }
    }

    fn bot(&mut self, id: usize, dt: f32) {
        let f = self.fighters[id];
        if f.hp <= 0. {
            return;
        }
        let enemy = f.team.other();
        let goal = if self.gates[enemy as usize] > 0. {
            Self::gate(enemy)
        } else {
            Self::core(enemy)
        };
        let ranged = f.hero == Hero::Kite;
        let retreat = f.hp < f.hero.health() * if f.retreating { 0.80 } else { 0.22 };
        self.fighters[id].retreating = retreat;
        if retreat {
            let home = Self::core(f.team);
            if (home - f.pos).len() < 3.6 {
                self.fighters[id].hp = (f.hp + dt * 23.).min(f.hero.health());
            } else {
                advance(&mut self.fighters[id], (home - f.pos).unit(), dt);
            }
            return;
        }
        let near = self.select(f.team, f.pos, 11., None, None);
        if let Some(target) = near {
            let pos = self.target_position(target).unwrap();
            let delta = pos - f.pos;
            let facing = delta.unit();
            let preferred = if ranged { 6.5 } else { 3.2 };
            let motion = if delta.len() > preferred {
                facing
            } else if delta.len() < preferred * 0.45 {
                facing * -0.65
            } else {
                Point::default()
            };
            advance(&mut self.fighters[id], motion, dt);
            self.fighters[id].facing = facing;
            if matches!(target, Target::Hero(_)) && delta.len() < 9.2 {
                self.cast(
                    id,
                    Cast {
                        slot: Slot::Second,
                        direction: facing,
                        target: Some(target),
                    },
                );
                if self.time > 15. && delta.len() < 8. && f.cooldown[Slot::First as usize] > 1. {
                    self.cast(
                        id,
                        Cast {
                            slot: Slot::Ultimate,
                            direction: facing,
                            target: None,
                        },
                    );
                }
            }
            if delta.len() > 2.1 && delta.len() < f.hero.skill(Slot::First).range * 0.85 {
                self.cast(
                    id,
                    Cast {
                        slot: Slot::First,
                        direction: facing,
                        target: None,
                    },
                );
            }
            self.cast(
                id,
                Cast {
                    slot: Slot::Attack,
                    direction: facing,
                    target: Some(target),
                },
            );
        } else {
            let lane = if id.is_multiple_of(2) { -2.7 } else { 2.7 };
            advance(
                &mut self.fighters[id],
                (goal + Point(0., lane) - f.pos).unit() * 0.67,
                dt,
            );
        }
    }

    fn update_drones(&mut self, dt: f32) {
        for index in 0..self.drones.len() {
            let drone = &mut self.drones[index];
            if drone.hp <= 0. {
                continue;
            }
            drone.cooldown -= dt;
            let (origin, team) = (drone.pos, drone.team);
            let target = self
                .targets(team)
                .filter(|(_, pos)| (*pos - origin).len() <= 3.8)
                .min_by(|a, b| (a.1 - origin).len().total_cmp(&(b.1 - origin).len()));
            if let Some((target, pos)) = target {
                if self.drones[index].cooldown <= 0. {
                    self.drones[index].cooldown = 1.15;
                    self.damage(target, 3.5, team);
                    self.traces.push(Trace {
                        from: origin,
                        to: pos,
                        team,
                        remaining: 0.1,
                        heavy: false,
                    });
                }
            } else {
                let drone = &mut self.drones[index];
                let path = Point(team.sign() * 43., drone.pos.1 * 0.96);
                drone.pos = (origin + (path - origin).unit() * (4.1 * dt)).bounded();
            }
        }
    }

    fn update_gates(&mut self, dt: f32) {
        for team in Team::BOTH {
            let index = team as usize;
            if self.gates[index] <= 0. {
                continue;
            }
            self.gate_cooldown[index] -= dt;
            if self.gate_cooldown[index] > 0. {
                continue;
            }
            let origin = Self::gate(team);
            let target = self
                .targets(team)
                .filter(|(_, pos)| (*pos - origin).len() < 9.2)
                .filter(|(target, _)| matches!(target, Target::Drone(_) | Target::Hero(_)))
                .min_by_key(|(target, _)| {
                    if matches!(target, Target::Drone(_)) {
                        0
                    } else {
                        1
                    }
                });
            if let Some((target, pos)) = target {
                self.gate_cooldown[index] = 1.35;
                self.damage(target, 13., team);
                self.traces.push(Trace {
                    from: origin,
                    to: pos,
                    team,
                    remaining: 0.23,
                    heavy: true,
                });
            }
        }
    }

    fn damage(&mut self, target: Target, damage: f32, team: Team) {
        match target {
            Target::Hero(index) => {
                let fighter = &mut self.fighters[index];
                if fighter.hp <= 0. {
                    return;
                }
                fighter.hp = (fighter.hp - damage).max(0.);
                if fighter.hp <= 0. {
                    fighter.respawn = 7. + (self.time / 80.).floor();
                    self.score[team as usize] += 1;
                }
            }
            Target::Drone(id) => {
                if let Some(drone) = self.drones.iter_mut().find(|d| d.id == id) {
                    drone.hp -= damage;
                }
            }
            Target::Gate(team) => {
                let support = self.drones.iter().any(|d| {
                    d.team == team.other() && d.hp > 0. && (d.pos - Self::gate(team)).len() < 11.
                });
                self.gates[team as usize] =
                    (self.gates[team as usize] - damage * if support { 1.0 } else { 0.25 }).max(0.);
            }
            Target::Core(team) => {
                self.cores[team as usize] = (self.cores[team as usize] - damage).max(0.)
            }
        }
    }
}

fn advance(fighter: &mut Fighter, motion: Point, dt: f32) {
    if motion.len() < 0.035 {
        return;
    }
    let speed = fighter.hero.speed() * if fighter.slow > 0. { 0.55 } else { 1. };
    fighter.pos = (fighter.pos + motion.unit() * motion.len().min(1.) * (speed * dt)).bounded();
    fighter.facing = motion.unit();
}

fn target_radius(target: Target) -> f32 {
    match target {
        Target::Hero(_) => 0.75,
        Target::Drone(_) => 0.47,
        Target::Gate(_) | Target::Core(_) => 1.35,
    }
}
