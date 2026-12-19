use macroquad::prelude::*;

use crate::art::Art;
use crate::game::map::Map;
use crate::game::view::View;

const MAX_HP: i32 = 3;

pub struct Slime {
    /// Titik kaki slime.
    pub pos: Vec2,
    pub alive: bool,
    home: Vec2,
    hp: i32,
    respawn: f32,
    knock: Vec2,
    wander_dir: Vec2,
    wander_t: f32,
    anim: f32,
    flash: f32,
}

impl Slime {
    pub fn new(home: Vec2) -> Self {
        Self {
            pos: home,
            alive: true,
            home,
            hp: MAX_HP,
            respawn: 0.0,
            knock: Vec2::ZERO,
            wander_dir: Vec2::ZERO,
            wander_t: rand::gen_range(0.2, 2.0),
            anim: rand::gen_range(0.0, 3.0),
            flash: 0.0,
        }
    }

    pub fn update(&mut self, player_pos: Vec2, player_alive: bool, map: &Map, dt: f32) {
        self.flash = (self.flash - dt).max(0.0);

        if !self.alive {
            self.respawn -= dt;
            let player_far = !player_alive || self.home.distance(player_pos) > 110.0;
            if self.respawn <= 0.0 && player_far {
                self.alive = true;
                self.hp = MAX_HP;
                self.pos = self.home;
                self.knock = Vec2::ZERO;
            }
            return;
        }

        self.anim += dt;
        self.wander_t -= dt;

        let to_player = player_pos - self.pos;
        let dist = to_player.length();

        let dir;
        let speed;

        if player_alive && dist < 72.0 && self.pos.distance(self.home) < 140.0 {
            // Kejar pemain
            dir = to_player / dist.max(0.001);
            speed = 34.0;
        } else {
            if self.wander_t <= 0.0 {
                self.wander_t = rand::gen_range(1.0, 2.5);
                if rand::gen_range(0, 3) == 0 {
                    self.wander_dir = Vec2::ZERO;
                } else {
                    let a = rand::gen_range(0.0, std::f32::consts::TAU);
                    self.wander_dir = vec2(a.cos(), a.sin());
                }
            }

            let to_home = self.home - self.pos;
            dir = if to_home.length() > 64.0 {
                to_home.normalize_or_zero()
            } else {
                self.wander_dir
            };
            speed = 12.0;
        }

        // Slime bergerak sambil melompat-lompat kecil
        let hop = (self.anim * 6.0).sin().max(0.0);
        let delta = dir * speed * (0.2 + hop * 1.2) * dt + self.knock * dt;
        self.knock *= (1.0 - 8.0 * dt).max(0.0);

        self.pos = map.move_entity(self.pos, delta, 5.0, 4.0);
    }

    /// Mengembalikan true kalau slime mati.
    pub fn hurt(&mut self, dmg: i32, from_dir: Vec2) -> bool {
        self.hp -= dmg;
        self.flash = 0.14;
        self.knock = from_dir * 150.0;

        if self.hp <= 0 {
            self.alive = false;
            self.respawn = 12.0;
            return true;
        }
        false
    }

    pub fn draw(&self, view: &View, art: &Art) {
        if !self.alive {
            return;
        }

        view.shadow(self.pos);

        let frame = if (self.anim * 6.0).sin() > 0.0 { 1 } else { 0 };
        let src = Rect::new((frame * 16) as f32, 0.0, 16.0, 16.0);

        let color = if self.flash > 0.0 {
            Color::new(1.0, 0.45, 0.45, 1.0)
        } else {
            WHITE
        };

        view.sprite(&art.slime, src, self.pos - vec2(8.0, 15.0), false, color);
    }
}
