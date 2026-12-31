//! What a slag golem sounds like: an iron boiler with a fire in it, and no
//! throat anywhere. It creaks, it booms, its bellows labour; what is angry in
//! it is the draught.

use super::{bosses::*, creatures::*, materials::*};
use crate::sound::dsp::*;

/// What iron plate answers with when it is dragged or bent: low, and all of
/// it out of tune with the rest.
const IRON: [(f32, f32); 4] = [(210.0, 5.0), (470.0, 6.0), (830.0, 7.0), (1420.0, 7.0)];

/// The boiler struck: the plate's dull clang with the hollow of it booming
/// behind, `hard` (0 to 1) enough to bring its top out.
fn boiler(d: &mut Dice, freq: f32, t60: f32, hard: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&clank(d, freq, t60, 1500.0 + 1800.0 * hard), 0.0, 0.8);
    // The air shut in it: the same blow heard through the inside.
    let inside = clank(d, 0.61 * freq, 0.7 * t60, 900.0);
    l.add(&helm(&inside, 7.5, 0.55), 0.003, 0.8);
    l.add(
        &slump(d, 0.8 * freq, 0.4 * freq, 0.05, 700.0, 0.5),
        0.0,
        0.5,
    );
    l.buf
}

/// Iron turned on a seized pin or a rusted seam for `seconds`, as hard as
/// `env(t)`: it catches and gives, `rate` times a second at the most.
fn creak(d: &mut Dice, seconds: f32, rate: f32, env: impl Fn(f32) -> f32) -> Vec<f32> {
    helm(&chafe(d, seconds, rate, &IRON, env), 5.0, 0.35)
}

/// A slag golem's grate swinging open on its fire: the pin shrieks dully, the
/// door bangs back against the boiler, and the draught takes hold behind it.
pub(super) fn notice_golem(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let swing = d.range(0.36, 0.44);
    let hinge = creak(d, swing, 120.0, |t| {
        (0.25 + 0.75 * t / swing) * bump(t, 0.0, 0.8 * swing, swing)
    });
    l.add(&hinge, 0.0, 0.7);
    let f = d.vary(128.0, 0.06);
    l.add(&boiler(d, f, 0.75, 0.8), swing, 1.0);
    l.add(
        &boiler(d, 1.2 * f, 0.35, 0.4),
        swing + d.range(0.13, 0.17),
        0.35,
    );
    // The fire standing up in it, and settling to its work.
    let roar = blaze(d, 1.5, 70.0, 480.0, |t| bump(t, 0.0, 0.45, 1.5));
    l.add(&roar, swing + 0.02, 0.85);
    crackle(
        d,
        &mut l,
        swing + 0.1,
        swing + 1.3,
        |u| 16.0 - 10.0 * u,
        0.25,
    );
    thick(l, 1.4, 3600.0)
}

/// A slag golem hauling an arm back: the shoulder groaning round, and the
/// chain in its fist pulled tight.
pub(super) fn tell_golem(d: &mut Dice) -> Vec<f32> {
    let long = d.range(0.72, 0.8);
    let mut l = Layers::new();
    let haul = creak(d, long, 70.0, |t| {
        (0.3 + 0.7 * t / long) * bump(t, 0.0, 0.85 * long, long)
    });
    l.add(&haul, 0.0, 1.0);
    let load = grind(
        d,
        long,
        |t| 260.0 + 160.0 * t / long,
        (14.0, 34.0),
        |t| bump(t, 0.0, 0.8 * long, long),
    );
    l.add(&load, 0.0, 0.6);
    let slack = links(
        d,
        0.45,
        (700.0, 1300.0),
        |u| 8.0 + 16.0 * u,
        |u| 0.3 + 0.7 * u,
    );
    l.add(&slack, 0.25, 0.22);
    let f = d.vary(190.0, 0.08);
    l.add(&clank(d, f, 0.2, 1800.0), long - 0.03, 0.4);
    darken(&l, 3200.0)
}

/// A slag golem's fire going out and its iron coming down: the draught
/// choking off, the frame groaning over, and then the boiler on the floor
/// with everything that hung from it after.
pub(super) fn death_golem(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let out = d.range(0.55, 0.65);
    let choking = blaze(d, out + 0.1, 60.0, 420.0, |t| {
        let u = (t / out).min(1.0);
        (1.0 - u).powf(0.8) * (0.6 + 0.4 * (t * (52.0 - 30.0 * u)).sin())
    });
    l.add(&choking, 0.0, 0.7);
    let lean = creak(d, 0.7, 46.0, |t| bump(t, 0.0, 0.5, 0.7));
    l.add(&lean, 0.12, 0.8);
    // Its knees, and then all of it.
    let knees = d.range(0.45, 0.52);
    let f = d.vary(150.0, 0.06);
    l.add(&boiler(d, f, 0.3, 0.3), knees, 0.5);
    let down = knees + d.range(0.36, 0.44);
    l.add(&slump(d, 74.0, 31.0, 0.16, 800.0, 0.9), down, 1.0);
    let f = d.vary(104.0, 0.05);
    l.add(&boiler(d, f, 1.0, 0.7), down + 0.004, 0.95);
    l.add(&block_down(d, 135.0, 0.9), down + 0.02, 0.6);
    // What came off it: plate, clinker and chain, less and less.
    for _ in 0..d.int(7, 10) {
        let u: f32 = d.range(0.0, 1.0);
        let at = down + 0.08 + 0.95 * u.powf(1.4);
        let gain = d.range(0.25, 0.5) * (1.0 - 0.7 * u);
        if d.chance(0.45) {
            let f = d.range(230.0, 520.0);
            l.add(&clank(d, f, 0.3, 2600.0), at, gain);
        } else {
            let f = d.range(180.0, 420.0);
            l.add(&block_down(d, f, 0.5), at, gain);
        }
    }
    let chain = links(
        d,
        0.6,
        (650.0, 1200.0),
        |u| 26.0 - 20.0 * u,
        |u| 1.0 - 0.8 * u,
    );
    l.add(&chain, down + 0.15, 0.2);
    pebbles(d, &mut l, 9, down + 0.3, down + 1.4, 0.18);
    // The iron ticking as it cools.
    for at in [1.35, 1.75, 2.3] {
        let f = d.range(900.0, 1500.0);
        l.add(&tick(d, f, 0.03), down + d.vary(at, 0.08), 0.1);
    }
    thick(l, 1.4, 4200.0)
}

/// A slag golem's bellows, by themselves: leather hauled open, the frame of
/// them knocking home, and the fire answering as they are let down.
pub(super) fn idle_golem(d: &mut Dice) -> Vec<f32> {
    let s = d.range(0.92, 1.1);
    let (drawn, blown) = (0.85 * s, 1.15 * s);
    let mut l = Layers::new();
    let hide = [(150.0, 3.0), (320.0, 3.0), (610.0, 3.0)];
    let open = chafe(d, drawn, 34.0, &hide, |t| bump(t, 0.0, 0.5 * drawn, drawn));
    l.add(&open, 0.0, 0.7);
    let f = d.vary(240.0, 0.06);
    l.add(&planks(d, f, 0.07), drawn, 0.35);
    // Fire, and not breath: it is low, and it gutters.
    let fire = blaze(d, blown, 65.0, 360.0, |t| bump(t, 0.0, 0.4 * blown, blown));
    l.add(&fire, drawn + 0.04, 1.0);
    crackle(d, &mut l, drawn + 0.2, drawn + blown, |_| 6.0, 0.16);
    let settle = creak(d, 0.4, 18.0, |t| bump(t, 0.0, 0.2, 0.4));
    l.add(&settle, drawn + blown - 0.45, 0.3);
    darken(&l, 2600.0)
}

/// A slag golem ringing at a blow: dull, for what is in it damps it, and a
/// flake of clinker knocked off.
pub(super) fn hurt_golem(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&snap(d, 0.0025, 900.0, 4500.0), 0.0, 0.3);
    let f = d.vary(172.0, 0.09);
    l.add(&boiler(d, f, 0.42, 1.0), 0.0, 1.0);
    let jar = creak(d, 0.24, 90.0, |t| ad(t, 0.01, 0.08));
    l.add(&jar, 0.02, 0.35);
    pebbles(d, &mut l, 3, 0.08, 0.4, 0.22);
    thick(l, 1.9, 4800.0)
}

/// How long a slag golem is at getting both arms over its head.
const HEAVE: f32 = 1.1;

/// A slag golem heaving both arms up to bring them down: the whole frame
/// groaning under them, the draught climbing with it, and the arms knocking
/// home at the top.
pub(super) fn heave_golem(d: &mut Dice) -> Vec<f32> {
    let off = HEAVE - 0.1;
    let grown = |t: f32| (t / off).clamp(0.0, 1.0);
    let going =
        |t: f32| (0.12 + 0.88 * grown(t).powi(2)) * ((HEAVE - 0.04 - t) / 0.05).clamp(0.0, 1.0);
    let mut l = Layers::new();
    let frame = creak(d, HEAVE, 85.0, going);
    l.add(&frame, 0.0, 0.8);
    let load = grind(
        d,
        HEAVE,
        |t| 230.0 + 330.0 * grown(t).powi(2),
        (12.0, 46.0),
        going,
    );
    l.add(&load, 0.0, 0.8);
    let draught = blaze(d, HEAVE, 70.0, 520.0, going);
    l.add(&draught, 0.0, 0.7);
    let chain = links(
        d,
        off,
        (650.0, 1250.0),
        |u| 5.0 + 18.0 * u,
        |u| 0.15 + 0.85 * u * u,
    );
    l.add(&chain, 0.0, 0.2);
    let f = d.vary(142.0, 0.06);
    l.add(&boiler(d, f, 0.16, 0.5), off, 0.5);
    darken(&l, 3400.0)
}

/// How long a slag golem is at its own grate before it throws.
const STOKE: f32 = 0.95;

/// A slag golem raking slag out of its own belly: the tines in through the
/// bars, the load dragged out scraping over the sill, and the fire off its
/// leash, louder the higher it is held.
pub(super) fn stoke_golem(d: &mut Dice) -> Vec<f32> {
    let grown = |t: f32| (t / STOKE).clamp(0.0, 1.0);
    let shut = |t: f32| ((STOKE - t) / 0.05).clamp(0.0, 1.0);
    let mut l = Layers::new();
    // In between the bars.
    for at in [0.12, 0.17, 0.21] {
        let f = d.range(420.0, 760.0);
        l.add(&clank(d, f, 0.14, 2600.0), at, d.range(0.2, 0.32));
    }
    let drawn = |t: f32| bump(t, 0.0, 0.18, 0.32);
    l.add(&creak(d, 0.32, 150.0, drawn), 0.24, 0.45);
    l.add(&grind(d, 0.32, |_| 640.0, (30.0, 44.0), drawn), 0.24, 0.35);
    let low = blaze(d, STOKE, 80.0, 460.0, |t| {
        (0.08 + 0.92 * grown(t).powf(1.6)) * shut(t)
    });
    l.add(&low, 0.0, 1.0);
    let high = blaze(d, STOKE, 600.0, 1900.0, |t| grown(t).powi(3) * shut(t));
    l.add(&high, 0.0, 0.4);
    crackle(d, &mut l, 0.3, 0.95 * STOKE, |u| 10.0 + 20.0 * u, 0.4);
    darken(&l, 3800.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::dsp::{SR, band4};

    fn energy(xs: &[f32]) -> f32 {
        xs.iter().map(|x| x * x).sum()
    }

    #[test]
    fn it_is_heavy_iron_and_never_shrill() {
        let own = [
            SoundId::NoticeGolem,
            SoundId::TellGolem,
            SoundId::DeathGolem,
            SoundId::IdleGolem,
            SoundId::HurtGolem,
            SoundId::HeaveGolem,
            SoundId::StokeGolem,
        ];
        for id in own {
            let is = mean(id);
            assert!(is.centroid < 900.0 && is.high < 0.05, "{id:?}: {is:?}");
        }
        // Its fire is a bigger one than an imp's.
        let (golem, imp) = (mean(SoundId::StokeGolem), mean(SoundId::GatherImp));
        assert!(golem.centroid < imp.centroid, "{golem:?} {imp:?}");
        // And it falls harder than stone does.
        let (golem, stone) = (mean(SoundId::DeathGolem), mean(SoundId::DeathGuardian));
        assert!(
            golem.seconds > 1.5 && golem.low > 0.6 * stone.low,
            "{golem:?}"
        );
    }

    #[test]
    fn iron_rings_on_after_a_blow_where_stone_does_not() {
        // How much of it is left in the plate's own band a tenth of a second
        // after the blow.
        let rings = |id: SoundId| {
            let of = |xs: Vec<f32>| {
                let plate = band4(&xs, 150.0, 900.0);
                energy(&plate[(0.1 * SR) as usize..]) / energy(&plate)
            };
            (0..id.variants()).map(|v| of(id.render(v))).sum::<f32>() / id.variants() as f32
        };
        let struck = rings(SoundId::HurtGolem);
        assert!((0.05..0.6).contains(&struck), "{struck}");
    }

    #[test]
    fn its_bellows_draw_and_then_blow() {
        for v in 0..SoundId::IdleGolem.variants() {
            let xs = SoundId::IdleGolem.render(v);
            assert!(xs.len() as f32 / SR > 1.6, "{v}");
            let (drawn, blown) = xs.split_at(xs.len() * 2 / 5);
            assert!(energy(blown) > 1.2 * energy(drawn), "{v}");
        }
    }
}
