//! The lord: a layer's boss.

use super::*;

/// The lord of a layer: crowned and horned, blackened plate over a tattered
/// blood-red robe, a greatsword in the right hand and the left reaching out.
pub(super) fn lord(art: &mut Art) {
    // Rank cloth in dull blood red is its accent; the crown and trim are
    // tarnished brass, the plate near-black steel.
    let robe = BLOOD_CLOTH;
    let cape = Mat::new(layer::CLOTH, 0.29, 0.045, 0.036);
    let lining = Mat::new(layer::CLOTH, 0.075, 0.03, 0.024);
    let plate = Mat::new(layer::STEEL, 0.25, 0.24, 0.25);
    let gold = Mat::new(layer::STEEL, 0.72, 0.52, 0.25);
    let horn = Mat::new(layer::BONE, 0.46, 0.39, 0.3);
    // Eyes burning like coals in the dark of the helm.
    let glow = Mat::new(layer::PLAIN, 4.0, 1.0, 0.14);

    // Robe skirts down to a ragged hem. Only the lower part shows its
    // lining, through the rags.
    let skirt = Vec3::new(0.0, 0.0, 0.02);
    art.drape(
        skirt,
        (0.0, TAU),
        12,
        &[(0.0, 0.36, 0.32), (0.42, 0.27, 0.22)],
        &[
            0.0, 0.07, 0.02, 0.1, 0.03, 0.0, 0.08, 0.01, 0.06, 0.12, 0.02, 0.05,
        ],
        robe,
        Some(lining),
    );
    art.drape(
        skirt,
        (0.0, TAU),
        12,
        &[(0.42, 0.27, 0.22), (0.8, 0.2, 0.16)],
        &[0.0],
        robe,
        None,
    );
    // Cape behind, from the shoulders to the floor.
    art.drape(
        Vec3::new(0.0, 0.0, 0.02),
        (1.75, TAU - 1.75),
        6,
        &[(0.0, 0.43, 0.43), (0.55, 0.34, 0.33), (1.08, 0.25, 0.21)],
        &[0.04, 0.0, 0.09, 0.02, 0.06, 0.1],
        cape,
        Some(lining),
    );

    // Breastplate, a gold belt and a high collar. The plate's ends are
    // hidden (in the robe below, and facing up out of sight above).
    art.revolve(
        along(
            Vec3::new(0.0, 0.74, 0.02),
            Vec3::new(0.0, 1.1, 0.0),
            1.0,
            0.76,
        ),
        &[(0.0, 0.19), (0.4, 0.21), (0.75, 0.23), (1.0, 0.14)],
        8,
        PI / 8.0,
        false,
        plate,
    );
    art.revolve(
        Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 0.8),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, 0.02),
        ),
        &[(0.73, 0.235), (0.79, 0.24)],
        8,
        PI / 8.0,
        false,
        gold,
    );
    art.revolve(
        Affine3A::IDENTITY,
        &[(1.07, 0.085), (1.17, 0.11)],
        8,
        PI / 8.0,
        false,
        plate,
    );

    // Great pauldrons, spiked.
    art.mirrored(|a| {
        a.ball(
            Vec3::new(0.25, 1.06, 0.01),
            Vec3::new(0.15, 0.1, 0.15),
            8,
            4,
            plate,
        );
        a.taper(
            along(
                Vec3::new(0.27, 1.02, 0.01),
                Vec3::new(0.36, 0.9, 0.01),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::new(0.1, 0.14),
            1.0,
            Vec2::new(0.08, 0.13),
            plate,
        );
        for (base, tip, r) in [
            (
                Vec3::new(0.27, 1.12, 0.01),
                Vec3::new(0.32, 1.27, 0.02),
                0.03,
            ),
            (
                Vec3::new(0.32, 1.1, -0.05),
                Vec3::new(0.39, 1.2, -0.08),
                0.022,
            ),
            (Vec3::new(0.32, 1.1, 0.07), Vec3::new(0.39, 1.2, 0.1), 0.022),
        ] {
            a.cone(base, tip, r, 3, gold);
        }
    });

    // The head: a dark helm with a black void for a face and burning eyes.
    art.part(part::HEAD, |art| {
        art.ball(
            Vec3::new(0.0, 1.205, -0.01),
            Vec3::new(0.075, 0.085, 0.085),
            8,
            4,
            plate,
        );
        art.cuboid(
            Vec3::new(0.0, 1.19, -0.078),
            Vec3::new(0.05, 0.048, 0.018),
            SOCKET,
        );
        art.mirrored(|a| {
            front_poly(
                a,
                -0.0975,
                &[
                    (0.01, 1.194),
                    (0.036, 1.196),
                    (0.034, 1.206),
                    (0.012, 1.204),
                ],
                glow,
            );
        });
        // Crown.
        art.lathe(
            Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.01)),
            &[(1.25, 0.082), (1.3, 0.09)],
            8,
            PI / 8.0,
            gold,
        );
        for k in 0..6 {
            let a = TAU * k as f32 / 6.0;
            let out = Vec3::new(a.sin(), 0.0, -a.cos());
            let base = Vec3::new(0.0, 1.29, -0.01) + out * 0.08;
            let height = if k == 0 { 0.1 } else { 0.07 };
            art.cone(base, base + out * 0.015 + Vec3::Y * height, 0.018, 3, gold);
        }
        // Horns sweeping out and up from the temples.
        art.mirrored(|a| {
            let path = [
                (Vec3::new(0.055, 1.235, 0.0), 0.038),
                (Vec3::new(0.14, 1.26, 0.02), 0.032),
                (Vec3::new(0.2, 1.31, 0.02), 0.022),
                (Vec3::new(0.225, 1.4, -0.03), 0.0),
            ];
            // Open tubes: each joint is buried in the next segment's end.
            for w in path.windows(2) {
                let ((p, rp), (q, rq)) = (w[0], w[1]);
                a.tube(p, q, rp, rq, 5, horn);
            }
        });
    });

    // Arms in plate: the right holds the sword, the left reaches out.
    for (side, [shoulder, elbow, wrist]) in LORD.arms.into_iter().enumerate() {
        art.part(part::arm(side), |art| {
            art.limb(shoulder, elbow, 0.055, 0.046, 6, plate);
        });
        art.part(part::forearm(side), |art| {
            art.limb(elbow, wrist, 0.046, 0.05, 6, plate);
        });
    }
    art.part(part::forearm(part::LEFT), |art| {
        let [_, elbow, wrist] = LORD.arms[1];
        claw_hand(art, elbow, wrist, (0.06, 0.07, 0.01), plate, plate);
    });

    // The greatsword, held point down and forward.
    art.part(part::forearm(part::RIGHT), |art| {
        let [_, elbow, wrist] = LORD.arms[0];
        let grip = wrist + (wrist - elbow).normalize() * 0.035;
        art.ball(grip, Vec3::new(0.04, 0.045, 0.04), 6, 3, plate);
        let mut blade = Art::new(SWORD_DENSITY);
        sword(
            &mut blade,
            Mat::new(layer::STEEL, 0.5, 0.5, 0.52),
            gold,
            Mat::new(layer::LEATHER, 0.62, 0.48, 0.42),
            false,
        );
        let dir = Vec3::new(-0.03, -0.84, -0.54).normalize();
        let xf = Affine3A::from_scale_rotation_translation(
            Vec3::splat(1.6),
            Quat::from_rotation_arc(Vec3::Y, dir),
            grip,
        );
        art.append(&blade.mesh, xf);
    });
}

/// The lord's joints, as modelled: sword low in the right hand, the left
/// reaching out. Its legs are lost in its robe.
pub(super) const LORD: Joints = Joints {
    neck: Vec3::new(0.0, 1.13, -0.01),
    waist: Vec3::new(0.0, 0.76, 0.02),
    arms: [
        [
            Vec3::new(0.24, 1.0, 0.02),
            Vec3::new(0.31, 0.83, -0.05),
            Vec3::new(0.3, 0.74, -0.19),
        ],
        [
            Vec3::new(-0.24, 1.0, 0.02),
            Vec3::new(-0.31, 0.92, -0.15),
            Vec3::new(-0.27, 0.95, -0.32),
        ],
    ],
    legs: None,
};
