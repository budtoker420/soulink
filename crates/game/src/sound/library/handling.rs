//! Handling what is carried, the screens, and what a rare find sounds like.
//!
//! Each thing is heard as what it is made of. The recipes are the fullest
//! play of the sound, a thing put on; taking it off, dropping it or moving
//! it about the pack is the same sound played lower or softer (see
//! `Handling` in the sound module). A bright instant opens each, and what
//! follows is dense and dark: plates knocking, rings pouring, a strap drawn.
//!
//! The screens are heard thousands of times, so they are hardly sounds at
//! all: leather, a buckle, a knuckle on wood.
//!
//! The rare finds are the best the game has to give. Each is iron landing
//! and a tone that blooms out of it, on the notes of the level-up's bell
//! (see [`reward::STRIKE`]), so the two may ring together.

use super::combat::steel;
use super::materials::{CLOTH, HIDE, WOOD, chafe, solid};
use super::reward::{STRIKE, mallet, swell};
use super::world::{dull_knock, groan, low_thump, tap};
use crate::sound::dsp::*;

/// The last step of every recipe here: a lead as long as the fade-in every
/// finished sound gets, so the fade cannot blunt the moment of contact.
fn done(l: Layers) -> Vec<f32> {
    let mut out = vec![0.0; samples(FADE_IN)];
    out.extend(l.buf);
    out
}

/// A buckle, a ring or a stud: a small piece of dark iron ticking, at `f`
/// Hz and up.
fn tick(d: &mut Dice, f: f32, t60: f32) -> Vec<f32> {
    let f = d.vary(f, 0.08);
    let partials = [
        (f, t60, 1.0),
        (f * d.range(1.5, 1.62), t60 * 0.7, 0.6),
        (f * d.range(2.3, 2.6), t60 * 0.45, 0.35),
    ];
    modal(&tap(d, 0.0006, 7000.0), &partials, t60 * 1.3 + 0.01)
}

/// Two pieces of plate knocking together: a dense clank from `base` Hz up,
/// gone in about `t60` seconds, with the edge of the contact on it.
fn clank(d: &mut Dice, base: f32, centre: f32, t60: f32) -> Vec<f32> {
    let hit = tap(d, 0.0009, 7000.0);
    let mut body = steel(d, &hit, base, centre, t60);
    drive(&mut body, 2.2);
    let mut l = Layers::new();
    l.add(&body, 0.0, 1.0);
    l.add(&snap(d, 0.0012, 1500.0, 11_000.0), 0.0, 0.5);
    l.buf
}

/// Something soft with weight in it landing in the hand or against the
/// body: a dull pat, its own hide creasing, and a low push under it.
fn pat(d: &mut Dice, f: f32, weight: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(
        &dull_knock(d, f * 0.7, &[1.0, 1.7, 2.6], 0.06, 0.004, 2600.0),
        0.0,
        1.0,
    );
    l.add(
        &chafe(d, 0.07, 420.0, &HIDE, |t| ad(t, 0.002, 0.018)),
        0.0,
        0.5,
    );
    l.add(&low_thump(d, 170.0, 70.0, 0.025), 0.0, 0.5 * weight);
    drive(&mut l.buf, 1.5);
    l.buf
}

/// Plate armour picked up, put on or put by: a strap drawn through, two or
/// three plates knocking home one on the other, and the weight of them.
pub(super) fn handle_plate(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let strap = chafe(d, 0.36, 300.0, &HIDE, |t| bump(t, 0.0, 0.14, 0.36));
    l.add(&strap, 0.0, 0.2);
    let base = d.range(330.0, 420.0);
    let first = d.range(0.01, 0.025);
    l.add(&clank(d, base * 1.45, 3300.0, 0.12), first, 0.6);
    let home = first + d.range(0.075, 0.11);
    l.add(&clank(d, base, 2500.0, 0.26), home, 1.0);
    l.add(&low_thump(d, 130.0, 62.0, 0.045), home, 0.3);
    if d.chance(0.6) {
        let f = base * d.range(1.5, 1.8);
        l.add(&clank(d, f, 3300.0, 0.09), home + d.range(0.07, 0.12), 0.35);
    }
    done(l)
}

/// Mail picked up, put on or put by: a pour of small rings that runs down
/// and settles, and the heap's own weight.
pub(super) fn handle_mail(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let peak = d.range(0.05, 0.08);
    let end = d.range(0.36, 0.44);
    let pour = move |t: f32| bump(t, -0.02, peak, end);
    // The rings, in two sizes: the fine ones pour, the heavy ones chink.
    let fine = lowpass4(
        &grains(d, end, 170.0, (1900.0, 4600.0), 0.009, pour),
        6000.0,
    );
    l.add(&fine, 0.0, 0.9);
    let chinks = grains(d, end, 45.0, (1000.0, 2100.0), 0.02, pour);
    l.add(&chinks, 0.0, 0.75);
    let heap = chafe(d, end, 260.0, &HIDE, pour);
    l.add(&heap, 0.0, 0.35);
    drive(&mut l.buf, 1.8);
    l.add(&pat(d, 210.0, 0.8), peak, 0.5);
    done(l)
}

/// Leather picked up, put on or put by: it creaks as it bends, is slapped
/// flat, and a buckle ticks shut.
pub(super) fn handle_leather(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (from, to) = (d.range(75.0, 100.0), d.range(130.0, 180.0));
    let res = [(480.0, 3.5), (960.0, 4.0), (1750.0, 3.0)];
    let mut creak = groan(d, 0.2, from, to, &res);
    shape(&mut creak, |t| bump(t, -0.02, 0.08, 0.2));
    l.add(&creak, 0.0, 0.6);
    l.add(
        &chafe(d, 0.3, 260.0, &HIDE, |t| bump(t, 0.0, 0.14, 0.3)),
        0.0,
        0.45,
    );
    let slap = d.range(0.1, 0.13);
    l.add(&snap(d, 0.0015, 900.0, 8000.0), slap, 0.4);
    l.add(&pat(d, 340.0, 0.4), slap, 0.9);
    l.add(&tick(d, 2100.0, 0.035), slap + d.range(0.08, 0.12), 0.4);
    drive(&mut l.buf, 2.2);
    done(l)
}

/// Cloth picked up, put on or put by: a fold shaken out and gathered in.
pub(super) fn handle_cloth(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let out = d.range(0.05, 0.08);
    let shaken = chafe(d, 0.2, 330.0, &CLOTH, |t| bump(t, 0.0, out, 0.2));
    l.add(&shaken, 0.0, 0.8);
    let at = d.range(0.13, 0.17);
    let gathered = chafe(d, 0.26, 260.0, &CLOTH, |t| bump(t, 0.0, 0.05, 0.26));
    l.add(&gathered, at, 1.0);
    drive(&mut l.buf, 2.4);
    l.add(&pat(d, 170.0, 0.7), at + 0.03, 0.4);
    done(l)
}

/// An edged or iron weapon taken in hand or put by: the edge drawn along
/// the lip of its sheath, coming free with a ring.
pub(super) fn handle_blade(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let free = d.range(0.15, 0.19);
    // Steel dragged on iron: thousands of tiny strikes set the blade's own
    // modes going, faster and harder until it is out.
    let drag = grains(d, free, 1500.0, (1800.0, 5500.0), 0.0015, |t| {
        (0.12 + 0.88 * (t / free).powi(2)).min(1.0)
    });
    let base = d.vary(1080.0, 0.05);
    let mut blade = steel(d, &drag, base, 3000.0, 0.34);
    drive(&mut blade, 2.0);
    l.add(&lowpass4(&blade, 6500.0), 0.0, 1.0);
    let off = tap(d, 0.0004, 9000.0);
    l.add(&steel(d, &off, base, 3200.0, 0.4), free, 0.55);
    l.add(&snap(d, 0.0015, 2500.0, 12_000.0), free, 0.35);
    // The hand closing on the grip.
    l.add(&pat(d, 240.0, 0.8), 0.0, 0.3);
    done(l)
}

/// A bow, a staff or a wooden shield taken in hand or put by: a palm on the
/// haft, the butt of it knocked down, a creak as it takes the grip.
pub(super) fn handle_wood(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&pat(d, 420.0, 0.2), 0.0, 0.6);
    let at = d.range(0.07, 0.11);
    let f = d.range(280.0, 340.0);
    let mut knock = dull_knock(d, f, &WOOD, 0.13, 0.0008, 6500.0);
    drive(&mut knock, 2.6);
    l.add(&knock, at, 1.0);
    l.add(&snap(d, 0.0012, 1200.0, 9000.0), at, 0.4);
    l.add(&low_thump(d, 130.0, 75.0, 0.03), at, 0.25);
    let mut creak = groan(d, 0.16, 60.0, 90.0, &[(620.0, 5.0), (1300.0, 4.0)]);
    shape(&mut creak, |t| bump(t, 0.0, 0.05, 0.16));
    l.add(&creak, at + 0.05, 0.3);
    done(l)
}

/// A ring, an amulet or a trinket picked up, put on or put by: small gold
/// turned over in the palm, its chain running after it.
pub(super) fn handle_jewel(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    let f = d.range(1500.0, 1800.0);
    for k in 0..d.int(2, 3) {
        let (f, t60) = (f * d.range(1.0, 1.5), d.range(0.09, 0.16));
        l.add(&tick(d, f, t60), at, 1.0 - 0.2 * k as f32);
        at += d.range(0.045, 0.08);
    }
    let run = grains(d, 0.2, 130.0, (2400.0, 5000.0), 0.005, |t| {
        bump(t, 0.0, 0.07, 0.2)
    });
    l.add(&run, 0.05, 0.5);
    drive(&mut l.buf, 1.8);
    l.add(&pat(d, 330.0, 0.3), 0.0, 0.35);
    done(l)
}

/// A potion's bottle picked up or put on the belt: thick glass set against
/// glass, and what is in it lapping.
pub(super) fn handle_glass(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.range(1150.0, 1450.0);
    let bottle = |d: &mut Dice, f: f32, t60: f32| {
        let partials = [
            (f, t60, 1.0),
            (f * 1.006, t60 * 0.9, 0.5),
            (f * 2.32, t60 * 0.7, 0.9),
            (f * 3.9, t60 * 0.45, 0.6),
        ];
        modal(&tap(d, 0.0003, 9000.0), &partials, t60 * 1.2 + 0.01)
    };
    l.add(&bottle(d, f, 0.16), 0.0, 0.8);
    let at = d.range(0.06, 0.09);
    let other = f * d.range(1.12, 1.3);
    l.add(&bottle(d, other, 0.12), at, 0.45);
    l.add(&pat(d, 280.0, 0.4), 0.0, 0.6);
    // The liquor: two small laps, each a bubble's rising note.
    let mut lap = at + 0.03;
    for _ in 0..2 {
        let f = d.range(420.0, 620.0);
        let drop = glide(0.06, f, f * 1.5, 0.03, |t| ad(t, 0.006, 0.014));
        l.add(&drop, lap, 0.35);
        lap += d.range(0.06, 0.1);
    }
    drive(&mut l.buf, 2.0);
    done(l)
}

/// The pack opened: the buckle slipped, and the flap thrown back.
pub(super) fn pack_open(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&tick(d, 1700.0, 0.05), 0.0, 0.9);
    l.add(&tick(d, 2300.0, 0.04), d.range(0.03, 0.045), 0.5);
    l.add(&pat(d, 300.0, 0.3), 0.012, 0.5);
    let at = d.range(0.07, 0.1);
    let flap = chafe(d, 0.34, 240.0, &HIDE, |t| bump(t, 0.0, 0.08, 0.34));
    l.add(&flap, at, 0.8);
    let mut creak = groan(d, 0.18, 70.0, 120.0, &[(420.0, 3.5), (900.0, 4.0)]);
    shape(&mut creak, |t| bump(t, 0.0, 0.08, 0.18));
    l.add(&creak, at, 0.35);
    l.add(&pat(d, 260.0, 0.5), at + d.range(0.1, 0.13), 0.6);
    drive(&mut l.buf, 2.4);
    done(l)
}

/// The pack shut again: the flap let fall, and the buckle after it.
pub(super) fn pack_close(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let flap = chafe(d, 0.2, 240.0, &HIDE, |t| bump(t, 0.0, 0.06, 0.2));
    l.add(&flap, 0.0, 0.7);
    let at = d.range(0.05, 0.07);
    l.add(&pat(d, 240.0, 0.6), at, 0.9);
    l.add(&tick(d, 1500.0, 0.045), at + d.range(0.1, 0.13), 0.55);
    drive(&mut l.buf, 2.4);
    done(l)
}

/// The choice moving on a screen: a fingernail on an iron stud, hardly
/// there. Several small modes and no one note, so that it never plinks.
pub(super) fn ui_move(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let hit = tap(d, 0.0008, 5000.0);
    let f = d.range(620.0, 720.0);
    l.add(&solid(d, &hit, f, &[1.0, 1.7, 2.6], 0.04, 5000.0), 0.0, 1.0);
    l.add(&dull_knock(d, 210.0, &WOOD, 0.05, 0.002, 1500.0), 0.0, 0.5);
    drive(&mut l.buf, 3.0);
    done(l)
}

/// Something chosen on a screen: a small iron latch dropping home on old
/// oak. The tongue touches, then falls; the board answers under it, and the
/// iron shivers a moment after.
pub(super) fn ui_press(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.range(540.0, 600.0);
    l.add(&latch(d, base * 1.5, 0.05), 0.0, 0.35);
    let home = d.range(0.026, 0.034);
    l.add(&latch(d, base, 0.13), home, 1.0);
    let hit = tap(d, 0.0015, 4500.0);
    let board = d.range(125.0, 145.0);
    l.add(&solid(d, &hit, board, &WOOD, 0.16, 3500.0), home, 1.0);
    l.add(&low_thump(d, 170.0, 75.0, 0.025), home, 0.35);
    l.add(
        &latch(d, base * 1.25, 0.05),
        home + d.range(0.045, 0.06),
        0.16,
    );
    drive(&mut l.buf, 2.8);
    done(l)
}

/// A piece of old iron, small and thick, knocking on something: dark, with
/// no ring to speak of.
fn latch(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let hit = tap(d, 0.0009, 6500.0);
    solid(d, &hit, freq, &[1.0, 1.59, 2.3, 3.5], t60, 6500.0)
}

// ----- rare finds ------------------------------------------------------------------

/// Heavy metal coming down on stone: the knock of it, its weight, and it
/// rocking to rest. What a find's tone blooms out of. `heft` 0..1.
fn landing(d: &mut Dice, heft: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(520.0 - 220.0 * heft, 0.05);
    l.add(
        &clank(d, base, 3000.0 - 1000.0 * heft, 0.2 + 0.2 * heft),
        0.0,
        1.0,
    );
    l.add(
        &low_thump(d, 140.0, 52.0, 0.04 + 0.05 * heft),
        0.0,
        0.35 + 0.35 * heft,
    );
    let mut at = d.range(0.09, 0.12);
    for k in 0..2 {
        let f = base * d.range(1.25, 1.6);
        l.add(&clank(d, f, 2800.0, 0.08), at, 0.35 - 0.12 * k as f32);
        at += d.range(0.05, 0.07);
    }
    drive(&mut l.buf, 1.6);
    l.buf
}

/// How a find's tone is made.
struct Bloom {
    /// The notes that open, against [`STRIKE`], lowest first, and how loud:
    /// open fifths, old and grave, where the level-up's chord is glad.
    notes: &'static [(f32, f32)],
    /// Seconds from one note to the next, that each takes to open, and the
    /// time constant it dies with.
    step: f32,
    rise: f32,
    fall: f32,
    /// Seconds of it in all: let go over the last third.
    length: f32,
}

/// The tone of a find: gold ringing. Struck softly as it lands, then each
/// note opening after the last and shimmering slowly, a pair a hair apart.
fn bloom(d: &mut Dice, b: &Bloom) -> Vec<f32> {
    let mut out = vec![0.0; samples(b.length)];
    let mut at = 0.0;
    for &(ratio, loud) in b.notes {
        // The low ones beat slowest, as in a great bell.
        let beat = d.range(1.2, 2.2) * ratio.max(0.5).sqrt();
        let tau = b.fall / ratio.max(1.0).powf(0.35);
        let part = swell(b.length, STRIKE * ratio, beat, at, b.rise, tau);
        let loud = loud * d.vary(1.0, 0.08);
        for (o, x) in out.iter_mut().zip(part) {
            *o += loud * x;
        }
        at += b.step * d.range(0.85, 1.15);
    }
    let hold = b.length * 0.66;
    shape(&mut out, |t| {
        let x = ((t - hold) / (b.length - hold)).clamp(0.0, 1.0);
        0.5 + 0.5 * (std::f32::consts::PI * x).cos()
    });
    lowpass4(&out, 5000.0)
}

/// Something rare falling to the floor: it lands, and glints.
pub(super) fn drop_rare(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&landing(d, 0.0), 0.0, 1.0);
    let glint = Bloom {
        notes: &[(2.0, 1.0), (3.0, 0.7), (4.0, 0.5)],
        step: 0.05,
        rise: 0.05,
        fall: 0.14,
        length: 0.7,
    };
    l.add(&bloom(d, &glint), 0.05, 0.6);
    done(l)
}

/// Something epic falling to the floor: heavier, and the tone opens wide
/// before it goes.
pub(super) fn drop_epic(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&landing(d, 0.5), 0.0, 1.0);
    let open = Bloom {
        notes: &[(1.0, 0.9), (1.5, 0.8), (2.0, 0.9), (3.0, 0.6), (4.0, 0.45)],
        step: 0.07,
        rise: 0.12,
        fall: 0.32,
        length: 1.4,
    };
    l.add(&bloom(d, &open), 0.06, 0.8);
    done(l)
}

/// Something legendary falling to the floor, the best sound there is: a
/// great weight of bronze lands, the floor answers, and out of it a deep
/// chord swells and opens upwards, gold dust settling through it.
pub(super) fn drop_legendary(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&landing(d, 1.0), 0.0, 1.0);
    // The bell in it, struck by its own fall.
    let hit = mallet(d, 0.001, 3000.0);
    let bell: Vec<Partial> = [
        (0.5, 2.4, 1.0),
        (1.0, 2.0, 0.8),
        (1.5, 1.3, 0.4),
        (2.0, 1.1, 0.5),
    ]
    .into_iter()
    .flat_map(|(r, t60, a)| {
        let f = STRIKE * r;
        [(f, t60, a), (f * 1.004, t60 * 0.9, a * 0.5)]
    })
    .collect();
    l.add(&modal(&hit, &bell, 2.2), 0.0, 0.5);
    let chord = Bloom {
        notes: &[
            (0.5, 0.8),
            (0.75, 0.5),
            (1.0, 0.9),
            (1.5, 0.8),
            (2.0, 0.9),
            (2.25, 0.5),
            (3.0, 0.65),
            (4.0, 0.55),
            (4.5, 0.3),
            (6.0, 0.3),
        ],
        step: 0.08,
        rise: 0.32,
        fall: 0.75,
        length: 2.5,
    };
    l.add(&bloom(d, &chord), 0.08, 1.0);
    // The gold on top of it: fifths and octaves far over the open chord,
    // each beating slowly against its twin, so that the air shimmers.
    for (ratio, beat, at, loud) in [
        (12.0, 3.1, 0.3, 0.18),
        (16.0, 4.3, 0.42, 0.15),
        (24.0, 5.3, 0.54, 0.1),
    ] {
        let ring = swell(2.0, STRIKE * ratio, beat * d.vary(1.0, 0.1), 0.0, 0.3, 0.5);
        l.add(&ring, at, loud);
    }
    // The dust: tiny far bright ticks, thinning as the chord goes.
    let dust = grains(d, 1.5, 26.0, (2300.0, 4700.0), 0.02, |t| {
        bump(t, 0.0, 0.5, 1.5)
    });
    l.add(&dust, 0.35, 0.15);
    done(l)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use super::*;
    use crate::sound::analysis::{Stats, measure};
    use SoundId::*;

    /// Every variant of `id` between two times, in seconds.
    fn parts(id: SoundId, from: f32, to: f32) -> Vec<Stats> {
        (0..id.variants())
            .map(|v| {
                let xs = id.render(v);
                measure(&xs[samples(from).min(xs.len() - 1)..samples(to).min(xs.len())])
            })
            .collect()
    }

    #[test]
    fn what_a_thing_is_made_of_can_be_told_by_ear() {
        let of = [
            HandleWood,
            HandleCloth,
            HandlePlate,
            HandleMail,
            HandleBlade,
        ]
        .map(mean);
        // Wood is low, cloth soft, plate rings, mail pours and an edge
        // sings: each well above the last.
        for w in of.windows(2) {
            assert!(w[1].centroid > w[0].centroid * 1.2, "{:?} {:?}", w[0], w[1]);
        }
        // Steel is nearly all up where steel is; leather has a slap in it.
        assert!(of[4].high > 0.8, "{:?}", of[4]);
        assert!((500.0..1400.0).contains(&mean(HandleLeather).centroid));
        for id in [
            HandlePlate,
            HandleMail,
            HandleLeather,
            HandleCloth,
            HandleBlade,
            HandleWood,
            HandleJewel,
            HandleGlass,
        ] {
            let m = mean(id);
            assert!((0.15..0.5).contains(&m.seconds), "{id:?}: {m:?}");
            // In the hand at once: no waiting for a thing to answer.
            for s in parts(id, 0.0, 0.09) {
                assert!(s.peak > 0.12, "{id:?}: {s:?}");
            }
        }
    }

    #[test]
    fn the_screens_are_short_dark_and_never_beep() {
        let (tick, press) = (mean(UiMove), mean(UiPress));
        assert!(
            tick.seconds < 0.08 && press.seconds < 0.14,
            "{tick:?} {press:?}"
        );
        for m in [tick, press] {
            assert!(
                (250.0..900.0).contains(&m.centroid) && m.high < 0.1,
                "{m:?}"
            );
        }
        for m in [PackOpen, PackClose].map(mean) {
            assert!((0.15..0.6).contains(&m.seconds), "{m:?}");
            assert!((500.0..1900.0).contains(&m.centroid), "{m:?}");
        }
    }

    #[test]
    fn a_better_find_is_longer_and_deeper_and_a_legendary_swells() {
        let finds = [DropRare, DropEpic, DropLegendary].map(mean);
        for w in finds.windows(2) {
            assert!(w[1].seconds > w[0].seconds * 1.6, "{:?} {:?}", w[0], w[1]);
            assert!(w[1].centroid < w[0].centroid, "{:?} {:?}", w[0], w[1]);
        }
        assert!((2.0..=2.6).contains(&finds[2].seconds), "{:?}", finds[2]);
        // Gold, not a slot machine: hardly anything high, ever.
        assert!(finds.iter().all(|m| m.high < 0.25), "{finds:?}");
        // It lands, holds its breath, and opens: louder again than the
        // moment before, and brighter.
        let (hush, open) = (
            parts(DropLegendary, 0.2, 0.35),
            parts(DropLegendary, 0.6, 1.1),
        );
        for (h, o) in hush.iter().zip(&open) {
            assert!(o.rms > 1.3 * h.rms, "{h:?} {o:?}");
            assert!(o.centroid > 1.5 * h.centroid, "{h:?} {o:?}");
        }
        // And it shimmers: some of it is up where gold is, never most.
        for o in &open {
            assert!((0.03..0.25).contains(&o.high), "{o:?}");
        }
    }
}
