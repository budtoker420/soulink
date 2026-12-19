//! The player's weapons and guard: swings, blows landing, the bow.

use super::materials::*;
use crate::sound::dsp::*;

pub(super) fn swing_light(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(0.11, 0.1);
    let end = peak + d.vary(0.17, 0.1);
    let mut l = Layers::new();
    let (top, edge_top) = (d.vary(2000.0, 0.1), d.vary(4200.0, 0.1));
    let body = whoosh(d, end + 0.02, peak, end, 350.0, top, 1.3);
    // The blade's edge sings a little at the fastest point.
    let edge = whoosh(d, end + 0.02, peak, end, 900.0, edge_top, 6.0);
    let mut air = filter(&noise(d, samples(end)), Shape::LowPass, 420.0, 0.7);
    shape(&mut air, |t| bump(t, 0.0, peak, end).powi(2));
    l.add(&body, 0.0, 1.0)
        .add(&edge, 0.0, 0.22)
        .add(&air, 0.0, 0.45);
    l.buf
}

pub(super) fn swing_heavy(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(0.26, 0.08);
    let end = peak + d.vary(0.3, 0.1);
    let mut l = Layers::new();
    let top = d.vary(1500.0, 0.1);
    let body = whoosh(d, end + 0.02, peak, end, 200.0, top, 1.0);
    let mut rumble = filter(&noise(d, samples(end)), Shape::LowPass, 260.0, 0.8);
    shape(&mut rumble, |t| bump(t, 0.0, peak, end).powi(2));
    // The weight of air pushed aside.
    let push = glide(end, 70.0, 95.0, 0.2, |t| bump(t, 0.0, peak, end).powi(2));
    l.add(&body, 0.0, 1.0)
        .add(&rumble, 0.0, 0.6)
        .add(&push, 0.0, 0.3);
    l.buf
}

pub(super) fn miss(d: &mut Dice) -> Vec<f32> {
    let raw = noise(d, samples(0.34));
    let top = d.vary(1800.0, 0.15);
    let mut tail = sweep(
        &raw,
        Shape::BandPass,
        |t| 300.0 + top * (-t / 0.12).exp(),
        |_| 1.4,
    );
    shape(&mut tail, |t| ad(t, 0.012, 0.09));
    let mut l = Layers::new();
    l.add(&tail, 0.0, 1.0);
    // Cloth flapping as the arm comes through.
    for k in 0..2 {
        let mut flap = filter(&noise(d, samples(0.05)), Shape::LowPass, 1200.0, 0.7);
        shape(&mut flap, |t| ad(t, 0.002, 0.012));
        l.add(&flap, 0.02 + 0.05 * k as f32 + d.range(0.0, 0.02), 0.3);
    }
    l.buf
}

// ----- hits ----------------------------------------------------------------------

pub(super) fn hit_bone(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.012, 0.0018, 1800.0, 12_000.0), 0.0, 0.8);
    let f = d.vary(720.0, 0.12);
    l.add(&bone(d, f, 0.075), 0.0, 1.0);
    // The hollow of a skull or a ribcage.
    let f = d.vary(280.0, 0.1);
    l.add(&knock(d, f, 0.09, 0.003, 2500.0), 0.0, 0.6);
    // Loose bones rattling after the blow.
    let rattles = d.int(3, 5);
    for k in 0..rattles {
        let f = d.range(1200.0, 2600.0);
        let at = d.range(0.02, 0.14);
        let click = bone(d, f, 0.03);
        l.add(&click, at, 0.3 * 0.8f32.powi(k as i32));
    }
    let tail = breath(d, 0.15, 1500.0, 5000.0, |t| ad(t, 0.001, 0.035));
    l.add(&tail, 0.0, 0.2);
    l.buf
}

pub(super) fn hit_flesh(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.002, 500.0, 5000.0), 0.0, 0.9);
    l.add(&thud(d, 170.0, 65.0, 0.045), 0.0, 0.7);
    // The wet of it: a resonant band falling fast, and a few bubbles.
    let top = d.vary(1100.0, 0.15);
    let raw = noise(d, samples(0.2));
    let mut squelch = sweep(
        &raw,
        Shape::BandPass,
        |t| 350.0 + top * (-t / 0.05).exp(),
        |_| 5.0,
    );
    let wet = wander(d, 0.2, 0.015);
    for (i, x) in squelch.iter_mut().enumerate() {
        *x *= ad(time(i), 0.004, 0.05) * (0.6 + 0.4 * wet[i]);
    }
    l.add(&squelch, 0.002, 0.8);
    for _ in 0..d.int(2, 3) {
        let b = bubble(d.range(350.0, 800.0), 0.06, d.range(2.0, 5.0), 0.02);
        let at = d.range(0.01, 0.08);
        l.add(&b, at, 0.25);
    }
    let tail = breath(d, 0.25, 80.0, 900.0, |t| ad(t, 0.002, 0.07));
    l.add(&tail, 0.0, 0.35);
    l.buf
}

pub(super) fn hit_armour(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.01, 0.0015, 2500.0, 14_000.0), 0.0, 0.8);
    let f = d.vary(440.0, 0.1);
    l.add(&metal(d, f, 0.6, 0.8, 0.0015), 0.0, 1.0);
    l.add(&thud(d, 120.0, 45.0, 0.08), 0.0, 0.45);
    // A loose piece of the armour clanking a beat later.
    let f = f * d.range(1.5, 1.9);
    let at = d.range(0.03, 0.06);
    l.add(&metal(d, f, 0.15, 1.4, 0.001), at, 0.3);
    let tail = breath(d, 0.3, 2500.0, 7000.0, |t| ad(t, 0.001, 0.08));
    l.add(&tail, 0.0, 0.25);
    l.buf
}

pub(super) fn thump(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thud(d, 120.0, 45.0, 0.12), 0.0, 1.0);
    let click = filter(
        &crack(d, 0.015, 0.004, 30.0, 20_000.0),
        Shape::LowPass,
        300.0,
        0.7,
    );
    l.add(&click, 0.0, 0.35);
    l.buf
}

// ----- the bow ---------------------------------------------------------------------

pub(super) fn bow_draw(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (from, to) = (d.range(25.0, 35.0), d.range(80.0, 100.0));
    let res = [(420.0, 9.0), (1050.0, 10.0), (2300.0, 12.0)];
    let mut c = creak(d, 0.38, from, to, &res);
    shape(&mut c, |t| bump(t, 0.0, 0.25, 0.38));
    l.add(&c, 0.0, 0.7);
    let rub = breath(d, 0.38, 300.0, 2000.0, |t| bump(t, 0.0, 0.2, 0.38));
    l.add(&rub, 0.0, 0.3);
    l.buf
}

pub(super) fn bow_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(118.0, 0.05);
    l.add(&pluck(d, f, 0.45, 0.4, 0.32), 0.0, 1.0);
    l.add(&crack(d, 0.006, 0.0012, 1200.0, 9000.0), 0.0, 0.4);
    let raw = noise(d, samples(0.06));
    let mut thwip = sweep(
        &raw,
        Shape::BandPass,
        |t| 1200.0 + 2300.0 * (t / 0.06),
        |_| 2.0,
    );
    shape(&mut thwip, |t| bump(t, 0.0, 0.012, 0.06));
    l.add(&thwip, 0.004, 0.35);
    let f = d.vary(210.0, 0.08);
    l.add(&knock(d, f, 0.06, 0.002, 3000.0), 0.0, 0.45);
    l.buf
}

pub(super) fn arrow_impact(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.0012, 2000.0, 12_000.0), 0.0, 0.9);
    let f = d.vary(1150.0, 0.1);
    l.add(&bone(d, f, 0.05), 0.0, 0.9);
    // The shaft quivering where it stuck.
    let rate = d.range(30.0, 40.0);
    let quiver = glide(0.18, 185.0, 175.0, 0.1, |t| {
        ad(t, 0.002, 0.05) * (0.5 + 0.5 * (std::f32::consts::TAU * rate * t).sin())
    });
    l.add(&quiver, 0.0, 0.12);
    l.add(&thud(d, 220.0, 110.0, 0.025), 0.0, 0.35);
    l.buf
}

pub(super) fn arrow_wall(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.006, 0.001, 2500.0, 14_000.0), 0.0, 0.8);
    let f = d.vary(2300.0, 0.1);
    let stone = modal(
        &strike(d, 0.0006, 12_000.0),
        &[(f, 0.02, 1.0), (f * 1.7, 0.015, 0.6)],
        0.05,
    );
    l.add(&stone, 0.0, 0.4);
    // The shaft bouncing and clattering down.
    let mut at = d.range(0.07, 0.11);
    let mut gain = 0.5;
    for _ in 0..d.int(2, 3) {
        let f = d.range(950.0, 1400.0);
        let click = bone(d, f, 0.04);
        l.add(&click, at, gain);
        at += d.range(0.04, 0.08);
        gain *= 0.6;
    }
    let skitter = grit(d, 0.25, |t| 400.0 * (-t / 0.08).exp(), 2500.0, 8000.0);
    l.add(&skitter, at - 0.05, 0.12);
    l.buf
}

// ----- the player's guard -------------------------------------------------------------

/// A blow taken on the guard: a hard, short clack of steel on steel (or on a
/// shield's boss), damped at once by the grip, the wood of a haft or a shield
/// knocking under it, and the weight of the blow in the arms.
pub(super) fn block(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.01, 0.0012, 2200.0, 13_000.0), 0.0, 0.85);
    // Held steel rings short: the hand on it kills the ring.
    let f = d.vary(620.0, 0.1);
    l.add(&metal(d, f, 0.22, 1.2, 0.0012), 0.0, 0.9);
    let f = d.vary(210.0, 0.1);
    l.add(&knock(d, f, 0.08, 0.003, 2200.0), 0.0, 0.55);
    l.add(&thud(d, 135.0, 55.0, 0.06), 0.0, 0.6);
    // The edges grinding as the blow is turned.
    let raw = noise(d, samples(0.12));
    let lo = d.vary(2600.0, 0.1);
    let mut grind = sweep(&raw, Shape::BandPass, |t| lo + 1800.0 * (t / 0.12), |_| 4.0);
    shape(&mut grind, |t| ad(t, 0.004, 0.03));
    l.add(&grind, 0.01, 0.25);
    l.buf
}

/// A parry: a bright, clean ring of steel meeting steel at the right moment,
/// left to sing, with a quick scrape of the blades sliding apart. Little low
/// end: it is all edge.
pub(super) fn parry(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.0012, 3500.0, 16_000.0), 0.0, 0.75);
    let f = d.vary(1350.0, 0.06);
    l.add(&metal(d, f, 0.9, 0.7, 0.0008), 0.0, 1.0);
    // A second, higher ring a hair later: the other blade.
    let g = f * d.range(1.45, 1.6);
    l.add(&metal(d, g, 0.6, 0.8, 0.0005), d.range(0.004, 0.009), 0.45);
    let raw = noise(d, samples(0.1));
    let mut scrape = sweep(
        &raw,
        Shape::BandPass,
        |t| 3500.0 + 3500.0 * (t / 0.1),
        |_| 6.0,
    );
    shape(&mut scrape, |t| bump(t, 0.0, 0.015, 0.1));
    l.add(&scrape, 0.005, 0.35);
    l.buf
}

/// The guard beaten down: a heavy, dull clang, the weapon knocked aside and
/// rattling, and the blow's weight thudding through.
pub(super) fn guard_break(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.014, 0.002, 900.0, 9000.0), 0.0, 0.8);
    let f = d.vary(310.0, 0.08);
    l.add(&metal(d, f, 0.45, 1.3, 0.0025), 0.0, 0.85);
    l.add(&thud(d, 115.0, 38.0, 0.16), 0.0, 0.85);
    // The weapon knocked loose in the hand, clattering.
    let mut at = d.range(0.06, 0.09);
    let mut gain = 0.45;
    for _ in 0..d.int(2, 3) {
        let f = d.range(700.0, 1100.0);
        l.add(&metal(d, f, 0.12, 1.5, 0.001), at, gain);
        at += d.range(0.05, 0.09);
        gain *= 0.6;
    }
    let n = d.int(5, 8);
    let gear = jingle(d, n, 0.02, 0.25, 1.0);
    l.add(&gear, 0.0, 0.3);
    l.buf
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn weapons_and_blows_sit_where_they_should_in_the_spectrum() {
        // Heavy things have weight at the bottom; light things do not.
        assert!(mean(SoundId::Thump).low > 0.6);
        assert!(mean(SoundId::HitArmour).low > mean(SoundId::HitBone).low);
        assert!(mean(SoundId::SwingHeavy).centroid < mean(SoundId::SwingLight).centroid);
        // Metal rings longer than bone.
        assert!(mean(SoundId::HitArmour).seconds > mean(SoundId::HitBone).seconds);
        // A parry rings bright and long; a block is short and duller; a
        // broken guard is the heaviest of the three.
        assert!(mean(SoundId::Parry).centroid > mean(SoundId::Block).centroid);
        assert!(mean(SoundId::Parry).seconds > mean(SoundId::Block).seconds);
        assert!(mean(SoundId::GuardBreak).low > mean(SoundId::Parry).low);
        assert!(mean(SoundId::GuardBreak).centroid < mean(SoundId::Parry).centroid);
    }
}
