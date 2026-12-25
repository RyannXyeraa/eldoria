//! HUD, menu jeda, inventori, peti, dialog NPC, dan dagang.

use macroquad::prelude::*;

use super::{Game, Mode, Overlay, MAX_HUNGER};
use crate::art::Art;
use crate::entities::npc::Trade;
use crate::audio::{self, Sfx};
use crate::items::{add_to_slots, Item, Stack, Station, RECIPES};
use crate::settings::Settings;
use crate::ui::hud::{draw_hearts, draw_hunger, draw_icon, draw_slot, Layout};
use crate::ui::input::Input;
use crate::ui::menu::settings_panel;
use crate::ui::widgets::*;

fn grid(x: f32, y: f32, cols: usize, rows: usize, size: f32, gap: f32) -> Vec<Rect> {
    let mut out = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            out.push(Rect::new(
                x + c as f32 * (size + gap),
                y + r as f32 * (size + gap),
                size,
                size,
            ));
        }
    }
    out
}

impl Game {
    /// Gambar HUD + overlay yang aktif. Mengembalikan true kalau harus kembali ke menu utama.
    pub(super) fn draw_ui(
        &mut self,
        art: &Art,
        input: &Input,
        settings: &mut Settings,
        layout: &Layout,
    ) -> bool {
        self.draw_hud(art, settings, layout);

        if self.overlay == Overlay::None {
            self.hud_taps(input, layout);
        }

        let mut exit = false;
        match self.overlay {
            Overlay::None => {}
            Overlay::Pause => {
                if self.ov_pause(input) {
                    exit = true;
                }
            }
            Overlay::PauseSettings => {
                dim();
                if settings_panel(input, settings, "Pengaturan") {
                    self.overlay = Overlay::Pause;
                }
            }
            Overlay::Inventory => self.ov_inventory(art, input),
            Overlay::Chest(x, y) => self.ov_chest(art, input, x, y),
            Overlay::Dialog { npc, page } => self.ov_dialog(input, npc, page),
            Overlay::Trade(i) => self.ov_trade(art, input, i),
            Overlay::Station(st) => self.ov_station(art, input, st),
            Overlay::GameOver => {
                if self.ov_gameover(input) {
                    exit = true;
                }
            }
        }

        exit
    }

    fn hud_taps(&mut self, input: &Input, layout: &Layout) {
        if input.tapped(layout.pause) {
            audio::play(Sfx::Click);
            self.overlay = Overlay::Pause;
            return;
        }
        if input.tapped(layout.bag) {
            audio::play(Sfx::Click);
            self.overlay = Overlay::Inventory;
            return;
        }
        for i in 0..6 {
            if input.tapped(layout.hotbar[i]) {
                audio::play(Sfx::Click);
                self.selected = i;
            }
        }
    }

    fn draw_hud(&self, art: &Art, settings: &Settings, layout: &Layout) {
        let sw = screen_width();
        let sh = screen_height();
        let px = layout.px;
        let m = 3.0 * px;

        // Hati + info mode
        let mut y = m;
        if self.mode != Mode::Creative {
            draw_hearts(art, self.player.hp, self.player.max_hp, px, m, y);
            y += 11.0 * px;
            draw_hunger(art, self.hunger, MAX_HUNGER, px, m, y);
            y += 12.0 * px;
        }
        let label = format!("{}   Slime: {}", self.mode.name(), self.kills);
        text_shadow(&label, m, y + 5.0 * px, 4.5 * px, WHITE);

        // Tombol jeda + tas
        for (r, which) in [(layout.pause, 0), (layout.bag, 1)] {
            let hot = false;
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                Color::new(0.08, 0.09, 0.15, if hot { 0.95 } else { 0.8 }),
            );
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, Color::new(0.8, 0.78, 0.92, 1.0));

            if which == 0 {
                let bw = r.w * 0.16;
                draw_rectangle(r.x + r.w * 0.3, r.y + r.h * 0.25, bw, r.h * 0.5, WHITE);
                draw_rectangle(r.x + r.w * 0.54, r.y + r.h * 0.25, bw, r.h * 0.5, WHITE);
            } else {
                let c = Color::new(0.95, 0.8, 0.45, 1.0);
                draw_rectangle(r.x + r.w * 0.25, r.y + r.h * 0.32, r.w * 0.5, r.h * 0.46, c);
                draw_rectangle(r.x + r.w * 0.33, r.y + r.h * 0.2, r.w * 0.34, r.h * 0.16, c);
                draw_rectangle(
                    r.x + r.w * 0.25,
                    r.y + r.h * 0.5,
                    r.w * 0.5,
                    r.h * 0.07,
                    Color::new(0.5, 0.35, 0.15, 1.0),
                );
            }
        }

        if settings.show_fps {
            let fps = format!("{} FPS", get_fps());
            let fs = 3.5 * px;
            let w = text_width(&fps, fs);
            text_shadow(
                &fps,
                layout.bag.x - w - m,
                layout.bag.y + layout.bag.h * 0.6,
                fs,
                Color::new(1.0, 1.0, 1.0, 0.7),
            );
        }

        // Hotbar
        for i in 0..6 {
            draw_slot(
                art,
                layout.hotbar[i],
                self.inv.slots[i],
                i == self.selected,
                self.mode != Mode::Creative,
            );
        }

        self.controls.draw_stick(layout);

        // Tombol aksi
        let a = layout.action_c;
        let ar = layout.action_r;
        let fill = if self.controls.action_held {
            Color::new(0.95, 0.45, 0.35, 0.8)
        } else {
            Color::new(0.10, 0.12, 0.18, 0.5)
        };
        draw_circle(a.x, a.y, ar, fill);
        draw_circle_lines(a.x, a.y, ar, 3.0, Color::new(0.95, 0.9, 0.85, 0.9));

        let k = ar * 0.42;
        draw_line(
            a.x - k,
            a.y + k,
            a.x + k,
            a.y - k,
            ar * 0.14,
            Color::new(0.92, 0.95, 1.0, 0.95),
        );
        draw_line(
            a.x - k * 0.75,
            a.y - k * 0.05,
            a.x + k * 0.05,
            a.y + k * 0.75,
            ar * 0.10,
            Color::new(0.95, 0.75, 0.3, 0.95),
        );

        // Petunjuk interaksi di atas tombol aksi
        let prompt: Option<&str> = match self.find_interaction() {
            Some(i) => Some(self.interact_prompt(i)),
            None => {
                let (tx, ty) = self.target_tile();
                if self.map.break_info(tx, ty).is_some() {
                    Some("Tahan: hancurkan")
                } else {
                    None
                }
            }
        };
        if let Some(p) = prompt {
            text_center_x(p, a.x, a.y - ar - sh * 0.02, sh * 0.036, gold());
        }

        // Tombol taruh / pakai
        let pc = layout.place_c;
        let pr = layout.place_r;
        let pfill = if self.controls.place_held {
            Color::new(0.45, 0.75, 0.95, 0.8)
        } else {
            Color::new(0.10, 0.12, 0.18, 0.5)
        };
        draw_circle(pc.x, pc.y, pr, pfill);
        draw_circle_lines(pc.x, pc.y, pr, 3.0, Color::new(0.85, 0.9, 0.95, 0.9));

        if let Some(st) = self.inv.slots[self.selected] {
            let size = pr * 1.2;
            draw_icon(art, st.item, pc.x - size / 2.0, pc.y - size / 2.0, size);
        }

        // Pesan singkat
        if self.toast_t > 0.0 {
            let alpha = self.toast_t.min(0.5) / 0.5;
            text_center_x(
                &self.toast,
                sw / 2.0,
                sh * 0.2,
                sh * 0.045,
                Color::new(1.0, 1.0, 1.0, alpha),
            );
        }

        // Petunjuk awal permainan
        if self.time < 9.0 && self.overlay == Overlay::None {
            let a = if self.time < 7.0 {
                1.0
            } else {
                ((9.0 - self.time) / 2.0) as f32
            };

            text_center_x(
                "Geser kiri: gerak  |  Tombol aksi: ketuk = serang / interaksi, tahan = hancurkan",
                sw / 2.0,
                sh * 0.3,
                sh * 0.04,
                Color::new(1.0, 1.0, 1.0, a),
            );
            text_center_x(
                "Tombol kecil: taruh block / makan / minum  (PC: WASD, Spasi, F)",
                sw / 2.0,
                sh * 0.3 + sh * 0.05,
                sh * 0.034,
                Color::new(0.85, 0.9, 1.0, a * 0.85),
            );
        }

        // Layar tumbang (mode non-hardcore)
        if self.player.is_dead() && self.overlay == Overlay::None {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.55));
            text_center_x("Kamu tumbang...", sw / 2.0, sh * 0.5, sh * 0.09, WHITE);
            text_center_x(
                "Bangkit sebentar lagi",
                sw / 2.0,
                sh * 0.5 + sh * 0.08,
                sh * 0.045,
                Color::new(0.85, 0.9, 1.0, 0.9),
            );
        }
    }

    // -----------------------------------------------------------------------
    // Jeda
    // -----------------------------------------------------------------------

    /// True = kembali ke menu utama.
    fn ov_pause(&mut self, input: &Input) -> bool {
        let sw = screen_width();
        let sh = screen_height();

        dim();
        let pw = sh * 0.95;
        let ph = sh * 0.72;
        let px = (sw - pw) / 2.0;
        let py = (sh - ph) / 2.0;
        panel(Rect::new(px, py, pw, ph));

        text_center_x("Jeda", sw / 2.0, py + sh * 0.12, sh * 0.08, gold());

        let bw = pw * 0.7;
        let bh = sh * 0.11;
        let bx = (sw - bw) / 2.0;
        let mut y = py + sh * 0.2;

        if button(input, Rect::new(bx, y, bw, bh), "Lanjutkan", true) {
            self.overlay = Overlay::None;
        }
        y += bh * 1.25;
        if button(input, Rect::new(bx, y, bw, bh), "Pengaturan", true) {
            self.overlay = Overlay::PauseSettings;
        }
        y += bh * 1.25;
        if button(input, Rect::new(bx, y, bw, bh), "Menu Utama", true) {
            return true;
        }
        false
    }

    fn ov_gameover(&mut self, input: &Input) -> bool {
        let sw = screen_width();
        let sh = screen_height();

        dim();
        let pw = sh * 0.95;
        let ph = sh * 0.6;
        let px = (sw - pw) / 2.0;
        let py = (sh - ph) / 2.0;
        panel(Rect::new(px, py, pw, ph));

        text_center_x(
            "Permainan Berakhir",
            sw / 2.0,
            py + sh * 0.14,
            sh * 0.075,
            Color::new(1.0, 0.45, 0.4, 1.0),
        );
        text_center_x(
            &format!("Slime dikalahkan: {}", self.kills),
            sw / 2.0,
            py + sh * 0.26,
            sh * 0.05,
            WHITE,
        );

        let bw = pw * 0.7;
        let bh = sh * 0.11;
        button(
            input,
            Rect::new((sw - bw) / 2.0, py + sh * 0.35, bw, bh),
            "Menu Utama",
            true,
        )
    }

    // -----------------------------------------------------------------------
    // Inventori + kerajinan
    // -----------------------------------------------------------------------

    fn ov_inventory(&mut self, art: &Art, input: &Input) {
        let sw = screen_width();
        let sh = screen_height();

        dim();
        let pw = (sw * 0.96).min(sh * 1.5);
        let ph = sh * 0.78;
        let px = (sw - pw) / 2.0;
        let py = (sh - ph) / 2.0;
        panel(Rect::new(px, py, pw, ph));

        text_shadow("Inventori", px + sh * 0.035, py + sh * 0.085, sh * 0.055, gold());

        let close = Rect::new(px + pw - sh * 0.1, py + sh * 0.02, sh * 0.08, sh * 0.08);
        if button(input, close, "X", true) {
            self.overlay = Overlay::None;
            return;
        }

        let ss = sh * 0.1;
        let gap = sh * 0.012;
        let gx = px + sh * 0.035;
        let gy = py + sh * 0.13;
        let rects = grid(gx, gy, 6, 4, ss, gap);

        let mut tapped_slot: Option<usize> = None;
        for (i, r) in rects.iter().enumerate() {
            draw_slot(
                art,
                *r,
                self.inv.slots[i],
                i == self.selected,
                self.mode != Mode::Creative,
            );
            if input.tapped(*r) {
                tapped_slot = Some(i);
            }
        }
        if let Some(i) = tapped_slot {
            self.inv_tap(i);
        }

        let gw = 6.0 * ss + 5.0 * gap;
        text_shadow(
            "Baris atas = hotbar. Ketuk item untuk memindahkan ke slot terpilih.",
            gx,
            gy + 4.0 * (ss + gap) + sh * 0.045,
            sh * 0.03,
            Color::new(0.8, 0.85, 0.95, 0.9),
        );

        // Kerajinan
        let cx = gx + gw + sh * 0.05;
        let cw = px + pw - cx - sh * 0.035;
        if cw > sh * 0.25 {
            text_shadow("Kerajinan tangan", cx, py + sh * 0.17, sh * 0.045, gold());
            self.recipe_panel(input, Station::Hand, cx, py + sh * 0.21, cw, sh * 0.095);
        }
    }

    fn inv_tap(&mut self, i: usize) {
        if i < 6 {
            self.selected = i;
            return;
        }

        if let Some(st) = self.inv.slots[i] {
            if st.item == Item::Potion {
                self.use_potion(i);
            } else {
                self.inv.slots.swap(i, self.selected);
            }
        }
    }

    fn can_craft(&self, i: usize) -> bool {
        let rec = &RECIPES[i];
        self.infinite() || rec.cost.iter().all(|(it, n)| self.inv.count(*it) >= *n)
    }

    pub(super) fn craft(&mut self, i: usize) {
        let rec = &RECIPES[i];

        if !self.inv.has_space(rec.result.0, rec.result.1) {
            self.toast("Inventori penuh!");
            return;
        }
        if !self.can_craft(i) {
            return;
        }
        if !self.infinite() {
            for (it, n) in rec.cost.iter() {
                self.inv.remove(*it, *n);
            }
        }
        self.inv.add(rec.result.0, rec.result.1);
        audio::play(Sfx::Craft);
        self.toast(&format!("Dibuat: {}", rec.result.0.name()));
    }

    /// Daftar resep sebuah stasiun. Mengembalikan y setelah daftar.
    fn recipe_panel(&mut self, input: &Input, st: Station, x: f32, y: f32, w: f32, bh: f32) -> f32 {
        let mut y = y;
        let mut craft: Option<usize> = None;

        for (i, rec) in RECIPES.iter().enumerate() {
            if rec.station != st {
                continue;
            }

            let can = self.can_craft(i);
            let label = format!("{}  ({})", rec.name, rec.cost_label());
            if button(input, Rect::new(x, y, w, bh), &label, can) {
                craft = Some(i);
            }
            y += bh * 1.12;
        }

        if let Some(i) = craft {
            self.craft(i);
        }
        y
    }

    fn ov_station(&mut self, art: &Art, input: &Input, st: Station) {
        let sw = screen_width();
        let sh = screen_height();

        dim();
        let pw = (sw * 0.96).min(sh * 1.5);
        let ph = sh * 0.94;
        let px = (sw - pw) / 2.0;
        let py = (sh - ph) / 2.0;
        panel(Rect::new(px, py, pw, ph));

        text_shadow(st.title(), px + sh * 0.035, py + sh * 0.085, sh * 0.055, gold());

        let close = Rect::new(px + pw - sh * 0.1, py + sh * 0.02, sh * 0.08, sh * 0.08);
        if button(input, close, "X", true) {
            self.overlay = Overlay::None;
            return;
        }

        let hint = match st {
            Station::Furnace => "Butuh kayu sebagai bahan bakar.",
            _ => "Kumpulkan bahan lalu ketuk untuk membuat.",
        };
        text_shadow(hint, px + sh * 0.035, py + sh * 0.14, sh * 0.032, Color::new(0.8, 0.85, 0.95, 0.9));

        // Hotbar kecil sebagai pengingat isi tas
        let _ = art;
        self.recipe_panel(
            input,
            st,
            px + sh * 0.035,
            py + sh * 0.17,
            pw - sh * 0.07,
            sh * 0.1,
        );
    }

    // -----------------------------------------------------------------------
    // Peti
    // -----------------------------------------------------------------------

    fn ov_chest(&mut self, art: &Art, input: &Input, cx: i32, cy: i32) {
        let sw = screen_width();
        let sh = screen_height();
        let key = (cx, cy);

        dim();
        let pw = (sw * 0.96).min(sh * 1.1);
        let ph = sh * 0.94;
        let px = (sw - pw) / 2.0;
        let py = (sh - ph) / 2.0;
        panel(Rect::new(px, py, pw, ph));

        let close = Rect::new(px + pw - sh * 0.1, py + sh * 0.02, sh * 0.08, sh * 0.08);
        if button(input, close, "X", true) {
            self.overlay = Overlay::None;
            return;
        }

        let ss = sh * 0.095;
        let gap = sh * 0.01;
        let gw = 6.0 * ss + 5.0 * gap;
        let gx = px + (pw - gw) / 2.0;

        text_shadow("Peti", gx, py + sh * 0.075, sh * 0.05, gold());

        let chest_rects = grid(gx, py + sh * 0.1, 6, 2, ss, gap);
        let mut from_chest: Option<usize> = None;
        for (i, r) in chest_rects.iter().enumerate() {
            let st = self
                .map
                .chests
                .get(&key)
                .and_then(|c| c.get(i).copied().flatten());
            draw_slot(art, *r, st, false, true);
            if input.tapped(*r) {
                from_chest = Some(i);
            }
        }

        let inv_y = py + sh * 0.1 + 2.0 * (ss + gap) + sh * 0.08;
        text_shadow("Tasmu", gx, inv_y - sh * 0.015, sh * 0.045, gold());

        let inv_rects = grid(gx, inv_y, 6, 4, ss, gap);
        let mut to_chest: Option<usize> = None;
        for (i, r) in inv_rects.iter().enumerate() {
            draw_slot(
                art,
                *r,
                self.inv.slots[i],
                i == self.selected,
                self.mode != Mode::Creative,
            );
            if input.tapped(*r) {
                to_chest = Some(i);
            }
        }

        if let Some(i) = from_chest {
            self.chest_to_inv(key, i);
        }
        if let Some(i) = to_chest {
            self.inv_to_chest(key, i);
        }
    }

    fn chest_to_inv(&mut self, key: (i32, i32), i: usize) {
        let Some(chest) = self.map.chests.get_mut(&key) else {
            return;
        };
        let Some(st) = chest[i] else {
            return;
        };

        let left = add_to_slots(&mut self.inv.slots, st.item, st.count);
        chest[i] = if left > 0 {
            Some(Stack {
                item: st.item,
                count: left,
            })
        } else {
            None
        };
    }

    fn inv_to_chest(&mut self, key: (i32, i32), i: usize) {
        let Some(st) = self.inv.slots[i] else {
            return;
        };
        let Some(chest) = self.map.chests.get_mut(&key) else {
            return;
        };

        let left = add_to_slots(chest, st.item, st.count);
        self.inv.slots[i] = if left > 0 {
            Some(Stack {
                item: st.item,
                count: left,
            })
        } else {
            None
        };
    }

    // -----------------------------------------------------------------------
    // Dialog + dagang
    // -----------------------------------------------------------------------

    fn ov_dialog(&mut self, input: &Input, npc_i: usize, page: usize) {
        let sw = screen_width();
        let sh = screen_height();

        let name = self.npcs[npc_i].name();
        let lines = self.npcs[npc_i].lines();
        let has_trade = !self.npcs[npc_i].trades().is_empty();
        let page = page.min(lines.len() - 1);
        let text = lines[page];
        let total = text.chars().count();

        let bx = Rect::new(sw * 0.05, sh * 0.56, sw * 0.9, sh * 0.4);
        panel(bx);

        text_shadow(name, bx.x + sh * 0.035, bx.y + sh * 0.075, sh * 0.05, gold());

        // Efek mengetik: huruf muncul satu per satu disertai bunyi tik
        let typing = (self.dialog_chars as usize) < total;
        if typing {
            self.dialog_chars += self.dt * 38.0;
            let shown = (self.dialog_chars as usize).min(total);
            while self.dialog_ticks < shown {
                if self.dialog_ticks % 2 == 0 {
                    audio::play(Sfx::Type);
                }
                self.dialog_ticks += 1;
            }
        }
        let mut left = (self.dialog_chars as usize).min(total);

        let size = sh * 0.045;
        let wrapped = wrap_lines(text, bx.w - sh * 0.07, size);
        for (k, l) in wrapped.iter().enumerate() {
            if left == 0 {
                break;
            }
            let n = l.chars().count();
            let part: String = l.chars().take(left.min(n)).collect();
            left = left.saturating_sub(n + 1);
            text_shadow(
                &part,
                bx.x + sh * 0.035,
                bx.y + sh * 0.15 + k as f32 * size * 1.3,
                size,
                WHITE,
            );
        }

        // Ketuk saat mengetik = langsung tampilkan semua
        if typing {
            if input.tapped(bx) {
                self.dialog_chars = total as f32;
            }
            return;
        }

        let last = page + 1 >= lines.len();
        if !last {
            let hint = "Ketuk untuk lanjut >";
            let fs = sh * 0.032;
            let w = text_width(hint, fs);
            text_shadow(
                hint,
                bx.x + bx.w - w - sh * 0.035,
                bx.y + bx.h - sh * 0.035,
                fs,
                Color::new(0.85, 0.9, 1.0, 0.9),
            );
            if input.tapped(bx) {
                audio::play(Sfx::Click);
                self.overlay = Overlay::Dialog {
                    npc: npc_i,
                    page: page + 1,
                };
                self.dialog_chars = 0.0;
                self.dialog_ticks = 0;
            }
        } else {
            let bw = sh * 0.38;
            let bh = sh * 0.1;
            let y = bx.y + bx.h - bh - sh * 0.03;
            let x = bx.x + bx.w - bw - sh * 0.035;

            if button(input, Rect::new(x, y, bw, bh), "Tutup", true) {
                self.overlay = Overlay::None;
                return;
            }
            if has_trade && button(input, Rect::new(x - bw - sh * 0.03, y, bw, bh), "Dagang", true)
            {
                self.overlay = Overlay::Trade(npc_i);
            }
        }
    }

    fn can_trade(&self, t: &Trade) -> bool {
        let have = self.infinite() || self.inv.count(t.give.0) >= t.give.1;
        have && self.inv.has_space(t.get.0, t.get.1)
    }

    fn do_trade(&mut self, t: &Trade) {
        if !self.can_trade(t) {
            return;
        }
        if !self.infinite() {
            self.inv.remove(t.give.0, t.give.1);
        }
        self.inv.add(t.get.0, t.get.1);
        audio::play(Sfx::Coin);
        self.toast(&format!("Dapat {} x{}", t.get.0.name(), t.get.1));
    }

    fn ov_trade(&mut self, art: &Art, input: &Input, npc_i: usize) {
        let sw = screen_width();
        let sh = screen_height();

        dim();
        let pw = (sw * 0.96).min(sh * 1.2);
        let ph = sh * 0.92;
        let px = (sw - pw) / 2.0;
        let py = (sh - ph) / 2.0;
        panel(Rect::new(px, py, pw, ph));

        let title = format!("Dagang - {}", self.npcs[npc_i].name());
        text_shadow(&title, px + sh * 0.035, py + sh * 0.085, sh * 0.05, gold());

        let coins = format!("Koin: {}", self.inv.count(Item::Coin));
        text_shadow(&coins, px + sh * 0.035, py + sh * 0.15, sh * 0.04, WHITE);

        let close = Rect::new(px + pw - sh * 0.1, py + sh * 0.02, sh * 0.08, sh * 0.08);
        if button(input, close, "X", true) {
            self.overlay = Overlay::None;
            return;
        }

        let trades = self.npcs[npc_i].trades();
        let rh = sh * 0.105;
        let mut y = py + sh * 0.19;
        let mut chosen: Option<usize> = None;

        for (k, t) in trades.iter().enumerate() {
            let row = Rect::new(px + sh * 0.035, y, pw - sh * 0.07, rh);
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(0.14, 0.16, 0.26, 0.9));
            draw_rectangle_lines(row.x, row.y, row.w, row.h, 2.0, Color::new(0.5, 0.5, 0.7, 1.0));

            let isz = rh * 0.7;
            let iy = row.y + (rh - isz) / 2.0;
            let fs = rh * 0.38;

            let mut x = row.x + rh * 0.25;
            draw_icon(art, t.give.0, x, iy, isz);
            x += isz + rh * 0.1;
            let give = format!("x{}", t.give.1);
            text_shadow(&give, x, row.y + rh * 0.64, fs, WHITE);
            x += text_width(&give, fs) + rh * 0.3;

            text_shadow("->", x, row.y + rh * 0.64, fs, gold());
            x += text_width("->", fs) + rh * 0.3;

            draw_icon(art, t.get.0, x, iy, isz);
            x += isz + rh * 0.1;
            let get = format!("x{}", t.get.1);
            text_shadow(&get, x, row.y + rh * 0.64, fs, WHITE);

            let bw = rh * 2.2;
            let btn = Rect::new(row.x + row.w - bw - rh * 0.15, row.y + rh * 0.12, bw, rh * 0.76);
            if button(input, btn, "Tukar", self.can_trade(t)) {
                chosen = Some(k);
            }

            y += rh * 1.12;
        }

        if let Some(k) = chosen {
            self.do_trade(&trades[k]);
        }
    }
}
