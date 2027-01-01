//! The score: bowed strings, low brass, voices, a great drum and, in the
//! Town, a lute, all synthesised.
//!
//! Everything is in F, which is where the dungeon's drone lies (see
//! [`super::ambience`]), and each loop is two parts of different lengths,
//! one to each ear, so that they take minutes to come back to where they
//! started. Any bar of one may therefore fall on any bar of the other, and
//! any layer on any other: the parts are written so that they all agree, or
//! in a fight disagree on purpose.
//!
//! Notes are laid on a loop as on a ring of tape: one that runs past the
//! end goes on at the beginning, so there is no seam to hide.

use std::f32::consts::TAU;

use super::ambience::drift;
use crate::sound::dsp::*;

/// Seconds to a bar, for every layer, and to an eighth of one.
const BAR: f32 = 2.4;
const EIGHTH: f32 = BAR / 8.0;

/// The note `steps` semitones over the F below the bass stave's lowest line.
fn hz(steps: i32) -> f32 {
    87.307 * 2f32.powf(steps as f32 / 12.0)
}

/// Samples in one turn of a [`Tone`].
const TURN: usize = 1024;
/// Nothing in the score reaches over this.
const TOP: f32 = 3200.0;

/// One turn of a steady note as it sounds soft and as it sounds hard: a note
/// moves between the two as it swells, as a bow or a breath does.
struct Tone {
    soft: Vec<f32>,
    hard: Vec<f32>,
}

impl Tone {
    /// The note at `f` whose partial at `hz`, the `k`th, is `amp(k, hz)`
    /// strong when hard; soft, the high ones fade away.
    fn new(d: &mut Dice, f: f32, amp: impl Fn(f32, f32) -> f32) -> Self {
        let (mut soft, mut hard) = (vec![0.0; TURN], vec![0.0; TURN]);
        for k in 1..=(TOP / f) as usize {
            let at = k as f32 * f;
            let strong = amp(k as f32, at);
            let gentle = strong / (1.0 + (at / 650.0).powi(2));
            let phase = d.range(0.0, TAU);
            for i in 0..TURN {
                let x = (TAU * ((k * i) % TURN) as f32 / TURN as f32 + phase).sin();
                soft[i] += gentle * x;
                hard[i] += strong * x;
            }
        }
        Self { soft, hard }
    }

    /// A bowed string: every partial, each weaker than the last, through the
    /// body's own two resonances.
    fn string(d: &mut Dice, f: f32) -> Self {
        Self::new(d, f, |k, at| {
            let body = |centre: f32, width: f32| 1.0 / (1.0 + ((at - centre) / width).powi(2));
            k.powf(-0.9) * (0.35 + body(260.0, 100.0) + 1.3 * body(560.0, 260.0))
        })
    }

    /// Low brass: fuller in the middle than a string, and dark at the top.
    fn brass(d: &mut Dice, f: f32) -> Self {
        Self::new(d, f, |k, at| k.powf(-0.6) / (1.0 + (at / 700.0).powi(4)))
    }

    /// Men's voices on a dark "oh".
    fn voices(d: &mut Dice, f: f32) -> Self {
        Self::new(d, f, |k, at| {
            let formant = |centre: f32, width: f32| 1.0 / (1.0 + ((at - centre) / width).powi(2));
            k.powf(-0.5)
                * (formant(430.0, 110.0)
                    + 0.5 * formant(780.0, 120.0)
                    + 0.06 * formant(2500.0, 250.0))
        })
    }

    /// The tone at `turn` of the way round, `hard` of the way to hard.
    fn at(&self, turn: f64, hard: f32) -> f32 {
        let x = turn.fract() as f32 * TURN as f32;
        let i = x as usize % TURN;
        let t = x.fract();
        let read = |w: &[f32]| w[i] + (w[(i + 1) % TURN] - w[i]) * t;
        read(&self.soft) * (1.0 - hard) + read(&self.hard) * hard
    }
}

/// How a note is played.
#[derive(Clone, Copy)]
struct Touch {
    /// Seconds it takes to come up and to die away.
    rise: f32,
    fall: f32,
    /// How hard it is played, 0..1, at its fullest.
    hard: f32,
    /// How many play it, each a hair out of tune with the rest.
    players: usize,
    /// How much they tremble on it, 0..1.
    tremble: f32,
}

/// A long quiet note, a section's.
const LONG: Touch = Touch {
    rise: 2.2,
    fall: 3.0,
    hard: 0.35,
    players: 3,
    tremble: 0.0,
};

/// A loop being written: a ring of tape.
struct Tape(Vec<f32>);

impl Tape {
    fn new(seconds: f32) -> Self {
        Self(vec![0.0; samples(seconds)])
    }

    /// Lays `xs` down from `at` seconds in, going round the end.
    fn lay(&mut self, xs: &[f32], at: f32, gain: f32) {
        let n = self.0.len();
        let start = samples(at);
        for (i, x) in xs.iter().enumerate() {
            self.0[(start + i) % n] += gain * x;
        }
    }

    /// `tone` at `f` for `seconds` from `at`, dying away included.
    fn note(
        &mut self,
        d: &mut Dice,
        tone: &Tone,
        f: f32,
        (at, seconds): (f32, f32),
        gain: f32,
        how: Touch,
    ) {
        let n = samples(seconds);
        let gain = gain / (how.players as f32).sqrt();
        for _ in 0..how.players {
            let f = f64::from(f * d.vary(1.0, 0.0028));
            let (rate, lag) = (d.range(4.3, 5.4), d.range(0.0, TAU));
            let steady = drift(d, n, 0.35, 0.8, 1.0);
            let bow = d.range(6.4, 8.2);
            let mut turn = f64::from(d.range(0.0, 1.0));
            let xs: Vec<f32> = (0..n)
                .map(|i| {
                    let t = time(i);
                    let up = (t / how.rise).min(1.0);
                    let down = ((seconds - t) / how.fall).clamp(0.0, 1.0);
                    let level = (up * up * (3.0 - 2.0 * up)) * (down * down * (3.0 - 2.0 * down));
                    // The finger only begins to rock once the note is there.
                    let rock = 0.0028 * (t / 1.2).min(1.0) * (TAU * rate * t + lag).sin();
                    turn += f * f64::from(1.0 + rock) / f64::from(SR);
                    let tremble = 1.0 - how.tremble * (0.5 + 0.5 * (TAU * bow * t + lag).sin());
                    tone.at(turn, how.hard * level * steady[i]) * level * steady[i] * tremble
                })
                .collect();
            self.lay(&xs, at, gain);
        }
    }

    /// One stroke on a great drum whose skin sounds at `f`: it rings on, and
    /// is as much skin and shell as it is a note.
    fn drum(&mut self, d: &mut Dice, f: f32, at: f32, gain: f32) {
        const SKIN: [(f32, f32, f32); 6] = [
            (1.0, 1.0, 0.55),
            (1.59, 0.75, 0.34),
            (2.14, 0.5, 0.24),
            (2.65, 0.4, 0.17),
            (3.16, 0.3, 0.12),
            (4.06, 0.2, 0.08),
        ];
        let mut out = vec![0.0; samples(2.2)];
        for (ratio, amp, tau) in SKIN {
            let f = f * d.vary(ratio, 0.012);
            let phase = d.range(0.0, 0.6);
            for (i, o) in out.iter_mut().enumerate() {
                let t = time(i);
                // The skin is tighter for the moment it is pushed in.
                let turns = f * (t + 0.0035 * (1.0 - (-t / 0.05).exp()));
                *o += amp * ad(t, 0.006, tau) * (TAU * turns + phase).sin();
            }
        }
        let fade = out.len() - samples(0.3);
        for (i, o) in out[fade..].iter_mut().enumerate() {
            *o *= 1.0 - time(i) / 0.3;
        }
        let slap = snap(d, 0.022, 160.0, 900.0);
        let k = 0.55 / peak(&slap).max(1e-9);
        for (o, x) in out.iter_mut().zip(&slap) {
            *o += k * x;
        }
        self.lay(&out, at, gain);
    }

    /// A lute string plucked.
    fn lute(&mut self, d: &mut Dice, f: f32, at: f32, gain: f32) {
        let bright = d.range(0.1, 0.18);
        let mut xs = lowpass4(&pluck(d, f, 3.6, bright, 3.0), 1900.0);
        shape(&mut xs, |t| {
            (t / 0.004).min(1.0) * ((3.6 - t) / 0.8).min(1.0)
        });
        let k = gain / peak(&xs).max(1e-9);
        self.lay(&xs, at, k);
    }
}

/// A quiet dungeon: low strings that come and go under it, two notes at a
/// time, and far over them one voice with a few slow notes of a tune it
/// never finishes.
pub(super) fn rest(d: &mut Dice, seconds: f32, ear: usize) -> Vec<f32> {
    let mut tape = Tape::new(seconds);
    // (bar, bars, semitones, gain)
    let low: &[(f32, f32, i32, f32)] = if ear == 0 {
        &[
            (0.0, 5.0, 0, 1.0),
            (0.5, 4.5, 7, 0.7),
            (3.6, 5.2, -4, 1.0),
            (4.2, 4.6, 3, 0.7),
            (7.4, 5.6, -2, 1.0),
            (8.0, 4.8, 5, 0.7),
            (11.6, 5.8, 0, 1.0),
            (12.2, 5.2, 7, 0.7),
        ]
    } else {
        &[
            (0.0, 6.0, 0, 1.0),
            (5.0, 5.0, 3, 0.9),
            (9.0, 6.0, -5, 1.0),
            (14.0, 7.0, 0, 1.0),
            (14.5, 5.5, 7, 0.6),
        ]
    };
    for &(bar, bars, step, gain) in low {
        let tone = Tone::string(d, hz(step));
        tape.note(d, &tone, hz(step), (bar * BAR, bars * BAR), gain, LONG);
    }
    let tune: &[(f32, f32, i32)] = if ear == 0 {
        &[
            (1.5, 2.6, 12),
            (3.5, 3.0, 15),
            (9.5, 2.6, 14),
            (11.5, 3.4, 12),
        ]
    } else {
        &[
            (3.0, 2.6, 19),
            (5.0, 2.4, 17),
            (6.8, 3.6, 15),
            (16.0, 3.2, 12),
        ]
    };
    for &(bar, bars, step) in tune {
        let tone = Tone::voices(d, hz(step));
        let how = Touch {
            rise: 1.4,
            fall: 2.4,
            hard: 0.5,
            ..LONG
        };
        tape.note(d, &tone, hz(step), (bar * BAR, bars * BAR), 0.65, how);
    }
    tape.0
}

/// Something has noticed the player: strings trembling a semitone apart, a
/// tritone in the other ear, and something low turning over under them.
pub(super) fn stalk(d: &mut Dice, seconds: f32, ear: usize) -> Vec<f32> {
    let mut tape = Tape::new(seconds);
    let bars = (seconds / BAR).round() as usize;
    let trembling = Touch {
        rise: 1.6,
        fall: 1.8,
        hard: 0.45,
        players: 3,
        tremble: 0.65,
    };
    let (held, over, under) = if ear == 0 {
        (12, [13, 13, 15, 13], [1, 0])
    } else {
        (19, [18, 20, 18, 18], [0, -1])
    };
    // Two bars and a half each, one every two: never a gap between them.
    for (k, bar) in (0..bars).step_by(2).enumerate() {
        let at = bar as f32 * BAR;
        let tone = Tone::string(d, hz(held));
        tape.note(d, &tone, hz(held), (at, 3.0 * BAR), 0.6, trembling);
        let step = over[k % over.len()];
        let tone = Tone::string(d, hz(step));
        tape.note(
            d,
            &tone,
            hz(step),
            (at + 0.5 * BAR, 2.4 * BAR),
            0.5,
            trembling,
        );
        let step = under[k % under.len()];
        let tone = Tone::string(d, hz(step));
        tape.note(d, &tone, hz(step), (at, 2.6 * BAR), 0.7, LONG);
    }
    tape.0
}

/// The pulse of a fight: low strings digging at one note in eighths and
/// slipping off it, with a great drum under them in threes and a two.
pub(super) fn fight(d: &mut Dice, seconds: f32, ear: usize) -> Vec<f32> {
    let mut tape = Tape::new(seconds);
    let bars = (seconds / BAR).round() as usize;
    let figures: &[[i32; 8]] = if ear == 0 {
        &[[0, 0, 0, 1, 0, 0, 3, 1], [0, 0, 0, 1, 0, 0, -2, -1]]
    } else {
        &[
            [7, 0, 0, 7, 0, 0, 8, 7],
            [7, 0, 0, 6, 0, 0, 3, 1],
            [7, 0, 0, 7, 0, 0, 8, 7],
            [10, 0, 0, 8, 0, 0, 7, 6],
            [7, 0, 0, 6, 0, 0, 3, 1],
        ]
    };
    let dug = Touch {
        rise: 0.03,
        fall: 0.2,
        hard: 0.9,
        players: 2,
        tremble: 0.0,
    };
    for bar in 0..bars {
        let figure = figures[bar % figures.len()];
        for (k, &step) in figure.iter().enumerate() {
            let strong = matches!(k, 0 | 3 | 6);
            let at = (bar * 8 + k) as f32 * EIGHTH;
            let tone = Tone::string(d, hz(step));
            let gain = if strong { 1.0 } else { 0.6 } * d.range(0.9, 1.0);
            tape.note(
                d,
                &tone,
                hz(step),
                (at, if strong { 0.42 } else { 0.32 }),
                gain,
                dug,
            );
        }
        // The left ear's drum is the bigger, and has the first beat; the
        // right's answers it.
        let strokes: &[(usize, f32)] = match (ear, bar % 2) {
            (0, 0) => &[(0, 1.0), (6, 0.55)],
            (0, _) => &[(0, 1.0), (3, 0.5), (6, 0.7)],
            (_, 0) => &[(3, 0.8), (4, 0.4)],
            _ => &[(3, 0.8), (6, 0.5), (7, 0.6)],
        };
        let skin = if ear == 0 { hz(-5) } else { hz(0) };
        for &(k, hard) in strokes {
            tape.drum(d, skin, (bar * 8 + k) as f32 * EIGHTH, 1.3 * hard);
        }
    }
    tape.0
}

/// A boss's weight: low brass that leans on the semitone over the root and
/// lets it go, men's voices over it that will not settle, and a drum for
/// every bar.
pub(super) fn boss(d: &mut Dice, seconds: f32, ear: usize) -> Vec<f32> {
    let mut tape = Tape::new(seconds);
    let bars = (seconds / BAR).round() as usize;
    let leaning = Touch {
        rise: 0.5,
        fall: 1.1,
        hard: 0.9,
        players: 3,
        tremble: 0.0,
    };
    let singing = Touch {
        rise: 0.9,
        fall: 1.4,
        hard: 0.8,
        players: 4,
        tremble: 0.0,
    };
    let (brass, sung): (&[i32], &[[i32; 2]]) = if ear == 0 {
        (
            &[0, 1, 0, -2, 1],
            &[[12, 15], [13, 18], [12, 15], [10, 13], [13, 16]],
        )
    } else {
        (
            &[-5, -4, 0, 1, 0, -1],
            &[[7, 12], [8, 13], [7, 12], [6, 13], [8, 12], [7, 11]],
        )
    };
    for k in 0..bars / 2 {
        let at = (2 * k) as f32 * BAR;
        let root = brass[k % brass.len()];
        for (step, gain) in [(root, 1.0), (root + 12, 0.35)] {
            let tone = Tone::brass(d, hz(step));
            tape.note(d, &tone, hz(step), (at, 2.3 * BAR), gain, leaning);
        }
        for step in sung[k % sung.len()] {
            let tone = Tone::voices(d, hz(step));
            tape.note(d, &tone, hz(step), (at, 2.4 * BAR), 0.9, singing);
        }
    }
    for bar in 0..bars {
        let at = bar as f32 * BAR;
        if ear == 0 {
            tape.drum(d, hz(-12), at, 2.0);
        } else {
            tape.drum(d, hz(-5), at + 4.0 * EIGHTH, 1.5);
            tape.drum(d, hz(-5), at + 7.0 * EIGHTH, 1.1);
        }
    }
    tape.0
}

/// The Town: a lute by a fire somewhere, in no hurry, over strings that
/// hardly move. Five notes that cannot disagree.
pub(super) fn town(d: &mut Dice, seconds: f32, ear: usize) -> Vec<f32> {
    let mut tape = Tape::new(seconds);
    let pad: &[(f32, f32, i32)] = if ear == 0 {
        &[(0.0, 6.0, 0), (5.0, 6.0, 7), (10.0, 7.0, 0)]
    } else {
        &[(0.0, 6.0, 4), (5.0, 6.0, 2), (10.0, 6.0, 7), (15.0, 6.0, 4)]
    };
    for &(bar, bars, step) in pad {
        let tone = Tone::string(d, hz(step));
        let how = Touch { hard: 0.15, ..LONG };
        tape.note(d, &tone, hz(step), (bar * BAR, bars * BAR), 0.17, how);
    }
    // (sixth of a bar, semitones): the left ear has the tune, the right the
    // bass and what answers it.
    let phrases: &[(usize, &[(usize, i32)])] = if ear == 0 {
        &[
            (0, &[(0, 24), (2, 26), (3, 28), (6, 31), (9, 28), (11, 26)]),
            (3, &[(0, 24), (3, 21), (5, 19), (6, 21)]),
            (6, &[(0, 24), (2, 26), (3, 28), (6, 33), (9, 31)]),
            (9, &[(0, 28), (3, 26), (5, 24), (6, 26), (9, 24)]),
            (13, &[(0, 19), (3, 21), (6, 24)]),
        ]
    } else {
        &[
            (0, &[(0, 0), (3, 12), (4, 16), (5, 19)]),
            (2, &[(0, 9), (3, 16), (4, 21)]),
            (4, &[(0, 7), (3, 14), (4, 19)]),
            (6, &[(0, 0), (3, 12), (4, 16), (5, 19)]),
            (9, &[(0, 9), (3, 16), (4, 21)]),
            (11, &[(0, 2), (3, 14), (4, 21)]),
            (13, &[(0, 7), (3, 14), (4, 19)]),
            (15, &[(0, 0), (3, 12), (4, 16)]),
            (18, &[(0, 0), (3, 7), (4, 12)]),
        ]
    };
    for &(bar, notes) in phrases {
        for &(sixth, step) in notes {
            let at = bar as f32 * BAR + sixth as f32 * BAR / 6.0 + d.range(0.0, 0.03);
            let gain = if sixth == 0 { 1.0 } else { d.range(0.6, 0.85) };
            tape.lute(d, hz(step), at, gain);
        }
    }
    tape.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::{LOOP_RATE, LoopId, analysis};

    #[test]
    fn the_score_keeps_time_and_stays_dark() {
        for id in [
            LoopId::ScoreRest,
            LoopId::ScoreStalk,
            LoopId::ScoreFight,
            LoopId::ScoreBoss,
            LoopId::ScoreTown,
        ] {
            for v in 0..id.variants() {
                let xs = id.render(v);
                let at = format!("{}_{}", id.name(), v + 1);
                // Whole bars to the sample, or the two ears drift apart.
                let bar = (BAR * LOOP_RATE as f32).round() as usize;
                assert_eq!(xs.len() % bar, 0, "{at}: {} samples", xs.len());
                let full: Vec<f32> = xs
                    .windows(2)
                    .flat_map(|w| [w[0], 0.5 * (w[0] + w[1])])
                    .collect();
                let s = analysis::measure(&full[..samples(10.0)]);
                assert!(s.high < 0.03, "{at}: above 2 kHz {}", s.high);
                // And never only a rumble: small speakers carry it too.
                assert!(s.mid > 0.15, "{at}: from 250 Hz to 2 kHz {}", s.mid);
                // No long silence, and nothing that leaps out of it.
                let second = LOOP_RATE as usize;
                let levels: Vec<f32> = xs.chunks(second).map(analysis::rms_db).collect();
                let (lo, hi) = levels
                    .iter()
                    .fold((0.0f32, -120.0f32), |(lo, hi), &x| (lo.min(x), hi.max(x)));
                assert!(hi - lo < 14.0, "{at}: from {lo} to {hi} dB");
            }
        }
    }
}
