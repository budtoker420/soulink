//! The Swashbuckler's flintlock ([`crate::flintlock`]): a short sea pistol,
//! only ever seen in the hand that fires it.

use super::*;

/// Where the muzzle is in a [`Model::Flintlock`]'s own space.
pub const FLINTLOCK_MUZZLE: Vec3 = Vec3::new(0.0, 0.05, -0.23);

/// A flintlock pistol: a walnut stock running down into a curved grip with
/// a brass cap on its butt, a browned eight-sided barrel with a brass band
/// at the muzzle, and on its right side the lock, its cock fallen on the
/// raised frizzen, as it is the moment it has fired. The grip is on the
/// origin and it shoots along -Z. About 0.3 long.
pub(super) fn flintlock(art: &mut Art) {
    let wood = Mat::new(layer::WOOD, 0.62, 0.5, 0.42);
    let steel = Mat::new(layer::STEEL, 0.46, 0.44, 0.44);
    let brass = Mat::new(layer::STEEL, 0.7, 0.53, 0.28);
    let bore = Mat::new(layer::PLAIN, 0.02, 0.02, 0.02);
    let muzzle = FLINTLOCK_MUZZLE;
    let breech = Vec3::new(0.0, muzzle.y, 0.02);

    // The stock under the barrel, and the grip bending down behind it.
    art.with_grain(Vec3::Z, |a| {
        a.beam(
            Vec3::new(0.0, 0.036, -0.17),
            Vec3::new(0.0, 0.034, 0.025),
            Vec2::new(0.0095, 0.01),
            Vec2::new(0.0135, 0.016),
            wood,
        );
        let path = [
            (Vec3::new(0.0, 0.036, 0.015), 0.0135, 0.018),
            (Vec3::new(0.0, 0.012, 0.04), 0.0135, 0.0175),
            (Vec3::new(0.0, -0.025, 0.056), 0.0125, 0.0155),
            (Vec3::new(0.0, -0.06, 0.064), 0.0145, 0.018),
        ];
        a.smooth(60.0, |a| a.sweep(&path, 6, PI / 6.0, Vec3::X, true, wood));
    });
    // The brass cap on the butt.
    art.smooth(60.0, |a| {
        a.ball(
            Vec3::new(0.0, -0.066, 0.065),
            Vec3::new(0.018, 0.014, 0.02),
            8,
            4,
            brass,
        );
    });
    // The barrel, thicker at the breech, the band at its mouth and the bore.
    art.limb(breech, muzzle, 0.0135, 0.0105, 8, steel);
    art.limb(
        muzzle + Vec3::Z * 0.016,
        muzzle + Vec3::NEG_Z * 0.002,
        0.013,
        0.0135,
        8,
        brass,
    );
    art.limb(
        muzzle + Vec3::NEG_Z * 0.001,
        muzzle + Vec3::NEG_Z * 0.0028,
        0.0075,
        0.0075,
        8,
        bore,
    );
    // The ramrod along under the stock.
    art.limb(
        Vec3::new(0.0, 0.0235, -0.2),
        Vec3::new(0.0, 0.0235, -0.03),
        0.0032,
        0.0032,
        5,
        wood,
    );
    // The lock: its plate, the pan, the cock leaning over it with the flint
    // in its jaws, and the frizzen thrown forward.
    let side = 0.0155;
    art.cuboid(
        Vec3::new(side, 0.038, -0.002),
        Vec3::new(0.003, 0.011, 0.032),
        steel,
    );
    art.cuboid(
        Vec3::new(side + 0.004, 0.05, -0.018),
        Vec3::new(0.004, 0.003, 0.008),
        brass,
    );
    art.beam(
        Vec3::new(side + 0.004, 0.036, 0.014),
        Vec3::new(side + 0.004, 0.071, -0.004),
        Vec2::new(0.003, 0.006),
        Vec2::new(0.003, 0.0045),
        steel,
    );
    art.cuboid(
        Vec3::new(side + 0.004, 0.071, -0.01),
        Vec3::new(0.0035, 0.004, 0.007),
        steel,
    );
    art.beam(
        Vec3::new(side + 0.004, 0.052, -0.027),
        Vec3::new(side + 0.004, 0.075, -0.04),
        Vec2::new(0.0045, 0.002),
        Vec2::new(0.0045, 0.002),
        steel,
    );
    // The trigger in its guard.
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, 0.009, 0.0))
            * Affine3A::from_rotation_z(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::new(0.014, 0.024), 0.0022, 10, 3, brass),
    );
    art.beam(
        Vec3::new(0.0, 0.022, 0.002),
        Vec3::new(0.0, 0.002, -0.004),
        Vec2::splat(0.0022),
        Vec2::splat(0.0016),
        steel,
    );
}
