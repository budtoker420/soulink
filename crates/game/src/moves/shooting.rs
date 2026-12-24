//! How a bow, a crossbow, a staff and a wand move in the player's hands:
//! drawn and loosed, or raised and cast.

use engine::glam::{Mat4, Quat, Vec3};

use super::{
    Grip, ViewPose, attack_phases,
    melee::{
        Ease::{In, Out, Smooth},
        Move, key,
    },
    skill_overlay, smooth, sway, turn_of, weapon_phases,
};
use crate::{
    combat::{Attack, Fighter, Swing, VOLLEY_SPREAD},
    forms::Form,
    skills::Skill,
};

// ---------------------------------------------------------------------------
// The bow.

/// Held well out in front: a longbow is tall, and has to fit in view. Its
/// top is canted out to the right, and it is turned in across the view, so
/// that the limbs' curve and the string show rather than a thin line.
const BOW_REST: Grip = Grip::new(0.3, -0.2, -0.8, 0.25, -0.315, 0.69);

/// Dropped to meet the arrow, then raised from below onto the mark, top a
/// little to the right. Loosed, it tips forward in the hand and hangs
/// there; then it is lowered, laid over to the right, as the other hand
/// goes back for the next arrow.
const BOW_RAISED: Move = Move {
    windup: &[
        key(0.3, Smooth, Grip::new(0.31, -0.3, -0.77, 0.2, -0.45, 0.55)),
        key(
            0.85,
            Smooth,
            Grip::new(0.19, -0.095, -0.72, 0.03, -0.18, 0.11),
        ),
        key(1.0, Smooth, Grip::new(0.19, -0.1, -0.71, 0.018, -0.18, 0.1)),
    ],
    recover: &[
        key(0.16, Out, Grip::new(0.2, -0.09, -0.8, -0.3, -0.22, 0.12)),
        key(
            0.32,
            Smooth,
            Grip::new(0.2, -0.11, -0.79, -0.32, -0.25, 0.14),
        ),
        key(
            0.68,
            Smooth,
            Grip::new(0.36, -0.3, -0.78, 0.15, -0.75, 0.55),
        ),
    ],
};
/// Lifted high and leaning the other way, and drawn as it is brought down
/// onto the mark. Loosed, it rolls on over to the left and sinks; then it
/// is swung down and out to the right for the next arrow.
const BOW_LOWERED: Move = Move {
    windup: &[
        key(0.4, Smooth, Grip::new(0.3, 0.06, -0.78, 0.38, 0.02, 0.4)),
        key(
            0.88,
            Smooth,
            Grip::new(0.21, -0.105, -0.72, 0.0, 0.26, 0.08),
        ),
        key(1.0, Smooth, Grip::new(0.21, -0.1, -0.71, 0.0, 0.25, 0.08)),
    ],
    recover: &[
        key(0.18, Out, Grip::new(0.2, -0.13, -0.78, -0.12, 0.58, 0.0)),
        key(0.32, Smooth, Grip::new(0.2, -0.16, -0.78, -0.1, 0.6, 0.02)),
        key(0.7, Smooth, Grip::new(0.34, -0.33, -0.76, 0.3, -0.2, 0.9)),
    ],
};
const BOW: [Move; 2] = [BOW_RAISED, BOW_LOWERED];

/// A Volley: canted far over, for the fan of arrows, and flung on over as
/// they go.
const BOW_VOLLEY: Move = Move {
    windup: &[
        key(
            0.85,
            Smooth,
            Grip::new(0.19, -0.1, -0.72, 0.125, -0.92, 0.16),
        ),
        key(
            1.0,
            Smooth,
            Grip::new(0.19, -0.1, -0.715, 0.125, -0.894, 0.16),
        ),
    ],
    recover: &[key(
        0.2,
        Out,
        Grip::new(0.22, -0.13, -0.79, -0.05, -1.15, 0.2),
    )],
};
/// A Piercing Shot: drawn in tight to the eye and more upright, held there,
/// and kicking hard as it goes.
const BOW_PIERCING: Move = Move {
    windup: &[
        key(0.7, Smooth, Grip::new(0.135, -0.1, -0.67, 0.01, -0.1, 0.1)),
        key(1.0, Smooth, Grip::new(0.13, -0.1, -0.65, 0.01, -0.1, 0.1)),
    ],
    recover: &[
        key(0.12, Out, Grip::new(0.14, -0.06, -0.78, 0.2, -0.12, 0.12)),
        key(
            0.35,
            Smooth,
            Grip::new(0.15, -0.09, -0.77, -0.3, -0.2, 0.14),
        ),
    ],
};

/// By what share of the windup the arrow is on the string; the rest of it
/// draws the arrow back.
const NOCKED_BY: f32 = 0.3;

/// Where an arrow or a quarrel is brought up from, in view space: below the
/// view, on the right, pointing up into it.
fn fetched_from() -> Mat4 {
    Mat4::from_translation(Vec3::new(0.38, -0.85, -0.6))
        * Mat4::from_rotation_y(0.5)
        * Mat4::from_rotation_x(1.1)
}

/// The moves of a bow or crossbow for what `fighter` is doing with it: its
/// `ways`, taken in turn, or a skill's own.
fn drawn_move<'a>(
    fighter: &Fighter,
    ways: &'a [Move],
    volley: &'a Move,
    piercing: &'a Move,
) -> &'a Move {
    match fighter.acting {
        Some(Skill::Volley) => volley,
        Some(Skill::PiercingShot) => piercing,
        _ => &ways[turn_of(fighter, ways.len())],
    }
}

/// `m` played from `rest` and back, shaking under the strain as a Piercing
/// Shot nears full draw.
fn shot_pose(m: &Move, rest: Grip, fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let (windup, recover) = weapon_phases(fighter);
    let at_rest = Grip {
        pos: rest.pos + sway(time, moving),
        ..rest
    };
    let mut grip = m.grip(at_rest, at_rest, windup, recover);
    if fighter.acting == Some(Skill::PiercingShot) && recover == 0.0 {
        grip.pos.y += 0.003 * (time * 61.0).sin() * windup.powi(4);
    }
    skill_overlay(fighter, grip.matrix(), time)
}

/// A bow's transform in view space (see [`BOW_RAISED`] and
/// [`BOW_LOWERED`], and [`BOW_VOLLEY`] and [`BOW_PIERCING`] for its skills).
pub fn bow_pose(fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let m = drawn_move(fighter, &BOW, &BOW_VOLLEY, &BOW_PIERCING);
    shot_pose(m, BOW_REST, fighter, time, moving)
}

/// Where each arrow on the string sits on the bow (in the bow's own space)
/// while it is drawn: one for a plain shot, a Piercing Shot or a Master
/// Stroke, drawn further back for the last two; three for a Volley, fanned in the plane of
/// the bow about their nocks. None while the bow is not being drawn.
fn nocked_arrows(fighter: &Fighter) -> Vec<Mat4> {
    if fighter.weapon.attack != Attack::Ranged {
        return Vec::new();
    }
    let Swing::WindingUp { .. } = fighter.swing else {
        return Vec::new();
    };
    let reach = match fighter.acting {
        None | Some(Skill::Volley) => 0.15,
        Some(Skill::PiercingShot | Skill::MasterStroke) => 0.2,
        Some(_) => return Vec::new(),
    };
    let (windup, _) = attack_phases(fighter);
    let drawn = smooth((windup - NOCKED_BY) / (1.0 - NOCKED_BY));
    // The arrow is 0.46 long and centred; the string sits 0.086 behind the
    // grip. Start with the nock on the string and draw it back.
    let centre = Vec3::new(0.018, 0.0, -0.14 + reach * drawn);
    let nocked = Mat4::from_translation(centre);
    if fighter.acting != Some(Skill::Volley) {
        return vec![nocked];
    }
    let nock = centre + Vec3::new(0.0, 0.0, 0.23);
    [-VOLLEY_SPREAD, 0.0, VOLLEY_SPREAD]
        .into_iter()
        .map(|a| about(nock, Mat4::from_rotation_x(a)) * nocked)
        .collect()
}

/// `turn` about the point `centre`.
fn about(centre: Vec3, turn: Mat4) -> Mat4 {
    Mat4::from_translation(centre) * turn * Mat4::from_translation(-centre)
}

/// `k` (0 to 1) of the way from `a` to `b`, turning evenly.
fn between(a: Mat4, b: Mat4, k: f32) -> Mat4 {
    let (sa, ra, ta) = a.to_scale_rotation_translation();
    let (sb, rb, tb) = b.to_scale_rotation_translation();
    Mat4::from_scale_rotation_translation(sa.lerp(sb, k), Quat::slerp(ra, rb, k), ta.lerp(tb, k))
}

// ---------------------------------------------------------------------------
// The crossbow.

/// At the hip on the right, its top to the eye and its nose up and in.
const CROSSBOW_REST: Grip = Grip::new(0.25, -0.23, -0.64, 0.06, -0.1, 0.28);

/// The quarrel is brought up from this share of the recovery, and lies in
/// the groove from this one: the crossbow is held still for it between them.
const QUARREL_FROM: f32 = 0.5;
const QUARREL_LAID: f32 = 0.74;

/// Brought up from the hip to the shoulder and steadied there, level. It
/// kicks back and up as it looses. Then it is stood on its nose, foot in the
/// stirrup, the string heaved up to the nut; turned across the body, its top
/// to the eye, for the quarrel; and brought back to the hip.
const CROSSBOW_STOOD: Move = Move {
    windup: &[
        key(0.3, Smooth, Grip::new(0.2, -0.25, -0.61, -0.12, -0.05, 0.2)),
        key(0.72, Smooth, Grip::new(0.11, -0.142, -0.6, 0.03, 0.0, 0.05)),
        key(1.0, Smooth, Grip::new(0.11, -0.15, -0.61, 0.0, 0.0, 0.04)),
    ],
    recover: &[
        key(0.05, Out, Grip::new(0.12, -0.11, -0.54, 0.2, 0.04, 0.02)),
        key(0.14, Smooth, Grip::new(0.12, -0.16, -0.6, 0.02, 0.0, 0.06)),
        key(0.29, Smooth, Grip::new(0.1, -0.29, -0.7, -0.8, 0.1, 0.4)),
        key(0.35, Smooth, Grip::new(0.1, -0.33, -0.72, -0.86, 0.1, 0.42)),
        key(0.43, In, Grip::new(0.12, -0.17, -0.63, -0.62, 0.2, 0.5)),
        key(0.54, Smooth, Grip::new(0.1, -0.2, -0.62, -0.25, 0.42, 0.9)),
        key(0.68, Smooth, Grip::new(0.1, -0.2, -0.62, -0.24, 0.41, 0.88)),
        key(0.76, Out, Grip::new(0.1, -0.215, -0.62, -0.2, 0.4, 0.85)),
    ],
};

/// The other way to span it, from wherever it kicked to: laid across the
/// body, pushed away and hauled back hard against the string; then tipped
/// nose up, for the quarrel to be laid down the groove.
const fn hauled(kick: Grip, settled: Grip) -> [super::melee::Key; 8] {
    [
        key(0.05, Out, kick),
        key(0.14, Smooth, settled),
        key(0.29, Smooth, Grip::new(0.1, -0.23, -0.66, -0.3, 0.5, 1.15)),
        key(0.35, Smooth, Grip::new(0.05, -0.25, -0.7, -0.36, 0.48, 1.2)),
        key(0.43, In, Grip::new(0.22, -0.17, -0.58, -0.12, 0.62, 1.05)),
        key(0.54, Smooth, Grip::new(0.15, -0.24, -0.62, 0.16, 0.2, 0.55)),
        key(0.68, Smooth, Grip::new(0.15, -0.24, -0.62, 0.15, 0.2, 0.54)),
        key(0.76, Out, Grip::new(0.15, -0.255, -0.61, 0.12, 0.18, 0.52)),
    ]
}

/// Swung up from the side and held canted, top to the left; it kicks over
/// further to that side.
const CROSSBOW_ACROSS: Move = Move {
    windup: &[
        key(0.6, Smooth, Grip::new(0.2, -0.13, -0.62, 0.05, 0.42, 0.16)),
        key(1.0, Smooth, Grip::new(0.13, -0.15, -0.61, 0.0, 0.24, 0.05)),
    ],
    recover: &hauled(
        Grip::new(0.16, -0.1, -0.54, 0.17, 0.5, 0.08),
        Grip::new(0.14, -0.17, -0.6, 0.02, 0.22, 0.1),
    ),
};
const CROSSBOW: [Move; 2] = [CROSSBOW_STOOD, CROSSBOW_ACROSS];

/// A Volley: held out flat and low, so that the fan lies on its prod.
const CROSSBOW_VOLLEY: Move = Move {
    windup: &[
        key(
            0.7,
            Smooth,
            Grip::new(0.08, -0.25, -0.69, -0.13, 0.04, 0.05),
        ),
        key(1.0, Smooth, Grip::new(0.08, -0.26, -0.68, -0.1, 0.04, 0.04)),
    ],
    recover: &hauled(
        Grip::new(0.08, -0.18, -0.57, 0.18, 0.04, 0.02),
        Grip::new(0.1, -0.24, -0.64, -0.05, 0.04, 0.1),
    ),
};
/// A Piercing Shot: tight in under the eye and held there, and a kick that
/// throws the nose right up.
const CROSSBOW_PIERCING: Move = Move {
    windup: &[
        key(0.6, Smooth, Grip::new(0.06, -0.11, -0.58, 0.02, 0.0, 0.02)),
        key(1.0, Smooth, Grip::new(0.055, -0.115, -0.56, 0.0, 0.0, 0.02)),
    ],
    recover: &hauled(
        Grip::new(0.09, -0.07, -0.52, 0.36, 0.05, 0.0),
        Grip::new(0.1, -0.15, -0.59, 0.05, 0.0, 0.08),
    ),
};

/// A crossbow's transform in view space (see [`CROSSBOW_STOOD`] and
/// [`CROSSBOW_ACROSS`], and [`CROSSBOW_VOLLEY`] and [`CROSSBOW_PIERCING`]
/// for its skills).
pub fn crossbow_pose(fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let m = drawn_move(fighter, &CROSSBOW, &CROSSBOW_VOLLEY, &CROSSBOW_PIERCING);
    shot_pose(m, CROSSBOW_REST, fighter, time, moving)
}

/// How much thicker a quarrel is than an arrow.
const STOUT: f32 = 1.45;

/// Where the nut that holds a crossbow's string is along its stock, and how
/// long its quarrel is against an arrow. None for those that have no quarrel
/// laid in the groove: a repeater's drop out of its box, and a stonebow
/// throws stones, and has one in its pouch.
fn nut(form: Form) -> Option<(f32, f32)> {
    match form {
        Form::Repeater | Form::Stonebow => None,
        Form::Arbalest => Some((0.155, 0.88)),
        Form::Latchbow => Some((0.105, 0.8)),
        Form::Handbow => Some((0.078, 0.66)),
        _ => Some((0.17, 0.88)),
    }
}

/// Each quarrel in a crossbow of `form` held at `pose`, in view space. One
/// lies in the groove whenever it is loaded, at rest and while it is
/// levelled; it is gone as it is loosed, until the next is brought up and
/// laid in. A Volley's three fan out across the prod from the nut.
fn quarrels(form: Form, fighter: &Fighter, pose: Mat4) -> Vec<Mat4> {
    let Some((nut, long)) = nut(form) else {
        return Vec::new();
    };
    // The arrow's nock is 0.215 behind its middle, and its shaft lies on
    // the stock's top.
    let tail = Vec3::new(0.0, 0.004, nut - 0.01);
    let laid = Mat4::from_translation(tail - Vec3::Z * 0.215 * long)
        * Mat4::from_scale(Vec3::new(STOUT, STOUT, long));
    let (windup, recover) = weapon_phases(fighter);
    if windup < 1.0 {
        if fighter.acting != Some(Skill::Volley) {
            return vec![pose * laid];
        }
        let spread = VOLLEY_SPREAD * smooth(windup / 0.5);
        return [-spread, 0.0, spread]
            .into_iter()
            .map(|a| pose * about(tail, Mat4::from_rotation_y(a)) * laid)
            .collect();
    }
    if recover < QUARREL_FROM {
        return Vec::new();
    }
    // Up over the groove first, then down and forward into it.
    let over = Mat4::from_translation(Vec3::new(0.0, 0.06, 0.05)) * laid;
    let k = ((recover - QUARREL_FROM) / (QUARREL_LAID - QUARREL_FROM)).min(1.0);
    vec![if k < 0.65 {
        let from = fetched_from() * Mat4::from_scale(Vec3::new(STOUT, STOUT, long));
        between(from, pose * over, smooth(k / 0.65))
    } else {
        pose * between(over, laid, smooth((k - 0.65) / 0.35))
    }]
}

/// Every arrow or quarrel to be drawn with a weapon of `form` held at
/// `pose`, in view space. A bow's are brought up to the string as its draw
/// begins, and stay on it.
pub fn arrows_in_hand(form: Form, fighter: &Fighter, pose: Mat4) -> Vec<Mat4> {
    match form.kind().def().view {
        ViewPose::Bow => {
            let (windup, _) = attack_phases(fighter);
            let k = smooth(windup / NOCKED_BY);
            nocked_arrows(fighter)
                .into_iter()
                .map(|nocked| between(fetched_from(), pose * nocked, k))
                .collect()
        }
        ViewPose::Crossbow => quarrels(form, fighter, pose),
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// The staff and the wand.

/// Long, gripped low: sits low so that its head is in view.
const STAFF_REST: Grip = Grip::new(0.27, -0.5, -0.6, -0.22, 0.12, 0.0);
/// Thrust at the mark. Every way of casting is near here as the spell
/// leaves, since a dry cast, which has no windup, starts from it at once.
const STAFF_CAST: Grip = Grip::new(0.2, -0.42, -0.74, -0.7, 0.12, 0.0);

const STAFF: [Move; 4] = [
    // Drawn back to the shoulder and shoved head first at the mark.
    Move {
        windup: &[
            key(0.5, Smooth, Grip::new(0.31, -0.44, -0.5, 0.08, 0.06, 0.0)),
            key(1.0, In, STAFF_CAST),
        ],
        recover: &[
            key(0.12, Out, Grip::new(0.17, -0.4, -0.84, -0.9, 0.12, 0.05)),
            key(
                0.3,
                Smooth,
                Grip::new(0.18, -0.41, -0.82, -0.86, 0.12, 0.04),
            ),
        ],
    },
    // The head swung out to the right, and swept across to the left.
    Move {
        windup: &[
            key(
                0.55,
                Smooth,
                Grip::new(0.34, -0.45, -0.58, -0.4, -0.6, -0.3),
            ),
            key(1.0, In, Grip::new(0.2, -0.42, -0.7, -0.7, 0.08, 0.0)),
        ],
        recover: &[
            key(0.2, Out, Grip::new(0.06, -0.46, -0.7, -0.75, 0.6, 0.45)),
            key(0.32, Smooth, Grip::new(0.06, -0.48, -0.68, -0.7, 0.6, 0.45)),
        ],
    },
    // Lifted upright and its butt stamped down, the head nodding forward.
    Move {
        windup: &[
            key(0.6, Smooth, Grip::new(0.24, -0.33, -0.6, -0.08, 0.05, 0.0)),
            key(1.0, In, Grip::new(0.21, -0.57, -0.68, -0.52, 0.1, 0.0)),
        ],
        recover: &[
            key(0.1, Out, Grip::new(0.21, -0.61, -0.7, -0.74, 0.1, 0.0)),
            key(0.24, Smooth, Grip::new(0.22, -0.52, -0.68, -0.6, 0.1, 0.0)),
            key(0.38, Smooth, Grip::new(0.22, -0.56, -0.68, -0.62, 0.1, 0.0)),
        ],
    },
    // The head dipped low in front and to the left, and flung up.
    Move {
        windup: &[
            key(0.58, Smooth, Grip::new(0.22, -0.5, -0.62, -1.2, 0.2, 0.35)),
            key(1.0, In, Grip::new(0.2, -0.42, -0.72, -0.72, 0.1, 0.02)),
        ],
        recover: &[
            key(0.18, Out, Grip::new(0.24, -0.38, -0.66, -0.12, -0.12, -0.1)),
            key(
                0.34,
                Smooth,
                Grip::new(0.25, -0.4, -0.65, -0.08, -0.1, -0.1),
            ),
        ],
    },
];

const WAND_REST: Grip = Grip::new(0.24, -0.24, -0.46, -0.45, 0.12, 0.0);
/// As [`STAFF_CAST`].
const WAND_CAST: Grip = Grip::new(0.17, -0.16, -0.58, -1.15, 0.12, 0.0);

const WAND: [Move; 4] = [
    // The tip cocked back and flicked down at the mark.
    Move {
        windup: &[
            key(0.5, Smooth, Grip::new(0.25, -0.18, -0.43, 0.05, 0.0, 0.0)),
            key(1.0, In, WAND_CAST),
        ],
        recover: &[key(
            0.18,
            Out,
            Grip::new(0.16, -0.21, -0.6, -1.6, 0.12, 0.1),
        )],
    },
    // Levelled, pulled back to the eye and jabbed.
    Move {
        windup: &[
            key(0.5, Smooth, Grip::new(0.21, -0.2, -0.38, -1.05, 0.1, 0.1)),
            key(1.0, In, Grip::new(0.16, -0.15, -0.59, -1.12, 0.1, 0.1)),
        ],
        recover: &[
            key(0.14, Out, Grip::new(0.14, -0.14, -0.72, -1.25, 0.1, 0.1)),
            key(0.4, Smooth, Grip::new(0.2, -0.2, -0.48, -1.0, 0.1, 0.06)),
        ],
    },
    // A small loop drawn with the tip, over from the right, down through
    // the mark and back round under it.
    Move {
        windup: &[
            key(
                0.3,
                Smooth,
                Grip::new(0.26, -0.21, -0.49, -0.95, -0.1, -0.5),
            ),
            key(0.66, Smooth, Grip::new(0.22, -0.15, -0.51, -0.45, 0.1, 0.0)),
            key(1.0, In, Grip::new(0.17, -0.16, -0.58, -1.05, 0.15, 0.25)),
        ],
        recover: &[
            key(0.16, Out, Grip::new(0.18, -0.2, -0.57, -1.55, 0.05, -0.15)),
            key(
                0.4,
                Smooth,
                Grip::new(0.22, -0.21, -0.53, -1.35, 0.0, -0.45),
            ),
        ],
    },
    // Laid over to the left and flicked back out to the right.
    Move {
        windup: &[
            key(0.52, Smooth, Grip::new(0.1, -0.19, -0.46, -0.9, 0.35, 0.85)),
            key(1.0, In, Grip::new(0.17, -0.16, -0.58, -1.15, 0.1, 0.08)),
        ],
        recover: &[key(
            0.2,
            Out,
            Grip::new(0.27, -0.17, -0.56, -1.1, -0.2, -0.7),
        )],
    },
];

/// How many ways a weapon shown as `view` has of making its shot, taken in
/// turn (see [`turn_of`]).
pub fn ways(view: ViewPose) -> usize {
    match view {
        ViewPose::Bow => BOW.len(),
        ViewPose::Crossbow => CROSSBOW.len(),
        ViewPose::Staff => STAFF.len(),
        ViewPose::Wand => WAND.len(),
        ViewPose::Swung(_) => 0,
    }
}

/// A staff's or wand's transform in view space: held upright at the side,
/// and cast with in one of its ways (see [`STAFF`] and [`WAND`]). A Nova is
/// raised high as it gathers and brought down and out hard as it bursts,
/// held there a moment, then lowered back.
pub fn caster_pose(view: ViewPose, fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let (windup, recover) = weapon_phases(fighter);
    let (rest, cast, ways) = if view == ViewPose::Staff {
        (STAFF_REST, STAFF_CAST, &STAFF)
    } else {
        (WAND_REST, WAND_CAST, &WAND)
    };
    let rest = Grip {
        pos: rest.pos + sway(time, moving),
        ..rest
    };
    let grip = if fighter.acting == Some(Skill::Nova) {
        nova_hold(rest, cast, windup, recover, time)
    } else {
        ways[turn_of(fighter, ways.len())].grip(rest, rest, windup, recover)
    };
    skill_overlay(fighter, grip.matrix(), time)
}

/// When a Nova's staff is raised, as a share of the gathering, and how
/// long it is held down and out after it bursts, as a share of the
/// recovery.
const NOVA_RAISED: f32 = 0.75;
const NOVA_HELD: f32 = 0.25;

/// Where a caster is held through a Nova, from its own `rest` and `cast`
/// holds: raised high and tipped back as it gathers, brought down and
/// thrust out further than a cast as it bursts, held there trembling a
/// moment, then lowered back to rest.
fn nova_hold(rest: Grip, cast: Grip, windup: f32, recover: f32, time: f32) -> Grip {
    let raised = Grip {
        pos: rest.pos + Vec3::new(-0.05, 0.2, 0.06),
        pitch: rest.pitch + 0.3,
        ..rest
    };
    let slammed = Grip {
        pos: cast.pos + Vec3::new(0.0, -0.06, -0.03),
        pitch: cast.pitch - 0.15,
        ..cast
    };
    if windup < 1.0 {
        if windup < NOVA_RAISED {
            rest.lerp(raised, smooth(windup / NOVA_RAISED))
        } else {
            let x = (windup - NOVA_RAISED) / (1.0 - NOVA_RAISED);
            raised.lerp(slammed, x * x)
        }
    } else if recover < NOVA_HELD {
        let tremble = 0.004 * (1.0 - recover / NOVA_HELD) * (time * 53.0).sin();
        Grip {
            pos: slammed.pos + Vec3::new(0.0, tremble, 0.0),
            ..slammed
        }
    } else {
        slammed.lerp(rest, smooth((recover - NOVA_HELD) / (1.0 - NOVA_HELD)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::WeaponKind,
        moves::testing::{at, at_rest, fighter_with, held_pose, mid_skill, on_screen},
    };

    /// Every weapon here.
    const KINDS: [WeaponKind; 4] = [
        WeaponKind::Bow,
        WeaponKind::Crossbow,
        WeaponKind::Staff,
        WeaponKind::Wand,
    ];

    /// `kind` in hand, `windup` of the way to its `way`th way's shot, or that
    /// done `recover` of the way through its recovery.
    fn shooting(kind: WeaponKind, way: usize, windup: f32, recover: f32) -> Fighter {
        let f = Fighter {
            strokes: way as u32,
            ..fighter_with(kind, Swing::Ready)
        };
        let (w, r) = f.swing_times();
        Fighter {
            swing: if windup < 1.0 {
                Swing::WindingUp { t: windup * w }
            } else {
                Swing::Recovering { t: recover * r }
            },
            ..f
        }
    }

    /// Every weapon's every way, `(kind, way)`.
    fn all_ways() -> impl Iterator<Item = (WeaponKind, usize)> {
        KINDS
            .into_iter()
            .flat_map(|k| (0..ways(k.def().view)).map(move |w| (k, w)))
    }

    /// Which way it shoots: along a bow or crossbow, up a staff or wand.
    fn ahead(kind: WeaponKind, pose: Mat4) -> Vec3 {
        pose.transform_vector3(match kind {
            WeaponKind::Bow | WeaponKind::Crossbow => Vec3::NEG_Z,
            _ => Vec3::Y,
        })
    }

    #[test]
    fn every_shot_is_written_down_in_order() {
        let skills = [BOW_VOLLEY, BOW_PIERCING, CROSSBOW_VOLLEY, CROSSBOW_PIERCING];
        let all = [&BOW[..], &CROSSBOW, &STAFF, &WAND, &skills].concat();
        for m in all {
            for keys in [m.windup, m.recover] {
                let ats: Vec<f32> = keys.iter().map(|k| k.at).collect();
                assert!(ats[0] > 0.0 && ats.is_sorted_by(|a, b| a < b), "{ats:?}");
            }
            assert_eq!(m.windup.last().unwrap().at, 1.0);
            assert!(m.recover.last().unwrap().at < 0.9, "no time to come home");
        }
        for kind in KINDS {
            let n = ways(kind.def().view);
            assert!(n >= 2 && !n.is_multiple_of(3), "{kind:?}: see turn_of");
        }
    }

    #[test]
    fn every_shot_starts_and_ends_at_rest_never_jumps_and_stays_in_front() {
        for (kind, way) in all_ways() {
            let pose = |w, r| held_pose(kind, &shooting(kind, way, w, r), 0.0);
            let rest = held_pose(kind, &fighter_with(kind, Swing::Ready), 0.0);
            assert!(pose(0.0, 0.0).abs_diff_eq(rest, 1e-3), "{kind:?} {way}");
            assert!(pose(1.0, 1.0).abs_diff_eq(rest, 1e-3), "{kind:?} {way}");
            // The weapon's far ends, and its grip.
            let ends = match kind {
                WeaponKind::Bow => [Vec3::Y * 0.43, Vec3::Y * -0.43],
                WeaponKind::Crossbow => [Vec3::Z * -0.34, Vec3::new(0.0, -0.06, 0.36)],
                WeaponKind::Staff => [Vec3::Y * 0.87, Vec3::Y * -0.26],
                _ => [Vec3::Y * 0.33, Vec3::Y * -0.08],
            };
            let (windup, recover) = fighter_with(kind, Swing::Ready).swing_times();
            // Moment by moment, a millisecond apart.
            let steps = ((windup + recover) * 1000.0) as usize;
            let poses: Vec<Mat4> = (0..=steps)
                .map(|i| {
                    let t = i as f32 * 0.001;
                    pose(
                        (t / windup).min(1.0),
                        ((t - windup) / recover).clamp(0.0, 1.0),
                    )
                })
                .collect();
            for (i, two) in poses.windows(2).enumerate() {
                for end in ends {
                    let step = at(two[0], end).distance(at(two[1], end));
                    assert!(step < 0.03, "{kind:?} {way} jumps {step} at {i} ms");
                    let z = at(two[0], end).z;
                    assert!(z < -0.1, "{kind:?} {way} is at the eye ({z}) at {i} ms");
                }
            }
        }
    }

    #[test]
    fn every_shot_is_pointing_at_the_mark_as_it_leaves() {
        for (kind, way) in all_ways() {
            let pose = held_pose(kind, &shooting(kind, way, 1.0, 0.0), 0.0);
            let name = format!("{kind:?} {way}");
            match kind {
                WeaponKind::Bow | WeaponKind::Crossbow => {
                    let off = ahead(kind, pose).angle_between(Vec3::NEG_Z);
                    assert!(off < 0.12, "{name} is {off} off the mark");
                }
                _ => {
                    let long = if kind == WeaponKind::Staff {
                        0.87
                    } else {
                        0.33
                    };
                    let tip = on_screen(at(pose, Vec3::Y * long), 16.0 / 9.0);
                    assert!(tip.length() < 0.35, "{name} has its tip at {tip}");
                    let rest = held_pose(kind, &fighter_with(kind, Swing::Ready), 0.0);
                    let (to, from) = (ahead(kind, pose), ahead(kind, rest));
                    assert!(to.z < from.z - 0.2, "{name} does not lean at it");
                }
            }
        }
    }

    #[test]
    fn a_weapon_s_ways_all_differ_on_the_way_up_and_after() {
        for kind in KINDS {
            let n = ways(kind.def().view);
            for (a, b) in (0..n).flat_map(|a| (0..a).map(move |b| (a, b))) {
                for (w, r) in [(0.5, 0.0), (1.0, 0.2)] {
                    let pose = |way| held_pose(kind, &shooting(kind, way, w, r), 0.0);
                    assert!(
                        !pose(a).abs_diff_eq(pose(b), 0.1),
                        "{kind:?}: {a} looks like {b} at {w} {r}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_dry_cast_starts_no_further_from_rest_than_a_plain_thrust() {
        for (kind, long) in [(WeaponKind::Staff, 0.87), (WeaponKind::Wand, 0.33)] {
            let tip = |f: &Fighter| at(held_pose(kind, f, 0.0), Vec3::Y * long);
            let rest = tip(&fighter_with(kind, Swing::Ready));
            let far = |way| tip(&shooting(kind, way, 1.0, 0.0)).distance(rest);
            for way in 1..ways(kind.def().view) {
                assert!(far(way) < far(0) * 1.1, "{kind:?} {way}: {}", far(way));
            }
        }
    }

    /// What is drawn with `form` in the hands of `f`.
    fn loaded(form: Form, f: &Fighter) -> Vec<Mat4> {
        arrows_in_hand(form, f, held_pose(form.kind(), f, 0.0))
    }

    /// Whether both ends of an arrow are out of the view.
    fn out_of_view(arrow: Mat4) -> bool {
        [-0.235, 0.215].into_iter().all(|z| {
            let p = on_screen(at(arrow, Vec3::Z * z), 16.0 / 9.0);
            p.y < -1.0 || p.x > 1.0
        })
    }

    #[test]
    fn an_arrow_is_fetched_to_the_string_and_stays_on_it() {
        for way in 0..BOW.len() {
            let f = |w| shooting(WeaponKind::Bow, way, w, 0.0);
            assert!(out_of_view(loaded(Form::Bow, &f(0.0))[0]));
            for i in 0..=20 {
                let f = f(NOCKED_BY + (0.999 - NOCKED_BY) * i as f32 / 20.0);
                let pose = held_pose(WeaponKind::Bow, &f, 0.0);
                let arrow = loaded(Form::Bow, &f)[0];
                // Its nock, in the bow's own space: at the string, or back
                // from it.
                let nock = at(pose.inverse() * arrow, Vec3::Z * 0.23);
                assert!(nock.x.abs() < 0.03 && nock.y.abs() < 1e-3, "{nock}");
                assert!(nock.z > 0.08 && nock.z < 0.25, "{nock}");
            }
            let gone = shooting(WeaponKind::Bow, way, 1.0, 0.0);
            assert!(loaded(Form::Bow, &gone).is_empty());
        }
    }

    #[test]
    fn a_crossbow_is_loaded_until_it_is_loosed_and_again_once_it_is_spanned() {
        let kind = WeaponKind::Crossbow;
        let form = Form::Crossbow;
        // The quarrel's middle, in the crossbow's own space.
        let lies = |f: &Fighter| {
            let local = held_pose(kind, f, 0.0).inverse() * loaded(form, f)[0];
            at(local, Vec3::ZERO)
        };
        let rest = fighter_with(kind, Swing::Ready);
        assert_eq!(loaded(form, &rest).len(), 1);
        let groove = lies(&rest);
        assert!(groove.x.abs() < 1e-4 && groove.y.abs() < 0.01, "{groove}");
        for way in 0..CROSSBOW.len() {
            let f = |w, r| shooting(kind, way, w, r);
            assert!(lies(&f(0.99, 0.0)).abs_diff_eq(groove, 1e-3));
            for r in [0.0, 0.2, QUARREL_FROM - 0.01] {
                assert!(loaded(form, &f(1.0, r)).is_empty(), "{way} at {r}");
            }
            // Fetched from out of the view, and laid in without a jump.
            assert!(out_of_view(loaded(form, &f(1.0, QUARREL_FROM))[0]));
            let mut last = at(loaded(form, &f(1.0, QUARREL_FROM))[0], Vec3::ZERO);
            for i in 1..=500 {
                let r = QUARREL_FROM + (1.0 - QUARREL_FROM) * i as f32 / 500.0;
                let now = at(loaded(form, &f(1.0, r))[0], Vec3::ZERO);
                assert!(now.distance(last) < 0.02, "{way} jumps at {r}");
                last = now;
            }
            for r in [QUARREL_LAID, 1.0] {
                assert!(lies(&f(1.0, r)).abs_diff_eq(groove, 1e-3), "{way} at {r}");
            }
        }
    }

    #[test]
    fn a_crossbow_s_skills_find_it_loaded_as_they_need() {
        let form = Form::Crossbow;
        let f = |skill, p| mid_skill(skill, Some(WeaponKind::Crossbow), p);
        // A volley's three fan out level from the one that lay there.
        let ahead = |f: &Fighter| -> Vec<Vec3> {
            loaded(form, f)
                .iter()
                .map(|m| m.transform_vector3(Vec3::NEG_Z).normalize())
                .collect()
        };
        let first = ahead(&f(Skill::Volley, 0.0));
        assert!(first[0].abs_diff_eq(first[2], 1e-3), "{first:?}");
        let fan = ahead(&f(Skill::Volley, 0.24));
        assert_eq!(fan.len(), 3);
        assert!(fan[0].angle_between(fan[2]) > 0.25, "{fan:?}");
        assert!((fan[0].y - fan[2].y).abs() < 0.05, "{fan:?}");
        assert!(fan[1].angle_between(Vec3::NEG_Z) < 0.12, "{fan:?}");
        assert_eq!(loaded(form, &f(Skill::PiercingShot, 0.3)).len(), 1);
        for skill in [Skill::Volley, Skill::PiercingShot] {
            assert!(loaded(form, &f(skill, 0.5)).is_empty(), "{skill:?}");
            assert_eq!(loaded(form, &f(skill, 1.0)).len(), 1, "{skill:?}");
        }
        // Nothing falls out of it for a skill that is not a shot.
        for skill in [Skill::WarCry, Skill::Blink] {
            for p in [0.0, 0.3, 0.6, 1.0] {
                assert_eq!(loaded(form, &f(skill, p)).len(), 1, "{skill:?} {p}");
            }
        }
    }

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
