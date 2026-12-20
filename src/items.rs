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
}

pub const ALL_ITEMS: [Item; 6] = [
    Item::Wood,
    Item::Stone,
    Item::Door,
    Item::WoodFloor,
    Item::Coin,
    Item::Potion,
];

impl Item {
    pub fn index(self) -> usize {
        match self {
            Item::Wood => 0,
            Item::Stone => 1,
            Item::Door => 2,
            Item::WoodFloor => 3,
            Item::Coin => 4,
            Item::Potion => 5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Item::Wood => "Kayu",
            Item::Stone => "Batu",
            Item::Door => "Pintu",
            Item::WoodFloor => "Lantai Kayu",
            Item::Coin => "Koin",
            Item::Potion => "Ramuan",
        }
    }

    /// Tile yang dihasilkan saat item ditaruh (None = bukan block).
    pub fn placeable(self) -> Option<Tile> {
        match self {
            Item::Wood => Some(Tile::Planks),
            Item::Stone => Some(Tile::Wall),
            Item::Door => Some(Tile::Door),
            Item::WoodFloor => Some(Tile::WoodFloor),
            Item::Coin | Item::Potion => None,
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

pub struct Recipe {
    pub name: &'static str,
    pub cost: (Item, u16),
    pub result: (Item, u16),
}

pub static RECIPES: [Recipe; 2] = [
    Recipe {
        name: "Pintu",
        cost: (Item::Wood, 3),
        result: (Item::Door, 1),
    },
    Recipe {
        name: "Lantai Kayu x2",
        cost: (Item::Wood, 1),
        result: (Item::WoodFloor, 2),
    },
];
