use crate::game::map::Tile;

pub const MAX_STACK: u16 = 99;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Wood,
    Stone,
    Door,
    WoodFloor,
    Coin,
    Potion,
    Apple,
    RawFish,
    CookedFish,
    RawMeat,
    CookedMeat,
    FishingRod,
    WoodSword,
    StoneSword,
    WoodPickaxe,
    StonePickaxe,
    Workbench,
    Furnace,
    Chest,
}

pub const ALL_ITEMS: [Item; 19] = [
    Item::Wood,
    Item::Stone,
    Item::Door,
    Item::WoodFloor,
    Item::Coin,
    Item::Potion,
    Item::Apple,
    Item::RawFish,
    Item::CookedFish,
    Item::RawMeat,
    Item::CookedMeat,
    Item::FishingRod,
    Item::WoodSword,
    Item::StoneSword,
    Item::WoodPickaxe,
    Item::StonePickaxe,
    Item::Workbench,
    Item::Furnace,
    Item::Chest,
];

impl Item {
    /// Urutan harus sama dengan `ALL_ITEMS` dan dengan ikon di `art.rs`.
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Item::Wood => "Kayu",
            Item::Stone => "Batu",
            Item::Door => "Pintu",
            Item::WoodFloor => "Lantai Kayu",
            Item::Coin => "Koin",
            Item::Potion => "Ramuan",
            Item::Apple => "Apel",
            Item::RawFish => "Ikan Mentah",
            Item::CookedFish => "Ikan Bakar",
            Item::RawMeat => "Daging Mentah",
            Item::CookedMeat => "Daging Bakar",
            Item::FishingRod => "Pancing",
            Item::WoodSword => "Pedang Kayu",
            Item::StoneSword => "Pedang Batu",
            Item::WoodPickaxe => "Beliung Kayu",
            Item::StonePickaxe => "Beliung Batu",
            Item::Workbench => "Meja Kerja",
            Item::Furnace => "Tungku",
            Item::Chest => "Peti",
        }
    }

    /// Tile yang dihasilkan saat item ditaruh (None = bukan block).
    pub fn placeable(self) -> Option<Tile> {
        match self {
            Item::Wood => Some(Tile::Planks),
            Item::Stone => Some(Tile::Wall),
            Item::Door => Some(Tile::Door),
            Item::WoodFloor => Some(Tile::WoodFloor),
            Item::Workbench => Some(Tile::Workbench),
            Item::Furnace => Some(Tile::Furnace),
            Item::Chest => Some(Tile::Chest),
            _ => None,
        }
    }

    /// (isi perut, darah) kalau item bisa dimakan.
    pub fn food(self) -> Option<(f32, i32)> {
        match self {
            Item::Apple => Some((3.0, 0)),
            Item::RawFish => Some((2.0, 0)),
            Item::RawMeat => Some((2.0, 0)),
            Item::CookedFish => Some((8.0, 1)),
            Item::CookedMeat => Some((10.0, 1)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stack {
    pub item: Item,
    pub count: u16,
}

/// Tambahkan item ke daftar slot. Mengembalikan jumlah yang tidak muat.
pub fn add_to_slots(slots: &mut [Option<Stack>], item: Item, mut count: u16) -> u16 {
    for slot in slots.iter_mut() {
        if count == 0 {
            break;
        }
        if let Some(st) = slot.as_mut() {
            if st.item == item && st.count < MAX_STACK {
                let n = (MAX_STACK - st.count).min(count);
                st.count += n;
                count -= n;
            }
        }
    }

    for slot in slots.iter_mut() {
        if count == 0 {
            break;
        }
        if slot.is_none() {
            let n = count.min(MAX_STACK);
            *slot = Some(Stack { item, count: n });
            count -= n;
        }
    }

    count
}

pub fn has_space(slots: &[Option<Stack>], item: Item, count: u16) -> bool {
    let mut free: u32 = 0;
    for slot in slots.iter() {
        match slot {
            None => free += MAX_STACK as u32,
            Some(st) if st.item == item => free += (MAX_STACK - st.count) as u32,
            _ => {}
        }
    }
    free >= count as u32
}

#[derive(Clone)]
pub struct Inventory {
    pub slots: Vec<Option<Stack>>,
}

impl Inventory {
    pub fn new(n: usize) -> Self {
        Self {
            slots: vec![None; n],
        }
    }

    pub fn add(&mut self, item: Item, count: u16) -> u16 {
        add_to_slots(&mut self.slots, item, count)
    }

    pub fn has_space(&self, item: Item, count: u16) -> bool {
        has_space(&self.slots, item, count)
    }

    pub fn count(&self, item: Item) -> u16 {
        let mut total: u16 = 0;
        for st in self.slots.iter().flatten() {
            if st.item == item {
                total = total.saturating_add(st.count);
            }
        }
        total
    }

    pub fn remove(&mut self, item: Item, mut n: u16) -> bool {
        if self.count(item) < n {
            return false;
        }

        for slot in self.slots.iter_mut() {
            if n == 0 {
                break;
            }

            let mut empty = false;
            if let Some(st) = slot.as_mut() {
                if st.item == item {
                    let t = st.count.min(n);
                    st.count -= t;
                    n -= t;
                    empty = st.count == 0;
                }
            }
            if empty {
                *slot = None;
            }
        }
        true
    }

    /// Kurangi satu item dari slot tertentu.
    pub fn take_one(&mut self, i: usize) {
        let mut empty = false;
        if let Some(st) = self.slots[i].as_mut() {
            st.count = st.count.saturating_sub(1);
            empty = st.count == 0;
        }
        if empty {
            self.slots[i] = None;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Station {
    Hand,
    Workbench,
    Furnace,
}

impl Station {
    pub fn title(self) -> &'static str {
        match self {
            Station::Hand => "Kerajinan",
            Station::Workbench => "Meja Kerja",
            Station::Furnace => "Tungku",
        }
    }
}

pub struct Recipe {
    pub station: Station,
    pub name: &'static str,
    pub cost: &'static [(Item, u16)],
    pub result: (Item, u16),
}

impl Recipe {
    pub fn cost_label(&self) -> String {
        let parts: Vec<String> = self
            .cost
            .iter()
            .map(|(it, n)| format!("{} {}", n, it.name()))
            .collect();
        parts.join(" + ")
    }
}

pub static RECIPES: [Recipe; 12] = [
    Recipe {
        station: Station::Hand,
        name: "Pintu",
        cost: &[(Item::Wood, 3)],
        result: (Item::Door, 1),
    },
    Recipe {
        station: Station::Hand,
        name: "Lantai Kayu x2",
        cost: &[(Item::Wood, 1)],
        result: (Item::WoodFloor, 2),
    },
    Recipe {
        station: Station::Hand,
        name: "Meja Kerja",
        cost: &[(Item::Wood, 8)],
        result: (Item::Workbench, 1),
    },
    Recipe {
        station: Station::Hand,
        name: "Beliung Kayu",
        cost: &[(Item::Wood, 5)],
        result: (Item::WoodPickaxe, 1),
    },
    Recipe {
        station: Station::Workbench,
        name: "Pedang Kayu",
        cost: &[(Item::Wood, 4)],
        result: (Item::WoodSword, 1),
    },
    Recipe {
        station: Station::Workbench,
        name: "Beliung Batu",
        cost: &[(Item::Stone, 3), (Item::Wood, 2)],
        result: (Item::StonePickaxe, 1),
    },
    Recipe {
        station: Station::Workbench,
        name: "Pedang Batu",
        cost: &[(Item::Stone, 3), (Item::Wood, 2)],
        result: (Item::StoneSword, 1),
    },
    Recipe {
        station: Station::Workbench,
        name: "Pancing",
        cost: &[(Item::Wood, 4)],
        result: (Item::FishingRod, 1),
    },
    Recipe {
        station: Station::Workbench,
        name: "Peti",
        cost: &[(Item::Wood, 8)],
        result: (Item::Chest, 1),
    },
    Recipe {
        station: Station::Workbench,
        name: "Tungku",
        cost: &[(Item::Stone, 8)],
        result: (Item::Furnace, 1),
    },
    Recipe {
        station: Station::Furnace,
        name: "Ikan Bakar",
        cost: &[(Item::RawFish, 1), (Item::Wood, 1)],
        result: (Item::CookedFish, 1),
    },
    Recipe {
        station: Station::Furnace,
        name: "Daging Bakar",
        cost: &[(Item::RawMeat, 1), (Item::Wood, 1)],
        result: (Item::CookedMeat, 1),
    },
];

// ---------------------------------------------------------------------------
// Senjata / alat
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwingKind {
    /// Tangan kosong: pukulan lurus.
    Fist,
    /// Alat/senjata yang diayun melengkung dari sisi ke sisi.
    Arc,
    /// Item lain (block dll): disodorkan ke depan.
    Thrust,
}

#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub damage: i32,
    pub cooldown: f32,
    pub swing_time: f32,
    /// Setengah ukuran area serang (piksel dunia).
    pub reach: f32,
    /// Tingkat beliung (-1 = tanpa beliung).
    pub tier: i32,
    /// Pengali kecepatan menambang.
    pub mine_speed: f32,
    pub kind: SwingKind,
    /// Tampilkan efek tebasan pedang.
    pub slash: bool,
}

pub fn weapon_of(item: Option<Item>) -> Weapon {
    let base = Weapon {
        damage: 1,
        cooldown: 0.40,
        swing_time: 0.24,
        reach: 9.0,
        tier: -1,
        mine_speed: 1.0,
        kind: SwingKind::Fist,
        slash: false,
    };

    match item {
        None => base,
        Some(Item::WoodSword) => Weapon {
            damage: 2,
            cooldown: 0.34,
            reach: 14.0,
            kind: SwingKind::Arc,
            slash: true,
            ..base
        },
        Some(Item::StoneSword) => Weapon {
            damage: 3,
            cooldown: 0.36,
            reach: 15.0,
            kind: SwingKind::Arc,
            slash: true,
            ..base
        },
        Some(Item::WoodPickaxe) => Weapon {
            damage: 1,
            cooldown: 0.42,
            reach: 11.0,
            tier: 0,
            mine_speed: 1.8,
            kind: SwingKind::Arc,
            ..base
        },
        Some(Item::StonePickaxe) => Weapon {
            damage: 2,
            cooldown: 0.40,
            reach: 11.0,
            tier: 1,
            mine_speed: 2.6,
            kind: SwingKind::Arc,
            ..base
        },
        Some(Item::FishingRod) => Weapon {
            kind: SwingKind::Arc,
            reach: 11.0,
            ..base
        },
        Some(_) => Weapon {
            kind: SwingKind::Thrust,
            reach: 10.0,
            ..base
        },
    }
}
