pub mod world;

use macroquad::prelude::*;

use crate::entities::player::Player;
use crate::ui::joystick;

pub struct Game {
    player: Player,
}

impl Game {
    pub fn new() -> Self {
        Self {
            player: Player::new(vec2(screen_width() / 2.0, screen_height() / 2.0)),
        }
    }

    pub fn update(&mut self, dt: f32) {
        let direction = joystick::get_direction();

        self.player.update(direction, dt);
    }

    pub fn draw(&self) {
        clear_background(BLACK);

        world::draw_world();
        self.player.draw();

        joystick::draw_joystick();

        draw_text("ELDORIA - PROTOTYPE", 20.0, 35.0, 24.0, WHITE);

        draw_text(&format!("FPS: {}", get_fps()), 20.0, 60.0, 18.0, WHITE);
    }
}
