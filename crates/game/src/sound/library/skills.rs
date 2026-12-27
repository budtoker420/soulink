//! The later classes' active skills (spec 4.6), two to a class: the Monk's,
//! the Apprentice's, the Necromancer's, the Swashbuckler's and the Rogue's.
//! (The Barbarian's and the Ranger's are with the weapons, and the Mage's
//! with the spells.)
//!
//! Each is made of what does it. The Monk is breath, a flat hand and iron
//! settling; the Apprentice the weapon's own sound with nothing wasted in
//! it, and a small clear tone; the Necromancer whispers, bones and a dull
//! toll; the Swashbuckler cloth, quick feet and steel; the Rogue next to
//! nothing at all, and then something wet. A skill with a windup of a fixed
//! length has a sound timed to it, at its fullest the moment it takes
//! effect. Where the windup is the weapon's own, the sound is made for a
//! sword's and played quicker or slower for the rest.
//!
//! They sit among a fight's own blows and swings and are played with them,
//! so none of them says again what a hit already says: a palm's crack goes
//! with the thump of a heavy blow, a counter's thrust with the ring of the
//! parry before it.

use std::f32::consts::TAU;

use super::{
    blows::crunch,
    combat::{air, bow_release, burst, hollow, steel, tap, thud},
    creatures::{bubbles, clank, rustle, slump, tick},
    magic::bolt_release,
    materials::{knock, solid},
    rest::{breathe, sinking, warm},
    world::{SLAB, dull_knock, low_thump, rub},
};
use crate::{
    skills::{Skill, Time},
    sound::dsp::*,
};

/// Silence before a sound that opens with a blow, as long as the fade every
/// finished sound opens with, so that the fade cannot blunt it.
const LEAD: f32 = FADE_IN;

/// The windup of `skill`, which has to be one of a fixed length.
const fn windup(skill: Skill) -> f32 {
    match skill.def().windup {
        Time::Fixed(seconds) => seconds,
        Time::Weapon(_) => panic!("this skill's windup is its weapon's own"),
    }
}

/// The last step of what opens with a blow: the lead in, and a steep cut
/// above `top` Hz.
fn struck(l: &Layers, top: f32) -> Vec<f32> {
    let mut out = vec![0.0; samples(LEAD)];
    out.extend(lowpass4(&l.buf, top));
    out
}

/// What gathers to a moment `full` seconds in and is cut off there: the
/// square of how far along it is, and gone in a few hundredths after.
fn gather(full: f32) -> impl Fn(f32) -> f32 {
    move |t| {
        if t < full {
            (t / full).powi(2)
        } else {
            (-(t - full) / 0.02).exp()
        }
    }
}

/// A narrow band of air, shaped by `env(t)`, its centre at `centre(t)` Hz:
/// the narrower (`q`), the more it whistles.
fn whistle(
    d: &mut Dice,
    seconds: f32,
    centre: impl Fn(f32) -> f32,
    q: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let raw = pink(d, samples(seconds));
    let mut out = sweep(&raw, Shape::BandPass, centre, |_| q);
    shape(&mut out, env);
    out
}

/// A foot put down on stone, softly: the heel's dull knock and the weight
/// over it. `f` is the knock's lowest note in Hz.
fn footfall(d: &mut Dice, f: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(f, 0.08);
    l.add(&dull_knock(d, f, &SLAB, 0.06, 0.006, 900.0), 0.0, 1.0);
    l.add(&low_thump(d, f * 0.9, f * 0.5, 0.03), 0.0, 0.7);
    l.buf
}

// ----- the Monk ---------------------------------------------------------------------

/// Seconds into a Palm Strike's sound at which it is loudest: as the blow
/// lands with a sword or a quarterstaff in hand.
pub(crate) const PALM_PEAK: f32 = 0.14;

/// Palm Strike: the arm driven forward, and a short hard breath let go with
/// it, at its hardest as the blow lands. Breath and no voice: air through an
/// open throat.
pub(super) fn palm_strike(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(PALM_PEAK, 0.03);
    let mut l = Layers::new();
    let hi = d.vary(560.0, 0.08);
    let arm = air(d, peak, peak + 0.15, 200.0, hi, 1.6, 1300.0);
    l.add(&arm, 0.0, 0.7);
    // The breath: quick to come, and shut off again as quickly.
    let (from, until) = (peak - 0.055, peak + 0.12);
    let raw = pink(d, samples(until + 0.01));
    let throat = [(d.vary(620.0, 0.06), 1.0), (d.vary(1180.0, 0.06), 0.55)];
    for (f, loud) in throat {
        let mut huff = filter(&raw, Shape::BandPass, f, 2.2);
        shape(&mut huff, |t| bump(t, from, peak, until));
        l.add(&huff, 0.0, loud);
    }
    // The belly behind it.
    let chest = rub(d, until + 0.01, 110.0, 340.0, |t| {
        bump(t, from, peak, until)
    });
    l.add(&chest, 0.0, 0.5);
    lowpass4(&l.buf, 2200.0)
}

/// A Palm Strike going home: a flat, dry crack, all at once, with a dull
/// push behind it that a blade's cut has not. The heel of a hand or the foot
/// of a staff; what it struck is heard with it.
pub(super) fn palm_crack(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&burst(d, 0.02, 0.003, 600.0, 3000.0), 0.0, 0.8);
    // The flat of the hand: broad and short, and no ring in it.
    let hit = tap(d, 0.0012);
    let f = d.vary(470.0, 0.08);
    let flat = solid(d, &hit, f, &[1.0, 1.62, 2.5], 0.06, 2800.0);
    l.add(&flat, 0.0, 0.9);
    l.add(&burst(d, 0.08, 0.014, 300.0, 1500.0), 0.0, 0.7);
    let f = d.vary(290.0, 0.08);
    l.add(&hollow(d, f, 0.05), 0.0, 0.4);
    // Only a little weight: the thump of a heavy blow is played with it.
    l.add(&thud(d, 165.0, 90.0, 0.025), 0.0, 0.1);
    drive(&mut l.buf, 3.6);
    struck(&l, 3500.0)
}

/// One that a Palm Strike drove back, stopped by a wall or by another: a
/// body into stone, heavy and dull, the breath of cloth and flesh giving,
/// and the weight of it coming down a moment after.
pub(super) fn palm_slam(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 92.0, 36.0, 0.13, 900.0, 1.0), 0.0, 1.0);
    let f = d.vary(142.0, 0.06);
    l.add(&dull_knock(d, f, &SLAB, 0.2, 0.004, 1500.0), 0.0, 0.9);
    let grit = rustle(d, 0.4, 250.0, 1100.0, |t| bump(t, 0.0, 0.06, 0.4));
    l.add(&grit, 0.01, 0.12);
    let down = d.range(0.15, 0.2);
    l.add(&slump(d, 110.0, 55.0, 0.05, 700.0, 0.9), down, 0.35);
    struck(&l, 2400.0)
}

/// Seconds into Iron Body's breath at which it is full, and held: its
/// windup.
const HELD: f32 = windup(Skill::IronBody);

/// Iron Body beginning: a low breath drawn right down, full as it takes
/// hold, and stopped there.
pub(super) fn iron_breath(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let long = HELD + 0.05;
    l.add(&breathe(d, long, 230.0, 640.0, HELD), 0.0, 1.0);
    let belly = rub(d, long, 90.0, 300.0, |t| bump(t, 0.0, HELD, long));
    l.add(&belly, 0.0, 0.5);
    lowpass4(&l.buf, 1300.0)
}

/// The lowest note of the iron in an Iron Body, in Hz.
const IRON: f32 = 205.0;

/// Iron Body taking hold: something of iron settling under the breath. A
/// great plate lowered on to its bed, a second knock as it finds its place,
/// and a low ring that dies away in it.
pub(super) fn iron_body(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(IRON, 0.04);
    l.add(&clank(d, f, 0.85, 1500.0), 0.0, 1.0);
    l.add(&low_thump(d, 105.0, 58.0, 0.08), 0.0, 0.45);
    let place = d.range(0.09, 0.12);
    l.add(&clank(d, f * 0.89, 0.6, 1100.0), place, 0.5);
    l.add(&low_thump(d, 90.0, 52.0, 0.06), place, 0.25);
    struck(&l, 1600.0)
}

/// Iron Body over: the breath let go, small and unhurried.
pub(super) fn iron_spent(d: &mut Dice) -> Vec<f32> {
    let long = d.range(0.5, 0.56);
    let mut l = Layers::new();
    l.add(&breathe(d, long, 760.0, 250.0, 0.12), 0.0, 1.0);
    let belly = rub(d, long, 90.0, 280.0, |t| bump(t, 0.0, 0.1, long));
    l.add(&belly, 0.0, 0.25);
    lowpass4(&l.buf, 1200.0)
}

/// What Iron Body held going out in a blow: a deep knock under it, with the
/// push of everything that was kept and the iron ringing off at last.
pub(super) fn force_loosed(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thud(d, 128.0, 46.0, 0.1), 0.0, 1.0);
    let f = d.vary(IRON, 0.05);
    l.add(&dull_knock(d, f, &SLAB, 0.28, 0.003, 1400.0), 0.0, 1.0);
    let push = rub(d, 0.3, 80.0, 480.0, |t| ad(t, 0.003, 0.05));
    l.add(&push, 0.0, 0.5);
    l.add(&clank(d, f, 0.45, 1100.0), 0.0, 0.35);
    struck(&l, 1400.0)
}

// ----- the Apprentice ----------------------------------------------------------------

/// Seconds into a Master Stroke's sound at which it is loudest: as it lands
/// with a sword in hand.
pub(crate) const MASTER_PEAK: f32 = 0.11;

/// Master Stroke with steel: the weapon going through the air exactly where
/// it was meant to, a clean whistle where a plain swing is a whoosh, with
/// the weight of a heavy blow behind it.
pub(super) fn master_stroke(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(MASTER_PEAK, 0.03);
    let end = peak + d.vary(0.2, 0.06);
    let speed = move |t: f32| bump(t, 0.0, peak, end);
    let mut l = Layers::new();
    let (lo, hi) = (d.vary(520.0, 0.04), d.vary(1120.0, 0.05));
    let edge = whistle(d, end, |t| lo + (hi - lo) * speed(t), 9.0, speed);
    l.add(&edge, 0.0, 1.0);
    let hi = d.vary(520.0, 0.08);
    l.add(&air(d, peak, end, 190.0, hi, 1.5, 1200.0), 0.0, 0.55);
    let weight = rub(d, end, 45.0, 200.0, |t| speed(t).powi(2));
    l.add(&weight, 0.0, 0.4);
    lowpass4(&l.buf, 2600.0)
}

/// Master Stroke with a bow: the bow's own release, let go harder. The
/// string slaps, there is weight behind it, and the arrow is away with a
/// clean short whistle.
pub(super) fn master_arrow(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&bow_release(d), 0.0, 1.0);
    // The release has its own lead in, so what goes with it is as late.
    l.add(&burst(d, 0.01, 0.0015, 900.0, 3800.0), LEAD, 0.25);
    l.add(&thud(d, 145.0, 62.0, 0.05), LEAD, 0.9);
    let (lo, hi) = (d.vary(850.0, 0.05), d.vary(1750.0, 0.05));
    let away = whistle(
        d,
        0.16,
        |t| lo + (hi - lo) * (t / 0.16),
        7.0,
        |t| bump(t, 0.0, 0.03, 0.16),
    );
    l.add(&away, LEAD, 0.5);
    lowpass4(&l.buf, 3600.0)
}

/// Master Stroke with a staff or a wand: the bolt's own release drawn
/// tight. A harder knock as it goes, and the staff left ringing after it,
/// where a plain bolt is all air.
pub(super) fn master_bolt(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&bolt_release(d), 0.0, 1.0);
    l.add(&low_thump(d, 215.0, 88.0, 0.045), 0.0, 0.5);
    // The staff itself ringing: struck, so it dies where it stands.
    let f = d.vary(620.0, 0.04);
    let rung = [(f, 0.5, 1.0), (f * 1.51, 0.4, 0.6), (f * 2.17, 0.3, 0.4)];
    l.add(&modal(&tap(d, 0.0008), &rung, 0.5), 0.0, 0.6);
    let (hi, lo) = (d.vary(1500.0, 0.06), d.vary(600.0, 0.06));
    let core = whistle(
        d,
        0.26,
        |t| lo + (hi - lo) * (-t / 0.08).exp(),
        5.0,
        |t| bump(t, 0.0, 0.03, 0.26),
    );
    l.add(&core, 0.0, 0.5);
    lowpass4(&l.buf, 2800.0)
}

/// The note Second Nature settles on, in Hz.
const SETTLED: f32 = 494.0;

/// Second Nature beginning: a small bright tone that comes up the last step
/// to its note and stays there, and its fifth over it a moment later. It
/// swells and is not struck, so it is no bell and no new level.
pub(super) fn second_nature(d: &mut Dice) -> Vec<f32> {
    let f = d.vary(SETTLED, 0.02);
    let mut l = Layers::new();
    let long = d.range(0.72, 0.8);
    let first = warm(d, long, (f * 0.89, f), (0.02, 0.16), |t| {
        bump(t, 0.0, 0.14, long)
    });
    l.add(&first, 0.0, 1.0);
    let after = d.range(0.09, 0.12);
    let rest = long - after;
    let fifth = warm(d, rest, (f * 1.5, f * 1.5), (0.0, 0.1), |t| {
        bump(t, 0.0, 0.13, rest)
    });
    l.add(&fifth, after, 0.6);
    // A hand finding its grip.
    let grip = rub(d, 0.2, 300.0, 1500.0, |t| bump(t, 0.0, 0.05, 0.2));
    l.add(&grip, 0.0, 0.15);
    lowpass4(&l.buf, 3000.0)
}

/// Second Nature over: the same note let down a fourth, softly.
pub(super) fn nature_fades(d: &mut Dice) -> Vec<f32> {
    sinking(d, 0.6, SETTLED, SETTLED * 0.75)
}

// ----- the Necromancer ----------------------------------------------------------------

/// Seconds a Death Mark gathers before it settles: its windup.
const MARKING: f32 = windup(Skill::DeathMark);

/// Death Mark gathering: a cold whisper, two narrow breaths moving against
/// each other and shaking, with two low voices half a tone apart under them,
/// at its fullest as the mark goes out.
pub(super) fn death_mark(d: &mut Dice) -> Vec<f32> {
    let long = MARKING + 0.1;
    let swell = gather(MARKING);
    let shiver = wander(d, long, 0.016);
    let mut l = Layers::new();
    for (from, to, loud) in [(760.0, 1250.0, 1.0), (1700.0, 1150.0, 0.5)] {
        let (from, to) = (d.vary(from, 0.08), d.vary(to, 0.08));
        let mut whisper = whistle(
            d,
            long,
            |t| from + (to - from) * (t / MARKING).min(1.0),
            4.0,
            &swell,
        );
        for (x, s) in whisper.iter_mut().zip(&shiver) {
            *x *= 0.65 + 0.35 * s;
        }
        l.add(&whisper, 0.0, loud);
    }
    let low = d.vary(139.0, 0.04);
    for f in [low, low * 1.06] {
        let voice = glide(long, f * 1.12, f, MARKING, &swell);
        l.add(&voice, 0.0, 0.3);
    }
    lowpass4(&l.buf, 2400.0)
}

/// The modes of the dull toll a mark settles with, against its note: a
/// cracked bell's, the upper ones hardly there.
const TOLL: [(f32, f32); 5] = [
    (1.0, 1.0),
    (1.19, 0.7),
    (1.51, 0.4),
    (2.03, 0.35),
    (2.74, 0.12),
];

/// A Death Mark settling on the one marked: one dull toll, as of a bell with
/// a hand on it, a knock at the front of it and the last of the whisper
/// running out.
pub(super) fn mark_settles(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(196.0, 0.03);
    let partials: Vec<Partial> = TOLL
        .iter()
        .map(|&(r, a)| {
            (
                f * r * d.vary(1.0, 0.004),
                1.0 * r.powf(-0.8) * d.vary(1.0, 0.1),
                a * d.vary(1.0, 0.12),
            )
        })
        .collect();
    let hit = tap(d, 0.004);
    l.add(&modal(&hit, &partials, 1.2), 0.0, 1.0);
    let f = d.vary(130.0, 0.06);
    l.add(&dull_knock(d, f, &SLAB, 0.12, 0.004, 1000.0), 0.0, 0.7);
    let from = d.vary(1200.0, 0.08);
    let breath = whistle(
        d,
        0.4,
        |t| from * (1.0 - 0.6 * t / 0.4),
        3.0,
        |t| ad(t, 0.02, 0.1),
    );
    l.add(&breath, 0.0, 0.3);
    struck(&l, 1900.0)
}

/// Seconds an Unbind gathers before the raised burst: its windup.
const UNBINDING: f32 = windup(Skill::Unbind);

/// Unbind gathering: bones shaken harder and harder in their sockets, and
/// two sour voices under them drawing up as they strain, all of it stopping
/// where the bursts begin.
pub(super) fn unbind_gather(d: &mut Dice) -> Vec<f32> {
    let long = UNBINDING + 0.08;
    let swell = gather(UNBINDING);
    let mut l = Layers::new();
    let mut at = 0.01;
    while at < UNBINDING {
        let along = at / UNBINDING;
        let f = d.range(700.0, 1150.0) * (1.0 + 0.4 * along);
        let bone = tick(d, f, 0.025);
        l.add(&bone, at, 0.25 + 0.6 * along * d.range(0.6, 1.0));
        at += d.range(0.7, 1.3) / (22.0 + 38.0 * along);
    }
    // Not quite half an octave apart, which is as sour as two notes get.
    let low = d.vary(150.0, 0.05);
    for (f, loud) in [(low, 0.6), (low * 1.42, 0.45)] {
        let voice = glide(long, f, f * 1.35, UNBINDING, &swell);
        l.add(&voice, 0.0, loud);
    }
    let strain = rub(d, long, 160.0, 900.0, &swell);
    l.add(&strain, 0.0, 0.5);
    lowpass4(&l.buf, 4000.0)
}

/// The hold on the raised let go as an Unbind lands, heard by the one who
/// let it go: the two voices it was gathered on dropping away together, and
/// a dull weight going out from under them.
pub(super) fn unbound(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let low = d.vary(200.0, 0.05);
    for (f, loud) in [(low, 0.7), (low * 1.42, 0.55)] {
        let voice = glide(0.6, f, f * 0.45, 0.16, |t| ad(t, 0.008, 0.12));
        l.add(&voice, 0.0, loud);
    }
    l.add(&low_thump(d, 140.0, 55.0, 0.06), 0.0, 0.5);
    let out = whistle(
        d,
        0.5,
        |t| 170.0 + 730.0 * (-t / 0.12).exp(),
        1.0,
        |t| ad(t, 0.01, 0.11),
    );
    l.add(&out, 0.0, 0.7);
    struck(&l, 1500.0)
}

/// One of the raised bursting where it stands: a hard clap and a thump, its
/// bones flying apart and coming down all round, and something sour let go
/// in the middle of them. Drier than a bloat, and smaller.
pub(super) fn raised_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 135.0, 48.0, 0.075, 1800.0, 0.8), 0.0, 1.0);
    l.add(&crunch(d, 0.12, 0.024, 260.0, 2600.0), 0.0, 0.9);
    let f = d.vary(260.0, 0.1);
    l.add(&knock(d, f, 0.09, 0.002, 2500.0), 0.0, 0.6);
    // What held it together, let go: gas, and two notes that do not agree.
    let sour = rustle(d, 0.45, 260.0, 1300.0, |t| ad(t, 0.015, 0.1));
    l.add(&sour, 0.0, 0.7);
    let low = d.vary(207.0, 0.05);
    for f in [low, low * 1.42] {
        let voice = glide(0.5, f, f * 0.7, 0.2, |t| ad(t, 0.01, 0.09));
        l.add(&voice, 0.0, 0.25);
    }
    // The bones coming down, thick at first and then one by one.
    for _ in 0..d.int(16, 22) {
        let along: f32 = d.range(0.0, 1.0);
        let f = d.range(650.0, 1900.0);
        let bone = tick(d, f, ring_of(along));
        let at = 0.03 + 0.6 * along.powf(1.6);
        l.add(&bone, at, d.range(0.2, 0.45) * (1.0 - 0.75 * along));
    }
    for _ in 0..d.int(2, 4) {
        let f = d.range(190.0, 330.0);
        let long_bone = knock(d, f, 0.05, 0.003, 1500.0);
        l.add(&long_bone, d.range(0.1, 0.4), d.range(0.12, 0.25));
    }
    drive(&mut l.buf, 1.9);
    struck(&l, 4800.0)
}

/// Seconds a bone rings that comes down `along` the way through a burst:
/// the last of them are the small ones.
fn ring_of(along: f32) -> f32 {
    0.045 - 0.02 * along
}

// ----- the Swashbuckler ---------------------------------------------------------------

/// Seconds a Lunge's dash lasts: its windup.
const DASH: f32 = windup(Skill::Lunge);

/// Lunge: the dash. Two quick feet on the stone and the cloth of a coat
/// thrown forward after them, at its fastest as the thrust comes.
pub(super) fn lunge_rush(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (fast, end) = (DASH - 0.04, DASH + 0.09);
    let coat = rub(d, end, 220.0, 1300.0, |t| bump(t, 0.0, fast, end));
    l.add(&coat, 0.0, 0.8);
    let hi = d.vary(620.0, 0.08);
    l.add(&air(d, fast, end, 200.0, hi, 1.4, 1400.0), 0.0, 1.0);
    l.add(&footfall(d, 135.0), d.range(0.0, 0.01), 0.5);
    l.add(&footfall(d, 120.0), DASH * d.range(0.5, 0.58), 0.7);
    lowpass4(&l.buf, 2000.0)
}

/// Seconds into the thrust of a Lunge at which it is fastest.
const THRUST: f32 = 0.035;

/// A thrust: the point sent straight out, quicker and tighter than any
/// swing, and stopped as short as the arm. `hi` is how high the air of it
/// climbs, in Hz.
fn thrust(d: &mut Dice, hi: f32) -> Vec<f32> {
    let end = d.range(0.13, 0.15);
    let hi = d.vary(hi, 0.06);
    let speed = move |t: f32| bump(t, 0.0, THRUST, end);
    let mut l = Layers::new();
    let point = whistle(
        d,
        end + 0.01,
        |t| 420.0 + (hi - 420.0) * speed(t),
        3.2,
        speed,
    );
    l.add(&point, 0.0, 1.0);
    let sleeve = rub(d, end + 0.01, 180.0, 800.0, speed);
    l.add(&sleeve, 0.0, 0.45);
    l.buf
}

/// Lunge: the thrust the dash ends in, and the foot stamped down under it.
pub(super) fn lunge_thrust(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thrust(d, 1350.0), 0.0, 1.0);
    l.add(&footfall(d, 150.0), 0.004, 0.55);
    lowpass4(&l.buf, 2800.0)
}

/// En Garde: the blade brought up and held. A short scrape of steel, and a
/// small clear ring as it stops where it is wanted.
pub(super) fn en_garde(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let up = d.range(0.1, 0.12);
    // Steel drawn along steel sounds through the blade, so the scrape is
    // what sets it ringing and no hiss beside it.
    let mut scrape = band4(&pink(d, samples(up)), 900.0, 3000.0);
    let catches = wander(d, up, 0.006);
    for (i, x) in scrape.iter_mut().enumerate() {
        *x *= bump(time(i), 0.0, up * 0.75, up) * (0.6 + 0.4 * catches[i]);
    }
    let base = d.vary(690.0, 0.05);
    l.add(&steel(d, &scrape, base, 1700.0, 0.12), 0.0, 0.5);
    let stop = tap(d, 0.0003);
    l.add(&steel(d, &stop, base * 1.1, 2000.0, 0.62), up * 0.9, 1.0);
    let sleeve = rub(d, 0.2, 200.0, 1000.0, |t| bump(t, 0.0, 0.07, 0.2));
    l.add(&sleeve, 0.0, 0.5);
    lowpass4(&l.buf, 4500.0)
}

/// En Garde with nothing turned: the arm let down again, a sleeve and half
/// a sigh, and no steel in it.
pub(super) fn guard_lowered(d: &mut Dice) -> Vec<f32> {
    let long = d.range(0.36, 0.42);
    let mut l = Layers::new();
    let sleeve = rub(d, long, 180.0, 900.0, |t| bump(t, 0.0, 0.09, long));
    l.add(&sleeve, 0.0, 0.7);
    l.add(&breathe(d, long, 620.0, 330.0, 0.1), 0.03, 0.7);
    lowpass4(&l.buf, 1600.0)
}

/// En Garde's answer, heard as the parry's ring dies: a thrust quicker than
/// a Lunge's, and the blade singing a short bright note as it goes in.
pub(super) fn counter(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thrust(d, 1800.0), 0.0, 1.0);
    let hit = tap(d, 0.0002);
    let base = d.vary(1150.0, 0.05);
    l.add(&steel(d, &hit, base, 2600.0, 0.3), THRUST * 0.8, 0.55);
    lowpass4(&l.buf, 5000.0)
}

// ----- the Rogue ----------------------------------------------------------------------

/// Shadowstep: the dark drawn in and closed behind, a breath of air going
/// the wrong way, and one muffled foot put down at the end of it. No clap,
/// as a Blink has: nobody is meant to hear it.
pub(super) fn shadowstep(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let drawn = d.range(0.09, 0.11);
    let hi = d.vary(620.0, 0.08);
    let mut inward = whistle(
        d,
        drawn + 0.04,
        |t| 180.0 + (hi - 180.0) * (t / drawn).min(1.0).powi(2),
        1.0,
        |t| bump(t, 0.0, drawn, drawn + 0.035),
    );
    inward = lowpass4(&inward, 1000.0);
    l.add(&inward, 0.0, 0.8);
    l.add(&footfall(d, 105.0), drawn + 0.012, 1.0);
    let cloak = rub(d, 0.24, 150.0, 600.0, |t| bump(t, 0.0, 0.05, 0.24));
    l.add(&cloak, drawn, 0.35);
    lowpass4(&l.buf, 900.0)
}

/// Shadowstep's moment gone by unused: a fold of cloth falling still, and
/// that is all.
pub(super) fn shadow_lapses(d: &mut Dice) -> Vec<f32> {
    let long = d.range(0.24, 0.3);
    let fold = rub(d, long, 170.0, 620.0, |t| bump(t, 0.0, 0.07, long));
    lowpass4(&fold, 700.0)
}

/// Coup de Grace going in: a short stab, the wet give of what it went into,
/// and then the blade turned in it, slower and wetter.
pub(super) fn coup_stab(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&burst(d, 0.02, 0.003, 800.0, 3200.0), 0.0, 0.5);
    l.add(&burst(d, 0.16, 0.03, 130.0, 750.0), 0.0, 1.0);
    l.add(&thud(d, 175.0, 95.0, 0.03), 0.0, 0.25);
    // The turn: a wet band that catches and slips, and what comes up round
    // the blade.
    let turn = d.range(0.1, 0.13);
    let long = d.range(0.22, 0.27);
    let (hi, lo) = (d.vary(1250.0, 0.08), d.vary(480.0, 0.08));
    let mut twist = whistle(
        d,
        long,
        |t| lo + (hi - lo) * bump(t, 0.0, long * 0.45, long),
        1.8,
        |t| bump(t, 0.0, long * 0.4, long),
    );
    let slips = wander(d, long, 0.011);
    for (x, s) in twist.iter_mut().zip(&slips) {
        *x *= (0.5 + 0.5 * s).powi(2);
    }
    l.add(&twist, turn, 0.75);
    let wet = bubbles(d, long * 0.8, |_| 34.0, |u| 260.0 + 120.0 * u);
    l.add(&wet, turn, 0.35);
    struck(&l, 3600.0)
}

/// All the poison in a body going at once: a sour hiss, kept dark, that
/// opens and falls away, and a gout of something thick under it.
pub(super) fn poison_spent(d: &mut Dice) -> Vec<f32> {
    let long = 0.7;
    let mut l = Layers::new();
    let (hi, lo) = (d.vary(1700.0, 0.07), d.vary(420.0, 0.07));
    let seethe = wander(d, long, 0.014);
    let mut hiss = whistle(
        d,
        long,
        |t| lo + (hi - lo) * (-t / 0.16).exp(),
        1.3,
        |t| ad(t, 0.018, 0.14),
    );
    for (x, s) in hiss.iter_mut().zip(&seethe) {
        *x *= 0.75 + 0.25 * s;
    }
    l.add(&hiss, 0.0, 1.0);
    l.add(&slump(d, 150.0, 70.0, 0.05, 900.0, 0.9), 0.0, 0.6);
    let gout = bubbles(d, 0.4, |u| 48.0 - 30.0 * u, |u| 330.0 - 120.0 * u);
    l.add(&gout, 0.02, 0.5);
    // The sourness: one low note leaning on another, wavering.
    let low = d.vary(233.0, 0.05);
    let waver = d.range(9.0, 12.0);
    for f in [low, low * 1.42] {
        let voice = glide(long, f * 1.15, f * 0.8, 0.2, |t| {
            ad(t, 0.02, 0.12) * (0.75 + 0.25 * (TAU * waver * t).sin())
        });
        l.add(&voice, 0.0, 0.2);
    }
    lowpass4(&l.buf, 2800.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use super::*;
    use crate::sound::analysis::measure;

    /// Every sound of the later classes' skills.
    const ALL: [SoundId; 26] = [
        SoundId::PalmStrike,
        SoundId::PalmCrack,
        SoundId::PalmSlam,
        SoundId::IronBreath,
        SoundId::IronBody,
        SoundId::IronSpent,
        SoundId::ForceLoosed,
        SoundId::MasterStroke,
        SoundId::MasterArrow,
        SoundId::MasterBolt,
        SoundId::SecondNature,
        SoundId::NatureFades,
        SoundId::DeathMark,
        SoundId::MarkSettles,
        SoundId::UnbindGather,
        SoundId::Unbound,
        SoundId::RaisedBurst,
        SoundId::LungeRush,
        SoundId::LungeThrust,
        SoundId::EnGarde,
        SoundId::GuardLowered,
        SoundId::Counter,
        SoundId::Shadowstep,
        SoundId::ShadowLapses,
        SoundId::CoupStab,
        SoundId::PoisonSpent,
    ];

    /// The level of `s` from `a` to `b` seconds.
    fn rms(s: &[f32], a: f32, b: f32) -> f32 {
        measure(&s[samples(a).min(s.len())..samples(b).min(s.len())]).rms
    }

    /// Where the weight of `s` lies from `a` to `b` seconds, in Hz.
    fn centre(s: &[f32], a: f32, b: f32) -> f32 {
        measure(&s[samples(a)..samples(b).min(s.len())]).centroid
    }

    /// Every variant of `id`, with what to call it.
    fn takes(id: SoundId) -> impl Iterator<Item = (String, Vec<f32>)> {
        (0..id.variants()).map(move |v| (format!("{id:?} {v}"), id.render(v)))
    }

    /// Seconds into `s` of its loudest fiftieth of a second.
    fn fullest(s: &[f32]) -> f32 {
        let step = samples(0.005);
        let window = samples(0.02);
        let level = |i: usize| measure(&s[i..(i + window).min(s.len())]).rms;
        let at = (0..s.len().saturating_sub(window))
            .step_by(step)
            .max_by(|&a, &b| level(a).total_cmp(&level(b)))
            .unwrap_or(0);
        time(at + window / 2)
    }

    #[test]
    fn they_are_short_and_dark_and_none_hisses() {
        for id in ALL {
            let m = mean(id);
            assert!(m.seconds < 1.1, "{id:?}: {m:?}");
            // Only steel is let ring above 2 kHz, and that not far.
            let (high, centroid) = match id {
                SoundId::EnGarde | SoundId::Counter => (0.4, 2000.0),
                _ => (0.08, 900.0),
            };
            assert!(m.high < high && m.centroid < centroid, "{id:?}: {m:?}");
        }
    }

    #[test]
    fn what_gathers_is_fullest_as_the_skill_takes_effect() {
        for (id, windup) in [
            (SoundId::IronBreath, HELD),
            (SoundId::DeathMark, MARKING),
            (SoundId::UnbindGather, UNBINDING),
            (SoundId::LungeRush, DASH),
        ] {
            for (what, s) in takes(id) {
                let (early, late) = (rms(&s, 0.0, windup * 0.3), rms(&s, windup - 0.07, windup));
                assert!(late > 1.5 * early, "{what}: {early} then {late}");
                // And out of the way of what it was gathering to.
                let over = measure(&s).seconds - windup;
                assert!((0.0..0.14).contains(&over), "{what}: {over} s past it");
            }
        }
    }

    #[test]
    fn a_palm_strike_is_a_hard_breath_and_then_a_flat_crack() {
        for (what, s) in takes(SoundId::PalmStrike) {
            let at = fullest(&s);
            assert!((at - PALM_PEAK).abs() < 0.035, "{what}: fullest at {at}");
        }
        for (what, s) in takes(SoundId::PalmCrack) {
            // All at once: nearly nothing is left a tenth of a second in.
            assert!(rms(&s, 0.0, 0.03) > 6.0 * rms(&s, 0.1, 0.15), "{what}");
        }
        // Flat and dry, where the thump played with it has all the weight.
        let (crack, thump) = (mean(SoundId::PalmCrack), mean(SoundId::Thump));
        assert!(crack.mid > 0.5 && crack.low < 0.4, "{crack:?}");
        assert!(crack.centroid > 3.0 * thump.centroid, "{crack:?}");
        assert!(crack.seconds < mean(SoundId::HitFlesh).seconds, "{crack:?}");
    }

    #[test]
    fn a_body_driven_into_stone_is_heavy_and_dull() {
        let slam = mean(SoundId::PalmSlam);
        assert!(slam.low > 0.75 && slam.high < 0.01, "{slam:?}");
        assert!(slam.centroid < 250.0, "{slam:?}");
        assert!(slam.seconds > 0.5, "{slam:?}");
    }

    #[test]
    fn iron_body_breathes_in_and_out_with_iron_between() {
        for (what, s) in takes(SoundId::IronBreath) {
            let (first, then) = (centre(&s, 0.03, 0.1), centre(&s, 0.13, 0.2));
            assert!(then > first, "{what}: {first} then {then}");
        }
        // Breath wanders, so the one let go is judged by all its variants
        // together.
        let sum = |a, b| -> f32 {
            takes(SoundId::IronSpent)
                .map(|(_, s)| centre(&s, a, b))
                .sum()
        };
        let (first, then) = (sum(0.04, 0.16), sum(0.26, 0.42));
        assert!(then < 0.9 * first, "{first} then {then}");
        // The breath is lower than the one a dodge gives back.
        let (breath, light) = (mean(SoundId::IronBreath), mean(SoundId::Breath));
        assert!(breath.centroid < 0.7 * light.centroid, "{breath:?}");
        // Iron, and a great deal of it: low, dull, and slow to die away.
        let iron = mean(SoundId::IronBody);
        assert!(iron.low > 0.6 && iron.high < 0.01, "{iron:?}");
        assert!(iron.seconds > 0.6, "{iron:?}");
        for (what, s) in takes(SoundId::IronBody) {
            assert!(rms(&s, 0.25, 0.35) > 0.05 * rms(&s, 0.0, 0.1), "{what}");
        }
        // What it held goes out lower and longer than the knock of a blow
        // on the unaware.
        let (force, ambush) = (mean(SoundId::ForceLoosed), mean(SoundId::Ambush));
        assert!(force.low > 0.8 && force.centroid < 200.0, "{force:?}");
        assert!(force.seconds > 1.5 * ambush.seconds, "{force:?} {ambush:?}");
    }

    #[test]
    fn a_master_stroke_is_the_weapon_s_own_sound_made_surer() {
        // With steel it whistles where a heavy swing is a whoosh.
        let (steel, heavy) = (mean(SoundId::MasterStroke), mean(SoundId::SwingHeavy));
        assert!(steel.centroid > 1.5 * heavy.centroid, "{steel:?} {heavy:?}");
        assert!(steel.seconds < heavy.seconds, "{steel:?} {heavy:?}");
        for (what, s) in takes(SoundId::MasterStroke) {
            let at = fullest(&s);
            assert!((at - MASTER_PEAK).abs() < 0.035, "{what}: fullest at {at}");
        }
        // A bow's has more weight behind it than a plain arrow, and a
        // staff's more edge on it than a plain bolt.
        let (arrow, plain) = (mean(SoundId::MasterArrow), mean(SoundId::BowRelease));
        assert!(arrow.low > plain.low + 0.05, "{arrow:?} {plain:?}");
        let (bolt, plain) = (mean(SoundId::MasterBolt), mean(SoundId::BoltRelease));
        assert!(bolt.centroid > 1.1 * plain.centroid, "{bolt:?} {plain:?}");
        assert!(bolt.mid > plain.mid, "{bolt:?} {plain:?}");
    }

    #[test]
    fn second_nature_comes_up_to_its_note_and_is_let_down_from_it() {
        // Its lowest voice alone, with the fifth and the overtones over it
        // left out.
        let pitch = |s: &[f32], a: f32, b: f32| {
            measure(&lowpass4(&s[samples(a)..samples(b)], 540.0)).centroid
        };
        for (what, s) in takes(SoundId::SecondNature) {
            let (first, then) = (pitch(&s, 0.03, 0.1), pitch(&s, 0.2, 0.4));
            assert!(then > first + 15.0, "{what}: {first} then {then}");
            assert!((then - SETTLED).abs() < 40.0, "{what}: settles at {then}");
        }
        for (what, s) in takes(SoundId::NatureFades) {
            let (first, then) = (pitch(&s, 0.05, 0.2), pitch(&s, 0.35, 0.5));
            assert!(then < 0.9 * first, "{what}: {first} then {then}");
        }
        // Neither strikes, as the bell of a new level does: they swell.
        for id in [SoundId::SecondNature, SoundId::NatureFades] {
            for (what, s) in takes(id) {
                assert!(rms(&s, 0.0, 0.02) < 0.2 * rms(&s, 0.1, 0.2), "{what}");
            }
        }
        // Brighter than what a rest gave wearing off, which it might be
        // taken for.
        let (fades, rested) = (mean(SoundId::NatureFades), mean(SoundId::FadeShort));
        assert!(fades.centroid > 1.3 * rested.centroid, "{fades:?}");
    }

    #[test]
    fn a_mark_is_whispered_and_then_tolls() {
        let (whisper, toll) = (mean(SoundId::DeathMark), mean(SoundId::MarkSettles));
        assert!(
            whisper.centroid > 2.0 * toll.centroid,
            "{whisper:?} {toll:?}"
        );
        // Dull, but not so low a small speaker loses it.
        assert!((150.0..400.0).contains(&toll.centroid), "{toll:?}");
        assert!(toll.seconds > 0.7, "{toll:?}");
        for (what, s) in takes(SoundId::MarkSettles) {
            let (knock, rings) = (rms(&s, 0.0, 0.05), rms(&s, 0.3, 0.4));
            assert!(rings > 0.05 * knock && rings < 0.6 * knock, "{what}");
        }
    }

    #[test]
    fn the_raised_burst_at_once_and_their_bones_come_down_after() {
        for (what, s) in takes(SoundId::RaisedBurst) {
            let (clap, after, last) = (rms(&s, 0.0, 0.08), rms(&s, 0.2, 0.35), rms(&s, 0.45, 0.55));
            assert!(clap > 3.0 * after, "{what}: {clap} then {after}");
            assert!(after > last && last > 0.002 * clap, "{what}: {last}");
            // What is left is bones: drier and higher than the clap.
            let (first, then) = (centre(&s, 0.0, 0.08), centre(&s, 0.3, 0.5));
            assert!(then > first, "{what}: {first} then {then}");
        }
        // Smaller than a bloat going off.
        let (raised, bloat) = (mean(SoundId::RaisedBurst), mean(SoundId::BurstBloat));
        assert!(raised.seconds < bloat.seconds, "{raised:?} {bloat:?}");
        // The hold on them is heard going: it falls.
        for (what, s) in takes(SoundId::Unbound) {
            let (first, then) = (centre(&s, 0.0, 0.1), centre(&s, 0.3, 0.45));
            assert!(then < 0.8 * first, "{what}: {first} then {then}");
        }
    }

    #[test]
    fn a_thrust_is_quicker_than_any_swing_and_an_answer_brighter_still() {
        let swing = mean(SoundId::SwingLight);
        let (lunge, answer) = (mean(SoundId::LungeThrust), mean(SoundId::Counter));
        assert!(lunge.seconds < 0.8 * swing.seconds, "{lunge:?} {swing:?}");
        assert!(lunge.centroid > swing.centroid, "{lunge:?} {swing:?}");
        assert!(answer.centroid > 1.4 * lunge.centroid, "{answer:?}");
        assert!(answer.seconds < 0.35, "{answer:?}");
        // The parry before it is brighter than either and rings far longer.
        let parry = mean(SoundId::Parry);
        assert!(parry.centroid > answer.centroid, "{parry:?} {answer:?}");
        for id in [SoundId::LungeThrust, SoundId::Counter] {
            for (what, s) in takes(id) {
                let at = fullest(&s);
                assert!(at < THRUST + 0.03, "{what}: fullest at {at}");
            }
        }
    }

    #[test]
    fn the_blade_rings_as_it_comes_up_and_not_as_it_goes_down() {
        let (up, down) = (mean(SoundId::EnGarde), mean(SoundId::GuardLowered));
        assert!(up.centroid > 2.0 * down.centroid, "{up:?} {down:?}");
        assert!(down.high < 0.01, "{down:?}");
        // The scrape first, and then the ring.
        for (what, s) in takes(SoundId::EnGarde) {
            let (scrape, ring) = (rms(&s, 0.0, 0.06), rms(&s, 0.1, 0.16));
            assert!(ring > 1.5 * scrape, "{what}: {scrape} then {ring}");
            assert!(rms(&s, 0.25, 0.35) > 0.05 * ring, "{what}");
        }
        // Not to be taken for a parry: duller, and sooner gone.
        let parry = mean(SoundId::Parry);
        assert!(up.centroid < 0.7 * parry.centroid, "{up:?} {parry:?}");
        assert!(up.seconds < 0.7 * parry.seconds, "{up:?} {parry:?}");
    }

    #[test]
    fn a_shadowstep_is_soft_and_has_no_clap_in_it() {
        let (step, lapse) = (mean(SoundId::Shadowstep), mean(SoundId::ShadowLapses));
        for (what, s) in takes(SoundId::Shadowstep) {
            // Nothing of it reaches where a clap or a crack would be.
            assert!(measure(&s).high < 0.002, "{what}");
            // The air first, and the foot at the end of it.
            let at = fullest(&s);
            assert!((0.08..0.18).contains(&at), "{what}: fullest at {at}");
            assert!(rms(&s, 0.0, 0.03) < 0.3 * rms(&s, 0.1, 0.15), "{what}");
        }
        assert!(step.seconds < 0.4 && lapse.seconds < 0.35, "{step:?}");
        assert!(lapse.centroid < 500.0, "{lapse:?}");
    }

    #[test]
    fn a_coup_de_grace_goes_in_and_is_turned() {
        for (what, s) in takes(SoundId::CoupStab) {
            let (stab, between, turned) =
                (rms(&s, 0.0, 0.04), rms(&s, 0.08, 0.1), rms(&s, 0.16, 0.28));
            assert!(stab > 1.5 * turned, "{what}: {stab} then {turned}");
            assert!(turned > 0.8 * between, "{what}: {between} then {turned}");
        }
        // The poison is let go rather than struck: it hisses and falls.
        for (what, s) in takes(SoundId::PoisonSpent) {
            let (first, then) = (centre(&s, 0.0, 0.15), centre(&s, 0.35, 0.55));
            assert!(then < 0.9 * first, "{what}: {first} then {then}");
        }
        let (poison, stab) = (mean(SoundId::PoisonSpent), mean(SoundId::CoupStab));
        assert!(poison.seconds > 1.3 * stab.seconds, "{poison:?} {stab:?}");
    }
}
