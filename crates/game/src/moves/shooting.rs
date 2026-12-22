//! How a bow, a crossbow, a staff and a wand move in the player's hands:
//! drawn and loosed, or raised and cast.

use engine::glam::{Mat4, Vec3};

use super::{ViewPose, attack_phases, skill_overlay, smooth, sway, weapon_phases};
use crate::{
    combat::{Attack, Fighter, Swing},
    skills::Skill,
};

/// A bow's transform in view space: canted, raised and steadied as it is
/// drawn, kicking a little on release. A Volley is drawn canted far over,
/// for the fan of arrows; a Piercing Shot is drawn in tighter to the eye
/// and more upright, held longer and straining as it nears full draw, and
/// kicks harder as it goes.
pub fn bow_pose(fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let (windup, recover) = weapon_phases(fighter);
    let drawn = if recover > 0.0 {
        1.0 - smooth(recover)
    } else {
        smooth(windup)
    };
    // Held well out in front: a longbow is tall, and has to fit in view.
    let rest = Vec3::new(0.3, -0.2, -0.8);
    let piercing = fighter.acting == Some(Skill::PiercingShot);
    let (aimed, cant, punch) = match fighter.acting {
        Some(Skill::Volley) => (Vec3::new(0.19, -0.1, -0.72), -0.5, 1.0),
        Some(Skill::PiercingShot) => (Vec3::new(0.13, -0.1, -0.66), 0.3, 2.2),
        _ => (Vec3::new(0.19, -0.1, -0.72), 0.22, 1.0),
    };
    let kick = if recover > 0.0 && recover < 0.3 {
        Vec3::new(0.0, 0.008 * (punch - 1.0), -0.03 * punch) * (1.0 - recover / 0.3)
    } else {
        Vec3::ZERO
    };
    let strain = if piercing && recover == 0.0 {
        Vec3::new(0.0, 0.003 * (time * 61.0).sin(), 0.0) * drawn.powi(4)
    } else {
        Vec3::ZERO
    };
    let pos = rest.lerp(aimed, drawn) + kick + strain + sway(time, moving) * (1.0 - drawn);
    // Cant the top of the bow out to the right, less so when aiming.
    // Turned in across the view as well, so the limbs' curve and the string
    // show rather than a thin line, and nearly straight ahead when aiming.
    let pose = Mat4::from_translation(pos)
        * Mat4::from_rotation_z(-0.4 + cant * drawn)
        * Mat4::from_rotation_y(0.65 - 0.55 * drawn);
    skill_overlay(fighter, pose, time)
}

/// A crossbow's transform in view space.
pub fn crossbow_pose(fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    bow_pose(fighter, time, moving)
}

/// How many ways a weapon shown as `view` has of making its shot, taken in
/// turn (see [`super::turn_of`]).
pub fn ways(_view: ViewPose) -> usize {
    1
}

/// Where each arrow on the string sits on the bow (in the bow's own space)
/// while it is drawn: one for a plain shot or a Piercing Shot, drawn
/// further back for the latter; three for a Volley, fanned in the plane of
/// the bow about their nocks. None while the bow is not being drawn.
pub fn nocked_arrows(fighter: &Fighter) -> Vec<Mat4> {
    if fighter.weapon.attack != Attack::Ranged {
        return Vec::new();
    }
    let Swing::WindingUp { .. } = fighter.swing else {
        return Vec::new();
    };
    let reach = match fighter.acting {
        None | Some(Skill::Volley) => 0.15,
        Some(Skill::PiercingShot) => 0.2,
        Some(_) => return Vec::new(),
    };
    let (windup, _) = attack_phases(fighter);
    // The arrow is 0.46 long and centred; the string sits 0.086 behind the
    // grip. Start with the nock on the string and draw it back.
    let centre = Vec3::new(0.018, 0.0, -0.14 + reach * smooth(windup));
    let nocked = Mat4::from_translation(centre);
    if fighter.acting != Some(Skill::Volley) {
        return vec![nocked];
    }
    let nock = centre + Vec3::new(0.0, 0.0, 0.23);
    let spread = crate::combat::VOLLEY_SPREAD;
    [-spread, 0.0, spread]
        .into_iter()
        .map(|a| {
            Mat4::from_translation(nock)
                * Mat4::from_rotation_x(a)
                * Mat4::from_translation(-nock)
                * nocked
        })
        .collect()
}

/// A staff's or wand's transform in view space: held upright at the side,
/// thrust forward as the spell leaves. A Nova is raised high as it
/// gathers and brought down and out hard as it bursts, held there a
/// moment, then lowered back.
pub fn caster_pose(view: ViewPose, fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let (windup, recover) = weapon_phases(fighter);
    let thrust = if recover > 0.0 {
        1.0 - smooth(recover)
    } else {
        smooth(windup)
    };
    let (rest, cast, rest_pitch, cast_pitch) = if view == ViewPose::Staff {
        // Long, gripped low: sits lower so its head is in view.
        (
            Vec3::new(0.27, -0.5, -0.6),
            Vec3::new(0.2, -0.42, -0.74),
            -0.22,
            -0.7,
        )
    } else {
        (
            Vec3::new(0.24, -0.24, -0.46),
            Vec3::new(0.17, -0.16, -0.58),
            -0.45,
            -1.15,
        )
    };
    let (pos, pitch) = if fighter.acting == Some(Skill::Nova) {
        nova_hold(
            (rest, rest_pitch),
            (cast, cast_pitch),
            windup,
            recover,
            time,
        )
    } else {
        (
            rest.lerp(cast, thrust),
            rest_pitch + (cast_pitch - rest_pitch) * thrust,
        )
    };
    let pose = Mat4::from_translation(pos + sway(time, moving))
        * Mat4::from_rotation_z(0.12)
        * Mat4::from_rotation_x(pitch);
    skill_overlay(fighter, pose, time)
}

/// When a Nova's staff is raised, as a share of the gathering, and how
/// long it is held down and out after it bursts, as a share of the
/// recovery.
const NOVA_RAISED: f32 = 0.75;
const NOVA_HELD: f32 = 0.25;

/// Where a caster is held through a Nova, and its pitch, from its own
/// `rest` and `cast` holds: raised high and tipped back as it gathers,
/// brought down and thrust out further than a cast as it bursts, held
/// there trembling a moment, then lowered back to rest.
fn nova_hold(
    rest: (Vec3, f32),
    cast: (Vec3, f32),
    windup: f32,
    recover: f32,
    time: f32,
) -> (Vec3, f32) {
    let raised = (rest.0 + Vec3::new(-0.05, 0.2, 0.06), rest.1 + 0.3);
    let slammed = (cast.0 + Vec3::new(0.0, -0.06, -0.03), cast.1 - 0.15);
    let mix = |a: (Vec3, f32), b: (Vec3, f32), k: f32| (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k);
    if windup < 1.0 {
        if windup < NOVA_RAISED {
            mix(rest, raised, smooth(windup / NOVA_RAISED))
        } else {
            let x = (windup - NOVA_RAISED) / (1.0 - NOVA_RAISED);
            mix(raised, slammed, x * x)
        }
    } else if recover < NOVA_HELD {
        let tremble = 0.004 * (1.0 - recover / NOVA_HELD) * (time * 53.0).sin();
        (slammed.0 + Vec3::new(0.0, tremble, 0.0), slammed.1)
    } else {
        mix(
            slammed,
            rest,
            smooth((recover - NOVA_HELD) / (1.0 - NOVA_HELD)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::WeaponKind,
        moves::testing::{at, at_rest, fighter_with, held_pose, mid_skill},
    };

    #[test]
    fn the_bow_comes_up_as_it_is_drawn_and_settles_after() {
        let bow = crate::combat::Weapon::of(WeaponKind::Bow, 5.0);
        let grip = |swing| {
            at(
                bow_pose(&fighter_with(WeaponKind::Bow, swing), 0.0, false),
                Vec3::ZERO,
            )
        };
        let rest = grip(Swing::Ready);
        let drawn = grip(Swing::WindingUp { t: bow.windup });
        assert!(drawn.y > rest.y && drawn.x < rest.x, "{drawn} vs {rest}");
        assert!(rest.z < -0.3 && drawn.z < -0.3);
        let settled = grip(Swing::Recovering { t: bow.recover });
        assert!((settled - rest).length() < 1e-3);
    }

    #[test]
    fn casters_thrust_forward_on_the_cast() {
        for kind in [WeaponKind::Staff, WeaponKind::Wand] {
            let w = crate::combat::Weapon::of(kind, 5.0);
            let grip = |swing| {
                at(
                    caster_pose(kind.def().view, &fighter_with(kind, swing), 0.0, false),
                    Vec3::ZERO,
                )
            };
            let tip = |swing| {
                at(
                    caster_pose(kind.def().view, &fighter_with(kind, swing), 0.0, false),
                    Vec3::Y * 0.3,
                )
            };
            let (rest, cast) = (grip(Swing::Ready), grip(Swing::WindingUp { t: w.windup }));
            assert!(cast.z < rest.z - 0.08, "{kind:?} did not thrust");
            // The head tips further forward too.
            assert!(
                tip(Swing::WindingUp { t: w.windup }).z - cast.z < tip(Swing::Ready).z - rest.z
            );
            let back = grip(Swing::Recovering { t: w.recover });
            assert!((back - rest).length() < 1e-3);
        }
    }

    #[test]
    fn the_bow_s_skills_are_drawn_their_own_ways() {
        let bow = Some(WeaponKind::Bow);
        let full = |skill: Option<Skill>| {
            let f = match skill {
                Some(skill) => mid_skill(skill, bow, 0.0),
                None => at_rest(&mid_skill(Skill::Volley, bow, 0.0)),
            };
            let (windup, _) = f.swing_times();
            let f = Fighter {
                swing: Swing::WindingUp { t: windup },
                ..f
            };
            let pose = bow_pose(&f, 0.0, false);
            (f, pose, pose.transform_vector3(Vec3::Y))
        };
        let (plain, plain_pose, plain_up) = full(None);
        let (volley, _, volley_up) = full(Some(Skill::Volley));
        let (piercing, piercing_pose, piercing_up) = full(Some(Skill::PiercingShot));
        // A volley is canted far over; a piercing shot drawn upright and in
        // tighter towards the eye.
        assert!(volley_up.x > plain_up.x + 0.3, "{volley_up} {plain_up}");
        assert!(piercing_up.x < plain_up.x, "{piercing_up} {plain_up}");
        let (g, p) = (at(plain_pose, Vec3::ZERO), at(piercing_pose, Vec3::ZERO));
        assert!(p.x < g.x && p.z > g.z, "{p} {g}");
        // A piercing shot takes longer to draw.
        assert!(piercing.swing_times().0 > plain.swing_times().0 * 1.4);
        // Three arrows on the string for a volley, fanned; one otherwise,
        // drawn further back for a piercing shot; none for a war cry.
        let arrows = nocked_arrows(&volley);
        assert_eq!(arrows.len(), 3);
        let dirs: Vec<Vec3> = arrows
            .iter()
            .map(|m| m.transform_vector3(Vec3::NEG_Z))
            .collect();
        assert!(dirs[0].angle_between(dirs[2]) > 0.25, "{dirs:?}");
        assert_eq!(nocked_arrows(&plain).len(), 1);
        let back = |f: &Fighter| nocked_arrows(f)[0].transform_point3(Vec3::ZERO).z;
        assert!(back(&piercing) > back(&plain) + 0.03);
        let cry = mid_skill(Skill::WarCry, bow, 0.2);
        assert!(nocked_arrows(&cry).is_empty());
    }

    #[test]
    fn a_nova_is_raised_as_it_gathers_and_thrust_down_as_it_bursts() {
        for kind in [WeaponKind::Staff, WeaponKind::Wand] {
            let f = |p| mid_skill(Skill::Nova, Some(kind), p);
            let (windup, recover) = f(0.0).swing_times();
            let total = windup + recover;
            let grip = |p: f32| at(held_pose(kind, &f(p), 0.0), Vec3::ZERO);
            let rest = grip(0.0);
            let raised = grip(NOVA_RAISED * windup / total);
            assert!(raised.y > rest.y + 0.15, "{kind:?}: {raised} vs {rest}");
            let burst = grip(windup / total);
            assert!(burst.z < rest.z - 0.08 && burst.y < raised.y - 0.1);
            // Held out a moment after it bursts.
            let held = grip((windup + 0.5 * NOVA_HELD * recover) / total);
            assert!(
                (held - burst).length() < 0.02,
                "{kind:?}: {held} vs {burst}"
            );
        }
    }
}
