pub mod map;
pub mod view;

use macroquad::prelude::*;

use crate::art::{Art, TILE};
use crate::entities::player::{Player, ATTACK_TIME};
use crate::entities::slime::Slime;
use crate::systems::effects::Effects;
use crate::ui::controls::Controls;
use crate::ui::hud;

use map::Map;
use view::View;

pub struct Game {
    art: Art,
    map: Map,
    player: Player,
    slimes: Vec<Slime>,
    fx: Effects,
    controls: Controls,
    cam: Vec2,
    time: f64,
    kills: u32,
    shake: f32,
}

impl Game {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        rand::srand(seed);

        let map = Map::generate();
        let start = map.start;
        let player = Player::new(start);
        let slimes: Vec<Slime> = map.spawns.iter().map(|&p| Slime::new(p)).collect();

        Self {
            art: Art::new(),
            map,
            player,
            slimes,
            fx: Effects::new(),
            controls: Controls::new(),
            cam: start,
            time: 0.0,
            kills: 0,
            shake: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt as f64;
        self.controls.update();

        let swing = self.player.update(
            self.controls.direction,
            self.controls.attack_pressed,
            &self.map,
            dt,
        );
        if swing {
            self.player_attack();
        }

        let player_alive = !self.player.is_dead();
        for s in &mut self.slimes {
            s.update(self.player.pos, player_alive, &self.map, dt);
        }

        self.contact_damage();

        self.fx.update(dt);
        self.shake = (self.shake - 12.0 * dt).max(0.0);

        // Kamera mengunci ke pemain (tanpa lerp). Lerp + pembulatan piksel membuat
        // selisih posisi kamera dan sprite berganti-ganti +-1 piksel, jadi terlihat geter.
        self.cam = self.player.pos - vec2(0.0, 6.0);
    }

    fn player_attack(&mut self) {
        let dir = self.player.facing.dir();
        let hit = self.player.attack_rect();

        for s in &mut self.slimes {
            if !s.alive || !hit.contains(s.pos - vec2(0.0, 4.0)) {
                continue;
            }

            let died = s.hurt(1, dir);
            let at = s.pos - vec2(0.0, 12.0);

            self.fx.text(at, "1".to_string(), WHITE);
            self.fx
                .burst(s.pos - vec2(0.0, 5.0), Color::from_rgba(120, 220, 140, 255), 6);
            self.shake = self.shake.max(1.0);

            if died {
                self.kills += 1;
                self.fx
                    .burst(s.pos - vec2(0.0, 5.0), Color::from_rgba(176, 244, 186, 255), 14);
            }
        }
    }

    fn contact_damage(&mut self) {
        if self.player.is_dead() || self.player.invuln > 0.0 {
            return;
        }

        for s in &self.slimes {
            if !s.alive || s.pos.distance(self.player.pos) >= 9.0 {
                continue;
            }

            let dir = (self.player.pos - s.pos).normalize_or_zero();
            self.player.hurt(1, dir);

            self.fx.text(
                self.player.pos - vec2(0.0, 22.0),
                "-1".to_string(),
                Color::from_rgba(255, 90, 90, 255),
            );
            self.fx
                .burst(self.player.pos - vec2(0.0, 8.0), Color::from_rgba(240, 70, 70, 255), 8);
            self.shake = 2.0;
            break;
        }
    }

    pub fn draw(&self) {
        clear_background(Color::from_rgba(20, 28, 24, 255));

        let shake_off = if self.shake > 0.0 {
            vec2(
                rand::gen_range(-1.0f32, 1.0f32) * self.shake,
                rand::gen_range(-1.0f32, 1.0f32) * self.shake,
            )
        } else {
            Vec2::ZERO
        };

        let view = View::new(self.cam + shake_off, self.map.pixel_size());

        self.map.draw_ground(&view, &self.art, self.time);

        // Pohon dan entitas diurutkan berdasarkan posisi kaki (y) agar ada kesan kedalaman
        enum Item {
            Tree(i32, i32),
            Player,
            Slime(usize),
        }

        let mut items: Vec<(f32, Item)> = Vec::new();

        for (tx, ty) in self.map.visible_trees(&view) {
            items.push(((ty * 16 + 14) as f32, Item::Tree(tx, ty)));
        }
        items.push((self.player.pos.y, Item::Player));
        for (i, s) in self.slimes.iter().enumerate() {
            if s.alive {
                items.push((s.pos.y, Item::Slime(i)));
            }
        }

        items.sort_by(|a, b| a.0.total_cmp(&b.0));

        for (_, item) in &items {
            match item {
                Item::Tree(tx, ty) => view.image(
                    &self.art.tree,
                    vec2(*tx as f32 * TILE, *ty as f32 * TILE - 8.0),
                ),
                Item::Player => self.player.draw(&view, &self.art),
                Item::Slime(i) => self.slimes[*i].draw(&view, &self.art),
            }
        }

        // Tebasan pedang
        if self.player.attack_timer > 0.0 && !self.player.is_dead() {
            let t = 1.0 - self.player.attack_timer / ATTACK_TIME;
            let frame = ((t * 3.0) as i32).min(2);
            let center = self.player.attack_center();
            let src = Rect::new(
                frame as f32 * 32.0,
                self.player.facing.index() as f32 * 32.0,
                32.0,
                32.0,
            );

            view.sprite(&self.art.slash, src, center - vec2(16.0, 16.0), false, WHITE);
        }

        self.fx.draw(&view);

        hud::draw(
            &self.art,
            &self.player,
            &self.controls,
            view.scale,
            self.kills,
            self.time,
        );
    }
}
