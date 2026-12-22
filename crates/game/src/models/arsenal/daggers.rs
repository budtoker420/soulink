//! The daggers: everything short enough to go up a sleeve. Each is held as
//! a sword is, but its blade is no longer than a forearm.

use super::*;

/// Metal turned through `profile`, eight-sided and smooth.
fn turned_metal(art: &mut Art, profile: &[(f32, f32)], m: Mat) {
    art.smooth(60.0, |a| {
        a.revolve(ID, profile, 8, PI / 8.0, false, m);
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

/// The plain grip of a dagger: a hand's breadth, bound in leather.
fn held(art: &mut Art) {
    bound_grip(
        art,
        ID,
        &[
            (-0.05, 0.0125),
            (-0.02, 0.0155),
            (0.015, 0.0158),
            (0.046, 0.0135),
        ],
        8,
        SWORD_GRIP,
    );
}

/// The plain "Dagger": a leaf of a blade with two edges, a short cross that
/// droops towards it and a round pommel. About 0.38 long.
pub(in crate::models) fn dagger(art: &mut Art) {
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.3, 0.0, 0.0, 0.0),
            (0.0, 0.272, 0.0105, 0.0105, 0.0038),
            (0.0, 0.225, 0.0195, 0.0195, 0.0058),
            (0.0, 0.165, 0.0235, 0.0235, 0.0068),
            (0.0, 0.105, 0.0205, 0.0205, 0.0075),
            (0.0, 0.062, 0.0225, 0.0225, 0.008),
        ],
        SWORD_STEEL.tint,
    );
    guard(
        art,
        &[
            (-0.062, 0.071, 0.0105, 0.0095),
            (-0.05, 0.064, 0.0065, 0.006),
            (-0.018, 0.054, 0.0085, 0.008),
            (0.018, 0.054, 0.0085, 0.008),
            (0.05, 0.064, 0.0065, 0.006),
            (0.062, 0.071, 0.0105, 0.0095),
        ],
        SWORD_GUARD,
    );
    held(art);
    turned_metal(
        art,
        &[
            (-0.086, 0.0),
            (-0.084, 0.0085),
            (-0.074, 0.0185),
            (-0.062, 0.0185),
            (-0.05, 0.0115),
        ],
        SWORD_GUARD,
    );
}

/// "Dirk": a long straight back and one edge, on a bulbous grip of dark
/// wood under a brass cap, with no guard at all. About 0.42 long.
pub(super) fn dirk(art: &mut Art) {
    one_edged(
        art,
        ID,
        &[
            (0.012, 0.345, 0.0, 0.0, 0.0),
            (0.008, 0.31, 0.0135, 0.0045, 0.0042),
            (0.004, 0.24, 0.0195, 0.0095, 0.0058),
            (0.0, 0.15, 0.0215, 0.0145, 0.0068),
            (0.0, 0.056, 0.0225, 0.0175, 0.0078),
        ],
        Steel::Backed,
        SWORD_STEEL.tint,
    );
    // Two round lobes stand in for a guard.
    for s in [-1.0f32, 1.0] {
        let lobe = [
            (Vec3::new(0.0, 0.026, s * 0.011), 0.007, 0.007),
            (Vec3::new(0.0, 0.037, s * 0.018), 0.0145, 0.0145),
            (Vec3::new(0.0, 0.052, s * 0.017), 0.0135, 0.0135),
            (Vec3::new(0.0, 0.059, s * 0.014), 0.0, 0.0),
        ];
        art.smooth(70.0, |a| a.sweep(&lobe, 7, 0.0, Vec3::Z, false, OAK));
    }
    turned(
        art,
        ID,
        &[
            (-0.068, 0.0205),
            (-0.045, 0.0165),
            (-0.015, 0.0135),
            (0.012, 0.0145),
            (0.045, 0.0165),
        ],
        false,
        OAK,
    );
    turned_metal(
        art,
        &[(-0.077, 0.0), (-0.075, 0.017), (-0.067, 0.0222)],
        GOLD,
    );
}

/// "Stiletto": a square spike of steel with no edge to speak of, a thin
/// cross ending in beads and a bead for a pommel. About 0.41 long.
pub(super) fn stiletto(art: &mut Art) {
    art.revolve(
        ID,
        &[(0.072, 0.0092), (0.2, 0.0076), (0.342, 0.0)],
        4,
        0.0,
        false,
        GREY,
    );
    turned_metal(
        art,
        &[
            (0.05, 0.007),
            (0.056, 0.0135),
            (0.066, 0.0125),
            (0.077, 0.0085),
        ],
        GREY,
    );
    guard(
        art,
        &[
            (-0.055, 0.052, 0.0095, 0.0095),
            (-0.045, 0.052, 0.0042, 0.0042),
            (0.045, 0.052, 0.0042, 0.0042),
            (0.055, 0.052, 0.0095, 0.0095),
        ],
        GREY,
    );
    corded(art, -0.045, 0.046, 0.0122, MADDER);
    turned_metal(
        art,
        &[
            (-0.074, 0.0),
            (-0.072, 0.0075),
            (-0.061, 0.0145),
            (-0.05, 0.0125),
            (-0.043, 0.0125),
        ],
        GREY,
    );
}

/// "Kris": a blade ground in waves that flares out on one side over a hilt
/// carved of old bone. About 0.41 long.
pub(super) fn kris(art: &mut Art) {
    let (top, foot) = (0.319f32, 0.07f32);
    let mut rows = vec![[(0.0, 0.335, 0.0); 3]];
    for i in 0..=16 {
        let u = i as f32 / 16.0;
        let wide = 0.0075 + 0.0105 * (u * 2.2).min(1.0);
        let sway = 0.0115 * (u * 3.0 * TAU).sin() * (0.5 + 0.5 * u);
        // The flare over the hand is all on the back.
        let flare = 0.028 * ((u - 0.82) / 0.18).max(0.0);
        let y = top + (foot - top) * u;
        let (fore, back) = (sway - wide, sway + wide + flare);
        rows.push([
            (fore, y, 0.0),
            ((fore + back) / 2.0, y, 0.0045 + 0.003 * u),
            (back, y, 0.0),
        ]);
    }
    let ts: Vec<f32> = rows
        .iter()
        .map(|r| (0.335 - r[0].1) / (0.335 - foot))
        .collect();
    let ss = [0.0, 0.5, 1.0];
    painted_plate(art, ID, &rows, ss, &ts, BLADE, SWORD_STEEL.tint, false);
    turned_metal(
        art,
        &[(0.05, 0.012), (0.056, 0.019), (0.066, 0.02), (0.073, 0.012)],
        GOLD,
    );
    // The hilt bows forward at its foot, as a bird's head would.
    let hilt = [
        (Vec3::new(0.0, 0.055, 0.0), 0.0115, 0.0135),
        (Vec3::new(0.0, 0.015, 0.002), 0.0135, 0.0155),
        (Vec3::new(0.0, -0.025, 0.003), 0.0125, 0.0145),
        (Vec3::new(0.0, -0.05, -0.004), 0.0145, 0.018),
        (Vec3::new(0.0, -0.066, -0.021), 0.0115, 0.0135),
        (Vec3::new(0.0, -0.068, -0.037), 0.0, 0.0),
    ];
    art.smooth(70.0, |a| a.sweep(&hilt, 7, 0.0, Vec3::Z, false, IVORY));
}

/// "Kukri": a heavy blade bent forward like an elbow, broad below the
/// bend, on a grip of dark wood with a flared foot. About 0.4 long.
pub(super) fn kukri(art: &mut Art) {
    one_edged(
        art,
        ID,
        &[
            (-0.074, 0.31, 0.0, 0.0, 0.0),
            (-0.066, 0.285, 0.0165, 0.01, 0.0045),
            (-0.044, 0.235, 0.0285, 0.0155, 0.0065),
            (-0.013, 0.18, 0.0275, 0.0165, 0.008),
            (0.008, 0.125, 0.0175, 0.0145, 0.009),
            (0.002, 0.056, 0.0165, 0.015, 0.0095),
        ],
        Steel::Forged,
        SWORD_STEEL.tint,
    );
    hooped(art, ID, 0.043, 0.06, 0.0185, GOLD);
    turned(
        art,
        ID,
        &[
            (-0.07, 0.0235),
            (-0.05, 0.0165),
            (-0.018, 0.0158),
            (-0.01, 0.0178),
            (-0.002, 0.0158),
            (0.045, 0.0145),
        ],
        false,
        OAK,
    );
    turned_metal(
        art,
        &[(-0.076, 0.0), (-0.075, 0.021), (-0.069, 0.0245)],
        GOLD,
    );
}

/// "Baselard": a broad wedge of a blade between two straight bars, so that
/// the hilt stands like a capital I. About 0.4 long.
pub(super) fn baselard(art: &mut Art) {
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.319, 0.0, 0.0, 0.0),
            (0.0, 0.24, 0.0135, 0.0135, 0.0052),
            (0.0, 0.15, 0.0245, 0.0245, 0.007),
            (0.0, 0.06, 0.0345, 0.0345, 0.0085),
        ],
        SWORD_STEEL.tint,
    );
    guard(
        art,
        &[
            (-0.056, 0.053, 0.0105, 0.0085),
            (0.056, 0.053, 0.0105, 0.0085),
        ],
        SWORD_GUARD,
    );
    held(art);
    guard(
        art,
        &[
            (-0.043, -0.056, 0.0115, 0.0085),
            (0.043, -0.056, 0.0115, 0.0085),
        ],
        SWORD_GUARD,
    );
}

/// "Poniard": a slender blade, behind gilt quillons curled in an S. About 0.43
/// long.
pub(super) fn poniard(art: &mut Art) {
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.352, 0.0, 0.0, 0.0),
            (0.0, 0.3, 0.0078, 0.0078, 0.0046),
            (0.0, 0.18, 0.0118, 0.0118, 0.0062),
            (0.0, 0.06, 0.0152, 0.0152, 0.0075),
        ],
        SWORD_STEEL.tint,
    );
    guard(
        art,
        &[
            (-0.074, 0.09, 0.0085, 0.0085),
            (-0.067, 0.072, 0.0052, 0.0052),
            (-0.05, 0.057, 0.006, 0.0058),
            (0.0, 0.053, 0.008, 0.0075),
            (0.05, 0.049, 0.006, 0.0058),
            (0.067, 0.034, 0.0052, 0.0052),
            (0.074, 0.016, 0.0085, 0.0085),
        ],
        GOLD,
    );
    held(art);
    turned_metal(
        art,
        &[
            (-0.088, 0.0),
            (-0.086, 0.0055),
            (-0.076, 0.0135),
            (-0.063, 0.0165),
            (-0.05, 0.011),
        ],
        GOLD,
    );
}
