//! Coin found: what a kill, a chest or a secret door pays, heard as a
//! reward. Where coin on the merchant's counter is knocked and dulled by
//! the purse, found coin is struck in the air and left to ring: thin discs
//! of gold, each with a clear note, a slow shimmer (no disc is quite round,
//! so every note is two a hair apart) and a few short high modes over it.
//!
//! One recipe makes every size of find, from a single coin to a hoard (see
//! [`Find`]). A bigger one has more coins in it, lasts longer, rings longer
//! and is brighter, so it is richer and not only louder. The coins tumble
//! upwards, loosely, and the last few always ring clear, higher than the
//! rest: a find finishes, it does not run out.
//!
//! The coins' notes are drawn from one open chord, each a little off it: a
//! heap of any old notes is only noise, and a tune would be a music box.
//!
//! The brightest things in the dungeon, but never sharp: the weight of each
//! coin is in its lower notes, about 2 kHz, the high modes die in a moment,
//! and nothing hisses.

use super::materials::{PILE, chafe};
use super::world::{low_thump, tap};
use crate::sound::dsp::*;

/// Nothing here reaches above this: a glint, not a hiss.
const CEILING: f32 = 6500.0;

/// The lowest note a coin in a find has, in Hz: a heavy gold piece, lower
/// than a small coin on a counter, so it is warm for all it rings.
const LOWEST: f32 = 1400.0;

/// The notes the coins of a find are drawn from, against the lowest: an
/// open chord with no half steps in it, over a little more than an octave.
const NOTES: [f32; 7] = [1.0, 1.125, 1.26, 1.5, 1.68, 2.0, 2.24];

/// A free disc's modes against its lowest: how high, how strong, and how
/// long each rings beside it. Those past the first are the glint of it.
const DISC: [(f32, f32, f32); 5] = [
    (1.0, 1.0, 1.0),
    (1.73, 1.0, 0.85),
    (2.33, 0.85, 0.7),
    (3.05, 0.3, 0.4),
    (3.91, 0.1, 0.3),
];

/// How a find of one size is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Find {
    /// Coins that tumble, at least and at most.
    tumble: (u32, u32),
    /// Seconds they tumble for.
    span: f32,
    /// Coins that ring out after them, one by one.
    last: u32,
    /// Seconds the last of all rings for, to -60 dB. The tumbling ones ring
    /// for less.
    ring: f32,
    /// How bright: how strong the high modes are, 0..1, and how far up the
    /// chord the coins climb.
    shine: f32,
    /// How much weight lands under it: the purse, the heap.
    weight: f32,
}

/// A single coin.
pub(super) const COIN: Find = Find {
    tumble: (0, 0),
    span: 0.0,
    last: 1,
    ring: 0.3,
    shine: 0.2,
    weight: 0.0,
};
/// A couple of coins: one, and another answering it.
pub(super) const PAIR: Find = Find {
    tumble: (1, 1),
    span: 0.06,
    last: 1,
    ring: 0.33,
    shine: 0.3,
    weight: 0.0,
};
/// A few coins.
pub(super) const FEW: Find = Find {
    tumble: (3, 3),
    span: 0.16,
    last: 1,
    ring: 0.37,
    shine: 0.42,
    weight: 0.0,
};
/// A handful.
pub(super) const HANDFUL: Find = Find {
    tumble: (5, 6),
    span: 0.28,
    last: 2,
    ring: 0.42,
    shine: 0.54,
    weight: 0.06,
};
/// A purse.
pub(super) const PURSE: Find = Find {
    tumble: (10, 12),
    span: 0.42,
    last: 2,
    ring: 0.47,
    shine: 0.68,
    weight: 0.1,
};
/// A trove.
pub(super) const TROVE: Find = Find {
    tumble: (17, 20),
    span: 0.56,
    last: 3,
    ring: 0.52,
    shine: 0.84,
    weight: 0.14,
};
/// A hoard: the most there is.
pub(super) const HOARD: Find = Find {
    tumble: (27, 31),
    span: 0.68,
    last: 3,
    ring: 0.57,
    shine: 1.0,
    weight: 0.18,
};

/// A disc ringing at `f` Hz for `t60` seconds, its high modes `shine`
/// strong. Every mode is two, a hair apart.
fn disc(d: &mut Dice, f: f32, t60: f32, shine: f32) -> Vec<f32> {
    let mut partials: Vec<Partial> = Vec::with_capacity(2 * DISC.len());
    for (k, &(r, a, t)) in DISC.iter().enumerate() {
        let f = f * r * d.vary(1.0, 0.006 * k as f32);
        if f >= 0.9 * CEILING {
            continue;
        }
        let glint = if k == 0 { 1.0 } else { 0.4 + 0.6 * shine };
        let a = a * glint * d.range(0.8, 1.0);
        let t = t60 * t * d.vary(1.0, 0.1);
        partials.push((f, t, a));
        partials.push((f * d.range(1.003, 1.006), t * 0.9, a * 0.4));
    }
    modal(&tap(d, 0.0003, CEILING), &partials, t60 * 1.1 + 0.01)
}

/// One coin struck by another, at `f` Hz: the coin, and the one that struck
/// it ringing fainter and shorter a little above. Two discs at once are
/// what tells a coin from a chime.
fn clink(d: &mut Dice, f: f32, t60: f32, shine: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&disc(d, f, t60, shine), 0.0, 1.0);
    let other = f * d.range(1.17, 1.42);
    l.add(&disc(d, other, t60 * 0.5, shine), 0.0, 0.4);
    l.buf
}

/// The note `up` of the way (0..1) up the chord from `low` Hz, a little off.
fn note(d: &mut Dice, low: f32, up: f32) -> f32 {
    let k = (up.clamp(0.0, 1.0) * (NOTES.len() - 1) as f32).round() as usize;
    low * NOTES[k] * d.vary(1.0, 0.012)
}

/// Coin found, as much of it as `find` says.
pub(super) fn found(d: &mut Dice, find: &Find) -> Vec<f32> {
    let low = d.vary(LOWEST, 0.04);
    let mut l = Layers::new();
    // How far up the chord the brightest coin of this find is.
    let top = 0.25 + 0.75 * find.shine;
    let n = d.int(find.tumble.0, find.tumble.1);
    // The tumble: an even fall, each coin jostled off its place, that
    // swells to its middle and thins again.
    let step = find.span / n.max(1) as f32;
    for k in 0..n {
        let u = k as f32 / n as f32;
        let at = if k == 0 {
            0.0
        } else {
            step * (k as f32 + d.range(-0.4, 0.4))
        };
        let up = top * (0.55 * u + d.range(0.0, 0.4));
        let f = note(d, low, up);
        let t60 = find.ring * d.range(0.4, 0.75);
        let swell = 0.6 + 0.4 * bump(u, -0.5, 0.45, 1.4);
        let gain = swell * d.range(0.6, 1.0);
        l.add(&clink(d, f, t60, find.shine), at, gain);
    }
    // The last of them, clear of the rest: each higher and longer.
    let mut at = find.span;
    for k in 0..find.last {
        let left = (find.last - 1 - k) as f32;
        let f = note(d, low, top - 0.17 * left);
        let t60 = find.ring * (1.0 - 0.15 * left);
        l.add(&clink(d, f, t60, find.shine), at, 0.9);
        at += d.range(0.075, 0.095);
    }
    if find.weight > 0.0 {
        // What it all lands in: a soft low push, and the heap shifting.
        l.add(&low_thump(d, 170.0, 95.0, 0.05), 0.0, find.weight * 1.5);
        let long = find.span + 0.1;
        let heap = chafe(d, long, 260.0, &PILE, |t| bump(t, 0.0, 0.4 * long, long));
        l.add(&heap, 0.0, find.weight);
    }
    lowpass4(&l.buf, CEILING)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use super::*;
    use crate::sound::{FINDS, analysis::measure};

    const SIZES: [Find; 7] = [COIN, PAIR, FEW, HANDFUL, PURSE, TROVE, HOARD];

    #[test]
    fn every_size_of_find_has_more_in_it_than_the_last() {
        for w in SIZES.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!(
                b.tumble.0 + b.last > a.tumble.1 + a.last,
                "{b:?} may have no more coins than {a:?}"
            );
            assert!(b.span > a.span && b.ring > a.ring, "{b:?} after {a:?}");
            assert!(b.shine > a.shine && b.weight >= a.weight, "{b:?}");
        }
    }

    #[test]
    fn a_bigger_find_is_longer_and_brighter() {
        let all: Vec<_> = FINDS.iter().map(|&(_, id)| (id, mean(id))).collect();
        for w in all.windows(2) {
            let ((_, a), (id, b)) = (w[0], w[1]);
            assert!(b.seconds > a.seconds + 0.05, "{id:?}: {b:?} after {a:?}");
            assert!(b.centroid > a.centroid + 20.0, "{id:?}: {b:?} after {a:?}");
        }
        let (least, most) = (all[0].1, all[6].1);
        assert!(most.centroid > least.centroid * 1.2, "{least:?} {most:?}");
        // The least is over at once, for all the times it is heard; the
        // most is a moment, and no more.
        for v in 0..SoundId::FindCoin.variants() {
            let s = measure(&SoundId::FindCoin.render(v)).seconds;
            assert!((0.2..0.35).contains(&s), "variant {v}: {s} s");
        }
        for v in 0..SoundId::FindHoard.variants() {
            let s = measure(&SoundId::FindHoard.render(v)).seconds;
            assert!((1.2..1.5).contains(&s), "variant {v}: {s} s");
        }
    }

    #[test]
    fn found_coin_rings_bright_and_never_hisses() {
        for (_, id) in FINDS {
            let m = mean(id);
            assert!((2300.0..3500.0).contains(&m.centroid), "{id:?}: {m:?}");
            assert!(m.low < 0.05, "{id:?}: {m:?}");
            for v in 0..id.variants() {
                let xs = id.render(v);
                let share = |from: f32| {
                    let all: f32 = xs.iter().map(|x| x * x).sum();
                    let top: f32 = highpass4(&xs, from).iter().map(|x| x * x).sum();
                    top / all
                };
                // Measured half an octave over the ceiling: nearer, and the
                // filter's own slope lets the top modes through.
                let hiss = share(1.4 * CEILING);
                assert!(hiss < 0.001, "{id:?} {v}: {hiss}");
                // A good deal of glint over the note itself, or it is a
                // chime and no coin, but no more of it than of the note.
                let glint = share(3500.0);
                assert!((0.05..0.55).contains(&glint), "{id:?} {v}: {glint}");
            }
        }
    }

    #[test]
    fn a_hoard_swells_and_settles_on_its_last_bright_coins() {
        for v in 0..SoundId::FindHoard.variants() {
            let xs = SoundId::FindHoard.render(v);
            let part = |a: f32, b: f32| measure(&xs[samples(a)..samples(b)]);
            let (start, thick) = (part(0.0, 0.1), part(0.2, 0.5));
            assert!(thick.rms > start.rms, "variant {v}: {start:?} {thick:?}");
            // The last ring clear: well heard still, and higher than the
            // tumble was.
            let last = part(HOARD.span + 0.1, HOARD.span + 0.3);
            assert!(last.rms > 0.35 * thick.rms, "variant {v}: {last:?}");
            assert!(last.centroid > start.centroid, "variant {v}: {last:?}");
        }
    }
}
