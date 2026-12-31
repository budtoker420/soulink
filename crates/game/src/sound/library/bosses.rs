//! The sub-bosses and the bosses of the deeper strata: the Tomb Guardian
//! and the Bone Abbot of the Crypt, the Broodmother and the Cave Troll of
//! the Caves.
//!
//! Each is made of something else. The Guardian has no throat at all: it is
//! slabs grinding, grit and falling blocks. The Abbot chants out of an
//! empty skull, with a choir of the dead behind it and none of them in
//! tune. The Broodmother squeals as a rat does, with a body the size of a
//! cow under it. The Troll is a throat like a cave, lower than anything
//! else that breathes here.
//!
//! What one of them works itself up to before a feat is a warning: longer
//! than its tell before a blow, played louder (see `tier` in the sound
//! module), and at its height when the feat comes off.

use super::{creatures::*, materials::*, world::*};
use crate::sound::dsp::*;

// ----- stone ---------------------------------------------------------------------------

/// The low modes of a great slab, as [`groan`] rings them: centre in Hz and
/// how narrow.
const GRATE: [(f32, f32); 4] = [(170.0, 3.0), (330.0, 3.0), (610.0, 3.0), (1040.0, 2.5)];

/// Stone dragged over stone, as loud as `going(t)`: the rumble of the
/// weight, the grind of the faces about `centre(t)` Hz, and the slab
/// sticking and giving at a rate that goes from `rate.0` to `rate.1` a
/// second. It never runs smooth.
pub(super) fn grind(
    d: &mut Dice,
    seconds: f32,
    centre: impl Fn(f32) -> f32,
    rate: (f32, f32),
    going: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let n = samples(seconds);
    let lurch = wander(d, seconds, 0.11);
    let judder = wander(d, seconds, 0.03);
    let moving = |t: f32, i: usize| going(t) * (0.75 + 0.25 * lurch[i]) * (0.8 + 0.2 * judder[i]);
    let rumble = band4(&brown(d, n), 45.0, 260.0);
    let raw = pink(d, n);
    let faces = sweep(&raw, Shape::BandPass, centre, |_| 1.0);
    let faces = lowpass4(&faces, 2200.0);
    let grate = groan(d, seconds, rate.0, rate.1, &GRATE);
    let mut l = Layers::new();
    for (mut layer, gain) in [(rumble, 0.6), (faces, 0.6), (grate, 0.8)] {
        normalize(&mut layer, 1.0);
        for (i, x) in layer.iter_mut().enumerate() {
            *x *= moving(time(i), i);
        }
        l.add_raw(&layer, 0.0, gain);
    }
    l.buf
}

/// A block of stone knocked or dropped: a few slab modes from `freq` up,
/// and the weight of it under them.
pub(super) fn block_down(d: &mut Dice, freq: f32, weight: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(freq, 0.08);
    l.add(&dull_knock(d, f, &SLAB, 0.09, 0.003, 2400.0), 0.0, 1.0);
    let low = (0.45 * freq).clamp(45.0, 160.0);
    l.add(&slump(d, low, low * 0.5, 0.05, 1100.0, 0.8), 0.0, weight);
    l.buf
}

/// Small stones let fall between `from` and `to` seconds, `n` of them, the
/// later ones fainter.
pub(super) fn pebbles(d: &mut Dice, l: &mut Layers, n: u32, from: f32, to: f32, gain: f32) {
    for _ in 0..n {
        let u: f32 = d.range(0.0, 1.0);
        let f = d.range(480.0, 1500.0);
        let stone = dull_knock(d, f, &SLAB, 0.04, 0.0015, 3000.0);
        let at = from + (to - from) * u.powf(1.3);
        l.add(&stone, at, gain * d.range(0.4, 1.0) * (1.0 - 0.7 * u));
    }
}

// ----- the Tomb Guardian ---------------------------------------------------------------

/// The modes of the whole of the Guardian, as its own weight rings them.
const TRUNK: [(f32, f32); 6] = [
    (62.0, 3.0),
    (108.0, 3.5),
    (171.0, 4.0),
    (287.0, 4.0),
    (452.0, 3.5),
    (740.0, 3.0),
];

/// The stone itself groaning under what it carries, as loud as `going(t)`:
/// it sticks and gives from `rate.0` to `rate.1` times a second, and each
/// give is felt through the length of it and in the floor. It is no voice:
/// no two gives come evenly, and what they ring agrees on no note.
pub(super) fn burden(
    d: &mut Dice,
    seconds: f32,
    rate: (f32, f32),
    going: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let lurch = wander(d, seconds, 0.13);
    let gives = groan(d, seconds, rate.0, rate.1, &TRUNK);
    // What the floor takes up, and what a small speaker still carries.
    let floor = band4(&gives, 40.0, 110.0);
    let body = band4(&gives, 125.0, 1500.0);
    let mut l = Layers::new();
    l.add(&body, 0.0, 1.0);
    l.add(&floor, 0.0, 0.15);
    drive(&mut l.buf, 2.0);
    for (i, x) in l.buf.iter_mut().enumerate() {
        *x *= going(time(i)) * (0.8 + 0.2 * lurch[i]);
    }
    l.buf
}

/// The Guardian waking on its slab: the seal of the tomb breaks, and after
/// a stillness the stone grinds round in two heaves, the second long and
/// groaning under its own weight, and a foot is set down that the floor
/// feels.
pub(super) fn notice_guardian(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&block_down(d, 150.0, 1.0), 0.0, 0.6);
    let first = d.range(0.46, 0.54);
    let pitch = d.vary(430.0, 0.1);
    let turn = |t: f32| bump(t, 0.0, 0.25, first);
    let still = d.range(0.26, 0.32);
    l.add(&grind(d, first, |_| pitch, (26.0, 38.0), turn), still, 0.4);
    l.add(&burden(d, first, (30.0, 36.0), turn), still, 0.5);
    let again = still + first + d.range(0.04, 0.1);
    let long = d.range(1.15, 1.3);
    // Hauled up to its height and held there, not swung through it.
    let haul = |t: f32| (t / 0.3).min((long - t) / 0.25).clamp(0.0, 1.0).powf(1.3);
    let turn = grind(
        d,
        long,
        |t| pitch * (0.9 - 0.25 * t / long),
        (34.0, 22.0),
        haul,
    );
    l.add(&turn, again, 0.5);
    l.add(&burden(d, long, (38.0, 26.0), haul), again, 1.0);
    let foot = again + long - 0.1;
    l.add(&slump(d, 88.0, 36.0, 0.13, 600.0, 0.6), foot, 0.7);
    l.add(&block_down(d, 118.0, 1.0), foot, 0.7);
    pebbles(d, &mut l, 7, foot + 0.05, foot + 0.6, 0.2);
    thick(l, 1.5, 3600.0)
}

/// The maul going up for a blow: stone hauled up over stone, groaning
/// harder the higher it gets, and the arm knocking home at the top.
pub(super) fn tell_guardian(d: &mut Dice) -> Vec<f32> {
    let long = d.range(0.78, 0.84);
    let pitch = d.vary(400.0, 0.08);
    let up = |t: f32| bump(t, -0.1, 0.85 * long, long);
    let lift = grind(
        d,
        long,
        |t| pitch * (1.0 + 0.5 * t / long),
        (28.0, 50.0),
        up,
    );
    let mut l = Layers::new();
    l.add(&lift, 0.0, 0.6);
    l.add(&burden(d, long, (27.0, 46.0), up), 0.0, 1.0);
    l.add(&block_down(d, 190.0, 0.8), long - 0.05, 0.6);
    thick(l, 1.6, 3600.0)
}

/// How long the Guardian hauls at its maul before a slam.
const HEAVE: f32 = 1.02;

/// The slam's warning: the maul's head dragged in over the floor, scraping,
/// louder and higher all the way, then off the floor with a knock.
pub(super) fn heave_guardian(d: &mut Dice) -> Vec<f32> {
    let off = HEAVE - 0.1;
    let pitch = d.vary(300.0, 0.06);
    let rising = |t: f32| {
        let u = (t / off).clamp(0.0, 1.0);
        let stop = ((off - t) / 0.04).clamp(0.0, 1.0);
        let start = (t / 0.06).clamp(0.0, 1.0);
        start * (0.2 + 0.8 * u.powf(2.5)) * stop
    };
    let drag = grind(
        d,
        off,
        |t| pitch * (1.0 + 1.6 * (t / off).powi(2)),
        (18.0, 70.0),
        rising,
    );
    let mut l = Layers::new();
    l.add(&block_down(d, 150.0, 0.5), 0.0, 0.25);
    l.add(&drag, 0.0, 0.7);
    // What hauls at it, groaning with the load.
    l.add(&burden(d, off, (24.0, 52.0), rising), 0.0, 1.0);
    // The edge of it, screeching a little as it bites.
    let bite = [(1150.0, 9.0), (1780.0, 11.0), (2600.0, 13.0)];
    let edge = chafe(d, off, 260.0, &bite, |t| rising(t).powi(2));
    l.add(&edge, 0.0, 0.25);
    l.add(&block_down(d, 170.0, 0.8), off, 0.7);
    pebbles(d, &mut l, 3, off, off + 0.1, 0.2);
    thick(l, 1.6, 4000.0)
}

/// The Guardian coming apart: a crack through it, then block upon block
/// down on the floor, the trunk among the first, and grit running on.
pub(super) fn death_guardian(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The crack.
    let f = d.vary(620.0, 0.08);
    l.add(&dull_knock(d, f, &SLAB, 0.06, 0.001, 5000.0), 0.0, 0.7);
    l.add(&block_down(d, 260.0, 0.8), 0.012, 0.6);
    // It leans, slowly, and groans as it goes.
    let trunk = d.range(0.94, 1.06);
    let going = |t: f32| bump(t, -0.1, 0.7 * trunk, trunk + 0.08);
    let lean = grind(d, trunk + 0.08, |_| 340.0, (40.0, 24.0), going);
    l.add(&lean, 0.05, 0.5);
    l.add(&burden(d, trunk + 0.08, (40.0, 25.0), going), 0.05, 0.9);
    // The trunk, and the floor taking it.
    l.add(&slump(d, 78.0, 34.0, 0.2, 800.0, 0.9), trunk, 0.6);
    l.add(&block_down(d, 115.0, 1.0), trunk + 0.004, 0.9);
    let after = burden(d, 1.1, (34.0, 16.0), |t| (1.0 - t / 1.1).powf(1.5));
    l.add(&after, trunk + 0.03, 0.8);
    // The rest of it, thinning out, the smaller the later.
    for _ in 0..d.int(12, 16) {
        let u: f32 = d.range(0.0, 1.0);
        let at = trunk - 0.1 + 1.15 * u.powf(1.5);
        let f = d.range(150.0, 260.0) * (1.0 + 1.4 * u);
        let stone = block_down(d, f, 0.7 * (1.0 - u));
        l.add(&stone, at, d.range(0.4, 0.75) * (1.0 - 0.5 * u));
    }
    let last = trunk + d.range(0.65, 0.8);
    l.add(&block_down(d, 170.0, 0.9), last, 0.8);
    // Dust and grit pouring after it.
    let pour = grains(d, 1.7, 160.0, (350.0, 2000.0), 0.006, |t| {
        bump(t, 0.0, 0.3, 1.7)
    });
    l.add(&pour, trunk - 0.05, 0.3);
    pebbles(d, &mut l, 8, trunk + 0.5, trunk + 1.6, 0.2);
    thick(l, 1.8, 5000.0)
}

/// A slam landing: a maul or two fists brought down on the floor, the
/// whole room jumping with it, and grit shaken out of the roof after.
pub(super) fn slam(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The floor giving under it.
    l.add(&slump(d, 92.0, 31.0, 0.16, 700.0, 0.7), 0.0, 1.0);
    let f = d.vary(105.0, 0.05);
    l.add(&dull_knock(d, f, &SLAB, 0.22, 0.005, 1300.0), 0.0, 0.6);
    // The flags cracked under the blow.
    let f = d.vary(330.0, 0.1);
    l.add(&dull_knock(d, f, &SLAB, 0.1, 0.0015, 2600.0), 0.0, 0.4);
    // The shock going out through the floor.
    let mut shock = band4(&brown(d, samples(1.0)), 28.0, 150.0);
    let shiver = wander(d, 1.0, 0.05);
    for (i, x) in shock.iter_mut().enumerate() {
        *x *= ad(time(i), 0.03, 0.22) * (0.7 + 0.3 * shiver[i]);
    }
    l.add(&shock, 0.02, 0.5);
    // What it shook loose.
    let grit = grains(d, 1.2, 120.0, (450.0, 2200.0), 0.005, |t| {
        bump(t, 0.0, 0.3, 1.2)
    });
    l.add(&grit, 0.12, 0.14);
    pebbles(d, &mut l, 9, 0.2, 1.25, 0.17);
    darken(&l, 3600.0)
}

// ----- the Bone Abbot ------------------------------------------------------------------

/// An empty skull chanting: narrow, round vowels, dry, and pressed from so
/// deep that every other beat of it catches, as in a throat-singer's.
fn abbot_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(410.0, 0.04), 70.0, 1.0),
            (d.vary(860.0, 0.04), 100.0, 1.1),
            (d.vary(1900.0, 0.04), 170.0, 0.4),
            (d.vary(2800.0, 0.04), 240.0, 0.2),
        ],
        open: d.range(0.4, 0.46),
        breath: d.range(0.25, 0.35),
        rough: d.range(0.65, 0.8),
        jitter: 0.01,
        band: (60.0, 3800.0),
    }
}

/// The vault under it: the dead below the floor, all bottom.
fn vault(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(82.0, 0.05), 40.0, 1.0),
            (d.vary(165.0, 0.05), 60.0, 0.6),
            (d.vary(410.0, 0.05), 110.0, 0.3),
            (d.vary(700.0, 0.05), 200.0, 0.12),
        ],
        open: 0.45,
        breath: 0.2,
        rough: 0.5,
        jitter: 0.012,
        band: (40.0, 900.0),
    }
}

/// The Abbot's chant: `keys` sung by the one voice, an octave under it by
/// the vault, and behind it by a choir of the dead who come in late and
/// will not agree: one a flat second over the note and one at the tritone,
/// so that it grates and never settles. All round the inside of the skull.
pub(super) fn chant(d: &mut Dice, keys: &[Key]) -> Vec<f32> {
    let at = |k: f32| keys.iter().map(|x| x.raised(k)).collect::<Vec<Key>>();
    let mut l = Layers::new();
    let throat = abbot_throat(d);
    l.add(&voice(d, &throat, keys), 0.0, 1.0);
    let throat = vault(d);
    l.add(&voice(d, &throat, &at(0.5)), 0.0, 0.4);
    for (k, gain) in [(1.06, 0.35), (std::f32::consts::SQRT_2, 0.4)] {
        let throat = abbot_throat(d);
        let late = d.range(0.015, 0.04);
        l.add(&voice(d, &throat, &at(k)), late, gain);
    }
    let mut out = helm(&l.buf, d.range(2.0, 2.3), 0.45);
    // The slack folds over a throat-singer's own, rattling some thirty times
    // a second: what makes it a thing of the dead and not a choir at prayer.
    let pace = wander(d, time(out.len()), 0.09);
    let mut phase = 0.0f32;
    for (x, w) in out.iter_mut().zip(pace) {
        phase = (phase + 33.0 * (1.0 + 0.2 * w) / SR).fract();
        *x *= 1.0 - 0.8 * (1.0 - (phase / 0.2).min(1.0) * (1.0 - phase).powf(0.7));
    }
    out
}

/// The Abbot lifting its head: the jaw falls open, there is a stillness,
/// and two long notes come up out of it, the second only a half step down
/// and opening wider.
pub(super) fn notice_abbot(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.05);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 73.0, 0.0, 0.2, 0.8),
        k(0.25, 73.0, 0.25, 0.9, 0.8),
        k(0.7, 73.0, 0.6, 1.0, 1.1),
        k(1.05, 73.0, 0.6, 1.0, 1.1),
        k(1.2, 69.0, 0.5, 0.95, 0.9),
        k(1.5, 69.0, 1.0, 1.0, 1.2),
        k(2.05, 69.0, 0.9, 1.0, 1.0),
        k(2.5, 67.0, 0.0, 0.5, 0.75),
    ];
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.16, 1.0);
    let f = d.vary(240.0, 0.08);
    l.add(&knock(d, f, 0.08, 0.003, 2200.0), 0.0, 0.45);
    for _ in 0..d.int(2, 4) {
        let f = d.range(900.0, 1700.0);
        l.add(&tick(d, f, 0.03), d.range(0.02, 0.16), d.range(0.15, 0.3));
    }
    thick(l, 2.2, 4500.0)
}

/// How long the Abbot's bolts take to gather.
const GATHER: f32 = 0.86;

/// The Abbot's bolts gathering: its jaw knocked open, one hollow note
/// climbing an octave, louder all the way, and the bones of it shaken
/// faster and faster by what it calls up, broken off short.
pub(super) fn gather_abbot(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.04);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 55.0, 0.0, 0.5, 0.8),
        k(0.08, 56.0, 0.2, 0.9, 0.9),
        k(0.4, 68.0, 0.55, 0.95, 1.1),
        k(0.72, 102.0, 1.0, 1.0, 1.4),
        k(GATHER - 0.03, 110.0, 1.0, 1.0, 1.5),
        k(GATHER, 110.0, 0.0, 0.9, 1.5),
    ];
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.0, 1.0);
    let f = d.vary(300.0, 0.08);
    l.add(&knock(d, f, 0.08, 0.002, 2600.0), 0.0, 0.35);
    l.add(&tick(d, 3.1 * f, 0.035), 0.004, 0.25);
    let shaken = patter(
        d,
        GATHER - 0.04,
        |u| 9.0 + 26.0 * u,
        1300.0,
        |u| 0.15 + 0.85 * u * u,
    );
    l.add(&shaken, 0.03, 0.25);
    thick(l, 1.8, 4500.0)
}

/// Ratios of a cracked bell's modes: the hum, the note, a minor third over
/// it, and what stands above them, none quite in tune.
const KNELL: [(f32, f32); 7] = [
    (0.5, 0.6),
    (1.0, 1.0),
    (1.19, 0.75),
    (1.52, 0.4),
    (2.03, 0.6),
    (2.71, 0.3),
    (3.94, 0.15),
];

/// The dead called up: a cracked bell tolled twice, and a low chant held
/// under it, swelling to where the floor breaks.
pub(super) fn toll_abbot(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(156.0, 0.04);
    let second = d.range(0.66, 0.72);
    for (at, gain) in [(0.0, 0.65), (second, 1.0)] {
        // The crack parts every mode in two that beat against each other.
        let partials: Vec<Partial> = KNELL
            .iter()
            .flat_map(|&(r, a)| [(r, a), (r * d.range(1.03, 1.06), 0.8 * a)])
            .map(|(r, a)| (f * r, 1.8 * r.powf(-0.6), a))
            .collect();
        let hit = strike(d, 0.003, 2600.0);
        l.add(&modal(&hit, &partials, 1.5), at, gain);
        // The tongue of it: iron as heavy as a man.
        l.add(&slump(d, 95.0, 50.0, 0.06, 700.0, 0.7), at, 0.4 * gain);
    }
    let p = d.vary(1.0, 0.04);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 65.0, 0.0, 0.6, 0.8),
        k(0.2, 65.0, 0.4, 0.95, 0.85),
        k(0.7, 65.0, 0.6, 0.95, 1.1),
        k(0.85, 69.0, 0.8, 0.95, 0.95),
        k(1.2, 69.0, 1.0, 1.0, 1.25),
        k(1.4, 69.0, 0.0, 0.8, 1.0),
    ];
    l.add(&chant(d, &keys), 0.0, 0.65);
    let mut out = thick(l, 2.0, 4500.0);
    // Damped as the dead come up, so that they are heard.
    shape(&mut out, |t| {
        if t < 1.4 {
            1.0
        } else {
            (-(t - 1.4) / 0.12).exp()
        }
    });
    out
}

/// Bones coming up out of the floor: the flags breaking, then a clatter
/// that thickens as they find each other, and joints snapping home.
pub(super) fn bones_rise(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&block_down(d, 160.0, 1.0), 0.0, 0.8);
    let grit = grains(d, 0.6, 150.0, (400.0, 2200.0), 0.005, |t| {
        bump(t, 0.0, 0.08, 0.6)
    });
    l.add(&grit, 0.0, 0.3);
    pebbles(d, &mut l, 5, 0.04, 0.4, 0.25);
    // Climbing in pitch as they stand, thicker toward the end.
    for _ in 0..d.int(26, 34) {
        let u: f32 = d.range(0.0, 1.0f32).sqrt();
        let f = (600.0 + 1500.0 * u) * d.range(0.75, 1.3);
        let t60 = d.range(0.02, 0.045);
        let bone = tick(d, f, t60);
        l.add(&bone, 0.08 + 0.75 * u, d.range(0.25, 0.6) * (0.5 + 0.5 * u));
    }
    for _ in 0..d.int(4, 6) {
        let f = d.range(180.0, 340.0);
        let long_bone = knock(d, f, 0.05, 0.003, 1500.0);
        l.add(&long_bone, d.range(0.1, 0.75), d.range(0.3, 0.5));
    }
    let mut at = d.range(0.84, 0.88);
    for _ in 0..3 {
        let f = d.range(420.0, 700.0);
        l.add(&knock(d, f, 0.05, 0.002, 3000.0), at, 0.7);
        l.add(&tick(d, 2.4 * f, 0.03), at, 0.5);
        at += d.range(0.06, 0.09);
    }
    darken(&l, 6000.0)
}

/// The Abbot's chant failing: the note sinks and cracks, the bones let go
/// of each other, and its crozier rings down on the stone among them.
pub(super) fn death_abbot(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 92.0, 0.0, 0.8, 1.2),
        k(0.05, 92.0, 1.0, 1.0, 1.4),
        k(0.45, 87.0, 1.0, 1.0, 1.25),
        k(0.95, 65.0, 0.85, 0.95, 1.0),
        k(1.4, 52.0, 0.6, 0.8, 0.85),
        k(1.9, 46.0, 0.0, 0.2, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.0, 1.0);
    let fall = d.range(1.15, 1.25);
    l.add(&body_fall(d, 108.0, 0.05, 1500.0), fall, 0.8);
    for _ in 0..d.int(24, 32) {
        let u: f32 = d.range(0.0, 1.0);
        let f = d.range(650.0, 2600.0);
        let t60 = d.range(0.02, 0.05);
        let bone = tick(d, f, t60);
        let gain = d.range(0.25, 0.6) * (1.0 - 0.6 * u);
        l.add(&bone, fall - 0.05 + 1.25 * u.powf(1.7), gain);
    }
    for _ in 0..d.int(4, 6) {
        let f = d.range(150.0, 300.0);
        let long_bone = knock(d, f, 0.06, 0.003, 1500.0);
        l.add(&long_bone, fall + d.range(0.0, 0.6), d.range(0.3, 0.5));
    }
    // The crozier, last down: three bounces and still.
    let (f, mut at) = (d.vary(330.0, 0.06), fall + d.range(0.4, 0.5));
    for gain in [0.45, 0.28, 0.16, 0.08] {
        l.add(&clank(d, f, 0.5, 3200.0), at, gain);
        at += d.range(0.16, 0.24);
    }
    thick(l, 1.6, 6000.0)
}

/// The Abbot alone: a line of its office gone over under what breath it
/// has, all on one note until the last falls.
pub(super) fn idle_abbot(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(65.0, 0.05);
    let mut keys = vec![key(0.0, p, 0.0, 0.3, 0.75)];
    let mut at = 0.0;
    let n = d.int(4, 6);
    for i in 0..n {
        let last = i + 1 == n;
        let hz = if last { 0.89 * p } else { p };
        let long = if last {
            d.range(0.6, 0.75)
        } else {
            d.range(0.24, 0.36)
        };
        let loud = d.range(0.7, 1.0);
        let mouth = d.range(0.85, 1.3);
        keys.push(key(at + 0.3 * long, hz, loud, 0.7, mouth));
        keys.push(key(at + 0.6 * long, hz, 0.9 * loud, 0.65, mouth));
        let hush = if last { 0.0 } else { 0.2 };
        keys.push(key(at + long, hz, hush, 0.4, 0.75));
        at += long;
    }
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.0, 1.0);
    thick(l, 1.8, 3800.0)
}

/// The crozier drawn back for a blow: one low note under the breath,
/// opening as the arm goes up, the arm's bones grating in their sockets,
/// and the shoulder locking at the top.
pub(super) fn tell_abbot(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(65.0, 0.05);
    let keys = [
        key(0.0, p, 0.0, 0.4, 0.75),
        key(0.15, p, 0.25, 0.9, 0.8),
        key(0.45, p, 0.7, 1.0, 1.0),
        key(0.62, 1.06 * p, 1.0, 1.0, 1.25),
        key(0.68, 1.06 * p, 1.0, 1.0, 1.3),
        key(0.73, 1.06 * p, 0.0, 0.9, 1.1),
    ];
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.0, 1.0);
    let sockets = patter(d, 0.6, |u| 7.0 + 16.0 * u, 850.0, |u| 0.3 + 0.7 * u);
    l.add(&sockets, 0.04, 0.3);
    let f = d.vary(330.0, 0.08);
    l.add(&knock(d, f, 0.06, 0.003, 2400.0), d.range(0.62, 0.65), 0.5);
    thick(l, 2.2, 4500.0)
}

// ----- the Broodmother -----------------------------------------------------------------

/// A rat's throat grown to the size of a cow's, and torn: no two pulses of
/// it alike, and none of its resonances narrow enough to whistle.
pub(super) fn brood_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(690.0, 0.06), 230.0, 1.0),
            (d.vary(1500.0, 0.06), 330.0, 0.95),
            (d.vary(2700.0, 0.05), 450.0, 0.65),
            (d.vary(3800.0, 0.05), 600.0, 0.3),
        ],
        open: d.range(0.38, 0.46),
        breath: d.range(0.2, 0.3),
        rough: d.range(0.9, 1.0),
        jitter: 0.06,
        band: (130.0, 5000.0),
    }
}

/// A Broodmother's screech along `keys`: the squeal itself, and louder than
/// it the same torn throat an octave down, too slow to blend into a note.
/// Under both is a chest the size of a cow's, `under` as loud, and spittle.
pub(super) fn screech(d: &mut Dice, keys: &[Key], under: f32, fury: f32) -> Vec<f32> {
    let throat = brood_throat(d);
    let low: Vec<Key> = keys.iter().map(|k| k.raised(0.5)).collect();
    let torn = great(d, &throat, &low, (0.55, under), fury);
    // The squeal gets out only as the low folds open: caught up in them it
    // is a scream with a growl in it, and beside them it would be a whistle.
    let mut squeal = voice(d, &throat, keys);
    let mut gap = 0.0f32;
    for (x, t) in squeal.iter_mut().zip(&torn) {
        gap = (0.993 * gap).max(t.abs());
        *x *= gap;
    }
    let mut l = Layers::new();
    l.add(&torn, 0.0, 1.0);
    l.add(&squeal, 0.0, 0.6);
    let wet = bubbles(d, time(l.buf.len()) - 0.12, |_| 24.0, |_| 420.0);
    l.add(&wet, 0.03, 0.2);
    l.buf
}

/// The Broodmother scenting the player: no growl first, as the brute has.
/// The screech is there at once, cracks, is torn out again higher and held,
/// and only then runs down into the wet of her throat.
pub(super) fn notice_broodmother(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.07);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 170.0, 0.0, 0.6, 1.0),
        k(0.1, 250.0, 0.9, 1.0, 1.25),
        k(0.3, 260.0, 0.9, 1.0, 1.3),
        k(0.38, 170.0, 0.3, 0.8, 1.0),
        k(0.5, 290.0, 1.0, 1.0, 1.35),
        k(1.0, 300.0, 1.0, 1.0, 1.4),
        k(1.25, 220.0, 0.75, 0.95, 1.15),
        k(1.5, 150.0, 0.45, 0.85, 0.95),
        k(1.75, 105.0, 0.0, 0.5, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&screech(d, &keys, 0.35, 1.0), 0.0, 1.0);
    thick(l, 1.7, 5000.0)
}

/// How long the Broodmother crouches before she springs.
const CROUCH: f32 = 0.68;

/// The Broodmother about to spring: teeth chattering, faster and faster,
/// into a screech that is still climbing when she leaves the floor.
pub(super) fn brace_broodmother(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.06);
    let mut keys = vec![key(0.0, 130.0 * p, 0.0, 0.7, 0.9)];
    let mut teeth = Layers::new();
    let (mut at, mut gap) = (0.0, 0.075);
    for i in 0..5 {
        let u = i as f32 / 5.0;
        let hz = (140.0 + 80.0 * u) * p;
        keys.push(key(at + 0.35 * gap, hz, 0.6 + 0.3 * u, 0.95, 1.0));
        keys.push(key(at + gap, 0.9 * hz, 0.2, 0.7, 0.9));
        let f = d.range(900.0, 1500.0);
        teeth.add(&tick(d, f, 0.025), at + 0.3 * gap, 0.5 + 0.5 * u);
        at += gap;
        gap *= 0.86;
    }
    keys.push(key(at + 0.08, 275.0 * p, 1.0, 1.0, 1.25));
    keys.push(key(CROUCH - 0.03, 330.0 * p, 1.0, 1.0, 1.4));
    keys.push(key(CROUCH, 330.0 * p, 0.0, 0.8, 1.35));
    let mut l = Layers::new();
    l.add(&screech(d, &keys, 0.5, 1.0), 0.0, 1.0);
    l.add(&teeth.buf, 0.0, 0.35);
    thick(l, 1.6, 5000.0)
}

/// The Broodmother calling her young: three shrieks, each higher and longer
/// than the last, as of something being skinned. Two voices of it a hair
/// apart and never still: it carries down every hole in the rock, and
/// nobody who hears it takes it for a bird.
pub(super) fn call_brood(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.05);
    let mut l = Layers::new();
    let mut at = 0.0;
    for (hz, long, loud) in [(470.0, 0.18, 0.7), (540.0, 0.2, 0.8), (620.0, 0.5, 1.0)] {
        let hz = hz * p * d.vary(1.0, 0.02);
        let keys = [
            key(0.0, 0.7 * hz, 0.0, 0.8, 1.1),
            key(0.2 * long, hz, 1.0, 1.0, 1.4),
            key(0.8 * long, 1.15 * hz, 1.0, 1.0, 1.6),
            key(long, 0.9 * hz, 0.0, 0.8, 1.3),
        ];
        l.add(&screech(d, &keys, 0.25, 1.0), at, loud);
        at += long + d.range(0.03, 0.05);
    }
    thick(l, 1.4, 5500.0)
}

/// The Broodmother slain: the screech breaks and runs down into a gurgle,
/// and all of her comes down on the stone, wet.
pub(super) fn death_broodmother(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 260.0, 0.0, 0.9, 1.1),
        k(0.05, 360.0, 1.0, 1.0, 1.4),
        k(0.3, 330.0, 1.0, 1.0, 1.3),
        k(0.36, 230.0, 0.45, 0.85, 1.0),
        k(0.44, 280.0, 0.95, 1.0, 1.2),
        k(0.85, 150.0, 0.7, 0.9, 0.95),
        k(1.25, 90.0, 0.4, 0.7, 0.85),
        k(1.7, 60.0, 0.0, 0.4, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&screech(d, &keys, 0.6, 1.0), 0.0, 1.0);
    let fall = d.range(0.72, 0.82);
    l.add(&body_fall(d, 88.0, 0.09, 1700.0), fall, 1.0);
    let after = fall + d.range(0.2, 0.28);
    l.add(&slump(d, 130.0, 65.0, 0.06, 1500.0, 1.1), after, 0.35);
    // What is left in her throat.
    let last = bubbles(d, 0.9, |u| 20.0 - 15.0 * u, |u| 330.0 - 120.0 * u);
    l.add(&last, fall + 0.1, 0.3);
    thick(l, 1.3, 5000.0)
}

/// The Broodmother rearing back to bite: spit sucked in through her teeth,
/// a snarl climbing after it, and the jaws knocked open at the top.
pub(super) fn tell_broodmother(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.07);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 125.0, 0.0, 0.0, 0.9),
        k(0.08, 125.0, 0.3, 0.2, 0.9),
        k(0.18, 135.0, 0.4, 0.9, 0.9),
        k(0.38, 175.0, 0.75, 1.0, 1.0),
        k(0.53, 235.0, 1.0, 1.0, 1.2),
        k(0.59, 230.0, 0.0, 0.9, 1.15),
    ];
    let mut l = Layers::new();
    l.add(&screech(d, &keys, 0.3, 0.95), 0.0, 1.0);
    let f = d.vary(1000.0, 0.1);
    l.add(&tick(d, f, 0.03), d.range(0.46, 0.5), 0.3);
    thick(l, 1.8, 4500.0)
}

/// The Broodmother in the dark: something wet cracked between her teeth,
/// two sniffs, a stillness as if she had caught a scent, and then a growl
/// from low in her belly that comes slowly and does not hurry to stop.
pub(super) fn idle_broodmother(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.07);
    let mut l = Layers::new();
    let mut at = 0.0;
    for gain in [0.5, 0.35] {
        let f = d.vary(330.0, 0.15);
        l.add(&knock(d, f, 0.05, 0.002, 2600.0), at, gain);
        l.add(&snap(d, 0.003, 700.0, 4000.0), at, 0.5 * gain);
        l.add(&bubbles(d, 0.12, |_| 40.0, |_| 480.0), at, 0.5 * gain);
        at += d.range(0.14, 0.2);
    }
    let throat = brood_throat(d);
    at += 0.1;
    for _ in 0..2 {
        let sniff = [
            key(0.0, 90.0, 0.0, 0.05, 0.9),
            key(0.07, 90.0, 1.0, 0.1, 1.1),
            key(0.13, 90.0, 0.0, 0.05, 1.2),
        ];
        l.add(&voice(d, &throat, &sniff), at, 0.2);
        at += d.range(0.17, 0.21);
    }
    at += d.range(0.2, 0.28);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let growl = [
        k(0.0, 76.0, 0.0, 0.5, 0.75),
        k(0.35, 80.0, 0.6, 0.9, 0.8),
        k(0.75, 92.0, 1.0, 0.95, 0.95),
        k(1.15, 86.0, 0.8, 0.9, 0.9),
        k(1.6, 68.0, 0.0, 0.5, 0.75),
    ];
    l.add(&screech(d, &growl, 0.5, 0.9), at, 1.0);
    thick(l, 2.4, 4000.0)
}

// ----- the Cave Troll ------------------------------------------------------------------

/// A throat like the mouth of a cave: every resonance of it low, the voice
/// hardly more than a slow beating.
pub(super) fn troll_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(290.0, 0.05), 80.0, 1.0),
            (d.vary(580.0, 0.05), 110.0, 0.8),
            (d.vary(1350.0, 0.05), 200.0, 0.3),
            (d.vary(2150.0, 0.05), 300.0, 0.14),
        ],
        open: d.range(0.42, 0.5),
        breath: d.range(0.2, 0.28),
        rough: d.range(0.4, 0.55),
        jitter: 0.02,
        band: (40.0, 2800.0),
    }
}

/// The Troll's chest under its voice: `seconds` of a rumble swelling to
/// `crest` and falling away.
pub(super) fn chest(d: &mut Dice, seconds: f32, crest: f32) -> Vec<f32> {
    let mut out = band4(&brown(d, samples(seconds)), 32.0, 140.0);
    shape(&mut out, |t| bump(t, 0.0, crest, seconds));
    out
}

/// The Troll seeing the player: it draws in half the air in the cave, and
/// bellows it back out of the bottom of itself, opening slowly, held until
/// stones come down, and let fall.
pub(super) fn notice_troll(d: &mut Dice) -> Vec<f32> {
    let throat = troll_throat(d);
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 42.0, 0.0, 0.0, 1.0),
        k(0.35, 42.0, 0.35, 0.0, 1.3),
        k(0.5, 42.0, 0.1, 0.3, 0.9),
        k(0.75, 46.0, 0.6, 1.0, 0.85),
        k(1.15, 62.0, 1.0, 1.0, 1.1),
        k(1.95, 64.0, 1.0, 1.0, 1.2),
        k(2.45, 50.0, 0.65, 0.95, 0.95),
        k(3.0, 36.0, 0.0, 0.7, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.67, 0.6), 0.85), 0.0, 1.0);
    l.add(&chest(d, 2.4 * s, 1.0 * s), 0.6 * s, 0.25);
    pebbles(d, &mut l, 7, 1.2, 2.9, 0.1);
    thick(l, 1.5, 2600.0)
}

/// The Troll about to run at the player: a roar with the jaws as wide as
/// they go, and its feet stamped twice, hard.
pub(super) fn brace_troll(d: &mut Dice) -> Vec<f32> {
    let throat = Throat {
        rough: d.range(0.68, 0.78),
        ..troll_throat(d)
    };
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 52.0, 0.0, 0.5, 1.1),
        k(0.08, 62.0, 0.9, 0.95, 1.45),
        k(0.3, 78.0, 1.0, 1.0, 1.8),
        k(0.62, 80.0, 1.0, 1.0, 1.8),
        k(0.76, 68.0, 0.55, 0.95, 1.5),
        k(0.86, 60.0, 0.0, 0.7, 1.2),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.67, 0.4), 1.0), 0.0, 1.0);
    l.add(&chest(d, 0.86, 0.3), 0.0, 0.3);
    for at in [d.range(0.22, 0.27), d.range(0.56, 0.61)] {
        l.add(&slump(d, 85.0, 38.0, 0.07, 800.0, 0.8), at, 0.45);
    }
    thick(l, 1.8, 4500.0)
}

/// The Troll's slam coming: a great breath hauled in, then a groan that
/// climbs as both fists go up, the rock on its back grating as it stretches.
/// Nothing like its roar: this one means get clear, not get aside.
pub(super) fn heave_troll(d: &mut Dice) -> Vec<f32> {
    let throat = troll_throat(d);
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 44.0, 0.0, 0.0, 1.0),
        k(0.16, 44.0, 0.6, 0.0, 1.25),
        k(0.32, 44.0, 0.55, 0.0, 1.4),
        k(0.4, 46.0, 0.35, 0.6, 0.9),
        k(0.55, 52.0, 0.75, 1.0, 0.95),
        k(0.95, 82.0, 1.0, 1.0, 1.4),
        k(1.05, 88.0, 1.0, 1.0, 1.5),
        k(1.09, 88.0, 0.0, 0.9, 1.4),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.67, 0.55), 0.6), 0.0, 1.0);
    let rock = grind(
        d,
        0.7,
        |t| 420.0 + 500.0 * t,
        (16.0, 44.0),
        |t| bump(t, 0.0, 0.55, 0.7),
    );
    l.add(&rock, 0.36, 0.5);
    darken(&l, 3800.0)
}

/// The Troll brought down: a groan sinking out of hearing, its knees, and
/// then the whole hill of it on the floor, stones rolling off.
pub(super) fn death_troll(d: &mut Dice) -> Vec<f32> {
    let throat = troll_throat(d);
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 66.0, 0.0, 0.8, 1.2),
        k(0.07, 68.0, 1.0, 1.0, 1.45),
        k(0.4, 60.0, 0.9, 1.0, 1.25),
        k(0.9, 47.0, 0.7, 0.95, 1.0),
        k(1.4, 36.0, 0.35, 0.75, 0.85),
        k(1.75, 30.0, 0.0, 0.4, 0.75),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.67, 0.3), 0.7), 0.0, 1.0);
    let knees = d.range(0.6, 0.7);
    l.add(&slump(d, 85.0, 38.0, 0.1, 700.0, 0.8), knees, 0.5);
    let body = d.range(1.25, 1.4);
    l.add(&slump(d, 70.0, 28.0, 0.16, 700.0, 0.9), body, 0.8);
    l.add(&body_fall(d, 84.0, 0.1, 1200.0), body, 0.9);
    l.add(&block_down(d, 120.0, 0.6), body + 0.006, 0.5);
    l.add(&chest(d, 0.9, 0.1), body, 0.4);
    for _ in 0..d.int(4, 6) {
        let f = d.range(180.0, 420.0);
        let stone = block_down(d, f, 0.5);
        l.add(&stone, body + d.range(0.1, 0.7), d.range(0.15, 0.35));
    }
    pebbles(d, &mut l, 7, body + 0.2, body + 1.1, 0.15);
    // The breath going out of it.
    let out = [
        key(0.0, 32.0, 0.0, 0.05, 0.9),
        key(0.25, 32.0, 0.5, 0.05, 0.95),
        key(1.0, 28.0, 0.0, 0.0, 0.8),
    ];
    l.add(&voice(d, &throat, &out), body + 0.3, 0.15);
    thick(l, 1.1, 4200.0)
}

/// The Troll's fist going up: a growl that climbs out of its chest until the
/// blow comes, hide and rock drawn tight over the shoulder.
pub(super) fn tell_troll(d: &mut Dice) -> Vec<f32> {
    let throat = troll_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 40.0, 0.0, 0.5, 0.85),
        k(0.2, 42.0, 0.3, 0.95, 0.9),
        k(0.55, 50.0, 0.65, 1.0, 1.05),
        k(0.78, 66.0, 1.0, 1.0, 1.45),
        k(0.86, 62.0, 0.0, 0.9, 1.2),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.67, 0.6), 0.75), 0.0, 1.0);
    let hide = chafe(d, 0.8, 120.0, &HIDE, |t| bump(t, 0.1, 0.7, 0.8));
    l.add(&hide, 0.0, 0.25);
    thick(l, 1.5, 4000.0)
}

/// The Troll with nothing to kill: a breath hauled in, and let out over a
/// growl so low that it comes apart into its beats.
pub(super) fn idle_troll(d: &mut Dice) -> Vec<f32> {
    let throat = troll_throat(d);
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.08);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 34.0, 0.0, 0.0, 1.0),
        k(0.6, 34.0, 0.4, 0.1, 1.2),
        k(1.0, 34.0, 0.05, 0.2, 0.9),
        k(1.5, 36.0, 0.9, 0.95, 0.9),
        k(2.2, 35.0, 1.0, 0.95, 1.0),
        k(3.1, 29.0, 0.0, 0.6, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.75, 0.5), 0.5), 0.0, 1.0);
    darken(&l, 3200.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::{
        combat::Feat,
        sound::dsp::{SR, band4, highpass4},
    };

    const BOSSES: [SoundId; 40] = [
        SoundId::NoticeGuardian,
        SoundId::TellGuardian,
        SoundId::HeaveGuardian,
        SoundId::DeathGuardian,
        SoundId::Slam,
        SoundId::NoticeAbbot,
        SoundId::GatherAbbot,
        SoundId::TollAbbot,
        SoundId::BonesRise,
        SoundId::DeathAbbot,
        SoundId::IdleAbbot,
        SoundId::NoticeBroodmother,
        SoundId::BraceBroodmother,
        SoundId::CallBrood,
        SoundId::DeathBroodmother,
        SoundId::NoticeTroll,
        SoundId::BraceTroll,
        SoundId::HeaveTroll,
        SoundId::DeathTroll,
        SoundId::TellLord,
        SoundId::IdleLord,
        SoundId::TellAbbot,
        SoundId::TellBroodmother,
        SoundId::IdleBroodmother,
        SoundId::TellTroll,
        SoundId::IdleTroll,
        SoundId::NoticeGolem,
        SoundId::TellGolem,
        SoundId::DeathGolem,
        SoundId::IdleGolem,
        SoundId::HeaveGolem,
        SoundId::StokeGolem,
        SoundId::NoticeDrake,
        SoundId::TellDrake,
        SoundId::DeathDrake,
        SoundId::IdleDrake,
        SoundId::BraceDrake,
        SoundId::InhaleDrake,
        SoundId::BreathDrake,
        SoundId::CallDrake,
    ];

    fn energy(xs: &[f32]) -> f32 {
        xs.iter().map(|x| x * x).sum()
    }

    /// The shape of a sound: how much of it lies in each of eight bands from
    /// bass to hiss, in each quarter of its length.
    fn outline(xs: &[f32]) -> Vec<f32> {
        const EDGES: [f32; 9] = [
            30.0, 80.0, 160.0, 320.0, 500.0, 800.0, 1400.0, 2600.0, 7000.0,
        ];
        let mut out = Vec::new();
        for edge in EDGES.windows(2) {
            let band = band4(xs, edge[0], edge[1]);
            let quarter = band.len().div_ceil(4);
            out.extend(band.chunks(quarter).map(|q| energy(q).sqrt()));
        }
        let whole = energy(&out).sqrt();
        out.iter().map(|x| x / whole).collect()
    }

    /// How far apart two outlines are: 0 for the same, 1 for nothing in
    /// common.
    fn apart(a: &[f32], b: &[f32]) -> f32 {
        1.0 - a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>()
    }

    /// How far apart `a` and `b` are, over every variant of each.
    fn between(a: &[Vec<f32>], b: &[Vec<f32>]) -> f32 {
        let all: f32 = a.iter().flat_map(|x| b.iter().map(|y| apart(x, y))).sum();
        all / (a.len() * b.len()) as f32
    }

    #[test]
    fn nothing_they_do_fizzes() {
        for id in BOSSES {
            for v in 0..id.variants() {
                let xs = id.render(v);
                let top = energy(&highpass4(&xs, 8000.0));
                let all = energy(&xs);
                assert!(top < 0.002 * all, "{id:?} {v}: {}", top / all);
            }
        }
    }

    #[test]
    fn none_of_them_is_taken_for_the_brute_or_the_lord_or_for_another() {
        use SoundId::*;
        let roles: [&[SoundId]; 4] = [
            &[
                NoticeBrute,
                NoticeLord,
                NoticeGuardian,
                NoticeAbbot,
                NoticeBroodmother,
                NoticeTroll,
                NoticeGolem,
                NoticeDrake,
            ],
            &[
                DeathBrute,
                DeathLord,
                DeathGuardian,
                DeathAbbot,
                DeathBroodmother,
                DeathTroll,
                DeathGolem,
                DeathDrake,
            ],
            // What each does before something worse than a blow.
            &[
                BraceBrute,
                BraceLord,
                HeaveGuardian,
                GatherAbbot,
                TollAbbot,
                BraceBroodmother,
                CallBrood,
                BraceTroll,
                HeaveGolem,
                StokeGolem,
                BraceDrake,
                InhaleDrake,
                CallDrake,
            ],
            // What each does before a plain blow.
            &[
                TellHeavy,
                TellLord,
                TellGuardian,
                TellAbbot,
                TellBroodmother,
                TellTroll,
                TellGolem,
                TellDrake,
            ],
        ];
        for role in roles {
            let shapes: Vec<Vec<Vec<f32>>> = role
                .iter()
                .map(|id| (0..id.variants()).map(|v| outline(&id.render(v))).collect())
                .collect();
            for (i, a) in shapes.iter().enumerate() {
                // The brute's and the lord's, listed first, are near kin.
                for (j, b) in shapes.iter().enumerate().skip(2.max(i + 1)) {
                    // Much further from each other than the variants of
                    // either are among themselves.
                    let own = between(a, a).max(between(b, b));
                    let far = between(a, b);
                    let pair = (role[i], role[j]);
                    assert!(far > 3.0 * own && far > 0.05, "{pair:?}: {far} {own}");
                }
            }
        }
    }

    #[test]
    fn a_warning_lasts_as_long_as_its_windup_and_grows() {
        use crate::combat::EnemyKind::*;
        for (kind, feat) in [
            (TombGuardian, Feat::Slam),
            (BoneAbbot, Feat::Spell),
            (BoneAbbot, Feat::Summons),
            (Broodmother, Feat::Summons),
            (CaveTroll, Feat::Slam),
            (CinderDrake, Feat::Summons),
            (CinderDrake, Feat::Breath),
            (Imp, Feat::Lob),
            (Imp, Feat::Blink),
            (SlagGolem, Feat::Slam),
            (SlagGolem, Feat::Lob),
            (Mourner, Feat::Keen),
            (Grub, Feat::Dive),
            (Grub, Feat::Erupt),
        ] {
            let windup = kind.feat_windup(feat).unwrap();
            let call = match feat {
                Feat::Slam => kind.slam().unwrap().tell,
                Feat::Spell => kind.spell().unwrap().tell,
                Feat::Summons => kind.summons().unwrap().tell,
                Feat::Lob => kind.lob().unwrap().tell,
                Feat::Hook => kind.hook().unwrap().tell,
                Feat::Blink => kind.blink().unwrap().tell,
                Feat::Keen => kind.keen().unwrap().tell,
                Feat::Dive => kind.burrow().unwrap().dive,
                Feat::Erupt => kind.burrow().unwrap().tell,
                Feat::Breath => kind.breath().unwrap().tell,
            };
            for v in 0..call.id.variants() {
                let xs = call.id.render(v);
                let seconds = xs.len() as f32 / SR;
                let at = format!("{:?} {v}", call.id);
                // Heard from the start of the windup to its end; what runs
                // on past it is the tail dying away.
                assert!(seconds > 0.85 * windup, "{at}: {seconds} of {windup}");
                let end = ((windup * SR) as usize).min(xs.len());
                assert!(energy(&xs[end..]) < 0.08 * energy(&xs), "{at}: runs on");
                // Louder in its second half than in its first: it says how
                // near the thing is.
                let half = end / 2;
                let (first, last) = (energy(&xs[..half]), energy(&xs[half..end]));
                assert!(last > 1.3 * first, "{at}: {first} then {last}");
            }
        }
    }

    #[test]
    fn a_boss_sounds_bigger_than_anything_ordinary() {
        use crate::{bestiary::EnemyKind, sound::tier};
        let (great, small): (Vec<_>, Vec<_>) =
            EnemyKind::ALL.into_iter().partition(|k| k.is_boss_tier());
        // Some of it far down, where size is felt (least in the Broodmother,
        // who screeches), and more where a small speaker still has it.
        let weight = |id: SoundId| {
            let share = |xs: &[f32], lo, hi| energy(&band4(xs, lo, hi)) / energy(xs);
            let n = id.variants();
            let all = (0..n).map(|v| {
                let xs = id.render(v);
                (share(&xs, 20.0, 120.0), share(&xs, 120.0, 500.0))
            });
            let (low, body) = all.fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
            (low / n as f32, body / n as f32)
        };
        for &boss in &great {
            let voice = boss.def().voice;
            let (low, body) = weight(voice.notice);
            assert!(low > 0.04 && body > 0.2, "{boss:?}: {low} {body}");
            for &other in &small {
                let lesser = other.def().voice;
                let pair = (boss, other);
                assert!(tier(voice.notice) > tier(lesser.notice), "{pair:?}");
                assert!(tier(voice.tell.id) > tier(lesser.tell.id), "{pair:?}");
                // Nothing it says is borrowed from something smaller.
                for (a, b) in [
                    (voice.notice, lesser.notice),
                    (voice.tell.id, lesser.tell.id),
                    (voice.hurt.id, lesser.hurt.id),
                    (voice.idle.id, lesser.idle.id),
                    (voice.death, lesser.death),
                ] {
                    assert_ne!(a, b, "{pair:?}");
                }
            }
        }
    }

    #[test]
    fn a_boss_draws_back_as_long_as_its_blow_takes_and_grows() {
        use crate::bestiary::EnemyKind;
        for kind in EnemyKind::ALL.into_iter().filter(|k| k.is_boss_tier()) {
            let (id, windup) = (kind.def().voice.tell.id, kind.def().stats.windup);
            for v in 0..id.variants() {
                let xs = id.render(v);
                let end = ((windup * SR) as usize).min(xs.len());
                assert!(end as f32 / SR > 0.85 * windup, "{id:?} {v}: short");
                assert!(
                    energy(&xs[end..]) < 0.08 * energy(&xs),
                    "{id:?} {v}: runs on"
                );
                let (first, last) = (energy(&xs[..end / 2]), energy(&xs[end / 2..end]));
                assert!(last > 1.3 * first, "{id:?} {v}: {first} then {last}");
            }
        }
    }

    #[test]
    fn a_troll_roars_at_once_and_heaves_slowly() {
        // Its roar means a charge and its heave a slam, and they are got
        // out of differently: told apart well before either comes.
        let early = |id: SoundId| {
            let n = id.variants();
            let share = |xs: Vec<f32>| energy(&xs[..xs.len() / 3]) / energy(&xs);
            (0..n).map(|v| share(id.render(v))).sum::<f32>() / n as f32
        };
        let (roar, heave) = (early(SoundId::BraceTroll), early(SoundId::HeaveTroll));
        assert!(roar > 2.0 * heave, "{roar} {heave}");
    }

    #[test]
    fn a_slam_is_the_heaviest_blow_there_is_with_grit_after_it() {
        let (slam, crash) = (mean(SoundId::Slam), mean(SoundId::Crash));
        assert!(slam.low > 0.85 && slam.high < 0.02, "{slam:?}");
        assert!(slam.centroid < crash.centroid, "{slam:?} {crash:?}");
        assert!(slam.seconds > crash.seconds + 0.2, "{slam:?} {crash:?}");
        for v in 0..SoundId::Slam.variants() {
            let xs = SoundId::Slam.render(v);
            // Most of it is the blow, in the first quarter of a second...
            let blow = (0.25 * SR) as usize;
            assert!(energy(&xs[..blow]) > 0.5 * energy(&xs), "{v}");
            // ...and what is left after it is stones and not the boom.
            let late = &xs[(0.7 * SR) as usize..];
            let grit = energy(&band4(late, 300.0, 3000.0));
            assert!(grit > 0.5 * energy(late), "{v}: {}", grit / energy(late));
        }
    }

    #[test]
    fn each_is_made_of_its_own_stuff() {
        let (guardian, abbot, brood, troll) = (
            mean(SoundId::NoticeGuardian),
            mean(SoundId::NoticeAbbot),
            mean(SoundId::NoticeBroodmother),
            mean(SoundId::NoticeTroll),
        );
        // Stone: weight more than anything.
        assert!(guardian.low > 0.5, "{guardian:?}");
        // A hollow voice with a vault under it, and nothing torn on top: it
        // is dread and not rage.
        assert!(abbot.low > 0.2 && abbot.high < 0.05, "{abbot:?}");
        assert!(abbot.low < guardian.low.min(troll.low), "{abbot:?}");
        // A rat's squeal, but nothing like as small.
        let rat = mean(SoundId::NoticeRat);
        assert!(brood.centroid < 0.7 * rat.centroid, "{brood:?} {rat:?}");
        assert!(brood.seconds > 2.0 * rat.seconds, "{brood:?} {rat:?}");
        assert!(brood.centroid > 1.2 * mean(SoundId::NoticeBrute).centroid);
        // The bulk of a cow under it, in all she does but her call.
        for id in [
            SoundId::NoticeBroodmother,
            SoundId::TellBroodmother,
            SoundId::BraceBroodmother,
            SoundId::IdleBroodmother,
        ] {
            assert!(mean(id).low > 0.2, "{id:?}: {:?}", mean(id));
        }
        // Her call is the shrillest thing she does.
        for id in [SoundId::NoticeBroodmother, SoundId::BraceBroodmother] {
            assert!(mean(SoundId::CallBrood).centroid > 1.1 * mean(id).centroid);
        }
        // The lowest voice in the dungeon.
        for id in [SoundId::NoticeBrute, SoundId::NoticeLord] {
            assert!(troll.centroid < 0.8 * mean(id).centroid, "{troll:?}");
        }
    }
}
