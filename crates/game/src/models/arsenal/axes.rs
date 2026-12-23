//! The axes, and what is swung like the great ones: bits on short hafts,
//! bits on long hafts, and the blades that are half spear.

use super::{
    daggers::{collar, gems, lane, written},
    *,
};

/// An oval haft, deeper front to back than it is wide.
fn oval() -> Affine3A {
    Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.28))
}

/// A one-handed axe's haft, up to `top`, bound where it is held.
fn short_haft(art: &mut Art, top: f32, wood: Mat) {
    turned(
        art,
        oval(),
        &[
            (-0.108, 0.0),
            (-0.105, 0.013),
            (-0.094, 0.0198),
            (-0.078, 0.0172),
            (top, 0.0142),
        ],
        false,
        wood,
    );
    art.lathe(
        oval(),
        &[(top - 0.004, 0.0142), (top + 0.003, 0.0125)],
        8,
        PI / 8.0,
        wood,
    );
    grip(art, oval(), -0.07, 0.062, 0.0185);
}

/// A two-handed haft from an iron butt up to `top`, bound for the lower
/// hand.
fn long_haft(art: &mut Art, top: f32, wood: Mat) {
    butt(art, oval(), -0.218, 0.0178);
    turned(art, oval(), &[(-0.19, 0.0178), (top, 0.0162)], false, wood);
    grip(art, oval(), -0.075, 0.075, 0.0194);
}

/// A bit from raw rows of edge, bevel and back, from the top down.
fn bit(art: &mut Art, rows: &[[(f32, f32, f32); 3]], steel: Steel) {
    let (top, foot) = (rows[0][0].1, rows[rows.len() - 1][0].1);
    let ts: Vec<f32> = rows.iter().map(|r| (top - r[0].1) / (top - foot)).collect();
    steel.plate(art, ID, rows, &ts, BIT);
}

/// A hatchet: a camper's tool, a small wedge with a hammer's poll on a
/// short sprung haft with a foot like a fawn's. About 0.5 long.
pub(super) fn hatchet(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let ash = Mat::new(layer::WOOD, 0.95, 0.86, 0.78);
    let haft: Vec<_> = [
        (-0.105, 0.02, 0.0125, 0.021),
        (-0.085, 0.012, 0.0145, 0.021),
        (-0.04, 0.0, 0.015, 0.0185),
        (0.04, -0.001, 0.015, 0.0185),
        (0.16, 0.01, 0.0125, 0.0165),
        (0.27, 0.008, 0.0125, 0.0175),
        (0.385, 0.0, 0.012, 0.019),
    ]
    .into_iter()
    .map(|(y, z, rx, rz)| (Vec3::new(0.0, y, z), rx, rz))
    .collect();
    art.smooth(65.0, |a| {
        a.with_grain(Vec3::Y, |a| a.sweep(&haft, 8, PI / 8.0, Vec3::Z, true, ash));
    });
    grip(
        art,
        Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.22)),
        -0.055,
        0.055,
        0.0178,
    );
    // The head: a square poll behind, an eye, and a small flaring bit.
    art.taper(
        along(
            Vec3::new(0.0, 0.345, 0.018),
            Vec3::new(0.0, 0.345, 0.062),
            1.0,
            1.0,
        ),
        0.0,
        Vec2::new(0.0165, 0.026),
        1.0,
        Vec2::new(0.02, 0.027),
        HEAD,
    );
    art.taper(
        ID,
        0.312,
        Vec2::new(0.0185, 0.0265),
        0.376,
        Vec2::new(0.0185, 0.0265),
        metal,
    );
    bit(
        art,
        &[
            [
                (-0.118, 0.402, 0.0),
                (-0.098, 0.396, 0.0042),
                (-0.02, 0.373, 0.0165),
            ],
            [
                (-0.128, 0.37, 0.0),
                (-0.106, 0.368, 0.0055),
                (-0.02, 0.36, 0.018),
            ],
            [
                (-0.129, 0.33, 0.0),
                (-0.107, 0.331, 0.0055),
                (-0.02, 0.334, 0.018),
            ],
            [
                (-0.12, 0.292, 0.0),
                (-0.1, 0.297, 0.0042),
                (-0.02, 0.315, 0.0165),
            ],
        ],
        Steel::Forged,
    );
    gems(art, 0.0, 0.344, 0.0088);
    // The maker's letters, back from the edge along the cheek.
    written(art, &[(-0.027, 0.3445), (-0.102, 0.3475)], 0.0095, 4);
}

/// A cleaver: a butcher's slab of a blade, square at the end and pierced to
/// hang by, on a short tang between two scales of wood. About 0.53 long.
pub(super) fn cleaver(art: &mut Art) {
    let brass = art.fitting(GOLD);
    bit(
        art,
        &[
            [
                (-0.118, 0.425, 0.0),
                (-0.09, 0.428, 0.0045),
                (0.03, 0.432, 0.0062),
            ],
            [
                (-0.127, 0.36, 0.0),
                (-0.096, 0.361, 0.005),
                (0.031, 0.364, 0.0068),
            ],
            [
                (-0.126, 0.24, 0.0),
                (-0.095, 0.241, 0.0055),
                (0.029, 0.244, 0.0074),
            ],
            [
                (-0.114, 0.132, 0.0),
                (-0.086, 0.132, 0.006),
                (0.027, 0.13, 0.008),
            ],
        ],
        Steel::Slab,
    );
    // The heel runs in to the tang.
    art.plate(
        ID,
        &[
            [(-0.084, 0.132, 0.0055), (0.027, 0.132, 0.008)],
            [(-0.03, 0.092, 0.007), (0.024, 0.092, 0.0085)],
            [(-0.02, 0.05, 0.007), (0.02, 0.05, 0.0085)],
        ],
        &[GREY],
        true,
    );
    // The hole it hangs by: what is behind it is dark.
    let across = Affine3A::from_rotation_translation(
        Quat::from_rotation_z(-PI / 2.0),
        Vec3::new(0.0, 0.4, 0.004),
    );
    art.lathe(
        across,
        &[(-0.0076, 0.0125), (0.0076, 0.0125)],
        8,
        PI / 8.0,
        SOCKET,
    );
    // Two scales of dark wood, pinned through, over a bound middle.
    let grip = Affine3A::from_scale(Vec3::new(0.82, 1.0, 1.3));
    art.smooth(60.0, |a| {
        a.with_grain(Vec3::Y, |a| {
            a.revolve(
                grip,
                &[(0.05, 0.0158), (0.074, 0.0172), (0.083, 0.014)],
                8,
                PI / 8.0,
                true,
                OAK,
            );
            a.revolve(
                grip,
                &[
                    (-0.108, 0.0),
                    (-0.104, 0.015),
                    (-0.088, 0.0215),
                    (-0.05, 0.0175),
                ],
                8,
                PI / 8.0,
                false,
                OAK,
            );
        });
    });
    bound_grip(
        art,
        grip,
        &[(-0.056, 0.0175), (0.0, 0.0165), (0.056, 0.0162)],
        8,
        SWORD_GRIP,
    );
    for y in [-0.085, 0.066] {
        art.lathe(
            Affine3A::from_rotation_translation(Quat::from_rotation_z(-PI / 2.0), Vec3::Y * y),
            &[(-0.0168, 0.0042), (0.0168, 0.0042)],
            6,
            0.0,
            brass,
        );
    }
    collar(art, grip, 0.076, 0.089, 0.0172, brass);
    gems(art, -0.006, 0.112, 0.0092);
    written(art, &[(-0.03, 0.15), (-0.032, 0.365)], 0.0155, 6);
}

/// A tomahawk: a slim straight haft, a narrow bit with a spike behind it,
/// and two feathers and a red cord tied on under the head. About 0.56 long.
pub(super) fn tomahawk(art: &mut Art) {
    let metal = art.fitting(HEAD);
    short_haft(art, 0.452, HAFT);
    art.taper(
        ID,
        0.375,
        Vec2::new(0.0172, 0.0225),
        0.43,
        Vec2::new(0.0172, 0.0225),
        metal,
    );
    bit(
        art,
        &[
            [
                (-0.14, 0.437, 0.0),
                (-0.121, 0.434, 0.0038),
                (-0.018, 0.422, 0.013),
            ],
            [
                (-0.147, 0.405, 0.0),
                (-0.126, 0.405, 0.0045),
                (-0.018, 0.405, 0.0145),
            ],
            [
                (-0.144, 0.37, 0.0),
                (-0.124, 0.373, 0.0045),
                (-0.018, 0.39, 0.0145),
            ],
            [
                (-0.132, 0.343, 0.0),
                (-0.115, 0.348, 0.0035),
                (-0.018, 0.379, 0.013),
            ],
        ],
        Steel::Forged,
    );
    // The spike, drooping a little to its point.
    let pick = [
        (Vec3::new(0.0, 0.404, 0.018), 0.0115, 0.0175),
        (Vec3::new(0.0, 0.403, 0.06), 0.0085, 0.011),
        (Vec3::new(0.0, 0.388, 0.118), 0.0, 0.0),
    ];
    art.sweep(&pick, 4, 0.0, Vec3::Y, false, HEAD);
    corded(art, 0.31, 0.362, 0.0178, MADDER);
    plume(
        art,
        Vec3::new(0.0125, 0.32, 0.016),
        Vec3::new(0.004, -0.128, 0.062),
        0.032,
    );
    plume(
        art,
        Vec3::new(-0.0125, 0.33, 0.016),
        Vec3::new(-0.004, -0.098, 0.098),
        0.028,
    );
    gems(art, 0.0, 0.4025, 0.0082);
    written(art, &[(-0.027, 0.4045), (-0.118, 0.403)], 0.0092, 5);
}

/// A broadaxe: one great crescent on a short haft, thin as a plate and
/// etched, its horns reaching well above and below the eye. About 0.65
/// long.
pub(super) fn broadaxe(art: &mut Art) {
    let metal = art.fitting(HEAD);
    short_haft(art, 0.462, OAK);
    art.taper(
        ID,
        0.355,
        Vec2::new(0.0182, 0.0245),
        0.448,
        Vec2::new(0.0182, 0.0245),
        metal,
    );
    langets(art, 0.275, 0.356, 0.0165);
    bit(
        art,
        &[
            [
                (-0.118, 0.56, 0.0),
                (-0.112, 0.55, 0.001),
                (-0.107, 0.54, 0.002),
            ],
            [
                (-0.16, 0.518, 0.0),
                (-0.134, 0.508, 0.0036),
                (-0.088, 0.49, 0.0055),
            ],
            [
                (-0.186, 0.455, 0.0),
                (-0.155, 0.451, 0.005),
                (-0.02, 0.436, 0.0125),
            ],
            [
                (-0.194, 0.395, 0.0),
                (-0.162, 0.395, 0.0052),
                (-0.02, 0.4, 0.0135),
            ],
            [
                (-0.186, 0.335, 0.0),
                (-0.155, 0.34, 0.005),
                (-0.02, 0.366, 0.0125),
            ],
            [
                (-0.16, 0.272, 0.0),
                (-0.134, 0.283, 0.0036),
                (-0.088, 0.306, 0.0055),
            ],
            [
                (-0.118, 0.232, 0.0),
                (-0.112, 0.243, 0.001),
                (-0.107, 0.253, 0.002),
            ],
        ],
        Steel::Etched,
    );
    gems(art, 0.0, 0.401, 0.0098);
    // Up the crescent, as its edge curves.
    let line = [
        (-0.112, 0.297),
        (-0.127, 0.34),
        (-0.133, 0.396),
        (-0.127, 0.45),
        (-0.112, 0.497),
    ];
    written(art, &line, 0.0125, 6);
}

/// A francisca: the Franks' throwing axe, its narrow head swept up and
/// forward in one long curve to a slanting edge, on a short thick haft.
/// About 0.57 long.
pub(super) fn francisca(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let metal = art.fitting(HEAD);
    short_haft(art, 0.402, HAFT);
    art.taper(
        ID,
        0.338,
        Vec2::new(0.0185, 0.0255),
        0.392,
        Vec2::new(0.0175, 0.024),
        metal,
    );
    art.taper(
        along(
            Vec3::new(0.0, 0.363, 0.02),
            Vec3::new(0.0, 0.354, 0.05),
            1.0,
            1.0,
        ),
        0.0,
        Vec2::new(0.015, 0.024),
        1.0,
        Vec2::new(0.008, 0.018),
        HEAD,
    );
    // The line runs from the edge back to the eye; across it, the top and
    // the bottom of the head.
    bit(
        art,
        &[
            [
                (-0.142, 0.548, 0.0),
                (-0.122, 0.529, 0.0036),
                (-0.105, 0.512, 0.0055),
            ],
            [
                (-0.16, 0.51, 0.0),
                (-0.137, 0.498, 0.0048),
                (-0.066, 0.452, 0.0095),
            ],
            [
                (-0.172, 0.462, 0.0),
                (-0.147, 0.456, 0.0052),
                (-0.02, 0.392, 0.0155),
            ],
            [
                (-0.178, 0.41, 0.0),
                (-0.152, 0.411, 0.0052),
                (-0.02, 0.346, 0.0155),
            ],
            [
                (-0.176, 0.36, 0.0),
                (-0.152, 0.366, 0.0036),
                (-0.085, 0.366, 0.0095),
            ],
        ],
        Steel::Forged,
    );
    hooped(art, oval(), 0.322, 0.336, 0.0162, brass);
    gems(art, 0.0, 0.366, 0.0086);
    written(
        art,
        &[(-0.03, 0.374), (-0.08, 0.411), (-0.136, 0.446)],
        0.0115,
        5,
    );
}

/// A sickle: a thin hook of a blade, its edge inside the curve, on a short
/// turned handle. About 0.6 long.
pub(super) fn sickle(art: &mut Art) {
    let metal = art.fitting(HEAD);
    turned(
        art,
        ID,
        &[
            (-0.112, 0.0),
            (-0.109, 0.013),
            (-0.096, 0.0215),
            (-0.078, 0.0175),
            (0.1, 0.0158),
            (0.116, 0.0125),
        ],
        false,
        HAFT,
    );
    grip(art, ID, -0.066, 0.07, 0.0185);
    hooped(art, ID, 0.09, 0.122, 0.0185, metal);
    // Round from the point, over the top and down to the tang.
    let cuts = [
        (-0.196, 0.3175, 0.0, 0.0, 0.0),
        (-0.204, 0.372, 0.0115, 0.0055, 0.0024),
        (-0.186, 0.436, 0.018, 0.0085, 0.0034),
        (-0.136, 0.492, 0.0225, 0.01, 0.0042),
        (-0.066, 0.512, 0.0245, 0.011, 0.0048),
        (0.004, 0.486, 0.0245, 0.011, 0.0052),
        (0.049, 0.424, 0.023, 0.011, 0.0056),
        (0.057, 0.346, 0.0195, 0.0105, 0.006),
        (0.038, 0.264, 0.0155, 0.01, 0.0066),
        (0.01, 0.185, 0.0115, 0.0095, 0.0072),
        (0.0, 0.114, 0.009, 0.009, 0.0078),
    ];
    one_edged(art, ID, &cuts, Steel::Backed, SWORD_STEEL.tint);
    gems(art, 0.0, 0.106, 0.0068);
    written(art, &lane(&cuts, 0.52, (0.08, 0.74)), 0.0092, 8);
}

/// "Executioner": a headsman's axe, one huge slab of a bit with a long,
/// all but straight edge, a cross cut through its cheek and a block of a
/// poll to weigh it. About 0.95 long.
pub(super) fn executioner(art: &mut Art) {
    let metal = art.fitting(HEAD);
    long_haft(art, 0.65, OAK);
    art.taper(
        ID,
        0.44,
        Vec2::new(0.0235, 0.03),
        0.625,
        Vec2::new(0.0235, 0.03),
        metal,
    );
    art.taper(
        ID,
        0.465,
        Vec2::new(0.02, 0.062),
        0.6,
        Vec2::new(0.02, 0.062),
        HEAD,
    );
    bit(
        art,
        &[
            [
                (-0.232, 0.742, 0.0),
                (-0.194, 0.727, 0.0055),
                (-0.112, 0.692, 0.0085),
            ],
            [
                (-0.25, 0.68, 0.0),
                (-0.208, 0.673, 0.0075),
                (-0.045, 0.622, 0.0165),
            ],
            [
                (-0.257, 0.575, 0.0),
                (-0.214, 0.572, 0.008),
                (-0.028, 0.56, 0.0185),
            ],
            [
                (-0.257, 0.46, 0.0),
                (-0.214, 0.463, 0.008),
                (-0.028, 0.505, 0.0185),
            ],
            [
                (-0.25, 0.36, 0.0),
                (-0.208, 0.37, 0.0075),
                (-0.045, 0.445, 0.0165),
            ],
            [
                (-0.234, 0.292, 0.0),
                (-0.196, 0.309, 0.0055),
                (-0.118, 0.36, 0.0085),
            ],
        ],
        Steel::Forged,
    );
    // The cross: a hole, or on a legendary one a glow let into it.
    let cross = if art.inlaid() { glows(0.8) } else { SOCKET };
    let c = Vec3::new(0.0, 0.53, -0.13);
    art.cuboid(c, Vec3::new(0.0178, 0.036, 0.0072), cross);
    art.cuboid(c + Vec3::Y * 0.008, Vec3::new(0.0176, 0.0072, 0.025), cross);
    langets(art, 0.34, 0.442, 0.0185);
    gems(art, 0.0, 0.5325, 0.0125);
    // Inside the bevel, the whole length of the edge.
    let line = [
        (-0.176, 0.35),
        (-0.186, 0.4),
        (-0.19, 0.47),
        (-0.19, 0.57),
        (-0.186, 0.64),
        (-0.176, 0.692),
    ];
    written(art, &line, 0.012, 0);
}

/// A bardiche: a blade as long as a sword's, bellied like a sail, held to
/// the haft by a socket half way up it and a lug at its foot, its point
/// standing clear over the top. About 1.05 long.
pub(super) fn bardiche(art: &mut Art) {
    let metal = art.fitting(HEAD);
    long_haft(art, 0.63, HAFT);
    hooped(art, oval(), 0.535, 0.605, 0.0225, metal);
    hooped(art, oval(), 0.3175, 0.352, 0.0215, metal);
    art.cuboid(
        Vec3::new(0.0, 0.57, -0.036),
        Vec3::new(0.0105, 0.026, 0.022),
        metal,
    );
    let cuts = [
        (-0.022, 0.79, 0.0, 0.0, 0.0),
        (-0.047, 0.742, 0.024, 0.0135, 0.0035),
        (-0.072, 0.675, 0.049, 0.021, 0.0058),
        (-0.088, 0.59, 0.07, 0.029, 0.0075),
        (-0.094, 0.5, 0.079, 0.029, 0.008),
        (-0.088, 0.42, 0.0705, 0.021, 0.0075),
        (-0.066, 0.352, 0.046, 0.015, 0.0065),
        (-0.024, 0.306, 0.0165, 0.0125, 0.0055),
        (0.004, 0.296, 0.009, 0.009, 0.005),
    ];
    one_edged(art, ID, &cuts, Steel::Etched, BIT);
    hooped(art, oval(), 0.09, 0.105, 0.0195, metal);
    gems(art, 0.0, 0.57, 0.0105);
    written(art, &lane(&cuts, 0.55, (0.2, 0.82)), 0.0145, 8);
}

/// A halberd: an axe with a hollow slanting edge, a hook to pull riders
/// down with behind it, and a long square spike over both. About 1.02
/// long.
pub(super) fn halberd(art: &mut Art) {
    let metal = art.fitting(HEAD);
    long_haft(art, 0.545, HAFT);
    art.taper(
        ID,
        0.43,
        Vec2::new(0.0205, 0.026),
        0.572,
        Vec2::new(0.019, 0.022),
        metal,
    );
    langets(art, 0.27, 0.432, 0.0168);
    // The spike.
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.79, 0.0, 0.0, 0.0),
            (0.0, 0.7, 0.0135, 0.0135, 0.0085),
            (0.0, 0.625, 0.0195, 0.0195, 0.012),
            (0.0, 0.57, 0.0145, 0.0145, 0.0125),
        ],
        SWORD_STEEL.tint,
    );
    bit(
        art,
        &[
            [
                (-0.196, 0.622, 0.0),
                (-0.168, 0.609, 0.0045),
                (-0.12, 0.588, 0.0068),
            ],
            [
                (-0.176, 0.565, 0.0),
                (-0.146, 0.561, 0.006),
                (-0.022, 0.55, 0.0135),
            ],
            [
                (-0.166, 0.505, 0.0),
                (-0.137, 0.505, 0.0062),
                (-0.022, 0.5, 0.0145),
            ],
            [
                (-0.172, 0.442, 0.0),
                (-0.142, 0.446, 0.006),
                (-0.022, 0.452, 0.0135),
            ],
            [
                (-0.186, 0.385, 0.0),
                (-0.158, 0.398, 0.0045),
                (-0.108, 0.42, 0.0068),
            ],
        ],
        Steel::Forged,
    );
    // The hook, curving over and down.
    let hook = [
        (Vec3::new(0.0, 0.512, 0.02), 0.0125, 0.036),
        (Vec3::new(0.0, 0.52, 0.07), 0.0095, 0.024),
        (Vec3::new(0.0, 0.506, 0.118), 0.0075, 0.015),
        (Vec3::new(0.0, 0.462, 0.153), 0.0, 0.0),
    ];
    art.sweep(&hook, 4, 0.0, Vec3::Y, false, GREY);
    gems(art, 0.0, 0.5, 0.0102);
    written(art, &[(-0.03, 0.502), (-0.132, 0.505)], 0.0115, 4);
}

/// A poleaxe: a knight's weapon for the lists. A small axe in front, a
/// toothed hammer behind, a dagger of a spike above, all bolted through,
/// and a round plate over the grip to guard the hand. About 1 long.
pub(super) fn poleaxe(art: &mut Art) {
    let metal = art.fitting(GREY);
    let brass = art.fitting(GOLD);
    long_haft(art, 0.55, OAK);
    langets(art, 0.22, 0.475, 0.0165);
    art.taper(
        ID,
        0.465,
        Vec2::new(0.0215, 0.03),
        0.578,
        Vec2::new(0.0215, 0.03),
        metal,
    );
    // The round plate, a rondel, between the hands and the head.
    art.smooth(30.0, |a| {
        a.lathe(
            ID,
            &[(0.108, 0.02), (0.112, 0.048), (0.117, 0.048), (0.124, 0.02)],
            10,
            PI / 10.0,
            metal,
        );
    });
    art.revolve(
        ID,
        &[(0.578, 0.0205), (0.6, 0.0145), (0.775, 0.0)],
        4,
        0.0,
        false,
        GREY,
    );
    bit(
        art,
        &[
            [
                (-0.13, 0.6, 0.0),
                (-0.11, 0.592, 0.0045),
                (-0.03, 0.55, 0.0165),
            ],
            [
                (-0.147, 0.555, 0.0),
                (-0.121, 0.552, 0.0062),
                (-0.028, 0.538, 0.0185),
            ],
            [
                (-0.151, 0.52, 0.0),
                (-0.125, 0.52, 0.0065),
                (-0.028, 0.52, 0.0185),
            ],
            [
                (-0.147, 0.485, 0.0),
                (-0.121, 0.488, 0.0062),
                (-0.028, 0.502, 0.0185),
            ],
            [
                (-0.13, 0.44, 0.0),
                (-0.11, 0.448, 0.0045),
                (-0.03, 0.49, 0.0165),
            ],
        ],
        Steel::Etched,
    );
    // The hammer: a neck, a square face and four teeth out of it.
    let back = |a: Vec3, b: Vec3| along(a, b, 1.0, 1.0);
    art.taper(
        back(Vec3::new(0.0, 0.52, 0.028), Vec3::new(0.0, 0.52, 0.055)),
        0.0,
        Vec2::new(0.016, 0.018),
        1.0,
        Vec2::new(0.028, 0.032),
        GREY,
    );
    art.taper(
        back(Vec3::new(0.0, 0.52, 0.055), Vec3::new(0.0, 0.52, 0.086)),
        0.0,
        Vec2::new(0.028, 0.032),
        1.0,
        Vec2::new(0.027, 0.031),
        GREY,
    );
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let foot = Vec3::new(0.0145 * x, 0.52 + 0.017 * y, 0.085);
        spike(art, foot, foot + Vec3::Z * 0.026, 0.0165, GREY);
    }
    // The bolt through it all.
    art.lathe(
        Affine3A::from_rotation_translation(Quat::from_rotation_z(-PI / 2.0), Vec3::Y * 0.52),
        &[(-0.028, 0.0085), (0.028, 0.0085)],
        6,
        0.0,
        brass,
    );
    // The stone is the head of the bolt.
    gems(art, 0.0, 0.52, 0.0082);
    written(art, &[(-0.034, 0.52), (-0.118, 0.52)], 0.0095, 4);
}

/// A glaive: one long knife of a blade on a pole, a small hook standing
/// off its back and a red tassel tied under its socket. About 1.02 long.
pub(super) fn glaive(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let brass = art.fitting(GOLD);
    long_haft(art, 0.44, HAFT);
    hooped(art, ID, 0.38, 0.46, 0.0215, metal);
    hooped(art, ID, 0.37, 0.386, 0.0245, brass);
    let cuts = [
        (0.045, 0.79, 0.0, 0.0, 0.0),
        (0.016, 0.752, 0.0225, 0.013, 0.0042),
        (-0.012, 0.695, 0.0405, 0.021, 0.0062),
        (-0.022, 0.62, 0.043, 0.0245, 0.0078),
        (-0.017, 0.54, 0.034, 0.024, 0.0088),
        (-0.004, 0.475, 0.022, 0.02, 0.0098),
        (0.0, 0.445, 0.0165, 0.0165, 0.0105),
    ];
    one_edged(art, ID, &cuts, Steel::Backed, SWORD_STEEL.tint);
    // The hook off its back.
    let hook = [
        (Vec3::new(0.0, 0.556, 0.004), 0.007, 0.021),
        (Vec3::new(0.0, 0.592, 0.045), 0.0055, 0.0125),
        (Vec3::new(0.0, 0.64, 0.066), 0.0, 0.0),
    ];
    art.sweep(&hook, 4, 0.0, Vec3::Y, false, GREY);
    tassel(
        art,
        Vec3::new(0.0, 0.374, 0.018),
        Vec3::new(0.0, 0.262, 0.042),
        0.0235,
        MADDER,
    );
    tassel(
        art,
        Vec3::new(0.0, 0.374, -0.018),
        Vec3::new(0.0, 0.272, -0.038),
        0.021,
        MADDER,
    );
    gems(art, 0.0, 0.42, 0.0098);
    written(art, &lane(&cuts, 0.52, (0.12, 0.84)), 0.0125, 8);
}
