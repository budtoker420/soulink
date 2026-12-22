//! Things in the world: potions, chests, the floor underfoot, doors. All
//! of it quiet, dry foley: dark knocks of wood and stone, soft friction,
//! nothing that hisses or crackles.

use std::f32::consts::TAU;

use super::materials::*;
use crate::sound::dsp::*;

/// A soft blow: a rounded pulse `width` seconds wide with only a little
/// noise in it, cut steeply above `bright` Hz. What sets the knocks here
/// ringing; unlike the shared strike, no hiss rides on top of it.
pub(super) fn tap(d: &mut Dice, width: f32, bright: f32) -> Vec<f32> {
    let n = samples(width).max(2);
    let mut raw: Vec<f32> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (TAU * i as f32 / (n - 1) as f32).cos();
            w * (0.25 * d.white() + if i < n / 2 { 0.6 } else { -0.3 })
        })
        .collect();
    // Room for the filter to finish its response.
    raw.resize(n + samples(0.004), 0.0);
    lowpass4(&raw, bright)
}

/// A dull knock: a few modes at `ratios` of `freq`, each shorter and
/// fainter than the one below, set going by a soft tap.
pub(super) fn dull_knock(
    d: &mut Dice,
    freq: f32,
    ratios: &[f32],
    t60: f32,
    width: f32,
    bright: f32,
) -> Vec<f32> {
    let partials: Vec<Partial> = ratios
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.03),
                t60 * 0.65f32.powf(k) * d.vary(1.0, 0.15),
                0.5f32.powf(k) * d.vary(1.0, 0.2),
            )
        })
        .collect();
    modal(&tap(d, width, bright), &partials, t60 * 1.5 + 0.02)
}

/// Ratios of a stone flag's or a boot heel's first modes: close together
/// and low, so a knock on them is a thud, never a ring.
pub(super) const SLAB: [f32; 3] = [1.0, 1.62, 2.7];

/// A low thump: a clean sine falling in pitch, with no drive to roughen it.
pub(super) fn low_thump(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.06);
    let f1 = d.vary(f1, 0.05);
    glide(tau * 4.0 + 0.05, f0, f1, tau * 0.6, |t| ad(t, 0.004, tau))
}

/// Soft friction or breath: pink noise in a steep band from `lo` to `hi`
/// Hz, shaped by `env(t)`, with a little slow movement in it.
pub(super) fn rub(
    d: &mut Dice,
    seconds: f32,
    lo: f32,
    hi: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let raw = band4(&pink(d, samples(seconds)), lo, hi);
    let drift = wander(d, seconds, 0.03);
    raw.iter()
        .enumerate()
        .map(|(i, x)| x * env(time(i)) * (0.75 + 0.25 * drift[i]))
        .collect()
}

/// A wooden hinge working: stick-slip pushes at an uneven rate gliding
/// from `rate0` to `rate1` a second, each one rounded off, ringing a few
/// broad wood resonances. Uneven and broad, so it groans and never buzzes.
pub(super) fn groan(
    d: &mut Dice,
    seconds: f32,
    rate0: f32,
    rate1: f32,
    res: &[(f32, f32)],
) -> Vec<f32> {
    let n = samples(seconds);
    let swell = wander(d, seconds, 0.05);
    let mut pushes = vec![0.0; n];
    let mut at = 0.0f32;
    while at < seconds {
        let i = samples(at).min(n - 1);
        pushes[i] = d.range(0.4, 1.0) * (0.7 + 0.3 * swell[i]);
        let rate = rate0 + (rate1 - rate0) * at / seconds;
        at += d.range(0.75, 1.3) / rate;
    }
    let pushes = lowpass4(&pushes, 1600.0);
    let mut out = vec![0.0; n];
    for &(f, q) in res {
        let rung = filter(&pushes, Shape::BandPass, d.vary(f, 0.05), q);
        for (o, x) in out.iter_mut().zip(rung) {
            *o += x;
        }
    }
    out
}

/// One swallow: a wet push of the tongue, then the throat closing round
/// it, dull knocks ringing the throat's low resonances.
fn gulp(d: &mut Dice) -> Vec<f32> {
    let f1 = d.range(340.0, 450.0);
    let f2 = f1 * d.range(1.9, 2.3);
    let mut l = Layers::new();
    let wet = rub(d, 0.03, 200.0, 900.0, |t| ad(t, 0.003, 0.008));
    l.add(&wet, 0.0, d.range(0.15, 0.3));
    let width = d.range(0.005, 0.009);
    let push = modal(
        &tap(d, width, 900.0),
        &[(f1, 0.07, 1.0), (f2, 0.04, 0.35), (f1 * 3.1, 0.02, 0.1)],
        0.11,
    );
    l.add(&push, 0.0, 1.0);
    let lift = d.range(1.12, 1.3);
    let close = modal(
        &tap(d, 0.004, 1200.0),
        &[(f1 * lift, 0.05, 1.0), (f2 * lift, 0.03, 0.3)],
        0.08,
    );
    let (at, gain) = (d.range(0.03, 0.07), d.range(0.4, 0.75));
    l.add(&close, at, gain);
    // Now and then the throat settles once more after.
    if d.chance(0.5) {
        let f = f1 * d.range(0.85, 1.0);
        let settle = modal(&tap(d, 0.006, 800.0), &[(f, 0.05, 1.0)], 0.07);
        let (at, gain) = (d.range(0.09, 0.13), d.range(0.2, 0.35));
        l.add(&settle, at, gain);
    }
    l.add(&low_thump(d, 150.0, 95.0, 0.03), 0.0, 0.2);
    l.buf
}

pub(super) fn drink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The cork: a hollow pop from the neck, and the bottle's faint knock.
    let f = d.vary(560.0, 0.1);
    let pop = modal(
        &tap(d, 0.0015, 3000.0),
        &[(f, 0.035, 1.0), (f * 2.1, 0.02, 0.3)],
        0.06,
    );
    l.add(&pop, 0.0, 0.6);
    let f = d.vary(1250.0, 0.08);
    let glass = modal(
        &tap(d, 0.001, 3500.0),
        &[(f, 0.12, 1.0), (f * 2.43, 0.07, 0.3)],
        0.2,
    );
    l.add(&glass, 0.01, 0.1);
    let first = d.range(0.18, 0.24);
    let mut at = first;
    for k in 0..3 {
        let gain = d.range(0.75, 1.0) * (1.0 - 0.12 * k as f32);
        l.add(&gulp(d), at, gain);
        at += d.range(0.2, 0.3);
    }
    // The potion moving in the bottle while it is drunk, barely there.
    let span = at - first;
    let slosh = rub(d, span, 150.0, 600.0, |t| bump(t, 0.0, 0.3 * span, span));
    l.add(&slosh, first, 0.05);
    // A breath let out after.
    let after = rub(d, 0.4, 200.0, 1200.0, |t| bump(t, 0.0, 0.1, 0.4));
    l.add(&after, at - 0.05, 0.1);
    lowpass4(&l.buf, 3000.0)
}

pub(super) fn chest_open(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The latch: a small iron click, darkened.
    let f = d.vary(1500.0, 0.08);
    let latch = modal(
        &tap(d, 0.0008, 4000.0),
        &[
            (f, 0.035, 1.0),
            (f * 1.9, 0.025, 0.4),
            (f * 2.7, 0.015, 0.2),
        ],
        0.05,
    );
    l.add(&latch, 0.0, 0.45);
    // The hinge: a short wooden groan as the lid swings up.
    let (from, to) = (d.range(28.0, 36.0), d.range(70.0, 95.0));
    let res = [(320.0, 4.0), (620.0, 5.0), (1050.0, 4.0)];
    let mut hinge = groan(d, 0.42, from, to, &res);
    shape(&mut hinge, |t| bump(t, 0.0, 0.18, 0.42));
    l.add(&hinge, 0.07, 0.55);
    // The lid falling back against the chest.
    let at = d.vary(0.5, 0.06);
    let f = d.vary(140.0, 0.1);
    l.add(&dull_knock(d, f, &WOOD, 0.14, 0.004, 1300.0), at, 0.7);
    l.add(&low_thump(d, 110.0, 60.0, 0.05), at, 0.25);
    lowpass4(&l.buf, 3500.0)
}

pub(super) fn pick_up(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let raw = band(&noise(d, samples(0.2)), 600.0, 5000.0);
    let crinkle = wander(d, 0.2, 0.012);
    let rustle: Vec<f32> = raw
        .iter()
        .enumerate()
        .map(|(i, x)| x * ad(time(i), 0.004, 0.06) * crinkle[i].abs())
        .collect();
    l.add(&rustle, 0.0, 0.5);
    let f = d.vary(3300.0, 0.12);
    let clink = modal(
        &strike(d, 0.0004, 12_000.0),
        &[(f, 0.09, 1.0), (f * 1.53, 0.07, 0.6), (f * 2.8, 0.05, 0.3)],
        0.12,
    );
    l.add(&clink, d.range(0.03, 0.05), 0.35);
    let pat = breath(d, 0.05, 60.0, 700.0, |t| ad(t, 0.002, 0.02));
    l.add(&pat, 0.06, 0.35);
    l.buf
}

/// One step on stone: the heel's soft knock with the weight under it, a
/// faint dark scuff, then the toe coming down. `weight` above 1 is a
/// heavier, lower tread.
pub(super) fn step(d: &mut Dice, weight: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let lower = weight.recip().sqrt();
    let f = d.range(310.0, 420.0) * lower;
    let width = d.range(0.0025, 0.004);
    let heel = dull_knock(d, f, &SLAB, 0.06, width, 1300.0);
    l.add(&heel, 0.0, 1.0);
    l.add(&low_thump(d, 95.0 * lower, 55.0, 0.022), 0.0, 0.35 * weight);
    let scuff = rub(d, 0.06, 180.0, 1000.0, |t| ad(t, 0.004, 0.016));
    let (at, gain) = (d.range(0.0, 0.01), d.range(0.08, 0.18));
    l.add(&scuff, at, gain);
    let (f, width) = (f * d.range(1.05, 1.3), d.range(0.002, 0.003));
    let toe = dull_knock(d, f, &SLAB, 0.045, width, 1400.0);
    let (at, gain) = (d.range(0.045, 0.085), d.range(0.3, 0.55));
    l.add(&toe, at, gain);
    lowpass4(&l.buf, 1500.0)
}

pub(super) fn footstep(d: &mut Dice) -> Vec<f32> {
    step(d, 1.0)
}

pub(super) fn stairs(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let gap = d.range(0.25, 0.29);
    for k in 0..3 {
        let s = step(d, 1.2 + 0.1 * k as f32);
        l.add(&s, k as f32 * gap, 1.0 - 0.2 * k as f32);
    }
    // Clothes moving with the climb down.
    let rustle = rub(d, 0.7, 250.0, 1500.0, |t| bump(t, 0.0, 0.3, 0.7));
    l.add(&rustle, 0.0, 0.08);
    l.buf
}

pub(super) fn secret_door(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The catch giving: a dull knock of stone and the slab's first shove.
    let f = d.vary(210.0, 0.1);
    l.add(&dull_knock(d, f, &SLAB, 0.08, 0.004, 1200.0), 0.0, 0.5);
    l.add(&low_thump(d, 100.0, 55.0, 0.06), 0.0, 0.7);
    // The slab sliding: a rumble and a low grind, lurching unevenly as it
    // sticks and gives.
    let end = d.vary(1.5, 0.04);
    let len = end + 0.05;
    let n = samples(len);
    let pace = d.range(0.1, 0.14);
    let lurch = wander(d, len, pace);
    let judder = wander(d, len, 0.035);
    // It gets going, keeps going, and slows only as it comes home.
    let going = |t: f32| {
        let start = ((t - 0.06) / 0.3).clamp(0.0, 1.0);
        let slow = ((end - t) / 0.3).clamp(0.0, 1.0);
        let home = ((end - t) / 0.03).clamp(0.0, 1.0);
        let ease = |x: f32| x * x * (3.0 - 2.0 * x);
        ease(start) * (0.4 + 0.6 * ease(slow)) * home
    };
    let moving = |i: usize| going(time(i)) * (0.6 + 0.4 * lurch[i]) * (0.85 + 0.15 * judder[i]);
    let mut rumble = band4(&brown(d, n), 60.0, 320.0);
    rumble
        .iter_mut()
        .enumerate()
        .for_each(|(i, x)| *x *= moving(i));
    l.add(&rumble, 0.0, 0.6);
    let centre = wander(d, len, 0.15);
    let raw = pink(d, n);
    let grind = sweep(
        &raw,
        Shape::BandPass,
        |t| 520.0 * (1.0 + 0.35 * centre[samples(t).min(n - 1)]),
        |_| 0.9,
    );
    let mut grind = lowpass4(&grind, 1400.0);
    grind
        .iter_mut()
        .enumerate()
        .for_each(|(i, x)| *x *= moving(i));
    l.add(&grind, 0.0, 0.75);
    // It comes to rest.
    l.add(&low_thump(d, 90.0, 50.0, 0.08), end, 0.75);
    let f = d.vary(190.0, 0.1);
    l.add(&dull_knock(d, f, &SLAB, 0.09, 0.005, 1100.0), end, 0.6);
    lowpass4(&l.buf, 1600.0)
}

pub(super) fn deny(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(170.0, 0.08);
    l.add(&dull_knock(d, f, &WOOD, 0.06, 0.004, 900.0), 0.0, 1.0);
    let dull = rub(d, 0.05, 60.0, 400.0, |t| ad(t, 0.002, 0.015));
    l.add(&dull, 0.0, 0.25);
    lowpass4(&l.buf, 1200.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn a_footstep_is_short_low_and_dark() {
        let step = mean(SoundId::Footstep);
        assert!(step.seconds < 0.3, "{}", step.seconds);
        assert!(step.centroid < 550.0, "centroid {}", step.centroid);
        assert!(step.high < 0.01, "above 2 kHz: {}", step.high);
    }

    #[test]
    fn the_world_is_dark_and_dry() {
        // Nothing hisses: almost nothing above 2 kHz anywhere but the
        // pick-up's clink.
        for id in [
            SoundId::Stairs,
            SoundId::SecretDoor,
            SoundId::Drink,
            SoundId::ChestOpen,
            SoundId::Deny,
        ] {
            let m = mean(id);
            assert!(m.high < 0.02, "{id:?}: above 2 kHz {}", m.high);
        }
        // The door is stone on stone, mostly rumble.
        let door = mean(SoundId::SecretDoor);
        assert!(door.centroid < 400.0 && door.low > 0.5, "{door:?}");
        // The gulps ring the throat, above the rumble.
        let drink = mean(SoundId::Drink);
        assert!(drink.mid > 0.6 && drink.centroid < 600.0, "{drink:?}");
    }
}
