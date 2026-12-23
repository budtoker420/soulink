//! The swords: straight, curved, waved and basketed.

use super::{
    daggers::{boss, button, collar, gems, lane, uncapped, written},
    *,
};
use crate::textures::arsenal::HORN;

/// A turned pommel, or any other fitting, through `profile`.
fn turned_metal(art: &mut Art, profile: &[(f32, f32)], sides: usize, m: Mat) {
    art.smooth(60.0, |a| {
        a.revolve(ID, profile, sides, PI / sides as f32, false, m);
    });
}

/// A crossguard through `path` of `(z, y, half width, half height)`.
fn guard(art: &mut Art, path: &[(f32, f32, f32, f32)], m: Mat) {
    let path: Vec<_> = path
        .iter()
        .map(|&(z, y, rx, ry)| (Vec3::new(0.0, y, z), rx, ry))
        .collect();
    art.smooth(60.0, |a| a.sweep(&path, 6, PI / 6.0, Vec3::Y, true, m));
}

/// The block over a blade's shoulder at the middle of its guard.
fn ecusson(art: &mut Art, y0: f32, y1: f32, half: f32, m: Mat) {
    art.taper(
        ID,
        y0,
        Vec2::new(0.014, 0.8 * half),
        y1,
        Vec2::new(0.012, half),
        m,
    );
}

/// "Blade": a seax, the plain man's long knife. No guard but an iron
/// bolster; one edge, a straight back that breaks and drops to the point;
/// a grip of horn and leather. About 0.6 long.
pub(super) fn seax(art: &mut Art) {
    let metal = art.fitting(SWORD_GUARD);
    let rows: [[(f32, f32, f32); 3]; 6] = [
        [
            (-0.046, 0.525, 0.0),
            (-0.045, 0.523, 0.0),
            (-0.042, 0.52, 0.001),
        ],
        [
            (-0.05, 0.47, 0.0),
            (-0.036, 0.468, 0.004),
            (-0.012, 0.455, 0.0065),
        ],
        [
            (-0.049, 0.4, 0.0),
            (-0.03, 0.398, 0.0065),
            (0.021, 0.385, 0.0085),
        ],
        [
            (-0.045, 0.3, 0.0),
            (-0.027, 0.3, 0.007),
            (0.023, 0.3, 0.009),
        ],
        [
            (-0.039, 0.18, 0.0),
            (-0.023, 0.18, 0.0075),
            (0.024, 0.18, 0.0095),
        ],
        [
            (-0.034, 0.068, 0.0),
            (-0.018, 0.068, 0.008),
            (0.024, 0.068, 0.01),
        ],
    ];
    let ts = [0.0, 0.12, 0.27, 0.49, 0.75, 1.0];
    on_sheet(art, |a| {
        painted_plate(
            a,
            ID,
            &rows,
            [0.0, BACKED_BEVEL, 1.0],
            &ts,
            BACKED,
            SWORD_STEEL.tint,
            true,
        );
    });
    let oval = Affine3A::from_scale(Vec3::new(0.85, 1.0, 1.45));
    art.lathe(
        oval,
        &[(0.05, 0.0175), (0.056, 0.02), (0.07, 0.019)],
        8,
        PI / 8.0,
        metal,
    );
    bound_grip(
        art,
        oval,
        &[
            (-0.05, 0.015),
            (-0.02, 0.0165),
            (0.03, 0.0158),
            (0.052, 0.0165),
        ],
        8,
        SWORD_GRIP,
    );
    // The butt is a slice of horn, swelling so the hand cannot slip off.
    let horn: Vec<_> = [
        (-0.05, 0.016),
        (-0.062, 0.0195),
        (-0.085, 0.022),
        (-0.094, 0.017),
        (-0.096, 0.0),
    ]
    .into_iter()
    .map(|(y, r)| (Vec3::Y * y, 0.85 * r, 1.45 * r))
    .collect();
    skinned(art, &horn, 8, Vec3::Z, HORN, (0.35, 0.75), OWN);
    // A better one has a ferrule at the foot of its grip as well.
    collar(art, oval, -0.055, -0.045, 0.0172, metal);
    gems(art, 0.0, 0.0615, 0.0058);
    written(
        art,
        &[(-0.004, 0.1), (-0.009, 0.3), (-0.011, 0.41)],
        0.0105,
        7,
    );
}

/// A falchion: a short, heavy blade that widens to a belly near the point
/// and is scooped out behind it, with an S of a guard. About 0.6 long.
pub(super) fn falchion(art: &mut Art) {
    let metal = art.fitting(SWORD_GUARD);
    let rows: [[(f32, f32, f32); 3]; 8] = [
        [
            (0.022, 0.51, 0.0),
            (0.0225, 0.508, 0.0),
            (0.023, 0.506, 0.001),
        ],
        [
            (-0.028, 0.492, 0.0),
            (-0.012, 0.482, 0.003),
            (0.011, 0.468, 0.0045),
        ],
        [
            (-0.062, 0.452, 0.0),
            (-0.038, 0.446, 0.0045),
            (0.013, 0.436, 0.006),
        ],
        [
            (-0.074, 0.4, 0.0),
            (-0.047, 0.4, 0.005),
            (0.018, 0.4, 0.007),
        ],
        [
            (-0.066, 0.34, 0.0),
            (-0.041, 0.342, 0.0055),
            (0.021, 0.345, 0.0075),
        ],
        [
            (-0.047, 0.26, 0.0),
            (-0.028, 0.262, 0.006),
            (0.021, 0.265, 0.008),
        ],
        [
            (-0.032, 0.17, 0.0),
            (-0.017, 0.17, 0.0065),
            (0.021, 0.17, 0.0085),
        ],
        [
            (-0.026, 0.07, 0.0),
            (-0.012, 0.07, 0.007),
            (0.021, 0.07, 0.009),
        ],
    ];
    let ts: Vec<f32> = rows.iter().map(|r| (0.51 - r[0].1) / 0.44).collect();
    on_sheet(art, |a| {
        painted_plate(
            a,
            ID,
            &rows,
            [0.0, BACKED_BEVEL, 1.0],
            &ts,
            BACKED,
            SWORD_STEEL.tint,
            true,
        );
    });
    guard(
        art,
        &[
            (-0.078, 0.03, 0.012, 0.0095),
            (-0.062, 0.044, 0.0085, 0.0075),
            (-0.03, 0.058, 0.0085, 0.008),
            (0.0, 0.06, 0.0095, 0.0085),
            (0.03, 0.062, 0.0085, 0.008),
            (0.062, 0.076, 0.0085, 0.0075),
            (0.076, 0.092, 0.012, 0.0095),
        ],
        metal,
    );
    ecusson(art, 0.048, 0.078, 0.026, metal);
    bound_grip(
        art,
        ID,
        &[
            (-0.052, 0.0145),
            (-0.02, 0.0175),
            (0.02, 0.0172),
            (0.05, 0.015),
        ],
        8,
        SWORD_GRIP,
    );
    // A pommel like a slice of a cone.
    art.taper(
        ID,
        -0.092,
        Vec2::new(0.011, 0.03),
        -0.05,
        Vec2::new(0.011, 0.014),
        metal,
    );
    button(art, -0.091, 0.0085, metal);
    gems(art, 0.0, 0.0625, 0.0072);
    // Its maker's line follows the belly of the blade.
    let line = [
        (-0.001, 0.1),
        (-0.004, 0.17),
        (-0.011, 0.26),
        (-0.02, 0.34),
        (-0.025, 0.42),
    ];
    written(art, &line, 0.0115, 7);
}

/// A longsword: a long tapering blade, a wide straight cross and a grip
/// for a hand and a half, waisted, over a pommel like a pear. About 0.8
/// long.
pub(super) fn longsword(art: &mut Art) {
    let metal = art.fitting(SWORD_GUARD);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.612, 0.0, 0.0, 0.0),
            (0.0, 0.575, 0.0105, 0.0105, 0.0045),
            (0.0, 0.5, 0.0165, 0.0165, 0.0062),
            (0.0, 0.36, 0.021, 0.021, 0.0075),
            (0.0, 0.2, 0.0245, 0.0245, 0.0085),
            (0.0, 0.07, 0.0275, 0.0275, 0.0092),
        ],
        SWORD_STEEL.tint,
    );
    guard(
        art,
        &[
            (-0.138, 0.06, 0.0115, 0.0105),
            (-0.122, 0.06, 0.0075, 0.007),
            (-0.03, 0.06, 0.0085, 0.008),
            (0.03, 0.06, 0.0085, 0.008),
            (0.122, 0.06, 0.0075, 0.007),
            (0.138, 0.06, 0.0115, 0.0105),
        ],
        metal,
    );
    ecusson(art, 0.047, 0.083, 0.021, metal);
    bound_grip(
        art,
        ID,
        &[
            (-0.128, 0.0118),
            (-0.06, 0.0152),
            (0.0, 0.0162),
            (0.05, 0.0148),
        ],
        8,
        SWORD_GRIP,
    );
    hooped(art, ID, -0.053, -0.041, 0.0178, metal);
    turned_metal(
        art,
        &[
            (-0.187, 0.0),
            (-0.185, 0.009),
            (-0.172, 0.019),
            (-0.158, 0.0205),
            (-0.126, 0.0125),
        ],
        8,
        metal,
    );
    button(art, -0.185, 0.0075, metal);
    gems(art, 0.0, 0.0645, 0.0078);
    written(art, &[(0.0, 0.1), (0.0, 0.5)], 0.0095, 8);
}

/// A scimitar: a slim blade swept right back from the hand, broadest
/// before its point, with a small brass cross and a grip that hooks round
/// at the pommel. About 0.63 long.
pub(super) fn scimitar(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let cuts = [
        (0.158, 0.51, 0.0, 0.0, 0.0),
        (0.118, 0.488, 0.0165, 0.012, 0.004),
        (0.067, 0.44, 0.0275, 0.0155, 0.0055),
        (0.026, 0.37, 0.0285, 0.0145, 0.0065),
        (0.001, 0.28, 0.0245, 0.0135, 0.0072),
        (-0.007, 0.18, 0.0205, 0.0135, 0.0078),
        (0.0, 0.068, 0.018, 0.014, 0.0085),
    ];
    one_edged(art, ID, &cuts, Steel::Backed, SWORD_STEEL.tint);
    guard(
        art,
        &[
            (-0.072, 0.067, 0.0125, 0.0115),
            (-0.058, 0.064, 0.0065, 0.006),
            (-0.018, 0.06, 0.009, 0.0085),
            (0.018, 0.06, 0.009, 0.0085),
            (0.058, 0.056, 0.0065, 0.006),
            (0.072, 0.053, 0.0125, 0.0115),
        ],
        brass,
    );
    // Langets lying up the blade and down the grip.
    art.taper(
        ID,
        0.03,
        Vec2::new(0.0165, 0.002),
        0.095,
        Vec2::new(0.01, 0.002),
        brass,
    );
    art.taper(
        ID,
        0.045,
        Vec2::new(0.0155, 0.014),
        0.075,
        Vec2::new(0.0115, 0.017),
        brass,
    );
    bound_grip(
        art,
        Affine3A::from_scale(Vec3::new(0.9, 1.0, 1.12)),
        &[(-0.05, 0.0148), (-0.01, 0.0158), (0.048, 0.0142)],
        8,
        SWORD_GRIP,
    );
    let hook = [
        (Vec3::new(0.0, -0.046, 0.0), 0.0142, 0.0168),
        (Vec3::new(0.0, -0.066, -0.003), 0.015, 0.0175),
        (Vec3::new(0.0, -0.082, -0.016), 0.0135, 0.016),
        (Vec3::new(0.0, -0.088, -0.034), 0.0095, 0.011),
        (Vec3::new(0.0, -0.086, -0.042), 0.0, 0.0),
    ];
    art.smooth(70.0, |a| a.sweep(&hook, 7, 0.0, Vec3::Z, false, brass));
    gems(art, 0.0, 0.0605, 0.0066);
    written(art, &lane(&cuts, 0.5, (0.08, 0.86)), 0.0082, 8);
}

/// A rapier: a needle of a blade over a steel cup, with long thin
/// quillons and a bow swept down round the knuckles. About 0.72 long.
pub(super) fn rapier(art: &mut Art) {
    let steel = art.fitting(GREY);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.615, 0.0, 0.0, 0.0),
            (0.0, 0.57, 0.0065, 0.0065, 0.004),
            (0.0, 0.32, 0.0105, 0.0105, 0.0062),
            (0.0, 0.085, 0.0135, 0.0135, 0.0075),
        ],
        SWORD_STEEL.tint,
    );
    // The cup, turned towards the point, its rim rolled.
    turned_metal(
        art,
        &[
            (0.034, 0.052),
            (0.036, 0.0555),
            (0.042, 0.054),
            (0.062, 0.045),
            (0.079, 0.026),
            (0.085, 0.009),
        ],
        12,
        steel,
    );
    // Its hollow, as the hand sees it.
    turned_metal(
        art,
        &[(0.0355, 0.0), (0.036, 0.053)],
        12,
        Mat::new(layer::IRON, 0.42, 0.42, 0.45),
    );
    guard(
        art,
        &[
            (-0.102, 0.034, 0.0078, 0.0078),
            (-0.09, 0.034, 0.0042, 0.0042),
            (0.09, 0.034, 0.0042, 0.0042),
            (0.102, 0.034, 0.0078, 0.0078),
        ],
        steel,
    );
    let bow: Vec<_> = [
        (0.034, -0.05),
        (0.016, -0.058),
        (-0.016, -0.06),
        (-0.048, -0.05),
        (-0.072, -0.018),
    ]
    .into_iter()
    .map(|(y, z)| (Vec3::new(0.0, y, z), 0.0042, 0.0036))
    .collect();
    art.smooth(80.0, |a| a.sweep(&bow, 5, 0.0, Vec3::X, true, steel));
    bound_grip(
        art,
        ID,
        &[(-0.062, 0.0118), (-0.02, 0.0142), (0.034, 0.0128)],
        8,
        SWORD_GRIP,
    );
    turned_metal(
        art,
        &[
            (-0.102, 0.0),
            (-0.1, 0.006),
            (-0.09, 0.0155),
            (-0.078, 0.0165),
            (-0.062, 0.0105),
        ],
        8,
        steel,
    );
    button(art, -0.1, 0.0052, steel);
    // The stone is on the side of the cup, tilted as it is, and the blade is so slender that
    // it carries little but a thread.
    for side in [-1.0f32, 1.0] {
        let seat = Vec3::new(0.0478 * side, 0.052, 0.0);
        stone(art, seat, Vec3::new(side, 0.45, 0.0), 0.0074);
    }
    written(art, &[(0.0, 0.1), (0.0, 0.46)], 0.0062, 6);
}

/// A broadsword: a wide blade with a round point behind a basket of iron
/// bars lined in red leather, that shuts the whole hand in. About 0.62
/// long.
pub(super) fn broadsword(art: &mut Art) {
    let metal = art.fitting(SWORD_GUARD);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.52, 0.004, 0.004, 0.001),
            (0.0, 0.505, 0.0205, 0.0205, 0.0035),
            (0.0, 0.465, 0.0325, 0.0325, 0.0055),
            (0.0, 0.3, 0.036, 0.036, 0.0075),
            (0.0, 0.07, 0.0395, 0.0395, 0.0088),
        ],
        SWORD_STEEL.tint,
    );
    // The plate the basket springs from, and its liner.
    let plate = Affine3A::from_scale(Vec3::new(0.82, 1.0, 1.0));
    art.revolve(
        plate,
        &[(0.05, 0.0), (0.05, 0.05), (0.062, 0.052), (0.068, 0.028)],
        8,
        PI / 8.0,
        false,
        metal,
    );
    art.smooth(70.0, |a| {
        a.revolve(
            plate,
            &[(0.044, 0.018), (0.046, 0.043)],
            8,
            PI / 8.0,
            false,
            Mat::new(layer::LEATHER, 0.85, 0.32, 0.26),
        );
    });
    for a in [-125.0f32, -72.0, -24.0, 24.0, 72.0, 125.0] {
        let a = a.to_radians();
        let out = Vec3::new(a.sin() * 0.82, 0.0, -a.cos());
        let bar: Vec<_> = [
            (0.056, 0.047),
            (0.026, 0.058),
            (-0.018, 0.054),
            (-0.058, 0.03),
            (-0.071, 0.012),
        ]
        .into_iter()
        .map(|(y, r)| (out * r + Vec3::Y * y, 0.0075, 0.0042))
        .collect();
        art.sweep(&bar, 4, PI / 4.0, out, false, metal);
    }
    uncapped(art, |a| {
        bound_grip(
            a,
            ID,
            &[(-0.062, 0.0135), (-0.01, 0.0165), (0.05, 0.0145)],
            8,
            SWORD_GRIP,
        )
    });
    turned_metal(
        art,
        &[
            (-0.1, 0.0),
            (-0.098, 0.0085),
            (-0.088, 0.0195),
            (-0.075, 0.0205),
            (-0.062, 0.0125),
        ],
        8,
        metal,
    );
    // The basket hides the guard, so the stone is in the pommel under it.
    gems(art, 0.0, -0.0815, 0.0075);
    written(art, &[(0.0, 0.1), (0.0, 0.43)], 0.0135, 6);
}

/// A gladius: a short broad stabbing blade, nipped at the waist and long
/// in the point, between a half ball and a whole one of turned wood, with
/// a ridged grip of bone. About 0.55 long.
pub(super) fn gladius(art: &mut Art) {
    let brass = art.fitting(GOLD);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.445, 0.0, 0.0, 0.0),
            (0.0, 0.395, 0.0195, 0.0195, 0.006),
            (0.0, 0.335, 0.0395, 0.0395, 0.0085),
            (0.0, 0.285, 0.041, 0.041, 0.009),
            (0.0, 0.19, 0.0335, 0.0335, 0.0095),
            (0.0, 0.125, 0.0345, 0.0345, 0.01),
            (0.0, 0.074, 0.041, 0.041, 0.0105),
        ],
        SWORD_STEEL.tint,
    );
    turned_metal(
        art,
        &[(0.066, 0.0), (0.0665, 0.039), (0.074, 0.04), (0.078, 0.012)],
        10,
        brass,
    );
    art.with_grain(Vec3::Y, |a| {
        turned_metal(
            a,
            &[
                (0.034, 0.012),
                (0.04, 0.029),
                (0.052, 0.0385),
                (0.067, 0.0405),
            ],
            10,
            OAK,
        );
    });
    // The grip, bound between three ridges of bone for the fingers.
    bound_grip(
        art,
        ID,
        &[(-0.048, 0.0142), (0.0, 0.015), (0.038, 0.0142)],
        8,
        SWORD_GRIP,
    );
    for y in [-0.044, 0.028] {
        hooped(art, ID, y - 0.006, y + 0.006, 0.0182, IVORY);
    }
    art.with_grain(Vec3::Y, |a| {
        turned_metal(
            a,
            &[
                (-0.108, 0.0),
                (-0.105, 0.0125),
                (-0.092, 0.026),
                (-0.074, 0.0285),
                (-0.056, 0.021),
                (-0.048, 0.011),
            ],
            10,
            OAK,
        );
    });
    turned_metal(
        art,
        &[(-0.114, 0.0), (-0.111, 0.007), (-0.104, 0.0075)],
        6,
        brass,
    );
    gems(art, 0.0, 0.0585, 0.0072);
    written(art, &[(0.0, 0.105), (0.0, 0.345)], 0.0125, 5);
}

/// A flamberge: a long blade ground in waves from its point to a pair of
/// lugs over the guard, and a two-handed grip. About 0.8 long.
pub(super) fn flamberge(art: &mut Art) {
    let metal = art.fitting(SWORD_GUARD);
    let mut cuts: Vec<Cut> = vec![(0.0, 0.615, 0.0, 0.0, 0.0)];
    const WAVES: f32 = 4.0;
    let (top, foot) = (0.59f32, 0.145f32);
    for i in 0..=24 {
        let u = i as f32 / 24.0;
        let wide = 0.0135 + 0.0115 * (u * 3.0).min(1.0);
        let sway = 0.0125 * (u * WAVES * TAU).sin() * (0.4 + 0.6 * (u * 4.0).min(1.0));
        cuts.push((sway, top + (foot - top) * u, wide, wide, 0.0045 + 0.004 * u));
    }
    // The waves are across the blade, so it is cut square to its length and
    // not to each wave.
    let rows: Vec<[(f32, f32, f32); 3]> = cuts
        .iter()
        .map(|&(z, y, f, b, t)| {
            let at = |s: f32| z - f + (f + b) * s;
            [(at(0.0), y, 0.0), (at(0.5), y, 1.2 * t), (at(1.0), y, 0.0)]
        })
        .collect();
    let ts: Vec<f32> = cuts
        .iter()
        .map(|c| (0.615 - c.1) / (0.615 - foot))
        .collect();
    let ss = [0.0, 0.5, 1.0];
    painted_plate(art, ID, &rows, ss, &ts, BLADE, SWORD_STEEL.tint, false);
    // A legendary one has a thread down its ridge, waved as it is.
    let ridge: Vec<(f32, f32)> = cuts[2..24].iter().rev().map(|&(z, y, ..)| (z, y)).collect();
    written(art, &ridge, 0.011, 0);
    // The blunt stretch above the guard, bound in leather, and its lugs.
    art.taper(
        ID,
        0.07,
        Vec2::new(0.0098, 0.0165),
        0.148,
        Vec2::new(0.0092, 0.0175),
        SWORD_GRIP,
    );
    for s in [-1.0f32, 1.0] {
        spike(
            art,
            Vec3::new(0.0, 0.138, s * 0.012),
            Vec3::new(0.0, 0.176, s * 0.062),
            0.0125,
            GREY,
        );
    }
    guard(
        art,
        &[
            (-0.13, 0.082, 0.0125, 0.0115),
            (-0.112, 0.074, 0.0075, 0.007),
            (-0.03, 0.06, 0.009, 0.0085),
            (0.03, 0.06, 0.009, 0.0085),
            (0.112, 0.074, 0.0075, 0.007),
            (0.13, 0.082, 0.0125, 0.0115),
        ],
        metal,
    );
    uncapped(art, |a| {
        bound_grip(
            a,
            ID,
            &[
                (-0.135, 0.0128),
                (-0.06, 0.0155),
                (0.0, 0.0162),
                (0.052, 0.015),
            ],
            8,
            SWORD_GRIP,
        )
    });
    turned_metal(
        art,
        &[
            (-0.18, 0.0),
            (-0.178, 0.01),
            (-0.165, 0.022),
            (-0.15, 0.022),
            (-0.133, 0.0125),
        ],
        8,
        metal,
    );
    boss(art, (0.046, 0.076), Vec2::new(0.0146, 0.0168), metal);
    gems(art, 0.0, 0.061, 0.0076);
}
