//! A dart trap's parts: the plate in the floor, the slit in the wall and
//! the dart that comes out of it.

use super::*;
use crate::traps::PLATE_HALF;

/// The plate's joint, showing as a dark line round the slab.
const JOINT: Mat = Mat::new(layer::PLAIN, 0.02, 0.018, 0.016);
/// How wide that is, and how high the slab stands.
const JOINT_WIDE: f32 = 0.016;
const PROUD: f32 = 0.036;
/// The slab: floor stone, darker than the floor for being whole. The paving
/// is broken up by its joints, and a clean slab as light as its flags shouts.
const STONE: Mat = Mat::new(layer::FLOOR, 0.47, 0.49, 0.52);
const IRON: Mat = Mat::new(layer::IRON, 0.62, 0.58, 0.54);
const LIP: Mat = Mat::new(layer::IRON, 0.8, 0.75, 0.7);

/// The pressure plate: one dressed slab, its arris broken all round and a
/// corner chipped off, standing in a dark joint.
pub(super) fn pressure_plate(art: &mut Art) {
    let h = PLATE_HALF;
    // The joint lies all but flush with the floor, under the slab.
    art.quad(
        [(-h, h), (h, h), (h, -h), (-h, -h)].map(|(x, z)| Vec3::new(x, 0.012, z)),
        JOINT,
    );
    // The outline, the south-east corner knocked off it.
    let outline = |k: f32, chip: f32| {
        [
            (-k, -k),
            (k, -k),
            (k, k - chip),
            (k - 0.7 * chip, k),
            (-k, k),
        ]
    };
    let foot = outline(h - JOINT_WIDE, 0.07);
    let top = outline(h - JOINT_WIDE - 0.014, 0.066);
    let at = |(x, z): (f32, f32), y: f32| Vec3::new(x, y, z);
    let first = art.mesh.vertices.len();
    for k in 0..foot.len() {
        let next = (k + 1) % foot.len();
        // Wound to face out, as seen from outside with the floor below.
        art.quad(
            [
                at(foot[next], 0.0),
                at(foot[k], 0.0),
                at(top[k], PROUD),
                at(top[next], PROUD),
            ],
            STONE,
        );
    }
    for k in 1..top.len() - 1 {
        art.tri(
            at(top[0], PROUD),
            at(top[k + 1], PROUD),
            at(top[k], PROUD),
            STONE,
        );
    }
    // Cut from the middle of one flag, so that no joint of the paving runs
    // across it.
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, z] = v.position;
        v.uv = [
            FLAG.x + (x + 0.3 * y) * FLAG_SCALE,
            FLAG.y + (z + 0.3 * y) * FLAG_SCALE,
        ];
    }
}

/// The middle of the flag of the floor's picture the slab is cut from, and
/// how much of the picture goes by in a tile of it.
const FLAG: Vec2 = Vec2::new(0.374, 0.375);
const FLAG_SCALE: f32 = 0.42;

/// The slit: a plate of old iron pinned to the wall by its corners, and a
/// narrow mouth through it between two lips, with nothing to be seen inside.
pub(super) fn dart_slit(art: &mut Art) {
    let (wide, high, thick) = (0.12, 0.07, 0.014);
    art.taper(
        Affine3A::from_rotation_x(-PI / 2.0),
        0.0,
        Vec2::new(wide, high),
        thick,
        Vec2::new(wide - 0.008, high - 0.008),
        IRON,
    );
    // The mouth, and the lips over and under it.
    let (long, half) = (0.078, 0.017);
    front_poly(
        art,
        -thick - 0.001,
        &[(-long, -half), (long, -half), (long, half), (-long, half)],
        SOCKET,
    );
    for y in [-1.0, 1.0] {
        art.cuboid(
            Vec3::new(0.0, y * (half + 0.007), -thick - 0.005),
            Vec3::new(long + 0.01, 0.007, 0.006),
            LIP,
        );
    }
    art.smooth(70.0, |a| {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            a.ball(
                Vec3::new(x * (wide - 0.018), y * (high - 0.018), -thick),
                Vec3::new(0.009, 0.009, 0.006),
                6,
                3,
                LIP,
            );
        }
    });
}

/// A dart in flight along -Z: a spike of dark steel ground bright at the
/// point, on a short stock with three stub vanes of tin. About 0.34 long, and
/// stouter than an arrow, to be seen coming.
pub(super) fn dart(art: &mut Art) {
    art.scaled(Vec3::ZERO, 1.4, dart_as_drawn);
}

fn dart_as_drawn(art: &mut Art) {
    let steel = Mat::new(layer::STEEL, 0.78, 0.8, 0.86);
    let iron = Mat::new(layer::IRON, 0.72, 0.68, 0.64);
    let stock = Mat::new(layer::WOOD, 0.62, 0.56, 0.5);
    let vane = Mat::new(layer::IRON, 0.95, 0.9, 0.84);
    let at = |z: f32| Vec3::new(0.0, 0.0, z);
    // The point, four-sided, swelling to its shoulder.
    art.cone(at(-0.045), at(-0.12), 0.0085, 4, steel);
    art.limb(at(-0.02), at(-0.045), 0.0055, 0.0085, 4, iron);
    art.smooth(80.0, |a| {
        a.with_grain(Vec3::Z, |a| {
            a.limb(at(0.115), at(-0.02), 0.0062, 0.0055, 5, stock);
        });
    });
    for k in 0..3 {
        let a = PI / 2.0 + TAU * k as f32 / 3.0;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let p = |z: f32, h: f32| out * h + Vec3::Z * z;
        art.sheet(
            &[
                p(0.06, 0.005),
                p(0.12, 0.005),
                p(0.12, 0.018),
                p(0.092, 0.017),
            ],
            vane,
            vane,
        );
    }
}
