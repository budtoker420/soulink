//! An altar's two sounds, and the one a second grave makes: a hand laid on
//! the stone and the stone answering, a bargain struck, and the ground giving
//! back whoever it had.
//!
//! Each is a thing with weight first and a tone second, and the tone is slow:
//! a short low note on its own is a cork, whatever it is meant for. The
//! chords are the level-up's bell turned grave, on notes that go with it.

use super::materials::{GROUND, PLATE, WOOD, breath, chafe, heft, solid};
use super::reward::{STRIKE, swell};
use crate::sound::dsp::*;

/// Ratios of a stone block's modes: no two of them agree.
const BLOCK: [f32; 4] = [1.0, 1.47, 2.09, 2.9];

/// The modes of the toll a bargain is struck with, against its note: how
/// high, seconds to -60 dB and how strong. A minor third where the
/// level-up's bell has a major one.
const TOLL: [Partial; 8] = [
    (0.5, 2.8, 0.7),
    (1.0, 2.2, 1.0),
    (1.19, 1.7, 0.6),
    (1.5, 1.5, 0.45),
    (2.0, 1.3, 0.5),
    (2.51, 0.9, 0.3),
    (2.95, 0.7, 0.2),
    (4.1, 0.5, 0.1),
];

/// The last step of every recipe here: silence as long as the fade-in, so
/// the fade cannot blunt the start, a steep cut above `top` Hz, and the end
/// let go over the last third.
fn done(l: Layers, top: f32, length: f32) -> Vec<f32> {
    let mut out = lowpass4(&l.buf, top);
    out.truncate(samples(length));
    let hold = length * 0.66;
    shape(&mut out, |t| {
        let x = ((t - hold) / (length - hold)).clamp(0.0, 1.0);
        0.5 + 0.5 * (std::f32::consts::PI * x).cos()
    });
    out.splice(0..0, vec![0.0; samples(FADE_IN)]);
    out
}

/// Notes opening one after another, `step` seconds apart, and dying away:
/// each against [`STRIKE`], and how loud.
fn chord(
    d: &mut Dice,
    notes: &[(f32, f32)],
    step: f32,
    rise: f32,
    fall: f32,
    length: f32,
) -> Vec<f32> {
    let mut l = Layers::new();
    for (k, &(ratio, loud)) in notes.iter().enumerate() {
        let f = STRIKE * ratio * d.vary(1.0, 0.003);
        let beat = d.range(1.2, 2.4);
        let note = swell(length, f, beat, step * k as f32, rise, fall);
        l.add(&note, 0.0, loud * d.vary(1.0, 0.08));
    }
    drive(&mut l.buf, 1.5);
    l.buf
}

/// An altar touched: a palm coming down on cold stone, grit under it, and
/// then the block answering from inside, low voices that do not quite agree.
pub(super) fn altar_touched(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let hit = strike(d, 0.002, 1800.0);
    let f = d.vary(250.0, 0.06);
    l.add(&solid(d, &hit, f, &BLOCK, 0.2, 3600.0), 0.0, 1.0);
    l.add(&snap(d, 0.002, 900.0, 5000.0), 0.0, 0.35);
    l.add(&heft(d, 80.0, 220.0, 0.04), 0.0, 0.3);
    let grit = chafe(d, 0.24, 300.0, &GROUND, |t| bump(t, 0.0, 0.05, 0.24));
    l.add(&grit, 0.02, 0.7);
    let answer = [
        (0.5, 0.3),
        (0.75, 0.6),
        (1.06, 0.8),
        (1.5, 0.8),
        (2.12, 0.7),
        (3.0, 0.45),
    ];
    l.add(&chord(d, &answer, 0.05, 0.2, 0.4, 1.7), 0.06, 0.5);
    done(l, 4000.0, 1.6)
}

/// A bargain struck: an iron weight let down on the stone and seated, the
/// fire in the bowl dragged low, and one grave toll that takes its time.
pub(super) fn bargain_struck(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut weight = Layers::new();
    let hit = strike(d, 0.0018, 2400.0);
    let f = d.vary(270.0, 0.05);
    weight.add(&solid(d, &hit, f, &PLATE[..9], 0.5, 4200.0), 0.0, 1.0);
    weight.add(&snap(d, 0.0025, 900.0, 5000.0), 0.0, 0.5);
    weight.add(&heft(d, 55.0, 190.0, 0.07), 0.0, 0.55);
    let f = d.vary(320.0, 0.06);
    let seat = solid(d, &hit, f, &BLOCK, 0.14, 3600.0);
    weight.add(&seat, d.range(0.1, 0.13), 0.5);
    drive(&mut weight.buf, 2.0);
    l.add(&weight.buf, 0.0, 1.0);
    let bell: Vec<Partial> = TOLL
        .iter()
        .flat_map(|&(r, t60, a)| {
            let f = STRIKE * r * d.vary(1.0, 0.003);
            [(f, t60, a), (f * 1.004, t60 * 0.9, a * 0.5)]
        })
        .collect();
    l.add(&modal(&hit, &bell, 2.4), 0.0, 0.8);
    let under = [
        (0.5, 0.35),
        (0.75, 0.5),
        (1.19, 0.8),
        (1.5, 0.8),
        (2.38, 0.6),
        (3.0, 0.4),
    ];
    l.add(&chord(d, &under, 0.06, 0.25, 0.7, 2.4), 0.05, 0.55);
    // The fire: fullest at once, and sinking.
    let raw = pink(d, samples(0.7));
    let mut fire = sweep(
        &raw,
        Shape::BandPass,
        |t| 260.0 + 900.0 * (-t / 0.16).exp(),
        |_| 1.0,
    );
    shape(&mut fire, |t| ad(t, 0.02, 0.15));
    l.add(&fire, 0.02, 0.45);
    done(l, 4500.0, 2.4)
}

/// A grave refusing whoever fell into it: the lid of it shut, earth straining
/// under a breath dragged in, and then it breaks, and out of it notes open
/// upwards, one after another.
pub(super) fn grave_refused(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let hit = strike(d, 0.002, 2000.0);
    let f = d.vary(210.0, 0.06);
    l.add(&solid(d, &hit, f, &WOOD, 0.25, 3600.0), 0.0, 0.9);
    l.add(&heft(d, 50.0, 180.0, 0.07), 0.0, 0.5);
    let broke = d.range(0.36, 0.4);
    let strain = chafe(d, broke, 420.0, &GROUND, |t| t / broke);
    l.add(&strain, 0.03, 0.8);
    let gasp = breath(d, broke, 500.0, 1700.0, |t| {
        bump(t, 0.05, 0.85 * broke, broke)
    });
    l.add(&gasp, 0.0, 0.4);
    let mut out_of_it = Layers::new();
    for k in 0..3 {
        let f = d.range(270.0, 480.0);
        let clod = solid(d, &hit, f, &BLOCK, 0.16, 4200.0);
        out_of_it.add(
            &clod,
            0.03 * k as f32 * d.range(0.7, 1.3),
            1.0 - 0.25 * k as f32,
        );
    }
    out_of_it.add(&snap(d, 0.0025, 900.0, 5000.0), 0.0, 0.4);
    out_of_it.add(&heft(d, 60.0, 210.0, 0.06), 0.0, 0.5);
    drive(&mut out_of_it.buf, 2.0);
    l.add(&out_of_it.buf, broke, 1.0);
    let up = [
        (0.5, 0.5),
        (0.75, 0.5),
        (1.0, 0.8),
        (1.5, 0.9),
        (2.0, 0.9),
        (3.0, 0.7),
        (4.0, 0.45),
    ];
    l.add(&chord(d, &up, 0.08, 0.14, 0.6, 2.2), broke, 0.8);
    done(l, 4500.0, 2.5)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::{analysis::measure, dsp::samples};

    #[test]
    fn they_take_their_time_and_neither_hiss_nor_mumble() {
        for (id, seconds) in [
            (SoundId::AltarTouched, 1.3..1.8),
            (SoundId::BargainStruck, 2.0..2.6),
            (SoundId::GraveRefused, 2.0..2.7),
        ] {
            let m = mean(id);
            assert!(seconds.contains(&m.seconds), "{id:?}: {m:?}");
            assert!((220.0..600.0).contains(&m.centroid), "{id:?}: {m:?}");
            assert!(m.high < 0.03 && m.mid > 0.35, "{id:?}: {m:?}");
        }
    }

    #[test]
    fn a_grave_shuts_and_then_gives_way() {
        for v in 0..SoundId::GraveRefused.variants() {
            let s = SoundId::GraveRefused.render(v);
            let rms = |a: f32, b: f32| measure(&s[samples(a)..samples(b)]).rms;
            let (shut, held, open) = (rms(0.0, 0.08), rms(0.12, 0.3), rms(0.4, 0.9));
            assert!(
                held < shut && open > 1.5 * held,
                "{v}: {shut} {held} {open}"
            );
        }
    }
}
