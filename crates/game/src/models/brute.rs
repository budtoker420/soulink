//! The brute: a layer's sub-boss.

use super::*;

/// An armoured brute in a wide stance, a spiked club raised in its right
/// fist, ready to bring it down.
pub(super) fn brute(art: &mut Art) {
    // Dull iron and layered leather and hide in earth colours, with
    // tarnished brass as its one accent.
    let iron = Mat::new(layer::IRON, 0.8, 0.75, 0.7);
    let leather = Mat::new(layer::LEATHER, 1.0, 0.95, 0.9);
    let flesh = Mat::new(layer::FLESH, 0.66, 0.52, 0.41);
    let wood = Mat::new(layer::WOOD, 0.8, 0.75, 0.68);
    let brass = Mat::new(layer::STEEL, 0.66, 0.5, 0.26);
    // Eyes catching the torch through the slit: a dull ember, not a lamp.
    let slit_glow = Mat::new(layer::PLAIN, 1.4, 0.42, 0.07);
    let hide = Mat::new(layer::CLOTH, 0.4, 0.3, 0.2);
    let lining = Mat::new(layer::CLOTH, 0.1, 0.075, 0.055);

    // Legs: thick leather thighs, iron greaves and knee cops, heavy boots.
    let feet = [
        (Vec3::new(0.18, 0.045, 0.17), Vec3::new(0.18, 0.03, -0.01)),
        (Vec3::new(-0.17, 0.045, 0.01), Vec3::new(-0.17, 0.03, -0.17)),
    ];
    let legs = BRUTE.legs.expect("the brute has legs");
    for (side, ([hip, knee, ankle], (heel, toe))) in legs.into_iter().zip(feet).enumerate() {
        art.part(part::thigh(side), |art| {
            art.tube(hip, knee, 0.08, 0.066, 6, leather);
        });
        art.part(part::shin(side), |art| {
            art.tube(knee, ankle, 0.07, 0.058, 6, iron);
            art.taper(
                along(
                    knee + Vec3::new(0.0, -0.05, -0.03),
                    knee + Vec3::new(0.0, 0.05, -0.04),
                    1.0,
                    1.0,
                ),
                0.0,
                Vec2::new(0.05, 0.04),
                1.0,
                Vec2::new(0.045, 0.03),
                iron,
            );
            art.beam(
                heel,
                toe,
                Vec2::new(0.055, 0.045),
                Vec2::new(0.06, 0.03),
                leather,
            );
        });
    }

    // A kilt of ragged hide over the hips, and a heavy belt.
    art.drape(
        Vec3::new(0.0, 0.0, 0.02),
        (0.0, TAU),
        8,
        &[(0.34, 0.25, 0.2), (0.6, 0.23, 0.17)],
        &[0.0, 0.035, 0.0, 0.05, 0.01, 0.0, 0.04, 0.02],
        hide,
        Some(lining),
    );
    art.revolve(
        Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 0.78),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, 0.02),
        ),
        &[(0.54, 0.25), (0.63, 0.255)],
        8,
        PI / 8.0,
        false,
        leather,
    );
    // A big brass buckle.
    art.cuboid(
        Vec3::new(0.0, 0.585, -0.182),
        Vec3::new(0.055, 0.048, 0.016),
        brass,
    );

    // A barrel chest in an iron breastplate, leaning forward, with a strap
    // round the belly.
    let (waist, neck) = (Vec3::new(0.0, 0.58, 0.03), Vec3::new(0.0, 1.08, -0.01));
    // Open ends: the waist is inside the belt, and the top (under the helm)
    // faces up, out of sight of anyone standing.
    art.revolve(
        along(waist, neck, 1.0, 0.72),
        &[
            (0.0, 0.22),
            (0.3, 0.25),
            (0.65, 0.29),
            (0.88, 0.27),
            (1.0, 0.15),
        ],
        8,
        PI / 8.0,
        false,
        iron,
    );
    let at = |t: f32| waist + (neck - waist) * t;
    art.revolve(
        along(at(0.36), at(0.46), 1.0, 0.72),
        &[(0.0, 0.29), (1.0, 0.3)],
        8,
        PI / 8.0,
        false,
        leather,
    );

    // A small head in a bucket helm, sunk between the shoulders, eyes
    // glinting through the slit.
    art.part(part::HEAD, |art| {
        art.lathe(
            along(
                Vec3::new(0.0, 1.05, -0.04),
                Vec3::new(0.0, 1.245, -0.05),
                1.0,
                1.0,
            ),
            &[(0.0, 0.08), (0.72, 0.085), (1.0, 0.0)],
            8,
            PI / 8.0,
            iron,
        );
        // A blade of a crest from brow to nape, so the helm is not a bucket.
        art.taper(
            Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.045)),
            1.19,
            Vec2::new(0.012, 0.1),
            1.29,
            Vec2::new(0.0, 0.06),
            iron,
        );
        let (y, w, h) = (1.16, 0.055, 0.009);
        front_poly(
            art,
            -0.1215,
            &[(-w, y - h), (w, y - h), (w, y + h), (-w, y + h)],
            SOCKET,
        );
        art.mirrored(|a| {
            front_poly(
                a,
                -0.1225,
                &[
                    (0.016, y - 0.005),
                    (0.036, y - 0.005),
                    (0.036, y + 0.005),
                    (0.016, y + 0.005),
                ],
                slit_glow,
            );
        });
    });

    // Pauldrons, each over a second plate and topped with a spike and a
    // brass boss: the brute's silhouette is all shoulder.
    art.mirrored(|a| {
        a.ball(
            Vec3::new(0.3, 1.02, 0.01),
            Vec3::new(0.15, 0.105, 0.16),
            8,
            4,
            iron,
        );
        a.taper(
            along(
                Vec3::new(0.33, 0.99, 0.01),
                Vec3::new(0.43, 0.86, 0.01),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::new(0.04, 0.15),
            1.0,
            Vec2::new(0.03, 0.13),
            iron,
        );
        a.cuboid(
            Vec3::new(0.31, 1.06, -0.14),
            Vec3::new(0.03, 0.03, 0.012),
            brass,
        );
        a.cone(
            Vec3::new(0.32, 1.09, 0.01),
            Vec3::new(0.37, 1.2, 0.02),
            0.028,
            4,
            iron,
        );
    });

    // Left arm hangs forward, fist clenched; right arm raises the club.
    for (side, [shoulder, elbow, wrist]) in BRUTE.arms.into_iter().enumerate() {
        art.part(part::arm(side), |art| {
            art.limb(shoulder, elbow, 0.085, 0.072, 6, flesh);
        });
        art.part(part::forearm(side), |art| {
            art.limb(elbow, wrist, 0.072, 0.06, 6, flesh);
            let d = wrist - elbow;
            art.tube(elbow + d * 0.3, elbow + d * 0.95, 0.08, 0.07, 6, iron);
            let fist = wrist + d.normalize() * 0.045;
            art.ball(fist, Vec3::new(0.07, 0.064, 0.07), 6, 3, leather);
        });
    }

    // The club: a knotted haft swelling to an iron-banded, spiked head.
    art.part(part::forearm(part::RIGHT), |art| {
        let [_, elbow, wrist] = BRUTE.arms[0];
        let fist = wrist + (wrist - elbow).normalize() * 0.045;
        // Nearly in line with the forearm, so it comes down with the arm.
        let dir = Vec3::new(-0.1, 0.96, -0.26).normalize();
        let (butt, top) = (fist - dir * 0.1, fist + dir * 0.45);
        art.lathe(
            along(butt, top, 1.0, 1.0),
            &[(0.0, 0.03), (0.5, 0.045), (0.75, 0.084), (1.0, 0.07)],
            6,
            PI / 6.0,
            wood,
        );
        let at = |t: f32| butt + (top - butt) * t;
        art.revolve(
            along(at(0.62), at(0.7), 1.0, 1.0),
            &[(0.0, 0.08), (1.0, 0.084)],
            6,
            PI / 6.0,
            false,
            iron,
        );
        let frame = along(butt, top, 1.0, 1.0);
        let (sx, sz) = (
            frame.transform_vector3(Vec3::X).normalize(),
            frame.transform_vector3(Vec3::Z).normalize(),
        );
        for (t, a) in [
            (0.8, 0.0),
            (0.8, 2.1),
            (0.8, 4.2),
            (0.92, 1.05),
            (0.92, 3.15),
            (0.92, 5.25),
        ] {
            let out = sx * f32::sin(a) - sz * f32::cos(a);
            let base = at(t) + out * 0.07;
            art.cone(base, base + out * 0.06, 0.018, 3, iron);
        }
    });
}

/// The brute's joints, as modelled: a wide stance, the club raised.
pub(super) const BRUTE: Joints = Joints {
    neck: Vec3::new(0.0, 1.07, -0.04),
    waist: Vec3::new(0.0, 0.58, 0.03),
    arms: [
        [
            Vec3::new(0.34, 0.97, 0.02),
            Vec3::new(0.42, 0.8, 0.05),
            Vec3::new(0.36, 0.99, -0.08),
        ],
        [
            Vec3::new(-0.34, 0.97, 0.02),
            Vec3::new(-0.4, 0.74, -0.03),
            Vec3::new(-0.37, 0.53, -0.13),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.13, 0.52, 0.03),
            Vec3::new(0.17, 0.28, 0.07),
            Vec3::new(0.18, 0.07, 0.12),
        ],
        [
            Vec3::new(-0.13, 0.52, 0.03),
            Vec3::new(-0.17, 0.29, -0.08),
            Vec3::new(-0.17, 0.07, -0.05),
        ],
    ]),
};
