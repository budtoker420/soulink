//! What the traps after the dart trap sound like, and a torch put out: iron
//! through stone, gas lit in a pipe, gas let out of a grate, and gas going up.
//!
//! Air and fire are the whole of some of these, and noise that grows is only
//! ever noise. So each has an instant it begins with and is fullest there, and
//! what goes on after has things in it: iron humming, a flame tearing, wet pitch
//! spitting.

use super::{
    bosses::{block_down, pebbles},
    creatures::{blaze, bubbles, clank, crackle, rustle, slump, thick},
    materials::{GROUND, chafe, heft},
};
use crate::sound::dsp::*;

/// Silence as long as the fade-in, so the fade cannot blunt the start.
fn led(xs: Vec<f32>) -> Vec<f32> {
    let mut out = vec![0.0; samples(FADE_IN)];
    out.extend(xs);
    out
}

/// What an iron pipe or a grate answers with as gas is driven through it.
const PIPE: [(f32, f32); 4] = [(205.0, 5.0), (460.0, 6.0), (790.0, 6.0), (1330.0, 5.0)];

/// Gas driven through iron: `raw` with the pipe's own notes brought out of it.
fn piped(raw: &[f32]) -> Vec<f32> {
    let mut l = Layers::new();
    for (k, &(f, q)) in PIPE.iter().enumerate() {
        l.add(
            &filter(raw, Shape::BandPass, f, q),
            0.0,
            0.8f32.powi(k as i32),
        );
    }
    l.buf
}

/// Nine spikes driven up through a slab: their sleeves shrieking short, the
/// frame of them slamming home under the stone, and the iron left shivering.
pub(super) fn spikes_up(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let home = d.range(0.045, 0.055);
    let sleeves = chafe(d, home + 0.03, 900.0, &GROUND, |t| ad(t, 0.004, 0.04));
    l.add(&sleeves, 0.0, 0.8);
    l.add(&snap(d, 0.0016, 1200.0, 8000.0), 0.0, 0.5);
    // Each through its own hole, and no two at once.
    for _ in 0..6 {
        let (f, at) = (d.range(480.0, 1150.0), d.range(0.0, home));
        l.add(&clank(d, f, 0.16, 5200.0), at, d.range(0.3, 0.55));
    }
    let f = d.vary(215.0, 0.05);
    l.add(&clank(d, f, 0.42, 3600.0), home, 1.0);
    l.add(&block_down(d, 190.0, 0.5), home, 0.45);
    l.add(&heft(d, 70.0, 230.0, 0.045), home, 0.3);
    // Two of them knocking together till they are still.
    let (mut at, mut gain) = (home + 0.07, 0.3);
    for _ in 0..4 {
        let f = d.range(620.0, 900.0);
        l.add(&clank(d, f, 0.18, 3800.0), at, gain);
        at += d.range(0.04, 0.06);
        gain *= 0.62;
    }
    pebbles(d, &mut l, 5, home + 0.06, home + 0.45, 0.16);
    led(thick(l, 2.0, 6500.0))
}

/// Seconds a flame trap's fire is heard to burn, all told.
const ROARS: f32 = 1.2;

/// Gas caught in a nozzle: the flint's tick, the whole of it lighting at once,
/// and a tongue of fire tearing out of a pipe until the gas gives out.
pub(super) fn jet_lit(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&clank(d, 1250.0, 0.03, 4800.0), 0.0, 0.3);
    let lit = d.range(0.03, 0.04);
    l.add(&slump(d, 150.0, 58.0, 0.09, 1900.0, 1.0), lit, 1.0);
    l.add(&snap(d, 0.003, 500.0, 5000.0), lit, 0.35);
    // Fullest as it lights, held, and then choked off.
    let burning = |t: f32| {
        let held = 0.5 + 0.5 * (-t / 0.17).exp();
        (t / 0.008).min(1.0) * held * (1.0 - smooth((t - 0.72 * ROARS) / (0.28 * ROARS)))
    };
    let torn = wander(d, ROARS, 0.011);
    let mut body = blaze(d, ROARS, 110.0, 900.0, burning);
    for (x, r) in body.iter_mut().zip(&torn) {
        *x *= 0.3 + 1.1 * r.abs();
    }
    l.add(&body, lit, 1.0);
    l.add(&piped(&body), lit, 0.55);
    let mut edge = blaze(d, ROARS, 900.0, 2600.0, burning);
    for (x, r) in edge.iter_mut().zip(&torn) {
        *x *= r.max(0.0).powi(2);
    }
    l.add(&edge, lit, 0.5);
    crackle(d, &mut l, 0.15, ROARS, |u| 18.0 - 8.0 * u, 0.22);
    // The nozzle, left hot.
    for at in [0.05, 0.16] {
        let f = d.range(900.0, 1400.0);
        l.add(&clank(d, f, 0.05, 3000.0), ROARS + d.vary(at, 0.2), 0.07);
    }
    led(thick(l, 1.8, 4200.0))
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A vent let go: the grate jumping in its frame, and gas hissing up through the
/// bars, hardest at once and long in giving out, with the pit gulping under it.
pub(super) fn gas_vented(d: &mut Dice) -> Vec<f32> {
    let long = d.range(1.7, 1.9);
    let mut l = Layers::new();
    let f = d.vary(330.0, 0.06);
    l.add(&clank(d, f, 0.2, 3000.0), 0.0, 0.7);
    l.add(&heft(d, 80.0, 240.0, 0.03), 0.0, 0.15);
    let giving = move |t: f32| {
        (t / 0.012).min(1.0) * (0.35 + 0.65 * (-t / 0.35).exp()) * (1.0 - smooth(t / long))
    };
    let hiss = rustle(d, long, 1100.0, 3600.0, giving);
    l.add(&hiss, 0.01, 0.9);
    let low = rustle(d, long, 150.0, 1500.0, giving);
    l.add(&piped(&low), 0.01, 0.4);
    // The bars shaken by it, less and less.
    let (mut at, mut gap) = (0.05, 0.045);
    while at < 0.75 * long {
        let f = d.range(420.0, 760.0);
        l.add(&clank(d, f, 0.07, 2600.0), at, 0.2 * giving(at));
        at += gap * d.range(0.7, 1.3);
        gap *= 1.17;
    }
    let pit = bubbles(d, 0.8 * long, |u| 13.0 - 8.0 * u, |_| 250.0);
    l.add(&pit, 0.06, 0.16);
    led(thick(l, 1.4, 4800.0))
}

/// A cloud of gas going up: all of it in one soft, wide thump that knocks the
/// breath out of the room, fire rolling along the ceiling, and grit shaken down.
pub(super) fn gas_lit(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 128.0, 40.0, 0.13, 1500.0, 1.0), 0.0, 1.0);
    l.add(&block_down(d, 150.0, 0.8), 0.006, 0.55);
    l.add(&snap(d, 0.0035, 400.0, 5500.0), 0.0, 0.5);
    let long = 0.95;
    let roll = wander(d, long, 0.03);
    let mut fire = blaze(d, long, 75.0, 1100.0, |t| ad(t, 0.006, 0.2));
    for (x, r) in fire.iter_mut().zip(&roll) {
        *x *= 0.55 + 0.7 * r.abs();
    }
    l.add(&fire, 0.0, 0.95);
    let edge = blaze(d, 0.5, 1000.0, 2800.0, |t| ad(t, 0.004, 0.07));
    l.add(&edge, 0.0, 0.3);
    crackle(d, &mut l, 0.1, 0.8, |u| 22.0 - 16.0 * u, 0.2);
    pebbles(d, &mut l, 7, 0.2, 0.95, 0.15);
    led(thick(l, 2.0, 4600.0))
}

/// A torch put out in the wet: the flame slapped down, a short spit of steam off
/// the pitch, and the last of it ticking.
pub(super) fn torch_snuffed(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let flap = blaze(d, 0.12, 130.0, 750.0, |t| ad(t, 0.004, 0.025));
    l.add(&flap, 0.0, 0.8);
    let long = d.range(0.3, 0.36);
    let gone = move |t: f32| ad(t, 0.006, 0.075) * (1.0 - smooth(t / long));
    // Steam, sinking as it spends itself.
    let raw = pink(d, samples(long));
    let mut steam = sweep(
        &raw,
        Shape::BandPass,
        |t| 1000.0 + 1500.0 * (-t / 0.09).exp(),
        |_| 0.9,
    );
    shape(&mut steam, gone);
    l.add(&steam, 0.008, 0.9);
    // What makes it wet: drops spat off hot pitch, and a few that bubble.
    let spit = grains(d, long, 210.0, (700.0, 3000.0), 0.0028, |t| gone(t).sqrt());
    l.add(&spit, 0.008, 0.75);
    l.add(&bubbles(d, 0.2, |_| 34.0, |u| 420.0 + 300.0 * u), 0.03, 0.3);
    for at in [0.3, 0.42] {
        let f = d.range(800.0, 1500.0);
        l.add(&clank(d, f, 0.02, 2600.0), d.vary(at, 0.1), 0.08);
    }
    led(thick(l, 1.5, 4600.0))
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::{analysis::measure, dsp::samples};

    fn rms(id: SoundId, v: usize, from: f32, to: f32) -> f32 {
        measure(&id.render(v)[samples(from)..samples(to)]).rms
    }

    #[test]
    fn each_is_as_long_as_what_it_is_and_none_is_shrill() {
        for (id, seconds, centroid) in [
            (SoundId::SpikesUp, 0.35..0.9, 300.0..1300.0),
            (SoundId::JetLit, 1.1..1.6, 150.0..900.0),
            (SoundId::GasVented, 1.4..2.0, 600.0..2000.0),
            (SoundId::GasLit, 0.7..1.3, 80.0..500.0),
            (SoundId::TorchSnuffed, 0.25..0.55, 700.0..2000.0),
        ] {
            let m = mean(id);
            assert!(seconds.contains(&m.seconds), "{id:?}: {m:?}");
            assert!(centroid.contains(&m.centroid), "{id:?}: {m:?}");
            // A hiss may hiss. Nothing else does.
            let hisses = matches!(id, SoundId::GasVented | SoundId::TorchSnuffed);
            assert!(m.high < if hisses { 0.4 } else { 0.12 }, "{id:?}: {m:?}");
        }
    }

    #[test]
    fn what_is_air_or_fire_is_fullest_at_once_and_never_swells() {
        for (id, half) in [
            (SoundId::JetLit, 0.5),
            (SoundId::GasVented, 0.8),
            (SoundId::GasLit, 0.3),
            (SoundId::TorchSnuffed, 0.12),
        ] {
            for v in 0..id.variants() {
                let (first, then) = (rms(id, v, 0.0, half), rms(id, v, half, 2.0 * half));
                assert!(first > 1.1 * then, "{id:?} {v}: {first} {then}");
            }
        }
    }

    #[test]
    fn a_jet_goes_on_roaring_after_it_is_lit() {
        for v in 0..SoundId::JetLit.variants() {
            let (lit, roars) = (
                rms(SoundId::JetLit, v, 0.0, 0.2),
                rms(SoundId::JetLit, v, 0.4, 0.8),
            );
            assert!(roars > 0.25 * lit, "{v}: {lit} {roars}");
        }
    }
}
