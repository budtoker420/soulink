//! The traits' own sounds (spec 4.6), each heard by the player alone: a
//! Barbarian's rage loosed, or too little of it to loose, and a Mage's
//! Powersurge taking a kill. The rage is blood and breath, heard from
//! inside the head, low and dry. The surge is the one bright thing among
//! them, and kept small: a Mage hears it kill after kill.

use std::f32::consts::TAU;

use crate::sound::dsp::*;

/// Seconds the rage's rush lasts, from the first beat until it is gone.
const RUSH: f32 = 0.7;
/// When the rush is at its fullest.
const RUSH_PEAK: f32 = 0.2;

/// One beat of the heart heard from inside: a round thud falling from `f0`
/// Hz and dying with time constant `tau`, with a soft pad of low noise on
/// its front.
fn heartbeat(d: &mut Dice, f0: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.05);
    let seconds = tau * 7.0 + 0.02;
    let mut l = Layers::new();
    l.add(
        &glide(seconds, f0, f0 * 0.6, tau * 1.5, |t| ad(t, 0.005, tau)),
        0.0,
        1.0,
    );
    let mut pad = band4(&brown(d, samples(seconds)), 60.0, 320.0);
    shape(&mut pad, |t| ad(t, 0.003, tau * 0.5));
    l.add(&pad, 0.0, 0.3);
    l.buf
}

/// The rage loosed: two quick heartbeats and the blood rushing up into the
/// ears behind them, a low tone surging under it, all gone in well under a
/// second.
pub(super) fn rage_loosed(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The heart kicks: lub, dub.
    l.add(&heartbeat(d, 95.0, 0.045), 0.0, 1.0);
    let dub = d.range(0.13, 0.16);
    l.add(&heartbeat(d, 80.0, 0.055), dub, 0.8);
    // The blood rushing: dark noise whose band climbs as it swells and
    // sinks again as it fades.
    let top = d.vary(650.0, 0.1);
    let raw = brown(d, samples(RUSH));
    let mut rush = sweep(
        &raw,
        Shape::BandPass,
        |t| 140.0 + (top - 140.0) * bump(t, 0.0, RUSH_PEAK, RUSH),
        |_| 0.8,
    );
    shape(&mut rush, |t| bump(t, 0.0, RUSH_PEAK, RUSH));
    l.add(&rush, 0.02, 0.75);
    // The surge: a low tone rising under the rush, two voices a hair
    // apart so it throbs.
    let (lo, hi) = (d.vary(55.0, 0.05), d.vary(105.0, 0.05));
    let beat = d.range(1.01, 1.02);
    for (k, f) in [1.0, beat].into_iter().enumerate() {
        let tone = glide(RUSH, lo * f, hi * f, 0.12, |t| {
            bump(t, 0.0, RUSH_PEAK * 0.8, RUSH)
        });
        l.add(&tone, 0.01, if k == 0 { 0.45 } else { 0.3 });
    }
    lowpass4(&l.buf, 1400.0)
}

/// Too little rage to loose: one muffled beat and a short breath out
/// through the nose, a small dull refusal.
pub(super) fn rage_short(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // Pitched high enough for a small speaker to carry it.
    l.add(&heartbeat(d, 120.0, 0.04), 0.0, 1.0);
    let mut breath = band4(&pink(d, samples(0.16)), 200.0, 700.0);
    shape(&mut breath, |t| bump(t, 0.0, 0.03, 0.16));
    l.add(&breath, d.range(0.01, 0.02), 0.4);
    lowpass4(&l.buf, 1000.0)
}

/// The partials of the surge's shimmer against its lowest: an open, bright
/// chord, a little off true as struck glass is.
const SHIMMER: [f32; 4] = [1.0, 1.5, 2.02, 2.99];

/// Seconds the shimmer lasts.
const SHIMMER_LENGTH: f32 = 0.42;

/// A surge taken: a brief bright shimmer, partials of an open chord
/// coming in one after another from the bottom up, each a pair of sines a
/// few hertz apart so it glitters, over a breath of air.
pub(super) fn surge(d: &mut Dice) -> Vec<f32> {
    let f = d.vary(880.0, 0.03);
    let n = samples(SHIMMER_LENGTH);
    let mut glitter = vec![0.0; n];
    let mut at = 0.0;
    for (k, &r) in SHIMMER.iter().enumerate() {
        let freq = f * r * d.vary(1.0, 0.004);
        let beat = d.range(5.0, 9.0);
        let tau = d.range(0.07, 0.09) * (1.0 - 0.12 * k as f32);
        let loud = 0.8f32.powi(k as i32) * d.vary(1.0, 0.08);
        for (i, g) in glitter.iter_mut().enumerate() {
            let t = time(i);
            let u = t - at;
            if u <= 0.0 {
                continue;
            }
            let pair = (TAU * freq * t).sin() + 0.7 * (TAU * (freq + beat) * t).sin();
            *g += loud * ad(u, 0.008, tau) * pair;
        }
        at += d.range(0.018, 0.028);
    }
    let mut l = Layers::new();
    l.add(&glitter, 0.0, 1.0);
    // A breath of air rising with it, soft.
    let mut air = band4(&pink(d, n), 1200.0, 3500.0);
    shape(&mut air, |t| bump(t, 0.0, 0.05, 0.25));
    l.add(&air, 0.0, 0.12);
    lowpass4(&l.buf, 4500.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::{analysis::measure, dsp::samples};

    #[test]
    fn the_rage_loosed_is_a_short_low_surge() {
        let m = mean(SoundId::RageLoosed);
        assert!((0.4..=1.0).contains(&m.seconds), "{m:?}");
        // Blood, not steel: low, warm, nothing hissing.
        assert!(m.centroid < 450.0, "{m:?}");
        assert!(m.low > 0.5 && m.high < 0.01, "{m:?}");
        // It swells after the first beat rather than dying from it.
        for v in 0..SoundId::RageLoosed.variants() {
            let s = SoundId::RageLoosed.render(v);
            let rms = |a: f32, b: f32| measure(&s[samples(a)..samples(b)]).rms;
            assert!(rms(0.15, 0.3) > 0.5 * rms(0.0, 0.1), "variant {v}");
        }
    }

    #[test]
    fn too_little_rage_is_a_small_dull_refusal() {
        let m = mean(SoundId::RageShort);
        let loosed = mean(SoundId::RageLoosed);
        assert!(m.seconds < 0.4 && m.seconds < loosed.seconds, "{m:?}");
        // Dull, but not so low a small speaker loses it.
        assert!((100.0..400.0).contains(&m.centroid), "{m:?}");
        assert!(m.high < 0.005, "{m:?}");
    }

    #[test]
    fn a_surge_is_a_brief_bright_shimmer() {
        let m = mean(SoundId::Surge);
        assert!(m.seconds < 0.6, "{m:?}");
        // The brightest of the traits' sounds by far, yet nothing hisses.
        assert!(
            m.centroid > 3.0 * mean(SoundId::RageLoosed).centroid,
            "{m:?}"
        );
        assert!((800.0..2500.0).contains(&m.centroid), "{m:?}");
        assert!(m.low < 0.05, "{m:?}");
    }
}
