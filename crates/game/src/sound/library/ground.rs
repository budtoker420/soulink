//! The ground underfoot, what the player wears as they walk, and their
//! heart.
//!
//! Nothing in the game is heard as often as these, so all of it is short,
//! round and quiet, and no two takes are timed alike. A step is a boot's:
//! the heel comes down with the weight on it, the sole rolls over what lies
//! on the ground, and the ball of the foot follows, lighter. What changes
//! from place to place is the ground.

use super::{
    materials::{CLOTH, HIDE, PLATE, chafe, heft},
    world::{SLAB, bent, dull_knock, low_thump, rub, tap},
};
use crate::sound::dsp::*;

/// Silence before a step, as long as the fade-in every finished sound gets,
/// so the fade cannot blunt the heel.
const LEAD: f32 = FADE_IN;

/// The last step of every recipe here: the lead in, and a steep cut above
/// `top` Hz.
fn done(l: Layers, top: f32) -> Vec<f32> {
    let mut out = vec![0.0; samples(LEAD)];
    out.extend(lowpass4(&l.buf, top));
    out
}

/// One part of a sole meeting something hard: a dull knock of the boot and
/// the slab at `freq` Hz, the weight put on it, and the leather's scuff,
/// pressed together into one dense tap.
fn sole(d: &mut Dice, freq: f32, weight: f32, scuff: f32, hard: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let width = d.range(0.0022, 0.0034) / hard;
    l.add(
        &dull_knock(d, freq, &SLAB, 0.05, width, 1500.0 * hard),
        0.0,
        1.0,
    );
    l.add(&low_thump(d, 118.0, 66.0, 0.024), 0.0, weight);
    let face = rub(d, 0.05, 200.0, 1300.0, |t| ad(t, 0.002, 0.012));
    l.add(&face, 0.0, scuff);
    drive(&mut l.buf, 1.8);
    l.buf
}

/// The player's foot on dressed stone: a leather heel, a little grit turned
/// under the sole, and the ball of the foot after it.
pub(super) fn step_stone(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.range(270.0, 350.0);
    l.add(&sole(d, f, 0.55, 0.3, 1.0), 0.0, 1.0);
    l.add(&snap(d, 0.0011, 900.0, 5000.0), 0.0, 0.12);
    let ball = d.range(0.068, 0.1);
    let turned = grains(d, ball + 0.05, 130.0, (1300.0, 3800.0), 0.0011, |t| {
        bump(t, 0.004, 0.7 * ball, ball + 0.05)
    });
    l.add(&turned, 0.0, d.range(0.05, 0.09));
    let f = f * d.range(1.08, 1.3);
    let gain = d.range(0.3, 0.48);
    l.add(&sole(d, f, 0.35, 0.5, 1.0), ball, gain);
    done(l, 5000.0)
}

/// The player's foot in the caves: packed earth with small stones in it. The
/// heel sinks a little, which takes the edge off it, and what gives under it
/// is clods: each a crumble of its own size at a moment of its own, soft and
/// without a note. Little stones that ring, however quiet, are a tinkle, and
/// a tinkle at every step grates.
pub(super) fn step_grit(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.range(165.0, 215.0);
    l.add(&sole(d, f, 0.45, 0.9, 0.5), 0.0, 1.0);
    // The earth packing down under it.
    l.add(&low_thump(d, 260.0, 140.0, 0.016), 0.004, 0.5);
    let ball = d.range(0.09, 0.125);
    let end = ball + d.range(0.12, 0.16);
    // The heel presses into it, then the ball turns it over.
    let turn = d.range(0.6, 0.85);
    let crunch = |t: f32| ad(t, 0.012, 0.035) + turn * bump(t, 0.045, ball + 0.01, end);
    let mut at = d.range(0.004, 0.01);
    while at < end {
        let (lo, tau) = (d.range(270.0, 720.0), d.range(0.003, 0.007));
        let mut clod = noise(d, samples(7.0 * tau));
        shape(&mut clod, |t| ad(t, 0.0015, tau));
        // Mostly crumbs, now and then a lump.
        let size = 0.3 + 0.7 * d.range(0.0, 1.0f32).powi(2);
        l.add(&band4(&clod, lo, 2.0 * lo), at, 1.1 * size * crunch(at));
        at += d.range(0.006, 0.028);
    }
    let f = f * d.range(1.05, 1.25);
    l.add(&sole(d, f, 0.3, 0.9, 0.5), ball - 0.01, d.range(0.3, 0.42));
    drive(&mut l.buf, 1.5);
    done(l, 2600.0)
}

/// The player's foot in the burning deep: dry clinker breaking under it,
/// fewer and crisper pieces than grit, over a bed of ash that takes the
/// knock out of the stone.
pub(super) fn step_cinder(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.range(160.0, 215.0);
    l.add(&sole(d, f, 0.6, 0.9, 0.7), 0.0, 1.0);
    let ball = d.range(0.08, 0.115);
    let end = ball + d.range(0.09, 0.13);
    let ash = rub(d, end, 250.0, 1200.0, |t| bump(t, 0.0, 0.4 * end, end));
    l.add(&ash, 0.0, 0.2);
    // The clinker: brittle, hollow little pieces, each with a pitch of its
    // own, most of them where the weight comes down.
    let mut at = d.range(0.002, 0.008);
    for _ in 0..d.int(9, 13) {
        let f = d.range(850.0, 3000.0);
        let t60 = d.range(0.012, 0.026);
        let hit = tap(d, 0.0004, 7000.0);
        let piece = modal(&hit, &[(f, t60, 1.0), (f * 1.73, 0.6 * t60, 0.6)], 0.03);
        let near = ad(at, 0.004, 0.035) + 0.8 * bump(at, 0.05, ball, end + 0.02);
        let gain = 0.75 * near.max(0.12) * d.range(0.5, 1.0);
        l.add(&piece, at, gain);
        at += d.range(0.004, 0.034);
    }
    let crumbs = grains(d, end, 100.0, (1500.0, 4200.0), 0.003, |t| {
        bump(t, 0.0, ball, end)
    });
    l.add(&crumbs, 0.0, 0.17);
    l.add(&sole(d, f * 1.2, 0.4, 0.8, 0.6), ball, d.range(0.28, 0.4));
    done(l, 6500.0)
}

/// The player's foot on [Town]'s cobbles: round stones set hard in the
/// ground, so a shorter, higher knock than a flag's, with a nail or two of
/// the boot on it, and no cellar under it.
pub(super) fn step_cobble(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.range(400.0, 520.0);
    l.add(&sole(d, f, 0.55, 0.35, 1.35), 0.0, 1.0);
    l.add(&snap(d, 0.0009, 1200.0, 6000.0), 0.0, 0.16);
    let ball = d.range(0.06, 0.09);
    // The nails: a tick or two as the foot rolls over the stone's crown.
    for _ in 0..d.int(1, 3) {
        let f = d.range(1900.0, 3000.0);
        let hit = tap(d, 0.0004, 6000.0);
        let nail = modal(&hit, &[(f, 0.009, 1.0), (f * 1.6, 0.005, 0.4)], 0.02);
        l.add(&nail, d.range(0.0, ball), d.range(0.06, 0.13));
    }
    let f = f * d.range(1.05, 1.25);
    l.add(&sole(d, f, 0.25, 0.5, 1.3), ball, d.range(0.32, 0.5));
    done(l, 6000.0)
}

/// Plate shifting on the player as they walk: a lame or two knocking dully
/// on its neighbour, damped by the padding under them, and a strap.
pub(super) fn worn_plate(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    let mut gain = 1.0;
    for _ in 0..d.int(2, 4) {
        let base = d.range(620.0, 950.0);
        let partials: Vec<Partial> = PLATE
            .iter()
            .take(8)
            .map(|&r| {
                (
                    base * r * d.vary(1.0, 0.03),
                    0.06 * r.powf(-0.5) * d.vary(1.0, 0.3),
                    r.powf(-0.35) * d.range(0.4, 1.0),
                )
            })
            .collect();
        let clink = modal(&tap(d, 0.0009, 4500.0), &partials, 0.09);
        l.add(&clink, at, gain);
        at += d.range(0.02, 0.06);
        gain *= d.range(0.45, 0.8);
    }
    let strap = chafe(d, 0.14, 260.0, &HIDE, |t| bump(t, 0.0, 0.05, 0.14));
    l.add(&strap, 0.0, 0.2);
    drive(&mut l.buf, 1.3);
    done(l, 5000.0)
}

/// Mail shifting on the player as they walk: a hundred small rings settling
/// a hair, over the cloth they hang on.
pub(super) fn worn_mail(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (peak, end) = (d.range(0.03, 0.06), d.range(0.14, 0.2));
    let sway = move |t: f32| bump(t, 0.0, peak, end);
    l.add(
        &grains(d, end, 150.0, (1800.0, 4200.0), 0.008, sway),
        0.0,
        1.0,
    );
    l.add(
        &grains(d, end, 60.0, (950.0, 1900.0), 0.014, sway),
        0.0,
        0.7,
    );
    l.add(&chafe(d, end, 260.0, &CLOTH, sway), 0.0, 0.35);
    done(l, 6000.0)
}

/// Leather creaking on the player as they walk: it bends, sticks and gives,
/// once, slowly.
pub(super) fn worn_leather(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let end = d.range(0.16, 0.24);
    let (from, to) = (d.range(70.0, 95.0), d.range(110.0, 150.0));
    let base = d.range(420.0, 560.0);
    let mut creak = bent(d, end, from, to, base);
    shape(&mut creak, |t| bump(t, 0.0, 0.45 * end, end));
    l.add(&creak, 0.0, 1.0);
    let give = chafe(d, end, 240.0, &HIDE, |t| bump(t, 0.0, 0.5 * end, end));
    l.add(&give, 0.0, 0.5);
    drive(&mut l.buf, 1.5);
    done(l, 3500.0)
}

/// Seconds between the two beats of the player's heart.
const LUB_DUB: f32 = 0.17;

/// The player's own heart, when there is little life left: the two closing
/// knocks of it, felt in the chest and heard in the ears. Muscle, not a
/// drum: neither of them holds a note. Driven, so there is something of it
/// over 100 Hz for a small speaker to play.
pub(super) fn heartbeat(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    for (at, f, tau, gain) in [(0.0, 84.0, 0.042, 1.0), (LUB_DUB, 104.0, 0.03, 0.62)] {
        let f = d.vary(f, 0.05);
        let mut beat = heft(d, 0.85 * f, 1.35 * f, 0.7 * tau);
        drive(&mut beat, 2.6);
        // The body round it, that lets nothing sharp through.
        let mut l2 = Layers::new();
        l2.add(&beat, 0.0, 1.0);
        let flesh = rub(d, 0.09, 70.0, 260.0, |t| ad(t, 0.006, 0.02));
        l2.add(&flesh, 0.0, 0.3);
        l.add(&l2.buf, at + d.range(0.0, 0.008), gain);
    }
    done(l, 420.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::{analysis::measure, dsp::samples};

    #[test]
    fn each_ground_has_a_step_of_its_own() {
        let [stone, grit, cinder, cobble] = [
            SoundId::Footstep,
            SoundId::StepGrit,
            SoundId::StepCinder,
            SoundId::StepCobble,
        ]
        .map(mean);
        for step in [stone, grit, cinder, cobble] {
            assert!((0.1..0.36).contains(&step.seconds), "{step:?}");
            // The weight of a body in every one, and never a hiss.
            assert!(step.low > 0.25 && step.high < 0.4, "{step:?}");
        }
        // Stone is the dullest, cobbles knock higher, and cinders are the
        // one crisp thing underfoot.
        assert!(cobble.centroid > 1.2 * stone.centroid, "{cobble:?}");
        assert!(cinder.centroid > 1.2 * cobble.centroid, "{cinder:?}");
        // Earth crunches over stone, but dully: with stones ringing over
        // 2 kHz in it, it grated on every step through the caves.
        assert!(grit.mid > 1.3 * stone.mid, "{grit:?} {stone:?}");
        assert!(grit.high < 0.02, "{grit:?}");
        assert!(grit.seconds > stone.seconds + 0.015, "{grit:?} {stone:?}");
    }

    #[test]
    fn what_is_worn_is_told_apart_and_soon_still() {
        let [plate, mail, leather] =
            [SoundId::WornPlate, SoundId::WornMail, SoundId::WornLeather].map(mean);
        for worn in [plate, mail, leather] {
            assert!(worn.seconds < 0.32, "{worn:?}");
            assert!(worn.low < 0.15, "{worn:?}");
        }
        assert!(mail.centroid > 1.3 * plate.centroid, "{mail:?} {plate:?}");
        assert!(
            plate.centroid > 1.3 * leather.centroid,
            "{plate:?} {leather:?}"
        );
    }

    #[test]
    fn a_heart_beats_twice_low_but_within_a_small_speaker_s_reach() {
        for v in 0..SoundId::Heartbeat.variants() {
            let s = SoundId::Heartbeat.render(v);
            let rms = |a: f32, b: f32| measure(&s[samples(a)..samples(b).min(s.len())]).rms;
            let (lub, gap, dub) = (rms(0.0, 0.06), rms(0.13, 0.165), rms(0.18, 0.23));
            assert!(lub > dub && dub > 2.0 * gap, "{v}: {lub} {gap} {dub}");
            let m = measure(&s);
            assert!((75.0..180.0).contains(&m.centroid), "{v}: {m:?}");
            // It has to be over before the next one comes.
            assert!(m.seconds < 0.5, "{v}: {m:?}");
        }
    }
}
