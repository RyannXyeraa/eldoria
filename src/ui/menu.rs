use macroquad::prelude::*;

use crate::art::*;
use crate::game::Mode;
use crate::settings::Settings;
use crate::ui::input::Input;
use crate::ui::widgets::*;

pub enum MenuAction {
    None,
    Start(Mode),
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Main,
    NewGame,
    Settings,
}

pub struct Menu {
    screen: Screen,
    t: f32,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            screen: Screen::Main,
            t: 0.0,
        }
    }

    pub fn frame(
        &mut self,
        input: &Input,
        art: &Art,
        settings: &mut Settings,
        dt: f32,
    ) -> MenuAction {
        self.t += dt;
        draw_backdrop(art, self.t);

        let sw = screen_width();
        let sh = screen_height();
        let mut action = MenuAction::None;

        let bw = sh * 0.75;
        let bh = sh * 0.115;
        let bx = (sw - bw) / 2.0;

        match self.screen {
            Screen::Main => {
                text_center_x("ELDORIA", sw / 2.0, sh * 0.27, sh * 0.19, gold());
                text_center_x(
                    "Petualangan fantasi 2D",
                    sw / 2.0,
                    sh * 0.35,
                    sh * 0.04,
                    Color::new(0.85, 0.9, 1.0, 0.95),
                );

                let mut y = sh * 0.43;
                if button(input, Rect::new(bx, y, bw, bh), "Mulai Game", true) {
                    self.screen = Screen::NewGame;
                }
                y += bh * 1.25;
                if button(input, Rect::new(bx, y, bw, bh), "Pengaturan", true) {
                    self.screen = Screen::Settings;
                }
                if !cfg!(target_os = "android") {
                    y += bh * 1.25;
                    if button(input, Rect::new(bx, y, bw, bh), "Keluar", true) {
                        action = MenuAction::Quit;
                    }
                }
            }
            Screen::NewGame => {
                text_center_x("Pilih Mode", sw / 2.0, sh * 0.2, sh * 0.1, gold());

                let ch = sh * 0.15;
                let mut y = sh * 0.27;
                for mode in [Mode::Creative, Mode::Survival, Mode::Hardcore] {
                    if card(input, Rect::new(bx, y, bw, ch), mode.name(), mode.desc()) {
                        action = MenuAction::Start(mode);
                    }
                    y += ch * 1.12;
                }

                if button(input, Rect::new(bx, y + ch * 0.05, bw, bh * 0.85), "Kembali", true) {
                    self.screen = Screen::Main;
                }
            }
            Screen::Settings => {
                if settings_panel(input, settings, "Pengaturan") {
                    self.screen = Screen::Main;
                }
            }
        }

        action
    }
}

/// Tombol besar dengan judul dan deskripsi.
fn card(input: &Input, r: Rect, title: &str, desc: &str) -> bool {
    let hot = input.touching(r);
    let fill = if hot {
        Color::new(0.32, 0.40, 0.62, 0.98)
    } else {
        Color::new(0.18, 0.22, 0.38, 0.96)
    };

    draw_rectangle(r.x, r.y, r.w, r.h, fill);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, Color::new(0.85, 0.83, 0.95, 1.0));

    let cx = r.x + r.w / 2.0;
    text_center_x(title, cx, r.y + r.h * 0.42, r.h * 0.34, WHITE);

    let size = r.h * 0.19;
    let w = text_width(desc, size);
    let size = if w > r.w * 0.94 { size * r.w * 0.94 / w } else { size };
    text_center_x(desc, cx, r.y + r.h * 0.78, size, Color::new(0.85, 0.9, 1.0, 0.95));

    input.tapped(r)
}

/// Panel pengaturan. Mengembalikan true kalau tombol "Kembali" ditekan.
pub fn settings_panel(input: &Input, s: &mut Settings, title: &str) -> bool {
    let sw = screen_width();
    let sh = screen_height();

    dim();
    let pw = (sh * 1.25).min(sw * 0.94);
    let ph = sh * 0.9;
    let px = (sw - pw) / 2.0;
    let py = (sh - ph) / 2.0;
    panel(Rect::new(px, py, pw, ph));

    text_center_x(title, sw / 2.0, py + sh * 0.11, sh * 0.07, gold());

    let rh = sh * 0.095;
    let bw = pw * 0.36;
    let label_x = px + pw * 0.06;
    let btn_x = px + pw - bw - pw * 0.06;
    let mut y = py + sh * 0.16;

    text_shadow("Tampilkan FPS", label_x, y + rh * 0.65, rh * 0.4, WHITE);
    let fps_label = if s.show_fps { "Ya" } else { "Tidak" };
    if button(input, Rect::new(btn_x, y, bw, rh), fps_label, true) {
        s.show_fps = !s.show_fps;
    }

    y += rh * 1.2;
    text_shadow("Ukuran kontrol", label_x, y + rh * 0.65, rh * 0.4, WHITE);
    if button(input, Rect::new(btn_x, y, bw, rh), s.ctrl_label(), true) {
        s.ctrl_size = (s.ctrl_size + 1) % 3;
    }

    y += rh * 1.2;
    text_shadow("Zoom kamera", label_x, y + rh * 0.65, rh * 0.4, WHITE);
    if button(input, Rect::new(btn_x, y, bw, rh), s.zoom_label(), true) {
        s.zoom = if s.zoom >= 1 { -1 } else { s.zoom + 1 };
    }

    y += rh * 1.2;
    text_shadow("Volume suara", label_x, y + rh * 0.65, rh * 0.4, WHITE);
    if button(input, Rect::new(btn_x, y, bw, rh), s.sound_label(), true) {
        s.sound = (s.sound + 1) % 4;
        crate::audio::set_volume(s.volume());
        crate::audio::play(crate::audio::Sfx::Pickup);
    }

    y += rh * 1.5;
    let back_w = pw * 0.5;
    button(input, Rect::new((sw - back_w) / 2.0, y, back_w, rh), "Kembali", true)
}

/// Latar menu: langit, rumput, pohon, hero berjalan, dan slime melompat.
fn draw_backdrop(art: &Art, t: f32) {
    let sw = screen_width();
    let sh = screen_height();

    // Langit bergradasi
    let strips = 24;
    for i in 0..strips {
        let f = i as f32 / strips as f32;
        let c = Color::new(0.08 + 0.30 * f, 0.12 + 0.36 * f, 0.26 + 0.30 * f, 1.0);
        draw_rectangle(
            0.0,
            sh * f,
            sw,
            sh / strips as f32 + 1.0,
            c,
        );
    }
    draw_circle(sw * 0.82, sh * 0.2, sh * 0.07, Color::new(1.0, 0.96, 0.78, 0.95));

    // Tanah
    let s = (sh / 100.0).round().max(3.0);
    let ts = TILE * s;
    let gy = (sh * 0.78 / ts).floor() * ts;

    let mut y = gy;
    let mut row = 0;
    while y < sh {
        let mut x = 0.0;
        let mut col = 0;
        while x < sw {
            let idx = match (col + row * 3) % 5 {
                0 | 3 => T_GRASS,
                1 => T_GRASS2,
                2 => T_FLOWER,
                _ => T_GRASS,
            };
            draw_texture_ex(
                &art.tiles[idx],
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(ts, ts)),
                    ..Default::default()
                },
            );
            x += ts;
            col += 1;
        }
        y += ts;
        row += 1;
    }

    // Pohon
    let mut tx = ts * 0.4;
    let mut k = 0;
    while tx < sw {
        if k % 3 != 1 {
            draw_texture_ex(
                &art.tree,
                tx,
                gy + ts * 0.5 - 24.0 * s,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(16.0 * s, 24.0 * s)),
                    ..Default::default()
                },
            );
        }
        tx += ts * 2.4;
        k += 1;
    }

    // Hero berjalan bolak-balik
    let span = sw * 0.5;
    let phase = (t * 0.12) % 2.0;
    let (hx, facing_right) = if phase < 1.0 {
        (sw * 0.2 + span * phase, true)
    } else {
        (sw * 0.2 + span * (2.0 - phase), false)
    };
    let frame = 1 + ((t * 6.0) as i32 % 2);
    draw_texture_ex(
        &art.hero,
        hx,
        gy + ts * 0.62 - 16.0 * s,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(16.0 * s, 16.0 * s)),
            source: Some(Rect::new(frame as f32 * 16.0, 32.0, 16.0, 16.0)),
            flip_x: facing_right,
            ..Default::default()
        },
    );

    // Slime melompat
    let hop = (t * 3.0).sin().abs() * s * 6.0;
    let sframe = if (t * 3.0).sin() > 0.0 { 1.0 } else { 0.0 };
    draw_texture_ex(
        &art.slime,
        sw * 0.82,
        gy + ts * 0.62 - 16.0 * s - hop,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(16.0 * s, 16.0 * s)),
            source: Some(Rect::new(sframe * 16.0, 0.0, 16.0, 16.0)),
            ..Default::default()
        },
    );
}
