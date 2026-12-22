//! The bloat, and what marks its elites.
//!
//! A corpse blown up with its own gas: a belly out in front of it and over
//! its hips, slack breasts, no neck, a small head sunk between the shoulders
//! with the tongue pushed out, limbs like bolsters pinched in at the joints.
//! Round forms are smooth-shaded, and everything wears a patch of its
//! painted skin ([`crate::textures::bloat`]). Its trunk is the part that
//! swells before it bursts (see [`crate::anim::Pose::swell`]).

use std::ops::Range;

use super::*;
use crate::textures::bloat as skin;

/// The bloat's skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_BLOAT, 1.0, 1.0, 1.0);
/// Where faces meet at less than this, flesh is rounded off.
const ROUND: f32 = 80.0;

/// A bloat standing splay-legged behind its belly, arms held off its sides.
pub(super) fn bloat(art: &mut Art) {
    trunk(art);
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The bloat's joints, as modelled.
pub(super) const BLOAT: Joints = Joints {
    neck: Vec3::new(0.0, 0.79, -0.02),
    waist: Vec3::new(0.0, 0.41, 0.02),
    arms: [
        [
            Vec3::new(0.172, 0.725, 0.0),
            Vec3::new(0.262, 0.59, 0.005),
            Vec3::new(0.29, 0.445, -0.06),
        ],
        [
            Vec3::new(-0.172, 0.725, 0.0),
            Vec3::new(-0.262, 0.59, 0.005),
            Vec3::new(-0.29, 0.445, -0.06),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.095, 0.4, 0.03),
            Vec3::new(0.12, 0.23, 0.0),
            Vec3::new(0.128, 0.07, 0.035),
        ],
        [
            Vec3::new(-0.095, 0.4, 0.03),
            Vec3::new(-0.12, 0.23, 0.0),
            Vec3::new(-0.128, 0.07, 0.035),
        ],
    ]),
};

// ---------------------------------------------------------------------------
// The trunk.

/// The trunk's axis, from the middle of the hips to the base of the neck.
const HIPS: Vec3 = Vec3::new(0.0, 0.36, 0.025);
const NAPE: Vec3 = Vec3::new(0.0, 0.8, 0.0);

/// Columns round the trunk, from the belly towards its right.
const TRUNK_COLUMNS: usize = 14;

/// The trunk's rings, hips to neck: how far up the axis, half its width,
/// and how far the belly and the back stand from the axis.
const TRUNK_RINGS: [(f32, f32, f32, f32); 10] = [
    (0.0, 0.11, 0.08, 0.1),
    // The belly, hanging over the hips.
    (0.07, 0.162, 0.17, 0.125),
    (0.2, 0.208, 0.24, 0.146),
    (0.36, 0.228, 0.268, 0.155),
    (0.52, 0.22, 0.252, 0.155),
    (0.65, 0.2, 0.2, 0.15),
    // Slack breasts over it, then the slope of the shoulders.
    (0.76, 0.188, 0.172, 0.142),
    (0.86, 0.178, 0.132, 0.128),
    (0.94, 0.138, 0.092, 0.102),
    (1.0, 0.07, 0.055, 0.065),
];

/// The point `u` of the way up the trunk's axis.
fn axis(u: f32) -> Vec3 {
    HIPS.lerp(NAPE, u)
}

/// A point of the trunk in column `k` on a ring, `proud` of the skin.
fn trunk_point(k: usize, (u, rx, belly, back): (f32, f32, f32, f32), proud: f32) -> Vec3 {
    let (s, c) = (TAU * k as f32 / TRUNK_COLUMNS as f32).sin_cos();
    let depth = if c >= 0.0 { belly } else { back } + proud;
    axis(u) + Vec3::new((rx + proud) * s, 0.0, -depth * c)
}

/// The ring at `u` of the way up, between the ones listed.
fn ring_at(u: f32) -> (f32, f32, f32, f32) {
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
    let mix = |a: f32, b: f32| a + (b - a) * f;
    (u, mix(a.1, b.1), mix(a.2, b.2), mix(a.3, b.3))
}

/// The trunk, the sores standing out of it, and the winding sheet's rags at
/// its hips.
fn trunk(art: &mut Art) {
    let mut rings = vec![vec![axis(-0.05); TRUNK_COLUMNS]];
    for ring in TRUNK_RINGS {
        rings.push(
            (0..TRUNK_COLUMNS)
                .map(|k| trunk_point(k, ring, 0.0))
                .collect(),
        );
    }
    rings.push(vec![axis(1.04); TRUNK_COLUMNS]);
    let [foot, top] = skin::TRUNK_SPAN;
    art.smooth(ROUND, |art| {
        art.wrapped(
            layer::SKIN_BLOAT,
            skin::TRUNK,
            axis(foot),
            axis(top),
            Vec3::NEG_Z,
            TAU,
            |art| shell(art, &rings, 0..TRUNK_COLUMNS, SKIN),
        );
    });
    // Boils: in the hollows between columns they would sink, so each sits
    // on one.
    for (k, u, r) in [
        (1, 0.6, 0.026),
        (3, 0.3, 0.021),
        (12, 0.42, 0.024),
        (10, 0.62, 0.02),
        (6, 0.66, 0.027),
        (8, 0.5, 0.022),
    ] {
        boil(art, trunk_point(k, ring_at(u), -0.004), axis(u), r);
    }
    // Strips of the winding sheet, front, sides and back.
    let strips = [
        (-0.3, 0.36, 0.0, 0.25),
        (0.4, 0.34, 0.006, 0.28),
        (1.4, 0.4, 0.0, 0.26),
        (-1.35, 0.42, 0.006, 0.29),
        (PI - 0.4, 0.45, 0.0, 0.23),
        (PI + 0.45, 0.42, 0.006, 0.27),
    ];
    let slice = skin::CLOTH.width() / strips.len() as f32;
    for (i, (middle, width, proud, hem)) in strips.into_iter().enumerate() {
        let x0 = skin::CLOTH.x0 + slice * i as f32;
        let rect = Rect::new(x0, skin::CLOTH.y0, x0 + slice - 1.0, skin::CLOTH.y1);
        let waist = 0.405;
        let rings = [
            (hem, 0.19 + proud, 0.15 + proud),
            ((hem + waist) / 2.0, 0.182 + proud, 0.142 + proud),
            (waist, 0.15 + proud, 0.115 + proud),
        ];
        let out = Vec3::new(f32::sin(middle), 0.0, -f32::cos(middle));
        let across = Vec3::new(-out.z, 0.0, out.x) * -(0.34 * f32::sin(width));
        art.projected(
            layer::SKIN_BLOAT,
            rect,
            out * 0.15 - across / 2.0 + Vec3::new(0.0, waist, 0.025),
            across,
            Vec3::new(0.0, hem - waist, 0.0),
            |art| {
                art.smooth(60.0, |art| {
                    art.drape(
                        Vec3::new(0.0, 0.0, 0.025),
                        (middle - width, middle + width),
                        2,
                        &rings,
                        &[0.0, 0.025],
                        SKIN,
                        Some(SKIN),
                    );
                });
            },
        );
    }
}

/// A boil `r` across standing out of the skin at `at`, away from `from`.
fn boil(art: &mut Art, at: Vec3, from: Vec3, r: f32) {
    let out = (at - from).normalize();
    let side = out.cross(Vec3::Y).normalize();
    let up = side.cross(out);
    art.projected(
        layer::SKIN_BLOAT,
        skin::SORE,
        at + (up - side) * r,
        side * 2.0 * r,
        up * -2.0 * r,
        |art| {
            art.smooth(ROUND, |art| {
                art.revolve(
                    along(at, at + out * r, 1.0, 1.0),
                    &[(0.0, r), (0.55, r * 0.72), (0.85, 0.0)],
                    5,
                    0.0,
                    false,
                    SKIN,
                );
            });
        },
    );
}

// ---------------------------------------------------------------------------
// The head.

/// Columns round the head, in degrees from the front towards its right, as
/// the ghoul's are: the face, then the rest behind it.
const HEAD_COLUMNS: [f32; 14] = [
    0.0, 22.0, 45.0, 70.0, 95.0, 122.0, 150.0, 180.0, 210.0, 238.0, 265.0, 290.0, 315.0, 338.0,
];
const FACE_COLUMNS: Range<usize> = 11..17;
const BACK_COLUMNS: Range<usize> = 3..11;

/// The head's rings, chins to crown: height, half width, front and back (z).
const HEAD_RINGS: [(f32, f32, f32, f32); 8] = [
    (0.772, 0.055, -0.1, 0.03),
    // The jowls.
    (0.8, 0.077, -0.137, 0.042),
    (0.832, 0.07, -0.138, 0.034),
    // The eyes, between swollen lids.
    (0.858, 0.064, -0.13, 0.032),
    (0.884, 0.062, -0.127, 0.032),
    (0.912, 0.055, -0.113, 0.024),
    (0.934, 0.039, -0.092, 0.006),
    (0.945, 0.02, -0.072, -0.02),
];

/// The head: jowls and chins run straight into the shoulders, a small
/// skull above them, ears lost in the swelling, the tongue pushed out.
fn head(art: &mut Art) {
    let point = |deg: f32, (y, rx, front, back): (f32, f32, f32, f32)| {
        let (s, c) = deg.to_radians().sin_cos();
        let middle = (front + back) / 2.0;
        let mut z = middle - (back - front) / 2.0 * c;
        // The mouth hangs in, the nose stands out a little.
        if c > 0.9 {
            z += 0.012 * (1.0 - ((y - skin::MOUTH[0]) / 0.02).powi(2)).max(0.0);
            z -= 0.012 * (1.0 - ((y - 0.848) / 0.02).powi(2)).max(0.0);
        }
        Vec3::new(rx * s, y, z)
    };
    let n = HEAD_COLUMNS.len();
    let mut rings = vec![vec![Vec3::new(0.0, 0.762, -0.03); n]];
    for ring in HEAD_RINGS {
        rings.push(HEAD_COLUMNS.iter().map(|&d| point(d, ring)).collect());
    }
    rings.push(vec![Vec3::new(0.0, 0.95, -0.045); n]);
    let [half, top, bottom] = skin::FACE_SPAN;
    let [foot, crown, z] = skin::SCALP_AXIS;
    art.smooth(ROUND, |art| {
        art.projected(
            layer::SKIN_BLOAT,
            skin::FACE,
            Vec3::new(half, top, 0.0),
            Vec3::new(-2.0 * half, 0.0, 0.0),
            Vec3::new(0.0, bottom - top, 0.0),
            |art| shell(art, &rings, FACE_COLUMNS, SKIN),
        );
        art.wrapped(
            layer::SKIN_BLOAT,
            skin::SCALP,
            Vec3::new(0.0, foot, z),
            Vec3::new(0.0, crown, z),
            Vec3::Z,
            skin::SCALP_SPREAD,
            |art| {
                shell(art, &rings, BACK_COLUMNS, SKIN);
                art.mirrored(|art| {
                    let ear = Vec3::new(0.066, 0.858, -0.04);
                    art.ball(ear, Vec3::new(0.012, 0.02, 0.014), 5, 3, SKIN);
                });
            },
        );
        let tongue = [
            (Vec3::new(0.0, 0.82, -0.1), 0.016, 0.01),
            (Vec3::new(0.001, 0.815, -0.138), 0.018, 0.011),
            (Vec3::new(0.004, 0.799, -0.155), 0.017, 0.009),
            (Vec3::new(0.006, 0.781, -0.156), 0.0, 0.0),
        ];
        let line = tongue.map(|p| p.0);
        along_path(
            art,
            layer::SKIN_BLOAT,
            skin::TONGUE,
            &line,
            Vec3::X,
            |art| {
                art.sweep(&tongue, 6, 0.0, Vec3::NEG_Z, false, SKIN);
            },
        );
    });
}

// ---------------------------------------------------------------------------
// The limbs.

/// A limb through `path` of (point, radius), wearing `rect` wrapped round
/// it from `a` (its foot) to `b`, its middle facing `front`.
fn limb(art: &mut Art, path: &[(Vec3, f32)], rect: Rect, a: Vec3, b: Vec3, front: Vec3) {
    let path: Vec<(Vec3, f32, f32)> = path.iter().map(|&(p, r)| (p, r, r)).collect();
    art.smooth(ROUND, |art| {
        art.wrapped(layer::SKIN_BLOAT, rect, a, b, front, TAU, |art| {
            art.sweep(&path, 7, PI / 7.0, Vec3::X, true, SKIN);
        });
    });
}

/// The arm on `side`: two fat bolsters pinched at the elbow and the wrist,
/// and a puffed hand its fingers stand off from.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = BLOAT.arms[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    let upper = (elbow - shoulder).normalize();
    let lower = (wrist - elbow).normalize();
    art.part(part::arm(side), |art| {
        let at = |f: f32, r: f32| (shoulder.lerp(elbow, f), r);
        let path = [
            (shoulder - upper * 0.05, 0.0),
            (shoulder - upper * 0.03, 0.045),
            at(0.05, 0.063),
            at(0.5, 0.063),
            at(1.0, 0.043),
            (elbow + upper * 0.028, 0.0),
        ];
        limb(art, &path, skin::ARM, elbow, shoulder, out);
    });
    art.part(part::forearm(side), |art| {
        let at = |f: f32, r: f32| (elbow.lerp(wrist, f), r);
        let path = [
            (elbow - lower * 0.035, 0.0),
            (elbow - lower * 0.012, 0.038),
            at(0.2, 0.053),
            at(0.55, 0.054),
            at(0.88, 0.04),
            at(1.0, 0.03),
            (wrist + lower * 0.015, 0.0),
        ];
        limb(art, &path, skin::FOREARM, wrist, elbow, out);
        art.smooth(ROUND, |art| hand(art, wrist, lower, sx));
    });
}

/// A puffed hand at `wrist`, hanging along `dir`: a pad, four stubby
/// fingers and a thumb.
fn hand(art: &mut Art, wrist: Vec3, dir: Vec3, sx: f32) {
    let out = Vec3::new(sx, 0.0, 0.0);
    let across = dir.cross(out).normalize();
    let back = across.cross(dir).normalize();
    let back = if back.dot(out) < 0.0 { -back } else { back };
    let knuckles = wrist + dir * 0.06;
    let pad = [
        (wrist - dir * 0.004, 0.0, 0.0),
        (wrist + dir * 0.008, 0.026, 0.024),
        (wrist + dir * 0.035, 0.036, 0.026),
        (knuckles, 0.03, 0.02),
        (knuckles + dir * 0.012, 0.0, 0.0),
    ];
    art.wrapped(
        layer::SKIN_BLOAT,
        skin::HAND,
        knuckles,
        wrist,
        back,
        TAU,
        |art| art.sweep(&pad, 6, 0.0, back, false, SKIN),
    );
    let mut finger = |base: Vec3, way: Vec3, length: f32| {
        let (mid, tip) = (
            base + way * (length * 0.55),
            base + (way - back * 0.25) * length,
        );
        let path = [
            (base, 0.0125, 0.0125),
            (mid, 0.0125, 0.0125),
            (tip, 0.0, 0.0),
        ];
        along_path(
            art,
            layer::SKIN_BLOAT,
            skin::FINGER,
            &path.map(|p| p.0),
            back,
            |art| art.sweep(&path, 4, 0.0, back, false, SKIN),
        );
    };
    for (spread, length) in [(-1.5, 0.036), (-0.5, 0.042), (0.5, 0.04), (1.5, 0.032)] {
        let fan = across * (spread * 0.16);
        finger(
            knuckles + across * (spread * 0.017) - dir * 0.006,
            (dir + fan).normalize(),
            length,
        );
    }
    // The thumb is on the side towards the front.
    let front = if across.z < 0.0 { across } else { -across };
    finger(
        wrist + dir * 0.022 + front * 0.024,
        (dir * 0.6 + front * 0.7).normalize(),
        0.036,
    );
}

/// The leg on `side`: a thigh like a ham, a swollen shin, a splayed foot.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = BLOAT.legs.expect("the bloat has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    let upper = (knee - hip).normalize();
    let lower = (ankle - knee).normalize();
    art.part(part::thigh(side), |art| {
        let at = |f: f32, r: f32| (hip.lerp(knee, f), r);
        let path = [
            (hip - upper * 0.03, 0.0),
            (hip, 0.078),
            at(0.35, 0.084),
            at(0.75, 0.066),
            at(1.0, 0.054),
            (knee + upper * 0.03, 0.0),
        ];
        limb(art, &path, skin::THIGH, knee, hip, out);
    });
    art.part(part::shin(side), |art| {
        let at = |f: f32, r: f32| (knee.lerp(ankle, f), r);
        let path = [
            (knee - lower * 0.035, 0.0),
            (knee - lower * 0.01, 0.05),
            at(0.3, 0.062),
            at(0.7, 0.055),
            at(1.0, 0.046),
            (ankle + lower * 0.03, 0.0),
        ];
        limb(art, &path, skin::SHIN, ankle, knee, Vec3::NEG_Z);
        // The foot, turned out a little, flat on the floor.
        let heel = Vec3::new(ankle.x, 0.034, ankle.z + 0.035);
        let toes = Vec3::new(ankle.x + 0.02 * sx, 0.024, ankle.z - 0.12);
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_BLOAT,
                skin::FOOT,
                heel,
                toes,
                Vec3::Y,
                TAU,
                |art| {
                    let path = [
                        (heel + Vec3::new(0.0, 0.0, 0.016), 0.0, 0.0),
                        (heel, 0.036, 0.032),
                        (heel.lerp(toes, 0.45), 0.05, 0.028),
                        (heel.lerp(toes, 0.85), 0.055, 0.025),
                        (toes, 0.044, 0.018),
                        (toes + Vec3::new(0.0, -0.004, -0.014), 0.0, 0.0),
                    ];
                    art.sweep(&path, 6, 0.0, Vec3::Y, false, SKIN);
                },
            );
        });
    });
}

// ---------------------------------------------------------------------------
// The elite's marks.

/// What marks an elite bloat: the irons somebody put on it to keep it in. A
/// hoop riveted round the belly, coffin nails driven into its shoulders,
/// and a spiked band round its brow.
pub(super) fn bloat_elite_gear(art: &mut Art) {
    let (low, high) = (ring_at(0.4), ring_at(0.5));
    let hoop = |ring, proud| -> Vec<Vec3> {
        (0..TRUNK_COLUMNS)
            .map(|k| trunk_point(k, ring, proud))
            .collect()
    };
    let rings = [hoop(low, 0.013), hoop(high, 0.013), hoop(high, -0.004)];
    art.wrapped(
        layer::SKIN_BLOAT,
        skin::IRON,
        axis(0.4),
        axis(0.5),
        Vec3::NEG_Z,
        TAU,
        |art| shell(art, &rings, 0..TRUNK_COLUMNS, SKIN),
    );
    for (x, z, lean) in [
        (0.125, 0.045, 0.3),
        (0.1, -0.03, 0.12),
        (-0.13, 0.01, -0.25),
        (-0.09, 0.07, -0.1),
    ] {
        let base = Vec3::new(x, 0.735, z);
        spike(art, base, Vec3::new(lean, 1.0, 0.25).normalize(), 0.125);
    }
    art.part(part::HEAD, brow_irons);
}

/// The band round an elite's brow, spikes standing up out of it.
fn brow_irons(art: &mut Art) {
    let (lo, hi) = (Vec3::new(0.0, 0.888, -0.048), Vec3::new(0.0, 0.918, -0.046));
    let frame = Affine3A::from_scale_rotation_translation(
        Vec3::new(0.068, 0.03, 0.088),
        Quat::IDENTITY,
        lo,
    );
    art.wrapped(
        layer::SKIN_BLOAT,
        skin::IRON,
        lo,
        hi,
        Vec3::NEG_Z,
        TAU,
        |art| art.revolve(frame, &[(0.0, 1.0), (1.0, 0.95)], 10, 0.0, false, SKIN),
    );
    for a in [-1.9, -0.95, 0.0, 0.95, 1.9] {
        let out = Vec3::new(f32::sin(a), 0.0, -f32::cos(a));
        let base = hi + out * Vec3::new(0.062, 0.0, 0.08) - Vec3::Y * 0.008;
        spike(art, base, (Vec3::Y + out * 0.35).normalize(), 0.07);
    }
}

/// A rough iron spike at `base` along `dir`, `length` long.
fn spike(art: &mut Art, base: Vec3, dir: Vec3, length: f32) {
    let tip = base + dir * length;
    art.wrapped(
        layer::SKIN_BLOAT,
        skin::IRON,
        base,
        tip,
        Vec3::NEG_Z,
        TAU,
        |art| art.cone(base, tip, 0.011, 4, SKIN),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bloat_wears_its_painted_skin_and_counts_its_triangles() {
        let plain = build(Model::Bloat);
        let elite = build_elite(Model::Bloat).unwrap();
        for mesh in [&plain, &elite] {
            assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_BLOAT));
        }
        let p = plain.indices.len() / 3;
        assert!((900..=1600).contains(&p), "{p}");
    }

    #[test]
    fn the_bloat_is_mostly_belly() {
        let parts = build_parts(Model::Bloat, false).unwrap();
        let span = |mesh: &MeshData| {
            mesh.vertices.iter().map(|v| Vec3::from(v.position)).fold(
                (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
                |(lo, hi), p| (lo.min(p), hi.max(p)),
            )
        };
        let (lo, hi) = span(&parts[part::TORSO]);
        // Out in front of the face, and far wider than the head.
        assert!(lo.z < span(&parts[part::HEAD]).0.z - 0.05);
        assert!(hi.x - lo.x > 0.42);
        // And no wider than what the fight takes it to be.
        let radius = EnemyKind::Bloat.base().radius;
        assert!(hi.x < radius && -lo.z < radius);
    }
}
