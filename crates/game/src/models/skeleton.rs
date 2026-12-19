//! The skeleton, its skull and claws, and what its elites wear.
//!
//! The bones are built to a man's proportions (shoulders, ribcage, waist,
//! pelvis, long bones with knuckled ends) and smooth-shaded, and every one
//! of them wears a patch of the skeleton's painted skin
//! ([`crate::textures::skeleton`]): the face, the cranium, ribs, vertebrae,
//! the long bones, hands and feet.

use std::ops::Range;

use super::*;
use crate::textures::skeleton as skin;

/// The skeleton's skin, untinted: its colour is all painted.
const BONE: Mat = Mat::new(layer::SKIN_SKELETON, 1.0, 1.0, 1.0);
/// Where faces meet at less than this, bone is rounded off.
const ROUND: f32 = 75.0;

/// A walking skeleton, modelled standing with its arms hanging, palms in:
/// the poses in `anim` swing its limbs from there.
pub(super) fn skeleton(art: &mut Art) {
    art.part(part::HEAD, |art| {
        art.scaled(SKULL_PIVOT, SKULL_SCALE, |art| skull(art, BONE));
    });
    spine(art);
    ribcage(art);
    shoulder_girdle(art);
    pelvis(art);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
    }
}

/// The skeleton's joints, as modelled: upright, arms hanging.
pub(super) const SKELETON: Joints = Joints {
    neck: SKULL_PIVOT,
    // On the line through the hip sockets, so the pelvis stays on the
    // thighs as the body bends.
    waist: Vec3::new(0.0, skin::HIP[1], 0.0),
    arms: [
        [
            Vec3::new(0.132, 0.752, 0.0),
            Vec3::new(0.138, 0.585, 0.012),
            Vec3::new(0.142, 0.452, -0.004),
        ],
        [
            Vec3::new(-0.132, 0.752, 0.0),
            Vec3::new(-0.138, 0.585, 0.012),
            Vec3::new(-0.142, 0.452, -0.004),
        ],
    ],
    legs: Some([
        [
            Vec3::new(skin::HIP[0], skin::HIP[1], 0.0),
            Vec3::new(0.064, 0.265, -0.006),
            Vec3::new(0.066, 0.05, 0.004),
        ],
        [
            Vec3::new(-skin::HIP[0], skin::HIP[1], 0.0),
            Vec3::new(-0.064, 0.265, -0.006),
            Vec3::new(-0.066, 0.05, 0.004),
        ],
    ]),
};
/// The skull is modelled in its own space and scaled up a little about the
/// top of the neck.
pub(super) const SKULL_PIVOT: Vec3 = Vec3::new(0.0, 0.82, -0.02);
pub(super) const SKULL_SCALE: f32 = 1.06;

// ---------------------------------------------------------------------------
// Building blocks, shared with the ghoul.

/// A surface through `rings`, listed along its axis, each running round it
/// the way a lathe's do (from the front towards the model's right), built
/// between columns `cols` (which may run past the last and wrap round). A
/// ring of one point repeated closes an end.
pub(super) fn shell(art: &mut Art, rings: &[Vec<Vec3>], cols: Range<usize>, m: Mat) {
    for pair in rings.windows(2) {
        let (lo, hi) = (&pair[0], &pair[1]);
        let n = lo.len();
        for k in cols.clone() {
            let (k0, k1) = (k % n, (k + 1) % n);
            art.quad([lo[k1], lo[k0], hi[k0], hi[k1]], m);
        }
    }
}

/// Runs `f`, then lays the patch `rect` of `layer` along the polyline
/// `path`: the patch's left edge at its first point and its right at its
/// last, its top on the side of the path `up` points to and its bottom on
/// the other. For thin, bent things: ribs, fingers, a sash.
pub(super) fn along_path(
    art: &mut Art,
    layer: u32,
    rect: Rect,
    path: &[Vec3],
    up: Vec3,
    f: impl FnOnce(&mut Art),
) {
    let first = art.mesh.vertices.len();
    f(art);
    let lengths: Vec<f32> = path.windows(2).map(|w| w[0].distance(w[1])).collect();
    let total: f32 = lengths.iter().sum();
    for v in &mut art.mesh.vertices[first..] {
        let p = Vec3::from(v.position);
        // The nearest point of the path, and how far along it that is.
        let mut best = (f32::MAX, 0.0, Vec3::ZERO, Vec3::Y);
        let mut walked = 0.0;
        for (w, &len) in path.windows(2).zip(&lengths) {
            let d = (w[1] - w[0]) / len.max(1e-6);
            let t = (p - w[0]).dot(d).clamp(0.0, len);
            let q = w[0] + d * t;
            let gap = p.distance_squared(q);
            if gap < best.0 {
                best = (gap, walked + t, q, d);
            }
            walked += len;
        }
        let (_, at, q, d) = best;
        let off = p - q;
        let off = (off - d * off.dot(d)).normalize_or_zero();
        let up = (up - d * up.dot(d)).normalize_or_zero();
        v.uv = rect.uv(at / total, 0.5 - 0.5 * off.dot(up));
        v.layer = layer;
    }
}

/// A long bone from `a` to `b`: a straight shaft of radius `r` swelling to
/// knuckled ends of radius `ra` at `a` and `rb` at `b`.
#[allow(clippy::too_many_arguments)]
pub(super) fn long_bone(
    art: &mut Art,
    a: Vec3,
    b: Vec3,
    ra: f32,
    r: f32,
    rb: f32,
    sides: usize,
    m: Mat,
) {
    // Each end closes in a low dome over its knuckle.
    let profile = [
        (0.0, 0.0),
        (0.05, ra),
        (0.2, 1.08 * r),
        (0.8, r),
        (0.95, rb),
        (1.0, 0.0),
    ];
    art.lathe(along(a, b, 1.0, 1.0), &profile, sides, PI / sides as f32, m);
}

/// A long bone wearing the skin's long-bone patch, wrapped round it.
fn wrapped_bone(art: &mut Art, a: Vec3, b: Vec3, ra: f32, r: f32, rb: f32, sides: usize) {
    let front = if (b - a).normalize().z.abs() > 0.9 {
        Vec3::Y
    } else {
        Vec3::NEG_Z
    };
    art.wrapped(layer::SKIN_SKELETON, skin::LONG, a, b, front, TAU, |art| {
        long_bone(art, a, b, ra, r, rb, sides, BONE);
    });
}

/// A finger or toe through `path`, tapering from `r` to a point, wearing
/// the skin's digit patch.
fn digit(art: &mut Art, path: &[Vec3], r: f32, up: Vec3) {
    let last = path.len() - 1;
    let rings: Vec<(Vec3, f32, f32)> = path
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let k = 1.0 - 0.45 * i as f32 / last as f32;
            let k = if i == last { 0.0 } else { k };
            (p, r * k, r * k)
        })
        .collect();
    along_path(art, layer::SKIN_SKELETON, skin::DIGIT, path, up, |art| {
        art.sweep(&rings, 3, 0.0, up, true, BONE);
    });
}

// ---------------------------------------------------------------------------
// The skull.

/// Columns round the skull, in degrees from the front towards its right:
/// close together over the face, wide apart behind.
const SKULL_COLUMNS: [f32; 16] = [
    0.0, 16.0, 32.0, 48.0, 64.0, 80.0, 108.0, 140.0, 180.0, 220.0, 252.0, 280.0, 296.0, 312.0,
    328.0, 344.0,
];
/// The columns from the right of the face round the front to its left;
/// the rest are behind it.
const FACE_COLUMNS: Range<usize> = 11..21;
const BACK_COLUMNS: Range<usize> = 5..11;

/// The skull's rings, foot to crown: height, width (x), the front and the
/// back (z) and how flat the front is (1 round, less flatter).
const SKULL_RINGS: [(f32, f32, f32, f32, f32); 10] = [
    // The upper teeth, round the arch of the jaw.
    (0.8285, 0.026, -0.088, -0.045, 1.0),
    // Above the teeth; the base of the skull behind.
    (0.837, 0.034, -0.09, -0.02, 0.9),
    // Cheekbones.
    (0.847, 0.049, -0.091, 0.022, 0.7),
    // The floor of the sockets and the arches to the ears.
    (0.858, 0.053, -0.092, 0.04, 0.55),
    (0.869, 0.05, -0.092, 0.048, 0.5),
    // The top of the sockets, then the brow.
    (0.881, 0.051, -0.093, 0.052, 0.5),
    (0.893, 0.053, -0.092, 0.054, 0.6),
    (0.909, 0.052, -0.084, 0.053, 0.8),
    (0.927, 0.044, -0.068, 0.045, 1.0),
    (0.942, 0.028, -0.045, 0.028, 1.0),
];

/// A point of the skull at `deg` round from the front on a ring, with the
/// sockets and nose hole sunk into the face.
fn skull_point(deg: f32, (y, rx, front, back, flat): (f32, f32, f32, f32, f32)) -> Vec3 {
    let a = deg.to_radians();
    let middle = (front + back) / 2.0;
    let c = a.cos();
    let z = if c >= 0.0 {
        middle - (middle - front) * c.powf(flat)
    } else {
        middle - (back - middle) * c
    };
    let x = rx * a.sin();
    let mut p = Vec3::new(x, y, z);
    if c > 0.2 {
        let [ex, ey, ew, eh] = skin::EYE;
        let d = ((x.abs() - ex) / ew).powi(2) + ((y - ey) / eh).powi(2);
        p.z += 0.016 * (1.0 - d).max(0.0);
        let [top, foot, wide] = skin::NOSE;
        let d = (x / wide).powi(2) + ((y - (top + foot) / 2.0) / ((top - foot) / 2.0)).powi(2);
        p.z += 0.011 * (1.0 - d).max(0.0);
    }
    p
}

/// The skull at its modelled size: cranium, brow, sockets, nose hole,
/// cheekbones, teeth and jaw, wearing the skin's face and cranium patches.
/// `bone` tints it.
pub(super) fn skull(art: &mut Art, bone: Mat) {
    let mut rings: Vec<Vec<Vec3>> = Vec::with_capacity(SKULL_RINGS.len() + 2);
    rings.push(vec![Vec3::new(0.0, 0.8255, -0.064); SKULL_COLUMNS.len()]);
    for ring in SKULL_RINGS {
        rings.push(
            SKULL_COLUMNS
                .iter()
                .map(|&deg| skull_point(deg, ring))
                .collect(),
        );
    }
    rings.push(vec![Vec3::new(0.0, 0.951, -0.01); SKULL_COLUMNS.len()]);
    let face = |art: &mut Art, f: &dyn Fn(&mut Art)| {
        let w = skin::FACE_HALF_WIDTH;
        art.projected(
            layer::SKIN_SKELETON,
            skin::SKULL_FACE,
            Vec3::new(w, skin::FACE_TOP, 0.0),
            Vec3::new(-2.0 * w, 0.0, 0.0),
            Vec3::new(0.0, skin::FACE_BOTTOM - skin::FACE_TOP, 0.0),
            f,
        );
    };
    art.smooth(ROUND, |art| {
        face(art, &|art| shell(art, &rings, FACE_COLUMNS, bone));
        let [foot, top, z] = skin::CRANIUM_AXIS;
        art.wrapped(
            layer::SKIN_SKELETON,
            skin::SKULL_BACK,
            Vec3::new(0.0, foot, z),
            Vec3::new(0.0, top, z),
            Vec3::Z,
            skin::BACK_SPREAD,
            |art| shell(art, &rings, BACK_COLUMNS, bone),
        );
        // The jaw: up from the hinges in front of the ears, down round the
        // angles and forward to the chin, carrying the lower teeth.
        face(art, &|art| {
            let half = [
                // A broad plate rising to the hinge.
                (Vec3::new(0.045, 0.858, -0.012), 0.0045, 0.011),
                (Vec3::new(0.046, 0.835, -0.022), 0.005, 0.015),
                (Vec3::new(0.043, 0.817, -0.034), 0.0055, 0.012),
                (Vec3::new(0.033, 0.8165, -0.064), 0.006, 0.0095),
                (Vec3::new(0.017, 0.8165, -0.082), 0.006, 0.0095),
            ];
            let mut path: Vec<(Vec3, f32, f32)> = half.to_vec();
            path.push((Vec3::new(0.0, 0.8165, -0.088), 0.006, 0.01));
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
                bone,
            );
        });
    });
}

// ---------------------------------------------------------------------------
// The trunk.

/// The spine from the sacrum to the skull: five lumbar vertebrae swelling
/// between their discs, then the back and the neck, laid with the skin's
/// spine patch from the side.
fn spine(art: &mut Art) {
    let discs = skin::LUMBAR_DISCS;
    // Forward in the small of the back, back behind the ribs, forward again
    // up the neck.
    let lumbar_z = |y: f32| 0.019 + 3.0 * (y - 0.565).powi(2);
    let mut path: Vec<(Vec3, f32, f32)> = Vec::new();
    for (i, &d) in discs.iter().enumerate() {
        path.push((Vec3::new(0.0, d, lumbar_z(d)), 0.01, 0.012));
        if let Some(&next) = discs.get(i + 1) {
            let y = (d + next) / 2.0;
            path.push((Vec3::new(0.0, y, lumbar_z(y)), 0.014, 0.018));
        }
    }
    path.extend([
        (Vec3::new(0.0, 0.68, 0.04), 0.011, 0.015),
        (Vec3::new(0.0, 0.75, 0.041), 0.01, 0.014),
        (Vec3::new(0.0, 0.795, 0.02), 0.009, 0.011),
        (Vec3::new(0.0, 0.84, -0.005), 0.008, 0.009),
    ]);
    let [front, back, top, bottom] = skin::SPINE_SPAN;
    art.smooth(ROUND, |art| {
        art.projected(
            layer::SKIN_SKELETON,
            skin::SPINE,
            Vec3::new(0.0, top, front),
            Vec3::new(0.0, 0.0, back - front),
            Vec3::new(0.0, bottom - top, 0.0),
            |art| art.sweep(&path, 4, PI / 4.0, Vec3::NEG_Z, false, BONE),
        );
    });
}

/// The ribs: height at the spine, half width, how far they reach forward,
/// how far they fall from back to front, and how far round they go (a
/// half turn would reach the middle of the chest).
const RIBS: [(f32, f32, f32, f32, f32); 6] = [
    (0.75, 0.056, 0.045, 0.03, 2.9),
    (0.728, 0.071, 0.053, 0.03, 2.95),
    (0.706, 0.081, 0.058, 0.03, 2.95),
    (0.684, 0.088, 0.061, 0.03, 2.95),
    (0.662, 0.09, 0.062, 0.03, 2.65),
    (0.64, 0.087, 0.06, 0.03, 2.35),
];
/// The middle of the ribcage front to back, and how far its ribs bow out
/// behind it.
const RIBCAGE_Z: f32 = -0.006;
const RIBCAGE_BACK: f32 = 0.044;

/// Six pairs of ribs round from the spine, falling to the breastbone, the
/// lowest two short of it; the breastbone between them.
fn ribcage(art: &mut Art) {
    art.smooth(ROUND, |art| {
        art.mirrored(|art| {
            // Hoops round from the spine, parallel and evenly spaced, each a
            // flat band facing out with a ridge behind it.
            for (y, rx, forward, fall, reach) in RIBS {
                let path: Vec<Vec3> = [0.0, 0.22, 0.48, 0.74, 1.0]
                    .iter()
                    .map(|f| {
                        let a = 0.14 + (reach - 0.14) * f;
                        let depth = if a.cos() > 0.0 { RIBCAGE_BACK } else { forward };
                        Vec3::new(
                            rx * a.sin(),
                            y - fall * (1.0 - a.cos()) / 2.0,
                            RIBCAGE_Z + depth * a.cos(),
                        )
                    })
                    .collect();
                let rings: Vec<(Vec3, f32, f32)> =
                    path.iter().map(|&p| (p, 0.0048, 0.0076)).collect();
                along_path(
                    art,
                    layer::SKIN_SKELETON,
                    skin::STRIP,
                    &path,
                    Vec3::Y,
                    |art| {
                        art.sweep(&rings, 3, -PI / 2.0, Vec3::Y, false, BONE);
                    },
                );
            }
        });
        // The breastbone: broad at the top, narrowing to a point.
        let path = [
            (Vec3::new(0.0, 0.744, -0.051), 0.015, 0.005),
            (Vec3::new(0.0, 0.66, -0.066), 0.011, 0.0045),
            (Vec3::new(0.0, 0.612, -0.063), 0.004, 0.003),
        ];
        let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
        along_path(
            art,
            layer::SKIN_SKELETON,
            skin::STRIP,
            &line,
            Vec3::NEG_Z,
            |art| {
                art.sweep(&path, 4, PI / 4.0, Vec3::NEG_Z, true, BONE);
            },
        );
    });
}

/// Collarbones from the breastbone out to the shoulders, and the shoulder
/// blades flat on the back of the ribs.
fn shoulder_girdle(art: &mut Art) {
    art.smooth(ROUND, |art| {
        art.mirrored(|art| {
            let path = [
                Vec3::new(0.012, 0.746, -0.051),
                Vec3::new(0.068, 0.757, -0.046),
                Vec3::new(0.124, 0.772, -0.002),
            ];
            let rings: Vec<(Vec3, f32, f32)> = path.iter().map(|&p| (p, 0.0075, 0.0075)).collect();
            along_path(
                art,
                layer::SKIN_SKELETON,
                skin::STRIP,
                &path,
                Vec3::Y,
                |art| {
                    art.sweep(&rings, 4, PI / 4.0, Vec3::Y, false, BONE);
                },
            );
            let [x0, x1, y0, y1] = skin::SCAPULA_SPAN;
            art.projected(
                layer::SKIN_SKELETON,
                skin::SCAPULA,
                Vec3::new(x0, y0, 0.0),
                Vec3::new(x1 - x0, 0.0, 0.0),
                Vec3::new(0.0, y1 - y0, 0.0),
                |art| {
                    // A flat blade lying on the back of the ribs and turning
                    // out towards the shoulder: its corners by the spine and
                    // out at the shoulder, top and bottom, either face.
                    let back = Vec3::new(0.45, 0.0, 1.0).normalize() * 0.004;
                    let at = |x: f32, y: f32| Vec3::new(x, y, 0.042 - 0.5 * (x - 0.04));
                    let corners = std::array::from_fn(|i| {
                        let p = match (i & 1 != 0, i & 2 != 0) {
                            (false, false) => at(0.062, 0.649),
                            (true, false) => at(0.08, 0.655),
                            (false, true) => at(0.04, 0.77),
                            (true, true) => at(0.126, 0.766),
                        };
                        p + back * sign(i, 2)
                    });
                    art.hexa(corners, BONE);
                },
            );
        });
    });
}

/// The pelvis: the sacrum at the back, two flaring blades sweeping round
/// to the front, the hip sockets below them, and the pubic arch.
fn pelvis(art: &mut Art) {
    let [half, top, bottom] = skin::PELVIS_SPAN;
    art.smooth(100.0, |art| {
        art.projected(
            layer::SKIN_SKELETON,
            skin::PELVIS,
            Vec3::new(half, top, 0.0),
            Vec3::new(-2.0 * half, 0.0, 0.0),
            Vec3::new(0.0, bottom - top, 0.0),
            |art| {
                art.beam(
                    Vec3::new(0.0, 0.546, 0.034),
                    Vec3::new(0.0, 0.452, 0.048),
                    Vec2::new(0.03, 0.01),
                    Vec2::new(0.006, 0.005),
                    BONE,
                );
                art.mirrored(|art| {
                    // The blades flare out as wide as the ribcage, broad and
                    // thin, curving round from the sacrum to the front.
                    let blade = [
                        (Vec3::new(0.026, 0.532, 0.038), 0.007, 0.022),
                        (Vec3::new(0.072, 0.54, 0.03), 0.006, 0.038),
                        (Vec3::new(0.097, 0.545, -0.008), 0.006, 0.034),
                        (Vec3::new(0.085, 0.56, -0.046), 0.005, 0.012),
                    ];
                    art.sweep(&blade, 4, PI / 4.0, Vec3::Y, false, BONE);
                    // Down from the blade to the hip socket.
                    let [hx, hy] = skin::HIP;
                    art.beam(
                        Vec3::new(0.082, 0.52, 0.0),
                        Vec3::new(hx + 0.004, hy - 0.006, 0.0),
                        Vec2::new(0.016, 0.016),
                        Vec2::new(0.016, 0.016),
                        BONE,
                    );
                    // The pubic bone round to the middle, under the belly.
                    let pubis = [
                        (Vec3::new(hx + 0.002, hy - 0.008, -0.014), 0.0075, 0.0075),
                        (Vec3::new(0.048, 0.466, -0.038), 0.007, 0.007),
                        (Vec3::new(0.02, 0.46, -0.052), 0.0075, 0.008),
                        (Vec3::new(0.0, 0.459, -0.054), 0.0075, 0.008),
                    ];
                    art.sweep(&pubis, 3, 0.0, Vec3::Y, false, BONE);
                });
            },
        );
    });
}

// ---------------------------------------------------------------------------
// The limbs.

/// The arm on `side`: the upper arm bone, the two forearm bones side by
/// side, and a hand of long bony fingers, palm in.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = SKELETON.arms[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let x = |v: Vec3| v * Vec3::new(sx, 1.0, 1.0);
    art.part(part::arm(side), |art| {
        art.smooth(ROUND, |art| {
            wrapped_bone(
                art,
                elbow + Vec3::new(0.0, -0.008, 0.0),
                shoulder + x(Vec3::new(-0.004, 0.012, 0.0)),
                0.019,
                0.0113,
                0.025,
                5,
            );
        });
    });
    art.part(part::forearm(side), |art| {
        art.smooth(ROUND, |art| {
            // The ulna behind, its point standing out at the elbow; the
            // radius in front, broad at the wrist.
            wrapped_bone(
                art,
                wrist + Vec3::new(0.0, 0.004, 0.008),
                elbow + Vec3::new(0.0, 0.016, 0.009),
                0.008,
                0.0068,
                0.0145,
                3,
            );
            wrapped_bone(
                art,
                wrist + Vec3::new(0.0, 0.0, -0.008),
                elbow + Vec3::new(0.0, -0.002, -0.007),
                0.0135,
                0.0068,
                0.0095,
                3,
            );
            hand(art, wrist, sx);
        });
    });
}

/// A hand hanging from `wrist`, palm towards the body (`sx` is +1 on the
/// right): wrist bones and the back of the hand, three long fingers
/// curling in, and a thumb in front.
fn hand(art: &mut Art, wrist: Vec3, sx: f32) {
    let knuckles = wrist + Vec3::new(0.002 * sx, -0.048, -0.003);
    let out = Vec3::new(sx, 0.0, 0.0);
    art.wrapped(
        layer::SKIN_SKELETON,
        skin::PALM,
        wrist,
        knuckles,
        out,
        TAU,
        |art| {
            art.taper(
                along(wrist, knuckles, 1.0, 1.0),
                0.0,
                Vec2::new(0.007, 0.015),
                1.0,
                Vec2::new(0.0055, 0.021),
                BONE,
            );
        },
    );
    let curl = Vec3::new(-sx, 0.0, 0.0);
    for (dz, length) in [(-0.012, 0.95), (0.0, 1.0), (0.012, 0.85)] {
        let base = knuckles + Vec3::new(0.0, 0.002, dz);
        let down = Vec3::new(0.0, -1.0, 0.0);
        let p1 = base + (down + curl * 0.15) * (0.024 * length);
        let p2 = p1 + (down + curl * 0.5).normalize() * (0.019 * length);
        let p3 = p2 + (down + curl * 1.1).normalize() * (0.014 * length);
        digit(art, &[base, p1, p2, p3], 0.0052, out);
    }
    let base = wrist + Vec3::new(0.0, -0.014, -0.014);
    let p1 = base + Vec3::new(-0.004 * sx, -0.018, -0.01);
    let p2 = p1 + Vec3::new(-0.008 * sx, -0.016, -0.002);
    digit(art, &[base, p1, p2], 0.0052, out);
}

/// The leg on `side`: the thigh bone from the hip socket, the shin bone
/// and its thin companion, and a bony foot.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ankle] = SKELETON.legs.expect("the skeleton has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let x = |v: Vec3| v * Vec3::new(sx, 1.0, 1.0);
    art.part(part::thigh(side), |art| {
        art.smooth(ROUND, |art| {
            wrapped_bone(
                art,
                knee + Vec3::new(0.0, -0.012, 0.0),
                hip + x(Vec3::new(-0.004, 0.006, 0.0)),
                0.024,
                0.014,
                0.024,
                5,
            );
        });
    });
    art.part(part::shin(side), |art| {
        art.smooth(ROUND, |art| {
            wrapped_bone(
                art,
                ankle + x(Vec3::new(-0.003, -0.004, 0.0)),
                knee + Vec3::new(0.0, 0.004, 0.0),
                0.0155,
                0.0113,
                0.022,
                5,
            );
            wrapped_bone(
                art,
                ankle + x(Vec3::new(0.015, 0.002, 0.007)),
                knee + x(Vec3::new(0.016, -0.02, 0.009)),
                0.0095,
                0.006,
                0.0085,
                3,
            );
        });
        // The foot's blocks round off at their corners too.
        art.smooth(100.0, |art| foot(art, ankle, sx));
    });
}

/// A foot standing under `ankle`: a heel bone behind, the long bones of
/// the foot arching forward from the ankle to the ball, and the toe bones
/// spread out flat in front.
fn foot(art: &mut Art, ankle: Vec3, sx: f32) {
    let x = |v: Vec3| v * Vec3::new(sx, 1.0, 1.0);
    let ground = Vec3::new(ankle.x, 0.0, ankle.z);
    let heel = ground + Vec3::new(0.0, 0.013, 0.03);
    let ball = ground + x(Vec3::new(0.004, 0.009, -0.05));
    let tip = ground + x(Vec3::new(0.008, 0.004, -0.082));
    art.wrapped(
        layer::SKIN_SKELETON,
        skin::PALM,
        heel,
        tip,
        Vec3::Y,
        TAU,
        |art| {
            art.beam(
                heel,
                ankle + Vec3::new(0.0, -0.016, -0.004),
                Vec2::new(0.01, 0.013),
                Vec2::new(0.013, 0.012),
                BONE,
            );
            art.beam(
                ankle + Vec3::new(0.0, -0.02, -0.01),
                ball,
                Vec2::new(0.012, 0.01),
                Vec2::new(0.017, 0.006),
                BONE,
            );
            art.beam(
                ball,
                tip,
                Vec2::new(0.017, 0.005),
                Vec2::new(0.021, 0.0035),
                BONE,
            );
        },
    );
}

// ---------------------------------------------------------------------------
// Claws, and the elite's gear.

/// A two-sided strip of cloth through `path` of (point, half width,
/// twist): its face turned towards `facing`, then twisted about the path by
/// each node's angle. For a sash, a hanging end.
fn ribbon(art: &mut Art, path: &[(Vec3, f32, f32)], facing: Vec3, m: Mat) {
    let last = path.len() - 1;
    let edges: Vec<(Vec3, Vec3)> = (0..=last)
        .map(|i| {
            let (p, w, twist) = path[i];
            let dir = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize();
            let side = dir.cross(facing).normalize();
            let side = side * twist.cos() + dir.cross(side) * twist.sin();
            (p - side * w, p + side * w)
        })
        .collect();
    for pair in edges.windows(2) {
        let ((l0, r0), (l1, r1)) = (pair[0], pair[1]);
        let mut face = [l0, r0, r1, l1];
        if (r0 - l0).cross(l1 - l0).dot(facing) < 0.0 {
            face.reverse();
        }
        art.quad(face, m);
        face.reverse();
        art.quad(face, m);
    }
}

/// What an elite skeleton wears over its bones: a rusted crested helm, one
/// heavy pauldron, and rank cloth in dull blood red (a sash and a tabard).
pub(super) fn skeleton_elite_gear(art: &mut Art) {
    art.part(part::HEAD, skeleton_helm);
    let iron = Mat::new(layer::SKIN_SKELETON, 0.95, 0.95, 0.95);
    let cloth = Mat::new(layer::SKIN_SKELETON, 0.82, 0.8, 0.8);
    // A pauldron on the left shoulder: three rusted plates overlapping
    // down the arm, the top one spiked.
    let shoulder = SKELETON.arms[part::LEFT][0];
    art.wrapped(
        layer::SKIN_SKELETON,
        skin::RUST,
        shoulder - Vec3::Y * 0.02,
        shoulder + Vec3::Y * 0.06,
        Vec3::NEG_X,
        TAU,
        |art| {
            art.smooth(ROUND, |art| {
                for (out, up, width) in [
                    (0.0, 0.048, 0.025),
                    (0.022, 0.03, 0.021),
                    (0.042, 0.01, 0.018),
                ] {
                    let at = |z: f32, lift: f32| {
                        shoulder + Vec3::new(-0.004 - out - lift * 0.4, up + lift, z)
                    };
                    let plate = [
                        (at(-0.052, 0.0), 0.0035, width * 0.85),
                        (at(0.0, 0.02), 0.0035, width),
                        (at(0.052, 0.0), 0.0035, width * 0.85),
                    ];
                    let slope = Vec3::new(-1.0, -0.7, 0.0).normalize();
                    art.sweep(&plate, 3, PI / 2.0, slope, false, iron);
                }
            });
            let base = shoulder + Vec3::new(-0.014, 0.066, 0.0);
            art.cone(base, base + Vec3::new(-0.022, 0.05, 0.004), 0.011, 3, iron);
        },
    );
    // A sash from the right shoulder, sagging across the ribs and twisting
    // as it goes, knotted at the left hip with its end hanging.
    let knot = Vec3::new(-0.086, 0.528, -0.08);
    let sash = [
        (Vec3::new(0.106, 0.786, -0.042), 0.016, 0.0),
        (Vec3::new(0.062, 0.722, -0.083), 0.019, 0.25),
        (Vec3::new(-0.006, 0.636, -0.088), 0.018, -0.2),
        (Vec3::new(-0.058, 0.566, -0.087), 0.017, 0.3),
        (knot, 0.012, 0.0),
    ];
    let end = [
        (knot + Vec3::new(-0.002, -0.004, -0.004), 0.012, 0.0),
        (knot + Vec3::new(-0.008, -0.05, -0.006), 0.013, 0.35),
        (knot + Vec3::new(-0.004, -0.096, -0.004), 0.011, -0.1),
    ];
    let line: Vec<Vec3> = sash.iter().chain(&end).map(|n| n.0).collect();
    along_path(
        art,
        layer::SKIN_SKELETON,
        skin::SASH,
        &line,
        Vec3::Y,
        |art| {
            art.smooth(60.0, |art| {
                ribbon(art, &sash, Vec3::NEG_Z, cloth);
                ribbon(art, &end, Vec3::NEG_Z, cloth);
                art.ball(knot, Vec3::new(0.013, 0.011, 0.009), 4, 2, cloth);
            });
        },
    );
    // And a tabard hanging from the hips.
    // The tabard hangs from the hips over the pubic arch, its hem torn.
    let (top, foot) = (0.52, 0.3);
    art.projected(
        layer::SKIN_SKELETON,
        skin::RANK,
        Vec3::new(0.06, top, 0.0),
        Vec3::new(-0.12, 0.0, 0.0),
        Vec3::new(0.0, foot - top, 0.0),
        |art| {
            art.smooth(60.0, |art| {
                art.drape(
                    Vec3::new(0.0, 0.0, 0.0),
                    (-0.5, 0.5),
                    3,
                    &[(foot, 0.1, 0.09), (top, 0.11, 0.07)],
                    &[0.0, 0.032, 0.01, 0.024],
                    cloth,
                    Some(cloth),
                );
            });
        },
    );
}

/// The elite skeleton's rusted, crested helm.
pub(super) fn skeleton_helm(art: &mut Art) {
    let iron = Mat::new(layer::SKIN_SKELETON, 0.95, 0.95, 0.95);
    art.scaled(SKULL_PIVOT, SKULL_SCALE, |art| {
        // The helm sits on the cranium down to the brow, deeper than it is
        // wide, like the skull under it.
        let [_, _, z] = skin::CRANIUM_AXIS;
        let dome = Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 1.36),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, z),
        );
        art.wrapped(
            layer::SKIN_SKELETON,
            skin::RUST,
            Vec3::new(0.0, 0.872, z),
            Vec3::new(0.0, 0.964, z),
            Vec3::NEG_Z,
            TAU,
            |art| {
                art.smooth(ROUND, |art| {
                    art.revolve(
                        dome,
                        &[
                            (0.875, 0.064),
                            (0.906, 0.062),
                            (0.929, 0.053),
                            (0.949, 0.034),
                            (0.964, 0.0),
                        ],
                        8,
                        PI / 8.0,
                        false,
                        iron,
                    );
                });
                // A nasal guard down over the nose, and a crest front to
                // back.
                art.beam(
                    Vec3::new(0.0, 0.895, -0.104),
                    Vec3::new(0.0, 0.848, -0.1),
                    Vec2::new(0.008, 0.004),
                    Vec2::new(0.006, 0.004),
                    iron,
                );
                art.taper(
                    Affine3A::from_translation(Vec3::new(0.0, 0.0, z + 0.004)),
                    0.945,
                    Vec2::new(0.006, 0.08),
                    1.0,
                    Vec2::new(0.0, 0.045),
                    iron,
                );
            },
        );
    });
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
    fn the_skeleton_is_a_man_s_proportions() {
        let mesh = build(Model::Skeleton);
        let (lo, hi) = bounds(&mesh);
        let height = hi.y - lo.y;
        // Six and a half to seven and a half heads tall.
        let parts = build_parts(Model::Skeleton, false).unwrap();
        let (hlo, hhi) = bounds(&parts[part::HEAD]);
        let heads = height / (hhi.y - hlo.y);
        assert!((6.2..7.6).contains(&heads), "{heads} heads tall");
        // Shoulders about a quarter of the height across, the hips
        // narrower, the elbows at the waist and the knees under the hips.
        let [shoulder, elbow, wrist] = SKELETON.arms[0];
        let [hip, knee, ankle] = SKELETON.legs.unwrap()[0];
        assert!((0.22..0.3).contains(&(2.0 * shoulder.x / height)));
        assert!(hip.x < 0.6 * shoulder.x);
        assert!((elbow.y - 0.6 * height).abs() < 0.05 * height, "{elbow}");
        assert!(wrist.y > hip.y - 0.06 && wrist.y < hip.y);
        assert!((knee.y / height - 0.28).abs() < 0.03 && ankle.y < 0.06);
        // The feet are on the ground, under the ankles.
        assert!(lo.y.abs() < 0.01);
    }

    #[test]
    fn the_skeleton_wears_its_painted_skin() {
        for mesh in [
            build(Model::Skeleton),
            build_elite(Model::Skeleton).unwrap(),
        ] {
            assert!(
                mesh.vertices
                    .iter()
                    .all(|v| v.layer == layer::SKIN_SKELETON)
            );
        }
        // Smooth-shaded: most corners lean off their face's own normal.
        let mesh = build(Model::Skeleton);
        let leaning = mesh
            .indices
            .chunks(3)
            .filter(|t| {
                let [a, b, c] =
                    [0, 1, 2].map(|i| Vec3::from(mesh.vertices[t[i] as usize].position));
                let n = (b - a).cross(c - a).normalize();
                let v = mesh.vertices[t[0] as usize];
                Vec3::from(v.normal).dot(n) < 0.999
            })
            .count();
        assert!(leaning * 10 > mesh.indices.len() / 3 * 7, "{leaning}");
    }

    #[test]
    fn the_sockets_are_sunk_where_the_skin_paints_them() {
        // In the skull's own space, the middle of a socket lies further back
        // than the bone round it.
        let mut art = Art::new(DENSITY);
        skull(&mut art, BONE);
        let [ex, ey, _, _] = skin::EYE;
        let depth_near = |x: f32, y: f32| {
            art.mesh
                .vertices
                .iter()
                .filter(|v| {
                    let p = Vec3::from(v.position);
                    (p.x - x).abs() < 0.006 && (p.y - y).abs() < 0.006 && p.z < -0.05
                })
                .map(|v| v.position[2])
                .fold(f32::MIN, f32::max)
        };
        let socket = depth_near(ex, ey);
        for rim in [depth_near(ex, ey + 0.024), depth_near(ex, ey - 0.022)] {
            assert!(socket > rim + 0.008, "socket {socket}, rim {rim}");
        }
    }

    #[test]
    fn the_triangle_counts() {
        let plain = build(Model::Skeleton).indices.len() / 3;
        let elite = build_elite(Model::Skeleton).unwrap().indices.len() / 3;
        assert!((1000..=1600).contains(&plain), "{plain}");
        assert!(elite - plain <= 160, "{}", elite - plain);
    }
}
