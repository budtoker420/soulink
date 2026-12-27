//! Things smashed: old wood cracking, splitting and clattering down, an urn
//! bursting into shards, and the dull knock of a blow on wood that holds.
//!
//! Smashing a thing has to feel good every time: a crack at the front that
//! is over in milliseconds, one thick crunch of a body under it, and then
//! its pieces coming down when they please. Wood is a bank of short board
//! modes, fired clay a few stiff, ringing ones; contact and grit are pink
//! noise in steep bands, the tearing of fibres a crackle of tiny breaks
//! ringing the split wood. Nothing but the crack reaches past [`CEILING`].

use std::f32::consts::TAU;

use super::materials::WOOD;
use crate::sound::dsp::*;

/// Nothing smashed but the crack of it reaches past this, in Hz.
const CEILING: f32 = 7000.0;
/// Nor the crack past this.
const CRACK_CEILING: f32 = 11_000.0;

/// Ratios of a fired-clay shell's first modes: thin and stiff, spread wide,
/// so a whole urn tocks and a shard of it pings.
const SHELL: [f32; 5] = [1.0, 1.47, 2.09, 2.83, 3.66];

/// The last step of every recipe here: silence as long as the fade-in, so
/// the fade cannot blunt the blow, and a steep cut above `top` Hz.
fn done(l: Layers, top: f32) -> Vec<f32> {
    let mut out = vec![0.0; samples(FADE_IN)];
    out.extend(lowpass4(&l.buf, top));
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

/// Old wood smashed: a crack, and with it the whole of the thing giving at
/// once, staves, joints and all, in one dense crunch; the fibres tearing on;
/// and the boards coming down on the stone, heavy ones first, bouncing and
/// rocking until the last of them lies still. Played lower for a barrel and
/// a table, higher for a chair.
pub(super) fn wood_smash(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The crunch: the blow's weight, the hollow of the thing, and a quick
    // run of staves giving, pressed into one.
    let mut crunch = Layers::new();
    crunch.add(&thud(d, 135.0, 60.0, 0.04), 0.0, 0.6);
    let f = d.vary(215.0, 0.12);
    crunch.add(&board(d, f, 0.12, 0.0012, 3000.0), 0.0, 1.0);
    crunch.add(&burst(d, 0.12, 0.03, 350.0, 3000.0), 0.0, 1.3);
    let mut at = d.range(0.003, 0.01);
    let mut gain = 1.0;
    for _ in 0..d.int(4, 6) {
        let f = d.range(430.0, 1050.0);
        crunch.add(&board(d, f, 0.05, 0.0004, 5000.0), at, gain);
        crunch.add(&burst(d, 0.012, 0.002, 700.0, 5000.0), at, 0.7 * gain);
        at += d.range(0.006, 0.026);
        gain *= d.range(0.75, 0.95);
    }
    drive(&mut crunch.buf, 2.6);
    l.add(&crunch.buf, 0.0, 1.0);
    l.add(&snap(d, 0.0018, 900.0, 11_000.0), 0.0, 0.55);
    // Now and then a stave holds out, and goes with a crack of its own.
    if d.chance(0.5) {
        let (at, f) = (d.range(0.06, 0.12), d.range(600.0, 1100.0));
        l.add(&board(d, f, 0.045, 0.0004, 5500.0), at, 0.5);
        l.add(&snap(d, 0.0014, 1200.0, 9000.0), at, 0.4);
    }
    // The splintering: fibres tearing apart, thick at first, thinning.
    let tear = d.range(0.22, 0.34);
    let res = [
        d.range(650.0, 900.0),
        d.range(1250.0, 1700.0),
        d.range(2100.0, 2900.0),
    ];
    let mut fibres = splinter(d, tear, 620.0, 50.0, &res);
    drive(&mut fibres, 1.6);
    l.add(&fibres, 0.008, 0.7);
    // The heavy boards landing, each with its own weight.
    let mut at = d.range(0.13, 0.2);
    let mut gain = d.range(0.5, 0.65);
    for _ in 0..d.int(2, 3) {
        let mut slap = Layers::new();
        let f = d.range(150.0, 260.0);
        slap.add(&board(d, f, 0.09, 0.0016, 2600.0), 0.0, 1.0);
        slap.add(&thud(d, 112.0, 65.0, 0.025), 0.0, 0.3);
        slap.add(&burst(d, 0.03, 0.006, 250.0, 2500.0), 0.0, 0.5);
        drive(&mut slap.buf, 1.8);
        l.add(&slap.buf, at, gain);
        at += d.range(0.09, 0.2);
        gain *= d.range(0.5, 0.8);
    }
    // The lighter pieces clattering after, some bouncing close together,
    // some apart, one or two rocking to a stop.
    let last = d.range(0.5, 0.78);
    let mut at = d.range(0.1, 0.16);
    let mut gain = 0.5;
    while at < last {
        let f = d.range(260.0, 900.0);
        let g = gain * d.range(0.45, 1.0);
        if d.chance(0.3) {
            let mut gap = d.range(0.03, 0.05);
            let mut t = at;
            for k in 0..d.int(2, 4) {
                l.add(&piece(d, f), t, g * 0.75f32.powi(k as i32));
                t += gap;
                gap *= 0.75;
            }
        } else {
            l.add(&piece(d, f), at, g);
        }
        at += d.range(0.02, 0.11);
        gain *= d.range(0.8, 0.95);
    }
    done(l, CRACK_CEILING)
}

/// An urn shattering: a sharp crack of the shell and the hollow of it
/// knocked out in one, a spray of cracks as it comes apart, the big pieces
/// clunking down and the small shards skittering off across the stone.
pub(super) fn clay_smash(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // It bursts: the whole shell's tock, the air inside it, and a few more
    // cracks right behind the first.
    let mut shatter = Layers::new();
    let f = d.vary(800.0, 0.1);
    shatter.add(&shell(d, f, 0.06, 0.0003), 0.0, 1.0);
    let f = d.vary(270.0, 0.1);
    let hollow = modal(&tap(d, 0.002, 1200.0), &[(f, 0.07, 1.0)], 0.1);
    shatter.add(&hollow, 0.0, 0.5);
    shatter.add(&thud(d, 165.0, 85.0, 0.025), 0.0, 0.2);
    shatter.add(&burst(d, 0.08, 0.016, 500.0, 5000.0), 0.0, 0.8);
    for _ in 0..d.int(4, 7) {
        let (at, f) = (d.range(0.002, 0.035), d.range(900.0, 1900.0));
        let g = d.range(0.4, 0.8);
        shatter.add(&shell(d, f, 0.035, 0.00015), at, g);
    }
    drive(&mut shatter.buf, 2.4);
    l.add(&shatter.buf, 0.0, 1.0);
    l.add(&snap(d, 0.0018, 1500.0, 11_000.0), 0.0, 0.7);
    // The big pieces clunking down.
    let mut at = d.range(0.07, 0.12);
    for _ in 0..d.int(2, 4) {
        let f = d.range(600.0, 1100.0);
        let g = d.range(0.35, 0.6);
        l.add(&shell(d, f, 0.07, 0.0003), at, g);
        l.add(&burst(d, 0.012, 0.002, 400.0, 3000.0), at, 0.4 * g);
        at += d.range(0.04, 0.11);
    }
    // The shards skittering: thick at first, thinning out, the odd one
    // spinning on its edge until it drops.
    let last = d.range(0.42, 0.68);
    let mut at = d.range(0.05, 0.09);
    let mut gain = 0.5;
    while at < last {
        let f = d.range(1500.0, 3800.0);
        let g = gain * d.range(0.4, 1.0);
        l.add(&shard(d, f), at, g);
        at += if d.chance(0.45) {
            d.range(0.005, 0.02)
        } else {
            d.range(0.022, 0.07)
        };
        gain *= d.range(0.87, 0.97);
    }
    if d.chance(0.6) {
        let (mut at, f) = (d.range(0.25, 0.35), d.range(1700.0, 2600.0));
        let mut gap = d.range(0.035, 0.045);
        while gap > 0.009 {
            l.add(&shard(d, f), at, 0.16);
            at += gap;
            gap *= 0.84;
        }
    }
    // The grit under it all, soft and short.
    let grit = grains(d, 0.4, 260.0, (900.0, 4200.0), 0.0015, |t| {
        bump(t, 0.0, 0.05, 0.4)
    });
    l.add(&grit, 0.02, 0.2);
    done(l, CRACK_CEILING)
}

/// A blow on old wood that holds: a short thick knock with the weight of it
/// under, the face of the board cracking a little, and a loose joint
/// rattling once.
pub(super) fn wood_knock(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut body = Layers::new();
    let f = d.vary(225.0, 0.1);
    body.add(&board(d, f, 0.1, 0.0016, 2600.0), 0.0, 1.0);
    let f = d.range(520.0, 680.0);
    body.add(&board(d, f, 0.03, 0.001, 3500.0), 0.0, 0.5);
    body.add(&thud(d, 125.0, 70.0, 0.025), 0.0, 0.32);
    body.add(&burst(d, 0.025, 0.005, 300.0, 2200.0), 0.0, 0.5);
    drive(&mut body.buf, 2.2);
    l.add(&body.buf, 0.0, 1.0);
    l.add(&snap(d, 0.001, 900.0, 7000.0), 0.0, 0.25);
    let mut at = d.range(0.035, 0.06);
    for _ in 0..d.int(1, 3) {
        let (f, g) = (d.range(330.0, 520.0), d.range(0.12, 0.28));
        l.add(&board(d, f, 0.04, 0.001, 2600.0), at, g);
        at += d.range(0.025, 0.05);
    }
    done(l, CEILING)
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
