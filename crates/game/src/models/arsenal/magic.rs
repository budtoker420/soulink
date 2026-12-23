//! The staves and the wands. Each holds a crystal, as every caster's
//! weapon does, and each holds it its own way.

use super::*;
use crate::textures::arsenal::{HORN, RUNES, SCALES, SKULL};

/// A turned metal part up the Y axis.
fn turned_metal(art: &mut Art, profile: &[(f32, f32)], sides: usize, m: Mat) {
    art.smooth(55.0, |a| {
        a.revolve(ID, profile, sides, PI / sides as f32, false, m);
    });
}

/// A staff's shaft of rough wood from its iron foot, straight through the
/// grip and wandering above it, through `(y, x, z, radius)`.
fn limb(art: &mut Art, above: &[(f32, f32, f32, f32)], m: Mat) {
    let mut path: Vec<_> = vec![
        (Vec3::Y * -0.235, 0.0175, 0.0175),
        (Vec3::Y * -0.1, 0.0192, 0.0192),
        (Vec3::Y * 0.1, 0.0192, 0.0192),
    ];
    path.extend(
        above
            .iter()
            .map(|&(y, x, z, r)| (Vec3::new(x, y, z), r, 1.04 * r)),
    );
    barked(art, &path, 8, m);
    butt(art, ID, -0.25, 0.0185);
    grip(art, ID, -0.07, 0.07, 0.0222);
}

/// "Stave": a squared timber with a column of runes cut down it and iron
/// at every joint, forked at the head like a tuning fork round a hanging
/// crystal. About 1.1 long.
pub(super) fn stave(art: &mut Art) {
    let (iron, wire) = (art.fitting(HEAD), art.fitting(GOLD));
    // The timber: square, its corners just off, the runes on both flats.
    let square = |art: &mut Art, y0: f32, y1: f32, h0: f32, h1: f32| {
        let first = art.mesh.vertices.len();
        art.taper(
            ID,
            y0,
            Vec2::new(0.8 * h0, h0),
            y1,
            Vec2::new(0.8 * h1, h1),
            OWN,
        );
        for v in &mut art.mesh.vertices[first..] {
            let (p, n) = (Vec3::from(v.position), Vec3::from(v.normal));
            let side = if n.x.abs() > 0.5 {
                // The runes stand the right way up whichever side is seen.
                0.5 - n.x.signum() * 0.5 * p.z.signum()
            } else {
                0.12 + 0.02 * p.x.signum()
            };
            v.uv = RUNES.uv(side, (0.62 - p.y) / 0.38);
        }
    };
    turned(art, ID, &[(-0.235, 0.0178), (0.13, 0.0178)], false, OAK);
    butt(art, ID, -0.25, 0.0178);
    grip(art, ID, -0.07, 0.07, 0.0205);
    square(art, 0.12, 0.62, 0.0225, 0.0255);
    for (y, h) in [(0.1, 0.0258), (0.605, 0.0292)] {
        art.cuboid(Vec3::Y * (y + 0.0125), Vec3::new(0.86 * h, 0.0125, h), iron);
    }
    // The fork, its tines shod.
    for s in [-1.0f32, 1.0] {
        let p = |y: f32, z: f32| Vec3::new(0.0, y, z * s);
        let tine = [
            (p(0.625, 0.01), 0.0155, 0.0155),
            (p(0.655, 0.036), 0.0145, 0.0145),
            (p(0.7, 0.054), 0.0135, 0.0135),
            (p(0.79, 0.055), 0.0125, 0.0125),
            (p(0.845, 0.047), 0.0115, 0.0115),
        ];
        art.with_grain(Vec3::Y, |a| a.sweep(&tine, 4, PI / 4.0, Vec3::X, true, OAK));
        let shoe = [
            (p(0.835, 0.0492), 0.0162, 0.0162),
            (p(0.862, 0.0445), 0.0155, 0.0155),
            (p(0.905, 0.034), 0.0, 0.0),
        ];
        art.sweep(&shoe, 4, PI / 4.0, Vec3::X, true, iron);
        // Wires that hold the crystal between them.
        for (y, to) in [(0.7, 0.722), (0.812, 0.79)] {
            art.beam(
                p(y, 0.05),
                p(to, 0.016),
                Vec2::splat(0.0024),
                Vec2::splat(0.0024),
                wire,
            );
        }
    }
    crystal(art, Vec3::Y * 0.678, Vec3::Y * 0.845, 0.0315);
    // A better one's crystal does not only hang: it stands in a cup on a
    // stem of the wire's metal.
    if art.jewelled() {
        turned_metal(
            art,
            &[
                (0.626, 0.0062),
                (0.66, 0.0045),
                (0.672, 0.0092),
                (0.692, 0.0098),
            ],
            6,
            wire,
        );
    }
    // A legendary one's column of runes runs between two threads of inlay.
    for z in [-0.86f32, 0.86] {
        let at = |y: f32| {
            let h = 0.0225 + 0.003 * (y - 0.12) / 0.5;
            (Vec3::new(0.0, y, z * h), 0.8 * h)
        };
        thread(art, &[at(0.13), at(0.6)], 0.002);
    }
}

/// A crook: a shepherd's staff bent round at its head into a hook, with a
/// crystal in a cage of wire hung in the bend. About 1.12 long.
pub(super) fn crook(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let pale = Mat::new(layer::WOOD, 0.92, 0.8, 0.7);
    turned(art, ID, &[(-0.235, 0.0178), (0.56, 0.0172)], false, pale);
    butt(art, ID, -0.25, 0.0178);
    grip(art, ID, -0.07, 0.07, 0.0205);
    // The bend: up, over towards the front and back in under itself, with
    // the tip turned out as a crook's is.
    let bend: Vec<_> = [
        (0.55, 0.0, 0.0172),
        (0.64, 0.006, 0.0172),
        (0.73, 0.026, 0.0168),
        (0.805, 0.034, 0.0164),
        (0.87, 0.012, 0.016),
        (0.902, -0.037, 0.0155),
        (0.886, -0.09, 0.015),
        (0.838, -0.12, 0.0145),
        (0.782, -0.113, 0.014),
        (0.746, -0.09, 0.0138),
        (0.728, -0.103, 0.0145),
        (0.722, -0.122, 0.0),
    ]
    .into_iter()
    .map(|(y, z, r)| (Vec3::new(0.0, y, z), r, r))
    .collect();
    art.smooth(75.0, |a| {
        a.with_grain(Vec3::Y, |a| a.sweep(&bend, 7, 0.0, Vec3::X, false, pale));
    });
    corded(art, 0.5, 0.56, 0.0192, Vec3::new(0.5, 0.56, 0.42));
    hooped(art, ID, 0.585, 0.6, 0.02, brass);
    // The crystal hangs plumb in the hook.
    let z = -0.04;
    link(
        art,
        Vec3::new(0.0, 0.876, z),
        Vec3::Y,
        true,
        Vec2::new(0.0085, 0.013),
        (0.0028, 6),
        brass,
    );
    art.lathe(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, z)),
        &[(0.846, 0.013), (0.852, 0.0145), (0.866, 0.0055)],
        6,
        0.0,
        brass,
    );
    crystal(
        art,
        Vec3::new(0.0, 0.856, z),
        Vec3::new(0.0, 0.736, z),
        0.0265,
    );
    // A better one's crystal hangs in a cage of the same wire, drawn in
    // under its point.
    if art.jewelled() {
        for k in 0..3 {
            let a = PI / 2.0 + TAU * k as f32 / 3.0;
            let out = Vec3::new(a.sin(), 0.0, -a.cos());
            let at = |y: f32, r: f32| Vec3::new(0.0, y, z) + out * r;
            let wire = [
                (at(0.86, 0.0075), 0.0022, 0.0022),
                (at(0.82, 0.0288), 0.0022, 0.0022),
                (at(0.786, 0.0262), 0.0022, 0.0022),
                (at(0.727, 0.0), 0.0024, 0.0024),
            ];
            art.sweep(&wire, 3, 0.0, Vec3::Y.cross(out), true, brass);
        }
    }
    // A better one has a second ring lower down, and a legendary one is
    // lettered from there up to its cord.
    fine_band(art, 0.33, 0.349, 0.0208);
    letters(
        art,
        (Vec3::Y * 0.359, 0.0162),
        (Vec3::Y * 0.485, 0.0161),
        0.0115,
        6,
    );
}

/// A crosier: a bishop's staff, its head a whole turn and a half of gilt
/// curling in on a crystal, over a jewelled knop. About 1.15 long.
pub(super) fn crosier(art: &mut Art) {
    let gold = art.fitting(GOLD);
    turned(
        art,
        ID,
        &[(-0.235, 0.0172), (0.56, 0.0165)],
        false,
        Mat::new(layer::WOOD, 0.5, 0.36, 0.36),
    );
    butt(art, ID, -0.25, 0.0172);
    grip(art, ID, -0.07, 0.07, 0.0202);
    for y in [0.2, 0.38] {
        hooped(art, ID, y, y + 0.018, 0.02, gold);
    }
    gilded(
        art,
        &[
            (0.53, 0.0175),
            (0.54, 0.0225),
            (0.572, 0.0205),
            (0.592, 0.036),
            (0.612, 0.0385),
            (0.632, 0.034),
            (0.648, 0.0165),
            (0.655, 0.0165),
        ],
    );
    // The volute, thinning as it turns in.
    let eye = Vec2::new(-0.034, 0.812);
    let mut path = vec![
        (Vec3::new(0.0, 0.648, 0.0), 0.0142, 0.0142),
        (Vec3::new(0.0, 0.7, 0.012), 0.0142, 0.0142),
        (Vec3::new(0.0, 0.752, 0.036), 0.0142, 0.0142),
    ];
    const STEPS: usize = 12;
    for i in 0..=STEPS {
        let u = i as f32 / STEPS as f32;
        let a = -0.32 + u * 1.38 * TAU;
        let r = 0.09 * (1.0 - u) + 0.036 * u;
        let thick = 0.0142 - 0.0072 * u;
        let p = eye + r * Vec2::new(a.cos(), a.sin());
        path.push((Vec3::new(0.0, p.y, p.x), thick, thick));
    }
    skinned(art, &path, 6, Vec3::X, GILT, (0.18, 0.82), OWN);
    // Leaves budding off its outer turn.
    for deg in [25.0f32, 75.0, 125.0, 175.0] {
        let a = deg.to_radians();
        let out = Vec3::new(0.0, a.sin(), a.cos());
        let r = 0.09 - 0.054 * (a + 0.32) / (1.38 * TAU);
        let foot = Vec3::new(0.0, eye.y, eye.x) + out * (r + 0.008);
        let lean = Vec3::new(0.0, a.cos(), -a.sin());
        spike(art, foot, foot + out * 0.02 + lean * 0.014, 0.0085, gold);
    }
    let c = Vec3::new(0.0, eye.y, eye.x);
    cut_crystal(
        art,
        Affine3A::from_translation(c),
        &[
            (-0.031, 0.0),
            (-0.008, 0.0262),
            (0.012, 0.0262),
            (0.033, 0.0),
        ],
        6,
        PI / 6.0,
    );
    // A legendary one is lettered between its two rings.
    letters(
        art,
        (Vec3::Y * 0.2285, 0.0158),
        (Vec3::Y * 0.3585, 0.0155),
        0.0117,
        6,
    );
}

/// "Gnarlroot": a root torn up whole, knotted and forked, its arms
/// reaching like a dead tree's, with crystals growing through the wood
/// where it splits. About 1.15 long.
pub(super) fn gnarlroot(art: &mut Art) {
    let wood = Mat {
        tint: Vec3::new(1.02, 0.98, 0.95),
        ..OWN
    };
    limb(
        art,
        &[
            (0.2, 0.004, -0.006, 0.0235),
            (0.3, -0.006, 0.012, 0.0205),
            (0.4, 0.006, -0.01, 0.0265),
            (0.5, -0.004, 0.008, 0.0255),
            (0.585, 0.0, 0.0, 0.0365),
            (0.64, 0.0, 0.0, 0.0345),
        ],
        wood,
    );
    // Four arms, no two alike, each elbowed where it changed its mind.
    let arms: [[(f32, f32, f32, f32); 5]; 4] = [
        [
            (0.61, 0.0, -0.018, 0.0235),
            (0.668, 0.006, -0.064, 0.0185),
            (0.735, 0.0, -0.07, 0.0148),
            (0.79, -0.006, -0.112, 0.0098),
            (0.862, 0.0, -0.122, 0.0),
        ],
        [
            (0.61, 0.0, 0.018, 0.0235),
            (0.67, -0.006, 0.056, 0.0195),
            (0.752, 0.004, 0.052, 0.0158),
            (0.83, 0.0, 0.092, 0.0102),
            (0.925, 0.004, 0.072, 0.0),
        ],
        [
            (0.61, 0.016, 0.0, 0.0195),
            (0.69, 0.044, 0.014, 0.0145),
            (0.76, 0.036, -0.004, 0.0112),
            (0.82, 0.052, -0.014, 0.0072),
            (0.87, 0.034, -0.026, 0.0),
        ],
        [
            (0.61, -0.016, 0.0, 0.0195),
            (0.68, -0.042, -0.016, 0.0148),
            (0.745, -0.038, 0.006, 0.0112),
            (0.8, -0.052, 0.02, 0.0072),
            (0.86, -0.036, 0.034, 0.0),
        ],
    ];
    for arm in arms {
        let path: Vec<_> = arm
            .into_iter()
            .map(|(y, x, z, r)| (Vec3::new(x, y, z), r, r))
            .collect();
        barked(art, &path, 6, wood);
    }
    // Twigs.
    for (a, b, r) in [
        (
            Vec3::new(0.0, 0.735, -0.07),
            Vec3::new(0.006, 0.81, -0.056),
            0.0085,
        ),
        (
            Vec3::new(0.0, 0.79, 0.074),
            Vec3::new(-0.004, 0.822, 0.13),
            0.0085,
        ),
        (
            Vec3::new(0.0, 0.4, -0.012),
            Vec3::new(0.006, 0.452, -0.056),
            0.0105,
        ),
        (
            Vec3::new(0.0, 0.31, 0.012),
            Vec3::new(0.0, 0.35, 0.052),
            0.0098,
        ),
    ] {
        barked(art, &[(a, r, r), (b, 0.0, 0.0)], 4, wood);
    }
    // The great crystal in the fork, and two small ones breaking out of
    // the bole.
    crystal(art, Vec3::Y * 0.632, Vec3::Y * 0.83, 0.0335);
    crystal(
        art,
        Vec3::new(0.012, 0.565, -0.015),
        Vec3::new(0.026, 0.618, -0.066),
        0.013,
    );
    crystal(
        art,
        Vec3::new(-0.01, 0.52, 0.01),
        Vec3::new(-0.018, 0.566, 0.058),
        0.011,
    );
    // A better one's small crystals are set in the wood with a claw of metal
    // round each.
    if art.jewelled() {
        let claw = art.fitting(HEAD);
        for (foot, tip, r) in [
            (
                Vec3::new(0.012, 0.565, -0.015),
                Vec3::new(0.026, 0.618, -0.066),
                0.0138,
            ),
            (
                Vec3::new(-0.01, 0.52, 0.01),
                Vec3::new(-0.018, 0.566, 0.058),
                0.0118,
            ),
        ] {
            art.revolve(
                along(foot, tip, r, r),
                &[(0.18, 1.12), (0.36, 1.05), (0.42, 0.86)],
                6,
                PI / 6.0,
                false,
                claw,
            );
        }
    }
    // It is ringed over the grip too, and a legendary one is lettered up its
    // straightest length.
    if art.jewelled() {
        fine_band(art, 0.084, 0.104, 0.0238);
    }
    letters(
        art,
        (Vec3::new(0.0028, 0.211, -0.0038), 0.0216),
        (Vec3::new(-0.005, 0.292, 0.0106), 0.0195),
        0.0108,
        4,
    );
}

/// "Deathshead": a horned skull on a staff strung with the bones of its
/// neck, a crystal lit inside it that shows at the eyes and over the
/// crown. About 1.12 long.
pub(super) fn deathshead(art: &mut Art) {
    turned(
        art,
        ID,
        &[(-0.235, 0.0172), (0.6, 0.0162)],
        false,
        Mat::new(layer::WOOD, 0.44, 0.38, 0.4),
    );
    butt(art, ID, -0.25, 0.0172);
    grip(art, ID, -0.07, 0.07, 0.0202);
    // The neck: two bones threaded on the shaft.
    for (k, y) in [0.514f32, 0.566].into_iter().enumerate() {
        let r = 0.0285 - 0.0015 * k as f32;
        turned_metal(
            art,
            &[
                (y, 0.0165),
                (y + 0.008, r),
                (y + 0.024, 0.94 * r),
                (y + 0.034, 0.0165),
            ],
            7,
            IVORY,
        );
        spike(
            art,
            Vec3::new(0.0, y + 0.018, 0.02),
            Vec3::new(0.0, y + 0.006, 0.052),
            0.0105,
            IVORY,
        );
    }
    // The skull, its face to the front (-Z) wearing the painted one: rings
    // across it from the face back, `(z, foot, crown, half width)`.
    let bone = Mat::new(layer::BONE, 0.72, 0.7, 0.7);
    let ringed = |art: &mut Art, rings: &[(f32, f32, f32, f32)]| {
        const N: usize = 8;
        let ring = |&(z, y0, y1, w): &(f32, f32, f32, f32)| -> [Vec3; N] {
            std::array::from_fn(|k| {
                let a = TAU * (k as f32 + 0.5) / N as f32;
                let y = (y0 + y1) / 2.0 + (y1 - y0) / 2.0 * a.sin();
                Vec3::new(w * a.cos(), y, z)
            })
        };
        let rings: Vec<[Vec3; N]> = rings.iter().map(ring).collect();
        art.smooth(50.0, |art| {
            for w in rings.windows(2) {
                for k in 0..N {
                    let j = (k + 1) % N;
                    art.quad([w[0][k], w[0][j], w[1][j], w[1][k]], bone);
                }
            }
            let (face, back) = (&rings[0], &rings[rings.len() - 1]);
            for k in 1..N - 1 {
                art.tri(face[0], face[k + 1], face[k], bone);
                art.tri(back[0], back[k], back[k + 1], bone);
            }
        });
    };
    let first = art.mesh.vertices.len();
    ringed(
        art,
        &[
            (-0.07, 0.636, 0.752, 0.037),
            (-0.06, 0.63, 0.784, 0.048),
            (-0.026, 0.64, 0.81, 0.058),
            (0.018, 0.662, 0.816, 0.061),
            (0.056, 0.684, 0.796, 0.048),
            (0.076, 0.712, 0.768, 0.026),
        ],
    );
    for v in &mut art.mesh.vertices[first..] {
        if v.normal[2] < -0.4 {
            let [x, y, _] = v.position;
            v.layer = layer::ARSENAL;
            v.uv = SKULL.uv(0.5 - x / 0.104, (0.808 - y) / 0.178);
        }
    }
    // Eyes lit from within, deep in the painted sockets.
    art.mirrored(|a| {
        cut_crystal(
            a,
            along(
                Vec3::new(0.0225, 0.722, -0.0685),
                Vec3::new(0.0225, 0.722, -0.08),
                1.0,
                1.0,
            ),
            &[(0.0, 0.0105), (1.0, 0.0)],
            5,
            0.0,
        );
    });
    // The jaw, dropped open: a chin, and a branch up to each ear.
    ringed(
        art,
        &[
            (-0.066, 0.598, 0.622, 0.022),
            (-0.056, 0.592, 0.628, 0.032),
            (-0.022, 0.604, 0.63, 0.036),
        ],
    );
    art.mirrored(|a| {
        a.beam(
            Vec3::new(0.034, 0.612, -0.036),
            Vec3::new(0.05, 0.69, 0.004),
            Vec2::new(0.0055, 0.0135),
            Vec2::new(0.005, 0.0125),
            bone,
        );
    });
    // A ram's horns, curling back, down and round.
    art.mirrored(|a| {
        let horn: Vec<_> = [
            (0.04, 0.772, -0.012, 0.0205),
            (0.066, 0.812, 0.018, 0.0195),
            (0.084, 0.815, 0.062, 0.0172),
            (0.092, 0.773, 0.094, 0.0145),
            (0.096, 0.718, 0.088, 0.0112),
            (0.101, 0.694, 0.05, 0.0075),
            (0.108, 0.708, 0.018, 0.0),
        ]
        .into_iter()
        .map(|(x, y, z, r)| (Vec3::new(x, y, z), r, r))
        .collect();
        skinned(a, &horn, 5, Vec3::X, HORN, (0.0, 1.0), OWN);
    });
    // And the crystal itself, standing out of the crown.
    crystal(
        art,
        Vec3::new(0.0, 0.775, 0.012),
        Vec3::new(0.0, 0.915, 0.03),
        0.027,
    );
    // A better one has a ring below the bones of its neck with a stone in it,
    // and a legendary one is lettered from there up to them.
    if art.jewelled() {
        fine_band(art, 0.347, 0.369, 0.0208);
        set_stones(art, Vec3::new(0.0196, 0.358, 0.0), 0.0068, false);
    }
    letters(
        art,
        (Vec3::Y * 0.38, 0.0155),
        (Vec3::Y * 0.507, 0.0153),
        0.0115,
        6,
    );
}

// ---------------------------------------------------------------------------
// The wands.

/// The bound grip every wand is held by.
fn wand_grip(art: &mut Art, r: f32) {
    bound_grip(
        art,
        ID,
        &[(-0.055, 0.9 * r), (0.0, r), (0.056, 0.9 * r)],
        8,
        SWORD_GRIP,
    );
}

/// A rod: a straight bar of black iron ringed with brass, finned at the
/// head like a small mace, a crystal standing in the fins. About 0.45 long.
pub(super) fn rod(art: &mut Art) {
    let brass = art.fitting(GOLD);
    turned_metal(
        art,
        &[
            (-0.09, 0.0),
            (-0.088, 0.0095),
            (-0.076, 0.0148),
            (-0.062, 0.0148),
            (-0.053, 0.0095),
        ],
        8,
        brass,
    );
    wand_grip(art, 0.0122);
    turned_metal(
        art,
        &[
            (0.054, 0.0125),
            (0.058, 0.0155),
            (0.07, 0.0155),
            (0.074, 0.0125),
        ],
        8,
        brass,
    );
    art.revolve(ID, &[(0.07, 0.0112), (0.27, 0.0112)], 6, 0.0, false, HEAD);
    for y in [0.122, 0.178, 0.234] {
        hooped(art, ID, y, y + 0.013, 0.0145, brass);
    }
    turned_metal(
        art,
        &[
            (0.262, 0.0118),
            (0.272, 0.0215),
            (0.284, 0.0215),
            (0.292, 0.0145),
        ],
        8,
        brass,
    );
    for k in 0..4 {
        art.plate(
            Affine3A::from_rotation_y(TAU * k as f32 / 4.0),
            &[
                [(-0.02, 0.398, 0.0006), (-0.016, 0.392, 0.0028)],
                [(-0.039, 0.362, 0.0014), (-0.0205, 0.358, 0.0036)],
                [(-0.041, 0.322, 0.0014), (-0.0205, 0.324, 0.0036)],
                [(-0.024, 0.288, 0.001), (-0.0085, 0.288, 0.0034)],
            ],
            &[HEAD],
            true,
        );
    }
    crystal(art, Vec3::Y * 0.284, Vec3::Y * 0.412, 0.0205);
    crystal_pin(art, Vec3::Y * 0.284, Vec3::Y * 0.412, 0.0205);
    // A legendary one is lettered on the flats between its rings.
    for y in [0.077, 0.1385, 0.1945] {
        letters(
            art,
            (Vec3::Y * y, 0.0098),
            (Vec3::Y * (y + 0.04), 0.0098),
            0.0108,
            2,
        );
    }
}

/// A sceptre: gilt from end to end, a jewelled knop, and a crown of leaves
/// round an orb of crystal under a little spire. About 0.45 long.
pub(super) fn sceptre(art: &mut Art) {
    let gold = art.fitting(GOLD);
    turned_metal(
        art,
        &[
            (-0.108, 0.0),
            (-0.105, 0.0095),
            (-0.092, 0.0195),
            (-0.076, 0.0195),
            (-0.062, 0.0105),
            (-0.053, 0.0108),
        ],
        8,
        gold,
    );
    wand_grip(art, 0.0118);
    // The stem, engraved, swelling at two knops.
    gilded(
        art,
        &[
            (0.052, 0.0105),
            (0.062, 0.0195),
            (0.078, 0.0195),
            (0.088, 0.0098),
        ],
    );
    gilded(art, &[(0.086, 0.0102), (0.15, 0.0092), (0.212, 0.0098)]);
    gilded(
        art,
        &[
            (0.21, 0.0098),
            (0.234, 0.0245),
            (0.258, 0.0165),
            (0.27, 0.0205),
            (0.284, 0.0335),
            (0.289, 0.0335),
        ],
    );
    turned_metal(art, &[(0.2888, 0.0335), (0.289, 0.0)], 8, gold);
    // The crown's leaves, standing round the orb and leaning out.
    for k in 0..6 {
        let a = TAU * (k as f32 + 0.5) / 6.0;
        let turn = Affine3A::from_rotation_y(a);
        art.transformed(turn, |art| {
            let leaf = [
                (Vec3::new(0.0, 0.284, -0.029), 0.0125, 0.0024),
                (Vec3::new(0.0, 0.314, -0.0395), 0.0105, 0.0024),
                (Vec3::new(0.0, 0.342, -0.0515), 0.0, 0.0),
            ];
            art.sweep(&leaf, 4, 0.0, Vec3::Z, false, gold);
        });
    }
    art.smooth(30.0, |a| {
        cut_crystal(
            a,
            ID,
            &[
                (0.286, 0.0),
                (0.297, 0.0235),
                (0.322, 0.0325),
                (0.347, 0.0235),
                (0.359, 0.0),
            ],
            6,
            0.0,
        );
    });
    turned_metal(
        art,
        &[
            (0.35, 0.0),
            (0.352, 0.0145),
            (0.362, 0.0095),
            (0.372, 0.0128),
            (0.388, 0.0065),
            (0.424, 0.0),
        ],
        6,
        gold,
    );
    // A legendary one is lettered up the stem.
    letters(
        art,
        (Vec3::Y * 0.095, 0.0094),
        (Vec3::Y * 0.205, 0.0091),
        0.0082,
        7,
    );
}

/// "Talon": the leg of some great bird, scales and all, its claws shut on a
/// crystal. About 0.42 long.
pub(super) fn talon(art: &mut Art) {
    // A bone end, a grip, and the leg.
    turned_metal(
        art,
        &[
            (-0.088, 0.0),
            (-0.086, 0.0085),
            (-0.078, 0.0142),
            (-0.066, 0.0132),
            (-0.053, 0.0088),
        ],
        7,
        IVORY,
    );
    wand_grip(art, 0.0115);
    corded(art, 0.052, 0.078, 0.0132, MADDER);
    let leg: Vec<_> = [
        (0.074, 0.0, 0.0108),
        (0.14, 0.003, 0.0098),
        (0.2, 0.0, 0.0108),
        (0.24, 0.0, 0.0178),
        (0.258, 0.0, 0.0205),
        (0.27, 0.0, 0.0145),
    ]
    .into_iter()
    .map(|(y, z, r)| (Vec3::new(0.0, y, z), r, 1.12 * r))
    .collect();
    skinned(art, &leg, 8, Vec3::NEG_Z, SCALES, (1.0, 0.0), OWN);
    // Three toes and a spur, knuckled, each ending in a black claw.
    for (deg, long) in [(0.0f32, 1.0f32), (75.0, 0.92), (-75.0, 0.92), (180.0, 0.86)] {
        art.transformed(Affine3A::from_rotation_y(deg.to_radians()), |art| {
            let p = |y: f32, z: f32| Vec3::new(0.0, 0.252 + (y - 0.252) * long, -z);
            let toe = [
                (p(0.25, 0.008), 0.0112, 0.0112),
                (p(0.272, 0.037), 0.0098, 0.0098),
                (p(0.306, 0.0465), 0.0112, 0.0112),
                (p(0.343, 0.042), 0.0085, 0.0085),
            ];
            skinned(art, &toe, 6, Vec3::Y, SCALES, (0.7, 0.2), OWN);
            let claw = [
                (p(0.337, 0.043), 0.0092, 0.0098),
                (p(0.367, 0.034), 0.0066, 0.0075),
                (p(0.394, 0.009), 0.0, 0.0),
            ];
            art.smooth(70.0, |a| {
                a.sweep(
                    &claw,
                    5,
                    0.0,
                    Vec3::Z,
                    false,
                    Mat::new(layer::BONE, 0.3, 0.27, 0.26),
                )
            });
        });
    }
    crystal(art, Vec3::Y * 0.262, Vec3::Y * 0.386, 0.0275);
    // A better one's leg is shod in a ring where it leaves the cord, and a
    // legendary one's has letters let in among the scales.
    if art.fine(Rarity::Rare) {
        let ring = art.fitting(HEAD);
        turned_metal(
            art,
            &[(0.079, 0.0136), (0.085, 0.0152), (0.092, 0.0132)],
            7,
            ring,
        );
    }
    letters(
        art,
        (Vec3::new(0.0, 0.103, 0.0014), 0.0099),
        (Vec3::new(0.0, 0.186, 0.0008), 0.01),
        0.0086,
        5,
    );
}

/// "Antler": a stag's tine, forked twice, wired with brass, a crystal bound
/// into its crown. About 0.45 long.
pub(super) fn antler(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let horn = Mat::new(layer::BONE, 0.52, 0.44, 0.38);
    let pale = Mat::new(layer::BONE, 0.78, 0.76, 0.74);
    // The burr it was shed at.
    art.smooth(35.0, |a| {
        a.revolve(
            ID,
            &[
                (-0.092, 0.0),
                (-0.088, 0.0135),
                (-0.078, 0.0205),
                (-0.068, 0.0185),
                (-0.052, 0.0115),
            ],
            9,
            0.0,
            false,
            horn,
        );
    });
    wand_grip(art, 0.0122);
    let sweep = |art: &mut Art, path: &[(f32, f32, f32)], m: Mat| {
        let path: Vec<_> = path
            .iter()
            .map(|&(y, z, r)| (Vec3::new(0.0, y, z), r, r))
            .collect();
        art.smooth(75.0, |a| a.sweep(&path, 7, 0.0, Vec3::X, false, m));
    };
    // The beam, bowing back and then up.
    sweep(
        art,
        &[
            (0.05, 0.0, 0.0112),
            (0.12, 0.008, 0.0118),
            (0.19, 0.022, 0.0122),
            (0.25, 0.025, 0.0128),
            (0.29, 0.014, 0.0135),
        ],
        horn,
    );
    // The brow tine, low and in front; then the two of the crown.
    sweep(
        art,
        &[
            (0.128, 0.006, 0.0092),
            (0.146, -0.03, 0.0082),
            (0.18, -0.054, 0.0062),
        ],
        horn,
    );
    sweep(art, &[(0.177, -0.0525, 0.0064), (0.228, -0.066, 0.0)], pale);
    sweep(
        art,
        &[
            (0.276, 0.014, 0.0118),
            (0.312, -0.024, 0.0096),
            (0.352, -0.042, 0.0072),
        ],
        horn,
    );
    sweep(art, &[(0.348, -0.041, 0.0074), (0.402, -0.04, 0.0)], pale);
    sweep(
        art,
        &[
            (0.276, 0.018, 0.0118),
            (0.32, 0.048, 0.0098),
            (0.366, 0.058, 0.0072),
        ],
        horn,
    );
    sweep(art, &[(0.362, 0.058, 0.0074), (0.418, 0.046, 0.0)], pale);
    hooped(art, ID, 0.05, 0.066, 0.0138, brass);
    let bind = |art: &mut Art, y0: f32, z0: f32, y1: f32, z1: f32, r: f32| {
        let wire = Mat {
            tint: Vec3::new(1.05, 0.78, 0.42),
            ..OWN
        };
        skinned(
            art,
            &[
                (Vec3::new(0.0, y0, z0), r, r),
                (Vec3::new(0.0, y1, z1), r, r),
            ],
            7,
            Vec3::X,
            CORD,
            (0.0, 1.0),
            wire,
        );
    };
    bind(art, 0.232, 0.0255, 0.262, 0.0225, 0.0148);
    crystal(
        art,
        Vec3::new(0.0, 0.284, 0.011),
        Vec3::new(0.0, 0.398, 0.005),
        0.0215,
    );
    // A legendary one is lettered along the beam, over the brow tine.
    letters(
        art,
        (Vec3::new(0.0, 0.14, 0.012), 0.0117),
        (Vec3::new(0.0, 0.224, 0.0244), 0.0121),
        0.0088,
        5,
    );
}

/// "Spindle": a spinner's spindle of dark turned wood, its whorl a disc of
/// bone, wound full of blue thread, a crystal on its point. About 0.43
/// long.
pub(super) fn spindle(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let wood = Mat::new(layer::WOOD, 0.62, 0.48, 0.44);
    art.with_grain(Vec3::Y, |a| {
        turned_metal(
            a,
            &[
                (-0.1, 0.0),
                (-0.097, 0.0065),
                (-0.085, 0.0118),
                (-0.072, 0.0085),
                (-0.053, 0.0098),
            ],
            8,
            wood,
        );
    });
    wand_grip(art, 0.0118);
    art.with_grain(Vec3::Y, |a| {
        turned_metal(
            a,
            &[
                (0.053, 0.0098),
                (0.066, 0.0145),
                (0.08, 0.0088),
                (0.3, 0.0062),
            ],
            8,
            wood,
        );
    });
    // The whorl.
    art.smooth(35.0, |a| {
        a.revolve(
            ID,
            &[
                (0.088, 0.0088),
                (0.092, 0.0405),
                (0.1, 0.043),
                (0.108, 0.0405),
                (0.114, 0.0125),
            ],
            12,
            PI / 12.0,
            false,
            IVORY,
        );
    });
    // The thread, wound to a cop: fat at the whorl and thin above.
    let thread = Mat {
        tint: Vec3::new(0.22, 0.36, 0.62),
        ..OWN
    };
    let cop: [(f32, f32); 6] = [
        (0.11, 0.014),
        (0.122, 0.0265),
        (0.15, 0.0305),
        (0.188, 0.0245),
        (0.226, 0.014),
        (0.246, 0.0078),
    ];
    for (k, w) in cop.windows(2).enumerate() {
        let flip = if k % 2 == 0 { (0.0, 0.7) } else { (0.3, 1.0) };
        skinned(art, &upright(w), 9, Vec3::Z, CORD, flip, thread);
    }
    // An end of it, running off up to the hook.
    let tail: Vec<_> = [(0.2, -0.0225), (0.24, -0.0205), (0.282, -0.0095)]
        .into_iter()
        .map(|(y, z)| (Vec3::new(0.0, y, z), 0.0019, 0.0019))
        .collect();
    skinned(art, &tail, 4, Vec3::X, CORD, (0.0, 1.0), thread);
    turned_metal(
        art,
        &[
            (0.284, 0.0068),
            (0.29, 0.0112),
            (0.3, 0.0112),
            (0.308, 0.0145),
            (0.314, 0.0085),
        ],
        8,
        brass,
    );
    crystal(art, Vec3::Y * 0.304, Vec3::Y * 0.405, 0.0178);
    crystal_pin(art, Vec3::Y * 0.304, Vec3::Y * 0.405, 0.0178);
    // A legendary one has a thread of inlay round the rim of its whorl.
    let rim = |k: f32| {
        let a = TAU * k / 12.0;
        Vec3::new(a.sin(), 0.0, -a.cos())
    };
    for k in 0..12 {
        let (a, b) = (rim(k as f32 + 0.5), rim(k as f32 + 1.5));
        let line = [a, b].map(|p| p * 0.043 + Vec3::Y * 0.1);
        inlay(art, &line, rim(k as f32 + 1.0), 0.0026, 0.7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::WeaponKind;

    #[test]
    fn a_caster_s_crystal_is_frost_until_it_is_epic_and_then_it_glows() {
        for kind in [WeaponKind::Staff, WeaponKind::Wand] {
            for form in Form::of(kind) {
                for rarity in Rarity::ALL {
                    let mut art = Art::new(SWORD_DENSITY);
                    art.rarity = rarity;
                    super::super::build(form, &mut art);
                    let any = |what: &dyn Fn(&Vertex) -> bool| art.mesh.vertices.iter().any(what);
                    let frost =
                        any(&|v| v.layer == layer::PLAIN && Vec3::from(v.tint) == CRYSTAL.tint);
                    let glows = any(&|v| v.layer == LIT);
                    let better = rarity as u32 >= Rarity::Epic as u32;
                    assert_eq!(
                        (frost, glows),
                        (!better, better),
                        "{} {rarity:?}",
                        form.name()
                    );
                }
            }
        }
    }
}
