use macroquad::prelude::*;

use crate::art::Art;
use crate::items::{Item, Stack};
use crate::ui::widgets::text_shadow;

/// Posisi semua elemen HUD dan tombol sentuh (dihitung dari ukuran layar).
pub struct Layout {
    /// Piksel layar per piksel art untuk elemen HUD.
    pub px: f32,
    pub stick_center: Vec2,
    pub stick_radius: f32,
    pub action_c: Vec2,
    pub action_r: f32,
    pub place_c: Vec2,
    pub place_r: f32,
    pub pause: Rect,
    pub bag: Rect,
    pub hotbar: Vec<Rect>,
}

impl Layout {
    pub fn new(cs: f32) -> Layout {
        let sw = screen_width();
        let sh = screen_height();
        let m = sh * 0.025;

        let btn = sh * 0.085;
        let pause = Rect::new(sw - m - btn, m, btn, btn);
        let bag = Rect::new(sw - m - btn * 2.0 - m * 0.6, m, btn, btn);

        let slot = sh * 0.095;
        let gap = sh * 0.010;
        let total = 6.0 * slot + 5.0 * gap;
        let x0 = (sw - total) / 2.0;
        let mut hotbar = Vec::new();
        for i in 0..6 {
            hotbar.push(Rect::new(
                x0 + i as f32 * (slot + gap),
                sh - m - slot,
                slot,
                slot,
            ));
        }

        let action_r = sh * 0.11 * cs;
        let action_c = vec2(sw - sh * 0.09 - action_r, sh - sh * 0.08 - action_r);
        let place_r = action_r * 0.68;
        let place_c = vec2(
            action_c.x - action_r - place_r * 0.9,
            action_c.y + action_r * 0.3,
        );

        let stick_radius = sh * 0.13 * cs;
        let stick_center = vec2(
            sh * 0.09 + stick_radius,
            sh - sh * 0.08 - stick_radius,
        );

        Layout {
            px: (sh / 160.0).round().max(2.0),
            stick_center,
            stick_radius,
            action_c,
            action_r,
            place_c,
            place_r,
            pause,
            bag,
            hotbar,
        }
    }

    /// Titik ini milik tombol HUD (tidak boleh memulai joystick).
    pub fn blocked(&self, p: Vec2) -> bool {
        self.pause.contains(p) || self.bag.contains(p) || self.hotbar.iter().any(|r| r.contains(p))
    }
}

pub fn draw_icon(art: &Art, item: Item, x: f32, y: f32, size: f32) {
    draw_texture_ex(
        &art.items[item.index()],
        x,
        y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            ..Default::default()
        },
    );
}

pub fn draw_slot(art: &Art, r: Rect, stack: Option<Stack>, selected: bool, show_count: bool) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.07, 0.08, 0.13, 0.85));

    if selected {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 5.0, Color::new(1.0, 0.84, 0.38, 1.0));
    } else {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.62, 0.62, 0.76, 0.9));
    }

    if let Some(st) = stack {
        let size = r.w * 0.72;
        draw_icon(
            art,
            st.item,
            r.x + (r.w - size) / 2.0,
            r.y + (r.h - size) / 2.0,
            size,
        );

        if show_count && st.count > 1 {
            let text = format!("{}", st.count);
            let fs = r.h * 0.3;
            let w = measure_text(&text, None, fs as u16, 1.0).width;
            text_shadow(
                &text,
                r.x + r.w - w - r.w * 0.08,
                r.y + r.h - r.h * 0.1,
                fs,
                WHITE,
            );
        }
    }
}

pub fn draw_hearts(art: &Art, hp: i32, max_hp: i32, px: f32, x: f32, y: f32) {
    for i in 0..max_hp {
        let src_x = if i < hp { 0.0 } else { 12.0 };

        draw_texture_ex(
            &art.hearts,
            x + i as f32 * 10.0 * px,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(12.0 * px, 12.0 * px)),
                source: Some(Rect::new(src_x, 0.0, 12.0, 12.0)),
                ..Default::default()
            },
        );
    }
}

/// Bar lapar: 10 paha ayam, tiap ikon = 2 poin.
pub fn draw_hunger(art: &Art, hunger: f32, max: f32, px: f32, x: f32, y: f32) {
    let n = (max / 2.0) as i32;
    for i in 0..n {
        let v = hunger - i as f32 * 2.0;
        let full = v >= 1.0;
        let src_x = if full { 0.0 } else { 12.0 };
        // Ikon setengah: digambar penuh tapi lebih redup
        let tint = if !full && v > 0.0 {
            Color::new(1.0, 0.85, 0.6, 1.0)
        } else {
            WHITE
        };
        let src_x = if v > 0.0 { 0.0 } else { src_x };

        draw_texture_ex(
            &art.hunger,
            x + i as f32 * 10.0 * px,
            y,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(12.0 * px, 12.0 * px)),
                source: Some(Rect::new(src_x, 0.0, 12.0, 12.0)),
                ..Default::default()
            },
        );
    }
}
