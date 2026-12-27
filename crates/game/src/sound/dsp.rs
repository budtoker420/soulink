//! The building blocks every sound is made from: noise, filters, modal
//! resonators, plucked strings, sweeps, envelopes, and the clean-up every
//! finished buffer goes through. All offline: nothing here runs per frame.

use std::f32::consts::{PI, TAU};

use crate::rng::Rng;

/// Samples per second every sound is rendered at. The mixer resamples to
/// whatever the device runs at.
pub const RATE: u32 = 48_000;
pub const SR: f32 = RATE as f32;
/// Nothing is rendered above this: keeps every source clear of aliasing.
const NYQUIST_GUARD: f32 = 0.45 * SR;

/// Samples in `seconds`.
pub fn samples(seconds: f32) -> usize {
    (seconds.max(0.0) * SR).round() as usize
}

/// Seconds at sample `i`.
pub fn time(i: usize) -> f32 {
    i as f32 / SR
}

/// A seeded source of randomness for one variant of one sound.
pub struct Dice(Rng);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(Rng::for_floor(seed, 0, 0x50_0D))
    }

    /// White noise in -1..1.
    pub fn white(&mut self) -> f32 {
        self.0.unit() * 2.0 - 1.0
    }

    /// Uniform in `lo..hi`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        self.0.range(lo, hi)
    }

    /// `x` nudged by up to `frac` of itself either way.
    pub fn vary(&mut self, x: f32, frac: f32) -> f32 {
        x * (1.0 + self.range(-frac, frac))
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.0.chance(p)
    }

    /// Uniform in `lo..=hi`.
    pub fn int(&mut self, lo: u32, hi: u32) -> u32 {
        self.0.int(lo, hi)
    }
}

/// `n` samples of white noise.
pub fn noise(dice: &mut Dice, n: usize) -> Vec<f32> {
    (0..n).map(|_| dice.white()).collect()
}

/// `n` samples of pink noise: equal energy in every octave, so far less
/// hiss than white for the same weight. Peaks stay inside about -1..1.
/// The stuff of air, cloth and breath.
pub fn pink(dice: &mut Dice, n: usize) -> Vec<f32> {
    // Paul Kellet's three-pole approximation: within half a decibel of a
    // true 3 dB per octave slope across the audible band.
    let (mut b0, mut b1, mut b2) = (0.0f32, 0.0f32, 0.0f32);
    (0..n)
        .map(|_| {
            let w = dice.white();
            b0 = 0.99765 * b0 + w * 0.099_046;
            b1 = 0.963 * b1 + w * 0.296_516_4;
            b2 = 0.57 * b2 + w * 1.052_691_3;
            (b0 + b1 + b2 + w * 0.1848) * 0.11
        })
        .collect()
}

/// `n` samples of brown noise: 6 dB per octave down, all rumble and no
/// hiss. Peaks stay inside about -1..1. The stuff of stone and weight.
pub fn brown(dice: &mut Dice, n: usize) -> Vec<f32> {
    let mut y = 0.0f32;
    (0..n)
        .map(|_| {
            // A leaky integrator: the leak keeps it from wandering off.
            y = 0.997 * y + 0.05 * dice.white();
            y * 0.5
        })
        .collect()
}

/// A biquad filter (the RBJ cookbook forms). Coefficients can be changed
/// every sample for sweeps; the state carries over.
#[derive(Debug, Clone, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    LowPass,
    HighPass,
    /// Band-pass with 0 dB at the centre.
    BandPass,
}

impl Biquad {
    pub fn new(shape: Shape, freq: f32, q: f32) -> Self {
        let mut f = Self::default();
        f.set(shape, freq, q);
        f
    }

    pub fn set(&mut self, shape: Shape, freq: f32, q: f32) {
        let freq = freq.clamp(10.0, NYQUIST_GUARD);
        let w = TAU * freq / SR;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q.max(0.05));
        let (b0, b1, b2) = match shape {
            Shape::LowPass => ((1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0),
            Shape::HighPass => ((1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0),
            Shape::BandPass => (alpha, 0.0, -alpha),
        };
        let a0 = 1.0 + alpha;
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = -2.0 * cos / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub fn tick(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.abs() < 1e-25 { 0.0 } else { y };
        y
    }
}

/// Runs `xs` through a fixed filter.
pub fn filter(xs: &[f32], shape: Shape, freq: f32, q: f32) -> Vec<f32> {
    let mut f = Biquad::new(shape, freq, q);
    xs.iter().map(|&x| f.tick(x)).collect()
}

/// Runs `xs` through a band from `lo` to `hi` Hz (a high-pass then a
/// low-pass, each a gentle second order).
pub fn band(xs: &[f32], lo: f32, hi: f32) -> Vec<f32> {
    filter(
        &filter(xs, Shape::HighPass, lo, 0.7),
        Shape::LowPass,
        hi,
        0.7,
    )
}

/// The two stages of a fourth-order Butterworth filter, as biquad Qs.
const BUTTERWORTH_4: [f32; 2] = [0.541_196, 1.306_563];

/// Runs `xs` through a steep (24 dB per octave) low-pass at `freq` Hz.
/// The gentle [`filter`] lets a good deal of hiss through above its
/// cutoff; this does not.
pub fn lowpass4(xs: &[f32], freq: f32) -> Vec<f32> {
    BUTTERWORTH_4
        .iter()
        .fold(xs.to_vec(), |ys, &q| filter(&ys, Shape::LowPass, freq, q))
}

/// Runs `xs` through a steep (24 dB per octave) high-pass at `freq` Hz.
pub fn highpass4(xs: &[f32], freq: f32) -> Vec<f32> {
    BUTTERWORTH_4
        .iter()
        .fold(xs.to_vec(), |ys, &q| filter(&ys, Shape::HighPass, freq, q))
}

/// Runs `xs` through a band from `lo` to `hi` Hz with steep (24 dB per
/// octave) edges.
pub fn band4(xs: &[f32], lo: f32, hi: f32) -> Vec<f32> {
    lowpass4(&highpass4(xs, lo), hi)
}

/// Runs `xs` through a filter whose centre moves: `freq(t)` and `q(t)` are
/// asked every sample.
pub fn sweep(
    xs: &[f32],
    shape: Shape,
    freq: impl Fn(f32) -> f32,
    q: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let mut f = Biquad::default();
    xs.iter()
        .enumerate()
        .map(|(i, &x)| {
            let t = time(i);
            f.set(shape, freq(t), q(t));
            f.tick(x)
        })
        .collect()
}

/// One mode of a struck object: a two-pole resonator whose impulse response
/// is a sine at `freq` decaying to -60 dB in `t60` seconds, peak `amp`.
#[derive(Debug, Clone)]
pub struct Mode {
    a1: f32,
    a2: f32,
    gain: f32,
    y1: f32,
    y2: f32,
}

impl Mode {
    pub fn new(freq: f32, t60: f32, amp: f32) -> Self {
        let w = TAU * freq.clamp(10.0, NYQUIST_GUARD) / SR;
        let r = (-6.91 / (t60.max(0.001) * SR)).exp();
        Self {
            a1: 2.0 * r * w.cos(),
            a2: -r * r,
            gain: amp * w.sin(),
            y1: 0.0,
            y2: 0.0,
        }
    }

    pub fn tick(&mut self, x: f32) -> f32 {
        let y = self.gain * x + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = if y.abs() < 1e-25 { 0.0 } else { y };
        y
    }
}

/// A mode: frequency in Hz, seconds to -60 dB, and amplitude.
pub type Partial = (f32, f32, f32);

/// Excites a bank of modes with `excitation` and lets them ring for
/// `seconds`. Modes above the guard band are left out so nothing aliases.
pub fn modal(excitation: &[f32], partials: &[Partial], seconds: f32) -> Vec<f32> {
    let n = samples(seconds).max(excitation.len());
    let mut out = vec![0.0; n];
    for &(freq, t60, amp) in partials {
        if !(freq > 20.0 && freq < NYQUIST_GUARD) {
            continue;
        }
        let mut m = Mode::new(freq, t60, amp);
        for (i, o) in out.iter_mut().enumerate() {
            *o += m.tick(excitation.get(i).copied().unwrap_or(0.0));
        }
    }
    out
}

/// The strike that sets a struck object ringing: a short noise burst under
/// a raised-cosine pulse, `width` seconds wide, low-passed at `bright` Hz.
/// Narrow and bright is a hard hit; wide and dark a soft one.
pub fn strike(dice: &mut Dice, width: f32, bright: f32) -> Vec<f32> {
    let n = samples(width).max(2);
    let raw: Vec<f32> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (TAU * i as f32 / (n - 1) as f32).cos();
            w * (0.6 * dice.white() + if i < n / 2 { 0.5 } else { -0.2 })
        })
        .collect();
    let mut out = filter(&raw, Shape::LowPass, bright, 0.7);
    // Room for the filter to finish its response.
    out.resize(n + samples(0.002), 0.0);
    out
}

/// A sine whose pitch glides from `f0` to `f1` with time constant `glide`,
/// shaped by `env(t)`. The low end under heavy hits is this, 120 to 45 Hz.
pub fn glide(seconds: f32, f0: f32, f1: f32, glide: f32, env: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..samples(seconds))
        .map(|i| {
            let t = time(i);
            let f = f1 + (f0 - f1) * (-t / glide).exp();
            phase = (phase + TAU * f / SR) % TAU;
            phase.sin() * env(t)
        })
        .collect()
}

/// A quick rise over `attack` seconds, then a decay with time constant `tau`.
pub fn ad(t: f32, attack: f32, tau: f32) -> f32 {
    if t < attack {
        let x = t / attack;
        x * x * (3.0 - 2.0 * x)
    } else {
        (-(t - attack) / tau).exp()
    }
}

/// A smooth bump: 0 at `start`, 1 at `peak`, back to 0 at `end`.
pub fn bump(t: f32, start: f32, peak: f32, end: f32) -> f32 {
    if t <= start || t >= end {
        0.0
    } else if t < peak {
        let x = (t - start) / (peak - start);
        (0.5 - 0.5 * (PI * x).cos()).powf(1.5)
    } else {
        let x = (t - peak) / (end - peak);
        (0.5 + 0.5 * (PI * x).cos()).powf(1.5)
    }
}

/// Noise that wanders smoothly: random values every `step` seconds,
/// joined by cosine easing. For tremolo and slow movement.
pub fn wander(dice: &mut Dice, seconds: f32, step: f32) -> Vec<f32> {
    let n = samples(seconds);
    let knots = (seconds / step).ceil() as usize + 2;
    let pts: Vec<f32> = (0..knots).map(|_| dice.white()).collect();
    (0..n)
        .map(|i| {
            let u = time(i) / step;
            let k = u.floor() as usize;
            let f = u - k as f32;
            let e = 0.5 - 0.5 * (PI * f).cos();
            pts[k] * (1.0 - e) + pts[(k + 1).min(knots - 1)] * e
        })
        .collect()
}

/// A plucked string by Karplus-Strong: a delay line one period long, fed
/// a burst of filtered noise, averaged and damped round the loop.
/// `bright` (0..1) is how hard and near the bridge it was plucked;
/// `t60` how long it rings.
pub fn pluck(dice: &mut Dice, freq: f32, seconds: f32, bright: f32, t60: f32) -> Vec<f32> {
    let period = SR / freq.clamp(30.0, 4000.0);
    // The loop is the line, half a sample of averaging, and a first-order
    // allpass that tunes the fraction left over (kept in 0.1..1.1, where
    // the allpass is well behaved).
    let len = (period - 0.6).floor().max(2.0) as usize;
    let frac = period - 0.5 - len as f32;
    let ap = (1.0 - frac) / (1.0 + frac);
    let mut line: Vec<f32> = {
        let raw = noise(dice, len.max(2));
        filter(&raw, Shape::LowPass, 600.0 + 9000.0 * bright, 0.7)
    };
    let mean = line.iter().sum::<f32>() / line.len() as f32;
    line.iter_mut().for_each(|x| *x -= mean);
    // Loss per trip round the loop, for the asked decay.
    let loss = (-6.91 / (t60.max(0.01) * freq)).exp();
    let mut out = Vec::with_capacity(samples(seconds));
    let (mut idx, mut last, mut ap_x, mut ap_y) = (0, 0.0f32, 0.0f32, 0.0f32);
    for _ in 0..samples(seconds) {
        let cur = line[idx];
        let avg = 0.5 * (cur + last);
        last = cur;
        let y = ap * avg + ap_x - ap * ap_y;
        ap_x = avg;
        ap_y = y;
        line[idx] = y * loss;
        idx = (idx + 1) % line.len();
        out.push(cur);
    }
    out
}

/// Multiplies `xs` by `env(t)`.
pub fn shape(xs: &mut [f32], env: impl Fn(f32) -> f32) {
    for (i, x) in xs.iter_mut().enumerate() {
        *x *= env(time(i));
    }
}

/// Peak absolute value.
pub fn peak(xs: &[f32]) -> f32 {
    xs.iter().fold(0.0, |a, x| a.max(x.abs()))
}

/// Scales `xs` so its peak is `to`.
pub fn normalize(xs: &mut [f32], to: f32) {
    let p = peak(xs);
    if p > 1e-9 {
        let k = to / p;
        xs.iter_mut().for_each(|x| *x *= k);
    }
}

/// A layered sound under construction: layers are added at offsets, each
/// first normalised to peak 1 so the gains given are the balance.
#[derive(Debug, Default, Clone)]
pub struct Layers {
    pub buf: Vec<f32>,
}

impl Layers {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `layer`, normalised to peak 1 then scaled by `gain`, starting
    /// `at` seconds in.
    pub fn add(&mut self, layer: &[f32], at: f32, gain: f32) -> &mut Self {
        let p = peak(layer);
        if p < 1e-9 {
            return self;
        }
        self.add_raw(layer, at, gain / p)
    }

    /// Adds `layer` scaled by `gain` as it is, starting `at` seconds in.
    pub fn add_raw(&mut self, layer: &[f32], at: f32, gain: f32) -> &mut Self {
        let start = samples(at);
        if self.buf.len() < start + layer.len() {
            self.buf.resize(start + layer.len(), 0.0);
        }
        for (o, &x) in self.buf[start..].iter_mut().zip(layer) {
            *o += x * gain;
        }
        self
    }
}

/// Drives `xs` into soft saturation, peaking at 1: 1 only warms it, 4 is
/// thick. The peaks round off and the body comes up under them, so a blow
/// is dense instead of a thin spike: louder to the ear for the same peak.
pub fn drive(xs: &mut [f32], amount: f32) {
    normalize(xs, 1.0);
    let full = amount.max(0.01).tanh();
    for x in xs.iter_mut() {
        *x = (*x * amount).tanh() / full;
    }
}

/// The instant of contact: a burst of noise between `lo` and `hi` Hz that
/// starts at full and dies with time constant `tau`. A few milliseconds of
/// it may reach far higher than any lasting sound here should: that is what
/// makes a blow read as sharp and near, and it is over before it is hiss.
pub fn snap(dice: &mut Dice, tau: f32, lo: f32, hi: f32) -> Vec<f32> {
    let mut raw = noise(dice, samples(tau * 7.0));
    shape(&mut raw, |t| (-t / tau).exp());
    // Room for the filters to finish.
    raw.resize(raw.len() + samples(0.004), 0.0);
    band4(&raw, lo, hi)
}

/// Many small things, each a tick of its own: grit underfoot, mail, rubble,
/// splinters. Ticks come at random over `seconds`, about `rate` a second
/// where `env(t)` is 1, each a small solid thing struck once: it rings at a
/// pitch of its own somewhere from `lo` to `hi` Hz, dying with time constant
/// `tau`. Bits of noise in their place add up to hiss.
pub fn grains(
    dice: &mut Dice,
    seconds: f32,
    rate: f32,
    (lo, hi): (f32, f32),
    tau: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let len = samples(tau * 7.0).max(8);
    let mut out = vec![0.0; samples(seconds) + len];
    // A few samples of push: a harder one would click.
    let hit = [0.25, 0.75, 0.75, 0.25];
    let mut t = dice.range(0.0, 1.0) / rate;
    while t < seconds {
        let level = env(t).max(0.0);
        if dice.chance(level.min(1.0)) {
            let pitch = lo * (hi / lo).powf(dice.range(0.0, 1.0));
            let gain = level * dice.range(0.25, 1.0);
            let mut low = Mode::new(pitch, 6.91 * tau, gain);
            let mut high = Mode::new(pitch * dice.range(1.5, 2.1), 4.0 * tau, 0.5 * gain);
            let start = samples(t);
            for (i, o) in out[start..].iter_mut().take(len).enumerate() {
                let x = hit.get(i).copied().unwrap_or(0.0);
                *o += low.tick(x) + high.tick(x);
            }
        }
        t += dice.range(0.3, 1.7) / rate;
    }
    out
}

/// Seconds of fade at the start and end of every finished sound.
pub const FADE_IN: f32 = 0.002;
pub const FADE_OUT: f32 = 0.005;
/// A tail quieter than this, against the peak, is cut (-66 dB).
const TAIL_FLOOR: f32 = 5e-4;

/// The clean-up every sound goes through: DC removed, the inaudible end of
/// its tail trimmed, faded in and out so it cannot click, and scaled to
/// peak at `level` (below full scale, for headroom).
pub fn finish(mut xs: Vec<f32>, level: f32) -> Vec<f32> {
    if xs.is_empty() {
        return xs;
    }
    // DC: a one-pole high-pass at 12 Hz.
    let pole = (-TAU * 12.0 / SR).exp();
    let (mut last_in, mut last_out) = (0.0f32, 0.0f32);
    for x in xs.iter_mut() {
        let y = *x - last_in + pole * last_out;
        last_in = *x;
        last_out = y;
        *x = y;
    }
    // Trim the tail where it has fallen past hearing.
    let p = peak(&xs);
    if p > 0.0 {
        let keep = xs
            .iter()
            .rposition(|x| x.abs() > p * TAIL_FLOOR)
            .map_or(xs.len(), |i| i + 1 + samples(0.01));
        xs.truncate(keep.min(xs.len()));
    }
    let n = xs.len();
    let fade_in = samples(FADE_IN).min(n / 2);
    let fade_out = samples(FADE_OUT).min(n / 2);
    for i in 0..fade_in {
        xs[i] *= 0.5 - 0.5 * (PI * i as f32 / fade_in as f32).cos();
    }
    for i in 0..fade_out {
        let k = n - 1 - i;
        xs[k] *= 0.5 - 0.5 * (PI * i as f32 / fade_out as f32).cos();
    }
    normalize(&mut xs, level);
    xs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Energy of `xs` at `freq` Hz, by correlation.
    fn energy_at(xs: &[f32], freq: f32) -> f32 {
        let (mut re, mut im) = (0.0f32, 0.0f32);
        for (i, &x) in xs.iter().enumerate() {
            let w = TAU * freq * time(i);
            re += x * w.cos();
            im += x * w.sin();
        }
        (re * re + im * im).sqrt() / xs.len() as f32
    }

    #[test]
    fn a_mode_rings_at_its_pitch_and_decays_on_time() {
        let mut impulse = vec![0.0; 10];
        impulse[0] = 1.0;
        let out = modal(&impulse, &[(440.0, 0.5, 1.0)], 1.0);
        assert!((peak(&out) - 1.0).abs() < 0.05, "peak {}", peak(&out));
        // About -60 dB at its t60.
        let at = samples(0.5);
        let late = peak(&out[at..at + 200]);
        assert!(late < 2e-3 && late > 2e-4, "{late}");
        assert!(energy_at(&out, 440.0) > 10.0 * energy_at(&out, 600.0));
        // Above the guard band, nothing.
        assert_eq!(peak(&modal(&impulse, &[(30_000.0, 0.5, 1.0)], 0.1)), 0.0);
    }

    #[test]
    fn filters_pass_and_stop_where_they_should() {
        let tone = |f: f32| -> Vec<f32> {
            (0..samples(0.2))
                .map(|i| (TAU * f * time(i)).sin())
                .collect()
        };
        let lp = |f: f32| peak(&filter(&tone(f), Shape::LowPass, 1000.0, 0.7)[2000..]);
        assert!(lp(100.0) > 0.9 && lp(8000.0) < 0.05);
        let hp = |f: f32| peak(&filter(&tone(f), Shape::HighPass, 1000.0, 0.7)[2000..]);
        assert!(hp(8000.0) > 0.9 && hp(100.0) < 0.05);
        let bp = |f: f32| peak(&filter(&tone(f), Shape::BandPass, 1000.0, 4.0)[4000..]);
        assert!(bp(1000.0) > 0.9 && bp(250.0) < 0.1 && bp(4000.0) < 0.1);
    }

    #[test]
    fn coloured_noise_is_darker_than_white_and_stays_in_range() {
        let n = samples(2.0);
        let top = |xs: &[f32]| {
            let all: f32 = xs.iter().map(|x| x * x).sum();
            let high: f32 = highpass4(xs, 4000.0).iter().map(|x| x * x).sum();
            high / all
        };
        let white = top(&noise(&mut Dice::new(1), n));
        let p = pink(&mut Dice::new(1), n);
        let b = brown(&mut Dice::new(1), n);
        assert!(top(&p) < 0.5 * white, "pink {} white {white}", top(&p));
        assert!(top(&b) < 0.05 * top(&p), "brown {}", top(&b));
        for (name, xs) in [("pink", &p), ("brown", &b)] {
            let worst = peak(xs);
            assert!(worst < 1.0 && worst > 0.2, "{name}: peak {worst}");
            let mean = xs.iter().sum::<f32>() / n as f32;
            assert!(mean.abs() < 0.1, "{name}: mean {mean}");
        }
    }

    #[test]
    fn steep_filters_cut_harder_than_gentle_ones() {
        let tone = |f: f32| -> Vec<f32> {
            (0..samples(0.2))
                .map(|i| (TAU * f * time(i)).sin())
                .collect()
        };
        let lp = |f: f32| peak(&lowpass4(&tone(f), 1000.0)[4000..]);
        assert!(lp(200.0) > 0.95 && lp(4000.0) < 0.01, "{}", lp(4000.0));
        let hp = |f: f32| peak(&highpass4(&tone(f), 1000.0)[4000..]);
        assert!(hp(5000.0) > 0.95 && hp(250.0) < 0.01, "{}", hp(250.0));
        let bp = |f: f32| peak(&band4(&tone(f), 500.0, 2000.0)[4000..]);
        assert!(bp(1000.0) > 0.9 && bp(100.0) < 0.01 && bp(10_000.0) < 0.01);
    }

    #[test]
    fn a_plucked_string_sounds_its_note() {
        let mut dice = Dice::new(3);
        let s = pluck(&mut dice, 220.0, 0.5, 0.5, 0.4);
        let tail = &s[samples(0.1)..];
        let on = energy_at(tail, 220.0);
        assert!(on > 5.0 * energy_at(tail, 160.0), "{on}");
        assert!(on > 5.0 * energy_at(tail, 300.0));
        assert!(s.iter().all(|x| x.is_finite()));
        assert!(peak(&s[samples(0.45)..]) < 0.2 * peak(&s));
    }

    #[test]
    fn glides_stay_finite_and_in_band() {
        let g = glide(0.3, 120.0, 45.0, 0.08, |t| ad(t, 0.002, 0.1));
        assert!(g.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        let early = energy_at(&g[..samples(0.03)], 115.0);
        let late = energy_at(&g[samples(0.2)..], 47.0);
        assert!(early > 0.0 && late > 0.0);
    }

    #[test]
    fn driving_a_sound_makes_it_denser_for_the_same_peak() {
        let mut xs = glide(0.2, 200.0, 100.0, 0.1, |t| ad(t, 0.002, 0.03));
        normalize(&mut xs, 1.0);
        let rms = |xs: &[f32]| (xs.iter().map(|x| x * x).sum::<f32>() / xs.len() as f32).sqrt();
        let before = rms(&xs);
        drive(&mut xs, 3.0);
        assert!(peak(&xs) <= 1.0 + 1e-5);
        assert!(rms(&xs) > 1.4 * before, "{} {before}", rms(&xs));
        let mut silence = vec![0.0; 8];
        drive(&mut silence, 3.0);
        assert_eq!(silence, vec![0.0; 8]);
    }

    #[test]
    fn a_snap_is_bright_and_over_at_once_and_grains_follow_their_envelope() {
        let s = snap(&mut Dice::new(4), 0.002, 2000.0, 12_000.0);
        assert!(peak(&s[samples(0.012)..]) < 0.05 * peak(&s));
        let g = grains(
            &mut Dice::new(4),
            0.4,
            300.0,
            (1000.0, 5000.0),
            0.002,
            |t| {
                if t < 0.2 { 1.0 } else { 0.0 }
            },
        );
        assert!(g.iter().all(|x| x.is_finite()));
        assert!(peak(&g[..samples(0.2)]) > 0.05);
        assert_eq!(peak(&g[samples(0.24)..]), 0.0);
    }

    #[test]
    fn finishing_fades_trims_and_levels() {
        let mut dice = Dice::new(9);
        let mut raw = noise(&mut dice, samples(0.5));
        raw.extend(vec![0.0; samples(1.0)]);
        raw.iter_mut().for_each(|x| *x += 0.3);
        let out = finish(raw, 0.8);
        assert!((peak(&out) - 0.8).abs() < 1e-5);
        assert!(
            out.len() < samples(0.6),
            "silence not trimmed: {}",
            out.len()
        );
        assert_eq!(out[0], 0.0);
        assert!(out[out.len() - 1].abs() < 1e-4);
        let mean = out.iter().sum::<f32>() / out.len() as f32;
        assert!(mean.abs() < 0.03, "DC left: {mean}");
        assert!(finish(Vec::new(), 0.8).is_empty());
    }

    #[test]
    fn dice_are_deterministic() {
        let a: Vec<f32> = noise(&mut Dice::new(5), 100);
        let b: Vec<f32> = noise(&mut Dice::new(5), 100);
        let c: Vec<f32> = noise(&mut Dice::new(6), 100);
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert!(a.iter().all(|x| (-1.0..1.0).contains(x)));
    }
}
