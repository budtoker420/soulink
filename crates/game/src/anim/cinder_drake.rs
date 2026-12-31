//! How a cinder drake stands and moves. Each function answers for it where
//! [`super`] asks every kind in turn; see the one of the same name there for
//! what is asked.
//!
//! It goes on two legs and the knuckles of two wings, and it is a long way
//! from any of those to the rest of it: so its poses say where its feet and
//! its wrists are and which way its neck points, as a spider's say where its
//! feet are, and its limbs are bent to suit (see [`Stance`]).

use engine::glam::{Mat3, Vec3Swizzles};

use super::*;
use crate::models::Wyvern;

const RIGHT: usize = part::RIGHT;
const LEFT: usize = part::LEFT;

fn joints() -> Joints {
    models::CINDER_DRAKE_RIG.joints
}

/// The shoulder, elbow and wrist of its right wing, and the hip, knee and
/// ball of its right foot. Its left ones are the same across from them.
fn right() -> [[Vec3; 3]; 2] {
    let joints = joints();
    let legs = joints.legs.expect("the drake has legs");
    [joints.arms[RIGHT], legs[RIGHT]]
}

/// `p` across the body, if it is on the left: every limb here is worked out
/// as if it were a right one.
fn as_right(side: usize, p: Vec3) -> Vec3 {
    if side == LEFT {
        Vec3::new(-p.x, p.y, p.z)
    } else {
        p
    }
}

// ---------------------------------------------------------------------------
// Its limbs.

/// How far out and how far round a right limb is held (see [`Limb`]) for it
/// to bend in the plane that `n` stands square to.
fn held_out(n: Vec3) -> (f32, f32) {
    (n.y.clamp(-1.0, 1.0).asin(), n.z.atan2(n.x))
}

fn spread(out: f32, turn: f32) -> Quat {
    Quat::from_rotation_y(-turn) * Quat::from_rotation_z(out)
}

/// The way out of the plane a right limb was modelled bent in.
fn plane_of([root, middle, end]: [Vec3; 3]) -> Vec3 {
    let n = (middle - root).cross(end - root).normalize();
    if n.x < 0.0 { -n } else { n }
}

/// The turn a limb of its was modelled with (see [`chain`]).
pub(super) fn plane(limb: [Vec3; 3]) -> Quat {
    let side = if limb[0].x < 0.0 { LEFT } else { RIGHT };
    let (out, turn) = held_out(plane_of(limb.map(|p| as_right(side, p))));
    match side {
        LEFT => spread(-out, -turn),
        _ => spread(out, turn),
    }
}

/// How far forward of straight down `way` swings, in a limb's own plane:
/// whichever way about is nearer to `like`.
fn swung(way: Vec3, like: f32) -> f32 {
    let a = (-way.z).atan2(-way.y);
    a + TAU * ((like - a) / TAU).round()
}

/// The right limb modelled as `limb` bent so that its end is at `to`, as
/// near as it comes, in the plane that `n` is square to: how far out, round
/// and forward its upper part is, and how far forward its lower part.
fn bend_to(limb: [Vec3; 3], to: Vec3, n: Vec3) -> [f32; 4] {
    let [root, middle, end] = limb;
    let (a, b) = (root.distance(middle), middle.distance(end));
    let angles = |out: f32, turn: f32, upper: Vec3, lower: Vec3, like: [f32; 2]| {
        let back = spread(out, turn).inverse();
        [swung(back * upper, like[0]), swung(back * lower, like[1])]
    };
    let first = plane_of(limb);
    let (out, turn) = held_out(first);
    let like = angles(out, turn, middle - root, end - middle, [0.0; 2]);
    // Its elbow stays on the side of it that it was modelled on.
    let d = (end - root).normalize();
    let side = (middle - root).dot(d.cross(first)).signum();

    let far = root.distance(to).clamp((a - b).abs() + 0.01, a + b - 1e-3);
    let d = (to - root).normalize_or(Vec3::NEG_Y);
    let n = (n - d * n.dot(d)).normalize_or(Vec3::X);
    let along = (a * a + far * far - b * b) / (2.0 * far);
    let off = (a * a - along * along).max(0.0).sqrt();
    let elbow = d * along + d.cross(n) * side * off;
    let (out, turn) = held_out(n);
    let [upper, lower] = angles(out, turn, elbow, d * far - elbow, like);
    [out, turn, upper, lower]
}

/// The way out of the sheet its right wing's fingers make, as modelled: what
/// they turn about as they spread.
fn finger_axis() -> Vec3 {
    let [[_, elbow, wrist], _] = right();
    let first = models::CINDER_DRAKE_RIG
        .joints
        .wyvern()
        .expect("the drake is a wyvern")
        .fingers[RIGHT][0];
    (elbow - wrist).cross(first - wrist).normalize()
}

/// How far a right wing's forearm is rolled for its fingers to spread in the
/// plane the arm is bent in, so that the wing is all one sheet.
fn flat() -> f32 {
    let arm = right()[0];
    let ahead = plane(arm).inverse();
    let hang = Quat::from_rotation_arc(ahead * (arm[2] - arm[1]).normalize(), Vec3::NEG_Y);
    let axis = hang * (ahead * finger_axis());
    axis.z.atan2(axis.x)
}

/// The points of its right wing's hand and of its right foot that go through
/// the floor first, as modelled.
const KNUCKLES: [Vec3; 4] = [
    Vec3::new(0.4, 0.0, -0.19),
    Vec3::new(0.25, 0.0, -0.38),
    Vec3::new(0.41, 0.0, -0.46),
    Vec3::new(0.565, 0.0, -0.365),
];
const SOLES: [Vec3; 5] = [
    Vec3::new(0.2, 0.0, 0.15),
    Vec3::new(0.21, 0.0, -0.08),
    Vec3::new(0.1, 0.0, -0.02),
    Vec3::new(0.32, 0.0, -0.01),
    Vec3::new(0.2, 0.0, 0.3),
];

/// `limb`, a wing's arm on `side`, as it hangs from a trunk that `trunk` has
/// moved, with its hand picked up out of the floor if it was put through it.
/// A pose is as often as not halfway between two others, or knocked aside
/// from one, and a hand on so long an arm is soon through the floor.
pub(super) fn over_the_floor(side: usize, limb: Limb, trunk: Mat4) -> Limb {
    let arm = joints().arms[side];
    let mut limb = limb;
    for _ in 0..4 {
        let (_, lower, end) = chain(arm, side, limb, limb.swing + limb.bend, plane(arm));
        let deep = KNUCKLES
            .iter()
            .map(|&p| (trunk * lower).transform_point3(as_right(side, p)).y)
            .fold(0.0, f32::min);
        if deep > -1e-4 {
            break;
        }
        let up = trunk.inverse().transform_vector3(Vec3::Y * -deep);
        let n = spread(limb.out, limb.turn) * Vec3::X;
        let [out, turn, swing, lower] = bend_to(right()[0], as_right(side, end + up), n);
        limb = Limb {
            swing,
            out,
            turn,
            bend: lower - swing,
            ..limb
        };
    }
    limb
}

// ---------------------------------------------------------------------------
// The rest of it.

/// How far round from the way it was folded each finger of a wing goes to
/// be spread as far as it will.
const SPREAD: [f32; 3] = [2.46, 2.0, 1.41];

/// How low and how high the tip of a finger is let go: the roof is at 1.5.
const LOWEST: f32 = 0.025;
const HIGHEST: f32 = 1.46;

/// What takes the triangle `from` to the triangle `to`, and a point as far
/// off the one to as far off the other.
fn drawn_out(from: [Vec3; 3], to: [Vec3; 3]) -> Mat4 {
    let frame = |[a, b, c]: [Vec3; 3]| {
        let (u, v) = (b - a, c - a);
        // Folded right up, a sheet has no way out of it to speak of.
        let n = u.cross(v).normalize_or(Vec3::Y);
        Mat3::from_cols(u, v, n)
    };
    let m = frame(to) * frame(from).inverse();
    Mat4::from_translation(to[0]) * Mat4::from_mat3(m) * Mat4::from_translation(-from[0])
}

/// The way a length of the tail lies, or its next joint, `raised` and
/// `swept` from how it was modelled.
fn laid([raised, swept]: [f32; 2]) -> Quat {
    Quat::from_rotation_x(-raised) * Quat::from_rotation_y(swept)
}

/// Sets every part of `out` that only a wyvern has, and its head, which is
/// on the end of its neck. `trunk` is where the trunk is, and the arms in
/// `out` are where they will be.
pub(super) fn uncoil(
    wyvern: &Wyvern,
    joints: &Joints,
    pose: &Pose,
    trunk: Mat4,
    out: &mut [Mat4; part::COUNT],
) {
    let coils = &pose.coils;
    let turned = |[nod, look]: [f32; 2]| Quat::from_rotation_y(look) * Quat::from_rotation_x(-nod);
    let mut at = trunk;
    for (n, (&joint, by)) in wyvern.neck.iter().zip(coils.neck).enumerate() {
        at *= about(joint, turned(by));
        out[part::NECK + n] = at;
    }
    at *= about(joints.neck, turned([pose.nod, pose.look]));
    out[part::HEAD] = at;
    out[part::JAW] = at * about(wyvern.jaw, Quat::from_rotation_x(-coils.jaw));

    // The tail trails after it over the floor, and is bent up at its root as
    // the body comes down.
    let mut joint = trunk.transform_point3(wyvern.tail[0]);
    for (n, &from) in wyvern.tail.iter().enumerate() {
        let mut by = coils.tail[n];
        if let Some(&next) = wyvern.tail.get(n + 1) {
            let way = Quat::from_rotation_y(by[1]) * (next - from);
            let long = way.yz().length();
            let low = ((next.y - joint.y) / long).clamp(-1.0, 1.0).asin();
            by[0] = by[0].max(low - way.y.atan2(way.z.max(0.0)));
        }
        let turn = laid(by);
        out[part::TAIL + n] =
            Mat4::from_translation(joint) * Mat4::from_quat(turn) * Mat4::from_translation(-from);
        if let Some(&next) = wyvern.tail.get(n + 1) {
            joint += turn * (next - from);
        }
    }

    for side in [RIGHT, LEFT] {
        let [shoulder, _, wrist] = joints.arms[side];
        let hand = out[part::forearm(side)];
        let sign = if side == RIGHT { 1.0 } else { -1.0 };
        // A turn about something across the body goes the other way.
        let axis = as_right(side, finger_axis()) * sign;
        let tip = |n: usize| {
            let turn = Quat::from_axis_angle(axis, SPREAD[n] * coils.open[side]);
            let at = hand.transform_point3(wrist + turn * (wyvern.fingers[side][n] - wrist));
            // They bend: along the floor, or the roof, and not through it.
            Vec3::new(at.x, at.y.clamp(LOWEST, HIGHEST), at.z)
        };
        let [first, second, third] = wyvern.fingers[side];
        let flank = wyvern.flank[side];
        let now = [
            hand.transform_point3(wrist),
            tip(0),
            tip(1),
            tip(2),
            trunk.transform_point3(flank),
            trunk.transform_point3(shoulder),
        ];
        for (n, (corners, [a, b])) in [
            ([wrist, first, second], [1, 2]),
            ([wrist, second, third], [2, 3]),
            ([wrist, third, flank], [3, 4]),
            ([wrist, shoulder, flank], [5, 4]),
        ]
        .into_iter()
        .enumerate()
        {
            out[part::web(n, side)] = drawn_out(corners, [now[0], now[a], now[b]]);
        }
    }
    if coils.wheel != 0.0 {
        for m in out {
            *m = Mat4::from_rotation_y(coils.wheel) * *m;
        }
    }
}

// ---------------------------------------------------------------------------
// Its stances.

/// A stance of the drake's, said by where things are. The right and the left
/// of it are both given as if they were the right.
#[derive(Clone, Copy)]
struct Stance {
    /// How its trunk is tipped and turned; its limbs, its neck and what it
    /// is lifted by come from the rest.
    body: Pose,
    /// How much higher its hips ride than they were modelled.
    high: f32,
    /// How far over level, in degrees, each length of the neck points, and
    /// then the skull.
    neck: [f32; 3],
    /// How far each is turned to its left of the one before.
    look: [f32; 3],
    jaw: f32,
    /// Where its wrists are, the way out of each wing that is towards its
    /// tail when the wing is up to be seen, and how far spread each is.
    hands: [Vec3; 2],
    wings: [Vec3; 2],
    open: [f32; 2],
    /// Where the balls of its feet are.
    feet: [Vec3; 2],
    tail: [[f32; 2]; 3],
    /// The whole of it as said above wheeled round to its left.
    wheel: f32,
}

/// How far over level its neck and its skull were modelled, in degrees.
const CARRIED: [f32; 3] = [19.2, 96.3, -20.0];

impl Stance {
    /// As it was modelled.
    fn ready() -> Stance {
        let [arm, leg] = right();
        Stance {
            body: Pose::UPRIGHT,
            high: 0.0,
            neck: CARRIED,
            look: [0.0; 3],
            jaw: 0.0,
            hands: [arm[2]; 2],
            wings: [plane_of(arm); 2],
            open: [0.0; 2],
            feet: [leg[2]; 2],
            tail: [[0.0; 2]; 3],
            wheel: 0.0,
        }
    }

    /// The pose that puts everything where this says it is.
    fn pose(self) -> Pose {
        let joints = joints();
        let [arm, leg] = right();
        let mut pose = Pose {
            lift: 0.0,
            ..self.body
        };
        let root = tipped(&pose, self.high);
        let trunk = (root * bent(&joints, &pose)).inverse();
        let hips = root.inverse();
        let mut lowest = f32::INFINITY;
        for side in [RIGHT, LEFT] {
            let within =
                |from: Mat4, p: Vec3| as_right(side, from.transform_point3(as_right(side, p)));
            let n = as_right(
                side,
                trunk.transform_vector3(as_right(side, self.wings[side])),
            );
            let [out, turn, swing, lower] = bend_to(arm, within(trunk, self.hands[side]), n);
            let roll = flat() * self.open[side];
            pose.arms[side] = Limb {
                swing,
                out,
                turn,
                bend: lower - swing,
                roll: if side == RIGHT { roll } else { -roll },
            };

            let mut to = self.feet[side];
            let floor = to.y - leg[2].y;
            let mut stands = 0.0;
            for _ in 0..3 {
                let [out, turn, swing, lower] = bend_to(leg, within(hips, to), plane_of(leg));
                pose.legs[side] = Limb {
                    swing,
                    out,
                    turn,
                    bend: swing - lower,
                    roll: 0.0,
                };
                // Up on its toes, or back on its heel, rather than through
                // the floor.
                let (_, shin, ball) = chain(leg, RIGHT, pose.legs[side], lower, plane(leg));
                stands = ball.y;
                let under = SOLES
                    .iter()
                    .map(|&p| (root * shin).transform_point3(p).y)
                    .fold(f32::INFINITY, f32::min);
                to.y += (floor - under).max(0.0);
            }
            lowest = lowest.min(stands);
        }
        pose.lift = self.high - (leg[2].y - lowest);

        // Each length of the neck is tipped from the way the one before left
        // it, and the first from the trunk.
        let mut left = pose.pitch - pose.bow;
        let mut nods = [0.0; 3];
        for (n, nod) in nods.iter_mut().enumerate() {
            *nod = (CARRIED[n] - self.neck[n]).to_radians() + left;
            left -= *nod;
        }
        pose.nod = nods[2];
        pose.look = self.look[2];
        pose.coils = Coils {
            neck: [0, 1].map(|n| [nods[n], self.look[n]]),
            jaw: self.jaw,
            tail: self.tail,
            open: self.open,
            wheel: self.wheel,
        };
        pose
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Its feet stepped forward from where they stand, the right the further:
/// left behind by its body they would be up on the points of their claws.
fn stepped(by: f32) -> [Vec3; 2] {
    let foot = right()[1][2];
    [foot - v(0.0, 0.0, by), foot - v(0.0, 0.0, 0.5 * by)]
}

/// The way out of a wing that is held up behind it for all to see, and of
/// one that is flown on.
const SHOWN: Vec3 = Vec3::new(0.1, 0.5, 0.85);
const FLOWN: Vec3 = Vec3::new(0.2, 0.95, 0.25);
/// And of one that is leant on, half open: its fingers stand up and out.
const LEANT: Vec3 = Vec3::new(0.55, 0.3, -0.78);

/// How far the tail is swept for the length after the root to lie out behind
/// it, and the last after that.
const STREAMING: [f32; 3] = [0.15, 1.25, 2.6];

pub(super) fn stand() -> Pose {
    Stance::ready().pose()
}

/// Its neck drawn back over its shoulders like a snake's, jaws parting, and
/// its weight back on its haunches behind it.
pub(super) fn drawn_back() -> Pose {
    let ready = Stance::ready();
    Stance {
        body: Pose {
            advance: -0.1,
            bow: -0.14,
            twist: 0.08,
            ..ready.body
        },
        high: -0.08,
        neck: [58.0, 142.0, -30.0],
        look: [0.1, 0.05, -0.12],
        jaw: 0.42,
        open: [0.08, 0.14],
        tail: [[0.0, 0.1], [0.0, 0.25], [0.0, 0.35]],
        ..ready
    }
    .pose()
}

/// The whole neck thrown down and out, jaws shut on whatever is at the end
/// of it. It strikes in under the eyes of whoever it is right up against.
pub(super) fn landed() -> Pose {
    let ready = Stance::ready();
    Stance {
        body: Pose {
            advance: 0.17,
            bow: 0.14,
            ..ready.body
        },
        high: -0.03,
        feet: stepped(0.17),
        neck: [-55.0, -10.0, -25.0],
        look: [0.0, -0.04, 0.04],
        jaw: -0.1,
        tail: [[0.0, -0.1], [0.0, -0.2], [0.0, -0.3]],
        ..ready
    }
    .pose()
}

/// Wrenched down and aside, with what it has in its jaws.
pub(super) fn carried_through() -> Pose {
    let ready = Stance::ready();
    Stance {
        body: Pose {
            advance: 0.17,
            bow: 0.22,
            roll: -0.05,
            twist: 0.12,
            ..ready.body
        },
        high: -0.04,
        feet: stepped(0.17),
        hands: [v(0.42, 0.085, -0.34), v(0.45, 0.085, -0.38)],
        neck: [-50.0, -30.0, -30.0],
        look: [0.12, 0.2, 0.25],
        jaw: -0.1,
        tail: [[0.0, -0.15], [0.0, -0.35], [0.0, -0.5]],
        ..ready
    }
    .pose()
}

/// Knocked back off its knuckles, wings flung half open to catch itself and
/// its neck thrown back over its shoulder.
pub(super) fn reeling() -> Pose {
    let ready = Stance::ready();
    Stance {
        body: Pose {
            advance: -0.14,
            bow: -0.22,
            roll: 0.12,
            twist: -0.12,
            ..ready.body
        },
        high: -0.05,
        neck: [66.0, 142.0, -6.0],
        look: [-0.15, -0.2, -0.3],
        jaw: 0.5,
        hands: [v(0.96, 0.78, -0.05), v(0.92, 1.0, 0.0)],
        wings: [SHOWN; 2],
        open: [0.7, 0.85],
        tail: [[0.0, 0.2], [0.0, 0.5], [0.1, 0.6]],
        ..ready
    }
    .pose()
}

/// How far either way of where they stand its feet and its knuckles go at a
/// walk and at a run, in tiles.
const PACE: f32 = 0.22;
const STRIDE: f32 = 0.29;

/// The swing of its thighs that comes to `reach` (see [`steps`]).
fn striding(reach: f32) -> Gait {
    let [_, [hip, knee, ball]] = right();
    let long = hip.distance(knee) + knee.distance(ball);
    Gait {
        stride: (reach / long).asin(),
        knee: 0.0,
        arm: 0.0,
        twist: 0.05,
        rock: 0.05,
        lean: 0.0,
    }
}

pub(super) fn gait() -> Gait {
    striding(PACE)
}

pub(super) fn run_gait() -> Gait {
    striding(STRIDE)
}

/// Going on its feet and its knuckles, `phase` radians through the cycle:
/// each foot goes with the wing across from it, `reach` either way, and is
/// still on the stone for as long as it is down. Its neck swings against its
/// shoulders to keep its eyes where they are. `stance` is how it holds the
/// rest.
fn prowling(stance: Stance, reach: f32, phase: f32) -> Pose {
    let mut stance = stance;
    let (s, c) = phase.sin_cos();
    let gait = striding(reach);
    for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
        let gone = reach * s.asin() / FRAC_PI_2;
        stance.feet[side] += v(0.0, 0.5 * reach * (sign * c).max(0.0), -sign * gone);
        // The wing comes through folded tight and is thrown out wide of it.
        let through = (-sign * c).max(0.0);
        stance.hands[side] += v(0.3 * reach * through, 0.6 * reach * through, sign * gone);
    }
    stance.body.roll += gait.rock * s;
    stance.body.twist -= gait.twist * s;
    // Its weight comes down on each step.
    stance.high -= 0.018 * (0.5 + 0.5 * (2.0 * phase).cos());
    stance.look[0] += 0.13 * s;
    stance.look[1] += 0.05 * s;
    stance.look[2] -= 0.13 * s;
    stance.neck[0] += 3.0 * (2.0 * phase).cos();
    for (n, by) in [0.08, 0.16, 0.22].into_iter().enumerate() {
        stance.tail[n][1] += by * (phase - 0.6 * n as f32).sin();
    }
    stance.pose()
}

/// Walking, given what the walk every kind shares makes of it.
pub(super) fn walking(_pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    let ready = Stance::ready();
    let low = Stance {
        body: Pose {
            bow: 0.06,
            ..ready.body
        },
        high: -0.03,
        neck: [20.0, 70.0, -15.0],
        ..ready
    };
    prowling(low, PACE, phase)
}

/// Running a player down, given what the run every kind shares makes of it:
/// low, its neck out ahead of it and its jaws open.
pub(super) fn running(_pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    let ready = Stance::ready();
    let low = Stance {
        body: Pose {
            bow: 0.1,
            ..ready.body
        },
        high: -0.06,
        neck: [30.0, 50.0, 2.0],
        jaw: 0.22 + 0.06 * (2.0 * phase).sin(),
        open: [0.06; 2],
        ..ready
    };
    prowling(low, STRIDE, phase)
}

/// Its wings cracked open to either side of it and its head up over them.
pub(super) fn gathered() -> Pose {
    let ready = Stance::ready();
    Stance {
        body: Pose {
            bow: -0.1,
            ..ready.body
        },
        high: -0.035,
        neck: [40.0, 108.0, -24.0],
        jaw: 0.45,
        hands: [v(0.96, 1.08, -0.05), v(1.0, 1.14, -0.05)],
        wings: [SHOWN; 2],
        open: [0.92, 0.86],
        ..ready
    }
    .pose()
}

/// Sunk down on its haunches with its wings up behind it, and its neck laid
/// out along the way it is going.
pub(super) fn braced() -> Pose {
    let ready = Stance::ready();
    Stance {
        body: Pose {
            advance: -0.06,
            bow: 0.08,
            ..ready.body
        },
        high: -0.2,
        neck: [6.0, 26.0, -10.0],
        jaw: 0.2,
        hands: [v(0.88, 1.08, 0.22), v(0.92, 1.12, 0.22)],
        wings: [SHOWN; 2],
        open: [0.95, 0.9],
        feet: [v(0.25, 0.055, 0.12); 2],
        tail: [[0.0, 0.05], [0.0, 0.3], [0.0, 0.6]],
        ..ready
    }
    .pose()
}

/// Tiles by which its wings have been brought down, and the share of its
/// swoop after which it is coming down on its feet.
const BEATEN: f32 = 2.2;
const ALIGHTS: f32 = 0.72;

/// Rushing, `gone` tiles of the way: thrown off the floor by one beat of
/// its wings, over it on them with its claws out ahead, and down again
/// skidding with its wings up to stop it.
pub(super) fn charging(gone: f32, _phase: f32) -> Pose {
    let ready = Stance::ready();
    let length = EnemyKind::CinderDrake
        .charge()
        .map_or(STAND_IN_CHARGE, |c| c.distance);
    let tail = |raised: f32| STREAMING.map(|swept| [raised, swept]);
    let beat = Stance {
        body: Pose {
            advance: 0.1,
            bow: 0.1,
            ..ready.body
        },
        high: 0.12,
        neck: [6.0, 14.0, -12.0],
        jaw: 0.5,
        hands: [v(1.02, 0.66, -0.32), v(1.02, 0.7, -0.3)],
        wings: [FLOWN; 2],
        open: [0.95, 0.95],
        feet: [v(0.2, 0.42, 0.42), v(0.2, 0.36, 0.38)],
        tail: tail(0.45),
        ..ready
    };
    let glide = Stance {
        body: Pose {
            advance: 0.1,
            bow: -0.12,
            ..ready.body
        },
        high: 0.1,
        neck: [2.0, 4.0, -14.0],
        jaw: 0.55,
        hands: [v(1.06, 1.12, -0.22), v(1.06, 1.16, -0.2)],
        feet: [v(0.2, 0.38, -0.2), v(0.23, 0.33, -0.12)],
        tail: tail(0.4),
        ..beat
    };
    let down = Stance {
        body: Pose {
            advance: 0.02,
            bow: -0.2,
            ..ready.body
        },
        high: -0.14,
        neck: [24.0, 40.0, -20.0],
        hands: [v(0.96, 1.0, 0.0), v(0.98, 1.06, 0.02)],
        wings: [SHOWN; 2],
        open: [0.9, 0.84],
        feet: [v(0.24, 0.055, -0.12), v(0.26, 0.055, -0.02)],
        tail: STREAMING.map(|swept| [0.0, 0.8 * swept]),
        ..glide
    };
    let share = gone / length;
    beat.pose()
        .mix(glide.pose(), smooth((gone - 0.4 * BEATEN) / BEATEN))
        .mix(down.pose(), smooth((share - ALIGHTS) / 0.16))
}

pub(super) fn worked_up(feat: Feat) -> Pose {
    match feat {
        // Reared, its wings as wide as the room, roaring at the roof.
        Feat::Summons => {
            let ready = Stance::ready();
            Stance {
                body: Pose {
                    advance: -0.08,
                    bow: -0.26,
                    ..ready.body
                },
                high: -0.09,
                neck: [34.0, 48.0, 27.0],
                jaw: 0.6,
                hands: [v(1.02, 1.16, -0.12), v(1.06, 1.2, -0.08)],
                wings: [SHOWN; 2],
                open: [1.0, 0.95],
                feet: [v(0.24, 0.055, 0.12), v(0.24, 0.055, 0.2)],
                ..ready
            }
            .pose()
        }
        // Its head hauled back as far as it goes and its chest blown up with
        // air, set on its knuckles for what is coming.
        Feat::Breath => {
            let set = set_to_breathe();
            let back = Stance {
                body: Pose {
                    advance: -0.1,
                    bow: -0.2,
                    swell: 0.3,
                    ..set.body
                },
                high: -0.02,
                neck: [68.0, 154.0, 2.0],
                jaw: 0.16,
                look: [0.0; 3],
                ..set
            };
            back.pose()
        }
        _ => drawn_back(),
    }
}

pub(super) fn let_go(feat: Feat) -> Pose {
    match feat {
        // Its wings and its head brought down together.
        Feat::Summons => {
            let ready = Stance::ready();
            Stance {
                body: Pose {
                    advance: 0.1,
                    bow: 0.18,
                    ..ready.body
                },
                high: -0.06,
                feet: stepped(0.12),
                neck: [-35.0, -10.0, -20.0],
                jaw: 0.55,
                hands: [v(0.7, 0.085, -0.32), v(0.74, 0.085, -0.28)],
                wings: [LEANT; 2],
                open: [0.32, 0.26],
                ..ready
            }
            .pose()
        }
        Feat::Breath => breathing(0.0, 0.0),
        _ => landed(),
    }
}

/// Wide on its knuckles with its wings half spread behind them, which is
/// how it takes its breath and how it lets it go.
fn set_to_breathe() -> Stance {
    let ready = Stance::ready();
    Stance {
        hands: [v(0.62, 0.085, -0.2), v(0.65, 0.085, -0.14)],
        wings: [LEANT; 2],
        open: [0.28, 0.24],
        feet: [v(0.24, 0.055, 0.04), v(0.24, 0.055, 0.12)],
        tail: [[0.0, -0.05], [0.0, -0.1], [0.0, -0.1]],
        ..ready
    }
}

/// Standing about, given its stand with a breath in it: great slow breaths,
/// its head swung low from side to side at the end of its neck, and its
/// wings shifted now and then as an old bird's are.
pub(super) fn idle(_pose: Pose, clock: f32) -> Pose {
    let ready = Stance::ready();
    let breath = (clock * 1.3).sin();
    let sweep = (clock * 0.42).sin();
    let low = smooth(0.5 + 0.7 * (clock * 0.27).sin());
    let shrug = smooth(((clock * 0.5).sin() - 0.7) / 0.25);
    let sigh = 0.5 + 0.5 * breath;
    Stance {
        body: Pose {
            bow: 0.03 - 0.035 * sigh,
            roll: 0.015 * (clock * 0.42).cos(),
            swell: 0.12 * sigh,
            ..ready.body
        },
        high: -0.012 + 0.012 * breath,
        neck: [
            19.0 - 4.0 * low,
            96.0 - 46.0 * low + 3.0 * breath,
            -20.0 + 5.0 * low,
        ],
        look: [0.2 * sweep, 0.16 * sweep, 0.12 * sweep],
        jaw: 0.06 * sigh,
        open: [0.1 * shrug, 0.07 * shrug],
        tail: [
            [0.0, 0.04 * sweep],
            [0.0, 0.08 * (clock * 0.42 - 0.8).sin()],
            [0.0, 0.2 * (clock * 0.42 - 1.6).sin()],
        ],
        ..ready
    }
    .pose()
}

/// Its forelimbs go from under it and its chest comes down on the stone, its
/// neck after it; and then its wings, which have no one holding them up any
/// more, come down over the rest.
pub(super) fn dying(from: Pose, p: f32) -> Pose {
    let ready = Stance::ready();
    let knelt = Stance {
        body: Pose {
            bow: 0.3,
            roll: 0.12,
            ..ready.body
        },
        high: -0.22,
        neck: [20.0, 64.0, 24.0],
        look: [0.15, 0.2, 0.2],
        jaw: 0.6,
        hands: [v(0.62, 0.085, -0.3), v(0.7, 0.085, -0.1)],
        wings: [LEANT; 2],
        open: [0.3, 0.4],
        feet: [v(0.3, 0.055, 0.1), v(0.32, 0.055, 0.25)],
        ..ready
    };
    let fallen = Stance {
        body: Pose {
            advance: 0.1,
            bow: 0.2,
            roll: 0.16,
            ..ready.body
        },
        high: -0.45,
        neck: [-14.0, -12.0, -6.0],
        look: [0.35, 0.35, 0.3],
        jaw: 0.3,
        hands: [v(0.95, 0.11, -0.3), v(0.9, 0.11, -0.05)],
        wings: [v(-0.3, 0.95, 0.1); 2],
        open: [0.8, 0.5],
        feet: [v(0.44, 0.055, 0.0), v(0.46, 0.055, 0.35)],
        tail: [[0.0, 0.1], [0.0, 0.4], [0.0, 0.5]],
        ..ready
    };
    from.mix(knelt.pose(), smooth(p / 0.45))
        .mix(fallen.pose(), smooth((p - 0.35) / 0.6))
}

/// Breathing fire, `p` of the way (0 to 1) through the breath: its neck
/// arched over whoever it is for, its jaws as wide as they go, shaken by what is coming out of it
/// and swinging it a little from side to side.
pub(super) fn breathing(p: f32, clock: f32) -> Pose {
    let set = set_to_breathe();
    // Still at either end, where it comes out of one pose and goes into
    // another.
    let held = (PI * p.clamp(0.0, 1.0)).sin().max(0.0).sqrt();
    let sweep = 0.2 * (3.0 * PI * p).sin();
    let shake = held * (clock * 43.0).sin();
    Stance {
        body: Pose {
            advance: 0.02,
            roll: 0.01 * shake,
            ..set.body
        },
        high: -0.04,
        neck: [58.0, 132.0 + 1.5 * shake, -28.0],
        look: [0.45 * sweep, 0.35 * sweep, 0.2 * sweep],
        jaw: 0.58,
        ..set
    }
    .pose()
}

/// Its blows beside the bite, each drawn back, landed and carried through.
pub(super) fn blow(_who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    match manner {
        Manner::Jab => Some(snap()),
        Manner::Double => Some(raking()),
        Manner::Lunge => Some(striking_out()),
        Manner::Sweep => Some(lashing()),
        _ => None,
    }
}

/// A snap of the jaws: its neck drawn half back, off to one side, and
/// straight out again, with none of its weight behind it.
fn snap() -> [Pose; 3] {
    let ready = Stance::ready();
    let up = Stance {
        body: Pose {
            advance: -0.03,
            twist: -0.1,
            ..ready.body
        },
        neck: [30.0, 118.0, -14.0],
        look: [-0.25, 0.1, 0.25],
        jaw: 0.5,
        ..ready
    };
    let bitten = Stance {
        body: Pose {
            advance: 0.1,
            bow: 0.05,
            twist: 0.05,
            ..ready.body
        },
        high: -0.02,
        neck: [20.0, 20.0, -20.0],
        look: [0.05, 0.0, -0.05],
        jaw: -0.1,
        // One hand coming up already, for the claws that follow it.
        hands: [v(0.66, 0.4, -0.45), ready.hands[LEFT]],
        ..ready
    };
    let back = Stance {
        neck: [20.0, 30.0, -25.0],
        look: [0.1, 0.08, -0.05],
        jaw: 0.1,
        ..bitten
    };
    [up, bitten, back].map(Stance::pose)
}

/// A wing brought down after the snap: its hand heaved up over its shoulder
/// with its neck still out where the snap left it, and the claws raked down
/// and across.
fn raking() -> [Pose; 3] {
    let ready = Stance::ready();
    let up = Stance {
        body: Pose {
            advance: 0.05,
            bow: -0.04,
            roll: -0.1,
            twist: -0.15,
            ..ready.body
        },
        high: -0.02,
        neck: [20.0, 30.0, -10.0],
        look: [0.15, 0.1, 0.05],
        jaw: 0.3,
        hands: [v(0.7, 0.94, -0.46), ready.hands[LEFT]],
        wings: [SHOWN, ready.wings[LEFT]],
        open: [0.45, 0.0],
        tail: [[0.0, -0.1], [0.0, -0.25], [0.0, -0.4]],
        ..ready
    };
    let hit = Stance {
        body: Pose {
            advance: 0.16,
            bow: 0.2,
            roll: 0.06,
            twist: 0.3,
            ..ready.body
        },
        high: -0.06,
        feet: stepped(0.16),
        neck: [60.0, 60.0, -15.0],
        look: [-0.05, -0.1, -0.1],
        jaw: 0.35,
        hands: [v(0.16, 0.36, -0.95), ready.hands[LEFT]],
        wings: [LEANT, ready.wings[LEFT]],
        open: [0.2, 0.0],
        tail: [[0.0, 0.1], [0.0, 0.25], [0.0, 0.4]],
        ..ready
    };
    let raked = Stance {
        body: Pose {
            bow: 0.26,
            twist: 0.42,
            ..hit.body
        },
        hands: [v(-0.06, 0.1, -0.74), ready.hands[LEFT]],
        open: [0.1, 0.0],
        ..hit
    };
    [up, hit, raked].map(Stance::pose)
}

/// The long strike: sunk back on its haunches with its neck coiled close to
/// the floor under its wings, and then the whole of it thrown out along the
/// ground, head first and low.
fn striking_out() -> [Pose; 3] {
    let ready = Stance::ready();
    let coiled = Stance {
        body: Pose {
            advance: -0.18,
            bow: 0.12,
            ..ready.body
        },
        high: -0.2,
        neck: [24.0, 152.0, -8.0],
        look: [0.0; 3],
        jaw: 0.25,
        hands: [v(0.62, 0.085, -0.3), v(0.66, 0.085, -0.24)],
        wings: [LEANT; 2],
        open: [0.14, 0.18],
        feet: [v(0.24, 0.055, 0.18), v(0.25, 0.055, 0.24)],
        tail: [[0.25, 0.1], [0.2, 0.7], [0.1, 1.5]],
        ..ready
    };
    let thrown = Stance {
        body: Pose {
            advance: 0.22,
            bow: 0.12,
            ..ready.body
        },
        high: -0.08,
        neck: [-60.0, 0.0, -10.0],
        jaw: 0.4,
        hands: [v(0.52, 0.085, 0.12), v(0.55, 0.085, 0.18)],
        open: [0.2, 0.22],
        feet: [v(0.22, 0.055, 0.0), v(0.23, 0.055, 0.1)],
        tail: STREAMING.map(|swept| [0.1, swept]),
        ..coiled
    };
    let shut = Stance {
        body: Pose {
            bow: 0.18,
            ..thrown.body
        },
        neck: [-60.0, -10.0, -20.0],
        look: [0.05, 0.1, 0.12],
        jaw: -0.1,
        ..thrown
    };
    [coiled, thrown, shut].map(Stance::pose)
}

/// The tail: wound up round its left side with the blade of it cocked and
/// its eyes on who it is for, and then the whole beast wheeled about on its
/// claws and the tail lashed round after it, behind it and out along the
/// floor in front from its right.
fn lashing() -> [Pose; 3] {
    let ready = Stance::ready();
    let wound = Stance {
        body: Pose {
            bow: 0.06,
            roll: 0.08,
            twist: -0.2,
            ..ready.body
        },
        high: -0.08,
        neck: [30.0, 60.0, 5.0],
        look: [0.2, 0.2, 0.1],
        jaw: 0.35,
        open: [0.05, 0.12],
        tail: [[0.2, -0.72], [0.0, -0.28], [-1.1, 0.44]],
        wheel: -0.35,
        ..ready
    };
    let lashed = Stance {
        body: Pose {
            bow: 0.08,
            roll: -0.08,
            twist: 0.2,
            ..ready.body
        },
        high: -0.06,
        // Its head comes round last, back over its shoulder.
        look: [-0.5, -0.5, -0.4],
        jaw: 0.3,
        open: [0.12, 0.05],
        tail: [[0.0, 0.76], [0.0, 2.25], [0.0, 4.01]],
        wheel: 2.0,
        ..wound
    };
    let spent = Stance {
        look: [-0.55, -0.55, -0.45],
        tail: [[0.0, 0.94], [0.0, 2.6], [0.0, 4.45]],
        wheel: 2.7,
        ..lashed
    };
    [wound, lashed, spent].map(Stance::pose)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIND: EnemyKind = EnemyKind::CinderDrake;

    /// Every point of it in `pose`, with the part it is of.
    fn points(pose: &Pose) -> Vec<(usize, Vec3)> {
        let at = part_transforms(&joints(), pose);
        let parts = models::build_parts(Model::CinderDrake, false).unwrap();
        let mut out = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            for v in &part.vertices {
                out.push((i, at[i].transform_point3(Vec3::from(v.position))));
            }
        }
        out
    }

    #[test]
    fn it_stands_as_it_was_modelled() {
        for (i, m) in part_transforms(&joints(), &stand()).iter().enumerate() {
            let whole = models::build_parts(Model::CinderDrake, false).unwrap();
            for v in &whole[i].vertices {
                let p = Vec3::from(v.position);
                assert!(m.transform_point3(p).distance(p) < 2e-3, "part {i} at {p}");
            }
        }
    }

    /// Everything it does, by name.
    fn all() -> Vec<(String, Pose)> {
        let mut out: Vec<(String, Pose)> = [
            "stand",
            "windup",
            "strike",
            "through",
            "gather",
            "brace",
            "hurt",
            "stagger",
            "mend",
            "summons-up",
            "summons",
            "breath-up",
            "breath",
            "dying",
            "dead",
        ]
        .into_iter()
        .chain(blows::NAMES.into_iter().flat_map(|(_, poses)| poses))
        .map(|name| (name.into(), named(KIND, name).unwrap()))
        .collect();
        for i in 0..8 {
            let phase = TAU * i as f32 / 8.0;
            out.push((format!("walk {i}"), walk(KIND, phase)));
            out.push((format!("run {i}"), run(KIND, phase)));
            out.push((
                format!("idle {i}"),
                super::super::idle(KIND, 2.3 * i as f32),
            ));
            let p = i as f32 / 7.0;
            out.push((format!("swoop {i}"), super::super::charging(KIND, 9.5 * p)));
            out.push((format!("breathing {i}"), breathing(p, phase)));
        }
        out
    }

    fn mouth(pose: &Pose) -> Vec3 {
        drake_mouth(&part_transforms(&joints(), pose))
    }

    /// Where the balls of its feet are.
    fn feet(pose: &Pose) -> [Vec3; 2] {
        let at = part_transforms(&joints(), pose);
        let legs = joints().legs.unwrap();
        [RIGHT, LEFT].map(|side| at[part::shin(side)].transform_point3(legs[side][2]))
    }

    #[test]
    fn it_keeps_out_of_the_floor_and_under_the_roof() {
        for (name, pose) in all() {
            // The dead sink a little, and a blow snaps its head up at the
            // roof and rocks it on its heels for as long as anyone could see.
            let (floor, roof) = match name.as_str() {
                "dying" | "dead" => (-0.25, 1.51),
                "hurt" => (-0.06, 1.58),
                _ => (-0.045, 1.51),
            };
            for (part, at) in points(&pose) {
                assert!(at.y > floor, "{name}: part {part} at {at}");
                assert!(at.y < roof, "{name}: part {part} at {at}");
            }
            // And but for in the air one foot or the other is on the stone,
            // if it is only by the points of its claws.
            if !name.starts_with("swoop") {
                let lowest = points(&pose)
                    .into_iter()
                    .filter(|p| [part::shin(RIGHT), part::shin(LEFT)].contains(&p.0))
                    .map(|p| p.1.y)
                    .fold(f32::MAX, f32::min);
                assert!(lowest < 0.035, "{name}: {lowest} off the floor");
            }
        }
    }

    #[test]
    fn it_never_stands_with_its_head_in_the_eyes_of_whoever_it_touches() {
        use crate::player::{EYE_HEIGHT, RADIUS};
        let eye = v(0.0, EYE_HEIGHT, -(KIND.base().radius + RADIUS));
        let mut near = Vec::new();
        for (name, pose) in all() {
            // It swoops from further off, and mends only with nobody by it.
            let far = ["swoop", "brace", "mend", "dying", "dead"];
            if far.iter().any(|other| name.starts_with(other)) {
                continue;
            }
            let off = points(&pose).into_iter().map(|p| p.1.distance(eye));
            near.push((off.fold(f32::MAX, f32::min), name));
        }
        near.retain(|(off, _)| *off < 0.07);
        assert!(near.is_empty(), "{near:?}");
    }

    #[test]
    fn the_skin_of_its_wings_goes_where_the_bones_do() {
        let wyvern = joints().wyvern().unwrap();
        for (name, pose) in all() {
            let at = part_transforms(&joints(), &pose);
            for side in [RIGHT, LEFT] {
                let [shoulder, _, wrist] = joints().arms[side];
                let [_, second, third] = wyvern.fingers[side];
                let web = |n: usize, p: Vec3| at[part::web(n, side)].transform_point3(p);
                let hand = at[part::forearm(side)].transform_point3(wrist);
                for n in 0..4 {
                    assert!(web(n, wrist).distance(hand) < 1e-3, "{name}: web {n}");
                }
                assert!(web(0, second).distance(web(1, second)) < 1e-3, "{name}");
                assert!(web(1, third).distance(web(2, third)) < 1e-3, "{name}");
                let root = at[part::TORSO].transform_point3(shoulder);
                assert!(web(3, shoulder).distance(root) < 0.05, "{name}");
            }
        }
    }

    #[test]
    fn its_warnings_are_told_apart_by_its_head_and_its_wings() {
        let wide = |pose: &Pose| {
            let xs = points(pose).into_iter().map(|p| p.1.x);
            let (lo, hi) = xs.fold((0.0f32, 0.0f32), |(lo, hi), x| (lo.min(x), hi.max(x)));
            hi - lo
        };
        let (blow, swoop, call, breath) = (
            drawn_back(),
            braced(),
            worked_up(Feat::Summons),
            worked_up(Feat::Breath),
        );
        // A bite is only its neck; a swoop and a call are all wings, the one
        // sunk with its head low and out ahead and the other reared.
        assert!(wide(&blow) < 2.0 && wide(&breath) < 2.5);
        assert!(wide(&swoop) > 3.2 && wide(&call) > 3.6);
        assert!(mouth(&swoop).y < mouth(&call).y - 0.35);
        assert!(mouth(&swoop).z < mouth(&blow).z - 0.2);
        // It breathes from over and in front, with its jaws as wide as they
        // go, and stays there from the first of it to the last.
        let (first, last) = (breathing(0.0, 1.0), breathing(1.0, 5.0));
        assert_eq!(first, let_go(Feat::Breath));
        assert!(mouth(&first).distance(mouth(&last)) < 1e-3);
        assert!(mouth(&first).z < mouth(&breath).z - 0.1);
        assert!(first.coils.jaw > 0.5 && breath.coils.jaw < 0.3);
        assert!((0.85..1.15).contains(&mouth(&first).y), "{}", mouth(&first));
    }

    #[test]
    fn it_flies_most_of_its_swoop_and_comes_down_on_its_feet() {
        let long = KIND.charge().unwrap().distance;
        let up = |share: f32| {
            let [right, left] = feet(&super::super::charging(KIND, share * long));
            right.y.min(left.y)
        };
        let floor = feet(&stand())[0].y;
        for share in [0.15, 0.3, 0.5, 0.65] {
            assert!(up(share) > floor + 0.15, "{share}: {}", up(share));
        }
        for share in [0.0, 0.95, 1.0] {
            assert!((up(share) - floor).abs() < 0.06, "{share}: {}", up(share));
        }
    }

    #[test]
    fn its_feet_and_its_knuckles_stay_where_they_are_put() {
        // Going at the pace its cycle is worked out for, what is down does
        // not slide.
        let speed = 1.5;
        let turn = cadence(KIND, speed);
        for i in 0..12 {
            // Its left foot and its right knuckles are down while the right
            // foot comes through.
            let phase = -FRAC_PI_2 + 0.5 + i as f32 * 0.17;
            let (a, b) = (walk(KIND, phase), walk(KIND, phase + 0.05));
            let went = speed * 0.05 / turn;
            let hand = |pose: &Pose| {
                let at = part_transforms(&joints(), pose);
                at[part::forearm(RIGHT)].transform_point3(joints().arms[RIGHT][2])
            };
            for (a, b) in [(feet(&a)[1], feet(&b)[1]), (hand(&a), hand(&b))] {
                let slid = (b.z - a.z) - went;
                assert!(slid.abs() < 0.35 * went, "{phase}: {slid} of {went}");
            }
        }
    }

    #[test]
    fn the_fire_climbs_its_throat_as_it_draws_breath_and_goes_out_with_it() {
        let mut e = Enemy::new(KIND, false, 1, engine::glam::Vec2::new(5.0, 5.0));
        let windup = KIND.breath().unwrap().windup;
        let mut lit = |p: f32| {
            e.mind = Mind::Performing {
                feat: Feat::Breath,
                t: p * windup,
            };
            [part::TORSO, part::NECK, part::NECK + 1, part::HEAD].map(|n| glow_in(&e, n))
        };
        assert_eq!(lit(0.0), [1.0; 4]);
        for p in [0.2, 0.35, 0.5, 0.65] {
            let up = lit(p);
            assert!(
                up.is_sorted_by(|a, b| a >= b) && up[0] > up[3],
                "{p}: {up:?}"
            );
        }
        assert!(lit(1.0).iter().all(|&g| g > 1.8));
        e.mind = Mind::Dying { t: DEATH_TIME };
        assert_eq!(glow_of(&e, 1.0, 0) * glow_in(&e, part::HEAD), Vec3::ZERO);
    }

    #[test]
    fn it_has_a_pose_of_its_own_for_every_blow() {
        blows::checks::well_struck(
            KIND,
            &[
                (Manner::Sweep, part::TAIL + 2),
                (Manner::Jab, part::HEAD),
                (Manner::Double, part::forearm(RIGHT)),
                (Manner::Lunge, part::HEAD),
            ],
        );
    }

    #[test]
    fn its_tail_goes_the_whole_way_round_it() {
        let blade = |pose: Pose| {
            part_transforms(&joints(), &pose)[part::TAIL + 2].transform_point3(v(-0.5, 0.035, 0.33))
        };
        let [wound, lashed, spent] = lashing();
        let [up, hit, on] = [wound, lashed, spent].map(blade);
        // Cocked off the floor beside its left shoulder, where it is seen.
        assert!(up.x < -0.5 && up.z < 0.2 && up.y > 0.2, "{up}");
        // Round behind it, and out before it from the other side.
        let behind = blade(wound.mix(lashed, 0.45));
        assert!(behind.z > 0.9, "{behind}");
        assert!(hit.x > 0.2 && hit.z < -0.8, "{hit}");
        assert!(on.x < hit.x - 0.6 && on.z < -0.5, "{on}");
    }
}
