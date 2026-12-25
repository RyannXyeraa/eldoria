use macroquad::prelude::*;

use crate::art::Art;
use crate::game::Game;
use crate::settings::Settings;
use crate::ui::input::Input;
use crate::ui::menu::{Menu, MenuAction};

enum Scene {
    Menu,
    Playing(Box<Game>),
}

/// Aplikasi tingkat atas: menu utama <-> permainan.
pub struct App {
    art: Art,
    settings: Settings,
    menu: Menu,
    scene: Scene,
}

impl App {
    pub fn new() -> Self {
        Self {
            art: Art::new(),
            settings: Settings::new(),
            menu: Menu::new(),
            scene: Scene::Menu,
        }
    }

    pub fn frame(&mut self, dt: f32) {
        crate::audio::set_volume(self.settings.volume());
        let input = Input::new();
        let mut next: Option<Scene> = None;

        match &mut self.scene {
            Scene::Menu => {
                clear_background(BLACK);
                match self.menu.frame(&input, &self.art, &mut self.settings, dt) {
                    MenuAction::Start(mode) => {
                        next = Some(Scene::Playing(Box::new(Game::new(mode))));
                    }
                    MenuAction::Quit => std::process::exit(0),
                    MenuAction::None => {}
                }
            }
            Scene::Playing(game) => {
                if game.frame(dt, &input, &mut self.settings, &self.art) {
                    next = Some(Scene::Menu);
                }
            }
        }

        if let Some(scene) = next {
            if matches!(scene, Scene::Menu) {
                self.menu = Menu::new();
            }
            self.scene = scene;
        }
    }
}
