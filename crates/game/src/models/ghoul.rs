//! The ghoul, and what marks its elites.
//!
//! A gaunt, hunched corpse-eater: its trunk pitched forward under a
//! knobbled hunch, its head thrust out low on a sinewy neck with the jaw
//! hanging open, long arms ending in claws, legs bent to spring. Round
//! forms are smooth-shaded, and everything wears a patch of its painted
//! skin ([`crate::textures::ghoul`]): ribs, wounds, sinew and dried blood
//! are painted where they belong.

use std::ops::Range;

use super::*;
use crate::textures::ghoul as skin;

/// The ghoul's skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_GHOUL, 1.0, 1.0, 1.0);
/// Where faces meet at less than this, flesh is rounded off.
const ROUND: f32 = 80.0;

/// A hunched ghoul in a loping crouch, jaw agape, both claws reaching.
pub(super) fn ghoul(art: &mut Art) {
    torso(art);
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The ghoul's joints, as modelled: hunched and loping, both claws out.
pub(super) const GHOUL: Joints = Joints {
    neck: GHOUL_NECK,
    waist: Vec3::new(0.0, 0.40, 0.10),
    arms: [
        [
            Vec3::new(0.112, 0.628, -0.085),
            Vec3::new(0.117, 0.483, -0.174),
            Vec3::new(0.122, 0.408, -0.327),
        ],
        [
            Vec3::new(-0.112, 0.628, -0.085),
            Vec3::new(-0.117, 0.483, -0.174),
            Vec3::new(-0.122, 0.408, -0.327),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.075, 0.39, 0.1),
            Vec3::new(0.1, 0.25, -0.03),
            Vec3::new(0.12, 0.065, 0.045),
        ],
        [
            Vec3::new(-0.075, 0.39, 0.1),
            Vec3::new(-0.1, 0.25, -0.03),
            Vec3::new(-0.12, 0.065, 0.045),
        ],
    ]),
};
/// Where the ghoul's neck leaves its shoulders: the head turns about it.
pub(super) const GHOUL_NECK: Vec3 = Vec3::new(0.0, 0.645, -0.1);

// ---------------------------------------------------------------------------
// The trunk.

/// The trunk's axis, from the middle of the hips to the base of the neck,
/// pitched far forward.
const HIPS: Vec3 = Vec3::new(0.0, 0.4, 0.1);
const NAPE: Vec3 = Vec3::new(0.0, 0.68, -0.085);

/// Up the trunk's axis, and the way its chest faces: down and forward.
fn trunk_frame() -> (Vec3, Vec3) {
    let up = (NAPE - HIPS).normalize();
    let chest = Vec3::new(0.0, -up.z, up.y) * -1.0;
    (up, chest)
}

/// The point `u` of the way up the trunk's axis.
fn axis(u: f32) -> Vec3 {
    HIPS.lerp(NAPE, u)
}

/// Columns round the trunk, in degrees from the chest towards its right.
const TRUNK_COLUMNS: [f32; 16] = [
    0.0, 25.0, 50.0, 72.0, 92.0, 112.0, 135.0, 158.0, 180.0, 202.0, 225.0, 248.0, 268.0, 288.0,
    310.0, 335.0,
];

/// The trunk's rings, hips to shoulders: how far up the axis, half its
/// width, how far the chest and the back stand from the axis, and how flat
/// the chest is.
const TRUNK_RINGS: [(f32, f32, f32, f32, f32); 9] = [
    (0.0, 0.07, 0.045, 0.05, 1.0),
    (0.14, 0.065, 0.04, 0.048, 1.0),
    // The waist, the belly sunken.
    (0.3, 0.056, 0.03, 0.05, 1.0),
    // The flare of the lower ribs.
    (0.45, 0.068, 0.046, 0.06, 0.9),
    (0.6, 0.08, 0.056, 0.076, 0.9),
    // The hunch rising behind the shoulders.
    (0.74, 0.092, 0.055, 0.1, 0.9),
    (0.86, 0.098, 0.045, 0.11, 1.0),
    // Sloping in to the neck.
    (0.95, 0.074, 0.032, 0.082, 1.0),
    (1.01, 0.044, 0.024, 0.05, 1.0),
];

/// A point of the trunk `deg` round from the chest on a ring.
fn trunk_point(deg: f32, (u, rx, chest, back, flat): (f32, f32, f32, f32, f32)) -> Vec3 {
    let (_, front) = trunk_frame();
    let a = deg.to_radians();
    let c = a.cos();
    let out = if c >= 0.0 {
        chest * c.powf(flat)
    } else {
        back * c
    };
    axis(u) + Vec3::X * (rx * a.sin()) + front * out
}

/// Knobs of spine along the ghoul's hunch: where each stands, just under
/// the skin, and which way it points.
pub(super) fn ghoul_spine() -> [(Vec3, Vec3); 5] {
    let (up, front) = trunk_frame();
    [0.4, 0.54, 0.68, 0.8, 0.91].map(|u| {
        // The back's depth here, between the rings either side.
        let i = TRUNK_RINGS.iter().rposition(|r| r.0 <= u).unwrap_or(0);
        let (a, b) = (
            TRUNK_RINGS[i],
            TRUNK_RINGS[(i + 1).min(TRUNK_RINGS.len() - 1)],
        );
        let f = if b.0 > a.0 {
            (u - a.0) / (b.0 - a.0)
        } else {
            0.0
        };
        let back = a.3 + (b.3 - a.3) * f;
        let at = axis(u) - front * (back - 0.008);
        (at, (-front * 0.8 + up * 0.45).normalize())
    })
}

/// The trunk: hips, sunken belly, a cage of ribs under the skin, the
/// hunch, the knobs of the spine along it, and a filthy rag at the hips.
fn torso(art: &mut Art) {
    let (_, front) = trunk_frame();
    let n = TRUNK_COLUMNS.len();
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    rings.push(vec![axis(-0.06) + front * 0.01; n]);
    for ring in TRUNK_RINGS {
        rings.push(
            TRUNK_COLUMNS
                .iter()
                .map(|&d| trunk_point(d, ring))
                .collect(),
        );
    }
    rings.push(vec![axis(1.05) - front * 0.012; n]);
    let [foot, top] = skin::TORSO_SPAN;
    art.smooth(ROUND, |art| {
        art.wrapped(
            layer::SKIN_GHOUL,
            skin::TORSO,
            axis(foot),
            axis(top),
            front,
            TAU,
            |art| shell(art, &rings, 0..n, SKIN),
        );
    });
    for (at, dir) in ghoul_spine() {
        spur(art, at, dir, 0.035, 0.013);
    }
    // A rag hanging from the hips, front and back.
    let [half, top, foot] = skin::CLOTH_SPAN;
    art.projected(
        layer::SKIN_GHOUL,
        skin::CLOTH,
        Vec3::new(half, top, 0.0),
        Vec3::new(-2.0 * half, 0.0, 0.0),
        Vec3::new(0.0, foot - top, 0.0),
        |art| {
            art.smooth(60.0, |art| {
                let centre = Vec3::new(0.0, 0.0, 0.1);
                let hem = [0.0, 0.026, 0.006, 0.034, 0.012];
                art.drape(
                    centre,
                    (-0.45, 0.45),
                    3,
                    &[
                        (0.27, 0.072, 0.078),
                        (0.34, 0.07, 0.07),
                        (0.41, 0.074, 0.062),
                    ],
                    &hem,
                    SKIN,
                    Some(SKIN),
                );
                art.drape(
                    centre,
                    (PI - 0.6, PI + 0.6),
                    3,
                    &[
                        (0.29, 0.082, 0.078),
                        (0.36, 0.08, 0.072),
                        (0.44, 0.08, 0.056),
                    ],
                    &hem,
                    SKIN,
                    Some(SKIN),
                );
            });
        },
    );
}

/// A spur of bone or horn standing out of the skin at `at`, pointing along
/// `dir`, `length` long and `r` round at its root.
fn spur(art: &mut Art, at: Vec3, dir: Vec3, length: f32, r: f32) {
    let tip = at + dir * length;
    along_path(
        art,
        layer::SKIN_GHOUL,
        skin::HORN,
        &[at, tip],
        Vec3::Y,
        |art| {
            art.cone(at, tip, r, 4, SKIN);
        },
    );
}

// ---------------------------------------------------------------------------
// The head.

/// Columns round the head, in degrees from the front towards its right.
const HEAD_COLUMNS: [f32; 16] = [
    0.0, 18.0, 36.0, 54.0, 72.0, 92.0, 120.0, 150.0, 180.0, 210.0, 240.0, 268.0, 288.0, 306.0,
    324.0, 342.0,
];
/// From the right of the face round the front to its left; the rest is
/// behind it.
const FACE_COLUMNS: Range<usize> = 12..20;
const BACK_COLUMNS: Range<usize> = 4..12;

/// The head's rings, upper teeth to crown: height, half width, front and
/// back (z), and how flat the front is.
const HEAD_RINGS: [(f32, f32, f32, f32, f32); 9] = [
    // The upper teeth, round the muzzle.
    (0.577, 0.028, -0.322, -0.255, 1.0),
    (0.588, 0.035, -0.324, -0.215, 0.9),
    // Cheekbones, the nose's slits.
    (0.6, 0.044, -0.317, -0.19, 0.75),
    // The eyes.
    (0.611, 0.047, -0.308, -0.18, 0.6),
    (0.621, 0.046, -0.304, -0.176, 0.55),
    // The brow, jutting.
    (0.632, 0.047, -0.311, -0.174, 0.6),
    (0.647, 0.045, -0.296, -0.176, 0.8),
    (0.661, 0.037, -0.278, -0.185, 1.0),
    (0.672, 0.022, -0.26, -0.2, 1.0),
];

/// A point of the head `deg` round from the front on a ring, with the
/// sockets, the nose and the cheeks sunk in.
fn head_point(deg: f32, (y, rx, front, back, flat): (f32, f32, f32, f32, f32)) -> Vec3 {
    let a = deg.to_radians();
    let middle = (front + back) / 2.0;
    let c = a.cos();
    let z = if c >= 0.0 {
        middle - (middle - front) * c.powf(flat)
    } else {
        middle - (back - middle) * c
    };
    let mut p = Vec3::new(rx * a.sin(), y, z);
    if c > 0.2 {
        let ax = p.x.abs();
        let [ex, ey, ew, eh] = skin::EYE;
        let dent = |dx: f32, dy: f32, depth: f32| depth * (1.0 - dx * dx - dy * dy).max(0.0);
        p.z += dent((ax - ex) / (ew * 1.3), (y - ey) / (eh * 1.4), 0.012);
        p.z += dent(ax / 0.012, (y - skin::NOSE[1]) / 0.009, 0.006);
        p.z += dent((ax - 0.03) / 0.014, (y - 0.594) / 0.012, 0.006);
    }
    p
}

/// The neck and head: a sinewy neck thrust forward, a long bald skull with
/// a jutting brow, sunken eyes and cheeks, a muzzle of fangs, the lower
/// jaw hanging open on a red maw, and pointed ears swept back.
fn head(art: &mut Art) {
    let n = HEAD_COLUMNS.len();
    let mut rings: Vec<Vec<Vec3>> = vec![vec![Vec3::new(0.0, 0.571, -0.285); n]];
    for ring in HEAD_RINGS {
        rings.push(HEAD_COLUMNS.iter().map(|&d| head_point(d, ring)).collect());
    }
    rings.push(vec![Vec3::new(0.0, 0.677, -0.232); n]);
    let [half, top, bottom] = skin::FACE_SPAN;
    let face = |art: &mut Art, f: &dyn Fn(&mut Art)| {
        art.projected(
            layer::SKIN_GHOUL,
            skin::FACE,
            Vec3::new(half, top, 0.0),
            Vec3::new(-2.0 * half, 0.0, 0.0),
            Vec3::new(0.0, bottom - top, 0.0),
            f,
        );
    };
    let [foot, crown, z] = skin::SCALP_AXIS;
    art.smooth(ROUND, |art| {
        face(art, &|art| shell(art, &rings, FACE_COLUMNS, SKIN));
        art.wrapped(
            layer::SKIN_GHOUL,
            skin::SCALP,
            Vec3::new(0.0, foot, z),
            Vec3::new(0.0, crown, z),
            Vec3::Z,
            skin::SCALP_SPREAD,
            |art| {
                shell(art, &rings, BACK_COLUMNS, SKIN);
                // Ears, flat and pointed, swept back.
                art.mirrored(|art| {
                    let ear = [
                        (Vec3::new(0.043, 0.622, -0.214), 0.005, 0.016),
                        (Vec3::new(0.09, 0.664, -0.16), 0.0, 0.0),
                    ];
                    art.sweep(&ear, 3, 0.0, Vec3::Y, true, SKIN);
                });
            },
        );
        // The lower jaw, hanging open from its hinges.
        face(art, &|art| {
            let half = [
                (Vec3::new(0.042, 0.596, -0.222), 0.006, 0.009),
                (Vec3::new(0.044, 0.576, -0.238), 0.0065, 0.011),
                (Vec3::new(0.036, 0.556, -0.264), 0.0065, 0.0105),
                (Vec3::new(0.019, 0.537, -0.288), 0.006, 0.0095),
            ];
            let mut path: Vec<(Vec3, f32, f32)> = half.to_vec();
            path.push((Vec3::new(0.0, 0.53, -0.296), 0.0065, 0.01));
            path.extend(
                half.iter()
                    .rev()
                    .map(|&(p, a, b)| (p * Vec3::new(-1.0, 1.0, 1.0), a, b)),
            );
            art.sweep(
                &path,
                3,
                PI,
                Vec3::new(0.0, 1.0, -1.0).normalize(),
                true,
                SKIN,
            );
        });
        // The neck, from inside the shoulders to under the skull.
        let neck = [
            (Vec3::new(0.0, 0.66, -0.07), 0.04, 0.036),
            (Vec3::new(0.0, 0.638, -0.14), 0.031, 0.029),
            (Vec3::new(0.0, 0.602, -0.2), 0.029, 0.027),
        ];
        art.wrapped(
            layer::SKIN_GHOUL,
            skin::ARM,
            neck[2].0,
            neck[0].0,
            Vec3::NEG_Y,
            TAU,
            |art| art.sweep(&neck, 6, PI / 6.0, Vec3::NEG_Y, false, SKIN),
        );
    });
    // The maw between the jaws.
    let [mh, mt, mb] = skin::MOUTH_SPAN;
    art.projected(
        layer::SKIN_GHOUL,
        skin::MOUTH,
        Vec3::new(mh, mt, 0.0),
        Vec3::new(-2.0 * mh, 0.0, 0.0),
        Vec3::new(0.0, mb - mt, 0.0),
        |art| {
            let throat = std::array::from_fn(|i| {
                let x = sign(i, 0);
                match (i & 2 != 0, i & 4 != 0) {
                    // Front bottom, front top, back bottom, back top.
                    (false, false) => Vec3::new(x * 0.017, 0.541, -0.284),
                    (true, false) => Vec3::new(x * 0.022, 0.579, -0.31),
                    (false, true) => Vec3::new(x * 0.032, 0.58, -0.232),
                    (true, true) => Vec3::new(x * 0.032, 0.594, -0.24),
                }
            });
            art.hexa(throat, SKIN);
        },
    );
    // Fangs: a row hanging from the muzzle, longest at the corners, and
    // four rising from the jaw.
    for (x, z, length) in [
        (0.007, -0.319, 0.017),
        (0.016, -0.313, 0.02),
        (0.024, -0.302, 0.03),
    ] {
        for sx in [1.0, -1.0] {
            let base = Vec3::new(sx * x, 0.58, z);
            fang(art, base, base + Vec3::new(0.0, -length, -0.003), 0.0055);
        }
    }
    for (x, y, z, length) in [(0.008, 0.539, -0.291, 0.016), (0.022, 0.545, -0.28, 0.022)] {
        for sx in [1.0, -1.0] {
            let base = Vec3::new(sx * x, y, z);
            fang(art, base, base + Vec3::new(0.0, length, -0.004), 0.0055);
        }
    }
}

/// A fang from its root at `base` to its point at `tip`.
fn fang(art: &mut Art, base: Vec3, tip: Vec3, r: f32) {
    along_path(
        art,
        layer::SKIN_GHOUL,
        skin::TOOTH,
        &[base, tip],
        Vec3::NEG_Z,
        |art| {
            art.cone(base, tip, r, 3, SKIN);
        },
    );
}

// ---------------------------------------------------------------------------
// The limbs.

/// A finger or toe through `path`, tapering from `r` at its root to its
/// claw's point, wearing the skin's finger patch (its last stretch is the
/// claw).
fn clawed(art: &mut Art, path: &[Vec3], r: f32, up: Vec3) {
    let last = path.len() - 1;
    let rings: Vec<(Vec3, f32, f32)> = path
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let k = if i == last {
                0.0
            } else {
                1.0 - 0.3 * i as f32 / last as f32
            };
            (p, r * k, r * k)
        })
        .collect();
    along_path(art, layer::SKIN_GHOUL, skin::FINGER, path, up, |art| {
        art.sweep(&rings, 3, 0.0, up, true, SKIN);
    });
}

/// The arm on `side`: a bony shoulder, a wasted upper arm and a knobbed
/// elbow, a sinewy forearm, and a long-fingered claw.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = GHOUL.arms[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    let upper = (elbow - shoulder).normalize();
    let lower = (wrist - elbow).normalize();
    art.part(part::arm(side), |art| {
        let path = [
            (
                shoulder + Vec3::new(-0.012 * sx, 0.018, 0.012),
                0.036,
                0.036,
            ),
            (shoulder.lerp(elbow, 0.3), 0.031, 0.029),
            (shoulder.lerp(elbow, 0.75), 0.022, 0.022),
            (elbow + upper * 0.014, 0.024, 0.023),
        ];
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_GHOUL,
                skin::ARM,
                elbow,
                shoulder,
                out,
                TAU,
                |art| {
                    art.sweep(&path, 6, PI / 6.0, Vec3::X, true, SKIN);
                },
            );
        });
    });
    art.part(part::forearm(side), |art| {
        let path = [
            (elbow - lower * 0.012, 0.024, 0.023),
            (elbow.lerp(wrist, 0.3), 0.024, 0.021),
            (wrist, 0.016, 0.013),
        ];
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_GHOUL,
                skin::ARM,
                wrist,
                elbow,
                out,
                TAU,
                |art| {
                    art.sweep(&path, 6, PI / 6.0, Vec3::X, true, SKIN);
                },
            );
            claw(art, wrist, lower, sx);
        });
    });
}

/// A claw at `wrist`, reaching along `dir`, palm down: a bony hand, four
/// long fingers curling down into claws, a thumb hooked under.
fn claw(art: &mut Art, wrist: Vec3, dir: Vec3, sx: f32) {
    let knuckles = wrist + dir * 0.046;
    let frame = along(wrist, knuckles, 1.0, 1.0);
    let across = frame.transform_vector3(Vec3::X).normalize();
    let up = frame.transform_vector3(Vec3::Z).normalize();
    let up = if up.y < 0.0 { -up } else { up };
    art.wrapped(
        layer::SKIN_GHOUL,
        skin::HAND,
        wrist,
        knuckles,
        up,
        TAU,
        |art| {
            art.taper(
                frame,
                -0.1,
                Vec2::new(0.015, 0.008),
                1.0,
                Vec2::new(0.022, 0.0065),
                SKIN,
            );
        },
    );
    for (spread, length) in [(-1.0, 0.85), (-0.33, 1.0), (0.33, 0.97), (1.0, 0.8)] {
        let base = knuckles + across * (spread * 0.016);
        let fan = across * (spread * 0.18);
        let p1 = base + (dir + fan - up * 0.15).normalize() * (0.026 * length);
        let p2 = p1 + (dir * 0.6 + fan - up * 0.7).normalize() * (0.02 * length);
        let p3 = p2 + (dir * 0.35 - up).normalize() * (0.03 * length);
        clawed(art, &[base, p1, p2, p3], 0.0062, up);
    }
    let inner = Vec3::new(-sx, 0.0, 0.0);
    let base = wrist + dir * 0.012 + inner * 0.014 - up * 0.004;
    let p1 = base + (dir * 0.6 + inner * 0.5 - up * 0.4).normalize() * 0.022;
    let p2 = p1 + (dir * 0.4 - up).normalize() * 0.022;
    clawed(art, &[base, p1, p2], 0.006, up);
}

/// The leg on `side`: a wasted thigh, a knobbed knee, a stringy shin, and
/// a long foot with clawed toes.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = GHOUL.legs.expect("the ghoul has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let upper = (knee - hip).normalize();
    let lower = (ankle - knee).normalize();
    art.part(part::thigh(side), |art| {
        let path = [
            (hip + Vec3::new(-0.01 * sx, 0.02, 0.0), 0.046, 0.046),
            (hip.lerp(knee, 0.4), 0.038, 0.036),
            (hip.lerp(knee, 0.8), 0.027, 0.026),
            (knee + upper * 0.015, 0.029, 0.027),
        ];
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_GHOUL,
                skin::LEG,
                knee,
                hip,
                Vec3::NEG_Z,
                TAU,
                |art| {
                    art.sweep(&path, 6, PI / 6.0, Vec3::X, true, SKIN);
                },
            );
        });
    });
    art.part(part::shin(side), |art| {
        let path = [
            (knee - lower * 0.012, 0.028, 0.027),
            (knee.lerp(ankle, 0.3), 0.029, 0.026),
            (knee.lerp(ankle, 0.75), 0.019, 0.018),
            (ankle, 0.018, 0.017),
        ];
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_GHOUL,
                skin::LEG,
                ankle,
                knee,
                Vec3::NEG_Z,
                TAU,
                |art| {
                    art.sweep(&path, 6, PI / 6.0, Vec3::X, true, SKIN);
                },
            );
            foot(art, ankle, sx);
        });
    });
}

/// A long foot flat under `ankle`, a jutting heel, three clawed toes.
fn foot(art: &mut Art, ankle: Vec3, sx: f32) {
    let x = |v: Vec3| v * Vec3::new(sx, 1.0, 1.0);
    let ground = Vec3::new(ankle.x, 0.0, ankle.z);
    let heel = ground + Vec3::new(0.0, 0.021, 0.032);
    let toes = ground + x(Vec3::new(0.006, 0.013, -0.1));
    art.wrapped(
        layer::SKIN_GHOUL,
        skin::FOOT,
        heel,
        toes,
        Vec3::Y,
        TAU,
        |art| {
            art.smooth(ROUND, |art| {
                art.beam(
                    heel,
                    ankle + Vec3::new(0.0, -0.016, -0.012),
                    Vec2::new(0.016, 0.019),
                    Vec2::new(0.019, 0.017),
                    SKIN,
                );
                art.beam(
                    ankle + Vec3::new(0.0, -0.03, -0.012),
                    toes,
                    Vec2::new(0.02, 0.013),
                    Vec2::new(0.026, 0.008),
                    SKIN,
                );
            });
        },
    );
    for dx in [-0.016, 0.0, 0.016] {
        let base = toes + Vec3::new(dx, 0.0, 0.006);
        let p1 = base + Vec3::new(dx * 0.3, -0.002, -0.022);
        let p2 = p1 + Vec3::new(dx * 0.2, -0.007, -0.022);
        clawed(art, &[base, p1, p2], 0.0065, Vec3::Y);
    }
}

// ---------------------------------------------------------------------------
// The elite's marks.

/// What marks an elite ghoul: horns swept back from the brow, taller spines
/// along its hunch, and a rusted, spiked iron collar.
pub(super) fn ghoul_elite_gear(art: &mut Art) {
    for (at, dir) in ghoul_spine().into_iter().take(4) {
        spur(art, at, dir, 0.075, 0.019);
    }
    // The horns and the collar go where the head goes.
    art.part(part::HEAD, ghoul_headgear);
}

/// The elite ghoul's horns and collar.
fn ghoul_headgear(art: &mut Art) {
    art.mirrored(|art| {
        let path = [
            (Vec3::new(0.03, 0.636, -0.272), 0.011, 0.011),
            (Vec3::new(0.054, 0.668, -0.258), 0.009, 0.009),
            (Vec3::new(0.074, 0.7, -0.214), 0.006, 0.006),
            (Vec3::new(0.074, 0.716, -0.158), 0.0, 0.0),
        ];
        let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
        along_path(art, layer::SKIN_GHOUL, skin::HORN, &line, Vec3::Y, |art| {
            art.smooth(ROUND, |art| {
                art.sweep(&path, 5, 0.0, Vec3::Y, true, SKIN);
            });
        });
    });
    // The collar round the neck, with three spikes standing out of it.
    let (a, b) = (Vec3::new(0.0, 0.66, -0.07), Vec3::new(0.0, 0.638, -0.14));
    let (c0, c1) = (a.lerp(b, 0.25), a.lerp(b, 0.75));
    let frame = along(c0, c1, 1.0, 1.0);
    art.wrapped(layer::SKIN_GHOUL, skin::IRON, c0, c1, Vec3::Y, TAU, |art| {
        art.revolve(
            frame,
            &[(0.0, 0.043), (1.0, 0.04)],
            6,
            PI / 6.0,
            false,
            SKIN,
        );
        let (sx, sz) = (
            frame.transform_vector3(Vec3::X).normalize(),
            frame.transform_vector3(Vec3::Z).normalize(),
        );
        let mid = c0.lerp(c1, 0.5);
        for a in [-1.3, 0.0, 1.3] {
            // Round the top and sides of the neck, where they show.
            let out = sx * f32::sin(a) + sz * f32::cos(a);
            let base = mid + out * 0.04;
            art.cone(base, base + out * 0.036, 0.01, 3, SKIN);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ghoul_wears_its_painted_skin_and_counts_its_triangles() {
        let plain = build(Model::Ghoul);
        let elite = build_elite(Model::Ghoul).unwrap();
        for mesh in [&plain, &elite] {
            assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_GHOUL));
        }
        let (p, e) = (plain.indices.len() / 3, elite.indices.len() / 3);
        assert!((900..=1600).contains(&p), "{p}");
        assert!(e - p <= 160, "{}", e - p);
    }

    #[test]
    fn the_ghoul_is_hunched_with_its_head_low_and_forward() {
        let parts = build_parts(Model::Ghoul, false).unwrap();
        let top = |mesh: &MeshData| {
            mesh.vertices
                .iter()
                .map(|v| Vec3::from(v.position))
                .fold(Vec3::splat(f32::MIN), Vec3::max)
        };
        let bottom = |mesh: &MeshData| {
            mesh.vertices
                .iter()
                .map(|v| Vec3::from(v.position))
                .fold(Vec3::splat(f32::MAX), Vec3::min)
        };
        // The hunch stands higher than the crown of the head, and the face
        // is well out in front of the chest.
        assert!(top(&parts[part::TORSO]).y > top(&parts[part::HEAD]).y + 0.02);
        assert!(bottom(&parts[part::HEAD]).z < bottom(&parts[part::TORSO]).z - 0.1);
        // The knobs of its spine stand out of its back.
        for (at, dir) in ghoul_spine() {
            assert!(dir.y > 0.0 && dir.z > 0.0 && at.z > -0.1, "{at} {dir}");
        }
    }
}
