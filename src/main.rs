mod app;
mod art;
mod audio;
mod entities;
mod game;
mod items;
mod settings;
mod systems;
mod ui;
mod util;

use app::App;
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
    audio::init().await;
    let mut app = App::new();

    loop {
        let dt = get_frame_time().min(0.05);

        app.frame(dt);

        next_frame().await;
    }
}
