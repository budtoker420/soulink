//! Spells: gathering, letting go, bursting, and failing. A bolt is force
//! and fire. What gathers is under strain, air hauled in and a tone drawn
//! out of it that will not hold still; what is let go cracks and tears; and
//! what bursts is an explosion, with rubble and embers after it. No zaps
//! and no sparkle: only the first instant of a blast is bright, and what
//! lasts is dark.

use std::f32::consts::TAU;

use super::world::{SLAB, dull_knock, low_thump};
use crate::sound::dsp::*;

/// Seconds a cast takes to gather before it is let go.
const GATHER: f32 = 0.3;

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

/// A spell under strain for `g` seconds, then gone: hauled-in air howling
/// up to `top` Hz, a rough low tone climbing from `lo` to `hi` Hz that
/// wavers more the further it is drawn, and a flutter over all of it that
/// quickens to the moment it is let go. `pull` is how late it swells.
fn gather(d: &mut Dice, g: f32, top: f32, (lo, hi): (f32, f32), pull: i32) -> Vec<f32> {
    let seconds = g + 0.05;
    // Stopped dead: what comes next is heard against the quiet.
    let swell = move |t: f32| {
        if t < g {
            (t / g).powi(pull)
        } else {
            (-(t - g) / 0.007).exp()
        }
    };
    let far = move |t: f32| (t / g).min(1.0);
    let mut l = Layers::new();
    let raw = pink(d, samples(seconds));
    let q = d.range(2.2, 3.2);
    let howl = sweep(
        &raw,
        Shape::BandPass,
        |t| 220.0 + (top - 220.0) * far(t).powi(2),
        |t| 0.9 + q * far(t),
    );
    l.add(&howl, 0.0, 1.0);
    // The tone: voices out of true with each other, and unsteady.
    let waver = wander(d, seconds, 0.022);
    for (r, gain) in [(1.0, 0.36), (d.range(1.012, 1.022), 0.27), (2.76, 0.2)] {
        let mut phase = 0.0f32;
        let tone: Vec<f32> = (0..samples(seconds))
            .map(|i| {
                let k = far(time(i));
                let f = r * (lo + (hi - lo) * k * k) * (1.0 + 0.09 * k * waver[i]);
                phase = (phase + TAU * f / SR) % TAU;
                phase.sin()
            })
            .collect();
        l.add(&tone, 0.0, gain);
    }
    l.add(&rumble(d, seconds, 260.0, |_| 1.0), 0.0, 0.3);
    drive(&mut l.buf, 2.2);
    // The flutter: from slow to fast, and from nothing to deep.
    let (slow, fast) = (d.range(9.0, 12.0), d.range(30.0, 38.0));
    shape(&mut l.buf, |t| {
        let turns = slow * t + (fast - slow) * t * t / (2.0 * g);
        let dip = 0.5 - 0.5 * (TAU * turns).cos();
        swell(t) * (1.0 - 0.45 * far(t) * dip)
    });
    // Motes catching as they are pulled in.
    let motes = grains(d, g, 130.0, (1300.0, 4200.0), 0.0018, |t| far(t).powi(3));
    l.add(&motes, 0.0, 0.2);
    l.buf
}

/// The first instant of a blast: a crack up to 12 kHz over in a few
/// milliseconds, on a boom falling from `f0` to `f1` Hz with noise pressed
/// into it until it is one solid thing, `tau` seconds long.
fn blast(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let mut boom = Layers::new();
    boom.add(&low_thump(d, f0, f1, tau), 0.0, 1.0);
    let mut push = band4(&pink(d, samples(tau * 6.0)), 60.0, 1300.0);
    shape(&mut push, |t| ad(t, 0.002, 0.8 * tau));
    boom.add(&push, 0.0, 0.9);
    drive(&mut boom.buf, 2.8);
    l.add(&boom.buf, 0.0, 1.0);
    let crack = snap(d, 0.0028, 500.0, 12_000.0);
    l.add(&crack, 0.0, 1.0);
    l.buf
}

/// What a blast throws about, coming down over `seconds`: bits of stone, a
/// few of them heavy enough to knock, and embers spitting as they die.
fn fallout(d: &mut Dice, seconds: f32) -> Vec<f32> {
    let mut l = Layers::new();
    let fall = move |t: f32| bump(t, 0.02, 0.2 * seconds, seconds);
    let grit = grains(d, seconds, 110.0, (500.0, 2600.0), 0.004, fall);
    l.add(&grit, 0.0, 0.7);
    let embers = grains(d, seconds, 45.0, (1800.0, 6000.0), 0.0014, fall);
    l.add(&embers, 0.0, 0.4);
    for _ in 0..d.int(3, 6) {
        let (at, f) = (d.range(0.12, 0.75) * seconds, d.range(170.0, 420.0));
        let gain = d.range(0.3, 0.9) * fall(at).max(0.2);
        l.add(&dull_knock(d, f, &SLAB, 0.05, 0.002, 2200.0), at, gain);
    }
    l.buf
}

/// Fire tearing: a roar through a low-pass closing from `top` to `low` Hz
/// with time constant `close`, ragged as cloth ripping, shaped by `env`.
fn roar(
    d: &mut Dice,
    seconds: f32,
    (top, low, close): (f32, f32, f32),
    env: impl Fn(f32) -> f32,
) -> Vec<f32> {
    let mut out = rush(
        d,
        seconds,
        |t| low + (top - low) * (-t / close).exp(),
        |_| 1.0,
    );
    let (rip, lick) = (wander(d, seconds, 0.004), wander(d, seconds, 0.045));
    for ((x, r), k) in out.iter_mut().zip(&rip).zip(&lick) {
        *x *= (0.65 + 0.45 * r) * (0.8 + 0.2 * k);
    }
    drive(&mut out, 2.0);
    shape(&mut out, env);
    out
}

/// The last step of a sound that strikes: silence as long as the fade-in,
/// so the fade cannot blunt the crack, and nothing above `top` Hz.
fn struck(l: Layers, top: f32) -> Vec<f32> {
    let mut out = vec![0.0; samples(FADE_IN)];
    out.extend(lowpass4(&l.buf, top));
    out
}

pub(super) fn cast(d: &mut Dice) -> Vec<f32> {
    let (lo, hi) = (d.vary(88.0, 0.08), d.vary(205.0, 0.08));
    let top = d.vary(1500.0, 0.1);
    let l = gather(d, GATHER, top, (lo, hi), 2);
    lowpass4(&l, 4500.0)
}

/// A bolt let go: a crack as it leaves the hand, the shove of it, and the
/// air tearing behind it as it goes.
pub(super) fn bolt_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut shove = Layers::new();
    shove.add(&low_thump(d, 210.0, 72.0, 0.045), 0.0, 1.0);
    shove.add(&rumble(d, 0.2, 700.0, |t| ad(t, 0.002, 0.035)), 0.0, 0.8);
    drive(&mut shove.buf, 2.4);
    l.add(&shove.buf, 0.0, 0.65);
    l.add(&snap(d, 0.002, 900.0, 11_000.0), 0.0, 1.1);
    let top = d.vary(3600.0, 0.12);
    let end = d.range(0.3, 0.36);
    let tear = roar(d, end, (top, 420.0, 0.06), |t| bump(t, 0.0, 0.018, end));
    l.add(&tear, 0.002, 0.85);
    struck(l, 9000.0)
}

pub(super) fn bolt_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&blast(d, 135.0, 46.0, 0.1), 0.0, 1.0);
    // The fire going up, and burning itself out.
    let top = d.vary(3000.0, 0.1);
    let fire = roar(d, 1.0, (top, 380.0, 0.17), |t| ad(t, 0.006, 0.2));
    l.add(&fire, 0.0, 0.95);
    l.add(&rumble(d, 1.0, 260.0, |t| ad(t, 0.03, 0.25)), 0.0, 0.4);
    let seconds = d.range(0.7, 1.0);
    l.add(&fallout(d, seconds), 0.06, 0.38);
    struck(l, 12_000.0)
}

/// A spell that will not take: the tone catches, sags and drops out of the
/// air, with a wet sputter or two after it. Everything a cast does, going
/// the wrong way.
pub(super) fn fizzle(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut puff = band4(&pink(d, samples(0.2)), 150.0, 1300.0);
    shape(&mut puff, |t| ad(t, 0.004, 0.035));
    l.add(&puff, 0.0, 0.8);
    let (from, to) = (d.vary(310.0, 0.08), d.vary(125.0, 0.08));
    let shake = d.range(23.0, 30.0);
    let mut sag = glide(0.34, from, to, 0.1, |t| {
        ad(t, 0.006, 0.09) * (0.65 + 0.35 * (TAU * shake * t).cos())
    });
    drive(&mut sag, 2.5);
    l.add(&sag, 0.0, 0.75);
    let mut at = d.range(0.07, 0.12);
    for k in 0..d.int(2, 4) {
        let len = d.range(0.025, 0.05);
        let mut spit = band4(&pink(d, samples(len)), 350.0, 2200.0);
        shape(&mut spit, |t| bump(t, 0.0, len * 0.2, len));
        l.add(&spit, at, 0.45 * (1.0 - 0.22 * k as f32));
        at += d.range(0.035, 0.085);
    }
    struck(l, 3500.0)
}

// ----- the Mage's skills ------------------------------------------------------------

/// Seconds Nova gathers before it bursts: its windup, which is fixed, so
/// the gathering is cut to end just as the burst begins.
pub(crate) const NOVA_GATHER: f32 = match crate::skills::Skill::Nova.def().windup {
    crate::skills::Time::Fixed(seconds) => seconds,
    crate::skills::Time::Weapon(_) => 0.35,
};

/// Nova gathering: a cast's strain with far more behind it, climbing
/// further and swelling later, at its fullest the moment it bursts and then
/// cut off.
pub(super) fn nova_gather(d: &mut Dice) -> Vec<f32> {
    let (lo, hi) = (d.vary(105.0, 0.06), d.vary(330.0, 0.06));
    let top = d.vary(2100.0, 0.1);
    let l = gather(d, NOVA_GATHER, top, (lo, hi), 3);
    lowpass4(&l, 5000.0)
}

/// The partials of Nova's cold ring against its lowest: struck glass, out
/// of true, so it is no chord.
const COLD: [f32; 5] = [1.0, 1.48, 2.11, 2.93, 3.6];

/// Nova bursting all round the mage: a bolt's burst made bigger. A deeper
/// boom that lasts, fire that takes longer to burn out, the air rushing
/// back in after it with more of the ceiling, and under it all a cold ring
/// like struck glass, low and quiet, dying away.
pub(super) fn nova_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&blast(d, 118.0, 37.0, 0.17), 0.0, 1.0);
    let top = d.vary(3400.0, 0.1);
    let fire = roar(d, 1.6, (top, 340.0, 0.26), |t| ad(t, 0.008, 0.34));
    l.add(&fire, 0.0, 0.95);
    l.add(&rumble(d, 1.6, 260.0, |t| ad(t, 0.04, 0.42)), 0.0, 0.5);
    // The air rushing back in where it was thrown out: a falling band.
    let back = rush(
        d,
        1.1,
        |t| 300.0 + 700.0 * (-t / 0.4).exp(),
        |t| bump(t, 0.0, 0.25, 1.1),
    );
    l.add(&back, 0.12, 0.3);
    let seconds = d.range(1.1, 1.4);
    l.add(&fallout(d, seconds), 0.1, 0.36);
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
    l.add(&modal(&hit, &partials, 1.7), 0.0, 0.14);
    struck(l, 12_000.0)
}

/// Blink: the air snapping shut where the mage was. A hard suck of air into
/// the space left behind, a crack as its sides meet, the thump of it in the
/// chest, and a breath of air settling after.
pub(super) fn blink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let shut = d.range(0.055, 0.07);
    let top = d.vary(2600.0, 0.1);
    let raw = pink(d, samples(shut));
    let mut suck = sweep(
        &raw,
        Shape::BandPass,
        |t| 280.0 + (top - 280.0) * (t / shut).powi(2),
        |_| 1.8,
    );
    drive(&mut suck, 1.8);
    shape(&mut suck, |t| (t / shut).powi(3));
    l.add(&suck, 0.0, 0.8);
    let mut clap = Layers::new();
    clap.add(&low_thump(d, 190.0, 58.0, 0.035), 0.0, 1.0);
    let mut air = band4(&pink(d, samples(0.12)), 80.0, 1700.0);
    shape(&mut air, |t| ad(t, 0.001, 0.02));
    clap.add(&air, 0.0, 0.9);
    drive(&mut clap.buf, 2.6);
    l.add(&clap.buf, shut, 1.0);
    l.add(&snap(d, 0.0018, 700.0, 10_000.0), shut, 0.55);
    let mut settle = band4(&pink(d, samples(0.28)), 250.0, 1300.0);
    shape(&mut settle, |t| ad(t, 0.004, 0.06));
    l.add(&settle, shut + 0.005, 0.22);
    struck(l, 10_000.0)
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
            // The crack of it is bright, and gone at once.
            assert!(m.high < 0.12, "{id:?}: above 2 kHz {}", m.high);
        }
        for id in [
            SoundId::Cast,
            SoundId::Fizzle,
            SoundId::NovaGather,
            SoundId::Blink,
        ] {
            let m = mean(id);
            assert!(m.centroid < 1200.0, "{id:?}: centroid {}", m.centroid);
            assert!(m.high < 0.1, "{id:?}: above 2 kHz {}", m.high);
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
        assert!(nova.centroid < 700.0 && nova.high < 0.12, "{nova:?}");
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
