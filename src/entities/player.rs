use macroquad::prelude::*;

pub struct Player {
    pub position: Vec2,
    pub speed: f32,
}

impl Player {
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            speed: 220.0,
        }
    }

    pub fn update(&mut self, direction: Vec2, dt: f32) {
        self.position += direction * self.speed * dt;

        // Keep player inside the screen for this prototype.
        self.position.x = self.position.x.clamp(20.0, screen_width() - 20.0);

        self.position.y = self.position.y.clamp(20.0, screen_height() - 20.0);
    }

    pub fn draw(&self) {
        let x = self.position.x;
        let y = self.position.y;

        // Shadow
        draw_ellipse(
            x,
            y + 12.0,
            14.0,
            6.0,
            0.0,
            Color::from_rgba(25, 45, 35, 130),
        );

        // Body
        draw_rectangle(
            x - 10.0,
            y - 10.0,
            20.0,
            24.0,
            Color::from_rgba(70, 85, 160, 255),
        );

        // Head
        draw_rectangle(
            x - 9.0,
            y - 22.0,
            18.0,
            15.0,
            Color::from_rgba(235, 190, 145, 255),
        );

        // Hair
        draw_rectangle(
            x - 10.0,
            y - 24.0,
            20.0,
            7.0,
            Color::from_rgba(75, 45, 35, 255),
        );

        // Feet
        draw_rectangle(x - 9.0, y + 12.0, 7.0, 5.0, DARKBROWN);

        draw_rectangle(x + 2.0, y + 12.0, 7.0, 5.0, DARKBROWN);
    }
}
