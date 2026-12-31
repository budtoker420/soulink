//! Creatures crying out as they are hurt, and their feet on the floor.
//!
//! A cry of pain is over before the next blow: at its height within a few
//! hundredths of a second, thrown up in pitch and let fall, out of the same
//! throat its notice and its death come from, so that whoever has heard
//! either knows it. It is driven thick, for it has to be heard through the
//! blow that caused it. What has no throat (the skeleton, the spider, the
//! Guardian) is jarred instead, and what it is made of answers.
//!
//! Feet are heard time and again and have to say two things only: what is
//! coming, and from where. Each is an instant that is easily placed, with
//! as little after it as the thing allows.

use super::{bosses::*, creatures::*, materials::*};
use crate::sound::dsp::*;

// ----- crying out --------------------------------------------------------------------

/// The line of a cry of pain about `hz`, over in `seconds`: thrown up at
/// once to `lift` times its pitch, the mouth wide, then falling away. Now
/// and then it breaks in the middle and catches again, lower.
pub(super) fn pain(d: &mut Dice, hz: f32, seconds: f32, lift: f32, mouth: f32) -> Vec<Key> {
    let (hz, s) = (d.vary(hz, 0.09), d.vary(seconds, 0.14));
    let lift = lift * d.vary(1.0, 0.06);
    let up = d.range(0.018, 0.028);
    let hold = d.range(0.26, 0.4) * s;
    let mut keys = vec![
        key(0.0, 0.85 * hz, 0.0, 0.75, 0.9 * mouth),
        key(up, lift * hz, 1.0, 1.0, mouth),
        key(hold, 0.94 * lift * hz, 0.95, 1.0, mouth),
    ];
    if d.chance(0.4) {
        let gap = hold + 0.13 * s;
        keys.push(key(gap, 0.85 * hz, 0.2, 0.5, 0.9 * mouth));
        keys.push(key(gap + 0.1 * s, hz, 0.75, 0.95, 0.95 * mouth));
    }
    keys.push(key(0.78 * s, 0.82 * hz, 0.4, 0.75, 0.85 * mouth));
    keys.push(key(s, 0.62 * hz, 0.0, 0.3, 0.75 * mouth));
    keys
}

/// A skeleton jarred: the jaw knocked shut on itself, the ribs under it,
/// and the rest of its bones rattling to a stop.
pub(super) fn hurt_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let ribs = d.vary(270.0, 0.12);
    l.add(&knock(d, ribs, 0.08, 0.002, 2600.0), 0.0, 0.9);
    l.add(&slump(d, 130.0, 75.0, 0.025, 700.0, 0.5), 0.0, 0.3);
    let jaw = d.vary(1150.0, 0.12);
    let mut at = 0.004;
    for k in 0..d.int(2, 3) {
        l.add(
            &snap(d, 0.0016, 2200.0, 9000.0),
            at,
            0.5 * 0.7f32.powi(k as i32),
        );
        let f = jaw * d.vary(1.0, 0.1);
        l.add(&tick(d, f, 0.04), at, 0.9 * 0.8f32.powi(k as i32));
        at += d.range(0.035, 0.06);
    }
    let long = d.range(0.2, 0.32);
    let bones = grains(d, long, 55.0, (1100.0, 4200.0), 0.006, |t| {
        (1.0 - t / long).powf(1.4)
    });
    l.add(&bones, 0.02, 0.7);
    for _ in 0..d.int(3, 5) {
        let u: f32 = d.range(0.0, 1.0);
        let f = d.range(700.0, 2300.0);
        l.add(&tick(d, f, 0.03), 0.04 + long * u, 0.55 * (1.0 - 0.7 * u));
    }
    thick(l, 2.2, 9000.0)
}

/// A ghoul hurt: a cracked yelp torn out of the moan it notices with.
pub(super) fn hurt_ghoul(d: &mut Dice) -> Vec<f32> {
    let throat = tight(ghoul_throat(d));
    let keys = pain(d, 132.0, 0.42, 1.3, 1.25);
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    thick(l, 1.9, 6000.0)
}

/// A brute hurt: a bark of rage punched out of its chest, and its plate
/// jolted.
pub(super) fn hurt_brute(d: &mut Dice) -> Vec<f32> {
    let throat = tight(brute_throat(d));
    let keys = pain(d, 80.0, 0.55, 1.28, 1.4);
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.75, 0.35), 0.75), 0.0, 1.0);
    l.add(&slump(d, 95.0, 55.0, 0.05, 500.0, 0.5), 0.0, 0.35);
    let f = d.vary(260.0, 0.1);
    l.add(&clank(d, f, 0.16, 3400.0), d.range(0.0, 0.03), 0.25);
    thick(l, 2.6, 5000.0)
}

/// A lord hurt: more anger than pain, a low bark shut inside the helm.
pub(super) fn hurt_lord(d: &mut Dice) -> Vec<f32> {
    let throat = tight(Throat {
        breath: 0.35,
        ..lord_throat(d)
    });
    let keys = pain(d, 58.0, 0.55, 1.3, 1.3);
    let mut l = Layers::new();
    let bark = great(d, &throat, &keys, (0.75, 0.4), 0.7);
    let inside = helm(&bark, d.range(1.1, 1.5), 0.45);
    l.add(&inside, 0.0, 1.0);
    let f = d.vary(170.0, 0.08);
    l.add(&clank(d, f, 0.3, 3000.0), d.range(0.0, 0.02), 0.35);
    thick(l, 2.4, 5000.0)
}

/// A bloat hurt: a slack groan squeezed out of it, and what is in its belly
/// slopping after.
pub(super) fn hurt_bloat(d: &mut Dice) -> Vec<f32> {
    let throat = tight(bloat_throat(d));
    let keys = pain(d, 92.0, 0.46, 1.25, 1.3);
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    let slop = bubbles(d, 0.26, |u| 34.0 - 18.0 * u, |u| 420.0 - 160.0 * u);
    l.add(&slop, d.range(0.08, 0.14), 0.4);
    thick(l, 1.7, 5000.0)
}

/// A rat hurt: one squeal, up and gone.
pub(super) fn hurt_rat(d: &mut Dice) -> Vec<f32> {
    let throat = rat_throat(d);
    let keys = pain(d, 860.0, 0.2, 1.22, 1.15);
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    thick(l, 1.4, 6000.0)
}

/// A Tomb Guardian struck: no cry in it. The slabs of it jar on each other,
/// the whole weight of it groans, and dust and chips come down.
pub(super) fn hurt_guardian(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&snap(d, 0.002, 1500.0, 7000.0), 0.0, 0.35);
    l.add(&block_down(d, 170.0, 0.7), 0.0, 1.0);
    let long = d.range(0.42, 0.52);
    let pitch = d.vary(480.0, 0.12);
    let jarred = |t: f32| ad(t, 0.015, 0.35 * long) * ((long - t) / 0.1).clamp(0.0, 1.0);
    let jar = grind(d, long, |_| pitch, (58.0, 26.0), jarred);
    l.add(&jar, 0.015, 0.5);
    l.add(&burden(d, long, (46.0, 28.0), jarred), 0.015, 1.0);
    let chips = grains(d, 0.35, 60.0, (900.0, 4200.0), 0.004, |t| {
        (1.0 - t / 0.35).powi(2)
    });
    l.add(&chips, 0.05, 0.2);
    pebbles(d, &mut l, 3, 0.1, 0.45, 0.2);
    thick(l, 2.2, 6000.0)
}

/// A Bone Abbot hurt: its chant knocked off the note, every voice of it,
/// and its bones shaken.
pub(super) fn hurt_abbot(d: &mut Dice) -> Vec<f32> {
    let keys = pain(d, 88.0, 0.56, 1.25, 1.35);
    let mut l = Layers::new();
    l.add(&chant(d, &keys), 0.0, 1.0);
    for _ in 0..d.int(3, 5) {
        let u: f32 = d.range(0.0, 1.0);
        let f = d.range(800.0, 2200.0);
        l.add(&tick(d, f, 0.03), 0.02 + 0.25 * u, 0.35 * (1.0 - 0.6 * u));
    }
    thick(l, 1.8, 5500.0)
}

/// A Broodmother hurt: a short torn screech, with her belly under it.
pub(super) fn hurt_broodmother(d: &mut Dice) -> Vec<f32> {
    let keys = pain(d, 215.0, 0.5, 1.3, 1.25);
    let mut l = Layers::new();
    l.add(&screech(d, &keys, 0.5, 0.9), 0.0, 1.0);
    thick(l, 1.3, 5500.0)
}

/// A Cave Troll hurt: a bellow jolted out of the depth of it. The longest
/// there is, for there is the most of it to feel anything.
pub(super) fn hurt_troll(d: &mut Dice) -> Vec<f32> {
    let throat = tight(troll_throat(d));
    let keys = pain(d, 58.0, 0.85, 1.3, 1.5);
    let mut l = Layers::new();
    l.add(&great(d, &throat, &keys, (0.67, 0.3), 0.7), 0.0, 1.0);
    l.add(&chest(d, 0.7, 0.1), 0.0, 0.3);
    thick(l, 2.0, 4500.0)
}

/// A wight hurt: a rasp knocked out of a dry throat, and its mail jolted.
pub(super) fn hurt_wight(d: &mut Dice) -> Vec<f32> {
    let throat = tight(wight_throat(d));
    let keys = pain(d, 98.0, 0.42, 1.25, 1.3);
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    l.add(&mail(d, 0.24, |t| ad(t, 0.006, 0.07)), 0.0, 0.45);
    thick(l, 2.4, 6500.0)
}

/// A spider hurt: its shell cracked like a nut, and its legs dragged
/// rasping over each other as it draws them in.
pub(super) fn hurt_spider(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let hz = d.vary(1250.0, 0.12);
    l.add(&snap(d, 0.0015, 2500.0, 10_000.0), 0.0, 0.4);
    l.add(&tick(d, hz, 0.04), 0.0, 0.9);
    let long = d.range(0.2, 0.28);
    let rate = d.range(85.0, 105.0);
    let drawn = |t: f32| ad(t, 0.012, 0.3 * long);
    let shell = rasp(d, long, (1500.0, 4200.0), rate, drawn);
    l.add(&shell, 0.008, 0.4);
    let under = rasp(d, long, (560.0, 1350.0), 0.7 * rate, drawn);
    l.add(&under, 0.008, 1.0);
    let legs = patter(d, 0.2, |u| 50.0 - 30.0 * u, 1.5 * hz, |u| 1.0 - 0.7 * u);
    l.add(&legs, 0.06, 0.4);
    thick(l, 2.4, 7000.0)
}

/// An imp hurt: a shriek with no laugh left in it.
pub(super) fn hurt_imp(d: &mut Dice) -> Vec<f32> {
    let throat = tight(imp_throat(d));
    let keys = pain(d, 360.0, 0.3, 1.25, 1.3);
    let mut l = Layers::new();
    l.add(&voice(d, &throat, &keys), 0.0, 1.0);
    thick(l, 1.4, 6500.0)
}

/// A gaoler hurt: a big man's "uff" behind an iron mask, and his keys.
pub(super) fn hurt_gaoler(d: &mut Dice) -> Vec<f32> {
    let throat = tight(gaoler_throat(d));
    let keys = pain(d, 118.0, 0.38, 1.25, 1.2);
    let mut l = Layers::new();
    l.add(&masked(d, &throat, &keys), 0.0, 1.0);
    l.add(&jangle(d, 0.18, 3), d.range(0.02, 0.06), 0.14);
    thick(l, 1.8, 5500.0)
}

// ----- feet ----------------------------------------------------------------------------

/// Where every step starts: the fade every finished sound gets is over
/// before the foot is down, and does not blunt it.
const DOWN: f32 = FADE_IN;

/// A skeleton's foot: dry bone on stone, the heel and then the toes.
pub(super) fn step_bone(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let heel = d.vary(1800.0, 0.15);
    l.add(&snap(d, 0.001, 2500.0, 9500.0), DOWN, 0.6);
    l.add(&tick(d, heel, 0.06), DOWN, 1.0);
    let shin = d.vary(330.0, 0.12);
    l.add(&knock(d, shin, 0.035, 0.002, 1800.0), DOWN, 0.3);
    let mut at = DOWN + d.range(0.04, 0.07);
    for _ in 0..d.int(2, 4) {
        let f = heel * d.range(1.15, 1.7);
        l.add(&tick(d, f, 0.032), at, d.range(0.3, 0.6));
        l.add(&snap(d, 0.001, 3000.0, 9000.0), at, d.range(0.03, 0.08));
        at += d.range(0.012, 0.03);
    }
    thick(l, 2.4, 10_000.0)
}

/// A ghoul's or an imp's foot: a bare sole and claws.
pub(super) fn step_claw(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = DOWN;
    // The claws touch first, and the sole slaps down behind them.
    for _ in 0..d.int(2, 3) {
        let f = d.range(1700.0, 3000.0);
        l.add(&tick(d, f, 0.014), at, d.range(0.45, 0.8));
        l.add(&snap(d, 0.001, 3000.0, 8500.0), at, d.range(0.06, 0.15));
        at += d.range(0.005, 0.014);
    }
    let mut sole = band4(&pink(d, samples(0.07)), 180.0, 1300.0);
    shape(&mut sole, |t| ad(t, 0.0015, 0.012));
    l.add(&sole, at, 0.9);
    l.add(&slump(d, 150.0, 85.0, 0.016, 500.0, 0.3), at, 0.4);
    let long = d.range(0.06, 0.1);
    let drag = chafe(d, long, 260.0, &HIDE, |t| bump(t, 0.0, 0.3 * long, long));
    l.add(&drag, at + 0.02, 0.25);
    thick(l, 2.2, 9000.0)
}

/// An armoured foot: a boot, and iron shifting over it.
pub(super) fn step_boot(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 115.0, 62.0, 0.024, 700.0, 1.2), DOWN, 0.7);
    let heel = d.vary(420.0, 0.12);
    l.add(&knock(d, heel, 0.03, 0.002, 2200.0), DOWN, 0.9);
    l.add(&snap(d, 0.002, 1800.0, 7000.0), DOWN, 0.3);
    let grit = grains(d, 0.1, 90.0, (900.0, 3400.0), 0.004, |t| 1.0 - t / 0.1);
    l.add(&grit, DOWN + 0.01, 0.16);
    let iron = d.range(0.03, 0.06);
    l.add(&mail(d, 0.12, |t| ad(t, 0.01, 0.035)), iron, 0.17);
    let f = d.vary(640.0, 0.15);
    l.add(&clank(d, f, 0.06, 4000.0), iron, 0.2);
    thick(l, 2.4, 8000.0)
}

/// The foot of something huge: the floor feels it.
pub(super) fn step_giant(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&slump(d, 82.0, 38.0, 0.07, 420.0, 0.8), DOWN, 0.9);
    // What a small speaker has of it.
    let sole = d.vary(190.0, 0.08);
    l.add(&knock(d, sole, 0.28, 0.004, 900.0), DOWN, 0.9);
    l.add(&snap(d, 0.003, 700.0, 4000.0), DOWN, 0.35);
    // Grit thrown up by it, coming down.
    let grit = grains(d, 0.3, 70.0, (700.0, 3200.0), 0.004, |t| {
        (1.0 - t / 0.3).powi(2)
    });
    l.add(&grit, 0.03, 0.2);
    thick(l, 1.6, 5000.0)
}

/// A rat's or a spider's feet: a quick light patter.
pub(super) fn step_patter(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = DOWN;
    let n = d.int(4, 6);
    for k in 0..n {
        let f = d.range(1050.0, 2100.0);
        let gain = d.range(0.45, 1.0) * if k + 1 == n { 0.6 } else { 1.0 };
        l.add(&tick(d, f, 0.024), at, gain);
        l.add(&snap(d, 0.0008, 2500.0, 8000.0), at, 0.14 * gain);
        at += d.range(0.022, 0.045);
    }
    let brush = chafe(d, at, 200.0, &HIDE, |t| bump(t, 0.0, 0.5 * at, at));
    l.add(&brush, 0.0, 0.2);
    thick(l, 2.6, 8000.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::{
        bestiary::EnemyKind,
        sound::dsp::{SR, band4, peak},
    };

    fn energy(xs: &[f32]) -> f32 {
        xs.iter().map(|x| x * x).sum()
    }

    #[test]
    fn a_cry_of_pain_comes_at_once_and_is_soon_over() {
        for kind in EnemyKind::ALL {
            let id = kind.def().voice.hurt.id;
            let longest = if kind == EnemyKind::CaveTroll {
                1.1
            } else {
                0.7
            };
            for v in 0..id.variants() {
                let xs = id.render(v);
                let loud = 0.5 * peak(&xs);
                let start = xs.iter().position(|x| x.abs() > loud).unwrap();
                assert!(start as f32 / SR < 0.04, "{id:?} {v}: {start}");
                let seconds = xs.len() as f32 / SR;
                assert!((0.12..longest).contains(&seconds), "{id:?} {v}: {seconds}");
            }
        }
    }

    #[test]
    fn whoever_cries_out_is_known_by_its_notice() {
        for kind in EnemyKind::ALL {
            let voice = kind.def().voice;
            let (hurt, notice) = (mean(voice.hurt.id), mean(voice.notice));
            // Tighter than at rest, but out of the same throat, and shorter.
            let apart = hurt.centroid / notice.centroid;
            assert!((0.7..2.2).contains(&apart), "{kind:?}: {apart}");
            assert!(hurt.seconds < 0.75 * notice.seconds, "{kind:?}: {hurt:?}");
        }
        // And told from one another: the small shrill, the great deep.
        let hurt = |kind: EnemyKind| mean(kind.def().voice.hurt.id).centroid;
        assert!(hurt(EnemyKind::Rat) > 1.2 * hurt(EnemyKind::Imp));
        assert!(hurt(EnemyKind::Imp) > 1.1 * hurt(EnemyKind::Ghoul));
        assert!(hurt(EnemyKind::Ghoul) > 1.3 * hurt(EnemyKind::Brute));
        assert!(hurt(EnemyKind::Brute) > 1.3 * hurt(EnemyKind::CaveTroll));
    }

    #[test]
    fn feet_are_short_and_say_how_big_a_thing_they_carry() {
        let [bone, claw, boot, giant, patter] = [
            SoundId::StepBone,
            SoundId::StepClaw,
            SoundId::StepBoot,
            SoundId::StepGiant,
            SoundId::StepPatter,
        ]
        .map(mean);
        for m in [bone, claw, boot, patter] {
            assert!(m.seconds < 0.25, "{m:?}");
        }
        assert!(giant.seconds < 0.6 && giant.low > 0.85, "{giant:?}");
        // Dry bone is all top, and iron over a boot has weight under it.
        assert!(bone.high > 0.5 && bone.low < 0.1, "{bone:?}");
        assert!(boot.low > claw.low.min(0.2) && patter.low < 0.1, "{boot:?}");
        // The floor feels it, and a small speaker still has some of it.
        for v in 0..SoundId::StepGiant.variants() {
            let xs = SoundId::StepGiant.render(v);
            let part = energy(&band4(&xs, 150.0, 400.0)) / energy(&xs);
            assert!(part > 0.04, "{v}: {part}");
        }
    }
}
