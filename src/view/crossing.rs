use super::*;
use riftwatch::battle::{
    Battle, CORES, FOUNTAIN_RADIUS, GATES, Lane, MATCH_SECONDS, Result, Slot, Style, TOWER_RANGE,
    Target,
};

fn camera(x: f32, y: f32) -> Camera3D {
    Camera3D {
        position: Vector3 {
            x,
            y: 29.,
            z: y + 29.,
        },
        target: Vector3 { x, y: -0.33, z: y },
        up: Vector3 {
            x: 0.,
            y: 1.,
            z: 0.,
        },
        fovy: 26.5,
        projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
    }
}

fn visible(p: Point, camera: Camera3D) -> bool {
    (p.0 - camera.target.x).abs() < 21. && (p.1 - camera.target.z).abs() < 26.
}
fn ellipse(p: Vector2, w: f32, c: Color) {
    unsafe {
        r::DrawEllipseLinesV(p, w, w * 0.711, c);
    }
}
fn structures(b: &Battle, team: Team) -> impl Iterator<Item = (Point, f32, f32, bool)> + '_ {
    let i = team as usize;
    Lane::ALL
        .into_iter()
        .map(move |lane| {
            (
                Battle::gate(team, lane),
                b.gates[i][lane as usize],
                GATES,
                true,
            )
        })
        .chain([(Battle::core(team), b.cores[i], CORES, false)])
}
fn bar(p: Vector2, w: i32, h: i32, ratio: f32, c: Color) {
    let x = p.x.round() as i32 - w / 2;
    let y = p.y.round() as i32;
    fill(x - 1, y - 1, w + 2, h + 2, alpha(INK, 238));
    fill(x, y, w, h, alpha(INK, 150));
    let health = (w as f32 * ratio.clamp(0., 1.)).round() as i32;
    fill(x, y, health, h, c);
    fill(x, y, health, 1, alpha(WHITE, 154));
    for i in 1..5 {
        fill(x + w * i / 5, y, 1, h, alpha(INK, 112));
    }
}
fn path(camera: Camera3D, from: Point, to: Point, half_width: f32, c: Color) {
    let axis = (to - from).unit();
    let normal = Point(-axis.1, axis.0) * half_width;
    let [a, b, d, e] =
        [from + normal, to + normal, to - normal, from - normal].map(|p| project(camera, p, 0.));
    let p = project(camera, from, 0.);
    let q = project(camera, to, 0.);
    let end = to - axis * 0.83;
    unsafe {
        r::DrawTriangle(a, b, d, alpha(c, 60));
        r::DrawTriangle(a, d, e, alpha(c, 60));
    }
    for (u, v) in [(a, b), (e, d)] {
        line(u, v, 1.6, alpha(c, 225));
    }
    line(p, q, 4.2, alpha(INK, 125));
    line(p, q, 2.3, c);
    for side in [-1., 1.] {
        let wing = project(camera, end + normal.unit() * (0.6 * side), 0.);
        line(wing, q, 3., PEARL);
    }
}

impl View {
    pub(super) fn battle(&self, game: &Game) {
        let camera = camera(game.camera_x, game.camera_y);
        let battle = &game.battle;
        let player = battle.fighters[0];
        unsafe {
            r::BeginMode3D(camera);
        }
        self.light.update_water(battle.time);
        let half_width = camera.fovy * WIDTH as f32 / (2. * HEIGHT as f32);
        for lane in Lane::ALL {
            let offset = lane.y();
            for (index, bounds) in self.segments.iter().enumerate() {
                if bounds.max.x < game.camera_x - half_width
                    || bounds.min.x > game.camera_x + half_width
                {
                    continue;
                }
                // The far shore is the only mesh extending past the twelve-unit river split.
                let shore = bounds.min.z < -20.;
                if shore && lane == Lane::Middle {
                    continue;
                }
                let mirror = shore && lane == Lane::Bottom;
                let (min, max) = if mirror {
                    (-bounds.max.z, -bounds.min.z)
                } else {
                    (bounds.min.z, bounds.max.z)
                };
                if max + offset < game.camera_y - 20. || min + offset > game.camera_y + 26. {
                    continue;
                }
                unsafe {
                    let mesh = *self.crossing.meshes.add(index);
                    let material = *self
                        .crossing
                        .materials
                        .add(*self.crossing.meshMaterial.add(index) as usize);
                    let mut matrix = self.crossing.transform;
                    matrix.m14 = offset;
                    if mirror {
                        matrix.m10 = -1.;
                        matrix.m0 = -1.;
                    }
                    r::DrawMesh(mesh, material, matrix);
                }
            }
        }
        for team in Team::BOTH {
            let spring = Battle::fountain(team);
            if visible(spring, camera) {
                draw_model(
                    self.fountain,
                    spring,
                    0.,
                    0.,
                    1.,
                    if team == Team::Blue {
                        WHITE
                    } else {
                        rgb(255, 140, 108)
                    },
                );
            }
        }
        unsafe {
            r::EndMode3D();
        }
        for team in Team::BOTH {
            let tint = team_color(team);
            let spring = Battle::fountain(team);
            if visible(spring, camera) {
                let p = project(camera, spring, 0.25);
                let radius = FOUNTAIN_RADIUS * HEIGHT as f32 / camera.fovy;
                ellipse(p, radius, alpha(tint, 218));
                glow(p, radius, alpha(tint, 115));
                for k in 0..17 {
                    let phase = k as f32 * 2.39;
                    let h = (battle.time * 0.51 + phase).fract();
                    let pos = v(
                        p.x + radius * 0.72 * phase.cos(),
                        p.y + radius * 0.38 * phase.sin() - h * 56.,
                    );
                    glow(pos, 6., alpha(tint, 145));
                    disk(pos.x, pos.y, 1.45, alpha(PEARL, (245. * (1. - h)) as u8));
                }
                self.text(
                    self.tr("泉水", "Spring"),
                    p.x as i32,
                    p.y as i32 + 62,
                    16,
                    WHITE,
                );
            }
            for (at, hp, _, tower) in structures(battle, team) {
                if (at.0 - game.camera_x).abs() > 28. || (at.1 - game.camera_y).abs() > 28. {
                    continue;
                }
                let p = project(camera, at, 0.);
                if hp <= 0. {
                    ellipse(p, 23., alpha(INK, 136));
                    continue;
                }
                if tower {
                    ellipse(
                        p,
                        TOWER_RANGE * HEIGHT as f32 / camera.fovy,
                        alpha(tint, 162),
                    );
                } else {
                    glow(p, 64., alpha(tint, 120));
                }
                shadow(p, if tower { 32. } else { 47. });
            }
        }
        for minion in &battle.minions {
            if visible(minion.pos, camera) {
                shadow(project(camera, minion.pos, 0.), 12.);
            }
        }
        for (id, fighter) in battle.fighters.iter().enumerate() {
            if fighter.hp <= 0. || !visible(fighter.pos, camera) {
                continue;
            }
            let p = project(camera, fighter.pos, 0.);
            shadow(p, 25.);
            let tint = team_color(fighter.team);
            ellipse(p, 19., alpha(tint, 215));
            if id == 0 {
                ellipse(p, 23., CYAN);
                ellipse(p, 24., WHITE);
                glow(p, 28., alpha(CYAN, 102));
            }
        }
        if let Some(cast) = game.aiming {
            let skill = player.hero.skill(cast.slot);
            let p = project(camera, player.pos, 0.);
            if skill.style == Style::Lock {
                ellipse(p, skill.range * 480. / camera.fovy, PEARL);
                ellipse(p, skill.range * 480. / camera.fovy - 1., GOLD);
                if let Some(target) = cast.target.and_then(|t| battle.target_position(t)) {
                    let q = project(camera, target, 0.);
                    line(p, q, 5., alpha(INK, 149));
                    line(p, q, 2., GOLD);
                    ellipse(q, 28., GOLD);
                    ellipse(q, 29., GOLD);
                }
            } else {
                path(
                    camera,
                    player.pos,
                    battle.endpoint(cast.direction, skill),
                    skill.width,
                    CYAN,
                );
            }
        }

        unsafe {
            r::BeginMode3D(camera);
        }
        for team in Team::BOTH {
            let tint = if team == Team::Blue {
                rgb(164, 237, 255)
            } else {
                rgb(255, 145, 122)
            };
            for (at, hp, _, tower) in structures(battle, team) {
                let (size, spin) = if tower {
                    (1.16, 0.)
                } else {
                    (1.64, battle.time * 9.)
                };
                if hp <= 0. || !visible(at, camera) {
                    continue;
                }
                // Fade the spire when it would hide a hero.
                let blocked = battle.fighters.iter().any(|f| {
                    f.hp > 0.
                        && (f.pos.0 - at.0).abs() < 1.35 * size
                        && f.pos.1 <= at.1 + 0.45
                        && f.pos.1 > at.1 - 4. * size
                });
                if blocked {
                    unsafe {
                        r::rlDisableDepthMask();
                    }
                    draw_model(self.spire, at, 0., spin, size, alpha(tint, 85));
                    unsafe {
                        r::rlEnableDepthMask();
                    }
                } else {
                    draw_model(self.spire, at, 0., spin, size, tint);
                }
            }
        }
        for minion in &battle.minions {
            if !visible(minion.pos, camera) {
                continue;
            }
            let bob = 0.06 * (battle.time * 10. + minion.pos.0).sin();
            draw_model(
                self.sentry,
                minion.pos,
                bob,
                90. - minion.facing.1.atan2(minion.facing.0).to_degrees(),
                0.88,
                team_color(minion.team),
            );
        }
        for (id, fighter) in battle.fighters.iter().enumerate() {
            if fighter.hp <= 0. || !visible(fighter.pos, camera) {
                continue;
            }
            let mut facing = fighter.facing;
            let pose = if fighter.strike > 0. {
                facing = fighter.cast_facing;
                49. + 12. * (1. - fighter.strike / 0.36)
            } else if fighter.moving {
                32. + fighter.stride * 16.
            } else {
                1. + (battle.time * 24. + id as f32 * 7.).rem_euclid(30.)
            };
            if id == 0
                && let Some(cast) = game.aiming
            {
                facing = cast.direction;
            }
            let angle = 90. - facing.1.atan2(facing.0).to_degrees();
            let tint = if fighter.team == Team::Blue {
                WHITE
            } else {
                rgb(255, 202, 192)
            };
            self.heroes[fighter.hero as usize].draw(fighter.pos, angle, 2.35, pose, tint);
        }
        unsafe {
            r::EndMode3D();
        }
        for trace in &battle.traces {
            if !visible(trace.from, camera) && !visible(trace.to, camera) {
                continue;
            }
            let tint = team_color(trace.team);
            let a = project(camera, trace.from, 1.44);
            let b = project(camera, trace.to, 0.8);
            let opacity = (trace.remaining * 1180.).min(244.) as u8;
            let base = if trace.heavy { 5.5 } else { 1.9 };
            line(a, b, base * 2.4, alpha(tint, opacity / 3));
            line(a, b, base, alpha(tint, opacity));
            line(a, b, base * 0.39, alpha(WHITE, opacity));
            glow(b, base * 4., alpha(tint, opacity));
            for i in 0..6 {
                let phase = i as f32 * 2.4;
                let length = (1. - opacity as f32 / 255.) * base * 5.;
                let ray = v(b.x + length * phase.cos(), b.y + length * phase.sin());
                disk(ray.x, ray.y, 1.36, alpha(PEARL, opacity));
            }
        }
        for team in Team::BOTH {
            for (pos, hp, max, tower) in structures(battle, team) {
                let height = if tower { 4.95 } else { 7. };
                if hp <= 0. || !visible(pos, camera) {
                    continue;
                }
                let top = project(camera, pos, height);
                let hidden = battle.fighters.iter().any(|f| {
                    let actor = project(camera, f.pos, 2.2);
                    f.hp > 0. && (actor.x - top.x).abs() < 48. && (actor.y - top.y).abs() < 50.
                });
                glow(top, 27., alpha(team_color(team), 127));
                if !hidden {
                    bar(v(top.x, top.y - 13.), 67, 6, hp / max, team_color(team));
                }
            }
        }
        for minion in &battle.minions {
            if minion.hp < 36. && visible(minion.pos, camera) {
                let p = project(camera, minion.pos, 1.7);
                bar(p, 18, 2, minion.hp / 36., team_color(minion.team));
            }
        }
        for (id, fighter) in battle.fighters.iter().enumerate() {
            if fighter.hp <= 0. || !visible(fighter.pos, camera) {
                continue;
            }
            let p = project(camera, fighter.pos, 4.72);
            let tint = if id == 0 {
                rgb(104, 249, 121)
            } else {
                team_color(fighter.team)
            };
            bar(
                v(p.x, p.y - 5.),
                48,
                5,
                fighter.hp / fighter.hero.health(),
                tint,
            );
            let name = self.hero_name(fighter.hero);
            self.text(name, p.x as i32 + 1, p.y as i32 - 14, 15, INK);
            self.text(name, p.x as i32, p.y as i32 - 15, 15, WHITE);
        }
        if let Some(target) = game.aiming.and_then(|cast| cast.target)
            && let Some(pos) = battle.target_position(target)
        {
            let center = project(camera, pos, 1.8);
            let size = if matches!(target, Target::Minion(_)) {
                22.
            } else {
                33.
            };
            let radius = size + (battle.time * 9.).sin() * 1.8;
            for i in 0..4 {
                let a = 25. + 90. * i as f32;
                unsafe {
                    r::DrawRing(center, radius - 2.7, radius, a, a + 40., 12, GOLD);
                }
            }
        }
        self.hud(game);
    }

    fn hud(&self, game: &Game) {
        let b = &game.battle;
        let hero = b.fighters[0];
        fade(0, 79, alpha(INK, 205), alpha(INK, 0));
        fade(382, 98, alpha(INK, 0), alpha(INK, 231));
        fill(224, 0, 192, 38, alpha(INK, 205));
        fill(224, 37, 192, 1, alpha(GOLD, 155));
        self.text(&b.score[0].to_string(), 250, 19, 23, CYAN);
        self.text(&b.score[1].to_string(), 390, 19, 23, RED);
        let seconds = (MATCH_SECONDS - b.time).max(0.).ceil() as u32;
        self.text(
            &format!("{:02}:{:02}", seconds / 60, seconds % 60),
            320,
            19,
            22,
            WHITE,
        );
        self.text("START", 580, 22, 14, WHITE);
        for i in [0, 5] {
            fill(609 + i, 16, 3, 12, WHITE);
        }
        self.map(b);
        let road = match Lane::nearest(hero.pos) {
            Lane::Top => self.tr("上路", "Top"),
            Lane::Middle => self.tr("中路", "Mid"),
            Lane::Bottom => self.tr("下路", "Bot"),
        };
        let region = if (hero.pos - Battle::fountain(hero.team)).len() <= FOUNTAIN_RADIUS {
            self.tr("泉水", "Spring")
        } else {
            road
        };
        fill(75, 103, 49, 19, alpha(INK, 208));
        self.text(region, 99, 112, 14, PEARL);

        disk(43., 436., 31., INK);
        self.portrait(hero.hero, 43., 436., 28.);
        ring(v(43., 436.), 30., 1.5, GOLD);
        self.text(self.hero_name(hero.hero), 104, 423, 21, PEARL);
        bar(
            v(133., 441.),
            106,
            7,
            hero.hp / hero.hero.health(),
            rgb(104, 239, 141),
        );
        self.text(
            &format!("{} / {}", hero.hp.ceil(), hero.hero.health()),
            116,
            460,
            13,
            WHITE,
        );
        for (index, (slot, key)) in Slot::ALL
            .into_iter()
            .zip(["R1", "L1", "L2", "R2"])
            .enumerate()
        {
            let x = 376. + index as f32 * 73.;
            let active = game.aiming.is_some_and(|cast| cast.slot == slot);
            self.skill(
                index,
                x,
                430.,
                if active { 29. } else { 25. },
                hero.cooldown[index],
                active,
            );
            fill(x as i32 - 15, 454, 30, 19, if active { GOLD } else { INK });
            self.text(key, x as i32, 463, 15, if active { INK } else { WHITE });
        }
        if let Some(cast) = game.aiming {
            let skill = hero.hero.skill(cast.slot);
            let label = if skill.style == Style::Lock {
                match cast.target {
                    Some(Target::Hero(_)) => self.tr("锁定英雄", "Hero locked"),
                    Some(Target::Minion(_)) => self.tr("锁定小兵", "Sentry locked"),
                    Some(_) => self.tr("锁定建筑", "Tower locked"),
                    None => self.tr("右摇杆选敌", "Select target"),
                }
            } else {
                self.tr("松开施放", "Release to cast")
            };
            self.text(label, 266, 425, 17, GOLD);
            self.text("B", 240, 452, 15, GOLD);
            self.text(self.tr("取消", "Cancel"), 276, 452, 15, WHITE);
        } else if let Some((message, _)) = game.notice {
            let text = if message == "Skill recharging" {
                self.tr("技能冷却中", message)
            } else {
                self.tr("未选中目标", message)
            };
            self.text(text, 262, 438, 16, GOLD);
        } else if b.time < 7. {
            self.text(
                self.tr("推掉一路塔", "Break one tower"),
                263,
                425,
                16,
                PEARL,
            );
            self.text(
                self.tr("摧毁敌方核心", "Break the core"),
                263,
                449,
                16,
                GOLD,
            );
        }
        if hero.hp <= 0. && game.screen == Screen::Battle {
            fill(207, 92, 226, 38, alpha(INK, 217));
            self.text(self.tr("复活倒计时", "Respawn in"), 296, 111, 18, PEARL);
            self.text(&format!("{}s", hero.respawn.ceil()), 383, 111, 18, GOLD);
        }
        match game.screen {
            Screen::Result => {
                let label = match b.outcome {
                    Some(Result::Win) => self.tr("胜利", "Victory"),
                    Some(Result::Loss) => self.tr("失败", "Defeat"),
                    _ => self.tr("平局", "Draw"),
                };
                self.dialog(label, self.tr("再来一局", "Again"), self.tr("主页", "Home"));
            }
            Screen::Paused => self.dialog(
                self.tr("暂停", "Paused"),
                self.tr("继续", "Resume"),
                self.tr("选英雄", "Draft"),
            ),
            _ => {}
        }
    }

    fn dialog(&self, title: &str, confirm: &str, back: &str) {
        fill(0, 0, 640, 480, alpha(INK, 180));
        fill(128, 157, 384, 159, alpha(INK, 221));
        for y in [157, 316] {
            fill(128, y, 384, 1, GOLD);
        }
        self.text(title, 320, 211, 41, PEARL);
        self.prompt("A", confirm, 211, 273);
        self.prompt("B", back, 352, 273);
    }
    fn map(&self, b: &Battle) {
        let dot = |pos: Point| v(91. + 1.48 * pos.0, 54. + 1.47 * pos.1);
        fill(7, 6, 168, 96, alpha(INK, 205));
        for lane in Lane::ALL {
            for points in lane.route(Team::Blue).windows(2) {
                line(dot(points[0]), dot(points[1]), 3., rgb(111, 135, 141));
            }
        }
        for x in [-17., 0., 17.] {
            line(
                dot(Point(x, Lane::Top.y())),
                dot(Point(x, Lane::Bottom.y())),
                1.4,
                rgb(96, 112, 126),
            );
        }
        for team in Team::BOTH {
            let c = team_color(team);
            let f = dot(Battle::fountain(team));
            ring(f, 4., 1.6, c);
            for (pos, hp, _, tower) in structures(b, team) {
                let p = dot(pos);
                if tower {
                    fill(p.x as i32 - 3, p.y as i32 - 3, 7, 7, INK);
                    if hp > 0. {
                        fill(p.x as i32 - 2, p.y as i32 - 2, 5, 5, c);
                    }
                } else {
                    disk(p.x, p.y, 5., c);
                    if !b.open(team) {
                        ring(p, 7.2, 1.2, PEARL);
                    }
                }
            }
        }
        for m in &b.minions {
            let p = dot(m.pos);
            disk(p.x, p.y, 1.5, team_color(m.team));
        }
        for (i, f) in b.fighters.iter().enumerate().rev() {
            if f.hp <= 0. {
                continue;
            }
            let p = dot(f.pos);
            disk(p.x, p.y, 4.4, INK);
            disk(
                p.x,
                p.y,
                3.4,
                if i == 0 { WHITE } else { team_color(f.team) },
            );
            if i == 0 {
                ring(p, 6., 1.2, GOLD);
            }
        }
    }
}
