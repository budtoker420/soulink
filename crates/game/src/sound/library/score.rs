//! The score: what the music is made of.

use std::f32::consts::TAU;

use crate::sound::dsp::*;

/// Stands in for a loop until it is written: a fifth that joins itself.
fn stub(seconds: f32, hz: f32) -> Vec<f32> {
    let n = samples(seconds);
    let tone = |hz: f32, i: usize| {
        let turns = f64::from((hz * seconds).round());
        (TAU * (turns * i as f64 / n as f64).fract() as f32).sin()
    };
    (0..n).map(|i| tone(hz, i) + tone(1.5 * hz, i)).collect()
}

pub(super) fn rest(_: &mut Dice, seconds: f32, _ear: usize) -> Vec<f32> {
    stub(seconds, 87.3)
}

pub(super) fn stalk(_: &mut Dice, seconds: f32, _ear: usize) -> Vec<f32> {
    stub(seconds, 92.5)
}

pub(super) fn fight(_: &mut Dice, seconds: f32, _ear: usize) -> Vec<f32> {
    stub(seconds, 103.8)
}

pub(super) fn boss(_: &mut Dice, seconds: f32, _ear: usize) -> Vec<f32> {
    stub(seconds, 65.4)
}

pub(super) fn town(_: &mut Dice, seconds: f32, _ear: usize) -> Vec<f32> {
    stub(seconds, 130.8)
}
