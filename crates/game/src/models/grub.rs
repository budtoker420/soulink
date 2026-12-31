//! The grub, and what marks its elites.
//!
//! A pale thing as thick as a man and as long, made to go through rock: a
//! sleeve of muscle in rings, each lapped over the next, dragging behind a
//! front third that it holds up off the floor. It has no face. Where one
//! would be are five plates of chipped horn, no two the same length, that
//! come open like a flower round a wet throat set with teeth all the way
//! down. It hauls itself on two short limbs that are mostly claw.
//!
//! Its body is cut at the grooves between its rings, and bends there
//! ([`GRUB_HINGES`]): each length has a plug of itself inside the one ahead,
//! so that no bend opens a gap.

use super::{skeleton::along_path, *};
use crate::textures::grub as skin;

/// Its hide and horn, untinted: the picture carries the colour.
const SKIN: Mat = Mat::new(layer::SKIN_GRUB, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_GRUB;
/// Where faces meet at less than this, its hide is rounded off.
const ROUND: f32 = 75.0;

/// A grub, reared up and questing.
pub(super) fn grub(art: &mut Art) {
    length(art, &TRUNK, 0, false);
    art.part(part::HEAD, head);
    for (i, spine) in [&BELLY[..], &HIND, &TAIL].into_iter().enumerate() {
        art.part(part::hinged(i), |art| {
            length(art, spine, 7 * (i + 1), true);
        });
    }
    art.part(part::hinged(2), tail);
    for i in 0..PETALS.len() {
        art.part(part::hinged(FIRST_PETAL + i), |art| petal(art, i));
    }
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
    }
    soil(art);
}

/// Its joints as modelled. Its waist is where it leaves the floor, and its
/// arms are the two claws.
pub(super) const GRUB: Joints = Joints {
    neck: Vec3::new(0.0, 0.582, -0.183),
    waist: Vec3::new(0.0, 0.168, 0.09),
    arms: [
        [
            Vec3::new(0.118, 0.42, -0.185),
            Vec3::new(0.212, 0.366, -0.268),
            Vec3::new(0.196, 0.262, -0.342),
        ],
        [
            Vec3::new(-0.118, 0.42, -0.185),
            Vec3::new(-0.212, 0.366, -0.268),
            Vec3::new(-0.196, 0.262, -0.342),
        ],
    ],
    legs: None,
};

/// The middle of a groove between two rings, and how thick it is there.
type Node = (Vec3, f32);

const fn node(y: f32, z: f32, r: f32) -> Node {
    (Vec3::new(0.0, y, z), r)
}

/// The middle of its body, groove by groove from the front, in the lengths
/// it is cut into.
const TRUNK: [Node; 6] = [
    node(0.59, -0.185, 0.122),
    node(0.512, -0.168, 0.141),
    node(0.42, -0.142, 0.158),
    node(0.318, -0.095, 0.17),
    node(0.222, -0.02, 0.174),
    node(0.168, 0.09, 0.17),
];
const BELLY: [Node; 3] = [
    node(0.168, 0.09, 0.17),
    node(0.158, 0.2, 0.166),
    node(0.148, 0.31, 0.157),
];
const HIND: [Node; 3] = [
    node(0.148, 0.31, 0.157),
    node(0.133, 0.415, 0.144),
    node(0.118, 0.51, 0.126),
];
const TAIL: [Node; 3] = [
    node(0.118, 0.51, 0.126),
    node(0.1, 0.592, 0.106),
    node(0.082, 0.66, 0.08),
];

/// The way its head points, up off that, and the middle of its mouth.
const AHEAD: Vec3 = Vec3::new(0.0, 0.196, -0.981);
const OVER: Vec3 = Vec3::new(0.0, 0.981, 0.196);
const MOUTH: Vec3 = Vec3::new(0.0, 0.66, -0.318);
/// How far out from there the plates of it are hinged.
const RIM: f32 = 0.098;

/// The plates of its mouth: how far round each is, in degrees from its
/// right up over the top; how long; how wide.
const PETALS: [[f32; 3]; 5] = [
    [84.0, 0.172, 1.0],
    [16.0, 0.15, 0.92],
    [159.0, 0.158, 1.04],
    [228.0, 0.122, 0.9],
    [301.0, 0.146, 1.0],
];
/// The first of its hinges that is one of them.
pub(super) const FIRST_PETAL: usize = 3;

/// Which way plate `i` lies from the middle of the mouth.
const fn petal_out(i: usize) -> Vec3 {
    // The sines and cosines of the turns in [`PETALS`], which cannot be
    // worked out here.
    const TURNS: [[f32; 2]; 5] = [
        [0.1045, 0.9945],
        [0.9613, 0.2756],
        [-0.9336, 0.3584],
        [-0.6691, -0.7431],
        [0.515, -0.8572],
    ];
    let [x, up] = TURNS[i];
    Vec3::new(x, up * OVER.y, up * OVER.z)
}

const fn petal_hinge(i: usize) -> Hinge {
    let out = petal_out(i);
    Hinge {
        on: Some(part::HEAD),
        at: Vec3::new(
            MOUTH.x + RIM * out.x,
            MOUTH.y + RIM * out.y,
            MOUTH.z + RIM * out.z,
        ),
    }
}

/// Where it bends beside its waist and neck: the three lengths of it that
/// lie along the floor, each on the one before, and the plates of its mouth.
pub(super) const GRUB_HINGES: [Hinge; 8] = [
    Hinge {
        on: None,
        at: BELLY[0].0,
    },
    Hinge {
        on: Some(part::hinged(0)),
        at: HIND[0].0,
    },
    Hinge {
        on: Some(part::hinged(1)),
        at: TAIL[0].0,
    },
    petal_hinge(0),
    petal_hinge(1),
    petal_hinge(2),
    petal_hinge(3),
    petal_hinge(4),
];

/// How many points there are round one of its rings.
const SIDES: usize = 10;
/// How far out each is, from the top of its back round by its right side:
/// a low keel, a heavy fold along either flank, and a belly flat on the
/// floor.
const SECTION: [f32; SIDES] = [1.0, 0.97, 0.98, 1.1, 0.96, 0.84, 0.94, 1.13, 1.0, 0.95];
/// One ring of it, from the groove before it: how far along, and how thick
/// against the grooves. It bulges, more behind than before.
const SWELLING: [(f32, f32); 3] = [(0.0, 0.86), (0.28, 1.05), (0.7, 1.11)];

/// Something of its own for each `i` and `k`, from -1 to 1.
fn lump(i: usize, k: usize) -> f32 {
    ((i * 37 + k * 71 + 11) as f32 * 2.399).sin()
}

/// Its way back and its way up (out of its back) where it runs along `way`.
fn frame(way: Vec3) -> (Vec3, Vec3) {
    let back = way.normalize();
    // Its back is behind it where it stands and over it where it lies.
    let hint = Vec3::new(0.0, 1.0, 1.0);
    (back, (hint - back * back.dot(hint)).normalize())
}

/// How it runs through node `i` of `spine`.
fn way_at(spine: &[Node], i: usize) -> Vec3 {
    let last = spine.len() - 1;
    (spine[(i + 1).min(last)].0 - spine[i.saturating_sub(1)].0).normalize()
}

/// A point of its hide: `k` of the way round (in [`SIDES`]) and `s` along
/// ring `i` of `spine`, `r` times as far out as the groove.
fn hide(spine: &[Node], i: usize, s: f32, k: f32, r: f32) -> Vec3 {
    let (a, b) = (spine[i], spine[i + 1]);
    let (_, up) = frame(way_at(spine, i).lerp(way_at(spine, i + 1), s));
    let turn = TAU * k / SIDES as f32;
    let (low, high) = (k.floor() as usize % SIDES, k.ceil() as usize % SIDES);
    let section = SECTION[low] + (SECTION[high] - SECTION[low]) * k.fract();
    let r = r * section * (a.1 + (b.1 - a.1) * s);
    let p = a.0.lerp(b.0, s) + Vec3::X * (r * turn.sin()) + up * (r * turn.cos());
    // Its belly lies flat along the floor.
    p.with_y(p.y.max(0.002))
}

/// Rings through `rows` of points, each running round it as [`hide`] does
/// and each behind the one before.
fn sleeve(art: &mut Art, rows: &[Vec<Vec3>]) {
    for w in rows.windows(2) {
        for k in 0..SIDES {
            let k1 = (k + 1) % SIDES;
            art.quad([w[1][k], w[1][k1], w[0][k1], w[0][k]], SKIN);
        }
    }
}

/// A length of it: its rings along `spine`, each in one of the four skins,
/// with the horn along their backs and the hooks round their lips. `seed`
/// makes its lumps its own, and `plugged` runs it on inside the one ahead.
fn length(art: &mut Art, spine: &[Node], seed: usize, plugged: bool) {
    for i in 0..spine.len() - 1 {
        let own = seed + i;
        let rect = skin::RINGS[own * 5 % skin::RINGS.len()];
        let row = |j: usize, s: f32, r: f32| -> Vec<Vec3> {
            // Grooves are shared with the ring next to them.
            let rough = if s > 0.0 { 0.045 } else { 0.0 };
            (0..SIDES)
                .map(|k| hide(spine, i, s, k as f32, r + rough * lump(3 * own + j, k)))
                .collect()
        };
        let mut rows: Vec<Vec<Vec3>> = Vec::new();
        if plugged && i == 0 {
            let (back, _) = frame(way_at(spine, 0));
            let mut plug = row(0, 0.0, 0.62);
            plug.iter_mut().for_each(|p| *p -= back * 0.075);
            rows.push(plug);
        }
        rows.extend(SWELLING.iter().enumerate().map(|(j, &(s, r))| row(j, s, r)));
        rows.push(row(0, 1.0, SWELLING[0].1));
        let (a, b) = (spine[i].0, spine[i + 1].0);
        let (_, up) = frame(b - a);
        art.smooth(ROUND, |art| {
            art.wrapped(L, rect, b, a, up, TAU, |art| sleeve(art, &rows));
        });
        scute(art, spine, i, own);
        hooks(art, spine, i, own);
    }
}

/// The horn over ring `i` of `spine`: a keeled plate a little off the
/// middle, its hind edge standing up off the next, chipped, and here and
/// there broken short.
fn scute(art: &mut Art, spine: &[Node], i: usize, own: usize) {
    let off = 0.42 * lump(own, 1);
    let wide = 1.25 + 0.3 * lump(own, 2);
    let back = if own % 4 == 2 { 0.7 } else { 1.12 };
    let at = |s: f32, k: f32, r: f32| hide(spine, i, s.min(1.0), (off + k + 10.0) % 10.0, r);
    let past = (spine[i + 1].0 - spine[i].0) * (back - 1.0f32).max(0.0);
    let front = [
        at(0.2, -0.8 * wide, 1.0),
        at(0.1, 0.0, 1.12),
        at(0.2, 0.8 * wide, 1.0),
    ];
    let chip = 0.07 * lump(own, 3);
    let hind = [
        at(back - 0.1 + chip, -wide, 1.16),
        at(back, 0.1, 1.34),
        at(back - 0.1 - chip, 0.85 * wide, 1.2),
    ]
    .map(|p| p + past);
    let under = [-wide, 0.1, 0.85 * wide].map(|k| at(back.min(0.95), k, 1.0));
    let (_, up) = frame(spine[i + 1].0 - spine[i].0);
    let middle = front[1].lerp(hind[1], 0.5);
    let along = hind[1] - front[1];
    let rect = skin::SCUTES[own % skin::SCUTES.len()];
    // Laid on from above, front edge at the top of the picture.
    art.projected(
        L,
        rect,
        middle - along * 0.55 - Vec3::X * 0.115,
        Vec3::X * 0.23,
        along * 1.1,
        |art| {
            art.quad([hind[0], hind[1], front[1], front[0]], SKIN);
            art.quad([hind[1], hind[2], front[2], front[1]], SKIN);
            // Its thickness, seen from behind.
            art.quad([under[0], under[1], hind[1], hind[0]], SKIN);
            art.quad([under[1], under[2], hind[2], hind[1]], SKIN);
            art.tri(front[2], hind[2], under[2], SKIN);
            art.tri(under[0], hind[0], front[0], SKIN);
        },
    );
    debug_assert!(up.y > -0.1);
}

/// Short hooks of horn round the lip of ring `i`, pointing back, which hold
/// in the hole it has made: more on the flanks than under it, some gone.
fn hooks(art: &mut Art, spine: &[Node], i: usize, own: usize) {
    for (j, k) in [2.1, 3.3, 6.8, 7.9].into_iter().enumerate() {
        if (own + 2 * j) % 4 == 0 {
            continue;
        }
        let k = k + 0.25 * lump(own, j);
        let root = hide(spine, i, 0.66, k, 1.06);
        let side = hide(spine, i, 0.66, (k + 0.35) % 10.0, 1.06) - root;
        let out = root - spine[i].0.lerp(spine[i + 1].0, 0.66);
        let back = (spine[i + 1].0 - spine[i].0).normalize();
        let tip = root + back * (0.055 + 0.012 * lump(own, j + 4)) + out * 0.26;
        spike(art, skin::CLAW, root, tip, side.length().min(0.017));
    }
}

/// A three-sided point of horn from `root` to `tip`, wearing `rect` along
/// it.
fn spike(art: &mut Art, rect: Rect, root: Vec3, tip: Vec3, r: f32) {
    let up = (tip - root).any_orthogonal_vector();
    along_path(art, L, rect, &[root, tip], up, |art| {
        art.revolve(
            kit::along(root, tip, 1.0, 1.0),
            &[(0.0, r), (1.0, 0.0)],
            3,
            0.0,
            false,
            SKIN,
        );
    });
}

/// The end of it: a blunt stump with two stiff horns to brace against the
/// rock with.
fn tail(art: &mut Art) {
    let [_, _, (end, r)] = TAIL;
    let rim: Vec<Vec3> = (0..SIDES)
        .map(|k| hide(&TAIL, 1, 1.0, k as f32, SWELLING[0].1))
        .collect();
    let stump = end + Vec3::new(0.0, -0.012, 0.042);
    art.smooth(ROUND, |art| {
        art.wrapped(L, skin::RINGS[1], stump, end, Vec3::Y, TAU, |art| {
            for k in 0..SIDES {
                art.tri(rim[(k + 1) % SIDES], rim[k], stump, SKIN);
            }
        });
    });
    for (x, up, long) in [(0.5, 0.35, 0.075), (-0.45, 0.45, 0.052)] {
        let root = end + Vec3::new(x * r, up * r, 0.01);
        let tip = root + Vec3::new(0.35 * x, 0.55, 1.0).normalize() * long;
        spike(art, skin::CLAW, root, tip, 0.02);
    }
}

/// A point round the mouth: `deg` round as [`PETALS`] have it, `r` out and
/// `ahead` of its middle.
fn round_mouth(deg: f32, r: f32, ahead: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    MOUTH + Vec3::X * (r * c) + OVER * (r * s) + AHEAD * ahead
}

/// The head, which is a collar round a hole: one more ring, a puckered lip,
/// and the throat, with its teeth in two rows pointing down it.
fn head(art: &mut Art) {
    let spine: [Node; 3] = [
        (MOUTH, 0.116),
        node(0.645, -0.255, 0.127),
        node(0.572, -0.172, 0.112),
    ];
    let row = |i: usize, s: f32, r: f32, seed: usize| -> Vec<Vec3> {
        (0..SIDES)
            .map(|k| hide(&spine, i, s, k as f32, r + 0.035 * lump(seed, k)))
            .collect()
    };
    let rows = [
        row(0, 0.0, 0.86, 41),
        row(0, 0.4, 1.12, 43),
        row(1, 0.0, 0.94, 44),
        row(1, 0.45, 1.08, 45),
        row(1, 1.0, 0.92, 46),
    ];
    let (rear, front) = (spine[2].0, MOUTH + AHEAD * 0.01);
    art.smooth(ROUND, |art| {
        art.wrapped(L, skin::COLLAR, rear, front, OVER, TAU, |art| {
            sleeve(art, &rows)
        });
    });
    // The throat, from the lip in and down. It faces inwards.
    let inner: Vec<Vec<Vec3>> = [(0.106, 0.012), (0.072, -0.05)]
        .iter()
        .map(|&(r, ahead)| {
            (0..SIDES)
                .map(|k| round_mouth(90.0 - 36.0 * k as f32, r, ahead))
                .collect()
        })
        .collect();
    art.smooth(ROUND, |art| {
        art.wrapped(
            L,
            skin::MAW,
            MOUTH - AHEAD * 0.12,
            MOUTH + AHEAD * 0.012,
            OVER,
            TAU,
            |art| {
                for w in inner.windows(2) {
                    for k in 0..SIDES {
                        let k1 = (k + 1) % SIDES;
                        art.quad([w[0][k], w[0][k1], w[1][k1], w[1][k]], SKIN);
                    }
                }
                let end = round_mouth(0.0, 0.0, -0.13);
                for k in 0..SIDES {
                    art.tri(inner[1][k], inner[1][(k + 1) % SIDES], end, SKIN);
                }
            },
        );
    });
    for i in 0..9 {
        let deg = 40.0 * i as f32 + 7.0 * lump(i, 5);
        let long = 0.042 + 0.012 * lump(i, 6);
        let root = round_mouth(deg, 0.09, -0.004);
        let tip = round_mouth(deg + 9.0, 0.09 - long, -0.034);
        spike(art, skin::TOOTH, root, tip, 0.0105);
    }
    for i in 0..6 {
        let deg = 60.0 * i as f32 + 20.0;
        let root = round_mouth(deg, 0.068, -0.05);
        let tip = round_mouth(deg + 12.0, 0.032, -0.088);
        spike(art, skin::TOOTH, root, tip, 0.009);
    }
}

/// Plate `i` of the mouth, shut: broad and keeled where it is hinged,
/// closing in to a blunt chipped edge like a pick's, wet within and set with
/// teeth that point back down the throat.
fn petal(art: &mut Art, i: usize) {
    let [_, long, wide] = PETALS[i];
    let out = petal_out(i);
    let side = AHEAD.cross(out);
    // How far along, how far out from the middle, and half how wide.
    let rows = [
        (-0.06, 0.106, 0.05),
        (0.3, 0.122, 0.064),
        (0.68, 0.088, 0.05),
        (1.0, 0.034, 0.02),
    ];
    let at = |j: usize, across: f32, lift: f32| {
        let (s, r, half) = rows[j];
        // No plate comes to a square end.
        let chip = if j == 3 {
            0.1 * lump(i, 8) * across
        } else {
            0.0
        };
        MOUTH + AHEAD * ((s + chip) * long) + out * (r + lift) + side * (across * half * wide)
    };
    let hinge = MOUTH + out * RIM;
    let tip = at(3, 0.0, 0.0);
    // Its edges turn in towards the throat.
    const EDGE: f32 = -0.02;
    const THICK: f32 = 0.017;
    along_path(
        art,
        L,
        skin::PETAL,
        &[hinge - AHEAD * 0.01, tip],
        side,
        |art| {
            for j in 0..3 {
                let (l, l1) = (at(j, -1.0, EDGE), at(j + 1, -1.0, 0.5 * EDGE));
                let (m, m1) = (at(j, 0.08, 0.008), at(j + 1, -0.05, 0.004));
                let (r, r1) = (at(j, 1.0, EDGE), at(j + 1, 1.0, 0.5 * EDGE));
                art.quad([m, m1, l1, l], SKIN);
                art.quad([r, r1, m1, m], SKIN);
            }
            // The broken end of it.
            let [l, m, r] = [(-1.0, 0.5 * EDGE), (-0.05, 0.004), (1.0, 0.5 * EDGE)]
                .map(|(across, lift)| at(3, across, lift));
            let inside = at(3, 0.0, -THICK);
            art.tri(m, inside, l, SKIN);
            art.tri(r, inside, m, SKIN);
        },
    );
    along_path(art, L, skin::PETAL_IN, &[hinge, tip], side, |art| {
        for j in 0..3 {
            let (l, l1) = (at(j, -1.0, EDGE), at(j + 1, -1.0, 0.5 * EDGE));
            let (m, m1) = (at(j, 0.0, -THICK), at(j + 1, 0.0, -THICK));
            let (r, r1) = (at(j, 1.0, EDGE), at(j + 1, 1.0, 0.5 * EDGE));
            art.quad([l, l1, m1, m], SKIN);
            art.quad([m, m1, r1, r], SKIN);
        }
    });
    for (n, (j, across)) in [(1, -0.72), (1, 0.7), (2, -0.6), (2, 0.55), (2, 0.0)]
        .into_iter()
        .enumerate()
    {
        let root = at(j, across, -0.6 * THICK + EDGE * across.abs() * 0.6);
        let size = 0.036 + 0.01 * lump(i, n);
        let tip = root - out * size - AHEAD * (0.5 * size);
        spike(art, skin::TOOTH, root, tip, 0.0085);
    }
}

/// One of the two claws it hauls itself on: a thick wrinkled stub, turned
/// out and down, that ends in a broad hook with a tine either side of it.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = GRUB.arms[side];
    let out = shoulder.x.signum();
    // The left one has been torn off short once, and healed.
    let (thick, long) = if out > 0.0 { (1.0, 1.0) } else { (0.9, 0.82) };
    art.part(part::arm(side), |art| {
        let root = shoulder - Vec3::new(0.05 * out, -0.006, -0.03);
        let path = [
            (root, 0.066 * thick, 0.062 * thick),
            (shoulder.lerp(elbow, 0.45), 0.058 * thick, 0.054 * thick),
            (elbow, 0.045 * thick, 0.043 * thick),
        ];
        stub(art, &path);
    });
    art.part(part::forearm(side), |art| {
        let end = elbow.lerp(wrist, 0.8);
        let path = [
            (elbow.lerp(wrist, -0.16), 0.038 * thick, 0.036 * thick),
            (elbow.lerp(wrist, 0.35), 0.052 * thick, 0.048 * thick),
            (end, 0.036 * thick, 0.034 * thick),
        ];
        stub(art, &path);
        let down = (wrist - elbow).normalize();
        let fore = Vec3::NEG_Z;
        // The hook: broad, bent forward and in under it.
        let hook = [
            end - down * 0.03,
            end + down * 0.03 * long + fore * 0.055,
            end + down * 0.085 * long + fore * 0.085,
            end + down * 0.165 * long + fore * 0.05,
        ];
        let claw = |art: &mut Art, points: &[Vec3], r: f32| {
            let last = points.len() - 1;
            let path: Vec<_> = points
                .iter()
                .enumerate()
                .map(|(i, &p)| {
                    let left = 1.0 - (i as f32 / last as f32).powi(2);
                    (p, 0.6 * r * left, r * left)
                })
                .collect();
            along_path(art, L, skin::CLAW, points, Vec3::X, |art| {
                art.sweep(&path, 4, 0.0, Vec3::NEG_Z, false, SKIN);
            });
        };
        claw(art, &hook, 0.047 * thick);
        for (way, reach) in [(1.0, 0.1), (-1.0, 0.075)] {
            let root = end - down * 0.012 + Vec3::X * (way * 0.022);
            let mid = root + down * 0.4 * reach + Vec3::X * (way * 0.034) + fore * 0.02;
            let tip = mid + down * 0.6 * reach + fore * 0.004;
            claw(art, &[root, mid, tip], 0.018);
        }
    });
}

/// A stub of an arm along `path`, wrapped in its own skin.
fn stub(art: &mut Art, path: &[(Vec3, f32, f32)]) {
    let (a, b) = (path[path.len() - 1].0, path[0].0);
    art.smooth(ROUND, |art| {
        art.wrapped(L, skin::LIMB, a, b, Vec3::NEG_Z, TAU, |art| {
            art.sweep(path, 7, 0.2, Vec3::NEG_Z, false, SKIN);
        });
    });
}

/// What it has brought up with it: clods stuck in its folds, and roots torn
/// off in passing that trail from its hooks.
fn soil(art: &mut Art) {
    let clod = |art: &mut Art, at: Vec3, r: f32, turn: f32| {
        let xf = Affine3A::from_scale_rotation_translation(
            Vec3::new(1.2 * r, 0.8 * r, r),
            Quat::from_rotation_y(turn) * Quat::from_rotation_x(0.5 * turn),
            at,
        );
        art.wrapped(
            L,
            skin::CLOD,
            at - Vec3::Y * r,
            at + Vec3::Y * r,
            Vec3::Z,
            TAU,
            |art| art.ball_xf(xf, 5, 3, SKIN),
        );
    };
    let root = |art: &mut Art, path: [Vec3; 3], wide: f32| {
        along_path(art, L, skin::ROOT, &path, Vec3::Z, |art| {
            for w in path.windows(2) {
                let half = Vec3::new(0.3, 0.0, 1.0).normalize() * (0.5 * wide);
                art.sheet(
                    &[w[0] - half, w[1] - half, w[1] + half, w[0] + half],
                    SKIN,
                    SKIN,
                );
            }
        });
    };
    clod(art, hide(&TRUNK, 3, 0.05, 1.7, 1.06), 0.034, 0.6);
    clod(art, hide(&TRUNK, 2, 0.02, 8.4, 1.05), 0.026, 2.1);
    let from = hide(&TRUNK, 2, 0.8, 2.7, 1.1);
    root(
        art,
        [
            from,
            from + Vec3::new(0.022, -0.075, 0.015),
            from + Vec3::new(0.012, -0.165, 0.03),
        ],
        0.017,
    );
    art.part(part::hinged(0), |art| {
        clod(art, hide(&BELLY, 1, 0.03, 8.8, 1.08), 0.036, 1.2);
        let from = hide(&BELLY, 0, 0.8, 7.6, 1.1);
        root(
            art,
            [
                from,
                from + Vec3::new(-0.03, -0.05, 0.02),
                from + Vec3::new(-0.045, -0.1, 0.06),
            ],
            0.016,
        );
    });
    art.part(part::hinged(1), |art| {
        clod(art, hide(&HIND, 1, 0.04, 1.4, 1.06), 0.028, 2.6);
    });
}

/// A piece of the floor it has broken: five-cornered, its top worn as the
/// Caves' floor is and its sides raw earth and stone.
pub(super) fn floor_piece(art: &mut Art) {
    const TOP: Mat = Mat::new(layer::CAVE_FLOORS[0], 1.0, 1.0, 1.0);
    const SIDE: Mat = Mat::new(layer::CAVE_FLOORS[1], 0.4, 0.34, 0.27);
    let outline = [
        (0.0, -0.145),
        (0.135, -0.05),
        (0.095, 0.115),
        (-0.06, 0.14),
        (-0.142, -0.02),
    ];
    // Narrower below, so that the broken edges are seen from above.
    let ring = |y: f32, r: f32| outline.map(|(x, z): (f32, f32)| Vec3::new(r * x, y, r * z));
    let (top, foot) = (ring(0.0, 1.0), ring(-0.16, 0.72));
    for i in 1..4 {
        art.tri(top[0], top[i + 1], top[i], TOP);
    }
    for i in 0..5 {
        let next = (i + 1) % 5;
        art.quad([foot[next], foot[i], top[i], top[next]], SIDE);
    }
}

/// What marks an elite: old horn that has never stopped growing, standing
/// up round the collar in a broken crown, with ore grown into the roots of
/// it.
pub(super) fn grub_elite_gear(art: &mut Art) {
    art.part(part::HEAD, |art| {
        for (deg, long, wide) in [
            (90.0, 0.15, 0.032),
            (57.0, 0.1, 0.028),
            (126.0, 0.125, 0.03),
            (22.0, 0.115, 0.027),
            (165.0, 0.07, 0.027),
        ] {
            let root = round_mouth(deg, 0.108, -0.035);
            let out = (round_mouth(deg, 1.0, 0.0) - MOUTH).normalize();
            let mid = root + (out - AHEAD * 0.25) * (0.75 * long);
            let tip = mid + (out * 0.9 - AHEAD * 0.6) * (0.7 * long);
            let path = [
                (root, wide, wide),
                (mid, 0.7 * wide, 0.62 * wide),
                (tip, 0.004, 0.004),
            ];
            along_path(art, L, skin::HORN, &[root, mid, tip], Vec3::X, |art| {
                art.sweep(&path, 4, 0.4, Vec3::X, true, SKIN);
            });
        }
        for (deg, r) in [(74.0, 0.028), (108.0, 0.024), (40.0, 0.021), (146.0, 0.026)] {
            let at = round_mouth(deg, 0.118, -0.045);
            let xf = Affine3A::from_scale_rotation_translation(
                Vec3::new(r, 1.2 * r, 0.9 * r),
                Quat::from_rotation_z(deg) * Quat::from_rotation_x(1.0),
                at,
            );
            art.projected(
                L,
                skin::ORE,
                at + Vec3::new(r, r, 0.0),
                Vec3::X * (-2.0 * r),
                Vec3::Y * (-2.0 * r),
                |art| art.ball_xf(xf, 4, 2, SKIN),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_plates_are_hinged_where_they_are_modelled() {
        for (i, [deg, ..]) in PETALS.into_iter().enumerate() {
            let out = (round_mouth(deg, 1.0, 0.0) - MOUTH).normalize();
            assert!(out.distance(petal_out(i)) < 2e-3, "{i}: {out}");
        }
        assert!((AHEAD.length() - 1.0).abs() < 1e-3 && AHEAD.dot(OVER).abs() < 1e-3);
    }

    #[test]
    fn its_lengths_run_on_from_one_another_with_no_gap() {
        let ends = [&TRUNK[..], &BELLY, &HIND, &TAIL];
        for w in ends.windows(2) {
            assert_eq!(w[0].last(), w[1].first());
        }
        for (i, spine) in ends[1..].iter().enumerate() {
            assert_eq!(GRUB_HINGES[i].at, spine[0].0);
            // Each reaches in under the lip of the one ahead.
            let mesh = build_parts(Model::Grub, false).unwrap();
            let first = mesh[part::hinged(i)]
                .vertices
                .iter()
                .map(|v| v.position[2])
                .fold(f32::MAX, f32::min);
            assert!(first < spine[0].0.z - 0.04, "{i}: {first}");
        }
    }

    #[test]
    fn it_is_all_mouth_ahead_and_drags_a_man_s_length_behind_it() {
        let (lo, hi) = bounds(Model::Grub);
        assert!(hi.y > 0.75 && hi.y < 0.86, "{hi}");
        assert!(
            hi.z > 0.62 && lo.z < -0.42 && hi.z - lo.z > 1.05,
            "{lo} {hi}"
        );
        // Its middle, across, is as thick as a man.
        assert!(hi.x < 0.32 && lo.x > -0.32, "{lo} {hi}");
    }
}
