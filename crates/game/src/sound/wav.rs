//! A WAV file writer: 16-bit PCM, mono or interleaved stereo. Enough to put
//! the synthesised sounds where a person can listen to them.

use std::{io, path::Path};

/// The bytes of a 16-bit PCM WAV file holding `samples` (interleaved when
/// `channels` is 2) at `rate` samples per second. Values outside -1..1 are
/// clamped. Quantised with a little triangular dither from a fixed seed, so
/// quiet tails fade into hiss instead of stepping, and the same input always
/// gives the same file.
pub fn bytes(samples: &[f32], rate: u32, channels: u16) -> Vec<u8> {
    let channels = channels.max(1);
    let data_len = (samples.len() * 2) as u32;
    let block = channels * 2;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
    out.extend_from_slice(&block.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut unit = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    for &s in samples {
        let s = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let dither = unit() - unit();
        let q = (s * 32767.0 + dither).round().clamp(-32768.0, 32767.0) as i16;
        out.extend_from_slice(&q.to_le_bytes());
    }
    out
}

/// Writes `samples` to a WAV file at `path`; see [`bytes`].
pub fn write(path: &Path, samples: &[f32], rate: u32, channels: u16) -> io::Result<()> {
    std::fs::write(path, bytes(samples, rate, channels))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_at(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
    }

    fn u16_at(b: &[u8], at: usize) -> u16 {
        u16::from_le_bytes(b[at..at + 2].try_into().unwrap())
    }

    #[test]
    fn the_header_is_a_valid_pcm_header() {
        let samples = [0.0, 0.5, -0.5, 1.0, -1.0, 2.0, f32::NAN];
        let b = bytes(&samples, 48_000, 1);
        assert_eq!(b.len(), 44 + samples.len() * 2);
        assert_eq!(&b[0..4], b"RIFF");
        assert_eq!(u32_at(&b, 4) as usize, b.len() - 8);
        assert_eq!(&b[8..16], b"WAVEfmt ");
        assert_eq!(u32_at(&b, 16), 16);
        assert_eq!(u16_at(&b, 20), 1, "PCM");
        assert_eq!(u16_at(&b, 22), 1, "mono");
        assert_eq!(u32_at(&b, 24), 48_000);
        assert_eq!(u32_at(&b, 28), 96_000, "byte rate");
        assert_eq!(u16_at(&b, 32), 2, "block align");
        assert_eq!(u16_at(&b, 34), 16, "bits");
        assert_eq!(&b[36..40], b"data");
        assert_eq!(u32_at(&b, 40) as usize, samples.len() * 2);
        let sample = |i: usize| i16::from_le_bytes([b[44 + 2 * i], b[45 + 2 * i]]);
        assert!(sample(0).abs() <= 1);
        assert!((sample(1) - 16384).abs() <= 2);
        assert!((sample(2) + 16384).abs() <= 2);
        assert!(sample(3) >= 32765);
        assert!(sample(4) <= -32765);
        assert!(sample(5) >= 32765, "clamped");
        assert!(sample(6).abs() <= 1, "NaN is silence");

        let stereo = bytes(&[0.1, -0.1, 0.2, -0.2], 44_100, 2);
        assert_eq!(u16_at(&stereo, 22), 2);
        assert_eq!(u32_at(&stereo, 28), 44_100 * 4);
        assert_eq!(u16_at(&stereo, 32), 4);
        assert_eq!(bytes(&samples, 48_000, 1), b, "deterministic");
    }
}
