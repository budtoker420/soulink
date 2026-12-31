//! The cave spider, and what marks its elites.
//!
//! A spider the size of a dog: a small flat trunk with a great bag of an
//! abdomen carried behind it, a blunt head with dull beads of eyes over a
//! pair of heavy red jaws, and eight long legs that go up to a knee well
//! over its back and come down wide of it on their points. It has two
//! pairs of legs more than the joints of the rest have room for: its
//! front pair are its arms, its hind pair its legs, and the two between
//! are the middle ones ([`Joints::middle`]). It wears a patch of its
//! painted skin ([`crate::textures::spider`]) on every part.

use super::*;
use crate::textures::spider as skin;

/// The spider's skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_SPIDER, 1.0, 1.0, 1.0);
/// Where faces meet at less than this, chitin is rounded off.
const ROUND: f32 = 80.0;

/// A spider standing, all eight feet down.
pub(super) fn spider(art: &mut Art) {
    trunk(art);
    art.part(part::HEAD, head);
    for side in [part::RIGHT, part::LEFT] {
        let hind = SPIDER.legs.expect("the spider has hind legs")[side];
        leg(art, SPIDER.arms[side], 1.08, part::arm(side));
        for (pair, legs) in MIDDLE.into_iter().enumerate() {
            leg(art, legs[side], 1.0, part::middle(pair, side));
        }
        leg(art, hind, 1.05, part::thigh(side));
    }
}

/// The right leg with its hip, its knee and the joint above its foot at
/// these places, and the left one across from it.
const fn pair(hip: [f32; 3], knee: [f32; 3], foot: [f32; 3]) -> [[Vec3; 3]; 2] {
    [
        [
            Vec3::new(hip[0], hip[1], hip[2]),
            Vec3::new(knee[0], knee[1], knee[2]),
            Vec3::new(foot[0], foot[1], foot[2]),
        ],
        [
            Vec3::new(-hip[0], hip[1], hip[2]),
            Vec3::new(-knee[0], knee[1], knee[2]),
            Vec3::new(-foot[0], foot[1], foot[2]),
        ],
    ]
}

/// The spider's joints, as modelled: standing. The hip, knee and foot of
/// each leg lie in one upright plane, the way that leg is splayed.
pub(super) const SPIDER: Joints = Joints {
    neck: Vec3::new(0.0, 0.142, -0.105),
    waist: Vec3::new(0.0, 0.135, 0.02),
    arms: pair(
        [0.04, 0.135, -0.105],
        [0.094, 0.262, -0.2065],
        [0.1574, 0.03, -0.3257],
    ),
    legs: Some(pair(
        [0.042, 0.135, 0.0],
        [0.104, 0.274, 0.1074],
        [0.192, 0.03, 0.2598],
    )),
};

/// The two pairs between, the second and then the third.
pub(super) const MIDDLE: [[[Vec3; 3]; 2]; 2] = [
    pair(
        [0.052, 0.135, -0.07],
        [0.154, 0.268, -0.1112],
        [0.2699, 0.03, -0.158],
    ),
    pair(
        [0.052, 0.135, -0.035],
        [0.1509, 0.252, -0.0029],
        [0.2536, 0.03, 0.0305],
    ),
];

/// A ring of the trunk or the head: how far along it is (z), the height of
/// its middle, half its width, and how far it stands above and below.
type Ring = (f32, f32, f32, f32, f32);

/// The abdomen's rings, from its tip to the waist.
const ABDOMEN: [Ring; 7] = [
    (0.258, 0.134, 0.018, 0.018, 0.016),
    (0.24, 0.141, 0.045, 0.042, 0.036),
    (0.2, 0.15, 0.074, 0.06, 0.052),
    (0.15, 0.155, 0.088, 0.068, 0.06),
    (0.1, 0.154, 0.082, 0.064, 0.058),
    (0.06, 0.147, 0.055, 0.045, 0.041),
    (0.036, 0.139, 0.024, 0.021, 0.019),
];

/// The rings of the trunk its legs come out of, from the waist forward.
const CARAPACE: [Ring; 6] = [
    (0.03, 0.135, 0.018, 0.014, 0.014),
    (0.008, 0.137, 0.045, 0.027, 0.024),
    (-0.03, 0.139, 0.06, 0.036, 0.03),
    (-0.072, 0.14, 0.057, 0.036, 0.03),
    (-0.105, 0.14, 0.044, 0.03, 0.026),
    (-0.124, 0.139, 0.03, 0.021, 0.02),
];

/// The head's rings, nape to face.
const HEAD: [Ring; 4] = [
    (-0.104, 0.143, 0.036, 0.03, 0.026),
    (-0.126, 0.147, 0.043, 0.035, 0.03),
    (-0.148, 0.148, 0.038, 0.032, 0.03),
    (-0.164, 0.144, 0.026, 0.022, 0.024),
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
    let end = Vec3::new(0.0, last.1, last.0 - 0.25 * last.2);
    let mut all = vec![vec![start; columns]];
    all.extend(rings.iter().map(round));
    all.push(vec![end; columns]);
    art.smooth(ROUND, |art| {
        art.wrapped(layer::SKIN_SPIDER, rect, start, end, Vec3::Y, TAU, |art| {
            shell(art, &all, 0..columns, SKIN);
        });
    });
}

/// The bag of the abdomen, its two spinnerets, and the flat trunk ahead of
/// the waist.
fn trunk(art: &mut Art) {
    barrel_of(art, &ABDOMEN, 12, skin::ABDOMEN);
    barrel_of(art, &CARAPACE, 10, skin::CARAPACE);
    art.mirrored(|art| {
        let base = Vec3::new(0.009, 0.128, 0.252);
        thorn(art, base, Vec3::new(0.014, 0.12, 0.288), 0.0075, skin::FANG);
    });
}

/// The head: blunt, with its eyes in two rows on the front of the brow, the
/// jaws hung under them with a fang folded in the end of each, and a
/// feeler to either side.
fn head(art: &mut Art) {
    barrel_of(art, &HEAD, 10, skin::HEAD);
    art.mirrored(|art| {
        for (at, r) in [
            (Vec3::new(0.0105, 0.1585, -0.1655), 0.0085),
            (Vec3::new(0.0275, 0.161, -0.1545), 0.0068),
            (Vec3::new(0.0165, 0.1755, -0.15), 0.0058),
        ] {
            let up = Vec3::Y * r;
            along_path(
                art,
                layer::SKIN_SPIDER,
                skin::EYE,
                &[at - up, at + up],
                Vec3::new(0.4, 0.0, -1.0),
                |art| {
                    art.smooth(ROUND, |art| {
                        art.ball(at, Vec3::new(r, r, 0.8 * r), 5, 3, SKIN);
                    });
                },
            );
        }
        // A jaw, bulging out from under the face and hanging.
        let (root, end) = (
            Vec3::new(0.0155, 0.142, -0.15),
            Vec3::new(0.0165, 0.08, -0.2),
        );
        let jaw = [
            (root, 0.012, 0.011),
            (Vec3::new(0.0185, 0.131, -0.18), 0.0165, 0.0165),
            (Vec3::new(0.0185, 0.104, -0.199), 0.0145, 0.0155),
            (Vec3::new(0.0165, 0.085, -0.2), 0.009, 0.01),
            (end, 0.0, 0.0),
        ];
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_SPIDER,
                skin::JAW,
                end,
                root,
                Vec3::NEG_Z,
                TAU,
                |art| art.sweep(&jaw, 6, 0.0, Vec3::X, true, SKIN),
            );
        });
        // Its fang, curving in under it.
        let fang = [
            (Vec3::new(0.0175, 0.09, -0.204), 0.0075, 0.0075),
            (Vec3::new(0.0175, 0.066, -0.211), 0.0055, 0.0055),
            (Vec3::new(0.011, 0.043, -0.2), 0.0, 0.0),
        ];
        strip(art, &fang, 4, skin::FANG);
        // A feeler, held out ahead and hanging.
        let feeler = [
            (Vec3::new(0.026, 0.132, -0.142), 0.0085, 0.0085),
            (Vec3::new(0.05, 0.152, -0.186), 0.009, 0.009),
            (Vec3::new(0.056, 0.118, -0.232), 0.0075, 0.0075),
            (Vec3::new(0.05, 0.088, -0.246), 0.0, 0.0),
        ];
        strip(art, &feeler, 4, skin::FEELER);
    });
}

/// A thin bent thing through `path`, wearing `rect` laid along it.
fn strip(art: &mut Art, path: &[(Vec3, f32, f32)], sides: usize, rect: Rect) {
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    art.smooth(ROUND, |art| {
        along_path(art, layer::SKIN_SPIDER, rect, &line, Vec3::Y, |art| {
            art.sweep(path, sides, 0.0, Vec3::X, true, SKIN);
        });
    });
}

/// A thorn from `base` to its point at `tip`, wearing `rect` laid along it.
fn thorn(art: &mut Art, base: Vec3, tip: Vec3, r: f32, rect: Rect) {
    along_path(
        art,
        layer::SKIN_SPIDER,
        rect,
        &[base, tip],
        Vec3::Y,
        |art| art.cone(base, tip, r, 3, SKIN),
    );
}

/// One leg, `stout` times as thick as a middle one: a thick
/// thigh up from the trunk to the knee, which is part `upper`, and a long
/// shin down from there to the point it stands on, which is the part after
/// it. Stiff bristles stand out of both.
fn leg(art: &mut Art, [hip, knee, ankle]: [Vec3; 3], stout: f32, upper: usize) {
    let flat = Vec3::new(ankle.x - hip.x, 0.0, ankle.z - hip.z);
    let out = flat.normalize();
    // Square to the plane the leg bends in.
    let across = out.cross(Vec3::Y);
    let thigh = (knee - hip).normalize();
    let shin = (ankle - knee).normalize();
    let sized = |path: &[(Vec3, f32)]| -> Vec<(Vec3, f32, f32)> {
        path.iter()
            .map(|&(p, r)| (p, r * stout, r * stout))
            .collect()
    };
    art.part(upper, |art| {
        // Bowed up a little between the joints.
        let bow = (Vec3::Y - out * 0.6).normalize();
        let path = sized(&[
            (hip - thigh * 0.016, 0.0),
            (hip, 0.0165),
            (hip.lerp(knee, 0.4) + bow * 0.006, 0.0185),
            (hip.lerp(knee, 0.82) + bow * 0.004, 0.0145),
            (knee, 0.0145),
            (knee + thigh * 0.011, 0.0),
        ]);
        let (first, last) = (path[0].0, path[path.len() - 1].0);
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_SPIDER,
                skin::THIGH,
                last,
                first,
                Vec3::Y,
                TAU,
                |art| art.sweep(&path, 5, 0.0, across, true, SKIN),
            );
        });
        let at = hip.lerp(knee, 0.62) + bow * 0.014;
        thorn(
            art,
            at,
            at + (bow + thigh * 0.5).normalize() * 0.032,
            0.0035,
            skin::FANG,
        );
    });
    art.part(upper + 1, |art| {
        let path = sized(&[
            (knee - shin * 0.012, 0.0),
            (knee, 0.0135),
            (knee.lerp(ankle, 0.3) + out * 0.012, 0.0125),
            (knee.lerp(ankle, 0.66) + out * 0.009, 0.0085),
            (ankle, 0.0055),
            // The point it stands on.
            (Vec3::new(ankle.x, 0.0, ankle.z) + out * 0.007, 0.0),
        ]);
        let (first, last) = (path[0].0, path[path.len() - 1].0);
        art.smooth(ROUND, |art| {
            art.wrapped(
                layer::SKIN_SPIDER,
                skin::SHIN,
                last,
                first,
                out,
                TAU,
                |art| art.sweep(&path, 5, 0.0, across, true, SKIN),
            );
        });
        for (along, reach) in [(0.3, 0.038), (0.62, 0.03)] {
            let at = knee.lerp(ankle, along) + out * 0.016;
            let to = at + (out - shin * 0.35).normalize() * reach;
            thorn(art, at, to, 0.0035, skin::FANG);
        }
    });
}

/// What marks an elite spider: it has lived long enough to grow a fan of
/// long red-tipped spines over its back, and a pair of horns raked back
/// from its brow.
pub(super) fn spider_elite_gear(art: &mut Art) {
    for (x, z, lean, back, length) in [
        (0.0, 0.085, 0.0, 0.18, 0.15),
        (0.042, 0.115, 0.42, 0.3, 0.145),
        (-0.042, 0.115, -0.42, 0.3, 0.145),
        (0.0, 0.16, 0.0, 0.55, 0.15),
        (0.04, 0.185, 0.45, 0.75, 0.12),
        (-0.04, 0.185, -0.45, 0.75, 0.12),
    ] {
        let base = Vec3::new(x, 0.196 - 6.0 * x * x, z);
        let way = Vec3::new(lean, 1.0, back).normalize();
        spine(art, base, way, Vec3::Z, length, 0.0125);
    }
    art.part(part::HEAD, |art| {
        for x in [1.0, -1.0] {
            let base = Vec3::new(0.024 * x, 0.166, -0.136);
            let way = Vec3::new(0.42 * x, 1.0, -0.25).normalize();
            spine(art, base, way, Vec3::Z * 1.6, 0.12, 0.011);
        }
    });
}

/// A spine `length` long from `base`, setting out along `way` and curving
/// over towards `over`.
fn spine(art: &mut Art, base: Vec3, way: Vec3, over: Vec3, length: f32, r: f32) {
    let path = [
        (base, r, r),
        (
            base + way * (0.5 * length) + over * (0.06 * length),
            0.68 * r,
            0.68 * r,
        ),
        (
            base + way * (0.95 * length) + over * (0.3 * length),
            0.0,
            0.0,
        ),
    ];
    strip(art, &path, 5, skin::SPINE);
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
    fn the_spider_wears_its_painted_skin_and_counts_its_triangles() {
        let plain = build_parts(Model::Spider, false).unwrap();
        let elite = build_parts(Model::Spider, true).unwrap();
        for mesh in plain.iter().chain(&elite) {
            assert!(mesh.vertices.iter().all(|v| v.layer == layer::SKIN_SPIDER));
        }
        let count = |parts: &[MeshData]| parts.iter().map(|p| p.indices.len() / 3).sum::<usize>();
        let (p, e) = (count(&plain), count(&elite));
        assert!((1000..=1600).contains(&p), "{p}");
        assert!((40..=160).contains(&(e - p)), "{}", e - p);
        // The horns go where the head goes, and stand over all the rest.
        assert!(elite[part::HEAD].indices.len() > plain[part::HEAD].indices.len());
        let top = |parts: &[MeshData], i: usize| bounds(&parts[i]).1.y;
        let knee = top(&plain, part::arm(part::RIGHT));
        assert!(top(&elite, part::TORSO) > knee + 0.03);
    }

    #[test]
    fn the_spider_is_low_and_wide_with_its_knees_over_its_back() {
        let mesh = build(Model::Spider);
        let (lo, hi) = bounds(&mesh);
        assert!(hi.y < 0.31 && lo.y > -0.001 && lo.y < 0.004, "{lo} {hi}");
        // A little over half a tile either way, and level from side to side.
        assert!((0.52..0.66).contains(&(hi.x - lo.x)), "{lo} {hi}");
        assert!((0.52..0.66).contains(&(hi.z - lo.z)), "{lo} {hi}");
        assert!((hi.x + lo.x).abs() < 1e-4);
        let parts = build_parts(Model::Spider, false).unwrap();
        let back = bounds(&parts[part::TORSO]).1.y;
        let mut legs = 0;
        for (i, p) in parts[..part::NECK].iter().enumerate() {
            assert!(!p.indices.is_empty(), "part {i}");
            if i == part::TORSO || i == part::HEAD {
                continue;
            }
            // Every knee stands over its back and every foot on the floor.
            let (lo, hi) = bounds(p);
            assert!(hi.y > back + 0.02, "part {i}: {hi} over {back}");
            if i % 2 == 1 {
                legs += 1;
                assert!(lo.y.abs() < 0.004, "part {i}: {lo}");
            }
        }
        assert_eq!(legs, 8);
    }

    #[test]
    fn each_leg_bends_in_one_upright_plane() {
        let hind = SPIDER.legs.unwrap();
        for [hip, knee, ankle] in [SPIDER.arms, MIDDLE[0], MIDDLE[1], hind].concat() {
            let out = Vec3::new(ankle.x - hip.x, 0.0, ankle.z - hip.z).normalize();
            let off = (knee - hip).dot(out.cross(Vec3::Y));
            assert!(off.abs() < 1e-3, "{knee}: {off}");
        }
    }
}
