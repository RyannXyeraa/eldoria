use macroquad::prelude::*;

use crate::art::*;
use crate::game::view::View;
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
}

impl Tile {
    pub fn solid(self) -> bool {
        matches!(self, Tile::Tree | Tile::Water | Tile::Wall)
    }
}

pub struct Map {
    pub w: i32,
    pub h: i32,
    tiles: Vec<Tile>,
    /// Posisi awal pemain (kaki), dalam piksel dunia.
    pub start: Vec2,
    /// Titik muncul slime, dalam piksel dunia.
    pub spawns: Vec<Vec2>,
}

impl Map {
    /// Peta pertama: padang rumput, danau, jalan setapak, dan reruntuhan batu.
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

        // Pohon acak berkelompok (kecuali di sekitar titik awal)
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

        // Reruntuhan: bersihkan pohon di sekitarnya, lalu bangun lantai + dinding
        for y in 19..=27 {
            for x in 28..=39 {
                if tiles[at(x, y)] == Tile::Tree {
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

        Map {
            w,
            h,
            tiles,
            start: vec2(13.0 * TILE, 16.0 * TILE),
            spawns,
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            Tile::Tree
        } else {
            self.tiles[(y * self.w + x) as usize]
        }
    }

    pub fn pixel_size(&self) -> Vec2 {
        vec2(self.w as f32 * TILE, self.h as f32 * TILE)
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
        let water_frame = ((time * 1.5) as i32) % 2;
        let size = TILE * view.scale;

        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let idx = match self.get(tx, ty) {
                    Tile::Grass | Tile::Tree => T_GRASS,
                    Tile::Grass2 => T_GRASS2,
                    Tile::Flower => T_FLOWER,
                    Tile::Path => T_PATH,
                    Tile::Water => {
                        if water_frame == 0 {
                            T_WATER0
                        } else {
                            T_WATER1
                        }
                    }
                    Tile::Wall => T_WALL,
                    Tile::Floor => T_FLOOR,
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
