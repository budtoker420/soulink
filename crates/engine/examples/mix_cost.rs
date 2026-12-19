//! How much of the audio thread the mixer takes: mixes 20 s of a busy fight
//! (16 and then 40 voices always sounding, each with a room send, half of
//! them low-passed and re-pitched) and prints the share of real time it
//! took. Run it in the profile the game is run in:
//!
//! `cargo run -p engine --example mix_cost` (and with `--release`).

use std::time::Instant;

use engine::audio::{BLOCK, Clip, Mixer, Play};

const RATE: u32 = 48_000;
const SECONDS: f32 = 20.0;

/// A second of decaying noise: as dense as any clip the game plays.
fn clip(seed: u32) -> Clip {
    let mut s = seed.wrapping_mul(747_796_405).wrapping_add(1);
    let n = RATE as usize;
    let samples = (0..n)
        .map(|i| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let noise = (s as f32 / u32::MAX as f32) * 2.0 - 1.0;
            noise * 0.5 * (-4.0 * i as f32 / n as f32).exp()
        })
        .collect();
    Clip::new(samples, RATE)
}

fn main() {
    let clips: Vec<Clip> = (0..8).map(clip).collect();
    for voices in [16usize, 40] {
        let mut m = Mixer::new(RATE);
        let mut out = vec![0.0f32; BLOCK * 2];
        let blocks = (SECONDS * RATE as f32) as usize / BLOCK;
        let start = Instant::now();
        for b in 0..blocks {
            // Keep the voice count topped up.
            let mut k = b;
            while m.voices() < voices {
                k += 1;
                m.play(
                    clips[k % clips.len()].clone(),
                    Play {
                        gain: 0.05,
                        pan: (k % 7) as f32 / 3.5 - 1.0,
                        rate: if k % 2 == 0 {
                            1.0
                        } else {
                            0.85 + (k % 5) as f32 * 0.1
                        },
                        reverb: 0.3,
                        cutoff: if k % 2 == 0 { 20_000.0 } else { 3000.0 },
                        delay: 0.0,
                    },
                );
            }
            m.render(&mut out);
        }
        let took = start.elapsed().as_secs_f32();
        let real = (blocks * BLOCK) as f32 / RATE as f32;
        println!(
            "{voices:>2} voices: {:.3} s to mix {real:.1} s, {:.2}% of real time",
            took,
            100.0 * took / real
        );
    }
}
