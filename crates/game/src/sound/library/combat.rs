//! The player's weapons and guard: swings, blows landing, the bow.
//!
//! Kept dry and physical. Air is pink noise through soft bands with steep
//! filters above them, never white hiss. Metal is carried by its ring. What
//! is struck is driven thick, so a blow is a dense thing and not a thin
//! spike, and opens on a few milliseconds of bright contact (see
//! [`struck`]): nothing else here reaches past [`CEILING`]. The weight of a
//! landed blow is the separate thump played with it, and what it was struck
//! with is heard over it (see [`super::blows`]), so the hits here are the
//! sound of what was hit.

use std::f32::consts::TAU;

use super::materials::{BAR, PLATE, WOOD};
use crate::sound::dsp::*;

/// Nothing in a combat sound reaches past this, in Hz.
const CEILING: f32 = 7500.0;

/// Silence before every sound, as long as the fade-in every finished sound
/// gets, so the fade cannot blunt the moment of contact.
const LEAD: f32 = FADE_IN;

/// The last step of every recipe here: the lead in, and a steep cut above
/// the ceiling.
fn done(l: Layers) -> Vec<f32> {
    let mut out = vec![0.0; samples(LEAD)];
    out.extend(lowpass4(&l.buf, CEILING));
    out
}

/// The last step of what is struck: everything in `l` driven `thick` (see
/// [`drive`]) and kept under the ceiling, with `contact`, the instant the two
/// meet, laid over the front of it as bright as it is.
pub(super) fn struck(l: Layers, thick: f32, contact: &[f32], gain: f32) -> Vec<f32> {
    let mut body = l.buf;
    drive(&mut body, thick);
    let mut out = Layers::new();
    out.add(&lowpass4(&body, CEILING), LEAD, 1.0);
    out.add(contact, LEAD, gain);
    out.buf
}

// ----- building blocks -----------------------------------------------------------

/// Air pushed aside by something moving: pink noise through a soft band
/// that rises from `lo` to `hi` Hz and back with the speed of what moves
/// it (fastest at `peak`, still by `end`), cut steeply above `top`.
pub(super) fn air(
    d: &mut Dice,
    peak: f32,
    end: f32,
    lo: f32,
    hi: f32,
    q: f32,
    top: f32,
) -> Vec<f32> {
    let raw = pink(d, samples(end + 0.02));
    let speed = |t: f32| bump(t, 0.0, peak, end);
    let swept = sweep(&raw, Shape::BandPass, |t| lo + (hi - lo) * speed(t), |_| q);
    let mut out = lowpass4(&swept, top);
    shape(&mut out, speed);
    out
}

/// The bulk of the air moved: pink noise below `top` Hz, swelling with
/// the speed of what moves it.
fn bulk(d: &mut Dice, peak: f32, end: f32, top: f32) -> Vec<f32> {
    let mut out = band4(&pink(d, samples(end + 0.02)), 35.0, top);
    shape(&mut out, |t| bump(t, 0.0, peak, end).powi(2));
    out
}

/// The scuff of contact: pink noise falling away over `tau` seconds,
/// kept between `lo` and `hi` Hz by steep filters.
pub(super) fn burst(d: &mut Dice, seconds: f32, tau: f32, lo: f32, hi: f32) -> Vec<f32> {
    let mut raw = pink(d, samples(seconds));
    shape(&mut raw, |t| (-t / tau).exp());
    // Room for the filters to finish.
    raw.resize(raw.len() + samples(0.004), 0.0);
    band4(&raw, lo, hi)
}

/// What sets a struck thing ringing: a smooth pulse `width` seconds wide,
/// a little rough, with nothing above the ceiling in it.
pub(super) fn tap(d: &mut Dice, width: f32) -> Vec<f32> {
    let n = samples(width).max(3);
    let mut raw: Vec<f32> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (TAU * i as f32 / (n - 1) as f32).cos();
            w * (1.0 + 0.2 * d.white())
        })
        .collect();
    raw.resize(n + samples(0.003), 0.0);
    lowpass4(&raw, CEILING)
}

/// Rings `partials` (Hz, seconds to -60 dB, amplitude) from `hit`, leaving
/// out any above the ceiling.
fn ring(hit: &[f32], partials: &[Partial], seconds: f32) -> Vec<f32> {
    let kept: Vec<Partial> = partials.iter().copied().filter(|p| p.0 < CEILING).collect();
    modal(hit, &kept, seconds)
}

/// How long two edges chatter against each other as they meet: each of a
/// plate's modes is set off somewhere in this, so they do not all start
/// in step and spike.
const CHATTER: f32 = 0.004;

/// Struck steel: a plate's modes from `base` Hz up, loudest around
/// `centre` Hz and fading an octave or so either side, each doubled a
/// hair apart so it shimmers. The lowest rings for `t60` seconds, the
/// higher ones die sooner.
pub(super) fn steel(d: &mut Dice, hit: &[f32], base: f32, centre: f32, t60: f32) -> Vec<f32> {
    let mut l = Layers::new();
    for &r in &PLATE {
        let f = base * r * d.vary(1.0, 0.02);
        if f >= CEILING {
            break;
        }
        let oct = (f / centre).log2();
        let a = (-oct * oct / 1.2).exp() * d.range(0.5, 1.0);
        let t = t60 * r.powf(-0.4) * d.vary(1.0, 0.25);
        let pair = [(f, t, a), (f * d.range(1.0015, 1.005), t * 0.85, a * 0.5)];
        let at = d.range(0.0, CHATTER);
        l.add_raw(&ring(hit, &pair, t * 1.2 + 0.02), at, 1.0);
    }
    l.buf
}

/// A small bar struck: bone, a shaft, a stick. Dry and gone in tens of
/// milliseconds.
pub(super) fn stick(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = BAR
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.03),
                t60 * 0.6f32.powf(k) * d.vary(1.0, 0.2),
                0.5f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = tap(d, 0.0003);
    ring(&hit, &partials, t60 * 1.4 + 0.01)
}

/// A hollow knock: a skull, a ribcage, a haft, a bow's limb.
pub(super) fn hollow(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = WOOD
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.04),
                t60 * 0.55f32.powf(k) * d.vary(1.0, 0.2),
                0.45f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = tap(d, 0.0008);
    ring(&hit, &partials, t60 * 1.4 + 0.02)
}

/// A low thud: a clean sine falling in pitch from `f0` to `f1` Hz.
pub(super) fn thud(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.06);
    let f1 = d.vary(f1, 0.05);
    glide(tau * 7.0 + 0.05, f0, f1, tau * 0.6, |t| ad(t, 0.003, tau))
}

// ----- swings ----------------------------------------------------------------------

pub(super) fn swing_light(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(0.11, 0.1);
    let end = peak + d.vary(0.17, 0.1);
    let hi = d.vary(700.0, 0.1);
    let mut l = Layers::new();
    l.add(&air(d, peak, end, 260.0, hi, 1.8, 1500.0), 0.0, 1.0);
    l.add(&bulk(d, peak, end, 240.0), 0.0, 0.55);
    done(l)
}

pub(super) fn swing_heavy(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(0.26, 0.08);
    let end = peak + d.vary(0.3, 0.1);
    let hi = d.vary(480.0, 0.1);
    let mut l = Layers::new();
    l.add(&air(d, peak, end, 170.0, hi, 1.6, 1100.0), 0.0, 1.0);
    // The weight of air pushed aside.
    l.add(&bulk(d, peak, end, 180.0), 0.0, 0.7);
    done(l)
}

/// The blow going through nothing: a quick falling breath of air as the
/// arm follows through, and the cloth of the sleeve.
pub(super) fn miss(d: &mut Dice) -> Vec<f32> {
    let top = d.vary(900.0, 0.12);
    let raw = pink(d, samples(0.32));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| 260.0 + top * (-t / 0.1).exp(),
        |_| 1.5,
    );
    let mut tail = lowpass4(&swept, 1800.0);
    shape(&mut tail, |t| ad(t, 0.02, 0.08));
    let mut l = Layers::new();
    l.add(&tail, 0.0, 1.0);
    for k in 0..2 {
        let mut flap = band4(&pink(d, samples(0.06)), 150.0, 800.0);
        shape(&mut flap, |t| ad(t, 0.004, 0.014));
        l.add(&flap, 0.02 + 0.05 * k as f32 + d.range(0.0, 0.02), 0.3);
    }
    done(l)
}

// ----- hits ----------------------------------------------------------------------

/// A blade on a skeleton: a dry crack of bone, the hollow knock of a skull
/// or a ribcage, and loose bones clattering after.
pub(super) fn hit_bone(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(1250.0, 0.12);
    l.add(&stick(d, f, 0.07), 0.0, 1.0);
    let f = d.vary(230.0, 0.1);
    l.add(&hollow(d, f, 0.17), 0.0, 0.8);
    l.add(&thud(d, 190.0, 95.0, 0.03), 0.0, 0.3);
    // The bone splintering under it.
    let split = grains(d, 0.07, 260.0, (900.0, 4500.0), 0.0025, |t| {
        (-t / 0.03).exp()
    });
    l.add(&split, 0.002, 1.1);
    // Loose bones rattling: uneven, some close together, some apart.
    let mut at = d.range(0.03, 0.06);
    let mut gain = 0.5;
    for _ in 0..d.int(6, 8) {
        let f = d.range(1000.0, 2000.0);
        let click = knuckle(d, f);
        l.add(&click, at, gain);
        at += if d.chance(0.4) {
            d.range(0.012, 0.025)
        } else {
            d.range(0.035, 0.065)
        };
        gain *= d.range(0.8, 0.92);
    }
    let crack = snap(d, 0.0016, 1800.0, 11_000.0);
    struck(l, 3.6, &crack, 0.35)
}

/// One small bone knocking on another: a dry tick with a short pitch in
/// it, gone almost at once.
fn knuckle(d: &mut Dice, freq: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&stick(d, freq, 0.02), 0.0, 1.0);
    l.add(&burst(d, 0.006, 0.0008, 2000.0, 6500.0), 0.0, 0.8);
    l.buf
}

/// A blade in flesh: a short wet slap, the dull give of meat, and a wet
/// tail that settles over a few hundred milliseconds.
pub(super) fn hit_flesh(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The meat giving.
    let mut meat = band4(&pink(d, samples(0.25)), 140.0, 900.0);
    shape(&mut meat, |t| ad(t, 0.002, 0.045));
    l.add(&meat, 0.0, 1.0);
    l.add(&thud(d, 180.0, 85.0, 0.045), 0.0, 0.32);
    // The slap of it, short and wet.
    let mut slap = band4(&pink(d, samples(0.12)), 1200.0, 5500.0);
    shape(&mut slap, |t| ad(t, 0.0015, 0.016));
    l.add(&slap, 0.0, 1.5);
    // The wet of it: a soft band falling through the mids, its level
    // wandering quickly so it squelches.
    let top = d.vary(2200.0, 0.15);
    let raw = pink(d, samples(0.5));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| 450.0 + top * (-t / 0.12).exp(),
        |_| 1.4,
    );
    let mut wet = lowpass4(&swept, 4500.0);
    let wobble = wander(d, 0.5, 0.012);
    for (i, x) in wet.iter_mut().enumerate() {
        *x *= ad(time(i), 0.004, 0.11) * (0.55 + 0.45 * wobble[i]);
    }
    l.add(&wet, 0.004, 0.5);
    // What it throws, coming down.
    let from = d.range(0.09, 0.14);
    let spatter = grains(d, 0.2, 70.0, (700.0, 2600.0), 0.004, |t| (-t / 0.09).exp());
    l.add(&spatter, from, 0.22);
    let slit = snap(d, 0.0022, 2500.0, 9500.0);
    struck(l, 2.0, &slit, 0.45)
}

/// A blade on a brute's or a lord's plate: a clang carried by the ring of
/// the plate, and a loose piece clanking a beat later.
pub(super) fn hit_armour(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(430.0, 0.1);
    let hit = tap(d, 0.00015);
    l.add(&steel(d, &hit, base, 2900.0, 0.8), 0.0, 1.0);
    // The clash itself: steel grinding on steel for as long as they touch.
    let mut clash = band4(&noise(d, samples(0.12)), 1800.0, 6500.0);
    shape(&mut clash, |t| ad(t, 0.001, 0.02));
    l.add(&clash, 0.0, 1.0);
    // The plate's body under the blow, and who is in it.
    let f = d.vary(180.0, 0.1);
    l.add(&hollow(d, f, 0.09), 0.0, 0.25);
    l.add(&thud(d, 150.0, 70.0, 0.04), 0.0, 0.12);
    let hit = tap(d, 0.0001);
    let (f, at) = (base * d.range(1.5, 1.9), d.range(0.03, 0.06));
    l.add(&steel(d, &hit, f, 3000.0, 0.18), at, 0.3);
    let spark = snap(d, 0.002, 3000.0, 13_000.0);
    struck(l, 2.2, &spark, 0.5)
}

/// The weight of a landed blow, played under every hit: a short low thud,
/// thick enough to be felt.
pub(super) fn thump(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thud(d, 125.0, 48.0, 0.07), 0.0, 0.85);
    // A chest's worth of body over the drop: what small speakers have of it.
    l.add(&thud(d, 260.0, 130.0, 0.035), 0.0, 1.1);
    let mut body = lowpass4(&brown(d, samples(0.2)), 260.0);
    shape(&mut body, |t| ad(t, 0.002, 0.04));
    l.add(&body, 0.0, 0.5);
    drive(&mut l.buf, 2.0);
    let knock = lowpass4(&tap(d, 0.001), 900.0);
    l.add(&knock, 0.0, 0.25);
    done(l)
}

// ----- the bow ---------------------------------------------------------------------

/// Wood bending under load: stick-slip ticks at an uneven pace, from
/// `rate0` to `rate1` a second, each ringing a limb's few low modes for an
/// instant. Uneven, so it creaks rather than buzzes.
fn bend(d: &mut Dice, seconds: f32, rate0: f32, rate1: f32, base: f32) -> Vec<f32> {
    let n = samples(seconds);
    let mut ticks = vec![0.0; n];
    let mut t = d.range(0.0, 0.02);
    while samples(t) < n {
        ticks[samples(t)] = d.range(0.3, 1.0);
        let rate = rate0 + (rate1 - rate0) * (t / seconds);
        t += d.range(0.5, 1.5) / rate;
    }
    let ticks = lowpass4(&ticks, 2000.0);
    let partials: Vec<Partial> = WOOD
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                base * r * d.vary(1.0, 0.04),
                0.03 * 0.6f32.powf(k),
                0.5f32.powf(k),
            )
        })
        .collect();
    ring(&ticks, &partials, seconds + 0.05)
}

pub(super) fn bow_draw(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (from, to) = (d.range(18.0, 26.0), d.range(40.0, 55.0));
    let base = d.vary(360.0, 0.1);
    let mut creak = bend(d, 0.38, from, to, base);
    shape(&mut creak, |t| bump(t, 0.0, 0.25, 0.38));
    l.add(&creak, 0.0, 0.7);
    // The hand and the string rubbing on the grip.
    let mut rub = band4(&pink(d, samples(0.38)), 200.0, 1200.0);
    shape(&mut rub, |t| bump(t, 0.0, 0.2, 0.38));
    l.add(&rub, 0.0, 0.35);
    done(l)
}

/// The string let go: its low thrum and the limbs' knock carry it, with a
/// soft breath of the arrow leaving.
pub(super) fn bow_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(100.0, 0.05);
    let string = lowpass4(&pluck(d, f, 0.5, 0.15, 0.3), 2500.0);
    l.add(&string, 0.0, 1.0);
    let f = d.vary(190.0, 0.08);
    l.add(&hollow(d, f, 0.09), 0.0, 0.6);
    // The limbs' weight coming home.
    l.add(&thud(d, 150.0, 62.0, 0.045), 0.0, 0.5);
    let raw = pink(d, samples(0.12));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| 900.0 + 1500.0 * (t / 0.12),
        |_| 1.5,
    );
    let mut thwip = lowpass4(&swept, 3500.0);
    shape(&mut thwip, |t| bump(t, 0.0, 0.014, 0.12));
    l.add(&thwip, 0.004, 0.35);
    let slap = snap(d, 0.0012, 1200.0, 7000.0);
    struck(l, 1.8, &slap, 0.3)
}

/// An arrow striking home: the tip punching in, the shaft's dull thunk,
/// and the shaft quivering where it stuck.
pub(super) fn arrow_impact(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(330.0, 0.1);
    l.add(&hollow(d, f, 0.08), 0.0, 0.45);
    let f = d.vary(1150.0, 0.1);
    l.add(&stick(d, f, 0.06), 0.0, 1.0);
    // The point punching in.
    let mut punch = band4(&pink(d, samples(0.08)), 500.0, 3800.0);
    shape(&mut punch, |t| ad(t, 0.001, 0.011));
    l.add(&punch, 0.0, 1.5);
    let rate = d.range(30.0, 40.0);
    let quiver = glide(0.24, 370.0, 345.0, 0.1, |t| {
        ad(t, 0.002, 0.07) * (0.5 + 0.5 * (TAU * rate * t).sin())
    });
    l.add(&quiver, 0.0, 0.22);
    l.add(&thud(d, 210.0, 95.0, 0.03), 0.0, 0.22);
    let point = snap(d, 0.0014, 2000.0, 10_000.0);
    struck(l, 3.4, &point, 0.3)
}

/// An arrow spent on stone: the tip's chip, a short stony ring, and the
/// shaft bouncing and skittering down.
pub(super) fn arrow_wall(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The iron point ringing off stone.
    let f = d.vary(3300.0, 0.1);
    let hit = tap(d, 0.0002);
    let ping = ring(
        &hit,
        &[(f, 0.09, 1.0), (f * 1.52, 0.06, 0.7), (f * 2.13, 0.03, 0.4)],
        0.12,
    );
    l.add(&ping, 0.0, 0.7);
    let f = d.vary(900.0, 0.1);
    l.add(&stick(d, f, 0.05), 0.0, 0.8);
    let grit = grains(d, 0.16, 120.0, (1500.0, 5000.0), 0.0018, |t| {
        (-t / 0.06).exp()
    });
    l.add(&grit, 0.004, 0.35);
    let mut at = d.range(0.07, 0.11);
    let mut gain = 0.5;
    for _ in 0..d.int(2, 3) {
        let f = d.range(950.0, 1400.0);
        let click = stick(d, f, 0.06);
        l.add(&click, at, gain);
        at += d.range(0.04, 0.07);
        gain *= 0.65;
    }
    // The skitter: a few small ticks of the shaft settling.
    let mut skitter_at = at - 0.04;
    for _ in 0..d.int(4, 7) {
        let f = d.range(1800.0, 3200.0);
        let tick = stick(d, f, 0.02);
        l.add(&tick, skitter_at, gain * d.range(0.4, 0.7));
        skitter_at += d.range(0.01, 0.03);
    }
    let chip = snap(d, 0.0018, 3000.0, 13_000.0);
    struck(l, 2.4, &chip, 0.55)
}

/// A dart from its slit: a spring slipping its catch, tight and dry, the
/// little thump of what drove it, and the dart whistling thinly away. Three
/// come one hard on another, so it is over in a moment.
pub(super) fn dart_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&burst(d, 0.005, 0.0009, 1200.0, 5000.0), 0.0, 0.5);
    let f = d.vary(1500.0, 0.08);
    l.add(&stick(d, f, 0.025), 0.0, 0.5);
    let f = d.vary(460.0, 0.08);
    l.add(&hollow(d, f, 0.04), 0.0, 0.7);
    let f = d.vary(300.0, 0.05);
    let spring = lowpass4(&pluck(d, f, 0.08, 0.7, 0.06), 3500.0);
    l.add(&spring, 0.0, 0.4);
    let raw = pink(d, samples(0.14));
    let (high, low) = (d.vary(2600.0, 0.06), d.vary(1500.0, 0.06));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| high + (low - high) * (t / 0.14),
        |_| 8.0,
    );
    let mut whistle = lowpass4(&swept, 4500.0);
    shape(&mut whistle, |t| bump(t, 0.0, 0.02, 0.14));
    l.add(&whistle, 0.004, 0.65);
    done(l)
}

/// A dart striking home: a small hard point going in and a short dry tock
/// of its shaft, with hardly any weight behind it.
pub(super) fn dart_impact(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(530.0, 0.08);
    l.add(&hollow(d, f, 0.04), 0.0, 0.4);
    let f = d.vary(2000.0, 0.08);
    l.add(&stick(d, f, 0.03), 0.0, 1.0);
    l.add(&thud(d, 240.0, 130.0, 0.014), 0.0, 0.12);
    let point = snap(d, 0.0009, 2000.0, 9000.0);
    struck(l, 1.6, &point, 0.5)
}

/// A dart spent on stone: the chip of its point, and so light a thing
/// tinkling down the wall and off the floor.
pub(super) fn dart_wall(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(3900.0, 0.08);
    let hit = tap(d, 0.0002);
    let stone = ring(&hit, &[(f, 0.02, 1.0), (f * 1.6, 0.013, 0.5)], 0.04);
    l.add(&stone, 0.0, 0.5);
    let mut at = d.range(0.045, 0.07);
    let mut gain = 0.45;
    for _ in 0..d.int(3, 4) {
        let f = d.range(2100.0, 3400.0);
        l.add(&stick(d, f, 0.03), at, gain);
        at += d.range(0.022, 0.045);
        gain *= d.range(0.6, 0.75);
    }
    let chip = snap(d, 0.0012, 3500.0, 13_000.0);
    struck(l, 1.4, &chip, 1.0)
}

// ----- the player's guard -------------------------------------------------------------

/// A blow taken on the guard: a hard, short clack of steel on steel (or on a
/// shield's boss), damped at once by the grip, the wood of a haft or a shield
/// knocking under it, and the weight of the blow in the arms.
pub(super) fn block(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // Held steel rings short: the hand on it kills the ring.
    let base = d.vary(560.0, 0.1);
    let hit = tap(d, 0.0002);
    l.add(&steel(d, &hit, base, 2900.0, 0.34), 0.0, 1.0);
    let mut clash = band4(&noise(d, samples(0.1)), 1800.0, 6000.0);
    shape(&mut clash, |t| ad(t, 0.001, 0.018));
    l.add(&clash, 0.0, 1.1);
    let f = d.vary(210.0, 0.1);
    l.add(&hollow(d, f, 0.09), 0.0, 0.22);
    l.add(&thud(d, 145.0, 62.0, 0.04), 0.0, 0.13);
    let spark = snap(d, 0.0016, 2500.0, 11_000.0);
    struck(l, 2.2, &spark, 0.4)
}

/// A parry: a bright, clean ring of steel meeting steel at the right moment,
/// left to sing, rung again as the blades slide apart. Little low end: it
/// is all edge.
pub(super) fn parry(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The blades sliding apart drive the ring a little longer: friction
    // through the steel itself, not a hiss beside it.
    let mut hit = tap(d, 0.00012);
    let mut slide = band4(&pink(d, samples(0.1)), 1500.0, 5000.0);
    shape(&mut slide, |t| bump(t, 0.0, 0.02, 0.1) * 0.08);
    hit.resize(hit.len().max(samples(0.006) + slide.len()), 0.0);
    for (h, s) in hit[samples(0.006)..].iter_mut().zip(&slide) {
        *h += s;
    }
    let base = d.vary(780.0, 0.06);
    l.add(&steel(d, &hit, base, 3000.0, 1.3), 0.0, 1.0);
    // The other blade, a hair later and a little higher.
    let hit = tap(d, 0.00012);
    let f = base * d.range(1.12, 1.25);
    let other = steel(d, &hit, f, 3400.0, 0.9);
    l.add(&other, d.range(0.004, 0.009), 0.5);
    let spark = snap(d, 0.0022, 3500.0, 14_000.0);
    struck(l, 1.6, &spark, 0.55)
}

/// The guard beaten down: a heavy, dull clang, the weapon knocked aside and
/// rattling, and the blow's weight thudding through.
pub(super) fn guard_break(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(290.0, 0.08);
    let hit = tap(d, 0.0003);
    l.add(&steel(d, &hit, base, 1500.0, 0.9), 0.0, 1.0);
    let mut crash = band4(&noise(d, samples(0.2)), 700.0, 5000.0);
    shape(&mut crash, |t| ad(t, 0.001, 0.035));
    l.add(&crash, 0.0, 1.0);
    l.add(&thud(d, 120.0, 42.0, 0.09), 0.0, 0.32);
    // The weapon knocked loose in the hand, clattering.
    let mut at = d.range(0.06, 0.09);
    let mut gain = 0.4;
    for _ in 0..d.int(2, 3) {
        let hit = tap(d, 0.00015);
        let f = d.range(650.0, 1000.0);
        l.add(&steel(d, &hit, f, 2200.0, 0.14), at, gain);
        at += d.range(0.05, 0.09);
        gain *= 0.6;
    }
    let crack = snap(d, 0.0025, 1500.0, 9000.0);
    struck(l, 2.4, &crack, 0.45)
}

// ----- the skills ---------------------------------------------------------------------

/// Seconds into a whirl at which it is loudest: as the blow lands with a
/// sword. The sound module plays it quicker for fists and slower and later
/// for a heavy weapon, whose whirls take longer to wind up.
pub(crate) const WHIRL_PEAK: f32 = 0.17;

/// Whirl: a long, round whoosh. It swells as the weapon is drawn back and
/// swept across, loudest as it lands, then carries on round behind,
/// falling away and coming back fainter and darker as the blade comes
/// round again. Rounder than a swing: a broader band, lower down.
pub(super) fn whirl(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(WHIRL_PEAK, 0.04);
    let fall = d.vary(0.3, 0.08);
    let round = d.vary(0.42, 0.05);
    let seconds = peak + 0.78;
    let env = move |t: f32| {
        let taper = 1.0 - bump(t, seconds - 0.2, seconds, seconds + 0.2);
        let taper = if t >= seconds { 0.0 } else { taper };
        if t < peak {
            (t / peak).powi(2)
        } else {
            let u = t - peak;
            (-u / fall).exp() * (0.6 + 0.4 * (TAU * u / round).cos()) * taper
        }
    };
    let (lo, hi) = (d.vary(170.0, 0.08), d.vary(620.0, 0.1));
    let raw = pink(d, samples(seconds + 0.02));
    let swept = sweep(&raw, Shape::BandPass, |t| lo + (hi - lo) * env(t), |_| 1.2);
    let mut air = lowpass4(&swept, 1300.0);
    shape(&mut air, env);
    let mut l = Layers::new();
    l.add(&air, 0.0, 1.0);
    // The weight of the air thrown round.
    let mut weight = band4(&pink(d, samples(seconds + 0.02)), 35.0, 200.0);
    shape(&mut weight, |t| env(t).powi(2));
    l.add(&weight, 0.0, 0.6);
    done(l)
}

/// Three strings let go a hair apart, each with its limbs' knock and its
/// arrow's breath, a little out of tune with one another: one thick
/// release rather than the same one three times over.
pub(super) fn volley_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    for (tune, gain) in [(1.0, 1.0), (1.06, 0.85), (0.95, 0.8)] {
        let f = d.vary(100.0, 0.04) * tune;
        let string = lowpass4(&pluck(d, f, 0.5, 0.18, 0.3), 2500.0);
        l.add(&string, at, gain);
        let f = d.vary(190.0, 0.08);
        l.add(&hollow(d, f, 0.09), at, 0.5 * gain);
        l.add(&thud(d, 150.0, 62.0, 0.045), at, 0.35 * gain);
        let rise = d.range(800.0, 1100.0);
        let raw = pink(d, samples(0.08));
        let swept = sweep(
            &raw,
            Shape::BandPass,
            |t| 700.0 + rise * (t / 0.08),
            |_| 1.5,
        );
        let mut thwip = lowpass4(&swept, 2500.0);
        shape(&mut thwip, |t| bump(t, 0.0, 0.012, 0.08));
        l.add(&thwip, at + 0.004, 0.3 * gain);
        at += d.range(0.006, 0.012);
    }
    let slap = snap(d, 0.0014, 1200.0, 7000.0);
    struck(l, 1.8, &slap, 0.3)
}

/// Piercing Shot drawn: the bow bent further and harder than for a plain
/// shot, the creak quicker and higher as the limbs tighten, the hand
/// rubbing on the grip, and the string straining under it all.
pub(super) fn piercing_draw(d: &mut Dice) -> Vec<f32> {
    let len = d.range(0.55, 0.58);
    let full = len * 0.88;
    let mut l = Layers::new();
    let (from, to) = (d.range(26.0, 32.0), d.range(70.0, 85.0));
    let base = d.vary(430.0, 0.08);
    let mut creak = bend(d, len, from, to, base);
    shape(&mut creak, |t| bump(t, 0.0, full, len));
    l.add(&creak, 0.0, 0.75);
    let mut rub = band4(&pink(d, samples(len)), 250.0, 1500.0);
    shape(&mut rub, |t| bump(t, 0.0, full * 0.7, len));
    l.add(&rub, 0.0, 0.3);
    // The string under strain: a faint tone tightening upward.
    let (lo, hi) = (d.vary(260.0, 0.05), d.vary(420.0, 0.05));
    let strain = glide(len, lo, hi, len * 0.5, |t| bump(t, 0.1, full, len));
    l.add(&strain, 0.0, 0.12);
    done(l)
}

/// Piercing Shot loosed: harder and sharper than a plain release. The
/// string slaps the bracer, rings higher and brighter, the limbs knock
/// harder with weight under them, and the arrow is gone in a quick thwip.
pub(super) fn piercing_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(118.0, 0.05);
    let string = lowpass4(&pluck(d, f, 0.5, 0.75, 0.22), 3200.0);
    l.add(&string, 0.0, 1.0);
    let f = d.vary(240.0, 0.08);
    l.add(&hollow(d, f, 0.07), 0.0, 0.7);
    l.add(&thud(d, 150.0, 70.0, 0.025), 0.0, 0.35);
    let raw = pink(d, samples(0.06));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| 1000.0 + 1800.0 * (t / 0.06),
        |_| 1.8,
    );
    let mut thwip = lowpass4(&swept, 3500.0);
    shape(&mut thwip, |t| bump(t, 0.0, 0.008, 0.06));
    l.add(&thwip, 0.003, 0.4);
    let slap = snap(d, 0.0016, 1800.0, 10_000.0);
    struck(l, 2.0, &slap, 0.5)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn swings_are_soft_air_with_no_hiss() {
        let light = mean(SoundId::SwingLight);
        let heavy = mean(SoundId::SwingHeavy);
        assert!((400.0..900.0).contains(&light.centroid), "{light:?}");
        assert!((250.0..600.0).contains(&heavy.centroid), "{heavy:?}");
        assert!(heavy.centroid < light.centroid);
        for id in [SoundId::SwingLight, SoundId::SwingHeavy, SoundId::Miss] {
            let m = mean(id);
            assert!(m.high < 0.03, "{id:?}: {m:?}");
        }
    }

    #[test]
    fn blows_sit_where_they_should_in_the_spectrum() {
        // The thump carries a blow's weight; the hits themselves do not.
        assert!(mean(SoundId::Thump).low > 0.6);
        // Flesh and bone take a while to settle; metal rings longer.
        let flesh = mean(SoundId::HitFlesh);
        let bone = mean(SoundId::HitBone);
        let armour = mean(SoundId::HitArmour);
        assert!(flesh.seconds > 0.3, "{flesh:?}");
        assert!(bone.seconds > 0.3, "{bone:?}");
        assert!(armour.seconds > bone.seconds);
        // Plate is carried by its ring, not a thud under it.
        assert!(armour.low < 0.2 && armour.high > 0.3, "{armour:?}");
        // The bow is mostly the low thrum of string and limb.
        let release = mean(SoundId::BowRelease);
        assert!(
            release.centroid < 1200.0 && release.high < 0.1,
            "{release:?}"
        );
    }

    #[test]
    fn the_guard_rings_by_how_the_blow_was_met() {
        let parry = mean(SoundId::Parry);
        let block = mean(SoundId::Block);
        let broken = mean(SoundId::GuardBreak);
        // A parry rings bright and long; a block is short and duller; a
        // broken guard is the heaviest of the three.
        assert!(parry.high > 0.6, "{parry:?}");
        assert!(parry.centroid > block.centroid);
        assert!(parry.seconds > block.seconds);
        assert!(broken.low > parry.low);
        assert!(broken.centroid < parry.centroid);
    }

    #[test]
    fn a_whirl_is_a_longer_rounder_whoosh_that_peaks_as_it_lands() {
        use crate::sound::{analysis::measure, dsp::samples};
        let whirl = mean(SoundId::Whirl);
        let heavy = mean(SoundId::SwingHeavy);
        // Longer than any swing, and as soft: air, no hiss.
        assert!(whirl.seconds > heavy.seconds + 0.2, "{whirl:?}");
        assert!(whirl.high < 0.03 && whirl.centroid < 600.0, "{whirl:?}");
        for v in 0..SoundId::Whirl.variants() {
            let s = SoundId::Whirl.render(v);
            let rms = |a: f32, b: f32| measure(&s[samples(a)..samples(b)]).rms;
            // Loudest about where a sword's whirl lands...
            let at_peak = rms(super::WHIRL_PEAK - 0.04, super::WHIRL_PEAK + 0.04);
            assert!(at_peak > 2.0 * rms(0.0, 0.06), "variant {v}");
            // ...and still going round well after it.
            let after = rms(super::WHIRL_PEAK + 0.3, super::WHIRL_PEAK + 0.5);
            assert!(after > 0.08 * at_peak && after < at_peak, "variant {v}");
        }
    }

    #[test]
    fn the_skills_bows_are_their_own() {
        let (draw, piercing) = (mean(SoundId::BowDraw), mean(SoundId::PiercingDraw));
        // Piercing Shot's draw is longer and tighter.
        assert!(piercing.seconds > draw.seconds + 0.1, "{piercing:?}");
        assert!(piercing.centroid > draw.centroid, "{piercing:?} {draw:?}");
        // Its release harder and sharper than a plain one, still no hiss.
        let (plain, hard) = (mean(SoundId::BowRelease), mean(SoundId::PiercingRelease));
        assert!(hard.centroid > plain.centroid, "{hard:?} {plain:?}");
        assert!(hard.high < 0.25, "{hard:?}");
        // A volley's release is the bow's, thickened: as low, a little longer.
        let volley = mean(SoundId::VolleyRelease);
        assert!(volley.seconds > plain.seconds, "{volley:?} {plain:?}");
        assert!(volley.centroid < 1200.0 && volley.high < 0.1, "{volley:?}");
    }

    #[test]
    fn a_dart_is_an_arrow_made_small() {
        use crate::sound::{analysis::measure, dsp::samples};
        use SoundId::*;
        for (dart, arrow) in [
            (DartRelease, BowRelease),
            (DartImpact, ArrowImpact),
            (DartWall, ArrowWall),
        ] {
            // Shorter and brighter all the way.
            let (small, big) = (mean(dart), mean(arrow));
            assert!(small.seconds < 0.75 * big.seconds, "{small:?} {big:?}");
            assert!(small.centroid > 1.2 * big.centroid, "{small:?} {big:?}");
            assert!(small.low <= big.low, "{small:?} {big:?}");
        }
        // Loosed, it is a snap and a thin whistle: little low, no hiss.
        let loosed = mean(DartRelease);
        assert!(loosed.low < 0.1, "{loosed:?}");
        assert!((1300.0..2300.0).contains(&loosed.centroid), "{loosed:?}");
        for v in 0..DartRelease.variants() {
            let s = DartRelease.render(v);
            let snap = measure(&s[..samples(0.02)]).rms;
            let late = measure(&s[samples(0.05)..samples(0.1)]).rms;
            assert!(
                snap > 1.5 * late && late > 0.02,
                "variant {v}: {snap} {late}"
            );
        }
        // Struck home, it is a tock with something behind it, not a tick.
        let home = mean(DartImpact);
        assert!(home.mid > 0.5 && home.high < 0.15, "{home:?}");
    }
}
