//! Things in the world: potions, chests, the floor underfoot, doors.

use super::materials::*;
use crate::sound::dsp::*;

pub(super) fn drink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.004, 0.0008, 800.0, 6000.0), 0.0, 0.5);
    let f = d.vary(650.0, 0.1);
    let pop = modal(
        &strike(d, 0.001, 5000.0),
        &[(f, 0.03, 1.0), (f * 2.3, 0.02, 0.4)],
        0.05,
    );
    l.add(&pop, 0.0, 0.7);
    let f = d.vary(2100.0, 0.08);
    let glass = modal(
        &strike(d, 0.0006, 9000.0),
        &[(f, 0.35, 1.0), (f * 2.43, 0.25, 0.5), (f * 4.1, 0.18, 0.3)],
        0.4,
    );
    l.add(&glass, 0.0, 0.25);
    let mut at = d.range(0.2, 0.24);
    for _ in 0..3 {
        l.add(&thud(d, 210.0, 120.0, 0.035), at, 0.4);
        let b = bubble(d.range(400.0, 560.0), 0.08, 4.0, 0.025);
        l.add(&b, at + 0.01, 0.35);
        let swallow = breath(d, 0.08, 100.0, 500.0, |t| ad(t, 0.005, 0.02));
        l.add(&swallow, at, 0.2);
        at += d.range(0.22, 0.27);
    }
    let after = breath(d, 0.3, 400.0, 2000.0, |t| bump(t, 0.0, 0.05, 0.3));
    l.add(&after, at + 0.05, 0.15);
    l.buf
}

pub(super) fn chest_open(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(2400.0, 0.08);
    let latch = modal(
        &strike(d, 0.0005, 12_000.0),
        &[(f, 0.04, 1.0), (f * 2.1, 0.03, 0.6), (f * 3.7, 0.02, 0.3)],
        0.06,
    );
    l.add(&latch, 0.0, 0.7);
    l.add(&crack(d, 0.005, 0.001, 2000.0, 10_000.0), 0.0, 0.4);
    let (from, to) = (d.range(22.0, 30.0), d.range(60.0, 80.0));
    let res = [(380.0, 12.0), (820.0, 12.0), (1650.0, 14.0)];
    let mut hinge = creak(d, 0.45, from, to, &res);
    shape(&mut hinge, |t| bump(t, 0.0, 0.2, 0.45));
    l.add(&hinge, 0.06, 0.8);
    let at = d.vary(0.5, 0.06);
    let f = d.vary(140.0, 0.1);
    l.add(&knock(d, f, 0.14, 0.004, 1500.0), at, 0.6);
    l.add(&thud(d, 110.0, 55.0, 0.07), at, 0.25);
    l.buf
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

/// One step on stone: heel, scuff, grit, toe.
pub(super) fn step(d: &mut Dice, weight: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(
        &thud(d, 95.0 * weight.recip().sqrt(), 55.0, 0.025),
        0.0,
        0.35 * weight,
    );
    let scuff = breath(d, 0.06, 200.0, 2500.0, |t| ad(t, 0.002, 0.018));
    l.add(&scuff, 0.0, 0.8);
    let g = grit(d, 0.08, |t| 600.0 * (-t / 0.02).exp(), 3000.0, 9000.0);
    l.add(&g, 0.005, 0.35);
    let toe = breath(d, 0.04, 200.0, 2200.0, |t| ad(t, 0.001, 0.012));
    let at = d.range(0.03, 0.05);
    l.add(&toe, at, 0.45);
    l.buf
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
    let rustle = breath(d, 0.7, 500.0, 3000.0, |t| bump(t, 0.0, 0.3, 0.7));
    l.add(&rustle, 0.0, 0.15);
    l.buf
}

pub(super) fn secret_door(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.0015, 800.0, 8000.0), 0.0, 0.5);
    let f = d.vary(420.0, 0.1);
    l.add(&knock(d, f, 0.05, 0.002, 4000.0), 0.0, 0.5);
    l.add(&thud(d, 100.0, 50.0, 0.06), 0.0, 0.7);
    let raw = noise(d, samples(1.6));
    let low = filter(&raw, Shape::LowPass, 300.0, 0.7);
    let mid = band(&raw, 300.0, 2000.0);
    let judder = wander(d, 1.6, 0.03);
    let grind: Vec<f32> = low
        .iter()
        .zip(&mid)
        .enumerate()
        .map(|(i, (a, b))| {
            (a + b) * bump(time(i), 0.08, 0.5, 1.5) * (0.5 + 0.5 * judder[i]).max(0.0)
        })
        .collect();
    l.add(&grind, 0.0, 0.7);
    let g = grit(d, 1.6, |t| 150.0 * bump(t, 0.1, 0.5, 1.5), 2000.0, 8000.0);
    l.add(&g, 0.0, 0.6);
    let rumble = glide(1.6, 42.0, 42.0, 1.0, |t| bump(t, 0.05, 0.6, 1.6));
    l.add(&rumble, 0.0, 0.2);
    let end = d.vary(1.5, 0.04);
    l.add(&thud(d, 90.0, 45.0, 0.09), end, 0.7);
    let f = d.vary(380.0, 0.1);
    l.add(&knock(d, f, 0.06, 0.003, 3000.0), end, 0.4);
    l.buf
}

pub(super) fn deny(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(160.0, 0.08);
    l.add(&knock(d, f, 0.06, 0.004, 1200.0), 0.0, 1.0);
    let dull = breath(d, 0.05, 40.0, 400.0, |t| ad(t, 0.001, 0.02));
    l.add(&dull, 0.0, 0.4);
    l.buf
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn a_footstep_is_short_and_low() {
        let step = mean(SoundId::Footstep);
        assert!(step.seconds < 0.3, "{}", step.seconds);
        assert!(step.high < step.low + step.mid);
    }
}
