//! What a mourner sounds like: a woman's voice worn through with weeping.
//!
//! Everything she does is a kind of crying. It is thin, high for down there
//! and full of breath, it shakes, and it breaks: a wail that ran smooth
//! would be a siren, or the wind. A second voice goes along under the big
//! ones, a little off from the first and never the same distance off, so
//! that there seem to be more of her than there are.

use super::{creatures::*, hurts::pain};
use crate::sound::dsp::*;

/// Her throat: narrow and open, hoarse only where she forces it.
fn throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(740.0, 0.05), 120.0, 1.0),
            (d.vary(1260.0, 0.05), 150.0, 0.75),
            (d.vary(2750.0, 0.04), 230.0, 0.4),
            (d.vary(3700.0, 0.04), 320.0, 0.2),
        ],
        open: d.range(0.52, 0.62),
        breath: d.range(0.3, 0.42),
        rough: d.range(0.2, 0.32),
        jitter: 0.022,
        band: (190.0, 4900.0),
    }
}

/// A sob from `at`, about `hz` and `long` seconds: the voice jerked up out
/// of her by the breath, and let fall. Added to `keys`, which it follows.
fn sob(keys: &mut Vec<Key>, at: f32, hz: f32, long: f32, loud: f32) {
    keys.push(key(at, 0.92 * hz, 0.05, 0.3, 0.8));
    keys.push(key(at + 0.16 * long, 1.16 * hz, loud, 0.85, 1.0));
    keys.push(key(at + 0.5 * long, 0.98 * hz, 0.6 * loud, 0.8, 0.9));
    keys.push(key(at + long, 0.8 * hz, 0.02, 0.35, 0.75));
}

/// A mourner's sobbing caught short as she looks up.
pub(super) fn notice_mourner(d: &mut Dice) -> Vec<f32> {
    let throat = throat(d);
    let hz = d.vary(255.0, 0.07);
    let mut keys = vec![key(0.0, hz, 0.0, 0.2, 0.8)];
    sob(&mut keys, 0.02, 1.06 * hz, 0.15, 0.6);
    let at = 0.2 + d.range(0.0, 0.03);
    // The breath snatched in, and then a thin note of finding out who it is.
    keys.push(key(at + 0.1, 1.1 * hz, 0.5, 0.05, 0.85));
    keys.push(key(at + 0.17, 1.15 * hz, 0.08, 0.2, 0.9));
    keys.push(key(at + 0.26, 1.3 * hz, 0.85, 0.85, 1.0));
    keys.push(key(at + 0.46, 1.62 * hz, 1.0, 0.95, 1.15));
    keys.push(key(at + 0.62, 1.48 * hz, 0.55, 0.75, 1.0));
    keys.push(key(at + 0.78, 1.2 * hz, 0.0, 0.3, 0.85));
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    thick(l, 1.7, 5600.0)
}

/// A mourner drawing her arm back: a gasp through her teeth that turns to a
/// cry, over as the nails come down.
pub(super) fn tell_mourner(d: &mut Dice) -> Vec<f32> {
    let throat = tight(throat(d));
    let hz = d.vary(300.0, 0.08);
    let keys = [
        key(0.0, hz, 0.0, 0.1, 0.85),
        key(0.07, 1.02 * hz, 0.5, 0.15, 0.9),
        key(0.17, 1.12 * hz, 0.6, 0.75, 1.0),
        key(0.34, 1.75 * hz, 1.0, 1.0, 1.25),
        key(0.41, 1.6 * hz, 0.6, 0.85, 1.15),
        key(0.47, 1.3 * hz, 0.0, 0.5, 1.0),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    thick(l, 2.0, 5800.0)
}

/// A mourner's last breath let go: one long falling note with nothing left
/// to hold it up, and her clothes coming down after it with hardly anything
/// in them.
pub(super) fn death_mourner(d: &mut Dice) -> Vec<f32> {
    let throat = throat(d);
    let hz = d.vary(330.0, 0.06);
    let keys = [
        key(0.0, 1.1 * hz, 0.0, 0.7, 1.0),
        key(0.05, 1.45 * hz, 1.0, 1.0, 1.25),
        key(0.2, 1.3 * hz, 0.9, 1.0, 1.15),
        key(0.33, 1.02 * hz, 0.3, 0.7, 1.0),
        key(0.45, 1.05 * hz, 0.75, 0.75, 1.0),
        key(0.8, 0.78 * hz, 0.5, 0.5, 0.9),
        key(1.15, 0.6 * hz, 0.28, 0.12, 0.8),
        key(1.5, 0.55 * hz, 0.0, 0.0, 0.75),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    let folds = rustle(d, 0.75, 220.0, 1900.0, |t| {
        bump(t, 0.0, 0.16, 0.4) + 0.7 * bump(t, 0.25, 0.42, 0.75)
    });
    l.add(&folds, 0.42, 0.42);
    l.add(&slump(d, 95.0, 55.0, 0.05, 800.0, 0.9), 0.72, 0.75);
    for _ in 0..3 {
        let (hz, at) = (d.range(600.0, 1300.0), d.range(0.7, 0.95));
        l.add(&tick(d, hz, 0.035), at, d.range(0.15, 0.3));
    }
    thick(l, 1.6, 5200.0)
}

/// A mourner weeping to herself: a few sobs falling away, each lower than
/// the last, and the breath she has to stop for.
pub(super) fn idle_mourner(d: &mut Dice) -> Vec<f32> {
    let throat = throat(d);
    let mut hz = d.vary(285.0, 0.08);
    let mut keys = vec![key(0.0, hz, 0.0, 0.2, 0.8)];
    let mut at = 0.03;
    for i in 0..d.int(3, 5) {
        let long = d.range(0.17, 0.3) + if i == 0 { 0.15 } else { 0.0 };
        sob(&mut keys, at, hz, long, d.range(0.7, 1.0) - 0.1 * i as f32);
        at += long + d.range(0.03, 0.09);
        hz *= d.range(0.9, 0.97);
    }
    // In again, shaking.
    for (step, loud) in [(0.12, 0.3), (0.2, 0.1), (0.3, 0.42), (0.5, 0.0)] {
        keys.push(key(at + step, 1.1 * hz, loud, 0.04, 0.85));
    }
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    darken(&l, 4600.0)
}

/// A mourner crying out at a blow: a shriek with a sob at the end of it.
pub(super) fn hurt_mourner(d: &mut Dice) -> Vec<f32> {
    let throat = tight(throat(d));
    let keys = pain(d, 335.0, 0.44, 1.4, 1.2);
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    thick(l, 1.9, 5800.0)
}

/// How long her keening climbs, a breath short of her windup.
const CLIMBS: f32 = 1.36;

/// A mourner's keening, climbing for as long as it takes her: a moan bitten
/// back behind her folded arms, that gets away from her in steps, each
/// higher and longer than the last and shaking worse, to a wide-open wail.
pub(super) fn keen_mourner(d: &mut Dice) -> Vec<f32> {
    let throat = tight(throat(d));
    let hz = d.vary(238.0, 0.05);
    let mut keys = vec![key(0.0, hz, 0.0, 0.6, 0.72)];
    // Each step: when, how high over the first, how loud, how open. Between
    // them the voice catches and falls back.
    let steps = [
        (0.12, 1.06, 0.3, 0.75),
        (0.4, 1.32, 0.45, 0.85),
        (0.72, 1.72, 0.7, 1.0),
        (1.02, 2.2, 0.9, 1.15),
        (1.24, 2.62, 1.0, 1.32),
    ];
    for w in steps.windows(2) {
        let ((at, up, loud, open), (next, ..)) = (w[0], w[1]);
        let up = up * d.vary(1.0, 0.03);
        keys.push(key(at, up * hz, loud, 0.95, open));
        keys.push(key(at + 0.09, 1.07 * up * hz, loud, 1.0, open));
        keys.push(key(next - 0.1, 0.97 * up * hz, 0.72 * loud, 0.85, open));
    }
    let (_, up, _, open) = steps[4];
    keys.push(key(1.24, up * hz, 1.0, 1.0, open));
    keys.push(key(CLIMBS - 0.03, 1.05 * up * hz, 0.95, 1.0, open));
    keys.push(key(CLIMBS, up * hz, 0.0, 0.8, open));
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    // The other voice, coming in as it climbs, a rough semitone and a half
    // under it.
    let under: Vec<Key> = keys.iter().map(|k| k.raised(0.915)).collect();
    let mut other = voice(
        d,
        &Throat {
            rough: 0.5,
            ..throat
        },
        &under,
    );
    shape(&mut other, |t| (t / CLIMBS).clamp(0.0, 1.0).powi(2));
    l.add(&other, 0.0, 0.5);
    let mut out = thick(l, 1.8, 5200.0);
    // Its loudness is the measure of how long is left.
    shape(&mut out, |t| 0.3 + 0.7 * (t / CLIMBS).min(1.0));
    out
}

/// The keening let go, over all who hear it: the wail at its widest, thrown
/// out and falling, and coming back off the walls in other voices.
pub(super) fn keen_loosed(d: &mut Dice) -> Vec<f32> {
    let open = tight(throat(d));
    let hz = d.vary(610.0, 0.04);
    let fall = d.range(0.95, 1.1);
    let line = |k: f32, long: f32| {
        [
            key(0.0, 0.9 * k * hz, 0.0, 1.0, 1.3),
            key(0.03, k * hz, 1.0, 1.0, 1.4),
            key(0.22 * long, 1.04 * k * hz, 0.95, 1.0, 1.35),
            key(0.5 * long, 0.84 * k * hz, 0.6, 0.9, 1.15),
            key(0.8 * long, 0.64 * k * hz, 0.25, 0.55, 0.95),
            key(long, 0.52 * k * hz, 0.0, 0.1, 0.8),
        ]
    };
    let mut l = Layers::new();
    l.add(&voice(d, &open, &line(1.0, fall)), 0.0, 1.0);
    l.add(&voice(d, &open, &line(0.915, 1.1 * fall)), 0.0, 0.6);
    // Off the walls: later, duller, lower.
    for (at, k, gain) in [(0.11, 0.76, 0.42), (0.23, 0.68, 0.3), (0.37, 0.5, 0.24)] {
        let (mouth, k) = (throat(d), k * d.vary(1.0, 0.03));
        let back = voice(d, &mouth, &line(k, 1.2 * fall));
        l.add(&lowpass4(&back, 1700.0), at, gain);
    }
    // The breath of it over the floor.
    let rush = rustle(d, 0.6, 160.0, 900.0, |t| ad(t, 0.03, 0.16));
    l.add(&rush, 0.0, 0.35);
    thick(l, 1.6, 5200.0)
}

#[cfg(test)]
mod tests {
    use super::super::SoundId;
    use super::*;

    fn energy(xs: &[f32]) -> f32 {
        xs.iter().map(|x| x * x).sum()
    }

    /// The pitch of `xs`, by where it is most like itself moved along.
    fn pitch(xs: &[f32]) -> f32 {
        let like = |lag: usize| {
            let (a, b) = (&xs[..xs.len() - lag], &xs[lag..]);
            let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
            dot / (energy(a) * energy(b)).sqrt().max(1e-9)
        };
        let lags = (SR / 900.0) as usize..(SR / 170.0) as usize;
        let best = lags.clone().map(like).fold(0.0, f32::max);
        // The shortest that is nearly as good: not an octave down.
        let lag = lags.clone().find(|&l| like(l) > 0.85 * best).unwrap();
        SR / lag as f32
    }

    #[test]
    fn her_keening_climbs_past_an_octave_and_is_no_siren() {
        for v in 0..SoundId::KeenMourner.variants() {
            let xs = SoundId::KeenMourner.render(v);
            let at = |t: f32| &xs[samples(t)..samples(t + 0.08)];
            // The first of it by its lowest note alone, under her throat's own.
            let low = pitch(&lowpass4(at(0.14), 330.0));
            let high = pitch(at(1.25));
            assert!(high > 1.8 * low, "{v}: {low} to {high}");
            // It catches: between one step and the next it drops well under
            // both.
            let loud = |t: f32| energy(at(t));
            assert!(loud(0.62) < 0.8 * loud(0.74), "{v}");
        }
    }

    #[test]
    fn she_weeps_in_sobs_and_her_wail_goes_out_long() {
        for v in 0..SoundId::IdleMourner.variants() {
            let xs = SoundId::IdleMourner.render(v);
            let blocks: Vec<f32> = xs.chunks(samples(0.02)).map(energy).collect();
            let top = blocks.iter().copied().fold(0.0, f32::max);
            let up: Vec<bool> = blocks.iter().map(|&e| e > 0.12 * top).collect();
            let sobs = up.windows(2).filter(|w| !w[0] && w[1]).count();
            assert!(sobs >= 2, "{v}: {sobs}");
        }
        let xs = SoundId::KeenLoosed.render(0);
        assert!(xs.len() > samples(1.0));
        // Out at once, and dying all the way after.
        let half = samples(0.45);
        assert!(energy(&xs[..half]) > 2.0 * energy(&xs[half..]));
    }
}
