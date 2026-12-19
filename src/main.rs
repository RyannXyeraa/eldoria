mod art;
mod entities;
mod game;
mod systems;
mod ui;
mod util;

use game::Game;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Eldoria".to_string(),
        fullscreen: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        let dt = get_frame_time().min(0.05);

        game.update(dt);
        game.draw();

        next_frame().await;
    }
}
