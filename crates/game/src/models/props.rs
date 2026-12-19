//! Things that stand in the dungeon: the chest and the wall torch.

use super::*;

// The chest: its finishes and measurements, shared by body and lid.
pub(super) const CHEST_WOOD: Mat = Mat::new(layer::WOOD, 0.85, 0.8, 0.72);
pub(super) const CHEST_IRON: Mat = Mat::new(layer::IRON, 0.75, 0.72, 0.7);
pub(super) const CHEST_BRASS: Mat = Mat::new(layer::STEEL, 0.66, 0.5, 0.26);
/// Half the chest's width and depth, and the height of the seam where the
/// lid sits on the body.
pub(super) const CHEST_HALF: Vec2 = Vec2::new(0.28, 0.18);
pub(super) const CHEST_SEAM: f32 = 0.25;
/// How far straps and rims stand proud of the wood.
pub(super) const CHEST_PROUD: f32 = 0.007;
/// The two iron straps' inner and outer x, mirrored either side.
pub(super) const CHEST_STRAP: (f32, f32) = (0.15, 0.19);

/// The line the chest's lid turns about to open: along X, at the back edge
/// of the seam.
pub const CHEST_HINGE: Vec3 = Vec3::new(0.0, CHEST_SEAM, CHEST_HALF.y);

/// A banded wooden chest's body: a hollow box, dark inside, with iron
/// straps, corners and rims, a handle at each end and the lock on the
/// front. [`chest_lid`] sits on it.
pub(super) fn chest(art: &mut Art) {
    let (wood, iron, brass) = (CHEST_WOOD, CHEST_IRON, CHEST_BRASS);
    // Old boards in shadow inside, darkest at the bottom: an empty chest
    // reads as a dark hole across a room.
    let inside = Mat::new(layer::WOOD, 0.3, 0.26, 0.22);
    let bottom = Mat::new(layer::WOOD, 0.16, 0.14, 0.12);
    let (hx, hz) = (CHEST_HALF.x, CHEST_HALF.y);
    let e = CHEST_PROUD;

    // The box: outer walls, the top of the walls, inner walls and floor.
    let (wall, floor) = (0.03, 0.05);
    let (x0, x1, z0, z1, y0, y1) = (-hx, hx, -hz, hz, 0.0, CHEST_SEAM);
    let (ix0, ix1, iz0, iz1) = (x0 + wall, x1 - wall, z0 + wall, z1 - wall);
    let p = Vec3::new;
    for (corners, m) in [
        // Outside: +Z, -Z, +X, -X and underneath.
        (
            [p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1)],
            wood,
        ),
        (
            [p(x1, y0, z0), p(x0, y0, z0), p(x0, y1, z0), p(x1, y1, z0)],
            wood,
        ),
        (
            [p(x1, y0, z1), p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1)],
            wood,
        ),
        (
            [p(x0, y0, z0), p(x0, y0, z1), p(x0, y1, z1), p(x0, y1, z0)],
            wood,
        ),
        (
            [p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1)],
            wood,
        ),
        // The top of the walls, front, back, left and right.
        (
            [p(x0, y1, iz0), p(x1, y1, iz0), p(x1, y1, z0), p(x0, y1, z0)],
            wood,
        ),
        (
            [p(x0, y1, z1), p(x1, y1, z1), p(x1, y1, iz1), p(x0, y1, iz1)],
            wood,
        ),
        (
            [
                p(x0, y1, iz1),
                p(ix0, y1, iz1),
                p(ix0, y1, iz0),
                p(x0, y1, iz0),
            ],
            wood,
        ),
        (
            [
                p(ix1, y1, iz1),
                p(x1, y1, iz1),
                p(x1, y1, iz0),
                p(ix1, y1, iz0),
            ],
            wood,
        ),
        // Inner walls, facing in, and the floor.
        (
            [
                p(ix0, floor, iz0),
                p(ix1, floor, iz0),
                p(ix1, y1, iz0),
                p(ix0, y1, iz0),
            ],
            inside,
        ),
        (
            [
                p(ix1, floor, iz1),
                p(ix0, floor, iz1),
                p(ix0, y1, iz1),
                p(ix1, y1, iz1),
            ],
            inside,
        ),
        (
            [
                p(ix0, floor, iz1),
                p(ix0, floor, iz0),
                p(ix0, y1, iz0),
                p(ix0, y1, iz1),
            ],
            inside,
        ),
        (
            [
                p(ix1, floor, iz0),
                p(ix1, floor, iz1),
                p(ix1, y1, iz1),
                p(ix1, y1, iz0),
            ],
            inside,
        ),
        (
            [
                p(ix0, floor, iz1),
                p(ix1, floor, iz1),
                p(ix1, floor, iz0),
                p(ix0, floor, iz0),
            ],
            bottom,
        ),
    ] {
        art.quad(corners, m);
    }

    // Iron straps down the front and back, iron corners, rims round the
    // seam and the foot.
    art.mirrored(|a| {
        let (sx0, sx1) = CHEST_STRAP;
        for z in [-1.0, 1.0] {
            let (zo, zi) = (z * (hz + e), z * (hz - 0.01));
            a.block(
                Vec3::new(sx0, 0.0, zo.min(zi)),
                Vec3::new(sx1, CHEST_SEAM, zo.max(zi)),
                iron,
            );
            let (zn, zf) = (z * (hz + e), z * (hz - 0.03));
            a.block(
                Vec3::new(hx - 0.03, 0.0, zn.min(zf)),
                Vec3::new(hx + e, CHEST_SEAM, zn.max(zf)),
                iron,
            );
        }
        // A handle on each end.
        a.block(
            Vec3::new(hx + e, 0.165, -0.05),
            Vec3::new(hx + 0.02, 0.19, 0.05),
            iron,
        );
    });
    // The seam rim: a frame over the top of the walls, so the box stays
    // open.
    let (r0, r1) = (0.24, 0.262);
    for (min, max) in [
        (p(-hx - e, r0, -hz - e), p(hx + e, r1, iz0)),
        (p(-hx - e, r0, iz1), p(hx + e, r1, hz + e)),
        (p(-hx - e, r0, iz0), p(ix0, r1, iz1)),
        (p(ix1, r0, iz0), p(hx + e, r1, iz1)),
    ] {
        art.block(min, max, iron);
    }
    art.block(
        Vec3::new(-hx - e, 0.0, -hz - e),
        Vec3::new(hx + e, 0.02, hz + e),
        iron,
    );

    // The lock: a brass plate up to the seam with a keyhole; its hasp is
    // on the lid.
    art.block(
        Vec3::new(-0.045, 0.16, -hz - 2.0 * e),
        Vec3::new(0.045, r1, -hz - e),
        brass,
    );
    let z = -hz - 2.0 * e - 0.0015;
    front_poly(
        art,
        z,
        &[
            (-0.007, 0.19),
            (0.007, 0.19),
            (0.004, 0.215),
            (-0.004, 0.215),
        ],
        SOCKET,
    );
    front_poly(
        art,
        z,
        &[
            (-0.006, 0.213),
            (0.006, 0.213),
            (0.011, 0.222),
            (0.006, 0.232),
            (-0.006, 0.232),
            (-0.011, 0.222),
        ],
        SOCKET,
    );
}

/// The chest's rounded lid, shut on the body: wood under two iron straps,
/// with the lock's hasp on the front. Its underside is dark old wood, seen
/// once it is thrown open.
pub(super) fn chest_lid(art: &mut Art) {
    // The lid's cross-section: heights and half depths, bottom to top.
    const LID: [(f32, f32); 4] = [
        (CHEST_SEAM, CHEST_HALF.y),
        (0.31, CHEST_HALF.y),
        (0.36, 0.145),
        (0.39, 0.075),
    ];
    let (hx, hz) = (CHEST_HALF.x, CHEST_HALF.y);
    let e = CHEST_PROUD;
    let first = art.mesh.vertices.len();
    let lid = |art: &mut Art, x: f32, half_x: f32, grow: f32, m: Mat| {
        for (i, w) in LID.windows(2).enumerate() {
            let ((y0, z0), (y1, z1)) = (w[0], w[1]);
            let top = if i == LID.len() - 2 { grow } else { 0.0 };
            art.taper(
                Affine3A::from_translation(Vec3::new(x, 0.0, 0.0)),
                y0,
                Vec2::new(half_x, z0 + grow),
                y1 + top,
                Vec2::new(half_x, z1 + grow),
                m,
            );
        }
    };
    lid(art, 0.0, hx, 0.0, CHEST_WOOD);
    art.mirrored(|a| {
        let (x0, x1) = CHEST_STRAP;
        lid(a, (x0 + x1) / 2.0, (x1 - x0) / 2.0, e, CHEST_IRON);
    });
    art.block(
        Vec3::new(-0.045, 0.262, -hz - 2.0 * e),
        Vec3::new(0.045, 0.3, -hz),
        CHEST_BRASS,
    );
    // Everything facing down is the inside of the lid.
    let underside = Mat::new(layer::WOOD, 0.2, 0.17, 0.15);
    for v in &mut art.mesh.vertices[first..] {
        if v.normal[1] < -0.99 {
            v.tint = underside.tint.to_array();
            v.layer = underside.layer;
        }
    }
}

/// Where a [`Model::Flame`] sits on a [`Model::Sconce`], in the sconce's
/// model space: on top of the stick's charred head.
pub const SCONCE_FLAME_BASE: Vec3 = Vec3::new(0.0, 1.075, -0.196);

/// A wall torch, unlit: a dark iron back plate on the wall, an arm and a
/// brace holding a ring, and through it a rough wooden stick leaning a
/// little out from the wall, its head wrapped in charred rag. Hung on the
/// wall plane z = 0, about a metre up, reaching about 0.2 out along -Z.
pub(super) fn sconce(art: &mut Art) {
    let iron = Mat::new(layer::IRON, 0.55, 0.5, 0.46);
    let wood = Mat::new(layer::WOOD, 0.72, 0.6, 0.46);
    let rag = Mat::new(layer::CLOTH, 0.24, 0.19, 0.15);
    let at = |y: f32, z: f32| Vec3::new(0.0, y, z);

    // Back plate, flat on the wall.
    art.cuboid(at(0.86, -0.012), Vec3::new(0.045, 0.09, 0.012), iron);
    // Arm out to the ring, and a brace under it.
    let bar = Vec2::splat(0.011);
    art.beam(at(0.93, -0.02), at(0.93, -0.165), bar, bar, iron);
    art.beam(at(0.79, -0.02), at(0.925, -0.16), bar, bar, iron);
    art.lathe(
        along(at(0.905, -0.172), at(0.955, -0.172), 1.0, 1.0),
        &[(0.0, 0.03), (1.0, 0.036)],
        6,
        PI / 6.0,
        iron,
    );
    // The stick, through the ring, and its charred head.
    art.with_grain(Vec3::new(0.0, 1.0, -0.15), |art| {
        art.limb(at(0.82, -0.152), at(1.04, -0.19), 0.017, 0.024, 6, wood);
    });
    art.limb(at(1.0, -0.184), at(1.08, -0.197), 0.033, 0.028, 6, rag);
}

/// A torch's flame, drawn glowing (unlit): a bright yellow heart at its
/// base under two twisted orange tongues. About 0.1 across and 0.26 tall,
/// its base on the origin. Its faces carry their own shading.
pub(super) fn flame(art: &mut Art) {
    let first = art.mesh.vertices.len();
    let heart = Mat::new(layer::PLAIN, 1.0, 0.82, 0.46);
    let tongue = Mat::new(layer::PLAIN, 1.0, 0.45, 0.12);
    let tip = Mat::new(layer::PLAIN, 0.95, 0.32, 0.07);

    art.lathe(
        along(Vec3::ZERO, Vec3::new(0.0, 0.26, 0.0), 1.0, 1.0),
        &[(0.0, 0.022), (0.22, 0.046), (0.55, 0.036), (1.0, 0.0)],
        5,
        0.0,
        tongue,
    );
    art.lathe(
        along(
            Vec3::new(0.01, 0.03, 0.006),
            Vec3::new(-0.014, 0.21, -0.01),
            1.0,
            1.0,
        ),
        &[(0.0, 0.03), (0.35, 0.04), (1.0, 0.0)],
        5,
        PI / 5.0,
        tip,
    );
    art.ball(
        Vec3::new(0.0, 0.066, 0.0),
        Vec3::new(0.047, 0.06, 0.047),
        6,
        3,
        heart,
    );
    // Baked shading: a touch lighter towards the top of each facet.
    for v in &mut art.mesh.vertices[first..] {
        let k = 0.9 + 0.1 * v.normal[1];
        v.tint = (Vec3::from(v.tint) * k).to_array();
    }
}
