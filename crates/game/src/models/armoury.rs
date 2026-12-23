//! The spear, the warhammer and the crossbow.
//!
//! The spear and the warhammer are held as the greataxe is: the lower
//! hand's grip on the origin, the business end up +Y, the striking face
//! towards -Z. The crossbow is held as the bow is, in the other hand (see
//! [`crate::anim::Hold::Crossbow`]), and is built to lie as a crossbow
//! does there: its fore-grip on the origin, shooting along -Z with its prod
//! across X and the top of its stock up +Y.

use super::arsenal::daggers::collar;
use super::*;

// ---------------------------------------------------------------------------
// The spear.

/// The spear's leaf-shaped head: its tip, its widest and its foot.
const SPEAR_TIP: f32 = 0.88;
const SPEAR_FOOT: f32 = 0.745;

/// A war spear: an iron butt spike, a long ash haft bound for both hands,
/// a socket with two lugs under a leaf-shaped head ground to an edge either
/// side of a raised midrib. About 1.17 long.
pub(super) fn spear(art: &mut Art) {
    let iron = art.fitting(HEAD);
    let id = Affine3A::IDENTITY;
    art.smooth(60.0, |a| {
        a.lathe(
            id,
            &[
                (-0.29, 0.0),
                (-0.27, 0.0075),
                (-0.24, 0.0152),
                (-0.222, 0.0152),
            ],
            8,
            PI / 8.0,
            iron,
        );
    });
    turned(art, id, &[(-0.228, 0.0146), (0.69, 0.0132)], false, HAFT);
    grip_wrap(art, id, -0.07, 0.07, 0.0156);
    grip_wrap(art, id, 0.3, 0.38, 0.0148);
    // The socket, waisted, and a lug out to either side below the head.
    art.smooth(55.0, |a| {
        a.lathe(
            id,
            &[
                (0.66, 0.0142),
                (0.69, 0.0168),
                (0.725, 0.0145),
                (0.75, 0.0118),
            ],
            8,
            PI / 8.0,
            iron,
        );
    });
    art.mirrored(|a| {
        a.beam(
            Vec3::new(0.012, 0.676, 0.0),
            Vec3::new(0.042, 0.668, 0.0),
            Vec2::new(0.0065, 0.0055),
            Vec2::new(0.004, 0.0035),
            iron,
        );
    });
    // The head, from its tip to its foot: edge, midrib, edge.
    let widths = [
        (SPEAR_TIP, 0.0f32),
        (0.852, 0.0125),
        (0.815, 0.0235),
        (0.785, 0.0265),
        (0.762, 0.019),
        (SPEAR_FOOT, 0.0105),
    ];
    let rows: Vec<[(f32, f32, f32); 3]> = widths
        .iter()
        .map(|&(y, w)| {
            let rib = 0.0075 * (w / 0.0265).max(0.35);
            [(-w, y, 0.0), (0.0, y, rib), (w, y, 0.0)]
        })
        .collect();
    let ts: Vec<f32> = widths
        .iter()
        .map(|&(y, _)| (SPEAR_TIP - y) / (SPEAR_TIP - SPEAR_FOOT))
        .collect();
    painted_plate(
        art,
        id,
        &rows,
        [0.0, 0.5, 1.0],
        &ts,
        crate::textures::gear::BLADE,
        SWORD_STEEL.tint,
        true,
    );
    // A better spear has a band under its socket and a stone in it, over the
    // lugs; a legendary one is lettered up the haft above the hands.
    fine_band(art, 0.628, 0.645, 0.0158);
    stones(art, Vec3::new(0.0146, 0.7065, 0.0), 0.0058);
    letters(
        art,
        (Vec3::Y * 0.39, 0.0127),
        (Vec3::Y * 0.51, 0.0125),
        0.0098,
        6,
    );
}

// ---------------------------------------------------------------------------
// The warhammer.

/// A two-handed warhammer: an iron butt cap, a long ash haft with a bound
/// grip and iron langets, and a heavy square head, its flat striking face
/// to the front, a curved beak behind and a short spike on top. About 0.9
/// long.
pub(super) fn warhammer(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.2));
    art.smooth(60.0, |a| {
        a.lathe(
            oval,
            &[
                (-0.212, 0.0),
                (-0.21, 0.013),
                (-0.202, 0.0195),
                (-0.165, 0.0182),
            ],
            8,
            PI / 8.0,
            metal,
        );
    });
    turned(art, oval, &[(-0.175, 0.0178), (0.56, 0.0162)], false, HAFT);
    grip_wrap(art, oval, -0.075, 0.075, 0.0192);
    art.mirrored(|a| {
        a.block(
            Vec3::new(0.0145, 0.4, -0.007),
            Vec3::new(0.0195, 0.53, 0.007),
            metal,
        );
    });
    // The head's block, the striking face proud of it in front, ground
    // bright round its edge, the beak behind and the spike on top.
    let centre = Vec3::new(0.0, 0.572, -0.018);
    art.cuboid(centre, Vec3::new(0.034, 0.048, 0.056), HEAD);
    art.taper(
        along(
            centre + Vec3::new(0.0, 0.0, -0.055),
            centre + Vec3::new(0.0, 0.0, -0.08),
            1.0,
            1.0,
        ),
        0.0,
        Vec2::new(0.041, 0.054),
        1.0,
        Vec2::new(0.036, 0.048),
        Mat::new(layer::STEEL, 0.4, 0.4, 0.43),
    );
    art.taper(
        along(
            centre + Vec3::new(0.0, 0.006, 0.036),
            Vec3::new(0.0, 0.535, 0.155),
            1.0,
            1.0,
        ),
        0.0,
        Vec2::new(0.022, 0.03),
        1.0,
        Vec2::new(0.0, 0.0),
        HEAD,
    );
    art.cone(
        Vec3::new(0.0, centre.y + 0.046, centre.z),
        Vec3::new(0.0, 0.69, centre.z),
        0.018,
        4,
        HEAD,
    );
    // A better one has a collar under its head, a stone in its cheek and
    // letters up its haft.
    collar(art, oval, 0.505, 0.527, 0.0228, metal);
    gems(art, centre.z, centre.y, 0.0135);
    written(art, &[(0.0, 0.083), (0.0, 0.385)], 0.0118, 8);
}

// ---------------------------------------------------------------------------
// The crossbow.

/// Where the crossbow's prod crosses its stock, and how far its tips are
/// drawn back towards the shooter.
const PROD_Z: f32 = -0.27;
const PROD_DRAW: f32 = 0.06;
const PROD_HALF: f32 = 0.25;

/// A crossbow, spanned: a walnut stock with its fore-grip bound in leather
/// on the origin and its butt dropping behind, a steel prod across its
/// front in an iron bridle, an iron stirrup to span it by, the string
/// drawn back to a horn nut, and a long trigger lever under the stock.
/// Shoots along -Z. About 0.68 long and 0.5 across.
pub(super) fn crossbow(art: &mut Art) {
    let iron = art.fitting(HEAD);
    let wood = Mat::new(layer::WOOD, 0.6, 0.56, 0.6);
    let steel = Mat::new(layer::STEEL, 0.5, 0.5, 0.54);
    let string = Mat::new(layer::PLAIN, 0.5, 0.45, 0.36);
    let horn = Mat::new(layer::BONE, 0.42, 0.4, 0.42);
    // The stock, its top under the bolt, and the butt dropping behind.
    art.with_grain(Vec3::Z, |a| {
        a.beam(
            Vec3::new(0.0, -0.027, -0.31),
            Vec3::new(0.0, -0.03, 0.17),
            Vec2::new(0.016, 0.022),
            Vec2::new(0.017, 0.025),
            wood,
        );
        a.beam(
            Vec3::new(0.0, -0.031, 0.16),
            Vec3::new(0.0, -0.058, 0.34),
            Vec2::new(0.017, 0.026),
            Vec2::new(0.021, 0.045),
            wood,
        );
    });
    // The fore-grip, bound round the stock where the hand holds it: wound
    // upright as every grip is, then laid along the stock. Open at its ends,
    // where the stock fills it.
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, -0.027, 0.0))
            * Affine3A::from_rotation_x(PI / 2.0),
        |a| {
            // Three lengths of the thong's patch, a few turns in each, as
            // a grip of this length takes (see `bound_grip`).
            let (y0, y1, r) = (-0.055f32, 0.055f32, 0.0285);
            a.smooth(70.0, |a| {
                for k in 0..3 {
                    let lo = y0 + (y1 - y0) * k as f32 / 3.0;
                    let hi = y0 + (y1 - y0) * (k + 1) as f32 / 3.0;
                    let part = [(lo, r), (hi, r)];
                    a.wrapped(
                        layer::GEAR,
                        crate::textures::gear::GRIP,
                        Vec3::Y * lo,
                        Vec3::Y * hi,
                        Vec3::NEG_Z,
                        TAU,
                        |a| a.revolve(Affine3A::IDENTITY, &part, 8, PI / 8.0, false, SWORD_GRIP),
                    );
                }
            });
        },
    );
    // The prod, thick in the middle and thinning to its tips, drawn back.
    let path: Vec<(Vec3, f32, f32)> = [-1.0f32, -0.7, -0.4, -0.12, 0.12, 0.4, 0.7, 1.0]
        .into_iter()
        .map(|u| {
            let k = 1.0 - 0.45 * u.abs();
            (
                Vec3::new(u * PROD_HALF, -0.012, PROD_Z + PROD_DRAW * u * u),
                0.013 * k,
                0.0085 * k,
            )
        })
        .collect();
    art.smooth(60.0, |a| a.sweep(&path, 6, PI / 6.0, Vec3::Y, true, steel));
    // The bridle binding it on, and the stirrup in front.
    art.cuboid(
        Vec3::new(0.0, -0.02, PROD_Z),
        Vec3::new(0.022, 0.019, 0.02),
        iron,
    );
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, -0.03, -0.33))
            * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::new(0.03, 0.036), 0.0042, 8, 3, iron),
    );
    // The string from the tips back to the nut that holds it spanned.
    let nut = Vec3::new(0.0, -0.002, 0.17);
    for s in [-1.0f32, 1.0] {
        let tip = Vec3::new(s * (PROD_HALF - 0.008), -0.012, PROD_Z + PROD_DRAW + 0.004);
        art.beam(tip, nut, Vec2::splat(0.0018), Vec2::splat(0.0018), string);
    }
    art.cuboid(nut, Vec3::new(0.009, 0.007, 0.008), horn);
    // The trigger lever, along under the stock.
    art.beam(
        Vec3::new(0.0, -0.048, 0.12),
        Vec3::new(0.0, -0.106, 0.27),
        Vec2::new(0.004, 0.005),
        Vec2::new(0.0045, 0.006),
        iron,
    );
    // A better crossbow has a plate on either cheek of its lock, with a stone
    // in it; a legendary one is lettered along the stock in front of the
    // hand, and threaded either side of the bolt's groove.
    if art.fine(Rarity::Rare) {
        art.mirrored(|a| {
            a.block(
                Vec3::new(0.0155, -0.0445, 0.068),
                Vec3::new(0.0192, -0.0115, 0.138),
                iron,
            );
        });
    }
    stones(art, Vec3::new(0.0192, -0.028, 0.103), 0.0088);
    letters(
        art,
        (Vec3::new(0.0, -0.0282, -0.072), 0.0166),
        (Vec3::new(0.0, -0.0275, -0.21), 0.0163),
        0.0118,
        6,
    );
    groove_lines(art, (-0.244, -0.0049), (0.158, -0.0049), 0.009);
}

/// A legendary crossbow's two threads of inlay along the top of its stock,
/// `x` either side of where the bolt lies, between two `(z, y)`.
pub(super) fn groove_lines(art: &mut Art, from: (f32, f32), to: (f32, f32), x: f32) {
    for side in [-1.0f32, 1.0] {
        let at = |(z, y): (f32, f32)| Vec3::new(side * x, y, z);
        inlay(art, &[at(from), at(to)], Vec3::Y, 0.0018, 0.6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(m: Model) -> (Vec3, Vec3) {
        super::super::bounds(m)
    }

    #[test]
    fn the_spear_is_the_longest_and_slimmest_thing_held() {
        let (lo, hi) = bounds(Model::Spear);
        for m in [Model::Greataxe, Model::Warhammer, Model::Staff] {
            let (olo, ohi) = bounds(m);
            assert!(hi.y - lo.y > ohi.y - olo.y, "{}", m.name());
        }
        assert!(hi.z - lo.z < 0.06 && hi.x - lo.x < 0.1);
    }

    #[test]
    fn the_warhammer_s_face_is_in_front_and_its_beak_behind() {
        let mesh = build(Model::Warhammer);
        let (lo, hi) = bounds(Model::Warhammer);
        // Its head is broad front to back, and the steel of its face is
        // its front.
        assert!(hi.z - lo.z > 0.2);
        let face = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::STEEL)
            .map(|v| v.position[2])
            .fold(f32::MAX, f32::min);
        assert!((face - lo.z).abs() < 1e-4, "{face} {lo}");
        assert!(hi.z > 0.12);
    }

    #[test]
    fn the_crossbow_shoots_along_minus_z_its_prod_across() {
        let (lo, hi) = bounds(Model::Crossbow);
        // Long along Z, wide across X, low; its grip at the origin.
        assert!(hi.z - lo.z > 0.6 && hi.x - lo.x > 0.45 && hi.y - lo.y < 0.15);
        // The prod is in front, the butt behind.
        let mesh = build(Model::Crossbow);
        let prod = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::STEEL)
            .map(|v| v.position[2])
            .fold(f32::MIN, f32::max);
        assert!(prod < -0.1, "{prod}");
        // Nothing stands above where the bolt lies on it but the nut, the
        // stirrup and the string.
        assert!(hi.y < 0.02, "{hi}");
    }
}
