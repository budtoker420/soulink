//! What a Rogue carries that nobody else has a use for, standing on the
//! floor as the potions do ([`super::loot`]).

use super::*;
use crate::textures::gear::{FLASK, FLASK_LEVEL};

/// Sour yellow: nothing anyone would drink.
const VENOM: Mat = Mat::new(layer::GEAR, 0.62, 0.55, 0.03);
/// Sacking, sooted.
const SACK: Mat = Mat::new(layer::CLOTH, 0.42, 0.36, 0.3);
/// Waxed cord.
const CORD: Mat = Mat::new(layer::LEATHER, 0.62, 0.52, 0.38);

/// A ball the size of a fist done up in sacking, corded across both ways, with a stub of
/// a fuse. About 0.13 tall.
pub(super) fn smoke_bomb(art: &mut Art) {
    let id = Affine3A::IDENTITY;
    let r = 0.046;
    let ball: Vec<(f32, f32)> = (0..=6)
        .map(|i| {
            let a = PI * (0.12 + 0.8 * i as f32 / 6.0);
            (0.0425 - r * a.cos(), r * a.sin())
        })
        .collect();
    let foot = ball[0].0;
    let ball: Vec<_> = ball.into_iter().map(|(y, r)| (y - foot, r)).collect();
    let (top, neck) = ball[ball.len() - 1];
    art.smooth(60.0, |a| {
        a.revolve(id, &ball, 8, PI / 8.0, true, SACK);
        a.lathe(
            id,
            &[
                (top - 0.004, neck),
                (top + 0.008, 0.013),
                (top + 0.012, 0.009),
            ],
            8,
            PI / 8.0,
            CORD,
        );
    });
    // Two turns of cord, crossing underneath and under the fuse.
    let middle = 0.0425 - foot;
    for side in [Vec3::X, Vec3::Z] {
        let hoop: Vec<(Vec3, f32, f32)> = (0..=6)
            .map(|i| {
                let a = PI * (0.18 + 0.7 * i as f32 / 6.0) - PI / 2.0;
                (a.sin(), a.cos())
            })
            .map(|(up, out)| {
                let at = side * (r + 0.001) * out + Vec3::Y * (middle + (r + 0.001) * up);
                (at, 0.0035, 0.0035)
            })
            .collect();
        for turn in [0.0, PI] {
            let round = Affine3A::from_rotation_y(turn);
            let path: Vec<_> = hoop
                .iter()
                .map(|&(p, a, b)| (round.transform_point3(p), a, b))
                .collect();
            let across = Vec3::Y.cross(side);
            art.smooth(70.0, |a| a.sweep(&path, 3, 0.0, across, false, CORD));
        }
    }
    let fuse = [
        (Vec3::new(0.0, top + 0.006, 0.0), 0.0042, 0.0042),
        (Vec3::new(0.002, top + 0.022, -0.004), 0.0038, 0.0038),
        (Vec3::new(0.009, top + 0.036, -0.013), 0.0034, 0.0034),
    ];
    art.smooth(70.0, |a| a.sweep(&fuse, 5, 0.0, Vec3::X, true, CORD));
}

/// A flask like a cone, broad at the foot, a finger of venom in it under a
/// long neck and a waxed stopper. About 0.17 tall.
pub(super) fn venom_vial(art: &mut Art) {
    let id = Affine3A::IDENTITY;
    let flat = PI / 10.0;
    let level = 0.05;
    art.wrapped(
        layer::GEAR,
        FLASK,
        Vec3::ZERO,
        Vec3::Y * (level / (1.0 - FLASK_LEVEL)),
        Vec3::NEG_Z,
        TAU,
        |a| {
            a.smooth(50.0, |a| {
                a.revolve(
                    id,
                    &[
                        (0.0, 0.042),
                        (0.006, 0.048),
                        (0.012, 0.047),
                        (level, 0.0275),
                    ],
                    10,
                    flat,
                    false,
                    VENOM,
                );
                a.lathe(
                    id,
                    &[
                        (level, 0.0275),
                        (0.08, 0.0125),
                        (0.13, 0.0115),
                        (0.136, 0.0165),
                        (0.143, 0.0155),
                    ],
                    10,
                    flat,
                    GLASS,
                );
            });
        },
    );
    art.smooth(60.0, |a| {
        a.lathe(
            id,
            &[(0.14, 0.011), (0.158, 0.0125), (0.168, 0.0095)],
            8,
            PI / 8.0,
            Mat::new(layer::PLAIN, 0.2, 0.035, 0.03),
        );
    });
}
