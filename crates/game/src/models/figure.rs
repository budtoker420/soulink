//! The hero's own body, for the figure on the inventory screen: standing
//! square to whoever looks, arms a little out from the sides, in a linen
//! shirt and breeches and nothing else. What is worn goes over it
//! ([`crate::figure`]).

use super::brute::hull;
use super::townsfolk::{SKIN, head};
use super::*;
use crate::textures::town as sheet;

const LINEN: Mat = Mat::new(layer::CLOTH, 0.38, 0.31, 0.23);
const BREECHES: Mat = Mat::new(layer::CLOTH, 0.2, 0.155, 0.11);
const CORD: Mat = Mat::new(layer::LEATHER, 0.62, 0.52, 0.42);
const WRAPS: Mat = Mat::new(layer::CLOTH, 0.3, 0.24, 0.18);
const HAIR: Mat = Mat::new(layer::BEAM, 0.5, 0.36, 0.26);
const ROUND: f32 = 70.0;
const ALL_ROUND: (f32, f32) = (-PI, PI);

/// Where the right hand's grip is; the left's is its mirror. The front is
/// -Z and the feet are on y = 0.
pub const GRIP: Vec3 = Vec3::new(0.19, 0.452, -0.05);

/// Builds the body, about a unit tall.
pub fn build_figure() -> MeshData {
    let mut art = Art::new(2.0 * DENSITY);
    art.mirrored(|a| {
        a.smooth(ROUND, |a| {
            // The leg, from the hip to the wrapped shin.
            a.sweep(
                &[
                    (Vec3::new(0.062, 0.52, 0.0), 0.062, 0.066),
                    (Vec3::new(0.07, 0.4, -0.008), 0.056, 0.06),
                    (Vec3::new(0.076, 0.27, -0.012), 0.042, 0.046),
                    (Vec3::new(0.08, 0.235, -0.006), 0.044, 0.046),
                ],
                10,
                PI / 10.0,
                Vec3::NEG_Z,
                false,
                BREECHES,
            );
            a.sweep(
                &[
                    (Vec3::new(0.08, 0.245, -0.004), 0.037, 0.04),
                    (Vec3::new(0.083, 0.18, 0.006), 0.037, 0.043),
                    (Vec3::new(0.086, 0.05, 0.0), 0.024, 0.028),
                ],
                10,
                PI / 10.0,
                Vec3::NEG_Z,
                false,
                WRAPS,
            );
            // A bare foot, turned out a little.
            a.ball(
                Vec3::new(0.093, 0.022, -0.035),
                Vec3::new(0.03, 0.023, 0.062),
                10,
                5,
                SKIN,
            );
            // The arm: a full sleeve gathered at the wrist, and a fist.
            a.sweep(
                &[
                    (Vec3::new(0.128, 0.795, 0.006), 0.052, 0.052),
                    (Vec3::new(0.163, 0.7, 0.008), 0.044, 0.045),
                    (Vec3::new(0.178, 0.62, 0.0), 0.038, 0.04),
                    (Vec3::new(0.188, 0.54, -0.024), 0.037, 0.038),
                    (Vec3::new(0.19, 0.502, -0.036), 0.024, 0.024),
                ],
                10,
                PI / 10.0,
                Vec3::NEG_Z,
                false,
                LINEN,
            );
            // The shoulder, rounding off the sleeve's top.
            a.ball(
                Vec3::new(0.124, 0.787, 0.006),
                Vec3::new(0.054, 0.048, 0.052),
                10,
                6,
                LINEN,
            );
            a.ball(
                Vec3::new(0.19, 0.462, -0.045),
                Vec3::new(0.022, 0.034, 0.026),
                9,
                6,
                SKIN,
            );
            a.ball(
                Vec3::new(0.173, 0.468, -0.066),
                Vec3::new(0.009, 0.022, 0.01),
                6,
                4,
                SKIN,
            );
        });
    });
    // The shirt, hanging out over the breeches, open at the neck.
    let shirt = [
        (Vec3::new(0.0, 0.435, 0.0), 0.138, 0.088),
        (Vec3::new(0.0, 0.53, 0.0), 0.114, 0.076),
        (Vec3::new(0.0, 0.62, 0.0), 0.122, 0.082),
        (Vec3::new(0.0, 0.71, 0.0), 0.142, 0.09),
        (Vec3::new(0.0, 0.775, 0.002), 0.148, 0.084),
        (Vec3::new(0.0, 0.82, 0.004), 0.112, 0.066),
        (Vec3::new(0.0, 0.842, 0.006), 0.062, 0.05),
    ];
    let hem = [0.0, 0.012, 0.004, 0.016, 0.0, 0.01];
    art.smooth(ROUND, |a| {
        hull(a, &shirt, ALL_ROUND, 24, 0.95, &hem, LINEN);
    });
    art.smooth(ROUND, |a| {
        let cord = [
            (Vec3::new(0.0, 0.522, 0.0), 0.121, 0.083),
            (Vec3::new(0.0, 0.536, 0.0), 0.12, 0.082),
        ];
        hull(a, &cord, ALL_ROUND, 24, 0.95, &[], CORD);
    });
    // The slit at its neck, skin in it, and the laces across.
    front_poly(
        &mut art,
        -0.0905,
        &[
            (-0.004, 0.735),
            (0.004, 0.735),
            (0.026, 0.838),
            (-0.026, 0.838),
        ],
        SKIN,
    );
    for y in [0.76, 0.785, 0.81] {
        art.limb(
            Vec3::new(-0.018, y, -0.094),
            Vec3::new(0.018, y + 0.008, -0.094),
            0.0025,
            0.0025,
            5,
            CORD,
        );
    }
    let centre = Vec3::new(0.0, 0.93, -0.004);
    art.smooth(ROUND, |a| {
        a.limb(
            Vec3::new(0.0, 0.8, 0.008),
            Vec3::new(0.0, 0.89, 0.008),
            0.046,
            0.036,
            10,
            SKIN,
        );
    });
    art.scaled(centre, 1.02, |a| {
        a.transformed(Affine3A::from_translation(centre), |a| {
            head(a, sheet::MERCHANT_HEAD, true, false);
            hair(a);
        });
    });
    art.mesh
}

/// Dark hair, combed back off the brow and hanging to the shoulders, and a
/// short beard along the jaw, on a head about its own middle.
fn hair(art: &mut Art) {
    art.smooth(100.0, |a| {
        // Over the crown, its edge the hairline.
        let cap = [
            (Vec3::new(0.0, 0.036, 0.011), 0.0515, 0.061),
            (Vec3::new(0.0, 0.054, 0.011), 0.047, 0.058),
            (Vec3::new(0.0, 0.07, 0.011), 0.034, 0.044),
            (Vec3::new(0.0, 0.08, 0.012), 0.012, 0.016),
        ];
        hull(
            a,
            &cap,
            ALL_ROUND,
            24,
            0.92,
            &[0.008, 0.0, 0.004, 0.0],
            HAIR,
        );
    });
    art.mirrored(|a| {
        a.smooth(100.0, |a| {
            // A fall of it each side, behind the ear.
            a.sweep(
                &[
                    (Vec3::new(0.046, 0.045, 0.008), 0.009, 0.026),
                    (Vec3::new(0.054, 0.005, 0.022), 0.012, 0.024),
                    (Vec3::new(0.055, -0.045, 0.024), 0.014, 0.022),
                    (Vec3::new(0.05, -0.085, 0.016), 0.011, 0.016),
                    (Vec3::new(0.046, -0.105, 0.01), 0.003, 0.005),
                ],
                9,
                0.0,
                Vec3::NEG_Z,
                false,
                HAIR,
            );
        });
    });
    // The beard: round the jaw from ear to ear, open at the mouth.
    let beard = [
        (Vec3::new(0.0, -0.086, -0.022), 0.016, 0.02),
        (Vec3::new(0.0, -0.07, -0.006), 0.036, 0.048),
        (Vec3::new(0.0, -0.05, 0.002), 0.046, 0.0585),
        (Vec3::new(0.0, -0.036, 0.004), 0.0475, 0.0595),
    ];
    art.smooth(100.0, |a| {
        hull(a, &beard, (-1.5, 1.5), 18, 0.93, &[], HAIR);
    });
}
