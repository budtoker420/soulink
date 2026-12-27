//! What the player strikes with, heard over the sound of what is struck:
//! each kind of weapon bites in its own way, so an axe never sounds like a
//! sword whatever it lands on. Beside them the killing blow, which is the
//! player's reward and the heaviest of them, and a heavy swing drawn back.
//!
//! Each is short and says one thing: the body's own sound (see
//! [`super::combat`]) tells the rest.

use super::combat::{drag, hollow, steel, stick, struck, tap, thud};
use super::materials::{HIDE, chafe, solid};
use super::world::groan;
use crate::sound::dsp::*;

/// Something giving way under a weight, from `lo` to `hi` Hz: one break
/// after another, thick at first, each a small solid thing of its own, with
/// the mass of it grinding together under them.
pub(super) fn crunch(d: &mut Dice, seconds: f32, tau: f32, lo: f32, hi: f32) -> Vec<f32> {
    let dies = |t: f32| ad(t, 0.0015, tau);
    let mid = (lo * hi).sqrt();
    let mut l = Layers::new();
    let mass = [(lo * 1.2, 1.5), (mid * 0.8, 2.0), (mid * 1.5, 2.5)];
    l.add(&chafe(d, seconds, 420.0, &mass, dies), 0.0, 0.8);
    l.add(&grains(d, seconds, 150.0, (lo, mid), 0.009, dies), 0.0, 1.0);
    l.add(
        &grains(d, seconds, 260.0, (mid, hi * 1.5), 0.003, dies),
        0.0,
        1.0,
    );
    l.buf
}

/// A sword's edge going in and coming free: the chop of it, the blade drawn
/// through what it cut, which is heard in the steel itself, and the steel
/// left singing for a moment as it comes out.
pub(super) fn bite_blade(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let free = d.vary(0.045, 0.15);
    let base = d.vary(820.0, 0.08);
    let mut edge = Layers::new();
    edge.add(&tap(d, 0.0002), 0.0, 1.0);
    edge.add(&drag(d, free, |t| 0.4 + 0.6 * t / free), 0.0, 0.5);
    edge.add(&tap(d, 0.0002), free, 0.6);
    l.add(&steel(d, &edge.buf, base, 3400.0, 0.26), 0.0, 1.0);
    let f = d.vary(330.0, 0.1);
    l.add(&hollow(d, f, 0.05), 0.0, 0.45);
    l.add(&thud(d, 240.0, 120.0, 0.022), 0.0, 0.3);
    let edge = snap(d, 0.0014, 3000.0, 12_000.0);
    struck(l, 1.8, &edge, 0.55)
}

/// An axe's head chopping home: a hard wooden thock with the haft's knock
/// in it, and what it struck splitting.
pub(super) fn bite_axe(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(290.0, 0.08);
    l.add(&hollow(d, f, 0.1), 0.0, 1.0);
    l.add(&thud(d, 170.0, 62.0, 0.045), 0.0, 0.25);
    l.add(&crunch(d, 0.14, 0.03, 500.0, 2600.0), 0.003, 1.3);
    let hit = tap(d, 0.0003);
    let base = d.vary(520.0, 0.08);
    l.add(&steel(d, &hit, base, 2200.0, 0.14), 0.0, 0.35);
    let edge = snap(d, 0.0022, 1800.0, 9500.0);
    struck(l, 3.4, &edge, 0.35)
}

/// A mace, a hammer or a staff crushing what it lands on: all weight, and
/// things breaking under it.
pub(super) fn bite_blunt(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thud(d, 150.0, 48.0, 0.07), 0.0, 0.4);
    l.add(&thud(d, 310.0, 150.0, 0.03), 0.0, 0.6);
    l.add(&crunch(d, 0.22, 0.045, 260.0, 1900.0), 0.004, 1.4);
    // A second, smaller give as it settles in.
    let late = d.range(0.045, 0.075);
    l.add(&crunch(d, 0.1, 0.02, 400.0, 2400.0), late, 0.35);
    let crack = snap(d, 0.0025, 900.0, 7000.0);
    struck(l, 3.0, &crack, 0.4)
}

/// A dagger's point: in, and gone. A small hard blade punched through hide
/// and stopped at the hilt.
pub(super) fn bite_knife(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(1350.0, 0.08);
    let drawn = drag(d, 0.04, |t| ad(t, 0.001, 0.014));
    l.add(&steel(d, &drawn, base, 3000.0, 0.08), 0.0, 0.8);
    let hide = chafe(d, 0.05, 700.0, &HIDE, |t| ad(t, 0.001, 0.012));
    l.add(&hide, 0.0, 0.7);
    let f = d.vary(620.0, 0.1);
    l.add(&stick(d, f, 0.04), 0.0, 0.7);
    l.add(&thud(d, 260.0, 140.0, 0.014), 0.0, 0.3);
    let point = snap(d, 0.0012, 3000.0, 12_000.0);
    struck(l, 2.8, &point, 0.4)
}

/// A bare fist: a flat smack of knuckles with an arm behind it.
pub(super) fn bite_fist(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut smack = band4(&pink(d, samples(0.09)), 260.0, 1900.0);
    shape(&mut smack, |t| ad(t, 0.0015, 0.014));
    l.add(&smack, 0.0, 1.4);
    l.add(&thud(d, 175.0, 80.0, 0.04), 0.0, 0.35);
    let f = d.vary(480.0, 0.1);
    l.add(&stick(d, f, 0.025), 0.001, 0.4);
    let skin = snap(d, 0.0018, 1500.0, 6500.0);
    struck(l, 3.2, &skin, 0.25)
}

/// The blow that kills. A crack, the whole weight of it going down into the
/// ground, the break of whatever it was, and a breath of steel left hanging
/// over it.
pub(super) fn kill_blow(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let tau = d.vary(0.12, 0.08);
    // A hair behind the crack: weight is slower to arrive than an edge.
    l.add(&thud(d, 115.0, 42.0, tau), 0.007, 0.5);
    // The body of the blow: a thick thing struck once, and dead.
    let hit = tap(d, 0.0025);
    let f = d.vary(96.0, 0.06);
    let body = solid(d, &hit, f, &[1.0, 1.62, 2.7], 0.3, 900.0);
    l.add(&body, 0.0, 0.45);
    l.add(&thud(d, 330.0, 125.0, 0.04), 0.0, 0.5);
    l.add(&crunch(d, 0.3, 0.06, 350.0, 2800.0), 0.003, 1.9);
    let late = d.range(0.06, 0.1);
    l.add(&crunch(d, 0.12, 0.025, 500.0, 3000.0), late, 0.35);
    let mut out = Layers::new();
    let crack = snap(d, 0.003, 1200.0, 11_000.0);
    out.add(&struck(l, 4.2, &crack, 0.5), 0.0, 1.0);
    // Swelling out from under the crack rather than struck with it.
    let hit = tap(d, 0.0003);
    let base = d.vary(610.0, 0.05);
    let mut hang = steel(d, &hit, base, 2600.0, 0.7);
    shape(&mut hang, |t| 1.0 - (-t / 0.03).exp());
    out.add(&hang, 0.01, 0.14);
    out.buf
}

/// A heavy swing drawn back and held: a grip tightening on leather, and the
/// weapon's haft straining in it until it is let go.
pub(super) fn heavy_draw(d: &mut Dice) -> Vec<f32> {
    let len = d.range(0.5, 0.54);
    // Taken up at once and then held: let go early, nothing swells after it.
    let rising = |t: f32| bump(t, 0.0, len * 0.3, len);
    let mut l = Layers::new();
    let grip = grains(d, len, 60.0, (350.0, 1100.0), 0.007, rising);
    l.add(&grip, 0.0, 0.8);
    let raw = pink(d, samples(len));
    let mut air = lowpass4(
        &sweep(
            &raw,
            Shape::BandPass,
            |t| 220.0 + 700.0 * (t / len).powi(2),
            |_| 2.5,
        ),
        2000.0,
    );
    shape(&mut air, rising);
    l.add(&air, 0.0, 0.6);
    // The strain: the haft and the leather round it creaking lower than any
    // note, tighter and tighter.
    let (lo, hi) = (d.vary(48.0, 0.08), d.vary(95.0, 0.08));
    let bends = [(105.0, 3.0), (215.0, 3.0), (560.0, 4.0)];
    let mut strain = groan(d, len, lo, hi, &bends);
    shape(&mut strain, rising);
    drive(&mut strain, 2.0);
    l.add(&strain, 0.0, 0.7);
    // And the weight of it, gathering.
    let mut weight = band4(&brown(d, samples(len)), 70.0, 190.0);
    shape(&mut weight, rising);
    l.add(&weight, 0.0, 1.0);
    lowpass4(&l.buf, 2500.0)
}
