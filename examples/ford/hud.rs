use super::{matchplay::*, render::*};
use r::Color;
use raylib_sys as r;
use std::ffi::CString;

const PAPER: Color = rgb(255, 245, 213);
const TEXT: Color = rgb(25, 25, 25);
const GREEN: Color = rgb(125, 241, 124);
use crate::{
    abilities::KITS,
    showcase::HEROES,
    terrain::{TOWERS, high_tower, map},
};

impl Renderer {
    pub(super) fn disc(&self, p: P, radius: f32, tint: Color) {
        unsafe {
            r::DrawCircleV(v(p), radius, tint);
        }
    }

    fn label(&self, name: &str, x: i32, y: i32, size: f32, tint: Color) {
        let font = if name.is_ascii() {
            self.numerals
        } else {
            self.text
        };
        let c = CString::new(name).unwrap();
        unsafe {
            let dim = r::MeasureTextEx(font, c.as_ptr(), size, 0.);
            let origin = P(
                (x as f32 - dim.x / 2.).round(),
                (y as f32 - dim.y / 2.).round(),
            );
            r::DrawTextEx(
                font,
                c.as_ptr(),
                v(origin + P(1., 1.)),
                size,
                0.,
                fade(INK, tint.a as f32 / 255.),
            );
            r::DrawTextEx(font, c.as_ptr(), v(origin), size, 0., tint);
        }
    }
    fn icon(&self, portrait: bool, i: usize, p: P, width: f32) {
        let tex = if portrait {
            self.portraits.texture
        } else {
            self.powers[i / 12]
        };
        let i = i % 12;
        let columns = 4;
        let cell = tex.width as f32 / columns as f32;
        let row = (i / columns) as f32;
        let x = (i % columns) as f32 * cell;
        let frame = if portrait {
            rect(x, (3. - row) * cell, cell, -cell)
        } else {
            rect(x, row * cell, cell, cell)
        };
        unsafe {
            r::DrawTexturePro(
                tex,
                frame,
                rect(p.0, p.1, width, width),
                v(P(width / 2., width / 2.)),
                0.,
                WHITE,
            );
        }
    }
    fn ink(&self, text: &str, x: i32, y: i32, size: f32) {
        let font = if text.is_ascii() {
            self.numerals
        } else {
            self.text
        };
        let c = CString::new(text).unwrap();
        unsafe {
            let dim = r::MeasureTextEx(font, c.as_ptr(), size, 0.);
            let at = P(
                (x as f32 - dim.x * 0.5).round(),
                (y as f32 - dim.y * 0.5).round(),
            );
            r::DrawTextEx(font, c.as_ptr(), v(at), size, 0., TEXT);
        }
    }
    fn radar(&self, g: &Match) {
        rounded(511., 348., 121., 122., fade(rgb(11, 37, 46), 0.83));
        let field = map();
        let pixel = |p: P| P(571.5, 409.) + p * (55. / field.bounds.0);
        line(
            pixel(P(-1., -0.855) * field.bounds.0),
            pixel(P(1., 0.855) * field.bounds.0),
            5.,
            fade(rgb(94, 214, 205), 0.58),
        );
        for path in field.roads {
            for edge in path.windows(2) {
                line(pixel(edge[0]), pixel(edge[1]), 3.4, fade(PAPER, 0.4));
            }
        }
        for t in 0..2 {
            self.disc(pixel(field.well[t]), 3.2, team(t));
            fill(pixel(field.core[t]) - P(3., 3.), 6., 6., team(t));
        }
        for (i, &p) in field.towers.iter().enumerate() {
            if g.tower[i] > 0. {
                self.disc(pixel(p), 2.6, team(side(i)));
            }
        }
        for (i, c) in g.camps.iter().enumerate() {
            let p = pixel(field.camps[i]);
            if c.hp > 0. {
                self.disc(
                    p,
                    if i == 8 { 3. } else { 1.8 },
                    if i == 8 { GOLD } else { PAPER },
                );
            } else {
                self.label(
                    &format!("{}", c.respawn.ceil()),
                    p.0 as i32,
                    p.1 as i32,
                    9.,
                    GOLD,
                );
            }
        }
        for m in &g.army {
            if m.vanguard {
                self.disc(pixel(m.pos), 2.7, GOLD);
            }
            self.disc(pixel(m.pos), 1., team(m.team));
        }
        for (i, u) in g.units.iter().enumerate().rev() {
            if u.hp <= 0. {
                continue;
            }
            let p = pixel(u.pos);
            self.disc(p, 4.1, INK);
            self.disc(p, 3., if i == 0 { GREEN } else { team(side(i)) });
            if i == 0 {
                self.disc(p, 1.6, WHITE);
            }
        }
    }
}

fn rounded(x: f32, y: f32, w: f32, h: f32, c: Color) {
    unsafe {
        r::DrawRectangleRounded(rect(x, y, w, h), (31. / w.min(h)).min(1.), 10, c);
    }
}
fn bar(p: P, width: f32, height: f32, ratio: f32, c: Color) {
    rounded(p.0 - 1., p.1 - 1., width + 2., height + 2., fade(INK, 0.76));

    let w = width * ratio.clamp(0., 1.);
    if w > 0. {
        rounded(p.0, p.1, w, height, c);
    }
}

pub fn draw(r: &Renderer, g: &Match, lens: &Lens, keyboard: bool) {
    if g.paused {
        tactical(r, g, keyboard);
        return;
    }
    let visible = |p: P| (-20. ..660.).contains(&p.0) && (5. ..550.).contains(&p.1);
    for i in 0..2 {
        let p = lens.at(map().core[i]);
        if visible(p) {
            r.label(
                if g.vulnerable(i) {
                    "水晶"
                } else {
                    "水晶保护中"
                },
                p.0 as i32,
                p.1 as i32 - 106,
                14.,
                WHITE,
            );
            bar(p - P(36., 94.), 72., 6., g.core[i] / CORE_HP, team(i));
        }
        let p = lens.at(map().well[i]);
        if visible(p) {
            r.label("星泉", p.0 as i32, p.1 as i32 + 55, 15., PAPER);
        }
    }
    for c in &g.camps {
        let p = lens.at(c.pos);
        if c.hp > 0. && visible(p) {
            let h = [42., 61., 58.][c.kind];
            bar(p - P(20., h), 40., 4., c.hp / c.max, GOLD);
            if c.warning > 0. {
                r.label("!", p.0 as i32, (p.1 - h - 10.) as i32, 20., GOLD);
            }
        }
    }
    for (i, place) in map().towers.iter().enumerate() {
        if g.tower[i] > 0. {
            let p = lens.at(*place);
            if p.1 > 116. && p.1 < 525. && visible(p) {
                let height = if high_tower(i) { 85. } else { 73. };
                let name = match (high_tower(i), g.exposed(i)) {
                    (true, false) => "高地塔保护中",
                    (true, true) => "高地塔",
                    (false, false) => "保护中",
                    _ => "",
                };
                if !name.is_empty() {
                    r.label(name, p.0 as i32, (p.1 - height - 14.) as i32, 13., GOLD);
                }
                bar(
                    p - P(26., height),
                    52.,
                    5.,
                    g.tower[i] / BASE_HP,
                    team(side(i)),
                );
            }
        }
    }
    for mob in &g.army {
        let p = lens.at(mob.pos);
        if !visible(p) {
            continue;
        }
        if mob.vanguard {
            r.label("超级兵", p.0 as i32, p.1 as i32 - 55, 12., GOLD);
            bar(
                p - P(16., 45.),
                32.,
                4.,
                mob.hp / mob.max_hp(),
                team(mob.team),
            );
            if mob.shield > 0. {
                bar(p - P(16., 39.), 32., 2., mob.shield / 34., GOLD);
            }
            continue;
        }
        if mob.shield > 0. {
            bar(p - P(8., 27.), 16., 2., mob.shield / 34., GOLD);
        }
        if g.units
            .iter()
            .any(|u| u.hp > 0. && (lens.at(u.pos) - p).len() < 32.)
        {
            continue;
        }
        if mob.hp < mob.max_hp() {
            bar(
                p - P(8., 24.),
                16.,
                2.,
                mob.hp / mob.max_hp(),
                team(mob.team),
            );
        }
    }
    let mut tags: Vec<P> = Vec::with_capacity(COUNT);
    for (i, u) in g.units.iter().enumerate().rev() {
        if u.hp <= 0. {
            continue;
        }
        let p = lens.at(u.pos);
        if !visible(p) {
            continue;
        }
        let c = if i == 0 { GREEN } else { team(side(i)) };
        let w = if i == 0 { 54. } else { 47. };
        let h = if i == 0 { 68. } else { 64. };
        let mut tag = P(p.0, (p.1 - h).max(52.));
        while tags
            .iter()
            .any(|q| (tag.0 - q.0).abs() < 54. && (tag.1 - q.1).abs() < 20.)
        {
            if tag.1 < 74. {
                tag.0 += if p.0 > 320. { -56. } else { 56. };
                tag.1 = (p.1 - h).max(52.);
            } else {
                tag.1 -= 21.;
            }
        }
        tags.push(tag);
        let start = tag - P(w / 2., 0.);
        bar(start, w, 5., u.hp / PLAYER_HP, c);
        if u.shield > 0. {
            bar(start + P(0., 6.), w, 2., u.shield / 100., GOLD);
        }
        for k in 1..4 {
            fill(start + P(w * k as f32 / 4., 0.), 1., 5., fade(INK, 0.42));
        }
        r.label(
            HEROES[u.hero].name,
            tag.0 as i32,
            (tag.1 - 8.) as i32,
            13.,
            if i == 0 { PAPER } else { WHITE },
        );
    }
    let mut labels: Vec<P> = Vec::new();
    for h in g.hits.iter().rev() {
        if h.value == 0 {
            continue;
        }
        let mut p = lens.at(h.at) + P(32., -60. - (0.55 - h.left) * 64.);
        if tags
            .iter()
            .any(|q| (p.0 - q.0).abs() < 39. && (p.1 - q.1).abs() < 21.)
        {
            p.0 += 22.;
        }
        while labels
            .iter()
            .any(|q| (p.0 - q.0).abs() < 24. && (p.1 - q.1).abs() < 15.)
            || tags
                .iter()
                .any(|q| (p.0 - q.0).abs() < 39. && (p.1 - q.1).abs() < 21.)
        {
            p.1 -= 15.;
        }
        if p.1 < 48. {
            continue;
        }
        labels.push(p);
        let value = if h.healed {
            format!("+{}", h.value)
        } else {
            h.value.to_string()
        };
        r.label(
            &value,
            p.0 as i32,
            p.1 as i32,
            if h.heavy { 20. } else { 16. },
            fade(if h.healed { GREEN } else { GOLD }, h.left * 4.),
        );
    }

    r.panel(237, 10, 166, 32);
    r.disc(P(259., 26.), 12., rgb(32, 138, 151));
    r.disc(P(381., 26.), 12., rgb(212, 83, 62));
    r.label(&g.score[0].to_string(), 259, 26, 16., WHITE);
    r.label(&g.score[1].to_string(), 381, 26, 16., WHITE);
    let secs = (TIME - g.time).max(0.).ceil() as u32;
    r.ink(&format!("{:02}:{:02}", secs / 60, secs % 60), 320, 26, 19.);
    if g.auto {
        r.panel(12, 12, 138, 27);
        r.ink("5v5", 41, 25, 16.);
        r.ink(
            if keyboard {
                "空格开局"
            } else {
                "确认开局"
            },
            101,
            25,
            15.,
        );
    } else {
        r.panel(12, 12, 98, 27);
        r.ink(
            if keyboard { "P   PAUSE" } else { "START   II" },
            61,
            25,
            14.,
        );
    }
    r.panel(527, 12, 101, 27);
    if g.auto {
        r.ink(if keyboard { "U" } else { "Y" }, 551, 25, 15.);
        r.ink("选英雄", 592, 25, 15.);
    } else {
        r.ink(
            if keyboard { "U   HEROES" } else { "Y   HEROES" },
            577,
            25,
            14.,
        );
    }
    let hero = g.units[0];
    r.panel(13, 412, 158, 55);
    r.icon(true, hero.hero, P(42., 437.), 53.);
    r.ink(HEROES[hero.hero].name, 89, 429, 17.);
    r.ink(&format!("{}", hero.hp.ceil()), 139, 429, 15.);
    rounded(70., 444., 86., 10., fade(TEXT, 0.27));
    if hero.hp > 0. {
        rounded(70., 444., 86. * hero.hp / PLAYER_HP, 10., rgb(66, 166, 79));
    }
    r.panel(201, 403, 238, 65);
    for i in 0..4 {
        let x = 236 + i as i32 * 56;
        let p = P(x as f32, 428.);
        let active = g.aim.is_some_and(|a| a.slot == i);
        let cd = hero.cooldown[i];
        if active {
            fill(p - P(24., 24.), 48., 48., CREAM);
        }
        r.icon(false, hero.kit()[i].icon, p, if active { 44. } else { 41. });
        if !hero.ready(i) && cd <= 0. {
            fill(p - P(20.5, 20.5), 41., 41., fade(INK, 0.75));
        }
        if cd > 0. {
            let cover = 41. * (cd / hero.kit()[i].cooldown).clamp(0., 1.);
            fill(p - P(20.5, 20.5), 41., 41., fade(INK, 0.43));
            fill(p + P(-20.5, 20.5 - cover), 41., cover, fade(INK, 0.48));
            r.label(&format!("{:0.1}", cd), x, 428, 16., PAPER);
        }
        let key = if keyboard {
            ["Q", "Z", "E", "C"][i]
        } else {
            ["L1", "L2", "R1", "R2"][i]
        };
        r.ink(key, x, 456, 14.);
    }
    r.radar(g);
    if let Some(i) = g.preview {
        let name = if i < 4 {
            hero.kit()[i].label
        } else {
            ["烈焰地缝", "潮声疗愈", "荆棘震荡"][i - 4]
        };
        r.panel(243, 358, 154, 34);
        r.ink(name, 320, 375, 20.);
    } else if let Some(effect) = g
        .spells
        .iter()
        .rev()
        .find(|fx| fx.team == 0 && fx.phase() < 0. && fx.spell == Spell::Helix)
    {
        r.panel(240, 357, 160, 35);
        r.ink("双星螺旋", 320, 369, 15.);
        bar(
            P(247., 382.),
            146.,
            4.,
            effect.age / effect.spell.windup(),
            LILAC,
        );
    } else if let Some(aim) = g.aim {
        r.panel(247, 364, 146, 26);
        r.ink(aim.spell.spec().label, 320, 376, 16.);
    }
    if hero.hp <= 0. {
        r.label("返回星泉", 320, 76, 19., GOLD);
        r.label(&format!("{:0.1}", hero.respawn), 320, 101, 18., WHITE);
    }
    if g.over.is_some() {
        fill(P::default(), 640., 480., fade(INK, 0.56));
        r.panel(134, 160, 372, 155);
        rounded(134., 160., 372., 155., fade(PAPER, 0.71));
        let title = match g.over {
            Some(1) => "胜利",
            Some(-1) => "败北",
            Some(_) => "平局",
            None => "已暂停",
        };
        r.ink(title, 320, 213, 34.);
        r.ink(
            if g.core.contains(&0.) {
                "水晶已破"
            } else {
                "时间到"
            },
            320,
            242,
            16.,
        );
        r.ink(
            if keyboard {
                "空格再战    返回退出"
            } else {
                "确认再战    返回退出"
            },
            320,
            282,
            17.,
        );
    }
}

pub fn gallery(r: &Renderer, g: &Match, keyboard: bool) {
    let panel = |x, y, w, h| {
        r.panel(x, y, w, h);
        rounded(x as f32, y as f32, w as f32, h as f32, fade(PAPER, 0.61));
    };
    let hero = &HEROES[g.chosen];
    panel(8, 22, 108, 48);
    r.ink("星渡河谷", 62, 39, 21.);
    r.ink("MOONFORD", 62, 58, 12.);
    panel(8, 81, 108, 319);
    for i in 0..HEROES.len() {
        let p = P(37. + (i % 2) as f32 * 50., 116. + (i / 2) as f32 * 62.);
        let active = i == g.chosen;
        if active {
            rounded(p.0 - 24.5, p.1 - 24.5, 49., 49., INK);
        }
        rounded(
            p.0 - 22.,
            p.1 - 22.,
            44.,
            44.,
            if active { CREAM } else { fade(INK, 0.16) },
        );
        r.icon(true, i, p, 41.);
    }
    let x = 559;
    panel(486, 95, 146, 268);
    r.ink(
        &format!("{:02} / {:02}", g.chosen + 1, HEROES.len()),
        x,
        122,
        16.,
    );
    r.ink(hero.name, x, 161, 40.);
    r.ink(hero.title, x, 199, 20.);
    r.ink(&format!("{}   {}", hero.role, hero.prop), x, 236, 18.);
    line(P(497., 261.), P(621., 261.), 1., fade(TEXT, 0.31));
    r.ink(hero.action, x, 289, 20.);
    for (i, s) in KITS[g.chosen].iter().enumerate() {
        r.icon(false, s.icon, P(509. + i as f32 * 33., 330.), 31.);
    }
    panel(486, 378, 146, 38);
    let key = if keyboard { "I" } else { "X" };
    let target = if g.illustration {
        "切换模型"
    } else {
        "切换立绘"
    };
    // The CJK font is subsetted without Latin key names.
    r.ink(key, 513, 397, 17.);
    r.ink(target, 574, 397, 17.);
    panel(92, 443, 456, 30);
    if g.auto || g.over.is_some() {
        r.ink(
            if keyboard {
                "左右选人   肩键试招   空格出战   返回退出"
            } else {
                "左右选人   肩键试招   确认出战   返回退出"
            },
            320,
            459,
            16.,
        );
        return;
    }
    r.ink(
        if keyboard {
            "左右键切换    空格预览出招    退格返回"
        } else {
            "方向键切换    右杆转动    确认出招    返回退出"
        },
        320,
        459,
        16.,
    );
}

// The playable map occupies the left 440 pixels of the paused view.
fn tactical(r: &Renderer, g: &Match, keyboard: bool) {
    let project = |p: P| P(220., 240.) + p * map_scale();
    let field = map();
    fill(P::default(), 640., 480., fade(INK, 0.36));
    fill(P(440., 0.), 200., 480., fade(rgb(9, 32, 39), 0.94));
    for path in field.roads {
        for edge in path.windows(2) {
            line(project(edge[0]), project(edge[1]), 5., fade(GOLD, 0.39));
        }
    }
    for t in 0..2 {
        let q = project(field.well[t]);
        r.disc(q, 10., team(t));
        r.disc(q, 5., WHITE);
        let p = project(field.core[t]);
        fill(p - P(8., 8.), 16., 16., INK);
        fill(p - P(6., 6.), 12., 12., team(t));
        bar(p - P(19., 16.), 38., 4., g.core[t] / CORE_HP, team(t));
    }
    for (i, &p) in field.towers.iter().enumerate() {
        if g.tower[i] <= 0. {
            continue;
        }
        let q = project(p);
        if high_tower(i) {
            fill(q - P(8., 8.), 16., 16., GOLD);
        }
        r.disc(q, 8., INK);
        r.disc(q, 6., team(side(i)));
        if !g.exposed(i) {
            r.disc(q, 3., INK);
        }
        bar(
            q - P(10., 13.),
            20.,
            3.,
            g.tower[i] / BASE_HP,
            team(side(i)),
        );
    }
    for (i, c) in g.camps.iter().enumerate() {
        let p = project(field.camps[i]);
        if c.hp > 0. {
            r.icon(
                false,
                [15, 19, 23][c.kind],
                p,
                if i == 8 { 25. } else { 19. },
            );
        } else {
            r.label(
                &format!("{}", c.respawn.ceil()),
                p.0 as i32,
                p.1 as i32,
                14.,
                GOLD,
            );
        }
    }
    for m in &g.army {
        if m.vanguard {
            r.disc(project(m.pos), 4.8, GOLD);
        }
        r.disc(project(m.pos), 2.4, team(m.team));
    }
    for (i, u) in g.units.iter().enumerate().rev() {
        if u.hp <= 0. {
            continue;
        }
        let p = project(u.pos);
        r.disc(p, 12., INK);
        r.disc(p, 10.5, if i == 0 { GREEN } else { team(side(i)) });
        r.icon(true, u.hero, p, 18.);
    }
    r.label("对抗路", 63, 65, 15., PAPER);
    r.label("中路", 215, 210, 15., PAPER);
    r.label("发育路", 365, 416, 15., PAPER);
    r.label("星渡河谷", 540, 45, 28., PAPER);
    r.label("5v5   /   PAUSE", 540, 75, 15., GOLD);
    for (t, x) in [(0, 498), (1, 582)] {
        let count = g
            .tower
            .iter()
            .skip(t)
            .step_by(2)
            .filter(|&&v| v > 0.)
            .count();
        r.label(if t == 0 { "青方" } else { "朱方" }, x, 117, 18., team(t));
        r.label(&format!("{count} / {}", TOWERS / 2), x, 143, 17., WHITE);
        r.label(
            if g.vulnerable(t) {
                "水晶暴露"
            } else {
                "水晶保护"
            },
            x,
            168,
            14.,
            PAPER,
        );
    }
    line(P(463., 194.), P(617., 194.), 1., fade(PAPER, 0.4));
    for (i, (name, perk)) in [
        ("莓团兔", "回复生命"),
        ("苍角鹿", "脱战加速"),
        ("莲背鼋", "兵线护盾"),
    ]
    .iter()
    .enumerate()
    {
        let y = 230 + i as i32 * 52;
        r.icon(false, [15, 19, 23][i], P(486., y as f32), 33.);
        r.label(name, 554, y - 7, 16., WHITE);
        r.label(perk, 554, y + 11, 13., GOLD);
    }
    r.label("金框为高地塔", 540, 365, 13., GOLD);
    line(P(463., 377.), P(617., 373.), 1., fade(PAPER, 0.4));
    r.label(
        if keyboard {
            "空格继续"
        } else {
            "确认继续"
        },
        540,
        408,
        18.,
        PAPER,
    );
    r.label(
        if keyboard {
            "按返回键退出"
        } else {
            "返回退出"
        },
        540,
        440,
        14.,
        WHITE,
    );
}
