//! The dungeon's creatures noticing, drawing back to strike, gathering
//! themselves to charge, charging and dying, and the player's own body
//! taking a blow and falling.
//!
//! The ghoul, the bloat, the imp, the brute, the lord, the gaoler and the
//! player have voices: a glottal pulse train with an unsteady pitch,
//! through the formants of a throat.
//! The skeleton has none: it is dry bone knocking. Bodies hit the floor as
//! weight and soft noise, armour as a few dull plate modes. The spider has
//! no voice either: it is its shell and its feet that are heard. Nothing here
//! lasts past about 7 kHz: only the instant a bone, a shell or a body is
//! struck goes higher.

use std::f32::consts::{PI, TAU};

use super::materials::*;
use crate::sound::dsp::*;

// ----- voices ------------------------------------------------------------------------

/// A throat: what a voice is shaped by.
#[derive(Debug, Clone, Copy)]
pub(super) struct Throat {
    /// The tract's formants: centre and bandwidth in Hz, and how loud.
    pub(super) formants: [(f32, f32, f32); 4],
    /// Share of each period the folds stand open: low is pressed and
    /// harsh, high is slack and breathy.
    pub(super) open: f32,
    /// Breath riding on the voice, 0..1.
    pub(super) breath: f32,
    /// Roughness: a subharmonic and an uneven growl, 0..1.
    pub(super) rough: f32,
    /// How unsteady the pitch is, as a fraction.
    pub(super) jitter: f32,
    /// The band kept, in Hz: everything outside is cut steeply.
    pub(super) band: (f32, f32),
}

/// A rat's: a small, tight, narrow throat, all squeak.
pub(super) fn rat_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(1250.0, 0.06), 220.0, 1.0),
            (d.vary(2500.0, 0.06), 320.0, 0.8),
            (d.vary(3900.0, 0.05), 450.0, 0.35),
            (d.vary(5000.0, 0.05), 600.0, 0.12),
        ],
        open: d.range(0.5, 0.6),
        breath: d.range(0.1, 0.18),
        rough: d.range(0.1, 0.25),
        jitter: 0.02,
        band: (450.0, 5400.0),
    }
}

/// A rotting throat: a dry, cracked moan.
pub(super) fn ghoul_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(620.0, 0.06), 90.0, 1.0),
            (d.vary(1080.0, 0.06), 120.0, 0.9),
            (d.vary(2450.0, 0.05), 180.0, 0.8),
            (d.vary(3300.0, 0.05), 260.0, 0.55),
        ],
        open: d.range(0.42, 0.52),
        breath: d.range(0.3, 0.42),
        rough: d.range(0.45, 0.6),
        jitter: 0.02,
        band: (150.0, 4800.0),
    }
}

/// A throat full of fluid under a bellyful of gas: low, slack and dull.
pub(super) fn bloat_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(400.0, 0.06), 90.0, 1.0),
            (d.vary(760.0, 0.06), 130.0, 0.75),
            (d.vary(1750.0, 0.05), 220.0, 0.3),
            (d.vary(2500.0, 0.05), 320.0, 0.14),
        ],
        open: d.range(0.5, 0.6),
        breath: d.range(0.25, 0.35),
        rough: d.range(0.5, 0.65),
        jitter: 0.03,
        band: (70.0, 3200.0),
    }
}

/// A small, dry, scorched throat: high, and cracked right across.
pub(super) fn imp_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(950.0, 0.05), 140.0, 1.0),
            (d.vary(2000.0, 0.05), 210.0, 0.9),
            (d.vary(3150.0, 0.05), 300.0, 0.6),
            (d.vary(4200.0, 0.05), 420.0, 0.28),
        ],
        open: d.range(0.4, 0.48),
        breath: d.range(0.14, 0.22),
        rough: d.range(0.32, 0.45),
        jitter: 0.018,
        band: (260.0, 5200.0),
    }
}

/// A huge chest: a deep growl. Its pitch holds nearly still, for it is
/// shaken enough as it is: what wanders as well is a wind, and no voice.
pub(super) fn brute_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(500.0, 0.06), 110.0, 1.0),
            (d.vary(880.0, 0.06), 130.0, 0.7),
            (d.vary(2050.0, 0.05), 220.0, 0.32),
            (d.vary(2850.0, 0.05), 320.0, 0.16),
        ],
        open: d.range(0.45, 0.55),
        breath: d.range(0.2, 0.3),
        rough: d.range(0.65, 0.8),
        jitter: 0.012,
        band: (70.0, 3800.0),
    }
}

/// The lord's throat, lower and slacker, more breath than voice.
pub(super) fn lord_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(430.0, 0.05), 100.0, 1.0),
            (d.vary(900.0, 0.05), 160.0, 0.7),
            (d.vary(1900.0, 0.05), 200.0, 0.4),
            (d.vary(2600.0, 0.05), 300.0, 0.2),
        ],
        open: d.range(0.55, 0.65),
        breath: d.range(0.5, 0.6),
        rough: d.range(0.55, 0.7),
        jitter: 0.03,
        band: (60.0, 3200.0),
    }
}

/// The player's own throat: a man's.
fn man_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(600.0, 0.05), 80.0, 1.0),
            (d.vary(1150.0, 0.05), 110.0, 0.7),
            (d.vary(2500.0, 0.04), 170.0, 0.55),
            (d.vary(3400.0, 0.04), 250.0, 0.35),
        ],
        open: d.range(0.45, 0.55),
        breath: d.range(0.35, 0.45),
        rough: d.range(0.15, 0.25),
        jitter: 0.012,
        band: (110.0, 5000.0),
    }
}

/// `throat` drawn tight, as pain does it: the folds pressed together, so
/// that less breath gets by them, and the top of the voice let out. A cry
/// cuts through where a moan does not.
pub(super) fn tight(throat: Throat) -> Throat {
    let [a, b, c, d] = throat.formants;
    Throat {
        formants: [
            a,
            (b.0, b.1, 1.2 * b.2),
            (c.0, c.1, 1.9 * c.2),
            (d.0, d.1, 2.2 * d.2),
        ],
        open: 0.85 * throat.open,
        breath: 0.6 * throat.breath,
        ..throat
    }
}

/// `throat` drawn tight and cracked right through, for what is chittered or
/// snickered: no two pulses of it alike, and nothing in it narrow enough to
/// ring. A catch of a smooth voice, cut short, is only a bubble.
fn cracked(throat: Throat) -> Throat {
    let throat = tight(throat);
    Throat {
        formants: throat.formants.map(|(f, bw, a)| (f, 1.8 * bw, a)),
        rough: 0.75,
        jitter: 0.06,
        ..throat
    }
}

/// A point on a voice's line: at `at` seconds it is at `hz`, `loud`
/// (0..1), `voiced` (0 is all breath, 1 all voice) and `mouth` (scales the
/// two lowest formants: below 1 closing, above 1 opening wide).
#[derive(Debug, Clone, Copy)]
pub(super) struct Key {
    at: f32,
    hz: f32,
    loud: f32,
    voiced: f32,
    mouth: f32,
}

pub(super) fn key(at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32) -> Key {
    Key {
        at,
        hz,
        loud,
        voiced,
        mouth,
    }
}

impl Key {
    /// The same moment with its pitch `k` times as high: for a second voice
    /// going along with the first.
    pub(super) fn raised(self, k: f32) -> Key {
        Key {
            hz: self.hz * k,
            ..self
        }
    }
}

/// Where a line is at `t`: its keys eased between.
fn along(keys: &[Key], t: f32) -> Key {
    let first = keys[0];
    if t <= first.at {
        return first;
    }
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t < b.at {
            let x = (t - a.at) / (b.at - a.at).max(1e-6);
            let e = 0.5 - 0.5 * (PI * x).cos();
            let mix = |p: f32, q: f32| p + (q - p) * e;
            return key(
                t,
                mix(a.hz, b.hz),
                mix(a.loud, b.loud),
                mix(a.voiced, b.voiced),
                mix(a.mouth, b.mouth),
            );
        }
    }
    keys[keys.len() - 1]
}

/// The air let through the folds over one period, at `phase` (0..1): a
/// smooth opening, a quicker close, then shut (Rosenberg's pulse). The
/// sharp close is what makes a voice bright; its slope falls away fast
/// enough above the voice that nothing aliases.
fn glottal(phase: f32, open: f32) -> f32 {
    let rise = open * 0.65;
    if phase < rise {
        0.5 - 0.5 * (PI * phase / rise).cos()
    } else if phase < open {
        (0.5 * PI * (phase - rise) / (open - rise)).cos()
    } else {
        0.0
    }
}

/// A voice following `keys` through `throat`: a pulse train with jitter,
/// shimmer and, as it roughens, every other period shorter and weaker (the
/// subharmonic of a growl), with breath noise gated by the folds, all run
/// through the formants side by side. The line's loudness shapes the
/// source, so the formants ring out on their own.
pub(super) fn voice(d: &mut Dice, throat: &Throat, keys: &[Key]) -> Vec<f32> {
    let seconds = keys[keys.len() - 1].at;
    let n = samples(seconds);
    let drift = wander(d, seconds, 0.07);
    let growl = wander(d, seconds, 0.022);
    let air = pink(d, n);
    let mut tract: [Biquad; 4] = Default::default();
    let mut phase = 0.0f32;
    let (mut stretch, mut amp, mut odd, mut last) = (1.0f32, 1.0f32, false, 0.0f32);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let k = along(keys, time(i));
        if i % 32 == 0 {
            for (j, f) in tract.iter_mut().enumerate() {
                let (hz, bw, _) = throat.formants[j];
                let hz = if j < 2 { hz * k.mouth } else { hz };
                f.set(Shape::BandPass, hz, hz / bw);
            }
        }
        let hz = k.hz.max(25.0) * (1.0 + throat.jitter * drift[i]) * stretch;
        phase += hz / SR;
        if phase >= 1.0 {
            phase -= 1.0;
            odd = !odd;
            let sub = 0.06 * throat.rough * if odd { 1.0 } else { -1.0 };
            stretch = 1.0 + throat.jitter * d.range(-1.0, 1.0) + sub;
            let shimmer = 1.0 + (0.08 + 0.25 * throat.rough) * d.range(-1.0, 1.0);
            amp = shimmer * if odd { 1.0 - 0.45 * throat.rough } else { 1.0 };
        }
        let flow = glottal(phase, throat.open) * amp;
        // The flow's slope is what radiates from the mouth.
        let pulse = (flow - last) * SR / (4.0 * hz);
        last = flow;
        let rasp = 1.0 + 0.5 * throat.rough * growl[i];
        let breath = throat.breath * k.voiced + (1.0 - k.voiced);
        let gate = 1.0 - 0.7 * k.voiced * (1.0 - flow.min(1.0));
        let x = (pulse * k.voiced * rasp + AIR * air[i] * breath * gate) * k.loud;
        // Neighbouring formants alternate in sign so they add between
        // their peaks rather than cancel.
        let y = tract
            .iter_mut()
            .zip(throat.formants)
            .enumerate()
            .map(|(j, (f, (_, _, gain)))| {
                let sign = if j % 2 == 0 { 1.0 } else { -1.0 };
                sign * gain * f.tick(x)
            })
            .sum();
        out.push(y);
    }
    band4(&out, throat.band.0, throat.band.1)
}

/// The bottom of a great chest: what sounds under a voice too big for one
/// throat.
fn under_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(95.0, 0.05), 50.0, 1.0),
            (d.vary(190.0, 0.05), 80.0, 0.9),
            (d.vary(420.0, 0.05), 140.0, 0.4),
            (d.vary(850.0, 0.05), 260.0, 0.12),
        ],
        open: 0.5,
        breath: 0.25,
        rough: 0.6,
        jitter: 0.03,
        band: (42.0, 1100.0),
    }
}

/// A voice too big for one throat: `keys` out of `throat`, again a hair off
/// it so that the two grate on each other, and `down` times as low out of
/// the bottom of the chest, `under` as loud. Over it lies a tear, and the
/// whole flutters by `fury` (0..1) where it is loud, some fifty times a
/// second: too fast to be a wobble and too slow to be a note. That flutter
/// is what an ear takes for a threat, and the depth under it for size.
pub(super) fn great(
    d: &mut Dice,
    throat: &Throat,
    keys: &[Key],
    (down, under): (f32, f32),
    fury: f32,
) -> Vec<f32> {
    let raised = |k: f32| keys.iter().map(|x| x.raised(k)).collect::<Vec<Key>>();
    let mut l = Layers::new();
    l.add(&voice(d, throat, keys), 0.0, 1.0);
    l.add(&voice(d, throat, &raised(1.06)), 0.0, 0.45);
    let top = peak(&l.buf);
    let chest = under_throat(d);
    let low = voice(d, &chest, &raised(down));
    l.add(&low, 0.0, under);
    let n = l.buf.len();
    let seconds = time(n);
    let mut tear = band4(&pink(d, n), 1100.0, 3400.0);
    normalize(&mut tear, top);
    let pace = wander(d, seconds, 0.05);
    let (mut phase, mut catch) = (0.0f32, 1.0f32);
    for (i, x) in l.buf.iter_mut().enumerate() {
        phase += 52.0 * (1.0 + 0.35 * pace[i]) / SR;
        if phase >= 1.0 {
            phase -= 1.0;
            catch = d.range(0.65, 1.0);
        }
        let loud = along(keys, time(i)).loud;
        // Each catch opens at once and closes slowly.
        let flutter = catch * (phase / 0.15).min(1.0) * (1.0 - phase).powf(0.8);
        *x = *x * (1.0 - 0.75 * fury * loud * (1.0 - flutter))
            + 0.4 * fury * tear[i] * loud * loud * flutter;
    }
    l.buf
}

/// How strong breath noise is against the voice's pulses.
const AIR: f32 = 4.0;

/// The inside of a closed helm: a short echo fed back on itself, which
/// colours a voice like a pot held to the mouth.
pub(super) fn helm(xs: &[f32], ms: f32, feedback: f32) -> Vec<f32> {
    let delay = samples(ms * 0.001).max(1);
    let mut out = xs.to_vec();
    for i in delay..out.len() {
        out[i] = xs[i] + feedback * out[i - delay];
    }
    out
}

// ----- bodies and bones ----------------------------------------------------------------

/// A dry bone's modes, as ratios and how loud: a free bar's, and between
/// them those of its knuckles and its flaws. The bar's note alone is a cork,
/// however short it is cut.
const BONE: [(f32, f32); 7] = [
    (1.0, 1.0),
    (1.38, 0.7),
    (1.87, 0.55),
    (2.756, 0.5),
    (3.7, 0.25),
    (5.404, 0.2),
    (8.933, 0.12),
];

/// Dry bone knocking on bone or stone: its modes kept under 6 kHz, struck
/// softly enough not to fizz, gone in tens of milliseconds.
pub(super) fn tick(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = BONE
        .iter()
        .filter(|&&(r, _)| freq * r < 6000.0)
        .map(|&(r, a)| {
            (
                freq * r * d.vary(1.0, 0.04),
                t60 * r.powf(-0.4) * d.vary(1.0, 0.2),
                a * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = strike(d, 0.0008, 5000.0);
    let mut out = modal(&hit, &partials, t60 * 1.4 + 0.01);
    // The dry rasp of the contact itself, a couple of milliseconds long.
    let raw: Vec<f32> = pink(d, samples(0.012))
        .iter()
        .enumerate()
        .map(|(i, x)| x * ad(time(i), 0.0003, 0.0025))
        .collect();
    let mut rasp = band4(&raw, 0.7 * freq, 6000.0);
    normalize(&mut rasp, 0.25 * peak(&out));
    for (o, r) in out.iter_mut().zip(rasp) {
        *o += r;
    }
    out
}

/// Armour plate knocked dull: only its lowest modes, short, struck by
/// something soft (a knee, a body), nothing above `top` Hz. No detuned
/// pairs, so it never beats or wobbles.
pub(super) fn clank(d: &mut Dice, freq: f32, t60: f32, top: f32) -> Vec<f32> {
    let partials: Vec<Partial> = PLATE
        .iter()
        .filter(|&&r| freq * r < 0.9 * top)
        .map(|&r| {
            (
                freq * r * d.vary(1.0, 0.02),
                t60 * r.powf(-0.8) * d.vary(1.0, 0.2),
                r.powf(-0.9) * d.range(0.5, 1.0),
            )
        })
        .collect();
    let hit = strike(d, 0.003, top);
    lowpass4(&modal(&hit, &partials, t60 * 1.2 + 0.03), top)
}

/// A body's weight meeting stone: a dark shove between `f1` and `f0` Hz
/// under a dull burst of soft noise, the give of flesh, fur or cloth.
/// `soft` is how high that burst reaches, in Hz, and `give` how loud it is
/// against the weight.
pub(super) fn slump(d: &mut Dice, f0: f32, f1: f32, tau: f32, soft: f32, give: f32) -> Vec<f32> {
    let (f0, f1) = (d.vary(f0, 0.06), d.vary(f1, 0.05));
    let mut low = heft(d, f1, f0, tau);
    normalize(&mut low, 1.0);
    let raw = pink(d, low.len());
    let burst: Vec<f32> = raw
        .iter()
        .enumerate()
        .map(|(i, x)| x * ad(time(i), 0.002, tau * 0.4))
        .collect();
    let mut burst = band4(&burst, 70.0, soft);
    normalize(&mut burst, give);
    for (x, g) in low.iter_mut().zip(burst) {
        *x += g;
    }
    low
}

/// A blow landing on a body through leather: a short, muffled slap.
pub(super) fn thwack(d: &mut Dice, top: f32) -> Vec<f32> {
    let raw: Vec<f32> = pink(d, samples(0.06))
        .iter()
        .enumerate()
        .map(|(i, x)| x * ad(time(i), 0.001, 0.012))
        .collect();
    band4(&raw, 150.0, top)
}

/// Pink noise in a fixed band under `env(t)`: fur, cloth or an arm moving.
pub(super) fn rustle(
    d: &mut Dice,
    seconds: f32,
    lo: f32,
    hi: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let mut out = band4(&pink(d, samples(seconds)), lo, hi);
    shape(&mut out, env);
    out
}

/// Gas coming up through thick fluid: `rate(u)` bubbles a second, `u` of
/// the way through `seconds`, each a short wet churn that climbs about
/// `hz(u)` as it breaks. A clean note climbing so is a drop of water, and
/// what this comes up through is not.
pub(super) fn bubbles(
    d: &mut Dice,
    seconds: f32,
    rate: impl Fn(f32) -> f32,
    hz: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    while at < seconds {
        let u = at / seconds;
        let f = hz(u) * d.range(0.75, 1.35);
        let tau = d.range(0.010, 0.022);
        let (up, raw) = (d.range(0.3, 0.7), brown(d, samples(tau * 6.0)));
        let mut churn = sweep(
            &raw,
            Shape::BandPass,
            |t| f * (1.0 + up * (1.0 - (-t / (1.5 * tau)).exp())),
            |_| 3.5,
        );
        shape(&mut churn, |t| ad(t, 0.003, tau));
        l.add(&churn, at, d.range(0.4, 1.0));
        at += d.range(0.5, 1.5) / rate(u).max(1.0);
    }
    l.buf
}

/// The finished mix with its top cut away steeply.
pub(super) fn darken(l: &Layers, top: f32) -> Vec<f32> {
    lowpass4(&l.buf, top)
}

/// The finished mix driven thick, with its top cut away steeply.
pub(super) fn thick(mut l: Layers, amount: f32, top: f32) -> Vec<f32> {
    drive(&mut l.buf, amount);
    darken(&l, top)
}

/// A body going down for good on bare stone: its weight, the hollow of the
/// trunk knocking on the flags, the slap of what covers it, and the grit it
/// lands on. Driven thick, for this is what a kill pays with. `soft` is how
/// high the slap reaches, in Hz: flesh is dull, and shell and iron are not.
pub(super) fn body_fall(d: &mut Dice, f0: f32, tau: f32, soft: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, f0, 0.46 * f0, tau, soft, 1.1), 0.0, 1.0);
    let trunk = d.vary(2.3 * f0, 0.1);
    l.add(&knock(d, trunk, 1.6 * tau, 0.004, 1500.0), 0.0, 0.8);
    l.add(&snap(d, 0.005, 250.0, 2.0 * soft), 0.0, 0.6);
    let grit = grains(d, 0.26, 100.0, (900.0, 3600.0), 0.003, |t| {
        (1.0 - t / 0.26).powi(2)
    });
    l.add(&grit, 0.015, 0.2);
    drive(&mut l.buf, 1.5);
    l.buf
}

// ----- enemies noticing the player -----------------------------------------------------

pub(super) fn notice_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The skull turning: a hollow knock.
    let f = d.vary(320.0, 0.1);
    l.add(&knock(d, f, 0.08, 0.002, 2600.0), 0.0, 0.6);
    // The jaw chattering.
    let rate = d.vary(16.0, 0.15);
    let clacks = d.int(6, 9);
    let base = d.vary(900.0, 0.15);
    for k in 0..clacks {
        let u = k as f32 / (clacks - 1) as f32;
        let at = 0.02 + k as f32 / rate * d.vary(1.0, 0.08);
        let f = base * d.vary(1.0, 0.08);
        let click = tick(d, f, 0.035);
        let loud = 0.4 + 0.6 * (PI * u).sin();
        l.add(&click, at, loud);
        // Teeth, where the jaw shuts.
        l.add(&snap(d, 0.0014, 2200.0, 7500.0), at, 0.35 * loud);
    }
    // Bones shifting about it.
    for _ in 0..d.int(4, 7) {
        let f = d.range(1300.0, 2600.0);
        let at = d.range(0.1, 0.5);
        let click = tick(d, f, 0.025);
        l.add(&click, at, d.range(0.15, 0.35));
    }
    thick(l, 2.2, 7000.0)
}

/// Two or three short squeaks, each flicking up, the last the longest.
pub(super) fn notice_rat(d: &mut Dice) -> Vec<f32> {
    let throat = rat_throat(d);
    let base = d.vary(820.0, 0.08);
    let mut l = Layers::new();
    let mut at = 0.0;
    let n = d.int(2, 3);
    for k in 0..n {
        let last = k + 1 == n;
        let long = if last {
            d.vary(0.17, 0.1)
        } else {
            d.vary(0.08, 0.15)
        };
        let hz = base * d.vary(1.0, 0.06);
        let keys = [
            key(0.0, hz * 0.8, 0.0, 0.8, 0.9),
            key(0.25 * long, hz, 1.0, 1.0, 1.0),
            key(0.6 * long, hz * 1.25, 0.9, 1.0, 1.1),
            key(long, hz * 1.05, 0.0, 0.8, 0.95),
        ];
        l.add(&voice(d, &throat, &keys), at, if last { 1.0 } else { 0.7 });
        at += long + d.range(0.02, 0.045);
    }
    thick(l, 1.4, 6000.0)
}

pub(super) fn notice_ghoul(d: &mut Dice) -> Vec<f32> {
    let throat = ghoul_throat(d);
    let p = d.vary(1.0, 0.08);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    // A breath caught, then a moan that swells and sags.
    let keys = [
        k(0.0, 100.0, 0.0, 0.0, 0.9),
        k(0.07, 104.0, 0.35, 0.2, 0.9),
        k(0.14, 116.0, 0.8, 0.9, 1.0),
        k(0.38, 128.0, 1.0, 1.0, 1.1),
        k(0.6, 118.0, 0.85, 0.95, 1.0),
        k(0.8, 98.0, 0.35, 0.7, 0.9),
        k(0.93, 88.0, 0.0, 0.5, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    thick(l, 2.0, 6000.0)
}

pub(super) fn notice_bloat(d: &mut Dice) -> Vec<f32> {
    let throat = bloat_throat(d);
    let p = d.vary(1.0, 0.08);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    // Gas forced up and out as a long slack moan.
    let keys = [
        k(0.0, 70.0, 0.0, 0.6, 0.8),
        k(0.1, 82.0, 0.8, 0.95, 0.9),
        k(0.35, 92.0, 1.0, 1.0, 1.15),
        k(0.7, 80.0, 0.8, 0.95, 1.0),
        k(1.05, 62.0, 0.0, 0.6, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&bubbles(d, 0.8, |_| 13.0, |u| 330.0 - 90.0 * u), 0.1, 0.28);
    thick(l, 1.8, 5000.0)
}

/// The brute seeing the player: a growl kept behind its teeth, long enough
/// to be sure it is meant, and then the jaws open and it roars.
pub(super) fn notice_brute(d: &mut Dice) -> Vec<f32> {
    let throat = brute_throat(d);
    let p = d.vary(1.0, 0.07);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 54.0, 0.0, 0.4, 0.8),
        k(0.15, 56.0, 0.4, 0.9, 0.8),
        k(0.45, 60.0, 0.5, 0.95, 0.85),
        k(0.72, 92.0, 1.0, 1.0, 1.25),
        k(1.2, 96.0, 1.0, 1.0, 1.3),
        k(1.5, 68.0, 0.6, 0.95, 1.05),
        k(1.8, 52.0, 0.0, 0.6, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.5, 0.6), 0.65), 0.05, 1.0);
    // Its plate shifting as it turns.
    let f = d.vary(210.0, 0.08);
    l.add(&clank(d, f, 0.35, 2200.0), 0.0, 0.3);
    thick(l, 2.0, 4500.0)
}

/// The Lord turning to face whoever has come in: a long breath drawn in the
/// helm, a moment of nothing, then a voice out of the bottom of the iron
/// that opens into a roar, is held there, and is let sink.
pub(super) fn notice_lord(d: &mut Dice) -> Vec<f32> {
    let throat = lord_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 44.0, 0.0, 0.0, 0.9),
        k(0.4, 44.0, 0.3, 0.0, 0.95),
        k(0.62, 44.0, 0.05, 0.1, 0.9),
        k(0.95, 48.0, 0.6, 1.0, 0.9),
        k(1.3, 62.0, 1.0, 1.0, 1.3),
        k(1.95, 60.0, 1.0, 1.0, 1.35),
        k(2.5, 47.0, 0.6, 0.9, 1.05),
        k(3.05, 36.0, 0.0, 0.5, 0.85),
    ];
    let roar = great(d, &throat, &keys, (0.75, 0.4), 0.85);
    let inside = helm(&roar, d.range(1.1, 1.5), 0.45);
    let mut l = Layers::new();
    l.add(&inside, 0.1, 1.0);
    // The iron of it moving: a heavy step and the plate on it.
    l.add(&slump(d, 75.0, 40.0, 0.1, 600.0, 0.8), 0.0, 0.3);
    let f = d.vary(150.0, 0.05);
    l.add(&clank(d, f, 0.7, 2200.0), 0.0, 0.45);
    thick(l, 2.2, 4500.0)
}

// ----- enemies drawing back to strike --------------------------------------------------

pub(super) fn tell_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The arm drawn back through the air.
    let arm = rustle(d, 0.45, 350.0, 1600.0, |t| bump(t, 0.03, 0.36, 0.45));
    l.add(&arm, 0.0, 0.2);
    // The joints clicking as they turn, quicker and harder toward the end.
    let base = d.vary(1000.0, 0.12);
    let n = d.int(4, 6);
    for k in 0..n {
        let u = (k as f32 + d.range(0.0, 0.4)) / n as f32;
        let at = 0.04 + 0.32 * u.sqrt();
        let f = base * d.vary(1.0, 0.1);
        let click = tick(d, f, 0.03);
        l.add(&click, at, 0.25 + 0.28 * u);
    }
    // The shoulder locking.
    let snap = d.range(0.36, 0.39);
    for k in 0..2 {
        let f = base * d.vary(1.3, 0.06);
        let click = tick(d, f, 0.03);
        l.add(&click, snap + k as f32 * d.range(0.012, 0.02), 0.85);
    }
    thick(l, 1.3, 6000.0)
}

/// A thin chitter climbing to the bite, over inside a rat's short windup: a
/// ragged little voice cut up by its own teeth. Smooth, each catch of it
/// would be a bubble.
pub(super) fn tell_rat(d: &mut Dice) -> Vec<f32> {
    let throat = cracked(rat_throat(d));
    let base = d.vary(460.0, 0.08);
    let mut l = Layers::new();
    let n = d.int(4, 5);
    for k in 0..n {
        let u = k as f32 / (n - 1) as f32;
        let hz = base * (1.0 + 0.35 * u) * d.vary(1.0, 0.04);
        let keys = [
            key(0.0, hz * 0.9, 0.0, 0.7, 0.95),
            key(0.012, hz, 1.0, 1.0, 1.05),
            key(0.042, hz * 0.92, 0.0, 0.8, 0.95),
        ];
        let (at, loud) = (0.042 * k as f32, 0.45 + 0.55 * u);
        l.add(&voice(d, &throat, &keys), at, loud);
        let f = d.range(2300.0, 3000.0);
        l.add(&tick(d, f, 0.014), at, 0.8 * loud);
    }
    thick(l, 1.8, 5500.0)
}

pub(super) fn tell_ghoul(d: &mut Dice) -> Vec<f32> {
    let throat = ghoul_throat(d);
    let p = d.vary(1.0, 0.08);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    // A breath snatched in, then a snarl rising to the lunge.
    let keys = [
        k(0.0, 98.0, 0.0, 0.0, 1.0),
        k(0.06, 100.0, 0.25, 0.1, 1.0),
        k(0.13, 108.0, 0.45, 0.7, 1.1),
        k(0.25, 138.0, 1.0, 1.0, 1.2),
        k(0.3, 132.0, 0.0, 0.9, 1.15),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    darken(&l, 6000.0)
}

pub(super) fn tell_bloat(d: &mut Dice) -> Vec<f32> {
    let throat = bloat_throat(d);
    let p = d.vary(1.0, 0.08);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    // A heave: a gurgle, then a grunt squeezed out as the fists go up.
    let keys = [
        k(0.0, 72.0, 0.0, 0.5, 0.8),
        k(0.08, 76.0, 0.4, 0.8, 0.85),
        k(0.24, 100.0, 1.0, 1.0, 1.15),
        k(0.38, 96.0, 0.6, 0.95, 1.1),
        k(0.48, 84.0, 0.0, 0.8, 0.95),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&bubbles(d, 0.2, |_| 20.0, |u| 280.0 + 120.0 * u), 0.0, 0.3);
    darken(&l, 5000.0)
}

/// The brute's club going up: a breath hauled in, then a snarl forced out
/// through the strain of it, at its worst as the blow comes.
pub(super) fn tell_heavy(d: &mut Dice) -> Vec<f32> {
    let throat = brute_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 60.0, 0.0, 0.0, 0.9),
        k(0.14, 60.0, 0.35, 0.0, 0.9),
        k(0.24, 62.0, 0.35, 0.7, 0.9),
        k(0.48, 72.0, 0.8, 1.0, 1.0),
        k(0.7, 86.0, 1.0, 1.0, 1.2),
        k(0.77, 84.0, 0.0, 0.9, 1.1),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.5, 0.55), 0.6), 0.0, 1.0);
    // Fur and straps drawn tight.
    let draw = chafe(d, 0.74, 170.0, &HIDE, |t| bump(t, 0.1, 0.62, 0.74));
    l.add(&draw, 0.0, 0.25);
    // The plate settling on the shoulder as the arm comes up.
    let f = d.vary(260.0, 0.08);
    let at = d.range(0.5, 0.58);
    l.add(&clank(d, f, 0.2, 2400.0), at, 0.2);
    thick(l, 1.9, 4500.0)
}

/// The Lord's greatsword going up: a boot planted, then a snarl shut in the
/// helm that swells to the blow, and steel scraping up off the stone.
pub(super) fn tell_lord(d: &mut Dice) -> Vec<f32> {
    let throat = lord_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 46.0, 0.0, 0.3, 0.9),
        k(0.15, 48.0, 0.3, 0.9, 0.9),
        k(0.45, 56.0, 0.7, 1.0, 1.05),
        k(0.64, 66.0, 1.0, 1.0, 1.3),
        k(0.72, 64.0, 0.0, 0.9, 1.2),
    ];
    let snarl = great(d, &throat, &keys, (0.75, 0.35), 0.75);
    let mut l = Layers::new();
    l.add(&helm(&snarl, d.range(1.1, 1.5), 0.45), 0.0, 1.0);
    // The blade dragged up off the stone and over it.
    let steel = [(620.0, 7.0), (1150.0, 9.0), (1900.0, 10.0), (3100.0, 10.0)];
    let blade = chafe(d, 0.6, 320.0, &steel, |t| bump(t, 0.05, 0.5, 0.6));
    l.add(&blade, 0.06, 0.8);
    // A boot set down first, with all that iron on it.
    l.add(&slump(d, 82.0, 42.0, 0.05, 600.0, 0.8), 0.0, 0.75);
    let f = d.vary(190.0, 0.08);
    l.add(&clank(d, f, 0.25, 2400.0), d.range(0.3, 0.38), 0.3);
    thick(l, 1.6, 4500.0)
}

// ----- enemies closing the distance ----------------------------------------------------
//
// The brace is the warning a player looking elsewhere gets that something
// is about to rush them from across the room: each kind's is its own,
// longer, higher or harsher than its tell before a blow, and it is played
// louder (see `tier` in the sound module).

/// A ghoul gathering itself to pounce: a hiss through bared teeth that
/// rises into a shriek, at its height as it springs. Far higher than its
/// snarl before a blow, the mouth wide.
pub(super) fn brace_ghoul(d: &mut Dice) -> Vec<f32> {
    let throat = ghoul_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 120.0, 0.0, 0.0, 1.2),
        k(0.1, 124.0, 0.55, 0.0, 1.25),
        k(0.22, 150.0, 0.65, 0.45, 1.3),
        k(0.34, 228.0, 1.0, 1.0, 1.45),
        k(0.5, 238.0, 0.95, 1.0, 1.45),
        k(0.58, 230.0, 0.0, 0.7, 1.4),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    // Spittle and air through the teeth under the hiss, gone as the voice
    // takes over.
    let teeth = rustle(d, 0.34, 1800.0, 4600.0, |t| bump(t, 0.0, 0.12, 0.34));
    l.add(&teeth, 0.0, 0.12);
    darken(&l, 6000.0)
}

/// The sub-boss gathering itself to charge: a roar out of the bottom of its
/// chest, the mouth thrown wide, rising and held; its plate shifting as it
/// rears and a heel dragged back twice over the stone as it paws.
pub(super) fn brace_brute(d: &mut Dice) -> Vec<f32> {
    let mut throat = brute_throat(d);
    throat.rough = d.range(0.58, 0.68);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 62.0, 0.0, 0.3, 1.0),
        k(0.1, 72.0, 0.7, 0.9, 1.2),
        k(0.32, 98.0, 1.0, 1.0, 1.45),
        k(0.78, 106.0, 1.0, 1.0, 1.55),
        k(0.9, 92.0, 0.6, 0.95, 1.35),
        k(1.0, 76.0, 0.0, 0.7, 1.1),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.5, 0.6), 0.6), 0.0, 1.0);
    let f = d.vary(220.0, 0.08);
    l.add(&clank(d, f, 0.3, 2200.0), 0.02, 0.15);
    for at in [d.range(0.4, 0.46), d.range(0.7, 0.76)] {
        let scrape = chafe(d, 0.16, 260.0, &HIDE, |t| ad(t, 0.01, 0.05));
        l.add(&scrape, at, 0.3);
        l.add(&slump(d, 120.0, 60.0, 0.03, 900.0, 0.7), at, 0.15);
    }
    thick(l, 2.0, 4800.0)
}

/// The boss gathering itself to lunge: a breath hauled in inside its helm
/// that turns to a growl, and over it the greatsword's steel scraping back along the stone as it
/// is drawn low, ringing as it stops.
pub(super) fn brace_lord(d: &mut Dice) -> Vec<f32> {
    let throat = lord_throat(d);
    let keys = [
        key(0.0, 44.0, 0.0, 0.0, 0.9),
        key(0.25, 44.0, 0.9, 0.0, 0.95),
        key(0.42, 44.0, 0.0, 0.0, 0.9),
    ];
    let mut l = Layers::new();
    let breath = helm(&voice(d, &throat, &keys), d.range(1.1, 1.5), 0.45);
    l.add(&breath, 0.0, 0.6);
    // The growl under the steel, climbing with it.
    let keys = [
        key(0.0, 48.0, 0.0, 0.6, 0.9),
        key(0.2, 52.0, 0.5, 1.0, 1.0),
        key(0.5, 70.0, 1.0, 1.0, 1.35),
        key(0.62, 66.0, 0.0, 0.9, 1.2),
    ];
    let growl = great(d, &throat, &keys, (0.75, 0.4), 0.8);
    l.add(&helm(&growl, d.range(1.1, 1.5), 0.45), 0.0, 0.8);
    // Steel dragged: noise through a blade's modes, swelling as it is
    // drawn and stopping short.
    let (start, stop) = (d.range(0.06, 0.1), d.range(0.44, 0.5));
    let mut drag = band4(&pink(d, samples(stop + 0.01)), 700.0, 5000.0);
    let grain = wander(d, stop + 0.01, 0.008);
    for (i, x) in drag.iter_mut().enumerate() {
        *x *= bump(time(i), start, stop * 0.8, stop) * (0.6 + 0.4 * grain[i]);
    }
    let base = d.vary(540.0, 0.06);
    let blade: Vec<Partial> = PLATE
        .iter()
        .take(10)
        .map(|&r| {
            (
                base * r * d.vary(1.0, 0.02),
                0.3 * r.powf(-0.5),
                r.powf(-0.6) * d.range(0.6, 1.0),
            )
        })
        .collect();
    let mut scrape = modal(&drag, &blade, stop + 0.4);
    normalize(&mut scrape, 1.0);
    l.add(&scrape, 0.0, 1.0);
    let mut grit = drag.clone();
    normalize(&mut grit, 1.0);
    l.add(&grit, 0.0, 0.25);
    let f = d.vary(base * 1.5, 0.05);
    l.add(&clank(d, f, 0.5, 4500.0), stop - 0.01, 0.35);
    darken(&l, 5000.0)
}

/// Something setting off on a charge: the air it shoves aside swelling
/// and falling away, and a quick drum of feet on stone under it, closer
/// together as it gathers speed.
pub(super) fn rush(d: &mut Dice) -> Vec<f32> {
    let seconds = d.range(0.6, 0.7);
    let crest = d.range(0.25, 0.32);
    let speed = move |t: f32| bump(t, 0.0, crest, seconds);
    let raw = pink(d, samples(seconds));
    let top = d.vary(700.0, 0.1);
    let swept = sweep(&raw, Shape::BandPass, |t| 180.0 + top * speed(t), |_| 1.2);
    let mut air = lowpass4(&swept, 1800.0);
    shape(&mut air, speed);
    let mut l = Layers::new();
    l.add(&air, 0.0, 1.0);
    let mut bulk = band4(&pink(d, samples(seconds)), 35.0, 220.0);
    shape(&mut bulk, |t| speed(t).powi(2));
    l.add(&bulk, 0.0, 0.5);
    let (mut at, mut gap) = (0.0, d.range(0.15, 0.18));
    for k in 0..d.int(4, 5) {
        let fall = slump(d, 120.0, 55.0, 0.03, 1000.0, 0.7);
        l.add(&fall, at, 0.55 + 0.1 * k as f32);
        at += gap;
        gap *= d.range(0.75, 0.85);
    }
    darken(&l, 4000.0)
}

/// A charge stopped by a wall: the whole weight of a body slammed into
/// stone, its plate jarring, and grit and small stones shaken down after.
pub(super) fn crash(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 90.0, 36.0, 0.14, 1000.0, 1.0), 0.0, 1.0);
    l.add(&thwack(d, 1500.0), 0.0, 0.45);
    let f = d.vary(200.0, 0.08);
    l.add(&clank(d, f, 0.3, 2000.0), 0.004, 0.3);
    let grit = grains(d, 0.8, 130.0, (400.0, 1800.0), 0.005, |t| {
        bump(t, 0.02, 0.12, 0.8)
    });
    l.add(&grit, 0.0, 0.2);
    let mut at = d.range(0.1, 0.2);
    for k in 0..d.int(3, 5) {
        let f = d.range(420.0, 1000.0);
        l.add(
            &knock(d, f, 0.04, 0.002, 1500.0),
            at,
            0.22 * 0.8f32.powi(k as i32),
        );
        at += d.range(0.07, 0.2);
    }
    darken(&l, 4500.0)
}

/// A spring aside from a shot: claws scrabbling for a hold on the stone,
/// the scuff of the body thrown over, and its weight coming down.
pub(super) fn scrabble(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    let rate = d.range(26.0, 34.0);
    for _ in 0..d.int(4, 6) {
        let f = d.range(1300.0, 2400.0);
        let claw = tick(d, f, 0.02);
        l.add(&claw, at, d.range(0.4, 0.9));
        at += d.range(0.7, 1.3) / rate;
    }
    let scuff = chafe(d, 0.2, 300.0, &HIDE, |t| bump(t, 0.0, 0.05, 0.2));
    l.add(&scuff, 0.0, 0.35);
    let land = d.range(0.11, 0.15);
    l.add(&slump(d, 140.0, 70.0, 0.03, 1200.0, 0.8), land, 0.3);
    thick(l, 1.5, 5000.0)
}

// ----- enemies dying -------------------------------------------------------------------

pub(super) fn death_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The spine going, and the skull knocked loose with it.
    for at in [0.004, d.range(0.016, 0.028)] {
        l.add(&snap(d, 0.002, 1800.0, 7500.0), at, 0.45);
        let f = d.range(620.0, 900.0);
        l.add(&tick(d, f, 0.05), at, 0.7);
    }
    let f = d.vary(280.0, 0.1);
    l.add(&knock(d, f, 0.1, 0.002, 2600.0), 0.03, 0.7);
    // The frame coming apart: dense at first, thinning as it settles.
    for _ in 0..d.int(32, 42) {
        let u: f32 = d.range(0.0, 1.0);
        let at = 0.03 + 0.95 * u.powf(1.8);
        let f = d.range(700.0, 3200.0);
        let t60 = d.range(0.02, 0.05);
        let click = tick(d, f, t60);
        let gain = d.range(0.25, 0.75) * (1.0 - 0.55 * at);
        l.add(&click, at, 1.3 * gain);
        l.add(&snap(d, 0.0012, 2000.0, 7000.0), at, 0.3 * gain);
    }
    // Long bones landing on the stone among them.
    for _ in 0..d.int(4, 6) {
        let u: f32 = d.range(0.0, 1.0);
        let at = 0.05 + 0.8 * u.powf(1.4);
        let f = d.range(150.0, 320.0);
        l.add(&knock(d, f, 0.05, 0.003, 1500.0), at, d.range(0.25, 0.45));
    }
    // The pelvis and the ribcage hitting the floor.
    let at = d.range(0.28, 0.38);
    let f = d.vary(190.0, 0.1);
    l.add(&knock(d, f, 0.1, 0.004, 1800.0), at, 0.5);
    l.add(&body_fall(d, 118.0, 0.03, 1800.0), at, 0.5);
    let f = d.vary(240.0, 0.1);
    l.add(
        &knock(d, f, 0.08, 0.004, 1800.0),
        at + d.range(0.1, 0.2),
        0.3,
    );
    // The skull, last down: it bounces, quicker and quicker, and lies still.
    let (f, mut bounce, mut gap) = (d.vary(520.0, 0.1), at + d.range(0.16, 0.24), 0.17);
    let mut gain = 0.6;
    while gap > 0.03 {
        l.add(&knock(d, f, 0.06, 0.0015, 3200.0), bounce, gain);
        bounce += gap;
        gap *= d.range(0.62, 0.72);
        gain *= 0.72;
    }
    // The last small bones settling.
    for _ in 0..d.int(3, 5) {
        let f = d.range(1400.0, 2800.0);
        let at = d.range(0.95, 1.25);
        let click = tick(d, f, 0.02);
        l.add(&click, at, d.range(0.08, 0.16));
    }
    thick(l, 1.8, 7000.0)
}

/// A squeal thrown up and falling away, and a small body hitting the stone.
pub(super) fn death_rat(d: &mut Dice) -> Vec<f32> {
    let throat = tight(rat_throat(d));
    let hz = d.vary(900.0, 0.08);
    let keys = [
        key(0.0, hz * 0.8, 0.0, 0.9, 1.0),
        key(0.03, hz * 1.15, 1.0, 1.0, 1.15),
        key(0.12, hz * 1.05, 0.8, 1.0, 1.05),
        key(0.24, hz * 0.7, 0.35, 0.8, 0.9),
        key(0.32, hz * 0.5, 0.0, 0.5, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 0.9);
    let fall = d.range(0.2, 0.26);
    l.add(&body_fall(d, 185.0, 0.022, 1500.0), fall, 0.7);
    // Its feet, a moment after the rest of it has stopped.
    let kick = patter(d, 0.12, |_| 30.0, 1900.0, |u| 1.0 - 0.6 * u);
    l.add(&kick, fall + 0.07, 0.16);
    thick(l, 1.5, 6000.0)
}

pub(super) fn death_ghoul(d: &mut Dice) -> Vec<f32> {
    let throat = tight(ghoul_throat(d));
    let p = d.vary(1.0, 0.08);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    // A cry thrown up, sinking and running out of breath.
    let keys = [
        k(0.0, 130.0, 0.0, 0.8, 1.1),
        k(0.03, 154.0, 1.0, 1.0, 1.3),
        k(0.2, 148.0, 0.95, 1.0, 1.25),
        k(0.5, 92.0, 0.5, 0.8, 0.9),
        k(0.75, 70.0, 0.2, 0.5, 0.8),
        k(0.95, 58.0, 0.0, 0.3, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 0.85);
    // The body going down, then a limb after it.
    let fall = d.range(0.42, 0.52);
    l.add(&body_fall(d, 108.0, 0.06, 1500.0), fall, 0.6);
    let limb = fall + d.range(0.13, 0.22);
    l.add(&body_fall(d, 150.0, 0.03, 1700.0), limb, 0.35);
    thick(l, 1.4, 6000.0)
}

/// How long a slain bloat's gurgle climbs before it breaks off: with the
/// moment every death waits after its blow, just as it bursts.
const SWELLING: f32 = 0.6;

pub(super) fn swell_bloat(d: &mut Dice) -> Vec<f32> {
    // Drawn tight, it sounds clearer than at rest.
    let throat = Throat {
        rough: 0.3,
        jitter: 0.015,
        ..bloat_throat(d)
    };
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    // A groan driven up out of it by the gas, faster and faster.
    let keys = [
        k(0.0, 78.0, 0.0, 0.8, 0.8),
        k(0.05, 84.0, 0.4, 1.0, 0.9),
        k(0.25, 100.0, 0.55, 1.0, 1.0),
        k(0.44, 140.0, 0.95, 1.0, 1.2),
        k(SWELLING - 0.02, 156.0, 1.0, 1.0, 1.35),
        k(SWELLING, 158.0, 0.0, 1.0, 1.35),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    // Bubbles crowding up under it.
    let up = bubbles(
        d,
        SWELLING - 0.06,
        |u| 14.0 + 34.0 * u,
        |u| 260.0 + 520.0 * u * u,
    );
    l.add(&up, 0.0, 0.25);
    // Skin creaking as it is drawn tight.
    let tight = chafe(d, SWELLING, 95.0, &HIDE, |t| {
        (t / SWELLING).powi(2) * bump(t, 0.0, 0.55, SWELLING)
    });
    l.add(&tight, 0.0, 0.3);
    darken(&l, 5000.0)
}

pub(super) fn burst_bloat(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The clap of it going, and the thump under that.
    l.add(&slump(d, 150.0, 42.0, 0.1, 2600.0, 1.0), 0.0, 1.0);
    let raw: Vec<f32> = pink(d, samples(0.2))
        .iter()
        .enumerate()
        .map(|(i, x)| x * ad(time(i), 0.001, 0.028))
        .collect();
    let mut clap = band4(&raw, 250.0, 4200.0);
    normalize(&mut clap, 0.9);
    l.add(&clap, 0.0, 0.8);
    // The gas rushing out.
    let gas = rustle(d, 0.5, 200.0, 1500.0, |t| ad(t, 0.02, 0.12));
    l.add(&gas, 0.01, 0.5);
    // What was in it slapping down all round.
    for _ in 0..d.int(6, 9) {
        let at = d.range(0.16, 0.6);
        let (f, tau) = (d.range(140.0, 260.0), d.range(0.012, 0.03));
        let gob = slump(d, f, f * 0.5, tau, 1800.0, 1.4);
        l.add(&gob, at, d.range(0.12, 0.3) * (1.2 - at));
    }
    l.add(&bubbles(d, 0.35, |u| 22.0 - 12.0 * u, |_| 300.0), 0.2, 0.12);
    darken(&l, 5500.0)
}

/// The brute brought down: one last roar that runs out of breath, all that
/// weight and iron on the floor, and a rattle left going in its chest.
pub(super) fn death_brute(d: &mut Dice) -> Vec<f32> {
    let throat = brute_throat(d);
    let p = d.vary(1.0, 0.07);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 72.0, 0.0, 0.8, 1.1),
        k(0.05, 96.0, 1.0, 1.0, 1.4),
        k(0.3, 92.0, 1.0, 1.0, 1.35),
        k(0.55, 64.0, 0.75, 0.95, 1.05),
        k(0.8, 50.0, 0.45, 0.8, 0.9),
        k(1.05, 40.0, 0.0, 0.5, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.5, 0.6), 0.65), 0.0, 0.95);
    // All that weight hitting the floor, the plate under it.
    let fall = d.range(0.45, 0.55);
    l.add(&body_fall(d, 82.0, 0.1, 1300.0), fall, 0.95);
    let f = d.vary(200.0, 0.08);
    l.add(&clank(d, f, 0.35, 3200.0), fall + 0.005, 0.6);
    // It settles: the plate knocks once more, an arm drops.
    let f = d.vary(260.0, 0.1);
    l.add(&clank(d, f, 0.2, 2000.0), fall + d.range(0.12, 0.2), 0.15);
    l.add(
        &slump(d, 110.0, 55.0, 0.05, 900.0, 0.9),
        fall + d.range(0.25, 0.35),
        0.3,
    );
    // The last of the growl, too slow by now to be a note.
    let out = [
        key(0.0, 40.0, 0.0, 0.5, 0.85),
        key(0.2, 38.0, 0.6, 0.6, 0.9),
        key(0.6, 31.0, 0.4, 0.5, 0.85),
        key(1.1, 25.0, 0.0, 0.2, 0.8),
    ];
    l.add(&voice(d, &throat, &out), fall + 0.4, 0.3);
    thick(l, 1.8, 4500.0)
}

pub(super) fn death_lord(d: &mut Dice) -> Vec<f32> {
    let throat = lord_throat(d);
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    // A last roar in the helm, sinking.
    let keys = [
        k(0.0, 56.0, 0.0, 0.8, 1.1),
        k(0.08, 66.0, 1.0, 1.0, 1.35),
        k(0.45, 60.0, 0.95, 1.0, 1.25),
        k(0.85, 44.0, 0.6, 0.85, 1.0),
        k(1.35, 34.0, 0.0, 0.3, 0.85),
    ];
    let ring = d.range(1.1, 1.5);
    let mut l = Layers::new();
    let roar = great(d, &throat, &keys, (0.75, 0.4), 0.7);
    l.add(&helm(&roar, ring, 0.45), 0.0, 1.0);
    // The knees giving.
    let knees = d.range(0.5, 0.65);
    l.add(&slump(d, 90.0, 40.0, 0.1, 700.0, 0.8), knees, 0.6);
    let f = d.vary(170.0, 0.06);
    l.add(&clank(d, f, 0.45, 1900.0), knees + 0.005, 0.4);
    // The whole weight of iron coming down.
    let body = knees + d.range(0.35, 0.45);
    l.add(&body_fall(d, 76.0, 0.11, 1200.0), body, 1.0);
    let f = d.vary(130.0, 0.06);
    l.add(&clank(d, f, 0.6, 3000.0), body + 0.005, 0.7);
    let f = d.vary(310.0, 0.08);
    l.add(&clank(d, f, 0.3, 4000.0), body + 0.02, 0.35);
    // The helm knocking twice on the stone and lying still.
    let f = d.vary(380.0, 0.08);
    let at = body + d.range(0.28, 0.4);
    l.add(&clank(d, f, 0.25, 2500.0), at, 0.16);
    let f = f * d.vary(1.0, 0.03);
    l.add(&clank(d, f, 0.2, 2500.0), at + d.range(0.12, 0.18), 0.08);
    // What breath was left, going out inside it.
    let out = [
        key(0.0, 36.0, 0.0, 0.05, 0.85),
        key(0.3, 36.0, 0.35, 0.05, 0.85),
        key(1.1, 32.0, 0.0, 0.0, 0.8),
    ];
    l.add(&helm(&voice(d, &throat, &out), ring, 0.45), body + 0.2, 0.2);
    thick(l, 1.2, 4800.0)
}

// ----- the player ----------------------------------------------------------------------

pub(super) fn player_hurt(d: &mut Dice) -> Vec<f32> {
    let throat = man_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let mut l = Layers::new();
    // The blow on leather and body.
    l.add(&slump(d, 150.0, 70.0, 0.04, 900.0, 0.8), 0.0, 0.6);
    l.add(&thwack(d, 1800.0), 0.0, 0.4);
    // The wind knocked out: a short grunt.
    let keys = [
        k(0.0, 138.0, 0.0, 0.6, 1.0),
        k(0.025, 145.0, 1.0, 0.9, 1.05),
        k(0.09, 132.0, 0.7, 0.8, 1.0),
        k(0.18, 116.0, 0.2, 0.5, 0.9),
        k(0.24, 108.0, 0.0, 0.3, 0.85),
    ];
    l.add(&voice(d, &throat, &keys), 0.015, 0.7);
    darken(&l, 5500.0)
}

pub(super) fn player_death(d: &mut Dice) -> Vec<f32> {
    let throat = man_throat(d);
    let p = d.vary(1.0, 0.05);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let mut l = Layers::new();
    // The blow that does it.
    l.add(&slump(d, 120.0, 45.0, 0.1, 800.0, 0.8), 0.0, 0.9);
    l.add(&thwack(d, 1500.0), 0.0, 0.45);
    // A groan, falling.
    let keys = [
        k(0.0, 128.0, 0.0, 0.7, 1.0),
        k(0.04, 134.0, 1.0, 1.0, 1.05),
        k(0.3, 118.0, 0.75, 0.9, 1.0),
        k(0.6, 98.0, 0.35, 0.7, 0.9),
        k(0.8, 86.0, 0.0, 0.4, 0.85),
    ];
    l.add(&voice(d, &throat, &keys), 0.02, 0.6);
    // Falling to the floor, gear and all.
    let fall = d.range(0.55, 0.7);
    l.add(&slump(d, 95.0, 40.0, 0.1, 900.0, 0.9), fall, 0.7);
    let gear = chafe(d, 0.2, 340.0, &HIDE, |t| ad(t, 0.004, 0.05));
    l.add(&gear, fall - 0.01, 0.3);
    let f = d.vary(520.0, 0.1);
    l.add(&clank(d, f, 0.12, 3000.0), fall + d.range(0.0, 0.03), 0.12);
    // The last breath going out.
    let out = [
        key(0.0, 90.0, 0.0, 0.05, 0.85),
        key(0.25, 88.0, 0.45, 0.08, 0.85),
        key(1.0, 80.0, 0.0, 0.0, 0.8),
    ];
    l.add(&voice(d, &throat, &out), fall + 0.35, 0.25);
    darken(&l, 5500.0)
}

/// War Cry: the player's own chest thrown open in a bellow. An open-mouthed
/// shout out of a pressed, rough throat, rising hard and held, then broken
/// off, with the weight of the chest under it: big enough to stagger
/// something.
pub(super) fn war_cry(d: &mut Dice) -> Vec<f32> {
    let throat = Throat {
        formants: [
            (d.vary(720.0, 0.05), 110.0, 1.0),
            (d.vary(1180.0, 0.05), 140.0, 0.75),
            (d.vary(2450.0, 0.04), 200.0, 0.45),
            (d.vary(3300.0, 0.04), 280.0, 0.25),
        ],
        open: d.range(0.38, 0.44),
        breath: d.range(0.2, 0.28),
        rough: d.range(0.55, 0.68),
        jitter: 0.02,
        band: (80.0, 4500.0),
    };
    let p = d.vary(1.0, 0.05);
    let s = d.vary(1.0, 0.05);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 96.0, 0.0, 0.5, 0.95),
        k(0.04, 112.0, 0.8, 0.95, 1.15),
        k(0.16, 128.0, 1.0, 1.0, 1.3),
        k(0.5, 124.0, 0.95, 1.0, 1.3),
        k(0.7, 110.0, 0.55, 0.9, 1.15),
        k(0.86, 94.0, 0.0, 0.55, 1.0),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    // The chest under it: low and dark, swelling with the shout.
    let len = 0.86 * s;
    let mut chest = band4(&brown(d, samples(len)), 60.0, 260.0);
    shape(&mut chest, |t| bump(t, 0.0, 0.18 * s, len));
    l.add(&chest, 0.0, 0.3);
    darken(&l, 5000.0)
}

// ----- creatures left alone --------------------------------------------------------------

/// A skeleton standing where it was left: dry bones shifting against each
/// other now and then, a few unhurried knocks and the scrape between them.
pub(super) fn idle_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(950.0, 0.15);
    let mut at = 0.02;
    for _ in 0..d.int(3, 6) {
        let f = base * d.vary(1.0, 0.2);
        let click = tick(d, f, 0.03);
        l.add(&click, at, d.range(0.3, 0.8));
        at += d.range(0.06, 0.26);
    }
    // The ribs settling: one hollow knock, low.
    let f = d.vary(300.0, 0.1);
    l.add(
        &knock(d, f, 0.06, 0.003, 2000.0),
        d.range(0.0, at * 0.6),
        0.3,
    );
    let dry = [(850.0, 6.0), (1450.0, 7.0), (2300.0, 8.0)];
    let scrape = chafe(d, at, 90.0, &dry, |t| bump(t, 0.0, 0.4 * at, at));
    l.add(&scrape, 0.0, 0.2);
    darken(&l, 5000.0)
}

/// A rat with nothing to chase: a run of quick sniffs, the tick of a claw
/// or two, and seldom more than a breath of a squeak.
pub(super) fn idle_rat(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    let nose = d.vary(1500.0, 0.1);
    for _ in 0..d.int(4, 7) {
        let long = d.range(0.045, 0.07);
        let air = rustle(d, long, 700.0, 3200.0, |t| bump(t, 0.0, 0.6 * long, long));
        // Heard through its nose, not as bare air.
        let hz = nose * d.vary(1.0, 0.08);
        let loud = d.range(0.3, 0.6);
        l.add(&filter(&air, Shape::BandPass, hz, 4.0), at, loud);
        l.add(
            &filter(&air, Shape::BandPass, 1.8 * hz, 5.0),
            at,
            0.6 * loud,
        );
        at += long + d.range(0.02, 0.06);
    }
    for _ in 0..d.int(3, 5) {
        let f = d.range(1500.0, 2600.0);
        let click = tick(d, f, 0.012);
        l.add(&click, d.range(0.0, at), d.range(0.25, 0.6));
    }
    let throat = rat_throat(d);
    let hz = d.vary(700.0, 0.08);
    let keys = [
        key(0.0, hz, 0.0, 0.6, 0.95),
        key(0.03, hz * 1.1, 1.0, 0.8, 1.0),
        key(0.08, hz, 0.0, 0.5, 0.95),
    ];
    l.add(&voice(d, &throat, &keys), at, 0.4);
    darken(&l, 5000.0)
}

/// A ghoul with nothing to chase: a wet, ragged breath drawn in, and let
/// out again with a little of its voice caught in it.
pub(super) fn idle_ghoul(d: &mut Dice) -> Vec<f32> {
    let throat = ghoul_throat(d);
    let p = d.vary(1.0, 0.08);
    let s = d.vary(1.0, 0.1);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 92.0, 0.0, 0.0, 0.85),
        k(0.3, 92.0, 0.5, 0.0, 0.9),
        k(0.55, 92.0, 0.1, 0.0, 0.9),
        k(0.72, 96.0, 0.6, 0.35, 0.95),
        k(1.05, 100.0, 1.0, 0.6, 1.0),
        k(1.4, 90.0, 0.5, 0.4, 0.9),
        k(1.7, 82.0, 0.0, 0.2, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    darken(&l, 4500.0)
}

pub(super) fn idle_bloat(d: &mut Dice) -> Vec<f32> {
    let throat = bloat_throat(d);
    let p = d.vary(1.0, 0.08);
    let s = d.vary(1.0, 0.1);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    // Its belly gurgling, then a little of it let out as a groan.
    let keys = [
        k(0.0, 64.0, 0.0, 0.2, 0.8),
        k(0.5, 66.0, 0.25, 0.3, 0.8),
        k(0.9, 74.0, 1.0, 0.75, 0.95),
        k(1.3, 68.0, 0.6, 0.6, 0.9),
        k(1.7, 58.0, 0.0, 0.3, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&bubbles(d, 1.1, |_| 8.0, |u| 200.0 + 60.0 * u), 0.05, 0.4);
    darken(&l, 4500.0)
}

/// A brute at rest: a long breath drawn slowly in, held, and let go as a
/// growl that is meant for nobody yet, its plate easing as the chest falls.
pub(super) fn idle_brute(d: &mut Dice) -> Vec<f32> {
    let throat = brute_throat(d);
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.08);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 50.0, 0.0, 0.0, 0.8),
        k(0.45, 50.0, 0.4, 0.05, 0.85),
        k(0.75, 50.0, 0.06, 0.1, 0.85),
        k(0.95, 50.0, 0.1, 0.6, 0.85),
        k(1.3, 54.0, 1.0, 0.9, 0.95),
        k(1.8, 50.0, 0.8, 0.9, 0.9),
        k(2.4, 42.0, 0.0, 0.5, 0.8),
    ];
    let low = great(d, &throat, &keys, (0.75, 0.3), 0.6);
    let mut l = Layers::new();
    l.add(&helm(&low, d.range(1.0, 1.4), 0.4), 0.0, 1.0);
    let f = d.vary(230.0, 0.08);
    let at = d.range(1.6, 2.0) * s;
    l.add(&clank(d, f, 0.25, 2000.0), at, 0.12);
    thick(l, 1.6, 3800.0)
}

/// The Lord at rest: a breath drawn slowly through the helm, and let out
/// with a growl lying at the bottom of it.
pub(super) fn idle_lord(d: &mut Dice) -> Vec<f32> {
    let throat = lord_throat(d);
    let p = d.vary(1.0, 0.06);
    let s = d.vary(1.0, 0.1);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 40.0, 0.0, 0.0, 0.9),
        k(0.6, 40.0, 0.35, 0.0, 0.95),
        k(1.0, 40.0, 0.05, 0.1, 0.9),
        k(1.3, 42.0, 0.7, 0.8, 0.95),
        k(1.9, 44.0, 1.0, 0.95, 1.0),
        k(2.5, 38.0, 0.5, 0.8, 0.9),
        k(3.0, 34.0, 0.0, 0.4, 0.85),
    ];
    let growl = great(d, &throat, &keys, (0.75, 0.4), 0.6);
    let mut l = Layers::new();
    l.add(&helm(&growl, d.range(1.1, 1.5), 0.45), 0.0, 1.0);
    let f = d.vary(170.0, 0.08);
    l.add(&clank(d, f, 0.3, 2000.0), d.range(2.0, 2.4) * s, 0.12);
    darken(&l, 4000.0)
}

// ----- the wight ---------------------------------------------------------------------------

/// A throat dried shut: hardly any voice, all rasp.
pub(super) fn wight_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(540.0, 0.06), 130.0, 1.0),
            (d.vary(1280.0, 0.06), 190.0, 0.9),
            (d.vary(2350.0, 0.05), 280.0, 0.5),
            (d.vary(3200.0, 0.05), 380.0, 0.22),
        ],
        open: d.range(0.4, 0.5),
        breath: d.range(0.6, 0.75),
        rough: d.range(0.7, 0.85),
        jitter: 0.045,
        band: (160.0, 4200.0),
    }
}

/// Rusted mail shifting for `seconds`: a crowd of tiny dull rings sliding
/// over each other, thickest where `env(t)` is highest.
pub(super) fn mail(d: &mut Dice, seconds: f32, env: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    while at < seconds {
        let loud = env(at);
        if loud > 0.05 {
            let f = d.range(1500.0, 3100.0);
            let t60 = d.range(0.02, 0.045);
            let link = clank(d, f, t60, 5200.0);
            l.add(&link, at, loud * d.range(0.25, 1.0));
        }
        at += d.range(0.006, 0.024);
    }
    let slide = chafe(
        d,
        seconds,
        380.0,
        &[(1250.0, 4.0), (2100.0, 4.0), (3300.0, 4.0)],
        &env,
    );
    l.add(&slide, 0.0, 0.3);
    l.buf
}

/// A dry rasp dragged in through the teeth and thrown out, catching in a
/// throat that has had no use, and the mail stirring as it turns.
pub(super) fn notice_wight(d: &mut Dice) -> Vec<f32> {
    let throat = wight_throat(d);
    let p = d.vary(1.0, 0.08);
    let s = d.vary(1.0, 0.06);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 70.0, 0.0, 0.0, 0.8),
        k(0.14, 74.0, 0.45, 0.1, 0.85),
        k(0.24, 84.0, 0.35, 0.35, 0.95),
        k(0.36, 96.0, 1.0, 0.6, 1.2),
        k(0.62, 88.0, 0.8, 0.5, 1.1),
        k(0.86, 72.0, 0.3, 0.25, 0.95),
        k(1.02, 62.0, 0.0, 0.0, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&mail(d, 0.45, |t| bump(t, 0.0, 0.12, 0.45)), 0.08, 0.3);
    thick(l, 1.8, 6000.0)
}

/// The shield swung aside and the sword going up: mail dragged over the
/// shoulder, and a short grating breath behind it.
pub(super) fn tell_wight(d: &mut Dice) -> Vec<f32> {
    let throat = wight_throat(d);
    let p = d.vary(1.0, 0.08);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 78.0, 0.0, 0.2, 0.85),
        k(0.1, 86.0, 0.6, 0.5, 0.95),
        k(0.26, 108.0, 1.0, 0.7, 1.15),
        k(0.38, 100.0, 0.5, 0.5, 1.05),
        k(0.48, 86.0, 0.0, 0.2, 0.95),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.04, 1.0);
    l.add(&mail(d, 0.36, |t| bump(t, 0.0, 0.1, 0.36)), 0.0, 0.45);
    darken(&l, 5500.0)
}

/// The last breath going out of it with no voice left in it, then the mail
/// coming down in a heap, and the shield falling flat over that.
pub(super) fn death_wight(d: &mut Dice) -> Vec<f32> {
    let throat = tight(wight_throat(d));
    let p = d.vary(1.0, 0.08);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 104.0, 0.0, 0.6, 1.1),
        k(0.05, 108.0, 1.0, 0.7, 1.2),
        k(0.22, 92.0, 0.75, 0.5, 1.05),
        k(0.5, 72.0, 0.45, 0.2, 0.9),
        k(0.85, 56.0, 0.0, 0.0, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 0.8);
    let fall = d.range(0.4, 0.5);
    l.add(&body_fall(d, 104.0, 0.06, 1500.0), fall, 0.7);
    l.add(&mail(d, 0.5, |t| ad(t, 0.03, 0.14)), fall - 0.03, 0.5);
    // The shield: down on its edge, then over on its face.
    let edge = fall + d.range(0.12, 0.18);
    let f = d.vary(250.0, 0.08);
    l.add(&planks(d, f, 0.09), edge, 0.35);
    let flat = edge + d.range(0.2, 0.28);
    let f = d.vary(165.0, 0.08);
    l.add(&planks(d, f, 0.14), flat, 0.75);
    let rim = d.vary(430.0, 0.08);
    l.add(&clank(d, rim, 0.3, 4200.0), flat, 0.4);
    thick(l, 1.4, 6500.0)
}

/// A wight standing where it was left: its mail settling link by link, and
/// a breath it has no need of drawn in and let go.
pub(super) fn idle_wight(d: &mut Dice) -> Vec<f32> {
    let throat = wight_throat(d);
    let p = d.vary(1.0, 0.08);
    let s = d.vary(1.0, 0.1);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 60.0, 0.0, 0.0, 0.8),
        k(0.35, 60.0, 0.5, 0.0, 0.85),
        k(0.6, 60.0, 0.1, 0.0, 0.85),
        k(0.8, 64.0, 0.6, 0.12, 0.9),
        k(1.15, 66.0, 1.0, 0.2, 0.95),
        k(1.7, 56.0, 0.0, 0.0, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    let at = d.range(0.35, 0.7);
    l.add(&mail(d, 0.6, |t| bump(t, 0.0, 0.2, 0.6)), at, 0.4);
    darken(&l, 4500.0)
}

/// Planks bound together and struck: the board's own knock, short and dull,
/// with the hand behind it damping it.
pub(super) fn planks(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&knock(d, freq, t60, 0.0025, 2600.0), 0.0, 1.0);
    l.add(&thwack(d, 1900.0), 0.0, 0.45);
    l.add(
        &slump(d, 0.6 * freq, 0.35 * freq, 0.025, 600.0, 0.3),
        0.0,
        0.4,
    );
    l.buf
}

/// A blow turned by the shield: a dull knock on old oak, and the iron round
/// it ringing a little after.
pub(super) fn shield_knock(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(205.0, 0.09);
    l.add(&planks(d, f, 0.11), 0.0, 1.0);
    let rim = d.vary(620.0, 0.08);
    let t60 = d.range(0.2, 0.28);
    l.add(&clank(d, rim, t60, 4200.0), 0.001, 0.3);
    // The straps and the rivets taking it up.
    let at = d.range(0.03, 0.05);
    let rattle = d.vary(1500.0, 0.1);
    l.add(&clank(d, rattle, 0.05, 4500.0), at, 0.09);
    darken(&l, 5000.0)
}

/// The shield beaten out of the way: the wood cracking under a blow too
/// heavy for it, the iron clanging, and the whole weight of it knocked wide
/// on its straps.
pub(super) fn shield_break(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(150.0, 0.07);
    l.add(&planks(d, f, 0.17), 0.0, 0.9);
    // The crack: a run of staves giving, close on one another.
    let mut at = d.range(0.002, 0.006);
    let mut gain = 0.75;
    for _ in 0..d.int(3, 4) {
        let f = d.range(520.0, 1050.0);
        l.add(&knock(d, f, 0.045, 0.0006, 4800.0), at, gain);
        at += d.range(0.008, 0.02);
        gain *= 0.75;
    }
    let rim = d.vary(340.0, 0.06);
    let t60 = d.range(0.55, 0.7);
    l.add(&clank(d, rim, t60, 4600.0), 0.003, 0.8);
    l.add(&slump(d, 110.0, 42.0, 0.07, 700.0, 0.5), 0.0, 0.5);
    // Swung wide, its iron rattling and the mail dragged after it.
    let mut at = d.range(0.12, 0.17);
    let mut gain = 0.25;
    for _ in 0..d.int(2, 3) {
        let f = d.range(700.0, 1200.0);
        l.add(&clank(d, f, 0.1, 4200.0), at, gain);
        at += d.range(0.06, 0.1);
        gain *= 0.65;
    }
    l.add(&mail(d, 0.4, |t| bump(t, 0.0, 0.1, 0.4)), 0.1, 0.22);
    darken(&l, 5500.0)
}

// ----- the spider ----------------------------------------------------------------------

/// Small, hard points going over stone or over each other for `seconds`:
/// `rate(u)` of them a second, `u` of the way through, each a dry click
/// about `hz` and as loud as `loud(u)`, no two alike.
pub(super) fn patter(
    d: &mut Dice,
    seconds: f32,
    rate: impl Fn(f32) -> f32,
    hz: f32,
    loud: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    while at < seconds {
        let u = at / seconds;
        let f = hz * d.range(0.72, 1.35);
        let t60 = d.range(0.012, 0.024);
        l.add(&tick(d, f, t60), at, loud(u) * d.range(0.45, 1.0));
        at += d.range(0.55, 1.45) / rate(u).max(1.0);
    }
    l.buf
}

/// A leg drawn over the ridges of its shell under `env(t)`: about `rate`
/// ridges a second, never two alike in time, each caught and let go with a
/// dry crack of the shell from `lo` to `hi` Hz. All of its voice is this: a
/// band of noise in its place is only steam.
pub(super) fn rasp(
    d: &mut Dice,
    seconds: f32,
    (lo, hi): (f32, f32),
    rate: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let n = samples(seconds);
    let mut ridges = vec![0.0; n + samples(0.02)];
    let mut t = d.range(0.0, 1.0) / rate;
    while t < seconds {
        let sign = if d.chance(0.5) { 1.0 } else { -1.0 };
        ridges[samples(t)] += sign * env(t) * d.range(0.4, 1.0);
        t += d.range(0.55, 1.5) / rate;
    }
    let mut l = Layers::new();
    for (k, u) in [0.1, 0.5, 0.9].into_iter().enumerate() {
        let f = d.vary(lo * (hi / lo).powf(u), 0.05);
        // Rings as short whatever its pitch: a shell, not a bell.
        let rung = filter(&ridges, Shape::BandPass, f, f / 150.0);
        l.add(&rung, 0.0, 0.8f32.powi(k as i32));
    }
    l.buf
}

/// Two bursts of clicking, the second longer and faster than the first.
pub(super) fn notice_spider(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let hz = d.vary(1900.0, 0.08);
    let first = d.range(0.09, 0.12);
    l.add(&patter(d, first, |_| 46.0, hz, |_| 0.7), 0.0, 1.0);
    let at = first + d.range(0.05, 0.08);
    let long = d.range(0.26, 0.32);
    let run = patter(
        d,
        long,
        |u| 40.0 + 24.0 * u,
        1.12 * hz,
        |u| 1.0 - 0.55 * u * u,
    );
    l.add(&run, at, 1.0);
    let scrape = rasp(d, long, (700.0, 3400.0), 80.0, |t| {
        bump(t, 0.0, 0.3 * long, long)
    });
    l.add(&scrape, at, 0.3);
    thick(l, 1.7, 6500.0)
}

/// How long a spider chitters at what it is about to bite: it rears for no
/// longer.
const CHITTER: f32 = 0.33;

/// Its fangs chattering and its legs dragged hard over its shell, both
/// quicker and louder up to the bite, with hardly a breath behind them.
pub(super) fn tell_spider(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let long = d.vary(CHITTER, 0.04);
    let swell = move |t: f32| bump(t, 0.0, 0.72 * long, long);
    let rate = d.vary(85.0, 0.1);
    let shell = rasp(d, long, (1500.0, 3900.0), rate, swell);
    l.add(&shell, 0.0, 0.32);
    // The rest of it, that the shell is stretched over.
    let under = rasp(d, long, (480.0, 1250.0), 0.8 * rate, swell);
    l.add(&under, 0.0, 1.0);
    let hz = d.vary(2200.0, 0.08);
    let fangs = patter(d, long, |u| 28.0 + 34.0 * u, hz, |u| swell(u * long));
    l.add(&fangs, 0.0, 1.0);
    let breath = rustle(d, long, 1800.0, 4600.0, swell);
    l.add(&breath, 0.0, 0.05);
    thick(l, 2.0, 5500.0)
}

/// Eight feet at once, over in a moment: a skitter that starts at its
/// thickest and thins out as it stops, and a scuff of grit under it.
pub(super) fn dart_spider(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let long = d.range(0.24, 0.3);
    let hz = d.vary(1650.0, 0.08);
    let feet = patter(d, long, |u| 88.0 - 40.0 * u, hz, |u| 1.0 - 0.6 * u);
    l.add(&feet, 0.0, 1.0);
    let grit = grains(d, long, 70.0, (500.0, 1700.0), 0.006, |t| {
        bump(t, 0.0, 0.2 * long, long)
    });
    l.add(&grit, 0.0, 0.45);
    thick(l, 1.6, 6000.0)
}

/// Its shell going like a nut with something wet in it, and its legs
/// rattling in under it after.
pub(super) fn death_spider(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let hz = d.vary(820.0, 0.08);
    l.add(&tick(d, hz, 0.05), 0.0, 1.0);
    l.add(&snap(d, 0.002, 1500.0, 7000.0), 0.0, 0.8);
    let split = d.range(0.014, 0.024);
    l.add(&tick(d, 1.6 * hz, 0.03), split, 0.8);
    let burst = rustle(d, 0.09, 350.0, 3600.0, |t| ad(t, 0.001, 0.016));
    l.add(&burst, 0.0, 0.9);
    // What was in it.
    let wet = bubbles(d, 0.16, |_| 42.0, |u| 760.0 - 330.0 * u);
    l.add(&wet, 0.02, 0.5);
    l.add(&body_fall(d, 200.0, 0.024, 1800.0), 0.09, 0.65);
    let curl = patter(d, 0.42, |u| 40.0 - 26.0 * u, 1700.0, |u| 1.0 - 0.7 * u);
    l.add(&curl, 0.13, 0.5);
    thick(l, 2.0, 6000.0)
}

/// A spider with nothing to chase: a few slow ticks, a pause, and a few
/// more, over the faint dry rub of its legs.
pub(super) fn idle_spider(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let hz = d.vary(1500.0, 0.1);
    let mut at = 0.0;
    let n = d.int(5, 8);
    let pause = d.int(2, 4);
    for k in 0..n {
        let f = hz * d.range(0.85, 1.2);
        l.add(&tick(d, f, 0.02), at, d.range(0.45, 1.0));
        at += d.range(0.06, 0.1);
        if k == pause {
            at += d.range(0.12, 0.22);
        }
    }
    let long = at + 0.05;
    let rub = rasp(d, long, (700.0, 2600.0), 45.0, |t| {
        let slow = 0.5 - 0.5 * (TAU * t / (0.5 * long)).cos();
        bump(t, 0.0, 0.5 * long, long) * (0.35 + 0.65 * slow)
    });
    l.add(&rub, 0.0, 0.6);
    darken(&l, 5000.0)
}

// ----- the imp and its fire ------------------------------------------------------------

/// An imp laughing: one catch of its breath for each of `notes`, as
/// (pitch, how long in seconds, how loud), each breathed out before the
/// voice catches on it, one straight after another.
fn laugh(d: &mut Dice, throat: &Throat, notes: &[(f32, f32, f32)]) -> Vec<f32> {
    let mut keys = vec![key(0.0, notes[0].0 * 0.8, 0.0, 0.0, 0.95)];
    let mut at = 0.0;
    for &(hz, long, loud) in notes {
        let long = d.vary(long, 0.12);
        let hz = d.vary(hz, 0.04);
        keys.extend([
            key(at + 0.2 * long, hz * 0.95, 0.1 * loud, 0.3, 1.0),
            key(at + 0.38 * long, hz * 1.04, loud, 1.0, 1.18),
            key(at + 0.62 * long, hz * 0.96, 0.8 * loud, 1.0, 1.08),
            key(at + 0.86 * long, hz * 0.82, 0.0, 0.5, 0.95),
            key(at + long, hz * 0.82, 0.0, 0.2, 0.95),
        ]);
        at += long;
    }
    keys.push(key(
        at + 0.03,
        notes[notes.len() - 1].0 * 0.7,
        0.0,
        0.0,
        0.9,
    ));
    voice(d, throat, &keys)
}

/// An imp noticing the player: a cackle that jumps up, glad of the company,
/// and tumbles down again.
pub(super) fn notice_imp(d: &mut Dice) -> Vec<f32> {
    let throat = imp_throat(d);
    let p = d.vary(1.0, 0.06);
    let mut notes = vec![(318.0 * p, 0.13, 0.95), (372.0 * p, 0.15, 0.75)];
    for k in 0..d.int(3, 4) {
        let u = k as f32;
        notes.push(((350.0 - 24.0 * u) * p, 0.105 + 0.006 * u, 1.0 - 0.09 * u));
    }
    let mut l = Layers::new();
    l.add(&laugh(d, &throat, &notes), 0.0, 1.0);
    darken(&l, 5500.0)
}

/// An imp's claws going back: a hiss through its teeth that turns into a
/// short rising squawk.
pub(super) fn tell_imp(d: &mut Dice) -> Vec<f32> {
    let throat = imp_throat(d);
    let p = d.vary(1.0, 0.07);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 260.0, 0.0, 0.0, 1.0),
        k(0.05, 265.0, 0.3, 0.05, 1.0),
        k(0.11, 285.0, 0.6, 0.85, 1.05),
        k(0.21, 385.0, 1.0, 1.0, 1.25),
        k(0.27, 350.0, 0.0, 0.8, 1.1),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    darken(&l, 5500.0)
}

/// An imp dying: a shriek that cracks in the middle, and gutters out with a
/// hiss, as embers do in water.
pub(super) fn death_imp(d: &mut Dice) -> Vec<f32> {
    let throat = imp_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 330.0, 0.0, 0.5, 1.0),
        k(0.04, 392.0, 1.0, 1.0, 1.25),
        k(0.2, 398.0, 1.0, 1.0, 1.3),
        // It cracks: down, and up again.
        k(0.25, 300.0, 0.6, 0.6, 1.1),
        k(0.31, 372.0, 0.85, 1.0, 1.2),
        k(0.5, 290.0, 0.5, 0.8, 1.05),
        k(0.72, 190.0, 0.18, 0.35, 0.9),
        k(0.88, 150.0, 0.0, 0.0, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    // Little weight in it when it drops.
    l.add(&body_fall(d, 150.0, 0.035, 1700.0), 0.5, 0.6);
    let out = rustle(d, 0.7, 1200.0, 4200.0, |t| bump(t, 0.0, 0.12, 0.7).powi(2));
    l.add(&out, 0.5, 0.16);
    thick(l, 1.4, 6000.0)
}

/// An imp with nothing to burn: a snicker through its nose at something of
/// its own, and a little dry crackle off its hide.
pub(super) fn idle_imp(d: &mut Dice) -> Vec<f32> {
    let throat = Throat {
        breath: 0.5,
        ..imp_throat(d)
    };
    let p = d.vary(1.0, 0.08);
    let n = d.int(3, 5);
    let notes: Vec<(f32, f32, f32)> = (0..n)
        .map(|k| {
            let u = k as f32 / n as f32;
            ((285.0 + 40.0 * u) * p, 0.085, 0.5 + 0.5 * u)
        })
        .collect();
    let mut l = Layers::new();
    l.add(&laugh(d, &throat, &notes), 0.0, 1.0);
    let end = l.buf.len() as f32 / SR;
    let through = rustle(d, end, 700.0, 2600.0, |t| bump(t, 0.0, 0.6 * end, end));
    l.add(&through, 0.0, 0.14);
    crackle(d, &mut l, end * 0.4, end + 0.08, |_| 9.0, 0.16);
    darken(&l, 4800.0)
}

/// Things cracking in a fire, onto `l` from `from` to `to` seconds in:
/// `rate(u)` of them a second, `u` of the way through, most of them small
/// and now and then one that stands out, none louder than `gain`.
pub(super) fn crackle(
    d: &mut Dice,
    l: &mut Layers,
    from: f32,
    to: f32,
    rate: impl Fn(f32) -> f32,
    gain: f32,
) {
    let mut at = from;
    while at < to {
        let u = (at - from) / (to - from);
        let f = d.range(750.0, 2300.0);
        let crack = knock(d, f, 0.012, 0.0012, 3600.0);
        let size = d.range(0.0, 1.0).powi(2);
        l.add(&crack, at, gain * (0.25 + 0.75 * size) * (1.0 - 0.5 * u));
        at += d.range(0.4, 1.6) / rate(u).max(0.5);
    }
}

/// Fire roaring for `seconds`, as loud as `env` has it, between `lo` and
/// `hi` Hz: brown noise blown about, quicker the harder it burns.
pub(super) fn blaze(
    d: &mut Dice,
    seconds: f32,
    lo: f32,
    hi: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let n = samples(seconds);
    let mut out = band4(&brown(d, n), lo, hi);
    let (gust, lick) = (wander(d, seconds, 0.05), wander(d, seconds, 0.018));
    for (i, x) in out.iter_mut().enumerate() {
        let t = time(i);
        *x *= env(t) * (1.0 + 0.35 * gust[i] + 0.3 * lick[i]).max(0.1);
    }
    normalize(&mut out, 1.0);
    out
}

/// Seconds an imp's fire takes to gather in its hand, as it is heard: with
/// the throw straight after it, as long as the imp takes to throw.
const GATHERING: f32 = 0.76;

/// Fire gathering in an imp's hand: the air drawn in to it with a short
/// roar that climbs and tightens, cracking faster and faster, and breaks off
/// as it is let go.
pub(super) fn gather_imp(d: &mut Dice) -> Vec<f32> {
    let grown = |t: f32| (t / GATHERING).clamp(0.0, 1.0);
    let shut = |t: f32| 1.0 - ((t - 0.93 * GATHERING) / (0.07 * GATHERING)).clamp(0.0, 1.0);
    let mut l = Layers::new();
    let low = blaze(d, GATHERING, 90.0, 520.0, |t| {
        (0.12 + 0.88 * grown(t).powf(1.3)) * shut(t)
    });
    l.add(&low, 0.0, 1.0);
    // Its top opening up as it grows.
    let high = blaze(d, GATHERING, 700.0, 2600.0, |t| grown(t).powi(3) * shut(t));
    l.add(&high, 0.0, 0.5);
    crackle(d, &mut l, 0.05, GATHERING * 0.95, |u| 9.0 + 24.0 * u, 0.4);
    darken(&l, 4500.0)
}

/// An imp letting go of a gob of fire: a glad yip, and the flame blown flat
/// as it goes over.
pub(super) fn throw_imp(d: &mut Dice) -> Vec<f32> {
    let throat = imp_throat(d);
    let p = d.vary(1.0, 0.07);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    let keys = [
        k(0.0, 300.0, 0.0, 0.5, 1.0),
        k(0.03, 350.0, 0.9, 1.0, 1.1),
        k(0.1, 396.0, 1.0, 1.0, 1.3),
        k(0.19, 330.0, 0.0, 0.6, 1.1),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 0.8);
    let flung = blaze(d, 0.42, 220.0, 1500.0, |t| {
        bump(t, 0.0, 0.1, 0.42).powf(1.4)
    });
    l.add(&flung, 0.02, 0.8);
    darken(&l, 5000.0)
}

/// Seconds an imp takes to draw itself in before it blinks, as it is heard:
/// over just as it goes.
const DRAWN_IN: f32 = 0.235;

/// An imp about to blink: a snicker sucked in through its teeth, three
/// quick cracked catches climbing, and the embers on its hide spitting
/// faster and louder as the air is drawn in over them, all cut off short as
/// it goes.
pub(super) fn draw_in_imp(d: &mut Dice) -> Vec<f32> {
    let throat = cracked(imp_throat(d));
    let p = d.vary(1.0, 0.06);
    let notes = [
        (300.0 * p, 0.066, 0.4),
        (338.0 * p, 0.066, 0.7),
        (384.0 * p, 0.066, 1.0),
    ];
    let mut l = Layers::new();
    l.add(&laugh(d, &throat, &notes), 0.01, 0.9);
    let drawn = |t: f32| (t / DRAWN_IN).clamp(0.0, 1.0);
    let embers = grains(d, 0.93 * DRAWN_IN, 170.0, (800.0, 3000.0), 0.0035, |t| {
        drawn(t).powf(1.4)
    });
    l.add(&embers, 0.0, 0.6);
    let mut air = rustle(d, DRAWN_IN, 500.0, 1900.0, |t| drawn(t).powf(1.6));
    shape(&mut air, |t| {
        1.0 - bump(t, 0.9 * DRAWN_IN, DRAWN_IN, 1.1 * DRAWN_IN)
    });
    l.add(&air, 0.0, 0.2);
    thick(l, 1.6, 5200.0)
}

/// An imp gone: the air clapping shut on where it was, a dull heavy knock
/// with no note in it, and a few embers left to tick out.
pub(super) fn gone_imp(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let shut = d.range(0.014, 0.02);
    let clap = strike(d, 0.003, 1600.0);
    let f = d.vary(210.0, 0.08);
    let shutting = solid(d, &clap, f, &[1.0, 1.47, 1.93], 0.06, 1500.0);
    l.add(&shutting, shut, 1.0);
    l.add(&heft(d, 95.0, 210.0, 0.022), shut, 0.4);
    drive(&mut l.buf, 1.6);
    crackle(d, &mut l, shut + 0.02, shut + 0.13, |_| 45.0, 0.16);
    darken(&l, 2200.0)
}

/// An imp out again somewhere else: a sharp little crack of air, and then
/// its jeer at whoever it left standing there, three quick catches of a
/// laugh and the two notes children mock each other with, the second a
/// minor third under the first and drawn out.
pub(super) fn taunt_imp(d: &mut Dice) -> Vec<f32> {
    let throat = imp_throat(d);
    let p = d.vary(1.0, 0.05);
    let mut l = Layers::new();
    let crack = rustle(d, 0.05, 900.0, 5000.0, |t| ad(t, 0.0006, 0.006));
    l.add(&crack, 0.0, 0.9);
    let f = d.vary(1500.0, 0.1);
    l.add(&knock(d, f, 0.018, 0.001, 4500.0), 0.0, 0.5);
    let start = 0.045;
    let notes = [
        (370.0 * p, 0.08, 0.7),
        (384.0 * p, 0.08, 0.8),
        (398.0 * p, 0.08, 0.9),
    ];
    let quick = laugh(d, &throat, &notes);
    l.add(&quick, start, 0.85);
    // The laugh runs on a little past its last catch.
    let after = start + quick.len() as f32 / SR - 0.03;
    let (high, low) = (428.0 * p, 360.0 * p);
    let long = d.vary(1.0, 0.08);
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * long, hz, loud, voiced, mouth)
    };
    // Each opens out of a shut mouth: nyah, nyah.
    let keys = [
        k(0.0, high * 0.92, 0.0, 0.6, 0.8),
        k(0.03, high, 0.6, 1.0, 0.82),
        k(0.08, high * 1.02, 1.0, 1.0, 1.3),
        k(0.14, high * 0.98, 0.8, 1.0, 1.15),
        k(0.18, low * 1.02, 0.25, 1.0, 0.8),
        k(0.23, low * 1.03, 1.0, 1.0, 1.3),
        k(0.31, low, 0.85, 1.0, 1.2),
        k(0.4, low * 0.86, 0.0, 0.5, 1.0),
    ];
    l.add(&voice(d, &throat, &keys), after, 1.0);
    darken(&l, 5500.0)
}

/// A gob of fire landing: a soft heavy whump, the flame spreading out over
/// the floor from it, and settling to burn there.
pub(super) fn gob_lands(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 120.0, 44.0, 0.12, 700.0, 0.7), 0.0, 1.0);
    let spread = blaze(d, 0.9, 110.0, 900.0, |t| ad(t, 0.035, 0.2));
    l.add(&spread, 0.0, 0.8);
    let top = blaze(d, 0.5, 900.0, 2600.0, |t| ad(t, 0.02, 0.09));
    l.add(&top, 0.01, 0.2);
    crackle(d, &mut l, 0.12, 1.3, |u| 17.0 - 11.0 * u, 0.2);
    darken(&l, 4200.0)
}

/// The floor burning whoever stands on it: a lick of flame, and fat and
/// leather spitting in it, short, for it comes again and again.
pub(super) fn singe(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let lick = blaze(d, 0.3, 160.0, 1100.0, |t| ad(t, 0.02, 0.07));
    l.add(&lick, 0.0, 0.8);
    let spits = grains(d, 0.32, 150.0, (900.0, 3400.0), 0.004, |t| {
        ad(t, 0.02, 0.09)
    });
    l.add(&spits, 0.01, 0.6);
    crackle(d, &mut l, 0.02, 0.24, |_| 26.0, 0.4);
    darken(&l, 5000.0)
}

// ----- the gaoler ------------------------------------------------------------------------

/// How long a gaoler's hook is whirled before it is let go: as long as he
/// takes to throw it (see [`crate::combat::Hook`]).
const WHIRLED: f32 = 0.85;

/// A thick neck and a big slack chest, heard through an iron mask.
pub(super) fn gaoler_throat(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(460.0, 0.05), 95.0, 1.0),
            (d.vary(830.0, 0.05), 120.0, 0.85),
            (d.vary(2250.0, 0.05), 210.0, 0.3),
            (d.vary(3000.0, 0.05), 300.0, 0.14),
        ],
        open: d.range(0.46, 0.55),
        breath: d.range(0.3, 0.4),
        rough: d.range(0.2, 0.3),
        jitter: 0.012,
        band: (75.0, 3600.0),
    }
}

/// A gaoler's voice following `keys`, with his mask over it.
pub(super) fn masked(d: &mut Dice, throat: &Throat, keys: &[Key]) -> Vec<f32> {
    helm(&voice(d, throat, keys), d.range(0.55, 0.75), 0.35)
}

/// A link, or some small iron thing, knocked: dull, and soon still.
fn link(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = PLATE
        .iter()
        .take(6)
        .filter(|&&r| freq * r < 4500.0)
        .map(|&r| {
            (
                freq * r * d.vary(1.0, 0.02),
                t60 * r.powf(-0.9) * d.vary(1.0, 0.2),
                r.powf(-1.1) * d.range(0.5, 1.0),
            )
        })
        .collect();
    let hit = strike(d, 0.0014, 3600.0);
    modal(&hit, &partials, t60 * 1.3 + 0.02)
}

/// A length of chain on the move for `seconds`: `rate(u)` links a second
/// knocking on one another `u` of the way through it, each as loud as
/// `loud(u)`, somewhere between `lo` and `hi` Hz.
pub(super) fn links(
    d: &mut Dice,
    seconds: f32,
    (lo, hi): (f32, f32),
    rate: impl Fn(f32) -> f32,
    loud: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    while at < seconds {
        let u = at / seconds;
        let (f, t60) = (d.range(lo, hi), d.range(0.05, 0.12));
        l.add(&link(d, f, t60), at, loud(u) * d.range(0.45, 1.0));
        at += d.range(0.6, 1.4) / rate(u).max(1.0);
    }
    l.buf
}

/// His ring of keys shaken `n` times over `seconds`: small brass, each key
/// a note of its own.
pub(super) fn jangle(d: &mut Dice, seconds: f32, n: u32) -> Vec<f32> {
    let notes = [
        d.vary(1750.0, 0.05),
        d.vary(2140.0, 0.05),
        d.vary(2610.0, 0.05),
    ];
    let mut l = Layers::new();
    for i in 0..n {
        let u = (i as f32 + d.range(0.0, 0.8)) / n as f32;
        let f = notes[d.int(0, 2) as usize];
        l.add(
            &tick(d, f, 0.11),
            u * seconds,
            d.range(0.4, 1.0) * (1.0 - 0.5 * u),
        );
    }
    l.buf
}

pub(super) fn notice_gaoler(d: &mut Dice) -> Vec<f32> {
    let throat = gaoler_throat(d);
    let (p, s) = (d.vary(1.0, 0.07), d.vary(1.0, 0.05));
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    // "Hnh?", up from the gut and held shut behind the mask, then a longer
    // one as he makes out what it is.
    let keys = [
        k(0.0, 82.0, 0.0, 0.5, 0.8),
        k(0.06, 96.0, 0.7, 0.95, 0.85),
        k(0.17, 108.0, 0.6, 1.0, 0.9),
        k(0.24, 102.0, 0.06, 0.6, 0.8),
        k(0.34, 96.0, 0.12, 0.7, 0.85),
        k(0.42, 104.0, 1.0, 1.0, 1.05),
        k(0.62, 99.0, 0.9, 1.0, 1.0),
        k(0.86, 74.0, 0.0, 0.6, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&masked(d, &throat, &keys), 0.0, 1.0);
    l.add(&jangle(d, 0.35, 4), 0.22, 0.13);
    thick(l, 1.6, 5000.0)
}

pub(super) fn tell_gaoler(d: &mut Dice) -> Vec<f32> {
    let throat = gaoler_throat(d);
    let p = d.vary(1.0, 0.07);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    // A breath snatched, and the weight of the cleaver grunted up.
    let keys = [
        k(0.0, 80.0, 0.0, 0.0, 0.85),
        k(0.07, 80.0, 0.35, 0.0, 0.85),
        k(0.15, 88.0, 0.3, 0.7, 0.9),
        k(0.27, 118.0, 1.0, 1.0, 1.1),
        k(0.42, 112.0, 0.75, 1.0, 1.1),
        k(0.56, 90.0, 0.0, 0.7, 0.9),
    ];
    let mut l = Layers::new();
    l.add(&masked(d, &throat, &keys), 0.0, 1.0);
    let coat = chafe(d, 0.3, 220.0, &HIDE, |t| bump(t, 0.0, 0.14, 0.3));
    l.add(&coat, 0.08, 0.2);
    darken(&l, 5000.0)
}

pub(super) fn death_gaoler(d: &mut Dice) -> Vec<f32> {
    let throat = gaoler_throat(d);
    let p = d.vary(1.0, 0.06);
    let k =
        |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| key(at, hz * p, loud, voiced, mouth);
    // A bark of pain, then the voice going out of him.
    let keys = [
        k(0.0, 110.0, 0.0, 0.8, 1.0),
        k(0.04, 142.0, 1.0, 1.0, 1.25),
        k(0.2, 124.0, 0.9, 1.0, 1.15),
        k(0.45, 92.0, 0.6, 0.95, 1.0),
        k(0.75, 70.0, 0.3, 0.7, 0.9),
        k(0.98, 58.0, 0.0, 0.3, 0.85),
    ];
    let mut l = Layers::new();
    l.add(&masked(d, &throat, &keys), 0.0, 0.85);
    // His knees, then the rest of him, and his iron after it: the cleaver
    // ringing once, the chain running off his hip, the keys last.
    let knees = d.range(0.36, 0.44);
    l.add(&slump(d, 105.0, 55.0, 0.05, 900.0, 0.8), knees, 0.35);
    let fall = knees + d.range(0.24, 0.3);
    l.add(&body_fall(d, 88.0, 0.08, 1300.0), fall, 0.8);
    let f = d.vary(520.0, 0.08);
    l.add(&clank(d, f, 0.4, 4200.0), fall + d.range(0.03, 0.07), 0.4);
    let chain = links(
        d,
        0.6,
        (800.0, 1500.0),
        |u| 26.0 - 18.0 * u,
        |u| 1.0 - 0.75 * u,
    );
    l.add(&chain, fall + 0.04, 0.2);
    l.add(&jangle(d, 0.25, 4), fall + 0.3, 0.12);
    thick(l, 1.2, 5500.0)
}

/// The gaoler alone: the keys swinging at his belt as he shifts his feet,
/// and a slow breath in and out through the slots of the mask.
pub(super) fn idle_gaoler(d: &mut Dice) -> Vec<f32> {
    let throat = gaoler_throat(d);
    let (p, s) = (d.vary(1.0, 0.06), d.vary(1.0, 0.08));
    let k = |at: f32, hz: f32, loud: f32, voiced: f32, mouth: f32| {
        key(at * s, hz * p, loud, voiced, mouth)
    };
    let keys = [
        k(0.0, 74.0, 0.0, 0.0, 0.8),
        k(0.4, 74.0, 0.5, 0.0, 0.85),
        k(0.75, 74.0, 0.12, 0.0, 0.8),
        k(1.0, 78.0, 0.8, 0.3, 0.9),
        k(1.35, 82.0, 1.0, 0.5, 0.95),
        k(1.75, 72.0, 0.0, 0.2, 0.8),
    ];
    let mut l = Layers::new();
    l.add(&masked(d, &throat, &keys), 0.0, 1.0);
    let shaken = d.int(4, 6);
    l.add(&jangle(d, 0.5, shaken), d.range(0.1, 0.3), 0.3);
    l.add(&jangle(d, 0.25, 2), d.range(1.1, 1.4) * s, 0.2);
    darken(&l, 4500.0)
}

/// The hook going round on its chain, each turn quicker, higher and louder
/// than the last, until it is let go: a warning that says how long is left.
pub(super) fn hook_whirl(d: &mut Dice) -> Vec<f32> {
    let seconds = WHIRLED - 0.03;
    // Turns by time `t`: from three and a half a second to nine.
    let (slow, fast) = (d.vary(3.4, 0.05), d.vary(9.0, 0.04));
    let turns = move |t: f32| slow * t + (fast - slow) * t * t / (2.0 * seconds);
    let swell = move |t: f32| 0.3 + 0.7 * (t / seconds).min(1.0).powf(1.3);
    // It goes by the ear once a turn: a whup, and all but silence between.
    let by = move |t: f32| (0.5 - 0.5 * (TAU * turns(t)).cos()).powi(3);
    let stop = move |t: f32| 1.0 - bump(t, seconds - 0.06, seconds, seconds + 0.06);
    let env = move |t: f32| {
        if t >= seconds {
            0.0
        } else {
            swell(t) * (0.1 + 0.9 * by(t)) * stop(t)
        }
    };
    let base = d.vary(260.0, 0.07);
    let raw = pink(d, samples(seconds + 0.01));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| base * (1.0 + 0.9 * t / seconds) * (0.8 + 0.7 * by(t)),
        |_| 1.8,
    );
    let mut air = lowpass4(&swept, 1800.0);
    shape(&mut air, env);
    normalize(&mut air, 1.0);
    let mut weight = band4(&pink(d, samples(seconds + 0.01)), 60.0, 220.0);
    shape(&mut weight, env);
    normalize(&mut weight, 1.0);
    let mut l = Layers::new();
    l.add(&air, 0.0, 1.0);
    l.add(&weight, 0.0, 0.4);
    // The links working at his fist.
    let work = links(
        d,
        seconds - 0.12,
        (900.0, 1700.0),
        |u| 8.0 + 14.0 * u,
        |u| 0.4 + 0.6 * u,
    );
    l.add(&work, 0.0, 0.16);
    darken(&l, 4200.0)
}

/// The hook let go: his breath, the rush of it going, and the chain paid
/// out through his hand after it, link over link, slowing as it runs.
pub(super) fn hook_throw(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let top = d.vary(820.0, 0.08);
    let raw = pink(d, samples(0.34));
    let swept = sweep(
        &raw,
        Shape::BandPass,
        |t| 240.0 + top * (-t / 0.13).exp(),
        |_| 1.5,
    );
    let mut rush = lowpass4(&swept, 1900.0);
    shape(&mut rush, |t| ad(t, 0.025, 0.08));
    normalize(&mut rush, 1.0);
    l.add(&rush, 0.0, 1.0);
    let run = links(
        d,
        0.6,
        (850.0, 1900.0),
        |u| 52.0 - 26.0 * u,
        |u| (1.0 - u).powf(0.7) * (0.4 + 0.6 * (u / 0.12).min(1.0)),
    );
    l.add(&run, 0.02, 0.5);
    // What it drags through his glove.
    let drag = chafe(d, 0.6, 380.0, &HIDE, |t| bump(t, 0.0, 0.12, 0.6));
    l.add(&drag, 0.0, 0.4);
    darken(&l, 4600.0)
}

/// The hook going in, and all the chain behind it lifting off the floor
/// and stopping dead.
pub(super) fn hook_bite(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 150.0, 60.0, 0.045, 1900.0, 1.1), 0.0, 0.9);
    l.add(&thwack(d, 2400.0), 0.0, 0.5);
    // Taut: the links all shut on one another within a few hundredths,
    // over a low jerk of the whole length.
    let taut = d.range(0.055, 0.075);
    let shut = links(d, 0.05, (700.0, 1500.0), |_| 130.0, |u| 1.0 - 0.3 * u);
    l.add(&shut, taut, 0.55);
    let f = d.vary(380.0, 0.07);
    l.add(&clank(d, f, 0.32, 3200.0), taut + 0.02, 0.6);
    l.add(&heft(d, 105.0, 170.0, 0.05), taut + 0.01, 0.4);
    // It creaks as the weight comes on it.
    let creak = links(d, 0.22, (600.0, 1000.0), |_| 24.0, |u| 1.0 - u);
    l.add(&creak, taut + 0.12, 0.16);
    darken(&l, 4500.0)
}

/// The hook down on the flags: iron on stone, two or three bounces, and the
/// chain coming down along the floor behind it.
pub(super) fn hook_fall(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(610.0, 0.08);
    let (mut at, mut gap, mut gain) = (0.0, d.range(0.13, 0.17), 1.0);
    for _ in 0..d.int(3, 4) {
        let (f, t60) = (f * d.vary(1.0, 0.03), d.range(0.2, 0.3));
        l.add(&clank(d, f, t60, 3400.0), at, 0.75 * gain);
        l.add(&slump(d, 210.0, 110.0, 0.02, 1500.0, 0.9), at, 0.35 * gain);
        at += gap;
        gap *= d.range(0.55, 0.7);
        gain *= 0.5;
    }
    let seconds = d.range(0.5, 0.65);
    let spill = links(
        d,
        seconds,
        (800.0, 1600.0),
        |u| 34.0 - 22.0 * u,
        |u| (1.0 - u).powf(0.8),
    );
    l.add(&spill, 0.05, 0.38);
    darken(&l, 4500.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::dsp::{SR, highpass4};

    const CREATURES: [SoundId; 59] = [
        SoundId::NoticeRat,
        SoundId::TellRat,
        SoundId::DeathRat,
        SoundId::IdleRat,
        SoundId::WarCry,
        SoundId::NoticeSkeleton,
        SoundId::NoticeGhoul,
        SoundId::NoticeBrute,
        SoundId::NoticeLord,
        SoundId::TellSkeleton,
        SoundId::TellGhoul,
        SoundId::TellHeavy,
        SoundId::DeathSkeleton,
        SoundId::DeathGhoul,
        SoundId::DeathBrute,
        SoundId::DeathLord,
        SoundId::PlayerHurt,
        SoundId::PlayerDeath,
        SoundId::BraceGhoul,
        SoundId::BraceBrute,
        SoundId::BraceLord,
        SoundId::Rush,
        SoundId::Crash,
        SoundId::Scrabble,
        SoundId::NoticeBloat,
        SoundId::TellBloat,
        SoundId::SwellBloat,
        SoundId::BurstBloat,
        SoundId::IdleBloat,
        SoundId::NoticeWight,
        SoundId::TellWight,
        SoundId::DeathWight,
        SoundId::IdleWight,
        SoundId::ShieldKnock,
        SoundId::ShieldBreak,
        SoundId::NoticeSpider,
        SoundId::TellSpider,
        SoundId::DartSpider,
        SoundId::DeathSpider,
        SoundId::IdleSpider,
        SoundId::NoticeImp,
        SoundId::TellImp,
        SoundId::DeathImp,
        SoundId::IdleImp,
        SoundId::GatherImp,
        SoundId::ThrowImp,
        SoundId::GobLands,
        SoundId::Singe,
        SoundId::NoticeGaoler,
        SoundId::TellGaoler,
        SoundId::DeathGaoler,
        SoundId::IdleGaoler,
        SoundId::HookWhirl,
        SoundId::HookThrow,
        SoundId::HookBite,
        SoundId::HookFall,
        SoundId::DrawInImp,
        SoundId::GoneImp,
        SoundId::TauntImp,
    ];

    /// The strongest repeat of `xs` at a period between 2.5 and 25 ms (a
    /// voice from 40 to 400 Hz), against its own energy: near 1 for a held
    /// note, near 0 for noise.
    fn periodicity(xs: &[f32]) -> f32 {
        let energy: f32 = xs.iter().map(|x| x * x).sum();
        let lo = (SR / 400.0) as usize;
        let hi = (SR / 40.0) as usize;
        (lo..hi)
            .map(|lag| {
                let c: f32 = xs[..xs.len() - lag]
                    .iter()
                    .zip(&xs[lag..])
                    .map(|(a, b)| a * b)
                    .sum();
                c / energy
            })
            .fold(0.0, f32::max)
    }

    /// The loudest `seconds` of `xs`.
    fn loudest(xs: &[f32], seconds: f32) -> &[f32] {
        let n = (seconds * SR) as usize;
        let step = n / 4;
        let mut best = (0, 0.0f32);
        let mut at = 0;
        while at + n <= xs.len() {
            let e: f32 = xs[at..at + n].iter().map(|x| x * x).sum();
            if e > best.1 {
                best = (at, e);
            }
            at += step;
        }
        &xs[best.0..best.0 + n]
    }

    #[test]
    fn the_lord_is_the_biggest_thing_in_the_dungeon() {
        assert!(mean(SoundId::DeathLord).seconds > mean(SoundId::DeathSkeleton).seconds);
        assert!(mean(SoundId::DeathLord).low > mean(SoundId::DeathSkeleton).low);
    }

    #[test]
    fn nothing_fizzes_above_eight_kilohertz() {
        for id in CREATURES {
            for v in 0..id.variants() {
                let xs = id.render(v);
                let all: f32 = xs.iter().map(|x| x * x).sum();
                let top: f32 = highpass4(&xs, 8000.0).iter().map(|x| x * x).sum();
                // The instant a bone or a shell is struck may reach up there.
                assert!(top < 0.008 * all, "{id:?} {v}: {}", top / all);
            }
        }
    }

    #[test]
    fn the_living_have_voices_not_hisses() {
        // A hiss or a swept whistle does not repeat; a voice does.
        for id in [
            SoundId::NoticeGhoul,
            SoundId::NoticeBrute,
            SoundId::TellGhoul,
            SoundId::DeathGhoul,
            SoundId::DeathBrute,
            SoundId::WarCry,
            SoundId::NoticeBloat,
            SoundId::TellBloat,
            SoundId::SwellBloat,
            SoundId::NoticeImp,
            SoundId::TellImp,
            SoundId::DeathImp,
            SoundId::TauntImp,
        ] {
            for v in 0..id.variants() {
                let mut xs = id.render(v);
                // Its body coming down is as loud as its cry, and no voice.
                if [SoundId::DeathGhoul, SoundId::DeathBrute].contains(&id) {
                    xs.truncate((0.42 * SR) as usize);
                }
                let r = periodicity(loudest(&xs, 0.1));
                assert!(r > 0.4, "{id:?} {v}: periodicity {r}");
            }
        }
        for id in [
            SoundId::NoticeGhoul,
            SoundId::TellGhoul,
            SoundId::DeathGhoul,
        ] {
            let m = mean(id);
            assert!(m.mid > 0.6 && m.high < 0.25, "{id:?}: {m:?}");
        }
    }

    #[test]
    fn a_rat_is_small_and_high_and_soon_over() {
        for (rat, ghoul) in [
            (SoundId::NoticeRat, SoundId::NoticeGhoul),
            (SoundId::TellRat, SoundId::TellGhoul),
            (SoundId::DeathRat, SoundId::DeathGhoul),
            (SoundId::IdleRat, SoundId::IdleGhoul),
        ] {
            let (rat, ghoul) = (mean(rat), mean(ghoul));
            assert!(rat.centroid > 1.4 * ghoul.centroid, "{rat:?} {ghoul:?}");
            assert!(rat.seconds < ghoul.seconds, "{rat:?} {ghoul:?}");
            assert!(rat.low < 0.3, "{rat:?}");
        }
        // The chitter is over about when the bite lands.
        let windup = crate::combat::EnemyKind::Rat.base().windup;
        assert!(mean(SoundId::TellRat).seconds < windup + 0.1);
    }

    #[test]
    fn a_spider_is_dry_and_quick_and_never_squeaks() {
        const SPIDER: [SoundId; 5] = [
            SoundId::NoticeSpider,
            SoundId::TellSpider,
            SoundId::DartSpider,
            SoundId::DeathSpider,
            SoundId::IdleSpider,
        ];
        for id in SPIDER {
            for v in 0..id.variants() {
                // Clicks and rasps: nothing in it holds a note, as every
                // squeak of a rat's does.
                let xs = id.render(v);
                let r = periodicity(loudest(&xs, 0.08));
                assert!(r < 0.4, "{id:?} {v}: periodicity {r}");
            }
            let m = mean(id);
            assert!(m.low < 0.3 && m.seconds < 1.4, "{id:?}: {m:?}");
        }
        // The chitter is the highest of them and the crack the lowest and
        // wettest, and a skitter is over nearly as soon as the dart is.
        let [_, tell, dart, death, _] = SPIDER.map(mean);
        assert!(tell.centroid > death.centroid * 1.4, "{tell:?} {death:?}");
        assert!(dart.centroid > death.centroid, "{dart:?} {death:?}");
        assert!(dart.seconds < 0.4, "{dart:?}");
        assert!(death.mid > 0.4, "{death:?}");
        // And the chitter swells to the bite, and is over with it.
        let windup = crate::combat::EnemyKind::Spider.base().windup;
        assert!(tell.seconds < windup + 0.1, "{tell:?}");
        for v in 0..SoundId::TellSpider.variants() {
            let xs = SoundId::TellSpider.render(v);
            let third = xs.len() / 3;
            let energy = |xs: &[f32]| xs.iter().map(|x| x * x).sum::<f32>();
            assert!(energy(&xs[third..2 * third]) > 2.0 * energy(&xs[..third]));
        }
    }

    #[test]
    fn a_brace_is_its_own_warning_and_not_a_tell() {
        // The ghoul's and the brute's are voices...
        for id in [SoundId::BraceGhoul, SoundId::BraceBrute] {
            for v in 0..id.variants() {
                let xs = id.render(v);
                let r = periodicity(loudest(&xs, 0.1));
                assert!(r > 0.4, "{id:?} {v}: periodicity {r}");
            }
        }
        // ...the ghoul's rising far above its snarl before a blow, and
        // lasting longer...
        let (brace, tell) = (mean(SoundId::BraceGhoul), mean(SoundId::TellGhoul));
        assert!(brace.centroid > tell.centroid * 1.15, "{brace:?} {tell:?}");
        assert!(brace.seconds > tell.seconds + 0.15, "{brace:?} {tell:?}");
        // ...the brute's roar held longer than its heave before a blow.
        let (brace, tell) = (mean(SoundId::BraceBrute), mean(SoundId::TellHeavy));
        assert!(brace.seconds > tell.seconds + 0.15, "{brace:?} {tell:?}");
        // The lord's is steel over a breath: brighter than its voice ever is.
        let (brace, tell) = (mean(SoundId::BraceLord), mean(SoundId::TellLord));
        assert!(brace.centroid > tell.centroid * 1.3, "{brace:?} {tell:?}");
    }

    #[test]
    fn a_bloat_swells_up_to_its_burst_and_goes_with_a_wet_thump() {
        let fuse = crate::bestiary::EnemyKind::Bloat.burst().unwrap().fuse;
        for v in 0..SoundId::SwellBloat.variants() {
            let xs = SoundId::SwellBloat.render(v);
            // It breaks off as the body goes, not long before and not over
            // what follows.
            let seconds = xs.len() as f32 / SR;
            assert!((fuse - 0.2..=fuse).contains(&seconds), "{v}: {seconds}");
            // Growing all the way: a warning that says how long is left.
            let third = xs.len() / 3;
            let energy = |xs: &[f32]| xs.iter().map(|x| x * x).sum::<f32>();
            let (first, last) = (energy(&xs[..third]), energy(&xs[2 * third..]));
            assert!(last > 1.3 * first, "{v}: {first} then {last}");
        }
        let (swell, burst) = (mean(SoundId::SwellBloat), mean(SoundId::BurstBloat));
        assert!(burst.low > 0.35 && burst.low > swell.low, "{burst:?}");
        assert!(burst.high < 0.2, "{burst:?}");
    }

    #[test]
    fn a_wight_rasps_and_has_hardly_a_voice() {
        for id in [
            SoundId::NoticeWight,
            SoundId::DeathWight,
            SoundId::IdleWight,
        ] {
            for v in 0..id.variants() {
                let r = periodicity(loudest(&id.render(v), 0.1));
                assert!(r < 0.65, "{id:?} {v}: periodicity {r}");
            }
        }
        // Dry, where a bloat is wet: far higher.
        let (wight, bloat) = (mean(SoundId::NoticeWight), mean(SoundId::NoticeBloat));
        assert!(wight.centroid > 1.3 * bloat.centroid, "{wight:?} {bloat:?}");
        assert!(wight.low < 0.2 && wight.mid > 0.5, "{wight:?}");
        // Its warning is over about when the slow blow lands.
        let tell = mean(SoundId::TellWight);
        assert!((0.35..0.75).contains(&tell.seconds), "{tell:?}");
    }

    #[test]
    fn a_shield_knocks_dull_and_breaks_with_a_clang() {
        let (knock, broken) = (mean(SoundId::ShieldKnock), mean(SoundId::ShieldBreak));
        // Wood first: nothing like the ring of the player's own guard.
        assert!(knock.low + knock.mid > 0.9, "{knock:?}");
        assert!(knock.centroid < mean(SoundId::Block).centroid, "{knock:?}");
        assert!(knock.seconds < 0.4, "{knock:?}");
        // The break is the bigger thing: longer, and brighter with iron.
        assert!(
            broken.seconds > knock.seconds + 0.15,
            "{knock:?} {broken:?}"
        );
        assert!(broken.centroid > knock.centroid, "{knock:?} {broken:?}");
    }

    #[test]
    fn an_imp_is_shriller_than_a_ghoul_and_no_rat() {
        for (imp, ghoul) in [
            (SoundId::NoticeImp, SoundId::NoticeGhoul),
            (SoundId::TellImp, SoundId::TellGhoul),
            (SoundId::DeathImp, SoundId::DeathGhoul),
            (SoundId::IdleImp, SoundId::IdleGhoul),
        ] {
            let (imp, ghoul) = (mean(imp), mean(ghoul));
            assert!(imp.centroid > 1.15 * ghoul.centroid, "{imp:?} {ghoul:?}");
            assert!(imp.low < 0.3, "{imp:?}");
        }
        assert!(mean(SoundId::NoticeImp).centroid < mean(SoundId::NoticeRat).centroid);
        // A cackle comes in bursts: loud and all but silent by turns, four
        // times over at the least.
        for v in 0..SoundId::NoticeImp.variants() {
            let xs = SoundId::NoticeImp.render(v);
            let loud: Vec<f32> = xs
                .chunks((0.015 * SR) as usize)
                .map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt())
                .collect();
            let top = loud.iter().copied().fold(0.0, f32::max);
            let (mut bursts, mut up) = (0, false);
            for x in loud {
                if !up && x > 0.25 * top {
                    (bursts, up) = (bursts + 1, true);
                } else if x < 0.12 * top {
                    up = false;
                }
            }
            assert!(bursts >= 4, "{v}: {bursts} bursts");
        }
    }

    #[test]
    fn an_imp_s_fire_gathers_up_to_the_throw_and_lands_with_a_whump() {
        for v in 0..SoundId::GatherImp.variants() {
            let xs = SoundId::GatherImp.render(v);
            let third = xs.len() / 3;
            let energy = |xs: &[f32]| xs.iter().map(|x| x * x).sum::<f32>();
            let (first, last) = (energy(&xs[..third]), energy(&xs[2 * third..]));
            assert!(last > 2.0 * first, "{v}: {first} then {last}");
        }
        let (gather, lands) = (mean(SoundId::GatherImp), mean(SoundId::GobLands));
        // Soft and heavy: the weight of it below, nothing sharp on top, and
        // a tail of it burning after.
        assert!(lands.low > 0.35 && lands.low > gather.low, "{lands:?}");
        assert!(lands.high < 0.15, "{lands:?}");
        assert!(lands.seconds > gather.seconds, "{lands:?}");
    }

    #[test]
    fn an_imp_blinks_with_a_breath_in_a_pop_and_a_jeer() {
        let energy = |xs: &[f32]| xs.iter().map(|x| x * x).sum::<f32>();
        let windup = crate::combat::EnemyKind::Imp.blink().unwrap().windup;
        for v in 0..SoundId::DrawInImp.variants() {
            // Drawn in: growing to where it goes, and cut off there.
            let xs = SoundId::DrawInImp.render(v);
            let seconds = xs.len() as f32 / SR;
            assert!(
                (windup - 0.03..windup + 0.03).contains(&seconds),
                "{v}: {seconds}"
            );
            let third = xs.len() / 3;
            let (first, last) = (energy(&xs[..third]), energy(&xs[2 * third..]));
            assert!(last > 2.0 * first, "{v}: {first} then {last}");
        }
        let [drawn, gone, taunt] =
            [SoundId::DrawInImp, SoundId::GoneImp, SoundId::TauntImp].map(mean);
        // The pop is small and dull, and lower than anything it says.
        assert!(gone.seconds < 0.25 && gone.high < 0.02, "{gone:?}");
        assert!(gone.centroid < 0.4 * drawn.centroid, "{gone:?} {drawn:?}");
        assert!(gone.centroid < 0.4 * taunt.centroid, "{gone:?} {taunt:?}");
        // The jeer is soon over, shrill, and high enough to be found by ear.
        assert!((0.5..0.85).contains(&taunt.seconds), "{taunt:?}");
        assert!(taunt.low < 0.1 && taunt.centroid > 1000.0, "{taunt:?}");
        for v in 0..SoundId::TauntImp.variants() {
            let xs = SoundId::TauntImp.render(v);
            let at = |t: f32| (t * SR) as usize;
            // The crack comes first and at once, and has all but gone before
            // the voice starts.
            let crack = energy(&xs[..at(0.015)]) / 0.015;
            let gap = energy(&xs[at(0.03)..at(0.045)]) / 0.015;
            assert!(crack > 8.0 * gap, "{v}: {crack} then {gap}");
            // It ends on two notes sung out without a break between them,
            // where a cackle is caught breaths all the way.
            let held = |xs: &[f32]| {
                let loud: Vec<f32> = xs[xs.len() * 11 / 20..xs.len() * 17 / 20]
                    .chunks_exact(at(0.015))
                    .map(|c| energy(c).sqrt())
                    .collect();
                let top = loud.iter().copied().fold(0.0, f32::max);
                loud.iter().copied().fold(top, f32::min) / top
            };
            let (jeer, cackle) = (held(&xs), held(&SoundId::NoticeImp.render(v)));
            assert!(jeer > 0.12 && cackle < 0.06, "{v}: {jeer} and {cackle}");
        }
    }

    #[test]
    fn a_gaoler_is_a_man_s_voice_low_behind_iron() {
        for id in [
            SoundId::NoticeGaoler,
            SoundId::TellGaoler,
            SoundId::DeathGaoler,
        ] {
            let held: f32 = (0..id.variants())
                .map(|v| {
                    // Up to where his body comes down, louder than his cry.
                    let xs = id.render(v);
                    let cry = xs.len().min((0.58 * SR) as usize);
                    periodicity(loudest(&xs[..cry], 0.1))
                })
                .sum();
            let r = held / id.variants() as f32;
            assert!(r > 0.4, "{id:?}: periodicity {r}");
            let m = mean(id);
            assert!(m.high < 0.2, "{id:?}: {m:?}");
        }
        // Darker than the ghoul, and nothing like as long as the brute.
        let (his, ghoul) = (mean(SoundId::NoticeGaoler), mean(SoundId::NoticeGhoul));
        assert!(his.centroid < ghoul.centroid, "{his:?} {ghoul:?}");
        assert!(his.seconds < mean(SoundId::NoticeBrute).seconds);
    }

    #[test]
    fn a_hook_is_whirled_up_to_its_throw_and_rings_when_it_falls() {
        for v in 0..SoundId::HookWhirl.variants() {
            let xs = SoundId::HookWhirl.render(v);
            // Growing all the way: a warning that says how long is left.
            let third = xs.len() / 3;
            let energy = |xs: &[f32]| xs.iter().map(|x| x * x).sum::<f32>();
            let (first, last) = (energy(&xs[..third]), energy(&xs[2 * third..]));
            assert!(last > 2.0 * first, "{v}: {first} then {last}");
        }
        let [whirl, throw, bite, fall] = [
            SoundId::HookWhirl,
            SoundId::HookThrow,
            SoundId::HookBite,
            SoundId::HookFall,
        ]
        .map(mean);
        // Air, then chain, then a blow with weight in it; and on stone,
        // iron.
        assert!(whirl.centroid < throw.centroid, "{whirl:?} {throw:?}");
        assert!(bite.low > fall.low + 0.05, "{bite:?} {fall:?}");
        assert!(fall.centroid > bite.centroid, "{bite:?} {fall:?}");
        for m in [whirl, throw, bite, fall] {
            assert!(m.high < 0.3 && m.seconds < 1.4, "{m:?}");
        }
    }

    #[test]
    fn a_crash_is_heavy_a_scrabble_light_and_a_rush_air() {
        let (crash, scrabble, rush) = (
            mean(SoundId::Crash),
            mean(SoundId::Scrabble),
            mean(SoundId::Rush),
        );
        assert!(
            crash.low > 0.5 && crash.low > scrabble.low + 0.2,
            "{crash:?}"
        );
        assert!(scrabble.centroid > crash.centroid * 2.0, "{scrabble:?}");
        assert!(scrabble.seconds < 0.5, "{scrabble:?}");
        assert!((0.5..1.0).contains(&rush.seconds), "{rush:?}");
        assert!(rush.high < 0.1, "{rush:?}");
    }

    #[test]
    fn a_war_cry_is_a_bellow_out_of_the_chest() {
        let cry = mean(SoundId::WarCry);
        let hurt = mean(SoundId::PlayerHurt);
        // Held far longer than a grunt, and a voice through and through.
        assert!((0.7..1.2).contains(&cry.seconds), "{cry:?}");
        assert!(cry.seconds > hurt.seconds + 0.4, "{cry:?}");
        // An open, rough shout: most of it in the voice's own band, a
        // chest under it, nothing hissing.
        assert!(cry.mid > 0.5 && cry.high < 0.25, "{cry:?}");
        assert!(cry.low > 0.03, "{cry:?}");
        assert!((400.0..1500.0).contains(&cry.centroid), "{cry:?}");
    }

    #[test]
    fn a_skeleton_falls_apart_in_dry_clatter() {
        let m = mean(SoundId::DeathSkeleton);
        assert!((900.0..2200.0).contains(&m.centroid), "{m:?}");
        assert!((1.0..1.6).contains(&m.seconds), "{m:?}");
    }
}
