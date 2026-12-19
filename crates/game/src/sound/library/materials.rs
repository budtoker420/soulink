//! What things are made of: the shared building blocks the recipes are
//! layered from. Struck bone, wood, metal and iron are banks of decaying
//! modes; air is swept noise; friction is stick-slip pulses.

use crate::sound::dsp::*;

/// Ratios of a free bar's first modes: bone, a shaft, a small stick.
pub(super) const BAR: [f32; 4] = [1.0, 2.756, 5.404, 8.933];
/// Ratios of a thick plate's modes: armour, a shield, iron. The upper ones
/// are faint and short, the ting on top of a clang.
pub(super) const PLATE: [f32; 17] = [
    1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.50, 4.15, 4.56, 5.20, 5.85, 6.48, 7.25, 8.13, 9.07,
    10.2,
];
/// Ratios of a heavy bell's partials, hum first: the lord's iron.
pub(super) const BELL: [f32; 10] = [
    0.5, 1.0, 1.183, 1.506, 2.0, 2.514, 2.662, 3.011, 4.166, 5.433,
];
/// Ratios of a wooden board's modes: a chest, a bow's limb.
pub(super) const WOOD: [f32; 4] = [1.0, 2.32, 4.25, 6.63];

/// A small piece of bone struck: dry, bright, gone in tens of milliseconds.
pub(super) fn bone(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = BAR
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.03),
                t60 * 0.65f32.powf(k) * d.vary(1.0, 0.2),
                0.55f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = strike(d, 0.0009, 8000.0);
    modal(&hit, &partials, t60 * 1.4 + 0.01)
}

/// A hollow knock: a skull, a ribcage, a wooden lid.
pub(super) fn knock(d: &mut Dice, freq: f32, t60: f32, width: f32, bright: f32) -> Vec<f32> {
    let partials: Vec<Partial> = WOOD
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.04),
                t60 * 0.6f32.powf(k) * d.vary(1.0, 0.2),
                0.6f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = strike(d, width, bright);
    modal(&hit, &partials, t60 * 1.4 + 0.02)
}

/// Struck metal: a plate's inharmonic modes, each doubled with a slight
/// detune so it shimmers and beats. `damp` above 1 dulls the top.
pub(super) fn metal(d: &mut Dice, freq: f32, t60: f32, damp: f32, width: f32) -> Vec<f32> {
    let mut partials = Vec::new();
    for &r in &PLATE {
        let f = freq * r * d.vary(1.0, 0.025);
        let t = t60 * r.powf(-0.6 * damp) * d.vary(1.0, 0.25);
        let a = r.powf(-0.7 * damp) * d.range(0.45, 1.0);
        partials.push((f, t, a));
        partials.push((f * d.range(1.002, 1.006), t * 0.9, a * 0.6));
    }
    let hit = strike(d, width, 10_000.0);
    modal(&hit, &partials, t60 * 1.3 + 0.02)
}

/// A bell-like strike of heavy iron: long, low, with a hum under it.
pub(super) fn bell(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let amps = [0.7, 0.8, 0.6, 0.35, 0.55, 0.25, 0.2, 0.18, 0.12, 0.08];
    let mut partials = Vec::new();
    for (i, &r) in BELL.iter().enumerate() {
        let f = freq * r * d.vary(1.0, 0.01);
        let t = t60 * (1.0 - 0.09 * i as f32).max(0.12) * d.vary(1.0, 0.1);
        partials.push((f, t, amps[i]));
        partials.push((f * d.range(1.001, 1.004), t, amps[i] * 0.5));
    }
    let hit = strike(d, 0.003, 4000.0);
    modal(&hit, &partials, t60 + 0.1)
}

/// Air moved fast: noise through a band-pass that rises and falls with the
/// speed of what moves it, peaking at `peak` seconds.
pub(super) fn whoosh(
    d: &mut Dice,
    seconds: f32,
    peak: f32,
    end: f32,
    lo: f32,
    hi: f32,
    q: f32,
) -> Vec<f32> {
    let raw = noise(d, samples(seconds));
    let speed = |t: f32| bump(t, 0.0, peak, end);
    let mut out = sweep(&raw, Shape::BandPass, |t| lo + (hi - lo) * speed(t), |_| q);
    shape(&mut out, |t| speed(t).powf(1.6));
    out
}

/// A low thud: a sine falling in pitch, saturated for weight.
pub(super) fn thud(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.06);
    let f1 = d.vary(f1, 0.05);
    let mut out = glide(tau * 4.0 + 0.05, f0, f1, tau * 0.6, |t| ad(t, 0.0025, tau));
    saturate(&mut out, 2.0);
    out
}

/// Crackle: sparse clicks at `density(t)` per second, through a band.
pub(super) fn grit(
    d: &mut Dice,
    seconds: f32,
    density: impl Fn(f32) -> f32,
    lo: f32,
    hi: f32,
) -> Vec<f32> {
    let raw: Vec<f32> = (0..samples(seconds))
        .map(|i| {
            if d.chance(density(time(i)) / SR) {
                d.range(0.3, 1.0) * if d.chance(0.5) { 1.0 } else { -1.0 }
            } else {
                0.0
            }
        })
        .collect();
    band(&raw, lo, hi)
}

/// Stick-slip friction: a creak or a groan. Pulses at a rate gliding from
/// `rate0` to `rate1` per second, ringing the given resonances.
pub(super) fn creak(
    d: &mut Dice,
    seconds: f32,
    rate0: f32,
    rate1: f32,
    resonances: &[(f32, f32)],
) -> Vec<f32> {
    let n = samples(seconds);
    let mut phase = 0.0f32;
    let jitter = wander(d, seconds, 0.02);
    let mut pulses = vec![0.0; n];
    for (i, p) in pulses.iter_mut().enumerate() {
        let t = time(i) / seconds;
        let rate = rate0 + (rate1 - rate0) * t;
        phase += rate * (1.0 + 0.25 * jitter[i]) / SR;
        if phase >= 1.0 {
            phase -= 1.0;
            *p = d.range(0.5, 1.0);
        }
    }
    let mut out = vec![0.0; n];
    for &(f, q) in resonances {
        let rung = filter(&pulses, Shape::BandPass, d.vary(f, 0.04), q);
        for (o, x) in out.iter_mut().zip(rung) {
            *o += x;
        }
    }
    out
}

/// Small metal bits shaken: mail, chain, buckles. `count` tiny strikes
/// spread between `from` and `to` seconds.
pub(super) fn jingle(d: &mut Dice, count: u32, from: f32, to: f32, gain: f32) -> Vec<f32> {
    let mut l = Layers::new();
    for _ in 0..count {
        let f = d.range(2400.0, 6200.0);
        let partials = [
            (f, d.range(0.03, 0.08), 1.0),
            (f * d.range(1.4, 2.2), d.range(0.02, 0.05), 0.5),
        ];
        let hit = strike(d, 0.0004, 12_000.0);
        let grain = modal(&hit, &partials, 0.1);
        let at = d.range(from, to);
        l.add(&grain, at, gain * d.range(0.3, 1.0));
    }
    l.buf
}

/// Breath: noise in a band, with a little movement in it. No voice.
pub(super) fn breath(
    d: &mut Dice,
    seconds: f32,
    lo: f32,
    hi: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let raw = band(&noise(d, samples(seconds)), lo, hi);
    let drift = wander(d, seconds, 0.04);
    raw.iter()
        .enumerate()
        .map(|(i, x)| x * env(time(i)) * (0.8 + 0.2 * drift[i]))
        .collect()
}
