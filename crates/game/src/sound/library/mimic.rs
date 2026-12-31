//! What a mimic sounds like: a throat in a box. Whatever comes out of it
//! comes out past boards and iron, and there is always spit in it.

use super::{creatures::*, materials::*};
use crate::sound::dsp::*;

/// What old boards answer with when they are strained.
const TIMBER: [(f32, f32); 4] = [(190.0, 5.0), (430.0, 6.0), (760.0, 6.0), (1250.0, 5.0)];

/// Something big and wet that has had no use for a voice in years.
fn throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(420.0, 0.06), 130.0, 1.0),
            (d.vary(980.0, 0.06), 190.0, 0.85),
            (d.vary(2050.0, 0.05), 280.0, 0.4),
            (d.vary(3100.0, 0.05), 380.0, 0.16),
        ],
        open: d.range(0.36, 0.44),
        breath: d.range(0.3, 0.42),
        rough: d.range(0.7, 0.85),
        jitter: 0.035,
        band: (75.0, 4200.0),
    }
}

/// `keys` out of its throat, and out of the box.
fn boxed(d: &mut Dice, throat: &Throat, keys: &[Key]) -> Vec<f32> {
    let out = voice(d, throat, keys);
    helm(&out, d.range(1.7, 2.1), 0.42)
}

/// The lid thrown against its hinges or slammed on the rim: boards, and the
/// iron on them.
fn clap(d: &mut Dice, hard: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(178.0, 0.07);
    l.add(&planks(d, f, 0.12), 0.0, 1.0);
    l.add(
        &snap(d, 0.003, 500.0, 2600.0 + 1400.0 * hard),
        0.0,
        0.5 * hard,
    );
    let iron = d.vary(410.0, 0.08);
    l.add(&clank(d, iron, 0.2, 2800.0), 0.002, 0.45);
    let hasp = d.vary(980.0, 0.1);
    l.add(&clank(d, hasp, 0.07, 3600.0), d.range(0.03, 0.05), 0.16);
    l.buf
}

/// A mimic waking: the lid crashes open, and there is a snarl in it.
pub(super) fn notice_mimic(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&clap(d, 1.0), 0.0, 1.0);
    l.add(&clap(d, 0.3), d.range(0.1, 0.13), 0.3);
    let throat = throat(d);
    let (p, s) = (d.vary(1.0, 0.07), d.vary(1.0, 0.06));
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 130.0, 0.0, 0.3, 0.9),
        k(0.05, 170.0, 1.0, 0.85, 1.35),
        k(0.2, 158.0, 0.95, 0.9, 1.5),
        k(0.34, 122.0, 0.55, 0.8, 1.1),
        k(0.46, 142.0, 0.85, 0.9, 1.3),
        k(0.72, 104.0, 0.6, 0.75, 1.0),
        k(1.0, 78.0, 0.0, 0.4, 0.8),
    ];
    l.add(&boxed(d, &throat, &keys), 0.035, 0.95);
    l.add(&bubbles(d, 0.75, |u| 24.0 - 10.0 * u, |_| 460.0), 0.16, 0.3);
    thick(l, 1.7, 5200.0)
}

/// A mimic throwing its lid back to snap: the boards strained, a breath
/// dragged in wet over all those teeth, and the teeth ticking together.
pub(super) fn tell_mimic(d: &mut Dice) -> Vec<f32> {
    let long = d.range(0.38, 0.43);
    let mut l = Layers::new();
    let grown = |t: f32| (0.3 + 0.7 * t / long) * bump(t, 0.0, 0.8 * long, long);
    l.add(&chafe(d, long, 95.0, &TIMBER, grown), 0.0, 0.8);
    let throat = throat(d);
    let p = d.vary(1.0, 0.07);
    let keys = [
        key(0.0, 96.0 * p, 0.0, 0.2, 0.9),
        key(0.4 * long, 112.0 * p, 0.6, 0.6, 1.15),
        key(0.85 * long, 158.0 * p, 1.0, 0.75, 1.5),
        key(long, 164.0 * p, 0.0, 0.6, 1.5),
    ];
    l.add(&boxed(d, &throat, &keys), 0.0, 0.9);
    let teeth = patter(
        d,
        0.8 * long,
        |u| 14.0 + 26.0 * u,
        1500.0,
        |u| 0.3 + 0.7 * u,
    );
    l.add(&teeth, 0.04, 0.3);
    darken(&l, 4600.0)
}

/// A mimic slain: the snarl goes down in it like water down a drain, its
/// boards give, and the lid falls to.
pub(super) fn death_mimic(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let throat = throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 170.0, 0.0, 0.7, 1.2),
        k(0.04, 205.0, 1.0, 0.95, 1.5),
        k(0.24, 176.0, 0.9, 0.9, 1.35),
        k(0.55, 112.0, 0.6, 0.75, 1.0),
        k(0.95, 74.0, 0.3, 0.45, 0.85),
        k(1.3, 60.0, 0.0, 0.1, 0.8),
    ];
    l.add(&boxed(d, &throat, &keys), 0.0, 0.9);
    // Down on its boards, and the boards go.
    let down = d.range(0.42, 0.5);
    l.add(&body_fall(d, 108.0, 0.07, 1500.0), down, 0.8);
    for _ in 0..d.int(3, 5) {
        let f = d.range(210.0, 420.0);
        let at = down + d.range(0.0, 0.22);
        l.add(&planks(d, f, 0.06), at, d.range(0.35, 0.65));
        l.add(&snap(d, 0.002, 900.0, 4200.0), at, 0.25);
    }
    l.add(
        &chafe(d, 0.4, 60.0, &TIMBER, |t| bump(t, 0.0, 0.1, 0.4)),
        down + 0.05,
        0.4,
    );
    // What it had for a stomach, running out.
    l.add(
        &bubbles(d, 0.9, |u| 26.0 - 21.0 * u, |u| 400.0 - 170.0 * u),
        down + 0.05,
        0.4,
    );
    let lid = down + d.range(0.55, 0.65);
    l.add(&clap(d, 0.3), lid, 0.6);
    l.add(&clap(d, 0.0), lid + d.range(0.12, 0.16), 0.2);
    thick(l, 1.5, 5000.0)
}

/// The fair warning, for whoever stands and listens: a slow breath, heard
/// through wood. The boards tick as they take it up, and that is all.
pub(super) fn idle_mimic(d: &mut Dice) -> Vec<f32> {
    let s = d.range(0.95, 1.15);
    let (drawn, held, let_out) = (0.9 * s, 0.35 * s, 1.3 * s);
    let mut l = Layers::new();
    // Breath in, a little higher than breath out; both kept low, for only
    // the bottom of it gets out through the boards.
    let mut inward = rustle(d, drawn, 170.0, 640.0, |t| {
        bump(t, 0.0, 0.6 * drawn, drawn).powf(1.3)
    });
    let mut outward = rustle(d, let_out, 110.0, 460.0, |t| {
        bump(t, 0.0, 0.3 * let_out, let_out).powf(1.3)
    });
    // It catches as it goes over what is in there.
    for (breath, rate) in [(&mut inward, 23.0), (&mut outward, 17.0)] {
        shape(breath, |t| {
            0.72 + 0.28 * (t * rate + 3.0 * (t * 5.3).sin()).sin()
        });
    }
    l.add(&helm(&inward, 2.1, 0.5), 0.0, 0.7);
    l.add(&helm(&outward, 2.4, 0.5), drawn + held, 1.0);
    let strain = chafe(d, 0.5, 13.0, &TIMBER, |t| bump(t, 0.0, 0.25, 0.5));
    l.add(&strain, 0.55 * drawn, 0.5);
    let eased = chafe(d, 0.35, 11.0, &TIMBER, |t| bump(t, 0.0, 0.1, 0.35));
    l.add(&eased, drawn + held + 0.75 * let_out, 0.35);
    darken(&l, 1500.0)
}

/// A mimic hurt: a cry with a bark in it, and the box jarred.
pub(super) fn hurt_mimic(d: &mut Dice) -> Vec<f32> {
    let throat = tight(throat(d));
    let p = d.vary(1.0, 0.08);
    let long = d.range(0.28, 0.34);
    let keys = [
        key(0.0, 165.0 * p, 0.0, 0.7, 1.1),
        key(0.025, 228.0 * p, 1.0, 0.95, 1.4),
        key(0.45 * long, 190.0 * p, 0.8, 0.9, 1.25),
        key(long, 120.0 * p, 0.0, 0.5, 0.9),
    ];
    let mut l = Layers::new();
    l.add(&boxed(d, &throat, &keys), 0.0, 1.0);
    let f = d.vary(260.0, 0.1);
    l.add(&planks(d, f, 0.06), 0.0, 0.5);
    thick(l, 1.8, 5200.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::dsp::SR;

    fn energy(xs: &[f32]) -> f32 {
        xs.iter().map(|x| x * x).sum()
    }

    #[test]
    fn it_wakes_all_at_once() {
        // The lid crashing open is the jump: all of it is there in the first
        // tenth of a second, and the snarl after goes on for much longer.
        for v in 0..SoundId::NoticeMimic.variants() {
            let xs = SoundId::NoticeMimic.render(v);
            let start = energy(&xs[..(0.1 * SR) as usize]) / energy(&xs);
            assert!((0.09..0.75).contains(&start), "{v}: {start}");
            assert!(xs.len() as f32 / SR > 0.8, "{v}");
        }
    }

    #[test]
    fn what_gives_it_away_is_a_breath_with_no_voice_in_it_through_wood() {
        let (idle, snarl) = (mean(SoundId::IdleMimic), mean(SoundId::NoticeMimic));
        assert!(idle.seconds > 1.8, "{idle:?}");
        assert!(idle.centroid < 700.0 && idle.high < 0.02, "{idle:?}");
        assert!(idle.centroid < snarl.centroid, "{idle:?} {snarl:?}");
    }
}
