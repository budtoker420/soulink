//! Things that stand in the dungeon: the chest and the wall torch.

use super::*;
use crate::textures::gear::{self, CHEST_END, CHEST_FRONT, CHEST_LID, LOCK, TORCH, TORCH_RAG};

// The chest: its finishes and measurements, shared by body and lid. The
// measurements live beside the gear sheet's painter, which paints the
// boards, straps, rivets and lock where the model puts them.
pub(super) const CHEST_WOOD: Mat = Mat::new(layer::WOOD, 0.85, 0.8, 0.72);
/// The gear sheet's chest patches carry their own colour, untinted.
pub(super) const CHEST_PAINTED: Mat = Mat::new(layer::GEAR, 1.0, 1.0, 1.0);
/// Half the chest's width and depth, and the height of the seam where the
/// lid sits on the body.
pub(super) const CHEST_HALF: Vec2 = Vec2::new(gear::CHEST_HALF.0, gear::CHEST_HALF.1);
pub(super) const CHEST_SEAM: f32 = gear::CHEST_SEAM;
/// How far straps and rims stand proud of the wood.
pub(super) const CHEST_PROUD: f32 = 0.007;
/// The two iron straps' inner and outer x, mirrored either side.
pub(super) const CHEST_STRAP: (f32, f32) = gear::CHEST_STRAP;

/// The line the chest's lid turns about to open: along X, at the back edge
/// of the seam.
pub const CHEST_HINGE: Vec3 = Vec3::new(0.0, CHEST_SEAM, CHEST_HALF.y);

/// Where a corner of the chest's body finds its picture: faces looking
/// along X take the end patch, all others the front's (which serves the
/// back as well), each seen straight on.
fn chest_body_patch(p: Vec3, n: Vec3) -> Option<(Rect, f32, f32)> {
    let (hx, hz) = (CHEST_HALF.x, CHEST_HALF.y);
    let t = (CHEST_SEAM - p.y) / CHEST_SEAM;
    if n.x.abs() > 0.7 {
        Some((CHEST_END, (hz - p.z) / (2.0 * hz), t))
    } else {
        Some((CHEST_FRONT, (hx - p.x) / (2.0 * hx), t))
    }
}

/// A banded wooden chest's body: a hollow box, dark inside, with iron
/// straps, corners and rims, a handle at each end and the lock on the
/// front, all painted from the gear sheet. [`chest_lid`] sits on it.
pub(super) fn chest(art: &mut Art) {
    let painted = CHEST_PAINTED;
    // Old boards in shadow inside, darkest at the bottom: an empty chest
    // reads as a dark hole across a room.
    let inside = Mat::new(layer::WOOD, 0.3, 0.26, 0.22);
    let bottom = Mat::new(layer::WOOD, 0.16, 0.14, 0.12);
    let (hx, hz) = (CHEST_HALF.x, CHEST_HALF.y);
    let e = CHEST_PROUD;

    let (wall, floor) = (0.03, 0.05);
    let (x0, x1, z0, z1, y0, y1) = (-hx, hx, -hz, hz, 0.0, CHEST_SEAM);
    let (ix0, ix1, iz0, iz1) = (x0 + wall, x1 - wall, z0 + wall, z1 - wall);
    let p = Vec3::new;
    // The top of the walls (under the rim) and the inside: old dark wood.
    for (corners, m) in [
        (
            [p(x0, y1, iz0), p(x1, y1, iz0), p(x1, y1, z0), p(x0, y1, z0)],
            inside,
        ),
        (
            [p(x0, y1, z1), p(x1, y1, z1), p(x1, y1, iz1), p(x0, y1, iz1)],
            inside,
        ),
        (
            [
                p(x0, y1, iz1),
                p(ix0, y1, iz1),
                p(ix0, y1, iz0),
                p(x0, y1, iz0),
            ],
            inside,
        ),
        (
            [
                p(ix1, y1, iz1),
                p(x1, y1, iz1),
                p(x1, y1, iz0),
                p(ix1, y1, iz0),
            ],
            inside,
        ),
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

    // Everything outside wears the painted front and ends.
    mapped(art, chest_body_patch, |art| {
        // Outside: +Z, -Z, +X, -X and underneath.
        for corners in [
            [p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1)],
            [p(x1, y0, z0), p(x0, y0, z0), p(x0, y1, z0), p(x1, y1, z0)],
            [p(x1, y0, z1), p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1)],
            [p(x0, y0, z0), p(x0, y0, z1), p(x0, y1, z1), p(x0, y1, z0)],
            [p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1)],
        ] {
            art.quad(corners, painted);
        }
        // Iron straps down the front and back, iron corners, a handle on
        // each end, standing proud of the boards.
        art.mirrored(|a| {
            let (sx0, sx1) = CHEST_STRAP;
            for z in [-1.0, 1.0] {
                let (zo, zi) = (z * (hz + e), z * (hz - 0.01));
                a.block(
                    Vec3::new(sx0, 0.0, zo.min(zi)),
                    Vec3::new(sx1, CHEST_SEAM, zo.max(zi)),
                    painted,
                );
                let (zn, zf) = (z * (hz + e), z * (hz - gear::CHEST_CORNER));
                a.block(
                    Vec3::new(hx - gear::CHEST_CORNER, 0.0, zn.min(zf)),
                    Vec3::new(hx + e, CHEST_SEAM, zn.max(zf)),
                    painted,
                );
            }
            let (h0, h1, hl) = gear::CHEST_HANDLE;
            a.block(
                Vec3::new(hx + e, h0, -hl),
                Vec3::new(hx + 0.02, h1, hl),
                painted,
            );
        });
        // The seam rim: a frame over the top of the walls, so the box
        // stays open; and the band round the foot.
        let (r0, r1) = gear::CHEST_RIM;
        for (min, max) in [
            (p(-hx - e, r0, -hz - e), p(hx + e, r1, iz0)),
            (p(-hx - e, r0, iz1), p(hx + e, r1, hz + e)),
            (p(-hx - e, r0, iz0), p(ix0, r1, iz1)),
            (p(ix1, r0, iz0), p(hx + e, r1, iz1)),
        ] {
            art.block(min, max, painted);
        }
        art.block(
            Vec3::new(-hx - e, 0.0, -hz - e),
            Vec3::new(hx + e, gear::CHEST_FOOT, hz + e),
            painted,
        );
    });

    // The lock plate up to the seam, its keyhole painted; its hasp is on
    // the lid.
    let (lw, l0, l1) = gear::CHEST_LOCK;
    art.projected(
        layer::GEAR,
        LOCK,
        Vec3::new(lw, l1, 0.0),
        Vec3::new(-2.0 * lw, 0.0, 0.0),
        Vec3::new(0.0, l0 - l1, 0.0),
        |a| {
            a.block(
                Vec3::new(-lw, l0, -hz - 2.0 * e),
                Vec3::new(lw, l1, -hz - e),
                painted,
            );
        },
    );
}

/// The chest's rounded lid, shut on the body: boards under two iron
/// straps that end in hinges at the back, iron edges, and the lock's hasp
/// on the front, all painted from the gear sheet's lid unrolled over it.
/// Its underside is dark old wood, seen once it is thrown open; its ends
/// are plain boards.
pub(super) fn chest_lid(art: &mut Art) {
    let (hx, hz) = (CHEST_HALF.x, CHEST_HALF.y);
    let e = CHEST_PROUD;
    let first = art.mesh.vertices.len();
    let lid = |art: &mut Art, x: f32, half_x: f32, grow: f32, m: Mat| {
        let profile = gear::CHEST_LID_PROFILE;
        for (i, w) in profile.windows(2).enumerate() {
            let ((y0, z0), (y1, z1)) = (w[0], w[1]);
            let top = if i == profile.len() - 2 { grow } else { 0.0 };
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
    lid(art, 0.0, hx, 0.0, CHEST_PAINTED);
    art.mirrored(|a| {
        let (x0, x1) = CHEST_STRAP;
        lid(a, (x0 + x1) / 2.0, (x1 - x0) / 2.0, e, CHEST_PAINTED);
    });
    art.block(
        Vec3::new(-gear::CHEST_LOCK.0, gear::CHEST_RIM.1, -hz - 2.0 * e),
        Vec3::new(gear::CHEST_LOCK.0, 0.3, -hz),
        CHEST_PAINTED,
    );
    // Unroll the lid's picture over it. Everything facing down is the
    // inside of the lid; the two ends are plain boards.
    let underside = Mat::new(layer::WOOD, 0.2, 0.17, 0.15);
    let density = art.density;
    for v in &mut art.mesh.vertices[first..] {
        let p = Vec3::from(v.position);
        let n = Vec3::from(v.normal);
        if n.y < -0.99 {
            v.tint = underside.tint.to_array();
            v.layer = underside.layer;
            v.uv = [p.x * density, p.z * density];
        } else if n.x.abs() > 0.9 && p.x.abs() > hx - 1e-3 {
            v.tint = CHEST_WOOD.tint.to_array();
            v.layer = CHEST_WOOD.layer;
            v.uv = [p.z * density, -p.y * density];
        } else {
            v.uv = CHEST_LID.uv((hx - p.x) / (2.0 * hx), gear::chest_lid_t(p.y, p.z));
            v.layer = layer::GEAR;
        }
    }
}

/// Where a [`Model::Flame`] sits on a [`Model::Sconce`], in the sconce's
/// model space: on top of the stick's charred head.
pub const SCONCE_FLAME_BASE: Vec3 = Vec3::new(0.0, 1.075, -0.196);

/// A wall torch, unlit: a riveted iron back plate on the wall, an arm and a
/// brace holding a ring, and through it a rough wooden stick leaning a
/// little out from the wall, its head bound in pitch-soaked rag, charred
/// where the fire has been. Hung on the wall plane z = 0, about a metre
/// up, reaching about 0.2 out along -Z.
pub(super) fn sconce(art: &mut Art) {
    let iron = Mat::new(layer::IRON, 0.7, 0.66, 0.62);
    let at = |y: f32, z: f32| Vec3::new(0.0, y, z);

    // Back plate, flat on the wall, its corners clipped, two rivets.
    art.taper(
        Affine3A::from_rotation_translation(Quat::from_rotation_x(-PI / 2.0), at(0.86, 0.0)),
        0.0,
        Vec2::new(0.045, 0.09),
        0.016,
        Vec2::new(0.04, 0.084),
        iron,
    );
    art.smooth(70.0, |a| {
        for x in [-0.027, 0.027] {
            a.ball(
                Vec3::new(x, 0.86, -0.016),
                Vec3::new(0.008, 0.008, 0.005),
                6,
                3,
                iron,
            );
        }
    });
    // Arm out to the ring, and a brace under it: forged bars.
    let bar = Vec2::splat(0.011);
    let bar = bar * 0.8;
    art.beam(at(0.93, -0.016), at(0.93, -0.156), bar, bar, iron);
    art.beam(at(0.79, -0.016), at(0.915, -0.155), bar, bar, iron);
    art.lathe(
        along(at(0.905, -0.172), at(0.945, -0.172), 1.0, 1.0),
        &[(0.0, 0.0165), (0.5, 0.018), (1.0, 0.0185)],
        8,
        PI / 8.0,
        iron,
    );
    // The stick through the ring and its bound head, one turned piece
    // wearing the torch's picture: rag down to TORCH_RAG from the top,
    // then charred wood.
    let (foot, top) = (at(0.82, -0.152), at(1.08, -0.197));
    let rag = 1.0 - TORCH_RAG;
    // A slim stick, and a head of rag about 1.4 times as wide.
    let profile = [
        (0.0, 0.0),
        (0.012, 0.0105),
        (0.35, 0.0115),
        (rag - 0.02, 0.0125),
        (rag + 0.01, 0.0165),
        (rag + 0.05, 0.0175),
        (rag + 0.17, 0.017),
        // The charred crown, a little wider and ragged.
        (rag + 0.21, 0.0195),
        (0.96, 0.0205),
        (0.985, 0.017),
        (1.0, 0.0),
    ];
    torch_stick(art, foot, top, &profile);
    // The small iron cup the head sits in, its rim rolled out.
    art.smooth(55.0, |a| {
        a.lathe(
            along(foot, top, 1.0, 1.0),
            &[
                (rag - 0.05, 0.0125),
                (rag - 0.035, 0.0185),
                (rag + 0.025, 0.0195),
                (rag + 0.03, 0.0228),
                (rag + 0.04, 0.0228),
                (rag + 0.043, 0.0195),
            ],
            8,
            PI / 8.0,
            Mat::new(layer::IRON, 1.0, 0.96, 0.92),
        );
    });
}

/// A torch's stick and its bound head from `foot` to `top`, one turned
/// piece of eight sides wearing the gear sheet's torch picture from end to
/// end: rag down to [`TORCH_RAG`] from the top, then charred wood. Its
/// `profile` lists `(height, radius)`, the height a fraction of the way
/// from `foot` to `top`. The crown, from a little under the top of the
/// rag's charred third, is frayed: each corner of it pushed in or out a
/// little, the same way wherever faces share it.
pub(super) fn torch_stick(art: &mut Art, foot: Vec3, top: Vec3, profile: &[(f32, f32)]) {
    let rag = 1.0 - TORCH_RAG;
    let axis = top - foot;
    let len = axis.length();
    let dir = axis / len;
    art.wrapped(layer::GEAR, TORCH, foot, top, Vec3::NEG_Z, TAU, |a| {
        a.smooth(70.0, |a| {
            let first = a.mesh.vertices.len();
            a.lathe(
                along(foot, top, 1.0, 1.0),
                profile,
                8,
                PI / 8.0,
                Mat::new(layer::GEAR, 1.0, 1.0, 1.0),
            );
            for v in &mut a.mesh.vertices[first..] {
                let p = Vec3::from(v.position);
                let h = (p - foot).dot(dir) / len;
                if h > rag + 0.19 && h < 0.999 {
                    let key = p.to_array().map(|c| (c * 1e4).round() as i32 as u32);
                    let r = (key[0].wrapping_mul(73_856_093)
                        ^ key[1].wrapping_mul(19_349_663)
                        ^ key[2].wrapping_mul(83_492_791))
                        % 1000;
                    let out = (p - foot) - dir * h * len;
                    let k = 1.0 + 0.24 * (r as f32 / 1000.0 - 0.5);
                    v.position = (p + out * (k - 1.0)).to_array();
                }
            }
        });
    });
}

/// A torch's flame, drawn glowing (unlit): a tall bright yellow core at
/// its base, as wide there as the torch's head, under a curling main
/// tongue and two lesser ones, yellow low down and deepening to orange-red
/// at the tips. About 0.08 across and 0.26 tall (a little less as it
/// flickers), its base on the origin. Its faces carry their own shading.
pub(super) fn flame(art: &mut Art) {
    let first = art.mesh.vertices.len();
    let heart = Mat::new(layer::PLAIN, 1.0, 0.92, 0.58);
    let tongue = Mat::new(layer::PLAIN, 1.0, 0.5, 0.15);
    let tip = Mat::new(layer::PLAIN, 0.95, 0.36, 0.08);
    let p = Vec3::new;

    art.smooth(85.0, |art| {
        art.sweep(
            &[
                (p(0.0, 0.0, 0.0), 0.02, 0.02),
                (p(0.0, 0.03, 0.0), 0.034, 0.032),
                (p(0.004, 0.075, 0.002), 0.04, 0.037),
                (p(-0.006, 0.125, 0.004), 0.034, 0.031),
                (p(0.007, 0.175, -0.003), 0.021, 0.019),
                (p(-0.003, 0.222, 0.002), 0.009, 0.008),
                (p(0.003, 0.26, 0.0), 0.0, 0.0),
            ],
            7,
            0.0,
            Vec3::Z,
            true,
            tongue,
        );
        for (side, reach) in [(1.0f32, 0.19f32), (-1.0, 0.165)] {
            let s = |x: f32| x * side;
            art.sweep(
                &[
                    (p(s(0.012), 0.03, 0.006), 0.02, 0.018),
                    (p(s(0.026), 0.07, 0.004), 0.022, 0.02),
                    (p(s(0.036), 0.115, -0.002), 0.015, 0.013),
                    (p(s(0.03), reach - 0.03, -0.004), 0.007, 0.006),
                    (p(s(0.022), reach, -0.004), 0.0, 0.0),
                ],
                6,
                0.0,
                Vec3::Z,
                true,
                tip,
            );
        }
        art.ball(
            p(0.0, 0.072, 0.0),
            Vec3::new(0.028, 0.066, 0.028),
            7,
            4,
            heart,
        );
    });
    // Baked shading: a touch lighter where it faces up, and the colour
    // deepening from yellow at the base to orange-red at the tips.
    for v in &mut art.mesh.vertices[first..] {
        let h = (v.position[1] / 0.26).clamp(0.0, 1.0);
        let k = 0.9 + 0.1 * v.normal[1];
        v.tint = [
            v.tint[0] * k * (1.0 - 0.12 * h),
            v.tint[1] * k * (1.0 - 0.45 * h),
            v.tint[2] * k * (1.0 - 0.7 * h),
        ];
    }
}
