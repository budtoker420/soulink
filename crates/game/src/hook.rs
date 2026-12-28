//! The gaoler's hook and chain, which leave his hand and so are drawn by
//! themselves: where the hook is and how it is turned, and the run of chain
//! from his belt through his left fist to it. Hanging from the fist when he
//! has no use for it; going round over his head as he works up to a throw;
//! flying out ahead of a chain that sags after it; drawn taut to whoever it
//! has hold of; and dragged back in along the floor when it has missed.
//!
//! As with a pose (see [`crate::anim`]) nothing here is kept between
//! frames: it is all worked out from the enemy and the clock.

use std::f32::consts::{PI, TAU};

use engine::glam::{Mat3, Mat4, Vec3};

use crate::{
    anim::ELITE_SCALE,
    combat::{Enemy, Feat, Mind},
    models::{CHAIN_RUN, GAOLER_HIP, HOOK_EYE, gaoler_grip, part},
};

/// How far under his fist the hook's eye hangs when he is not using it.
const HANGS: f32 = 0.085;
/// How far the slack between his belt and his fist sags.
const SLACK: f32 = 0.09;
/// The hook and the chain lie this far off the floor.
const LIE: f32 = 0.014;
/// How far out from his fist the hook goes round, as he starts to whirl it
/// and as he lets it go.
const WHIRL: [f32; 2] = [0.17, 0.4];
/// How many turns a second it makes, as he starts and as he lets go: what
/// is heard of it goes round as fast.
const TURNS: [f32; 2] = [3.4, 9.0];
/// How far the ring it goes round in is tipped down in front of him, in
/// radians, so that it is seen as a ring by whoever he is facing.
const TIP: f32 = 0.38;
/// How much of its length a chain in flight sags by, and the most it does.
const SAG: f32 = 0.055;
const MOST_SAG: f32 = 0.24;
/// How high the hook flies once it has come down from the throw, and how
/// far out it has done so.
const FLIES: f32 = 0.5;
const LEVELS: f32 = 1.6;
/// How high the end of the chain is drawn on whoever it has caught, and how
/// far short of the middle of them. It is the player it catches, and the eye
/// is theirs: here it comes up into the foot of the picture out of what
/// they cannot see of themselves, and never stands before their eyes.
const BITES: f32 = 0.42;
const SHORT: f32 = 0.24;
/// The least a hook just thrown is drawn ahead of the fist that threw it.
const CLEAR: f32 = 0.3;
/// How far ahead of him a hook dragged in comes to rest.
const FEET: f32 = 0.42;
/// The most runs of chain drawn: far more than any throw goes.
const MOST_RUNS: usize = 80;

/// What the hook is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    /// Hanging from his fist, swinging a little: `swing` from straight
    /// down, forward along his facing.
    Hung { swing: f32 },
    /// Going round, `t` seconds into a windup of `windup`.
    Whirled { t: f32, windup: f32 },
    /// Thrown: its point is at `at`, and the chain sags behind it.
    Flying { at: Vec3 },
    /// In whoever it has caught, at `at`: the chain drawn straight.
    Biting { at: Vec3 },
    /// Down on the floor at `at` and being dragged in.
    Dragged { at: Vec3 },
}

/// Where the hook and each run of the chain are drawn, in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Irons {
    pub hook: Mat4,
    pub runs: Vec<Mat4>,
}

/// The irons of `enemy`, if it is a kind that throws a hook, as they are at
/// `time`, `alpha` of the way through its last tick. `parts` is where its
/// body is drawn just then, and `seed` sets it apart from its fellows (see
/// [`crate::anim::enemy_parts`], which takes both the same).
pub fn of(
    enemy: &Enemy,
    parts: &[Mat4; part::COUNT],
    alpha: f32,
    time: f32,
    seed: usize,
) -> Option<Irons> {
    let hook = enemy.kind.hook()?;
    let hand = parts[part::forearm(part::LEFT)].transform_point3(gaoler_grip());
    let hip = parts[part::TORSO].transform_point3(GAOLER_HIP);
    let ahead = Vec3::new(enemy.yaw.sin(), 0.0, -enemy.yaw.cos());
    let scale = if enemy.elite { ELITE_SCALE } else { 1.0 };
    let alpha = alpha.clamp(0.0, 1.0);
    let feet = enemy.prev_pos.lerp(enemy.pos, alpha);
    let feet = Vec3::new(feet.x, 0.0, feet.y);
    let tip = enemy.chain.map(|c| {
        let tip = c.prev_tip.lerp(c.tip, alpha);
        Vec3::new(tip.x, 0.0, tip.y)
    });
    let state = match (enemy.mind, enemy.chain, tip) {
        (Mind::Hauling { .. }, Some(chain), Some(tip)) if chain.caught => {
            let back = (hand - tip).with_y(0.0);
            let short = SHORT.min(0.5 * back.length());
            State::Biting {
                at: tip.with_y(BITES) + back.normalize_or(-ahead) * short,
            }
        }
        (Mind::Hauling { .. }, Some(_), Some(tip)) => {
            let out = (tip - hand).dot(ahead);
            // Straight out of his hand, until it is clear of it.
            let at = tip + ahead * (CLEAR - out).max(0.0);
            let level = (out / LEVELS).clamp(0.0, 1.0);
            State::Flying {
                at: at.with_y(hand.y + (FLIES - hand.y) * level),
            }
        }
        (
            Mind::Performing {
                feat: Feat::Hook,
                t,
            },
            ..,
        ) => State::Whirled {
            t,
            windup: hook.windup,
        },
        (Mind::Recovering { .. }, ..)
            if enemy
                .since_feat()
                .is_some_and(|(feat, t)| feat == Feat::Hook && t < 0.9 * hook.recover) =>
        {
            let t = enemy.since_feat().map_or(0.0, |(_, t)| t);
            // From where it fell; or somewhere down its line, if nobody
            // has said.
            let fell = tip.unwrap_or(feet + ahead * (0.6 * hook.furthest));
            let p = (t / (0.85 * hook.recover)).clamp(0.0, 1.0);
            // A pull at a time.
            let pulls = 4.0;
            let p = ((p * pulls).floor() + smooth((p * pulls).fract())) / pulls;
            State::Dragged {
                at: fell.lerp(feet + ahead * FEET, p.min(1.0)),
            }
        }
        (Mind::Dying { .. } | Mind::Swelling { .. }, ..) => State::Hung { swing: 0.0 },
        _ => {
            let moving = enemy.pos.distance_squared(enemy.prev_pos) > 1e-10;
            State::Hung {
                swing: swinging(time + seed as f32 * 2.4, moving),
            }
        }
    };
    Some(irons(hand, hip, ahead, scale, state))
}

/// The irons as the model preview shows them on a gaoler standing at the
/// origin, facing north: his pose alone says what he is doing with them.
pub fn on_stage(parts: &[Mat4; part::COUNT], scale: f32) -> Irons {
    let hand = parts[part::forearm(part::LEFT)].transform_point3(gaoler_grip());
    let hip = parts[part::TORSO].transform_point3(GAOLER_HIP);
    let ahead = Vec3::NEG_Z;
    let state = if hand.y > 1.0 {
        State::Whirled {
            t: 0.6,
            windup: 0.8,
        }
    } else if hand.z < -0.45 {
        State::Flying {
            at: hand + Vec3::new(0.0, -0.1, -0.7),
        }
    } else {
        State::Hung { swing: 0.1 }
    };
    irons(hand, hip, ahead, scale, state)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far round the hook is `t` seconds into a whirl of `windup`, in
/// radians from straight ahead of him: timed so that it is there as he lets
/// it go.
pub fn angle(t: f32, windup: f32) -> f32 {
    TAU * (turns(t.clamp(0.0, windup), windup) - turns(windup, windup))
}

/// How many turns the hook has made `t` seconds into a whirl of `windup`:
/// ever quicker.
fn turns(t: f32, windup: f32) -> f32 {
    let [slow, fast] = TURNS;
    slow * t + (fast - slow) * t * t / (2.0 * windup.max(1e-3))
}

/// The irons of a gaoler whose left fist is at `hand` and whose belt holds
/// the rest of the chain at `hip`, who faces along `ahead` (level, of
/// length 1) and stands `scale` times his ordinary size.
fn irons(hand: Vec3, hip: Vec3, ahead: Vec3, scale: f32, state: State) -> Irons {
    let mut runs = Vec::new();
    // What is left of it, from his belt to his fist.
    hang(&mut runs, hip, hand, SLACK * scale, scale);
    let hook = match state {
        State::Hung { swing } => {
            let (s, c) = swing.sin_cos();
            let length = HANGS * scale;
            let mut eye = hand + (ahead * s - Vec3::Y * c) * length;
            eye.y = eye.y.max(LIE);
            hang(&mut runs, hand, eye, 0.0, scale);
            // It tips over where there is no room for it to hang.
            let room = ((eye.y - LIE) / (HOOK_EYE.y * scale)).clamp(0.0, 1.0);
            let over = room.acos().max(swing.abs()) * if swing < 0.0 { -1.0 } else { 1.0 };
            let (s, c) = over.sin_cos();
            hooked(eye, Vec3::Y * c - ahead * s, ahead, scale)
        }
        State::Whirled { t, windup } => {
            let p = (t / windup.max(1e-3)).clamp(0.0, 1.0);
            let out = scale * (WHIRL[0] + (WHIRL[1] - WHIRL[0]) * p);
            let turn = angle(t, windup);
            let right = ahead.cross(Vec3::Y);
            let front = ahead * TIP.cos() - Vec3::Y * TIP.sin();
            let way = front * turn.cos() + right * turn.sin();
            let eye = hand + way * out;
            // The chain trails a little behind the hook that pulls it.
            let trail = (right * turn.cos() - front * turn.sin()) * -(0.12 * out);
            bent(&mut runs, hand, eye, trail, scale);
            hooked(eye, -way, front.cross(right), scale)
        }
        State::Flying { at } => {
            let back = (hand - at).normalize_or(-ahead);
            let eye = at + back * (HOOK_EYE.y * scale);
            let sag = (SAG * hand.distance(eye)).min(MOST_SAG);
            hang(&mut runs, hand, eye, sag, scale);
            hooked(eye, back, Vec3::NEG_Y, scale)
        }
        State::Biting { at } => {
            let back = (hand - at).normalize_or(-ahead);
            hang(&mut runs, hand, at, 0.0, scale);
            hooked(at, back, Vec3::NEG_Y, scale)
        }
        State::Dragged { at } => {
            let at = at.with_y(LIE);
            let level = (hand - at).with_y(0.0);
            let back = level.normalize_or(-ahead);
            let eye = at + back * (HOOK_EYE.y * scale).min(level.length());
            // Down from his fist to the floor, and along it to the hook.
            let reach = level.length();
            let slope = (1.3 * hand.y / reach.max(0.3)).clamp(0.15, 0.75);
            let down = hand.with_y(LIE).lerp(eye, slope);
            hang(&mut runs, hand, down, 0.07 * scale, scale);
            hang(&mut runs, down, eye, 0.0, scale);
            // On its side.
            hooked(eye, back, back.cross(Vec3::Y), scale)
        }
    };
    Irons { hook, runs }
}

/// The hook hung by its eye at `eye`, its shank running off away from
/// `back` and its bend out to `front`'s side.
fn hooked(eye: Vec3, back: Vec3, front: Vec3, scale: f32) -> Mat4 {
    let y = back.normalize_or(Vec3::Y);
    let z = -(front - y * y.dot(front)).normalize_or(y.any_orthonormal_vector());
    let turn = Mat3::from_cols(y.cross(z), y, z);
    Mat4::from_translation(eye) * Mat4::from_mat3(turn * scale) * Mat4::from_translation(-HOOK_EYE)
}

/// Adds the runs of a chain from `a` to `b` that sags by `sag` at its
/// middle, but no lower than the floor.
fn hang(runs: &mut Vec<Mat4>, a: Vec3, b: Vec3, sag: f32, scale: f32) {
    bent(runs, a, b, Vec3::NEG_Y * sag, scale);
}

/// Adds the runs of a chain from `a` to `b` bowed out by `by` at its
/// middle, but no lower than the floor: as many as it takes, each stretched
/// or drawn in a little so that they fit.
fn bent(runs: &mut Vec<Mat4>, a: Vec3, b: Vec3, by: Vec3, scale: f32) {
    let at = |u: f32| {
        let p = a.lerp(b, u) + by * (4.0 * u * (1.0 - u));
        p.with_y(p.y.max(LIE.min(a.y).min(b.y)))
    };
    // A shallow bow is hardly longer than its chord: this much, near enough.
    let chord = a.distance(b);
    let long = chord + 8.0 / 3.0 * by.length_squared() / chord.max(0.1);
    let run = CHAIN_RUN * scale;
    let n = ((long / run).round() as usize).clamp(1, MOST_RUNS);
    for i in 0..n {
        let (p, q) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        let d = q - p;
        let length = d.length();
        if length < 1e-4 {
            continue;
        }
        let y = d / length;
        let x = y.any_orthonormal_vector();
        let turn = Mat3::from_cols(x * scale, y * (length / CHAIN_RUN), x.cross(y) * scale);
        runs.push(Mat4::from_translation(p) * Mat4::from_mat3(turn));
    }
}

/// How the hook swings from the fist of one who stands about or walks, at
/// his own `clock`.
fn swinging(clock: f32, moving: bool) -> f32 {
    let (far, fast) = if moving { (0.42, 6.0) } else { (0.1, 1.7) };
    far * (clock * fast).sin() + 0.3 * far * (clock * fast * 0.43 + PI / 3.0).sin()
}

#[cfg(test)]
mod tests {
    use engine::glam::Vec2;

    use super::*;
    use crate::{
        anim,
        combat::{Chain, EnemyKind},
    };

    /// A gaoler at (5, 5) facing north, in `mind`, with his hook at `tip`
    /// if it is out.
    fn gaoler(mind: Mind, tip: Option<(Vec2, bool)>) -> Enemy {
        let mut e = Enemy::new(EnemyKind::Gaoler, false, 1, Vec2::new(5.0, 5.0));
        e.mind = mind;
        e.chain = tip.map(|(tip, caught)| Chain {
            tip,
            prev_tip: tip,
            dir: Vec2::new(0.0, -1.0),
            out: tip.distance(e.pos),
            caught,
            spent: false,
            down: !caught && matches!(mind, Mind::Recovering { .. }),
        });
        e
    }

    /// Where his left fist is, and his irons.
    fn drawn(e: &Enemy, time: f32) -> (Vec3, Irons) {
        let (parts, _) = anim::enemy_parts(e, 1.0, time, 0);
        let hand = parts[part::forearm(part::LEFT)].transform_point3(gaoler_grip());
        (hand, of(e, &parts, 1.0, time, 0).unwrap())
    }

    /// How far from him, over the floor, his chain and hook go.
    fn reach(irons: &Irons) -> f32 {
        irons
            .runs
            .iter()
            .flat_map(ends)
            .chain([eye(irons)])
            .map(|p| Vec2::new(p.x - 5.0, p.z - 5.0).length())
            .fold(0.0, f32::max)
    }

    #[test]
    fn his_chain_is_drawn_out_to_the_hook_and_not_at_all_when_it_is_in() {
        let tip = Vec2::new(5.0, 1.0);
        let out = Mind::Hauling { t: 0.3 };
        let (hand, flying) = drawn(&gaoler(out, Some((tip, false))), 1.0);
        let point = flying.hook.transform_point3(Vec3::ZERO);
        assert!(Vec2::new(point.x, point.z).distance(tip) < 0.05, "{point}");
        assert!(
            flying
                .runs
                .iter()
                .flat_map(ends)
                .any(|p| p.distance(hand) < 1e-3)
        );
        // Nothing of it goes further than the hook.
        assert!((3.6..4.1).contains(&reach(&flying)), "{}", reach(&flying));
        for mind in [
            Mind::Idle,
            Mind::Chasing,
            Mind::WindingUp { t: 0.3 },
            Mind::Recovering { t: 0.3 },
            Mind::Staggered {
                t: 0.2,
                length: 0.8,
            },
            Mind::Dying { t: 0.2 },
        ] {
            let (hand, irons) = drawn(&gaoler(mind, None), 1.0);
            assert!(reach(&irons) < 1.0, "{mind:?}: {}", reach(&irons));
            // It hangs under his hand, off the floor.
            assert!(eye(&irons).distance(hand) < 0.12 && irons.runs.len() < 8);
            assert!(eye(&irons).y > 0.0);
        }
        // Nobody else has one.
        let e = Enemy::new(EnemyKind::Brute, false, 1, Vec2::ZERO);
        let (parts, _) = anim::enemy_parts(&e, 1.0, 0.0, 0);
        assert_eq!(of(&e, &parts, 1.0, 0.0, 0), None);
    }

    #[test]
    fn the_end_in_the_player_stays_out_of_their_eyes() {
        let foot = (engine::Camera::default().fov_y / 2.0).tan();
        // From across the room to right up against him, from any height.
        let offs = [5.0, 3.0, 1.5, 0.8, 0.6];
        for (off, high) in offs
            .iter()
            .flat_map(|&off| crate::player::every_eyes().map(|high| (off, high)))
        {
            let me = Vec2::new(5.0, 5.0 - off);
            let e = gaoler(Mind::Hauling { t: 0.5 }, Some((me, true)));
            for i in 0..12 {
                let (_, irons) = drawn(&e, i as f32 * 0.05);
                let eyes = Vec3::new(me.x, high, me.y);
                let last = irons.runs.last().map(ends).unwrap()[1];
                // Its end is below the foot of what they see looking ahead,
                // and no part of it comes near the eye.
                let down = (high - last.y) / (last - eyes).with_y(0.0).length();
                assert!(down > foot, "{off}: {down}");
                for p in irons.runs.iter().flat_map(ends).chain([eye(&irons)]) {
                    assert!(p.distance(eyes) > 0.25, "{off}: {p}");
                }
            }
        }
    }

    #[test]
    fn a_hook_that_missed_is_dragged_home_along_the_floor() {
        let recover = EnemyKind::Gaoler.hook().unwrap().recover;
        let mut last = f32::MAX;
        for i in 0..=8 {
            // So long since it fell: his recovery began early by as much as
            // a fallen hook costs him over a blow.
            let t = recover * 0.1 * i as f32;
            let began = EnemyKind::Gaoler.base().recover - recover;
            let mind = Mind::Recovering { t: began + t };
            let mut e = gaoler(mind, Some((Vec2::new(5.0, 1.0), false)));
            e.after = Some(Feat::Hook);
            assert_eq!(e.since_feat().map(|(feat, _)| feat), Some(Feat::Hook));
            let (_, irons) = drawn(&e, t);
            let far = reach(&irons);
            assert!(far <= last + 1e-3, "{t}: {far} after {last}");
            assert!(eye(&irons).y < 0.05, "{t}");
            last = far;
        }
        assert!(last < 1.0, "{last}");
    }

    const HAND: Vec3 = Vec3::new(3.0, 0.45, 5.0);
    const HIP: Vec3 = Vec3::new(3.15, 0.5, 5.05);

    fn north(state: State) -> Irons {
        irons(HAND, HIP, Vec3::NEG_Z, 1.0, state)
    }

    fn eye(irons: &Irons) -> Vec3 {
        irons.hook.transform_point3(HOOK_EYE)
    }

    /// The two ends of a run.
    fn ends(run: &Mat4) -> [Vec3; 2] {
        [Vec3::ZERO, Vec3::Y * CHAIN_RUN].map(|p| run.transform_point3(p))
    }

    #[test]
    fn the_chain_runs_unbroken_from_his_belt_through_his_fist_to_the_hook() {
        let far = Vec3::new(3.0, 0.5, 1.0);
        for state in [
            State::Hung { swing: 0.0 },
            State::Hung { swing: -0.4 },
            State::Whirled {
                t: 0.0,
                windup: 0.9,
            },
            State::Whirled {
                t: 0.5,
                windup: 0.9,
            },
            State::Whirled {
                t: 0.9,
                windup: 0.9,
            },
            State::Flying { at: far },
            State::Biting { at: far },
            State::Dragged { at: far },
        ] {
            let irons = north(state);
            assert!(irons.hook.is_finite());
            let mut last = HIP;
            let mut through = f32::MAX;
            for run in &irons.runs {
                let [a, b] = ends(run);
                assert!(a.distance(last) < 1e-3, "{state:?}: {a} after {last}");
                // Not pulled out like gum, nor squashed to nothing.
                let long = a.distance(b) / CHAIN_RUN;
                assert!((0.3..1.6).contains(&long), "{state:?}: {long}");
                assert!(a.y > 0.0 && b.y > 0.0);
                through = through.min(b.distance(HAND));
                last = b;
            }
            assert!(through < 1e-3, "{state:?}: past his hand");
            assert!(last.distance(eye(&irons)) < 1e-3, "{state:?}: {last}");
        }
    }

    #[test]
    fn a_thrown_chain_sags_and_one_that_has_hold_is_taut() {
        let at = Vec3::new(3.0, 0.45, 1.0);
        let lowest = |state| {
            north(state)
                .runs
                .iter()
                .skip(2)
                .flat_map(ends)
                .map(|p| p.y)
                .fold(f32::MAX, f32::min)
        };
        let (flying, biting) = (lowest(State::Flying { at }), lowest(State::Biting { at }));
        assert!(flying < 0.35, "{flying}");
        assert!((biting - 0.45).abs() < 1e-3, "{biting}");
        // It lies along the floor when it is dragged, all but the end he
        // has.
        let dragged = north(State::Dragged { at });
        let down = dragged.runs.iter().filter(|r| ends(r)[1].y < 0.02).count();
        assert!(down > 8, "{down}");
        // However far off, there is an end to it.
        let far = north(State::Flying {
            at: Vec3::new(3.0, 0.45, -900.0),
        });
        assert!(far.runs.len() <= MOST_RUNS + 4);
    }

    #[test]
    fn the_whirl_goes_wider_and_quicker_and_ends_out_in_front() {
        let windup = 0.9;
        let out = |t| {
            let e = eye(&north(State::Whirled { t, windup }));
            (e - HAND, e.distance(HAND))
        };
        assert!(out(windup).1 > 2.0 * out(0.0).1);
        let (end, _) = out(windup);
        assert!(end.z < -0.3 && end.x.abs() < 0.01, "{end}");
        let quarter = windup / 4.0;
        let first = turns(quarter, windup);
        let last = turns(windup, windup) - turns(windup - quarter, windup);
        assert!(last > 1.7 * first, "{first} {last}");
        // It goes round: to either side of him before it is done.
        let sides: Vec<f32> = (0..90).map(|i| out(i as f32 * 0.01).0.x).collect();
        assert!(sides.iter().any(|&x| x > 0.2) && sides.iter().any(|&x| x < -0.2));
    }

    #[test]
    fn a_hook_with_no_room_to_hang_lies_over() {
        for y in [0.02, 0.1, 0.2, 0.45, 1.0] {
            let hand = HAND.with_y(y);
            let irons = irons(hand, HIP, Vec3::NEG_Z, 1.0, State::Hung { swing: 0.0 });
            // The bottom of its bend.
            let bend = irons.hook.transform_point3(Vec3::new(0.0, 0.0, -0.05));
            assert!(bend.y > -0.04, "{y}: {bend}");
        }
    }
}
