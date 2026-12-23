//! The quarterstaves and the spears: long poles, known by what is at their
//! heads and what they are made of.

use super::*;
use crate::textures::arsenal::BAMBOO;

/// A stave's shoe or cap of iron: `(y, radius)` up the pole.
fn turned_iron(art: &mut Art, profile: &[(f32, f32)], sides: usize, m: Mat) {
    art.smooth(55.0, |a| {
        a.revolve(ID, profile, sides, PI / sides as f32, false, m);
    });
}

/// The bindings where a quarterstaff's two hands go.
fn two_grips(art: &mut Art, r: f32) {
    grip(art, ID, -0.07, 0.07, r);
    grip(art, ID, 0.3, 0.4, r);
}

/// A bo: a length of cane, its joints showing all the way up it, bound in
/// dark cord at both hands and whipped at both ends. About 1.15 long.
pub(super) fn bo(art: &mut Art) {
    let cap = art.fitting(IVORY);
    // Two lengths of the patch: six joints up the pole.
    const LENGTHS: usize = 2;
    let (foot, head) = (-0.24f32, 0.92f32);
    let step = (head - foot) / LENGTHS as f32;
    let r = 0.0178;
    for k in 0..LENGTHS {
        let y0 = foot + step * k as f32;
        // The cane swells at each of its joints, half a joint in.
        let mut path = vec![(Vec3::Y * y0, r, r)];
        for n in 0..3 {
            let y = y0 + step * (n as f32 + 0.5) / 3.0;
            for (dy, k) in [(-0.013, 1.0), (0.0, 1.22), (0.012, 1.0)] {
                path.push((Vec3::Y * (y + dy), r * k, r * k));
            }
        }
        path.push((Vec3::Y * (y0 + step), r, r));
        skinned(art, &path, 7, Vec3::Z, BAMBOO, (1.0, 0.0), OWN);
    }
    let dark = Vec3::new(0.5, 0.42, 0.4);
    bound_grip(art, ID, &[(-0.07, 0.019), (0.07, 0.019)], 8, SWORD_GRIP);
    corded(art, 0.3, 0.38, 0.0198, dark);
    for y in [foot, head - 0.035] {
        corded(art, y, y + 0.035, 0.0194, dark);
    }
    for (y, s) in [(foot, -1.0f32), (head, 1.0)] {
        art.revolve(
            along(Vec3::Y * y, Vec3::Y * (y + 0.003 * s), 1.0, 1.0),
            &[(0.0, 0.0185), (1.0, 0.0)],
            7,
            0.0,
            false,
            cap,
        );
    }
    // A better one has a band under its upper whipping, with a stone in it,
    // and caps of the same; a legendary one is lettered between two joints.
    fine_band(art, 0.86, 0.883, 0.0212);
    set_stones(art, Vec3::new(0.0198, 0.8715, 0.0), 0.0072, false);
    letters(
        art,
        (Vec3::Y * 0.454, 0.0175),
        (Vec3::Y * 0.612, 0.0175),
        0.0115,
        7,
    );
}

/// A longstaff: black oak bound at every hand's breadth with iron, its
/// head a studded ball. About 1.2 long.
pub(super) fn longstaff(art: &mut Art) {
    let (iron, stud) = (art.fitting(HEAD), art.fitting(GREY));
    turned(art, ID, &[(-0.27, 0.0172), (0.9, 0.0165)], false, OAK);
    butt(art, ID, -0.29, 0.0172);
    two_grips(art, 0.0186);
    for y in [0.13, 0.215, 0.5, 0.6, 0.7] {
        hooped(art, ID, y, y + 0.022, 0.0202, iron);
    }
    turned_iron(
        art,
        &[
            (0.8, 0.0178),
            (0.81, 0.0225),
            (0.866, 0.0215),
            (0.876, 0.0265),
            (0.884, 0.02),
        ],
        8,
        iron,
    );
    art.smooth(50.0, |a| {
        a.ball(Vec3::Y * 0.921, Vec3::splat(0.044), 8, 6, HEAD)
    });
    for (tilt, n) in [(38.0f32, 4), (-4.0, 6)] {
        for k in 0..n {
            let (a, t) = (TAU * k as f32 / n as f32 + tilt, tilt.to_radians());
            let out = Vec3::new(t.cos() * a.sin(), t.sin(), -t.cos() * a.cos());
            let c = Vec3::Y * 0.921 + out * 0.039;
            art.revolve(
                along(c, c + out * 0.0135, 1.0, 1.0),
                &[(0.0, 0.0125), (1.0, 0.0)],
                4,
                0.0,
                false,
                stud,
            );
        }
    }
    spike(art, Vec3::Y * 0.96, Vec3::Y * 0.995, 0.0135, GREY);
    // A better one's stone is in the collar its head stands on, and a
    // legendary one is lettered between its upper hand and the next band.
    set_stones(art, Vec3::new(0.0205, 0.829, 0.0), 0.009, false);
    letters(
        art,
        (Vec3::Y * 0.41, 0.01565),
        (Vec3::Y * 0.492, 0.0156),
        0.011,
        4,
    );
}

/// A khakkhara: a pilgrim monk's staff, topped with a pointed hoop of
/// brass hung with loose rings that ring as it is planted. About 1.2 long.
pub(super) fn khakkhara(art: &mut Art) {
    turned(
        art,
        ID,
        &[(-0.235, 0.0165), (0.77, 0.016)],
        false,
        Mat::new(layer::WOOD, 0.62, 0.42, 0.36),
    );
    butt(art, ID, -0.25, 0.0165);
    two_grips(art, 0.0182);
    gilded(
        art,
        &[
            (0.72, 0.0172),
            (0.728, 0.0215),
            (0.796, 0.0225),
            (0.806, 0.012),
        ],
    );
    // The hoop: two bows meeting over a small spire.
    let brass = art.fitting(Mat::new(layer::STEEL, 0.8, 0.56, 0.24));
    let ring = art.fitting(GOLD);
    for s in [-1.0f32, 1.0] {
        let bow: Vec<_> = [
            (0.798, 0.004),
            (0.814, 0.04),
            (0.858, 0.073),
            (0.912, 0.063),
            (0.948, 0.028),
            (0.97, 0.002),
        ]
        .into_iter()
        .map(|(y, z)| (Vec3::new(0.0, y, z * s), 0.009, 0.0095))
        .collect();
        art.smooth(80.0, |a| a.sweep(&bow, 4, 0.0, Vec3::X, false, brass));
        // Two rings on each side, hanging as they fall.
        for (y, z) in [(0.84, 0.064), (0.898, 0.0665)] {
            let c = Vec3::new(0.0, y - 0.023, z * s + 0.0045 * s);
            link(
                art,
                c,
                Vec3::Y,
                true,
                Vec2::new(0.0235, 0.026),
                (0.0048, 7),
                ring,
            );
        }
    }
    // The post up the middle, a jewel of a knob on it, and the spire.
    // On a better staff there is a stone in the knob: it is turned a flat
    // to either side to take it.
    let turn = if art.jewelled() { 0.0 } else { PI / 6.0 };
    art.smooth(55.0, |a| {
        a.revolve(
            ID,
            &[
                (0.8, 0.0055),
                (0.842, 0.0055),
                (0.856, 0.0165),
                (0.872, 0.0165),
                (0.886, 0.0),
            ],
            6,
            turn,
            false,
            brass,
        );
    });
    set_stones(art, Vec3::new(0.0143, 0.864, 0.0), 0.0082, false);
    turned_iron(
        art,
        &[(0.962, 0.0), (0.968, 0.0115), (0.98, 0.0095), (1.02, 0.0)],
        6,
        brass,
    );
    letters(
        art,
        (Vec3::Y * 0.409, 0.0152),
        (Vec3::Y * 0.54, 0.0151),
        0.0115,
        6,
    );
}

/// A jo: a short staff, turned from red heartwood and polished, with brass
/// ends, corded for the hands, a tassel swinging from its cord. About 1
/// long.
pub(super) fn jo(art: &mut Art) {
    let red = Mat::new(layer::WOOD, 0.74, 0.4, 0.32);
    turned(
        art,
        ID,
        &[(-0.19, 0.0175), (0.24, 0.0192), (0.7, 0.0175)],
        false,
        red,
    );
    for (y, s) in [(-0.17f32, -1.0f32), (0.68, 1.0)] {
        let cap: Vec<_> = [
            (0.0, 0.0205),
            (0.012, 0.0212),
            (0.05, 0.0206),
            (0.062, 0.0125),
            (0.064, 0.0),
        ]
        .into_iter()
        .map(|(d, r)| (Vec3::Y * (y + s * d), r, r))
        .collect();
        skinned(
            art,
            &cap,
            8,
            Vec3::Z,
            crate::textures::arsenal::GILT,
            (0.0, 1.0),
            OWN,
        );
    }
    bound_grip(art, ID, &[(-0.07, 0.0192), (0.07, 0.0195)], 8, SWORD_GRIP);
    corded(art, 0.29, 0.4, 0.0205, MADDER);
    corded(art, 0.52, 0.548, 0.0202, MADDER);
    // The tassel's cord, tied off the binding.
    let tail: Vec<_> = [
        (0.53, -0.018),
        (0.538, -0.034),
        (0.52, -0.047),
        (0.492, -0.05),
    ]
    .into_iter()
    .map(|(y, z)| (Vec3::new(0.0, y, z), 0.0036, 0.0036))
    .collect();
    skinned(
        art,
        &tail,
        4,
        Vec3::X,
        CORD,
        (0.0, 1.0),
        Mat {
            tint: MADDER,
            ..OWN
        },
    );
    tassel(
        art,
        Vec3::new(0.0, 0.498, -0.05),
        Vec3::new(0.0, 0.4, -0.053),
        0.0205,
        MADDER,
    );
    // A better one has a band under its upper cap, with a stone in it, and a
    // legendary one is lettered between its cords.
    fine_band(art, 0.642, 0.664, 0.0214);
    stones(art, Vec3::new(0.02, 0.653, 0.0), 0.0066);
    letters(
        art,
        (Vec3::Y * 0.411, 0.0173),
        (Vec3::Y * 0.51, 0.0169),
        0.0107,
        5,
    );
}

/// A bourdon: a pilgrim's staff, turned with two knobs near its head, a
/// gourd for water hung from a hook between them and a scallop shell
/// tied under it. About 1.2 long.
pub(super) fn bourdon(art: &mut Art) {
    let iron = art.fitting(HEAD);
    let pale = Mat::new(layer::WOOD, 0.92, 0.82, 0.74);
    turned(art, ID, &[(-0.24, 0.0178), (0.7, 0.0165)], false, pale);
    spike(art, Vec3::Y * -0.235, Vec3::Y * -0.3, 0.0172, iron);
    two_grips(art, 0.0186);
    art.with_grain(Vec3::Y, |a| {
        turned_iron(
            a,
            &[
                (0.69, 0.0165),
                (0.702, 0.0265),
                (0.722, 0.0345),
                (0.742, 0.0265),
                (0.756, 0.0162),
                (0.866, 0.0155),
                (0.88, 0.0275),
                (0.903, 0.0385),
                (0.928, 0.0365),
                (0.95, 0.022),
                (0.958, 0.0),
            ],
            8,
            pale,
        );
    });
    // The hook, driven in under the upper knob, and the gourd's cord.
    let hook: Vec<_> = [
        (0.842, -0.012),
        (0.836, -0.048),
        (0.843, -0.064),
        (0.858, -0.069),
    ]
    .into_iter()
    .map(|(y, z)| (Vec3::new(0.0, y, z), 0.0042, 0.0042))
    .collect();
    art.sweep(&hook, 4, 0.0, Vec3::Y, true, iron);
    link(
        art,
        Vec3::new(0.0, 0.822, -0.057),
        Vec3::Y,
        true,
        Vec2::new(0.011, 0.018),
        (0.003, 6),
        SWORD_GRIP,
    );
    // The gourd: a stopper, a small bulb over a great one.
    let gourd: Vec<_> = [
        (0.818, 0.0),
        (0.816, 0.0085),
        (0.799, 0.0095),
        (0.793, 0.0165),
        (0.774, 0.0235),
        (0.753, 0.017),
        (0.735, 0.0245),
        (0.703, 0.0395),
        (0.672, 0.034),
        (0.655, 0.0),
    ]
    .into_iter()
    .map(|(y, r)| (Vec3::new(0.0, y, -0.064), r, r))
    .collect();
    let rind = Mat::new(layer::LEATHER, 1.45, 1.2, 0.72);
    art.smooth(75.0, |a| a.sweep(&gourd, 8, 0.0, Vec3::Z, false, rind));
    corded(art, 0.62, 0.655, 0.0185, MADDER);
    // The shell, flat to either side, ribbed from its hinge.
    let hinge = Vec3::new(0.0, 0.622, 0.03);
    for s in [-1.0f32, 1.0] {
        let rim: Vec<Vec3> = (0..=5)
            .map(|k| {
                let a = (-74.0 + 148.0 * k as f32 / 5.0).to_radians();
                hinge + Vec3::new(0.006 * s, -0.066 * a.cos(), 0.05 * a.sin())
            })
            .collect();
        for (k, w) in rim.windows(2).enumerate() {
            let shade = if k % 2 == 0 { 1.0 } else { 0.78 };
            let m = Mat::new(layer::BONE, 1.05 * shade, 0.96 * shade, 0.86 * shade);
            if s > 0.0 {
                art.tri(hinge + Vec3::X * 0.011, w[1], w[0], m);
            } else {
                art.tri(hinge - Vec3::X * 0.011, w[0], w[1], m);
            }
        }
    }
    // A better one's stone is let into its upper knob; a legendary one is
    // lettered below the shell.
    set_stones(art, Vec3::new(0.0351, 0.911, 0.0), 0.0098, true);
    letters(
        art,
        (Vec3::Y * 0.409, 0.0159),
        (Vec3::Y * 0.525, 0.0158),
        0.0118,
        5,
    );
}

// ---------------------------------------------------------------------------
// The spears.

/// A spear's haft from its iron foot up to `top`, bound for both hands.
fn shaft(art: &mut Art, top: f32, r: f32, wood: Mat) {
    let iron = art.fitting(HEAD);
    turned_iron(
        art,
        &[
            (-0.29, 0.0),
            (-0.27, 0.0075),
            (-0.24, 1.08 * r),
            (-0.215, 1.08 * r),
        ],
        8,
        iron,
    );
    turned(art, ID, &[(-0.228, r), (top, 0.92 * r)], false, wood);
    grip(art, ID, -0.07, 0.07, 1.08 * r);
    grip(art, ID, 0.3, 0.38, 1.03 * r);
}

/// The socket a head stands on, from `y0` up to `y1`.
fn socket(art: &mut Art, y0: f32, y1: f32, r: f32) {
    let iron = art.fitting(HEAD);
    turned_iron(
        art,
        &[
            (y0, r),
            (y0 + 0.012, 1.24 * r),
            (y0 + 0.022, 1.12 * r),
            (y1, 0.8 * r),
        ],
        8,
        iron,
    );
}

/// A legendary spear's letters up a haft of `r` (see [`shaft`]), above the
/// upper hand.
fn haft_letters(art: &mut Art, r: f32, size: f32, count: usize) {
    let side = 0.924 * r;
    letters(
        art,
        (Vec3::Y * 0.39, 0.96 * side),
        (Vec3::Y * 0.505, 0.95 * side),
        size,
        count,
    );
}

/// A pike: the longest pole of all, with a small four-square head like a
/// bodkin's on strips of iron that run far down the haft, so that no sword
/// can lop it. About 1.28 long.
pub(super) fn pike(art: &mut Art) {
    let iron = art.fitting(HEAD);
    shaft(art, 0.86, 0.0152, HAFT);
    for (y, r) in [(0.56, 0.0172), (0.69, 0.017)] {
        hooped(art, ID, y, y + 0.016, r, iron);
    }
    for turn in [0.0, PI / 2.0] {
        art.transformed(Affine3A::from_rotation_y(turn), |a| {
            a.mirrored(|a| {
                a.block(
                    Vec3::new(0.0118, 0.53, -0.0052),
                    Vec3::new(0.0166, 0.835, 0.0052),
                    iron,
                );
            });
        });
    }
    socket(art, 0.815, 0.875, 0.0158);
    // The bodkin: waisted, then a long pyramid ground bright.
    art.revolve(
        ID,
        &[
            (0.868, 0.0125),
            (0.885, 0.0245),
            (0.9, 0.0265),
            (0.996, 0.0),
        ],
        4,
        0.0,
        false,
        GREY,
    );
    // A better one's stone is in its socket, over the strips.
    stones(art, Vec3::new(0.0153, 0.8465, 0.0), 0.0062);
    haft_letters(art, 0.0152, 0.0105, 5);
}

/// A partisan: a broad ox-tongue of a blade with two wings turned up at
/// its foot, etched for parade, over a red tassel. About 1.25 long.
pub(super) fn partisan(art: &mut Art) {
    let gold = art.fitting(GOLD);
    shaft(art, 0.68, 0.0148, OAK);
    socket(art, 0.655, 0.735, 0.0152);
    // Half the head to each side, its edge outward, back to back.
    let cuts: [[(f32, f32, f32); 3]; 7] = [
        [
            (-0.0005, 0.97, 0.0),
            (-0.0003, 0.97, 0.0004),
            (0.0, 0.97, 0.0008),
        ],
        [
            (-0.0235, 0.89, 0.0),
            (-0.018, 0.889, 0.0042),
            (0.0, 0.888, 0.0075),
        ],
        [
            (-0.0385, 0.822, 0.0),
            (-0.0293, 0.821, 0.005),
            (0.0, 0.82, 0.0095),
        ],
        [
            (-0.0445, 0.788, 0.0),
            (-0.034, 0.784, 0.005),
            (0.0, 0.78, 0.0105),
        ],
        [
            (-0.09, 0.806, 0.0),
            (-0.074, 0.792, 0.0034),
            (0.0, 0.762, 0.0112),
        ],
        [
            (-0.078, 0.766, 0.0),
            (-0.06, 0.757, 0.0045),
            (0.0, 0.742, 0.0118),
        ],
        [
            (-0.0275, 0.728, 0.0),
            (-0.021, 0.727, 0.0055),
            (0.0, 0.724, 0.012),
        ],
    ];
    let ts = [0.0, 0.3, 0.52, 0.64, 0.74, 0.86, 1.0];
    for turn in [0.0, PI] {
        on_sheet(art, |a| {
            painted_plate(
                a,
                Affine3A::from_rotation_y(turn),
                &cuts,
                [0.0, ETCHED_BEVEL, 1.0],
                &ts,
                ETCHED,
                BIT,
                false,
            );
        });
    }
    turned_iron(
        art,
        &[
            (0.724, 0.012),
            (0.732, 0.0178),
            (0.744, 0.0165),
            (0.752, 0.0),
        ],
        8,
        gold,
    );
    hooped(art, ID, 0.638, 0.656, 0.0195, gold);
    for (z, y) in [(-0.03f32, 0.552), (0.03, 0.546)] {
        tassel(
            art,
            Vec3::new(0.0, 0.645, 0.5 * z),
            Vec3::new(0.0, y, 1.25 * z),
            0.0215,
            MADDER,
        );
    }
    // A better one's stone is on the blade, where the wings spring from it.
    stones(art, Vec3::new(0.0104, 0.776, 0.0), 0.0086);
    haft_letters(art, 0.0148, 0.0102, 6);
}

/// A trident: three barbed tines on one crossbar. About 1.25 long.
pub(super) fn trident(art: &mut Art) {
    shaft(art, 0.71, 0.0148, HAFT);
    socket(art, 0.675, 0.77, 0.0152);
    corded(art, 0.62, 0.672, 0.0162, Vec3::new(0.75, 0.68, 0.55));
    // The crossbar, sweeping up into the outer tines.
    let r = 0.0092;
    let bar: Vec<_> = [
        (0.885, -0.079),
        (0.82, -0.079),
        (0.782, -0.066),
        (0.76, -0.036),
        (0.754, 0.0),
        (0.76, 0.036),
        (0.782, 0.066),
        (0.82, 0.079),
        (0.885, 0.079),
    ]
    .into_iter()
    .map(|(y, z)| (Vec3::new(0.0, y, z), r, r))
    .collect();
    art.smooth(60.0, |a| a.sweep(&bar, 6, 0.0, Vec3::X, true, GREY));
    art.smooth(60.0, |a| {
        a.tube(Vec3::Y * 0.75, Vec3::Y * 0.915, 0.0115, 0.0088, 6, GREY)
    });
    // The points: flat, barbed on both sides.
    for (z, y) in [(-0.079f32, 0.0f32), (0.0, 0.028), (0.079, 0.0)] {
        two_edged(
            art,
            ID,
            &[
                (z, 0.968 + y, 0.0, 0.0, 0.0),
                (z, 0.915 + y, 0.0145, 0.0145, 0.0058),
                (z, 0.872 + y, 0.0265, 0.0265, 0.0062),
                (z, 0.863 + y, 0.0078, 0.0078, 0.0078),
            ],
            SWORD_STEEL.tint,
        );
    }
    // A better one's stone is where the tines meet.
    stones(art, Vec3::new(0.0119, 0.756, 0.0), 0.0076);
    haft_letters(art, 0.0148, 0.0102, 6);
}

/// A harpoon: a barbed head on a long bare shank of iron, and its line made
/// fast below and coiled down the haft. About 1.25 long.
pub(super) fn harpoon(art: &mut Art) {
    let iron = art.fitting(HEAD);
    shaft(art, 0.57, 0.0155, HAFT);
    socket(art, 0.52, 0.6, 0.0162);
    art.smooth(60.0, |a| {
        a.tube(Vec3::Y * 0.58, Vec3::Y * 0.86, 0.0095, 0.0078, 6, GREY)
    });
    // The head: a point with two great barbs thrown back from it.
    for turn in [0.0, PI] {
        painted_plate(
            art,
            Affine3A::from_rotation_y(turn),
            &[
                [
                    (-0.0005, 0.975, 0.0),
                    (-0.0003, 0.975, 0.0005),
                    (0.0, 0.975, 0.001),
                ],
                [
                    (-0.027, 0.905, 0.0),
                    (-0.018, 0.905, 0.0045),
                    (0.0, 0.905, 0.0088),
                ],
                [
                    (-0.0575, 0.812, 0.0),
                    (-0.0405, 0.828, 0.0038),
                    (0.0, 0.868, 0.0098),
                ],
                [
                    (-0.0445, 0.803, 0.001),
                    (-0.0325, 0.821, 0.0045),
                    (0.0, 0.845, 0.0098),
                ],
            ],
            [0.0, AXE_BEVEL, 1.0],
            &[0.0, 0.4, 0.9, 1.0],
            AXE,
            BIT,
            false,
        );
    }
    // The line: an eye on the shank, a tail, and a coil of turns.
    let hemp = Vec3::new(0.92, 0.8, 0.6);
    link(
        art,
        Vec3::new(0.0, 0.62, -0.017),
        Vec3::Y,
        true,
        Vec2::new(0.013, 0.016),
        (0.004, 6),
        iron,
    );
    let tail: Vec<_> = [
        (0.606, -0.026),
        (0.576, -0.044),
        (0.532, -0.05),
        (0.49, -0.036),
        (0.466, -0.018),
    ]
    .into_iter()
    .map(|(y, z)| (Vec3::new(0.0, y, z), 0.0062, 0.0062))
    .collect();
    let rope = Mat { tint: hemp, ..OWN };
    skinned(art, &tail, 5, Vec3::X, CORD, (0.0, 1.0), rope);
    let coil = upright(&[
        (0.395, 0.0175),
        (0.405, 0.0245),
        (0.45, 0.0265),
        (0.486, 0.024),
        (0.496, 0.0165),
    ]);
    skinned(art, &coil, 8, Vec3::Z, CORD, (0.0, 1.0), rope);
    // A better one's stone is in the socket; a legendary one is lettered up
    // the bare shank, for its haft is all line.
    stones(art, Vec3::new(0.0163, 0.5485, 0.0), 0.0066);
    letters(
        art,
        (Vec3::Y * 0.655, 0.0087),
        (Vec3::Y * 0.756, 0.0081),
        0.0078,
        7,
    );
}

/// A javelin: a light throwing spear with a small barbed head, a thong
/// wound on to throw it by, and feathers at its foot. About 1.1 long.
pub(super) fn javelin(art: &mut Art) {
    let ash = Mat::new(layer::WOOD, 0.95, 0.86, 0.78);
    turned(
        art,
        ID,
        &[
            (-0.27, 0.0),
            (-0.268, 0.0105),
            (0.05, 0.0142),
            (0.4, 0.0138),
            (0.66, 0.0108),
        ],
        false,
        ash,
    );
    grip(art, ID, -0.07, 0.07, 0.0158);
    // The thong: wound on, and its loop hanging free.
    corded(art, 0.245, 0.33, 0.0162, MADDER);
    let loops: Vec<_> = [
        (0.262, -0.014),
        (0.228, -0.034),
        (0.19, -0.04),
        (0.162, -0.028),
        (0.172, -0.017),
        (0.25, -0.0145),
    ]
    .into_iter()
    .map(|(y, z)| (Vec3::new(0.0, y, z), 0.0052, 0.0024))
    .collect();
    art.smooth(80.0, |a| {
        a.sweep(&loops, 4, 0.0, Vec3::X, false, SWORD_GRIP)
    });
    corded(art, 0.6, 0.64, 0.0132, Vec3::new(0.8, 0.72, 0.6));
    socket(art, 0.632, 0.708, 0.0115);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.85, 0.0, 0.0, 0.0),
            (0.0, 0.79, 0.0155, 0.0155, 0.0055),
            (0.0, 0.722, 0.0345, 0.0345, 0.0068),
            (0.0, 0.712, 0.0105, 0.0105, 0.0088),
            (0.0, 0.7, 0.0088, 0.0088, 0.0088),
        ],
        SWORD_STEEL.tint,
    );
    // Three feathers, as an arrow's are: two to be seen from the side.
    for z in [-1.0f32, 1.0] {
        plume(
            art,
            Vec3::new(0.0, -0.13, 0.013 * z),
            Vec3::new(0.0, -0.125, 0.017 * z),
            0.03 * z,
        );
    }
    // A better one has a band under its cord and a stone at the foot of its
    // blade.
    fine_band(art, 0.574, 0.592, 0.0144);
    stones(art, Vec3::new(0.0064, 0.739, 0.0), 0.0062);
    letters(
        art,
        (Vec3::Y * 0.39, 0.01285),
        (Vec3::Y * 0.505, 0.0118),
        0.0094,
        6,
    );
}
