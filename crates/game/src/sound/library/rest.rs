//! Resting in the dungeon (spec 4.2a), each sound heard by the player
//! alone: settling down to it, getting up from it, and what it gave wearing
//! off some minutes later.
//!
//! Settling is foley and breath, cloth and leather and a body's weight on
//! stone, and is timed to the rest it is for: the short rest is a sit and
//! one long breath let out; the long one a pack set down, lying back, and
//! breath slowing into sleep. Getting up is a breath drawn in with a warm
//! tone rising under it, and wearing off the same tone sinking away. The
//! tones swell and are never struck: the level-up's bell stays the only
//! fanfare, and what wears off in the middle of a fight is no knock, no
//! blow and nobody's voice.

use std::f32::consts::TAU;

use super::materials::{CLOTH, HIDE, chafe};
use super::world::{SLAB, dull_knock, groan, low_thump, rub, tap};
use crate::{
    rest::{LONG, RestDef, SHORT},
    sound::{SPREAD, dsp::*},
};

/// Seconds of stillness between the last of a short rest's settling and
/// the player getting up.
const STILL: f32 = 0.35;
/// The same for a long rest, which breathes nearly to its end.
const ASLEEP: f32 = 0.06;

/// The resonances of a leather strap or a belt taking weight, and how
/// narrow each is.
const LEATHER: [(f32, f32); 3] = [(380.0, 3.5), (690.0, 4.5), (1150.0, 4.0)];

/// The longest the sound of settling down to `rest` may be, in seconds: it
/// is over as the player gets up, even at the slowest it is ever played.
fn room(rest: &RestDef) -> f32 {
    rest.takes * (1.0 - SPREAD)
}

/// A long breath, in or out: soft air whose band moves from `from` to `to`
/// Hz over `seconds`, fullest at `full`, with the chest low under it. Up is
/// drawn in, down is let out.
pub(super) fn breathe(d: &mut Dice, seconds: f32, from: f32, to: f32, full: f32) -> Vec<f32> {
    let (from, to) = (d.vary(from, 0.06), d.vary(to, 0.06));
    let raw = pink(d, samples(seconds));
    let mut air = sweep(
        &raw,
        Shape::BandPass,
        |t| from + (to - from) * (t / seconds).min(1.0),
        |_| 0.9,
    );
    shape(&mut air, |t| bump(t, 0.0, full, seconds));
    let chest = rub(d, seconds, 110.0, 380.0, |t| bump(t, 0.0, full, seconds));
    let mut l = Layers::new();
    l.add(&air, 0.0, 1.0);
    l.add(&chest, 0.0, 0.3);
    lowpass4(&l.buf, 1800.0)
}

/// A small iron fitting, a buckle or a scabbard's mouth, knocking dully
/// against leather.
fn buckle(d: &mut Dice) -> Vec<f32> {
    let f = d.range(850.0, 1150.0);
    modal(
        &tap(d, 0.0015, 2200.0),
        &[(f, 0.05, 1.0), (f * 1.62, 0.03, 0.4), (f * 0.41, 0.04, 0.6)],
        0.08,
    )
}

/// Weight let down on stone, softly: `f` Hz at its deepest and dying with
/// time constant `tau`, with the cloth round it giving.
fn set_down(d: &mut Dice, f: f32, tau: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&low_thump(d, f * 1.8, f, tau), 0.0, 1.0);
    let knock = d.vary(f * 3.2, 0.08);
    l.add(&dull_knock(d, knock, &SLAB, 0.07, 0.007, 800.0), 0.0, 0.5);
    let cloth = chafe(d, tau * 5.0, 260.0, &CLOTH, |t| ad(t, 0.012, tau));
    l.add(&cloth, 0.0, 0.45);
    l.buf
}

/// Sitting down to a short rest: cloth and a belt creaking as the knees
/// bend, the seat on the stone with a buckle after it, then one long breath
/// let out, and stillness.
pub(super) fn rest_short(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let cloth = chafe(d, 0.55, 240.0, &CLOTH, |t| bump(t, 0.0, 0.25, 0.55));
    l.add(&cloth, 0.0, 0.4);
    let mut belt = groan(d, 0.3, 45.0, 30.0, &LEATHER);
    shape(&mut belt, |t| bump(t, 0.0, 0.12, 0.3));
    l.add(&belt, d.range(0.08, 0.14), 0.2);
    let seat = d.range(0.42, 0.48);
    l.add(&set_down(d, 62.0, 0.045), seat, 0.8);
    l.add(&buckle(d), seat + d.range(0.03, 0.06), 0.22);
    l.add(&buckle(d), seat + d.range(0.11, 0.16), 0.12);
    // The breath takes all the time there is before the stillness.
    let from = seat + d.range(0.3, 0.36);
    let long = room(&SHORT) - STILL - from;
    l.add(&breathe(d, long, 900.0, 420.0, 0.28), from, 0.45);
    lowpass4(&l.buf, 2400.0)
}

/// Lying down to a long rest: the straps off the shoulders, the pack set
/// down with all that is in it, lying back along the stone, and three
/// breaths, out, in and out, the last let go slower and fainter than the
/// first.
pub(super) fn rest_long(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let straps = chafe(d, 0.45, 220.0, &HIDE, |t| bump(t, 0.0, 0.2, 0.45));
    l.add(&straps, 0.0, 0.35);
    let mut creak = groan(d, 0.42, 38.0, 22.0, &LEATHER);
    shape(&mut creak, |t| bump(t, 0.0, 0.2, 0.42));
    l.add(&creak, d.range(0.04, 0.1), 0.25);
    // The pack, and what is in it settling after.
    let pack = d.range(0.44, 0.5);
    l.add(&set_down(d, 48.0, 0.075), pack, 1.0);
    let mut at = pack + d.range(0.03, 0.05);
    for loud in [0.2, 0.15, 0.09] {
        l.add(&buckle(d), at, loud);
        at += d.range(0.06, 0.11);
    }
    // Down on the blanket: one long slide of cloth, and the back meeting
    // the floor in the middle of it.
    let lie = pack + d.range(0.36, 0.42);
    let slide = chafe(d, 0.8, 260.0, &CLOTH, |t| bump(t, 0.0, 0.3, 0.8));
    l.add(&slide, lie, 0.4);
    l.add(&set_down(d, 55.0, 0.06), lie + d.range(0.3, 0.36), 0.45);
    // What is left of the rest is breath: shares of it to breathe, how the
    // band moves, when it is fullest and how loud. The gaps are between.
    let from = lie + d.range(0.68, 0.74);
    let left = room(&LONG) - ASLEEP - from;
    let mut at = from;
    for (share, lo, hi, full, loud) in [
        (0.29, 760.0, 380.0, 0.3, 0.5),
        (0.24, 340.0, 620.0, 0.6, 0.3),
        (0.41, 600.0, 290.0, 0.3, 0.38),
    ] {
        let long = left * share;
        l.add(&breathe(d, long, lo, hi, long * full), at, loud);
        at += long + left * 0.03;
    }
    lowpass4(&l.buf, 2000.0)
}

/// A warm tone sliding from `from` to `to` Hz, shaped by `env(t)`: two
/// voices a hair apart, setting off together so that they only drift and
/// never hollow the tone out, each with a little of its octave and its twelfth,
/// so it breathes and is no whistle. It sets off at the first of the two
/// seconds in `slide` and is there at the second, easing at both ends, so
/// that it moves while it can be heard.
pub(super) fn warm(
    d: &mut Dice,
    seconds: f32,
    (from, to): (f32, f32),
    slide: (f32, f32),
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let mut out = vec![0.0; samples(seconds)];
    for (voice, loud) in [(1.0, 1.0), (d.range(1.002, 1.004), 0.35)] {
        let mut phase = 0.0;
        for (i, o) in out.iter_mut().enumerate() {
            let t = time(i);
            let x = ((t - slide.0) / (slide.1 - slide.0)).clamp(0.0, 1.0);
            let f = (from + (to - from) * x * x * (3.0 - 2.0 * x)) * voice;
            phase = (phase + f / SR).fract();
            let w = TAU * phase;
            let tone = w.sin() + 0.3 * (2.0 * w).sin() + 0.1 * (3.0 * w).sin();
            *o += loud * env(t) * tone;
        }
    }
    out
}

/// Up from a short rest: a breath drawn in, and a small warm tone rising a
/// fifth under it.
pub(super) fn rise_short(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&breathe(d, 0.55, 380.0, 950.0, 0.36), 0.0, 0.45);
    let long = d.range(0.86, 0.94);
    let f = d.vary(196.0, 0.03);
    let tone = warm(d, long, (f, f * 1.5), (0.12, 0.62), |t| {
        bump(t, 0.0, 0.42, long)
    });
    l.add(&tone, 0.08, 1.0);
    // On their feet again: cloth, hardly there.
    let cloth = chafe(d, 0.4, 240.0, &CLOTH, |t| bump(t, 0.0, 0.15, 0.4));
    l.add(&cloth, 0.1, 0.12);
    lowpass4(&l.buf, 2200.0)
}

/// One of the voices that open one after another as the player gets up from
/// a long rest.
struct Voice {
    /// The note it comes to rest on, against the lowest's.
    ratio: f32,
    /// When it comes in, and when it is at its fullest, in seconds.
    at: f32,
    full: f32,
    loud: f32,
}

/// The note, its fifth and its octave: an open chord, neither glad nor sad.
const OPENING: [Voice; 3] = [
    Voice {
        ratio: 1.0,
        at: 0.0,
        full: 0.5,
        loud: 1.0,
    },
    Voice {
        ratio: 1.5,
        at: 0.22,
        full: 0.8,
        loud: 0.85,
    },
    Voice {
        ratio: 2.0,
        at: 0.46,
        full: 1.1,
        loud: 0.7,
    },
];

/// Up from a long rest: a deep breath in and let go again, and three warm
/// voices, the lowest first, each rising to its place in an open chord and
/// all of them sinking away together.
pub(super) fn rise_long(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&breathe(d, 0.85, 300.0, 780.0, 0.56), 0.0, 0.35);
    l.add(&breathe(d, 0.8, 640.0, 330.0, 0.25), 0.92, 0.2);
    let end = d.range(1.8, 1.9);
    let f = d.vary(147.0, 0.03);
    let mut chord = Layers::new();
    for v in &OPENING {
        let long = end - v.at;
        let to = f * v.ratio;
        let voice = warm(d, long, (to * 0.75, to), (0.1, 0.5), |t| {
            bump(t, 0.0, v.full - v.at, long)
        });
        chord.add(&voice, v.at, v.loud);
    }
    l.add(&chord.buf, 0.05, 1.0);
    let cloth = chafe(d, 0.6, 240.0, &CLOTH, |t| bump(t, 0.0, 0.2, 0.6));
    l.add(&cloth, 0.15, 0.12);
    lowpass4(&l.buf, 1800.0)
}

/// What a rest gave wearing off: a soft tone sinking from `from` to `to` Hz
/// over `seconds`, swelling in so that nothing strikes, with a little
/// breath going out of it.
pub(super) fn sinking(d: &mut Dice, seconds: f32, from: f32, to: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let k = d.vary(1.0, 0.03);
    let full = seconds * 0.28;
    let tone = warm(
        d,
        seconds,
        (from * k, to * k),
        (seconds * 0.15, seconds * 0.75),
        |t| bump(t, 0.0, full, seconds),
    );
    l.add(&tone, 0.0, 1.0);
    l.add(&breathe(d, seconds, 620.0, 320.0, full), 0.0, 0.2);
    lowpass4(&l.buf, 1500.0)
}

/// Rested wearing off: a small tone sinking a fifth and more.
pub(super) fn fade_short(d: &mut Dice) -> Vec<f32> {
    sinking(d, 0.65, 330.0, 205.0)
}

/// Well Rested wearing off: the same, lower and a little longer about it.
pub(super) fn fade_long(d: &mut Dice) -> Vec<f32> {
    sinking(d, 0.95, 262.0, 150.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::{
        rest::{EYES_TIME, Kind},
        sound::{
            SPREAD,
            analysis::measure,
            dsp::{lowpass4, samples},
        },
    };

    const ALL: [SoundId; 6] = [
        SoundId::RestShort,
        SoundId::RestLong,
        SoundId::RiseShort,
        SoundId::RiseLong,
        SoundId::FadeShort,
        SoundId::FadeLong,
    ];
    /// What none of them may be taken for: a refusal, a new level, a potion.
    const OTHERS: [SoundId; 3] = [SoundId::Deny, SoundId::LevelUp, SoundId::Drink];

    /// The sound of settling down to `kind`.
    fn settling(kind: Kind) -> SoundId {
        match kind {
            Kind::Short => SoundId::RestShort,
            Kind::Long => SoundId::RestLong,
        }
    }

    /// The level of `s` from `a` to `b` seconds.
    fn rms(s: &[f32], a: f32, b: f32) -> f32 {
        measure(&s[samples(a)..samples(b).min(s.len())]).rms
    }

    /// Where the tones of `s` lie from `a` to `b` seconds, in Hz, with the
    /// breath over them left out.
    fn pitch(s: &[f32], a: f32, b: f32) -> f32 {
        measure(&lowpass4(&s[samples(a)..samples(b)], 360.0)).centroid
    }

    /// The most the level of `s` jumps from one fiftieth of a second to the
    /// next, as a share of its loudest: near 1 for something struck, small
    /// for something that swells.
    fn jump(s: &[f32]) -> f32 {
        let levels: Vec<f32> = std::iter::once(0.0)
            .chain(s.chunks(samples(0.02)).map(|w| measure(w).rms))
            .collect();
        let loudest = levels.iter().copied().fold(0.0, f32::max);
        levels
            .windows(2)
            .map(|w| (w[1] - w[0]) / loudest)
            .fold(0.0, f32::max)
    }

    #[test]
    fn settling_down_fits_the_rest_it_is_for() {
        for kind in Kind::ALL {
            let (id, takes) = (settling(kind), kind.def().takes);
            for v in 0..id.variants() {
                let s = id.render(v);
                // Over before the player is up, however slowly it is played,
                // and still going well after the eyes have shut.
                let slowest = measure(&s).seconds / (1.0 - SPREAD);
                assert!(slowest <= takes, "{id:?} {v}: {slowest} s of {takes}");
                assert!(slowest > 0.7 * takes, "{id:?} {v}: {slowest} s");
                // The weight goes down as the eyes close, and what is heard
                // after it is breath, fainter but there.
                let down = rms(&s, 0.4, EYES_TIME);
                let breath = rms(&s, 0.5 * takes, 0.6 * takes);
                assert!(
                    breath < 0.85 * down && breath > 0.02 * down,
                    "{id:?} {v}: {down} then {breath}"
                );
            }
        }
        // The short one leaves a moment of stillness at its end.
        let short = mean(SoundId::RestShort).seconds;
        assert!(short < Kind::Short.def().takes - super::STILL);
    }

    #[test]
    fn the_long_rest_is_longer_and_lower_than_the_short() {
        for (short, long) in [
            (SoundId::RestShort, SoundId::RestLong),
            (SoundId::RiseShort, SoundId::RiseLong),
            (SoundId::FadeShort, SoundId::FadeLong),
        ] {
            let (s, l) = (mean(short), mean(long));
            assert!(l.seconds > 1.3 * s.seconds, "{s:?} {l:?}");
            assert!(l.centroid < 0.85 * s.centroid, "{s:?} {l:?}");
            assert!(l.low > s.low, "{s:?} {l:?}");
        }
        // Soft, all of them: next to nothing above 2 kHz.
        for id in ALL {
            let m = mean(id);
            assert!(m.high < 0.01 && m.centroid < 700.0, "{id:?}: {m:?}");
        }
    }

    #[test]
    fn getting_up_rises_and_wearing_off_falls() {
        for v in 0..SoundId::RiseShort.variants() {
            let (s, l) = (SoundId::RiseShort.render(v), SoundId::RiseLong.render(v));
            for (id, first, then) in [
                ("short", pitch(&s, 0.2, 0.35), pitch(&s, 0.6, 0.85)),
                ("long", pitch(&l, 0.3, 0.5), pitch(&l, 1.0, 1.4)),
            ] {
                assert!(then > 1.1 * first, "{id} {v}: {first} then {then}");
            }
            let (s, l) = (SoundId::FadeShort.render(v), SoundId::FadeLong.render(v));
            for (id, first, then) in [
                ("short", pitch(&s, 0.05, 0.2), pitch(&s, 0.35, 0.5)),
                ("long", pitch(&l, 0.1, 0.3), pitch(&l, 0.5, 0.75)),
            ] {
                assert!(then < 0.9 * first, "{id} {v}: {first} then {then}");
            }
        }
    }

    #[test]
    fn none_of_them_is_taken_for_a_refusal_a_new_level_or_a_potion() {
        // Those three strike: a knock, a bell, a cork and gulps.
        for id in OTHERS {
            for v in 0..id.variants() {
                let jump = jump(&id.render(v));
                assert!(jump > 0.5, "{id:?} {v}: {jump}");
            }
        }
        // The tones swell, and never strike.
        for id in &ALL[2..] {
            for v in 0..id.variants() {
                let jump = jump(&id.render(v));
                assert!(jump < 0.3, "{id:?} {v}: {jump}");
            }
        }
        // Settling down has a body's weight in it, but it opens on cloth,
        // hardly there, where a refusal and a bell open with the blow; and
        // it is longer than a drink.
        let drink = mean(SoundId::Drink).seconds;
        for kind in Kind::ALL {
            let id = settling(kind);
            for v in 0..id.variants() {
                let s = id.render(v);
                let (opens, down) = (rms(&s, 0.0, 0.05), rms(&s, 0.4, 0.6));
                assert!(opens < 0.1 * down, "{id:?} {v}: {opens} then {down}");
                assert!(measure(&s).seconds > 1.05 * drink, "{id:?} {v}");
            }
        }
        // Everything is many times a refusal's length, and getting up is
        // lower than the bell.
        for id in ALL {
            assert!(mean(id).seconds > 4.0 * mean(SoundId::Deny).seconds);
        }
        let bell = mean(SoundId::LevelUp).centroid;
        for id in [SoundId::RiseShort, SoundId::RiseLong] {
            assert!(mean(id).centroid < 0.9 * bell, "{id:?}");
        }
    }
}
