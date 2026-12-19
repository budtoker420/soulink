//! The ghoul, and what marks its elites.

use super::*;

/// A hunched ghoul loping forward, jaw agape, both claws reaching.
pub(super) fn ghoul(art: &mut Art) {
    // Pale grey-green dead skin, darker and stained in the creases; its
    // one accent is the blood on its claws and in its mouth.
    let skin = Mat::new(layer::FLESH, 0.62, 0.68, 0.56);
    let dark_skin = Mat::new(layer::FLESH, 0.38, 0.42, 0.33);
    let gore = Mat::new(layer::FLESH, 0.4, 0.12, 0.085);
    let claw = Mat::new(layer::BONE, 0.6, 0.52, 0.4);
    let tooth = Mat::new(layer::BONE, 0.85, 0.78, 0.6);
    let maw = Mat::new(layer::PLAIN, 0.12, 0.014, 0.012);
    // Dull yellow eyes that catch the torch, not lamps.
    let eye = Mat::new(layer::PLAIN, 0.75, 0.64, 0.28);
    let rag = Mat::new(layer::CLOTH, 0.2, 0.16, 0.1);

    // Torso: pitched steeply forward from the hips to the shoulders.
    let pelvis = Vec3::new(0.0, 0.40, 0.10);
    let shoulders = Vec3::new(0.0, 0.65, -0.11);
    art.lathe(
        along(pelvis, shoulders, 1.2, 0.95),
        &[
            (0.0, 0.072),
            (0.35, 0.078),
            (0.7, 0.112),
            (0.92, 0.106),
            (1.0, 0.06),
        ],
        6,
        PI / 6.0,
        skin,
    );
    // The hunch, with knobs of spine standing out along it.
    art.ball(
        Vec3::new(0.0, 0.655, -0.005),
        Vec3::new(0.116, 0.095, 0.108),
        6,
        4,
        skin,
    );
    for (at, dir) in GHOUL_SPINE {
        art.cone(at, at + dir.normalize() * 0.042, 0.019, 3, claw);
    }
    // A rag hanging from the hips.
    art.beam(
        Vec3::new(0.0, 0.42, 0.0),
        Vec3::new(0.0, 0.29, -0.025),
        Vec2::new(0.05, 0.012),
        Vec2::new(0.04, 0.008),
        rag,
    );

    // Neck and head, thrust forward and low, a size up so the face reads.
    art.part(part::HEAD, |art| {
        art.scaled(GHOUL_NECK, 1.12, |art| {
            ghoul_head(art, skin, dark_skin, tooth, maw, eye)
        });
    });

    // Long arms, both reaching; the right higher and further.
    for (side, [shoulder, elbow, wrist]) in GHOUL.arms.into_iter().enumerate() {
        art.part(part::arm(side), |art| {
            art.limb(shoulder, elbow, 0.042, 0.032, 5, skin);
        });
        art.part(part::forearm(side), |art| {
            art.limb(elbow, wrist, 0.034, 0.025, 5, skin);
            claw_hand(art, elbow, wrist, (0.058, 0.095, 0.011), gore, claw);
        });
    }

    // Crouched legs: left forward, right behind on its toes.
    let feet = [
        (Vec3::new(0.12, 0.07, 0.2), Vec3::new(0.12, 0.014, 0.09)),
        (
            Vec3::new(-0.11, 0.028, 0.05),
            Vec3::new(-0.12, 0.014, -0.08),
        ),
    ];
    let legs = GHOUL.legs.expect("the ghoul has legs");
    for (side, ([hip, knee, ankle], (heel, toe))) in legs.into_iter().zip(feet).enumerate() {
        art.part(part::thigh(side), |art| {
            art.limb(hip, knee, 0.05, 0.036, 5, skin);
        });
        art.part(part::shin(side), |art| {
            art.limb(knee, ankle, 0.036, 0.025, 5, skin);
            art.beam(
                heel,
                toe,
                Vec2::new(0.028, 0.028),
                Vec2::new(0.04, 0.013),
                dark_skin,
            );
        });
    }
}

/// The ghoul's joints, as modelled: hunched and loping, both claws out.
pub(super) const GHOUL: Joints = Joints {
    neck: GHOUL_NECK,
    waist: Vec3::new(0.0, 0.40, 0.10),
    arms: [
        [
            Vec3::new(0.11, 0.63, -0.11),
            Vec3::new(0.175, 0.52, -0.22),
            Vec3::new(0.15, 0.46, -0.42),
        ],
        [
            Vec3::new(-0.11, 0.63, -0.11),
            Vec3::new(-0.18, 0.46, -0.17),
            Vec3::new(-0.155, 0.33, -0.33),
        ],
    ],
    legs: Some([
        [
            Vec3::new(0.075, 0.39, 0.1),
            Vec3::new(0.12, 0.23, 0.04),
            Vec3::new(0.12, 0.08, 0.18),
        ],
        [
            Vec3::new(-0.075, 0.39, 0.1),
            Vec3::new(-0.12, 0.24, -0.04),
            Vec3::new(-0.11, 0.06, 0.03),
        ],
    ]),
};

/// Knobs of spine along the ghoul's hunch: where each stands and which way
/// it points.
pub(super) const GHOUL_SPINE: [(Vec3, Vec3); 5] = [
    (Vec3::new(0.0, 0.742, -0.035), Vec3::new(0.0, 1.0, -0.2)),
    (Vec3::new(0.0, 0.736, 0.035), Vec3::new(0.0, 1.0, 0.4)),
    (Vec3::new(0.0, 0.7, 0.09), Vec3::new(0.0, 0.7, 0.8)),
    (Vec3::new(0.0, 0.628, 0.138), Vec3::new(0.0, 0.5, 1.0)),
    (Vec3::new(0.0, 0.545, 0.155), Vec3::new(0.0, 0.4, 1.0)),
];
/// Where the ghoul's neck leaves its shoulders: the head is scaled up
/// about this point.
pub(super) const GHOUL_NECK: Vec3 = Vec3::new(0.0, 0.62, -0.12);

/// The ghoul's neck and head at their modelled size: skull, snout, brow,
/// gaping jaw and maw, fangs, eyes and ears.
pub(super) fn ghoul_head(art: &mut Art, skin: Mat, dark_skin: Mat, tooth: Mat, maw: Mat, eye: Mat) {
    art.limb(
        Vec3::new(0.0, 0.65, -0.09),
        Vec3::new(0.0, 0.595, -0.21),
        0.042,
        0.034,
        5,
        dark_skin,
    );
    art.ball(
        Vec3::new(0.0, 0.6, -0.235),
        Vec3::new(0.06, 0.055, 0.068),
        6,
        4,
        skin,
    );
    // Snout and a heavy brow.
    art.beam(
        Vec3::new(0.0, 0.59, -0.24),
        Vec3::new(0.0, 0.58, -0.335),
        Vec2::new(0.05, 0.024),
        Vec2::new(0.032, 0.016),
        skin,
    );
    art.beam(
        Vec3::new(0.0, 0.623, -0.27),
        Vec3::new(0.0, 0.613, -0.31),
        Vec2::new(0.058, 0.01),
        Vec2::new(0.05, 0.008),
        dark_skin,
    );
    // The lower jaw hangs wide open.
    let hinge = Vec3::new(0.0, 0.563, -0.235);
    let jaw_tip = hinge + Vec3::new(0.0, -0.62, -0.78).normalize() * 0.095;
    art.beam(
        hinge,
        jaw_tip,
        Vec2::new(0.042, 0.012),
        Vec2::new(0.026, 0.009),
        skin,
    );
    // The maw between the jaws.
    let throat = std::array::from_fn(|i| {
        let x = sign(i, 0);
        match (i & 2 != 0, i & 4 != 0) {
            // Front bottom, front top, back bottom, back top.
            (false, false) => Vec3::new(x * 0.022, 0.515, -0.293),
            (true, false) => Vec3::new(x * 0.028, 0.565, -0.322),
            (false, true) => Vec3::new(x * 0.034, 0.551, -0.24),
            (true, true) => Vec3::new(x * 0.038, 0.57, -0.25),
        }
    });
    art.hexa(throat, maw);
    // Fangs, top and bottom.
    for x in [-0.022, -0.008, 0.008, 0.022] {
        let base = Vec3::new(x, 0.567, -0.317 + 0.4 * f32::abs(x));
        art.cone(base, base + Vec3::new(0.0, -0.03, 0.002), 0.0065, 3, tooth);
    }
    for x in [-0.017, 0.017] {
        let base = Vec3::new(x, 0.519, -0.288);
        art.cone(base, base + Vec3::new(0.0, 0.026, -0.004), 0.0065, 3, tooth);
    }
    // Small, mean, yellow eyes under the brow, and ears swept back.
    art.mirrored(|a| {
        a.cuboid(
            Vec3::new(0.026, 0.603, -0.296),
            Vec3::new(0.01, 0.007, 0.008),
            eye,
        );
        a.cone(
            Vec3::new(0.05, 0.61, -0.225),
            Vec3::new(0.105, 0.65, -0.175),
            0.018,
            3,
            dark_skin,
        );
    });
}

/// What marks an elite ghoul: horns swept back from the brow, taller spines
/// along its hunch, and a rusted, spiked iron collar.
pub(super) fn ghoul_elite_gear(art: &mut Art) {
    let horn = Mat::new(layer::BONE, 0.5, 0.44, 0.34);
    for (at, dir) in GHOUL_SPINE.into_iter().take(4) {
        art.cone(at, at + dir.normalize() * 0.075, 0.024, 4, horn);
    }
    // The horns and the collar go where the head goes.
    art.part(part::HEAD, |art| ghoul_headgear(art, horn));
}

/// The elite ghoul's horns and collar.
pub(super) fn ghoul_headgear(art: &mut Art, horn: Mat) {
    art.scaled(GHOUL_NECK, 1.12, |art| {
        art.mirrored(|a| {
            let path = [
                (Vec3::new(0.036, 0.632, -0.262), 0.019),
                (Vec3::new(0.068, 0.675, -0.235), 0.015),
                (Vec3::new(0.09, 0.705, -0.18), 0.01),
                (Vec3::new(0.085, 0.712, -0.115), 0.0),
            ];
            for w in path.windows(2) {
                let ((p, rp), (q, rq)) = (w[0], w[1]);
                a.tube(p, q, rp, rq, 5, horn);
            }
        });
    });
    // The collar round the neck, with three spikes standing out of it.
    let (a, b) = (Vec3::new(0.0, 0.65, -0.09), Vec3::new(0.0, 0.595, -0.21));
    let (c0, c1) = (a.lerp(b, 0.2), a.lerp(b, 0.45));
    art.revolve(
        along(c0, c1, 1.0, 1.0),
        &[(0.0, 0.054), (1.0, 0.05)],
        6,
        PI / 6.0,
        false,
        RUSTED,
    );
    let frame = along(c0, c1, 1.0, 1.0);
    let (sx, sz) = (
        frame.transform_vector3(Vec3::X).normalize(),
        frame.transform_vector3(Vec3::Z).normalize(),
    );
    let mid = c0.lerp(c1, 0.5);
    for a in [-1.3, 0.0, 1.3] {
        // Round the top and sides of the neck, where they show.
        let out = sx * f32::sin(a) + sz * f32::cos(a);
        let base = mid + out * 0.048;
        art.cone(base, base + out * 0.04, 0.012, 3, RUSTED);
    }
}
