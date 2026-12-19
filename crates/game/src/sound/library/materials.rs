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
