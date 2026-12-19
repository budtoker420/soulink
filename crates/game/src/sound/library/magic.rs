//! Spells: gathering, letting go, bursting, and failing.

use super::materials::*;
use crate::sound::dsp::*;

/// Seconds a cast takes to gather before it is let go.
const GATHER: f32 = 0.3;

pub(super) fn cast(d: &mut Dice) -> Vec<f32> {
    let seconds = GATHER + 0.14;
    let swell = |t: f32| {
        if t < GATHER {
            (t / GATHER).powi(2)
        } else {
            (-(t - GATHER) / 0.04).exp()
        }
    };
    let mut l = Layers::new();
    let raw = noise(d, samples(seconds));
    let mut rush = sweep(
        &raw,
        Shape::BandPass,
        |t| (300.0 * (1.0 + 8.0 * (t / GATHER).powi(2))).min(4000.0),
        |_| 3.0,
    );
    shape(&mut rush, swell);
    l.add(&rush, 0.0, 0.6);
    let (lo, hi) = (d.vary(180.0, 0.08), d.vary(520.0, 0.08));
    let ratio = d.range(1.99, 2.02);
    let tone = fm(
        seconds,
        |t| lo + (hi - lo) * (t / GATHER).min(1.0),
        ratio,
        |t| 0.5 + 3.0 * (t / GATHER).min(1.0),
        swell,
    );
    l.add(&tone, 0.0, 0.5);
    // Sparks gathering faster as the spell builds.
    for _ in 0..d.int(22, 34) {
        let u: f32 = d.range(0.0, 1.0);
        let at = GATHER * u.sqrt();
        let f = d.range(2500.0, 7000.0);
        let spark = glide(0.02, f, f * 1.05, 0.01, |t| ad(t, 0.001, 0.004));
        l.add(&spark, at, 0.25 * (0.3 + 0.7 * u));
    }
    let hum = glide(seconds, 55.0, 80.0, 0.2, swell);
    l.add(&hum, 0.0, 0.2);
    l.buf
}

pub(super) fn bolt_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let top = d.vary(900.0, 0.1);
    let zap = fm(
        0.35,
        |t| 250.0 + (top - 250.0) * (-t / 0.06).exp(),
        1.41,
        |t| 0.5 + 5.5 * (-t / 0.05).exp(),
        |t| ad(t, 0.002, 0.08),
    );
    l.add(&zap, 0.0, 0.7);
    let raw = noise(d, samples(0.25));
    let mut rush = sweep(
        &raw,
        Shape::BandPass,
        |t| 800.0 + 2200.0 * (-t / 0.06).exp(),
        |_| 1.5,
    );
    shape(&mut rush, |t| bump(t, 0.0, 0.03, 0.25));
    l.add(&rush, 0.0, 0.5);
    l.add(&thud(d, 90.0, 50.0, 0.05), 0.0, 0.4);
    l.buf
}

pub(super) fn bolt_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.012, 0.002, 1200.0, 12_000.0), 0.0, 0.8);
    let top = d.vary(700.0, 0.1);
    let ratio = d.range(1.7, 1.76);
    let zap = fm(
        0.5,
        |t| 110.0 + (top - 110.0) * (-t / 0.08).exp(),
        ratio,
        |t| 0.3 + 8.7 * (-t / 0.12).exp(),
        |t| ad(t, 0.001, 0.12),
    );
    l.add(&zap, 0.0, 0.75);
    l.add(&thud(d, 120.0, 42.0, 0.18), 0.0, 0.6);
    let raw = noise(d, samples(1.0));
    let mut roar = sweep(
        &raw,
        Shape::LowPass,
        |t| 350.0 + 7000.0 * (-t / 0.12).exp(),
        |_| 0.8,
    );
    shape(&mut roar, |t| ad(t, 0.002, 0.22));
    l.add(&roar, 0.0, 0.7);
    let mut embers = grit(d, 1.0, |t| 20.0 + 300.0 * (-t / 0.3).exp(), 2500.0, 9000.0);
    shape(&mut embers, |t| (-t / 0.35).exp());
    l.add(&embers, 0.02, 0.4);
    l.buf
}

pub(super) fn fizzle(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let choke = fm(
        0.12,
        |t| 300.0 + 1200.0 * t,
        2.0,
        |_| 2.0,
        |t| ad(t, 0.003, 0.03),
    );
    l.add(&choke, 0.0, 0.4);
    let bursts = d.int(5, 8);
    for k in 0..bursts {
        let len = d.range(0.008, 0.02);
        let f = d.range(1500.0, 4000.0);
        let mut spit = filter(&noise(d, samples(len)), Shape::BandPass, f, 3.0);
        shape(&mut spit, |t| ad(t, 0.001, len * 0.3));
        let at = d.range(0.02, 0.3);
        l.add(&spit, at, 0.6 * (1.0 - 0.08 * k as f32));
    }
    let puff = breath(d, 0.3, 100.0, 900.0, |t| ad(t, 0.005, 0.07));
    l.add(&puff, 0.0, 0.4);
    l.buf
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn a_burst_is_bigger_than_the_bolt_leaving() {
        assert!(mean(SoundId::BoltBurst).seconds > mean(SoundId::BoltRelease).seconds);
        assert!(mean(SoundId::BoltBurst).low > mean(SoundId::Fizzle).low);
    }
}
