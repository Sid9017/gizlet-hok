use super::{matchplay::*, render::*};
use r::Color;
use raylib_sys as r;
use std::ffi::CString;

const PAPER: Color = rgb(255, 245, 213);
const EDGE: Color = rgb(181, 149, 106);
const GLASS: Color = rgb(24, 24, 48);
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
        let tex = if portrait { self.faces } else { self.powers };
        let w = tex.width as f32 * 0.5;
        let h = tex.height as f32 * 0.5;
        unsafe {
            r::DrawTexturePro(
                tex,
                rect(
                    w * (i % 2) as f32 + 2.,
                    h * (i / 2) as f32 + 2.,
                    w - 4.,
                    h - 4.,
                ),
                rect(p.0, p.1, width, width),
                v(P(width / 2., width / 2.)),
                0.,
                WHITE,
            );
        }
    }
    fn radar(&self, g: &Match) {
        panel(542, 382, 90, 90, EDGE);
        let map = |p: P| P(587. + p.0 * 0.152, 427. + p.1 * 0.193);
        let a = map(SITES[0]);
        let b = map(SITES[1]);
        line(P(a.0, b.1), P(b.0, a.1), 10., rgb(33, 67, 94));
        line(a, b, 5., rgb(109, 104, 120));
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
        let p = map(g.camera);
        unsafe {
            r::DrawRectangleLinesEx(rect(p.0 - 24., p.1 - 19., 48., 38.), 1., fade(PAPER, 0.60));
        }
    }
}

fn panel(x: i32, y: i32, w: i32, h: i32, c: Color) {
    let p = P(x as f32, y as f32);
    let (w, h) = (w as f32, h as f32);
    fill(p + P(3., 0.), w - 6., h, c);
    fill(p + P(0., 3.), w, h - 6., c);
    fill(p + P(4., 1.), w - 8., h - 2., GLASS);
    fill(p + P(1., 4.), w - 2., h - 8., GLASS);
    fill(p + P(3., 3.), w - 6., h - 6., INK);
    fill(p + P(5., 4.), w - 10., 1., fade(c, 0.34));
}

fn bar(p: P, width: f32, height: f32, ratio: f32, c: Color) {
    fill(p - P(1., 1.), width + 2., height + 2., INK);
    fill(p, width, height, rgb(44, 33, 52));
    let w = width * ratio.clamp(0., 1.);
    fill(p, w, height, c);
    fill(p, w, 1., fade(WHITE, 0.60));
}

pub fn draw(r: &Renderer, g: &Match, lens: &Lens, keyboard: bool) {
    for (i, place) in SITES.iter().enumerate() {
        if g.tower[i] > 0. {
            let p = lens.at(*place);
            if p.1 > 116. && p.1 < 470. {
                bar(p - P(26., 84.), 52., 5., g.tower[i] / BASE_HP, team(i));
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
        bar(p - P(8., 24.), 16., 2., mob.hp / 52., team(mob.team));
    }
    let mut tags: Vec<P> = Vec::with_capacity(4);
    for (i, u) in g.units.iter().enumerate().rev() {
        if u.hp <= 0. {
            continue;
        }
        let p = lens.at(u.pos);
        let c = if i == 0 { GREEN } else { team(side(i)) };
        let w = if i == 0 { 54. } else { 47. };
        let h = if i == 0 { 61. } else { 58. };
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
            16.,
            fade(if h.healed { GREEN } else { GOLD }, h.left * 4.),
        );
    }

    panel(220, 6, 200, 35, EDGE);
    fill(P(228., 12.), 44., 23., rgb(13, 66, 80));
    fill(P(368., 12.), 44., 23., rgb(88, 38, 55));
    r.label(&g.score[0].to_string(), 250, 23, 21., WHITE);
    r.label(&g.score[1].to_string(), 390, 23, 21., WHITE);
    let secs = (TIME - g.time).max(0.).ceil() as u32;
    r.label(
        &format!("{:02}:{:02}", secs / 60, secs % 60),
        320,
        22,
        20.,
        PAPER,
    );
    if g.auto {
        panel(12, 10, 142, 26, EDGE);
        r.label(
            if keyboard {
                "演示中   空格接手"
            } else {
                "演示中   按键接手"
            },
            83,
            22,
            15.,
            PAPER,
        );
    } else {
        r.label(
            if keyboard { "P   PAUSE" } else { "START   II" },
            67,
            21,
            15.,
            PAPER,
        );
    }
    panel(531, 10, 96, 24, EDGE);
    r.label(
        if keyboard { "U   HEROES" } else { "Y   HEROES" },
        579,
        22,
        14.,
        PAPER,
    );
    let hero = g.units[0];
    panel(10, 405, 171, 65, EDGE);
    panel(16, 411, 53, 53, GOLD);
    r.icon(true, 0, P(42.5, 437.5), 49.);
    r.label("星弦", 99, 423, 17., PAPER);
    r.label("2V2", 156, 423, 13., GOLD);
    bar(
        P(78., 436.),
        93.,
        9.,
        hero.hp / PLAYER_HP,
        rgb(57, 202, 155),
    );
    r.label(&format!("{} / 240", hero.hp.ceil()), 124, 455, 13., PAPER);
    panel(188, 399, 264, 73, EDGE);
    for i in 0..4 {
        let x = 223 + i as i32 * 64;
        let p = P(x as f32, 429.);
        let active = g.aim.is_some_and(|aim| aim.slot == i);
        let cd = g.cooldown[i];
        panel(x - 24, 405, 48, 48, if active { BLUE } else { EDGE });
        r.icon(false, i, p, 43.);
        if cd > 0. {
            fill(p - P(21., 21.), 42., 42., fade(INK, 0.72));
            fill(p + P(-21., 18.), 42. * (1. - cd / COOLDOWNS[i]), 2., LILAC);
            r.label(&format!("{:0.1}", cd), x, 428, 17., PAPER);
        }
        let key = if keyboard {
            ["Q", "Z", "E", "C"][i]
        } else {
            ["L1", "L2", "R1", "R2"][i]
        };
        r.label(key, x, 461, 14., if active { BLUE } else { PAPER });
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
    r.label("星渡河谷", 85, 46, 23., PAPER);
    r.label("MOONFORD", 85, 73, 13., GOLD);
    for i in 0..4 {
        let y = 123 + i as i32 * 75;
        let active = chosen == i;
        panel(
            49,
            y - 29,
            59,
            59,
            if active { GOLD } else { rgb(74, 72, 96) },
        );
        r.icon(true, i, P(78., y as f32), 53.);
        if !active {
            fill(P(52., y as f32 - 26.), 53., 53., fade(INK, 0.48));
        } else {
            r.star(P(113., y as f32), 18., GOLD);
        }
    }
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
