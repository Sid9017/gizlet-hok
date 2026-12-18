//! One targeting and damage path for local play, the journal, and AI.
use super::*;
use Art::*;

impl Match {
    pub fn position(&self, t: Target) -> Option<P> {
        match t {
            Target::Hero(i) => (self.units[i].hp > 0.).then_some(self.units[i].pos),
            Target::Camp(i) => (self.camps[i].hp > 0.).then_some(self.camps[i].pos),
            Target::Soldier(n) => self
                .army
                .iter()
                .find(|m| m.serial == n && m.hp > 0.)
                .map(|m| m.pos),
            Target::Tower(i) => self.exposed(i).then_some(map().towers[i]),
            Target::Core(i) => self.vulnerable(i).then_some(map().core[i]),
        }
    }
    pub(super) fn closest(
        &self,
        id: usize,
        friendly: bool,
        range: f32,
        after: Option<Target>,
    ) -> Option<Target> {
        let from = self.units[id].pos;
        let mut choices = [None; COUNT];
        let mut n = 0;
        for (i, u) in self.units.iter().enumerate() {
            if i != id
                && u.hp > 0.
                && (side(i) == side(id)) == friendly
                && (u.pos - from).len() <= range
            {
                choices[n] = Some(Target::Hero(i));
                n += 1;
            }
        }
        if let Some(old) = after
            && let Some(i) = choices.iter().position(|&t| t == Some(old))
        {
            return choices[(i + 1) % n];
        }
        choices[..n]
            .iter()
            .flatten()
            .copied()
            .min_by_key(|&t| (self.position(t).unwrap() - from).len() as i32)
    }
    pub(super) fn strike_target(&self, id: usize, reach: f32, neutrals: bool) -> Option<Target> {
        let from = self.units[id].pos;
        let enemy = 1 - side(id);
        if self.vulnerable(enemy) && (map().core[enemy] - from).len() <= reach {
            return Some(Target::Core(enemy));
        }
        if let Some(t) = self.structure_at(enemy, from, reach)
            && let Some(p) = self.position(t)
            && self.siege_scale(side(id), p) >= 1.
        {
            return Some(t);
        }
        if let Some(t) = self.closest(id, false, reach, None) {
            return Some(t);
        }
        let in_range = |p: P| (p - from).len() <= reach;
        if let Some(t) = self.structure_at(enemy, from, reach) {
            return Some(t);
        }
        self.army
            .iter()
            .filter(|m| m.hp > 0. && m.team == enemy && in_range(m.pos))
            .min_by_key(|m| (m.pos - from).len() as i32)
            .map(|m| Target::Soldier(m.serial))
            .or_else(|| {
                neutrals
                    .then(|| {
                        self.camps
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| c.hp > 0. && in_range(c.pos))
                            .min_by_key(|(_, c)| (c.pos - from).len() as i32)
                            .map(|(i, _)| Target::Camp(i))
                    })
                    .flatten()
            })
    }
    fn valid(&self, id: usize, s: Skill, t: Target) -> bool {
        let team = side(id);
        let legal = match t {
            Target::Hero(i) => i != id && (side(i) == team) == (s.shape == Shape::Friend),
            Target::Soldier(n) => {
                s.shape != Shape::Friend
                    && self.army.iter().any(|m| m.serial == n && m.team != team)
            }
            Target::Camp(_) => s.shape != Shape::Friend,
            Target::Tower(i) => {
                s.shape != Shape::Friend && s.shape != Shape::Enemy && side(i) != team
            }
            Target::Core(t) => s.shape != Shape::Friend && s.shape != Shape::Enemy && t != team,
        };
        legal
            && self
                .position(t)
                .is_some_and(|p| (p - self.units[id].pos).len() <= s.reach)
    }
    fn acquire(&self, id: usize, s: Skill, look: P) -> Option<Target> {
        if matches!(
            s.shape,
            Shape::Swap | Shape::Return | Shape::SelfCast | Shape::Dash
        ) {
            return None;
        }
        let friendly = s.shape == Shape::Friend;
        if look.len() > 0.2 && matches!(s.shape, Shape::Friend | Shape::Enemy) {
            let from = self.units[id].pos;
            return (0..COUNT)
                .map(Target::Hero)
                .chain((0..CAMPS).map(Target::Camp))
                .filter(|&t| self.valid(id, s, t))
                .min_by_key(|&t| {
                    let d = self.position(t).unwrap() - from;
                    ((1. - d.unit().dot(look.unit())) * 360. + d.len() * 0.21) as i32
                });
        }
        self.closest(id, friendly, s.reach, None).or_else(|| {
            if friendly {
                return None;
            }
            self.strike_target(id, s.reach, true)
                .filter(|&t| self.valid(id, s, t))
        })
    }
    pub(super) fn aim_at(&self, id: usize, slot: usize, target: Option<Target>, look: P) -> Aim {
        let unit = self.units[id];
        let s = unit.kit()[slot];
        let manual = look.len() > 0.2
            && !matches!(
                s.shape,
                Shape::Friend | Shape::Enemy | Shape::SelfCast | Shape::Swap | Shape::Return
            );
        let target = if manual || matches!(s.shape, Shape::SelfCast | Shape::Return | Shape::Swap) {
            None
        } else {
            target
        };
        let reach = if s.spell == Spell::Art(Leap) && crate::nature::water(unit.pos) {
            s.reach + 60.
        } else {
            s.reach
        };
        let delta = if matches!(s.shape, Shape::Return | Shape::Swap) {
            unit.anchor
        } else {
            target.and_then(|t| self.position(t))
        }
        .map(|p| p - unit.pos);
        let dir = if manual {
            look.unit()
        } else {
            delta.filter(|d| d.len() > 0.01).map_or(unit.face, P::unit)
        };
        let distance = match s.shape {
            Shape::SelfCast => 0.,
            Shape::Ground if manual => reach * look.len().min(1.),
            Shape::Ground | Shape::Friend | Shape::Enemy | Shape::Return | Shape::Swap => {
                delta.map_or(reach.min(128.), P::len).min(reach)
            }
            _ => reach,
        };
        let mut aim = Aim {
            dir,
            distance,
            slot,
            spell: s.spell,
            target,
            manual,
        };
        if s.spell == Spell::Art(Rush) {
            let end = aim.point(unit.pos);
            if let Some((i, dist)) = self
                .units
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    side(*i) != side(id) && v.hp > 0. && along(unit.pos, end, v.pos) < 38.
                })
                .map(|(i, v)| (i, (v.pos - unit.pos).dot(dir)))
                .filter(|(_, d)| *d > 0.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
            {
                aim.distance = aim.distance.min((dist - 18.).max(2.));
                aim.target = Some(Target::Hero(i));
            }
        }
        aim
    }
    pub(super) fn control(&mut self, input: Input, dt: f32) {
        let speed = self.walk_speed(0, input.motion, 143.);
        self.units[0].walk(input.motion, speed, dt);
        if input.cancel {
            self.aim = None;
            return;
        }
        let hero = self.units[0];
        if self.aim.is_none()
            && let Some(slot) = (0..4).find(|&i| input.press[i] && hero.ready(i))
        {
            let target = self.acquire(0, hero.kit()[slot], input.look);
            self.aim = Some(self.aim_at(0, slot, target, input.look));
        }
        if let Some(mut aim) = self.aim.take() {
            let slot = aim.slot;
            let s = hero.kit()[slot];
            if !hero.ready(slot) || aim.target.is_some_and(|t| !self.valid(0, s, t)) {
                return;
            }
            if input.switch
                && !matches!(
                    s.shape,
                    Shape::Dash | Shape::SelfCast | Shape::Swap | Shape::Return
                )
            {
                if let Some(t) = self.closest(0, s.shape == Shape::Friend, s.reach, aim.target) {
                    aim = self.aim_at(0, slot, Some(t), P::default());
                }
            } else if input.down[slot] && input.look.len() > 0.2 {
                let target = self.acquire(0, s, input.look);
                aim = self.aim_at(0, slot, target, input.look);
            } else if !aim.manual {
                aim = self.aim_at(0, slot, aim.target, P::default());
            }
            self.units[0].face = aim.dir;
            if input.down[slot] {
                self.aim = Some(aim);
            } else {
                self.cast(0, aim);
            }
        } else if input.attack {
            self.basic(0, None);
        }
    }
    pub(super) fn walk_speed(&self, id: usize, dir: P, base: f32) -> f32 {
        if self.spells.iter().any(|f| {
            f.spell == Spell::Art(Bridge)
                && f.team == side(id)
                && f.phase() >= 0.
                && (f.to - f.from).dot(dir) > 0.
                && along(f.from, f.to, self.units[id].pos) < f.spell.radius()
        }) {
            base * 1.54
        } else {
            base
        }
    }
    pub(super) fn cast(&mut self, id: usize, aim: Aim) -> bool {
        let unit = self.units[id];
        let slot = aim.slot;
        let s = unit.kit()[slot];
        if unit.hp <= 0. || !unit.ready(slot) || s.spell != aim.spell {
            return false;
        }
        if matches!(s.shape, Shape::Friend | Shape::Enemy) && aim.target.is_none() {
            return false;
        }
        if aim.target.is_some_and(|t| !self.valid(id, s, t)) {
            return false;
        }
        let mut from = unit.pos;
        let mut dest = aim.point(from);
        if s.shape == Shape::Dash {
            if (dest - from).len() < 1. {
                return false;
            }
            self.units[id].pos = dest;
        }
        if let Spell::Art(a) = s.spell {
            match a {
                Reel => {
                    from = unit.anchor.unwrap();
                    dest = unit.pos;
                    self.units[id].anchor = None;
                }
                Swap => {
                    if unit.root > 0. {
                        return false;
                    }
                    self.units[id].pos = unit.anchor.unwrap();
                    self.units[id].anchor = None;
                    from = self.units[id].pos;
                    dest = unit.pos;
                }
                Kite | Decoy => {
                    if a == Decoy && (dest - from).len() < 1. {
                        return false;
                    }
                    self.units[id].anchor = Some(dest);
                    self.units[id].anchor_time = 6.;
                }
                Execute | Guard => {
                    if unit.root > 0. {
                        return false;
                    }
                    let landing = motion(
                        from,
                        aim.dir * ((dest - from).len() - 32.).max(0.),
                        HERO,
                        false,
                    );
                    if (dest - landing).len() > 67. {
                        return false;
                    }
                    self.units[id].pos = landing;
                }
                Glide => self.units[id].haste = 2.8,
                _ => {}
            }
        }
        let u = &mut self.units[id];
        u.attack = 0.39;
        u.face = aim.dir;
        u.cooldown[slot] = s.cooldown;
        u.recovery = 0.66;
        self.launch(s.spell, from, dest, side(id));
        let f = self.spells.last_mut().unwrap();
        f.owner = Some(id);
        if matches!(s.shape, Shape::Friend | Shape::Enemy) {
            f.target = aim.target;
        }
        true
    }
    pub(crate) fn launch(&mut self, spell: Spell, from: P, to: P, team: usize) {
        let cue = match spell {
            Spell::Return => Cue::Wind,
            Spell::Orbit => Cue::Chime,
            Spell::Blink => Cue::Rush,
            Spell::Helix => Cue::Rise,
            Spell::Blast => Cue::Thorn,
            Spell::Ward => Cue::Water,
            Spell::Fire => Cue::Roll,
            Spell::Art(a) => match a {
                Drum | Taunt | Summit | Seal | Wall => Cue::Roll,
                Rush | Leap | Swap | Glide | Tail => Cue::Rush,
                Chain | Blossom | Swarm | Flock | Execute | Twins => Cue::Rise,
                Wave | Dome | Cleanse => Cue::Water,
                Decoy | Vine | Seed | Ink => Cue::Thorn,
                _ => Cue::Chime,
            },
            Spell::Bolt(_) => Cue::Cast,
        };
        if (!matches!(spell, Spell::Bolt(_)) && (from - self.camera).len() < 430.)
            || self.preview.is_some()
        {
            self.cues |= cue.bit();
        }
        self.spells.push(Fx::new(spell, from, to, team));
    }
    pub(super) fn fire(
        &mut self,
        source: Source,
        from: P,
        target: Target,
        team: usize,
        owner: Option<usize>,
        power: f32,
    ) {
        if let Some(to) = self.position(target) {
            let mut f = Fx::new(Spell::Bolt(source), from, to, team);
            f.owner = owner;
            f.target = Some(target);
            f.power = power;
            self.spells.push(f);
        }
    }
    fn nearby(&self, id: usize, origin: P, range: f32, ignore: &[Target]) -> Option<Target> {
        let mark = self.units[id].mark;
        (0..COUNT)
            .filter(|&i| side(i) != side(id))
            .map(Target::Hero)
            .chain(
                self.army
                    .iter()
                    .filter(|m| m.team != side(id))
                    .map(|m| Target::Soldier(m.serial)),
            )
            .chain((0..CAMPS).map(Target::Camp))
            .filter(|t| !ignore.contains(t))
            .filter_map(|t| self.position(t).map(|p| (t, (p - origin).len())))
            .filter(|(_, d)| *d < range)
            .min_by_key(|&(t, d)| (mark != Some(t), d as i32))
            .map(|(t, _)| t)
    }
    pub(super) fn basic(&mut self, id: usize, forced: Option<Target>) {
        let u = self.units[id];
        if u.basic > 0. || u.hp <= 0. || u.shell > 0. {
            return;
        }
        let Some(target) = forced.or_else(|| self.strike_target(id, u.range(), id == 0)) else {
            return;
        };
        let Some(to) = self.position(target) else {
            return;
        };
        if (to - u.pos).len() > u.range() {
            return;
        }
        self.units[id].basic = if u.haste > 0. {
            0.31
        } else if id == 0 {
            0.52
        } else {
            0.78
        };
        self.units[id].attack = 0.29;
        self.units[id].face = (to - u.pos).unit();
        let source = Source::Hero(u.hero);
        let mut power = if u.hero == 5 || u.hero == 6 { 17. } else { 13. };
        if u.hero == 6 && u.mark == Some(target) {
            self.units[id].marks += 1;
            if self.units[id].marks == 3 {
                self.units[id].marks = 0;
                power += 32.;
            }
        }
        self.fire(source, u.pos, target, side(id), Some(id), power);
        if u.split > 0 {
            self.units[id].split -= 1;
            if let Some(t) = self.nearby(id, to, 128., &[target]) {
                self.fire(source, u.pos, t, side(id), Some(id), 10.);
            }
        }
        if u.absorbed > 0. {
            self.units[id].absorbed = 0.;
            let mut echo = Fx::new(Spell::Art(Taunt), u.pos, to, side(id));
            echo.power = 0.;
            self.spells.push(echo);
            for i in 0..COUNT {
                if side(i) != side(id)
                    && self.units[i].hp > 0.
                    && (self.units[i].pos - to).len() < 38. + u.absorbed
                {
                    self.fire(source, to, Target::Hero(i), side(id), Some(id), 9.);
                }
            }
        }
    }
    pub(super) fn preview_skill(&mut self, slot: usize) {
        let mut g = Self::start(self.chosen, false);
        let s = g.units[0].kit()[slot];
        g.army.clear();
        g.camera = P::default();
        g.preview = Some(slot);
        for u in &mut g.units {
            u.hp = 0.;
            u.respawn = 30.;
        }
        let dir = P(0.72, -0.694).unit();
        let p = dir * (-85.);
        let distance = if s.shape == Shape::SelfCast {
            52.
        } else if s.shape == Shape::Fan {
            76.
        } else {
            s.reach.min(168.)
        };
        for (i, pos) in [
            (0, p),
            (1, p + dir * distance),
            (2, p + dir * (distance * 0.82) + normal(dir) * 17.),
        ] {
            g.units[i].pos = pos;
            g.units[i].face = dir;
            g.units[i].hp = 165.;
        }
        let t = if s.shape == Shape::Friend { 2 } else { 1 };
        if matches!(s.shape, Shape::Swap | Shape::Return) {
            g.units[0].anchor = Some(p + dir * 192.);
            g.units[0].anchor_time = 4.;
        }
        let aim = g.aim_at(0, slot, Some(Target::Hero(t)), P::default());
        g.cast(0, aim);
        self.cues = g.cues;
        self.trial = Some(Box::new(g));
    }
    fn grant(&mut self, id: usize, amount: f32) {
        self.units[id].shield = (self.units[id].shield + amount).min(100.);
        self.units[id].shield_time = 4.;
        if let Some(i) = self.units[id].link
            && self.units[i].hp > 0.
            && (self.units[i].pos - self.units[id].pos).len() <= 335.
        {
            self.units[i].shield = (self.units[i].shield + amount * 0.45).min(100.);
            self.units[i].shield_time = 4.;
        }
    }
    fn setup_art(&mut self, fx: Fx, a: Art, owner: usize) {
        if fx.pulses != 0 || self.units[owner].hp <= 0. {
            return;
        }
        let ally = match fx.target {
            Some(Target::Hero(i)) if side(i) == fx.team && self.units[i].hp > 0. => Some(i),
            _ => None,
        };
        if let Some(i) = ally {
            match a {
                Guard => {
                    self.units[owner].protected = Some(i);
                    self.units[owner].guard = 3.5;
                }
                Cleanse => {
                    self.units[i].root = 0.;
                    self.units[i].slow = 0.;
                    self.units[i].immunity = 2.8;
                }
                Shuttle => {
                    self.grant(i, 47.);
                    for (j, v) in self.units.iter_mut().enumerate() {
                        if side(j) != fx.team
                            && along(fx.from, fx.to, v.pos) < 37.
                            && v.immunity <= 0.
                        {
                            v.slow = 1.24;
                        }
                    }
                }
                Link => {
                    for (x, y) in [(i, owner), (owner, i)] {
                        if let Some(old) = self.units[x].link {
                            self.units[old].link = None;
                        }
                        self.units[x].link = Some(y);
                    }
                }
                Cocoon => self.units[i].shell = 1.3,
                _ => {}
            }
        }
        match a {
            Drum => self.grant(owner, 62.),
            Reflect => self.units[owner].guard = 2.,
            Split => self.units[owner].split = 2,
            Beacon => {
                let u = &mut self.units[owner];
                u.mark = fx.target;
                u.marks = 0;
                u.mark_time = 6.;
            }
            Chain => {
                if let Some(first) = fx.target {
                    let mut seen = vec![first];
                    let mut from = fx.to;
                    for _ in 0..2 {
                        let Some(next) = self.nearby(owner, from, 153., &seen) else {
                            break;
                        };
                        self.fire(Source::Hero(6), from, next, fx.team, Some(owner), 20.);
                        seen.push(next);
                        from = self.position(next).unwrap();
                    }
                }
            }
            Seed => self.units[owner].seeds = [Some(fx.to), self.units[owner].seeds[0]],
            Blossom => {
                for n in 0..2 {
                    if let Some(p) = self.units[owner].seeds[n]
                        && (p - fx.to).len() < fx.spell.radius()
                    {
                        self.units[owner].seeds[n] = None;
                        let mut bloom = Fx::new(Spell::Art(Blossom), fx.to, p, fx.team);
                        bloom.power = 24.;
                        bloom.age = 0.15 * n as f32;
                        self.spells.push(bloom);
                    }
                }
            }
            _ => {}
        }
    }
    pub(super) fn hurt(&mut self, i: usize, mut amount: f32, fx: Fx, heavy: bool, axis: P) -> bool {
        let unit = self.units[i];
        if unit.hp <= 0. || unit.shell > 0. || amount <= 0. {
            return false;
        }
        if unit.guard > 0. && unit.hero == 9 && (fx.owner.is_some() || fx.team == 2) {
            self.units[i].guard = 0.;
            if let Some(owner) = fx.owner {
                self.fire(
                    Source::Hero(9),
                    unit.pos,
                    Target::Hero(owner),
                    side(i),
                    Some(i),
                    21.,
                );
            } else if let Some((c, _)) = self
                .camps
                .iter()
                .enumerate()
                .find(|(_, c)| (c.pos - fx.from).len() < 4.)
            {
                self.fire(
                    Source::Hero(9),
                    unit.pos,
                    Target::Camp(c),
                    side(i),
                    Some(i),
                    21.,
                );
            }
            return false;
        }
        if (fx.from - unit.pos).len() > 91.
            && self.spells.iter().any(|f| {
                f.team == side(i)
                    && f.spell == Spell::Art(Dome)
                    && f.phase() >= 0.
                    && (unit.pos - f.to).len() < f.spell.radius()
            })
        {
            amount *= 0.52;
        }
        if let Some(j) = (0..COUNT).find(|&j| {
            let v = self.units[j];
            v.hp > 0. && v.guard > 0. && v.protected == Some(i) && (v.pos - unit.pos).len() < 180.
        }) {
            let share = (amount * 0.4).min((self.units[j].hp - 1.).max(0.));
            self.units[j].hp -= share;
            amount -= share;
        }
        let mut push = P::default();
        if let Spell::Art(Vine) = fx.spell
            && let Some(owner) = fx.owner
            && let Some(seed) = self.units[owner]
                .seeds
                .iter()
                .flatten()
                .min_by_key(|&&p| (p - unit.pos).len() as i32)
            && (*seed - unit.pos).len() < 153.
        {
            push = (*seed - unit.pos) * 0.57;
        }
        if let Some(owner) = fx.owner {
            self.units[owner].combat = 2.4;
        }
        let u = &mut self.units[i];
        match fx.spell {
            Spell::Orbit | Spell::Art(Reel | Swap) if u.immunity <= 0. => u.slow = 0.88,
            Spell::Art(Wave | Rush) => push = axis * 65.,
            Spell::Art(Taunt) if fx.pulses == 2 => {
                u.taunt = fx.owner;
                u.taunt_time = 0.85;
            }
            Spell::Art(Taunt) if u.immunity <= 0. => u.slow = 0.65,
            Spell::Art(Seal) if (fx.to - u.pos).len() < 36. => u.root = 1.12,
            Spell::Art(Vine) => u.root = 1.25,
            Spell::Art(Summit) if (fx.to - u.pos).len() > 40. => {
                push = (fx.to - u.pos) * 0.65;
                u.root = 0.53;
            }
            Spell::Art(Tail) if (u.pos - fx.from).dot(u.face) > 0. => amount *= 1.55,
            _ => {}
        }
        if push.len() > 0. {
            u.pos = motion(u.pos, push, HERO, true);
        }
        u.combat = 2.4;
        let absorbed = amount.min(u.shield);
        u.shield -= absorbed;
        if u.hero == 1 {
            u.absorbed = (u.absorbed + absorbed).min(75.);
        }
        amount = (amount - absorbed).min(u.hp);
        u.hp -= amount;
        u.flash = if heavy { 0.15 } else { 0.105 };
        u.recoil = axis
            * if heavy {
                8.
            } else if fx.spell == Spell::Return {
                4.
            } else {
                0.
            };
        if u.hp <= 0. {
            u.respawn = 6.8;
            u.link = None;
            if fx.team < 2 {
                self.score[fx.team] += 1;
            }
        }
        self.hits.push(Hit {
            spell: fx.spell,
            axis,
            height: 24.,
            heavy,
            at: unit.pos,
            value: amount.ceil() as i32,
            left: 0.55,
            healed: false,
        });
        true
    }
    fn pulse(&mut self, mut fx: Fx) {
        if let (Spell::Art(a), Some(id)) = (fx.spell, fx.owner) {
            self.setup_art(fx, a, id);
            if a == Swarm
                && let Some(mark) = self.units[id].mark
                && self
                    .position(mark)
                    .is_some_and(|p| (p - fx.to).len() < fx.spell.radius())
            {
                fx.target = Some(mark);
                fx.power *= 1.65;
            }
            if a == Ink {
                fx.target = (1 - fx.team..COUNT)
                    .step_by(2)
                    .map(Target::Hero)
                    .chain((0..CAMPS).map(Target::Camp))
                    .filter_map(|t| self.position(t).map(|p| (t, p)))
                    .filter(|&(_, p)| fx.damage(p) > 0.)
                    .min_by_key(|&(_, p)| (p - fx.from).len() as i32)
                    .map(|(t, _)| t);
                if fx.target.is_none() {
                    return;
                }
                self.units[id].mark = fx.target;
                self.units[id].mark_time = 5.;
            }
            if a == Execute
                && fx.pulses == 2
                && fx.target.is_some()
                && self.units[id].mark == fx.target
            {
                self.units[id].mark = None;
                fx.power += match fx.target {
                    Some(Target::Hero(i)) => (PLAYER_HP - self.units[i].hp) * 0.29,
                    Some(Target::Camp(i)) => {
                        ((self.camps[i].max - self.camps[i].hp) * 0.32).min(44.)
                    }
                    _ => 14.,
                };
            }
        }
        if fx.power <= 0. {
            return;
        }
        if let Some(t) = fx.target {
            let Some(p) = self.position(t) else {
                return;
            };
            if fx.spell != Spell::Art(Ink) {
                fx.to = p;
            }
        }
        let mut axis = (fx.to - fx.from).unit();
        if fx.spell == Spell::Return && fx.phase() > 0.445 {
            axis = axis * (-1.);
        }
        let heavy = matches!(
            fx.spell,
            Spell::Blink | Spell::Blast | Spell::Art(Summit | Rush | Leap | Blossom)
        ) || fx.spell == Spell::Helix && matches!(fx.pulses, 0 | 3);
        let mut primary = false;
        let mut contact = false;
        let heal = fx.spell == Spell::Ward;
        let accepts = |t: Target| fx.target.is_none_or(|v| v == t);
        for i in 0..COUNT {
            let u = self.units[i];
            if u.hp <= 0. || heal != (side(i) == fx.team) || !accepts(Target::Hero(i)) {
                continue;
            }
            let amount = fx.damage(u.pos);
            if amount <= 0. {
                continue;
            }
            if heal {
                let actual = amount.min(PLAYER_HP - u.hp);
                if actual > 0. {
                    self.units[i].hp += actual;
                    if (u.pos - self.camera).len() < 425. {
                        self.cues |= Cue::Mend.bit();
                    }
                    self.hits.push(Hit {
                        spell: fx.spell,
                        axis,
                        height: 24.,
                        heavy: false,
                        at: u.pos,
                        value: actual.ceil() as i32,
                        left: 0.55,
                        healed: true,
                    });
                }
            } else if self.hurt(i, amount, fx, heavy, axis) {
                contact = true;
                primary |= i == 0
                    || fx.owner == Some(0)
                    || fx.owner.is_none() && fx.team == 0 && (fx.to - self.camera).len() < 360.;
            }
        }
        if heal {
            return;
        }
        let mut impact = |pos: P, h: f32| {
            contact = true;
            self.hits.push(Hit {
                at: pos,
                height: h,
                axis,
                spell: fx.spell,
                heavy: false,
                value: 0,
                left: 0.31,
                healed: false,
            });
        };
        for m in &mut self.army {
            if m.hp <= 0. || m.team == fx.team || !accepts(Target::Soldier(m.serial)) {
                continue;
            }
            let amount = fx.damage(m.pos);
            if amount > 0. {
                let shield = amount.min(m.shield);
                m.shield -= shield;
                m.hp -= amount - shield;
                impact(m.pos, 9.);
            }
        }
        for (i, c) in self.camps.iter_mut().enumerate() {
            let Some(id) = fx.owner else {
                break;
            };
            if c.hp <= 0. || !accepts(Target::Camp(i)) {
                continue;
            }
            let mut amount = fx.damage(c.pos);
            if amount <= 0. {
                continue;
            }
            if fx.spell == Spell::Art(Tail) && (c.pos - fx.from).dot(c.face) > 0. {
                amount *= 1.55;
            }
            c.hp = (c.hp - amount).max(0.);
            c.target = Some(id);
            impact(c.pos, 14.);
            if c.hp <= 0. {
                c.respawn = [24., 34., 63.][c.kind];
                c.warning = 0.;
                let u = &mut self.units[id];
                match c.kind {
                    0 if u.hp > 0. => u.hp = (u.hp + 52.).min(PLAYER_HP),
                    1 => u.sprint = 13.,
                    2 => self.escort[fx.team] = true,
                    _ => {}
                }
            }
        }
        if fx.team < 2 {
            let enemy = 1 - fx.team;
            for i in (enemy..TOWERS).step_by(2) {
                if accepts(Target::Tower(i)) && self.exposed(i) {
                    let p = map().towers[i];
                    let amount = fx.damage(p);
                    if amount > 0. {
                        let scale = self.siege_scale(fx.team, p);
                        self.tower[i] = (self.tower[i] - scale * amount).max(0.);
                        self.hits.push(Hit {
                            at: p,
                            height: 33.,
                            axis,
                            spell: fx.spell,
                            heavy: false,
                            value: 0,
                            left: 0.31,
                            healed: false,
                        });
                        contact = true;
                    }
                }
            }
            let p = map().core[enemy];
            if accepts(Target::Core(enemy)) && self.vulnerable(enemy) && fx.damage(p) > 0. {
                self.core[enemy] =
                    (self.core[enemy] - self.siege_scale(fx.team, p) * fx.damage(p)).max(0.);
                contact = true;
            }
        }
        if contact && (primary || (fx.to - self.camera).len() < 392.) {
            self.cues |= if heavy && primary {
                Cue::Drum
            } else if primary && !matches!(fx.spell, Spell::Bolt(_)) {
                Cue::Crack
            } else {
                Cue::Tap
            }
            .bit();
            if primary && heavy {
                self.hit_stop = 0.045;
                self.shake = 0.105;
            } else if primary && fx.spell == Spell::Return {
                self.shake = self.shake.max(0.05);
            }
        }
    }
    pub(crate) fn effects(&mut self, dt: f32) {
        for h in &mut self.hits {
            h.left -= dt;
        }
        self.hits.retain(|h| h.left > 0.);
        for i in 0..self.spells.len() {
            let mut f = self.spells[i];
            f.age += dt;
            if let Some(t) = f.target
                && let Some(p) = self.position(t)
            {
                f.to = p;
            }
            if matches!(f.spell, Spell::Bolt(_))
                && f.pulses == 0
                && self.spells.iter().any(|wall| {
                    if wall.spell != Spell::Art(Wall) || wall.phase() < 0. || wall.team == f.team {
                        return false;
                    }
                    let n = (wall.to - wall.from).unit();
                    let d = (f.to - f.from).dot(n);
                    if d >= 0. {
                        return false;
                    }
                    let s = (wall.to - f.from).dot(n) / d;
                    s >= 0.
                        && s <= (f.age / 0.19).min(1.)
                        && (mix(f.from, f.to, s) - wall.to).len() <= wall.spell.radius()
                })
            {
                f.age = f.spell.lifetime();
                f.pulses = 1;
            }
            self.spells[i] = f;
            while self.spells[i].due() {
                let pulse = self.spells[i];
                self.spells[i].pulses += 1;
                self.pulse(pulse);
                if pulse.spell == Spell::Art(Twins)
                    && pulse.pulses == 0
                    && let Some(owner) = pulse.owner
                    && let Some(first) = pulse.target
                    && let Some(next) = self.nearby(owner, pulse.to, 132., &[first])
                {
                    self.spells[i].from = pulse.to;
                    self.spells[i].target = Some(next);
                    self.spells[i].to = self.position(next).unwrap();
                }
            }
        }
        self.spells.retain(|f| f.age < f.spell.lifetime());
    }
}
