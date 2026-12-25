use macroquad::prelude::*;

use crate::ui::input::Input;

pub fn gold() -> Color {
    Color::new(1.0, 0.84, 0.38, 1.0)
}

pub fn text_width(text: &str, size: f32) -> f32 {
    measure_text(text, None, size as u16, 1.0).width
}

pub fn text_shadow(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let o = (size * 0.06).max(1.0);
    draw_text(text, x + o, y + o, size, Color::new(0.0, 0.0, 0.0, color.a * 0.7));
    draw_text(text, x, y, size, color);
}

/// Teks di tengah horizontal pada titik `cx`.
pub fn text_center_x(text: &str, cx: f32, y: f32, size: f32, color: Color) {
    let w = text_width(text, size);
    text_shadow(text, cx - w / 2.0, y, size, color);
}

/// Teks di tengah rect (otomatis dikecilkan kalau terlalu lebar).
pub fn text_in_rect(r: Rect, text: &str, size: f32, color: Color) {
    let mut s = size;
    let w = text_width(text, s);
    if w > r.w * 0.92 {
        s = s * r.w * 0.92 / w;
    }
    let w = text_width(text, s);
    text_shadow(
        text,
        r.x + (r.w - w) / 2.0,
        r.y + r.h / 2.0 + s * 0.32,
        s,
        color,
    );
}

pub fn dim() {
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.0, 0.0, 0.0, 0.62),
    );
}

pub fn panel(r: Rect) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.08, 0.09, 0.15, 0.96));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0, Color::new(0.78, 0.74, 0.92, 1.0));
    draw_rectangle_lines(
        r.x + 7.0,
        r.y + 7.0,
        r.w - 14.0,
        r.h - 14.0,
        1.5,
        Color::new(0.45, 0.43, 0.62, 1.0),
    );
}

pub fn button(input: &Input, r: Rect, label: &str, enabled: bool) -> bool {
    let hot = enabled && input.touching(r);

    let fill = if !enabled {
        Color::new(0.12, 0.12, 0.16, 0.92)
    } else if hot {
        Color::new(0.32, 0.40, 0.62, 0.98)
    } else {
        Color::new(0.18, 0.22, 0.38, 0.96)
    };

    draw_rectangle(r.x, r.y, r.w, r.h, fill);
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        (r.h * 0.06).max(2.0),
        Color::new(1.0, 1.0, 1.0, if enabled { 0.18 } else { 0.06 }),
    );
    draw_rectangle_lines(
        r.x,
        r.y,
        r.w,
        r.h,
        3.0,
        if enabled {
            Color::new(0.85, 0.83, 0.95, 1.0)
        } else {
            Color::new(0.4, 0.4, 0.5, 1.0)
        },
    );

    let tc = if enabled {
        WHITE
    } else {
        Color::new(0.6, 0.6, 0.66, 1.0)
    };
    text_in_rect(r, label, r.h * 0.42, tc);

    let hit = enabled && input.tapped(r);
    if hit {
        crate::audio::play(crate::audio::Sfx::Click);
    }
    hit
}

/// Pecah teks menjadi beberapa baris sesuai lebar maksimum.
pub fn wrap_lines(text: &str, max_w: f32, size: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current, word)
        };

        if text_width(&candidate, size) > max_w && !current.is_empty() {
            lines.push(current);
            current = word.to_string();
        } else {
            current = candidate;
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
