//! The black market trader, who stands at the dead end of the Town's south
//! lane for a Thief alone (spec 4.6). Built as the other townsfolk are (see
//! [`super::townsfolk`]), with a head that turns on the neck, dressed in
//! the shared finishes, tinted: the town sheet has no room left.

use super::brute::{hull, lid};
use super::townsfolk::{SKIN, hand, head};
use super::*;
use crate::textures::town as sheet;

/// Where faces meet at less than this, cloth and skin are rounded off.
const ROUND: f32 = 70.0;
/// All the way round, from the back to the back.
const ROUND_ARC: (f32, f32) = (-PI, PI);

/// The top of the neck, where the head turns.
pub(super) const SMUGGLER_NECK: Vec3 = Vec3::new(0.0, 0.8, -0.004);
/// The middle of the head from the top of the neck.
pub(super) const SMUGGLER_HEAD: Vec3 = Vec3::new(0.0, 0.068, -0.02);

/// The long cloak and its hood, the grey of coal ash.
const CLOAK: Mat = Mat::new(layer::CLOTH, 0.17, 0.17, 0.2);
/// Its lining, darker still.
const LINING: Mat = Mat::new(layer::CLOTH, 0.09, 0.07, 0.09);
/// The coat under it.
const COAT: Mat = Mat::new(layer::LEATHER, 0.3, 0.26, 0.24);
const STRAP: Mat = Mat::new(layer::LEATHER, 0.56, 0.44, 0.33);
/// The kerchief over the nose and mouth, a faded wine red.
const KERCHIEF: Mat = Mat::new(layer::CLOTH, 0.36, 0.1, 0.1);
/// How far round from the front the cloak's edges hang on either side.
const OPEN: f32 = 0.7;

/// A lean figure in a long ash-grey cloak and hood, a kerchief up over the
/// nose, the cloak held open by one hand on what hangs inside it: a row of
/// little bottles down a strap, and knives through the belt.
pub(super) fn smuggler(art: &mut Art) {
    let shoe = Mat::new(layer::LEATHER, 0.3, 0.25, 0.22);
    art.mirrored(|a| {
        a.smooth(60.0, |a| {
            a.beam(
                Vec3::new(0.048, 0.019, -0.03),
                Vec3::new(0.054, 0.014, -0.128),
                Vec2::new(0.027, 0.018),
                Vec2::new(0.019, 0.011),
                shoe,
            );
        });
    });
    // The coat, close to the body down to the knee, and the legs under it.
    let trousers = Mat::new(layer::CLOTH, 0.12, 0.11, 0.1);
    art.mirrored(|a| {
        a.smooth(ROUND, |a| {
            a.limb(
                Vec3::new(0.047, 0.02, -0.004),
                Vec3::new(0.045, 0.34, 0.0),
                0.03,
                0.042,
                6,
                trousers,
            );
        });
    });
    let coat = [
        (Vec3::new(0.0, 0.27, 0.0), 0.108, 0.084),
        (Vec3::new(0.0, 0.46, 0.0), 0.092, 0.074),
        (Vec3::new(0.0, 0.62, 0.0), 0.112, 0.082),
        (Vec3::new(0.0, 0.72, 0.002), 0.118, 0.08),
        (Vec3::new(0.0, 0.775, 0.0), 0.06, 0.054),
    ];
    art.smooth(ROUND, |a| {
        hull(a, &coat, ROUND_ARC, 12, 1.0, &[], COAT);
        let top = Vec3::new(0.0, 0.79, 0.0);
        lid(a, coat[4], ROUND_ARC, 12, 1.0, top, true, COAT);
    });
    let belt = [
        (Vec3::new(0.0, 0.452, 0.0), 0.096, 0.078),
        (Vec3::new(0.0, 0.485, 0.0), 0.097, 0.079),
    ];
    art.smooth(ROUND, |a| hull(a, &belt, ROUND_ARC, 12, 1.0, &[], STRAP));
    wares(art);
    cloak(art);
    arms(art);
    art.part(part::HEAD, |a| {
        let centre = SMUGGLER_NECK + SMUGGLER_HEAD;
        a.smooth(ROUND, |a| {
            a.limb(
                SMUGGLER_NECK - Vec3::new(0.0, 0.04, 0.0),
                centre + Vec3::new(0.0, -0.05, 0.014),
                0.036,
                0.032,
                7,
                SKIN,
            );
        });
        a.transformed(Affine3A::from_translation(centre), |a| {
            head(a, sheet::MERCHANT_HEAD, false, false);
            kerchief(a);
            hood(a);
        });
    });
}

/// What hangs inside the cloak: bottles of three colours down a strap
/// across the chest, and the hilts of two knives at the belt.
fn wares(art: &mut Art) {
    let (from, to) = (
        Vec3::new(0.07, 0.7, -0.074),
        Vec3::new(-0.062, 0.49, -0.077),
    );
    let flat = Vec2::new(0.013, 0.004);
    art.beam(from, to, flat, flat, STRAP);
    let cork = Mat::new(layer::WOOD, 0.8, 0.66, 0.5);
    let glass = [
        Mat::new(layer::PLAIN, 0.16, 0.42, 0.1),
        Mat::new(layer::PLAIN, 0.46, 0.09, 0.07),
        Mat::new(layer::PLAIN, 0.14, 0.2, 0.44),
    ];
    for (i, glass) in glass.into_iter().enumerate() {
        let at = from.lerp(to, 0.24 + 0.26 * i as f32) + Vec3::new(0.0, -0.012, -0.012);
        art.lathe(
            Affine3A::from_translation(at),
            &[
                (-0.022, 0.008),
                (-0.014, 0.0125),
                (0.004, 0.0125),
                (0.014, 0.005),
            ],
            6,
            0.0,
            glass,
        );
        art.limb(
            at + Vec3::Y * 0.013,
            at + Vec3::Y * 0.023,
            0.006,
            0.005,
            5,
            cork,
        );
    }
    let iron = Mat::new(layer::IRON, 0.8, 0.78, 0.76);
    for (x, lean) in [(0.03, 0.18f32), (0.056, 0.3)] {
        let foot = Vec3::new(x, 0.478, -0.082);
        let up = Vec3::new(lean, 0.95, -0.1).normalize();
        art.beam(
            foot - Vec3::X * 0.016,
            foot + Vec3::X * 0.016,
            Vec2::splat(0.0045),
            Vec2::splat(0.0045),
            iron,
        );
        art.limb(foot, foot + up * 0.052, 0.0065, 0.0075, 5, STRAP);
    }
}

/// The cloak: from the shoulders to the ankles, open down the front, dark
/// within, ragged along the hem.
fn cloak(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, 0.055, 0.02), 0.196, 0.176),
        (Vec3::new(0.0, 0.25, 0.014), 0.178, 0.152),
        (Vec3::new(0.0, 0.46, 0.008), 0.162, 0.13),
        (Vec3::new(0.0, 0.64, 0.004), 0.164, 0.118),
        (Vec3::new(0.0, 0.735, 0.004), 0.142, 0.104),
        (Vec3::new(0.0, 0.79, 0.002), 0.07, 0.066),
    ];
    let hem = [0.0, 0.02, 0.006, 0.026, 0.01, 0.0, 0.018, 0.008];
    let (from, to) = (OPEN, TAU - OPEN);
    art.smooth(ROUND, |a| hull(a, &rings, (from, to), 12, 1.0, &hem, CLOAK));
    let inside: Vec<(Vec3, f32, f32)> = rings
        .iter()
        .map(|&(c, rx, rz)| (c, rx - 0.006, rz - 0.006))
        .collect();
    let back: Vec<f32> = hem.iter().rev().copied().collect();
    art.smooth(ROUND, |a| {
        hull(a, &inside, (to, from), 12, 1.0, &back, LINING);
    });
    // The clasp at the throat.
    art.block(
        Vec3::new(-0.013, 0.752, -0.078),
        Vec3::new(0.013, 0.772, -0.062),
        Mat::new(layer::IRON, 0.7, 0.66, 0.6),
    );
}

/// The arms: the right drawing the cloak's edge aside, the left hand held
/// low before the belt, palm up, for the coin.
fn arms(art: &mut Art) {
    let right = [
        Vec3::new(0.118, 0.715, 0.0),
        Vec3::new(0.15, 0.555, -0.03),
        Vec3::new(0.148, 0.555, -0.128),
    ];
    let left = [
        Vec3::new(-0.118, 0.715, 0.0),
        Vec3::new(-0.142, 0.545, -0.03),
        Vec3::new(-0.076, 0.53, -0.15),
    ];
    let glove = Mat::new(layer::LEATHER, 0.44, 0.36, 0.3);
    for [shoulder, elbow, wrist] in [right, left] {
        art.smooth(ROUND, |a| {
            a.limb(elbow, shoulder, 0.031, 0.038, 7, CLOAK);
            a.limb(elbow, wrist, 0.032, 0.024, 7, COAT);
            a.tube(
                elbow.lerp(wrist, 0.6),
                elbow.lerp(wrist, 0.96),
                0.032,
                0.029,
                7,
                glove,
            );
        });
        let dir = (wrist - elbow).normalize();
        hand(art, wrist + dir * 0.018, 0.95);
    }
}

/// The kerchief about the middle of the head: over the nose, down past the
/// chin, tied behind.
fn kerchief(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, -0.098, -0.026), 0.022, 0.024),
        (Vec3::new(0.0, -0.07, -0.01), 0.043, 0.055),
        (Vec3::new(0.0, -0.045, -0.002), 0.051, 0.064),
        (Vec3::new(0.0, -0.016, 0.0), 0.053, 0.069),
    ];
    let arc = (-1.9, 1.9);
    art.smooth(ROUND, |a| {
        hull(a, &rings, arc, 10, 0.95, &[], KERCHIEF);
        let foot = Vec3::new(0.0, -0.106, -0.034);
        lid(a, rings[0], arc, 10, 0.95, foot, false, KERCHIEF);
    });
}

/// The hood about the middle of the head, drawn well forward and coming to
/// a point behind.
fn hood(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, -0.11, 0.022), 0.098, 0.09),
        (Vec3::new(0.0, -0.06, 0.01), 0.072, 0.082),
        (Vec3::new(0.0, -0.02, 0.002), 0.065, 0.082),
        (Vec3::new(0.0, 0.025, 0.0), 0.065, 0.084),
        (Vec3::new(0.0, 0.062, 0.006), 0.058, 0.078),
        (Vec3::new(0.0, 0.088, 0.018), 0.04, 0.06),
        (Vec3::new(0.0, 0.1, 0.034), 0.018, 0.034),
    ];
    let apex = Vec3::new(0.0, 0.108, 0.06);
    let (from, to) = (0.62, TAU - 0.62);
    art.smooth(ROUND, |a| {
        hull(a, &rings, (from, to), 10, 1.0, &[], CLOAK);
        lid(a, rings[6], (from, to), 10, 1.0, apex, true, CLOAK);
    });
    let inside: Vec<(Vec3, f32, f32)> = rings
        .iter()
        .map(|&(c, rx, rz)| (c, rx - 0.005, rz - 0.005))
        .collect();
    let under = apex - Vec3::new(0.0, 0.006, 0.0);
    art.smooth(ROUND, |a| {
        hull(a, &inside, (to, from), 10, 1.0, &[], LINING);
        lid(a, inside[6], (to, from), 10, 1.0, under, false, LINING);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smuggler_is_a_shape_of_their_own() {
        let (lo, hi) = bounds(Model::Smuggler);
        // Leaner than the trainer, and with nothing on the back as the
        // merchant has; the cloak hangs wider at the foot than the
        // jeweller's robe.
        let (tlo, thi) = bounds(Model::Trainer);
        assert!(hi.x - lo.x < thi.x - tlo.x);
        let (_, mhi) = bounds(Model::Merchant);
        assert!(hi.z < mhi.z - 0.02, "{} against {}", hi.z, mhi.z);
        let foot = |m: Model| {
            build(m)
                .vertices
                .iter()
                .filter(|v| v.position[1] < 0.12)
                .map(|v| v.position[0].abs())
                .fold(0.0, f32::max)
        };
        assert!(foot(Model::Smuggler) > foot(Model::Jeweller) * 1.3);
    }
}
