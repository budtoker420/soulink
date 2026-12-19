//! Things smashed: old wood cracking, splitting and clattering down, an urn
//! bursting into shards, and the dull knock of a blow on wood that holds.
//!
//! Dark and dry like the rest. Wood is a bank of short board modes, fired
//! clay a few stiff, ringing ones; contact and grit are pink noise in steep
//! bands, the tearing of fibres a crackle of tiny breaks ringing the split
//! wood. Nothing reaches past [`CEILING`].

use std::f32::consts::TAU;

use super::materials::WOOD;
use crate::sound::dsp::*;

/// Nothing smashed reaches past this, in Hz.
const CEILING: f32 = 7000.0;

/// Ratios of a fired-clay shell's first modes: thin and stiff, spread wide,
/// so a whole urn tocks and a shard of it pings.
const SHELL: [f32; 5] = [1.0, 1.47, 2.09, 2.83, 3.66];

/// The last step of every recipe here: silence as long as the fade-in, so
/// the fade cannot blunt the blow, and a steep cut above `top` Hz.
fn done(l: Layers, top: f32) -> Vec<f32> {
    let mut out = vec![0.0; samples(FADE_IN)];
    out.extend(lowpass4(&l.buf, top.min(CEILING)));
    out
}

// ----- building blocks -----------------------------------------------------------

/// What sets a struck thing ringing: a smooth pulse `width` seconds wide, a
/// little rough, cut steeply above `bright` Hz.
fn tap(d: &mut Dice, width: f32, bright: f32) -> Vec<f32> {
    let n = samples(width).max(3);
    let mut raw: Vec<f32> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (TAU * i as f32 / (n - 1) as f32).cos();
            w * (1.0 + 0.3 * d.white())
        })
        .collect();
    // Room for the filter to finish.
    raw.resize(n + samples(0.004), 0.0);
    lowpass4(&raw, bright)
}

/// The scuff of contact: pink noise falling away over `tau` seconds, kept
/// between `lo` and `hi` Hz by steep filters.
fn burst(d: &mut Dice, seconds: f32, tau: f32, lo: f32, hi: f32) -> Vec<f32> {
    let mut raw = pink(d, samples(seconds));
    shape(&mut raw, |t| (-t / tau).exp());
    raw.resize(raw.len() + samples(0.004), 0.0);
    band4(&raw, lo, hi)
}

/// A low thud: a clean sine falling in pitch from `f0` to `f1` Hz.
fn thud(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.06);
    let f1 = d.vary(f1, 0.05);
    glide(tau * 6.0 + 0.05, f0, f1, tau * 0.6, |t| ad(t, 0.003, tau))
}

/// A board struck: its modes from `freq` Hz up, each shorter and fainter
/// than the one below, the lowest gone in `t60` seconds. A narrow, bright
/// tap is a crack; a wide, dark one a knock.
fn board(d: &mut Dice, freq: f32, t60: f32, width: f32, bright: f32) -> Vec<f32> {
    let partials: Vec<Partial> = WOOD
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.04),
                t60 * 0.55f32.powf(k) * d.vary(1.0, 0.2),
                0.5f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    modal(&tap(d, width, bright), &partials, t60 * 1.4 + 0.02)
}

/// Fired clay struck: the shell's modes from `freq` Hz, ringing a little
/// longer than wood would, set off by a hard, narrow tap.
fn shell(d: &mut Dice, freq: f32, t60: f32, width: f32) -> Vec<f32> {
    let partials: Vec<Partial> = SHELL
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.03),
                t60 * 0.7f32.powf(k) * d.vary(1.0, 0.2),
                0.65f32.powf(k) * d.vary(1.0, 0.3),
            )
        })
        .filter(|p| p.0 < CEILING)
        .collect();
    modal(&tap(d, width, CEILING), &partials, t60 * 1.4 + 0.02)
}

/// Fibres tearing apart: a crackle of tiny breaks, `rate0` a second at
/// first and thinning to `rate1` over `seconds`, ringing a few narrow
/// resonances of the split wood at `res` Hz. Uneven, so it tears rather
/// than buzzes; dark, so it crackles rather than hisses.
fn splinter(d: &mut Dice, seconds: f32, rate0: f32, rate1: f32, res: &[f32]) -> Vec<f32> {
    let n = samples(seconds);
    let mut ticks = vec![0.0; n + samples(0.04)];
    let mut t = 0.0f32;
    while samples(t) < n {
        let k = t / seconds;
        let sign = if d.chance(0.5) { 1.0 } else { -1.0 };
        ticks[samples(t)] = sign * d.range(0.2, 1.0) * (1.0 - k).powi(2);
        t += d.range(0.3, 1.7) / (rate0 * (rate1 / rate0).powf(k));
    }
    let ticks = lowpass4(&ticks, 3500.0);
    let mut out = vec![0.0; ticks.len()];
    for &f in res {
        let rung = filter(&ticks, Shape::BandPass, d.vary(f, 0.08), d.range(3.0, 6.0));
        for (o, x) in out.iter_mut().zip(rung) {
            *o += x;
        }
    }
    out
}

/// A piece of wood landing on stone: its own short knock, and a dry tick
/// of the stone under it.
fn piece(d: &mut Dice, freq: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let t60 = d.range(0.03, 0.06);
    l.add(&board(d, freq, t60, 0.0008, 3500.0), 0.0, 1.0);
    l.add(&burst(d, 0.006, 0.0008, 1000.0, 4000.0), 0.0, 0.3);
    l.buf
}

/// A shard of clay landing: a small, bright ping, and the grit of its edge
/// on the stone.
fn shard(d: &mut Dice, freq: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let t60 = d.range(0.02, 0.045);
    l.add(&shell(d, freq, t60, 0.00012), 0.0, 1.0);
    l.add(&burst(d, 0.005, 0.0007, 1500.0, 5000.0), 0.0, 0.3);
    l.buf
}

// ----- the sounds -----------------------------------------------------------------

/// Old wood smashed: the blow meeting the boards, a quick run of cracks as
/// staves give, the fibres splintering, and the pieces clattering down on
/// the stone, a heavy one first. Played lower for a barrel and a table,
/// higher for a chair.
pub(super) fn wood_smash(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The blow: a dark scuff of contact, the weight behind it, and the
    // whole thing's hollow knock.
    l.add(&burst(d, 0.02, 0.003, 300.0, 3500.0), 0.0, 0.6);
    l.add(&thud(d, 130.0, 55.0, 0.05), 0.0, 0.3);
    let f = d.vary(230.0, 0.12);
    l.add(&board(d, f, 0.1, 0.0012, 3000.0), 0.0, 0.6);
    // The boards cracking: a quick, uneven run of snaps, each a stave
    // giving, higher and shorter than the body.
    let mut at = d.range(0.004, 0.012);
    let mut gain = 1.0;
    for _ in 0..d.int(3, 5) {
        let f = d.range(500.0, 1100.0);
        l.add(&board(d, f, 0.045, 0.0004, 5000.0), at, gain);
        l.add(&burst(d, 0.008, 0.0012, 900.0, 4500.0), at, gain * 0.6);
        at += d.range(0.006, 0.022);
        gain *= d.range(0.7, 0.9);
    }
    // The splintering: fibres tearing apart, thick at first, thinning.
    let tear = d.range(0.25, 0.35);
    let res = [
        d.range(650.0, 900.0),
        d.range(1250.0, 1700.0),
        d.range(2100.0, 2800.0),
    ];
    l.add(&splinter(d, tear, 500.0, 40.0, &res), 0.01, 0.55);
    // A heavy stave landing, then the lighter pieces clattering after it,
    // some bouncing close together, some apart.
    let mut at = d.range(0.12, 0.18);
    let f = d.vary(200.0, 0.1);
    l.add(&board(d, f, 0.08, 0.002, 2000.0), at, 0.4);
    l.add(&thud(d, 110.0, 60.0, 0.03), at, 0.12);
    let mut gain = 0.45;
    for _ in 0..d.int(6, 9) {
        at += if d.chance(0.35) {
            d.range(0.012, 0.03)
        } else {
            d.range(0.04, 0.09)
        };
        let f = d.range(260.0, 750.0);
        let g = gain * d.range(0.6, 1.0);
        l.add(&piece(d, f), at, g);
        gain *= d.range(0.75, 0.9);
    }
    done(l, 5000.0)
}

/// An urn shattering: a sharp crack of the shell and the hollow of it
/// knocked out, a spray of cracks as it comes apart, the big pieces
/// clunking down and the small shards skittering after on the stone.
pub(super) fn clay_smash(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The crack: hard contact, the whole shell's tock, the air inside it.
    l.add(&burst(d, 0.01, 0.0012, 1200.0, 6000.0), 0.0, 0.35);
    let f = d.vary(850.0, 0.1);
    l.add(&shell(d, f, 0.05, 0.0003), 0.0, 1.0);
    let f = d.vary(300.0, 0.1);
    let hollow = modal(&tap(d, 0.002, 1200.0), &[(f, 0.05, 1.0)], 0.1);
    l.add(&hollow, 0.0, 0.3);
    l.add(&thud(d, 160.0, 90.0, 0.018), 0.0, 0.15);
    // It bursts: a few more cracks as it comes apart.
    for _ in 0..d.int(3, 5) {
        let (at, f) = (d.range(0.002, 0.025), d.range(900.0, 1600.0));
        let g = d.range(0.4, 0.7);
        l.add(&shell(d, f, 0.03, 0.00015), at, g);
    }
    // The big pieces clunking down.
    let mut at = d.range(0.05, 0.09);
    for _ in 0..d.int(2, 3) {
        let f = d.range(700.0, 1200.0);
        let g = d.range(0.45, 0.65);
        l.add(&shell(d, f, 0.06, 0.0003), at, g);
        at += d.range(0.03, 0.07);
    }
    // The shards skittering: thick at first, thinning out.
    let mut at = d.range(0.06, 0.1);
    let mut gain = 0.55;
    for _ in 0..d.int(12, 16) {
        let f = d.range(1600.0, 3600.0);
        let g = gain * d.range(0.5, 1.0);
        l.add(&shard(d, f), at, g);
        at += if d.chance(0.45) {
            d.range(0.006, 0.02)
        } else {
            d.range(0.025, 0.06)
        };
        gain *= d.range(0.85, 0.95);
    }
    // The grit under it all, soft and short.
    let mut grit = band4(&pink(d, samples(0.35)), 900.0, 3500.0);
    shape(&mut grit, |t| bump(t, 0.0, 0.05, 0.35));
    l.add(&grit, 0.05, 0.08);
    done(l, CEILING)
}

/// A blow on old wood that holds: a dull, short knock with the weight of
/// it under, and a loose joint rattling once.
pub(super) fn wood_knock(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(240.0, 0.1);
    l.add(&board(d, f, 0.08, 0.002, 2200.0), 0.0, 1.0);
    // The face of the board under the blow, higher and gone at once.
    let f = d.range(520.0, 640.0);
    l.add(&board(d, f, 0.025, 0.0012, 2200.0), 0.0, 0.35);
    l.add(&thud(d, 120.0, 65.0, 0.025), 0.0, 0.15);
    l.add(&burst(d, 0.015, 0.003, 300.0, 2000.0), 0.0, 0.4);
    let (f, at) = (d.range(330.0, 480.0), d.range(0.03, 0.06));
    let g = d.range(0.2, 0.35);
    l.add(&board(d, f, 0.04, 0.0015, 1800.0), at, g);
    done(l, 2500.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn smashed_things_sound_of_what_they_are() {
        let wood = mean(SoundId::WoodSmash);
        let clay = mean(SoundId::ClaySmash);
        let knock = mean(SoundId::WoodKnock);
        // Smashing takes a while: the pieces have to come down.
        assert!(
            wood.seconds > 0.45 && clay.seconds > 0.4,
            "{wood:?} {clay:?}"
        );
        // A knock is short, low and dark: wood that held.
        assert!(knock.seconds < 0.35, "{knock:?}");
        assert!(knock.centroid < 500.0 && knock.high < 0.02, "{knock:?}");
        // Wood breaking sits in the low mids; clay rings brighter, but its
        // shards ping rather than hiss.
        assert!((350.0..1300.0).contains(&wood.centroid), "{wood:?}");
        assert!(wood.high < 0.2, "{wood:?}");
        assert!(clay.centroid > wood.centroid * 1.5, "{clay:?} {wood:?}");
        assert!(clay.low < wood.low && clay.high < 0.75, "{clay:?}");
        // The smash carries more of the top than the knock: the cracks.
        assert!(wood.centroid > knock.centroid);
    }
}
