//! The sub-bosses and the bosses of the deeper strata: the Tomb Guardian
//! and the Bone Abbot of the Crypt, the Broodmother and the Cave Troll of
//! the Caves.
//!
//! Each is made of something else. The Guardian has no throat at all: it is
//! slabs grinding, grit and falling blocks. The Abbot chants out of an
//! empty skull, two hollow notes a fifth apart. The Broodmother squeals as
//! a rat does, with a body the size of a cow under it. The Troll is a
//! throat like a cave, lower than anything else that breathes here.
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

/// The Guardian turning on its slab: stone grinding round in two heaves, as
/// a lid is shifted off a tomb, and a foot of stone set down.
pub(super) fn notice_guardian(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&block_down(d, 210.0, 0.7), 0.0, 0.5);
    let first = d.range(0.42, 0.5);
    let pitch = d.vary(560.0, 0.1);
    let turn = grind(
        d,
        first,
        |_| pitch,
        (26.0, 38.0),
        |t| bump(t, 0.0, 0.2, first),
    );
    l.add(&turn, 0.03, 0.7);
    let again = first + d.range(0.08, 0.14);
    let long = d.range(0.62, 0.72);
    let turn = grind(
        d,
        long,
        |t| pitch * (0.9 - 0.25 * t / long),
        (34.0, 20.0),
        |t| bump(t, 0.0, 0.3, long),
    );
    l.add(&turn, again, 1.0);
    let foot = again + long - 0.08;
    l.add(&block_down(d, 130.0, 1.0), foot, 0.8);
    pebbles(d, &mut l, 5, foot + 0.04, foot + 0.4, 0.2);
    darken(&l, 3600.0)
}

/// The maul going up for a blow: one short grate of stone on stone,
/// climbing, and the arm knocking home at the top.
pub(super) fn tell_guardian(d: &mut Dice) -> Vec<f32> {
    let long = d.range(0.6, 0.68);
    let pitch = d.vary(520.0, 0.08);
    let lift = grind(
        d,
        long,
        |t| pitch * (1.0 + 0.8 * t / long),
        (30.0, 62.0),
        |t| bump(t, 0.0, 0.8 * long, long),
    );
    let mut l = Layers::new();
    l.add(&lift, 0.0, 1.0);
    l.add(&block_down(d, 300.0, 0.4), long - 0.05, 0.5);
    darken(&l, 3600.0)
}

/// How long the Guardian hauls at its maul before a slam.
const HEAVE: f32 = 1.02;

/// The slam's warning: the maul's head dragged in over the floor, scraping,
/// louder and higher all the way, then off the floor with a knock.
pub(super) fn heave_guardian(d: &mut Dice) -> Vec<f32> {
    let off = HEAVE - 0.1;
    let pitch = d.vary(360.0, 0.06);
    let rising = |t: f32| {
        let u = (t / off).clamp(0.0, 1.0);
        let stop = ((off - t) / 0.04).clamp(0.0, 1.0);
        let start = (t / 0.06).clamp(0.0, 1.0);
        start * (0.2 + 0.8 * u.powf(2.5)) * stop
    };
    let drag = grind(
        d,
        off,
        |t| pitch * (1.0 + 2.2 * (t / off).powi(2)),
        (18.0, 70.0),
        rising,
    );
    let mut l = Layers::new();
    l.add(&block_down(d, 150.0, 0.5), 0.0, 0.25);
    l.add(&drag, 0.0, 1.0);
    // The edge of it, screeching a little as it bites.
    let bite = [(1150.0, 9.0), (1780.0, 11.0), (2600.0, 13.0)];
    let edge = chafe(d, off, 260.0, &bite, |t| rising(t).powi(2));
    l.add(&edge, 0.0, 0.3);
    l.add(&block_down(d, 240.0, 0.6), off, 0.7);
    pebbles(d, &mut l, 3, off, off + 0.1, 0.2);
    darken(&l, 4000.0)
}

/// The Guardian coming apart: a crack through it, then block upon block
/// down on the floor, the trunk among the first, and grit running on.
pub(super) fn death_guardian(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The crack.
    let f = d.vary(620.0, 0.08);
    l.add(&dull_knock(d, f, &SLAB, 0.06, 0.001, 5000.0), 0.0, 0.7);
    l.add(&block_down(d, 260.0, 0.8), 0.012, 0.6);
    // It leans, and grinds as it goes.
    let lean = grind(d, 0.5, |_| 380.0, (40.0, 22.0), |t| bump(t, 0.0, 0.3, 0.5));
    l.add(&lean, 0.05, 0.6);
    // The trunk.
    let trunk = d.range(0.42, 0.52);
    l.add(&slump(d, 78.0, 34.0, 0.16, 800.0, 0.9), trunk, 1.0);
    l.add(&block_down(d, 115.0, 1.0), trunk + 0.004, 0.8);
    // The rest of it, thinning out, the smaller the later.
    for _ in 0..d.int(12, 16) {
        let u: f32 = d.range(0.0, 1.0);
        let at = trunk - 0.1 + 1.15 * u.powf(1.5);
        let f = d.range(150.0, 260.0) * (1.0 + 1.4 * u);
        let stone = block_down(d, f, 0.7 * (1.0 - u));
        l.add(&stone, at, d.range(0.3, 0.6) * (1.0 - 0.6 * u));
    }
    let last = trunk + d.range(0.65, 0.8);
    l.add(&block_down(d, 170.0, 0.9), last, 0.45);
    // Dust and grit pouring after it.
    let pour = grains(d, 1.7, 160.0, (350.0, 2000.0), 0.006, |t| {
        bump(t, 0.0, 0.3, 1.7)
    });
    l.add(&pour, trunk - 0.05, 0.3);
    pebbles(d, &mut l, 8, trunk + 0.5, trunk + 1.6, 0.2);
    thick(l, 1.3, 5000.0)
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

/// An empty skull chanting: narrow, round vowels, dry, with hardly any
/// growl in them.
fn abbot_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(450.0, 0.04), 60.0, 1.0),
            (d.vary(830.0, 0.04), 80.0, 0.8),
            (d.vary(2250.0, 0.04), 150.0, 0.4),
            (d.vary(3050.0, 0.04), 220.0, 0.2),
        ],
        open: d.range(0.42, 0.5),
        breath: d.range(0.35, 0.45),
        rough: d.range(0.1, 0.2),
        jitter: 0.008,
        band: (80.0, 4200.0),
    }
}

/// The Abbot's chant: `keys` sung twice at once, the second voice a fifth
/// over the first and further back, both round the inside of the skull.
pub(super) fn chant(d: &mut Dice, keys: &[Key]) -> Vec<f32> {
    let mut l = Layers::new();
    let throat = abbot_throat(d);
    l.add(&voice(d, &throat, keys), 0.0, 1.0);
    let over: Vec<Key> = keys.iter().map(|k| k.raised(1.5)).collect();
    let throat = abbot_throat(d);
    l.add(&voice(d, &throat, &over), 0.0, 0.45);
    helm(&l.buf, d.range(2.2, 2.7), 0.5)
}

/// The Abbot lifting its head: the jaw falls open, and two long notes come
/// out of it, the second a step down.
pub(super) fn notice_abbot(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.05);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 98.0, 0.0, 0.2, 0.8),
        k(0.12, 98.0, 0.6, 0.85, 0.85),
        k(0.35, 98.0, 1.0, 0.95, 1.15),
        k(0.78, 98.0, 0.9, 0.95, 1.1),
        k(0.88, 87.0, 0.6, 0.9, 0.85),
        k(1.05, 87.0, 0.95, 0.95, 1.0),
        k(1.5, 87.0, 0.7, 0.85, 0.9),
        k(1.95, 85.0, 0.0, 0.3, 0.75),
    ];
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.1, 1.0);
    let f = d.vary(300.0, 0.08);
    l.add(&knock(d, f, 0.08, 0.003, 2200.0), 0.0, 0.45);
    for _ in 0..d.int(2, 4) {
        let f = d.range(900.0, 1700.0);
        l.add(&tick(d, f, 0.03), d.range(0.02, 0.16), d.range(0.15, 0.3));
    }
    darken(&l, 5000.0)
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
        k(0.0, 98.0, 0.0, 0.5, 0.8),
        k(0.08, 100.0, 0.2, 0.9, 0.9),
        k(0.4, 124.0, 0.55, 0.95, 1.1),
        k(0.72, 184.0, 1.0, 1.0, 1.4),
        k(GATHER - 0.03, 196.0, 1.0, 1.0, 1.5),
        k(GATHER, 196.0, 0.0, 0.9, 1.5),
    ];
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.0, 1.0);
    let f = d.vary(300.0, 0.08);
    l.add(&knock(d, f, 0.08, 0.002, 2600.0), 0.0, 0.5);
    l.add(&tick(d, 3.1 * f, 0.035), 0.004, 0.45);
    let shaken = patter(
        d,
        GATHER - 0.04,
        |u| 9.0 + 26.0 * u,
        1300.0,
        |u| 0.15 + 0.85 * u * u,
    );
    l.add(&shaken, 0.03, 0.35);
    darken(&l, 5000.0)
}

/// Ratios of a cracked handbell's modes: the hum, the note, a minor third
/// over it, and what stands above them, none quite in tune.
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
    let f = d.vary(262.0, 0.04);
    let second = d.range(0.66, 0.72);
    for (at, gain) in [(0.0, 0.65), (second, 1.0)] {
        let partials: Vec<Partial> = KNELL
            .iter()
            .map(|&(r, a)| {
                (
                    f * r * d.vary(1.0, 0.004),
                    1.5 * r.powf(-0.7) * d.vary(1.0, 0.1),
                    a * d.vary(1.0, 0.15),
                )
            })
            .collect();
        let hit = strike(d, 0.002, 3200.0);
        l.add(&modal(&hit, &partials, 1.5), at, gain);
    }
    let p = d.vary(1.0, 0.04);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 73.0, 0.0, 0.6, 0.8),
        k(0.2, 73.0, 0.4, 0.95, 0.85),
        k(0.7, 73.0, 0.6, 0.95, 1.1),
        k(0.85, 82.0, 0.8, 0.95, 0.95),
        k(1.2, 82.0, 1.0, 1.0, 1.25),
        k(1.4, 82.0, 0.0, 0.8, 1.0),
    ];
    l.add(&chant(d, &keys), 0.0, 0.8);
    let mut out = darken(&l, 4500.0);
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
        k(0.0, 131.0, 0.0, 0.8, 1.2),
        k(0.05, 131.0, 1.0, 1.0, 1.4),
        k(0.35, 123.0, 0.9, 0.95, 1.25),
        k(0.7, 87.0, 0.7, 0.8, 1.0),
        k(1.0, 58.0, 0.4, 0.5, 0.85),
        k(1.35, 46.0, 0.0, 0.1, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.0, 1.0);
    let fall = d.range(0.75, 0.85);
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
    let p = d.vary(82.0, 0.05);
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
    darken(&l, 3800.0)
}

// ----- the Broodmother -----------------------------------------------------------------

/// A rat's throat grown to the size of a cow's: a squeal still, but a wide,
/// ragged one with spittle in it.
pub(super) fn brood_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(690.0, 0.06), 160.0, 1.0),
            (d.vary(1500.0, 0.06), 240.0, 0.9),
            (d.vary(2700.0, 0.05), 330.0, 0.55),
            (d.vary(3800.0, 0.05), 450.0, 0.25),
        ],
        open: d.range(0.42, 0.5),
        breath: d.range(0.2, 0.3),
        rough: d.range(0.35, 0.5),
        jitter: 0.025,
        band: (170.0, 5000.0),
    }
}

/// The bulk behind the squeal: `keys` again far down in the chest, as slack
/// and wet as the squeal is tight.
pub(super) fn belly(d: &mut Dice, keys: &[Key], down: f32) -> Vec<f32> {
    let throat = Throat {
        formants: [
            (d.vary(330.0, 0.05), 90.0, 1.0),
            (d.vary(640.0, 0.05), 120.0, 0.7),
            (d.vary(1500.0, 0.05), 220.0, 0.25),
            (d.vary(2300.0, 0.05), 300.0, 0.1),
        ],
        open: 0.55,
        breath: 0.35,
        rough: 0.6,
        jitter: 0.03,
        band: (60.0, 2600.0),
    };
    let low: Vec<Key> = keys.iter().map(|k| k.raised(down)).collect();
    voice(d, &throat, &low)
}

/// The Broodmother scenting the player: a grunt of a squeal, then a long
/// screech thrown up and torn off, her chest going under both.
pub(super) fn notice_broodmother(d: &mut Dice) -> Vec<f32> {
    let throat = brood_throat(d);
    let p = d.vary(1.0, 0.07);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 210.0, 0.0, 0.6, 0.85),
        k(0.05, 250.0, 0.7, 0.95, 0.95),
        k(0.15, 270.0, 0.6, 0.95, 1.0),
        k(0.22, 230.0, 0.12, 0.6, 0.9),
        k(0.32, 290.0, 0.8, 1.0, 1.05),
        k(0.5, 390.0, 1.0, 1.0, 1.25),
        k(0.85, 365.0, 0.95, 1.0, 1.2),
        k(1.08, 270.0, 0.5, 0.9, 1.0),
        k(1.25, 200.0, 0.0, 0.5, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&belly(d, &keys, 0.25), 0.0, 0.6);
    l.add(&bubbles(d, 0.9, |_| 15.0, |_| 380.0), 0.2, 0.15);
    darken(&l, 5500.0)
}

/// How long the Broodmother crouches before she springs.
const CROUCH: f32 = 0.68;

/// The Broodmother about to spring: teeth chattering, faster and faster,
/// into a screech that is still climbing when she leaves the floor.
pub(super) fn brace_broodmother(d: &mut Dice) -> Vec<f32> {
    let throat = brood_throat(d);
    let p = d.vary(1.0, 0.06);
    let mut keys = vec![key(0.0, 240.0 * p, 0.0, 0.7, 0.9)];
    let (mut at, mut gap) = (0.0, 0.075);
    for i in 0..5 {
        let u = i as f32 / 5.0;
        let hz = (260.0 + 120.0 * u) * p;
        keys.push(key(at + 0.35 * gap, hz, 0.6 + 0.3 * u, 0.95, 1.05));
        keys.push(key(at + gap, 0.92 * hz, 0.15, 0.7, 0.95));
        at += gap;
        gap *= 0.86;
    }
    keys.push(key(at + 0.08, 440.0 * p, 1.0, 1.0, 1.25));
    keys.push(key(CROUCH - 0.04, 520.0 * p, 1.0, 1.0, 1.4));
    keys.push(key(CROUCH, 520.0 * p, 0.0, 0.8, 1.35));
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&belly(d, &keys, 0.25), 0.0, 0.45);
    // Claws taking hold.
    for _ in 0..3 {
        let f = d.range(1100.0, 1900.0);
        l.add(&tick(d, f, 0.02), d.range(0.05, 0.4), 0.25);
    }
    darken(&l, 5500.0)
}

/// The Broodmother calling her young: three shrill cries, each higher and
/// longer than the last, thin enough to carry down every hole in the rock.
pub(super) fn call_brood(d: &mut Dice) -> Vec<f32> {
    let throat = Throat {
        rough: 0.15,
        jitter: 0.015,
        ..brood_throat(d)
    };
    let p = d.vary(1.0, 0.05);
    let mut l = Layers::new();
    let mut at = 0.0;
    for (hz, long, loud) in [(560.0, 0.18, 0.75), (640.0, 0.2, 0.85), (740.0, 0.42, 1.0)] {
        let hz = hz * p * d.vary(1.0, 0.02);
        let keys = [
            key(0.0, 0.75 * hz, 0.0, 0.8, 1.0),
            key(0.25 * long, hz, 1.0, 1.0, 1.2),
            key(0.7 * long, 1.18 * hz, 0.95, 1.0, 1.35),
            key(long, 1.02 * hz, 0.0, 0.8, 1.15),
        ];
        l.add(&voice(d, &throat, &keys), at, loud);
        l.add(&belly(d, &keys, 0.14), at, 0.25);
        at += long + d.range(0.04, 0.06);
    }
    darken(&l, 5500.0)
}

/// The Broodmother slain: the screech breaks and runs down into a gurgle,
/// and all of her comes down on the stone, wet.
pub(super) fn death_broodmother(d: &mut Dice) -> Vec<f32> {
    let throat = brood_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 380.0, 0.0, 0.9, 1.1),
        k(0.05, 470.0, 1.0, 1.0, 1.35),
        k(0.25, 420.0, 0.95, 1.0, 1.25),
        k(0.32, 330.0, 0.35, 0.8, 1.0),
        k(0.42, 350.0, 0.85, 0.95, 1.15),
        k(0.8, 200.0, 0.6, 0.85, 0.95),
        k(1.15, 120.0, 0.25, 0.5, 0.85),
        k(1.4, 90.0, 0.0, 0.2, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&belly(d, &keys, 0.28), 0.0, 0.6);
    let fall = d.range(0.72, 0.82);
    l.add(&body_fall(d, 88.0, 0.09, 1700.0), fall, 1.0);
    let after = fall + d.range(0.2, 0.28);
    l.add(&slump(d, 130.0, 65.0, 0.06, 1500.0, 1.1), after, 0.35);
    // What is left in her throat.
    let last = bubbles(d, 0.9, |u| 20.0 - 15.0 * u, |u| 330.0 - 120.0 * u);
    l.add(&last, fall + 0.1, 0.25);
    thick(l, 1.5, 5500.0)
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

/// The Troll seeing the player: a bellow out of the bottom of it, opening
/// slowly, held, and let fall.
pub(super) fn notice_troll(d: &mut Dice) -> Vec<f32> {
    let throat = troll_throat(d);
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 40.0, 0.0, 0.7, 0.75),
        k(0.2, 43.0, 0.5, 0.95, 0.8),
        k(0.65, 56.0, 1.0, 1.0, 1.25),
        k(1.25, 58.0, 1.0, 1.0, 1.35),
        k(1.75, 48.0, 0.65, 0.95, 1.05),
        k(2.2, 38.0, 0.0, 0.7, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&chest(d, 2.2 * s, 0.9 * s), 0.0, 0.35);
    pebbles(d, &mut l, 4, 0.7, 1.9, 0.08);
    thick(l, 1.8, 3500.0)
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
        k(0.08, 62.0, 0.85, 0.95, 1.45),
        k(0.3, 78.0, 1.0, 1.0, 1.8),
        k(0.62, 80.0, 1.0, 1.0, 1.8),
        k(0.76, 68.0, 0.55, 0.95, 1.5),
        k(0.86, 60.0, 0.0, 0.7, 1.2),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&chest(d, 0.86, 0.3), 0.0, 0.3);
    for at in [d.range(0.22, 0.27), d.range(0.56, 0.61)] {
        l.add(&slump(d, 85.0, 38.0, 0.07, 800.0, 0.8), at, 0.45);
    }
    darken(&l, 4200.0)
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
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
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
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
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

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::{
        combat::Feat,
        sound::dsp::{SR, band4, highpass4},
    };

    const BOSSES: [SoundId; 19] = [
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
            ],
            &[
                DeathBrute,
                DeathLord,
                DeathGuardian,
                DeathAbbot,
                DeathBroodmother,
                DeathTroll,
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
            ],
            // Both of the old two draw back alike.
            &[TellHeavy, TellHeavy, TellGuardian, HeaveTroll],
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
            (Imp, Feat::Lob),
            (Imp, Feat::Blink),
        ] {
            let windup = kind.feat_windup(feat).unwrap();
            let call = match feat {
                Feat::Slam => kind.slam().unwrap().tell,
                Feat::Spell => kind.spell().unwrap().tell,
                Feat::Summons => kind.summons().unwrap().tell,
                Feat::Lob => kind.lob().unwrap().tell,
                Feat::Hook => kind.hook().unwrap().tell,
                Feat::Blink => kind.blink().unwrap().tell,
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
        // A hollow voice with no chest behind it.
        assert!(abbot.low < 0.1 && abbot.mid > 0.85, "{abbot:?}");
        // A rat's squeal, but nothing like as small.
        let rat = mean(SoundId::NoticeRat);
        assert!(brood.centroid < 0.7 * rat.centroid, "{brood:?} {rat:?}");
        assert!(brood.seconds > 2.0 * rat.seconds, "{brood:?} {rat:?}");
        assert!(brood.centroid > 1.2 * mean(SoundId::NoticeBrute).centroid);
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
