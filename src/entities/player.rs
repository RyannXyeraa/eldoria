use macroquad::prelude::*;

use crate::art::Art;
use crate::game::map::Map;
use crate::game::view::View;

pub const ATTACK_TIME: f32 = 0.24;
const ATTACK_COOLDOWN: f32 = 0.36;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

impl Facing {
    /// Arah hadap dari sebuah vektor; kalau vektor ~nol, pakai arah `fallback`.
    pub fn from_vec(v: Vec2, fallback: Facing) -> Facing {
        if v.length() < 0.001 {
            return fallback;
        }

        if v.x.abs() > v.y.abs() {
            if v.x < 0.0 {
                Facing::Left
            } else {
                Facing::Right
            }
        } else if v.y < 0.0 {
            Facing::Up
        } else {
            Facing::Down
        }
    }

    pub fn dir(self) -> Vec2 {
        match self {
            Facing::Down => vec2(0.0, 1.0),
            Facing::Up => vec2(0.0, -1.0),
            Facing::Left => vec2(-1.0, 0.0),
            Facing::Right => vec2(1.0, 0.0),
        }
    }

    /// Indeks baris di sheet efek tebasan.
    pub fn index(self) -> i32 {
        match self {
            Facing::Down => 0,
            Facing::Up => 1,
            Facing::Left => 2,
            Facing::Right => 3,
        }
    }

    /// Indeks baris di sheet hero (kanan memakai baris kiri + flip).
    pub fn hero_row(self) -> i32 {
        match self {
            Facing::Down => 0,
            Facing::Up => 1,
            Facing::Left | Facing::Right => 2,
        }
    }
}

pub struct Player {
    /// Titik kaki pemain.
    pub pos: Vec2,
    pub facing: Facing,
    pub hp: i32,
    pub max_hp: i32,
    pub invuln: f32,
    pub attack_timer: f32,
    /// Mode hardcore: tidak hidup kembali setelah mati.
    pub permadeath: bool,
    spawn: Vec2,
    speed: f32,
    attack_cd: f32,
    knockback: Vec2,
    anim: f32,
    moving: bool,
    dead_timer: f32,
}

impl Player {
    pub fn new(pos: Vec2) -> Self {
        Self {
            pos,
            facing: Facing::Down,
            hp: 5,
            max_hp: 5,
            invuln: 0.0,
            attack_timer: 0.0,
            permadeath: false,
            spawn: pos,
            speed: 68.0,
            attack_cd: 0.0,
            knockback: Vec2::ZERO,
            anim: 0.0,
            moving: false,
            dead_timer: 0.0,
        }
    }

    pub fn is_dead(&self) -> bool {
        self.hp <= 0
    }

    /// Titik tengah tebasan pedang.
    pub fn attack_center(&self) -> Vec2 {
        self.pos + vec2(0.0, -6.0) + self.facing.dir() * 6.0
    }

    /// Area yang kena serangan pedang.
    pub fn attack_rect(&self) -> Rect {
        let c = self.attack_center() + self.facing.dir() * 6.0;
        Rect::new(c.x - 14.0, c.y - 14.0, 28.0, 28.0)
    }

    /// Mengembalikan true pada frame saat ayunan pedang dimulai.
    pub fn update(&mut self, dir: Vec2, attack: bool, map: &Map, dt: f32) -> bool {
        self.attack_timer = (self.attack_timer - dt).max(0.0);
        self.attack_cd = (self.attack_cd - dt).max(0.0);
        self.invuln = (self.invuln - dt).max(0.0);

        if self.is_dead() {
            self.moving = false;
            self.dead_timer -= dt;
            if self.dead_timer <= 0.0 && !self.permadeath {
                self.revive();
            }
            return false;
        }

        // Arah hadap hanya berubah saat tidak sedang menebas
        if dir.length() > 0.1 && self.attack_timer <= 0.0 {
            self.facing = Facing::from_vec(dir, self.facing);
        }

        let mut swing = false;
        if attack && self.attack_cd <= 0.0 {
            self.attack_timer = ATTACK_TIME;
            self.attack_cd = ATTACK_COOLDOWN;
            swing = true;
        }

        let attacking = self.attack_timer > 0.0;
        let speed = if attacking { self.speed * 0.35 } else { self.speed };

        self.moving = dir.length() > 0.1 && !attacking;
        if self.moving {
            self.anim += dt;
        }

        let delta = dir * speed * dt + self.knockback * dt;
        self.knockback *= (1.0 - 9.0 * dt).max(0.0);

        self.pos = map.move_entity(self.pos, delta, 4.0, 5.0);

        swing
    }

    /// Mengembalikan true kalau pemain tumbang.
    pub fn hurt(&mut self, dmg: i32, from_dir: Vec2) -> bool {
        self.hp -= dmg;
        self.invuln = 1.0;
        self.knockback = from_dir * 110.0;

        if self.hp <= 0 {
            self.hp = 0;
            self.dead_timer = 2.2;
            return true;
        }
        false
    }

    fn revive(&mut self) {
        self.hp = self.max_hp;
        self.pos = self.spawn;
        self.invuln = 1.5;
        self.knockback = Vec2::ZERO;
        self.attack_timer = 0.0;
        self.facing = Facing::Down;
    }

    pub fn draw(&self, view: &View, art: &Art) {
        view.shadow(self.pos);

        let dead = self.is_dead();
        if !dead && self.invuln > 0.0 && ((self.invuln * 14.0) as i32) % 2 == 0 {
            return;
        }

        let frame = if self.moving {
            1 + (((self.anim * 9.0) as i32) % 2)
        } else {
            0
        };

        let src = Rect::new(
            (frame * 16) as f32,
            (self.facing.hero_row() * 16) as f32,
            16.0,
            16.0,
        );

        let color = if dead {
            Color::new(1.0, 1.0, 1.0, 0.45)
        } else {
            WHITE
        };

        view.sprite(
            &art.hero,
            src,
            self.pos - vec2(8.0, 15.0),
            self.facing == Facing::Right,
            color,
        );
    }
}
