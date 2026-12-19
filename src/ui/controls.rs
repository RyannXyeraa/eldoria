use macroquad::prelude::*;

const MOUSE_ID: u64 = u64::MAX;

#[derive(Clone, Copy)]
struct Pointer {
    id: u64,
    pos: Vec2,
    started: bool,
    ended: bool,
}

/// Kumpulkan semua sentuhan layar (Android) atau mouse (desktop).
fn pointers() -> Vec<Pointer> {
    let mut list = Vec::new();

    let t = touches();
    let has_touch = !t.is_empty();

    for touch in t {
        list.push(Pointer {
            id: touch.id,
            pos: touch.position,
            started: touch.phase == TouchPhase::Started,
            ended: touch.phase == TouchPhase::Ended || touch.phase == TouchPhase::Cancelled,
        });
    }

    // Di Android mouse bisa ikut ter-simulasi dari sentuhan, jadi hanya dipakai di desktop.
    if !has_touch {
        let (mx, my) = mouse_position();
        let pos = vec2(mx, my);

        if is_mouse_button_pressed(MouseButton::Left) {
            list.push(Pointer {
                id: MOUSE_ID,
                pos,
                started: true,
                ended: false,
            });
        } else if is_mouse_button_released(MouseButton::Left) {
            list.push(Pointer {
                id: MOUSE_ID,
                pos,
                started: false,
                ended: true,
            });
        } else if is_mouse_button_down(MouseButton::Left) {
            list.push(Pointer {
                id: MOUSE_ID,
                pos,
                started: false,
                ended: false,
            });
        }
    }

    list
}

fn stick_radius() -> f32 {
    screen_height() * 0.13
}

fn default_stick_center() -> Vec2 {
    vec2(screen_height() * 0.27, screen_height() * 0.74)
}

fn attack_button() -> (Vec2, f32) {
    (
        vec2(screen_width() - screen_height() * 0.2, screen_height() * 0.74),
        screen_height() * 0.11,
    )
}

/// Joystick melayang di sisi kiri + tombol serang di sisi kanan.
pub struct Controls {
    stick_id: Option<u64>,
    stick_origin: Vec2,
    stick_pos: Vec2,
    attack_id: Option<u64>,
    pub direction: Vec2,
    pub attack_pressed: bool,
}

impl Controls {
    pub fn new() -> Self {
        Self {
            stick_id: None,
            stick_origin: Vec2::ZERO,
            stick_pos: Vec2::ZERO,
            attack_id: None,
            direction: Vec2::ZERO,
            attack_pressed: false,
        }
    }

    pub fn update(&mut self) {
        self.attack_pressed = false;

        let ptrs = pointers();
        let sw = screen_width();
        let (attack_center, attack_radius) = attack_button();

        // Lanjutkan / lepas sentuhan yang sedang dilacak
        if let Some(id) = self.stick_id {
            match ptrs.iter().find(|p| p.id == id) {
                Some(p) if !p.ended => self.stick_pos = p.pos,
                _ => self.stick_id = None,
            }
        }

        if let Some(id) = self.attack_id {
            match ptrs.iter().find(|p| p.id == id) {
                Some(p) if !p.ended => {}
                _ => self.attack_id = None,
            }
        }

        // Sentuhan baru
        for p in &ptrs {
            if !p.started || Some(p.id) == self.stick_id || Some(p.id) == self.attack_id {
                continue;
            }

            if p.pos.distance(attack_center) <= attack_radius * 1.3 {
                if self.attack_id.is_none() {
                    self.attack_id = Some(p.id);
                    self.attack_pressed = true;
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
            let r = stick_radius();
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

        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::J) {
            self.attack_pressed = true;
        }

        self.direction = dir;
    }

    pub fn draw(&self) {
        let r = stick_radius();
        let active = self.stick_id.is_some();

        let base = if active {
            self.stick_origin
        } else {
            default_stick_center()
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

        // Tombol serang
        let (c, ar) = attack_button();
        let pressed = self.attack_id.is_some();
        let fill = if pressed {
            Color::new(0.95, 0.45, 0.35, 0.75)
        } else {
            Color::new(0.10, 0.12, 0.18, 0.45)
        };

        draw_circle(c.x, c.y, ar, fill);
        draw_circle_lines(c.x, c.y, ar, 3.0, Color::new(0.95, 0.90, 0.85, 0.85));

        // Ikon pedang
        let k = ar * 0.42;
        draw_line(
            c.x - k,
            c.y + k,
            c.x + k,
            c.y - k,
            ar * 0.14,
            Color::new(0.92, 0.95, 1.0, 0.95),
        );
        draw_line(
            c.x - k * 0.75,
            c.y - k * 0.05,
            c.x + k * 0.05,
            c.y + k * 0.75,
            ar * 0.10,
            Color::new(0.95, 0.75, 0.3, 0.95),
        );
    }
}
