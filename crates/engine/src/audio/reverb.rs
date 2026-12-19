//! One shared reverb for every voice: a stone room. A Schroeder-Moorer
//! design in the Freeverb layout (eight damped combs in parallel, then four
//! allpasses in series, per side, the right side's delays slightly longer for
//! width), fed through a short pre-delay and a band-pass so the low end does
//! not boom and the top does not hiss.

/// Comb delays in samples at 44.1 kHz (Freeverb's tuning).
const COMBS: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
/// Allpass delays in samples at 44.1 kHz.
const ALLPASSES: [usize; 4] = [556, 441, 341, 225];
/// How much longer the right side's delays are, in samples at 44.1 kHz.
const SPREAD: usize = 23;
/// Comb feedback: sets the decay. About 1.6 s to -60 dB: a big stone room.
const FEEDBACK: f32 = 0.86;
/// High-frequency loss per trip round a comb: stone eats the top a little.
const DAMPING: f32 = 0.32;
/// Seconds before the first reflection arrives.
const PRE_DELAY: f32 = 0.018;
/// Scales the input so a full send sits under the dry sound.
const INPUT_GAIN: f32 = 0.022;
/// Low and high edges of the band the room is fed.
const SEND_HIGHPASS: f32 = 220.0;
const SEND_LOWPASS: f32 = 6500.0;

#[derive(Debug)]
struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}

impl Comb {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            idx: 0,
            store: 0.0,
        }
    }

    fn tick(&mut self, input: f32) -> f32 {
        let out = self.buf[self.idx];
        self.store = out * (1.0 - DAMPING) + self.store * DAMPING;
        if self.store.abs() < 1e-20 {
            self.store = 0.0;
        }
        self.buf[self.idx] = input + self.store * FEEDBACK;
        self.idx = (self.idx + 1) % self.buf.len();
        out
    }
}

#[derive(Debug)]
struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}

impl Allpass {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            idx: 0,
        }
    }

    fn tick(&mut self, input: f32) -> f32 {
        let delayed = self.buf[self.idx];
        let out = delayed - input;
        let mut stored = input + delayed * 0.5;
        if stored.abs() < 1e-20 {
            stored = 0.0;
        }
        self.buf[self.idx] = stored;
        self.idx = (self.idx + 1) % self.buf.len();
        out
    }
}

#[derive(Debug)]
struct Side {
    combs: Vec<Comb>,
    allpasses: Vec<Allpass>,
}

impl Side {
    fn new(scale: f32, extra: usize) -> Self {
        let len = |n: usize| (((n + extra) as f32) * scale).round() as usize;
        Self {
            combs: COMBS.iter().map(|&n| Comb::new(len(n))).collect(),
            allpasses: ALLPASSES.iter().map(|&n| Allpass::new(len(n))).collect(),
        }
    }

    fn tick(&mut self, input: f32) -> f32 {
        let mut out: f32 = self.combs.iter_mut().map(|c| c.tick(input)).sum();
        for a in &mut self.allpasses {
            out = a.tick(out);
        }
        out
    }
}

/// The room. Mono in, stereo out.
#[derive(Debug)]
pub struct Reverb {
    left: Side,
    right: Side,
    pre: Vec<f32>,
    pre_idx: usize,
    /// One-pole high-pass and low-pass on the way in.
    hp_coef: f32,
    hp_in: f32,
    hp_out: f32,
    lp_coef: f32,
    lp_state: f32,
}

impl Reverb {
    pub fn new(rate: f32) -> Self {
        let scale = rate / 44_100.0;
        let spread = (SPREAD as f32 * scale).round() as usize;
        Self {
            left: Side::new(scale, 0),
            right: Side::new(scale, spread),
            pre: vec![0.0; ((PRE_DELAY * rate) as usize).max(1)],
            pre_idx: 0,
            hp_coef: (-std::f32::consts::TAU * SEND_HIGHPASS / rate).exp(),
            hp_in: 0.0,
            hp_out: 0.0,
            lp_coef: 1.0 - (-std::f32::consts::TAU * SEND_LOWPASS / rate).exp(),
            lp_state: 0.0,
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
            self.lp_state += self.lp_coef * (hp - self.lp_state);
            // Pre-delay.
            let delayed = self.pre[self.pre_idx];
            self.pre[self.pre_idx] = self.lp_state * INPUT_GAIN;
            self.pre_idx = (self.pre_idx + 1) % self.pre.len();
            left[i] = self.left.tick(delayed);
            right[i] = self.right.tick(delayed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
