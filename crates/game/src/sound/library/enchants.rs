//! The enchants' own sounds (spec 4.5), each heard by the player alone when
//! a worn enchant does its work. They ride on the fight's own sounds, a
//! parry's ring, a hit, a death cry, and are heard over and over, so each
//! is short and small, and sits low in the mix (see `tier` in the sound
//! module): a hint that the gear did something, never a sound that covers
//! what it answers.
//!
//! What gives back stamina is a breath drawn in, the same whatever gave it
//! (a dodge or a kill), and mana is a soft tone drawn upwards. The rest are
//! small struck things: steel for a riposte, splinters for thorns, a deep
//! knock for a blow from the dark, a tightening ratchet for a flurry at its
//! full count, and a flicked coin for plunder.

use std::f32::consts::TAU;

use crate::sound::dsp::*;

/// Nothing here goes above this: they sit under the fight, never over it.
const CEILING: f32 = 6500.0;

/// A thin steel bar's modes against its lowest, and their strengths.
const STEEL: [(f32, f32); 4] = [(1.0, 1.0), (2.76, 0.5), (5.4, 0.25), (8.93, 0.1)];
/// A small coin's modes, as the merchant's coins have them.
const COIN: [(f32, f32); 4] = [(1.0, 1.0), (1.52, 0.6), (2.27, 0.35), (2.93, 0.2)];
/// A small dry tick of metal: a pawl dropping into a tooth.
const TICK: [(f32, f32); 3] = [(1.0, 1.0), (1.83, 0.5), (2.9, 0.2)];

/// What sets a small struck thing ringing: a smooth pulse `width` seconds
/// wide, a little rough, cut steeply above `bright` Hz.
fn tap(d: &mut Dice, width: f32, bright: f32) -> Vec<f32> {
    let n = samples(width).max(3);
    let mut raw: Vec<f32> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (TAU * i as f32 / (n - 1) as f32).cos();
            w * (1.0 + 0.2 * d.white())
        })
        .collect();
    // Room for the filter to finish.
    raw.resize(n + samples(0.004), 0.0);
    lowpass4(&raw, bright)
}

/// Something small struck at `f` Hz: `modes` (ratio and strength) rung
/// from a narrow tap, the lowest for `t60` seconds, the higher ones
/// shorter, and none above the ceiling.
fn chime(d: &mut Dice, f: f32, modes: &[(f32, f32)], t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = modes
        .iter()
        .map(|&(r, a)| {
            (
                f * r * d.vary(1.0, 0.01),
                t60 * r.powf(-0.5) * d.vary(1.0, 0.12),
                a * d.range(0.7, 1.0),
            )
        })
        .filter(|p| p.0 < CEILING)
        .collect();
    modal(&tap(d, 0.0004, 6000.0), &partials, t60 * 1.3 + 0.02)
}

/// Riposte: the blow after a parry landing harder. The parry's steel
/// answered: a thin ring struck twice, rising a fourth, the second stroke
/// the louder, with a short whisper of blade along blade between them.
pub(super) fn riposte(d: &mut Dice) -> Vec<f32> {
    let f = d.vary(1100.0, 0.04);
    let mut l = Layers::new();
    l.add(&chime(d, f, &STEEL, 0.22), 0.0, 0.6);
    let second = d.range(0.045, 0.06);
    let fourth = f * d.vary(1.335, 0.01);
    l.add(&chime(d, fourth, &STEEL, 0.32), second, 1.0);
    let mut slide = band4(&pink(d, samples(0.07)), 1800.0, 4500.0);
    shape(&mut slide, |t| bump(t, 0.0, 0.03, 0.07));
    l.add(&slide, 0.01, 0.12);
    lowpass4(&l.buf, CEILING)
}

/// Thorns: barbs biting into whoever struck. A short dry scrape, and a
/// few tiny cracks in it like brambles giving, all over in a moment.
pub(super) fn thorns(d: &mut Dice) -> Vec<f32> {
    let len = d.range(0.13, 0.17);
    let mut l = Layers::new();
    let mut scrape = band4(&pink(d, samples(len)), 650.0, 2600.0);
    let drift = wander(d, len, 0.012);
    for (i, x) in scrape.iter_mut().enumerate() {
        *x *= bump(time(i), 0.0, 0.012, len) * (0.7 + 0.3 * drift[i]);
    }
    l.add(&scrape, 0.0, 0.55);
    let mut at = d.range(0.0, 0.008);
    for k in 0..d.int(4, 6) {
        let f = d.range(900.0, 1900.0);
        let crack = modal(
            &tap(d, 0.0003, 5000.0),
            &[(f, 0.03, 1.0), (f * d.range(1.6, 1.9), 0.02, 0.5)],
            0.05,
        );
        l.add(&crack, at, d.range(0.5, 1.0) * 0.85f32.powi(k as i32));
        at += d.range(0.012, 0.03);
    }
    lowpass4(&l.buf, 4500.0)
}

/// Stamina given back, by a dodge slipped through (Slipstream) or a kill
/// (Reaver): a quick breath drawn in through the nose, its band climbing
/// as it fills, cut off at the top.
pub(super) fn breath_in(d: &mut Dice) -> Vec<f32> {
    let len = d.range(0.2, 0.25);
    let full = len * d.range(0.68, 0.75);
    let (lo, hi) = (d.vary(380.0, 0.08), d.vary(1150.0, 0.08));
    let raw = pink(d, samples(len));
    let mut drawn = sweep(
        &raw,
        Shape::BandPass,
        |t| lo + (hi - lo) * (t / len).min(1.0),
        |_| 0.9,
    );
    shape(&mut drawn, |t| bump(t, 0.0, full, len));
    let mut l = Layers::new();
    l.add(&drawn, 0.0, 1.0);
    // The chest under it, low and soft.
    let mut chest = band4(&brown(d, samples(len)), 120.0, 450.0);
    shape(&mut chest, |t| bump(t, 0.0, full, len));
    l.add(&chest, 0.0, 0.3);
    lowpass4(&l.buf, 2500.0)
}

/// Mana given back (Siphoning): a soft tone drawn upwards an octave, two
/// voices a hair apart so it breathes, swelling as it rises and gone at
/// the top, with a little air drawn in with it.
pub(super) fn siphon(d: &mut Dice) -> Vec<f32> {
    let len = d.range(0.26, 0.3);
    let top = len * 0.72;
    let swell = |t: f32| bump(t, 0.0, top, len);
    let (f0, f1) = (d.vary(240.0, 0.05), d.vary(500.0, 0.05));
    let beat = d.range(1.005, 1.01);
    let mut l = Layers::new();
    for (k, f) in [1.0, beat].into_iter().enumerate() {
        let tone = glide(len, f0 * f, f1 * f, len * 0.4, swell);
        l.add(&tone, 0.0, if k == 0 { 1.0 } else { 0.6 });
    }
    let mut air = band4(&pink(d, samples(len)), 450.0, 1700.0);
    shape(&mut air, swell);
    l.add(&air, 0.0, 0.25);
    lowpass4(&l.buf, 3000.0)
}

/// Ambush: a blow landing on an enemy that never saw it coming. Under the
/// hit, a deep hollow knock, as of something struck in the dark, and a
/// short push of air with it.
pub(super) fn ambush(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (f0, f1) = (d.vary(150.0, 0.06), d.vary(62.0, 0.05));
    let thud = glide(0.32, f0, f1, 0.03, |t| ad(t, 0.003, 0.06));
    l.add(&thud, 0.0, 1.0);
    let f = d.vary(185.0, 0.06);
    let body = modal(
        &tap(d, 0.002, 1200.0),
        &[
            (f, 0.2, 1.0),
            (f * d.range(1.55, 1.62), 0.13, 0.5),
            (f * d.range(2.25, 2.4), 0.08, 0.25),
        ],
        0.3,
    );
    l.add(&body, 0.0, 0.6);
    let mut push = band4(&brown(d, samples(0.1)), 80.0, 500.0);
    shape(&mut push, |t| ad(t, 0.002, 0.025));
    l.add(&push, 0.0, 0.35);
    lowpass4(&l.buf, 1500.0)
}

/// Flurry at its full count: a ratchet wound tight. Three small dry ticks
/// coming quicker and rising, the last ringing a little longer.
pub(super) fn flurry(d: &mut Dice) -> Vec<f32> {
    let base = d.vary(1500.0, 0.05);
    let step = d.range(1.16, 1.22);
    let mut l = Layers::new();
    let mut at = 0.0;
    let mut gap = d.range(0.04, 0.046);
    for k in 0..3 {
        let f = base * step.powi(k);
        let t60 = 0.045 + 0.04 * k as f32;
        l.add(&chime(d, f, &TICK, t60), at, 0.6 + 0.2 * k as f32);
        at += gap;
        gap *= 0.8;
    }
    lowpass4(&l.buf, CEILING)
}

/// Plunder: a kill that pays more. A coin flicked up and caught: a small
/// bright note and another a fifth over it, the second left to ring.
pub(super) fn plunder(d: &mut Dice) -> Vec<f32> {
    let f = d.vary(1700.0, 0.04);
    let mut l = Layers::new();
    l.add(&chime(d, f, &COIN, 0.1), 0.0, 0.65);
    let caught = d.range(0.06, 0.08);
    let fifth = f * d.vary(1.5, 0.008);
    l.add(&chime(d, fifth, &COIN, 0.28), caught, 1.0);
    lowpass4(&l.buf, CEILING)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::{analysis::measure, dsp::samples};

    const ALL: [SoundId; 7] = [
        SoundId::Riposte,
        SoundId::Thorns,
        SoundId::Breath,
        SoundId::Siphon,
        SoundId::Ambush,
        SoundId::Flurry,
        SoundId::Plunder,
    ];

    #[test]
    fn every_enchant_is_over_in_a_moment_and_nothing_hisses() {
        for id in ALL {
            let m = mean(id);
            assert!(m.seconds < 0.6, "{id:?}: {m:?}");
            assert!(m.centroid < 4000.0, "{id:?}: {m:?}");
            for v in 0..id.variants() {
                assert!(measure(&id.render(v)).seconds < 0.7, "{id:?} {v}");
            }
        }
    }

    #[test]
    fn the_struck_ones_are_bright_and_the_living_ones_are_not() {
        // Steel, splinters, the ratchet and the coin: small bright things.
        for id in [SoundId::Riposte, SoundId::Flurry, SoundId::Plunder] {
            let m = mean(id);
            assert!(m.centroid > 1200.0 && m.low < 0.05, "{id:?}: {m:?}");
        }
        let thorns = mean(SoundId::Thorns);
        assert!((600.0..2500.0).contains(&thorns.centroid), "{thorns:?}");
        // Breath and mana are soft, with little above 2 kHz.
        for id in [SoundId::Breath, SoundId::Siphon] {
            let m = mean(id);
            assert!((250.0..1200.0).contains(&m.centroid), "{id:?}: {m:?}");
            assert!(m.high < 0.05, "{id:?}: {m:?}");
        }
        // A blow from the dark is the lowest of them, under the hit.
        let ambush = mean(SoundId::Ambush);
        assert!(ambush.centroid < 450.0 && ambush.low > 0.5, "{ambush:?}");
        for id in ALL.into_iter().filter(|&id| id != SoundId::Ambush) {
            assert!(mean(id).centroid > ambush.centroid, "{id:?}");
        }
    }

    #[test]
    fn what_is_drawn_in_swells_and_the_ratchet_rises() {
        for v in 0..SoundId::Siphon.variants() {
            for id in [SoundId::Siphon, SoundId::Breath] {
                let s = id.render(v);
                let half = s.len() / 2;
                let rms = |a: usize, b: usize| measure(&s[a..b]).rms;
                assert!(rms(half, s.len()) > rms(0, half), "{id:?} {v}");
            }
            // The last tick is higher than the first.
            let s = SoundId::Flurry.render(v);
            let first = measure(&s[..samples(0.03)]).centroid;
            let last = measure(&s[samples(0.075)..]).centroid;
            assert!(last > first, "variant {v}: {first} then {last}");
        }
    }
}
