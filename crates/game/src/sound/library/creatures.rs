//! The dungeon's creatures noticing, drawing back to strike and dying, and
//! the player's own body taking a blow and falling.

use super::materials::*;
use crate::sound::dsp::*;

pub(super) fn notice_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The jaw chattering.
    let rate = d.vary(16.0, 0.15);
    let clacks = d.int(6, 9);
    let base = d.vary(950.0, 0.15);
    for k in 0..clacks {
        let u = k as f32 / (clacks - 1) as f32;
        let at = k as f32 / rate * d.vary(1.0, 0.08);
        let f = base * d.vary(1.0, 0.08);
        let click = bone(d, f, 0.035);
        l.add(&click, at, 0.4 + 0.6 * (std::f32::consts::PI * u).sin());
    }
    // Bones shifting about it.
    for _ in 0..d.int(4, 8) {
        let f = d.range(1500.0, 3200.0);
        let at = d.range(0.1, 0.6);
        let click = bone(d, f, 0.025);
        l.add(&click, at, d.range(0.2, 0.4));
    }
    let mut c = creak(d, 0.4, 60.0, 25.0, &[(600.0, 12.0), (1400.0, 12.0)]);
    shape(&mut c, |t| bump(t, 0.0, 0.15, 0.4));
    l.add(&c, 0.0, 0.25);
    l.buf
}

pub(super) fn notice_ghoul(d: &mut Dice) -> Vec<f32> {
    let seconds = 0.95;
    let env = |t: f32| {
        if t < 0.06 {
            t / 0.06
        } else if t < 0.45 {
            1.0
        } else {
            (-(t - 0.45) / 0.15).exp()
        }
    };
    let mut l = Layers::new();
    // The hiss, rasping as it moves.
    let centre = wander(d, seconds, 0.12);
    let raw = noise(d, samples(seconds));
    let lo = d.vary(2800.0, 0.1);
    let mut hiss = sweep(
        &raw,
        Shape::BandPass,
        |t| lo + 700.0 * (1.0 + centre[samples(t).min(centre.len() - 1)]),
        |_| 2.5,
    );
    let texture = wander(d, seconds, 0.03);
    for (i, x) in hiss.iter_mut().enumerate() {
        *x *= env(time(i)) * (0.75 + 0.25 * texture[i]);
    }
    l.add(&hiss, 0.0, 0.8);
    // A rasp deeper in the throat: noise pulsed at a low rate.
    let pulse = d.range(32.0, 42.0);
    let raw = noise(d, samples(seconds));
    let mut rasp = filter(&raw, Shape::BandPass, d.vary(900.0, 0.1), 4.0);
    let upper = filter(&raw, Shape::BandPass, d.vary(1700.0, 0.1), 5.0);
    for (i, (x, u)) in rasp.iter_mut().zip(upper).enumerate() {
        let t = time(i);
        let beat = (0.5 + 0.5 * (std::f32::consts::TAU * pulse * t).sin()).powi(3);
        *x = (*x + u) * env(t) * beat;
    }
    l.add(&rasp, 0.0, 0.35);
    // Gurgling.
    for _ in 0..d.int(6, 12) {
        let b = bubble(
            d.range(180.0, 520.0),
            0.08,
            d.range(2.0, 6.0),
            d.range(0.015, 0.04),
        );
        let at = d.range(0.05, 0.75);
        l.add(&b, at, d.range(0.35, 0.6));
    }
    let mut murk = filter(&noise(d, samples(seconds)), Shape::LowPass, 350.0, 0.8);
    let swell = wander(d, seconds, 0.05);
    for (i, x) in murk.iter_mut().enumerate() {
        *x *= env(time(i)) * (0.5 + 0.5 * swell[i]).max(0.0);
    }
    l.add(&murk, 0.0, 0.4);
    l.buf
}

pub(super) fn notice_brute(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(240.0, 0.08);
    l.add(&metal(d, f, 0.7, 1.0, 0.003), 0.0, 0.9);
    let n = d.int(14, 24);
    let chain = jingle(d, n, 0.05, 0.6, 1.0);
    l.add(&chain, 0.0, 0.55);
    // A groan of strained iron: slow stick-slip through plate modes.
    let base = d.vary(150.0, 0.06);
    let res: Vec<(f32, f32)> = PLATE[..4].iter().map(|&r| (base * r, 25.0)).collect();
    let mut groan = creak(d, 1.3, 18.0, 12.0, &res);
    shape(&mut groan, |t| bump(t, 0.1, 0.5, 1.3));
    l.add(&groan, 0.0, 0.5);
    let sub = glide(1.4, 55.0, 48.0, 0.5, |t| bump(t, 0.0, 0.35, 1.3));
    l.add(&sub, 0.0, 0.2);
    l.buf
}

pub(super) fn notice_lord(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(150.0, 0.05);
    l.add(&bell(d, f, 2.6), 0.0, 1.0);
    // The clang of the strike, high over the toll.
    l.add(&metal(d, f * 3.1, 0.5, 0.9, 0.002), 0.0, 0.6);
    let drone = glide(2.8, 41.0, 41.0, 1.0, |t| bump(t, 0.0, 0.6, 2.8));
    let fifth = glide(2.8, 61.5, 61.5, 1.0, |t| bump(t, 0.0, 0.8, 2.8));
    l.add(&drone, 0.0, 0.15).add(&fifth, 0.0, 0.07);
    let n = d.int(10, 16);
    let chain = jingle(d, n, 0.2, 1.0, 1.0);
    l.add(&chain, 0.0, 0.25);
    let base = d.vary(120.0, 0.06);
    let res: Vec<(f32, f32)> = PLATE[..4].iter().map(|&r| (base * r, 25.0)).collect();
    let mut scrape = creak(d, 1.6, 14.0, 9.0, &res);
    shape(&mut scrape, |t| bump(t, 0.2, 0.8, 1.6));
    l.add(&scrape, 0.0, 0.2);
    l.buf
}

// ----- enemies drawing back to strike ----------------------------------------------

pub(super) fn tell_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(1000.0, 0.12);
    let snap = d.range(0.05, 0.07);
    for k in 0..d.int(2, 3) {
        let f = base * d.vary(1.0, 0.06);
        let click = bone(d, f, 0.03);
        l.add(&click, k as f32 * snap, 0.8);
    }
    let mut c = creak(
        d,
        0.42,
        40.0,
        80.0,
        &[(700.0, 10.0), (1600.0, 12.0), (2800.0, 12.0)],
    );
    shape(&mut c, |t| bump(t, 0.02, 0.25, 0.42));
    l.add(&c, 0.0, 0.5);
    let raw = noise(d, samples(0.45));
    let mut draw = sweep(
        &raw,
        Shape::BandPass,
        |t| 300.0 + 900.0 * (t / 0.45),
        |_| 1.2,
    );
    shape(&mut draw, |t| bump(t, 0.05, 0.3, 0.45));
    l.add(&draw, 0.0, 0.3);
    l.buf
}

pub(super) fn tell_ghoul(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let raw = noise(d, samples(0.32));
    let lo = d.vary(1500.0, 0.1);
    let mut hiss = sweep(&raw, Shape::BandPass, |t| lo + 2500.0 * (t / 0.32), |_| 2.0);
    shape(&mut hiss, |t| bump(t, 0.0, 0.22, 0.32));
    l.add(&hiss, 0.0, 0.8);
    for _ in 0..2 {
        let b = bubble(d.range(800.0, 1100.0), 0.04, 3.0, 0.01);
        let at = d.range(0.0, 0.1);
        l.add(&b, at, 0.3);
    }
    l.buf
}

pub(super) fn tell_heavy(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(260.0, 0.08);
    let res: Vec<(f32, f32)> = PLATE[..5].iter().map(|&r| (base * r, 20.0)).collect();
    let mut c = creak(d, 0.7, 25.0, 60.0, &res);
    shape(&mut c, |t| bump(t, 0.0, 0.4, 0.7));
    l.add(&c, 0.0, 0.6);
    let raw = noise(d, samples(0.75));
    let mut draw = sweep(
        &raw,
        Shape::BandPass,
        |t| 150.0 + 550.0 * (t / 0.75),
        |_| 1.0,
    );
    shape(&mut draw, |t| bump(t, 0.1, 0.55, 0.75));
    l.add(&draw, 0.0, 0.6);
    let n = d.int(4, 7);
    let chain = jingle(d, n, 0.0, 0.5, 1.0);
    l.add(&chain, 0.0, 0.25);
    l.buf
}

// ----- enemies dying ----------------------------------------------------------------

pub(super) fn death_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(260.0, 0.1);
    l.add(&knock(d, f, 0.1, 0.003, 2500.0), 0.05, 0.7);
    // The frame coming apart: dense at first, thinning as it settles.
    for _ in 0..d.int(14, 24) {
        let u: f32 = d.range(0.0, 1.0);
        let at = 0.05 + 0.9 * u.powf(1.7);
        let f = d.range(600.0, 2600.0);
        let t60 = d.range(0.025, 0.06);
        let click = bone(d, f, t60);
        l.add(&click, at, d.range(0.2, 0.8) * (1.0 - 0.5 * at));
    }
    // The pelvis or the ribcage hitting the floor.
    let at = d.range(0.3, 0.4);
    let f = d.vary(180.0, 0.1);
    l.add(&knock(d, f, 0.12, 0.004, 2000.0), at, 0.6);
    l.add(&thud(d, 110.0, 55.0, 0.06), at, 0.35);
    for _ in 0..d.int(3, 4) {
        let f = d.range(1800.0, 3000.0);
        let at = d.range(0.9, 1.1);
        let click = bone(d, f, 0.02);
        l.add(&click, at, 0.15);
    }
    l.buf
}

pub(super) fn death_ghoul(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let raw = noise(d, samples(1.0));
    let mut out = sweep(
        &raw,
        Shape::BandPass,
        |t| 350.0 + 850.0 * (-t / 0.4).exp(),
        |_| 3.0,
    );
    let wet = wander(d, 1.0, 0.02);
    for (i, x) in out.iter_mut().enumerate() {
        *x *= ad(time(i), 0.03, 0.35) * (0.6 + 0.4 * wet[i]);
    }
    l.add(&out, 0.0, 0.6);
    for _ in 0..d.int(8, 14) {
        let b = bubble(
            d.range(150.0, 450.0),
            0.1,
            d.range(1.0, 4.0),
            d.range(0.02, 0.05),
        );
        let at = d.range(0.0, 0.7);
        l.add(&b, at, d.range(0.25, 0.45));
    }
    let fall = d.vary(0.38, 0.15);
    l.add(&thud(d, 110.0, 48.0, 0.09), fall, 0.6);
    l.add(&crack(d, 0.008, 0.002, 500.0, 5000.0), fall, 0.4);
    let raw = noise(d, samples(0.2));
    let mut splat = sweep(
        &raw,
        Shape::BandPass,
        |t| 300.0 + 900.0 * (-t / 0.04).exp(),
        |_| 4.0,
    );
    shape(&mut splat, |t| ad(t, 0.003, 0.05));
    l.add(&splat, fall + 0.01, 0.3);
    l.buf
}

pub(super) fn death_brute(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    let mut gain = 1.0;
    for _ in 0..d.int(3, 4) {
        let f = d.range(300.0, 600.0);
        let t60 = d.range(0.4, 0.9);
        let plate = metal(d, f, t60, 1.1, 0.002);
        l.add(&plate, at, gain);
        at += d.range(0.07, 0.18);
        gain *= 0.72;
    }
    l.add(&thud(d, 95.0, 35.0, 0.2), 0.15, 0.6);
    let n = d.int(16, 26);
    let chain = jingle(d, n, 0.0, 0.9, 1.0);
    l.add(&chain, 0.0, 0.35);
    let rumble = breath(d, 1.4, 30.0, 180.0, |t| ad(t, 0.01, 0.35));
    l.add(&rumble, 0.1, 0.2);
    // The helmet rolling to a stop.
    let f = d.vary(380.0, 0.1);
    let mut wobble = metal(d, f, 0.5, 1.5, 0.002);
    let rate = d.range(6.0, 9.0);
    shape(&mut wobble, |t| {
        0.6 + 0.4 * (std::f32::consts::TAU * rate * t).sin()
    });
    let at = d.range(0.9, 1.3);
    l.add(&wobble, at, 0.25);
    l.buf
}

pub(super) fn death_lord(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(120.0, 0.05);
    l.add(&bell(d, f, 3.2), 0.0, 0.8);
    l.add(&metal(d, f * 3.6, 0.6, 0.9, 0.002), 0.0, 0.6);
    l.add(&thud(d, 85.0, 28.0, 0.4), 0.0, 0.55);
    let mut at = 0.1;
    for _ in 0..3 {
        let f = d.range(200.0, 360.0);
        let t60 = d.range(0.5, 0.9);
        let plate = metal(d, f, t60, 1.0, 0.002);
        l.add(&plate, at, 0.75);
        at += d.range(0.1, 0.25);
    }
    let rumble = breath(d, 3.0, 25.0, 140.0, |t| ad(t, 0.02, 0.9));
    l.add(&rumble, 0.0, 0.2);
    let raw = noise(d, samples(2.6));
    let mut leaving = sweep(
        &raw,
        Shape::BandPass,
        |t| 200.0 + 1800.0 * (-t / 0.8).exp(),
        |_| 2.0,
    );
    shape(&mut leaving, |t| bump(t, 0.0, 0.5, 2.6));
    l.add(&leaving, 0.2, 0.2);
    l.buf
}

// ----- the player ---------------------------------------------------------------------

pub(super) fn player_hurt(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.007, 0.0015, 400.0, 4500.0), 0.0, 0.8);
    l.add(&thud(d, 150.0, 58.0, 0.05), 0.0, 0.8);
    // The wind knocked out: a short, sharp breath.
    let gasp = breath(d, 0.3, 500.0, 3000.0, |t| ad(t, 0.008, 0.09));
    l.add(&gasp, 0.015, 0.6);
    // The thwack of the blow on leather and body.
    let thwack = breath(d, 0.06, 200.0, 1200.0, |t| ad(t, 0.001, 0.025));
    l.add(&thwack, 0.0, 0.6);
    let gear = breath(d, 0.08, 1000.0, 5000.0, |t| ad(t, 0.001, 0.02));
    l.add(&gear, 0.0, 0.2);
    l.buf
}

pub(super) fn player_death(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thud(d, 110.0, 40.0, 0.12), 0.0, 1.0);
    l.add(&crack(d, 0.008, 0.002, 500.0, 5000.0), 0.0, 0.5);
    // Falling to the floor.
    let fall = d.vary(0.45, 0.1);
    l.add(&thud(d, 90.0, 40.0, 0.09), fall, 0.7);
    let rustle = breath(d, 0.25, 600.0, 4000.0, |t| ad(t, 0.005, 0.05));
    l.add(&rustle, fall - 0.02, 0.45);
    let n = d.int(4, 7);
    let gear = jingle(d, n, fall, fall + 0.15, 1.0);
    l.add(&gear, 0.0, 0.35);
    // The last breath out.
    let raw = noise(d, samples(1.8));
    let mut last = sweep(
        &raw,
        Shape::LowPass,
        |t| 300.0 + 1500.0 * (-t / 0.5).exp(),
        |_| 0.7,
    );
    shape(&mut last, |t| bump(t, 0.0, 0.2, 1.6));
    l.add(&last, 0.6, 0.6);
    // A heart, slowing.
    let beats = [(1.0, 0.6), (1.75, 0.45), (2.65, 0.3)];
    for (at, gain) in beats {
        let at = d.vary(at, 0.03);
        l.add(&thud(d, 62.0, 40.0, 0.04), at, gain);
        l.add(&thud(d, 58.0, 38.0, 0.035), at + 0.16, gain * 0.6);
    }
    l.buf
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn the_lord_is_the_biggest_thing_in_the_dungeon() {
        assert!(mean(SoundId::DeathLord).seconds > mean(SoundId::DeathSkeleton).seconds);
        assert!(mean(SoundId::DeathLord).low > mean(SoundId::DeathSkeleton).low);
    }
}
