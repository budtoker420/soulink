//! Things in the world: potions, chests, the floor underfoot, doors, the
//! levers that open them and the plates of traps. All of it dry foley:
//! knocks of wood, stone and old iron with some weight behind them, soft
//! friction, things under strain. Only the instant something strikes is
//! bright; nothing that lasts hisses.

use std::f32::consts::TAU;

use super::materials::*;
use crate::sound::dsp::*;

/// A soft blow: a rounded pulse `width` seconds wide with only a little
/// noise in it, cut steeply above `bright` Hz. What sets the knocks here
/// ringing; unlike the shared strike, no hiss rides on top of it.
pub(super) fn tap(d: &mut Dice, width: f32, bright: f32) -> Vec<f32> {
    let n = samples(width).max(2);
    let mut raw: Vec<f32> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (TAU * i as f32 / (n - 1) as f32).cos();
            w * (0.25 * d.white() + if i < n / 2 { 0.6 } else { -0.3 })
        })
        .collect();
    // Room for the filter to finish its response.
    raw.resize(n + samples(0.004), 0.0);
    lowpass4(&raw, bright)
}

/// A dull knock: a few modes at `ratios` of `freq`, each shorter and
/// fainter than the one below, set going by a soft tap.
pub(super) fn dull_knock(
    d: &mut Dice,
    freq: f32,
    ratios: &[f32],
    t60: f32,
    width: f32,
    bright: f32,
) -> Vec<f32> {
    let partials: Vec<Partial> = ratios
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.03),
                t60 * 0.65f32.powf(k) * d.vary(1.0, 0.15),
                0.5f32.powf(k) * d.vary(1.0, 0.2),
            )
        })
        .collect();
    modal(&tap(d, width, bright), &partials, t60 * 1.5 + 0.02)
}

/// Ratios of a stone flag's or a boot heel's first modes: close together
/// and low, so a knock on them is a thud, never a ring.
pub(super) const SLAB: [f32; 3] = [1.0, 1.62, 2.7];

/// A low thump: a clean sine falling in pitch, with no drive to roughen it.
pub(super) fn low_thump(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.06);
    let f1 = d.vary(f1, 0.05);
    glide(tau * 4.0 + 0.05, f0, f1, tau * 0.6, |t| ad(t, 0.004, tau))
}

/// Soft friction or breath: pink noise in a steep band from `lo` to `hi`
/// Hz, shaped by `env(t)`, with a little slow movement in it.
pub(super) fn rub(
    d: &mut Dice,
    seconds: f32,
    lo: f32,
    hi: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let raw = band4(&pink(d, samples(seconds)), lo, hi);
    let drift = wander(d, seconds, 0.03);
    raw.iter()
        .enumerate()
        .map(|(i, x)| x * env(time(i)) * (0.75 + 0.25 * drift[i]))
        .collect()
}

/// A wooden hinge working: stick-slip pushes at an uneven rate gliding
/// from `rate0` to `rate1` a second, each one rounded off, ringing a few
/// broad wood resonances. Uneven and broad, so it groans and never buzzes.
pub(super) fn groan(
    d: &mut Dice,
    seconds: f32,
    rate0: f32,
    rate1: f32,
    res: &[(f32, f32)],
) -> Vec<f32> {
    let n = samples(seconds);
    let swell = wander(d, seconds, 0.05);
    let mut pushes = vec![0.0; n];
    let mut at = 0.0f32;
    while at < seconds {
        let i = samples(at).min(n - 1);
        pushes[i] = d.range(0.4, 1.0) * (0.7 + 0.3 * swell[i]);
        let rate = rate0 + (rate1 - rate0) * at / seconds;
        at += d.range(0.75, 1.3) / rate;
    }
    let pushes = lowpass4(&pushes, 1600.0);
    let mut out = vec![0.0; n];
    for &(f, q) in res {
        let rung = filter(&pushes, Shape::BandPass, d.vary(f, 0.05), q);
        for (o, x) in out.iter_mut().zip(rung) {
            *o += x;
        }
    }
    out
}

/// Something stiff bent until it gives: stick-slip ticks at an uneven pace
/// from `rate0` to `rate1` a second, each a small dry crack of wood or
/// leather round `base` Hz. Sharper than a [`groan`]: strain, not a hinge.
pub(super) fn bent(d: &mut Dice, seconds: f32, rate0: f32, rate1: f32, base: f32) -> Vec<f32> {
    let n = samples(seconds);
    let mut ticks = vec![0.0; n];
    let mut t = d.range(0.0, 0.5) / rate0;
    while samples(t) < n {
        let sign = if d.chance(0.8) { 1.0 } else { -1.0 };
        ticks[samples(t)] = sign * d.range(0.25, 1.0);
        t += d.range(0.45, 1.6) / (rate0 + (rate1 - rate0) * t / seconds);
    }
    let ticks = lowpass4(&ticks, 4500.0);
    let partials: Vec<Partial> = WOOD
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            let f = base * r * d.vary(1.0, 0.05);
            (f, 0.03 * 0.6f32.powf(k), 0.65f32.powf(k))
        })
        .collect();
    modal(&ticks, &partials, seconds + 0.04)
}

/// One swallow: a wet push of the tongue, then the throat closing round
/// it, dull knocks ringing the throat's low resonances.
fn gulp(d: &mut Dice) -> Vec<f32> {
    let f1 = d.range(340.0, 450.0);
    let f2 = f1 * d.range(1.9, 2.3);
    let mut l = Layers::new();
    let wet = rub(d, 0.03, 200.0, 900.0, |t| ad(t, 0.003, 0.008));
    l.add(&wet, 0.0, d.range(0.15, 0.3));
    let width = d.range(0.005, 0.009);
    let push = modal(
        &tap(d, width, 900.0),
        &[(f1, 0.07, 1.0), (f2, 0.04, 0.35), (f1 * 3.1, 0.02, 0.1)],
        0.11,
    );
    l.add(&push, 0.0, 1.0);
    let lift = d.range(1.12, 1.3);
    let close = modal(
        &tap(d, 0.004, 1200.0),
        &[(f1 * lift, 0.05, 1.0), (f2 * lift, 0.03, 0.3)],
        0.08,
    );
    let (at, gain) = (d.range(0.03, 0.07), d.range(0.4, 0.75));
    l.add(&close, at, gain);
    // Now and then the throat settles once more after.
    if d.chance(0.5) {
        let f = f1 * d.range(0.85, 1.0);
        let settle = modal(&tap(d, 0.006, 800.0), &[(f, 0.05, 1.0)], 0.07);
        let (at, gain) = (d.range(0.09, 0.13), d.range(0.2, 0.35));
        l.add(&settle, at, gain);
    }
    l.add(&low_thump(d, 150.0, 95.0, 0.03), 0.0, 0.2);
    l.buf
}

/// Drinking a potion: the cork drawn, three swallows going down one after
/// another as the bottle empties, and a breath let out after.
pub(super) fn drink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The cork: a squeak in the neck and a hollow pop.
    let mut twist = groan(d, 0.07, 160.0, 240.0, &[(900.0, 5.0), (1900.0, 4.0)]);
    shape(&mut twist, |t| bump(t, 0.0, 0.05, 0.07));
    l.add(&twist, 0.0, 0.12);
    let out = 0.07;
    let f = d.vary(520.0, 0.1);
    let mut pop = modal(
        &tap(d, 0.0015, 4000.0),
        &[(f, 0.05, 1.0), (f * 2.1, 0.03, 0.4)],
        0.08,
    );
    drive(&mut pop, 2.0);
    l.add(&pop, out, 0.75);
    l.add(&snap(d, 0.0012, 1200.0, 9000.0), out, 0.3);
    let f = d.vary(1250.0, 0.08);
    let glass = modal(
        &tap(d, 0.001, 3500.0),
        &[(f, 0.12, 1.0), (f * 2.43, 0.07, 0.3)],
        0.2,
    );
    l.add(&glass, out + 0.01, 0.12);
    let first = d.range(0.3, 0.36);
    let mut at = first;
    for k in 0..3 {
        let mut swallow = gulp(d);
        drive(&mut swallow, 2.2);
        l.add(&swallow, at, d.range(0.85, 1.0) * (1.0 - 0.1 * k as f32));
        // The bottle gulps too: air going up into it, higher as it empties.
        let f = d.range(300.0, 360.0) * 1.18f32.powi(k);
        let glug = glide(0.12, f, f * 1.7, 0.05, |t| ad(t, 0.012, 0.028));
        l.add(&glug, at + d.range(0.09, 0.13), 0.4);
        at += d.range(0.27, 0.34);
    }
    // The potion moving in the bottle while it is drunk, barely there.
    let span = at - first;
    let slosh = rub(d, span, 200.0, 1100.0, |t| bump(t, 0.0, 0.3 * span, span));
    l.add(&slosh, first, 0.12);
    // A breath let out after: it did some good.
    let after = breath(d, 0.5, 250.0, 1300.0, |t| bump(t, 0.0, 0.12, 0.5));
    l.add(&after, at - 0.03, 0.28);
    let mut buf = vec![0.0; samples(FADE_IN)];
    buf.extend(l.buf);
    buf
}

/// Seconds into [`chest_open`] that the lid falls right back: as it is seen
/// to (`CHEST_OPEN_TIME`).
const LID_HOME: f32 = 0.42;

/// A chest opened: the latch sprung, old hinges giving as the lid comes up,
/// and the thud of it falling back, where it rocks and its iron rattles.
pub(super) fn chest_open(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The latch: two iron clacks, the tongue and the hasp.
    let mut clack = |d: &mut Dice, f: f32, at: f32, gain: f32| {
        let f = d.vary(f, 0.07);
        let modes = [
            (f, 0.06, 1.0),
            (f * 1.59, 0.05, 0.7),
            (f * 2.3, 0.035, 0.5),
            (f * 3.5, 0.02, 0.3),
        ];
        let mut hit = modal(&tap(d, 0.0008, 7000.0), &modes, 0.08);
        drive(&mut hit, 2.0);
        l.add(&hit, at, gain);
        l.add(&snap(d, 0.0012, 1500.0, 10_000.0), at, 0.5 * gain);
    };
    clack(d, 920.0, 0.0, 0.6);
    let hasp = d.range(0.055, 0.075);
    clack(d, 640.0, hasp, 0.75);
    // The hinges: a groan of wood climbing, and the iron pins crying in it.
    let up = hasp + 0.02;
    let at = d.vary(LID_HOME, 0.05);
    let long = at - up;
    let (from, to) = (d.range(26.0, 34.0), d.range(75.0, 100.0));
    let res = [(300.0, 4.0), (640.0, 5.0), (1180.0, 5.0)];
    let mut hinge = groan(d, long, from, to, &res);
    drive(&mut hinge, 2.0);
    shape(&mut hinge, |t| bump(t, 0.0, 0.55 * long, long));
    l.add(&hinge, up, 0.6);
    let cry = d.range(1500.0, 1900.0);
    let mut pins = groan(d, long, 70.0, 150.0, &[(cry, 12.0), (cry * 1.52, 10.0)]);
    shape(&mut pins, |t| bump(t, 0.1 * long, 0.6 * long, 0.95 * long));
    l.add(&pins, up, 0.14);
    // The lid home against the back of the chest: the boom of the box, and
    // the bands and the hasp shaken after it.
    let f = d.vary(165.0, 0.08);
    let mut lid = Layers::new();
    lid.add(&dull_knock(d, f, &WOOD, 0.26, 0.0014, 4500.0), 0.0, 1.0);
    lid.add(&low_thump(d, 105.0, 52.0, 0.06), 0.0, 0.35);
    lid.add(&snap(d, 0.002, 600.0, 6000.0), 0.0, 0.3);
    drive(&mut lid.buf, 2.2);
    l.add(&lid.buf, at, 1.0);
    let again = at + d.range(0.12, 0.16);
    l.add(
        &dull_knock(d, f * 1.3, &WOOD, 0.14, 0.002, 2500.0),
        again,
        0.28,
    );
    let rattle = grains(d, 0.4, 60.0, (900.0, 3200.0), 0.014, |t| ad(t, 0.004, 0.13));
    l.add(&rattle, at + 0.01, 0.35);
    let mut sway = groan(d, 0.42, 40.0, 16.0, &res);
    shape(&mut sway, |t| bump(t, 0.0, 0.12, 0.42));
    l.add(&sway, at + 0.08, 0.16);
    let mut buf = vec![0.0; samples(FADE_IN)];
    buf.extend(l.buf);
    buf
}

/// Something snatched up: a gloved hand closing on it, and the small solid
/// chink of it. What the volume is judged by, so a bit of everything.
pub(super) fn pick_up(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let grab = rub(d, 0.12, 250.0, 2600.0, |t| bump(t, 0.0, 0.03, 0.12));
    l.add(&grab, 0.0, 0.5);
    let at = d.range(0.035, 0.05);
    l.add(&dull_knock(d, 330.0, &SLAB, 0.07, 0.002, 2600.0), at, 0.8);
    l.add(&low_thump(d, 120.0, 70.0, 0.025), at, 0.25);
    let f = d.vary(1450.0, 0.1);
    let chink = modal(
        &tap(d, 0.0006, 7000.0),
        &[
            (f, 0.11, 1.0),
            (f * 1.53, 0.09, 0.7),
            (f * 2.4, 0.06, 0.45),
            (f * 3.4, 0.03, 0.25),
        ],
        0.14,
    );
    l.add(&chink, at, 0.7);
    l.add(&snap(d, 0.0012, 1500.0, 10_000.0), at, 0.4);
    drive(&mut l.buf, 2.0);
    let mut buf = vec![0.0; samples(FADE_IN)];
    buf.extend(l.buf);
    buf
}

/// One heavy step on stone: the heel's knock with the weight under it, a
/// scuff with grit in it, then the toe coming down. `weight` above 1 is a
/// heavier, lower tread.
fn step(d: &mut Dice, weight: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let lower = weight.recip().sqrt();
    let f = d.range(300.0, 400.0) * lower;
    let width = d.range(0.0025, 0.004);
    l.add(&dull_knock(d, f, &SLAB, 0.06, width, 1500.0), 0.0, 1.0);
    l.add(&low_thump(d, 105.0 * lower, 58.0, 0.024), 0.0, 0.4 * weight);
    drive(&mut l.buf, 2.0);
    let scuff = rub(d, 0.09, 180.0, 1500.0, |t| ad(t, 0.004, 0.022));
    let (at, gain) = (d.range(0.0, 0.01), d.range(0.12, 0.22));
    l.add(&scuff, at, gain);
    let turned = grains(d, 0.1, 150.0, (1200.0, 3500.0), 0.0012, |t| {
        bump(t, 0.0, 0.04, 0.1)
    });
    l.add(&turned, 0.0, 0.07);
    let (f, width) = (f * d.range(1.05, 1.3), d.range(0.002, 0.003));
    let toe = dull_knock(d, f, &SLAB, 0.045, width, 1600.0);
    let (at, gain) = (d.range(0.055, 0.09), d.range(0.35, 0.55));
    l.add(&toe, at, gain);
    lowpass4(&l.buf, 4500.0)
}

pub(super) fn footstep(d: &mut Dice) -> Vec<f32> {
    step(d, 1.0)
}

/// Feet on worn stone treads going down out of hearing, a hand on the wall
/// and everything worn moving with the climb.
pub(super) fn stairs(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    for k in 0..4 {
        let s = step(d, 1.25 + 0.12 * k as f32);
        l.add(&s, at, 0.76f32.powi(k));
        at += d.range(0.2, 0.25);
    }
    let rustle = rub(d, 0.85, 250.0, 1500.0, |t| bump(t, 0.0, 0.3, 0.85));
    l.add(&rustle, 0.0, 0.12);
    l.buf
}

/// A slab nobody has moved in an age: the catch giving, the seal of dust
/// and mortar cracking, stone ground over stone in lurches with grit caught
/// between, and all the weight of it coming home.
pub(super) fn secret_door(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(210.0, 0.1);
    let mut catch = Layers::new();
    catch.add(&dull_knock(d, f, &SLAB, 0.09, 0.003, 1800.0), 0.0, 0.8);
    catch.add(&low_thump(d, 105.0, 56.0, 0.032), 0.0, 0.8);
    drive(&mut catch.buf, 2.0);
    l.add(&catch.buf, 0.0, 0.65);
    l.add(&snap(d, 0.0015, 700.0, 6000.0), 0.0, 0.2);
    // The slab sliding: a rumble and a low grind, lurching unevenly as it
    // sticks and gives.
    let end = d.vary(1.5, 0.04);
    let len = end + 0.05;
    let n = samples(len);
    let pace = d.range(0.1, 0.14);
    let lurch = wander(d, len, pace);
    let judder = wander(d, len, 0.03);
    // It gets going, keeps going, and slows only as it comes home.
    let going = |t: f32| {
        let start = ((t - 0.06) / 0.4).clamp(0.0, 1.0);
        let slow = ((end - t) / 0.3).clamp(0.0, 1.0);
        let home = ((end - t) / 0.03).clamp(0.0, 1.0);
        let ease = |x: f32| x * x * (3.0 - 2.0 * x);
        ease(start) * (0.4 + 0.6 * ease(slow)) * home
    };
    let moving = |t: f32| {
        let i = samples(t).min(n - 1);
        going(t) * (0.6 + 0.4 * lurch[i]) * (0.75 + 0.25 * judder[i])
    };
    let mut slide = Layers::new();
    slide.add(&band4(&brown(d, n), 50.0, 320.0), 0.0, 0.8);
    let centre = wander(d, len, 0.15);
    let raw = pink(d, n);
    let grind = sweep(
        &raw,
        Shape::BandPass,
        |t| 560.0 * (1.0 + 0.35 * centre[samples(t).min(n - 1)]),
        |_| 0.9,
    );
    slide.add(&lowpass4(&grind, 1800.0), 0.0, 0.8);
    drive(&mut slide.buf, 2.0);
    shape(&mut slide.buf, moving);
    l.add(&slide.buf, 0.0, 0.8);
    let grit = grains(d, len, 150.0, (900.0, 3200.0), 0.002, |t| {
        moving(t).max(0.0)
    });
    l.add(&grit, 0.0, 0.16);
    // It comes to rest, and lets a little of itself fall.
    let mut home = Layers::new();
    home.add(&low_thump(d, 95.0, 46.0, 0.08), 0.0, 0.8);
    let f = d.vary(170.0, 0.1);
    home.add(&dull_knock(d, f, &SLAB, 0.11, 0.004, 1500.0), 0.0, 0.8);
    drive(&mut home.buf, 2.4);
    l.add(&home.buf, end, 1.0);
    let dust = grains(d, 0.45, 60.0, (900.0, 3000.0), 0.0016, |t| {
        ad(t, 0.02, 0.14)
    });
    l.add(&dust, end + 0.04, 0.12);
    lowpass4(&l.buf, 6000.0)
}

/// No: a knuckle's knock on something shut, and the give that is not there.
pub(super) fn deny(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(175.0, 0.08);
    l.add(&dull_knock(d, f, &WOOD, 0.07, 0.003, 1500.0), 0.0, 1.0);
    l.add(&low_thump(d, 120.0, 75.0, 0.02), 0.0, 0.4);
    drive(&mut l.buf, 1.8);
    let again = dull_knock(d, f * 0.92, &WOOD, 0.05, 0.003, 1200.0);
    l.add(&again, d.range(0.042, 0.052), 0.45);
    lowpass4(&l.buf, 2500.0)
}

// ----- gates, levers and barred doors ----------------------------------------------

/// Old iron struck: a few of a plate's modes from `freq` Hz up, the higher
/// ones faint and soon gone, set off by a soft tap. It clanks and does not
/// sing.
fn iron(d: &mut Dice, freq: f32, t60: f32, width: f32, bright: f32) -> Vec<f32> {
    let partials: Vec<Partial> = PLATE
        .iter()
        .take(7)
        .map(|&r| {
            (
                freq * r * d.vary(1.0, 0.03),
                t60 * r.powf(-0.8) * d.vary(1.0, 0.2),
                r.powf(-0.7) * d.range(0.5, 1.0),
            )
        })
        .collect();
    modal(&tap(d, width, bright), &partials, t60 * 1.3 + 0.02)
}

/// Old iron meeting something as hard: its clank ([`iron`]) with a spark's
/// worth of the contact on the front of it and some mass behind, pressed
/// together so it lands and does not tick.
fn clank(d: &mut Dice, freq: f32, t60: f32, mass: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&iron(d, freq, t60, 0.0009, 5000.0), 0.0, 1.0);
    // The plate's upper modes, jangling and soon gone.
    let ting = iron(d, freq * 2.9, 0.4 * t60, 0.0004, 6500.0);
    l.add(&ting, 0.0, 0.35);
    l.add(&low_thump(d, 135.0, 75.0, 0.018), 0.0, 0.5 * mass);
    drive(&mut l.buf, 1.9);
    l.add(&snap(d, 0.0012, 1200.0, 9000.0), 0.0, 0.3);
    l.buf
}

/// Something heavy of wood and iron landing where it stops: the timber's
/// boom at `freq` Hz, ringing `t60` seconds, and the weight behind it.
fn land(d: &mut Dice, freq: f32, t60: f32, weight: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&dull_knock(d, freq, &WOOD, t60, 0.003, 1800.0), 0.0, 1.0);
    l.add(
        &low_thump(d, 98.0, 48.0, 0.025 + 0.06 * weight),
        0.0,
        0.55 * weight,
    );
    let scuff = rub(d, 0.08, 250.0, 2200.0, |t| ad(t, 0.002, 0.015));
    l.add(&scuff, 0.0, 0.8);
    drive(&mut l.buf, 2.3);
    l.add(&snap(d, 0.0014, 600.0, 7000.0), 0.0, 0.2);
    l.buf
}

/// Seconds from a lever's sound beginning to its arm meeting its stop.
pub(crate) const LEVER_DOWN: f32 = 0.38;

/// A lever thrown: the catch giving under the hand, the pawl driven over its
/// teeth ever faster, rusted iron groaning with it, and the arm slammed
/// down on its stop, with a chain running on somewhere in the wall.
pub(super) fn lever_pull(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(560.0, 0.08);
    l.add(&clank(d, f, 0.08, 0.5), 0.0, 0.5);
    let teeth = d.int(6, 8);
    let f = d.vary(840.0, 0.08);
    for k in 1..=teeth {
        let along = (k as f32 / (teeth + 1) as f32).powf(0.7);
        let at = 0.04 + (LEVER_DOWN - 0.04) * along + d.range(-0.003, 0.003);
        let f = d.vary(f, 0.06);
        let gain = d.range(0.24, 0.34) * (0.8 + 0.4 * along);
        l.add(&clank(d, f, 0.035, 0.3), at, gain);
    }
    let (from, to) = (d.range(55.0, 70.0), d.range(90.0, 120.0));
    let base = d.range(300.0, 400.0);
    let mut strain = bent(d, LEVER_DOWN, from, to, base);
    shape(&mut strain, |t| bump(t, 0.0, 0.7 * LEVER_DOWN, LEVER_DOWN));
    l.add(&strain, 0.0, 0.3);
    let drag = rub(d, LEVER_DOWN, 250.0, 1600.0, |t| {
        bump(t, 0.0, 0.8 * LEVER_DOWN, LEVER_DOWN)
    });
    l.add(&drag, 0.0, 0.2);
    // The arm coming down on its stop, and the wall it is set in.
    let mut stop = Layers::new();
    let f = d.vary(330.0, 0.08);
    stop.add(&clank(d, f, 0.42, 0.6), 0.0, 1.0);
    let f = d.vary(165.0, 0.08);
    stop.add(&dull_knock(d, f, &SLAB, 0.1, 0.003, 1500.0), 0.0, 0.3);
    drive(&mut stop.buf, 1.6);
    l.add(&stop.buf, LEVER_DOWN, 1.3);
    // What it is tied to, taking up its slack.
    let mut at = LEVER_DOWN + d.range(0.05, 0.08);
    let mut gain = 0.2;
    for _ in 0..d.int(4, 7) {
        let f = d.range(700.0, 1200.0);
        l.add(&iron(d, f, 0.05, 0.0009, 4000.0), at, gain);
        at += d.range(0.022, 0.055);
        gain *= d.range(0.75, 0.95);
    }
    lowpass4(&l.buf, 8000.0)
}

/// Seconds from a gate's sound beginning to its leaf coming to rest.
pub(crate) const GATE_HOME: f32 = 0.8;

/// A gate thrown open: its bolts knocked clear, tons of timber dragged round
/// on hinges that hate it, and the leaf booming home against the wall with
/// all its iron, and the passages after it.
pub(super) fn gate_open(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The bolts thrown clear, and the whole leaf jolting with them: where
    // the sound begins is what says which way it lies.
    let mut jolt = Layers::new();
    let f = d.vary(135.0, 0.08);
    jolt.add(&land(d, f, 0.3, 0.6), 0.0, 1.0);
    let f = d.vary(240.0, 0.06);
    jolt.add(&clank(d, f, 0.35, 0.4), 0.0, 0.7);
    let f = d.vary(330.0, 0.06);
    jolt.add(&clank(d, f, 0.2, 0.3), d.range(0.028, 0.045), 0.6);
    drive(&mut jolt.buf, 1.5);
    l.add(&jolt.buf, 0.0, 1.0);
    // The leaf going round: its hinges groaning under the weight, its
    // timber straining, its foot ground over the stone.
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let going = |t: f32| ease((t - 0.05) / 0.12) * ease((GATE_HOME - t) / 0.05);
    let mut drag = Layers::new();
    let (from, to) = (d.range(24.0, 30.0), d.range(38.0, 46.0));
    let res = [(235.0, 5.0), (390.0, 6.0), (640.0, 6.0), (960.0, 5.0)];
    drag.add(&groan(d, GATE_HOME, from, to, &res), 0.0, 1.0);
    let (from, to) = (d.range(20.0, 28.0), d.range(45.0, 60.0));
    let base = d.range(260.0, 330.0);
    let strain = bent(d, GATE_HOME, from, to, base);
    drag.add(&strain, 0.0, 0.5);
    let n = samples(GATE_HOME);
    let lurch = wander(d, GATE_HOME, 0.07);
    for (raw, lo, hi, gain) in [
        (brown(d, n), 55.0, 380.0, 0.5),
        (pink(d, n), 260.0, 1300.0, 0.7),
    ] {
        let mut grind = band4(&raw, lo, hi);
        for (i, x) in grind.iter_mut().enumerate() {
            *x *= 0.7 + 0.3 * lurch[i];
        }
        drag.add(&grind, 0.0, gain);
    }
    drive(&mut drag.buf, 1.8);
    shape(&mut drag.buf, going);
    l.add(&drag.buf, 0.0, 0.46);
    // It comes to rest against the wall, the timber booming and the iron on
    // it clanking, and that runs off down the passages.
    let f = d.vary(88.0, 0.06);
    let mut home = Layers::new();
    home.add(&land(d, f, 0.8, 1.0), 0.0, 1.0);
    let f = d.vary(205.0, 0.06);
    home.add(&clank(d, f, 0.5, 0.4), 0.0, 0.45);
    l.add(&home.buf, GATE_HOME, 1.05);
    let mut echo = band4(&pink(d, samples(1.2)), 120.0, 700.0);
    shape(&mut echo, |t| ad(t, 0.05, 0.22));
    l.add(&echo, GATE_HOME, 0.25);
    // Its bands and rings settling after, and grit off the lintel.
    let mut at = GATE_HOME + d.range(0.12, 0.18);
    let mut gain = 0.24;
    for _ in 0..d.int(3, 5) {
        let f = d.range(330.0, 520.0);
        l.add(&clank(d, f, 0.14, 0.2), at, gain);
        at += d.range(0.06, 0.17);
        gain *= 0.62;
    }
    let grit = grains(d, 0.7, 45.0, (900.0, 3200.0), 0.0018, |t| ad(t, 0.02, 0.2));
    l.add(&grit, GATE_HOME + 0.03, 0.08);
    lowpass4(&l.buf, 7500.0)
}

/// Seconds from an unbarred door's sound beginning to its leaf coming to
/// rest.
pub(crate) const UNBARRED_HOME: f32 = 0.8;

/// A bar heaved up out of its brackets and let fall, and the door behind it
/// swung back on thin old hinges against its wall.
pub(super) fn door_unbar(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The bar taken hold of and drawn up out of its brackets.
    let f = d.vary(560.0, 0.08);
    l.add(&clank(d, f, 0.1, 0.5), 0.0, 0.5);
    let f = d.vary(250.0, 0.08);
    l.add(&dull_knock(d, f, &WOOD, 0.09, 0.002, 2200.0), 0.0, 0.6);
    let clear = d.range(0.12, 0.15);
    let draw = rub(d, clear, 220.0, 1800.0, |t| bump(t, 0.0, 0.06, clear));
    l.add(&draw, 0.0, 0.4);
    let f = d.vary(520.0, 0.08);
    l.add(&clank(d, f, 0.14, 0.3), clear, 0.5);
    // It is let fall: one end on the stone, then the other, and a roll.
    let mut at = d.range(0.32, 0.38);
    for gain in [0.95, 0.55, 0.25] {
        let f = d.vary(205.0, 0.12);
        l.add(&land(d, f, 0.12, 0.45), at, gain);
        at += d.range(0.065, 0.11);
    }
    // The hinges, thin and dry beside a gate's.
    let swing = UNBARRED_HOME - clear;
    let (from, to) = (d.range(62.0, 74.0), d.range(40.0, 48.0));
    let res = [(410.0, 6.0), (830.0, 7.0), (1330.0, 6.0), (2150.0, 6.0)];
    let mut hinges = groan(d, swing, from, to, &res);
    drive(&mut hinges, 1.5);
    shape(&mut hinges, |t| bump(t, 0.0, 0.45 * swing, swing));
    l.add(&hinges, clear, 0.6);
    // The leaf back against its wall, and once more, softer.
    let f = d.vary(140.0, 0.08);
    l.add(&land(d, f, 0.16, 0.7), UNBARRED_HOME, 0.95);
    let at = UNBARRED_HOME + d.range(0.09, 0.12);
    l.add(&land(d, f * 1.08, 0.08, 0.3), at, 0.22);
    lowpass4(&l.buf, 7000.0)
}

/// A shoulder put to a door that is held on the other side: the thud of it,
/// and the leaf jumping against its bar, less each time.
pub(super) fn door_held(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(145.0, 0.08);
    l.add(&land(d, f, 0.12, 0.6), 0.0, 1.0);
    let mut at = d.range(0.06, 0.08);
    let mut gain = 0.6;
    for _ in 0..d.int(3, 5) {
        let f = d.range(230.0, 320.0);
        l.add(&dull_knock(d, f, &WOOD, 0.06, 0.002, 2000.0), at, gain);
        let f = d.range(430.0, 600.0);
        let after = d.range(0.002, 0.01);
        l.add(&clank(d, f, 0.08, 0.2), at + after, 0.6 * gain);
        at += d.range(0.045, 0.08);
        gain *= d.range(0.58, 0.78);
    }
    lowpass4(&l.buf, 6000.0)
}

// ----- a trap's plate --------------------------------------------------------------

pub(super) fn plate_sink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The slab slipping its catch: a hard, dry click, over a footstep's
    // knock.
    let f = d.vary(1050.0, 0.06);
    l.add(&dull_knock(d, f, &SLAB, 0.05, 0.0009, 4000.0), 0.0, 1.0);
    let scrape = rub(d, 0.06, 500.0, 2200.0, |t| ad(t, 0.002, 0.018));
    l.add(&scrape, 0.0, 0.35);
    // It drops onto what is under it, and there is nothing under that.
    let at = d.range(0.05, 0.06);
    let f = d.vary(225.0, 0.06);
    let hollow = modal(
        &tap(d, 0.004, 1100.0),
        &[(f, 0.17, 1.0), (f * 1.72, 0.11, 0.6), (f * 2.9, 0.06, 0.3)],
        0.2,
    );
    l.add(&hollow, at, 0.55);
    l.add(&low_thump(d, 115.0, 70.0, 0.025), at, 0.12);
    let f = d.vary(780.0, 0.06);
    l.add(&iron(d, f, 0.06, 0.0012, 2800.0), at, 0.5);
    lowpass4(&l.buf, 3600.0)
}

pub(super) fn plate_rise(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The last of its way up, stone on stone...
    let up = d.range(0.06, 0.08);
    let drag = rub(d, up + 0.02, 220.0, 1100.0, |t| {
        bump(t, 0.0, 0.7 * up, up + 0.02)
    });
    l.add(&drag, 0.0, 0.5);
    // ...and the catch taking it, with the hollow stopped up again.
    let f = d.vary(470.0, 0.06);
    l.add(&dull_knock(d, f, &SLAB, 0.05, 0.002, 1700.0), up, 1.0);
    l.add(&low_thump(d, 110.0, 70.0, 0.02), up, 0.2);
    lowpass4(&l.buf, 1800.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use super::{GATE_HOME, LEVER_DOWN, UNBARRED_HOME};
    use crate::sound::{analysis::measure, dsp::samples};

    #[test]
    fn a_footstep_is_short_low_and_dark() {
        let step = mean(SoundId::Footstep);
        assert!(step.seconds < 0.3, "{}", step.seconds);
        assert!(step.centroid < 550.0, "centroid {}", step.centroid);
        // No more than a little grit under the sole.
        assert!(step.high < 0.03, "above 2 kHz: {}", step.high);
    }

    #[test]
    fn the_world_is_dark_and_dry() {
        // Nothing hisses: almost nothing above 2 kHz anywhere but the
        // pick-up's clink, and the instant a latch or a lid strikes.
        for id in [
            SoundId::Stairs,
            SoundId::SecretDoor,
            SoundId::Drink,
            SoundId::ChestOpen,
            SoundId::Deny,
        ] {
            let m = mean(id);
            assert!(m.high < 0.03, "{id:?}: above 2 kHz {}", m.high);
        }
        // The door is stone on stone, mostly rumble.
        let door = mean(SoundId::SecretDoor);
        assert!(door.centroid < 400.0 && door.low > 0.5, "{door:?}");
        // The gulps ring the throat, above the rumble.
        let drink = mean(SoundId::Drink);
        assert!(drink.mid > 0.6 && drink.centroid < 600.0, "{drink:?}");
    }

    /// The level of `s` from `a` to `b` seconds.
    fn rms(s: &[f32], a: f32, b: f32) -> f32 {
        measure(&s[samples(a).min(s.len())..samples(b).min(s.len())]).rms
    }

    /// Seconds until `s` is at its loudest.
    fn peak_at(s: &[f32]) -> f32 {
        let top = measure(s).peak;
        let at = s.iter().position(|x| x.abs() >= 0.999 * top);
        at.unwrap() as f32 / samples(1.0) as f32
    }

    #[test]
    fn a_chest_s_lid_is_heard_falling_back_as_it_is_seen_to() {
        let m = mean(SoundId::ChestOpen);
        assert!((0.7..1.4).contains(&m.seconds), "{m:?}");
        for v in 0..SoundId::ChestOpen.variants() {
            let s = SoundId::ChestOpen.render(v);
            // The latch answers the hand at once.
            assert!(rms(&s, 0.0, 0.05) > 0.05, "variant {v}");
            let home = peak_at(&s);
            let seen = crate::combat::CHEST_OPEN_TIME;
            assert!((home - seen).abs() < 0.06, "variant {v}: {home}");
        }
    }

    #[test]
    fn a_lever_runs_over_its_teeth_and_clanks_on_its_stop() {
        let m = mean(SoundId::LeverPull);
        assert!((0.6..1.0).contains(&m.seconds), "{m:?}");
        // Iron over the knock of the wall, and no ring of clean steel.
        assert!((400.0..800.0).contains(&m.centroid), "{m:?}");
        assert!(m.mid > 0.6 && m.high < 0.05, "{m:?}");
        for v in 0..SoundId::LeverPull.variants() {
            let s = SoundId::LeverPull.render(v);
            // It answers the hand at once, and is loudest as it stops.
            assert!(rms(&s, 0.0, 0.05) > 0.03, "variant {v}");
            let clank = peak_at(&s);
            assert!((clank - LEVER_DOWN).abs() < 0.03, "variant {v}: {clank}");
        }
    }

    #[test]
    fn a_gate_starts_plainly_grinds_and_booms_home() {
        let (gate, secret) = (mean(SoundId::GateOpen), mean(SoundId::SecretDoor));
        // Long and low, but with enough over the rumble to come through a
        // wall and tell it for timber and iron, not a slab of stone.
        assert!((1.6..2.4).contains(&gate.seconds), "{gate:?}");
        assert!((230.0..450.0).contains(&gate.centroid), "{gate:?}");
        assert!(gate.high < 0.03, "{gate:?}");
        assert!(
            gate.centroid > secret.centroid + 25.0,
            "{gate:?} {secret:?}"
        );
        assert!(gate.mid > secret.mid, "{gate:?} {secret:?}");
        for v in 0..SoundId::GateOpen.variants() {
            let s = SoundId::GateOpen.render(v);
            let start = rms(&s, 0.0, 0.1);
            let grind = rms(&s, 0.2, GATE_HOME - 0.05);
            let home = rms(&s, GATE_HOME, GATE_HOME + 0.1);
            // The bolts are as good as the loudest of it: it is heard from
            // the first, and again as it comes home, over the grind.
            assert!(start > 0.7 * home, "variant {v}: {start} {home}");
            assert!(start > 1.2 * grind, "variant {v}: {start} {grind}");
            assert!(home > 1.2 * grind, "variant {v}: {home} {grind}");
            // The grind never lets up, and the boom runs on after it.
            assert!(grind > 0.3 * home, "variant {v}: {grind} {home}");
            assert!(rms(&s, 1.1, 1.3) > 0.01, "variant {v}");
        }
        // A secret door is all slide: its boom comes far later.
        for v in 0..SoundId::SecretDoor.variants() {
            let s = SoundId::SecretDoor.render(v);
            let (slide, start) = (rms(&s, 0.8, 1.3), rms(&s, 0.12, 0.3));
            assert!(slide > start, "variant {v}: {slide} {start}");
        }
    }

    #[test]
    fn a_barred_door_is_lighter_than_a_gate_and_one_held_only_rattles() {
        let (unbarred, held) = (mean(SoundId::DoorUnbar), mean(SoundId::DoorHeld));
        let (gate, deny) = (mean(SoundId::GateOpen), mean(SoundId::Deny));
        let chest = mean(SoundId::ChestOpen);
        // Thin old hinges and a bar of wood: shorter, brighter than a gate,
        // and more of a business than a chest's lid.
        assert!(unbarred.seconds < 0.7 * gate.seconds, "{unbarred:?}");
        assert!(unbarred.centroid > 1.3 * gate.centroid, "{unbarred:?}");
        assert!(unbarred.seconds > chest.seconds + 0.1, "{unbarred:?}");
        assert!(unbarred.high < 0.05, "{unbarred:?}");
        for v in 0..SoundId::DoorUnbar.variants() {
            let s = SoundId::DoorUnbar.render(v);
            // The bar is heard at once, and the leaf coming to rest last.
            assert!(rms(&s, 0.0, 0.06) > 0.05, "variant {v}");
            let rest = rms(&s, UNBARRED_HOME, UNBARRED_HOME + 0.1);
            let before = rms(&s, UNBARRED_HOME - 0.08, UNBARRED_HOME);
            assert!(rest > 2.0 * before, "variant {v}: {rest} {before}");
        }
        // A shove and a rattle: more than the plain no, and soon over.
        assert!((0.2..0.45).contains(&held.seconds), "{held:?}");
        assert!(held.seconds > 2.0 * deny.seconds, "{held:?} {deny:?}");
        assert!(held.centroid < 350.0 && held.high < 0.03, "{held:?}");
        assert!(held.mid > deny.mid, "{held:?} {deny:?}");
    }

    #[test]
    fn a_trap_s_plate_clicks_and_drops_onto_a_hollow() {
        let (sink, rise) = (mean(SoundId::PlateSink), mean(SoundId::PlateRise));
        let step = mean(SoundId::Footstep);
        let cock = mean(SoundId::FlintlockReady);
        // Stone: well over the footstep it comes with, well under the steel
        // of a flintlock's cock, and with a hollow that has no low end in it.
        assert!(sink.centroid > 1.7 * step.centroid, "{sink:?} {step:?}");
        assert!(sink.centroid < 0.75 * cock.centroid, "{sink:?} {cock:?}");
        assert!(sink.low > 0.2 && cock.low < 0.1, "{sink:?} {cock:?}");
        assert!((0.15..0.3).contains(&sink.seconds), "{sink:?}");
        for v in 0..SoundId::PlateSink.variants() {
            let s = SoundId::PlateSink.render(v);
            // The click is the first and the sharpest of it, and the hollow
            // is still sounding after.
            assert!(peak_at(&s) < 0.01, "variant {v}: {}", peak_at(&s));
            assert!(rms(&s, 0.07, 0.12) > 0.02, "variant {v}");
        }
        // Coming up it is duller and ends on its catch: the other way about.
        assert!(rise.centroid < 0.8 * sink.centroid, "{rise:?} {sink:?}");
        assert!(rise.seconds < 0.25, "{rise:?}");
        for v in 0..SoundId::PlateRise.variants() {
            let at = peak_at(&SoundId::PlateRise.render(v));
            assert!((0.05..0.1).contains(&at), "variant {v}: {at}");
        }
    }
}
