pub mod map;
mod overlays;
pub mod view;

use macroquad::prelude::*;

use crate::art::{Art, TILE};
use crate::audio::{self, Sfx};
use crate::entities::animal::Animal;
use crate::entities::npc::Npc;
use crate::entities::player::Player;
use crate::entities::slime::Slime;
use crate::items::{weapon_of, Inventory, Item, Station, Weapon, ALL_ITEMS};
use crate::settings::Settings;
use crate::systems::effects::Effects;
use crate::ui::controls::Controls;
use crate::ui::hud::Layout;
use crate::ui::input::Input;

use map::{BreakInfo, Map, Tile};
use view::View;

/// Tahan tombol aksi selama ini sebelum mulai menghancurkan sesuatu.
const MINE_DELAY: f32 = 0.30;
const MAX_HUNGER: f32 = 20.0;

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
    Station(Station),
    GameOver,
}

#[derive(Clone, Copy, PartialEq)]
enum Interact {
    Npc(usize),
    Chest(i32, i32),
    Door(i32, i32),
    Station(Station, i32, i32),
    Fish,
}

impl Interact {
    fn tile(self) -> Option<(i32, i32)> {
        match self {
            Interact::Chest(x, y) | Interact::Door(x, y) | Interact::Station(_, x, y) => {
                Some((x, y))
            }
            _ => None,
        }
    }
}

struct Fishing {
    bite: bool,
    t: f32,
    spot: Vec2,
    origin: Vec2,
}

pub struct Game {
    mode: Mode,
    map: Map,
    player: Player,
    inv: Inventory,
    selected: usize,
    slimes: Vec<Slime>,
    animals: Vec<Animal>,
    npcs: Vec<Npc>,
    fx: Effects,
    controls: Controls,
    cam: Vec2,
    time: f64,
    dt: f32,
    kills: u32,
    shake: f32,
    overlay: Overlay,
    mining_tile: Option<(i32, i32)>,
    mining_t: f32,
    mine_snd: f32,
    hold_t: f32,
    pending: Option<Interact>,
    did_mine: bool,
    lock: bool,
    step_acc: f32,
    hunger: f32,
    regen_t: f32,
    starve_t: f32,
    prev_dead: bool,
    fish: Option<Fishing>,
    dialog_chars: f32,
    dialog_ticks: usize,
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
        let animals: Vec<Animal> = map
            .animal_spawns
            .iter()
            .map(|&(k, p)| Animal::new(k, p))
            .collect();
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
            animals,
            npcs,
            fx: Effects::new(),
            controls: Controls::new(),
            cam: start,
            time: 0.0,
            dt: 0.0,
            kills: 0,
            shake: 0.0,
            overlay: Overlay::None,
            mining_tile: None,
            mining_t: 0.0,
            mine_snd: 0.0,
            hold_t: 0.0,
            pending: None,
            did_mine: false,
            lock: false,
            step_acc: 0.0,
            hunger: MAX_HUNGER,
            regen_t: 0.0,
            starve_t: 0.0,
            prev_dead: false,
            fish: None,
            dialog_chars: 0.0,
            dialog_ticks: 0,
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
        self.dt = dt;
        self.toast_t = (self.toast_t - dt).max(0.0);

        let layout = Layout::new(settings.ctrl_scale());

        self.handle_keys();

        if self.overlay == Overlay::None {
            self.controls.update(&input.pointers, &layout);
            self.step_world(dt);
        } else {
            self.controls.release();
            self.pending = None;
            self.hold_t = 0.0;
            self.mining_tile = None;
            self.mining_t = 0.0;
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

        // Berdiri di ambang pintu terbuka: anggap berada di ruangan di sebelahnya
        let (mut tx, mut ty) = (tx, ty);
        if self.map.get(tx, ty) == Tile::DoorOpen {
            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                if self.map.region_at(tx + dx, ty + dy) >= 0 {
                    tx += dx;
                    ty += dy;
                    break;
                }
            }
        }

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

    fn held(&self) -> Option<Item> {
        self.inv.slots[self.selected].map(|s| s.item)
    }

    fn weapon(&self) -> Weapon {
        weapon_of(self.held())
    }

    /// Titik air di depan pemain (untuk memancing).
    fn water_ahead(&self) -> Option<Vec2> {
        let dir = self.player.facing.dir();
        for d in [12.0f32, 22.0, 34.0] {
            let p = self.player.pos + vec2(0.0, -4.0) + dir * d;
            let (tx, ty) = ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32);
            match self.map.get(tx, ty) {
                Tile::Water => {
                    return Some(vec2(tx as f32 * TILE + 8.0, ty as f32 * TILE + 8.0));
                }
                t if t.solid() => return None,
                _ => {}
            }
        }
        None
    }

    /// Cari sesuatu yang bisa diajak berinteraksi di depan pemain.
    /// Tile dicek di 3 titik (tengah, kiri, kanan) supaya tidak meleset.
    fn find_interaction(&self) -> Option<Interact> {
        if self.player.is_dead() {
            return None;
        }

        if self.fish.is_some() {
            return Some(Interact::Fish);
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

        let base = self.player.pos + vec2(0.0, -4.0) + dir * 10.0;
        let perp = vec2(-dir.y, dir.x) * 6.0;
        for p in [base, base + perp, base - perp] {
            let (tx, ty) = ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32);
            match self.map.get(tx, ty) {
                Tile::Chest => return Some(Interact::Chest(tx, ty)),
                Tile::Door | Tile::DoorOpen => return Some(Interact::Door(tx, ty)),
                Tile::Workbench => return Some(Interact::Station(Station::Workbench, tx, ty)),
                Tile::Furnace => return Some(Interact::Station(Station::Furnace, tx, ty)),
                _ => {}
            }
        }

        if self.held() == Some(Item::FishingRod) && self.water_ahead().is_some() {
            return Some(Interact::Fish);
        }

        None
    }

    fn interact_prompt(&self, i: Interact) -> &'static str {
        match i {
            Interact::Npc(_) => "Ketuk: bicara",
            Interact::Chest(_, _) => "Ketuk: buka",
            Interact::Door(x, y) => {
                if self.map.get(x, y) == Tile::Door {
                    "Ketuk: buka pintu"
                } else {
                    "Ketuk: tutup pintu"
                }
            }
            Interact::Station(Station::Furnace, _, _) => "Ketuk: pakai tungku",
            Interact::Station(_, _, _) => "Ketuk: pakai meja",
            Interact::Fish => match &self.fish {
                Some(f) if f.bite => "TARIK SEKARANG!",
                Some(_) => "Menunggu ikan...",
                None => "Ketuk: memancing",
            },
        }
    }

    fn do_interact(&mut self, i: Interact) {
        match i {
            Interact::Npc(n) => {
                let p = self.player.pos;
                self.npcs[n].face(p);
                self.overlay = Overlay::Dialog { npc: n, page: 0 };
                self.dialog_chars = 0.0;
                self.dialog_ticks = 0;
            }
            Interact::Chest(x, y) => {
                audio::play(Sfx::ChestOpen);
                self.overlay = Overlay::Chest(x, y);
            }
            Interact::Door(x, y) => self.toggle_door(x, y),
            Interact::Station(s, _, _) => {
                audio::play(Sfx::Click);
                self.overlay = Overlay::Station(s);
            }
            Interact::Fish => self.fish_action(),
        }
    }

    fn toggle_door(&mut self, x: i32, y: i32) {
        match self.map.get(x, y) {
            Tile::Door => {
                self.map.set(x, y, Tile::DoorOpen);
                audio::play(Sfx::DoorOpen);
            }
            Tile::DoorOpen => {
                if self.tile_blocked_by_entity(x, y) {
                    self.toast("Ada yang menghalangi pintu");
                } else {
                    self.map.set(x, y, Tile::Door);
                    audio::play(Sfx::DoorClose);
                }
            }
            _ => {}
        }
    }

    // -----------------------------------------------------------------------
    // Memancing
    // -----------------------------------------------------------------------

    fn fish_action(&mut self) {
        match self.fish.take() {
            Some(f) if f.bite => self.catch_fish(f.spot),
            Some(_) => self.toast("Terlalu cepat! Tunggu tanda seru"),
            None => {
                if let Some(spot) = self.water_ahead() {
                    self.fish = Some(Fishing {
                        bite: false,
                        t: rand::gen_range(2.0f32, 5.5f32),
                        spot,
                        origin: self.player.pos,
                    });
                    audio::play(Sfx::Splash);
                    self.fx.burst(spot, Color::from_rgba(190, 225, 255, 255), 6);
                }
            }
        }
    }

    fn catch_fish(&mut self, spot: Vec2) {
        let roll = rand::gen_range(0, 100);
        let (item, n) = if roll < 82 {
            (Item::RawFish, 1)
        } else if roll < 93 {
            (Item::Coin, 1)
        } else {
            (Item::Potion, 1)
        };

        audio::play(Sfx::Splash);
        self.fx.burst(spot, Color::from_rgba(190, 225, 255, 255), 12);

        if self.inv.add(item, n) > 0 {
            self.toast("Inventori penuh!");
        } else {
            audio::play(Sfx::Pickup);
            self.fx.text(
                self.player.pos - vec2(0.0, 22.0),
                format!("+{}", item.name()),
                Color::from_rgba(150, 220, 255, 255),
            );
        }
    }

    fn update_fishing(&mut self, dt: f32) {
        let Some(f) = self.fish.as_mut() else {
            return;
        };

        let moved = self.player.pos.distance(f.origin) > 12.0;
        let wrong_item = self.inv.slots[self.selected].map(|s| s.item) != Some(Item::FishingRod);
        if moved || wrong_item || self.player.is_dead() {
            self.fish = None;
            return;
        }

        f.t -= dt;
        if f.t > 0.0 {
            return;
        }

        if !f.bite {
            f.bite = true;
            f.t = 1.1;
            let spot = f.spot;
            audio::play(Sfx::Bite);
            self.fx.burst(spot, Color::from_rgba(230, 245, 255, 255), 8);
        } else {
            self.fish = None;
            self.toast("Ikannya lepas...");
        }
    }

    // -----------------------------------------------------------------------
    // Bertahan hidup
    // -----------------------------------------------------------------------

    fn update_survival(&mut self, dt: f32) {
        let dead = self.player.is_dead();

        if self.prev_dead && !dead {
            self.hunger = 14.0;
            self.starve_t = 0.0;
        }
        self.prev_dead = dead;

        if self.mode == Mode::Creative {
            self.hunger = MAX_HUNGER;
            return;
        }
        if dead {
            return;
        }

        let rate = if self.player.is_moving() { 0.04 } else { 0.022 };
        self.hunger = (self.hunger - rate * dt).max(0.0);

        if self.hunger >= 14.0 && self.player.hp < self.player.max_hp {
            self.regen_t += dt;
            if self.regen_t >= 4.0 {
                self.regen_t = 0.0;
                self.player.hp += 1;
                self.fx.text(
                    self.player.pos - vec2(0.0, 22.0),
                    "+1".to_string(),
                    Color::from_rgba(110, 240, 130, 255),
                );
            }
        } else {
            self.regen_t = 0.0;
        }

        if self.hunger <= 0.0 {
            self.starve_t += dt;
            if self.starve_t >= 5.0 {
                self.starve_t = 0.0;
                self.toast("Kamu kelaparan!");
                if self.mode == Mode::Hardcore || self.player.hp > 1 {
                    self.player.hurt(1, Vec2::ZERO);
                    audio::play(Sfx::Hurt);
                    self.shake = 1.5;
                }
            }
        } else {
            self.starve_t = 0.0;
        }
    }

    fn step_sound(&self) -> Sfx {
        let tx = (self.player.pos.x / TILE).floor() as i32;
        let ty = ((self.player.pos.y - 1.0) / TILE).floor() as i32;
        match self.map.get(tx, ty) {
            Tile::Path | Tile::Floor | Tile::Wall | Tile::Rock => Sfx::StepStone,
            Tile::WoodFloor | Tile::DoorOpen | Tile::Planks => Sfx::StepWood,
            _ => Sfx::Step,
        }
    }

    // -----------------------------------------------------------------------
    // Langkah dunia
    // -----------------------------------------------------------------------

    fn step_world(&mut self, dt: f32) {
        let alive = !self.player.is_dead();
        let dir = self.controls.direction;
        let weapon = self.weapon();

        if alive && self.controls.action_held {
            self.hold_t += dt;
        } else {
            self.hold_t = 0.0;
        }

        // Tekan: kalau ada yang bisa diajak berinteraksi, tunggu apakah ini ketukan atau tahanan.
        let mut attack = false;
        if alive && self.controls.action_pressed {
            self.lock = false;
            self.did_mine = false;
            self.pending = self.find_interaction();
            if self.pending.is_none() {
                attack = true;
            }
        }

        // Lepas cepat tanpa menghancurkan apa pun = interaksi
        if alive && self.controls.action_released {
            let p = self.pending.take();
            if p.is_some() && !self.did_mine {
                if let Some(i) = self.find_interaction() {
                    self.do_interact(i);
                    if self.overlay != Overlay::None {
                        self.mining_tile = None;
                        self.mining_t = 0.0;
                        return;
                    }
                }
            }
        }

        // Menghancurkan: harus ditahan dulu (jeda) supaya tidak salah hancur
        let mine_target = match self.pending {
            Some(i) => i.tile(),
            None => Some(self.target_tile()),
        };

        let mut mining = false;
        if alive && self.controls.action_held && self.hold_t >= MINE_DELAY && !self.lock {
            if let Some(t) = mine_target {
                if let Some(info) = self.map.break_info(t.0, t.1) {
                    if !self.infinite() && weapon.tier < info.need {
                        self.toast("Butuh beliung yang lebih kuat");
                        self.lock = true;
                    } else {
                        mining = true;
                        self.did_mine = true;

                        if self.mining_tile != Some(t) {
                            self.mining_tile = Some(t);
                            self.mining_t = 0.0;
                        }
                        self.mining_t += dt * weapon.mine_speed;

                        self.mine_snd -= dt;
                        if self.mine_snd <= 0.0 {
                            self.mine_snd = 0.28;
                            audio::play(Sfx::Mine);
                        }

                        let need = if self.infinite() { 0.0 } else { info.time };
                        if self.mining_t >= need {
                            self.break_block(t, info);
                            self.mining_tile = None;
                            self.mining_t = 0.0;
                            self.pending = None;
                            self.lock = true;
                            mining = false;
                        }
                    }
                }
            }
        }
        if !mining {
            self.mining_tile = None;
            self.mining_t = 0.0;
            self.mine_snd = 0.0;
        }

        // Tahan tombol tanpa target = serang terus
        let auto = alive
            && self.controls.action_held
            && self.hold_t > 0.45
            && self.pending.is_none()
            && !mining;

        let prev = self.player.pos;
        let swing = self
            .player
            .update(dir, attack || mining || auto, &weapon, &self.map, dt);
        if swing {
            audio::play(Sfx::Swing);
            self.player_attack(&weapon);
        }

        // NPC bersifat padat
        for n in &self.npcs {
            let now = n.pos.distance(self.player.pos);
            if now < 8.0 && now < n.pos.distance(prev) {
                self.player.pos = prev;
            }
        }

        // Suara langkah
        let moved = self.player.pos.distance(prev);
        if alive && moved > 0.05 {
            self.step_acc += moved;
            if self.step_acc >= 11.0 {
                self.step_acc = 0.0;
                audio::play(self.step_sound());
            }
        }

        if alive && self.controls.place_pressed {
            self.try_place();
        }

        let player_alive = !self.player.is_dead();
        for s in &mut self.slimes {
            s.update(self.player.pos, player_alive, &self.map, dt);
        }
        for a in &mut self.animals {
            a.update(self.player.pos, player_alive, &self.map, dt);
        }

        self.contact_damage();
        self.update_fishing(dt);
        self.update_survival(dt);

        if self.player.is_dead() && self.mode == Mode::Hardcore {
            self.overlay = Overlay::GameOver;
        }

        // Kamera mengikuti pemain dengan halus
        let target_cam = self.player.pos - vec2(0.0, 6.0);
        let k = 1.0 - (-10.0 * dt).exp();
        self.cam += (target_cam - self.cam) * k;
    }

    fn break_block(&mut self, t: (i32, i32), info: BreakInfo) {
        let was = self.map.get(t.0, t.1);
        self.map.set(t.0, t.1, info.becomes);
        if was == Tile::Chest {
            self.map.chests.remove(&t);
        }

        audio::play(Sfx::MineBreak);
        let center = vec2(t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 8.0);
        self.fx.burst(center, info.color, 8);
        self.shake = self.shake.max(0.5);

        let left = self.inv.add(info.item, info.count);
        if left > 0 && !self.infinite() {
            self.toast("Inventori penuh!");
        }

        // Pohon kadang menjatuhkan apel
        if was == Tile::Tree && rand::gen_range(0, 100) < 25 {
            if self.inv.add(Item::Apple, 1) == 0 {
                self.fx.text(
                    center - vec2(0.0, 10.0),
                    "+Apel".to_string(),
                    Color::from_rgba(255, 120, 110, 255),
                );
                audio::play(Sfx::Pickup);
            }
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
        if self.animals.iter().any(|a| a.alive && near.contains(a.pos)) {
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
        if stack.item.food().is_some() {
            self.eat(self.selected);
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
        if tile == Tile::Chest {
            self.map.chests.insert((tx, ty), vec![None; 12]);
        }
        if !self.infinite() {
            self.inv.take_one(self.selected);
        }

        audio::play(Sfx::Place);
        let center = vec2(tx as f32 * TILE + 8.0, ty as f32 * TILE + 8.0);
        self.fx
            .burst(center, Color::from_rgba(220, 220, 230, 255), 4);
    }

    fn use_potion(&mut self, slot: usize) {
        if self.player.hp >= self.player.max_hp {
            self.toast("Darah sudah penuh");
            return;
        }

        audio::play(Sfx::Drink);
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

    fn eat(&mut self, slot: usize) {
        let Some(st) = self.inv.slots[slot] else {
            return;
        };
        let Some((fill, heal)) = st.item.food() else {
            return;
        };

        if self.hunger >= MAX_HUNGER - 0.5 && heal == 0 {
            self.toast("Sudah kenyang");
            return;
        }

        audio::play(Sfx::Eat);
        self.hunger = (self.hunger + fill).min(MAX_HUNGER);
        if heal > 0 {
            self.player.hp = (self.player.hp + heal).min(self.player.max_hp);
        }
        if !self.infinite() {
            self.inv.take_one(slot);
        }

        self.fx.text(
            self.player.pos - vec2(0.0, 22.0),
            format!("+{}", fill as i32),
            Color::from_rgba(240, 190, 90, 255),
        );
    }

    fn player_attack(&mut self, w: &Weapon) {
        let dir = self.player.facing.dir();
        let hit = self.player.attack_rect(w.reach);
        let mut landed = false;

        for s in &mut self.slimes {
            if !s.alive || !hit.contains(s.pos - vec2(0.0, 4.0)) {
                continue;
            }

            landed = true;
            let died = s.hurt(w.damage, dir);
            let at = s.pos - vec2(0.0, 12.0);

            self.fx.text(at, format!("{}", w.damage), WHITE);
            self.fx
                .burst(s.pos - vec2(0.0, 5.0), Color::from_rgba(120, 220, 140, 255), 6);
            self.shake = self.shake.max(1.0);

            if died {
                self.kills += 1;
                self.fx
                    .burst(s.pos - vec2(0.0, 5.0), Color::from_rgba(176, 244, 186, 255), 14);
            }
        }

        let mut drops: Vec<(Item, u16, Vec2)> = Vec::new();
        for a in &mut self.animals {
            if !a.alive || !hit.contains(a.pos - vec2(0.0, 4.0)) {
                continue;
            }

            landed = true;
            let died = a.hurt(w.damage, dir);
            self.fx.text(a.pos - vec2(0.0, 12.0), format!("{}", w.damage), WHITE);
            self.fx
                .burst(a.pos - vec2(0.0, 5.0), Color::from_rgba(200, 60, 60, 255), 6);
            self.shake = self.shake.max(0.8);

            if died {
                let (item, n) = a.drops();
                drops.push((item, n, a.pos));
            }
        }
        for (item, n, pos) in drops {
            if self.inv.add(item, n) > 0 {
                self.toast("Inventori penuh!");
            } else {
                audio::play(Sfx::Pickup);
                self.fx.text(
                    pos - vec2(0.0, 18.0),
                    format!("+{} {}", n, item.name()),
                    Color::from_rgba(255, 150, 140, 255),
                );
            }
        }

        if landed {
            audio::play(Sfx::Hit);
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
            audio::play(Sfx::Hurt);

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
            Animal(usize),
            Npc(usize),
        }

        let held = self.held();
        let weapon = self.weapon();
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
        for (i, a) in self.animals.iter().enumerate() {
            if a.alive {
                items.push((a.pos.y, Item_::Animal(i)));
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
                Item_::Player => self.player.draw(&view, art, held, &weapon),
                Item_::Animal(i) => self.animals[*i].draw(&view, art),
                Item_::Slime(i) => self.slimes[*i].draw(&view, art),
                Item_::Npc(i) => self.npcs[*i].draw(&view, art),
            }
        }

        // Efek tebasan pedang
        if weapon.slash && !self.player.is_dead() {
            if let Some(p) = self.player.swing_progress() {
                let frame = ((p * 3.0) as i32).min(2);
                let center = self.player.attack_center();
                let src = Rect::new(
                    frame as f32 * 32.0,
                    self.player.facing.index() as f32 * 32.0,
                    32.0,
                    32.0,
                );

                view.sprite(&art.slash, src, center - vec2(16.0, 16.0), false, WHITE);
            }
        }

        self.draw_fishing(&view);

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

    fn draw_fishing(&self, view: &View) {
        let Some(f) = &self.fish else {
            return;
        };

        let hand = self.player.pos + vec2(0.0, -8.0) + self.player.facing.dir() * 4.0;
        let bob = if f.bite {
            (self.time as f32 * 30.0).sin() * 1.5
        } else {
            (self.time as f32 * 3.0).sin() * 0.6
        };
        let spot = f.spot + vec2(0.0, bob);

        // Senar: busur sederhana dari tangan ke pelampung
        let n = 14;
        for k in 0..=n {
            let u = k as f32 / n as f32;
            let sag = (u * std::f32::consts::PI).sin() * 6.0;
            let p = hand + (spot - hand) * u + vec2(0.0, sag);
            view.fill(p.x.round(), p.y.round(), 1.0, 1.0, Color::new(0.95, 0.95, 1.0, 0.8));
        }

        view.fill(spot.x - 1.0, spot.y - 2.0, 3.0, 2.0, Color::from_rgba(230, 50, 50, 255));
        view.fill(spot.x - 1.0, spot.y, 3.0, 2.0, WHITE);

        if f.bite {
            let p = self.player.pos - vec2(0.0, 26.0);
            let s = view.to_screen(p);
            let size = 9.0 * view.scale;
            draw_text("!", s.x + view.scale, s.y + view.scale, size, BLACK);
            draw_text("!", s.x, s.y, size, Color::from_rgba(255, 220, 60, 255));
        }
    }

    /// Penanda tile yang akan ditambang / diisi block / diajak interaksi.
    fn draw_target(&self, view: &View) {
        if self.player.is_dead() {
            return;
        }

        let inter = self.find_interaction();
        let (tx, ty) = match inter.and_then(|i| i.tile()) {
            Some(t) => t,
            None => self.target_tile(),
        };
        let x = tx as f32 * TILE;
        let y = ty as f32 * TILE;

        let can_break = self.map.break_info(tx, ty).is_some();
        let sel = self.inv.slots[self.selected];
        let can_place = match sel {
            Some(st) => st.item.placeable().is_some() && self.map.get(tx, ty).open_ground(),
            None => false,
        };
        let interact = inter.and_then(|i| i.tile()).is_some();

        if !(can_break || can_place || interact) {
            return;
        }

        let pulse = 0.55 + 0.25 * (self.time as f32 * 6.0).sin();
        let c = if interact {
            Color::new(0.6, 0.9, 1.0, pulse)
        } else if can_break {
            Color::new(1.0, 0.9, 0.5, pulse)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn press(g: &mut Game) {
        g.controls.action_pressed = true;
        g.controls.action_held = true;
        g.controls.action_released = false;
        g.step_world(0.016);
        g.controls.action_pressed = false;
    }

    fn hold(g: &mut Game, secs: f32) {
        let n = (secs / 0.016) as i32;
        for _ in 0..n {
            g.controls.action_held = true;
            g.controls.action_released = false;
            g.step_world(0.016);
        }
    }

    fn release(g: &mut Game) {
        g.controls.action_held = false;
        g.controls.action_released = true;
        g.step_world(0.016);
        g.controls.action_released = false;
    }

    fn at_door(g: &mut Game) {
        g.player.pos = vec2(7.0 * TILE + 8.0, 12.0 * TILE + 12.0);
        g.player.facing = crate::entities::player::Facing::Up;
        g.cam = g.player.pos;
    }

    #[test]
    fn door_opens_and_closes() {
        let mut g = Game::new(Mode::Survival);
        at_door(&mut g);
        assert_eq!(g.map.get(7, 11), Tile::Door);
        assert!(g.map.get(7, 11).solid());

        press(&mut g);
        release(&mut g);
        assert_eq!(g.map.get(7, 11), Tile::DoorOpen);
        assert!(!g.map.get(7, 11).solid());
        // Ruangan tetap tertutup (atap tetap ada) walau pintu terbuka
        assert!(g.map.region_at(7, 8) >= 0);

        press(&mut g);
        release(&mut g);
        assert_eq!(g.map.get(7, 11), Tile::Door);
    }

    #[test]
    fn mining_needs_a_hold_delay() {
        let mut g = Game::new(Mode::Survival);
        g.player.pos = vec2(13.0 * TILE + 8.0, 16.0 * TILE + 8.0);
        g.player.facing = crate::entities::player::Facing::Right;
        let (tx, ty) = g.target_tile();
        g.map.set(tx, ty, Tile::Planks);

        press(&mut g);
        hold(&mut g, 0.2);
        release(&mut g);
        assert_eq!(g.map.get(tx, ty), Tile::Planks, "ketukan singkat tidak boleh menghancurkan");

        press(&mut g);
        hold(&mut g, 1.6);
        assert_eq!(g.map.get(tx, ty), Tile::Grass);
        assert!(g.inv.count(Item::Wood) >= 1);
    }

    #[test]
    fn chest_tap_opens_not_floor() {
        let mut g = Game::new(Mode::Survival);
        // Peti di (5,7); berdiri di sebelahnya sedikit meleset ke sisi
        g.player.pos = vec2(6.0 * TILE + 2.0, 8.0 * TILE + 10.0);
        g.player.facing = crate::entities::player::Facing::Up;
        let floor_before = g.map.get(6, 7);

        press(&mut g);
        release(&mut g);
        assert!(matches!(g.overlay, Overlay::Chest(5, 7)));
        assert_eq!(g.map.get(6, 7), floor_before);
    }

    #[test]
    fn hunger_food_and_starvation() {
        let mut g = Game::new(Mode::Survival);
        g.hunger = 10.0;
        g.inv.add(Item::CookedMeat, 1);
        let slot = g.inv.slots.iter().position(|s| matches!(s, Some(st) if st.item == Item::CookedMeat)).unwrap();
        g.eat(slot);
        assert_eq!(g.hunger, 20.0);
        assert_eq!(g.inv.count(Item::CookedMeat), 0);

        g.hunger = 0.0;
        g.player.hp = 3;
        for _ in 0..(11.0 / 0.016) as i32 {
            g.update_survival(0.016);
        }
        assert!(g.player.hp < 3 && g.player.hp >= 1, "hp {}", g.player.hp);
    }

    #[test]
    fn crafting_chain_and_weapons() {
        let mut g = Game::new(Mode::Survival);
        g.inv.add(Item::Wood, 30);
        g.inv.add(Item::Stone, 10);
        let idx = |name: &str| crate::items::RECIPES.iter().position(|r| r.name == name).unwrap();

        g.craft(idx("Meja Kerja"));
        assert_eq!(g.inv.count(Item::Workbench), 1);
        g.craft(idx("Pedang Batu"));
        assert_eq!(g.inv.count(Item::StoneSword), 1);
        assert_eq!(g.inv.count(Item::Stone), 7);
        assert_eq!(g.inv.count(Item::Wood), 30 - 8 - 2);

        assert!(weapon_of(Some(Item::StoneSword)).damage > weapon_of(None).damage);
        assert!(weapon_of(Some(Item::StonePickaxe)).tier > weapon_of(Some(Item::WoodPickaxe)).tier);
    }

    #[test]
    fn fishing_cycle() {
        let mut g = Game::new(Mode::Survival);
        g.inv.slots[0] = Some(crate::items::Stack { item: Item::FishingRod, count: 1 });
        g.selected = 0;
        // Berdiri di tepi danau menghadap air
        let mut found = false;
        'o: for y in 3..28 {
            for x in 20..40 {
                if g.map.get(x, y) != Tile::Water && g.map.get(x + 1, y) == Tile::Water {
                    g.player.pos = vec2(x as f32 * TILE + 8.0, y as f32 * TILE + 10.0);
                    g.player.facing = crate::entities::player::Facing::Right;
                    if g.water_ahead().is_some() {
                        found = true;
                        break 'o;
                    }
                }
            }
        }
        assert!(found);

        g.fish_action();
        assert!(g.fish.is_some());
        for _ in 0..(7.0 / 0.016) as i32 {
            g.update_fishing(0.016);
            if g.fish.as_ref().map(|f| f.bite).unwrap_or(false) {
                break;
            }
        }
        assert!(g.fish.as_ref().map(|f| f.bite).unwrap_or(false));
        g.fish_action();
        assert!(g.fish.is_none());
        let got = g.inv.count(Item::RawFish) + g.inv.count(Item::Coin) + g.inv.count(Item::Potion);
        assert!(got >= 1);
    }

    #[test]
    fn hunting_drops_meat() {
        let mut g = Game::new(Mode::Survival);
        assert!(!g.animals.is_empty());
        let p = g.animals[0].pos;
        g.player.pos = p + vec2(-8.0, 0.0);
        g.player.facing = crate::entities::player::Facing::Right;
        let w = weapon_of(Some(Item::StoneSword));
        for _ in 0..4 {
            g.player_attack(&w);
        }
        assert!(g.inv.count(Item::RawMeat) >= 1);
    }

    #[test]
    fn frames_and_overlays_run() {
        let art = Art::new();
        let input = Input::new();
        let mut settings = Settings::new();
        for mode in [Mode::Creative, Mode::Survival, Mode::Hardcore] {
            let mut g = Game::new(mode);
            let ovs = [
                Overlay::None,
                Overlay::Pause,
                Overlay::PauseSettings,
                Overlay::Inventory,
                Overlay::Chest(5, 7),
                Overlay::Dialog { npc: 0, page: 0 },
                Overlay::Dialog { npc: 2, page: 2 },
                Overlay::Trade(1),
                Overlay::Trade(3),
                Overlay::Station(Station::Workbench),
                Overlay::Station(Station::Furnace),
                Overlay::GameOver,
            ];
            for ov in ovs {
                g.overlay = ov;
                for _ in 0..30 {
                    g.frame(0.016, &input, &mut settings, &art);
                }
            }
        }
    }

    #[test]
    fn npc_and_animal_spawns_are_walkable() {
        let g = Game::new(Mode::Survival);
        assert!(g.npcs.len() >= 6);
        for n in &g.npcs {
            let (tx, ty) = ((n.pos.x / TILE) as i32, (n.pos.y / TILE) as i32);
            assert!(!g.map.get(tx, ty).solid(), "NPC di tile padat ({},{})", tx, ty);
        }
    }
}
