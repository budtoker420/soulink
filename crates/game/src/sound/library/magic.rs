//! Spells: gathering, letting go, bursting, and failing. A bolt is force
//! and fire, so these are low rushes of air, whoomps and dark roars: no
//! zaps, no sparks, no crackle.

use crate::sound::dsp::*;

/// Seconds a cast takes to gather before it is let go.
const GATHER: f32 = 0.3;

/// A low thump: a clean sine falling in pitch, with no drive to roughen it.
fn low_thump(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.06);
    let f1 = d.vary(f1, 0.05);
    glide(tau * 4.0 + 0.05, f0, f1, tau * 0.6, |t| ad(t, 0.004, tau))
}

/// Air moving: pink noise through a low-pass whose corner is `corner(t)`
/// Hz, shaped by `env(t)`.
fn rush(
    d: &mut Dice,
    seconds: f32,
    corner: impl Fn(f32) -> f32,
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let raw = pink(d, samples(seconds));
    let mut out = sweep(&raw, Shape::LowPass, corner, |_| 0.7);
    shape(&mut out, env);
    out
}

/// Weight in the air: brown noise from 60 Hz up to `hi` Hz, shaped by
/// `env(t)`. Below that it is only drift no speaker can play.
fn rumble(d: &mut Dice, seconds: f32, hi: f32, env: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut out = band4(&brown(d, samples(seconds)), 60.0, hi);
    shape(&mut out, env);
    out
}

pub(super) fn cast(d: &mut Dice) -> Vec<f32> {
    let seconds = GATHER + 0.14;
    let swell = |t: f32| {
        if t < GATHER {
            (t / GATHER).powi(2)
        } else {
            (-(t - GATHER) / 0.04).exp()
        }
    };
    let mut l = Layers::new();
    // Air drawn in: a broad band of pink noise rising as the spell gathers.
    let top = d.vary(900.0, 0.1);
    let raw = pink(d, samples(seconds));
    let air = sweep(
        &raw,
        Shape::BandPass,
        |t| 180.0 + (top - 180.0) * (t / GATHER).min(1.0).powi(2),
        |_| 0.9,
    );
    let mut air = lowpass4(&air, 2000.0);
    shape(&mut air, swell);
    l.add(&air, 0.0, 1.0);
    l.add(&rumble(d, seconds, 300.0, swell), 0.0, 0.45);
    // A quiet low tone under it, two voices drifting against each other.
    let (lo, hi) = (d.vary(100.0, 0.08), d.vary(140.0, 0.08));
    let beat = d.range(1.004, 1.009);
    for (k, f) in [1.0, beat].into_iter().enumerate() {
        let tone = glide(seconds, lo * f, hi * f, GATHER * 0.5, swell);
        l.add(&tone, 0.0, if k == 0 { 0.2 } else { 0.14 });
    }
    lowpass4(&l.buf, 2500.0)
}

pub(super) fn bolt_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The whoomp of it leaving the hand.
    l.add(&low_thump(d, 170.0, 75.0, 0.05), 0.0, 0.6);
    l.add(&rumble(d, 0.3, 500.0, |t| ad(t, 0.004, 0.07)), 0.0, 0.5);
    // A short rush of air after it, darkening as it goes.
    let top = d.vary(1600.0, 0.1);
    let air = rush(
        d,
        0.3,
        |t| 450.0 + (top - 450.0) * (-t / 0.07).exp(),
        |t| bump(t, 0.0, 0.025, 0.3),
    );
    l.add(&air, 0.0, 1.0);
    lowpass4(&l.buf, 2500.0)
}

pub(super) fn bolt_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The blow: a deep thump and a short, heavy push of air.
    l.add(&low_thump(d, 130.0, 55.0, 0.12), 0.0, 0.7);
    let mut push = band4(&brown(d, samples(0.2)), 70.0, 600.0);
    shape(&mut push, |t| ad(t, 0.003, 0.05));
    l.add(&push, 0.0, 0.6);
    // The roar of it burning out: dark noise closing down over a second,
    // flickering a little.
    let seconds = 1.1;
    let top = d.vary(2400.0, 0.1);
    let flicker = wander(d, seconds, 0.05);
    let mut roar = rush(
        d,
        seconds,
        |t| 420.0 + (top - 420.0) * (-t / 0.2).exp(),
        |t| ad(t, 0.006, 0.3),
    );
    roar.iter_mut()
        .zip(&flicker)
        .for_each(|(x, f)| *x *= 0.85 + 0.15 * f);
    l.add(&roar, 0.0, 1.0);
    l.add(&rumble(d, seconds, 400.0, |t| ad(t, 0.01, 0.35)), 0.0, 0.5);
    lowpass4(&l.buf, 3000.0)
}

pub(super) fn fizzle(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // A small dull puff that comes to nothing.
    let mut puff = band4(&pink(d, samples(0.3)), 150.0, 900.0);
    shape(&mut puff, |t| ad(t, 0.006, 0.07));
    l.add(&puff, 0.0, 0.8);
    l.add(&low_thump(d, 170.0, 90.0, 0.03), 0.0, 0.35);
    // A sputter or two as it dies.
    for k in 0..d.int(2, 3) {
        let len = d.range(0.03, 0.05);
        let mut spit = band4(&pink(d, samples(len)), 200.0, 700.0);
        shape(&mut spit, |t| bump(t, 0.0, len * 0.3, len));
        l.add(&spit, d.range(0.06, 0.2), 0.35 * (1.0 - 0.25 * k as f32));
    }
    lowpass4(&l.buf, 1800.0)
}

// ----- the Mage's skills ------------------------------------------------------------

/// Seconds Nova gathers before it bursts: its windup, which is fixed, so
/// the gathering is cut to end just as the burst begins.
pub(crate) const NOVA_GATHER: f32 = match crate::skills::Skill::Nova.def().windup {
    crate::skills::Time::Fixed(seconds) => seconds,
    crate::skills::Time::Weapon(_) => 0.35,
};

/// Nova gathering: air drawn in hard round the mage, its band climbing,
/// a low weight under it and a cold tone rising a long way, all at their
/// fullest the moment it bursts, then cut off.
pub(super) fn nova_gather(d: &mut Dice) -> Vec<f32> {
    let g = NOVA_GATHER;
    let seconds = g + 0.08;
    let swell = move |t: f32| {
        if t < g {
            (t / g).powi(3)
        } else {
            (-(t - g) / 0.015).exp()
        }
    };
    let mut l = Layers::new();
    let top = d.vary(1500.0, 0.1);
    let raw = pink(d, samples(seconds));
    let air = sweep(
        &raw,
        Shape::BandPass,
        |t| 200.0 + (top - 200.0) * (t / g).min(1.0).powi(2),
        |_| 1.0,
    );
    let mut air = lowpass4(&air, 2400.0);
    shape(&mut air, swell);
    l.add(&air, 0.0, 1.0);
    l.add(&rumble(d, seconds, 300.0, swell), 0.0, 0.5);
    // The cold tone: two voices a hair apart, climbing more than an octave.
    let (lo, hi) = (d.vary(150.0, 0.06), d.vary(340.0, 0.06));
    let beat = d.range(1.006, 1.012);
    for (k, f) in [1.0, beat].into_iter().enumerate() {
        let tone = glide(seconds, lo * f, hi * f, g * 0.6, swell);
        l.add(&tone, 0.0, if k == 0 { 0.3 } else { 0.2 });
    }
    lowpass4(&l.buf, 2800.0)
}

/// The partials of Nova's cold ring against its lowest: struck glass, out
/// of true, so it is no chord.
const COLD: [f32; 5] = [1.0, 1.48, 2.11, 2.93, 3.6];

/// Nova bursting all round the mage: a bolt's burst made bigger. A deeper
/// blow and a heavier push, a roar that takes longer to burn out, the air
/// rushing back in after it, and under it all a cold ring like struck
/// glass, low and quiet, dying away.
pub(super) fn nova_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&low_thump(d, 115.0, 40.0, 0.18), 0.0, 0.8);
    let mut push = band4(&brown(d, samples(0.3)), 60.0, 700.0);
    shape(&mut push, |t| ad(t, 0.003, 0.08));
    l.add(&push, 0.0, 0.7);
    let seconds = 1.6;
    let top = d.vary(2800.0, 0.1);
    let flicker = wander(d, seconds, 0.05);
    let mut roar = rush(
        d,
        seconds,
        |t| 380.0 + (top - 380.0) * (-t / 0.3).exp(),
        |t| ad(t, 0.008, 0.42),
    );
    roar.iter_mut()
        .zip(&flicker)
        .for_each(|(x, f)| *x *= 0.85 + 0.15 * f);
    l.add(&roar, 0.0, 1.0);
    l.add(&rumble(d, seconds, 400.0, |t| ad(t, 0.01, 0.5)), 0.0, 0.6);
    // The air rushing back in where it was thrown out: a falling band.
    let back = rush(
        d,
        1.1,
        |t| 300.0 + 700.0 * (-t / 0.4).exp(),
        |t| bump(t, 0.0, 0.25, 1.1),
    );
    l.add(&back, 0.12, 0.3);
    // The cold ring, each partial doubled a hair apart so it shimmers.
    let base = d.vary(240.0, 0.05);
    let mut partials = Vec::new();
    for (k, &r) in COLD.iter().enumerate() {
        let f = base * r * d.vary(1.0, 0.01);
        let (t60, a) = (1.4 * r.powf(-0.5), 0.75f32.powi(k as i32));
        partials.push((f, t60, a));
        partials.push((f * d.range(1.003, 1.006), t60 * 0.9, a * 0.6));
    }
    let hit = strike(d, 0.004, 1800.0);
    l.add(&modal(&hit, &partials, 1.7), 0.0, 0.16);
    lowpass4(&l.buf, 3200.0)
}

/// Blink: the air snapping shut where the mage was. A quick rush into the
/// space left behind, a hollow clap as it closes, and a breath of air
/// settling after.
pub(super) fn blink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let inrush = d.range(0.05, 0.065);
    let top = d.vary(1800.0, 0.1);
    let raw = pink(d, samples(inrush + 0.01));
    let rising = sweep(
        &raw,
        Shape::BandPass,
        |t| 300.0 + (top - 300.0) * (t / inrush).min(1.0),
        |_| 1.2,
    );
    let mut rising = lowpass4(&rising, 2600.0);
    shape(&mut rising, |t| {
        (t / inrush).min(1.0).powi(2) * (1.0 - bump(t, inrush, inrush + 0.01, inrush + 0.02))
    });
    l.add(&rising, 0.0, 0.55);
    // The clap: the two sides of the gap meeting.
    l.add(&low_thump(d, 170.0, 65.0, 0.03), inrush, 1.0);
    let mut clap = band4(&brown(d, samples(0.08)), 80.0, 900.0);
    shape(&mut clap, |t| ad(t, 0.002, 0.018));
    l.add(&clap, inrush, 0.6);
    let mut settle = band4(&pink(d, samples(0.25)), 250.0, 1000.0);
    shape(&mut settle, |t| ad(t, 0.004, 0.06));
    l.add(&settle, inrush + 0.005, 0.3);
    lowpass4(&l.buf, 3000.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};

    #[test]
    fn a_burst_is_bigger_than_the_bolt_leaving() {
        assert!(mean(SoundId::BoltBurst).seconds > mean(SoundId::BoltRelease).seconds);
        assert!(mean(SoundId::BoltBurst).low > mean(SoundId::Fizzle).low);
    }

    #[test]
    fn magic_sits_low() {
        for id in [SoundId::BoltRelease, SoundId::BoltBurst] {
            let m = mean(id);
            assert!(m.centroid < 600.0, "{id:?}: centroid {}", m.centroid);
            assert!(m.low > 0.6, "{id:?}: below 250 Hz {}", m.low);
            assert!(m.high < 0.02, "{id:?}: above 2 kHz {}", m.high);
        }
        for id in [
            SoundId::Cast,
            SoundId::Fizzle,
            SoundId::NovaGather,
            SoundId::Blink,
        ] {
            let m = mean(id);
            assert!(m.centroid < 1200.0, "{id:?}: centroid {}", m.centroid);
            assert!(m.high < 0.05, "{id:?}: above 2 kHz {}", m.high);
        }
    }

    #[test]
    fn a_nova_is_a_bolt_s_burst_made_bigger() {
        let (nova, bolt) = (mean(SoundId::NovaBurst), mean(SoundId::BoltBurst));
        // Longer to burn out, as weighty, and as dark: force, not sparks.
        assert!(nova.seconds > bolt.seconds + 0.3, "{nova:?} {bolt:?}");
        assert!(
            nova.low > 0.5 && nova.low > bolt.low - 0.1,
            "{nova:?} {bolt:?}"
        );
        assert!(nova.centroid < 700.0 && nova.high < 0.03, "{nova:?}");
    }

    #[test]
    fn nova_gathers_to_the_moment_it_bursts() {
        use crate::sound::{analysis::measure, dsp::samples};
        let g = super::NOVA_GATHER;
        assert_eq!(
            crate::skills::Skill::Nova.def().windup,
            crate::skills::Time::Fixed(g)
        );
        for v in 0..SoundId::NovaGather.variants() {
            let s = SoundId::NovaGather.render(v);
            let rms = |a: f32, b: f32| measure(&s[samples(a)..samples(b).min(s.len())]).rms;
            // Growing all the way to the burst, and gone soon after it.
            assert!(rms(g - 0.06, g) > 3.0 * rms(0.05, 0.15), "variant {v}");
            assert!(s.len() < samples(g + 0.12), "variant {v}");
        }
    }

    #[test]
    fn a_blink_is_a_short_clap_of_air() {
        let blink = mean(SoundId::Blink);
        assert!(blink.seconds < 0.45, "{blink:?}");
        assert!(blink.low > 0.3, "{blink:?}");
    }
}
