use std::ops::{Add, Mul, Sub};

pub const MATCH_SECONDS: f32 = 420.0;
pub const LANE_END: f32 = 52.0;
pub const GATE_X: f32 = 24.0;
pub const LANE_GAP: f32 = 24.;
pub const LANE_SIDE: f32 = LANE_GAP + 7.7;
pub const FOUNTAIN_RADIUS: f32 = 4.;
pub const TOWER_RANGE: f32 = 9.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Top,
    Middle,
    Bottom,
}
impl Lane {
    pub const ALL: [Self; 3] = [Self::Top, Self::Middle, Self::Bottom];
    pub fn y(self) -> f32 {
        (self as i32 - 1) as f32 * LANE_GAP
    }
    pub fn nearest(p: Point) -> Self {
        if p.1 < -LANE_GAP * 0.5 {
            Self::Top
        } else if p.1 > LANE_GAP * 0.5 {
            Self::Bottom
        } else {
            Self::Middle
        }
    }

    // Outer lanes join the bases along the two broad north-south avenues.
    pub fn route(self, team: Team) -> [Point; 5] {
        let d = team.sign();
        [
            Point(-39. * d, 0.),
            Point(-39. * d, self.y()),
            Point(0., self.y()),
            Point(39. * d, self.y()),
            Battle::core(team.other()),
        ]
    }
}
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
    fn walkable(self) -> bool {
        let x = self.0.abs();
        x >= 34.0
            || x <= 3.4
            || (x - 17.).abs() <= 2.55
            || (self.1 - Lane::nearest(self).y()).abs() <= 7.7
    }
    fn slide(self, delta: Self) -> Self {
        let next = (self + delta).bounded();
        if next.walkable() {
            return next;
        }
        let horizontal = Self(next.0, self.1);
        if horizontal.walkable() {
            return horizontal;
        }
        let vertical = Self(self.0, next.1);
        if vertical.walkable() {
            return vertical;
        }
        self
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
    pub stride: f32,
    pub moving: bool,
    pub strike: f32,
    pub cast_facing: Point,
    slow: f32,
    retreating: bool,
    lane: Lane,
}
impl Fighter {
    fn spawn(hero: Hero, team: Team, offset: f32) -> Self {
        Self {
            hero,
            team,
            pos: Battle::fountain(team) + Point(offset * 0.73, offset),
            facing: Point(team.sign(), 0.),
            hp: hero.health(),
            respawn: 0.,
            cooldown: [0.; 4],
            stride: 0.,
            moving: false,
            strike: 0.,
            cast_facing: Point::default(),
            slow: 0.,
            retreating: false,
            lane: Lane::Middle,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Hero(usize),
    Minion(u32),
    Gate(Team, Lane),
    Core(Team),
}

pub struct Minion {
    pub lane: Lane,
    waypoint: usize,
    offset: f32,
    pub facing: Point,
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
    pub minions: Vec<Minion>,
    pub gates: [[f32; 3]; 2],
    pub cores: [f32; 2],
    pub score: [u16; 2],
    pub outcome: Option<Result>,
    pub traces: Vec<Trace>,
    pub next_wave: f32,
    gate_cooldown: [[f32; 3]; 2],
    next_minion: u32,
}

impl Battle {
    pub fn new(hero: Hero) -> Self {
        let mut battle = Self {
            time: 0.,
            fighters: [
                Fighter::spawn(hero, Team::Blue, -1.65),
                Fighter::spawn(hero.other(), Team::Blue, 1.65),
                Fighter::spawn(Hero::Anvil, Team::Ember, 1.4),
                Fighter::spawn(Hero::Kite, Team::Ember, -1.65),
            ],
            minions: Vec::new(),
            gates: [[GATES; 3]; 2],
            cores: [CORES; 2],
            score: [0; 2],
            outcome: None,
            traces: Vec::new(),
            next_wave: WAVE_INTERVAL,
            gate_cooldown: [[0.; 3]; 2],
            next_minion: 0,
        };
        battle.fighters[1].lane = Lane::Bottom;
        battle.fighters[2].lane = Lane::Top;
        battle.spawn_wave();
        battle
    }

    pub fn fountain(team: Team) -> Point {
        Point(-48. * team.sign(), 0.)
    }
    pub fn open(&self, team: Team) -> bool {
        self.gates[team as usize].contains(&0.)
    }
    pub fn gate(team: Team, lane: Lane) -> Point {
        Point(-team.sign() * GATE_X, lane.y())
    }
    pub fn core(team: Team) -> Point {
        Point(-team.sign() * 40.0, 0.)
    }
    pub fn minion_target(minion: &Minion) -> Target {
        Target::Minion(minion.id)
    }

    pub fn target_position(&self, target: Target) -> Option<Point> {
        match target {
            Target::Hero(id) => self.fighters.get(id).filter(|f| f.hp > 0.).map(|f| f.pos),
            Target::Minion(id) => self
                .minions
                .iter()
                .find(|d| d.id == id && d.hp > 0.)
                .map(|d| d.pos),
            Target::Gate(team, lane) => {
                (self.gates[team as usize][lane as usize] > 0.).then(|| Self::gate(team, lane))
            }
            Target::Core(team) => {
                (self.open(team) && self.cores[team as usize] > 0.).then(|| Self::core(team))
            }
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
                self.minions
                    .iter()
                    .filter(move |d| d.team == enemy && d.hp > 0.)
                    .map(|d| (Self::minion_target(d), d.pos)),
            )
            .chain(
                Lane::ALL
                    .into_iter()
                    .map(move |lane| Target::Gate(enemy, lane))
                    .chain([Target::Core(enemy)])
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

    pub fn endpoint(&self, direction: Point, skill: Skill) -> Point {
        skill_end(self.fighters[0].pos, direction, skill)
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
                endpoint = skill_end(from, direction, skill);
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
        self.fighters[actor_id].strike = 0.36;
        self.fighters[actor_id].cast_facing = (endpoint - from).unit();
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
            if fighter.hp > 0.
                && (fighter.pos - Self::fountain(fighter.team)).len() <= FOUNTAIN_RADIUS
            {
                fighter.hp = (fighter.hp + dt * 37.).min(fighter.hero.health());
            }
            fighter.moving = false;
            fighter.strike = (fighter.strike - dt).max(0.);
            fighter.slow = (fighter.slow - dt).max(0.);
            for timer in &mut fighter.cooldown {
                *timer = (*timer - dt).max(0.);
            }
            if fighter.hp <= 0. {
                fighter.respawn -= dt;
                if fighter.respawn <= 0. {
                    let previous = fighter.lane;
                    *fighter = Fighter::spawn(
                        fighter.hero,
                        fighter.team,
                        if id.is_multiple_of(2) { -1.65 } else { 1.65 },
                    );
                    fighter.lane = match previous {
                        Lane::Bottom => Lane::Top,
                        Lane::Middle => Lane::Bottom,
                        Lane::Top => Lane::Middle,
                    };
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
        self.update_minions(dt);
        self.update_gates(dt);
        self.minions.retain(|minion| minion.hp > 0.);
        if self.cores[Team::Ember as usize] <= 0. {
            self.outcome = Some(Result::Win);
        } else if self.cores[Team::Blue as usize] <= 0. {
            self.outcome = Some(Result::Loss);
        } else if self.time >= MATCH_SECONDS {
            let value = |team: Team| {
                let i = team as usize;
                self.cores[i]
                    + self.gates[i].iter().sum::<f32>() * 0.13
                    + self.score[i] as f32 * 0.35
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
            for lane in Lane::ALL {
                for (index, offset) in [-1.18, 0., 1.18].into_iter().enumerate() {
                    let middle = lane == Lane::Middle;
                    let start = if middle {
                        Point(-team.sign() * 36., offset)
                    } else {
                        Point(-39. * team.sign() + offset, lane.y().signum() * 4.)
                    };
                    self.minions.push(Minion {
                        id: self.next_minion,
                        lane,
                        offset,
                        waypoint: if middle { 2 } else { 1 },
                        pos: start + Point(-team.sign() * 0.6 * (index % 2) as f32, 0.),
                        hp: 36.,
                        team,
                        cooldown: 0.,
                        facing: if middle {
                            Point(team.sign(), 0.)
                        } else {
                            Point(0., lane.y().signum())
                        },
                    });
                    self.next_minion += 1;
                }
            }
        }
    }

    fn bot(&mut self, id: usize, dt: f32) {
        let f = self.fighters[id];
        if f.hp <= 0. {
            return;
        }
        let enemy = f.team.other();
        let lane = f.lane;
        let goal = if self.gates[enemy as usize][lane as usize] > 0. {
            Self::gate(enemy, lane)
        } else {
            Self::core(enemy)
        };
        let ranged = f.hero == Hero::Kite;
        let retreat = f.hp < f.hero.health() * if f.retreating { 0.80 } else { 0.22 };
        self.fighters[id].retreating = retreat;
        if retreat {
            let home = Self::fountain(f.team);
            if (home - f.pos).len() > 2.5 {
                advance(&mut self.fighters[id], route_toward(f.pos, home), dt);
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
            let mut destination = goal;
            // Leave base on the assigned road before looking for the opposite base.
            if f.pos.0 * f.team.sign() < -33. && (f.pos.1 - lane.y()).abs() > 1. {
                destination = Point(-39. * f.team.sign(), lane.y());
            } else if goal == Self::core(enemy) && f.pos.0 * f.team.sign() < 34. {
                destination = Point(39. * f.team.sign(), lane.y());
            }
            advance(
                &mut self.fighters[id],
                route_toward(f.pos, destination) * 0.72,
                dt,
            );
        }
    }

    fn update_minions(&mut self, dt: f32) {
        for index in 0..self.minions.len() {
            let minion = &mut self.minions[index];
            if minion.hp <= 0. {
                continue;
            }
            minion.cooldown -= dt;
            let (origin, team) = (minion.pos, minion.team);
            let target = self
                .targets(team)
                .filter(|(_, pos)| (*pos - origin).len() <= 3.8)
                .min_by(|a, b| (a.1 - origin).len().total_cmp(&(b.1 - origin).len()));
            if let Some((target, pos)) = target {
                self.minions[index].facing = (pos - origin).unit();
                if self.minions[index].cooldown <= 0. {
                    self.minions[index].cooldown = 1.15;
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
                let minion = &mut self.minions[index];
                let route = minion.lane.route(team);
                let mut dest = route[minion.waypoint];
                if minion.waypoint < 4 {
                    dest.1 += minion.offset;
                    if minion.waypoint == 1 {
                        dest.0 += minion.offset;
                    }
                }
                if (dest - origin).len() < 0.30 && minion.waypoint < 4 {
                    minion.waypoint += 1;
                    continue;
                }
                minion.facing = (dest - origin).unit();
                minion.pos = origin.slide(minion.facing * (4.1 * dt).min((dest - origin).len()));
            }
        }
    }

    fn update_gates(&mut self, dt: f32) {
        for team in Team::BOTH {
            for lane in Lane::ALL {
                let index = team as usize;
                if self.gates[index][lane as usize] <= 0. {
                    continue;
                }
                let cooldown = &mut self.gate_cooldown[index][lane as usize];
                *cooldown -= dt;
                if *cooldown > 0. {
                    continue;
                }
                let origin = Self::gate(team, lane);
                let nearest = self
                    .targets(team)
                    .filter(|(unit, pos)| {
                        matches!(unit, Target::Minion(_) | Target::Hero(_))
                            && (*pos - origin).len() <= TOWER_RANGE
                    })
                    .min_by_key(|(unit, pos)| {
                        (
                            matches!(unit, Target::Hero(_)),
                            ((*pos - origin).len() * 100.) as u32,
                        )
                    });
                if let Some((target, pos)) = nearest {
                    self.gate_cooldown[index][lane as usize] = 1.35;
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
            Target::Minion(id) => {
                if let Some(minion) = self.minions.iter_mut().find(|d| d.id == id) {
                    minion.hp -= damage;
                }
            }
            Target::Gate(team, lane) => {
                let support = self.minions.iter().any(|d| {
                    d.team == team.other()
                        && d.hp > 0.
                        && (d.pos - Self::gate(team, lane)).len() < 11.
                });
                let hp = &mut self.gates[team as usize][lane as usize];
                *hp = (*hp - damage * if support { 0.83 } else { 0.15 }).max(0.);
            }
            Target::Core(team) => {
                self.cores[team as usize] = (self.cores[team as usize] - damage).max(0.)
            }
        }
    }
}

fn skill_end(from: Point, direction: Point, skill: Skill) -> Point {
    if skill.style == Style::Dash {
        let steps = (skill.range * 4.).ceil() as usize;
        let mut at = from;
        for step in 1..=steps {
            let next = (from + direction * (skill.range * step as f32 / steps as f32)).bounded();
            if !next.walkable() {
                break;
            }
            at = next;
        }
        at
    } else {
        (from + direction * skill.range).bounded()
    }
}

fn route_toward(from: Point, goal: Point) -> Point {
    if Lane::nearest(from) == Lane::nearest(goal)
        || (from.0 - goal.0).abs() < 4. && from.0.abs() > 34.
    {
        return (goal - from).unit();
    }
    let avenue = Point(39. * goal.0.signum(), from.1);
    if from.0 * goal.0.signum() >= 34. {
        (goal - from).unit()
    } else {
        (avenue - from).unit()
    }
}

fn advance(fighter: &mut Fighter, motion: Point, dt: f32) {
    if motion.len() < 0.035 {
        return;
    }
    let speed = fighter.hero.speed() * if fighter.slow > 0. { 0.55 } else { 1. };
    let start = fighter.pos;
    fighter.pos = fighter
        .pos
        .slide(motion.unit() * motion.len().min(1.) * (speed * dt));
    let distance = (fighter.pos - start).len();
    fighter.moving = distance > 0.001;
    fighter.stride = (fighter.stride + distance / 4.1).fract();
    fighter.facing = motion.unit();
}

fn target_radius(target: Target) -> f32 {
    match target {
        Target::Hero(_) => 0.75,
        Target::Minion(_) => 0.47,
        Target::Gate(_, _) | Target::Core(_) => 1.35,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outer_waves_turn_and_reach_the_correct_tower() {
        for team in Team::BOTH {
            for lane in Lane::ALL {
                let mut battle = Battle::new(Hero::Kite);
                assert_eq!(battle.minions.len(), 18);
                battle.minions.retain(|m| m.team == team && m.lane == lane);
                assert_eq!(battle.minions.len(), 3);
                for _ in 0..480 {
                    battle.update_minions(0.05);
                }
                let enemy = team.other();
                assert!(battle.gates[enemy as usize][lane as usize] < GATES);
                assert!(
                    battle
                        .minions
                        .iter()
                        .all(|m| (m.pos.1 - lane.y()).abs() < 1.5)
                );
                assert!(
                    battle.gates[enemy as usize]
                        .iter()
                        .filter(|hp| **hp == GATES)
                        .count()
                        == 2
                );
            }
        }
    }

    #[test]
    fn only_friendly_fountain_restores_health_and_revives_at_base() {
        let mut b = Battle::new(Hero::Anvil);
        b.fighters[0].hp = 30.;
        b.tick(0.05);
        let hp = b.fighters[0].hp;
        assert!(hp > 30.);
        b.fighters[0].pos = Battle::fountain(Team::Ember);
        b.tick(0.05);
        assert!(b.fighters[0].hp <= hp);
        b.damage(Target::Hero(0), 1000., Team::Ember);
        b.fighters[0].respawn = 0.01;
        b.tick(0.05);
        assert!((b.fighters[0].pos - Battle::fountain(Team::Blue)).len() < FOUNTAIN_RADIUS);
        assert_eq!(b.fighters[0].hp, Hero::Anvil.health());
    }

    #[test]
    fn each_tower_defends_its_own_road_and_prioritizes_minions() {
        let mut b = Battle::new(Hero::Kite);
        for m in &mut b.minions {
            if m.team == Team::Blue {
                m.pos = Battle::gate(Team::Ember, m.lane) - Point(4., 0.);
            }
        }
        b.fighters[0].pos = Battle::gate(Team::Ember, Lane::Middle);
        b.update_gates(0.1);
        assert_eq!(b.fighters[0].hp, Hero::Kite.health());
        assert_eq!(b.minions.iter().filter(|m| m.hp < 36.).count(), 3);
        b.damage(Target::Gate(Team::Ember, Lane::Bottom), 1000., Team::Blue);
        assert!(b.open(Team::Ember));
        assert!(!b.open(Team::Blue));
        assert_eq!(b.gates[1], [GATES, GATES, 0.]);
    }

    #[test]
    fn movement_and_dash_follow_the_same_river_crossings() {
        let mut b = Battle::new(Hero::Anvil);
        let direction = Point(0., 1.);
        let dash = Hero::Anvil.skill(Slot::First);
        for (x, passable) in [
            (8., false),
            (0., true),
            (-17., true),
            (17., true),
            (-40., true),
        ] {
            b.fighters[0].pos = Point(x, 6.);
            let end = b.endpoint(direction, dash);
            assert_eq!(end.1 > 12., passable);
            for _ in 0..50 {
                b.move_player(0.05, direction, Point::default());
            }
            assert_eq!(b.fighters[0].pos.1 > 20., passable);
        }
    }
}
