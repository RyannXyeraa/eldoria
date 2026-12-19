use macroquad::prelude::*;

use crate::art::Art;
use crate::entities::player::Player;
use crate::ui::controls::Controls;

fn text_shadow(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(
        text,
        x + 2.0,
        y + 2.0,
        size,
        Color::new(0.0, 0.0, 0.0, color.a * 0.7),
    );
    draw_text(text, x, y, size, color);
}

fn text_centered(text: &str, y: f32, size: f32, color: Color) {
    let d = measure_text(text, None, size as u16, 1.0);
    text_shadow(text, (screen_width() - d.width) / 2.0, y, size, color);
}

pub fn draw(
    art: &Art,
    player: &Player,
    controls: &Controls,
    scale: f32,
    kills: u32,
    time: f64,
) {
    let sw = screen_width();
    let sh = screen_height();
    let m = 3.0 * scale;

    controls.draw();

    // Hati
    for i in 0..player.max_hp {
        let src_x = if i < player.hp { 0.0 } else { 12.0 };

        draw_texture_ex(
            &art.hearts,
            m + i as f32 * 10.0 * scale,
            m,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(12.0 * scale, 12.0 * scale)),
                source: Some(Rect::new(src_x, 0.0, 12.0, 12.0)),
                ..Default::default()
            },
        );
    }

    text_shadow(
        &format!("Slime: {}", kills),
        m,
        m + 12.0 * scale + 5.0 * scale,
        5.0 * scale,
        WHITE,
    );

    let fps = format!("{} FPS", get_fps());
    let fps_size = 3.5 * scale;
    let d = measure_text(&fps, None, fps_size as u16, 1.0);
    text_shadow(
        &fps,
        sw - d.width - m,
        m + fps_size,
        fps_size,
        Color::new(1.0, 1.0, 1.0, 0.6),
    );

    // Petunjuk singkat di awal permainan
    if time < 8.0 {
        let a = if time < 6.0 {
            1.0
        } else {
            ((8.0 - time) / 2.0) as f32
        };

        text_centered(
            "Geser di kiri untuk bergerak, tombol pedang untuk menyerang",
            sh * 0.2,
            4.5 * scale,
            Color::new(1.0, 1.0, 1.0, a),
        );
        text_centered(
            "(PC: WASD + Spasi)",
            sh * 0.2 + 6.0 * scale,
            3.5 * scale,
            Color::new(0.85, 0.9, 1.0, a * 0.8),
        );
    }

    // Layar kalah
    if player.is_dead() {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.55));
        text_centered("Kamu tumbang...", sh * 0.48, 9.0 * scale, WHITE);
        text_centered(
            "Bangkit sebentar lagi",
            sh * 0.48 + 8.0 * scale,
            4.5 * scale,
            Color::new(0.85, 0.9, 1.0, 0.9),
        );
    }
}
