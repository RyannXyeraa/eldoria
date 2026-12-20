use macroquad::prelude::*;

use crate::art::Art;
use crate::entities::player::Facing;
use crate::game::view::View;
use crate::items::Item;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NpcKind {
    Elder,
    Merchant,
}

pub struct Trade {
    pub give: (Item, u16),
    pub get: (Item, u16),
}

static MERCHANT_TRADES: [Trade; 5] = [
    Trade {
        give: (Item::Wood, 4),
        get: (Item::Coin, 1),
    },
    Trade {
        give: (Item::Stone, 3),
        get: (Item::Coin, 1),
    },
    Trade {
        give: (Item::Coin, 2),
        get: (Item::Potion, 1),
    },
    Trade {
        give: (Item::Coin, 1),
        get: (Item::Wood, 6),
    },
    Trade {
        give: (Item::Coin, 1),
        get: (Item::Stone, 6),
    },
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
        }
    }

    pub fn lines(&self) -> &'static [&'static str] {
        match self.kind {
            NpcKind::Elder => &ELDER_LINES,
            NpcKind::Merchant => &MERCHANT_LINES,
        }
    }

    pub fn trades(&self) -> &'static [Trade] {
        match self.kind {
            NpcKind::Elder => &[],
            NpcKind::Merchant => &MERCHANT_TRADES,
        }
    }

    pub fn face(&mut self, target: Vec2) {
        self.facing = Facing::from_vec(target - self.pos, self.facing);
    }

    pub fn draw(&self, view: &View, art: &Art) {
        view.shadow(self.pos);

        let idx = match self.kind {
            NpcKind::Elder => 0,
            NpcKind::Merchant => 1,
        };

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
