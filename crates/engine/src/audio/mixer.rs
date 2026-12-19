//! The mixer: plays pre-rendered mono clips as voices into a stereo buffer,
//! through a shared stone-room reverb and a soft limiter. It knows nothing
//! about devices, so it runs the same offline and in tests as it does on the
//! audio thread. Nothing here allocates once the mixer is built.

use std::sync::Arc;

use super::reverb::Reverb;

/// Voices that can sound at once. A new sound past this steals the quietest.
pub const MAX_VOICES: usize = 40;
/// Extra slots for stolen voices to fade out in, so stealing never clicks.
const FADING_SLOTS: usize = 8;
/// Seconds a stolen voice takes to fade out.
const STEAL_FADE: f32 = 0.004;
/// Frames mixed in one pass; longer requests are mixed in pieces.
pub const BLOCK: usize = 256;
/// Peak level the limiter holds the master to: -1 dBFS.
const LIMIT: f32 = 0.891;
/// Above this the final soft clip starts to bend the signal. The limiter
/// never lets anything this high through; the clip is a last guard only.
const KNEE: f32 = 0.95;
/// Default master gain: unity, so the game sets its levels itself.
pub const MASTER: f32 = 1.0;
/// Seconds the limiter looks ahead, so it turns down before a peak arrives:
/// the time its gain takes to glide down.
const LOOKAHEAD: f32 = 0.005;
/// Seconds the limiter takes to let go again (a time constant).
const RELEASE: f32 = 0.3;
/// Seconds the master gain takes to glide to a new setting (a time
/// constant), so turning it while sound plays does not click.
const MASTER_GLIDE: f32 = 0.005;

/// A rendered sound: mono samples at `rate` samples per second. Cheap to
/// clone; the samples are shared.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    samples: Arc<[f32]>,
    rate: u32,
}

impl Clip {
    pub fn new(samples: Vec<f32>, rate: u32) -> Self {
        Self {
            samples: samples.into(),
            rate: rate.max(1),
        }
    }

    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Length in seconds at its own rate.
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / self.rate as f32
    }
}

/// How one clip is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    /// Linear gain.
    pub gain: f32,
    /// -1 hard left, 0 centre, 1 hard right. Equal-power.
    pub pan: f32,
    /// Playback speed: 1 as rendered, 2 an octave up and twice as fast.
    pub rate: f32,
    /// How much of it goes to the room reverb, 0 to 1.
    pub reverb: f32,
    /// Cutoff of a gentle low-pass on this voice in Hz, for distance and
    /// walls; at or above 18 kHz it is bypassed.
    pub cutoff: f32,
    /// Seconds to wait before it starts.
    pub delay: f32,
}

impl Default for Play {
    fn default() -> Self {
        Self {
            gain: 1.0,
            pan: 0.0,
            rate: 1.0,
            reverb: 0.2,
            cutoff: 20_000.0,
            delay: 0.0,
        }
    }
}

/// One clip sounding.
#[derive(Debug)]
struct Voice {
    clip: Clip,
    /// Position in the clip, in its own samples. Negative while delayed.
    pos: f64,
    /// Clip samples to advance per output frame.
    step: f64,
    gain_l: f32,
    gain_r: f32,
    send: f32,
    /// One-pole low-pass coefficient and state; `None` when bypassed.
    lowpass: Option<f32>,
    lp_state: f32,
    /// Frames left of a steal fade, and its length.
    fade: Option<(u32, u32)>,
}

impl Voice {
    fn new(clip: Clip, p: Play, out_rate: f32) -> Self {
        let rate = if p.rate.is_finite() {
            p.rate.clamp(0.05, 8.0)
        } else {
            1.0
        };
        let step = f64::from(rate) * f64::from(clip.rate) / f64::from(out_rate);
        let gain = if p.gain.is_finite() {
            p.gain.max(0.0)
        } else {
            0.0
        };
        let pan = if p.pan.is_finite() {
            p.pan.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        let delay = if p.delay.is_finite() {
            p.delay.max(0.0)
        } else {
            0.0
        };
        let lowpass = (p.cutoff.is_finite() && p.cutoff < 18_000.0).then(|| {
            let fc = p.cutoff.max(40.0);
            1.0 - (-std::f32::consts::TAU * fc / out_rate).exp()
        });
        Self {
            pos: -f64::from(delay) * f64::from(clip.rate),
            clip,
            step,
            gain_l: gain * angle.cos(),
            gain_r: gain * angle.sin(),
            send: if p.reverb.is_finite() {
                p.reverb.clamp(0.0, 1.0)
            } else {
                0.0
            },
            lowpass,
            lp_state: 0.0,
            fade: None,
        }
    }

    fn done(&self) -> bool {
        self.pos >= self.clip.samples.len() as f64 || self.fade.is_some_and(|(left, _)| left == 0)
    }

    /// How loud it still is, roughly: for choosing which voice to steal.
    fn weight(&self) -> f32 {
        let len = self.clip.samples.len().max(1) as f64;
        let left = (1.0 - (self.pos.max(0.0) / len)) as f32;
        (self.gain_l + self.gain_r) * left
    }

    /// The clip's sample at fractional index `x`, by 4-point Hermite
    /// interpolation; silence outside the clip.
    fn sample_at(&self, x: f64) -> f32 {
        let s = &self.clip.samples;
        let i = x.floor() as i64;
        let t = (x - i as f64) as f32;
        let get = |k: i64| {
            if k < 0 || k >= s.len() as i64 {
                0.0
            } else {
                s[k as usize]
            }
        };
        let (y0, y1, y2, y3) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * t + c2) * t + c1) * t + y1
    }

    /// Adds `frames` frames of this voice into the dry buses and the send.
    fn mix(&mut self, left: &mut [f32], right: &mut [f32], send: &mut [f32], frames: usize) {
        for f in 0..frames {
            if self.done() {
                return;
            }
            if self.pos < 0.0 {
                // Still waiting: count the delay down in output frames.
                self.pos += self.step;
                continue;
            }
            let mut s = self.sample_at(self.pos);
            self.pos += self.step;
            if let Some(a) = self.lowpass {
                self.lp_state += a * (s - self.lp_state);
                s = self.lp_state;
            }
            if let Some((left_frames, total)) = &mut self.fade {
                s *= *left_frames as f32 / *total as f32;
                *left_frames = left_frames.saturating_sub(1);
            }
            left[f] += s * self.gain_l;
            right[f] += s * self.gain_r;
            send[f] += s * (self.gain_l + self.gain_r) * 0.5 * self.send;
        }
    }
}

/// What the limiter has done since the meter was last read: for judging a
/// mix by numbers. Costs a compare and a count a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meter {
    /// Frames mixed.
    pub frames: u64,
    /// Frames the limiter turned down by more than 1 dB.
    pub reduced: u64,
    /// The deepest the limiter went, as a gain: 1 is never.
    pub lowest_gain: f32,
    /// The loudest sample that went out.
    pub peak: f32,
}

impl Default for Meter {
    fn default() -> Self {
        Self {
            frames: 0,
            reduced: 0,
            lowest_gain: 1.0,
            peak: 0.0,
        }
    }
}

impl Meter {
    /// The deepest reduction in dB, as a positive number.
    pub fn max_reduction_db(&self) -> f32 {
        (-20.0 * self.lowest_gain.max(1e-6).log10()).max(0.0)
    }

    /// The share of the time the limiter was turning down by over 1 dB.
    pub fn reducing_share(&self) -> f32 {
        self.reduced as f32 / self.frames.max(1) as f32
    }
}

/// Gain below which the meter counts a frame as turned down: -1 dB.
const ONE_DB_DOWN: f32 = 0.891_250_9;

/// The master bus: DC blocking, a look-ahead peak limiter and a final soft
/// clip that only a broken limiter would reach.
///
/// The limiter works out, for each frame, the gain that would hold it to
/// [`LIMIT`], takes the lowest of those over the look-ahead, lets that
/// recover slowly (the release), and smooths the result with two moving
/// averages whose combined span is the look-ahead. The signal is delayed by
/// the same span, so the gain has glided all the way down by the time the
/// peak goes out: no overshoot, and no step anywhere in the gain. Every
/// part costs the same few operations a frame however long the look-ahead.
#[derive(Debug)]
struct Master {
    gain: f32,
    /// The gain asked for, which `gain` glides to and then holds exactly
    /// (so 0 is true silence).
    target: f32,
    glide: f32,
    /// DC blocker state per channel: last input and last output.
    dc: [(f32, f32); 2],
    dc_pole: f32,
    /// The signal held back by the look-ahead, and where its ring is.
    held: Vec<[f32; 2]>,
    held_at: usize,
    /// The lowest gain wanted over the look-ahead.
    floor: SlidingMin,
    /// That gain after the release.
    released: f32,
    release: f32,
    /// The two moving averages the gain is smoothed by.
    smooth: [MovingAverage; 2],
    /// The gain applied to the frame going out now.
    limit_gain: f32,
    meter: Meter,
}

impl Master {
    fn new(rate: f32) -> Self {
        let span = ((LOOKAHEAD * rate) as usize).max(2);
        // Two averages whose kernels, convolved, span the look-ahead.
        let first = span.div_ceil(2);
        let second = span + 1 - first;
        Self {
            gain: MASTER,
            target: MASTER,
            glide: 1.0 - (-1.0 / (MASTER_GLIDE * rate)).exp(),
            dc: [(0.0, 0.0); 2],
            // About 5 Hz.
            dc_pole: (-std::f32::consts::TAU * 5.0 / rate).exp(),
            held: vec![[0.0; 2]; span - 1],
            held_at: 0,
            floor: SlidingMin::new(span),
            released: 1.0,
            release: (-1.0 / (RELEASE * rate)).exp(),
            smooth: [MovingAverage::new(first), MovingAverage::new(second)],
            limit_gain: 1.0,
            meter: Meter::default(),
        }
    }

    fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        if self.gain != self.target {
            self.gain += (self.target - self.gain) * self.glide;
            if (self.target - self.gain).abs() < 1e-5 {
                self.gain = self.target;
            }
        }
        let mut x = [l * self.gain, r * self.gain];
        for (ch, x) in x.iter_mut().enumerate() {
            let (last_in, last_out) = &mut self.dc[ch];
            let y = *x - *last_in + self.dc_pole * *last_out;
            *last_in = *x;
            *last_out = if y.abs() < 1e-20 { 0.0 } else { y };
            *x = y;
        }
        // The gain this frame wants, the lowest over the look-ahead, let
        // back up slowly, then smoothed.
        let peak = x[0].abs().max(x[1].abs());
        let want = if peak > LIMIT { LIMIT / peak } else { 1.0 };
        let floor = self.floor.push(want);
        self.released = if floor < self.released {
            floor
        } else {
            floor + self.release * (self.released - floor)
        };
        let g = self.smooth[0].push(self.released);
        self.limit_gain = self.smooth[1].push(g).min(1.0);
        let delayed = std::mem::replace(&mut self.held[self.held_at], x);
        self.held_at = (self.held_at + 1) % self.held.len();
        let out = (
            soft_clip(delayed[0] * self.limit_gain),
            soft_clip(delayed[1] * self.limit_gain),
        );
        let m = &mut self.meter;
        m.frames += 1;
        m.reduced += u64::from(self.limit_gain < ONE_DB_DOWN);
        m.lowest_gain = m.lowest_gain.min(self.limit_gain);
        m.peak = m.peak.max(out.0.abs()).max(out.1.abs());
        out
    }
}

/// The lowest of the last `len` values pushed, kept in a ring as a
/// monotonic queue: each push costs a couple of compares on average.
#[derive(Debug)]
struct SlidingMin {
    /// (when pushed, value), rising in value from front to back.
    ring: Vec<(u64, f32)>,
    front: usize,
    count: usize,
    now: u64,
    len: u64,
}

impl SlidingMin {
    fn new(len: usize) -> Self {
        Self {
            ring: vec![(0, 0.0); len.max(1)],
            front: 0,
            count: 0,
            now: 0,
            len: len.max(1) as u64,
        }
    }

    /// Pushes `x` and gives the lowest of the last `len` values.
    fn push(&mut self, x: f32) -> f32 {
        let cap = self.ring.len();
        // Values no lower than the new one can never be the lowest again.
        while self.count > 0 && self.ring[(self.front + self.count - 1) % cap].1 >= x {
            self.count -= 1;
        }
        // The one at the front may have fallen out of the window.
        if self.count > 0 && self.ring[self.front].0 + self.len <= self.now {
            self.front = (self.front + 1) % cap;
            self.count -= 1;
        }
        self.ring[(self.front + self.count) % cap] = (self.now, x);
        self.count += 1;
        self.now += 1;
        self.ring[self.front].1
    }
}

/// The mean of the last `len` values pushed. The running sum is recounted
/// from the ring each time round it, so rounding never drifts.
#[derive(Debug)]
struct MovingAverage {
    ring: Vec<f32>,
    at: usize,
    sum: f32,
}

impl MovingAverage {
    /// Starts full of ones: no gain change.
    fn new(len: usize) -> Self {
        let len = len.max(1);
        Self {
            ring: vec![1.0; len],
            at: 0,
            sum: len as f32,
        }
    }

    fn push(&mut self, x: f32) -> f32 {
        self.sum += x - self.ring[self.at];
        self.ring[self.at] = x;
        self.at += 1;
        if self.at == self.ring.len() {
            self.at = 0;
            self.sum = self.ring.iter().sum();
        }
        self.sum / self.ring.len() as f32
    }
}

/// Straight through below the knee, then bent smoothly so nothing passes 1.
pub fn soft_clip(x: f32) -> f32 {
    let a = x.abs();
    if a <= KNEE {
        return x;
    }
    let room = 1.0 - KNEE;
    let bent = KNEE + room * ((a - KNEE) / room).tanh();
    bent.copysign(x)
}

/// Mixes voices to stereo. See the module docs.
#[derive(Debug)]
pub struct Mixer {
    rate: f32,
    voices: Vec<Voice>,
    reverb: Reverb,
    master: Master,
    left: Vec<f32>,
    right: Vec<f32>,
    send: Vec<f32>,
    wet_l: Vec<f32>,
    wet_r: Vec<f32>,
}

impl Mixer {
    /// A mixer producing `rate` frames per second.
    pub fn new(rate: u32) -> Self {
        let rate = rate.max(8000) as f32;
        Self {
            rate,
            voices: Vec::with_capacity(MAX_VOICES + FADING_SLOTS),
            reverb: Reverb::new(rate),
            master: Master::new(rate),
            left: vec![0.0; BLOCK],
            right: vec![0.0; BLOCK],
            send: vec![0.0; BLOCK],
            wet_l: vec![0.0; BLOCK],
            wet_r: vec![0.0; BLOCK],
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate as u32
    }

    /// Voices still sounding (or waiting to).
    pub fn voices(&self) -> usize {
        self.voices.len()
    }

    /// Sets the master gain (default 1). It glides there over a few
    /// milliseconds, then holds it exactly.
    pub fn set_master(&mut self, gain: f32) {
        if gain.is_finite() {
            self.master.target = gain.clamp(0.0, 2.0);
        }
    }

    /// What the limiter has done since the last call, and starts afresh.
    pub fn take_meter(&mut self) -> Meter {
        std::mem::take(&mut self.master.meter)
    }

    /// Starts `clip` playing. When every voice is busy the quietest is faded
    /// out to make room; a sound quieter than all of them is dropped.
    pub fn play(&mut self, clip: Clip, p: Play) {
        if clip.samples.is_empty() {
            return;
        }
        let voice = Voice::new(clip, p, self.rate);
        if voice.gain_l + voice.gain_r <= 1e-6 {
            return;
        }
        let live = self.voices.iter().filter(|v| v.fade.is_none()).count();
        if live >= MAX_VOICES {
            let quietest = self
                .voices
                .iter_mut()
                .filter(|v| v.fade.is_none())
                .min_by(|a, b| a.weight().total_cmp(&b.weight()));
            match quietest {
                Some(v) if v.weight() < voice.weight() => {
                    let frames = ((STEAL_FADE * self.rate) as u32).max(1);
                    v.fade = Some((frames, frames));
                }
                _ => return,
            }
        }
        if self.voices.len() >= self.voices.capacity() {
            // Every fading slot is taken too: cut the one nearest silence.
            if let Some(i) = self
                .voices
                .iter()
                .enumerate()
                .filter(|(_, v)| v.fade.is_some())
                .min_by_key(|(_, v)| v.fade.map_or(u32::MAX, |f| f.0))
                .map(|(i, _)| i)
            {
                self.voices.swap_remove(i);
            } else {
                return;
            }
        }
        self.voices.push(voice);
    }

    /// Fills `out`, interleaved stereo (left, right, left, ...), with the
    /// next `out.len() / 2` frames, and frees the voices that finished.
    pub fn render(&mut self, out: &mut [f32]) {
        for chunk in out.chunks_mut(BLOCK * 2) {
            let frames = chunk.len() / 2;
            self.render_block(chunk, frames);
        }
        if out.len() % 2 == 1 {
            out[out.len() - 1] = 0.0;
        }
    }

    fn render_block(&mut self, out: &mut [f32], frames: usize) {
        let (l, r, s) = (
            &mut self.left[..frames],
            &mut self.right[..frames],
            &mut self.send[..frames],
        );
        l.fill(0.0);
        r.fill(0.0);
        s.fill(0.0);
        for v in &mut self.voices {
            v.mix(l, r, s, frames);
        }
        self.voices.retain(|v| !v.done());
        self.reverb.process(
            &self.send[..frames],
            &mut self.wet_l[..frames],
            &mut self.wet_r[..frames],
        );
        for f in 0..frames {
            let (ol, or) = self
                .master
                .process(self.left[f] + self.wet_l[f], self.right[f] + self.wet_r[f]);
            out[2 * f] = ol;
            out[2 * f + 1] = or;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn dry() -> Play {
        Play {
            reverb: 0.0,
            ..Play::default()
        }
    }

    /// A sine clip of `n` samples with 2 ms fades at each end, as every real
    /// clip has.
    fn tone(n: usize, amp: f32, hz: f32) -> Clip {
        let fade = 96.0;
        let s = (0..n)
            .map(|i| {
                let edge = (i.min(n - 1 - i) as f32 / fade).min(1.0);
                edge * amp * (std::f32::consts::TAU * hz * i as f32 / RATE as f32).sin()
            })
            .collect();
        Clip::new(s, RATE)
    }

    fn render(m: &mut Mixer, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0; frames * 2];
        m.render(&mut out);
        out
    }

    fn energy(xs: impl Iterator<Item = f32>) -> f32 {
        xs.map(|x| x * x).sum()
    }

    #[test]
    fn silence_in_silence_out() {
        let mut m = Mixer::new(RATE);
        let out = render(&mut m, 1000);
        assert!(out.iter().all(|&x| x == 0.0));
        assert_eq!(m.voices(), 0);
    }

    #[test]
    fn a_voice_plays_and_is_freed_when_done() {
        let mut m = Mixer::new(RATE);
        m.set_master(1.0);
        m.play(tone(4800, 0.5, 440.0), dry());
        assert_eq!(m.voices(), 1);
        let out = render(&mut m, 2400);
        assert!(energy(out.iter().copied()) > 1.0);
        assert_eq!(m.voices(), 1, "half way through");
        render(&mut m, 2500);
        assert_eq!(m.voices(), 0, "finished voices are freed");
        // And once the limiter's look-ahead has let the end out, the mix is
        // quiet again (dry: no reverb tail).
        render(&mut m, 256);
        let after = render(&mut m, 512);
        let worst = after.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(worst < 1e-3, "{worst} {:?}", &after[..8]);
    }

    #[test]
    fn two_voices_add() {
        let one = {
            let mut m = Mixer::new(RATE);
            m.set_master(1.0);
            m.play(tone(4800, 0.2, 300.0), dry());
            render(&mut m, 1000)
        };
        let two = {
            let mut m = Mixer::new(RATE);
            m.set_master(1.0);
            m.play(tone(4800, 0.2, 300.0), dry());
            m.play(tone(4800, 0.2, 300.0), dry());
            render(&mut m, 1000)
        };
        for (a, b) in one.iter().zip(&two) {
            assert!((b - 2.0 * a).abs() < 1e-4, "{a} {b}");
        }
    }

    #[test]
    fn pan_puts_the_sound_on_one_side_with_equal_power() {
        let side = |pan: f32| {
            let mut m = Mixer::new(RATE);
            m.set_master(1.0);
            m.play(tone(4800, 0.3, 500.0), Play { pan, ..dry() });
            let out = render(&mut m, 4800);
            let l = energy(out.iter().step_by(2).copied());
            let r = energy(out.iter().skip(1).step_by(2).copied());
            (l, r)
        };
        let (l, r) = side(-1.0);
        assert!(l > 100.0 * r.max(1e-9), "hard left: {l} {r}");
        let (l, r) = side(1.0);
        assert!(r > 100.0 * l.max(1e-9), "hard right: {l} {r}");
        let (l, r) = side(0.0);
        assert!((l - r).abs() < 1e-3 * l, "centre: {l} {r}");
        // Equal power: the total is the same wherever it sits.
        let (cl, cr) = side(0.0);
        let (hl, hr) = side(0.6);
        assert!(((cl + cr) - (hl + hr)).abs() < 0.01 * (cl + cr));
    }

    #[test]
    fn rate_changes_pitch_and_length_and_follows_the_device_rate() {
        // A clip at 48 kHz played on a 44.1 kHz device lasts the same time.
        let mut m = Mixer::new(44_100);
        m.play(tone(4800, 0.3, 400.0), dry());
        render(&mut m, 4400 - 20);
        assert_eq!(m.voices(), 1);
        render(&mut m, 40);
        assert_eq!(m.voices(), 0, "a 0.1 s clip lasts 0.1 s at any device rate");

        // Twice the rate, half the time.
        let mut m = Mixer::new(RATE);
        m.play(tone(4800, 0.3, 400.0), Play { rate: 2.0, ..dry() });
        render(&mut m, 2410);
        assert_eq!(m.voices(), 0);

        // And the pitch doubles: count zero crossings.
        let crossings = |rate: f32| {
            let mut m = Mixer::new(RATE);
            m.set_master(1.0);
            m.play(tone(48_000, 0.3, 400.0), Play { rate, ..dry() });
            let out = render(&mut m, 12_000);
            out.chunks(2)
                .map(|f| f[0])
                .collect::<Vec<_>>()
                .windows(2)
                .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
                .count()
        };
        let (a, b) = (crossings(1.0), crossings(2.0));
        assert!((b as f32 / a as f32 - 2.0).abs() < 0.05, "{a} {b}");
    }

    #[test]
    fn delay_holds_a_voice_back() {
        let mut m = Mixer::new(RATE);
        m.play(
            tone(4800, 0.5, 440.0),
            Play {
                delay: 0.05,
                ..dry()
            },
        );
        let out = render(&mut m, 2300);
        assert!(out.iter().all(|x| x.abs() < 1e-6), "sounded early");
        let out = render(&mut m, 1000);
        assert!(energy(out.iter().copied()) > 1.0);
    }

    #[test]
    fn the_limiter_keeps_the_master_inside_full_scale() {
        let mut m = Mixer::new(RATE);
        m.set_master(2.0);
        for _ in 0..30 {
            m.play(tone(24_000, 0.9, 120.0), Play::default());
        }
        let out = render(&mut m, 24_000);
        let peak = out.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(peak <= 1.0, "peak {peak}");
        assert!(peak > 0.7, "limited to nothing: {peak}");
        // A more ordinary pile-up: thanks to the look-ahead even its first
        // transient stays under the soft clip's knee.
        let mut m = Mixer::new(RATE);
        for _ in 0..3 {
            m.play(tone(24_000, 0.9, 120.0), dry());
        }
        let out = render(&mut m, 24_000);
        let peak = out.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(peak < KNEE, "transient got through: {peak}");
        assert!(peak > LIMIT * 0.95, "{peak}");
        assert!(out.iter().all(|x| x.is_finite()));
        assert!((soft_clip(0.5) - 0.5).abs() < 1e-6);
        assert!(soft_clip(100.0) <= 1.0 && soft_clip(-100.0) >= -1.0);
    }

    /// Runs `input` (mono, on both sides) through a master bus at unity
    /// gain, giving what came out and the limiter's gain at each frame.
    fn through_master(input: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let mut m = Master::new(RATE as f32);
        m.gain = 1.0;
        input
            .iter()
            .map(|&x| (m.process(x, x).0, m.limit_gain))
            .unzip()
    }

    #[test]
    fn the_limiter_glides_down_before_a_peak_and_never_overshoots() {
        let mut input = vec![0.0f32; 48_000];
        // A lone spike four times over the ceiling, then a loud burst.
        input[1000] = 4.0;
        for (i, x) in input[6000..10_800].iter_mut().enumerate() {
            *x = 3.0 * (std::f32::consts::TAU * 90.0 * i as f32 / RATE as f32).sin();
        }
        let (out, gain) = through_master(&input);
        let worst = out.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(worst <= LIMIT + 1e-4, "overshoot: {worst}");
        // The spike comes out at the ceiling, not squashed far below it.
        let span = (LOOKAHEAD * RATE as f32) as usize;
        let spike = out[1000 + span - 1];
        assert!(spike > 0.97 * LIMIT, "{spike}");
        // No steps: the gain glides across the look-ahead.
        let steepest = gain
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max);
        let depth = 1.0 - LIMIT / 4.0;
        assert!(steepest < 1.3 * depth / (span as f32 / 2.0), "{steepest}");
        // The gain starts down a whole look-ahead before the spike goes out.
        assert!(gain[1000] < 1.0 && gain[1000 - 1] == 1.0, "{}", gain[1000]);
    }

    #[test]
    fn the_limiter_lets_go_slowly_and_leaves_quiet_sound_alone() {
        let mut input = vec![0.0f32; 4 * RATE as usize];
        let burst = RATE as usize / 2;
        for (i, x) in input[..burst].iter_mut().enumerate() {
            *x = 2.0 * (std::f32::consts::TAU * 200.0 * i as f32 / RATE as f32).sin();
        }
        let (_, gain) = through_master(&input);
        let ms = |t: f32| burst + (t * RATE as f32 / 1000.0) as usize;
        assert!(gain[ms(0.0)] < 0.5);
        assert!(gain[ms(60.0)] < ONE_DB_DOWN, "let go too fast");
        assert!(gain[ms(2500.0)] > 0.99, "never let go");
        // A sound under the ceiling passes untouched, and the meter says so.
        let mut m = Mixer::new(RATE);
        m.set_master(1.0);
        m.play(tone(48_000, 1.1, 300.0), dry());
        render(&mut m, 48_000);
        let meter = m.take_meter();
        assert_eq!(meter.lowest_gain, 1.0);
        assert_eq!(meter.reduced, 0);
        assert!(meter.peak > 0.75 && meter.frames == 48_000, "{meter:?}");
        // And a loud one shows on it.
        m.set_master(2.0);
        m.play(tone(48_000, 1.1, 300.0), dry());
        render(&mut m, 48_000);
        let meter = m.take_meter();
        assert!((meter.max_reduction_db() - 4.84).abs() < 0.2, "{meter:?}");
        assert!(meter.reducing_share() > 0.9);
    }

    #[test]
    fn the_master_glides_to_a_new_gain_and_zero_is_silence() {
        let mut m = Mixer::new(RATE);
        let amp = 0.5;
        m.play(tone(RATE as usize * 2, amp, 220.0), dry());
        let before = render(&mut m, 4800);
        let level = before[2400..].iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(level > 0.2, "{level}");
        m.set_master(0.0);
        let out = render(&mut m, 9600);
        // No step anywhere: never a jump bigger than the tone's own.
        let slope = amp * std::f32::consts::TAU * 220.0 / RATE as f32;
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        let jump = left
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max);
        assert!(jump <= slope * 1.1, "{jump} vs {slope}");
        // A tenth of a second on, nothing is left to hear.
        let tail = render(&mut m, 4800);
        let peak = tail.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(peak < 1e-4, "{peak}");
        // Turning it back up glides up again.
        m.set_master(1.0);
        let back = render(&mut m, 4800);
        let peak = back.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(peak > 0.95 * level, "{peak} vs {level}");
    }

    #[test]
    fn the_sliding_minimum_matches_a_plain_scan() {
        let mut s = SlidingMin::new(7);
        let mut seen = Vec::new();
        let mut v = 12_345u32;
        for _ in 0..500 {
            v = v.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let x = (v >> 16) as f32 / 65_536.0;
            seen.push(x);
            let got = s.push(x);
            let want = seen.iter().rev().take(7).fold(f32::MAX, |a, &b| a.min(b));
            assert_eq!(got, want);
        }
    }

    #[test]
    fn the_voice_cap_holds_and_stealing_takes_the_quietest() {
        let mut m = Mixer::new(RATE);
        for i in 0..(MAX_VOICES + 30) {
            let gain = 0.1 + i as f32 * 0.01;
            m.play(tone(48_000, 0.2, 200.0), Play { gain, ..dry() });
            assert!(m.voices() <= MAX_VOICES + FADING_SLOTS);
        }
        // The stolen voices fade out within a few milliseconds.
        render(&mut m, 480);
        assert_eq!(m.voices(), MAX_VOICES);
        // A sound quieter than everything playing is dropped.
        m.play(
            tone(48_000, 0.2, 200.0),
            Play {
                gain: 0.01,
                ..dry()
            },
        );
        assert_eq!(m.voices(), MAX_VOICES);
    }

    #[test]
    fn reverb_sends_leave_a_tail() {
        let mut m = Mixer::new(RATE);
        m.play(
            tone(2400, 0.5, 700.0),
            Play {
                reverb: 1.0,
                ..Play::default()
            },
        );
        render(&mut m, 2400);
        assert_eq!(m.voices(), 0);
        let tail = render(&mut m, 9600);
        let e = energy(tail.iter().copied());
        assert!(e > 1e-3, "no reverb tail: {e}");
        // A dry sound leaves none.
        let mut m = Mixer::new(RATE);
        m.play(tone(2400, 0.5, 700.0), dry());
        // Past the limiter's look-ahead, which holds the end back a moment.
        render(&mut m, 2400 + 400);
        let tail = render(&mut m, 9600);
        let dry = energy(tail.iter().copied());
        assert!(dry < 1e-3 * e, "a dry sound left a tail: {dry} against {e}");
    }

    /// How far under a sound the room's answer sits at a send of `send`,
    /// in dB of energy: a 150 ms burst of darkish noise (most of it under
    /// 1 kHz, as the game's sounds are), its tail run out.
    fn room_under_dry(send: f32) -> f32 {
        let mut v = 7u32;
        let mut lp = [0.0f32; 2];
        let n = 7200;
        let burst: Vec<f32> = (0..n)
            .map(|i| {
                v ^= v << 13;
                v ^= v >> 17;
                v ^= v << 5;
                let x = v as f32 / u32::MAX as f32 - 0.5;
                lp[0] += 0.1 * (x - lp[0]);
                lp[1] += 0.1 * (lp[0] - lp[1]);
                lp[1] * (1.0 - i as f32 / n as f32)
            })
            .collect();
        let clip = Clip::new(burst, RATE);
        let energy_of = |reverb: f32| {
            let mut m = Mixer::new(RATE);
            m.set_master(1.0);
            m.play(clip.clone(), Play { reverb, ..dry() });
            energy(render(&mut m, 3 * RATE as usize).into_iter())
        };
        let (dry, wet) = (energy_of(0.0), energy_of(send));
        10.0 * ((wet - dry).max(1e-12) / dry).log10()
    }

    #[test]
    fn the_room_sits_under_the_dry_sound() {
        // A full send is plainly a room, still well under the sound itself;
        // a small one is a hint of space.
        let full = room_under_dry(1.0);
        assert!((-9.0..-4.0).contains(&full), "{full}");
        let hint = room_under_dry(0.15);
        assert!(hint < -18.0 && hint > -30.0, "{hint}");
    }

    /// The Hann-windowed DFT power of `x` at `hz`.
    fn power_at(x: &[f32], hz: f32) -> f32 {
        let w = std::f32::consts::TAU * hz / RATE as f32;
        let (mut re, mut im) = (0.0f32, 0.0f32);
        for (i, &v) in x.iter().enumerate() {
            let h = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / x.len() as f32).cos();
            re += v * h * (w * i as f32).cos();
            im += v * h * (w * i as f32).sin();
        }
        re * re + im * im
    }

    /// What re-pitching a tone of `hz` by `rate` leaves below 16 kHz that
    /// is not the tone at its new pitch, in dB against that tone: the
    /// interpolator's images, and anything pitched past the top, folded
    /// back into hearing.
    fn folded_back(hz: f32, rate: f32) -> f32 {
        let played = |hz: f32, rate: f32| -> Vec<f32> {
            let mut m = Mixer::new(RATE);
            m.set_master(1.0);
            m.play(tone(48_000, 0.5, hz), Play { rate, ..dry() });
            let out: Vec<f32> = render(&mut m, 18_000).chunks(2).map(|f| f[0]).collect();
            out[2000..18_000].to_vec()
        };
        let x = played(hz, rate);
        let at = hz * rate;
        let stray: f32 = (1..320)
            .map(|k| k as f32 * 50.0)
            .filter(|f| (f - at).abs() > 300.0)
            .map(|f| power_at(&x, f))
            .sum();
        // The tone itself, measured the same way at a pitch it keeps.
        let whole = power_at(&played(1000.0, 1.0), 1000.0);
        10.0 * (stray.max(1e-30) / whole).log10()
    }

    #[test]
    fn re_pitching_folds_back_little_in_the_game_s_range() {
        // The game re-pitches by at most about a quarter, and its sounds
        // keep their energy under about 8 kHz: what folds back stays more
        // than 30 dB under what it came from (and that is already well
        // down from the body of the sound).
        for (hz, rate) in [
            (4000.0, 1.04),
            (8000.0, 1.04),
            (8000.0, 1.12),
            (8000.0, 1.25),
        ] {
            let f = folded_back(hz, rate);
            assert!(f < -30.0, "{hz} Hz at {rate}: {f} dB");
        }
        // Bright sound pitched far up is another matter: 16 kHz at 1.8
        // folds back only about 16 dB down, which is why cues keep their
        // rates near 1.
        assert!(folded_back(16_000.0, 1.8) > -25.0);
    }

    #[test]
    fn bad_numbers_do_not_poison_the_mix() {
        let mut m = Mixer::new(RATE);
        m.play(
            tone(4800, 0.5, 440.0),
            Play {
                gain: f32::NAN,
                pan: f32::INFINITY,
                rate: f32::NAN,
                reverb: f32::NAN,
                cutoff: f32::NAN,
                delay: f32::NAN,
            },
        );
        m.play(
            tone(4800, 0.5, 440.0),
            Play {
                pan: f32::NAN,
                rate: 0.0,
                ..Play::default()
            },
        );
        m.play(Clip::new(Vec::new(), RATE), Play::default());
        let out = render(&mut m, 4800);
        assert!(out.iter().all(|x| x.is_finite()));
    }

    #[test]
    fn the_low_pass_darkens_a_voice() {
        let bright = |cutoff: f32| {
            let mut m = Mixer::new(RATE);
            m.set_master(1.0);
            m.play(tone(9600, 0.3, 6000.0), Play { cutoff, ..dry() });
            energy(render(&mut m, 9600).into_iter())
        };
        assert!(bright(800.0) < 0.1 * bright(20_000.0));
    }
}
