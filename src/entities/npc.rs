use macroquad::prelude::*;

use crate::art::Art;
use crate::entities::player::Facing;
use crate::game::view::View;
use crate::items::Item;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NpcKind {
    Elder,
    Merchant,
    Fisherman,
    Blacksmith,
    Hunter,
    Child,
}

pub struct Trade {
    pub give: (Item, u16),
    pub get: (Item, u16),
}

const fn t(give: (Item, u16), get: (Item, u16)) -> Trade {
    Trade { give, get }
}

static MERCHANT_TRADES: [Trade; 6] = [
    t((Item::Wood, 4), (Item::Coin, 1)),
    t((Item::Stone, 3), (Item::Coin, 1)),
    t((Item::Coin, 2), (Item::Potion, 1)),
    t((Item::Coin, 1), (Item::Wood, 6)),
    t((Item::Coin, 1), (Item::Stone, 6)),
    t((Item::Coin, 1), (Item::Apple, 3)),
];

static FISHERMAN_TRADES: [Trade; 4] = [
    t((Item::RawFish, 2), (Item::Coin, 1)),
    t((Item::CookedFish, 1), (Item::Coin, 2)),
    t((Item::Coin, 3), (Item::FishingRod, 1)),
    t((Item::Coin, 2), (Item::CookedFish, 2)),
];

static SMITH_TRADES: [Trade; 4] = [
    t((Item::Stone, 8), (Item::Coin, 2)),
    t((Item::Coin, 2), (Item::WoodSword, 1)),
    t((Item::Coin, 4), (Item::StoneSword, 1)),
    t((Item::Coin, 4), (Item::StonePickaxe, 1)),
];

static HUNTER_TRADES: [Trade; 4] = [
    t((Item::RawMeat, 2), (Item::Coin, 1)),
    t((Item::CookedMeat, 1), (Item::Coin, 2)),
    t((Item::Coin, 2), (Item::CookedMeat, 2)),
    t((Item::Coin, 2), (Item::WoodPickaxe, 1)),
];

static ELDER_LINES: [&str; 4] = [
    "Selamat datang di Eldoria, pengembara.",
    "Tanah ini dulu damai, sampai sesuatu yang kuno terbangun di bawah reruntuhan batu di tenggara.",
    "Kumpulkan kayu dan batu, bangun markas yang kokoh, lalu bersiaplah.",
    "Hanya yang cukup kuat yang bisa menghadapinya. Semoga berhasil!",
];

static MERCHANT_LINES: [&str; 2] = [
    "Ho ho, tamu baru! Aku Bram, pedagang keliling.",
    "Punya kayu, batu, atau koin? Mari kita bertukar.",
];

static FISHERMAN_LINES: [&str; 3] = [
    "Sssh... jangan berisik, nanti ikannya kabur. Aku Tomas.",
    "Pegang pancing, berdiri di tepi danau, lalu ketuk saat ada tanda seru!",
    "Ikan mentah kurang mengenyangkan. Bakar dulu di tungku, baru nikmat.",
];

static SMITH_LINES: [&str; 3] = [
    "Griselda, pandai besi. Besi dan batu adalah sahabatku.",
    "Dengan meja kerja kamu bisa membuat pedang dan beliung. Batu lebih kuat daripada kayu.",
    "Beliung batu bisa menembus batuan yang lebih keras. Ada banyak bijih di bawah tanah nanti...",
];

static HUNTER_LINES: [&str; 3] = [
    "Namaku Rowan. Aku berburu di hutan sebelah selatan.",
    "Kelinci cepat tapi lemah. Rusa lebih tahan banting, dagingnya juga lebih banyak.",
    "Dagingnya jangan dimakan mentah. Panggang di tungku supaya kenyang lebih lama.",
];

static CHILD_LINES: [&str; 3] = [
    "Halo kak! Aku Lia. Kakak yang bisa melawan slime itu ya?",
    "Kata kakekku, ada harta karun di dalam peti di reruntuhan!",
    "Hati-hati kalau lapar. Lama-lama darah kakak bisa berkurang lho.",
];

pub struct Npc {
    pub kind: NpcKind,
    /// Titik kaki NPC.
    pub pos: Vec2,
    pub facing: Facing,
}

impl Npc {
    pub fn new(kind: NpcKind, pos: Vec2) -> Self {
        Self {
            kind,
            pos,
            facing: Facing::Down,
        }
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            NpcKind::Elder => "Tetua Alden",
            NpcKind::Merchant => "Pedagang Bram",
            NpcKind::Fisherman => "Nelayan Tomas",
            NpcKind::Blacksmith => "Pandai Besi Griselda",
            NpcKind::Hunter => "Pemburu Rowan",
            NpcKind::Child => "Lia",
        }
    }

    pub fn lines(&self) -> &'static [&'static str] {
        match self.kind {
            NpcKind::Elder => &ELDER_LINES,
            NpcKind::Merchant => &MERCHANT_LINES,
            NpcKind::Fisherman => &FISHERMAN_LINES,
            NpcKind::Blacksmith => &SMITH_LINES,
            NpcKind::Hunter => &HUNTER_LINES,
            NpcKind::Child => &CHILD_LINES,
        }
    }

    pub fn trades(&self) -> &'static [Trade] {
        match self.kind {
            NpcKind::Elder | NpcKind::Child => &[],
            NpcKind::Merchant => &MERCHANT_TRADES,
            NpcKind::Fisherman => &FISHERMAN_TRADES,
            NpcKind::Blacksmith => &SMITH_TRADES,
            NpcKind::Hunter => &HUNTER_TRADES,
        }
    }

    fn sprite_index(&self) -> usize {
        match self.kind {
            NpcKind::Elder => 0,
            NpcKind::Merchant => 1,
            NpcKind::Fisherman => 2,
            NpcKind::Blacksmith => 3,
            NpcKind::Hunter => 4,
            NpcKind::Child => 5,
        }
    }

    pub fn face(&mut self, target: Vec2) {
        self.facing = Facing::from_vec(target - self.pos, self.facing);
    }

    pub fn draw(&self, view: &View, art: &Art) {
        view.shadow(self.pos);

        let idx = self.sprite_index();

        let src = Rect::new(0.0, (self.facing.hero_row() * 16) as f32, 16.0, 16.0);
        view.sprite(
            &art.npcs[idx],
            src,
            self.pos - vec2(8.0, 15.0),
            self.facing == Facing::Right,
            WHITE,
        );
    }
}
