//! The player's reward: going up a level. Struck bronze, not a jingle: a
//! low bell rung once with a soft mallet, and over it the bell's upper
//! partials swelling in one after another, each higher than the last, so
//! the sound rises and opens without playing a tune. Dark like everything
//! else: nothing reaches past a few kHz.

use std::f32::consts::TAU;

use crate::sound::dsp::*;

/// The bell's partials against its strike note: ratio, seconds to -60 dB
/// and loudness. The hum an octave under rings longest; a major third
/// where most bells have a minor one makes it glad rather than mournful;
/// the fifth and the nominal an octave up; then fainter, shorter ones
/// over them, a little off the harmonic series, as bronze is.
const BELL: [(f32, f32, f32); 9] = [
    (0.5, 3.2, 0.55),
    (1.0, 2.4, 1.0),
    (1.26, 1.7, 0.4),
    (1.5, 1.5, 0.3),
    (2.0, 1.4, 0.6),
    (2.52, 0.9, 0.3),
    (3.01, 0.7, 0.2),
    (4.07, 0.5, 0.12),
    (5.2, 0.35, 0.07),
];

/// The partials that swell in after the strike, against the strike note,
/// in the order they come: up through the bell's own chord.
const BLOOM: [f32; 8] = [1.0, 1.5, 2.0, 2.52, 3.0, 4.0, 5.04, 6.0];

/// The bell's strike note, in Hz: a G. What rings with it is tuned to it.
pub(super) const STRIKE: f32 = 196.0;

/// Seconds the whole sound lasts: it is let go after [`HOLD`] and gone by
/// this.
const LENGTH: f32 = 2.9;
const HOLD: f32 = 1.5;

/// A soft mallet: a rounded pulse `width` seconds wide with a little grain
/// in it, cut above `bright` Hz.
pub(super) fn mallet(d: &mut Dice, width: f32, bright: f32) -> Vec<f32> {
    let n = samples(width).max(3);
    let mut raw: Vec<f32> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (TAU * i as f32 / (n - 1) as f32).cos();
            w * (1.0 + 0.15 * d.white())
        })
        .collect();
    raw.resize(n + samples(0.004), 0.0);
    lowpass4(&raw, bright)
}

/// One partial swelling in: a pair of sines a few hertz apart, so it
/// shimmers, rising smoothly from `start` over `rise` seconds and then
/// dying away with time constant `tau`, `length` seconds of it.
pub(super) fn swell(
    length: f32,
    freq: f32,
    beat: f32,
    start: f32,
    rise: f32,
    tau: f32,
) -> Vec<f32> {
    (0..samples(length))
        .map(|i| {
            let t = time(i);
            let u = t - start;
            let env = if u <= 0.0 {
                0.0
            } else if u < rise {
                let x = u / rise;
                x * x * (3.0 - 2.0 * x)
            } else {
                (-(u - rise) / tau).exp()
            };
            let pair = (TAU * freq * t).sin() + 0.6 * (TAU * (freq + beat) * t).sin();
            env * pair
        })
        .collect()
}

/// Going up a level.
pub(super) fn level_up(d: &mut Dice) -> Vec<f32> {
    // Hardly off its note: a rare find may ring with it (see `handling`).
    let f = d.vary(STRIKE, 0.003);
    let mut l = Layers::new();

    // The bell, struck once. Every partial is doubled a hair sharp, the
    // slow beating of real bronze.
    let width = d.range(0.0007, 0.001);
    let hit = mallet(d, width, 3200.0);
    let mut partials = Vec::with_capacity(2 * BELL.len());
    for &(r, t60, a) in &BELL {
        let pf = f * r * d.vary(1.0, 0.004);
        let (t, a) = (t60 * d.vary(1.0, 0.1), a * d.vary(1.0, 0.12));
        partials.push((pf, t, a));
        partials.push((pf * d.range(1.002, 1.005), t * 0.9, a * 0.45));
    }
    l.add(&modal(&hit, &partials, LENGTH), 0.0, 0.9);

    // The weight of it: a great drum under the strike.
    let push = glide(0.7, d.vary(125.0, 0.05), 49.0, 0.05, |t| ad(t, 0.004, 0.13));
    l.add(&push, 0.0, 0.4);

    // The bloom: the upper partials swelling in one after another, rising,
    // slow enough to be felt and driven until they are as thick as horns.
    let mut bloom = vec![0.0; samples(LENGTH)];
    let mut at = d.range(0.08, 0.12);
    for (k, &r) in BLOOM.iter().enumerate() {
        let loud = 0.84f32.powi(k as i32) * d.vary(1.0, 0.08);
        let part = swell(
            LENGTH,
            f * r * d.vary(1.0, 0.002),
            d.range(1.5, 3.5),
            at,
            d.range(0.3, 0.38),
            d.range(0.8, 1.0),
        );
        for (b, p) in bloom.iter_mut().zip(part) {
            *b += loud * p;
        }
        at += d.range(0.1, 0.13);
    }
    drive(&mut bloom, 1.6);
    l.add(&bloom, 0.0, 0.9);

    // Let go after a moment, so it is a reward and not a toll.
    let mut out = lowpass4(&l.buf, 3500.0);
    shape(&mut out, |t| {
        if t <= HOLD {
            1.0
        } else {
            let x = ((t - HOLD) / (LENGTH - HOLD)).min(1.0);
            0.5 + 0.5 * (std::f32::consts::PI * x).cos()
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::{analysis::measure, dsp::samples};

    #[test]
    fn a_new_level_is_a_low_bell_that_takes_its_time() {
        let m = mean(SoundId::LevelUp);
        assert!((2.2..=3.0).contains(&m.seconds), "{m:?}");
        // Bronze, not a chime: low and warm, and nothing hisses.
        assert!((200.0..900.0).contains(&m.centroid), "{m:?}");
        assert!(m.low > 0.1 && m.high < 0.05, "{m:?}");
    }

    #[test]
    fn a_new_level_opens_upward_after_the_strike() {
        for v in 0..SoundId::LevelUp.variants() {
            let s = SoundId::LevelUp.render(v);
            let strike = measure(&s[..samples(0.1)]).centroid;
            let bloom = measure(&s[samples(0.7)..samples(1.2)]).centroid;
            assert!(bloom > strike * 1.15, "variant {v}: {strike} then {bloom}");
            // It swells, and is as big at its height as when it was struck.
            let part = |a: f32, b: f32| measure(&s[samples(a)..samples(b)]).rms;
            let (dip, height) = (part(0.1, 0.25), part(0.4, 0.8));
            assert!(height > dip, "variant {v}: {dip} then {height}");
        }
    }
}
