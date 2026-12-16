use super::{matchplay::*, render::*};
use r::Color;
use raylib_sys as r;
use std::ffi::CString;

const PAPER: Color = rgb(255, 245, 213);
const EDGE: Color = rgb(250, 243, 201);
const GLASS: Color = rgb(19, 55, 56);
const GREEN: Color = rgb(125, 241, 124);
const LABELS: [&str; 4] = ["回月刃", "星潮阵", "掠影", "双星螺旋"];

impl Renderer {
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
            self.powers
        };
        let cell = tex.width as f32 * 0.5;
        let row = (i / 2) as f32;
        let frame = if portrait {
            rect((i % 2) as f32 * cell, (1. - row) * cell, cell, -cell)
        } else {
            rect((i % 2) as f32 * cell, row * cell, cell, cell)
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
            r::DrawTextEx(font, c.as_ptr(), v(at), size, 0., GLASS);
        }
    }
    fn radar(&self, g: &Match) {
        self.disc(P(585., 425.), 46., fade(CREAM, 0.39));
        self.disc(P(585., 425.), 43., fade(GLASS, 0.59));
        let map = |p: P| P(585. + p.0 * 0.118, 425. + p.1 * 0.144);
        let a = map(SITES[0]);
        let b = map(SITES[1]);
        line(P(a.0, b.1), P(b.0, a.1), 11., fade(rgb(94, 214, 205), 0.35));
        line(a, b, 6., fade(CREAM, 0.44));
        line(a, b, 1., rgb(203, 176, 137));
        for (i, pos) in SITES.iter().enumerate() {
            self.disc(map(*pos), 4.4, team(i));
        }
        for m in &g.army {
            self.disc(map(m.pos), 1.6, team(m.team));
        }
        for (i, u) in g.units.iter().enumerate().rev() {
            if u.hp <= 0. {
                continue;
            }
            let p = map(u.pos);
            self.disc(p, 4., INK);
            self.disc(p, 3., if i == 0 { GREEN } else { team(side(i)) });
        }
    }
}

fn rounded(x: f32, y: f32, w: f32, h: f32, c: Color) {
    unsafe {
        r::DrawRectangleRounded(rect(x, y, w, h), (31. / w.min(h)).min(1.), 10, c);
    }
}
fn panel(x: i32, y: i32, w: i32, h: i32, c: Color) {
    let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
    rounded(x, y + 2., w, h, fade(GLASS, 0.19));
    rounded(x, y, w, h, fade(c, 0.34));
    rounded(x + 2., y + 2., w - 4., h - 4., fade(GLASS, 0.67));
}
fn paper(x: i32, y: i32, w: i32, h: i32) {
    let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
    rounded(x, y + 2., w, h, fade(GLASS, 0.22));
    rounded(x, y, w, h, fade(CREAM, 0.52));
    rounded(
        x + 2.,
        y + 2.,
        w - 4.,
        h - 4.,
        fade(rgb(250, 250, 212), 0.58),
    );
}
fn bar(p: P, width: f32, height: f32, ratio: f32, c: Color) {
    rounded(p.0 - 1., p.1 - 1., width + 2., height + 2., fade(INK, 0.76));

    let w = width * ratio.clamp(0., 1.);
    if w > 0. {
        rounded(p.0, p.1, w, height, c);
    }
}

pub fn draw(r: &Renderer, g: &Match, lens: &Lens, keyboard: bool) {
    for (i, place) in SITES.iter().enumerate() {
        if g.tower[i] > 0. {
            let p = lens.at(*place);
            if p.1 > 116. && p.1 < 470. {
                bar(p - P(26., 73.), 52., 5., g.tower[i] / BASE_HP, team(i));
            }
        }
    }
    for mob in &g.army {
        let p = lens.at(mob.pos);
        if g.units
            .iter()
            .any(|u| u.hp > 0. && (lens.at(u.pos) - p).len() < 32.)
        {
            continue;
        }
        if mob.hp < 52. {
            bar(p - P(8., 24.), 16., 2., mob.hp / 52., team(mob.team));
        }
    }
    let mut tags: Vec<P> = Vec::with_capacity(4);
    for (i, u) in g.units.iter().enumerate().rev() {
        if u.hp <= 0. {
            continue;
        }
        let p = lens.at(u.pos);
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
        for k in 1..4 {
            fill(start + P(w * k as f32 / 4., 0.), 1., 5., fade(INK, 0.42));
        }
        r.label(
            ["星弦", "烬锋", "朔风", "青羽"][i],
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

    paper(237, 10, 166, 32);
    r.disc(P(259., 26.), 12., rgb(32, 138, 151));
    r.disc(P(381., 26.), 12., rgb(212, 83, 62));
    r.label(&g.score[0].to_string(), 259, 26, 16., WHITE);
    r.label(&g.score[1].to_string(), 381, 26, 16., WHITE);
    let secs = (TIME - g.time).max(0.).ceil() as u32;
    r.ink(&format!("{:02}:{:02}", secs / 60, secs % 60), 320, 26, 19.);
    if g.auto {
        panel(12, 12, 138, 27, EDGE);
        r.label(
            if keyboard {
                "演示中   空格接手"
            } else {
                "演示中   按键接手"
            },
            81,
            25,
            15.,
            PAPER,
        );
    } else {
        panel(12, 12, 98, 27, EDGE);
        r.label(
            if keyboard { "P   PAUSE" } else { "START   II" },
            61,
            25,
            14.,
            PAPER,
        );
    }
    panel(527, 12, 101, 27, EDGE);
    r.label(
        if keyboard { "U   HEROES" } else { "Y   HEROES" },
        577,
        25,
        14.,
        PAPER,
    );
    let hero = g.units[0];
    paper(13, 412, 158, 55);
    r.icon(true, 0, P(42., 437.), 53.);
    r.ink("星弦", 89, 429, 17.);
    r.ink(&format!("{}", hero.hp.ceil()), 139, 429, 15.);
    rounded(70., 444., 86., 10., fade(GLASS, 0.3));
    if hero.hp > 0. {
        rounded(70., 444., 86. * hero.hp / PLAYER_HP, 10., rgb(66, 166, 79));
    }
    panel(201, 403, 238, 65, EDGE);
    for i in 0..4 {
        let x = 236 + i as i32 * 56;
        let p = P(x as f32, 428.);
        let active = g.aim.is_some_and(|a| a.slot == i);
        let cd = g.cooldown[i];
        if active {
            r.disc(p, 24., CREAM);
        }
        r.icon(false, i, p, if active { 44. } else { 41. });
        if cd > 0. {
            r.disc(p, 20., fade(INK, 0.69));
            unsafe {
                r::DrawRing(
                    v(p),
                    18.,
                    20.,
                    -90.,
                    -90. + 360. * (1. - cd / COOLDOWNS[i]),
                    32,
                    fade(CREAM, 0.81),
                );
            }
            r.label(&format!("{:0.1}", cd), x, 428, 16., PAPER);
        }
        let key = if keyboard {
            ["Q", "Z", "E", "C"][i]
        } else {
            ["L1", "L2", "R1", "R2"][i]
        };
        r.label(key, x, 456, 14., if active { GOLD } else { WHITE });
    }
    r.radar(g);
    if let Some(effect) = g
        .spells
        .iter()
        .rev()
        .find(|fx| fx.team == 0 && fx.phase() < 0. && fx.spell == Spell::Helix)
    {
        panel(240, 357, 160, 35, EDGE);
        r.label("双星螺旋", 320, 369, 15., PAPER);
        bar(
            P(247., 382.),
            146.,
            4.,
            effect.age / effect.spell.windup(),
            LILAC,
        );
    } else if let Some(aim) = g.aim {
        panel(247, 364, 146, 26, EDGE);
        r.label(LABELS[aim.slot], 320, 376, 16., PAPER);
    }
    if hero.hp <= 0. {
        r.label("返回星泉", 320, 76, 19., GOLD);
        r.label(&format!("{:0.1}", hero.respawn), 320, 101, 18., WHITE);
    }
    if g.paused || g.over.is_some() {
        fill(P::default(), 640., 480., fade(INK, 0.56));
        panel(134, 177, 372, 123, GOLD);
        let title = match g.over {
            Some(1) => "胜利",
            Some(-1) => "败北",
            Some(_) => "平局",
            None => "已暂停",
        };
        r.label(title, 320, 213, 34., PAPER);
        let command = match (g.paused, keyboard) {
            (true, true) => "空格继续    退格退出",
            (true, false) => "确认继续    返回退出",
            (false, true) => "空格再战    退格退出",
            (false, false) => "确认再战    返回退出",
        };
        r.label(command, 320, 267, 17., GOLD);
    }
}

pub fn gallery(r: &Renderer, g: &Match, keyboard: bool) {
    let chosen = g.chosen;
    paper(26, 28, 125, 48);
    r.ink("星渡河谷", 88, 45, 21.);
    r.ink("MOONFORD", 88, 64, 12.);
    panel(46, 91, 77, 291, EDGE);
    for i in 0..4 {
        let p = P(84., 132. + i as f32 * 70.);
        let active = i == chosen;
        r.disc(
            p,
            if active { 31. } else { 27. },
            fade(CREAM, if active { 0.94 } else { 0.29 }),
        );
        r.icon(true, i, p, if active { 61. } else { 53. });
        if active {
            r.star(p + P(29., -14.), 21., GOLD);
        }
    }
    panel(432, 92, 185, 256, EDGE);
    panel(123, 435, 394, 33, EDGE);
    r.label(
        ["星弦", "烬锋", "朔风", "青羽"][chosen],
        524,
        143,
        40.,
        PAPER,
    );
    r.label(
        ["织星术士", "赤焰先锋", "潮汐守卫", "森语使者"][chosen],
        524,
        187,
        20.,
        GOLD,
    );
    if chosen == 0 {
        for i in 0..4 {
            r.icon(false, i, P(469. + i as f32 * 37., 239.), 33.);
        }
        r.label("双星螺旋", 524, 284, 18., LILAC);
        r.label("双轨交织   持续伤害", 524, 313, 15., PAPER);
    } else {
        r.label(
            ["", "烈焰地缝", "潮声疗愈", "荆棘震荡"][chosen],
            524,
            257,
            22.,
            PAPER,
        );
        r.label(
            if chosen == 2 { "友方" } else { "敌方" },
            524,
            293,
            17.,
            if chosen == 2 { BLUE } else { RED },
        );
    }
    r.label(
        if keyboard {
            "左右键切换     空格预览出招     退格返回"
        } else {
            "方向键切换    右杆转动    确认出招    返回退出"
        },
        320,
        453,
        17.,
        PAPER,
    );
}
