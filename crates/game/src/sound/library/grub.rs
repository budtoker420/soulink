//! What a grub sounds like: a gullet with nothing behind it but more
//! gullet, and the plates of horn round it knocking together.
//!
//! It has no voice as such. Air is shoved through a length of wet muscle,
//! low and slack and tearing, in pulses, as the muscle works. The rest is
//! the rock it goes through. Those sounds are the warnings, so they grow all
//! the way to what they warn of and stop dead there.

use super::{
    bosses::{block_down, grind, pebbles},
    creatures::*,
    hurts::pain,
};
use crate::sound::dsp::*;

/// Its gullet: long, slack and wet, no two pulses through it alike.
fn gullet(d: &mut Dice) -> Throat {
    Throat {
        formants: [
            (d.vary(330.0, 0.06), 90.0, 1.0),
            (d.vary(790.0, 0.06), 130.0, 0.8),
            (d.vary(1650.0, 0.05), 230.0, 0.45),
            (d.vary(2600.0, 0.05), 340.0, 0.2),
        ],
        open: d.range(0.4, 0.5),
        breath: d.range(0.25, 0.35),
        rough: d.range(0.75, 0.9),
        jitter: 0.06,
        band: (90.0, 3600.0),
    }
}

/// The plates of its mouth knocking together `n` times from `at` on, `gap`
/// seconds apart to begin with, and each gap `closing` times the one before.
fn plates(d: &mut Dice, l: &mut Layers, n: u32, at: f32, gap: f32, closing: f32, gain: f32) {
    let (mut at, mut gap) = (at, gap);
    for i in 0..n {
        // Two of five, by turns: horn, hollow and short.
        let hz = d.vary(if i % 2 == 0 { 560.0 } else { 760.0 }, 0.12);
        let both = tick(d, hz, 0.05);
        l.add(&both, at, gain * d.range(0.65, 1.0));
        l.add(&tick(d, 1.9 * hz, 0.03), at + 0.006, 0.4 * gain);
        at += gap * d.vary(1.0, 0.18);
        gap *= closing;
    }
}

/// A grub's head coming round: its plates rattle and stop, and it draws in
/// the smell of whoever it is in three wet pulls.
pub(super) fn notice_grub(d: &mut Dice) -> Vec<f32> {
    let throat = gullet(d);
    let hz = d.vary(98.0, 0.07);
    let mut l = Layers::new();
    plates(d, &mut l, 5, 0.0, 0.055, 0.88, 0.5);
    let mut keys = vec![key(0.0, hz, 0.0, 0.5, 0.8)];
    let mut from = 0.02;
    for (i, long) in [0.12, 0.13, 0.32].into_iter().enumerate() {
        let up = 1.0 + 0.22 * i as f32;
        let loud = [0.55, 0.7, 1.0][i];
        keys.push(key(from, 0.85 * up * hz, 0.05, 0.4, 0.75));
        keys.push(key(from + 0.45 * long, 1.15 * up * hz, loud, 0.75, 1.1));
        keys.push(key(from + long, 1.3 * up * hz, 0.03, 0.4, 0.9));
        from += long + 0.02;
    }
    l.add(&voice(d, &throat, &keys), 0.2, 1.0);
    l.add(
        &bubbles(d, 0.5, |_| 16.0, |u| 260.0 + 120.0 * u),
        0.26,
        0.22,
    );
    thick(l, 2.2, 4200.0)
}

/// A grub drawing itself up to come down: a gurgling pull of air that rises
/// as it does, its plates parting over it faster and faster.
pub(super) fn tell_grub(d: &mut Dice) -> Vec<f32> {
    let throat = gullet(d);
    let hz = d.vary(104.0, 0.07);
    let keys = [
        key(0.0, 0.8 * hz, 0.0, 0.5, 0.7),
        key(0.06, 0.9 * hz, 0.45, 0.7, 0.8),
        key(0.3, 1.35 * hz, 0.8, 0.85, 1.05),
        key(0.44, 1.95 * hz, 1.0, 0.9, 1.3),
        key(0.51, 1.6 * hz, 0.0, 0.6, 1.1),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    plates(d, &mut l, 7, 0.03, 0.105, 0.78, 0.42);
    thick(l, 2.4, 4600.0)
}

/// A grub going slack: everything in it let out at once in a long tearing
/// gurgle, and its whole length down on the stone, front end last.
pub(super) fn death_grub(d: &mut Dice) -> Vec<f32> {
    let throat = tight(gullet(d));
    let hz = d.vary(150.0, 0.06);
    let keys = [
        key(0.0, 1.2 * hz, 0.0, 0.7, 1.0),
        key(0.04, 1.8 * hz, 1.0, 0.95, 1.35),
        key(0.2, 1.35 * hz, 0.85, 0.9, 1.2),
        key(0.45, 0.85 * hz, 0.6, 0.75, 1.0),
        key(0.8, 0.55 * hz, 0.35, 0.5, 0.85),
        key(1.15, 0.42 * hz, 0.0, 0.2, 0.75),
    ];
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    let let_out = bubbles(d, 0.95, |u| 26.0 - 18.0 * u, |u| 380.0 - 190.0 * u);
    l.add(&let_out, 0.25, 0.4);
    l.add(&body_fall(d, 74.0, 0.09, 1000.0), 0.42, 0.85);
    let head = 0.62 + d.range(0.0, 0.05);
    l.add(&slump(d, 88.0, 46.0, 0.06, 800.0, 0.8), head, 0.55);
    plates(d, &mut l, 3, head + 0.02, 0.07, 1.4, 0.35);
    thick(l, 1.7, 4200.0)
}

/// A grub with nobody by: its plates working, and a swallow.
pub(super) fn idle_grub(d: &mut Dice) -> Vec<f32> {
    let throat = gullet(d);
    let hz = d.vary(82.0, 0.08);
    let mut l = Layers::new();
    let n = d.int(3, 5);
    let gap = d.range(0.09, 0.13);
    plates(d, &mut l, n, 0.0, gap, 1.12, 0.6);
    let at = gap * n as f32 + d.range(0.1, 0.16);
    let keys = [
        key(0.0, hz, 0.0, 0.4, 0.75),
        key(0.1, 1.25 * hz, 0.8, 0.7, 0.95),
        key(0.22, 0.95 * hz, 0.5, 0.65, 0.8),
        key(0.42, 0.7 * hz, 0.0, 0.3, 0.7),
    ];
    l.add(&voice(d, &throat, &keys), at, 0.8);
    l.add(
        &bubbles(d, 0.4, |_| 14.0, |u| 230.0 + 60.0 * u),
        at + 0.05,
        0.3,
    );
    darken(&l, 3600.0)
}

/// A grub crying out at a blow: a wet bark, squeezed out of it.
pub(super) fn hurt_grub(d: &mut Dice) -> Vec<f32> {
    let throat = tight(gullet(d));
    let keys = pain(d, 165.0, 0.36, 1.5, 1.25);
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(
        &bubbles(d, 0.24, |_| 24.0, |u| 420.0 - 120.0 * u),
        0.05,
        0.25,
    );
    plates(d, &mut l, 2, 0.0, 0.05, 1.0, 0.35);
    thick(l, 2.3, 4600.0)
}

/// How long it is at going down, a breath short of its windup.
const GOES_DOWN: f32 = 0.57;
/// And how long the floor works before it breaks out.
const WORKS: f32 = 0.67;

/// Something growing from `from` to 1 over `seconds`, and cut off there.
fn growing(from: f32, seconds: f32) -> impl Fn(f32) -> f32 {
    move |t| {
        let start = (t / 0.03).clamp(0.0, 1.0);
        let stop = ((seconds - t) / 0.035).clamp(0.0, 1.0);
        let u = (t / seconds).clamp(0.0, 1.0);
        start * stop * (from + (1.0 - from) * u.powf(1.6))
    }
}

/// A grub going down through the floor: horn set to stone, biting, and then
/// the flags broken and dragged in after it.
pub(super) fn dive_grub(d: &mut Dice) -> Vec<f32> {
    let pitch = d.vary(420.0, 0.07);
    let mut l = Layers::new();
    let bite = grind(
        d,
        GOES_DOWN,
        |t| pitch * (1.5 - 0.7 * t / GOES_DOWN),
        (30.0, 62.0),
        growing(0.25, GOES_DOWN),
    );
    l.add(&bite, 0.0, 1.0);
    plates(d, &mut l, 6, 0.02, 0.085, 0.82, 0.4);
    // The flags going.
    for (at, hz, gain) in [(0.27, 260.0, 0.45), (0.38, 200.0, 0.65), (0.45, 150.0, 0.7)] {
        let mut flag = block_down(d, hz, 0.7);
        flag.truncate(samples(GOES_DOWN - at));
        shape(&mut flag, |t| ((GOES_DOWN - at - t) / 0.03).clamp(0.0, 1.0));
        l.add(&flag, at, gain);
    }
    darken(&l, 3600.0)
}

/// The floor working where a grub is about to come up: a shudder in the
/// stone that quickens and climbs out of the low end till the flags are
/// jumping in their beds. Under one's feet, and to be got away from.
pub(super) fn rumble_grub(d: &mut Dice) -> Vec<f32> {
    let n = samples(WORKS);
    let swell = growing(0.16, WORKS);
    // The weight of it, shaken faster and faster.
    let mut weight = band4(&brown(d, n), 38.0, 190.0);
    normalize(&mut weight, 1.0);
    let mut turn = 0.0f32;
    for (i, x) in weight.iter_mut().enumerate() {
        let u = time(i) / WORKS;
        turn += (11.0 + 17.0 * u) / SR;
        let shake = 0.5 + 0.5 * (std::f32::consts::TAU * turn).cos();
        *x *= swell(time(i)) * (0.25 + 0.75 * shake * shake);
    }
    let pitch = d.vary(240.0, 0.07);
    let stone = grind(
        d,
        WORKS,
        |t| pitch * (1.0 + 1.3 * t / WORKS),
        (22.0, 46.0),
        growing(0.12, WORKS),
    );
    let mut l = Layers::new();
    l.add(&weight, 0.0, 1.0);
    l.add(&stone, 0.0, 0.85);
    // Flags jumping, each harder than the last.
    let (mut at, mut gap, mut gain) = (0.1, 0.12, 0.2);
    while at < WORKS - 0.07 {
        let hz = d.range(190.0, 330.0);
        let mut flag = block_down(d, hz, 0.4);
        let left = WORKS - at;
        flag.truncate(samples(left));
        shape(&mut flag, |t| ((left - t) / 0.03).clamp(0.0, 1.0));
        l.add(&flag, at, gain);
        at += gap;
        gap *= 0.84;
        gain *= 1.25;
    }
    thick(l, 1.8, 3000.0)
}

/// A grub breaking up out of the floor: the flags burst, and through the
/// noise of them the whole of its gullet opened at once.
pub(super) fn erupt_grub(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 104.0, 40.0, 0.12, 900.0, 0.8), 0.0, 1.0);
    l.add(&block_down(d, 330.0, 0.6), 0.0, 0.8);
    l.add(&block_down(d, 210.0, 0.8), 0.025, 0.7);
    let throat = tight(gullet(d));
    let hz = d.vary(128.0, 0.06);
    let keys = [
        key(0.0, 0.9 * hz, 0.0, 0.7, 1.0),
        key(0.05, 1.7 * hz, 1.0, 0.95, 1.4),
        key(0.3, 1.5 * hz, 0.9, 0.95, 1.35),
        key(0.55, 1.05 * hz, 0.45, 0.8, 1.1),
        key(0.78, 0.75 * hz, 0.0, 0.5, 0.9),
    ];
    l.add(&voice(d, &throat, &keys), 0.03, 0.95);
    // What it threw up, coming down.
    for _ in 0..4 {
        let (hz, at) = (d.range(230.0, 480.0), d.range(0.28, 0.62));
        l.add(&block_down(d, hz, 0.4), at, d.range(0.2, 0.36));
    }
    pebbles(d, &mut l, 10, 0.25, 1.15, 0.2);
    thick(l, 2.0, 4200.0)
}

#[cfg(test)]
mod tests {
    use super::super::SoundId;
    use super::*;

    fn energy(xs: &[f32]) -> f32 {
        xs.iter().map(|x| x * x).sum()
    }

    #[test]
    fn the_floor_works_harder_and_harder_and_then_it_bursts() {
        for v in 0..SoundId::RumbleGrub.variants() {
            let xs = SoundId::RumbleGrub.render(v);
            let part = |from: f32| energy(&xs[samples(from)..samples(from + 0.2)]);
            let (first, second, last) = (part(0.0), part(0.22), part(0.44));
            assert!(
                second > 1.4 * first && last > 1.4 * second,
                "{v}: {first} {second} {last}"
            );
            // Low, and yet not so low that small speakers have none of it.
            let low = energy(&lowpass4(&xs, 160.0)) / energy(&xs);
            assert!((0.2..0.9).contains(&low), "{v}: {low}");
        }
        let burst = SoundId::EruptGrub.render(0);
        assert!(energy(&burst[..samples(0.3)]) > energy(&burst[samples(0.45)..]));
    }

    #[test]
    fn its_plates_are_heard_apart_when_it_is_left_alone() {
        for v in 0..SoundId::IdleGrub.variants() {
            let xs = SoundId::IdleGrub.render(v);
            let blocks: Vec<f32> = xs.chunks(samples(0.012)).map(energy).collect();
            let top = blocks.iter().copied().fold(0.0, f32::max);
            let up: Vec<bool> = blocks.iter().map(|&e| e > 0.08 * top).collect();
            let knocks = up.windows(2).filter(|w| !w[0] && w[1]).count();
            assert!(knocks >= 2, "{v}: {knocks}");
        }
    }
}
