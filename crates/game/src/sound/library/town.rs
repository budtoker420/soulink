//! [Town]'s own sounds, and the portals' that lead to it and away.
//!
//! A portal hums: a few notes out of tune with each other and with any
//! scale, each sounded twice a hair apart so the chord beats slowly, the
//! whole of it swelling and sinking and wavering a little in pitch, with a
//! thin shimmer of air over it. Nothing in the dungeon sounds like it: the
//! drone is far lower and never wavers, a torch is all noise.
//!
//! The Town at night is open air: a soft wind over the walls, gusting and
//! dying, and crickets somewhere in the dark. Now and then, far off,
//! something that means people are near: a tower bell, an owl, a shutter
//! pulled to. Coin clinks and spills, the trainer's lesson is sealed by a
//! small bronze bell, and the townsfolk greet the player without words.
//!
//! As dark as the rest: nothing hisses, and only the crickets and the coins
//! reach above a few kHz.

use std::f32::consts::{PI, TAU};

use super::ambience::{bed, drift, lowpass4_round, round, stock, times};
use super::creatures::{Throat, key, voice};
use super::materials::*;
use super::reward::mallet;
use super::world::{dull_knock, groan, low_thump, rub, tap};
use crate::sound::dsp::*;

// ----- the portal ------------------------------------------------------------------------

/// The portal's chord: each note against the lowest, and how loud. A
/// tritone, an octave and a stretched octave and a half: no scale has
/// them together, so the chord never settles.
const PORTAL: [(f32, f32); 5] = [
    (1.0, 1.0),
    (1.414, 0.75),
    (2.0, 0.6),
    (2.83, 0.4),
    (3.97, 0.22),
];

/// The portal's lowest note, in Hz: between the drone's and a voice's.
fn portal_base(d: &mut Dice) -> f32 {
    d.range(126.0, 134.0)
}

/// The portal's chord, `seconds` long, at `base` Hz times `pitch(t)`,
/// under `env(t)`. Every note is two, `beat` Hz apart, so it beats.
fn portal_chord(
    d: &mut Dice,
    seconds: f32,
    base: f32,
    beat: f32,
    pitch: impl Fn(f32) -> f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let n = samples(seconds);
    let mut out = vec![0.0f32; n];
    for &(ratio, amp) in &PORTAL {
        let f = base * ratio * d.vary(1.0, 0.003);
        let pair = [
            (f, amp),
            (f + beat * d.vary(1.0, 0.2), amp * d.range(0.7, 0.9)),
        ];
        for (f, amp) in pair {
            let mut phase = f64::from(d.range(0.0, 1.0));
            for (i, o) in out.iter_mut().enumerate() {
                phase = (phase + f64::from(f * pitch(time(i)) / SR)).fract();
                *o += amp * (TAU * phase as f32).sin();
            }
        }
    }
    shape(&mut out, env);
    out
}

/// An open portal humming, `seconds` round: its chord, each note a whole
/// number of turns in the loop and its twin a few turns on, so the chord
/// beats about once a second and joins itself exactly; the whole of it
/// swelling and sinking a few times round and wavering a little in pitch;
/// and over it a thin shimmer of air, wandering in pitch, swelling with it.
pub(super) fn portal_hum(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let n = samples(seconds);
    let base = portal_base(d);
    let turns_of = |hz: f32| (hz * seconds).round().max(1.0) as f64;
    // The swell, and the slower waver, each a whole number of times round.
    let throb = turns_of(d.range(0.3, 0.42));
    let waver = turns_of(d.range(0.12, 0.2));
    let (throb_at, waver_at) = (d.range(0.0, 1.0) as f64, d.range(0.0, 1.0) as f64);
    let cycle = |turns: f64, at: f64, i: usize| -> f32 {
        (TAU * ((turns * i as f64 / n as f64 + at).fract()) as f32).sin()
    };
    let swell: Vec<f32> = (0..n)
        .map(|i| 0.78 + 0.22 * cycle(throb, throb_at, i))
        .collect();
    let mut tone = vec![0.0f32; n];
    for &(ratio, amp) in &PORTAL {
        let turns = turns_of(base * ratio * d.vary(1.0, 0.002));
        // About a beat a second, never quite the same between the notes.
        let apart = turns_of(d.range(0.7, 1.4));
        for (turns, amp) in [(turns, amp), (turns + apart, amp * d.range(0.7, 0.9))] {
            let at = d.range(0.0, 1.0) as f64;
            // A waver of about half a percent in pitch: as an angle, the
            // depth over the waver's rate.
            let depth = 0.005 * turns / waver;
            for (i, o) in tone.iter_mut().enumerate() {
                let x = (turns * i as f64 / n as f64 + at).fract();
                let bend = depth as f32 * cycle(waver, waver_at, i);
                *o += amp * (TAU * x as f32 + bend).sin();
            }
        }
    }
    let shimmer = stock(seconds, |m| {
        let slide = drift(d, m, 0.9, -0.5, 0.5);
        let raw = pink(d, m);
        let centre = d.range(950.0, 1200.0);
        let at = |t: f32| slide[samples(t).min(m - 1)];
        sweep(
            &raw,
            Shape::BandPass,
            |t| centre * 2f32.powf(at(t)),
            |_| 2.5,
        )
    });
    let shimmer = round(&shimmer);
    let level = |xs: &[f32]| (xs.iter().map(|x| x * x).sum::<f32>() / xs.len() as f32).sqrt();
    let k = 0.18 * level(&tone) / level(&shimmer).max(1e-9);
    let out: Vec<f32> = (0..n)
        .map(|i| (tone[i] + k * shimmer[i] * swell[i]) * swell[i])
        .collect();
    lowpass4_round(&out, 3000.0)
}

/// The air of the place torn open: a ragged burst of noise whose grain is
/// quick and uneven, its band climbing as it goes, `seconds` long.
fn tear(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let n = samples(seconds + 0.1);
    let grain = wander(d, seconds + 0.1, 0.0035);
    let raw = pink(d, n);
    let torn = sweep(
        &raw,
        Shape::BandPass,
        |t| 600.0 * 2f32.powf(2.0 * (t / seconds).min(1.0)),
        |_| 1.1,
    );
    torn.iter()
        .enumerate()
        .map(|(i, x)| {
            let t = time(i);
            x * ad(t, 0.004, seconds * 0.45) * (0.25 + 0.75 * grain[i].abs())
        })
        .collect()
}

/// A portal tearing open where a layer's lord fell: the air ripped with a
/// boom under it, then the portal's chord swelling up out of the rip,
/// rising into its pitch, and air rushing in after it; it settles to the
/// beginning of its hum and is let go.
pub(super) fn portal_open(d: &mut Dice) -> Vec<f32> {
    let len = d.range(3.0, 3.4);
    let mut l = Layers::new();
    let rip = d.range(0.35, 0.5);
    l.add(&tear(d, rip), 0.0, 1.0);
    l.add(&low_thump(d, 95.0, 36.0, 0.2), 0.0, 0.4);
    // A second, smaller rip as it gives way the rest of the way.
    let again = d.range(0.18, 0.3);
    let small = d.range(0.2, 0.3);
    l.add(&tear(d, small), again, 0.4);
    // The chord: up from most of an octave below, swelling to a crest a
    // second in, settling, and let go.
    let base = portal_base(d);
    let from = d.range(0.55, 0.65);
    let crest = d.range(0.9, 1.15);
    let beat = d.range(1.6, 2.4);
    let chord = portal_chord(
        d,
        len,
        base,
        beat,
        |t| 1.0 + (from - 1.0) * (-t / 0.35).exp(),
        |t| {
            let rise = bump(t, 0.05, crest, crest + 0.4);
            let after = if t < crest {
                0.0
            } else {
                0.65 * bump(t, crest - 0.2, crest + 0.4, len)
            };
            rise.max(after)
        },
    );
    l.add(&chord, 0.0, 1.0);
    // Air rushing in: a wide band climbing as the chord swells.
    let rush = rub(d, len * 0.8, 200.0, 1800.0, |t| {
        bump(t, 0.0, crest, len * 0.8)
    });
    l.add(&rush, 0.08, 0.35);
    lowpass4(&l.buf, 3600.0)
}

/// Seconds the rush of going through a portal is at its height: from the
/// fade to black (0.35 s) until the new place fades in (0.35 s more).
pub(super) const THROUGH_HEIGHT: (f32, f32) = (0.3, 0.75);

/// Stepping through a portal: a rush of air that swells as the view goes
/// black, carries on through the dark with the portal's chord bent upward
/// in it, and falls away as the new place comes in.
pub(super) fn portal_through(d: &mut Dice) -> Vec<f32> {
    let (up, down) = THROUGH_HEIGHT;
    let len = d.range(1.35, 1.5);
    let env = move |t: f32| {
        let rise = ((t / up).min(1.0) * PI * 0.5).sin().powi(2);
        let fall = if t < down {
            1.0
        } else {
            let x = ((t - down) / (len - down)).min(1.0);
            (0.5 + 0.5 * (PI * x).cos()).powf(1.3)
        };
        rise * fall
    };
    let mut l = Layers::new();
    let n = samples(len);
    let raw = pink(d, n);
    let lift = d.range(650.0, 850.0);
    let rush = sweep(
        &raw,
        Shape::BandPass,
        |t| 260.0 + lift * env(t) * (1.0 - 0.3 * (t / len)),
        |_| 0.8,
    );
    let mut rush = rush;
    shape(&mut rush, env);
    l.add(&rush, 0.0, 1.0);
    let mut weight = band4(&brown(d, n), 40.0, 220.0);
    shape(&mut weight, env);
    l.add(&weight, 0.0, 0.5);
    let base = portal_base(d);
    let bend = d.range(1.25, 1.45);
    let beat = d.range(2.5, 4.0);
    let chord = portal_chord(d, len, base, beat, |t| 1.0 + (bend - 1.0) * env(t), env);
    l.add(&chord, 0.0, 0.45);
    lowpass4(&l.buf, 2000.0)
}

// ----- coin ------------------------------------------------------------------------------

/// A small disc of metal knocked edge-on: a few inharmonic modes, thin and
/// short, at `f` Hz.
fn coin(d: &mut Dice, f: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = [(1.0, 0.85), (1.52, 1.0), (2.27, 0.8), (2.93, 0.35)]
        .iter()
        .map(|&(r, a)| {
            (
                f * r * d.vary(1.0, 0.02),
                t60 * r.powf(-0.4) * d.vary(1.0, 0.15),
                a * d.range(0.6, 1.0),
            )
        })
        // The highest are only fizz.
        .filter(|p| p.0 < 6500.0)
        .collect();
    modal(&tap(d, 0.0005, 5000.0), &partials, t60 * 1.3 + 0.02)
}

/// A few coins dropped into a palm: two to four knocks close together, and
/// the dull pat of the purse under them.
pub(super) fn coin_clink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    for k in 0..d.int(2, 4) {
        let f = d.range(2000.0, 3300.0);
        let t60 = d.range(0.07, 0.15);
        l.add(
            &coin(d, f, t60),
            at,
            d.range(0.55, 1.0) * 0.85f32.powi(k as i32),
        );
        at += d.range(0.03, 0.1);
    }
    let pat = chafe(d, 0.06, 420.0, &HIDE, |t| ad(t, 0.002, 0.015));
    l.add(&pat, 0.0, 0.25);
    lowpass4(&l.buf, 6000.0)
}

/// A fistful of coin poured out: the purse landing, then many knocks,
/// thick at first and thinning, the pile shifting under them, and the
/// last few settling.
pub(super) fn coin_spill(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let span = d.range(0.75, 0.95);
    l.add(&low_thump(d, 130.0, 70.0, 0.04), 0.0, 0.3);
    let f = d.vary(260.0, 0.1);
    l.add(&dull_knock(d, f, &WOOD, 0.05, 0.004, 1200.0), 0.0, 0.3);
    for _ in 0..d.int(18, 28) {
        let u: f32 = d.range(0.0, 1.0);
        let at = 0.02 + span * u.powf(1.7);
        let f = d.range(1800.0, 3500.0);
        let t60 = d.range(0.05, 0.13);
        let gain = d.range(0.35, 1.0) * (1.0 - 0.5 * at / span);
        l.add(&coin(d, f, t60), at, gain);
    }
    // Coin landing on coin, duller.
    for _ in 0..d.int(4, 7) {
        let at = d.range(0.02, span * 0.7);
        let f = d.range(600.0, 950.0);
        l.add(
            &dull_knock(d, f, &[1.0, 2.3], 0.03, 0.0015, 3000.0),
            at,
            0.3,
        );
    }
    let pile = chafe(d, span + 0.1, 220.0, &PILE, |t| {
        bump(t, 0.0, 0.15, span + 0.1)
    });
    l.add(&pile, 0.0, 0.12);
    for _ in 0..d.int(2, 3) {
        let at = span + d.range(0.04, 0.2);
        let f = d.range(2000.0, 3000.0);
        l.add(&coin(d, f, 0.06), at, d.range(0.15, 0.3));
    }
    lowpass4(&l.buf, 6000.0)
}

// ----- bronze ----------------------------------------------------------------------------

/// A bell's partials against its strike note: ratio, seconds to -60 dB
/// and loudness. The old minor third of a church bell, not the level-up's
/// glad major one: solemn rather than bright.
type Bell = [(f32, f32, f32); 7];

/// A small handbell, struck for a lesson learned.
const HANDBELL: Bell = [
    (0.5, 1.8, 0.4),
    (1.0, 1.4, 1.0),
    (1.2, 1.0, 0.45),
    (1.5, 0.9, 0.3),
    (2.0, 0.8, 0.5),
    (2.61, 0.5, 0.2),
    (3.33, 0.35, 0.1),
];

/// A great bell in a tower, rung with a heavy clapper.
const TOWER: Bell = [
    (0.5, 3.6, 0.6),
    (1.0, 2.8, 1.0),
    (1.2, 2.1, 0.5),
    (1.5, 1.7, 0.3),
    (2.0, 1.5, 0.55),
    (2.5, 0.9, 0.2),
    (3.0, 0.7, 0.12),
];

/// One stroke of `bell` at `f` Hz, ringing for `seconds`, struck by a
/// mallet `width` seconds wide. Every partial is doubled a hair sharp, so
/// it beats as bronze does.
fn ring(d: &mut Dice, bell: &Bell, f: f32, width: f32, seconds: f32) -> Vec<f32> {
    let hit = mallet(d, width, 3000.0);
    let mut partials = Vec::with_capacity(2 * bell.len());
    for &(r, t60, a) in bell {
        let pf = f * r * d.vary(1.0, 0.004);
        let (t, a) = (t60 * d.vary(1.0, 0.1), a * d.vary(1.0, 0.12));
        partials.push((pf, t, a));
        partials.push((pf * d.range(1.002, 1.005), t * 0.9, a * 0.45));
    }
    modal(&hit, &partials, seconds)
}

/// Lets `xs` go from `from` seconds, smoothly, to nothing at `to`.
fn let_go(xs: &mut Vec<f32>, from: f32, to: f32) {
    xs.truncate(samples(to));
    shape(xs, |t| {
        if t <= from {
            1.0
        } else {
            0.5 + 0.5 * (PI * ((t - from) / (to - from)).min(1.0)).cos()
        }
    });
}

/// Something learned from the trainer: a small bronze bell, struck soft
/// and quick a fifth above, then full on its note, then answered a fourth
/// below. Kin to the level-up's bell, but smaller, higher and solemn.
pub(super) fn train(d: &mut Dice) -> Vec<f32> {
    let f = d.vary(262.0, 0.02);
    let mut l = Layers::new();
    let grace = ring(d, &HANDBELL, f * 1.5, 0.0006, 1.6);
    l.add(&grace, 0.0, 0.35);
    let main = d.range(0.1, 0.13);
    let width = d.range(0.0007, 0.001);
    l.add(&ring(d, &HANDBELL, f, width, 1.6), main, 1.0);
    let answer = main + d.range(0.36, 0.42);
    l.add(&ring(d, &HANDBELL, f * 0.75, width, 1.4), answer, 0.75);
    let push = heft(d, 85.0, 150.0, 0.05);
    l.add(&push, main, 0.12);
    let mut out = lowpass4(&l.buf, 3200.0);
    let_go(&mut out, 1.05, 1.75);
    out
}

// ----- the townsfolk ----------------------------------------------------------------------

/// The pedlar's throat, humming with the lips closed: the mouth's
/// formants pulled down and the upper ones faint.
fn pedlar_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(600.0, 0.05), 80.0, 1.0),
            (d.vary(1150.0, 0.05), 110.0, 0.45),
            (d.vary(2450.0, 0.04), 170.0, 0.12),
            (d.vary(3300.0, 0.04), 250.0, 0.05),
        ],
        open: d.range(0.55, 0.62),
        breath: d.range(0.25, 0.32),
        rough: d.range(0.05, 0.12),
        jitter: 0.01,
        band: (85.0, 3200.0),
    }
}

/// The trainer's throat: an old soldier's, pressed and from the chest.
fn veteran_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(540.0, 0.05), 90.0, 1.0),
            (d.vary(1020.0, 0.05), 120.0, 0.6),
            (d.vary(2400.0, 0.04), 180.0, 0.25),
            (d.vary(3200.0, 0.04), 260.0, 0.1),
        ],
        open: d.range(0.38, 0.45),
        breath: d.range(0.28, 0.35),
        rough: d.range(0.25, 0.35),
        jitter: 0.018,
        band: (70.0, 3400.0),
    }
}

/// The merchant greeting a customer: a pedlar's "mm-hm!", hummed through
/// closed lips, the second up and pleased, and the wares on the stall
/// chinking as he leans on it.
pub(super) fn greet_merchant(d: &mut Dice) -> Vec<f32> {
    let throat = pedlar_throat(d);
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.08);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 128.0, 0.0, 0.6, 0.45),
        k(0.03, 134.0, 0.75, 1.0, 0.42),
        k(0.13, 128.0, 0.7, 1.0, 0.42),
        k(0.19, 118.0, 0.12, 0.8, 0.42),
        k(0.24, 148.0, 0.9, 1.0, 0.48),
        k(0.34, 182.0, 1.0, 1.0, 0.52),
        k(0.46, 158.0, 0.55, 0.9, 0.48),
        k(0.56, 140.0, 0.0, 0.5, 0.45),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    let mut at = d.range(0.28, 0.4);
    for _ in 0..d.int(2, 3) {
        let f = d.range(1500.0, 2600.0);
        let t60 = d.range(0.05, 0.09);
        l.add(&coin(d, f, t60), at, d.range(0.06, 0.12));
        at += d.range(0.04, 0.09);
    }
    lowpass4(&l.buf, 4000.0)
}

/// The trainer greeting a pupil: an old soldier's short "hmph", pressed
/// out of the chest and out through the nose, and the leather of his
/// harness creaking as he turns.
pub(super) fn greet_trainer(d: &mut Dice) -> Vec<f32> {
    let throat = veteran_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 104.0, 0.0, 0.4, 0.6),
        k(0.025, 112.0, 0.9, 0.95, 0.62),
        k(0.11, 106.0, 1.0, 1.0, 0.66),
        k(0.2, 94.0, 0.45, 0.8, 0.6),
        k(0.27, 88.0, 0.0, 0.3, 0.55),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    let nose = rub(d, 0.22, 200.0, 1300.0, |t| bump(t, 0.0, 0.05, 0.22));
    l.add(&nose, 0.2, 0.12);
    let (from, to) = (d.range(14.0, 20.0), d.range(26.0, 34.0));
    let mut creak = groan(
        d,
        0.32,
        from,
        to,
        &[(260.0, 5.0), (540.0, 6.0), (880.0, 5.0)],
    );
    shape(&mut creak, |t| bump(t, 0.0, 0.14, 0.32));
    l.add(&creak, d.range(0.0, 0.08), 0.22);
    lowpass4(&l.buf, 3800.0)
}

// ----- the Town at night ------------------------------------------------------------------

/// The Town's open air at night, `seconds` round: a little weight of air
/// low down, a soft wash over it, and a wind over the walls that gusts and
/// dies, whistling faintly on an edge and stirring something loose. Far
/// less weight than the dungeon's air, and nothing shut in.
pub(super) fn town_air(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let gusts = stock(seconds, |n| {
        drift(d, n, 2.4, -0.35, 1.0)
            .into_iter()
            .map(|g| 0.3 + g.max(0.0).powf(1.4))
            .collect()
    });
    let low = stock(seconds, |n| {
        times(
            &band4(&brown(d, n), 40.0, 140.0),
            &drift(d, n, 2.7, 0.5, 1.0),
        )
    });
    let wash = stock(seconds, |n| {
        times(
            &band4(&pink(d, n), 140.0, 900.0),
            &drift(d, n, 2.1, 0.45, 1.0),
        )
    });
    let wind = times(
        &stock(seconds, |n| band4(&pink(d, n), 280.0, 1500.0)),
        &gusts,
    );
    let edge = stock(seconds, |n| {
        let slide = drift(d, n, 2.3, -0.3, 0.3);
        let raw = pink(d, n);
        let centre = d.range(560.0, 700.0);
        let at = |t: f32| slide[samples(t).min(n - 1)];
        sweep(
            &raw,
            Shape::BandPass,
            |t| centre * 2f32.powf(at(t)),
            |_| 9.0,
        )
    });
    let edge = times(&edge, &times(&gusts, &gusts));
    let loose = times(
        &stock(seconds, |n| band4(&pink(d, n), 800.0, 1900.0)),
        &gusts,
    );
    let mixed = bed(&[
        (low, 0.4),
        (wash, 1.0),
        (wind, 0.8),
        (edge, 0.2),
        (loose, 0.1),
    ]);
    lowpass4_round(&mixed, 2200.0)
}

/// Crickets somewhere in the dark, `seconds` round: three to five, each at
/// its own pitch, pace and distance, chirping a few quick pulses of a
/// thin high note at a time. Each keeps to a pace that comes round
/// exactly in the loop, and a chirp across the join wraps round it.
pub(super) fn crickets(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let n = samples(seconds);
    let mut out = vec![0.0f32; n];
    for c in 0..d.int(3, 5) {
        let fc = d.range(2400.0, 3200.0);
        let level = if c == 0 { 1.0 } else { d.range(0.25, 0.7) };
        let chirps = (seconds / d.range(0.55, 1.2)).round().max(1.0);
        let period = seconds / chirps;
        let pulses = d.int(3, 5);
        let gap = 1.0 / d.range(24.0, 34.0);
        let width = samples(gap * d.range(0.55, 0.75)).max(4);
        let start = d.range(0.0, period);
        // Each swells and fades a little, a whole number of times round.
        let turns = d.int(1, 3) as f32;
        let at0 = d.range(0.0, TAU);
        for k in 0..chirps as usize {
            let at = start + k as f32 * period + d.range(-0.03, 0.03) * period;
            let swell = 0.7 + 0.3 * (TAU * turns * at / seconds + at0).sin();
            let gain = level * swell * d.range(0.85, 1.0);
            for p in 0..pulses {
                let first = samples(at + p as f32 * gap);
                let f = fc * d.vary(1.0, 0.004);
                let soft = if p == 0 || p + 1 == pulses { 0.7 } else { 1.0 };
                for j in 0..width {
                    let w = 0.5 - 0.5 * (TAU * j as f32 / (width - 1) as f32).cos();
                    let x = (TAU * f * time(j)).sin();
                    out[(first + j) % n] += gain * soft * w * x;
                }
            }
        }
    }
    lowpass4_round(&out, 3600.0)
}

/// A great bell in a tower somewhere over the roofs: two or three slow
/// strokes, heavy and dark, let go before the last has died.
pub(super) fn town_bell(d: &mut Dice) -> Vec<f32> {
    let f = d.range(150.0, 185.0);
    let gap = d.range(1.1, 1.35);
    let mut l = Layers::new();
    for k in 0..d.int(2, 3) {
        let f = f * d.vary(1.0, 0.002);
        let stroke = ring(d, &TOWER, f, 0.0016, 3.9);
        l.add(&stroke, k as f32 * gap, 1.0 - 0.08 * k as f32);
    }
    let mut out = lowpass4(&l.buf, 1900.0);
    let_go(&mut out, 3.3, 3.9);
    out
}

/// One hoot of an owl at `f` Hz, `seconds` long: a round, breathy note
/// sagging a little in pitch; a long one quavers.
fn hoot(d: &mut Dice, f: f32, seconds: f32, quaver: bool) -> Vec<f32> {
    let n = samples(seconds);
    let rate = d.range(16.0, 22.0);
    let env = |t: f32| {
        let on = ((t / 0.04).min(1.0) * PI * 0.5).sin().powi(2);
        let off = (((seconds - t) / 0.09).clamp(0.0, 1.0) * PI * 0.5)
            .sin()
            .powi(2);
        let wobble = if quaver && t > 0.08 {
            0.75 + 0.25 * (TAU * rate * t).sin()
        } else {
            1.0
        };
        on * off * wobble
    };
    let mut phase = 0.0f32;
    let mut tone: Vec<f32> = (0..n)
        .map(|i| {
            let t = time(i);
            let hz = f * (1.0 + 0.05 * (1.0 - t / seconds));
            phase = (phase + TAU * hz / SR) % TAU;
            (phase.sin() + 0.1 * (2.0 * phase).sin()) * env(t)
        })
        .collect();
    let mut air = band4(&pink(d, n), f * 0.8, f * 2.6);
    shape(&mut air, env);
    let k = 0.12 * peak(&tone) / peak(&air).max(1e-9);
    for (o, a) in tone.iter_mut().zip(air) {
        *o += k * a;
    }
    tone
}

/// An owl somewhere off in the dark: one hoot, a pause, then a quick
/// soft one and the long quavering answer.
pub(super) fn owl(d: &mut Dice) -> Vec<f32> {
    let f = d.range(360.0, 440.0);
    let mut l = Layers::new();
    let first = d.range(0.3, 0.38);
    l.add(&hoot(d, f, first, false), 0.0, 1.0);
    let next = d.range(0.95, 1.2);
    l.add(&hoot(d, f * 0.97, 0.13, false), next, 0.45);
    let long = d.range(0.8, 1.0);
    let at = next + d.range(0.2, 0.26);
    let f = f * d.vary(1.02, 0.01);
    l.add(&hoot(d, f, long, true), at, 0.9);
    lowpass4(&l.buf, 1800.0)
}

/// A shutter somewhere pulled to: its hinge's short groan, the clap of
/// the wood on the frame, sometimes the second leaf after it, and the
/// latch dropping.
pub(super) fn shutter(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (from, to) = (d.range(30.0, 40.0), d.range(60.0, 85.0));
    let swing = d.range(0.26, 0.34);
    let mut hinge = groan(
        d,
        swing,
        from,
        to,
        &[(380.0, 4.0), (720.0, 5.0), (1200.0, 4.0)],
    );
    shape(&mut hinge, |t| bump(t, 0.0, swing * 0.5, swing));
    l.add(&hinge, 0.0, 0.4);
    let f = d.vary(175.0, 0.1);
    l.add(&dull_knock(d, f, &WOOD, 0.12, 0.004, 1400.0), swing, 1.0);
    l.add(&low_thump(d, 110.0, 60.0, 0.04), swing, 0.35);
    let mut last = swing;
    if d.chance(0.5) {
        last = swing + d.range(0.12, 0.2);
        let f = d.vary(195.0, 0.1);
        l.add(&dull_knock(d, f, &WOOD, 0.1, 0.004, 1400.0), last, 0.55);
    }
    let f = d.vary(1400.0, 0.08);
    let latch = modal(
        &tap(d, 0.0008, 4000.0),
        &[(f, 0.035, 1.0), (f * 1.9, 0.025, 0.4)],
        0.05,
    );
    l.add(&latch, last + d.range(0.12, 0.22), 0.22);
    lowpass4(&l.buf, 3000.0)
}

#[cfg(test)]
mod tests {
    use super::super::{LoopId, SoundId, mean};
    use super::*;
    use crate::sound::analysis::{self, measure};

    /// The strongest repeat of `xs` at a period between 2.5 and 25 ms (a
    /// voice from 40 to 400 Hz), against its own energy, and the period it
    /// is found at, in Hz.
    fn periodicity(xs: &[f32]) -> (f32, f32) {
        let energy: f32 = xs.iter().map(|x| x * x).sum();
        let lo = (SR / 400.0) as usize;
        let hi = (SR / 40.0) as usize;
        (lo..hi)
            .map(|lag| {
                let c: f32 = xs[..xs.len() - lag]
                    .iter()
                    .zip(&xs[lag..])
                    .map(|(a, b)| a * b)
                    .sum();
                (c / energy, SR / lag as f32)
            })
            .fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a })
    }

    /// The loudest `seconds` of `xs`.
    fn loudest(xs: &[f32], seconds: f32) -> &[f32] {
        let n = samples(seconds);
        let mut best = (0, 0.0f32);
        let mut at = 0;
        while at + n <= xs.len() {
            let e: f32 = xs[at..at + n].iter().map(|x| x * x).sum();
            if e > best.1 {
                best = (at, e);
            }
            at += n / 4;
        }
        &xs[best.0..best.0 + n]
    }

    /// The level of `xs` in windows of `seconds`, in dB.
    fn envelope(xs: &[f32], seconds: f32) -> Vec<f32> {
        xs.chunks(samples(seconds).max(1))
            .map(|c| analysis::db((c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()))
            .collect()
    }

    /// `seconds` of a bed, put back to the render rate: every other
    /// sample is put back between its neighbours.
    fn bed_at_rate(id: LoopId, v: usize, seconds: f32) -> Vec<f32> {
        let xs = id.render(v);
        let n = (seconds * crate::sound::LOOP_RATE as f32) as usize;
        (0..n.min(xs.len()))
            .flat_map(|i| [xs[i], 0.5 * (xs[i] + xs[(i + 1) % xs.len()])])
            .collect()
    }

    /// What a bed measures over its first ten seconds.
    fn bed_stats(id: LoopId, v: usize) -> analysis::Stats {
        measure(&bed_at_rate(id, v, 10.0))
    }

    #[test]
    fn the_townsfolk_greet_with_a_human_voice_short_and_low() {
        for (id, lo, hi) in [
            (SoundId::GreetMerchant, 100.0, 220.0),
            (SoundId::GreetTrainer, 80.0, 140.0),
        ] {
            for v in 0..id.variants() {
                let xs = id.render(v);
                // A voice, not a hiss: it repeats at a man's pitch.
                let (r, hz) = periodicity(loudest(&xs, 0.08));
                assert!(r > 0.4, "{id:?} {v}: periodicity {r}");
                // A voice's repeat may be found an octave up, at its
                // second harmonic.
                assert!(
                    (lo..hi).contains(&hz) || (lo..hi).contains(&(hz / 2.0)),
                    "{id:?} {v}: at {hz} Hz"
                );
            }
            let m = mean(id);
            assert!(m.seconds < 0.8, "{id:?}: {m:?}");
            assert!(m.high < 0.05 && m.centroid < 900.0, "{id:?}: {m:?}");
        }
    }

    #[test]
    fn a_portal_hums_and_beats_and_is_neither_torch_nor_drone() {
        let portal = bed_stats(LoopId::Portal, 0);
        let drone = bed_stats(LoopId::Drone, 0);
        let torch = bed_stats(LoopId::Torch, 0);
        assert!(portal.high < 0.02, "{portal:?}");
        assert!(
            portal.centroid > 2.0 * drone.centroid && portal.low < 0.9,
            "{portal:?} against the drone {drone:?}"
        );
        // A chord, where a torch is noise: it repeats.
        let (r, _) = periodicity(&bed_at_rate(LoopId::Portal, 0, 0.2));
        let (t, _) = periodicity(&bed_at_rate(LoopId::Torch, 0, 0.2));
        assert!(t < r - 0.2, "portal {r}, torch {t}, {torch:?}");
        // It beats and swells: its level moves by several dB within a
        // second or two, again and again.
        for v in 0..LoopId::Portal.variants() {
            let xs = bed_at_rate(LoopId::Portal, v, 8.0);
            let env = envelope(&xs, 0.05);
            let (lo, hi) = env
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            assert!(hi - lo > 6.0, "variant {v}: {lo} to {hi} dB");
        }
    }

    #[test]
    fn the_town_air_is_open_and_lighter_than_the_dungeons() {
        let town = bed_stats(LoopId::TownAir, 0);
        let air = bed_stats(LoopId::Air, 0);
        assert!(town.high < 0.02, "{town:?}");
        assert!(town.low < air.low - 0.2, "{town:?} against {air:?}");
        assert!(
            town.centroid > 1.5 * air.centroid,
            "{town:?} against {air:?}"
        );
        // The crickets are a thin high note, and nothing above it.
        let crickets = bed_stats(LoopId::Crickets, 0);
        assert!(
            (2200.0..3400.0).contains(&crickets.centroid),
            "{crickets:?}"
        );
        // Nothing at twice its note, 6 kHz. Measured on the bed as it is
        // kept, at half the render rate: a filter made for the render
        // rate cuts there at half its pitch.
        let rendered = LoopId::Crickets.render(0);
        let all: f32 = rendered.iter().map(|x| x * x).sum();
        let top: f32 = highpass4(&rendered, 12_000.0).iter().map(|x| x * x).sum();
        assert!(top < 0.01 * all, "{}", top / all);
    }

    #[test]
    fn a_portal_tears_open_then_swells() {
        for v in 0..SoundId::PortalOpen.variants() {
            let xs = SoundId::PortalOpen.render(v);
            let s = measure(&xs);
            assert!((2.8..3.6).contains(&s.seconds), "variant {v}: {s:?}");
            // The rip is broad and bright against the swell after it.
            let rip = measure(&xs[..samples(0.3)]);
            let swell = measure(&xs[samples(0.7)..samples(1.4)]);
            assert!(
                rip.centroid > swell.centroid * 1.3,
                "{rip:?} then {swell:?}"
            );
            // And the swell is no afterthought: as loud as the rip, or
            // near it.
            let (a, b) = (
                analysis::loudness(&xs[..samples(0.5)]),
                analysis::loudness(&xs[samples(0.6)..]),
            );
            assert!(b > a - 6.0, "variant {v}: rip {a} dB, swell {b} dB");
        }
    }

    #[test]
    fn going_through_a_portal_carries_over_the_fade() {
        for v in 0..SoundId::PortalThrough.variants() {
            let xs = SoundId::PortalThrough.render(v);
            let s = measure(&xs);
            // Out to black and in again, 0.35 s each way, and some after.
            assert!(s.seconds > 1.0, "variant {v}: {s:?}");
            let env = envelope(&xs, 0.05);
            let top = env.iter().copied().fold(f32::MIN, f32::max);
            // Loudest in the dark, and still near it as the view comes back.
            let at = |t: f32| env[(t / 0.05) as usize];
            assert!(at(0.4) > top - 4.0 && at(0.65) > top - 6.0, "{env:?}");
            // It does not start at its height: it swells.
            assert!(at(0.0) < top - 10.0, "{env:?}");
            assert!(s.high < 0.03, "{s:?}");
        }
    }

    #[test]
    fn more_coin_is_a_bigger_sound() {
        let (clink, spill) = (mean(SoundId::CoinClink), mean(SoundId::CoinSpill));
        assert!(
            clink.seconds < 0.5 && spill.seconds > 0.7,
            "{clink:?} {spill:?}"
        );
        // Metal, not wood, but nothing fizzes.
        for m in [clink, spill] {
            assert!(m.centroid > 1500.0, "{m:?}");
        }
        for id in [SoundId::CoinClink, SoundId::CoinSpill] {
            for v in 0..id.variants() {
                let xs = id.render(v);
                let all: f32 = xs.iter().map(|x| x * x).sum();
                let top: f32 = highpass4(&xs, 8000.0).iter().map(|x| x * x).sum();
                assert!(top < 0.004 * all, "{id:?} {v}: {}", top / all);
            }
        }
    }

    #[test]
    fn a_lesson_is_a_small_solemn_bell_and_not_the_level_up() {
        let train = mean(SoundId::Train);
        let level = mean(SoundId::LevelUp);
        assert!((1.2..=2.0).contains(&train.seconds), "{train:?}");
        assert!(train.high < 0.05, "{train:?}");
        assert!(
            (train.centroid - level.centroid).abs() > 0.1 * level.centroid,
            "{train:?} against {level:?}"
        );
        // Struck more than once: it comes up again after the first strike
        // has begun to die.
        for v in 0..SoundId::Train.variants() {
            let xs = SoundId::Train.render(v);
            let env = envelope(&xs, 0.02);
            let before = env[10..20].iter().copied().fold(f32::MAX, f32::min);
            let after = env[22..30].iter().copied().fold(f32::MIN, f32::max);
            assert!(after > before + 1.5, "variant {v}: {env:?}");
        }
    }

    #[test]
    fn the_towns_far_sounds_are_dark() {
        for id in [SoundId::TownBell, SoundId::Owl, SoundId::Shutter] {
            let m = mean(id);
            assert!(m.high < 0.02, "{id:?}: {m:?}");
            assert!(m.centroid < 900.0, "{id:?}: {m:?}");
        }
        // The owl is a note; the bell rings long.
        let owl = mean(SoundId::Owl);
        assert!(owl.mid > 0.7, "{owl:?}");
        assert!(mean(SoundId::TownBell).seconds > 3.0);
    }
}
