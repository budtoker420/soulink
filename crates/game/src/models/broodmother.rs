//! The broodmother: the Caves' sub-boss, and the mother of every rat in
//! them.
//!
//! No bigger copy of the rat, but what one comes to that never stops
//! growing: a hump of shoulder over a sagging back, a belly that all but
//! drags, hung with dugs, legs like a sow's, a heavy underslung head with
//! yellow incisors as long as knives, one ear torn to a stump, the butt of
//! somebody's spear still in her, and three of her last litter clinging to
//! her back. She goes on the same joints as the rest, laid level as the
//! rat is ([`super::rat`]): her arms are her forelegs and her tail goes
//! with her body. She wears her own skin
//! ([`crate::textures::broodmother`]) on every part.

use super::*;
use crate::textures::broodmother as skin;

/// Her skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_BROODMOTHER, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_BROODMOTHER;
/// Where faces meet at less than this, hide is rounded off.
const ROUND: f32 = 80.0;

/// The broodmother on all fours, her tail swept round behind her.
pub(super) fn broodmother(art: &mut Art) {
    trunk(art);
    dugs(art);
    mane(art);
    spear(art);
    tail(art);
    for (at, nose, tail) in LITTER {
        pup(art, at, nose, tail);
    }
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        foreleg(art, side);
        hind_leg(art, side);
    }
}

/// Her joints, as modelled: standing on all fours.
pub(super) const BROODMOTHER: Joints = Joints {
    neck: Vec3::new(0.0, 0.555, -0.3),
    waist: Vec3::new(0.0, 0.44, 0.24),
    arms: [
        [
            Vec3::new(0.19, 0.42, -0.2),
            Vec3::new(0.245, 0.255, -0.13),
            Vec3::new(0.25, 0.08, -0.2),
        ],
        [
            Vec3::new(-0.19, 0.42, -0.2),
            Vec3::new(-0.245, 0.255, -0.13),
            Vec3::new(-0.25, 0.08, -0.2),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.2, 0.42, 0.26),
            Vec3::new(0.28, 0.27, 0.11),
            Vec3::new(0.265, 0.085, 0.31),
        ],
        [
            Vec3::new(-0.2, 0.42, 0.26),
            Vec3::new(-0.28, 0.27, 0.11),
            Vec3::new(-0.265, 0.085, 0.31),
        ],
    ]),
};

/// A ring of the trunk or the head: how far along it is (z), the height of
/// its middle, half its width, and how far it stands above and below.
type Ring = (f32, f32, f32, f32, f32);

/// The trunk's rings, rump to neck.
const TRUNK: [Ring; 10] = [
    (0.45, 0.49, 0.1, 0.1, 0.11),
    (0.4, 0.49, 0.2, 0.19, 0.2),
    (0.31, 0.485, 0.28, 0.265, 0.29),
    // The back sags over the widest of the belly.
    (0.19, 0.485, 0.325, 0.29, 0.355),
    (0.05, 0.495, 0.34, 0.285, 0.375),
    (-0.08, 0.51, 0.31, 0.31, 0.34),
    // The hump of the shoulders, the highest thing on her.
    (-0.18, 0.535, 0.265, 0.335, 0.28),
    (-0.27, 0.55, 0.215, 0.285, 0.21),
    (-0.35, 0.55, 0.165, 0.19, 0.155),
    (-0.41, 0.545, 0.12, 0.12, 0.11),
];

/// The head's rings, nape to nose.
const HEAD: [Ring; 8] = [
    (-0.33, 0.555, 0.12, 0.13, 0.1),
    (-0.395, 0.55, 0.152, 0.145, 0.105),
    // The brow, the eyes just ahead of it, then the long bulge of the
    // muzzle over the roots of her teeth.
    (-0.46, 0.535, 0.15, 0.13, 0.095),
    (-0.52, 0.505, 0.122, 0.1, 0.075),
    (-0.585, 0.475, 0.096, 0.082, 0.055),
    (-0.645, 0.455, 0.08, 0.07, 0.04),
    (-0.69, 0.445, 0.056, 0.048, 0.03),
    (-0.715, 0.44, 0.03, 0.026, 0.018),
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
    let start = Vec3::new(0.0, first.1, first.0 + 0.3 * first.2);
    let end = Vec3::new(0.0, last.1, last.0 - 0.4 * last.2);
    let mut all = vec![vec![start; columns]];
    all.extend(rings.iter().map(round));
    all.push(vec![end; columns]);
    art.smooth(ROUND, |art| {
        art.wrapped(L, rect, start, end, Vec3::Y, TAU, |art| {
            shell(art, &all, 0..columns, SKIN);
        });
    });
}

/// The body: rump, sagging back, dragging belly, humped shoulders, neck.
fn trunk(art: &mut Art) {
    barrel_of(art, &TRUNK, 14, skin::BODY);
}

/// Two rows of dugs slung along the edges of her belly, where they show
/// from the side as she stands.
fn dugs(art: &mut Art) {
    for (x, y, z, r) in [
        (0.235, 0.225, -0.05, 0.05),
        (0.255, 0.205, 0.05, 0.056),
        (0.24, 0.205, 0.15, 0.052),
    ] {
        art.mirrored(|art| {
            let base = Vec3::new(x, y, z);
            let path = [
                (base + Vec3::new(-0.012, 0.03, 0.0), r, r),
                (base + Vec3::new(0.01, -0.012, 0.0), 0.82 * r, 0.82 * r),
                (base + Vec3::new(0.022, -0.06, 0.0), 0.0, 0.0),
            ];
            let line = path.map(|p| p.0);
            art.smooth(ROUND, |art| {
                along_path(art, L, skin::DUG, &line, Vec3::X, |art| {
                    art.sweep(&path, 5, 0.0, Vec3::Z, false, SKIN);
                });
            });
        });
    }
}

/// What is left of her coat standing up in greasy spikes along the hump.
fn mane(art: &mut Art) {
    for (i, (x, y, z, length)) in [
        (0.02, 0.665, -0.36, 0.12),
        (-0.045, 0.74, -0.31, 0.144),
        (0.05, 0.775, -0.275, 0.16),
        (-0.015, 0.82, -0.235, 0.168),
        (0.045, 0.835, -0.185, 0.152),
        (-0.05, 0.825, -0.14, 0.16),
        (0.01, 0.815, -0.085, 0.136),
        (-0.03, 0.79, -0.02, 0.112),
    ]
    .into_iter()
    .enumerate()
    {
        let base = Vec3::new(x, y, z);
        let lean = if i % 2 == 0 { 0.25 } else { -0.2 };
        let way = Vec3::new(lean + 1.5 * x, 0.75, 0.75).normalize();
        along_path(
            art,
            L,
            skin::BRISTLE,
            &[base, base + way * length],
            Vec3::X,
            |art| art.cone(base, base + way * length, 0.034, 3, SKIN),
        );
    }
}

/// The butt end of a spear that did not kill her, snapped off short in her
/// left haunch.
fn spear(art: &mut Art) {
    let base = Vec3::new(-0.2, 0.62, 0.2);
    let tip = base + Vec3::new(-0.16, 0.2, 0.07);
    along_path(art, L, skin::HAFT, &[base, tip], Vec3::Y, |art| {
        art.limb(base, tip, 0.015, 0.013, 5, SKIN);
        // The splintered end.
        art.cone(tip, tip + Vec3::new(-0.018, 0.034, 0.012), 0.009, 3, SKIN);
    });
}

/// The bare tail, as thick as a man's arm at the root, carried low behind
/// and swept round to her right with its end lifted, so that it stays clear
/// of the floor when she rears.
fn tail(art: &mut Art) {
    let path = [
        (Vec3::new(0.0, 0.53, 0.4), 0.075, 0.07),
        (Vec3::new(0.005, 0.475, 0.5), 0.058, 0.056),
        (Vec3::new(0.035, 0.445, 0.59), 0.048, 0.048),
        (Vec3::new(0.105, 0.45, 0.665), 0.041, 0.041),
        (Vec3::new(0.195, 0.49, 0.695), 0.034, 0.034),
        (Vec3::new(0.28, 0.55, 0.675), 0.026, 0.026),
        (Vec3::new(0.335, 0.62, 0.62), 0.018, 0.018),
        (Vec3::new(0.35, 0.69, 0.555), 0.011, 0.011),
        (Vec3::new(0.335, 0.745, 0.51), 0.0, 0.0),
    ];
    let line = path.map(|p| p.0);
    art.smooth(ROUND, |art| {
        along_path(art, L, skin::TAIL, &line, Vec3::Y, |art| {
            art.sweep(&path, 6, 0.0, Vec3::Y, false, SKIN);
        });
    });
}

/// Where three of her young cling to her: the middle of each, the way its
/// nose points, and the way its tail trails.
const LITTER: [(Vec3, Vec3, Vec3); 3] = [
    // Up on the hump, looking out over her head.
    (
        Vec3::new(0.075, 0.875, -0.17),
        Vec3::new(0.25, 0.1, -1.0),
        Vec3::new(0.35, -0.25, 1.0),
    ),
    // Climbing her left flank.
    (
        Vec3::new(-0.27, 0.72, 0.0),
        Vec3::new(0.5, 0.75, -0.55),
        Vec3::new(-0.45, -0.85, 0.35),
    ),
    // On her rump, turned to look behind.
    (
        Vec3::new(0.15, 0.755, 0.25),
        Vec3::new(0.9, 0.05, 0.35),
        Vec3::new(-0.8, 0.05, -0.65),
    ),
];

/// One of her young, half furred, flat on its belly about `at`: a blob of a
/// body running to a point at its nose, two ears and a string of a tail.
fn pup(art: &mut Art, at: Vec3, nose: Vec3, tail: Vec3) {
    let (nose, tail) = (nose.normalize(), tail.normalize());
    let side = nose.cross(Vec3::Y).normalize();
    let up = side.cross(nose);
    let path = [
        (at - nose * 0.062, 0.0, 0.0),
        (at - nose * 0.04, 0.032, 0.028),
        (at, 0.037, 0.034),
        (at + nose * 0.042 + up * 0.004, 0.025, 0.024),
        (at + nose * 0.066 + up * 0.008, 0.021, 0.019),
        (at + nose * 0.102, 0.0, 0.0),
    ];
    let line = path.map(|p| p.0);
    art.smooth(ROUND, |art| {
        along_path(art, L, skin::PUP, &line, up, |art| {
            art.sweep(&path, 5, 0.0, up, false, SKIN);
        });
    });
    for sign in [-1.0, 1.0] {
        let base = at + nose * 0.052 + up * 0.02 + side * (0.013 * sign);
        let tip = base + up * 0.022 + side * (0.014 * sign);
        along_path(art, L, skin::PUP_EAR, &[base, tip], nose, |art| {
            art.cone(base, tip, 0.0105, 3, SKIN);
        });
    }
    let root = at - nose * 0.05;
    let bent = root + tail * 0.06 - up * 0.008;
    let end = bent + (tail + side * 0.7).normalize() * 0.06;
    let path = [(root, 0.008, 0.008), (bent, 0.006, 0.006), (end, 0.0, 0.0)];
    along_path(art, L, skin::TAIL, &[root, bent, end], up, |art| {
        art.sweep(&path, 3, 0.0, up, false, SKIN);
    });
}

/// The head: a heavy wedge slung low off the hump, a slab of a lower jaw
/// hanging open under four great yellow incisors, little eyes sunk under
/// the brow, one round ragged ear and the stump of the other.
fn head(art: &mut Art) {
    barrel_of(art, &HEAD, 12, skin::HEAD);
    // The lower jaw, as broad as the skull at its hinge.
    let jaw = [
        (Vec3::new(0.0, 0.475, -0.4), 0.125, 0.05),
        (Vec3::new(0.0, 0.415, -0.47), 0.108, 0.046),
        (Vec3::new(0.0, 0.365, -0.55), 0.078, 0.034),
        (Vec3::new(0.0, 0.335, -0.615), 0.05, 0.025),
        (Vec3::new(0.0, 0.332, -0.64), 0.0, 0.0),
    ];
    let line = jaw.map(|p| p.0);
    art.smooth(ROUND, |art| {
        along_path(art, L, skin::JAW, &line, Vec3::Y, |art| {
            art.sweep(&jaw, 8, 0.0, Vec3::Y, false, SKIN);
        });
    });
    // Two incisors above, curving back over the lip, and two below.
    art.mirrored(|art| {
        let upper = Vec3::new(0.0195, 0.43, -0.69);
        incisor(
            art,
            [
                upper,
                upper + Vec3::new(0.0, -0.055, -0.012),
                upper + Vec3::new(-0.003, -0.115, 0.012),
            ],
            0.019,
        );
        let lower = Vec3::new(0.016, 0.335, -0.61);
        incisor(
            art,
            [
                lower,
                lower + Vec3::new(0.0, 0.035, -0.016),
                lower + Vec3::new(-0.002, 0.075, -0.012),
            ],
            0.015,
        );
        // A bead of an eye, standing out of the side of the head.
        let eye = Vec3::new(0.113, 0.565, -0.5);
        let up = Vec3::Y * 0.018;
        along_path(
            art,
            L,
            skin::EYE,
            &[eye - up, eye + up],
            Vec3::new(1.0, 0.0, -0.6),
            |art| {
                art.smooth(ROUND, |art| {
                    art.ball(eye, Vec3::new(0.016, 0.017, 0.02), 6, 4, SKIN);
                });
            },
        );
    });
    // The whole ear on her right, cupped forward and out, a bite gone from
    // its rim; on her left, what a fight left of the other.
    ear(
        art,
        &[
            (Vec3::new(0.09, 0.635, -0.385), 0.028, 0.016),
            (Vec3::new(0.125, 0.685, -0.375), 0.058, 0.013),
            (Vec3::new(0.16, 0.735, -0.36), 0.062, 0.01),
            (Vec3::new(0.185, 0.77, -0.348), 0.036, 0.007),
            (Vec3::new(0.196, 0.785, -0.342), 0.0, 0.0),
        ],
    );
    ear(
        art,
        &[
            (Vec3::new(-0.09, 0.635, -0.385), 0.028, 0.016),
            (Vec3::new(-0.122, 0.68, -0.375), 0.046, 0.013),
            (Vec3::new(-0.127, 0.705, -0.385), 0.013, 0.01),
            (Vec3::new(-0.14, 0.725, -0.37), 0.0, 0.0),
        ],
    );
}

/// An ear through `path`, its hollow facing forward.
fn ear(art: &mut Art, path: &[(Vec3, f32, f32)]) {
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    art.smooth(ROUND, |art| {
        along_path(art, L, skin::EAR, &line, Vec3::NEG_Z, |art| {
            art.sweep(path, 6, 0.0, Vec3::Z, false, SKIN);
        });
    });
}

/// An incisor bent through `line`, from the gum to a chisel's edge as wide
/// as the tooth.
fn incisor(art: &mut Art, line: [Vec3; 3], half: f32) {
    along_path(art, L, skin::TOOTH, &line, Vec3::NEG_Z, |art| {
        let path = [
            (line[0], half, 0.8 * half),
            (line[1], half, 0.7 * half),
            (line[2], 0.85 * half, 0.12 * half),
        ];
        art.sweep(&path, 4, PI / 4.0, Vec3::Z, true, SKIN);
    });
}

/// A length of leg through `path` of (point, thickness), wearing `rect`
/// wrapped round it, its outside in the middle.
fn limb(art: &mut Art, path: &[(Vec3, f32)], sides: usize, rect: Rect, out: Vec3) {
    let rings: Vec<(Vec3, f32, f32)> = path.iter().map(|&(p, r)| (p, r, r)).collect();
    let (top, foot) = (path[0].0, path[path.len() - 1].0);
    art.smooth(ROUND, |art| {
        art.wrapped(L, rect, foot, top, out, TAU, |art| {
            art.sweep(&rings, sides, PI / sides as f32, Vec3::X, false, SKIN);
        });
    });
}

/// The foreleg on `side`: a slab of shoulder, a forearm as thick as a
/// man's, and a broad splayed paw.
fn foreleg(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = BROODMOTHER.arms[side];
    let out = Vec3::new(if side == part::RIGHT { 1.0 } else { -1.0 }, 0.0, 0.0);
    let upper = (elbow - shoulder).normalize();
    let lower = (wrist - elbow).normalize();
    art.part(part::arm(side), |art| {
        let path = [
            (shoulder - upper * 0.115, 0.0),
            (shoulder - upper * 0.07, 0.085),
            (shoulder, 0.115),
            (shoulder.lerp(elbow, 0.55), 0.095),
            (elbow, 0.066),
            (elbow + upper * 0.05, 0.0),
        ];
        limb(art, &path, 8, skin::THIGH, out);
    });
    art.part(part::forearm(side), |art| {
        let path = [
            (elbow - lower * 0.06, 0.0),
            (elbow - lower * 0.02, 0.056),
            (elbow.lerp(wrist, 0.35), 0.06),
            (elbow.lerp(wrist, 0.8), 0.04),
            (wrist, 0.041),
            (wrist + lower * 0.045, 0.0),
        ];
        limb(art, &path, 7, skin::SHIN, out);
        paw(art, wrist, 0.115, 0.055);
    });
}

/// The hind leg on `side`: a ham, a shin folded back under it and a long
/// bare foot flat on the floor.
fn hind_leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = BROODMOTHER.legs.expect("the broodmother has legs")[side];
    let out = Vec3::new(if side == part::RIGHT { 1.0 } else { -1.0 }, 0.0, 0.0);
    let upper = (knee - hip).normalize();
    let lower = (ankle - knee).normalize();
    art.part(part::thigh(side), |art| {
        let path = [
            (hip - upper * 0.15, 0.0),
            (hip - upper * 0.09, 0.11),
            (hip, 0.155),
            (hip.lerp(knee, 0.5), 0.14),
            (hip.lerp(knee, 0.92), 0.085),
            (knee + upper * 0.055, 0.0),
        ];
        limb(art, &path, 8, skin::THIGH, out);
    });
    art.part(part::shin(side), |art| {
        let path = [
            (knee - lower * 0.06, 0.0),
            (knee - lower * 0.02, 0.06),
            (knee.lerp(ankle, 0.35), 0.068),
            (knee.lerp(ankle, 0.8), 0.044),
            (ankle, 0.042),
            (ankle + lower * 0.045, 0.0),
        ];
        limb(art, &path, 7, skin::SHIN, out);
        paw(art, ankle, 0.2, 0.058);
    });
}

/// A bare paw flat on the floor under the joint `at`, `length` long and
/// `half` wide, with four clawed toes.
fn paw(art: &mut Art, at: Vec3, length: f32, half: f32) {
    let heel = Vec3::new(at.x, 0.034, at.z + 0.024);
    let ball = heel + Vec3::new(0.0, -0.008, -length);
    art.wrapped(L, skin::PAW, heel, ball, Vec3::Y, TAU, |art| {
        art.smooth(ROUND, |art| {
            let path = [
                (Vec3::new(at.x, at.y, at.z), 0.55 * half, 0.6 * half),
                (heel + Vec3::Y * 0.004, 0.7 * half, 0.034),
                (heel.lerp(ball, 0.6), half, 0.029),
                (ball, 0.95 * half, 0.022),
            ];
            art.sweep(&path, 6, 0.0, Vec3::new(0.0, 1.0, -0.3), true, SKIN);
        });
    });
    for spread in [-1.5f32, -0.5, 0.5, 1.5] {
        let base = ball + Vec3::new(spread * half * 0.55, 0.002, 0.012);
        let mid = base + Vec3::new(spread * 0.012, 0.008, -0.048);
        let tip = mid + Vec3::new(spread * 0.005, -0.03, -0.045);
        let path = [(base, 0.017, 0.017), (mid, 0.015, 0.015), (tip, 0.0, 0.0)];
        along_path(art, L, skin::TOE, &[base, mid, tip], Vec3::Y, |art| {
            art.sweep(&path, 3, 0.0, Vec3::Y, false, SKIN);
        });
    }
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
    fn she_wears_her_painted_skin_and_counts_her_triangles() {
        let mesh = build(Model::Broodmother);
        assert!(mesh.vertices.iter().all(|v| v.layer == L));
        let triangles = mesh.indices.len() / 3;
        assert!((1200..=2000).contains(&triangles), "{triangles}");
    }

    #[test]
    fn she_is_no_mere_rat() {
        let (lo, hi) = bounds(&build(Model::Broodmother));
        let (rat_lo, rat_hi) = bounds(&build(Model::Rat));
        let (size, rat) = (hi - lo, rat_hi - rat_lo);
        // Over three times the height, and a different shape: far heavier
        // for her length.
        assert!(size.y > 3.0 * rat.y, "{size} {rat}");
        assert!(size.y / size.z > 1.3 * rat.y / rat.z, "{size} {rat}");
        assert!(size.x / size.z > 1.3 * rat.x / rat.z, "{size} {rat}");
        // On four feet at the corners of her body, her belly just clear of
        // the floor between them.
        let parts = build_parts(Model::Broodmother, false).unwrap();
        for side in [part::RIGHT, part::LEFT] {
            let fore = bounds(&parts[part::forearm(side)]).0;
            let hind = bounds(&parts[part::shin(side)]).0;
            assert!(fore.y < 0.01 && hind.y < 0.01, "{fore} {hind}");
            assert!(fore.z < hind.z - 0.2, "{fore} {hind}");
        }
        let belly = bounds(&parts[part::TORSO]).0.y;
        assert!((0.08..0.2).contains(&belly), "{belly}");
    }

    #[test]
    fn she_stays_out_of_the_floor() {
        use crate::{anim, bestiary::EnemyKind};
        let parts = build_parts(Model::Broodmother, false).unwrap();
        for name in [
            "stand",
            "walk",
            "stride",
            "run",
            "windup",
            "strike",
            "through",
            "gather",
            "brace",
            "charge",
            "stagger",
            "summons-up",
            "summons",
        ] {
            let pose = anim::named(EnemyKind::Broodmother, name).unwrap();
            let at = anim::part_transforms(&BROODMOTHER, &pose);
            for (i, (mesh, at)) in parts.iter().zip(at).enumerate() {
                for v in &mesh.vertices {
                    let p = at.transform_point3(v.position.into());
                    // Her belly may flatten on the stone as she crouches.
                    assert!(p.y > -0.07, "{name}, part {i}: {p}");
                }
            }
        }
    }
}
