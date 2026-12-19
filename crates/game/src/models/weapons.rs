//! Weapons as held in first person, and the things they shoot.

use super::*;

/// A straight arming sword standing on its grip: grip centred on the
/// origin, blade up +Y, edges along Z and flats facing ±X. About 0.59 long.
/// `fine` adds the detail worth having when it fills the player's view.
pub(super) fn sword(art: &mut Art, steel: Mat, guard: Mat, grip: Mat, fine: bool) {
    // Blade: a flat hexagon in section (flats facing ±X, bevels to the
    // edges), tapering to the point.
    const HALF_THICK: f32 = 0.009;
    const HALF_WIDTH: f32 = 0.034;
    let blade = [(0.072, 0.8), (0.1, 1.0), (0.42, 0.78), (0.5, 0.0)];
    let section = Vec3::new(HALF_THICK / (PI / 3.0).sin(), 1.0, HALF_WIDTH);
    art.lathe(Affine3A::from_scale(section), &blade, 6, 0.0, steel);
    // A darker fuller down each flat.
    let fuller = Mat::new(
        steel.layer,
        steel.tint.x * 0.5,
        steel.tint.y * 0.5,
        steel.tint.z * 0.55,
    );
    let radius = |y: f32| 1.0 + (0.78 - 1.0) * (y - 0.1) / (0.42 - 0.1);
    let (y0, y1) = (0.11, 0.34);
    let (x0, x1) = (
        HALF_THICK * radius(y0) + 4e-4,
        HALF_THICK * radius(y1) + 4e-4,
    );
    let (z0, z1) = (0.006, 0.004);
    art.mirrored(|a| {
        a.quad(
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y0, -z0),
                Vec3::new(x1, y1, -z1),
                Vec3::new(x1, y1, z1),
            ],
            fuller,
        );
    });
    if !fine {
        // A plain bar of a guard, a round grip and a block of a pommel.
        art.beam(
            Vec3::new(0.0, 0.062, -0.08),
            Vec3::new(0.0, 0.062, 0.08),
            Vec2::new(0.013, 0.01),
            Vec2::new(0.013, 0.01),
            guard,
        );
        art.tube(
            Vec3::new(0.0, -0.06, 0.0),
            Vec3::new(0.0, 0.06, 0.0),
            0.015,
            0.015,
            6,
            grip,
        );
        art.cuboid(Vec3::new(0.0, -0.068, 0.0), Vec3::splat(0.02), guard);
        return;
    }
    // Crossguard, flaring slightly to the tips.
    art.mirrored(|a| {
        a.beam(
            Vec3::new(0.0, 0.062, 0.0),
            Vec3::new(0.0, 0.07, 0.082),
            Vec2::new(0.016, 0.014),
            Vec2::new(0.015, 0.011),
            guard,
        );
    });
    art.cuboid(
        Vec3::new(0.0, 0.062, 0.0),
        Vec3::new(0.019, 0.016, 0.024),
        guard,
    );
    // Grip, wrapped, swelling a little in the middle.
    art.lathe(
        Affine3A::IDENTITY,
        &[
            (-0.052, 0.015),
            (-0.025, 0.0175),
            (0.025, 0.0175),
            (0.05, 0.015),
        ],
        6,
        PI / 6.0,
        grip,
    );
    // Pommel.
    art.ball(
        Vec3::new(0.0, -0.07, 0.0),
        Vec3::new(0.024, 0.023, 0.026),
        6,
        4,
        guard,
    );
}

// ---------------------------------------------------------------------------
// The other weapons, all held like the sword: grip (the lower hand, for
// two-handed ones) on the origin, business end up +Y, striking edge towards
// -Z. And the things they shoot, flying along -Z, centred on the origin.

// Held things are lit by the torch from close by, so their tints lean a
// little cool, enough to keep wood and metal from going orange.

/// Ash hafts, warm and well handled.
pub(super) const HAFT: Mat = Mat::new(layer::WOOD, 0.75, 0.8, 0.95);
/// Forged heads: dark iron.
pub(super) const HEAD: Mat = Mat::new(layer::IRON, 0.62, 0.64, 0.72);
/// A honed edge: grey steel along the iron, like the sword's blade.
pub(super) const EDGE: Mat = Mat::new(layer::STEEL, 0.8, 0.83, 0.92);
/// Tarnished brass fittings.
pub(super) const GOLD: Mat = Mat::new(layer::STEEL, 0.68, 0.55, 0.32);
/// Arcane crystal, frost blue: its blue runs high enough to stay blue in
/// shadow, as if it glowed, while red and green stay low enough that the
/// torch turns it pale frost rather than white.
pub(super) const CRYSTAL: Mat = Mat::new(layer::PLAIN, 0.3, 0.9, 5.0);

/// A leather wrap from `y0` to `y1` around a haft lathed with `xf`.
pub(super) fn grip_wrap(art: &mut Art, xf: Affine3A, y0: f32, y1: f32, r: f32) {
    art.lathe(xf, &[(y0, r), (y1, r)], 6, 0.0, SWORD_GRIP);
}

/// A bearded hatchet: an oval ash haft swelling at the butt, a wrapped
/// grip, and an iron head with a hooked beard and a honed steel edge. About
/// 0.55 long.
pub(super) fn axe(art: &mut Art) {
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.3));
    art.with_grain(Vec3::Y, |a| {
        a.lathe(
            oval,
            &[
                (-0.105, 0.015),
                (-0.096, 0.0205),
                (-0.078, 0.0172),
                (0.3, 0.0155),
                (0.448, 0.014),
            ],
            6,
            0.0,
            HAFT,
        );
    });
    grip_wrap(art, oval, -0.068, 0.062, 0.0185);

    // The eye round the haft, and a short flat poll behind it.
    art.block(
        Vec3::new(-0.018, 0.335, -0.025),
        Vec3::new(0.018, 0.44, 0.023),
        HEAD,
    );
    art.cuboid(
        Vec3::new(0.0, 0.3875, 0.03),
        Vec3::new(0.015, 0.034, 0.007),
        HEAD,
    );
    // The blade: the edge, the line where the bevel starts, and the cheek
    // at the eye, from the toe down round the beard.
    art.plate(
        Affine3A::IDENTITY,
        &[
            [
                (-0.128, 0.452, 0.0),
                (-0.108, 0.447, 0.0042),
                (-0.022, 0.432, 0.0105),
            ],
            [
                (-0.143, 0.415, 0.0),
                (-0.121, 0.413, 0.0042),
                (-0.022, 0.405, 0.011),
            ],
            [
                (-0.149, 0.375, 0.0),
                (-0.127, 0.375, 0.0042),
                (-0.022, 0.37, 0.011),
            ],
            [
                (-0.146, 0.335, 0.0),
                (-0.124, 0.338, 0.0042),
                (-0.022, 0.342, 0.0105),
            ],
            [
                (-0.132, 0.297, 0.0),
                (-0.111, 0.302, 0.0042),
                (-0.058, 0.315, 0.0085),
            ],
            [
                (-0.108, 0.262, 0.0),
                (-0.094, 0.268, 0.0036),
                (-0.08, 0.278, 0.006),
            ],
        ],
        &[EDGE, HEAD],
        true,
    );
}

/// A flanged mace: a wrapped grip with an iron pommel, a short ash haft
/// and an iron collar under a head of six pointed flanges round a spiked
/// core. About 0.58 long.
pub(super) fn mace(art: &mut Art) {
    art.ball(
        Vec3::new(0.0, -0.08, 0.0),
        Vec3::new(0.022, 0.019, 0.022),
        6,
        3,
        HEAD,
    );
    art.lathe(
        Affine3A::IDENTITY,
        &[(-0.068, 0.015), (0.0, 0.0165), (0.062, 0.015)],
        6,
        PI / 6.0,
        SWORD_GRIP,
    );
    art.with_grain(Vec3::Y, |a| {
        a.revolve(
            Affine3A::IDENTITY,
            &[(0.06, 0.0145), (0.25, 0.0138)],
            6,
            PI / 6.0,
            false,
            HAFT,
        );
    });
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.242, 0.0165), (0.272, 0.0185)],
        6,
        PI / 6.0,
        HEAD,
    );
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.268, 0.019), (0.42, 0.019), (0.458, 0.0)],
        6,
        0.0,
        HEAD,
    );
    // Flanges on the core's corners, their inner edges buried in it: each
    // a hooked point over a notch and a rounded lower lobe.
    for k in 0..6 {
        art.plate(
            Affine3A::from_rotation_y(TAU * k as f32 / 6.0),
            &[
                [(-0.02, 0.445, 0.0025), (-0.011, 0.43, 0.0075)],
                [(-0.066, 0.41, 0.004), (-0.011, 0.405, 0.01)],
                [(-0.047, 0.385, 0.004), (-0.011, 0.385, 0.01)],
                [(-0.056, 0.335, 0.004), (-0.011, 0.335, 0.01)],
                [(-0.02, 0.282, 0.0025), (-0.011, 0.282, 0.0075)],
            ],
            &[HEAD],
            false,
        );
    }
}

/// A double-bitted greataxe: a long ash haft with an iron butt, a wrapped
/// grip for the lower hand, and two great crescent bits on iron langets
/// under a spike. About 0.9 long.
pub(super) fn greataxe(art: &mut Art) {
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.25));
    art.lathe(
        oval,
        &[(-0.218, 0.014), (-0.21, 0.02), (-0.17, 0.019)],
        6,
        0.0,
        HEAD,
    );
    art.with_grain(Vec3::Y, |a| {
        a.revolve(oval, &[(-0.18, 0.018), (0.58, 0.0165)], 6, 0.0, false, HAFT);
    });
    grip_wrap(art, oval, -0.075, 0.075, 0.0195);

    // The eye, the langets strapping it to the haft, and the spike on top.
    art.cuboid(
        Vec3::new(0.0, 0.5125, 0.0),
        Vec3::new(0.025, 0.0725, 0.032),
        HEAD,
    );
    art.mirrored(|a| {
        a.block(
            Vec3::new(0.0145, 0.36, -0.007),
            Vec3::new(0.0195, 0.445, 0.007),
            HEAD,
        );
    });
    art.cone(
        Vec3::new(0.0, 0.585, 0.0),
        Vec3::new(0.0, 0.69, 0.0),
        0.02,
        4,
        HEAD,
    );
    // Two crescent bits, front and back: edge, bevel line, and the back of
    // the crescent narrowing to the eye.
    for turn in [0.0, PI] {
        art.plate(
            Affine3A::from_rotation_y(turn),
            &[
                [
                    (-0.168, 0.668, 0.0),
                    (-0.152, 0.655, 0.0035),
                    (-0.138, 0.645, 0.006),
                ],
                [
                    (-0.19, 0.6, 0.0),
                    (-0.166, 0.598, 0.006),
                    (-0.075, 0.592, 0.013),
                ],
                [
                    (-0.2, 0.54, 0.0),
                    (-0.175, 0.54, 0.006),
                    (-0.03, 0.56, 0.015),
                ],
                [
                    (-0.2, 0.48, 0.0),
                    (-0.175, 0.48, 0.006),
                    (-0.03, 0.462, 0.015),
                ],
                [
                    (-0.19, 0.42, 0.0),
                    (-0.166, 0.422, 0.006),
                    (-0.075, 0.428, 0.013),
                ],
                [
                    (-0.168, 0.352, 0.0),
                    (-0.152, 0.365, 0.0035),
                    (-0.138, 0.375, 0.006),
                ],
            ],
            &[EDGE, HEAD],
            true,
        );
    }
}

/// A strung longbow in the YZ plane: the grip on the origin, the limbs
/// sweeping back towards +Z to horn nocks at y = +-0.4, and the string
/// straight between them behind the grip.
pub(super) fn bow(art: &mut Art) {
    let yew = Mat::new(layer::WOOD, 0.82, 0.8, 0.86);
    let horn = Mat::new(layer::BONE, 0.42, 0.4, 0.42);
    let string = Mat::new(layer::PLAIN, 0.5, 0.45, 0.36);

    // How far each point of the stave is drawn back, and its half width
    // and depth: stout at the grip, slender at the tips.
    let bend = |y: f32| 0.09 * (y / 0.4).powi(2);
    let size = |y: f32| {
        let t = ((y.abs() - 0.05) / 0.345).clamp(0.0, 1.0);
        (0.013 - 0.0065 * t, 0.012 - 0.006 * t)
    };
    let path: Vec<(Vec3, f32, f32)> = [
        -0.395, -0.33, -0.26, -0.19, -0.12, -0.05, 0.05, 0.12, 0.19, 0.26, 0.33, 0.395,
    ]
    .into_iter()
    .map(|y| {
        let (rx, rz) = size(y);
        (Vec3::new(0.0, y, bend(y)), rx, rz)
    })
    .collect();
    art.with_grain(Vec3::Y, |a| a.sweep(&path, 6, PI / 6.0, Vec3::Z, true, yew));

    // The grip, bound in leather and bulging forward.
    art.lathe(
        Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 1.2),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, -0.002),
        ),
        &[
            (-0.058, 0.0145),
            (-0.045, 0.016),
            (0.045, 0.016),
            (0.058, 0.0145),
        ],
        6,
        PI / 6.0,
        SWORD_GRIP,
    );

    // Horn nocks capping the tips, and the string between them.
    for s in [-1.0, 1.0] {
        let at = |y: f32| Vec3::new(0.0, s * y, bend(y));
        let dir = (at(0.4) - at(0.37)).normalize();
        art.cone(at(0.372), at(0.372) + dir * 0.036, 0.0068, 6, horn);
    }
    let z = bend(0.38) + 0.0045;
    art.beam(
        Vec3::new(0.0, -0.382, z),
        Vec3::new(0.0, 0.382, z),
        Vec2::splat(0.0016),
        Vec2::splat(0.0016),
        string,
    );
}

/// A mage's staff: a gnarled, knotted shaft with an iron butt and a
/// wrapped grip for the lower hand, splitting at the top into four roots
/// that clutch a glowing crystal. About 1.05 long.
pub(super) fn staff(art: &mut Art) {
    let wood = Mat::new(layer::WOOD, 0.5, 0.48, 0.52);
    let root = Mat::new(layer::WOOD, 0.44, 0.42, 0.45);

    // (x, y, z, half width, half depth): straight through the grip, then
    // wandering and knotted.
    let path: Vec<(Vec3, f32, f32)> = [
        (0.0, -0.235, 0.0, 0.0165, 0.0165),
        (0.0, -0.13, 0.0, 0.018, 0.0175),
        (0.0, 0.1, 0.0, 0.018, 0.0175),
        (0.005, 0.17, -0.004, 0.025, 0.022),
        (0.004, 0.22, -0.002, 0.0175, 0.017),
        (-0.007, 0.33, 0.006, 0.017, 0.018),
        (-0.008, 0.41, 0.002, 0.023, 0.021),
        (-0.004, 0.46, -0.003, 0.0165, 0.017),
        (0.003, 0.55, -0.005, 0.017, 0.0165),
        (0.0, 0.6, 0.0, 0.019, 0.02),
        (0.0, 0.645, 0.0, 0.029, 0.029),
    ]
    .into_iter()
    .map(|(x, y, z, rx, rz)| (Vec3::new(x, y, z), rx * 1.1, rz * 1.1))
    .collect();
    art.with_grain(Vec3::Y, |a| a.sweep(&path, 5, 0.0, Vec3::Z, true, wood));
    art.lathe(
        Affine3A::IDENTITY,
        &[(-0.25, 0.016), (-0.2, 0.0228)],
        6,
        PI / 6.0,
        HEAD,
    );
    grip_wrap(art, Affine3A::IDENTITY, -0.07, 0.07, 0.0225);

    // Four roots on the diagonals, curling over the crystal.
    for k in 0..4 {
        let a = PI / 4.0 + k as f32 * PI / 2.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let curl = Vec3::new(a.cos(), 0.0, a.sin());
        let p = |r: f32, y: f32, c: f32| out * r + Vec3::Y * y + curl * c;
        art.with_grain(Vec3::Y, |a| {
            a.sweep(
                &[
                    (p(0.014, 0.62, 0.0), 0.012, 0.012),
                    (p(0.038, 0.665, 0.0), 0.0098, 0.0098),
                    (p(0.05, 0.718, 0.005), 0.0078, 0.0078),
                    (p(0.038, 0.772, 0.011), 0.0055, 0.0055),
                    (p(0.014, 0.808, 0.016), 0.0, 0.0),
                ],
                3,
                0.0,
                Vec3::Z,
                true,
                root,
            );
        });
    }
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.652, 0.0), (0.712, 0.037), (0.75, 0.034), (0.855, 0.0)],
        6,
        PI / 6.0,
        CRYSTAL,
    );
}

/// A bone wand: a brass pommel, a leather grip, a tapering carved bone
/// rod and a brass cup holding a small glowing crystal. About 0.38 long.
pub(super) fn wand(art: &mut Art) {
    let bone = Mat::new(layer::BONE, 0.8, 0.74, 0.62);
    let id = Affine3A::IDENTITY;
    art.lathe(
        id,
        &[
            (-0.076, 0.0),
            (-0.07, 0.0085),
            (-0.058, 0.0095),
            (-0.052, 0.0072),
        ],
        6,
        PI / 6.0,
        GOLD,
    );
    art.lathe(
        id,
        &[(-0.054, 0.0078), (0.0, 0.0088), (0.056, 0.0078)],
        6,
        PI / 6.0,
        SWORD_GRIP,
    );
    art.lathe(id, &[(0.054, 0.0094), (0.066, 0.0094)], 6, PI / 6.0, GOLD);
    art.revolve(
        id,
        &[
            (0.064, 0.0068),
            (0.1, 0.006),
            (0.105, 0.0073),
            (0.11, 0.0058),
            (0.168, 0.0052),
            (0.173, 0.0065),
            (0.178, 0.005),
            (0.25, 0.0044),
        ],
        6,
        PI / 6.0,
        false,
        bone,
    );
    // The cup and three little claws round the crystal.
    art.lathe(id, &[(0.244, 0.0046), (0.257, 0.0075)], 6, PI / 6.0, GOLD);
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        art.cone(
            out * 0.0068 + Vec3::Y * 0.255,
            out * 0.0055 + Vec3::Y * 0.281,
            0.0022,
            3,
            GOLD,
        );
    }
    art.lathe(
        id,
        &[(0.252, 0.0), (0.276, 0.0105), (0.315, 0.0)],
        6,
        0.0,
        CRYSTAL,
    );
}

/// An arrow in flight along -Z: an iron broadhead on a socket, a birch
/// shaft, three fletches (the cock feather dyed red), thread bindings and
/// a horn nock. About 0.46 long.
pub(super) fn arrow(art: &mut Art) {
    let shaft = Mat::new(layer::WOOD, 0.9, 0.88, 0.86);
    let feather = Mat::new(layer::BONE, 0.72, 0.7, 0.66);
    let dyed = Mat::new(layer::CLOTH, 0.42, 0.07, 0.05);
    let thread = Mat::new(layer::CLOTH, 0.2, 0.14, 0.1);
    let horn = Mat::new(layer::BONE, 0.42, 0.4, 0.42);
    let r = 0.0042;

    art.with_grain(Vec3::Z, |a| {
        a.limb(
            Vec3::new(0.0, 0.0, 0.215),
            Vec3::new(0.0, 0.0, -0.172),
            r,
            r,
            5,
            shaft,
        );
    });
    art.limb(
        Vec3::new(0.0, 0.0, -0.15),
        Vec3::new(0.0, 0.0, -0.175),
        0.0056,
        0.0058,
        5,
        HEAD,
    );
    // A flat diamond-section broadhead: broad up and down, thin side to
    // side.
    art.lathe(
        along(
            Vec3::new(0.0, 0.0, -0.172),
            Vec3::new(0.0, 0.0, -0.235),
            0.45,
            1.0,
        ),
        &[(0.0, 0.005), (0.35, 0.0135), (1.0, 0.0)],
        4,
        0.0,
        HEAD,
    );
    // Fletches at 120 degrees, the dyed one standing straight up.
    for k in 0..3 {
        let a = PI / 2.0 + TAU * k as f32 / 3.0;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let p = |z: f32, h: f32| out * h + Vec3::Z * z;
        let m = if k == 0 { dyed } else { feather };
        art.sheet(
            &[p(0.118, r), p(0.202, r), p(0.2, 0.017), p(0.165, 0.0155)],
            m,
            m,
        );
    }
    for (z0, z1) in [(0.11, 0.12), (0.199, 0.208)] {
        art.tube(
            Vec3::new(0.0, 0.0, z1),
            Vec3::new(0.0, 0.0, z0),
            r + 0.0009,
            r + 0.0009,
            5,
            thread,
        );
    }
    art.cuboid(
        Vec3::new(0.0, 0.0, 0.2205),
        Vec3::new(0.0046, 0.0046, 0.0065),
        horn,
    );
}

/// A magic bolt in flight along -Z, drawn glowing (unlit): a cluster of two
/// crossed crystal shards trailing a tapering, fading tail and a few
/// sparks. About 0.16 across and 0.35 long. Its faces carry their own
/// shading, since no light will.
pub(super) fn bolt(art: &mut Art) {
    let first = art.mesh.vertices.len();
    // Frost blue, drawn glowing: pale at the heart, never white.
    let core = Mat::new(layer::PLAIN, 0.2, 0.34, 0.62);
    let spark = Mat::new(layer::PLAIN, 0.3, 0.45, 0.75);
    let z = |z: f32| Vec3::new(0.0, 0.0, z);

    art.lathe(
        along(z(-0.015), z(-0.175), 1.0, 1.0),
        &[(0.0, 0.0), (0.55, 0.055), (1.0, 0.0)],
        6,
        0.0,
        core,
    );
    art.lathe(
        along(
            Vec3::new(0.01, 0.008, -0.03),
            Vec3::new(-0.01, -0.008, -0.14),
            1.0,
            1.0,
        ),
        &[(0.0, 0.0), (0.5, 0.078), (1.0, 0.0)],
        6,
        PI / 6.0,
        core,
    );
    // The tail, dimming as it thins.
    for (z0, z1, r0, r1, k) in [
        (-0.04, 0.04, 0.04, 0.026, 0.8),
        (0.04, 0.11, 0.026, 0.013, 0.55),
        (0.11, 0.175, 0.013, 0.0, 0.3),
    ] {
        art.revolve(
            along(z(z0), z(z1), 1.0, 1.0),
            &[(0.0, r0), (1.0, r1)],
            5,
            PI / 5.0,
            false,
            Mat::new(layer::PLAIN, 0.16 * k, 0.3 * k, 0.55 * k),
        );
    }
    for (at, r) in [
        (Vec3::new(0.032, 0.022, 0.05), 0.011),
        (Vec3::new(-0.036, -0.01, 0.095), 0.009),
        (Vec3::new(0.014, -0.032, 0.14), 0.007),
    ] {
        art.ball(at, Vec3::splat(r), 4, 2, spark);
    }
    // Baked shading: lighter facing up and to the right, so the facets
    // read without a light.
    for v in &mut art.mesh.vertices[first..] {
        let n = Vec3::from(v.normal);
        let k = 0.85 + 0.3 * n.y + 0.12 * n.x;
        v.tint = (Vec3::from(v.tint) * k).to_array();
    }
}
