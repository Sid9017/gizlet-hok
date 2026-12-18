//! Three mirrored waves and role-based bots share the same objective gates.
use super::*;
use terrain::{PER_LANE, SOLDIER, along_lane, navigate, route};

impl Match {
    // Each lane is stored from outside to inside, with one pair per tier.
    pub fn exposed(&self, i: usize) -> bool {
        let outer = i / PER_LANE * PER_LANE + side(i);
        self.tower[i] > 0. && (outer..i).step_by(2).all(|k| self.tower[k] <= 0.)
    }
    pub fn breached(&self, team: usize, lane: usize) -> bool {
        let start = lane * PER_LANE + team;
        (start..start + PER_LANE)
            .step_by(2)
            .all(|i| self.tower[i] <= 0.)
    }
    pub fn vulnerable(&self, team: usize) -> bool {
        (0..3).any(|lane| self.breached(team, lane))
    }
    pub(super) fn siege_scale(&self, team: usize, p: P) -> f32 {
        // Ramp up siege damage as the first outer towers fall.
        let pressure = 1. + ((self.time - 100.) / 170.).clamp(0., 1.) * 2.;
        if self
            .army
            .iter()
            .any(|m| m.team == team && m.hp > 0. && (m.pos - p).len() <= 165.)
        {
            pressure
        } else if p == map().core[1 - team] {
            0.82
        } else {
            0.22
        }
    }
    pub(super) fn structure_at(&self, team: usize, p: P, range: f32) -> Option<Target> {
        if self.vulnerable(team) && (map().core[team] - p).len() <= range {
            return Some(Target::Core(team));
        }
        (team..TOWERS)
            .step_by(2)
            .filter(|&i| self.exposed(i) && (map().towers[i] - p).len() <= range)
            .min_by_key(|&i| (map().towers[i] - p).len() as i32)
            .map(Target::Tower)
    }
    pub(super) fn spawn(&mut self) {
        for team in 0..2 {
            for lane in 0..3 {
                let path = route(lane, team);
                let dir = (path[1] - path[0]).unit();
                let breached = self.breached(1 - team, lane);
                for j in 0..3 {
                    let vanguard = breached && j == 2;
                    self.serial += 1;
                    self.army.push(Footman {
                        serial: self.serial,
                        team,
                        lane,
                        waypoint: 1,
                        pos: path[0] + dir * (65. + j as f32 * 24.),
                        velocity: P::default(),
                        vanguard,
                        hp: if vanguard { VANGUARD_HP } else { SOLDIER_HP },
                        shield: if self.escort[team] { 34. } else { 0. },
                        next: 0.15,
                    });
                }
            }
            self.escort[team] = false;
        }
    }
    fn foot_target(&self, team: usize, p: P, reach: f32) -> Option<Target> {
        self.army
            .iter()
            .filter(|m| m.team != team && m.hp > 0. && (m.pos - p).len() <= reach)
            .min_by_key(|m| (m.pos - p).len() as i32)
            .map(|m| Target::Soldier(m.serial))
    }
    fn fighter_at(&self, team: usize, p: P, reach: f32) -> Option<Target> {
        (1 - team..COUNT)
            .step_by(2)
            .filter(|&i| self.units[i].hp > 0. && (self.units[i].pos - p).len() <= reach)
            .min_by_key(|&i| (self.units[i].pos - p).len() as i32)
            .map(Target::Hero)
    }
    pub(super) fn update_army(&mut self, dt: f32) {
        for i in 0..self.army.len() {
            let m = &mut self.army[i];
            let team = m.team;
            let lane = m.lane;
            let p = m.pos;
            m.velocity = P::default();
            m.next -= dt;
            if m.hp <= 0. {
                continue;
            }
            let target = self
                .foot_target(team, p, 68.)
                .or_else(|| self.structure_at(1 - team, p, 106.))
                .or_else(|| self.fighter_at(team, p, 62.));
            if let Some(t) = target {
                if self.army[i].next <= 0. {
                    self.army[i].next = 1.12;
                    self.fire(Source::Troop, p, t, team, None, self.army[i].damage());
                }
            } else {
                let m = &mut self.army[i];
                let road = route(lane, team);
                if (p - road[m.waypoint]).len() < 1. && m.waypoint < 8 {
                    m.waypoint += 1;
                }
                let d = road[m.waypoint] - p;
                let shift = d.unit() * (dt * 90.).min(d.len());
                m.pos = motion(p, shift, if m.vanguard { 20. } else { SOLDIER }, false);
                m.velocity = m.pos - p;
            }
        }
        for (i, &p) in map().towers.iter().enumerate() {
            self.tower_cd[i] -= dt;
            if self.tower[i] <= 0. || self.tower_cd[i] > 0. {
                continue;
            }
            let team = side(i);
            if let Some(t) = self
                .foot_target(team, p, 162.)
                .or_else(|| self.fighter_at(team, p, 162.))
            {
                self.tower_cd[i] = 0.92;
                self.fire(
                    Source::Tower,
                    p,
                    t,
                    team,
                    None,
                    if matches!(t, Target::Soldier(_)) {
                        22.
                    } else {
                        26.
                    },
                );
            }
        }
    }
    pub(super) fn update_camps(&mut self, dt: f32) {
        for i in 0..CAMPS {
            let mut c = self.camps[i];
            let home = map().camps[i];
            if c.hp <= 0. {
                c.respawn -= dt;
                self.camps[i] = if c.respawn <= 0. { Camp::new(i) } else { c };
                continue;
            }
            let Some(id) = c.target else {
                continue;
            };
            let enemy = self.units[id];
            if enemy.hp <= 0. || (enemy.pos - home).len() > 264. || (c.pos - home).len() > 173. {
                self.camps[i] = Camp::new(i);
                continue;
            }
            let lure = (0..COUNT)
                .filter_map(|n| {
                    let u = self.units[n];
                    u.anchor.filter(|&p| {
                        u.hp > 0. && u.hero == 8 && c.kind < 2 && (p - c.pos).len() < 143.
                    })
                })
                .next();
            let d = lure.unwrap_or(enemy.pos) - c.pos;
            c.next -= dt;
            if c.warning > 0. {
                c.warning -= dt;
                if c.warning <= 0. {
                    let origin = c.pos;
                    let length = [54., 119., 0.][c.kind];
                    c.pos = motion(origin, c.face * length, 17., false);
                    for j in 0..COUNT {
                        let v = self.units[j];
                        if v.hp <= 0. {
                            continue;
                        }
                        if along(origin, c.pos, v.pos) < [46., 43., 137.][c.kind] {
                            let axis = (v.pos - origin).unit();
                            let fx = Fx::new(Spell::Bolt(Source::Troop), c.pos, v.pos, 2);
                            if self.hurt(j, [9., 18., 23.][c.kind], fx, c.kind > 0, axis)
                                && c.kind == 2
                            {
                                self.units[j].pos = motion(v.pos, axis * 61., HERO, true);
                            }
                        }
                    }
                    c.next = 1.48;
                }
            } else {
                c.face = d.unit();
                if d.len() > [66., 108., 122.][c.kind] {
                    c.pos = motion(c.pos, c.face * (67. * dt), 17., true);
                } else if c.next <= 0. {
                    c.warning = [0.24, 0.62, 0.82][c.kind];
                }
            }
            self.camps[i] = c;
        }
    }

    // When a lane is pushing deep, escort its leading soldier. Once a
    // gate falls the advance runs through that entrance, not a guarded one.
    fn rally(&self, team: usize) -> Option<(usize, P)> {
        let enemy = 1 - team;
        (0..3)
            .filter_map(|lane| {
                let start = lane * PER_LANE + enemy;
                let tower = (start..start + PER_LANE)
                    .step_by(2)
                    .find(|&i| self.exposed(i));
                let objective = tower.map_or(map().core[enemy], |i| map().towers[i]);
                let front = self
                    .army
                    .iter()
                    .filter(|m| m.team == team && m.lane == lane && m.hp > 0.)
                    .min_by_key(|m| (objective - m.pos).len() as i32)?;
                let gap = (front.pos - objective).len();
                let tier = tower.map_or(3, |i| (i - start) / 2);
                if gap > 980. || tier == 0 {
                    return None;
                }
                Some((lane, front.pos, tier, gap))
            })
            .min_by_key(|&(_, _, tier, gap)| (3 - tier) * 550 + gap as usize)
            .map(|(lane, p, _, _)| (lane, p))
    }
    // Decide a destination at most six times per second. Collision and the
    // displayed movement stay continuous between decisions.
    fn objective(&self, id: usize) -> P {
        let u = self.units[id];
        let p = u.pos;
        let team = side(id);
        let enemy = 1 - team;
        if u.recall {
            return map().well[team];
        }
        let mut lane = u.lane();
        if let Some(t) = self.structure_at(enemy, p, 215.)
            && let Some(target) = self.position(t)
            && self.siege_scale(team, target) >= 1.
        {
            // Move up with the wave, stopping just outside the building.
            return if (target - p).len() <= u.range() - 2. {
                p
            } else {
                target + (p - target).unit() * 84.
            };
        }
        let cycle = self.time % 64.;
        let mut camp = None;
        if matches!(u.hero, 8 | 9) {
            lane = if ((self.time / 32.) as usize + team).is_multiple_of(2) {
                0
            } else {
                2
            };
            // A circuit starts at the friendly small den and heads to the
            // neighbouring stag. Alternate banks, then contest the shared pool.
            let bank = if lane == 0 { 0 } else { 1 };
            if (23. ..41.).contains(&cycle) && self.camps[8].hp > 0. {
                camp = Some(8);
            } else if cycle < 21. || cycle >= 49. {
                camp = [4 * team + bank, 4 * team + bank + 2]
                    .into_iter()
                    .find(|&n| self.camps[n].hp > 0.);
            }
        } else if matches!(u.hero, 2 | 7) && (26. ..39.).contains(&cycle) && self.camps[8].hp > 0. {
            camp = Some(8);
        } else if matches!(u.hero, 0 | 3) && (35. ..51.).contains(&cycle) {
            lane = if ((self.time / 64.) as usize).is_multiple_of(2) {
                2
            } else {
                0
            };
        }
        if let Some(f) = self.spells.iter().find(|f| {
            f.team != team
                && f.phase() < 0.
                && f.power > 0.
                && (p - f.to).len() < f.spell.radius()
                && matches!(f.spell.spec().shape, Shape::Ground)
        }) {
            let away = if (p - f.to).len() < 1. {
                normal(u.face)
            } else {
                (p - f.to).unit()
            };
            return motion(p, away * (f.spell.radius() + 31.), HERO, true);
        }
        let free = self.vulnerable(enemy);
        if free && (p - map().core[enemy]).len() < 575. {
            if (map().core[enemy] - p).len() < u.range() * 0.87 {
                return p;
            }
            return map().core[enemy];
        }
        // Roamers reinforce the wave first. The tank joins later to absorb
        // shots on the ramp. Defenders return on the closest safe path.
        if self.time > 110. {
            if self.vulnerable(team)
                && self.fighter_at(team, map().core[team], 500.).is_some()
                && matches!(u.hero, 1 | 4 | 0 | 3)
                && (p - map().core[team]).len() > 340.
            {
                return map().core[team];
            }
            if (free || self.time > 220. || matches!(u.hero, 2 | 7 | 8 | 9))
                && let Some((chosen, lead)) = self.rally(team)
            {
                lane = chosen;
                camp = None;
                if (lead - p).len() > 205. && self.closest(id, false, 140., None).is_none() {
                    return lead;
                }
            }
        }
        if let Some(i) = camp {
            let dest = self.camps[i].pos;
            if (p - dest).len() <= u.range() * 0.82 {
                return p;
            }
            return dest;
        }
        if let Some(t) = self.closest(id, false, 210., None) {
            let dest = self.position(t).unwrap();
            let desired = u.range() * 0.78;
            let dir = (dest - p).unit();
            if (dest - p).len() > desired {
                return dest - dir * desired;
            }
            return motion(
                p,
                normal(dir) * (23. * (self.time + id as f32).sin()),
                HERO,
                true,
            );
        }
        if let Some(t) = self.structure_at(enemy, p, u.range().min(156.)) {
            let base = self.position(t).unwrap();
            if self.siege_scale(team, base) < 1. && matches!(t, Target::Tower(_)) {
                return motion(p, (p - base).unit() * 48., HERO, true);
            }
            return p;
        }
        if let Some(t) = self.foot_target(team, p, u.range() * 0.78) {
            let dest = self.position(t).unwrap();
            return motion(
                p,
                normal((dest - p).unit()) * ((id as f32 - 4.5) * 3.),
                HERO,
                true,
            );
        }
        let objective = along_lane(lane, team, p, 133.);
        if (objective - p).len() < 3.
            && !self.vulnerable(enemy)
            && let Some(i) = (enemy..TOWERS).step_by(2).find(|&i| self.exposed(i))
        {
            return along_lane(i / PER_LANE, team, map().towers[i], 0.);
        }
        objective
    }
    pub(super) fn bot(&mut self, id: usize, dt: f32) {
        let team = side(id);
        let u = self.units[id];
        let retreat = u.hp < 51. || u.recall && u.hp < PLAYER_HP * 0.92;
        if u.think <= 0. || (u.pos - u.via).len() < 1. && u.walking || u.recall != retreat {
            self.units[id].recall = retreat;
            let destination = self.objective(id);
            self.units[id].via = navigate(u.pos, destination);
            self.units[id].think = 0.16;
        }
        let delta = self.units[id].via - u.pos;
        let speed = self.walk_speed(id, delta, if retreat { 151. } else { 115. });
        let mut dir = delta.unit() * ((delta.len() / 10.).min(1.));
        for (j, v) in self.units.iter().enumerate() {
            if j != id && v.hp > 0. {
                let d = u.pos - v.pos;
                if d.len() < 46. {
                    dir = dir + d.unit() * (1. - d.len() / 46.) * 0.93;
                }
            }
        }
        self.units[id].walk(dir, speed, dt);
        if retreat {
            return;
        }
        let u = self.units[id];
        let neutral = matches!(u.hero, 8 | 9)
            || matches!(u.hero, 2 | 7) && (map().camps[8] - u.pos).len() < 193.;
        if u.basic <= 0.
            && let Some(target) = self.strike_target(id, u.range(), neutral)
        {
            self.basic(id, Some(target));
        }
        if u.recovery > 0. {
            return;
        }
        self.units[id].recovery = 0.17;
        let target = self.strike_target(id, 247., neutral);
        let friend = (team..COUNT)
            .step_by(2)
            .filter(|&i| {
                i != id && self.units[i].hp > 0. && (self.units[i].pos - u.pos).len() < 223.
            })
            .min_by_key(|&i| self.units[i].hp as i32);
        for k in 0..4 {
            let slot = (u.next_skill + k) % 4;
            if !u.ready(slot) {
                continue;
            }
            let spec = u.kit()[slot];
            let focus = if spec.shape == Shape::Friend {
                let Some(j) = friend else {
                    continue;
                };
                if self.units[j].hp > 153.
                    && matches!(spec.spell, Spell::Art(Art::Cocoon | Art::Cleanse))
                {
                    continue;
                }
                if target.is_none() && self.units[j].hp > 204. {
                    continue;
                }
                Some(Target::Hero(j))
            } else if spec.spell == Spell::Ward {
                if !(team..COUNT).step_by(2).any(|j| {
                    self.units[j].hp > 0.
                        && self.units[j].hp < 225.
                        && (self.units[j].pos - u.pos).len() < 68.
                }) {
                    continue;
                }
                None
            } else {
                let Some(t) = target else {
                    continue;
                };
                let d = (self.position(t).unwrap() - u.pos).len();
                if matches!(spec.shape, Shape::Return | Shape::Swap) {
                    None
                } else if spec.shape == Shape::SelfCast {
                    if spec.spell == Spell::Art(Art::Taunt) && d > 115. {
                        continue;
                    }
                    None
                } else if d <= spec.reach {
                    Some(t)
                } else {
                    continue;
                }
            };
            let aim = self.aim_at(id, slot, focus, P::default());
            if self.cast(id, aim) {
                self.units[id].next_skill = (slot + 1) % 4;
                return;
            }
        }
    }
}
