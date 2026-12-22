//! The rat, and what marks its elites.
//!
//! A dungeon rat the size of a dog: a humped barrel of a body slung low
//! between folded legs, a long wedge of a head carried out in front with
//! its yellow teeth bared, round ears, and a bare tail lifted behind it.
//! It goes on the same joints as the rest, laid level: the waist is over
//! its hips and the body runs forward from there, its arms are its
//! forelegs and the tail goes with the body. It wears a patch of its
//! painted skin ([`crate::textures::rat`]) on every part.

use super::*;
use crate::textures::rat as skin;

/// The rat's skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_RAT, 1.0, 1.0, 1.0);
/// Where faces meet at less than this, fur is rounded off.
const ROUND: f32 = 80.0;

/// A rat on all fours, tail up.
pub(super) fn rat(art: &mut Art) {
    trunk(art);
    tail(art);
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        foreleg(art, side);
        hind_leg(art, side);
    }
}

/// The rat's joints, as modelled: standing on all fours.
pub(super) const RAT: Joints = Joints {
    neck: Vec3::new(0.0, 0.165, -0.14),
    waist: Vec3::new(0.0, 0.135, 0.1),
    arms: [
        [
            Vec3::new(0.052, 0.125, -0.095),
            Vec3::new(0.058, 0.08, -0.065),
            Vec3::new(0.06, 0.028, -0.095),
        ],
        [
            Vec3::new(-0.052, 0.125, -0.095),
            Vec3::new(-0.058, 0.08, -0.065),
            Vec3::new(-0.06, 0.028, -0.095),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.058, 0.135, 0.1),
            Vec3::new(0.082, 0.085, 0.045),
            Vec3::new(0.076, 0.03, 0.125),
        ],
        [
            Vec3::new(-0.058, 0.135, 0.1),
            Vec3::new(-0.082, 0.085, 0.045),
            Vec3::new(-0.076, 0.03, 0.125),
        ],
    ]),
};

/// A ring of the trunk or the head: how far along it is (z), the height of
/// its middle, half its width, and how far it stands above and below.
type Ring = (f32, f32, f32, f32, f32);

/// The trunk's rings, rump to neck.
const TRUNK: [Ring; 9] = [
    (0.176, 0.15, 0.032, 0.032, 0.03),
    (0.15, 0.147, 0.06, 0.056, 0.05),
    (0.11, 0.144, 0.078, 0.078, 0.062),
    // The hump of its back, over a hanging belly.
    (0.055, 0.142, 0.082, 0.092, 0.072),
    (-0.005, 0.141, 0.076, 0.087, 0.072),
    (-0.06, 0.141, 0.066, 0.073, 0.063),
    (-0.105, 0.147, 0.055, 0.056, 0.05),
    (-0.145, 0.156, 0.042, 0.041, 0.038),
    (-0.18, 0.161, 0.03, 0.03, 0.028),
];

/// The head's rings, nape to nose.
const HEAD: [Ring; 7] = [
    (-0.15, 0.166, 0.037, 0.037, 0.03),
    (-0.176, 0.169, 0.045, 0.043, 0.034),
    // The brow, the eyes just ahead of it, the cheeks below.
    (-0.206, 0.167, 0.043, 0.041, 0.031),
    (-0.234, 0.161, 0.034, 0.032, 0.026),
    (-0.266, 0.151, 0.024, 0.022, 0.017),
    (-0.292, 0.146, 0.0165, 0.015, 0.012),
    (-0.306, 0.144, 0.01, 0.01, 0.008),
];

/// A surface through `rings`, closed to a point at each end, wearing `rect`
/// wrapped round it with its middle along the back.
fn barrel_of(art: &mut Art, rings: &[Ring], columns: usize, rect: Rect) {
    let round = |&(z, y, half, up, down): &Ring| -> Vec<Vec3> {
        (0..columns)
            .map(|k| {
                let a = TAU * k as f32 / columns as f32;
                let c = a.cos();
                let height = if c >= 0.0 { up * c } else { down * c };
                Vec3::new(-half * a.sin(), y + height, z)
            })
            .collect()
    };
    let (first, last) = (rings[0], rings[rings.len() - 1]);
    let start = Vec3::new(0.0, first.1, first.0 + 0.35 * first.2);
    let end = Vec3::new(0.0, last.1, last.0 - 0.5 * last.2);
    let mut all = vec![vec![start; columns]];
    all.extend(rings.iter().map(round));
    all.push(vec![end; columns]);
    art.smooth(ROUND, |art| {
        art.wrapped(layer::SKIN_RAT, rect, start, end, Vec3::Y, TAU, |art| {
            shell(art, &all, 0..columns, SKIN);
        });
    });
}

/// The body: rump, humped back, hanging belly, shoulders and neck.
fn trunk(art: &mut Art) {
    barrel_of(art, &TRUNK, 12, skin::BODY);
}

/// The bare tail, dipping out of the rump and lifted behind, so that it
/// stays clear of the floor when the rat rears.
fn tail(art: &mut Art) {
    let path = [
        (Vec3::new(0.0, 0.158, 0.165), 0.017, 0.017),
        (Vec3::new(0.0, 0.15, 0.215), 0.0135, 0.0135),
        (Vec3::new(0.012, 0.145, 0.265), 0.0115, 0.0115),
        (Vec3::new(0.026, 0.158, 0.312), 0.0098, 0.0098),
        (Vec3::new(0.028, 0.186, 0.352), 0.008, 0.008),
        (Vec3::new(0.014, 0.216, 0.386), 0.0062, 0.0062),
        (Vec3::new(-0.008, 0.24, 0.415), 0.0045, 0.0045),
        (Vec3::new(-0.026, 0.25, 0.445), 0.0, 0.0),
    ];
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    art.smooth(ROUND, |art| {
        along_path(art, layer::SKIN_RAT, skin::TAIL, &line, Vec3::Y, |art| {
            art.sweep(&path, 6, 0.0, Vec3::X, true, SKIN);
        });
    });
}

/// The head: a long wedge from the nape to a pink nose, round ears set
/// high, dark beads of eyes standing out, and the lower jaw dropped open
/// under long yellow teeth.
fn head(art: &mut Art) {
    barrel_of(art, &HEAD, 12, skin::HEAD);
    // The lower jaw.
    let jaw = [
        (Vec3::new(0.0, 0.146, -0.196), 0.026, 0.012),
        (Vec3::new(0.0, 0.131, -0.236), 0.018, 0.009),
        (Vec3::new(0.0, 0.12, -0.272), 0.009, 0.006),
        (Vec3::new(0.0, 0.119, -0.281), 0.0, 0.0),
    ];
    let line: Vec<Vec3> = jaw.iter().map(|p| p.0).collect();
    art.smooth(ROUND, |art| {
        along_path(art, layer::SKIN_RAT, skin::JAW, &line, Vec3::Y, |art| {
            art.sweep(&jaw, 6, 0.0, Vec3::Y, true, SKIN);
        });
    });
    // Two long teeth above, two below.
    art.mirrored(|art| {
        let upper = Vec3::new(0.0052, 0.139, -0.297);
        tooth(art, upper, upper + Vec3::new(-0.001, -0.027, 0.004), 0.0052);
        let lower = Vec3::new(0.0042, 0.12, -0.272);
        tooth(art, lower, lower + Vec3::new(-0.001, 0.017, -0.006), 0.0042);
    });
    art.mirrored(|art| {
        // An ear, cupped forward and out.
        let ear = [
            (Vec3::new(0.028, 0.193, -0.172), 0.008, 0.0045),
            (Vec3::new(0.039, 0.207, -0.168), 0.0165, 0.004),
            (Vec3::new(0.049, 0.22, -0.162), 0.0165, 0.003),
            (Vec3::new(0.057, 0.23, -0.157), 0.0085, 0.002),
            (Vec3::new(0.06, 0.234, -0.155), 0.0, 0.0),
        ];
        let line: Vec<Vec3> = ear.iter().map(|p| p.0).collect();
        art.smooth(ROUND, |art| {
            along_path(art, layer::SKIN_RAT, skin::EAR, &line, Vec3::NEG_Z, |art| {
                art.sweep(&ear, 8, 0.0, Vec3::Z, true, SKIN);
            });
        });
        // An eye, a bead standing out of the side of the head.
        let eye = Vec3::new(0.0335, 0.177, -0.222);
        let up = Vec3::Y * 0.008;
        along_path(
            art,
            layer::SKIN_RAT,
            skin::EYE,
            &[eye - up, eye + up],
            Vec3::new(1.0, 0.0, -0.4),
            |art| {
                art.smooth(ROUND, |art| {
                    art.ball(eye, Vec3::new(0.0065, 0.0075, 0.0085), 6, 4, SKIN);
                });
            },
        );
    });
}

/// A tooth from its root to its edge.
fn tooth(art: &mut Art, base: Vec3, tip: Vec3, r: f32) {
    along_path(
        art,
        layer::SKIN_RAT,
        skin::TOOTH,
        &[base, tip],
        Vec3::NEG_Z,
        |art| {
            art.limb(base, tip, r, 0.55 * r, 4, SKIN);
        },
    );
}

/// A length of leg through `path` of (point, thickness), wearing `rect`
/// wrapped round it, its outside in the middle.
fn limb(art: &mut Art, path: &[(Vec3, f32)], sides: usize, rect: Rect, out: Vec3) {
    let rings: Vec<(Vec3, f32, f32)> = path.iter().map(|&(p, r)| (p, r, r)).collect();
    let (top, foot) = (path[0].0, path[path.len() - 1].0);
    art.smooth(ROUND, |art| {
        art.wrapped(layer::SKIN_RAT, rect, foot, top, out, TAU, |art| {
            art.sweep(&rings, sides, PI / sides as f32, Vec3::X, true, SKIN);
        });
    });
}

/// The foreleg on `side`: a slight upper arm half lost in the shoulder's
/// fur, a thin forearm and a small bare paw.
fn foreleg(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = RAT.arms[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    let upper = (elbow - shoulder).normalize();
    let lower = (wrist - elbow).normalize();
    art.part(part::arm(side), |art| {
        let path = [
            (shoulder - upper * 0.036, 0.0),
            (shoulder - upper * 0.022, 0.024),
            (shoulder, 0.032),
            (shoulder.lerp(elbow, 0.5), 0.026),
            (elbow, 0.018),
            (elbow + upper * 0.014, 0.0),
        ];
        limb(art, &path, 6, skin::THIGH, out);
    });
    art.part(part::forearm(side), |art| {
        let path = [
            (elbow - lower * 0.018, 0.0),
            (elbow - lower * 0.006, 0.014),
            (elbow.lerp(wrist, 0.35), 0.0145),
            (elbow.lerp(wrist, 0.8), 0.0095),
            (wrist, 0.0095),
            (wrist + lower * 0.012, 0.0),
        ];
        limb(art, &path, 6, skin::SHIN, out);
        paw(art, wrist + Vec3::new(0.0, 0.0, 0.004), 0.034, 0.0115);
    });
}

/// The hind leg on `side`: a heavy haunch, a shin folded back under it and
/// a long bare foot flat on the floor.
fn hind_leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = RAT.legs.expect("the rat has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = Vec3::new(sx, 0.0, 0.0);
    let upper = (knee - hip).normalize();
    let lower = (ankle - knee).normalize();
    art.part(part::thigh(side), |art| {
        let path = [
            (hip - upper * 0.05, 0.0),
            (hip - upper * 0.03, 0.032),
            (hip, 0.046),
            (hip.lerp(knee, 0.45), 0.043),
            (hip.lerp(knee, 0.85), 0.027),
            (knee + upper * 0.008, 0.019),
            (knee + upper * 0.022, 0.0),
        ];
        limb(art, &path, 7, skin::THIGH, out);
    });
    art.part(part::shin(side), |art| {
        let path = [
            (knee - lower * 0.02, 0.0),
            (knee - lower * 0.006, 0.018),
            (knee.lerp(ankle, 0.3), 0.021),
            (knee.lerp(ankle, 0.75), 0.0125),
            (ankle, 0.0115),
            (ankle + lower * 0.012, 0.0),
        ];
        limb(art, &path, 6, skin::SHIN, out);
        paw(art, ankle + Vec3::new(0.0, 0.0, 0.004), 0.072, 0.0135);
    });
}

/// A bare paw flat on the floor under the joint `at`, `length` long and
/// `half` wide, with four clawed toes.
fn paw(art: &mut Art, at: Vec3, length: f32, half: f32) {
    let heel = Vec3::new(at.x, 0.011, at.z + 0.006);
    let ball = heel - Vec3::Z * length + Vec3::NEG_Y * 0.002;
    art.wrapped(
        layer::SKIN_RAT,
        skin::PAW,
        heel,
        ball,
        Vec3::Y,
        TAU,
        |art| {
            art.smooth(ROUND, |art| {
                let path = [
                    (Vec3::new(at.x, at.y, at.z), 0.55 * half, 0.6 * half),
                    (heel + Vec3::new(0.0, 0.002, 0.0), 0.7 * half, 0.0095),
                    (heel.lerp(ball, 0.6), half, 0.0085),
                    (ball, half, 0.006),
                ];
                art.sweep(&path, 6, 0.0, Vec3::new(0.0, 1.0, -0.3), true, SKIN);
            });
        },
    );
    for spread in [-1.5f32, -0.5, 0.5, 1.5] {
        let base = ball + Vec3::new(spread * half * 0.52, 0.0, 0.004);
        let mid = base + Vec3::new(spread * 0.0022, 0.002, -0.014);
        let tip = mid + Vec3::new(spread * 0.0012, -0.0085, -0.013);
        let path = [
            (base, 0.0042, 0.0042),
            (mid, 0.0036, 0.0036),
            (tip, 0.0, 0.0),
        ];
        along_path(
            art,
            layer::SKIN_RAT,
            skin::TOE,
            &[base, mid, tip],
            Vec3::Y,
            |art| {
                art.sweep(&path, 3, 0.0, Vec3::Y, true, SKIN);
            },
        );
    }
}

/// What marks an elite rat: a rusted iron collar with long spikes standing
/// up over its head, and a row of the same down its back.
pub(super) fn rat_elite_gear(art: &mut Art) {
    for (z, y, length) in [
        (-0.05, 0.208, 0.05),
        (0.0, 0.222, 0.056),
        (0.05, 0.228, 0.05),
    ] {
        let base = Vec3::new(0.0, y, z);
        spike(art, base, base + Vec3::new(0.0, length, 0.022), 0.012);
    }
    art.part(part::HEAD, |art| {
        // Round the neck behind the ears, tipped as the neck is.
        let (a, b) = (Vec3::new(0.0, 0.157, -0.128), Vec3::new(0.0, 0.164, -0.154));
        let frame = along(a, b, 1.0, 1.0);
        art.wrapped(layer::SKIN_RAT, skin::IRON, a, b, Vec3::Y, TAU, |art| {
            art.revolve(
                frame,
                &[(0.0, 0.056), (1.0, 0.05)],
                10,
                PI / 10.0,
                false,
                SKIN,
            );
        });
        let middle = a.lerp(b, 0.5);
        for turn in [-1.5f32, -0.75, 0.0, 0.75, 1.5] {
            let way = Vec3::new(turn.sin(), turn.cos(), 0.0);
            let base = middle + way * 0.048;
            let tip = middle + way * (0.115 + 0.018 * turn.cos()) + Vec3::Z * 0.012;
            spike(art, base, tip, 0.0115);
        }
    });
}

/// An iron spike from `base` to its point at `tip`.
fn spike(art: &mut Art, base: Vec3, tip: Vec3, r: f32) {
    along_path(
        art,
        layer::SKIN_RAT,
        skin::SPIKE,
        &[base, tip],
        Vec3::X,
        |art| art.cone(base, tip, r, 4, SKIN),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
        mesh.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        )
    }

    #[test]
    fn the_rat_wears_its_painted_skin_and_counts_its_triangles() {
        let plain = build(Model::Rat);
        let elite = build_elite(Model::Rat).unwrap();
        for mesh in [&plain, &elite] {
            assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_RAT));
        }
        let triangles = plain.indices.len() / 3;
        assert!((800..=1600).contains(&triangles), "{triangles}");
    }

    #[test]
    fn the_rat_is_low_and_long_nose_first_with_its_tail_behind() {
        let mesh = build(Model::Rat);
        let (lo, hi) = bounds(&mesh);
        // Knee-high to a skeleton, far longer than it is tall or wide, and
        // standing on the floor.
        assert!(hi.y < 0.3 && lo.y < 0.005, "{lo} {hi}");
        assert!(hi.z - lo.z > 2.5 * hi.y, "{lo} {hi}");
        assert!(hi.x - lo.x < 0.3, "{lo} {hi}");
        let parts = build_parts(Model::Rat, false).unwrap();
        let (_, head) = bounds(&parts[part::HEAD]);
        let (trunk, _) = bounds(&parts[part::TORSO]);
        assert!(head.z < RAT.waist.z - 0.15, "its head is not in front");
        assert!(lo.z < trunk.z - 0.1, "its nose is not ahead of its body");
        // The four feet are at the corners of the body.
        let foot = |i: usize| bounds(&parts[i]).0;
        for side in [part::RIGHT, part::LEFT] {
            assert!(foot(part::forearm(side)).y < 0.005);
            assert!(foot(part::shin(side)).y < 0.005);
            assert!(foot(part::forearm(side)).z < foot(part::shin(side)).z - 0.05);
        }
    }

    #[test]
    fn its_tail_stays_out_of_the_floor_when_it_rears() {
        use crate::{anim, bestiary::EnemyKind};
        let parts = build_parts(Model::Rat, false).unwrap();
        for name in ["stand", "walk", "run", "windup", "strike", "stagger"] {
            let pose = anim::named(EnemyKind::Rat, name).unwrap();
            let at = anim::part_transforms(&RAT, &pose)[part::TORSO];
            for v in &parts[part::TORSO].vertices {
                let p = at.transform_point3(v.position.into());
                assert!(p.y > -0.005, "{name}: {p}");
            }
        }
    }
}
