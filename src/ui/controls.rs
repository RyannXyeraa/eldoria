use macroquad::prelude::*;

use crate::ui::hud::Layout;
use crate::ui::input::Pointer;

/// Kembalikan posisi sentuhan yang sedang dilacak, atau lepas pelacakan kalau sudah selesai.
fn track(id: &mut Option<u64>, ptrs: &[Pointer]) -> Option<Vec2> {
    if let Some(i) = *id {
        match ptrs.iter().find(|p| p.id == i) {
            Some(p) if !p.ended => return Some(p.pos),
            _ => *id = None,
        }
    }
    None
}

/// Joystick melayang di kiri + tombol aksi/taruh di kanan.
pub struct Controls {
    stick_id: Option<u64>,
    stick_origin: Vec2,
    stick_pos: Vec2,
    action_id: Option<u64>,
    place_id: Option<u64>,
    pub direction: Vec2,
    pub action_pressed: bool,
    pub action_held: bool,
    pub action_released: bool,
    pub place_pressed: bool,
    pub place_held: bool,
}

impl Controls {
    pub fn new() -> Self {
        Self {
            stick_id: None,
            stick_origin: Vec2::ZERO,
            stick_pos: Vec2::ZERO,
            action_id: None,
            place_id: None,
            direction: Vec2::ZERO,
            action_pressed: false,
            action_held: false,
            action_released: false,
            place_pressed: false,
            place_held: false,
        }
    }

    /// Lepas semua sentuhan (dipanggil saat menu/overlay terbuka).
    pub fn release(&mut self) {
        self.stick_id = None;
        self.action_id = None;
        self.place_id = None;
        self.direction = Vec2::ZERO;
        self.action_pressed = false;
        self.action_held = false;
        self.action_released = false;
        self.place_pressed = false;
        self.place_held = false;
    }

    pub fn update(&mut self, ptrs: &[Pointer], layout: &Layout) {
        let was_held = self.action_held;
        self.action_pressed = false;
        self.place_pressed = false;

        if let Some(pos) = track(&mut self.stick_id, ptrs) {
            self.stick_pos = pos;
        }
        track(&mut self.action_id, ptrs);
        track(&mut self.place_id, ptrs);

        let sw = screen_width();

        for p in ptrs {
            if !p.started {
                continue;
            }
            let tracked = Some(p.id) == self.stick_id
                || Some(p.id) == self.action_id
                || Some(p.id) == self.place_id;
            if tracked || layout.blocked(p.pos) {
                continue;
            }

            if p.pos.distance(layout.action_c) <= layout.action_r * 1.25 {
                if self.action_id.is_none() {
                    self.action_id = Some(p.id);
                    self.action_pressed = true;
                }
            } else if p.pos.distance(layout.place_c) <= layout.place_r * 1.3 {
                if self.place_id.is_none() {
                    self.place_id = Some(p.id);
                    self.place_pressed = true;
                }
            } else if p.pos.x < sw * 0.55 && self.stick_id.is_none() {
                self.stick_id = Some(p.id);
                self.stick_origin = p.pos;
                self.stick_pos = p.pos;
            }
        }

        // Arah dari joystick
        let mut dir = Vec2::ZERO;
        if self.stick_id.is_some() {
            let r = layout.stick_radius;
            let d = (self.stick_pos - self.stick_origin) / r;

            if d.length() > 1.0 {
                // Pusat joystick ikut bergeser kalau digeser terlalu jauh
                self.stick_origin = self.stick_pos - d.normalize() * r;
                dir = d.normalize();
            } else if d.length() >= 0.18 {
                dir = d;
            }
        }

        // Keyboard untuk tes di PC
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }
        if dir.length() > 1.0 {
            dir = dir.normalize();
        }
        self.direction = dir;

        let key_action = is_key_down(KeyCode::Space) || is_key_down(KeyCode::J);
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::J) {
            self.action_pressed = true;
        }
        if is_key_pressed(KeyCode::F) {
            self.place_pressed = true;
        }

        self.action_held = self.action_id.is_some() || key_action;
        self.action_released = was_held && !self.action_held;
        self.place_held = self.place_id.is_some();
    }

    pub fn draw_stick(&self, layout: &Layout) {
        let r = layout.stick_radius;
        let active = self.stick_id.is_some();

        let base = if active {
            self.stick_origin
        } else {
            layout.stick_center
        };
        let alpha = if active { 1.0 } else { 0.45 };

        draw_circle(base.x, base.y, r, Color::new(0.10, 0.12, 0.18, 0.35 * alpha));
        draw_circle_lines(
            base.x,
            base.y,
            r,
            3.0,
            Color::new(0.85, 0.86, 0.92, 0.7 * alpha),
        );

        let knob = if active {
            let d = self.stick_pos - self.stick_origin;
            base + if d.length() > r { d.normalize() * r } else { d }
        } else {
            base
        };
        draw_circle(
            knob.x,
            knob.y,
            r * 0.42,
            Color::new(0.80, 0.82, 0.92, 0.75 * alpha),
        );
    }
}
