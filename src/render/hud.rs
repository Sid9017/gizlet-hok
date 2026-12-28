//! 640x480-legible matte storybook HUD:
//! - Tactical minimap (SW Blue Nature vs NE Red Steam-Forge, diagonal river, 18 towers, 22 tall-grass bushes, hero dot)
//! - Tall-grass stealth badge (`HIDDEN IN BUSH` / `REVEALED` / `VISIBLE`) & stride/mount telemetry
//! - Live 3D Hero Select stage parchment HUD overlay when in `CameraMode::HeroSelectStage`
//! - Optional 4:3 R36S safe viewport guide (`Start`)

use raylib_sys as r;
use riftwatch::heroes::starter_heroes;
use riftwatch::sim::{CameraMode, StealthState, WorldSim};
use riftwatch::world_spec::{PLAYABLE_HALF, StructureKind, Team, bush_zones, structures};
use std::ffi::CString;

fn col(red: u8, g: u8, b: u8, a: u8) -> r::Color {
    r::Color { r: red, g, b, a }
}

fn draw_text(text: &str, x: i32, y: i32, size: i32, color: r::Color) {
    if let Ok(c) = CString::new(text) {
        unsafe { r::DrawText(c.as_ptr(), x, y, size, color) };
    }
}

pub fn draw_hud(sim: &WorldSim, screen_w: i32, screen_h: i32, fps: i32) {
    if sim.camera_mode == CameraMode::HeroSelectStage {
        draw_hero_select_overlay(sim, screen_w, screen_h);
        return;
    }

    let compact = screen_w <= 720 || sim.preview_4_3;
    let side_inset = if sim.preview_4_3 && screen_w > screen_h {
        let target_w = ((screen_h as f32) * (4.0 / 3.0)) as i32;
        ((screen_w - target_w) / 2).max(0)
    } else {
        0
    };
    let margin_y = if compact { 10 } else { 16 };
    let margin_x = side_inset + margin_y;
    let right_edge = screen_w - side_inset;

    // Optional R36S 4:3 Safe Viewport Guide (drawn behind HUD so HUD sits cleanly inside!)
    if side_inset > 0 {
        let target_w = screen_w - side_inset * 2;
        unsafe {
            r::DrawRectangle(0, 0, side_inset, screen_h, col(8, 12, 12, 195));
            r::DrawRectangle(right_edge, 0, side_inset, screen_h, col(8, 12, 12, 195));
            r::DrawRectangleLines(side_inset, 0, target_w, screen_h, col(245, 195, 82, 230));
        }
        draw_text(
            "R36S 4:3 (640x480) SAFE FRAME",
            side_inset + 14,
            screen_h - 24,
            13,
            col(245, 195, 82, 255),
        );
    }

    // Top-left status bar: Mode + Hero + Stride Telemetry
    let bar_w = if compact { 430 } else { 490 };
    let bar_h = 54;
    unsafe {
        r::DrawRectangleRounded(
            r::Rectangle {
                x: margin_x as f32,
                y: margin_y as f32,
                width: bar_w as f32,
                height: bar_h as f32,
            },
            0.18,
            6,
            col(15, 31, 30, 218),
        );
        r::DrawRectangleRoundedLinesEx(
            r::Rectangle {
                x: margin_x as f32,
                y: margin_y as f32,
                width: bar_w as f32,
                height: bar_h as f32,
            },
            0.18,
            6,
            1.5,
            col(106, 178, 174, 180),
        );
    }

    let h = sim.hero();
    let title = format!(
        "EMERALD GORGE M1  |  {}  |  LENS {}  |  {} FPS",
        sim.camera_mode.label(),
        if sim.lens_distortion { "WIDE" } else { "FLAT" },
        fps
    );
    draw_text(&title, margin_x + 12, margin_y + 8, 14, col(126, 232, 234, 255));
    let sub = format!(
        "{} {} [{}]  {:.2} m/s  stride {:.2}m  {}",
        h.id,
        h.name_en,
        h.role.label(),
        sim.current_speed,
        h.full_stride_m,
        if sim.mounted { "MOUNT +30%" } else { "FOOT" }
    );
    draw_text(&sub, margin_x + 12, margin_y + 29, 13, col(236, 244, 240, 255));

    // Top-right Tall-Grass Stealth State Badge
    let (badge_txt, bg, border, fg) = match sim.stealth {
        StealthState::HiddenInBush(id) => (
            format!("STEALTH | HIDDEN IN BUSH #{:02}", id + 1),
            col(16, 62, 54, 230),
            col(86, 236, 198, 255),
            col(152, 255, 224, 255),
        ),
        StealthState::RevealedInBush(id) => (
            format!("BUSH #{:02} | REVEALED {:.1}s", id + 1, sim.reveal_timer),
            col(78, 42, 16, 230),
            col(248, 176, 72, 255),
            col(255, 224, 152, 255),
        ),
        StealthState::Visible => (
            "VISIBLE (ENTER TALL GRASS TO STEALTH)".to_string(),
            col(22, 34, 34, 200),
            col(96, 128, 124, 180),
            col(186, 212, 208, 255),
        ),
    };
    let bw = if compact { 275 } else { 320 };
    let bx = right_edge - bw - margin_y;
    unsafe {
        r::DrawRectangleRounded(
            r::Rectangle {
                x: bx as f32,
                y: margin_y as f32,
                width: bw as f32,
                height: 36.0,
            },
            0.22,
            6,
            bg,
        );
        r::DrawRectangleRoundedLinesEx(
            r::Rectangle {
                x: bx as f32,
                y: margin_y as f32,
                width: bw as f32,
                height: 36.0,
            },
            0.22,
            6,
            1.8,
            border,
        );
    }
    draw_text(&badge_txt, bx + 12, margin_y + 11, 13, fg);

    // Bottom-left Tactical Minimap (shows SW Nature, NE Forge, River, 18 Towers, 22 Bushes, Hero)
    let map_bottom = if side_inset > 0 { screen_h - 22 } else { screen_h };
    draw_minimap(sim, margin_x, map_bottom, if compact { 122 } else { 156 });

    // Bottom-right Compact Gamepad Prompt Bar
    let keys = if compact {
        "[Stick] Walk [Y] Mount [X] Cam [F5] Lens [Start] 4:3"
    } else {
        "[WASD/Stick] Walk  [Y] Mount  [A] Reveal  [X] Cam  [F5] Lens  [L1/R1] Hero  [Start] 4:3"
    };
    let kw = if compact { 375 } else { 610 };
    let kx = right_edge - kw - margin_y;
    let ky = screen_h - 32 - margin_y;
    unsafe {
        r::DrawRectangleRounded(
            r::Rectangle {
                x: kx as f32,
                y: ky as f32,
                width: kw as f32,
                height: 30.0,
            },
            0.22,
            6,
            col(12, 22, 22, 210),
        );
    }
    draw_text(keys, kx + 12, ky + 8, 12, col(194, 218, 214, 255));
}

fn draw_minimap(sim: &WorldSim, margin: i32, screen_h: i32, size: i32) {
    let x0 = margin;
    let y0 = screen_h - size - margin;
    let map_to_px = |wx: f32, wz: f32| -> (i32, i32) {
        let u = (wx + PLAYABLE_HALF) / (PLAYABLE_HALF * 2.0);
        let v = (wz + PLAYABLE_HALF) / (PLAYABLE_HALF * 2.0);
        (
            x0 + (u.clamp(0.0, 1.0) * size as f32) as i32,
            y0 + (v.clamp(0.0, 1.0) * size as f32) as i32,
        )
    };

    unsafe {
        // Dark slate backing
        r::DrawRectangle(x0 - 2, y0 - 2, size + 4, size + 4, col(10, 18, 18, 235));
        // SW Blue Primal Nature triangle
        r::DrawTriangle(
            r::Vector2 { x: x0 as f32, y: y0 as f32 },
            r::Vector2 { x: x0 as f32, y: (y0 + size) as f32 },
            r::Vector2 { x: (x0 + size) as f32, y: (y0 + size) as f32 },
            col(38, 86, 54, 240),
        );
        // NE Red Steam-Forge triangle
        r::DrawTriangle(
            r::Vector2 { x: x0 as f32, y: y0 as f32 },
            r::Vector2 { x: (x0 + size) as f32, y: (y0 + size) as f32 },
            r::Vector2 { x: (x0 + size) as f32, y: y0 as f32 },
            col(102, 54, 38, 240),
        );
        // Central diagonal jade river
        r::DrawLineEx(
            r::Vector2 { x: x0 as f32, y: y0 as f32 },
            r::Vector2 { x: (x0 + size) as f32, y: (y0 + size) as f32 },
            9.0,
            col(44, 174, 190, 225),
        );
        // 3 Lanes
        let lane_c = col(186, 162, 118, 160);
        r::DrawLineEx(
            r::Vector2 { x: (x0 + 12) as f32, y: (y0 + size - 12) as f32 },
            r::Vector2 { x: (x0 + size - 12) as f32, y: (y0 + 12) as f32 },
            4.0,
            lane_c,
        );
        r::DrawRectangleLinesEx(
            r::Rectangle {
                x: (x0 + 12) as f32,
                y: (y0 + 12) as f32,
                width: (size - 24) as f32,
                height: (size - 24) as f32,
            },
            4.0,
            lane_c,
        );

        // 22 MOBA Tall-Grass Stealth Bushes (bright moss-emerald dots)
        for b in bush_zones() {
            let (bx, by) = map_to_px(b.center.x, b.center.z);
            r::DrawCircle(bx, by, 3.0, col(102, 232, 92, 230));
        }

        // 18 Towers & 2 Nexuses
        for s in structures() {
            let (sx, sy) = map_to_px(s.pos.x, s.pos.z);
            let c = if s.team == Team::Blue {
                col(82, 224, 238, 255)
            } else {
                col(248, 114, 68, 255)
            };
            match s.kind {
                StructureKind::Tower(_, _) => r::DrawCircle(sx, sy, 2.8, c),
                StructureKind::Nexus => {
                    r::DrawCircle(sx, sy, 4.6, col(255, 255, 255, 255));
                    r::DrawCircle(sx, sy, 3.4, c);
                }
                _ => {}
            }
        }

        // Player hero dot
        let (hx, hy) = map_to_px(sim.hero_pos.x, sim.hero_pos.z);
        r::DrawCircle(hx, hy, 5.2, col(12, 20, 20, 255));
        r::DrawCircle(hx, hy, 3.8, col(255, 224, 92, 255));

        r::DrawRectangleLines(x0 - 2, y0 - 2, size + 4, size + 4, col(124, 186, 180, 210));
    }
}

/// Live 3D Hero Select Stage HUD overlay (wood-stone left roster + parchment right skill card)
/// rendered directly over the live 3D gorge + mossy stone pedestal!
fn draw_hero_select_overlay(sim: &WorldSim, screen_w: i32, screen_h: i32) {
    let starters = starter_heroes();
    let cur = sim.hero();
    let pad = 22;
    let panel_h = (screen_h - pad * 2 - 44).max(320);

    // Left wood-stone roster panel (10 Launch Starters)
    let lw = (screen_w as f32 * 0.25).clamp(210.0, 290.0) as i32;
    unsafe {
        r::DrawRectangleRounded(
            r::Rectangle {
                x: pad as f32,
                y: pad as f32,
                width: lw as f32,
                height: panel_h as f32,
            },
            0.05,
            6,
            col(20, 31, 31, 228),
        );
        r::DrawRectangleRoundedLinesEx(
            r::Rectangle {
                x: pad as f32,
                y: pad as f32,
                width: lw as f32,
                height: panel_h as f32,
            },
            0.05,
            6,
            2.5,
            col(122, 108, 84, 240),
        );
    }
    draw_text(
        "STARTER 10 · ZERO-MIRROR",
        pad + 14,
        pad + 14,
        14,
        col(245, 200, 108, 255),
    );
    let cols = 2;
    let gap = 8;
    let cw = (lw - 28 - gap) / cols;
    let ch = ((panel_h - 62 - gap * 4) / 5).clamp(44, 68);
    for (i, h) in starters.iter().enumerate() {
        let cx = pad + 14 + (i as i32 % cols) * (cw + gap);
        let cy = pad + 42 + (i as i32 / cols) * (ch + gap);
        let selected = h.id == cur.id;
        let bg = col(h.primary_rgb[0], h.primary_rgb[1], h.primary_rgb[2], 220);
        let brd = if selected {
            col(248, 204, 88, 255)
        } else {
            col(92, 108, 104, 210)
        };
        unsafe {
            r::DrawRectangleRounded(
                r::Rectangle {
                    x: cx as f32,
                    y: cy as f32,
                    width: cw as f32,
                    height: ch as f32,
                },
                0.14,
                4,
                bg,
            );
            r::DrawRectangleRoundedLinesEx(
                r::Rectangle {
                    x: cx as f32,
                    y: cy as f32,
                    width: cw as f32,
                    height: ch as f32,
                },
                0.14,
                4,
                if selected { 3.0 } else { 1.5 },
                brd,
            );
            r::DrawRectangle(cx + 2, cy + ch - 20, cw - 4, 18, col(12, 20, 20, 200));
        }
        draw_text(h.role.label(), cx + 7, cy + 6, 11, col(244, 244, 240, 235));
        draw_text(
            &format!("{} {}", h.id, h.name_en),
            cx + 6,
            cy + ch - 17,
            12,
            col(255, 255, 255, 255),
        );
    }

    // Right warm storybook parchment hero card
    let rw = (screen_w as f32 * 0.27).clamp(225.0, 320.0) as i32;
    let rx = screen_w - rw - pad;
    unsafe {
        r::DrawRectangleRounded(
            r::Rectangle {
                x: rx as f32,
                y: pad as f32,
                width: rw as f32,
                height: panel_h as f32,
            },
            0.05,
            6,
            col(235, 224, 200, 238),
        );
        r::DrawRectangleRoundedLinesEx(
            r::Rectangle {
                x: rx as f32,
                y: pad as f32,
                width: rw as f32,
                height: panel_h as f32,
            },
            0.05,
            6,
            2.5,
            col(118, 106, 86, 255),
        );
    }
    draw_text(
        &format!("{} · {}", cur.id, cur.name_en),
        rx + 16,
        pad + 18,
        22,
        col(26, 36, 34, 255),
    );
    draw_text(
        &format!(
            "{}  |  {} ACTIVES + {} PASSIVE",
            cur.role.label(),
            cur.active_count,
            cur.passive_count
        ),
        rx + 16,
        pad + 48,
        13,
        col(82, 74, 58, 255),
    );
    draw_text(
        &format!("Height: {:.2} m   Radius: {:.2} m", cur.height_m, cur.radius_m),
        rx + 16,
        pad + 86,
        14,
        col(36, 46, 44, 255),
    );
    draw_text(
        &format!(
            "Speed: {:.2} m/s   Stride: {:.2} m",
            cur.speed_mps, cur.full_stride_m
        ),
        rx + 16,
        pad + 112,
        14,
        col(36, 46, 44, 255),
    );
    draw_text(
        &format!("AA Range: {:.1} m  (< 9.2m Tower)", cur.aa_range_m),
        rx + 16,
        pad + 138,
        14,
        col(36, 46, 44, 255),
    );
    draw_text(
        &format!("GLSL VFX: {:?}", cur.vfx),
        rx + 16,
        pad + 164,
        14,
        col(14, 114, 118, 255),
    );
    draw_text(
        "LIVE 3D STAGE BACKDROP:",
        rx + 16,
        pad + 214,
        13,
        col(118, 72, 26, 255),
    );
    draw_text(
        "Pedestal: element 56_chime_pad.glb",
        rx + 16,
        pad + 236,
        13,
        col(58, 54, 44, 255),
    );
    draw_text(
        "Real-time 176m Emerald Gorge",
        rx + 16,
        pad + 256,
        13,
        col(58, 54, 44, 255),
    );

    // Golden Lock-In button
    let btn_y = pad + panel_h - 54;
    unsafe {
        r::DrawRectangleRounded(
            r::Rectangle {
                x: (rx + 16) as f32,
                y: btn_y as f32,
                width: (rw - 32) as f32,
                height: 40.0,
            },
            0.2,
            6,
            col(216, 152, 48, 255),
        );
        r::DrawRectangleRoundedLinesEx(
            r::Rectangle {
                x: (rx + 16) as f32,
                y: btn_y as f32,
                width: (rw - 32) as f32,
                height: 40.0,
            },
            0.2,
            6,
            2.0,
            col(255, 228, 156, 255),
        );
    }
    draw_text(
        "[A] LOCK IN & ENTER 5v5",
        rx + 36,
        btn_y + 12,
        14,
        col(28, 18, 6, 255),
    );

    // Footer gamepad prompt
    let fy = screen_h - 32;
    unsafe {
        r::DrawRectangle(0, fy - 4, screen_w, 36, col(10, 20, 20, 224));
    }
    draw_text(
        "[L1 / R1] Switch Starter Hero   [X] Return to Map Camera   [Start] 4:3 R36S Frame",
        pad,
        fy + 6,
        13,
        col(194, 220, 214, 255),
    );
}
