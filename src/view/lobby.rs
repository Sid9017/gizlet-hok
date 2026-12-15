use super::*;

impl View {
    fn confirm_button(&self, label: &str, x: i32, y: i32) {
        let edge = rgb(187, 133, 67);
        fill(x - 95, y - 21, 190, 42, edge);
        fill(x - 94, y - 20, 188, 40, INK);
        unsafe {
            r::DrawRectangleGradientV(
                x - 92,
                y - 18,
                184,
                36,
                rgb(255, 235, 174),
                rgb(229, 166, 83),
            );
        }
        disk((x - 61) as f32, y as f32, 11., INK);
        self.text("A", x - 61, y, 15, GOLD);
        self.text(label, x + 12, y, 21, INK);
    }

    fn dust(&self, time: f32) {
        for i in 1..37 {
            let seed = i as f32;
            let y = (seed * 249.2 - time * (6. + seed * 0.39)).rem_euclid(480.);
            let x = (seed * 194.3 + 14. * (seed + time).sin()).rem_euclid(640.);
            let radius = 0.66 + 0.55 * (seed * 0.7 + time * 1.73).sin();
            disk(x, y, radius, alpha(GOLD, 213));
        }
    }

    pub(super) fn front(&self, game: &Game) {
        unsafe {
            r::DrawTexturePro(
                self.portraits,
                rect(85., 0., 1365., 1024.),
                rect(0., 0., 640., 480.),
                v(0., 0.),
                0.,
                WHITE,
            );
        }
        fade(173, 307, alpha(INK, 0), INK);
        fade(0, 86, alpha(INK, 100), alpha(INK, 0));
        self.dust(game.animation);
        self.title(
            self.tr("裂隙守望", "RIFTWATCH"),
            320,
            294,
            if self.chinese { 81 } else { 62 },
        );
        for x in [123, 419] {
            fill(x, 350, 98, 1, alpha(GOLD, 185));
        }
        self.text(
            self.tr("铜桥之战   离线对决", "COPPER CROSSING   /   2v2"),
            320,
            350,
            16,
            GOLD,
        );
        self.confirm_button(self.tr("快速开局", "Quick match"), 320, 412);
        self.prompt("B", self.tr("退出", "Exit"), 32, 451);
    }

    pub(super) fn draft(&self, game: &Game) {
        let kite = game.selected == Hero::Kite;
        let accent = if kite { CYAN } else { GOLD };
        let bg = if kite {
            rgb(19, 56, 80)
        } else {
            rgb(71, 33, 46)
        };
        fade(0, 480, INK, bg);
        if !game.show_model {
            let art = self.art[game.selected as usize];
            unsafe {
                r::DrawTexturePro(
                    art,
                    rect(0., 0., art.width as f32, art.height as f32),
                    rect(198., 0., 442., 552.),
                    v(0., 0.),
                    0.,
                    WHITE,
                );
                r::DrawRectangleGradientH(198, 0, 167, 480, INK, alpha(INK, 0));
            }
            fill(0, 0, 198, 480, INK);
        } else {
            self.stage(game, accent);
            unsafe {
                r::DrawRectangleGradientH(144, 0, 135, 410, alpha(INK, 245), alpha(INK, 0));
            }
            fill(0, 0, 145, 410, alpha(INK, 245));
        }
        if !game.show_model {
            fade(333, 77, alpha(INK, 0), INK);
        }
        fill(0, 410, 640, 70, INK);
        self.dust(game.animation);
        if game.show_model {
            self.text(
                self.tr("右摇杆旋转缩放", "Right stick   Rotate / zoom"),
                131,
                79,
                14,
                GOLD,
            );
        }
        self.text(self.tr("选择英雄", "Select hero"), 74, 37, 21, PEARL);
        fill(31, 64, 167, 1, alpha(GOLD, 185));
        self.title(self.hero_name(game.selected), 119, 137, 70);
        self.text(
            match game.selected {
                Hero::Kite => self.tr("远程   灵动游击", "Ranged   /   Skirmisher"),
                Hero::Anvil => self.tr("近战   冲阵先锋", "Melee   /   Vanguard"),
            },
            119,
            205,
            19,
            accent,
        );
        self.text(
            self.tr("铜桥三路   离线对决", "Three lanes   /   2v2"),
            119,
            251,
            16,
            PEARL,
        );
        for (i, (key, name)) in ["L1", "L2", "R2"]
            .into_iter()
            .zip(if kite {
                [
                    self.tr("风矢", "Lance"),
                    self.tr("缚灵", "Tag"),
                    self.tr("天岚", "Storm"),
                ]
            } else {
                [
                    self.tr("破阵", "Dash"),
                    self.tr("锁魂", "Seal"),
                    self.tr("撼岳", "Sweep"),
                ]
            })
            .enumerate()
        {
            let x = 54 + i as i32 * 84;
            self.skill(i + 1, x as f32, 343., 20., 0., false);
            self.text(key, x - 19, 384, 14, GOLD);
            self.text(name, x + 13, 384, 15, PEARL);
        }

        self.prompt(
            "X",
            if game.show_model {
                self.tr("立绘", "Art")
            } else {
                self.tr("模型", "Model")
            },
            317,
            446,
        );
        fill(0, 410, 640, 1, alpha(GOLD, 130));
        self.prompt("B", self.tr("返回", "Back"), 28, 446);
        self.text("<", 130, 446, 22, GOLD);
        self.text(">", 278, 446, 22, GOLD);
        for (i, hero) in Hero::ALL.into_iter().enumerate() {
            let x = 174. + i as f32 * 60.;
            self.portrait(hero, x, 446., 21.);
            if hero == game.selected {
                ring(v(x, 446.), 25., 2.6, GOLD);
            }
        }
        self.confirm_button(self.tr("出战", "Deploy"), 519, 446);
    }
    fn stage(&self, game: &Game, accent: Color) {
        let kite = game.selected == Hero::Kite;
        let zoom = game.model_zoom;
        let stage = Camera3D {
            position: Vector3 {
                x: 0.,
                y: 1.55 + zoom * 0.4,
                z: 6.,
            },
            target: Vector3 {
                x: 0.,
                y: 0.834 + zoom * 0.44,
                z: 0.,
            },
            up: Vector3 {
                x: 0.,
                y: 1.,
                z: 0.,
            },
            fovy: 2.53 - 1.26 * zoom,
            projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
        };
        let pivot = Point(0.86 * stage.fovy / 2.53, 0.);
        let origin = project(stage, pivot, 0.);
        glow(v(origin.x, 227.), 204., alpha(accent, 69));
        for j in [0., 8., 24.] {
            unsafe {
                r::DrawEllipseLinesV(origin, 119. - j, 14. - j * 0.11, alpha(GOLD, 138));
            }
        }
        shadow(origin, 59.);
        let turn = game.animation * 0.48;
        let pose = 1. + (game.animation * 24.).rem_euclid(30.);
        unsafe {
            r::BeginMode3D(stage);
        }
        self.heroes[game.selected as usize].draw(
            pivot,
            if kite {
                -11. + game.model_yaw + 9. * turn.sin()
            } else {
                -9. + game.model_yaw + 7. * turn.sin()
            },
            1.,
            pose,
            WHITE,
        );
        unsafe {
            r::EndMode3D();
        }
    }
}
