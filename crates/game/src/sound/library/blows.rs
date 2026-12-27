//! What the player strikes with, heard over the sound of what is struck:
//! each kind of weapon bites in its own way, so an axe never sounds like a
//! sword whatever it lands on. Beside them the killing blow, which is the
//! player's reward and the heaviest of them, and a heavy swing drawn back.
//!
//! Each is short and says one thing: the body's own sound (see
//! [`super::combat`]) tells the rest.

use super::combat::{hollow, steel, stick, struck, tap, thud};
use crate::sound::dsp::*;

/// Something giving way under a weight: thick dark noise that crackles.
fn crunch(d: &mut Dice, seconds: f32, tau: f32, lo: f32, hi: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let mut mass = band4(&pink(d, samples(seconds)), lo, hi);
    shape(&mut mass, |t| ad(t, 0.0015, tau));
    l.add(&mass, 0.0, 0.7);
    let bits = grains(d, seconds, 220.0, (lo * 1.5, hi * 1.6), 0.003, |t| {
        (-t / tau).exp()
    });
    l.add(&bits, 0.0, 1.0);
    l.buf
}

/// An edge drawn through something: a band of air falling fast from `from`
/// to `to` Hz.
fn slice(d: &mut Dice, seconds: f32, from: f32, to: f32) -> Vec<f32> {
    let raw = noise(d, samples(seconds));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| to + (from - to) * (-t / (seconds * 0.3)).exp(),
        |_| 1.6,
    );
    let mut out = lowpass4(&swept, 7000.0);
    shape(&mut out, |t| ad(t, 0.003, seconds * 0.22));
    out
}

/// A sword's edge going in: a quick falling slice, and the blade itself
/// singing for a moment as it comes free.
pub(super) fn bite_blade(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let len = d.vary(0.13, 0.12);
    let from = d.vary(5200.0, 0.1);
    l.add(&slice(d, len, from, 1300.0), 0.0, 1.0);
    let hit = tap(d, 0.0002);
    let base = d.vary(820.0, 0.08);
    l.add(&steel(d, &hit, base, 3600.0, 0.22), 0.002, 0.45);
    l.add(&thud(d, 240.0, 120.0, 0.022), 0.0, 0.3);
    let edge = snap(d, 0.0018, 3000.0, 12_000.0);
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

/// A dagger's point: in, and gone.
pub(super) fn bite_knife(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let from = d.vary(4300.0, 0.1);
    l.add(&slice(d, 0.07, from, 1500.0), 0.0, 1.0);
    let f = d.vary(620.0, 0.1);
    l.add(&stick(d, f, 0.03), 0.0, 0.5);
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

/// The blow that kills. A crack, a long drop the ear follows down, the
/// break of whatever it was, and a breath of steel left hanging over it.
pub(super) fn kill_blow(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (from, tau) = (d.vary(165.0, 0.06), d.vary(0.12, 0.08));
    let drop = glide(0.55, from, 41.0, 0.075, |t| ad(t, 0.002, tau));
    l.add(&drop, 0.0, 0.5);
    l.add(&thud(d, 330.0, 125.0, 0.04), 0.0, 0.6);
    l.add(&crunch(d, 0.3, 0.06, 300.0, 2600.0), 0.003, 1.5);
    let late = d.range(0.06, 0.1);
    l.add(&crunch(d, 0.12, 0.025, 500.0, 3000.0), late, 0.35);
    let mut out = Layers::new();
    let crack = snap(d, 0.003, 1200.0, 11_000.0);
    out.add(&struck(l, 3.0, &crack, 0.55), 0.0, 1.0);
    // Swelling out from under the crack rather than struck with it.
    let hit = tap(d, 0.0003);
    let base = d.vary(610.0, 0.05);
    let mut hang = steel(d, &hit, base, 2600.0, 0.7);
    shape(&mut hang, |t| 1.0 - (-t / 0.03).exp());
    out.add(&hang, 0.01, 0.14);
    out.buf
}

/// A heavy swing drawn back and held: a grip tightening on leather, and the
/// weapon's own low note tightening with it until it is let go.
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
    l.add(&air, 0.0, 1.0);
    // The strain, a little rough so that it is never a tone.
    let (lo, hi) = (d.vary(95.0, 0.05), d.vary(150.0, 0.05));
    let shake = wander(d, len, 0.02);
    let mut strain = glide(len, lo, hi, len * 0.6, rising);
    for (x, w) in strain.iter_mut().zip(&shake) {
        *x *= 0.7 + 0.3 * w;
    }
    drive(&mut strain, 2.0);
    l.add(&strain, 0.0, 0.55);
    lowpass4(&l.buf, 2500.0)
}
