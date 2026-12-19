//! The skeleton, its skull and claws, and what its elites wear.

use super::*;

/// A walking skeleton, mid-stride: left foot forward, right hand reaching.
pub(super) fn skeleton(art: &mut Art) {
    // Old tan bone, never white; the shade is the dirtier underside.
    let bone = Mat::new(layer::BONE, 0.9, 0.84, 0.7);
    let shade = Mat::new(layer::BONE, 0.62, 0.57, 0.48);
    let rag = Mat::new(layer::CLOTH, 0.2, 0.17, 0.11);

    // Skull: a rounded cranium, a flat face with dark sockets, and a jaw,
    // built a size up so the head reads from across a room.
    art.part(part::HEAD, |art| {
        art.scaled(SKULL_PIVOT, SKULL_SCALE, |art| skull(art, bone));
    });

    // Spine, neck and lumbar vertebrae.
    art.limb(
        Vec3::new(0.0, 0.45, 0.045),
        Vec3::new(0.0, 0.82, 0.02),
        0.02,
        0.017,
        4,
        shade,
    );
    for y in [0.53, 0.56] {
        art.cuboid(
            Vec3::new(0.0, y, 0.045),
            Vec3::new(0.03, 0.011, 0.022),
            bone,
        );
    }

    // Ribcage: two-sided hoops, open at the front, dipping towards the
    // breastbone.
    let ribs = [
        (0.745, 0.08, 0.056),
        (0.705, 0.097, 0.066),
        (0.665, 0.103, 0.07),
        (0.625, 0.096, 0.066),
    ];
    for (y, rx, rz) in ribs {
        let points: Vec<Vec3> = (0..=6)
            .map(|k| {
                let a = 0.55 + (TAU - 1.1) * k as f32 / 6.0;
                let dip = 0.025 * (1.0 + a.cos()) * 0.5;
                Vec3::new(rx * a.sin(), y - dip, -0.005 - rz * a.cos())
            })
            .collect();
        art.band(&points, 0.024, bone, shade);
    }
    art.beam(
        Vec3::new(0.0, 0.6, -0.072),
        Vec3::new(0.0, 0.765, -0.062),
        Vec2::new(0.014, 0.007),
        Vec2::new(0.017, 0.007),
        bone,
    );
    // Collarbones, ending in knobbly shoulders.
    art.mirrored(|a| {
        a.limb(
            Vec3::new(0.01, 0.768, -0.056),
            Vec3::new(0.14, 0.776, -0.005),
            0.013,
            0.017,
            4,
            bone,
        );
    });

    // Pelvis: the sacrum, two flaring hip blades and the pubic arch.
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, 0.035)),
        0.43,
        Vec2::new(0.02, 0.016),
        0.51,
        Vec2::new(0.034, 0.018),
        bone,
    );
    art.mirrored(|a| {
        a.taper(
            along(
                Vec3::new(0.028, 0.45, 0.014),
                Vec3::new(0.084, 0.515, 0.0),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::new(0.016, 0.012),
            1.0,
            Vec2::new(0.032, 0.008),
            bone,
        );
        a.limb(
            Vec3::new(0.065, 0.45, -0.008),
            Vec3::new(0.0, 0.425, -0.036),
            0.013,
            0.013,
            4,
            bone,
        );
    });
    // A rotted loincloth hanging from the hips.
    art.beam(
        Vec3::new(0.0, 0.47, -0.05),
        Vec3::new(0.0, 0.33, -0.075),
        Vec2::new(0.05, 0.006),
        Vec2::new(0.036, 0.005),
        rag,
    );

    // Legs: left forward, right pushing off behind. Slightly over-thick, so
    // they read as bones at a distance rather than as wires.
    let feet = [
        (Vec3::new(0.08, 0.062, 0.15), Vec3::new(0.08, 0.01, 0.045)),
        (
            Vec3::new(-0.08, 0.018, -0.06),
            Vec3::new(-0.085, 0.01, -0.185),
        ),
    ];
    let legs = SKELETON.legs.expect("the skeleton has legs");
    for (side, ([hip, knee, ankle], (heel, toe))) in legs.into_iter().zip(feet).enumerate() {
        art.part(part::thigh(side), |art| {
            art.bone(hip, knee, 0.025, bone);
        });
        art.part(part::shin(side), |art| {
            art.bone(knee, ankle, 0.02, bone);
            art.beam(
                heel,
                toe,
                Vec2::new(0.022, 0.018),
                Vec2::new(0.032, 0.01),
                bone,
            );
        });
    }

    // Arms: the right reaches for the player, the left swings back.
    for (side, [shoulder, elbow, wrist]) in SKELETON.arms.into_iter().enumerate() {
        art.part(part::arm(side), |art| {
            art.bone(shoulder, elbow, 0.02, bone);
        });
        art.part(part::forearm(side), |art| {
            art.bone(elbow, wrist, 0.016, bone);
            claw_hand(art, elbow, wrist, (0.048, 0.055, 0.009), bone, bone);
        });
    }
}

/// The skeleton's joints, as modelled: mid-stride, right hand reaching.
pub(super) const SKELETON: Joints = Joints {
    neck: SKULL_PIVOT,
    waist: Vec3::new(0.0, 0.47, 0.03),
    arms: [
        [
            Vec3::new(0.14, 0.765, 0.0),
            Vec3::new(0.168, 0.635, -0.1),
            Vec3::new(0.14, 0.625, -0.27),
        ],
        [
            Vec3::new(-0.14, 0.765, 0.0),
            Vec3::new(-0.168, 0.6, 0.05),
            Vec3::new(-0.16, 0.455, 0.0),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.07, 0.46, 0.0),
            Vec3::new(0.08, 0.25, 0.045),
            Vec3::new(0.08, 0.075, 0.13),
        ],
        [
            Vec3::new(-0.07, 0.46, 0.0),
            Vec3::new(-0.08, 0.265, -0.07),
            Vec3::new(-0.08, 0.05, -0.085),
        ],
    ]),
};
/// The skull is modelled at the old size and scaled up about the top of
/// the neck.
pub(super) const SKULL_PIVOT: Vec3 = Vec3::new(0.0, 0.82, -0.02);
pub(super) const SKULL_SCALE: f32 = 1.15;

/// The skull at its modelled size: cranium, face, sockets, teeth and jaw.
pub(super) fn skull(art: &mut Art, bone: Mat) {
    art.ball(
        Vec3::new(0.0, 0.886, -0.016),
        Vec3::new(0.066, 0.064, 0.076),
        8,
        4,
        bone,
    );
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.058)),
        0.836,
        Vec2::new(0.04, 0.032),
        0.884,
        Vec2::new(0.054, 0.032),
        bone,
    );
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.05)),
        0.8,
        Vec2::new(0.03, 0.035),
        0.832,
        Vec2::new(0.04, 0.035),
        bone,
    );
    let face = -0.0915;
    art.mirrored(|a| {
        front_poly(
            a,
            face,
            &[
                (0.008, 0.861),
                (0.03, 0.854),
                (0.043, 0.865),
                (0.04, 0.88),
                (0.022, 0.885),
                (0.008, 0.876),
            ],
            SOCKET,
        );
    });
    front_poly(
        art,
        face,
        &[(-0.009, 0.839), (0.009, 0.839), (0.0, 0.853)],
        SOCKET,
    );
    // Clenched teeth: the line of the mouth and the gaps between teeth.
    front_poly(
        art,
        -0.0865,
        &[
            (-0.034, 0.829),
            (0.034, 0.829),
            (0.036, 0.834),
            (-0.036, 0.834),
        ],
        SOCKET,
    );
    for x in [-0.022, -0.008, 0.008, 0.022] {
        let w = 0.0022;
        front_poly(
            art,
            face,
            &[
                (x - w, 0.836),
                (x + w, 0.836),
                (x + w, 0.846),
                (x - w, 0.846),
            ],
            SOCKET,
        );
        front_poly(
            art,
            -0.0865,
            &[(x - w, 0.82), (x + w, 0.82), (x + w, 0.829), (x - w, 0.829)],
            SOCKET,
        );
    }
}

/// A hand at `wrist`, continuing the forearm from `elbow`: a palm and three
/// splayed fingers that curl down. `size` is the palm length, finger length
/// and finger radius.
pub(super) fn claw_hand(
    art: &mut Art,
    elbow: Vec3,
    wrist: Vec3,
    size: (f32, f32, f32),
    palm: Mat,
    nail: Mat,
) {
    let (length, finger, r) = size;
    let dir = (wrist - elbow).normalize();
    let end = wrist + dir * length;
    let half = length * 0.5;
    art.beam(
        wrist,
        end,
        Vec2::new(half * 0.9, r * 1.2),
        Vec2::new(half * 1.2, r),
        palm,
    );
    let frame = along(wrist, end, 1.0, 1.0);
    let side = frame.transform_vector3(Vec3::X).normalize();
    let curl = frame.transform_vector3(Vec3::Z).normalize();
    for s in [-1.0, 0.0, 1.0] {
        let base = end + side * (s * half * 0.8);
        let tip = base + (dir + side * (s * 0.35) + curl * 0.55).normalize() * finger;
        art.cone(base, tip, r, 3, nail);
    }
}

/// What an elite skeleton wears over its bones: a rusted crested helm, one
/// heavy pauldron, and rank cloth in dull blood red (a sash and a tabard).
pub(super) fn skeleton_elite_gear(art: &mut Art) {
    art.part(part::HEAD, |art| skeleton_helm(art));
    // One pauldron on the left shoulder, spiked.
    art.ball(
        Vec3::new(-0.155, 0.79, 0.005),
        Vec3::new(0.068, 0.042, 0.072),
        6,
        3,
        RUSTED,
    );
    art.cone(
        Vec3::new(-0.17, 0.82, 0.005),
        Vec3::new(-0.2, 0.89, 0.01),
        0.016,
        4,
        RUSTED,
    );
    // A sash from the right shoulder across the ribs to the left hip, and
    // a tabard over the loincloth.
    art.beam(
        Vec3::new(0.11, 0.775, -0.08),
        Vec3::new(-0.075, 0.48, -0.095),
        Vec2::new(0.024, 0.005),
        Vec2::new(0.022, 0.005),
        BLOOD_CLOTH,
    );
    art.beam(
        Vec3::new(0.0, 0.485, -0.066),
        Vec3::new(0.0, 0.3, -0.095),
        Vec2::new(0.06, 0.006),
        Vec2::new(0.046, 0.005),
        BLOOD_CLOTH,
    );
}

/// The elite skeleton's rusted, crested helm.
pub(super) fn skeleton_helm(art: &mut Art) {
    art.scaled(SKULL_PIVOT, SKULL_SCALE, |art| {
        // The helm sits on the cranium down to the brow, as modelled.
        let dome = Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 1.12),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, -0.016),
        );
        art.lathe(
            dome,
            &[(0.884, 0.078), (0.91, 0.074), (0.94, 0.052), (0.962, 0.0)],
            8,
            PI / 8.0,
            RUSTED,
        );
        art.revolve(
            dome,
            &[(0.878, 0.083), (0.892, 0.083)],
            8,
            PI / 8.0,
            true,
            RUSTED,
        );
        // A nasal guard down over the nose, and a crest front to back.
        art.beam(
            Vec3::new(0.0, 0.89, -0.099),
            Vec3::new(0.0, 0.846, -0.098),
            Vec2::new(0.008, 0.004),
            Vec2::new(0.006, 0.004),
            RUSTED,
        );
        art.taper(
            Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.014)),
            0.935,
            Vec2::new(0.008, 0.07),
            0.99,
            Vec2::new(0.0, 0.04),
            RUSTED,
        );
    });
}
