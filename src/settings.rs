#[derive(Clone)]
pub struct Settings {
    pub show_fps: bool,
    /// 0 = kecil, 1 = sedang, 2 = besar
    pub ctrl_size: i32,
    /// -1 = jauh, 0 = normal, 1 = dekat
    pub zoom: i32,
    /// 0 = hening ... 3 = keras
    pub sound: i32,
}

impl Settings {
    pub fn new() -> Self {
        Self {
            show_fps: false,
            ctrl_size: 1,
            zoom: 0,
            sound: 2,
        }
    }

    pub fn ctrl_scale(&self) -> f32 {
        match self.ctrl_size {
            0 => 0.85,
            2 => 1.2,
            _ => 1.0,
        }
    }

    pub fn ctrl_label(&self) -> &'static str {
        match self.ctrl_size {
            0 => "Kecil",
            2 => "Besar",
            _ => "Sedang",
        }
    }

    pub fn zoom_label(&self) -> &'static str {
        match self.zoom {
            -1 => "Jauh",
            1 => "Dekat",
            _ => "Normal",
        }
    }

    pub fn volume(&self) -> f32 {
        match self.sound {
            0 => 0.0,
            1 => 0.35,
            3 => 1.0,
            _ => 0.7,
        }
    }

    pub fn sound_label(&self) -> &'static str {
        match self.sound {
            0 => "Mati",
            1 => "Pelan",
            3 => "Keras",
            _ => "Sedang",
        }
    }
}
