use macroquad::prelude::*;

const MOUSE_ID: u64 = u64::MAX;

#[derive(Clone, Copy)]
pub struct Pointer {
    pub id: u64,
    pub pos: Vec2,
    pub started: bool,
    pub ended: bool,
}

/// Snapshot sentuhan / mouse untuk satu frame.
pub struct Input {
    pub pointers: Vec<Pointer>,
}

impl Input {
    pub fn new() -> Self {
        Self {
            pointers: collect(),
        }
    }

    /// Ada sentuhan baru (baru menyentuh layar) di dalam rect.
    pub fn tapped(&self, r: Rect) -> bool {
        self.pointers.iter().any(|p| p.started && r.contains(p.pos))
    }

    /// Ada jari yang sedang menekan di dalam rect.
    pub fn touching(&self, r: Rect) -> bool {
        self.pointers.iter().any(|p| !p.ended && r.contains(p.pos))
    }
}

fn collect() -> Vec<Pointer> {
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

    // Di Android mouse ikut ter-simulasi dari sentuhan, jadi hanya dipakai kalau tidak ada sentuhan.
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
