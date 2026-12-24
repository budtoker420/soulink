//! The Swashbuckler's two skills in the hand: the arm run out behind the
//! point, and the blade held up across the view for the next blow. Laid over
//! the weapon's own pose at rest (see [`super::skill_overlay`]), and the same
//! for whatever is held: what they show is the point and the arm.

use engine::glam::{Mat4, Vec3};

use super::{Grip, about_grip, attack_phases, smooth, snap};
use crate::combat::{Fighter, Outcome};

/// Lunge: drawn in beside the ribs, the point already on its mark; then the
/// arm nearly out as the thrust lands, and run out to its whole length after.
const DRAWN: Grip = Grip::new(0.24, -0.24, -0.34, -1.15, 0.5, 0.14);
const LANDED: Grip = Grip::new(0.08, -0.2, -0.6, -1.4, 0.42, 0.08);
const RUN_OUT: Grip = Grip::new(0.03, -0.19, -0.8, -1.46, 0.35, 0.05);
/// The share of a Lunge's windup by which it is drawn, and of its recovery
/// by which the arm is out, and until which it is held there.
const DRAWN_BY: f32 = 0.35;
const OUT_BY: f32 = 0.2;
const OUT_UNTIL: f32 = 0.35;

/// En Garde: the blade up before the face, slanting across the view.
const HELD: Grip = Grip::new(0.17, -0.17, -0.47, -0.18, 0.8, 0.1);
/// The answer: straight out from there.
const ANSWER: Grip = Grip::new(0.05, -0.18, -0.76, -1.42, 0.5, 0.06);
/// The share of En Garde's second in which the blade comes up.
const UP_BY: f32 = 0.12;
/// The share of an answer's recovery by which the point is home, and until
/// which it stays there.
const HOME_BY: f32 = 0.25;
const HOME_UNTIL: f32 = 0.45;

/// `pose` brought `k` of the way (0 to 1) to `grip`, turning the short way.
fn brought_to(pose: Mat4, grip: Mat4, k: f32) -> Mat4 {
    let (_, turned, at) = pose.to_scale_rotation_translation();
    let (_, turn, to) = grip.to_scale_rotation_translation();
    Mat4::from_rotation_translation(turned.slerp(turn, k), at.lerp(to, k))
}

/// The weapon through a Lunge, held at rest as `pose`: drawn in, run out
/// quickening to where it strikes and on to the arm's length, held there a
/// moment and brought home.
pub fn lunge_pose(fighter: &Fighter, pose: Mat4) -> Mat4 {
    let (windup, recover) = attack_phases(fighter);
    let (drawn, landed, out) = (DRAWN.matrix(), LANDED.matrix(), RUN_OUT.matrix());
    if windup < DRAWN_BY {
        brought_to(pose, drawn, smooth(windup / DRAWN_BY))
    } else if windup < 1.0 {
        let x = (windup - DRAWN_BY) / (1.0 - DRAWN_BY);
        brought_to(drawn, landed, x * x)
    } else if recover < OUT_BY {
        let x = 1.0 - recover / OUT_BY;
        brought_to(landed, out, 1.0 - x * x)
    } else {
        let home = smooth((recover - OUT_UNTIL) / (1.0 - OUT_UNTIL));
        brought_to(out, pose, home)
    }
}

/// The weapon through an En Garde, held at rest as `pose`: up quickly and
/// kept there, breathing a little, and jolted by what it turns. If it
/// answers, a thrust from where it was; if nothing came, let slowly down.
pub fn en_garde_pose(fighter: &Fighter, pose: Mat4, time: f32) -> Mat4 {
    let (windup, recover) = attack_phases(fighter);
    let breath = Vec3::Y * 0.006 * (time * 3.1).sin();
    let mut held = Mat4::from_translation(breath) * HELD.matrix();
    if fighter.has_answered() {
        let answer = ANSWER.matrix();
        return if recover < HOME_BY {
            let x = 1.0 - recover / HOME_BY;
            brought_to(held, answer, 1.0 - x * x)
        } else {
            let home = smooth((recover - HOME_UNTIL) / (1.0 - HOME_UNTIL));
            brought_to(answer, pose, home)
        };
    }
    if let Some((Outcome::Parried, age)) = fighter.recoil {
        let jolt = snap(age, 0.03, 0.05);
        let kick = Vec3::new(0.05, 0.05, 0.05) * jolt;
        held = about_grip(held, kick, Mat4::from_rotation_z(-0.45 * jolt));
    }
    if windup < 1.0 {
        brought_to(pose, held, smooth(windup / UP_BY))
    } else {
        brought_to(held, pose, smooth(recover))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{Swing, Weapon},
        items::WeaponKind,
        moves::testing::*,
        skills::Skill,
    };

    const BLADES: [WeaponKind; 2] = [WeaponKind::Sword, WeaponKind::Dagger];

    /// Where the grip is, and which way the point is turned.
    fn grip_and_point(m: Mat4) -> (Vec3, Vec3) {
        (at(m, Vec3::ZERO), m.transform_vector3(Vec3::Y))
    }

    #[test]
    fn a_lunge_runs_the_arm_out_long_behind_the_point() {
        for kind in BLADES {
            let f = mid_skill(Skill::Lunge, Some(kind), 0.0);
            let (windup, recover) = f.swing_times();
            let pose = |t: f32| {
                let p = t / (windup + recover);
                held_pose(kind, &mid_skill(Skill::Lunge, Some(kind), p), 0.0)
            };
            let (rest, _) = grip_and_point(pose(0.0));
            let (drawn, _) = grip_and_point(pose(windup * DRAWN_BY));
            assert!(drawn.z > rest.z + 0.05, "{kind:?} is not drawn: {drawn}");
            // Still going out as it lands, the point ahead.
            let (landed, point) = grip_and_point(pose(windup));
            assert!(landed.z < drawn.z - 0.2 && point.z < -0.9, "{kind:?}");
            let (out, point) = grip_and_point(pose(windup + recover * OUT_BY));
            assert!(out.z < landed.z - 0.1 && point.z < -0.9, "{kind:?} {out}");
        }
    }

    #[test]
    fn the_blade_is_up_across_the_view_all_through_en_garde() {
        for kind in BLADES {
            let at_time = |t: f32| Fighter {
                weapon: Weapon::of(kind, 5.0),
                acting: Some(Skill::EnGarde),
                swing: Swing::WindingUp { t },
                ..Fighter::default()
            };
            for t in [0.15, 0.4, 0.7, 0.99] {
                let (grip, point) = grip_and_point(held_pose(kind, &at_time(t), 0.0));
                // Up, and leaning over to the left.
                assert!(point.y > 0.5 && point.x < -0.4, "{kind:?} {point}");
                assert!(grip.y > -0.25, "{kind:?} {grip}");
            }
            // An answer thrusts from there, and comes home.
            let answering = |t: f32| Fighter {
                swing: Swing::Recovering { t },
                combo: 3,
                ..at_time(0.0)
            };
            let (_, recover) = answering(0.0).swing_times();
            let pose = |r: f32| held_pose(kind, &answering(r * recover), 0.0);
            assert!(pose(0.0).abs_diff_eq(held_pose(kind, &at_time(0.5), 0.0), 1e-3));
            let (grip, point) = grip_and_point(pose(HOME_BY));
            assert!(grip.z < -0.7 && point.z < -0.9, "{kind:?} {grip} {point}");
            let rest = held_pose(kind, &at_rest(&at_time(0.0)), 0.0);
            assert!(pose(1.0).abs_diff_eq(rest, 1e-3), "{kind:?}");
        }
    }

    #[test]
    fn neither_ever_jumps() {
        for skill in [Skill::Lunge, Skill::EnGarde] {
            for kind in BLADES {
                let tip = |p: f32| {
                    let m = held_pose(kind, &mid_skill(skill, Some(kind), p), 0.0);
                    at(m, Vec3::Y * 0.5)
                };
                for i in 0..400 {
                    let p = i as f32 / 400.0;
                    let step = tip(p).distance(tip(p + 1.0 / 400.0));
                    assert!(step < 0.06, "{skill:?} {kind:?} jumps {step} at {p}");
                }
            }
        }
    }
}
