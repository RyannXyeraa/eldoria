use std::collections::HashMap;

use macroquad::prelude::*;

use crate::art::*;
use crate::entities::animal::AnimalKind;
use crate::entities::npc::NpcKind;
use crate::game::view::View;
use crate::items::{Item, Stack};
use crate::util::hash;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Grass,
    Grass2,
    Flower,
    Path,
    Water,
    Wall,
    Floor,
    Tree,
    Planks,
    WoodFloor,
    Door,
    Chest,
    Rock,
    DoorOpen,
    Workbench,
    Furnace,
}

impl Tile {
    pub fn solid(self) -> bool {
        matches!(
            self,
            Tile::Tree
                | Tile::Water
                | Tile::Wall
                | Tile::Planks
                | Tile::Chest
                | Tile::Rock
                | Tile::Door
                | Tile::Workbench
                | Tile::Furnace
        )
    }

    /// Penghalang untuk menentukan ruangan tertutup (pintu dianggap tertutup).
    pub fn barrier(self) -> bool {
        matches!(self, Tile::Wall | Tile::Planks | Tile::Door | Tile::DoorOpen)
    }

    /// Tile yang boleh ditimpa saat menaruh block.
    pub fn open_ground(self) -> bool {
        matches!(
            self,
            Tile::Grass
                | Tile::Grass2
                | Tile::Flower
                | Tile::Path
                | Tile::Floor
                | Tile::WoodFloor
        )
    }
}

#[derive(Clone, Copy)]
pub struct BreakInfo {
    pub item: Item,
    pub count: u16,
    pub time: f32,
    /// Tingkat beliung minimum (-1 = tangan kosong boleh).
    pub need: i32,
    pub becomes: Tile,
    pub color: Color,
}

pub struct Map {
    pub w: i32,
    pub h: i32,
    tiles: Vec<Tile>,
    /// Posisi awal pemain (kaki), dalam piksel dunia.
    pub start: Vec2,
    /// Titik muncul slime, dalam piksel dunia.
    pub spawns: Vec<Vec2>,
    pub npc_spawns: Vec<(NpcKind, Vec2)>,
    pub animal_spawns: Vec<(AnimalKind, Vec2)>,
    pub chests: HashMap<(i32, i32), Vec<Option<Stack>>>,
    pub roofs_dirty: bool,
    /// Per tile: id ruangan tertutup (hanya untuk tile bagian dalam), -1 = tidak ada.
    interior: Vec<i32>,
    /// Per tile: id ruangan yang atapnya menutupi tile ini, -1 = tidak ada atap.
    roof: Vec<i32>,
    roof_alpha: Vec<f32>,
}

fn chest_loot(items: &[(Item, u16)]) -> Vec<Option<Stack>> {
    let mut slots: Vec<Option<Stack>> = vec![None; 12];
    for (i, &(item, count)) in items.iter().enumerate() {
        if i < slots.len() {
            slots[i] = Some(Stack { item, count });
        }
    }
    slots
}

impl Map {
    /// Peta pertama: padang rumput, danau, jalan setapak, pondok, dan reruntuhan batu.
    pub fn generate() -> Map {
        let w: i32 = 48;
        let h: i32 = 32;
        let start_tile = (12, 15);
        let at = |x: i32, y: i32| -> usize { (y * w + x) as usize };

        let mut tiles = vec![Tile::Grass; (w * h) as usize];

        // Variasi rumput
        for y in 0..h {
            for x in 0..w {
                let r = hash(x, y, 1) % 100;
                tiles[at(x, y)] = if r < 10 {
                    Tile::Grass2
                } else if r < 14 {
                    Tile::Flower
                } else {
                    Tile::Grass
                };
            }
        }

        // Pohon dan batu acak (kecuali di sekitar titik awal)
        for y in 0..h {
            for x in 0..w {
                let near_start = (x - start_tile.0).abs() <= 5 && (y - start_tile.1).abs() <= 4;
                if near_start {
                    continue;
                }

                let blob = hash(x / 4, y / 4, 3) % 100 < 28;
                let r = hash(x, y, 5) % 100;
                if (blob && r < 55) || r < 3 {
                    tiles[at(x, y)] = Tile::Tree;
                } else if hash(x, y, 13) % 100 < 3 {
                    tiles[at(x, y)] = Tile::Rock;
                }
            }
        }

        // Hutan di tepi peta
        for y in 0..h {
            for x in 0..w {
                let d = x.min(y).min(w - 1 - x).min(h - 1 - y);
                if d < 2 || (d == 2 && hash(x, y, 7) % 100 < 55) {
                    tiles[at(x, y)] = Tile::Tree;
                }
            }
        }

        // Danau
        for y in 0..h {
            for x in 0..w {
                let dx = (x as f32 - 31.0) / 6.5;
                let dy = (y as f32 - 9.0) / 4.5;
                let edge = (hash(x, y, 2) % 100) as f32 / 100.0 * 0.3;
                if dx * dx + dy * dy <= 0.85 + edge {
                    tiles[at(x, y)] = Tile::Water;
                }
            }
        }

        // Pondok kayu: bersihkan area, lalu bangun dinding, lantai, dan pintu
        for y in 5..=12 {
            for x in 3..=11 {
                tiles[at(x, y)] = Tile::Grass;
            }
        }
        for y in 6..=11 {
            for x in 4..=10 {
                let edge = x == 4 || x == 10 || y == 6 || y == 11;
                tiles[at(x, y)] = if edge { Tile::Planks } else { Tile::WoodFloor };
            }
        }
        tiles[at(7, 11)] = Tile::Door;

        // Reruntuhan: bersihkan pohon di sekitarnya, lalu bangun lantai + dinding
        for y in 19..=27 {
            for x in 28..=39 {
                if tiles[at(x, y)] == Tile::Tree || tiles[at(x, y)] == Tile::Rock {
                    tiles[at(x, y)] = Tile::Grass;
                }
            }
        }

        for y in 20..=26 {
            for x in 29..=38 {
                let edge = x == 29 || x == 38 || y == 20 || y == 26;
                let gate = (x == 33 || x == 34) && (y == 20 || y == 26);

                tiles[at(x, y)] = if edge && !gate {
                    if hash(x, y, 9) % 100 < 22 {
                        Tile::Floor
                    } else {
                        Tile::Wall
                    }
                } else {
                    Tile::Floor
                };
            }
        }

        // Jalan setapak (lebar 2 tile)
        for x in 2..(w - 2) {
            for y in 15..=16 {
                if tiles[at(x, y)] != Tile::Water {
                    tiles[at(x, y)] = Tile::Path;
                }
            }
        }
        for y in 2..(h - 2) {
            for x in 12..=13 {
                if tiles[at(x, y)] != Tile::Water {
                    tiles[at(x, y)] = Tile::Path;
                }
            }
        }
        for y in 16..=19 {
            for x in 33..=34 {
                tiles[at(x, y)] = Tile::Path;
            }
        }
        // Jalan dari pintu pondok ke jalan utama
        for y in 12..=14 {
            tiles[at(7, y)] = Tile::Path;
        }

        // Peti
        let mut chests: HashMap<(i32, i32), Vec<Option<Stack>>> = HashMap::new();
        tiles[at(5, 7)] = Tile::Chest;
        chests.insert(
            (5, 7),
            chest_loot(&[
                (Item::Wood, 8),
                (Item::Coin, 3),
                (Item::Potion, 1),
                (Item::Door, 1),
                (Item::Apple, 3),
            ]),
        );
        tiles[at(9, 7)] = Tile::Furnace;
        tiles[at(9, 10)] = Tile::Workbench;
        tiles[at(31, 22)] = Tile::Chest;
        chests.insert(
            (31, 22),
            chest_loot(&[(Item::Stone, 10), (Item::Coin, 5), (Item::Potion, 2)]),
        );

        // Titik muncul slime
        let mut spawns: Vec<Vec2> = Vec::new();
        let mut i = 0;
        while spawns.len() < 9 && i < 4000 {
            let x = 3 + (hash(i, 11, 99) % (w as u32 - 6)) as i32;
            let y = 3 + (hash(i, 12, 99) % (h as u32 - 6)) as i32;
            i += 1;

            let dist = (((x - start_tile.0).pow(2) + (y - start_tile.1).pow(2)) as f32).sqrt();
            if dist < 9.0 {
                continue;
            }

            let mut free = true;
            for oy in -1..=1 {
                for ox in -1..=1 {
                    if tiles[at(x + ox, y + oy)].solid() {
                        free = false;
                    }
                }
            }
            if !free {
                continue;
            }

            let p = vec2(x as f32 * TILE + 8.0, y as f32 * TILE + 12.0);
            if spawns.iter().any(|s| s.distance(p) < 80.0) {
                continue;
            }
            spawns.push(p);
        }

        let npc_spawns = vec![
            (NpcKind::Elder, vec2(15.0 * TILE + 8.0, 13.0 * TILE + 12.0)),
            (NpcKind::Merchant, vec2(8.0 * TILE + 8.0, 8.0 * TILE + 12.0)),
            (NpcKind::Fisherman, vec2(27.0 * TILE + 8.0, 14.0 * TILE + 12.0)),
            (NpcKind::Blacksmith, vec2(36.0 * TILE + 8.0, 17.0 * TILE + 12.0)),
            (NpcKind::Hunter, vec2(20.0 * TILE + 8.0, 24.0 * TILE + 12.0)),
            (NpcKind::Child, vec2(10.0 * TILE + 8.0, 13.0 * TILE + 12.0)),
        ];

        // Bersihkan area di sekitar NPC supaya tidak terjebak di pohon / batu
        for (_, p) in &npc_spawns {
            let cx = (p.x / TILE).floor() as i32;
            let cy = (p.y / TILE).floor() as i32;
            for oy in -1..=1 {
                for ox in -1..=1 {
                    let (x, y) = (cx + ox, cy + oy);
                    if matches!(tiles[at(x, y)], Tile::Tree | Tile::Rock | Tile::Water) {
                        tiles[at(x, y)] = Tile::Grass;
                    }
                }
            }
        }

        // Hewan buruan: kelinci di dekat pohon, rusa di hutan yang lebih dalam
        let mut animal_spawns: Vec<(AnimalKind, Vec2)> = Vec::new();
        let mut j = 0;
        while animal_spawns.len() < 12 && j < 6000 {
            let x = 3 + (hash(j, 21, 77) % (w as u32 - 6)) as i32;
            let y = 3 + (hash(j, 22, 77) % (h as u32 - 6)) as i32;
            j += 1;

            let dist = (((x - start_tile.0).pow(2) + (y - start_tile.1).pow(2)) as f32).sqrt();
            if dist < 7.0 || tiles[at(x, y)].solid() {
                continue;
            }

            let mut trees = 0;
            for oy in -2..=2 {
                for ox in -2..=2 {
                    if tiles[at(x + ox, y + oy)] == Tile::Tree {
                        trees += 1;
                    }
                }
            }
            if trees < 4 {
                continue;
            }

            let p = vec2(x as f32 * TILE + 8.0, y as f32 * TILE + 12.0);
            if animal_spawns.iter().any(|(_, s)| s.distance(p) < 48.0)
                || spawns.iter().any(|s| s.distance(p) < 40.0)
            {
                continue;
            }

            let kind = if animal_spawns.len() % 3 == 2 {
                AnimalKind::Deer
            } else {
                AnimalKind::Rabbit
            };
            animal_spawns.push((kind, p));
        }

        let mut map = Map {
            w,
            h,
            tiles,
            start: vec2(13.0 * TILE, 16.0 * TILE),
            spawns,
            npc_spawns,
            animal_spawns,
            chests,
            roofs_dirty: true,
            interior: Vec::new(),
            roof: Vec::new(),
            roof_alpha: Vec::new(),
        };
        map.recompute_roofs();
        map
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    pub fn get(&self, x: i32, y: i32) -> Tile {
        if !self.in_bounds(x, y) {
            Tile::Tree
        } else {
            self.tiles[(y * self.w + x) as usize]
        }
    }

    pub fn set(&mut self, x: i32, y: i32, t: Tile) {
        if self.in_bounds(x, y) {
            let i = (y * self.w + x) as usize;
            self.tiles[i] = t;
            self.roofs_dirty = true;
        }
    }

    pub fn pixel_size(&self) -> Vec2 {
        vec2(self.w as f32 * TILE, self.h as f32 * TILE)
    }

    /// Info penghancuran block (None = tidak bisa dihancurkan).
    pub fn break_info(&self, x: i32, y: i32) -> Option<BreakInfo> {
        if !self.in_bounds(x, y) {
            return None;
        }

        let c = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);

        let bi = |item: Item, count: u16, time: f32, need: i32, becomes: Tile, color: Color| {
            Some(BreakInfo {
                item,
                count,
                time,
                need,
                becomes,
                color,
            })
        };

        match self.get(x, y) {
            Tile::Tree => bi(Item::Wood, 2, 1.2, -1, Tile::Grass, c(70, 130, 70)),
            Tile::Rock => bi(Item::Stone, 2, 1.0, 0, Tile::Grass, c(150, 150, 164)),
            Tile::Wall => bi(Item::Stone, 1, 1.4, 0, Tile::Floor, c(130, 130, 148)),
            Tile::Planks => bi(Item::Wood, 1, 0.7, -1, Tile::Grass, c(160, 112, 70)),
            Tile::Door | Tile::DoorOpen => {
                bi(Item::Door, 1, 0.5, -1, Tile::Path, c(150, 104, 62))
            }
            Tile::WoodFloor => bi(Item::WoodFloor, 1, 0.25, -1, Tile::Grass, c(180, 136, 90)),
            Tile::Workbench => bi(Item::Workbench, 1, 0.8, -1, Tile::WoodFloor, c(170, 120, 72)),
            Tile::Furnace => bi(Item::Furnace, 1, 1.0, 0, Tile::WoodFloor, c(120, 120, 136)),
            Tile::Chest => {
                let empty = self
                    .chests
                    .get(&(x, y))
                    .map(|v| v.iter().all(|s| s.is_none()))
                    .unwrap_or(true);
                if empty {
                    bi(Item::Chest, 1, 0.8, -1, Tile::WoodFloor, c(170, 120, 72))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn rect_blocked(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let tx0 = (x / TILE).floor() as i32;
        let tx1 = ((x + w - 0.01) / TILE).floor() as i32;
        let ty0 = (y / TILE).floor() as i32;
        let ty1 = ((y + h - 0.01) / TILE).floor() as i32;

        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                if self.get(tx, ty).solid() {
                    return true;
                }
            }
        }
        false
    }

    /// Gerakkan entitas (posisi = titik kaki) dengan tabrakan per sumbu.
    /// Kotak tabrak: lebar `hw * 2`, tinggi `hh`, tepat di atas titik kaki.
    pub fn move_entity(&self, pos: Vec2, delta: Vec2, hw: f32, hh: f32) -> Vec2 {
        let mut p = pos;

        p.x += delta.x;
        if self.rect_blocked(p.x - hw, p.y - hh, hw * 2.0, hh) {
            p.x = pos.x;
        }

        p.y += delta.y;
        if self.rect_blocked(p.x - hw, p.y - hh, hw * 2.0, hh) {
            p.y = pos.y;
        }

        p
    }

    // -----------------------------------------------------------------------
    // Atap / ruangan tertutup
    // -----------------------------------------------------------------------

    /// Cari ruangan tertutup (dikelilingi dinding/kayu/pintu, kecil, tidak menyentuh tepi peta).
    pub fn recompute_roofs(&mut self) {
        let n = (self.w * self.h) as usize;
        let mut comp = vec![-1i32; n];
        let mut interior = vec![-1i32; n];
        let mut next: i32 = 0;

        for start in 0..n {
            if comp[start] != -1 || self.tiles[start].barrier() {
                continue;
            }

            let id = next;
            next += 1;
            comp[start] = id;

            let mut stack = vec![start];
            let mut members: Vec<usize> = Vec::new();
            let mut touches_edge = false;

            while let Some(i) = stack.pop() {
                members.push(i);
                let x = (i as i32) % self.w;
                let y = (i as i32) / self.w;

                if x == 0 || y == 0 || x == self.w - 1 || y == self.h - 1 {
                    touches_edge = true;
                }

                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = x + dx;
                    let ny = y + dy;
                    if !self.in_bounds(nx, ny) {
                        continue;
                    }
                    let ni = (ny * self.w + nx) as usize;
                    if comp[ni] == -1 && !self.tiles[ni].barrier() {
                        comp[ni] = id;
                        stack.push(ni);
                    }
                }
            }

            if !touches_edge && members.len() <= 300 {
                for m in members {
                    interior[m] = id;
                }
            }
        }

        // Atap menutupi bagian dalam + dinding yang menempel (kecuali pintu)
        let mut roof = interior.clone();
        for i in 0..n {
            if !self.tiles[i].barrier() || matches!(self.tiles[i], Tile::Door | Tile::DoorOpen) {
                continue;
            }

            let x = (i as i32) % self.w;
            let y = (i as i32) / self.w;

            'search: for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = x + dx;
                    let ny = y + dy;
                    if !self.in_bounds(nx, ny) {
                        continue;
                    }
                    let r = interior[(ny * self.w + nx) as usize];
                    if r >= 0 {
                        roof[i] = r;
                        break 'search;
                    }
                }
            }
        }

        self.interior = interior;
        self.roof = roof;
        self.roof_alpha = vec![1.0; next as usize];
        self.roofs_dirty = false;
    }

    pub fn region_at(&self, tx: i32, ty: i32) -> i32 {
        if !self.in_bounds(tx, ty) || self.interior.is_empty() {
            return -1;
        }
        self.interior[(ty * self.w + tx) as usize]
    }

    /// Atap ruangan tempat pemain berada memudar; atap lainnya tetap terlihat.
    pub fn update_roof_alpha(&mut self, ptx: i32, pty: i32, dt: f32, snap: bool) {
        let pr = self.region_at(ptx, pty);

        for (r, a) in self.roof_alpha.iter_mut().enumerate() {
            let target = if r as i32 == pr { 0.0 } else { 1.0 };
            if snap {
                *a = target;
            } else {
                let step = 5.0 * dt;
                if *a < target {
                    *a = (*a + step).min(target);
                } else {
                    *a = (*a - step).max(target);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Menggambar
    // -----------------------------------------------------------------------

    fn visible(&self, view: &View, extra_bottom: i32) -> (i32, i32, i32, i32) {
        let x0 = ((view.origin.x / TILE).floor() as i32).max(0);
        let y0 = ((view.origin.y / TILE).floor() as i32).max(0);
        let x1 = (((view.origin.x + view.size.x) / TILE).floor() as i32).min(self.w - 1);
        let y1 = ((((view.origin.y + view.size.y) / TILE).floor() as i32) + extra_bottom)
            .min(self.h - 1);
        (x0, y0, x1, y1)
    }

    pub fn draw_ground(&self, view: &View, art: &Art, time: f64) {
        let (x0, y0, x1, y1) = self.visible(view, 0);
        let water_frame = ((time * 2.4) as usize) % 4;
        let size = TILE * view.scale;

        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let idx = match self.get(tx, ty) {
                    Tile::Grass | Tile::Tree => T_GRASS,
                    Tile::Grass2 => T_GRASS2,
                    Tile::Flower => T_FLOWER,
                    Tile::Path => T_PATH,
                    Tile::Water => [T_WATER0, T_WATER1, T_WATER2, T_WATER3][water_frame],
                    Tile::Wall => T_WALL,
                    Tile::Floor => T_FLOOR,
                    Tile::Planks => T_PLANKS,
                    Tile::WoodFloor => T_WOODFLOOR,
                    Tile::Door => T_DOOR,
                    Tile::DoorOpen => T_DOOR_OPEN,
                    Tile::Chest => T_CHEST,
                    Tile::Rock => T_ROCK,
                    Tile::Workbench => T_WORKBENCH,
                    Tile::Furnace => T_FURNACE,
                };

                let s = view.to_screen(vec2(tx as f32 * TILE, ty as f32 * TILE));
                draw_texture_ex(
                    &art.tiles[idx],
                    s.x,
                    s.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(size, size)),
                        ..Default::default()
                    },
                );
            }
        }

        // Efek tambahan: air (busa tepi, kedalaman, kilau) dan api tungku
        let t = time as f32;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let x = tx as f32 * TILE;
                let y = ty as f32 * TILE;

                match self.get(tx, ty) {
                    Tile::Water => self.draw_water_fx(view, tx, ty, x, y, t),
                    Tile::Furnace => {
                        let k = ((t * 9.0) as i32 + tx * 3 + ty) % 3;
                        let (fx, fy) = match k {
                            0 => (7.0, 9.0),
                            1 => (8.0, 8.0),
                            _ => (6.0, 9.0),
                        };
                        view.fill(x + fx, y + fy, 2.0, 3.0, Color::from_rgba(255, 200, 70, 255));
                        view.fill(x + fx, y + fy + 2.0, 2.0, 1.0, Color::from_rgba(255, 120, 40, 255));
                    }
                    _ => {}
                }
            }
        }
    }

    fn draw_water_fx(&self, view: &View, tx: i32, ty: i32, x: f32, y: f32, t: f32) {
        let water = |dx: i32, dy: i32| self.get(tx + dx, ty + dy) == Tile::Water;
        let pulse = 0.55 + 0.25 * (t * 2.2 + (tx + ty) as f32 * 0.7).sin();
        let foam = Color::new(0.92, 0.97, 1.0, pulse);
        let foam2 = Color::new(0.80, 0.92, 1.0, pulse * 0.55);

        // Busa tipis di tepi yang berbatasan dengan daratan
        if !water(0, -1) {
            view.fill(x, y, TILE, 1.0, foam);
            view.fill(x, y + 1.0, TILE, 1.0, foam2);
        }
        if !water(0, 1) {
            view.fill(x, y + TILE - 1.0, TILE, 1.0, foam);
            view.fill(x, y + TILE - 2.0, TILE, 1.0, foam2);
        }
        if !water(-1, 0) {
            view.fill(x, y, 1.0, TILE, foam);
            view.fill(x + 1.0, y, 1.0, TILE, foam2);
        }
        if !water(1, 0) {
            view.fill(x + TILE - 1.0, y, 1.0, TILE, foam);
            view.fill(x + TILE - 2.0, y, 1.0, TILE, foam2);
        }

        // Air yang jauh dari tepi tampak lebih dalam (lebih gelap)
        let deep = water(-1, 0) && water(1, 0) && water(0, -1) && water(0, 1);
        if deep {
            let very = water(-1, -1) && water(1, -1) && water(-1, 1) && water(1, 1);
            let a = if very { 0.20 } else { 0.10 };
            view.fill(x, y, TILE, TILE, Color::new(0.0, 0.05, 0.2, a));
        }

        // Kilau cahaya yang berkedip di permukaan
        let slot = (t * 3.0) as i32;
        let h = hash(tx, ty, 300 + slot);
        if h % 9 == 0 {
            let sx = (h / 9 % 13) as f32 + 1.0;
            let sy = (h / 127 % 13) as f32 + 1.0;
            view.fill(x + sx, y + sy, 1.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.85));
            if h % 2 == 0 {
                view.fill(x + sx + 1.0, y + sy, 1.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.45));
            }
        }
    }

    /// Atap bangunan (digambar paling akhir, di atas entitas).
    pub fn draw_roofs(&self, view: &View, art: &Art) {
        if self.roof.is_empty() {
            return;
        }

        let (x0, y0, x1, y1) = self.visible(view, 0);
        let size = TILE * view.scale;

        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let r = self.roof[(ty * self.w + tx) as usize];
                if r < 0 {
                    continue;
                }

                let a = self.roof_alpha[r as usize];
                if a < 0.01 {
                    continue;
                }

                let s = view.to_screen(vec2(tx as f32 * TILE, ty as f32 * TILE));
                draw_texture_ex(
                    &art.roof,
                    s.x,
                    s.y,
                    Color::new(1.0, 1.0, 1.0, a),
                    DrawTextureParams {
                        dest_size: Some(vec2(size, size)),
                        ..Default::default()
                    },
                );
            }
        }
    }

    /// Pohon yang terlihat (digambar terpisah supaya bisa di-sort dengan entitas).
    pub fn visible_trees(&self, view: &View) -> Vec<(i32, i32)> {
        let (x0, y0, x1, y1) = self.visible(view, 1);
        let mut out = Vec::new();

        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if self.get(tx, ty) == Tile::Tree {
                    out.push((tx, ty));
                }
            }
        }
        out
    }
}
