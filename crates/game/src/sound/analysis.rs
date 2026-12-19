//! Measurements of a rendered sound, so its quality can be judged by
//! numbers: level, length, where its energy sits in the spectrum.

use std::f32::consts::TAU;

use super::dsp::{SR, peak};

/// What a sound measures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub seconds: f32,
    pub peak: f32,
    pub rms: f32,
    /// The spectrum's centre of mass, in Hz.
    pub centroid: f32,
    /// Shares of the energy below 250 Hz, from 250 Hz to 2 kHz, and above.
    pub low: f32,
    pub mid: f32,
    pub high: f32,
    /// Mean sample value.
    pub dc: f32,
    /// Largest value in the first and last millisecond.
    pub start: f32,
    pub end: f32,
    /// Share of the length that is more than 40 dB below the peak.
    pub quiet: f32,
}

/// Measures `xs` (mono, at the render rate).
pub fn measure(xs: &[f32]) -> Stats {
    let n = xs.len().max(1);
    let p = peak(xs);
    let rms = (xs.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();
    let ms = (SR * 0.001) as usize;
    let edge = |s: &[f32]| peak(s);
    let (low, mid, high, centroid) = spectrum(xs);
    // Quiet share in 5 ms windows.
    let win = (SR * 0.005) as usize;
    let windows: Vec<f32> = xs.chunks(win).map(peak).collect();
    let quiet =
        windows.iter().filter(|&&w| w < p * 0.01).count() as f32 / windows.len().max(1) as f32;
    Stats {
        seconds: xs.len() as f32 / SR,
        peak: p,
        rms,
        centroid,
        low,
        mid,
        high,
        dc: xs.iter().sum::<f32>() / n as f32,
        start: edge(&xs[..ms.min(xs.len())]),
        end: edge(&xs[xs.len().saturating_sub(ms)..]),
        quiet,
    }
}

/// Band shares and centroid from an averaged, Hann-windowed power spectrum.
/// Frames overlap by three quarters and start a whole frame before the
/// sound, so every sample, the first transient included, counts the same.
fn spectrum(xs: &[f32]) -> (f32, f32, f32, f32) {
    const N: usize = 2048;
    const HOP: usize = N / 4;
    let window: Vec<f32> = (0..N)
        .map(|i| 0.5 - 0.5 * (TAU * i as f32 / N as f32).cos())
        .collect();
    let mut power = vec![0.0f32; N / 2];
    let mut frame = vec![(0.0f32, 0.0f32); N];
    let mut start = HOP as isize - N as isize;
    while start < xs.len() as isize {
        for (i, f) in frame.iter_mut().enumerate() {
            let at = start + i as isize;
            let x = if at < 0 {
                0.0
            } else {
                xs.get(at as usize).copied().unwrap_or(0.0)
            };
            *f = (x * window[i], 0.0);
        }
        fft(&mut frame);
        for (k, p) in power.iter_mut().enumerate() {
            let (re, im) = frame[k];
            *p += re * re + im * im;
        }
        start += HOP as isize;
    }
    let hz = |k: usize| k as f32 * SR / N as f32;
    let total: f32 = power.iter().skip(1).sum();
    if total <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let share = |lo: f32, hi: f32| {
        power
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(k, _)| hz(*k) >= lo && hz(*k) < hi)
            .map(|(_, p)| p)
            .sum::<f32>()
            / total
    };
    let centroid = power
        .iter()
        .enumerate()
        .skip(1)
        .map(|(k, p)| hz(k) * p)
        .sum::<f32>()
        / total;
    (
        share(0.0, 250.0),
        share(250.0, 2000.0),
        share(2000.0, SR),
        centroid,
    )
}

/// An in-place radix-2 FFT. `xs.len()` must be a power of two.
fn fft(xs: &mut [(f32, f32)]) {
    let n = xs.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            xs.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -TAU / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f32).sin_cos();
                let (ar, ai) = xs[start + k];
                let (br, bi) = xs[start + k + len / 2];
                let (tr, ti) = (br * c - bi * s, br * s + bi * c);
                xs[start + k] = (ar + tr, ai + ti);
                xs[start + k + len / 2] = (ar - tr, ai - ti);
            }
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(f: f32) -> Vec<f32> {
        (0..24_000)
            .map(|i| (TAU * f * i as f32 / SR).sin())
            .collect()
    }

    #[test]
    fn a_click_at_the_very_start_counts() {
        // A 1 ms burst of 6 kHz at sample 0, then a long quiet 100 Hz hum
        // with the same energy: they should share about equally.
        let mut xs = vec![0.0f32; 24_000];
        let n = 48;
        let amp_hum = (n as f32 / 24_000.0).sqrt();
        for (i, x) in xs.iter_mut().enumerate() {
            *x = amp_hum * (TAU * 100.0 * i as f32 / SR).sin();
            if i < n {
                *x += (TAU * 6000.0 * i as f32 / SR).sin();
            }
        }
        let s = measure(&xs);
        assert!(s.high > 0.3 && s.low > 0.3, "{s:?}");
    }

    #[test]
    fn a_tone_lands_in_its_band() {
        let s = measure(&tone(100.0));
        assert!(s.low > 0.95, "{s:?}");
        assert!((s.centroid - 100.0).abs() < 30.0, "{s:?}");
        let s = measure(&tone(1000.0));
        assert!(s.mid > 0.95);
        let s = measure(&tone(5000.0));
        assert!(s.high > 0.95);
        assert!((s.peak - 1.0).abs() < 1e-3);
        assert!((s.rms - 0.707).abs() < 0.01);
        assert!((s.seconds - 0.5).abs() < 1e-4);
        assert!(s.dc.abs() < 1e-3);
    }
}
