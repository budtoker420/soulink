//! What a cinder drake sounds like.
//!
//! A throat as long as a man, low and pressed at the bottom of it, and torn
//! at the top: two voices that never quite agree, as a crocodile's bellow
//! and a scream would be out of the one neck. Under that goes the fire it
//! carries, which is brown noise and things cracking in it and never a hiss,
//! and over it the leather of the wings.

use super::{bosses::*, creatures::*, hurts::pain, materials::*};
use crate::sound::dsp::*;

/// The bottom of its throat: a bellow down a long pipe.
fn drake_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(235.0, 0.05), 80.0, 1.0),
            (d.vary(530.0, 0.05), 120.0, 0.7),
            (d.vary(1050.0, 0.05), 190.0, 0.35),
            (d.vary(2350.0, 0.05), 320.0, 0.2),
        ],
        open: d.range(0.34, 0.42),
        breath: d.range(0.15, 0.22),
        rough: d.range(0.7, 0.8),
        jitter: 0.03,
        band: (45.0, 3300.0),
    }
}

/// The top of it, torn: what goes on over the bellow when it opens its jaws.
fn torn_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(880.0, 0.05), 130.0, 0.8),
            (d.vary(1580.0, 0.05), 190.0, 1.0),
            (d.vary(2300.0, 0.05), 300.0, 0.55),
            (d.vary(3200.0, 0.05), 420.0, 0.2),
        ],
        open: d.range(0.3, 0.38),
        breath: d.range(0.3, 0.4),
        rough: 0.9,
        jitter: 0.05,
        band: (260.0, 4000.0),
    }
}

/// Its voice along `keys`, too big for the one neck (see [`great`]), with as
/// much of the scream over the bellow as `torn`: about two octaves up, and
/// never in tune with it. Each flutters at a pace of its own.
fn roar(d: &mut Dice, keys: &[Key], torn: f32) -> Vec<f32> {
    let (low, high) = (drake_throat(d), torn_throat(d));
    let up = d.range(3.6, 3.9);
    let over: Vec<Key> = keys.iter().map(|k| k.raised(up)).collect();
    let mut l = Layers::new();
    l.add(&great(d, &low, keys, (0.6, 0.55), 0.85), 0.0, 1.0);
    l.add(&great(d, &high, &over, (0.5, 0.0), 0.6), 0.0, torn);
    l.buf
}

/// The rattle at the back of its throat, plate on plate, `rate` knocks a
/// second at the most and as hard as `env` has it.
fn rattle(d: &mut Dice, seconds: f32, rate: f32, env: impl Fn(f32) -> f32) -> Vec<f32> {
    chafe(
        d,
        seconds,
        rate,
        &[(260.0, 3.0), (540.0, 3.5), (1150.0, 3.0)],
        env,
    )
}

/// One wing cracked open or brought down: the slap of the hide going taut,
/// the weight of the air under it, and the creak of it after.
fn wing(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thwack(d, 1700.0), 0.0, 0.7);
    l.add(&slump(d, 130.0, 48.0, 0.07, 900.0, 1.1), 0.004, 1.0);
    let creak = chafe(d, 0.3, 70.0, &[(420.0, 3.0), (900.0, 3.0)], |t| {
        bump(t, 0.0, 0.05, 0.3)
    });
    l.add(&creak, 0.02, 0.35);
    l.buf
}

/// A cinder drake's roar: a breath dragged in over the rattle, and then its
/// jaws opened wide on all of it, held there, and let fall back into the
/// rattle.
pub(super) fn notice_drake(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 46.0, 0.0, 0.0, 0.9),
        k(0.28, 46.0, 0.35, 0.05, 1.2),
        k(0.4, 50.0, 0.2, 0.6, 0.85),
        k(0.65, 68.0, 0.7, 1.0, 1.2),
        k(1.0, 90.0, 1.0, 1.0, 1.6),
        k(1.85, 88.0, 1.0, 1.0, 1.6),
        k(2.3, 62.0, 0.7, 0.95, 1.2),
        k(2.85, 42.0, 0.0, 0.7, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&roar(d, &keys, 0.75), 0.0, 1.0);
    l.add(&chest(d, 2.3 * s, 0.8 * s), 0.4 * s, 0.3);
    let throat = rattle(d, 3.0, 34.0, |t| {
        bump(t, 0.0, 0.3, 0.75) + 0.8 * bump(t, 2.1, 2.6, 3.0)
    });
    l.add(&throat, 0.0, 0.4);
    crackle(d, &mut l, 0.7, 2.8, |_| 9.0, 0.12);
    thick(l, 2.0, 3800.0)
}

/// A cinder drake drawing its neck back to snap: the rattle quickening under
/// a growl, and its jaws coming apart.
pub(super) fn tell_drake(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 44.0, 0.0, 0.7, 0.8),
        k(0.12, 47.0, 0.4, 0.95, 0.85),
        k(0.4, 58.0, 0.8, 1.0, 1.1),
        k(0.6, 74.0, 1.0, 1.0, 1.45),
        k(0.69, 70.0, 0.0, 0.8, 1.3),
    ];
    let mut l = Layers::new();
    l.add(&roar(d, &keys, 0.45), 0.0, 1.0);
    let throat = rattle(d, 0.6, 46.0, |t| bump(t, 0.0, 0.42, 0.6));
    l.add(&throat, 0.02, 0.7);
    let jaw = d.vary(330.0, 0.1);
    l.add(
        &knock(d, jaw, 0.05, 0.002, 1800.0),
        d.range(0.3, 0.36),
        0.25,
    );
    darken(&l, 3600.0)
}

/// A cinder drake's fall: a roar that comes apart on the way down, the fire
/// drowning in its throat, the length of it hitting the floor, and its wings
/// coming down over it.
pub(super) fn death_drake(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 84.0, 0.0, 0.9, 1.4),
        k(0.06, 98.0, 1.0, 1.0, 1.65),
        k(0.35, 86.0, 0.95, 1.0, 1.45),
        k(0.8, 58.0, 0.75, 0.9, 1.15),
        k(1.3, 42.0, 0.4, 0.7, 0.95),
        k(1.75, 32.0, 0.0, 0.3, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&roar(d, &keys, 0.8), 0.0, 1.0);
    let drowned = rattle(d, 1.5, 30.0, |t| bump(t, 0.0, 0.7, 1.5));
    l.add(&drowned, 0.5, 0.4);
    // Its chest, and then its neck, and its skull at the end of that.
    let body = d.range(1.2, 1.3);
    l.add(&slump(d, 74.0, 30.0, 0.15, 700.0, 0.9), body, 0.8);
    l.add(&body_fall(d, 88.0, 0.1, 1200.0), body, 0.9);
    l.add(&chest(d, 0.8, 0.1), body, 0.4);
    let skull = body + d.range(0.26, 0.34);
    let bone = d.vary(190.0, 0.06);
    l.add(&knock(d, bone, 0.12, 0.004, 1500.0), skull, 0.4);
    l.add(&slump(d, 100.0, 44.0, 0.07, 900.0, 0.8), skull, 0.4);
    for at in [0.35, 0.62] {
        l.add(&wing(d), body + at + d.range(0.0, 0.08), 0.4);
    }
    // What fire it had left.
    let out = blaze(d, 1.4, 60.0, 420.0, |t| ad(t, 0.2, 0.4));
    l.add(&out, body + 0.2, 0.25);
    crackle(d, &mut l, body + 0.3, body + 1.9, |u| 16.0 - 13.0 * u, 0.2);
    thick(l, 1.2, 4200.0)
}

/// A cinder drake breathing where it lies: air dragged down a long way in,
/// and let out over embers.
pub(super) fn idle_drake(d: &mut Dice) -> Vec<f32> {
    let throat = drake_throat(d);
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.08);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 38.0, 0.0, 0.0, 0.7),
        k(0.6, 38.0, 0.4, 0.05, 0.8),
        k(1.05, 38.0, 0.1, 0.1, 0.75),
        k(1.3, 40.0, 0.7, 0.6, 0.8),
        k(1.9, 38.0, 0.9, 0.7, 0.85),
        k(2.6, 33.0, 0.0, 0.4, 0.7),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.75, 0.5), 0.5), 0.0, 1.0);
    let clack = rattle(d, 1.3, 17.0, |t| bump(t, 0.0, 0.5, 1.3));
    l.add(&clack, 1.2 * s, 0.6);
    let embers = blaze(d, 1.4, 50.0, 260.0, |t| bump(t, 0.0, 0.6, 1.4));
    l.add(&embers, 1.2 * s, 0.35);
    crackle(d, &mut l, 1.3 * s, 2.7 * s, |_| 7.0, 0.16);
    darken(&l, 2600.0)
}

/// A cinder drake crying out at a blow: a bark torn off short, and scale
/// knocked loose.
pub(super) fn hurt_drake(d: &mut Dice) -> Vec<f32> {
    let keys = pain(d, 84.0, 0.56, 1.3, 1.5);
    let mut l = Layers::new();
    l.add(&roar(d, &keys, 0.7), 0.0, 1.0);
    l.add(&chest(d, 0.5, 0.08), 0.0, 0.25);
    let scale = grains(d, 0.3, 60.0, (700.0, 2800.0), 0.004, |t| {
        (1.0 - t / 0.3).powi(2)
    });
    l.add(&scale, 0.02, 0.2);
    thick(l, 2.2, 5000.0)
}

/// A cinder drake's wings cracking open before it swoops, one and then the
/// other, and a roar out along the way it means to go.
pub(super) fn brace_drake(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 60.0, 0.0, 0.8, 1.0),
        k(0.16, 72.0, 0.6, 1.0, 1.3),
        k(0.4, 98.0, 1.0, 1.0, 1.6),
        k(0.62, 104.0, 0.9, 1.0, 1.7),
        k(0.8, 90.0, 0.0, 0.9, 1.4),
    ];
    let mut l = Layers::new();
    l.add(&roar(d, &keys, 0.6), 0.02, 0.8);
    l.add(&wing(d), 0.0, 1.0);
    l.add(&wing(d), d.range(0.09, 0.13), 0.85);
    darken(&l, 4200.0)
}

/// A cinder drake drawing breath, the fire climbing in its throat: air
/// hauled in by the chestful, a rumble rising under it, and the cracking of
/// what is about to be let go, all of it broken off as its jaws come open.
pub(super) fn inhale_drake(d: &mut Dice) -> Vec<f32> {
    const DRAWN: f32 = 0.88;
    let grown = |t: f32| (t / DRAWN).clamp(0.0, 1.0);
    let shut = |t: f32| 1.0 - ((t - 0.95 * DRAWN) / (0.05 * DRAWN)).clamp(0.0, 1.0);
    // Two gulps, the second the longer, down a throat that is opening.
    let throat = Throat {
        breath: 0.6,
        band: (90.0, 1900.0),
        ..drake_throat(d)
    };
    let p = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, mouth: f32| key(at, hz * p, loud, 0.35, mouth);
    let keys = [
        k(0.0, 36.0, 0.0, 0.8),
        k(0.12, 38.0, 0.35, 0.95),
        k(0.26, 40.0, 0.2, 0.9),
        k(0.5, 48.0, 0.7, 1.15),
        k(0.8, 62.0, 1.0, 1.5),
        k(DRAWN, 66.0, 0.0, 1.5),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 0.75);
    let low = blaze(d, DRAWN, 40.0, 190.0, |t| {
        (0.08 + 0.92 * grown(t).powf(1.6)) * shut(t)
    });
    l.add(&low, 0.0, 0.9);
    let climbing = brown(d, samples(DRAWN));
    let mut climbing = sweep(
        &climbing,
        Shape::BandPass,
        |t| 140.0 + 520.0 * grown(t).powi(2),
        |_| 2.2,
    );
    shape(&mut climbing, |t| grown(t).powi(2) * shut(t));
    l.add(&climbing, 0.0, 0.6);
    let plates = rattle(d, DRAWN, 40.0, |t| grown(t) * shut(t));
    l.add(&plates, 0.0, 0.35);
    crackle(d, &mut l, 0.15, 0.93 * DRAWN, |u| 8.0 + 30.0 * u, 0.3);
    darken(&l, 3200.0)
}

/// A cinder drake's fire, for as long as the breath lasts: it catches with a
/// great soft blow, and then it is a torn, buffeting roar with the drake's
/// own under it, until that gives out and leaves the floor burning.
pub(super) fn breath_drake(d: &mut Dice) -> Vec<f32> {
    let pouring = |t: f32| {
        let up = (t / 0.09).clamp(0.0, 1.0);
        let out = ((t - 1.5) / 0.3).clamp(0.0, 1.0);
        up * (1.0 - out) * (1.0 - 0.12 * t)
    };
    let mut l = Layers::new();
    l.add(&slump(d, 104.0, 38.0, 0.16, 700.0, 0.9), 0.0, 0.9);
    // Torn: all of it is ripped open and shut many times a second, the body
    // of it most.
    let ripped = wander(d, 1.8, 0.012);
    let mut deep = blaze(d, 1.8, 42.0, 210.0, pouring);
    for (x, r) in deep.iter_mut().zip(&ripped) {
        *x *= 0.4 + r.abs();
    }
    l.add(&deep, 0.0, 1.0);
    let mut body = blaze(d, 1.8, 180.0, 900.0, pouring);
    for (x, r) in body.iter_mut().zip(&ripped) {
        *x *= 0.2 + 1.3 * r.abs();
    }
    l.add(&body, 0.0, 1.05);
    let mut edge = blaze(d, 1.8, 900.0, 2300.0, pouring);
    for (x, r) in edge.iter_mut().zip(&ripped) {
        *x *= r.max(0.0).powi(2);
    }
    l.add(&edge, 0.02, 0.42);
    let p = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, mouth: f32| key(at, hz * p, loud, 1.0, mouth);
    let keys = [
        k(0.0, 60.0, 0.0, 1.4),
        k(0.1, 70.0, 1.0, 1.7),
        k(0.9, 64.0, 0.9, 1.6),
        k(1.4, 50.0, 0.6, 1.4),
        k(1.65, 42.0, 0.0, 1.1),
    ];
    l.add(&roar(d, &keys, 0.3), 0.0, 0.32);
    crackle(d, &mut l, 0.1, 1.9, |_| 24.0, 0.3);
    thick(l, 1.9, 3400.0)
}

/// A cinder drake calling imps up out of the fire: a howl at the roof that
/// climbs until it splits, with its wings beaten together under it.
pub(super) fn call_drake(d: &mut Dice) -> Vec<f32> {
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 52.0, 0.0, 0.6, 0.8),
        k(0.2, 58.0, 0.35, 0.95, 0.9),
        k(0.55, 84.0, 0.7, 1.0, 1.25),
        k(0.9, 128.0, 1.0, 1.0, 1.6),
        k(1.1, 138.0, 1.0, 1.0, 1.7),
        k(1.18, 120.0, 0.0, 0.9, 1.5),
    ];
    let mut l = Layers::new();
    l.add(&roar(d, &keys, 0.85), 0.0, 1.0);
    let floor = blaze(d, 1.15, 50.0, 300.0, |t| (t / 1.1).clamp(0.0, 1.0).powi(2));
    l.add(&floor, 0.0, 0.35);
    l.add(&wing(d), d.range(0.5, 0.56), 0.4);
    crackle(d, &mut l, 0.3, 1.12, |u| 5.0 + 22.0 * u, 0.2);
    thick(l, 1.6, 4200.0)
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    fn energy(xs: &[f32]) -> f32 {
        xs.iter().map(|x| x * x).sum()
    }

    /// The share of a sound that is in the band from `lo` to `hi` Hz.
    fn share(xs: &[f32], lo: f32, hi: f32) -> f32 {
        energy(&band4(xs, lo, hi)) / energy(xs)
    }

    const ALL: [SoundId; 9] = [
        SoundId::NoticeDrake,
        SoundId::TellDrake,
        SoundId::DeathDrake,
        SoundId::IdleDrake,
        SoundId::HurtDrake,
        SoundId::BraceDrake,
        SoundId::InhaleDrake,
        SoundId::BreathDrake,
        SoundId::CallDrake,
    ];

    #[test]
    fn all_of_it_is_dark_and_none_of_it_hisses() {
        for id in ALL {
            for v in 0..id.variants() {
                let xs = id.render(v);
                let (top, body) = (share(&xs, 3500.0, 9000.0), share(&xs, 40.0, 1400.0));
                assert!(top < 0.02, "{id:?} {v}: {top} of it up there");
                assert!(body > 0.7, "{id:?} {v}: only {body} of it is body");
            }
        }
    }

    #[test]
    fn the_fire_lasts_as_long_as_the_breath_and_never_runs_smooth() {
        let breath = crate::combat::EnemyKind::CinderDrake.breath().unwrap();
        for v in 0..SoundId::BreathDrake.variants() {
            let xs = SoundId::BreathDrake.render(v);
            let end = ((breath.lasts * SR) as usize).min(xs.len());
            assert!(xs.len() as f32 / SR > breath.lasts, "{v}: too short");
            assert!(energy(&xs[end..]) < 0.08 * energy(&xs), "{v}: runs on");
            // As loud near its end as after it has caught, but not one
            // twentieth of a second like the next: it buffets.
            let quarter = end / 4;
            let (early, late) = (
                energy(&xs[quarter..2 * quarter]),
                energy(&xs[2 * quarter..3 * quarter]),
            );
            assert!(late > 0.4 * early, "{v}: {early} then {late}");
            let slices: Vec<f32> = xs[quarter..3 * quarter]
                .chunks((0.02 * SR) as usize)
                .map(energy)
                .collect();
            let mean = slices.iter().sum::<f32>() / slices.len() as f32;
            let uneven = slices.iter().map(|s| (s - mean).abs()).sum::<f32>();
            assert!(uneven > 0.3 * mean * slices.len() as f32, "{v}: smooth");
        }
    }

    #[test]
    fn its_wings_crack_before_it_roars() {
        for v in 0..SoundId::BraceDrake.variants() {
            let xs = SoundId::BraceDrake.render(v);
            let at = |s: f32| (s * SR) as usize;
            assert!(energy(&xs[..at(0.2)]) > 0.12 * energy(&xs), "{v}");
            assert!(xs.len() < at(0.95), "{v}: {}", xs.len());
        }
    }
}
