//! Semua pixel art dibuat lewat kode (prosedural), jadi game tidak butuh file
//! aset eksternal. Nanti sprite bisa diganti PNG asli lewat folder `assets/`.

use macroquad::prelude::*;

use crate::util::hash;

pub const TILE: f32 = 16.0;

pub const T_GRASS: usize = 0;
pub const T_GRASS2: usize = 1;
pub const T_FLOWER: usize = 2;
pub const T_PATH: usize = 3;
pub const T_WATER0: usize = 4;
pub const T_WATER1: usize = 5;
pub const T_WALL: usize = 6;
pub const T_FLOOR: usize = 7;
pub const T_PLANKS: usize = 8;
pub const T_WOODFLOOR: usize = 9;
pub const T_DOOR: usize = 10;
pub const T_CHEST: usize = 11;
pub const T_ROCK: usize = 12;

pub struct Art {
    /// Satu tekstur per jenis tile (16x16), diindeks dengan konstanta T_*.
    pub tiles: Vec<Texture2D>,
    /// Pohon 16x24 (tajuk melewati tile ke atas).
    pub tree: Texture2D,
    /// Sheet hero: kolom = frame (diam, jalan A, jalan B), baris = arah (bawah, atas, samping).
    pub hero: Texture2D,
    /// Slime: 2 frame 16x16.
    pub slime: Texture2D,
    /// Efek tebasan: 3 frame x 4 arah (bawah, atas, kiri, kanan), 32x32.
    pub slash: Texture2D,
    /// Hati HUD: penuh (x=0) dan kosong (x=12), 12x12.
    pub hearts: Texture2D,
    /// Sprite NPC (sheet sama seperti hero): 0 = tetua, 1 = pedagang.
    pub npcs: Vec<Texture2D>,
    /// Ikon item 16x16, diindeks dengan Item::index().
    pub items: Vec<Texture2D>,
    /// Atap bangunan.
    pub roof: Texture2D,
}

impl Art {
    pub fn new() -> Self {
        let tiles = vec![
            to_tex(&grass_tile(1, false)),
            to_tex(&grass_tile(2, false)),
            to_tex(&grass_tile(3, true)),
            to_tex(&path_tile()),
            to_tex(&water_tile(0)),
            to_tex(&water_tile(1)),
            to_tex(&wall_tile()),
            to_tex(&floor_tile()),
            to_tex(&planks_tile()),
            to_tex(&woodfloor_tile()),
            to_tex(&door_tile()),
            to_tex(&chest_tile()),
            to_tex(&rock_tile()),
        ];

        Self {
            tiles,
            tree: to_tex(&tree_image()),
            hero: to_tex(&hero_sheet(&hero_palette())),
            slime: to_tex(&slime_sheet()),
            slash: to_tex(&slash_sheet()),
            hearts: to_tex(&heart_sheet()),
            npcs: vec![
                to_tex(&hero_sheet(&elder_palette())),
                to_tex(&hero_sheet(&merchant_palette())),
            ],
            items: item_icons().iter().map(to_tex).collect(),
            roof: to_tex(&roof_tile()),
        }
    }
}

// ---------------------------------------------------------------------------
// Helper gambar
// ---------------------------------------------------------------------------

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn new_img(w: i32, h: i32) -> Image {
    Image::gen_image_color(w as u16, h as u16, BLANK)
}

fn to_tex(img: &Image) -> Texture2D {
    let tex = Texture2D::from_image(img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

fn put(img: &mut Image, x: i32, y: i32, c: Color) {
    if x >= 0 && y >= 0 && x < img.width as i32 && y < img.height as i32 {
        img.set_pixel(x as u32, y as u32, c);
    }
}

fn rect(img: &mut Image, x: i32, y: i32, w: i32, h: i32, c: Color) {
    for yy in y..y + h {
        for xx in x..x + w {
            put(img, xx, yy, c);
        }
    }
}

/// Garis tepi 1px di sekeliling bagian yang tidak transparan (dalam satu frame).
fn outline(img: &mut Image, ox: i32, oy: i32, w: i32, h: i32, c: Color) {
    let mut marks: Vec<(i32, i32)> = Vec::new();

    for y in 0..h {
        for x in 0..w {
            if img.get_pixel((ox + x) as u32, (oy + y) as u32).a > 0.5 {
                continue;
            }

            let mut near = false;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                if img.get_pixel((ox + nx) as u32, (oy + ny) as u32).a > 0.5 {
                    near = true;
                }
            }

            if near {
                marks.push((ox + x, oy + y));
            }
        }
    }

    for (x, y) in marks {
        put(img, x, y, c);
    }
}

// ---------------------------------------------------------------------------
// Tile
// ---------------------------------------------------------------------------

fn grass_tile(seed: i32, flowers: bool) -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 0, 0, 16, 16, rgb(88, 148, 80));

    for y in 0..16 {
        for x in 0..16 {
            let r = hash(x, y, seed) % 100;
            if r < 7 {
                put(&mut img, x, y, rgb(74, 130, 70));
            } else if r < 10 {
                put(&mut img, x, y, rgb(112, 172, 96));
            }
        }
    }

    if flowers {
        for k in 0..3 {
            let fx = 2 + (hash(k, 1, seed) % 12) as i32;
            let fy = 2 + (hash(k, 2, seed) % 12) as i32;
            let petal = if k % 2 == 0 {
                rgb(250, 250, 250)
            } else {
                rgb(250, 170, 200)
            };

            put(&mut img, fx - 1, fy, petal);
            put(&mut img, fx + 1, fy, petal);
            put(&mut img, fx, fy - 1, petal);
            put(&mut img, fx, fy + 1, petal);
            put(&mut img, fx, fy, rgb(250, 210, 70));
        }
    }

    img
}

fn path_tile() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 0, 0, 16, 16, rgb(196, 160, 108));

    for y in 0..16 {
        for x in 0..16 {
            let r = hash(x, y, 21) % 100;
            if r < 8 {
                put(&mut img, x, y, rgb(172, 136, 90));
            } else if r < 12 {
                put(&mut img, x, y, rgb(214, 182, 132));
            }
        }
    }

    for k in 0..2 {
        let px = 2 + (hash(k, 5, 22) % 11) as i32;
        let py = 2 + (hash(k, 6, 22) % 11) as i32;
        rect(&mut img, px, py, 2, 1, rgb(150, 120, 88));
        put(&mut img, px, py - 1, rgb(176, 148, 112));
    }

    img
}

fn water_tile(frame: i32) -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 0, 0, 16, 16, rgb(62, 128, 204));

    for y in 0..16 {
        for x in 0..16 {
            if hash(x, y, 50) % 100 < 8 {
                put(&mut img, x, y, rgb(52, 110, 186));
            }
        }
    }

    let waves = [(2, 3), (10, 8), (5, 12)];
    for (wx, wy) in waves {
        for i in 0..3 {
            put(&mut img, (wx + frame * 3 + i) % 16, wy, rgb(134, 192, 246));
        }
    }

    img
}

fn wall_tile() -> Image {
    let mut img = new_img(16, 16);
    let stone = rgb(128, 128, 146);
    let mortar = rgb(78, 78, 96);
    let hi = rgb(158, 158, 174);

    rect(&mut img, 0, 0, 16, 16, stone);

    for row in 0..3 {
        let by = row * 5;
        rect(&mut img, 0, by, 16, 1, hi);
        rect(&mut img, 0, by + 4, 16, 1, mortar);
        if row % 2 == 0 {
            rect(&mut img, 7, by, 1, 5, mortar);
        } else {
            rect(&mut img, 15, by, 1, 5, mortar);
        }
    }
    rect(&mut img, 0, 15, 16, 1, mortar);

    img
}

fn floor_tile() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 0, 0, 16, 16, rgb(142, 136, 130));

    for y in 0..16 {
        for x in 0..16 {
            if hash(x, y, 60) % 100 < 6 {
                put(&mut img, x, y, rgb(124, 118, 114));
            }
        }
    }

    rect(&mut img, 0, 7, 16, 1, rgb(112, 106, 104));
    rect(&mut img, 7, 0, 1, 16, rgb(112, 106, 104));

    img
}

// ---------------------------------------------------------------------------
// Pohon
// ---------------------------------------------------------------------------

fn tree_image() -> Image {
    let mut img = new_img(16, 24);

    // Batang
    rect(&mut img, 6, 15, 4, 7, rgb(112, 76, 46));
    rect(&mut img, 6, 15, 1, 7, rgb(138, 98, 62));
    rect(&mut img, 9, 15, 1, 7, rgb(84, 54, 32));

    // Tajuk
    for y in 0..18 {
        for x in 0..16 {
            let dx = (x as f32 + 0.5 - 8.0) / 8.0;
            let dy = (y as f32 + 0.5 - 9.0) / 9.0;
            let d = dx * dx + dy * dy;
            if d > 1.0 {
                continue;
            }

            let c = if d > 0.74 {
                rgb(30, 88, 50)
            } else if dx + dy < -0.7 {
                rgb(96, 172, 92)
            } else if hash(x, y, 31) % 7 == 0 {
                rgb(38, 108, 58)
            } else {
                rgb(52, 130, 66)
            };
            put(&mut img, x, y, c);
        }
    }

    outline(&mut img, 0, 0, 16, 24, rgb(22, 58, 38));

    // Bayangan di tanah (setelah outline supaya tidak ikut diberi garis tepi)
    let shadow = Color::from_rgba(20, 50, 30, 90);
    rect(&mut img, 3, 21, 10, 2, shadow);
    rect(&mut img, 5, 20, 6, 1, shadow);
    rect(&mut img, 5, 23, 6, 1, shadow);

    img
}

// ---------------------------------------------------------------------------
// Hero
// ---------------------------------------------------------------------------

struct Palette {
    hair: Color,
    hair_hi: Color,
    tunic: Color,
    tunic_d: Color,
    pants: Color,
}

fn hero_palette() -> Palette {
    Palette {
        hair: rgb(96, 56, 40),
        hair_hi: rgb(132, 84, 56),
        tunic: rgb(64, 108, 208),
        tunic_d: rgb(44, 76, 160),
        pants: rgb(78, 66, 104),
    }
}

fn elder_palette() -> Palette {
    Palette {
        hair: rgb(226, 226, 232),
        hair_hi: rgb(255, 255, 255),
        tunic: rgb(124, 82, 176),
        tunic_d: rgb(88, 56, 132),
        pants: rgb(60, 50, 90),
    }
}

fn merchant_palette() -> Palette {
    Palette {
        hair: rgb(52, 38, 32),
        hair_hi: rgb(84, 64, 52),
        tunic: rgb(214, 144, 62),
        tunic_d: rgb(160, 100, 40),
        pants: rgb(92, 72, 52),
    }
}

fn hero_sheet(p: &Palette) -> Image {
    let mut img = new_img(48, 48);

    for dir in 0..3 {
        for f in 0..3 {
            draw_hero(&mut img, f * 16, dir * 16, dir, f, p);
            outline(&mut img, f * 16, dir * 16, 16, 16, rgb(34, 26, 46));
        }
    }

    img
}

fn draw_hero(img: &mut Image, ox: i32, oy: i32, dir: i32, f: i32, p: &Palette) {
    let skin = rgb(244, 204, 164);
    let hair = p.hair;
    let hair_hi = p.hair_hi;
    let tunic = p.tunic;
    let tunic_d = p.tunic_d;
    let belt = rgb(240, 196, 64);
    let pants = p.pants;
    let boots = rgb(96, 60, 42);
    let eye = rgb(36, 28, 48);

    let lo = if f == 1 { -1 } else { 0 };
    let ro = if f == 2 { -1 } else { 0 };

    let mut r = |x: i32, y: i32, w: i32, h: i32, c: Color| rect(&mut *img, ox + x, oy + y, w, h, c);

    match dir {
        0 => {
            // Depan
            r(3, 1, 10, 9, skin);
            r(3, 1, 10, 3, hair);
            r(3, 4, 2, 3, hair);
            r(11, 4, 2, 3, hair);
            r(5, 1, 3, 1, hair_hi);
            r(5, 6, 1, 2, eye);
            r(10, 6, 1, 2, eye);

            r(4, 10, 8, 4, tunic);
            r(4, 12, 8, 1, belt);
            r(3, 10, 1, 3, tunic_d);
            r(12, 10, 1, 3, tunic_d);
            r(3, 13, 1, 1, skin);
            r(12, 13, 1, 1, skin);

            r(5, 14 + lo, 2, 1, pants);
            r(5, 15 + lo, 2, 1, boots);
            r(9, 14 + ro, 2, 1, pants);
            r(9, 15 + ro, 2, 1, boots);
        }
        1 => {
            // Belakang
            r(3, 1, 10, 9, hair);
            r(4, 1, 3, 1, hair_hi);
            r(3, 9, 10, 1, rgb(76, 44, 32));

            r(4, 10, 8, 4, tunic_d);
            r(4, 12, 8, 1, belt);
            r(3, 10, 1, 3, tunic_d);
            r(12, 10, 1, 3, tunic_d);
            r(3, 13, 1, 1, skin);
            r(12, 13, 1, 1, skin);

            r(5, 14 + lo, 2, 1, pants);
            r(5, 15 + lo, 2, 1, boots);
            r(9, 14 + ro, 2, 1, pants);
            r(9, 15 + ro, 2, 1, boots);
        }
        _ => {
            // Samping (menghadap kiri; kanan = flip)
            r(4, 1, 9, 9, skin);
            r(4, 1, 9, 3, hair);
            r(9, 4, 4, 5, hair);
            r(5, 1, 3, 1, hair_hi);
            r(5, 6, 1, 2, eye);

            r(5, 10, 7, 4, tunic);
            r(5, 12, 7, 1, belt);
            r(6, 10, 3, 3, tunic_d);
            r(6, 13, 2, 1, skin);

            r(5, 14 + lo, 3, 1, pants);
            r(5, 15 + lo, 3, 1, boots);
            r(8, 14 + ro, 3, 1, pants);
            r(8, 15 + ro, 3, 1, boots);
        }
    }
}

// ---------------------------------------------------------------------------
// Slime
// ---------------------------------------------------------------------------

fn slime_sheet() -> Image {
    let mut img = new_img(32, 16);

    // (pusat y, radius x, radius y, posisi mata)
    let frames = [(10.5f32, 7.0f32, 4.8f32, 9i32), (11.4, 7.6, 4.1, 10)];

    for (i, &(cy, rx, ry, eye_y)) in frames.iter().enumerate() {
        let ox = i as i32 * 16;

        for y in 0..16 {
            for x in 0..16 {
                let dx = (x as f32 + 0.5 - 8.0) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let d = dx * dx + dy * dy;
                if d > 1.0 {
                    continue;
                }

                let c = if d > 0.72 || dy > 0.6 {
                    rgb(56, 150, 92)
                } else if dx < -0.25 && dy < -0.25 {
                    rgb(176, 244, 186)
                } else {
                    rgb(96, 204, 124)
                };
                put(&mut img, ox + x, y, c);
            }
        }

        rect(&mut img, ox + 5, eye_y, 2, 2, rgb(30, 36, 48));
        rect(&mut img, ox + 9, eye_y, 2, 2, rgb(30, 36, 48));
        put(&mut img, ox + 5, eye_y, rgb(240, 250, 255));
        put(&mut img, ox + 9, eye_y, rgb(240, 250, 255));

        outline(&mut img, ox, 0, 16, 16, rgb(26, 76, 54));
    }

    img
}

// ---------------------------------------------------------------------------
// Efek tebasan pedang
// ---------------------------------------------------------------------------

fn slash_sheet() -> Image {
    let mut img = new_img(96, 128);
    let dirs = [(0.0f32, 1.0f32), (0.0, -1.0), (-1.0, 0.0), (1.0, 0.0)];

    for (row, &(fx, fy)) in dirs.iter().enumerate() {
        for frame in 0..3 {
            for y in 0..32 {
                for x in 0..32 {
                    let vx = x as f32 + 0.5 - 16.0;
                    let vy = y as f32 + 0.5 - 16.0;
                    let forward = vx * fx + vy * fy;
                    let side = -vx * fy + vy * fx;
                    let r = (vx * vx + vy * vy).sqrt();

                    if forward <= 2.0 || r < 10.5 || r > 15.8 {
                        continue;
                    }

                    let a = side / forward;
                    if a.abs() > 1.7 {
                        continue;
                    }

                    // Sapuan dari satu sisi ke sisi lain selama 3 frame
                    let u = (a + 1.7) / 3.4;
                    let (lo, hi) = match frame {
                        0 => (0.0, 0.5),
                        1 => (0.25, 0.8),
                        _ => (0.5, 1.0),
                    };
                    if u < lo || u > hi {
                        continue;
                    }

                    let c = if r > 14.0 {
                        rgb(255, 255, 255)
                    } else if r > 12.0 {
                        rgb(210, 236, 255)
                    } else {
                        rgb(150, 200, 250)
                    };

                    put(&mut img, frame * 32 + x, row as i32 * 32 + y, c);
                }
            }
        }
    }

    img
}

// ---------------------------------------------------------------------------
// Hati HUD
// ---------------------------------------------------------------------------

fn heart_sheet() -> Image {
    let mut img = new_img(24, 12);
    let styles = [
        (rgb(226, 56, 72), rgb(255, 170, 170)),
        (rgb(66, 58, 74), rgb(96, 88, 104)),
    ];

    for (i, &(fill, hi)) in styles.iter().enumerate() {
        let ox = i as i32 * 12;

        for py in 0..12 {
            for px in 0..12 {
                let x = ((px - 1) as f32 + 0.5 - 5.0) / 4.6;
                let y = (5.3 - ((py - 1) as f32 + 0.5)) / 4.0;
                let a = x * x + y * y - 1.0;
                if a * a * a - x * x * y * y * y <= 0.0 {
                    put(&mut img, ox + px, py, fill);
                }
            }
        }

        put(&mut img, ox + 3, 3, hi);
        put(&mut img, ox + 3, 4, hi);
        outline(&mut img, ox, 0, 12, 12, rgb(36, 14, 26));
    }

    img
}

// ---------------------------------------------------------------------------
// Tile tambahan
// ---------------------------------------------------------------------------

fn ellipse(img: &mut Image, cx: f32, cy: f32, rx: f32, ry: f32, c: Color) {
    for y in 0..img.height as i32 {
        for x in 0..img.width as i32 {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            if dx * dx + dy * dy <= 1.0 {
                put(img, x, y, c);
            }
        }
    }
}

fn planks_tile() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 0, 0, 16, 16, rgb(152, 106, 64));

    for row in 0..4 {
        let y = row * 4;
        rect(&mut img, 0, y, 16, 1, rgb(182, 134, 86));
        rect(&mut img, 0, y + 3, 16, 1, rgb(110, 74, 42));
        let sx = if row % 2 == 0 { 5 } else { 11 };
        rect(&mut img, sx, y + 1, 1, 2, rgb(122, 82, 48));
        put(&mut img, sx - 2, y + 1, rgb(90, 60, 36));
    }

    img
}

fn woodfloor_tile() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 0, 0, 16, 16, rgb(178, 134, 88));

    for row in 0..4 {
        let y = row * 4;
        rect(&mut img, 0, y + 3, 16, 1, rgb(138, 98, 62));
        let sx = if row % 2 == 0 { 3 } else { 11 };
        rect(&mut img, sx, y, 1, 3, rgb(150, 110, 70));
        if hash(row, 3, 71) % 3 == 0 {
            put(&mut img, 8, y + 1, rgb(160, 118, 76));
        }
    }

    img
}

fn door_tile() -> Image {
    let mut img = path_tile();
    rect(&mut img, 2, 1, 12, 14, rgb(140, 94, 54));
    rect(&mut img, 2, 1, 12, 1, rgb(176, 128, 80));
    rect(&mut img, 2, 14, 12, 1, rgb(96, 62, 36));
    rect(&mut img, 2, 1, 1, 14, rgb(100, 66, 38));
    rect(&mut img, 13, 1, 1, 14, rgb(100, 66, 38));
    rect(&mut img, 6, 2, 1, 12, rgb(110, 74, 42));
    rect(&mut img, 9, 2, 1, 12, rgb(110, 74, 42));
    rect(&mut img, 11, 8, 1, 2, rgb(244, 204, 72));
    img
}

fn chest_tile() -> Image {
    let mut img = woodfloor_tile();
    let dark = rgb(70, 44, 26);

    rect(&mut img, 2, 4, 12, 10, dark);
    rect(&mut img, 3, 5, 10, 8, rgb(150, 100, 56));
    rect(&mut img, 3, 5, 10, 3, rgb(180, 126, 72));
    rect(&mut img, 3, 8, 10, 1, dark);
    rect(&mut img, 3, 12, 10, 1, rgb(110, 72, 40));
    rect(&mut img, 7, 7, 2, 3, rgb(240, 204, 80));
    rect(&mut img, 7, 8, 2, 1, rgb(176, 136, 36));
    img
}

fn rock_tile() -> Image {
    let mut img = grass_tile(4, false);
    ellipse(&mut img, 8.5, 12.5, 6.5, 2.6, rgb(62, 104, 62));
    ellipse(&mut img, 8.0, 10.0, 6.0, 4.6, rgb(96, 96, 110));
    ellipse(&mut img, 8.0, 9.0, 6.0, 4.4, rgb(142, 142, 156));
    ellipse(&mut img, 6.4, 7.4, 2.8, 1.8, rgb(188, 188, 200));
    put(&mut img, 10, 10, rgb(110, 110, 124));
    put(&mut img, 9, 11, rgb(110, 110, 124));
    img
}

fn roof_tile() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 0, 0, 16, 16, rgb(176, 78, 62));

    for row in 0..4 {
        let y = row * 4;
        rect(&mut img, 0, y, 16, 1, rgb(208, 108, 82));
        rect(&mut img, 0, y + 3, 16, 1, rgb(118, 46, 42));
        let off = if row % 2 == 0 { 0 } else { 4 };
        rect(&mut img, off, y + 1, 1, 2, rgb(142, 58, 48));
        rect(&mut img, off + 8, y + 1, 1, 2, rgb(142, 58, 48));
    }

    img
}

// ---------------------------------------------------------------------------
// Ikon item
// ---------------------------------------------------------------------------

fn item_icons() -> Vec<Image> {
    vec![
        icon_wood(),
        icon_stone(),
        icon_door(),
        icon_woodfloor(),
        icon_coin(),
        icon_potion(),
    ]
}

fn icon_wood() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 2, 6, 12, 6, rgb(124, 84, 50));
    rect(&mut img, 2, 6, 12, 1, rgb(154, 110, 68));
    rect(&mut img, 2, 11, 12, 1, rgb(92, 60, 36));
    rect(&mut img, 8, 7, 1, 3, rgb(96, 64, 38));
    rect(&mut img, 11, 8, 1, 3, rgb(96, 64, 38));
    ellipse(&mut img, 4.0, 9.0, 2.6, 3.4, rgb(214, 176, 120));
    ellipse(&mut img, 4.0, 9.0, 1.3, 1.8, rgb(176, 134, 84));
    outline(&mut img, 0, 0, 16, 16, rgb(48, 30, 20));
    img
}

fn icon_stone() -> Image {
    let mut img = new_img(16, 16);
    ellipse(&mut img, 8.5, 10.0, 6.0, 4.8, rgb(104, 104, 118));
    ellipse(&mut img, 8.0, 9.0, 6.0, 4.8, rgb(146, 146, 158));
    ellipse(&mut img, 6.4, 7.4, 2.6, 1.8, rgb(190, 190, 202));
    outline(&mut img, 0, 0, 16, 16, rgb(44, 44, 58));
    img
}

fn icon_door() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 4, 1, 8, 14, rgb(150, 104, 62));
    rect(&mut img, 4, 1, 8, 1, rgb(184, 136, 84));
    rect(&mut img, 7, 2, 1, 12, rgb(112, 76, 44));
    rect(&mut img, 5, 3, 2, 4, rgb(126, 86, 50));
    rect(&mut img, 9, 3, 2, 4, rgb(126, 86, 50));
    rect(&mut img, 10, 9, 1, 2, rgb(244, 204, 72));
    outline(&mut img, 0, 0, 16, 16, rgb(48, 30, 20));
    img
}

fn icon_woodfloor() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 2, 3, 12, 10, rgb(178, 134, 88));
    rect(&mut img, 2, 3, 12, 1, rgb(206, 162, 112));
    rect(&mut img, 2, 6, 12, 1, rgb(138, 98, 62));
    rect(&mut img, 2, 9, 12, 1, rgb(138, 98, 62));
    rect(&mut img, 2, 12, 12, 1, rgb(138, 98, 62));
    rect(&mut img, 5, 4, 1, 2, rgb(150, 110, 70));
    rect(&mut img, 10, 7, 1, 2, rgb(150, 110, 70));
    outline(&mut img, 0, 0, 16, 16, rgb(48, 30, 20));
    img
}

fn icon_coin() -> Image {
    let mut img = new_img(16, 16);
    ellipse(&mut img, 8.0, 8.0, 5.6, 5.6, rgb(214, 158, 36));
    ellipse(&mut img, 8.0, 8.0, 4.2, 4.2, rgb(244, 202, 70));
    ellipse(&mut img, 8.0, 8.0, 2.4, 2.4, rgb(220, 168, 44));
    put(&mut img, 6, 5, rgb(255, 244, 190));
    put(&mut img, 5, 6, rgb(255, 244, 190));
    outline(&mut img, 0, 0, 16, 16, rgb(110, 70, 10));
    img
}

fn icon_potion() -> Image {
    let mut img = new_img(16, 16);
    rect(&mut img, 6, 1, 4, 2, rgb(150, 110, 70));
    rect(&mut img, 6, 3, 4, 3, rgb(196, 226, 244));
    ellipse(&mut img, 8.0, 10.5, 4.8, 4.5, rgb(206, 52, 76));
    ellipse(&mut img, 8.0, 11.0, 4.0, 3.6, rgb(232, 74, 96));
    put(&mut img, 5, 9, rgb(255, 180, 190));
    put(&mut img, 5, 10, rgb(255, 180, 190));
    outline(&mut img, 0, 0, 16, 16, rgb(52, 18, 28));
    img
}
