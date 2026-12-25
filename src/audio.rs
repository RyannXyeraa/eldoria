//! Efek suara sintetis. Semua suara dibuat lewat kode (tanpa file audio).
//!
//! Fitur cargo `sound` (aktif secara default) mengaktifkan audio macroquad.
//! Kalau build Android bermasalah karena audio, matikan dengan mengosongkan
//! `default = []` di Cargo.toml; semua pemanggilan `audio::play` jadi tidak melakukan apa-apa.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Step,
    StepStone,
    StepWood,
    DoorOpen,
    DoorClose,
    Click,
    Mine,
    MineBreak,
    Type,
    Swing,
    Hit,
    Hurt,
    Pickup,
    Drink,
    Eat,
    ChestOpen,
    Place,
    Splash,
    Bite,
    Coin,
    Craft,
}

#[allow(dead_code)]
pub const ALL_SFX: [Sfx; 21] = [
    Sfx::Step,
    Sfx::StepStone,
    Sfx::StepWood,
    Sfx::DoorOpen,
    Sfx::DoorClose,
    Sfx::Click,
    Sfx::Mine,
    Sfx::MineBreak,
    Sfx::Type,
    Sfx::Swing,
    Sfx::Hit,
    Sfx::Hurt,
    Sfx::Pickup,
    Sfx::Drink,
    Sfx::Eat,
    Sfx::ChestOpen,
    Sfx::Place,
    Sfx::Splash,
    Sfx::Bite,
    Sfx::Coin,
    Sfx::Craft,
];

#[allow(dead_code)]
impl Sfx {
    fn gain(self) -> f32 {
        match self {
            Sfx::Step | Sfx::StepStone | Sfx::StepWood => 0.55,
            Sfx::Type => 0.45,
            Sfx::Mine => 0.8,
            _ => 1.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Sintesis gelombang
// ---------------------------------------------------------------------------

#[allow(dead_code)]
mod synth {
    use super::Sfx;
    use std::f32::consts::{PI, TAU};

    const SR: f32 = 22050.0;

    struct Rng(u32);

    impl Rng {
        fn next(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((self.0 >> 8) as f32 / 8_388_608.0) - 1.0
        }
    }

    fn render<F: FnMut(f32, f32, &mut Rng) -> f32>(len: f32, mut f: F) -> Vec<f32> {
        let n = (len * SR) as usize;
        let mut rng = Rng(0x1234_5678);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f32 / SR;
            let tn = i as f32 / n as f32;
            out.push(f(t, tn, &mut rng));
        }
        out
    }

    fn sine(freq: f32, t: f32) -> f32 {
        (freq * t * TAU).sin()
    }

    /// Sinus dengan frekuensi yang bergeser linear dari f0 ke f1.
    fn sweep(f0: f32, f1: f32, t: f32, tn: f32) -> f32 {
        ((f0 * t + (f1 - f0) * t * tn * 0.5) * TAU).sin()
    }

    fn saw(freq: f32, t: f32) -> f32 {
        ((freq * t) % 1.0) * 2.0 - 1.0
    }

    fn samples(sfx: Sfx) -> Vec<f32> {
        match sfx {
            Sfx::Step => {
                let mut lp = 0.0f32;
                render(0.06, move |_, tn, r| {
                    lp += 0.35 * (r.next() - lp);
                    lp * (1.0 - tn).powi(3) * 0.9
                })
            }
            Sfx::StepStone => {
                let mut prev = 0.0f32;
                render(0.06, move |t, tn, r| {
                    let n = r.next();
                    let hp = n - prev;
                    prev = n;
                    (hp * 0.5 + sine(1100.0, t) * 0.3) * (1.0 - tn).powi(4) * 0.8
                })
            }
            Sfx::StepWood => render(0.07, |t, tn, r| {
                (sine(170.0, t) * 0.7 + r.next() * 0.2) * (1.0 - tn).powi(3) * 0.8
            }),
            Sfx::DoorOpen => {
                let mut lp = 0.0f32;
                render(0.4, move |t, tn, r| {
                    let f = 150.0 + 110.0 * tn + 6.0 * sine(16.0, t);
                    lp += 0.4 * (saw(f, t) * 0.5 + r.next() * 0.15 - lp);
                    lp * (PI * tn).sin() * 0.9
                })
            }
            Sfx::DoorClose => render(0.25, |t, tn, r| {
                let click = if tn < 0.12 { r.next() * 0.5 } else { 0.0 };
                (sine(95.0, t) * 0.8 + click) * (1.0 - tn).powi(2) * 0.9
            }),
            Sfx::Click => render(0.045, |t, tn, _| sine(1500.0, t) * (1.0 - tn).powi(2) * 0.4),
            Sfx::Mine => {
                let mut prev = 0.0f32;
                render(0.1, move |t, tn, r| {
                    let n = r.next();
                    let hp = n - prev;
                    prev = n;
                    (hp * 0.6 + sine(280.0, t) * 0.5) * (1.0 - tn).powi(3) * 0.8
                })
            }
            Sfx::MineBreak => render(0.25, |t, tn, r| {
                (r.next() * 0.6 + sweep(240.0, 80.0, t, tn) * 0.6) * (1.0 - tn).powi(2) * 0.9
            }),
            Sfx::Type => render(0.03, |t, tn, _| {
                (sine(900.0, t) + 0.3 * sine(1800.0, t)) * (1.0 - tn).powi(2) * 0.3
            }),
            Sfx::Swing => {
                let (mut a, mut b) = (0.0f32, 0.0f32);
                render(0.16, move |_, tn, r| {
                    let n = r.next();
                    a += 0.15 * (n - a);
                    b += 0.6 * (n - b);
                    (b - a) * (PI * tn).sin() * 1.4
                })
            }
            Sfx::Hit => render(0.12, |t, tn, r| {
                (sine(150.0, t) * 0.8 + r.next() * 0.4) * (1.0 - tn).powi(3) * 0.9
            }),
            Sfx::Hurt => render(0.22, |t, tn, _| {
                let f = 420.0 - 260.0 * tn;
                saw(f, t) * (1.0 - tn) * 0.5
            }),
            Sfx::Pickup => render(0.13, |t, tn, _| {
                let f = if tn < 0.5 { 700.0 } else { 1050.0 };
                sine(f, t) * (1.0 - tn) * 0.4
            }),
            Sfx::Drink => {
                let mut lp = 0.0f32;
                render(0.35, move |t, tn, r| {
                    lp += 0.2 * (r.next() - lp);
                    (sine(250.0, t) * 0.5 + lp * 0.5)
                        * (tn * PI * 3.0).sin().abs()
                        * (1.0 - tn)
                        * 0.8
                })
            }
            Sfx::Eat => render(0.25, |_, tn, r| {
                let local = (tn * 3.0) % 1.0;
                r.next() * (1.0 - local).powi(4) * 0.7
            }),
            Sfx::ChestOpen => {
                let mut lp = 0.0f32;
                render(0.4, move |t, tn, r| {
                    let f = 110.0 + 70.0 * tn;
                    lp += 0.35 * (saw(f, t) * 0.4 + r.next() * 0.1 - lp);
                    let sparkle = if tn > 0.6 {
                        sine(1320.0, t) * (1.0 - tn) * 0.5
                    } else {
                        0.0
                    };
                    lp * (PI * tn).sin() + sparkle
                })
            }
            Sfx::Place => render(0.1, |t, tn, r| {
                (sine(140.0, t) * 0.8 + r.next() * 0.3) * (1.0 - tn).powi(3) * 0.8
            }),
            Sfx::Splash => {
                let mut lp = 0.0f32;
                render(0.35, move |_, tn, r| {
                    lp += 0.25 * (r.next() - lp);
                    lp * tn.sqrt().min(1.0) * (1.0 - tn) * 2.0
                })
            }
            Sfx::Bite => render(0.2, |t, tn, _| {
                let on = ((tn * 4.0) as i32) % 2 == 0;
                if on {
                    sine(1000.0, t) * 0.4
                } else {
                    0.0
                }
            }),
            Sfx::Coin => render(0.22, |t, tn, _| {
                let a = if tn < 0.45 { sine(1320.0, t) } else { 0.0 };
                let b = if tn >= 0.35 { sine(1760.0, t) } else { 0.0 };
                (a + b) * (1.0 - tn) * 0.35
            }),
            Sfx::Craft => render(0.3, |t, tn, r| {
                let local = (tn * 2.0) % 1.0;
                (sine(850.0, t) * 0.5 + r.next() * 0.2) * (1.0 - local).powi(4) * 0.7
            }),
        }
    }

    pub fn to_wav(samples: &[f32]) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let rate = SR as u32;
        let mut v: Vec<u8> = Vec::with_capacity(44 + samples.len() * 2);

        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + data_len).to_le_bytes());
        v.extend_from_slice(b"WAVE");
        v.extend_from_slice(b"fmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes()); // PCM
        v.extend_from_slice(&1u16.to_le_bytes()); // mono
        v.extend_from_slice(&rate.to_le_bytes());
        v.extend_from_slice(&(rate * 2).to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&data_len.to_le_bytes());

        for s in samples {
            let x = (s.clamp(-1.0, 1.0) * 30000.0) as i16;
            v.extend_from_slice(&x.to_le_bytes());
        }
        v
    }

    pub fn wav(sfx: Sfx) -> Vec<u8> {
        to_wav(&samples(sfx))
    }

    #[cfg(test)]
    pub fn raw(sfx: Sfx) -> Vec<f32> {
        samples(sfx)
    }
}

// ---------------------------------------------------------------------------
// Pemutar
// ---------------------------------------------------------------------------

#[cfg(feature = "sound")]
mod imp {
    use super::{synth, Sfx, ALL_SFX};
    use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
    use std::cell::RefCell;

    struct Bank {
        sounds: Vec<Option<Sound>>,
        volume: f32,
    }

    thread_local! {
        static BANK: RefCell<Option<Bank>> = RefCell::new(None);
    }

    pub async fn init() {
        let mut sounds: Vec<Option<Sound>> = Vec::new();

        for sfx in ALL_SFX.iter() {
            let bytes = synth::wav(*sfx);
            match load_sound_from_bytes(&bytes).await {
                Ok(s) => sounds.push(Some(s)),
                Err(_) => sounds.push(None),
            }
        }

        BANK.with(|b| {
            *b.borrow_mut() = Some(Bank {
                sounds,
                volume: 0.7,
            });
        });
    }

    pub fn set_volume(v: f32) {
        BANK.with(|b| {
            if let Some(bank) = b.borrow_mut().as_mut() {
                bank.volume = v;
            }
        });
    }

    pub fn play(sfx: Sfx) {
        BANK.with(|b| {
            if let Some(bank) = b.borrow().as_ref() {
                if bank.volume <= 0.0 {
                    return;
                }
                if let Some(Some(s)) = bank.sounds.get(sfx as usize) {
                    play_sound(
                        s,
                        PlaySoundParams {
                            looped: false,
                            volume: bank.volume * sfx.gain(),
                        },
                    );
                }
            }
        });
    }
}

#[cfg(not(feature = "sound"))]
mod imp {
    use super::Sfx;

    pub async fn init() {}
    pub fn set_volume(_v: f32) {}
    pub fn play(_sfx: Sfx) {}
}

pub use imp::{init, play, set_volume};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sounds_render() {
        for sfx in ALL_SFX.iter() {
            let s = synth::raw(*sfx);
            assert!(s.len() > 500, "{:?} terlalu pendek", sfx);
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.02, "{:?} nyaris hening ({})", sfx, peak);
            assert!(peak < 2.5, "{:?} terlalu keras ({})", sfx, peak);
            let wav = synth::wav(*sfx);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(wav.len(), 44 + s.len() * 2);
        }
    }
}
