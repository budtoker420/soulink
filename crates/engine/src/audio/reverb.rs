//! One shared reverb for every voice: a dark stone room that sits behind
//! the dry sound. What goes in is band-limited (the room is fed neither boom
//! nor hiss), held back a moment, and smeared by a chain of short allpasses
//! so the first reflections are already dense; then it rings in a feedback
//! delay network: eight delay lines whose outputs are mixed into each
//! other's inputs through a Hadamard matrix, each line losing a little level
//! and much of its top on every trip. Every echo is spread over every line,
//! so the echoes thicken into a smooth, noise-like tail with no flutter and
//! no metallic ring, for less work than the pair of eight-comb Freeverbs
//! this replaced.

/// Delay line lengths in samples at 48 kHz: 21 to 48 ms, prime, so no two
/// share a period.
const LINES: [usize; 8] = [1009, 1151, 1327, 1493, 1693, 1879, 2081, 2297];
/// The input diffusers: lengths in samples at 48 kHz and their gains.
const DIFFUSERS: [(usize, f32); 4] = [(229, 0.75), (173, 0.75), (607, 0.7), (443, 0.7)];
/// Seconds for the low and middle of the tail to fall 60 dB: a stone room,
/// big enough to answer, not so big it washes the fight out.
const DECAY: f32 = 1.2;
/// Seconds for the very top of the tail (at half the sample rate, with the
/// band between eased from one to the other) to fall 60 dB: it dies several
/// times faster than the middle, as it does off stone and in air, so the
/// tail darkens as it fades.
const DECAY_TOP: f32 = 0.15;
/// Seconds before the first reflection arrives.
const PRE_DELAY: f32 = 0.015;
/// Scales the input so a full send sits under the dry sound.
const INPUT_GAIN: f32 = 0.16;
/// Low and high edges of the band the room is fed, in Hz.
const SEND_HIGHPASS: f32 = 200.0;
const SEND_LOWPASS: f32 = 3000.0;

/// A Schroeder allpass: smears without colouring.
#[derive(Debug)]
struct Allpass {
    buf: Vec<f32>,
    idx: usize,
    gain: f32,
}

impl Allpass {
    fn new(len: usize, gain: f32) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            idx: 0,
            gain,
        }
    }

    fn tick(&mut self, input: f32) -> f32 {
        let delayed = self.buf[self.idx];
        let mut stored = input + delayed * self.gain;
        if stored.abs() < 1e-20 {
            stored = 0.0;
        }
        self.buf[self.idx] = stored;
        self.idx += 1;
        if self.idx == self.buf.len() {
            self.idx = 0;
        }
        delayed - stored * self.gain
    }
}

/// One line of the network.
#[derive(Debug)]
struct Line {
    buf: Vec<f32>,
    idx: usize,
    /// The loss on each trip: a one-pole low-pass `y = b x + a y'` whose
    /// gain at the bottom and at the top are what the line's length needs
    /// for [`DECAY`] and [`DECAY_TOP`], so every line, long or short, dies
    /// away at the same pace at every pitch (Jot's design).
    a: f32,
    b: f32,
    lp: f32,
}

impl Line {
    fn new(len: usize, rate: f32, decay: f32, top: f32) -> Self {
        let len = len.max(1);
        let keep = |decay: f32| 10f32.powf(-3.0 * len as f32 / (decay * rate));
        let (bottom, top) = (keep(decay), keep(top));
        let a = (bottom - top) / (bottom + top);
        Self {
            buf: vec![0.0; len],
            idx: 0,
            a,
            b: bottom * (1.0 - a),
            lp: 0.0,
        }
    }

    /// What comes out of the line now.
    fn read(&self) -> f32 {
        self.buf[self.idx]
    }

    /// Feeds `x` in, damped and decayed, and moves on.
    fn write(&mut self, x: f32) {
        self.lp = self.b * x + self.a * self.lp;
        if self.lp.abs() < 1e-20 {
            self.lp = 0.0;
        }
        self.buf[self.idx] = self.lp;
        self.idx += 1;
        if self.idx == self.buf.len() {
            self.idx = 0;
        }
    }
}

/// Multiplies `v` by the 8 by 8 Hadamard matrix, scaled to keep energy:
/// every output a mix of every input, in three rounds of sums and
/// differences.
fn hadamard(v: &mut [f32; 8]) {
    let mut h = 1;
    while h < 8 {
        for i in (0..8).step_by(2 * h) {
            for j in i..i + h {
                let (a, b) = (v[j], v[j + h]);
                v[j] = a + b;
                v[j + h] = a - b;
            }
        }
        h *= 2;
    }
    for x in v.iter_mut() {
        *x *= std::f32::consts::FRAC_1_SQRT_2 * 0.5;
    }
}

/// The room. Mono in, stereo out.
#[derive(Debug)]
pub struct Reverb {
    lines: [Line; 8],
    diffusers: [Allpass; 4],
    pre: Vec<f32>,
    pre_idx: usize,
    /// One-pole high-pass and a two-pole low-pass on the way in.
    hp_coef: f32,
    hp_in: f32,
    hp_out: f32,
    lp_coef: f32,
    lp: [f32; 2],
}

impl Reverb {
    pub fn new(rate: f32) -> Self {
        Self::tuned(rate, DECAY, DECAY_TOP)
    }

    /// A room whose middle falls 60 dB in `decay` seconds and whose top in
    /// `top` seconds.
    fn tuned(rate: f32, decay: f32, top: f32) -> Self {
        let scale = rate / 48_000.0;
        let len = |n: usize| ((n as f32 * scale).round() as usize).max(1);
        Self {
            lines: LINES.map(|n| Line::new(len(n), rate, decay, top)),
            diffusers: DIFFUSERS.map(|(n, g)| Allpass::new(len(n), g)),
            pre: vec![0.0; ((PRE_DELAY * rate) as usize).max(1)],
            pre_idx: 0,
            hp_coef: (-std::f32::consts::TAU * SEND_HIGHPASS / rate).exp(),
            hp_in: 0.0,
            hp_out: 0.0,
            // Two poles at the edge put it 6 dB down there: set each a
            // little above so the pair meets the edge at about -3 dB.
            lp_coef: 1.0 - (-std::f32::consts::TAU * SEND_LOWPASS * 1.55 / rate).exp(),
            lp: [0.0; 2],
        }
    }

    /// Runs `input` (the summed sends) through the room into `left` and
    /// `right`, which are overwritten.
    pub fn process(&mut self, input: &[f32], left: &mut [f32], right: &mut [f32]) {
        for (i, &x) in input.iter().enumerate() {
            // Band-limit what goes in.
            let hp = x - self.hp_in + self.hp_coef * self.hp_out;
            self.hp_in = x;
            self.hp_out = if hp.abs() < 1e-20 { 0.0 } else { hp };
            self.lp[0] += self.lp_coef * (hp - self.lp[0]);
            self.lp[1] += self.lp_coef * (self.lp[0] - self.lp[1]);
            for s in &mut self.lp {
                if s.abs() < 1e-20 {
                    *s = 0.0;
                }
            }
            // Pre-delay, then smear.
            let mut fed = self.pre[self.pre_idx];
            self.pre[self.pre_idx] = self.lp[1] * INPUT_GAIN;
            self.pre_idx += 1;
            if self.pre_idx == self.pre.len() {
                self.pre_idx = 0;
            }
            for d in &mut self.diffusers {
                fed = d.tick(fed);
            }
            // The network: read every line, take two different mixes of
            // them for the two sides, mix them into each other and feed
            // them back with the new sound.
            let mut v: [f32; 8] = std::array::from_fn(|k| self.lines[k].read());
            left[i] = v[0] + v[1] + v[2] + v[3] - v[4] - v[5] - v[6] - v[7];
            right[i] = v[0] - v[1] + v[2] - v[3] - v[4] + v[5] - v[6] + v[7];
            hadamard(&mut v);
            for (k, line) in self.lines.iter_mut().enumerate() {
                // Each line takes the next line's mix: a Hadamard matrix
                // alone undoes itself every second trip, and this keeps the
                // echoes from ever falling back into step.
                line.write(v[(k + 1) % 8] + fed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The room's answer to a click, each side, at `rate`.
    fn click(rate: f32, seconds: f32) -> (Vec<f32>, Vec<f32>) {
        answer(Reverb::new(rate), rate, seconds)
    }

    /// `r`'s answer to a click.
    fn answer(mut r: Reverb, rate: f32, seconds: f32) -> (Vec<f32>, Vec<f32>) {
        let n = (rate * seconds) as usize;
        let mut input = vec![0.0; n];
        input[0] = 1.0;
        let (mut l, mut rr) = (vec![0.0; n], vec![0.0; n]);
        r.process(&input, &mut l, &mut rr);
        (l, rr)
    }

    /// Echo density after Abel and Huang: the share of samples lying more
    /// than one standard deviation out, against the share noise gives
    /// (erfc(1/sqrt 2)). Sparse echoes read low; a noise-like tail about 1.
    fn echo_density(xs: &[f32]) -> f32 {
        let mean_sq = xs.iter().map(|x| x * x).sum::<f32>() / xs.len().max(1) as f32;
        let sd = mean_sq.sqrt();
        let out = xs.iter().filter(|x| x.abs() > sd).count() as f32;
        out / xs.len().max(1) as f32 / 0.317_310_5
    }

    /// Mean echo density over `from..to` seconds, in 20 ms windows.
    fn density(xs: &[f32], rate: f32, from: f32, to: f32) -> f32 {
        let win = (0.02 * rate) as usize;
        let (a, b) = ((from * rate) as usize, (to * rate) as usize);
        let parts: Vec<f32> = xs[a..b].chunks(win).map(echo_density).collect();
        parts.iter().sum::<f32>() / parts.len().max(1) as f32
    }

    /// The tail's envelope in 5 ms steps (dB), from `from` seconds on until
    /// it has fallen 40 dB: how far it strays from a straight line fitted
    /// through it, as a standard deviation in dB (in dB a smooth decay is a
    /// line; flutter and beating stray from it), and the line's slope as a
    /// time to fall 60 dB.
    fn roughness(xs: &[f32], rate: f32, from: f32) -> (f32, f32) {
        let win = (0.005 * rate) as usize;
        let env: Vec<f32> = xs[(from * rate) as usize..]
            .chunks(win)
            .map(|c| 10.0 * (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32 + 1e-30).log10())
            .collect();
        let top = env[..8].iter().sum::<f32>() / 8.0;
        let end = env
            .iter()
            .position(|&e| e < top - 40.0)
            .unwrap_or(env.len());
        let env = &env[..end.max(4)];
        let n = env.len() as f32;
        let mx = (n - 1.0) / 2.0;
        let my = env.iter().sum::<f32>() / n;
        let sxy: f32 = env
            .iter()
            .enumerate()
            .map(|(i, y)| (i as f32 - mx) * (y - my))
            .sum();
        let sxx: f32 = (0..env.len()).map(|i| (i as f32 - mx).powi(2)).sum();
        let slope = sxy / sxx;
        let resid = env
            .iter()
            .enumerate()
            .map(|(i, y)| (y - (my + slope * (i as f32 - mx))).powi(2))
            .sum::<f32>()
            / n;
        (resid.sqrt(), -60.0 / (slope / 0.005))
    }

    /// How coloured a stretch of tail sounds: its spectrum averaged over
    /// 43 ms frames (so what changes from moment to moment averages out and
    /// only lasting peaks remain), in 23 Hz bins from 300 Hz to 3 kHz, and
    /// the spread in dB of that about a smooth curve through it (each bin
    /// against the mean of the third of an octave round it). A metallic
    /// tail, its power heaped on a few lasting modes, spreads wide; a
    /// noise-like one narrow.
    fn colour(xs: &[f32], rate: f32) -> f32 {
        const N: usize = 2048;
        let bin = rate / N as f32;
        let bins: Vec<usize> = ((300.0 / bin) as usize..=(3000.0 / bin) as usize).collect();
        let hann: Vec<f32> = (0..N)
            .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos())
            .collect();
        let mut power = vec![0.0f64; bins.len()];
        for frame in xs.windows(N).step_by(N / 2) {
            for (p, &k) in power.iter_mut().zip(&bins) {
                let w = std::f32::consts::TAU * k as f32 / N as f32;
                let (mut re, mut im) = (0.0f32, 0.0f32);
                for (i, (&x, &h)) in frame.iter().zip(&hann).enumerate() {
                    let (s, c) = (w * i as f32).sin_cos();
                    re += x * h * c;
                    im += x * h * s;
                }
                *p += f64::from(re * re + im * im);
            }
        }
        let db: Vec<f32> = power
            .iter()
            .map(|p| (10.0 * (p + 1e-30).log10()) as f32)
            .collect();
        let mut sq = 0.0;
        for (i, &k) in bins.iter().enumerate() {
            // A third of an octave wide, centred in Hz so a smooth slope
            // averages out.
            let half = (k as f32 * 0.115).max(2.0);
            let near: Vec<f32> = bins
                .iter()
                .zip(&db)
                .filter(|(j, _)| (**j as f32 - k as f32).abs() <= half)
                .map(|(_, d)| *d)
                .collect();
            let mean = near.iter().sum::<f32>() / near.len() as f32;
            sq += (db[i] - mean).powi(2);
        }
        (sq / bins.len() as f32).sqrt()
    }

    /// Decaying noise in the band the room is fed: what a perfectly
    /// diffuse room would answer a click with, falling 60 dB in `rt60`.
    fn diffuse(rate: f32, seconds: f32, rt60: f32) -> Vec<f32> {
        let mut v = 99u32;
        let white: Vec<f32> = (0..(seconds * rate) as usize)
            .map(|i| {
                // A sum of uniforms: near enough Gaussian.
                let g: f32 = (0..6)
                    .map(|_| {
                        v ^= v << 13;
                        v ^= v >> 17;
                        v ^= v << 5;
                        v as f32 / u32::MAX as f32 - 0.5
                    })
                    .sum();
                g * 10f32.powf(-3.0 * i as f32 / (rt60 * rate))
            })
            .collect();
        // Through the room's own input filters, its network bypassed.
        let mut r = Reverb::new(rate);
        let hp_coef = r.hp_coef;
        let lp_coef = r.lp_coef;
        let (mut hp_in, mut hp_out) = (0.0f32, 0.0f32);
        white
            .iter()
            .map(|&x| {
                let hp = x - hp_in + hp_coef * hp_out;
                hp_in = x;
                hp_out = hp;
                r.lp[0] += lp_coef * (hp - r.lp[0]);
                r.lp[1] += lp_coef * (r.lp[0] - r.lp[1]);
                r.lp[1]
            })
            .collect()
    }

    /// What a click's tail measures: echo density early (20 to 80 ms) and
    /// late (80 to 500 ms), roughness, decay time, colour.
    fn tail(xs: &[f32], rate: f32) -> [f32; 5] {
        let (rough, rt60) = roughness(xs, rate, 0.08);
        let (a, b) = ((0.1 * rate) as usize, (0.6 * rate) as usize);
        [
            density(xs, rate, 0.02, 0.08),
            density(xs, rate, 0.08, 0.5),
            rough,
            rt60,
            colour(&xs[a..b], rate),
        ]
    }

    #[test]
    fn the_yardsticks_read_noise_as_smooth() {
        let rate = 48_000.0;
        let [early, late, rough, rt60, colour] = tail(&diffuse(rate, 2.0, 1.0), rate);
        eprintln!("noise: {early:.2} {late:.2} {rough:.2} dB {rt60:.2} s {colour:.2} dB");
        assert!(early > 0.9 && late > 0.9);
        assert!(rough < 1.0);
        assert!((rt60 - 1.0).abs() < 0.05);
        assert!(colour < 2.5);
    }

    #[test]
    fn a_click_thickens_fast_and_dies_away_smoothly() {
        let rate = 48_000.0;
        let [_, _, noise_rough, _, noise_colour] = tail(&diffuse(rate, 2.0, DECAY), rate);
        // The room's structure alone, its damping off: as smooth as noise.
        // (The old pair of Freeverbs read 0.26 early, 1.2 to 1.3 dB rough
        // and up to 0.55 dB more coloured than noise.)
        let (l, r) = answer(Reverb::tuned(rate, DECAY, DECAY), rate, 3.0);
        for side in [l, r] {
            let [early, late, rough, rt60, colour] = tail(&side, rate);
            assert!(early > 0.5 && late > 0.95, "{early} {late}");
            assert!(rough < 1.25 * noise_rough, "{rough} against {noise_rough}");
            assert!((rt60 - DECAY).abs() < 0.2 * DECAY, "{rt60}");
            assert!(
                colour < noise_colour + 0.5,
                "{colour} against {noise_colour}"
            );
        }
        // As built, it darkens as it fades, which roughens the envelope a
        // little (a narrower band beats more slowly: noise darkened alike
        // would read the same), but no more.
        let (l, r) = click(rate, 3.0);
        for side in [l, r] {
            let [early, late, rough, rt60, colour] = tail(&side, rate);
            assert!(early > 0.5 && late > 0.95, "{early} {late}");
            assert!(rough < 1.6, "{rough}");
            assert!(rt60 > 0.8 && rt60 < DECAY, "{rt60}");
            assert!(
                colour < noise_colour + 0.9,
                "{colour} against {noise_colour}"
            );
        }
    }

    #[test]
    fn the_room_darkens_what_it_is_fed() {
        // The top, by a first difference (a rising 6 dB per octave tilt),
        // as a share of the whole: of a click's first 30 ms in the room,
        // and of its tail past 150 ms.
        let rate = 48_000.0;
        let (l, _) = click(rate, 1.0);
        let top = |xs: &[f32]| {
            let all: f32 = xs.iter().map(|x| x * x).sum();
            xs.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>() / all
        };
        let at = |t: f32| (t * rate) as usize;
        let first = top(&l[at(PRE_DELAY)..at(PRE_DELAY + 0.03)]);
        let tail = top(&l[at(0.15)..]);
        assert!(tail < 0.4 * first, "{tail} against {first}");
    }

    #[test]
    fn an_impulse_rings_out_and_dies_away() {
        let rate = 48_000.0;
        let mut r = Reverb::new(rate);
        let n = (rate * 4.0) as usize;
        let mut input = vec![0.0; n];
        input[0] = 1.0;
        let (mut l, mut rr) = (vec![0.0; n], vec![0.0; n]);
        r.process(&input, &mut l, &mut rr);
        let window = |from: f32, to: f32| {
            let (a, b) = ((from * rate) as usize, (to * rate) as usize);
            l[a..b].iter().chain(&rr[a..b]).map(|x| x * x).sum::<f32>()
        };
        // Nothing before the pre-delay.
        assert!(window(0.0, PRE_DELAY * 0.9) == 0.0);
        let early = window(0.02, 0.3);
        let late = window(2.5, 3.0);
        assert!(early > 0.0);
        assert!(late < early * 1e-4, "does not decay: {early} {late}");
        assert!(l.iter().chain(&rr).all(|x| x.is_finite()));
        // The two sides differ, so the room is wide.
        let diff: f32 = l.iter().zip(&rr).map(|(a, b)| (a - b).abs()).sum();
        assert!(diff > 0.01);
    }
}
