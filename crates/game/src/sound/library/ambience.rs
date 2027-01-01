//! The dungeon itself: what is heard when nothing is happening.
//!
//! Under everything lie the beds, which go round and round without a seam
//! (see [`LoopId`]): the air of the place, a low rumble with a breath on
//! top; a draught that moans up and dies away in the passages; a deep
//! drone, felt more than heard, that grows as the floors go down; and the
//! flutter of a torch, heard from where it hangs. Over them come the small
//! sounds of a place left alone: water dripping, stone settling far off, a
//! chain shifting, something small running along a wall, a moan in a shaft
//! that may only be the wind.
//!
//! All of it is dark and far away: noise in steep bands, nothing that
//! hisses, nothing above about 4 kHz.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::materials::*;
use super::world::{dull_knock, low_thump, rub, tap};
use crate::sound::dsp::*;

// ----- beds ----------------------------------------------------------------------------

/// A sound that goes round and round under everything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LoopId {
    /// The air of the place: a low rumble and a faint breath over it.
    Air,
    /// A draught in the passages, moaning up and dying away.
    Draught,
    /// A deep drone, felt more than heard.
    Drone,
    /// A torch burning: the flutter of its flame and the odd soft crack.
    Torch,
    /// An open portal humming: a slow, beating chord out of no scale.
    Portal,
    /// The Town's open air at night: a soft wind over the walls.
    TownAir,
    /// Crickets somewhere in the Town's dark.
    Crickets,
    /// The score (see [`super::score`]): a quiet dungeon, and the title.
    ScoreRest,
    /// Something has noticed the player.
    ScoreStalk,
    /// The pulse of a fight.
    ScoreFight,
    /// A boss's or a sub-boss's weight, over the fight.
    ScoreBoss,
    /// The Town's.
    ScoreTown,
}

/// The rate the beds are kept at: they are dark enough to need no more,
/// and long enough for the saving to matter.
pub const LOOP_RATE: u32 = RATE / 2;

impl LoopId {
    pub const ALL: [LoopId; 12] = [
        LoopId::Air,
        LoopId::Draught,
        LoopId::Drone,
        LoopId::Torch,
        LoopId::Portal,
        LoopId::TownAir,
        LoopId::Crickets,
        LoopId::ScoreRest,
        LoopId::ScoreStalk,
        LoopId::ScoreFight,
        LoopId::ScoreBoss,
        LoopId::ScoreTown,
    ];

    /// Its position in [`LoopId::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// A file-friendly name.
    pub fn name(self) -> &'static str {
        match self {
            LoopId::Air => "bed_air",
            LoopId::Draught => "bed_draught",
            LoopId::Drone => "bed_drone",
            LoopId::Torch => "bed_torch",
            LoopId::Portal => "bed_portal",
            LoopId::TownAir => "bed_town_air",
            LoopId::Crickets => "bed_crickets",
            LoopId::ScoreRest => "score_rest",
            LoopId::ScoreStalk => "score_stalk",
            LoopId::ScoreFight => "score_fight",
            LoopId::ScoreBoss => "score_boss",
            LoopId::ScoreTown => "score_town",
        }
    }

    /// How many variants are rendered. The wide beds have one for each
    /// ear; a torch and a portal have one for each that can be heard at
    /// once.
    pub fn variants(self) -> usize {
        match self {
            LoopId::Torch => 4,
            _ => 2,
        }
    }

    /// Seconds variant `variant` takes to go round. No two variants of a
    /// bed are the same length, so together they take minutes to come back
    /// to where they started.
    pub fn seconds(self, variant: usize) -> f32 {
        let lengths: &[f32] = match self {
            LoopId::Air => &[13.0, 17.0],
            LoopId::Draught => &[23.0, 29.0],
            LoopId::Drone => &[16.0, 20.0],
            LoopId::Torch => &[7.0, 8.0, 9.0, 10.0],
            LoopId::Portal => &[12.0, 15.0],
            LoopId::TownAir => &[19.0, 23.0],
            LoopId::Crickets => &[11.0, 14.0],
            // The fight's two are whole bars, so that they keep time.
            LoopId::ScoreRest => &[38.4, 48.0],
            LoopId::ScoreStalk => &[28.8, 33.6],
            LoopId::ScoreFight => &[19.2, 24.0],
            LoopId::ScoreBoss => &[24.0, 28.8],
            LoopId::ScoreTown => &[38.4, 48.0],
        };
        lengths[variant % lengths.len()]
    }

    fn seed(self, variant: usize) -> u64 {
        (self.index() as u64 + 0x100).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (variant as u64 + 1)
    }

    /// Renders variant `variant` at [`LOOP_RATE`]: its end runs on into
    /// its start without a seam, and it peaks at 0.9.
    pub fn render(self, variant: usize) -> Vec<f32> {
        let d = &mut Dice::new(self.seed(variant));
        let seconds = self.seconds(variant);
        let mut full = match self {
            LoopId::Air => air(d, seconds),
            LoopId::Draught => draught(d, seconds),
            LoopId::Drone => drone(d, seconds),
            LoopId::Torch => torch(d, seconds),
            LoopId::Portal => super::town::portal_hum(d, seconds),
            LoopId::TownAir => super::town::town_air(d, seconds),
            LoopId::Crickets => super::town::crickets(d, seconds),
            LoopId::ScoreRest => super::score::rest(d, seconds, variant),
            LoopId::ScoreStalk => super::score::stalk(d, seconds, variant),
            LoopId::ScoreFight => super::score::fight(d, seconds, variant),
            LoopId::ScoreBoss => super::score::boss(d, seconds, variant),
            LoopId::ScoreTown => super::score::town(d, seconds, variant),
        };
        full.truncate(full.len() & !1);
        // Halve the rate: everything above the new top is cut away first,
        // by a filter run round the join so the join stays clean.
        let cut = lowpass4_round(&full, 0.4 * LOOP_RATE as f32);
        let mut out: Vec<f32> = cut.iter().step_by(2).copied().collect();
        let mean = out.iter().sum::<f32>() / out.len().max(1) as f32;
        for x in &mut out {
            *x -= mean;
        }
        normalize(&mut out, 0.9);
        out
    }
}

/// Seconds of noise thrown away before a bed's first sample, so its
/// filters have settled.
const LEAD: f32 = 0.5;

/// Seconds of a bed's end folded back into its start.
const OVERLAP: f32 = 1.5;

/// Noise for a bed `seconds` long, made by `make` from as many samples as
/// it is given: long enough to settle and to fold round.
pub(super) fn stock(seconds: f32, make: impl FnOnce(usize) -> Vec<f32>) -> Vec<f32> {
    let lead = samples(LEAD);
    let mut xs = make(lead + samples(seconds) + samples(OVERLAP));
    xs.drain(..lead);
    xs
}

/// Makes `xs` go round: its last [`OVERLAP`] seconds are faded out over
/// its first, which fade in, at equal power (the two are noise, and do not
/// know each other). What is left is that much shorter and runs from its
/// last sample into its first as smoothly as anywhere else.
pub(super) fn round(xs: &[f32]) -> Vec<f32> {
    let m = samples(OVERLAP).min(xs.len() / 2);
    let n = xs.len() - m;
    let mut out = xs[..n].to_vec();
    for i in 0..m {
        let u = (i as f32 + 0.5) / m as f32;
        let (rise, fall) = ((FRAC_PI_2 * u).sin(), (FRAC_PI_2 * u).cos());
        out[i] = out[i] * rise + xs[n + i] * fall;
    }
    out
}

/// A steep low-pass run round a loop: the filter is warmed on the loop's
/// end before it starts, so the join comes out as smooth as it went in.
pub(super) fn lowpass4_round(xs: &[f32], freq: f32) -> Vec<f32> {
    let warm = samples(0.05).min(xs.len());
    let mut lapped = xs[xs.len() - warm..].to_vec();
    lapped.extend_from_slice(xs);
    lowpass4(&lapped, freq).split_off(warm)
}

/// Slow movement for `n` samples: a wander between `lo` and `hi`, changing
/// every `step` seconds or so.
pub(super) fn drift(d: &mut Dice, n: usize, step: f32, lo: f32, hi: f32) -> Vec<f32> {
    let mut w = wander(d, n as f32 / SR + 0.01, step);
    w.truncate(n);
    for x in &mut w {
        *x = lo + (hi - lo) * (0.5 + 0.5 * *x);
    }
    w
}

/// `a` and `b`, sample by sample.
pub(super) fn times(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(x, y)| x * y).collect()
}

/// The layers of a bed, each at its own level against the first: summed,
/// then made to go round.
pub(super) fn bed(layers: &[(Vec<f32>, f32)]) -> Vec<f32> {
    let n = layers.iter().map(|(l, _)| l.len()).min().unwrap_or(0);
    let mut sum = vec![0.0; n];
    for (layer, gain) in layers {
        let rms = (layer.iter().map(|x| x * x).sum::<f32>() / n.max(1) as f32).sqrt();
        if rms < 1e-9 {
            continue;
        }
        for (o, x) in sum.iter_mut().zip(layer) {
            *o += x * gain / rms;
        }
    }
    round(&sum)
}

/// The air of a place deep underground: the weight of it as a slow rumble,
/// the body of the room above that, and a faint breath of moving air on
/// top, each drifting on its own.
fn air(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let rumble = stock(seconds, |n| {
        times(
            &band4(&brown(d, n), 32.0, 130.0),
            &drift(d, n, 2.3, 0.55, 1.0),
        )
    });
    let body = stock(seconds, |n| {
        times(
            &band4(&pink(d, n), 130.0, 520.0),
            &drift(d, n, 1.7, 0.5, 1.0),
        )
    });
    let breath = stock(seconds, |n| {
        times(
            &band4(&pink(d, n), 520.0, 2000.0),
            &drift(d, n, 1.3, 0.35, 1.0),
        )
    });
    bed(&[(rumble, 1.0), (body, 0.55), (breath, 0.14)])
}

/// A draught finding its way through the passages: air over an opening,
/// a hollow note that slides about as it blows harder and softer, with a
/// second, fainter one above it. It comes in gusts and dies away between
/// them.
fn draught(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let low = d.range(210.0, 260.0);
    let voice = |d: &mut Dice, n: usize, centre: f32, q: f32| -> Vec<f32> {
        let slide = drift(d, n, 1.9, -0.45, 0.45);
        let raw = pink(d, n);
        let at = |t: f32| slide[((t * SR) as usize).min(n - 1)];
        sweep(&raw, Shape::BandPass, |t| centre * 2f32.powf(at(t)), |_| q)
    };
    let gusts = |d: &mut Dice, n: usize| -> Vec<f32> {
        drift(d, n, 3.1, -0.35, 1.0)
            .into_iter()
            .map(|g| g.max(0.0).powf(1.6))
            .collect()
    };
    let hollow = stock(seconds, |n| {
        let v = voice(d, n, low, 7.0);
        times(&v, &gusts(d, n))
    });
    let over = stock(seconds, |n| {
        let above = low * d.range(1.45, 1.6);
        let v = voice(d, n, above, 9.0);
        times(&v, &gusts(d, n))
    });
    let wash = stock(seconds, |n| {
        times(&band4(&pink(d, n), 150.0, 900.0), &gusts(d, n))
    });
    let mixed = bed(&[(hollow, 1.0), (over, 0.35), (wash, 0.3)]);
    lowpass4_round(&mixed, 1800.0)
}

/// How a great mass of stone rings, if it rings at all: not in tune with
/// itself. The lowest note and what stands over it.
const STONE: [(f32, f32); 5] = [
    (1.0, 1.0),
    (1.498, 0.5),
    (2.06, 0.36),
    (2.77, 0.2),
    (3.61, 0.09),
];

/// A deep drone: a few low notes, out of tune with each other, each of
/// them two a hair apart so it swells and sinks over many seconds. Every
/// note turns a whole number of times in the loop, so it joins itself
/// exactly; a little rumble under it keeps it from sounding like a
/// machine.
fn drone(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let n = samples(seconds);
    // Clear of the hum of the mains (50 and 60 Hz) and what stands over it.
    let base = d.range(42.5, 44.5);
    let mut out = vec![0.0f32; n];
    for &(ratio, amp) in &STONE {
        // The nearest pitch that goes round exactly, and its twin one,
        // two or three turns on.
        let turns = (base * ratio * seconds).round();
        let apart = d.int(1, 3) as f32;
        for (turns, amp) in [(turns, amp), (turns + apart, amp * d.range(0.6, 0.9))] {
            let phase = d.range(0.0, TAU);
            let w = TAU * turns / n as f32;
            for (i, o) in out.iter_mut().enumerate() {
                *o += amp * (w * i as f32 + phase).sin();
            }
        }
    }
    let rumble = stock(seconds, |n| {
        times(
            &band4(&brown(d, n), 35.0, 110.0),
            &drift(d, n, 2.9, 0.4, 1.0),
        )
    });
    let rumble = round(&rumble);
    let level = |xs: &[f32]| (xs.iter().map(|x| x * x).sum::<f32>() / xs.len() as f32).sqrt();
    let k = 0.35 * level(&out) / level(&rumble).max(1e-9);
    for (o, r) in out.iter_mut().zip(&rumble) {
        *o += k * r;
    }
    out
}

/// A torch burning on the wall: the flame's low flutter, uneven and never
/// still, a breath of air through it, and now and then pitch cracking in
/// the heat, soft and dull.
fn torch(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let flutter = |d: &mut Dice, n: usize| -> Vec<f32> {
        times(&drift(d, n, 0.045, 0.2, 1.0), &drift(d, n, 0.6, 0.55, 1.0))
    };
    let flame = stock(seconds, |n| {
        times(&band4(&brown(d, n), 70.0, 450.0), &flutter(d, n))
    });
    let breath = stock(seconds, |n| {
        let f = flutter(d, n);
        times(&band4(&pink(d, n), 450.0, 1700.0), &times(&f, &f))
    });
    let mut out = bed(&[(flame, 1.0), (breath, 0.3)]);
    // The cracks go on after, each wrapped round the join if it falls
    // across it.
    let n = out.len();
    let loud = peak(&out);
    let mut at = d.range(0.05, 0.4);
    while at < seconds {
        let width = d.range(0.0006, 0.0018);
        let f = d.range(700.0, 2200.0);
        let crack = dull_knock(d, f, &[1.0, 1.7], 0.012, width, 3200.0);
        // Mostly small, now and then one that stands out.
        let size = d.range(0.0, 1.0).powi(3);
        let gain = loud * (0.12 + 0.5 * size) / peak(&crack).max(1e-9);
        let start = samples(at);
        for (i, x) in crack.iter().enumerate() {
            out[(start + i) % n] += x * gain;
        }
        at += d.range(0.08, 0.7);
    }
    lowpass4_round(&out, 3200.0)
}

// ----- water -----------------------------------------------------------------------------

/// One drop into a shallow pool: the tiny slap of it landing, then the
/// bubble it leaves ringing as it closes, its pitch running upward.
fn plink(d: &mut Dice, f: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let slap = rub(d, 0.012, 600.0, 2600.0, |t| ad(t, 0.0008, 0.003));
    l.add(&slap, 0.0, d.range(0.1, 0.2));
    let rise = d.range(1.5, 2.1);
    let tau = d.range(0.022, 0.04);
    let bubble = glide(tau * 7.0, f, f * rise, d.range(0.02, 0.035), |t| {
        ad(t, 0.0015, tau)
    });
    l.add(&bubble, d.range(0.004, 0.009), 1.0);
    l.buf
}

pub(super) fn drip(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.range(520.0, 880.0);
    l.add(&plink(d, f), 0.0, 1.0);
    // Often a second, smaller drop thrown up by the first.
    if d.chance(0.6) {
        let (at, gain) = (d.range(0.05, 0.11), d.range(0.2, 0.45));
        let f = f * d.range(1.2, 1.6);
        l.add(&plink(d, f), at, gain);
    }
    // The pool's surface closing over it.
    let lap = rub(d, 0.16, 250.0, 1100.0, |t| bump(t, 0.0, 0.03, 0.16));
    l.add(&lap, 0.005, 0.05);
    lowpass4(&l.buf, 3800.0)
}

// ----- stone and iron, far off -------------------------------------------------------------

/// Stone settling somewhere far off: the rumble of a great weight easing
/// itself, lurching once or twice, and grit and small stones running down
/// after it.
pub(super) fn settle(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let seconds = d.range(2.2, 2.9);
    let crest = d.range(0.3, 0.6);
    let lurch = wander(d, seconds, 0.22);
    let raw = band4(&brown(d, samples(seconds)), 30.0, 260.0);
    let rumble: Vec<f32> = raw
        .iter()
        .enumerate()
        .map(|(i, x)| x * bump(time(i), 0.0, crest, seconds) * (0.65 + 0.35 * lurch[i]))
        .collect();
    l.add(&rumble, 0.0, 1.0);
    l.add(&low_thump(d, 70.0, 38.0, 0.12), crest * 0.8, 0.5);
    // What it shook loose.
    let grit = rub(d, seconds * 0.7, 300.0, 1400.0, |t| {
        bump(t, 0.0, 0.25, seconds * 0.7)
    });
    l.add(&grit, crest, 0.14);
    let mut at = crest + d.range(0.1, 0.3);
    for k in 0..d.int(3, 6) {
        let f = d.range(420.0, 1100.0);
        let stone = dull_knock(d, f, &[1.0, 1.62, 2.7], 0.05, 0.002, 1500.0);
        l.add(&stone, at, d.range(0.2, 0.4) * 0.8f32.powi(k as i32));
        at += d.range(0.08, 0.32);
    }
    lowpass4(&l.buf, 1300.0)
}

/// A length of chain shifting on its hook: a few links knocking against
/// each other and the wall, dull and unhurried, and the drag of it.
pub(super) fn chain(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let links = d.int(4, 8);
    let mut at = 0.02;
    let mut ends = at;
    for k in 0..links {
        let f = d.range(850.0, 1700.0);
        let t60 = d.range(0.07, 0.16);
        let partials: Vec<Partial> = PLATE
            .iter()
            .take(6)
            .map(|&r| {
                (
                    f * r * d.vary(1.0, 0.02),
                    t60 * r.powf(-0.9) * d.vary(1.0, 0.2),
                    r.powf(-1.1) * d.range(0.5, 1.0),
                )
            })
            .collect();
        let link = modal(&tap(d, 0.0012, 3000.0), &partials, t60 * 1.3 + 0.02);
        // It swings out, and settles.
        let swing = (std::f32::consts::PI * (k as f32 + 0.5) / links as f32).sin();
        l.add(&link, at, d.range(0.35, 0.7) * (0.4 + 0.6 * swing));
        ends = at + t60;
        at += d.range(0.05, 0.24);
    }
    let drag = rub(d, ends, 350.0, 1500.0, |t| bump(t, 0.0, 0.4 * ends, ends));
    l.add(&drag, 0.0, 0.07);
    lowpass4(&l.buf, 3400.0)
}

/// A moan from far down a shaft: air over an opening, sliding up and
/// sagging away again. It may only be the wind.
pub(super) fn moan(d: &mut Dice) -> Vec<f32> {
    let seconds = d.range(2.6, 3.5);
    let base = d.range(190.0, 250.0);
    let (up, down) = (d.range(1.12, 1.3), d.range(0.82, 0.94));
    let crest = seconds * d.range(0.35, 0.5);
    let line = move |t: f32| {
        if t < crest {
            base * (1.0 + (up - 1.0) * (t / crest).powf(0.7))
        } else {
            let u = (t - crest) / (seconds - crest);
            base * (up + (down - up) * u * u)
        }
    };
    let n = samples(seconds);
    let waver = wander(d, seconds, 0.3);
    let at = |t: f32| 1.0 + 0.012 * waver[((t * SR) as usize).min(n - 1)];
    let raw = pink(d, n);
    let hollow = sweep(&raw, Shape::BandPass, |t| line(t) * at(t), |_| 16.0);
    let over = sweep(
        &pink(d, n),
        Shape::BandPass,
        |t| line(t) * 1.52 * at(t),
        |_| 12.0,
    );
    let swell = wander(d, seconds, 0.18);
    let env = |i: usize| bump(time(i), 0.0, crest, seconds) * (0.8 + 0.2 * swell[i]);
    let mut l = Layers::new();
    let shaped =
        |xs: &[f32]| -> Vec<f32> { xs.iter().enumerate().map(|(i, x)| x * env(i)).collect() };
    l.add(&shaped(&hollow), 0.0, 1.0);
    l.add(&shaped(&over), 0.0, 0.25);
    let wash = rub(d, seconds, 150.0, 700.0, |t| bump(t, 0.0, crest, seconds));
    l.add(&wash, 0.0, 0.12);
    lowpass4(&l.buf, 1600.0)
}

/// Something small running along the foot of a wall: quick claws on
/// stone in a burst or two, and the brush of it going.
pub(super) fn skitter(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.01;
    for _ in 0..d.int(1, 2) {
        let rate = d.range(22.0, 34.0);
        for _ in 0..d.int(5, 9) {
            let f = d.range(1500.0, 2800.0);
            let claw = dull_knock(d, f, &[1.0, 1.9], 0.012, 0.0006, 3600.0);
            l.add(&claw, at, d.range(0.35, 1.0));
            at += d.range(0.75, 1.3) / rate;
        }
        at += d.range(0.06, 0.16);
    }
    let brush = rub(d, at, 500.0, 2200.0, |t| bump(t, 0.0, 0.35 * at, at));
    l.add(&brush, 0.0, 0.12);
    lowpass4(&l.buf, 3800.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use super::*;
    use crate::sound::analysis;

    /// The largest step between neighbours anywhere in `xs`, and the step
    /// from its last sample round to its first.
    fn steps(xs: &[f32]) -> (f32, f32) {
        let inside = xs
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        (inside, (xs[0] - xs[xs.len() - 1]).abs())
    }

    #[test]
    fn every_bed_goes_round_without_a_seam() {
        for &id in &LoopId::ALL {
            for v in 0..id.variants() {
                let xs = id.render(v);
                let at = format!("{}_{}", id.name(), v + 1);
                assert!(xs.iter().all(|x| x.is_finite()), "{at}");
                let want = (id.seconds(v) * LOOP_RATE as f32) as usize;
                assert!(xs.len().abs_diff(want) <= 1, "{at}: {} samples", xs.len());
                let (inside, join) = steps(&xs);
                assert!(join <= inside, "{at}: joins with {join}, inside {inside}");
                // And no bump of level there: the half second either side
                // of the join is about as loud as the bed is anywhere.
                let half = LOOP_RATE as usize / 2;
                let mut across = xs[xs.len() - half..].to_vec();
                across.extend_from_slice(&xs[..half]);
                let (there, all) = (analysis::rms_db(&across), analysis::rms_db(&xs));
                assert!(
                    (there - all).abs() < 6.0,
                    "{at}: {there} dB at the join, {all}"
                );
                let peak = peak(&xs);
                assert!((0.89..=0.91).contains(&peak), "{at}: peak {peak}");
                let dc = xs.iter().sum::<f32>() / xs.len() as f32;
                assert!(dc.abs() < 1e-3, "{at}: DC {dc}");
            }
        }
    }

    /// What a bed measures, as [`analysis::measure`] would at the render
    /// rate: every other sample is put back first.
    fn measured(id: LoopId, v: usize) -> analysis::Stats {
        let xs = id.render(v);
        let mut full = Vec::with_capacity(xs.len() * 2);
        for (i, &x) in xs.iter().enumerate() {
            full.push(x);
            full.push(0.5 * (x + xs[(i + 1) % xs.len()]));
        }
        // Ten seconds say as much as the whole, and cost far less.
        full.truncate(10 * RATE as usize);
        analysis::measure(&full)
    }

    #[test]
    fn the_beds_are_dark_and_keep_to_their_own_ground() {
        let air = measured(LoopId::Air, 0);
        let draught = measured(LoopId::Draught, 0);
        let drone = measured(LoopId::Drone, 0);
        let torch = measured(LoopId::Torch, 0);
        // Nothing hisses.
        for (name, s) in [
            ("air", air),
            ("draught", draught),
            ("drone", drone),
            ("torch", torch),
        ] {
            assert!(s.high < 0.02, "{name}: above 2 kHz {}", s.high);
        }
        // The air and the drone are weight; the draught is a note above
        // them; the torch sits between.
        assert!(air.low > 0.7 && air.centroid < 250.0, "{air:?}");
        assert!(drone.low > 0.95 && drone.centroid < 120.0, "{drone:?}");
        assert!(
            draught.mid > 0.5 && draught.centroid > air.centroid * 1.5,
            "{draught:?}"
        );
        assert!(
            torch.centroid > drone.centroid && torch.centroid < 700.0,
            "{torch:?}"
        );
    }

    #[test]
    fn beds_are_the_same_every_time_and_each_ear_gets_its_own() {
        for &id in &LoopId::ALL {
            assert_eq!(id.render(0), id.render(0), "{id:?}");
            for a in 0..id.variants() {
                for b in a + 1..id.variants() {
                    assert_ne!(id.seconds(a), id.seconds(b), "{id:?} {a} {b}");
                }
            }
        }
    }

    #[test]
    fn the_small_sounds_of_the_place_are_small_and_dark() {
        // A drip is a short, clear note; nothing else here is bright.
        let drip = mean(SoundId::Drip);
        assert!(drip.seconds < 0.5, "{drip:?}");
        assert!(drip.mid > 0.7 && drip.centroid > 500.0, "{drip:?}");
        for id in [SoundId::Settle, SoundId::Moan] {
            let m = mean(id);
            assert!(m.high < 0.01, "{id:?}: above 2 kHz {}", m.high);
        }
        // Stone settling is nearly all rumble; the moan is a note.
        let settle = mean(SoundId::Settle);
        assert!(settle.low > 0.7 && settle.centroid < 300.0, "{settle:?}");
        let moan = mean(SoundId::Moan);
        assert!(moan.mid > 0.6 && moan.seconds > 2.0, "{moan:?}");
        for id in [SoundId::Chain, SoundId::Skitter] {
            let m = mean(id);
            assert!(m.high < 0.6 && m.centroid < 2600.0, "{id:?}: {m:?}");
            assert!(m.seconds < 2.2, "{id:?}: {m:?}");
        }
    }
}
