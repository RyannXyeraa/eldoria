use macroquad::prelude::*;

use crate::game::view::View;

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

struct FloatText {
    pos: Vec2,
    text: String,
    life: f32,
    color: Color,
}

const TEXT_LIFE: f32 = 0.8;

/// Partikel kecil dan angka damage yang melayang.
pub struct Effects {
    particles: Vec<Particle>,
    texts: Vec<FloatText>,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            texts: Vec::new(),
        }
    }

    pub fn burst(&mut self, pos: Vec2, color: Color, count: i32) {
        for _ in 0..count {
            let a = rand::gen_range(0.0, std::f32::consts::TAU);
            let s = rand::gen_range(15.0, 55.0);
            let life = rand::gen_range(0.25, 0.55);

            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos() * s, a.sin() * s - 10.0),
                life,
                max_life: life,
                color,
                size: if rand::gen_range(0, 2) == 0 { 1.0 } else { 2.0 },
            });
        }
    }

    pub fn text(&mut self, pos: Vec2, text: String, color: Color) {
        self.texts.push(FloatText {
            pos,
            text,
            life: TEXT_LIFE,
            color,
        });
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.life -= dt;
            p.pos += p.vel * dt;
            p.vel *= (1.0 - 4.0 * dt).max(0.0);
        }
        self.particles.retain(|p| p.life > 0.0);

        for t in &mut self.texts {
            t.life -= dt;
            t.pos.y -= 18.0 * dt;
        }
        self.texts.retain(|t| t.life > 0.0);
    }

    pub fn draw(&self, view: &View) {
        for p in &self.particles {
            let mut c = p.color;
            c.a = (p.life / p.max_life).clamp(0.0, 1.0);
            view.fill(p.pos.x.round(), p.pos.y.round(), p.size, p.size, c);
        }

        for t in &self.texts {
            let s = view.to_screen(t.pos.round());
            let size = 6.0 * view.scale;
            let alpha = (t.life / TEXT_LIFE).clamp(0.0, 1.0);

            draw_text(
                &t.text,
                s.x + view.scale * 0.5,
                s.y + view.scale * 0.5,
                size,
                Color::new(0.0, 0.0, 0.0, alpha * 0.8),
            );

            let mut c = t.color;
            c.a = alpha;
            draw_text(&t.text, s.x, s.y, size, c);
        }
    }
}
