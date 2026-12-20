pub mod map;
mod overlays;
pub mod view;

use macroquad::prelude::*;

use crate::art::{Art, TILE};
use crate::entities::npc::Npc;
use crate::entities::player::{Player, ATTACK_TIME};
use crate::entities::slime::Slime;
use crate::items::{Inventory, Item, ALL_ITEMS};
use crate::settings::Settings;
use crate::systems::effects::Effects;
use crate::ui::controls::Controls;
use crate::ui::hud::Layout;
use crate::ui::input::Input;

use map::{BreakInfo, Map, Tile};
use view::View;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Creative,
    Survival,
    Hardcore,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Creative => "Kreatif",
            Mode::Survival => "Survival",
            Mode::Hardcore => "Hardcore",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Mode::Creative => "Item tak terbatas, hancurkan block seketika, tidak bisa terluka",
            Mode::Survival => "Kumpulkan sumber daya, bangun, dan bertahan hidup",
            Mode::Hardcore => "Seperti survival, tapi sekali mati permainan berakhir",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    None,
    Pause,
    PauseSettings,
    Inventory,
    Chest(i32, i32),
    Dialog { npc: usize, page: usize },
    Trade(usize),
    GameOver,
}

#[derive(Clone, Copy)]
enum Interact {
    Npc(usize),
    Chest(i32, i32),
}

pub struct Game {
    mode: Mode,
    map: Map,
    player: Player,
    inv: Inventory,
    selected: usize,
    slimes: Vec<Slime>,
    npcs: Vec<Npc>,
    fx: Effects,
    controls: Controls,
    cam: Vec2,
    time: f64,
    kills: u32,
    shake: f32,
    overlay: Overlay,
    mining_tile: Option<(i32, i32)>,
    mining_t: f32,
    toast: String,
    toast_t: f32,
}

fn rects_overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

impl Game {
    pub fn new(mode: Mode) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        rand::srand(seed);

        let map = Map::generate();
        let start = map.start;

        let mut player = Player::new(start);
        player.permadeath = mode == Mode::Hardcore;

        let slimes: Vec<Slime> = map.spawns.iter().map(|&p| Slime::new(p)).collect();
        let npcs: Vec<Npc> = map
            .npc_spawns
            .iter()
            .map(|&(kind, pos)| Npc::new(kind, pos))
            .collect();

        let mut inv = Inventory::new(24);
        if mode == Mode::Creative {
            for (i, item) in ALL_ITEMS.iter().enumerate() {
                inv.slots[i] = Some(crate::items::Stack {
                    item: *item,
                    count: 99,
                });
            }
        } else {
            inv.add(Item::Potion, 1);
        }

        Self {
            mode,
            map,
            player,
            inv,
            selected: 0,
            slimes,
            npcs,
            fx: Effects::new(),
            controls: Controls::new(),
            cam: start,
            time: 0.0,
            kills: 0,
            shake: 0.0,
            overlay: Overlay::None,
            mining_tile: None,
            mining_t: 0.0,
            toast: String::new(),
            toast_t: 0.0,
        }
    }

    fn infinite(&self) -> bool {
        self.mode == Mode::Creative
    }

    fn toast(&mut self, text: &str) {
        self.toast = text.to_string();
        self.toast_t = 2.0;
    }

    /// Satu frame: input, update dunia, gambar dunia + UI. True = kembali ke menu utama.
    pub fn frame(
        &mut self,
        dt: f32,
        input: &Input,
        settings: &mut Settings,
        art: &Art,
    ) -> bool {
        self.time += dt as f64;
        self.toast_t = (self.toast_t - dt).max(0.0);

        let layout = Layout::new(settings.ctrl_scale());

        self.handle_keys();

        if self.overlay == Overlay::None {
            self.controls.update(&input.pointers, &layout);
            self.step_world(dt);
        } else {
            self.controls.release();
        }

        self.fx.update(dt);
        self.shake = (self.shake - 12.0 * dt).max(0.0);
        self.update_roofs(dt);

        self.draw_world(art, settings);
        self.draw_ui(art, input, settings, &layout)
    }

    fn handle_keys(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            self.overlay = match self.overlay {
                Overlay::None => Overlay::Pause,
                Overlay::GameOver => Overlay::GameOver,
                _ => Overlay::None,
            };
        }

        let inv_key = is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::E);
        match self.overlay {
            Overlay::None => {
                if inv_key {
                    self.overlay = Overlay::Inventory;
                }

                let keys = [
                    KeyCode::Key1,
                    KeyCode::Key2,
                    KeyCode::Key3,
                    KeyCode::Key4,
                    KeyCode::Key5,
                    KeyCode::Key6,
                ];
                for (i, k) in keys.iter().enumerate() {
                    if is_key_pressed(*k) {
                        self.selected = i;
                    }
                }
            }
            Overlay::Inventory => {
                if inv_key {
                    self.overlay = Overlay::None;
                }
            }
            _ => {}
        }
    }

    fn update_roofs(&mut self, dt: f32) {
        let tx = (self.player.pos.x / TILE).floor() as i32;
        let ty = ((self.player.pos.y - 3.0) / TILE).floor() as i32;

        if self.map.roofs_dirty {
            self.map.recompute_roofs();
            self.map.update_roof_alpha(tx, ty, dt, true);
        } else {
            self.map.update_roof_alpha(tx, ty, dt, false);
        }
    }

    // -----------------------------------------------------------------------
    // Dunia
    // -----------------------------------------------------------------------

    fn target_tile(&self) -> (i32, i32) {
        let c = self.player.pos + vec2(0.0, -4.0) + self.player.facing.dir() * 10.0;
        ((c.x / TILE).floor() as i32, (c.y / TILE).floor() as i32)
    }

    fn find_interaction(&self) -> Option<Interact> {
        if self.player.is_dead() {
            return None;
        }

        let dir = self.player.facing.dir();

        // NPC terdekat di depan pemain
        let mut best: Option<(usize, f32)> = None;
        for (i, n) in self.npcs.iter().enumerate() {
            let d = n.pos - self.player.pos;
            let dist = d.length();
            if dist < 24.0 && d.normalize_or_zero().dot(dir) > 0.3 {
                let better = match best {
                    Some((_, bd)) => dist < bd,
                    None => true,
                };
                if better {
                    best = Some((i, dist));
                }
            }
        }
        if let Some((i, _)) = best {
            return Some(Interact::Npc(i));
        }

        let (tx, ty) = self.target_tile();
        if self.map.get(tx, ty) == Tile::Chest {
            return Some(Interact::Chest(tx, ty));
        }

        None
    }

    fn step_world(&mut self, dt: f32) {
        let alive = !self.player.is_dead();
        let dir = self.controls.direction;

        // Interaksi (bicara / buka peti) menggantikan serangan
        let mut attack = false;
        if alive && self.controls.action_pressed {
            match self.find_interaction() {
                Some(Interact::Npc(i)) => {
                    let p = self.player.pos;
                    self.npcs[i].face(p);
                    self.overlay = Overlay::Dialog { npc: i, page: 0 };
                    return;
                }
                Some(Interact::Chest(x, y)) => {
                    self.overlay = Overlay::Chest(x, y);
                    return;
                }
                None => attack = true,
            }
        }

        // Menambang block di depan pemain (tahan tombol aksi)
        let target = self.target_tile();
        let info = if alive {
            self.map.break_info(target.0, target.1)
        } else {
            None
        };

        let mut mining = false;
        if let Some(info) = info {
            if self.controls.action_held {
                mining = true;

                if self.mining_tile != Some(target) {
                    self.mining_tile = Some(target);
                    self.mining_t = 0.0;
                }
                self.mining_t += dt;

                let need = if self.infinite() { 0.0 } else { info.time };
                if self.mining_t >= need {
                    self.break_block(target, info);
                    self.mining_tile = None;
                    self.mining_t = 0.0;
                }
            }
        }
        if !mining {
            self.mining_tile = None;
            self.mining_t = 0.0;
        }

        let prev = self.player.pos;
        let swing = self
            .player
            .update(dir, attack || mining, &self.map, dt);
        if swing {
            self.player_attack();
        }

        // NPC bersifat padat
        for n in &self.npcs {
            let now = n.pos.distance(self.player.pos);
            if now < 8.0 && now < n.pos.distance(prev) {
                self.player.pos = prev;
            }
        }

        if alive && self.controls.place_pressed {
            self.try_place();
        }

        let player_alive = !self.player.is_dead();
        for s in &mut self.slimes {
            s.update(self.player.pos, player_alive, &self.map, dt);
        }

        self.contact_damage();

        if self.player.is_dead() && self.mode == Mode::Hardcore {
            self.overlay = Overlay::GameOver;
        }

        // Kamera mengikuti pemain dengan halus
        let target_cam = self.player.pos - vec2(0.0, 6.0);
        let k = 1.0 - (-10.0 * dt).exp();
        self.cam += (target_cam - self.cam) * k;
    }

    fn break_block(&mut self, t: (i32, i32), info: BreakInfo) {
        self.map.set(t.0, t.1, info.becomes);

        let center = vec2(t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 8.0);
        self.fx.burst(center, info.color, 8);
        self.shake = self.shake.max(0.5);

        let left = self.inv.add(info.item, info.count);
        if left > 0 && !self.infinite() {
            self.toast("Inventori penuh!");
        }
    }

    fn tile_blocked_by_entity(&self, tx: i32, ty: i32) -> bool {
        let tile = Rect::new(tx as f32 * TILE, ty as f32 * TILE, TILE, TILE);

        let p = self.player.pos;
        if rects_overlap(tile, Rect::new(p.x - 4.0, p.y - 5.0, 8.0, 5.0)) {
            return true;
        }

        let near = Rect::new(tile.x - 5.0, tile.y - 5.0, TILE + 10.0, TILE + 10.0);
        if self.npcs.iter().any(|n| near.contains(n.pos)) {
            return true;
        }
        self.slimes.iter().any(|s| s.alive && near.contains(s.pos))
    }

    fn try_place(&mut self) {
        let Some(stack) = self.inv.slots[self.selected] else {
            return;
        };

        if stack.item == Item::Potion {
            self.use_potion(self.selected);
            return;
        }

        let Some(tile) = stack.item.placeable() else {
            self.toast("Item ini tidak bisa ditaruh");
            return;
        };

        let (tx, ty) = self.target_tile();
        let cur = self.map.get(tx, ty);

        if !cur.open_ground() || cur == tile {
            self.toast("Tidak bisa menaruh di sini");
            return;
        }
        if tile.solid() && self.tile_blocked_by_entity(tx, ty) {
            self.toast("Terhalang");
            return;
        }

        self.map.set(tx, ty, tile);
        if !self.infinite() {
            self.inv.take_one(self.selected);
        }

        let center = vec2(tx as f32 * TILE + 8.0, ty as f32 * TILE + 8.0);
        self.fx
            .burst(center, Color::from_rgba(220, 220, 230, 255), 4);
    }

    fn use_potion(&mut self, slot: usize) {
        if self.player.hp >= self.player.max_hp {
            self.toast("Darah sudah penuh");
            return;
        }

        self.player.hp = (self.player.hp + 2).min(self.player.max_hp);
        if !self.infinite() {
            self.inv.take_one(slot);
        }

        self.fx.text(
            self.player.pos - vec2(0.0, 22.0),
            "+2".to_string(),
            Color::from_rgba(110, 240, 130, 255),
        );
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
        if self.mode == Mode::Creative || self.player.is_dead() || self.player.invuln > 0.0 {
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
            self.fx.burst(
                self.player.pos - vec2(0.0, 8.0),
                Color::from_rgba(240, 70, 70, 255),
                8,
            );
            self.shake = 2.0;
            break;
        }
    }

    // -----------------------------------------------------------------------
    // Menggambar dunia
    // -----------------------------------------------------------------------

    fn draw_world(&self, art: &Art, settings: &Settings) {
        clear_background(Color::from_rgba(20, 28, 24, 255));

        let base = (screen_height() / 176.0).round() as i32;
        let scale = (base + settings.zoom).clamp(2, 9) as f32;

        let shake_off = if self.shake > 0.0 {
            vec2(
                rand::gen_range(-1.0f32, 1.0f32) * self.shake,
                rand::gen_range(-1.0f32, 1.0f32) * self.shake,
            )
        } else {
            Vec2::ZERO
        };

        let view = View::new(self.cam + shake_off, self.map.pixel_size(), scale);

        self.map.draw_ground(&view, art, self.time);

        // Pohon dan entitas diurutkan berdasarkan posisi kaki (y) agar ada kesan kedalaman
        enum Item_ {
            Tree(i32, i32),
            Player,
            Slime(usize),
            Npc(usize),
        }

        let mut items: Vec<(f32, Item_)> = Vec::new();

        for (tx, ty) in self.map.visible_trees(&view) {
            items.push(((ty * 16 + 14) as f32, Item_::Tree(tx, ty)));
        }
        items.push((self.player.pos.y, Item_::Player));
        for (i, s) in self.slimes.iter().enumerate() {
            if s.alive {
                items.push((s.pos.y, Item_::Slime(i)));
            }
        }
        for (i, n) in self.npcs.iter().enumerate() {
            items.push((n.pos.y, Item_::Npc(i)));
        }

        items.sort_by(|a, b| a.0.total_cmp(&b.0));

        for (_, item) in &items {
            match item {
                Item_::Tree(tx, ty) => view.image(
                    &art.tree,
                    vec2(*tx as f32 * TILE, *ty as f32 * TILE - 8.0),
                ),
                Item_::Player => self.player.draw(&view, art),
                Item_::Slime(i) => self.slimes[*i].draw(&view, art),
                Item_::Npc(i) => self.npcs[*i].draw(&view, art),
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

            view.sprite(&art.slash, src, center - vec2(16.0, 16.0), false, WHITE);
        }

        self.draw_target(&view);

        // Atap bangunan menutupi isi ruangan kalau pemain di luar
        self.map.draw_roofs(&view, art);

        self.fx.draw(&view);

        // Nama NPC kalau dekat
        for n in &self.npcs {
            if n.pos.distance(self.player.pos) < 40.0 {
                let s = view.to_screen(n.pos - vec2(0.0, 22.0));
                let size = 5.0 * view.scale;
                let w = crate::ui::widgets::text_width(n.name(), size);
                crate::ui::widgets::text_shadow(n.name(), s.x - w / 2.0, s.y, size, WHITE);
            }
        }
    }

    /// Penanda tile yang akan ditambang / diisi block.
    fn draw_target(&self, view: &View) {
        if self.player.is_dead() {
            return;
        }

        let (tx, ty) = self.target_tile();
        let x = tx as f32 * TILE;
        let y = ty as f32 * TILE;

        let can_break = self.map.break_info(tx, ty).is_some();
        let sel = self.inv.slots[self.selected];
        let can_place = match sel {
            Some(st) => st.item.placeable().is_some() && self.map.get(tx, ty).open_ground(),
            None => false,
        };
        let interact = self.map.get(tx, ty) == Tile::Chest;

        if !(can_break || can_place || interact) {
            return;
        }

        let pulse = 0.55 + 0.25 * (self.time as f32 * 6.0).sin();
        let c = if can_break {
            Color::new(1.0, 0.9, 0.5, pulse)
        } else if interact {
            Color::new(0.6, 0.9, 1.0, pulse)
        } else {
            Color::new(1.0, 1.0, 1.0, pulse * 0.7)
        };

        view.fill(x, y, TILE, 1.0, c);
        view.fill(x, y + TILE - 1.0, TILE, 1.0, c);
        view.fill(x, y, 1.0, TILE, c);
        view.fill(x + TILE - 1.0, y, 1.0, TILE, c);

        // Bar progres menambang
        if let (Some(mt), Some(info)) = (self.mining_tile, self.map.break_info(tx, ty)) {
            if mt == (tx, ty) && !self.infinite() {
                let p = (self.mining_t / info.time).clamp(0.0, 1.0);
                view.fill(x + 1.0, y - 4.0, 14.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.7));
                view.fill(
                    x + 1.0,
                    y - 4.0,
                    14.0 * p,
                    3.0,
                    Color::new(1.0, 0.85, 0.3, 1.0),
                );
            }
        }
    }
}
