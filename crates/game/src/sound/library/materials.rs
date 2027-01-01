//! What things are made of: the mode ratios of bone, plate and wood that
//! the recipes ring, and the few blocks more than one group still shares.
//! Each group keeps the rest of its building blocks beside its recipes.

use crate::sound::dsp::*;

/// Ratios of a free bar's first modes: bone, a shaft, a small stick.
pub(super) const BAR: [f32; 4] = [1.0, 2.756, 5.404, 8.933];
/// Ratios of a thick plate's modes: armour, a shield, iron. The upper ones
/// are faint and short, the ting on top of a clang.
pub(super) const PLATE: [f32; 17] = [
    1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.50, 4.15, 4.56, 5.20, 5.85, 6.48, 7.25, 8.13, 9.07,
    10.2,
];
/// Ratios of a wooden board's modes: a chest, a bow's limb.
pub(super) const WOOD: [f32; 4] = [1.0, 2.32, 4.25, 6.63];

/// A hollow knock: a skull, a ribcage, a wooden lid.
pub(super) fn knock(d: &mut Dice, freq: f32, t60: f32, width: f32, bright: f32) -> Vec<f32> {
    let partials: Vec<Partial> = WOOD
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.04),
                t60 * 0.6f32.powf(k) * d.vary(1.0, 0.2),
                0.6f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = strike(d, width, bright);
    modal(&hit, &partials, t60 * 1.4 + 0.02)
}

/// Breath: noise in a band, with a little movement in it. No voice.
pub(super) fn breath(
    d: &mut Dice,
    seconds: f32,
    lo: f32,
    hi: f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let raw = band(&noise(d, samples(seconds)), lo, hi);
    let drift = wander(d, seconds, 0.04);
    raw.iter()
        .enumerate()
        .map(|(i, x)| x * env(time(i)) * (0.8 + 0.2 * drift[i]))
        .collect()
}

/// How far apart things in a solid body start to move, in seconds: a blow
/// runs through it, and never sets it all going in one instant.
const SPREAD: f32 = 0.003;

/// A solid thing struck by `hit`: its strongest modes at `ratios` of `freq`,
/// and between and above them the crowd of weaker ones that any real body
/// has, up to `top` Hz. The crowd is the point. One low note dying quickly
/// is the sound of a bubble or a cork, whatever it is meant for; the same
/// note among many that agree on nothing is a thing with corners.
pub(super) fn solid(
    d: &mut Dice,
    hit: &[f32],
    freq: f32,
    ratios: &[f32],
    t60: f32,
    top: f32,
) -> Vec<f32> {
    let mut modes: Vec<Partial> = Vec::new();
    for (k, &r) in ratios.iter().enumerate() {
        let a = 0.72f32.powi(k as i32) * d.vary(1.0, 0.2);
        modes.push((freq * r * d.vary(1.0, 0.04), t60 * r.powf(-0.45), a));
    }
    let mut r = d.range(1.12, 1.3);
    while freq * r < top {
        let a = 0.75 * r.powf(-0.55) * d.range(0.4, 1.0);
        modes.push((freq * r, t60 * r.powf(-0.5) * d.range(0.6, 1.1), a));
        r *= d.range(1.13, 1.34);
    }
    let mut l = Layers::new();
    for m in modes {
        // A mode answers a push by its pitch; evened out, so that the high
        // ones are there at all.
        let rung = modal(hit, &[m], m.1 * 1.3 + 0.01);
        l.add(&rung, d.range(0.0, SPREAD), m.2);
    }
    l.buf
}

/// The weight of something coming down: a short dark shove of noise from
/// `lo` to `hi` Hz with the ground's own dull answer in it, gone with time
/// constant `tau`. It holds no note and slides nowhere: a low tone falling
/// in pitch is a drum, and nothing here is one.
pub(super) fn heft(d: &mut Dice, lo: f32, hi: f32, tau: f32) -> Vec<f32> {
    let n = samples(tau * 6.0 + 0.02);
    let mut push = band4(&brown(d, n), lo * 0.75, hi * 1.5);
    shape(&mut push, |t| ad(t, 0.0025, tau));
    let mut l = Layers::new();
    l.add(&push, 0.0, 1.0);
    let mut hit = noise(d, samples(0.006));
    shape(&mut hit, |t| bump(t, -0.001, 0.002, 0.006));
    let ground = solid(d, &hit, lo, &[1.0, 1.47], tau * 4.0, hi * 2.0);
    l.add(&ground, 0.0, 0.9);
    drive(&mut l.buf, 1.6);
    l.buf
}

/// One thing dragged over another: it catches and slips, over and over, and
/// each slip knocks the thing's own `body` (Hz and how sharply it answers).
/// `rate` is how many slips a second at the fastest, and `env(t)` how hard
/// and how fast it is drawn. Rough hide is slow and low, cloth fast and
/// faint. This, and not a swell of noise, is what rubbing is: noise swelling
/// smoothly is only ever air.
pub(super) fn chafe(
    d: &mut Dice,
    seconds: f32,
    rate: f32,
    body: &[(f32, f32)],
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let n = samples(seconds);
    let mut slips = vec![0.0; n + samples(0.03)];
    let mut t = 0.0;
    while t < seconds {
        let hard = env(t).max(0.0);
        let sign = if d.chance(0.5) { 1.0 } else { -1.0 };
        // Mostly slight, now and then one that jerks.
        let jerk = d.range(0.0, 1.0f32).powi(3);
        slips[samples(t).min(n - 1)] += sign * hard * (0.2 + 0.8 * jerk);
        t += d.range(0.35, 1.9) / (rate * (0.35 + 0.65 * hard));
    }
    // Each slip rounded off well over the body's own notes: left sharp, they
    // tick.
    let top = body.iter().fold(0.0f32, |a, b| a.max(b.0));
    let slips = lowpass4(&slips, 1.8 * top);
    let mut l = Layers::new();
    for (k, &(f, q)) in body.iter().enumerate() {
        let rung = filter(&slips, Shape::BandPass, d.vary(f, 0.06), q);
        l.add(&rung, 0.0, 0.75f32.powi(k as i32));
    }
    l.buf
}

/// What hide, cloth and board answer with when dragged on.
pub(super) const HIDE: [(f32, f32); 4] = [(310.0, 2.5), (720.0, 3.0), (1350.0, 3.0), (2300.0, 2.5)];
/// Stone ground on stone.
pub(super) const GROUND: [(f32, f32); 4] =
    [(240.0, 2.5), (560.0, 2.5), (1100.0, 2.5), (2100.0, 2.0)];
pub(super) const CLOTH: [(f32, f32); 3] = [(300.0, 2.2), (680.0, 2.4), (1300.0, 2.2)];
/// A heap of coin shifting under itself.
pub(super) const PILE: [(f32, f32); 3] = [(1300.0, 4.0), (2100.0, 4.0), (3200.0, 4.0)];

#[cfg(test)]
mod tests {
    use super::super::SoundId::*;
    use super::*;

    /// The most of the first 120 ms of `xs` that any one note has, a third
    /// of an octave wide: next to all of it for a bubble or a cork, and a
    /// third or so for a thing with a body.
    fn one_note(xs: &[f32]) -> f32 {
        let from = xs.iter().position(|x| x.abs() > 0.05 * peak(xs)).unwrap();
        let first = &xs[from..xs.len().min(from + samples(0.12))];
        let step = 1.0 / 0.12;
        let power: Vec<f32> = (0..720)
            .map(|k| {
                let mut wave = (0.0, 0.0);
                for (i, x) in first.iter().enumerate() {
                    let (sin, cos) = (std::f32::consts::TAU * k as f32 * step * time(i)).sin_cos();
                    wave = (wave.0 + x * cos, wave.1 + x * sin);
                }
                wave.0 * wave.0 + wave.1 * wave.1
            })
            .collect();
        let all: f32 = power.iter().sum();
        let third = 2f32.powf(1.0 / 6.0);
        (5..600)
            .map(|k| {
                let (lo, hi) = (k as f32 / third, k as f32 * third);
                power[lo.ceil() as usize..=hi as usize].iter().sum::<f32>() / all
            })
            .fold(0.0, f32::max)
    }

    #[test]
    fn nothing_struck_pops_like_a_cork() {
        let bubble = glide(0.08, 400.0, 400.0, 1.0, |t| ad(t, 0.002, 0.015));
        assert!(one_note(&bubble) > 0.7, "{}", one_note(&bubble));
        for id in [
            UiMove,
            UiPress,
            PackOpen,
            PackClose,
            ChestOpen,
            PickUp,
            Deny,
            Drink,
            HandlePlate,
            HandleLeather,
            HandleWood,
            HandleCloth,
            HandleGlass,
            GateOpen,
            DoorUnbar,
            DoorHeld,
            LeverPull,
            PlateRise,
            Siphon,
            Ambush,
            Flurry,
            RageShort,
            FlintlockReady,
            FindFew,
            FrostBurst,
            CandleLit,
            ChartOpened,
            OilWiped,
            AltarTouched,
            BargainStruck,
            GraveRefused,
            SpikesUp,
            JetLit,
            GasLit,
            TorchSnuffed,
        ] {
            let n = id.variants();
            let share = (0..n).map(|v| one_note(&id.render(v))).sum::<f32>() / n as f32;
            assert!(share < 0.5, "{id:?}: {share}");
        }
    }
}
