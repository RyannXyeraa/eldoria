use macroquad::prelude::*;

use crate::art::Art;
use crate::game::map::Map;
use crate::game::view::View;
use crate::items::Item;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnimalKind {
    Rabbit,
    Deer,
}

pub struct Animal {
    pub kind: AnimalKind,
    /// Titik kaki hewan.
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
    face_right: bool,
    fleeing: f32,
}

impl Animal {
    pub fn new(kind: AnimalKind, home: Vec2) -> Self {
        Self {
            kind,
            pos: home,
            alive: true,
            home,
            hp: Self::max_hp(kind),
            respawn: 0.0,
            knock: Vec2::ZERO,
            wander_dir: Vec2::ZERO,
            wander_t: rand::gen_range(0.2, 2.0),
            anim: rand::gen_range(0.0, 3.0),
            flash: 0.0,
            face_right: false,
            fleeing: 0.0,
        }
    }

    fn max_hp(kind: AnimalKind) -> i32 {
        match kind {
            AnimalKind::Rabbit => 2,
            AnimalKind::Deer => 4,
        }
    }

    /// Hasil buruan: (item, jumlah).
    pub fn drops(&self) -> (Item, u16) {
        match self.kind {
            AnimalKind::Rabbit => (Item::RawMeat, 1),
            AnimalKind::Deer => (Item::RawMeat, 2),
        }
    }

    pub fn update(&mut self, player_pos: Vec2, player_alive: bool, map: &Map, dt: f32) {
        self.flash = (self.flash - dt).max(0.0);

        if !self.alive {
            self.respawn -= dt;
            if self.respawn <= 0.0 && (!player_alive || self.home.distance(player_pos) > 120.0) {
                self.alive = true;
                self.hp = Self::max_hp(self.kind);
                self.pos = self.home;
                self.knock = Vec2::ZERO;
            }
            return;
        }

        self.anim += dt;
        self.wander_t -= dt;
        self.fleeing = (self.fleeing - dt).max(0.0);

        let (scare, run_speed) = match self.kind {
            AnimalKind::Rabbit => (52.0, 58.0),
            AnimalKind::Deer => (64.0, 50.0),
        };

        let away = self.pos - player_pos;
        let dist = away.length();

        let dir;
        let speed;

        if player_alive && dist < scare {
            self.fleeing = 1.2;
        }

        if self.fleeing > 0.0 {
            // Lari menjauh; kalau terhalang, belok sedikit
            let base = if dist > 0.01 { away / dist } else { vec2(1.0, 0.0) };
            let side = vec2(-base.y, base.x) * (0.5 * (self.anim * 3.0).sin());
            dir = (base + side).normalize_or_zero();
            speed = run_speed;
        } else {
            if self.wander_t <= 0.0 {
                self.wander_t = rand::gen_range(1.2, 3.2);
                if rand::gen_range(0, 3) == 0 {
                    self.wander_dir = Vec2::ZERO;
                } else {
                    let a = rand::gen_range(0.0, std::f32::consts::TAU);
                    self.wander_dir = vec2(a.cos(), a.sin());
                }
            }

            let to_home = self.home - self.pos;
            dir = if to_home.length() > 90.0 {
                to_home.normalize_or_zero()
            } else {
                self.wander_dir
            };
            speed = 9.0;
        }

        // Kelinci bergerak dengan lompatan
        let mult = match self.kind {
            AnimalKind::Rabbit if self.fleeing > 0.0 => 0.3 + (self.anim * 11.0).sin().max(0.0) * 1.4,
            AnimalKind::Rabbit => 0.4 + (self.anim * 6.0).sin().max(0.0),
            AnimalKind::Deer => 1.0,
        };

        let delta = dir * speed * mult * dt + self.knock * dt;
        self.knock *= (1.0 - 8.0 * dt).max(0.0);

        if dir.x.abs() > 0.05 {
            self.face_right = dir.x > 0.0;
        }

        let old = self.pos;
        self.pos = map.move_entity(self.pos, delta, 4.0, 3.0);

        // Terjepit: coba arah lain
        if self.fleeing > 0.0 && self.pos.distance(old) < 0.02 {
            self.wander_t = 0.0;
        }
    }

    /// Mengembalikan true kalau hewan mati.
    pub fn hurt(&mut self, dmg: i32, from_dir: Vec2) -> bool {
        self.hp -= dmg;
        self.flash = 0.14;
        self.knock = from_dir * 120.0;
        self.fleeing = 2.0;

        if self.hp <= 0 {
            self.alive = false;
            self.respawn = 40.0;
            return true;
        }
        false
    }

    pub fn draw(&self, view: &View, art: &Art) {
        if !self.alive {
            return;
        }

        view.shadow(self.pos);

        let row = match self.kind {
            AnimalKind::Rabbit => 0.0,
            AnimalKind::Deer => 16.0,
        };
        let frame = if self.fleeing > 0.0 || (self.anim * 4.0).sin() > 0.4 {
            (((self.anim * 10.0) as i32) % 2) as f32
        } else {
            0.0
        };
        let src = Rect::new(frame * 16.0, row, 16.0, 16.0);

        let color = if self.flash > 0.0 {
            Color::new(1.0, 0.5, 0.5, 1.0)
        } else {
            WHITE
        };

        // Sprite menghadap kiri; flip kalau menghadap kanan
        view.sprite(&art.animals, src, self.pos - vec2(8.0, 14.0), self.face_right, color);
    }
}
