use macroquad::prelude::*;

/// Kamera dengan skala bilangan bulat. Posisi dunia TIDAK dibulatkan ke piksel dunia
/// (hanya ke piksel layar), sehingga gerakan dan kamera terlihat halus, sementara
/// sprite tetap tajam karena filter nearest.
pub struct View {
    pub scale: f32,
    /// Pojok kiri-atas layar dalam koordinat dunia.
    pub origin: Vec2,
    /// Ukuran area pandang dalam piksel dunia.
    pub size: Vec2,
}

impl View {
    pub fn new(cam_center: Vec2, map_px: Vec2, scale: f32) -> View {
        let sw = screen_width();
        let sh = screen_height();

        let size = vec2(sw / scale, sh / scale);
        let mut origin = cam_center - size / 2.0;

        origin.x = if map_px.x <= size.x {
            (map_px.x - size.x) / 2.0
        } else {
            origin.x.clamp(0.0, map_px.x - size.x)
        };

        origin.y = if map_px.y <= size.y {
            (map_px.y - size.y) / 2.0
        } else {
            origin.y.clamp(0.0, map_px.y - size.y)
        };

        View {
            scale,
            origin,
            size,
        }
    }

    /// Koordinat layar (dibulatkan ke piksel layar supaya tidak buram).
    pub fn to_screen(&self, p: Vec2) -> Vec2 {
        ((p - self.origin) * self.scale).round()
    }

    /// Gambar sebagian tekstur (sprite sheet) di posisi dunia.
    pub fn sprite(&self, tex: &Texture2D, src: Rect, pos: Vec2, flip_x: bool, color: Color) {
        let s = self.to_screen(pos);

        draw_texture_ex(
            tex,
            s.x,
            s.y,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(src.w * self.scale, src.h * self.scale)),
                source: Some(src),
                flip_x,
                ..Default::default()
            },
        );
    }

    /// Gambar seluruh tekstur di posisi dunia.
    pub fn image(&self, tex: &Texture2D, pos: Vec2) {
        let s = self.to_screen(pos);

        draw_texture_ex(
            tex,
            s.x,
            s.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(tex.width() * self.scale, tex.height() * self.scale)),
                ..Default::default()
            },
        );
    }

    /// Persegi berwarna dalam koordinat dunia.
    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let s = self.to_screen(vec2(x, y));
        draw_rectangle(s.x, s.y, w * self.scale, h * self.scale, color);
    }

    /// Bayangan bergaya pixel di kaki entitas.
    pub fn shadow(&self, feet: Vec2) {
        let x = feet.x;
        let y = feet.y;
        let c = Color::new(0.0, 0.0, 0.0, 0.30);

        self.fill(x - 3.0, y - 3.0, 6.0, 1.0, c);
        self.fill(x - 5.0, y - 2.0, 10.0, 3.0, c);
        self.fill(x - 3.0, y + 1.0, 6.0, 1.0, c);
    }
}
