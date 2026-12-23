//! Weapons as held in first person, and the things they shoot.
//!
//! Turned and grown parts (hafts, grips, pommels, staves) are smooth-shaded;
//! forged and ground ones (blades, bits, flanges, guards' faces) keep their
//! hard edges. Blades and bits wear the gear sheet's painted patches laid
//! over their plates column by column, so a painted bevel always lies on
//! the modelled one.

use super::*;
use crate::textures::gear::{
    AXE, AXE_BEVEL, BLADE, BLADE_BEVEL, BLADE_FULLER, BLADE_FULLER_HALF, GRIP, GRIP_TURNS,
};

// ---------------------------------------------------------------------------
// Laying the gear sheet over parts.

/// An [`Art::plate`] wearing the patch `rect` of the gear sheet: every
/// corner of column `j` in row `i` takes the picture at `ss[j]` across and
/// `ts[i]` down, so the picture follows the plate's columns (an edge, a
/// bevel, a fuller) whatever their shape. `tint` multiplies it.
#[allow(clippy::too_many_arguments)]
pub(super) fn painted_plate<const N: usize>(
    art: &mut Art,
    xf: Affine3A,
    rows: &[[(f32, f32, f32); N]],
    ss: [f32; N],
    ts: &[f32],
    rect: Rect,
    tint: Vec3,
    back_wall: bool,
) {
    debug_assert_eq!(ts.len(), rows.len());
    let m = Mat {
        tint,
        layer: layer::GEAR,
    };
    let bottom = rows.len() - 1;
    for i in 0..bottom {
        for j in 0..N - 1 {
            let corner = |k: usize| {
                let row = if k & 2 != 0 { i } else { i + 1 };
                let col = if k & 4 != 0 { j + 1 } else { j };
                (row, col)
            };
            let c: [Vec3; 8] = std::array::from_fn(|k| {
                let (row, col) = corner(k);
                let (z, y, t) = rows[row][col];
                xf.transform_point3(Vec3::new(sign(k, 0) * t, y, z))
            });
            for (f, face) in HEXA_FACES.iter().enumerate() {
                // As [`Art::plate`]: the broad faces, and walls only round
                // the outline.
                let keep = match f {
                    0 | 1 => true,
                    2 => j + 2 == N && back_wall,
                    3 => j == 0,
                    4 => i == 0,
                    _ => i + 1 == bottom,
                };
                if !keep {
                    continue;
                }
                let first = art.mesh.vertices.len();
                art.quad(face.map(|k| c[k]), m);
                for v in &mut art.mesh.vertices[first..] {
                    let p = Vec3::from(v.position);
                    let k = face.iter().copied().find(|&k| c[k] == p).unwrap_or(face[0]);
                    let (row, col) = corner(k);
                    v.uv = rect.uv(ss[col], ts[row]);
                }
            }
        }
    }
}

/// Runs `f`, then lays the gear sheet over what it built corner by corner:
/// `at` gives a corner, from its place and its face's normal, a patch and
/// where in it (across, down), or `None` to leave the corner as it is.
pub(super) fn mapped(
    art: &mut Art,
    at: impl Fn(Vec3, Vec3) -> Option<(Rect, f32, f32)>,
    f: impl FnOnce(&mut Art),
) {
    let first = art.mesh.vertices.len();
    f(art);
    for v in &mut art.mesh.vertices[first..] {
        if let Some((rect, s, t)) = at(Vec3::from(v.position), Vec3::from(v.normal)) {
            v.uv = rect.uv(s, t);
            v.layer = layer::GEAR;
        }
    }
}

/// A grip from `y0` up to `y1` round the Y axis of `xf`, through the
/// `(y, radius)` of `profile`, smooth-shaded and bound in the gear sheet's
/// wound leather thong, tinted by `m`.
pub(super) fn bound_grip(
    art: &mut Art,
    xf: Affine3A,
    profile: &[(f32, f32)],
    sides: usize,
    m: Mat,
) {
    let (y0, y1) = (profile[0].0, profile[profile.len() - 1].0);
    // The patch holds a few whole turns of the thong, so lay it end to
    // end, a length at a time, about one turn per GRIP_PITCH.
    const GRIP_PITCH: f32 = 0.0145;
    let lengths = ((y1 - y0) / (GRIP_PITCH * GRIP_TURNS)).round().max(1.0) as usize;
    let radius = |y: f32| {
        let i = profile
            .windows(2)
            .position(|w| y <= w[1].0)
            .unwrap_or(profile.len() - 2);
        let ((ya, ra), (yb, rb)) = (profile[i], profile[i + 1]);
        ra + (rb - ra) * ((y - ya) / (yb - ya)).clamp(0.0, 1.0)
    };
    art.smooth(70.0, |art| {
        for k in 0..lengths {
            let lo = y0 + (y1 - y0) * k as f32 / lengths as f32;
            let hi = y0 + (y1 - y0) * (k + 1) as f32 / lengths as f32;
            let mut part = vec![(lo, radius(lo))];
            part.extend(
                profile
                    .iter()
                    .copied()
                    .filter(|&(y, _)| y > lo + 1e-4 && y < hi - 1e-4),
            );
            part.push((hi, radius(hi)));
            let (a, b) = (
                xf.transform_point3(Vec3::Y * lo),
                xf.transform_point3(Vec3::Y * hi),
            );
            art.wrapped(layer::GEAR, GRIP, a, b, Vec3::NEG_Z, TAU, |art| {
                art.lathe(xf, &part, sides, PI / sides as f32, m)
            });
        }
    });
}

/// A straight wrap from `y0` to `y1` round a haft lathed with `xf`.
pub(super) fn grip_wrap(art: &mut Art, xf: Affine3A, y0: f32, y1: f32, r: f32) {
    bound_grip(
        art,
        xf,
        &[
            (y0, r * 0.95),
            (y0 + 0.006, r),
            (y1 - 0.006, r),
            (y1, r * 0.95),
        ],
        8,
        SWORD_GRIP,
    );
}

/// A smooth-shaded, wood-grained turned haft round the Y axis of `xf`.
pub(super) fn turned(art: &mut Art, xf: Affine3A, profile: &[(f32, f32)], caps: bool, m: Mat) {
    art.smooth(60.0, |art| {
        art.with_grain(Vec3::Y, |art| {
            art.revolve(xf, profile, 8, PI / 8.0, caps, m)
        });
    });
}

/// Runs `f`, then lays the gear sheet over what it built as [`mapped`]
/// does, and takes the tint off every corner it lays a patch on: for
/// patches painted at their final colour.
pub(super) fn painted_over(
    art: &mut Art,
    at: impl Fn(Vec3, Vec3) -> Option<(Rect, f32, f32)>,
    f: impl FnOnce(&mut Art),
) {
    let first = art.mesh.vertices.len();
    mapped(art, at, f);
    for v in &mut art.mesh.vertices[first..] {
        if v.layer == layer::GEAR {
            v.tint = [1.0; 3];
        }
    }
}

/// `t` down a painted plate for each of its rows: its first column's
/// height, from the top row (0) to the bottom (1).
fn heights<const N: usize>(rows: &[[(f32, f32, f32); N]]) -> Vec<f32> {
    let (top, bottom) = (rows[0][0].1, rows[rows.len() - 1][0].1);
    rows.iter()
        .map(|r| (top - r[0].1) / (top - bottom))
        .collect()
}

// ---------------------------------------------------------------------------
// The sword.

/// A straight arming sword standing on its grip: grip centred on the
/// origin, blade up +Y, edges along Z and flats facing ±X. About 0.6 long.
/// `fine` adds the detail worth having when it fills the player's view.
pub(super) fn sword(art: &mut Art, steel: Mat, guard: Mat, grip: Mat, fine: bool) {
    // The blade from its point (t = 0) down to the shoulder (t = 1): half
    // width and the half thickness along the bevels' shoulders.
    const TIP: f32 = 0.505;
    const SHOULDER: f32 = 0.072;
    let y = |t: f32| TIP + (SHOULDER - TIP) * t;
    let section = |t: f32| -> (f32, f32) {
        let point = (t / 0.3).min(1.0);
        let w = 0.034 * (0.86 + 0.14 * t) * (1.0 - (1.0 - point).powi(2)).sqrt();
        (w, 0.0092 * (0.75 + 0.25 * t) * point.sqrt())
    };
    if fine {
        // Edges, bevel shoulders, the fuller's edges and its floor.
        let ts = [0.0, 0.1, 0.22, BLADE_FULLER, 0.55, 0.78, 1.0];
        let f = 2.0 * BLADE_FULLER_HALF;
        let b = 1.0 - 2.0 * BLADE_BEVEL;
        let rows: Vec<[(f32, f32, f32); 7]> = ts
            .iter()
            .map(|&t| {
                let (w, th) = section(t);
                let floor = if t > BLADE_FULLER { 0.55 } else { 1.0 };
                [
                    (-w, y(t), 0.0),
                    (-b * w, y(t), th),
                    (-f * w, y(t), th),
                    (0.0, y(t), th * floor),
                    (f * w, y(t), th),
                    (b * w, y(t), th),
                    (w, y(t), 0.0),
                ]
            })
            .collect();
        let ss = [
            0.0,
            BLADE_BEVEL,
            0.5 - BLADE_FULLER_HALF,
            0.5,
            0.5 + BLADE_FULLER_HALF,
            1.0 - BLADE_BEVEL,
            1.0,
        ];
        painted_plate(
            art,
            Affine3A::IDENTITY,
            &rows,
            ss,
            &ts,
            BLADE,
            steel.tint,
            false,
        );
    } else {
        let ts = [0.0, 0.2, 0.6, 1.0];
        let rows: Vec<[(f32, f32, f32); 3]> = ts
            .iter()
            .map(|&t| {
                let (w, th) = section(t);
                [(-w, y(t), 0.0), (0.0, y(t), th), (w, y(t), 0.0)]
            })
            .collect();
        painted_plate(
            art,
            Affine3A::IDENTITY,
            &rows,
            [0.0, 0.5, 1.0],
            &ts,
            BLADE,
            steel.tint,
            false,
        );
    }
    // A better sword's guard and pommel are of finer metal.
    let guard = art.fitting(guard);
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
    // Crossguard: a forged bar, round in section and swelling to knobbed
    // tips that curve up towards the blade.
    let path: Vec<(Vec3, f32, f32)> = [-1.0, -0.82, -0.45, 0.0, 0.45, 0.82, 1.0]
        .into_iter()
        .map(|u: f32| {
            let swell = 1.0 + 0.35 * smoothstep_f(0.6, 1.0, u.abs());
            (
                Vec3::new(0.0, 0.06 + 0.011 * u * u, 0.088 * u),
                0.0105 * swell,
                0.0085 * swell,
            )
        })
        .collect();
    art.smooth(65.0, |a| a.sweep(&path, 6, PI / 6.0, Vec3::Y, true, guard));
    // The block at the guard's middle, over the blade's shoulder.
    art.taper(
        Affine3A::IDENTITY,
        0.048,
        Vec2::new(0.0145, 0.02),
        0.078,
        Vec2::new(0.0125, 0.03),
        guard,
    );
    // Grip, bound and swelling a little in the middle.
    bound_grip(
        art,
        Affine3A::IDENTITY,
        &[
            (-0.054, 0.0145),
            (-0.03, 0.0172),
            (0.0, 0.018),
            (0.03, 0.0172),
            (0.05, 0.015),
        ],
        8,
        grip,
    );
    // Pommel: a turned wheel, and a little peen on its foot.
    art.smooth(70.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (-0.098, 0.0),
                (-0.096, 0.01),
                (-0.088, 0.02),
                (-0.075, 0.0235),
                (-0.063, 0.018),
                (-0.054, 0.011),
            ],
            8,
            PI / 8.0,
            guard,
        );
    });
    // An epic sword's stone is in the block of its guard, on either face;
    // a legendary one's maker has also written up its fuller.
    gems(art, 0.0, 0.0635, 0.0072);
    written(art, &[(0.0, 0.088), (0.0, 0.33)], 0.0062, 5);
}

/// Hermite ease, for shaping.
fn smoothstep_f(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------------------------------------------------------------------------
// The other weapons, all held like the sword: grip (the lower hand, for
// two-handed ones) on the origin, business end up +Y, striking edge towards
// -Z. And the things they shoot, flying along -Z, centred on the origin.

// Held things are seen by amber torchlight, so their tints lean a little
// cool, enough to keep wood and metal from going orange.

/// Ash hafts, warm and well handled.
pub(super) const HAFT: Mat = Mat::new(layer::WOOD, 0.75, 0.8, 0.95);
/// Forged heads, guards and pommels: dark iron, near neutral (the iron
/// finish carries its own brown).
pub(super) const HEAD: Mat = Mat::new(layer::IRON, 0.8, 0.79, 0.78);
/// Painted heads and bits on the gear sheet, which paints their dark
/// forged iron and bright ground edges itself.
pub(super) const BIT: Vec3 = Vec3::new(0.82, 0.84, 0.9);
/// Tarnished brass fittings, on the steel finish.
pub(super) const GOLD: Mat = Mat::new(layer::STEEL, 0.78, 0.6, 0.32);
/// Arcane crystal, frost blue: its blue runs high enough to stay blue in
/// shadow, as if it glowed, while red and green stay low enough that the
/// torch turns it pale frost rather than white.
pub(super) const CRYSTAL: Mat = Mat::new(layer::PLAIN, 0.3, 0.9, 5.0);

/// A bearded hatchet: an oval ash haft swelling to a knob at the butt, a
/// bound grip, and an iron head with a hooked beard and a honed edge.
/// About 0.56 long.
pub(super) fn axe(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.3));
    turned(
        art,
        oval,
        &[
            (-0.108, 0.0),
            (-0.106, 0.011),
            (-0.1, 0.0185),
            (-0.09, 0.0205),
            (-0.078, 0.0172),
            (0.3, 0.0155),
            (0.446, 0.0138),
            (0.449, 0.0),
        ],
        true,
        HAFT,
    );
    grip_wrap(art, oval, -0.07, 0.062, 0.0185);

    // The eye round the haft, a little waisted, and a short flat poll
    // behind it.
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.001)),
        0.333,
        Vec2::new(0.0185, 0.0245),
        0.442,
        Vec2::new(0.0172, 0.0235),
        metal,
    );
    art.cuboid(
        Vec3::new(0.0, 0.3875, 0.029),
        Vec3::new(0.0155, 0.034, 0.007),
        HEAD,
    );
    // The bit: the edge, the line where the bevel starts, and the cheek
    // at the eye, from the toe down round the beard.
    let rows = [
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
    ];
    let ts = heights(&rows);
    painted_plate(
        art,
        Affine3A::IDENTITY,
        &rows,
        [0.0, AXE_BEVEL, 1.0],
        &ts,
        AXE,
        BIT,
        true,
    );
    // The stone is in the eye, and the maker's letters along the cheek.
    gems(art, -0.001, 0.3875, 0.0086);
    written(art, &[(-0.027, 0.3875), (-0.118, 0.386)], 0.0105, 4);
}

/// A flanged mace: a bound grip with an iron pommel, a short ash haft and
/// an iron collar under a head of six pointed flanges, their edges ground
/// bright, round a spiked core. About 0.58 long.
pub(super) fn mace(art: &mut Art) {
    let metal = art.fitting(HEAD);
    art.smooth(70.0, |a| {
        a.ball(
            Vec3::new(0.0, -0.08, 0.0),
            Vec3::new(0.022, 0.019, 0.022),
            8,
            4,
            metal,
        );
    });
    bound_grip(
        art,
        Affine3A::IDENTITY,
        &[(-0.068, 0.015), (0.0, 0.0165), (0.062, 0.015)],
        8,
        SWORD_GRIP,
    );
    turned(
        art,
        Affine3A::IDENTITY,
        &[(0.06, 0.0145), (0.25, 0.0138)],
        false,
        HAFT,
    );
    art.lathe(
        Affine3A::IDENTITY,
        &[
            (0.242, 0.0165),
            (0.252, 0.0185),
            (0.264, 0.0185),
            (0.272, 0.017),
        ],
        8,
        PI / 8.0,
        metal,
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
    let rows = [
        [(-0.02, 0.445, 0.0025), (-0.011, 0.43, 0.0075)],
        [(-0.066, 0.41, 0.004), (-0.011, 0.405, 0.01)],
        [(-0.047, 0.385, 0.004), (-0.011, 0.385, 0.01)],
        [(-0.056, 0.335, 0.004), (-0.011, 0.335, 0.01)],
        [(-0.02, 0.282, 0.0025), (-0.011, 0.282, 0.0075)],
    ];
    let ts = heights(&rows);
    for k in 0..6 {
        painted_plate(
            art,
            Affine3A::from_rotation_y(TAU * k as f32 / 6.0),
            &rows,
            // Only a worn sliver of the ground edge: flanges are blunt.
            [AXE_BEVEL - 0.05, 1.0],
            &ts,
            AXE,
            BIT,
            false,
        );
    }
    // The stone is in the collar, and the letters are up the haft to it.
    gems(art, 0.0, 0.2575, 0.0072);
    written(art, &[(0.0, 0.07), (0.0, 0.236)], 0.0095, 6);
}

/// A double-bitted greataxe: a long ash haft with an iron butt, a bound
/// grip for the lower hand, and two great crescent bits on iron langets
/// under a spike. About 0.9 long.
pub(super) fn greataxe(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.25));
    art.smooth(60.0, |a| {
        a.lathe(
            oval,
            &[
                (-0.218, 0.0),
                (-0.216, 0.014),
                (-0.21, 0.02),
                (-0.17, 0.019),
            ],
            8,
            PI / 8.0,
            metal,
        );
    });
    turned(art, oval, &[(-0.18, 0.018), (0.58, 0.0165)], false, HAFT);
    grip_wrap(art, oval, -0.075, 0.075, 0.0195);

    // The eye, the langets strapping it to the haft, and the spike on top.
    art.cuboid(
        Vec3::new(0.0, 0.5125, 0.0),
        Vec3::new(0.025, 0.0725, 0.032),
        metal,
    );
    art.mirrored(|a| {
        a.block(
            Vec3::new(0.0145, 0.36, -0.007),
            Vec3::new(0.0195, 0.445, 0.007),
            metal,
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
    let rows = [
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
    ];
    let ts = heights(&rows);
    for turn in [0.0, PI] {
        painted_plate(
            art,
            Affine3A::from_rotation_y(turn),
            &rows,
            [0.0, AXE_BEVEL, 1.0],
            &ts,
            AXE,
            BIT,
            true,
        );
    }
    // The stone is in the eye, and a thread runs up inside each bevel.
    gems(art, 0.0, 0.5125, 0.0128);
    for side in [-1.0, 1.0] {
        let line = [
            (side * 0.15, 0.435),
            (side * 0.154, 0.47),
            (side * 0.155, 0.51),
            (side * 0.154, 0.55),
            (side * 0.15, 0.585),
        ];
        written(art, &line, 0.0118, 0);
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
    art.smooth(70.0, |a| {
        a.with_grain(Vec3::Y, |a| a.sweep(&path, 8, PI / 8.0, Vec3::Z, true, yew));
    });

    // The grip, bound in leather and bulging forward.
    bound_grip(
        art,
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
        8,
        SWORD_GRIP,
    );

    // Horn nocks capping the tips, and the string between them.
    for s in [-1.0, 1.0] {
        let at = |y: f32| Vec3::new(0.0, s * y, bend(y));
        let dir = (at(0.4) - at(0.37)).normalize();
        art.smooth(70.0, |a| {
            a.cone(at(0.372), at(0.372) + dir * 0.036, 0.0068, 6, horn)
        });
    }
    let z = bend(0.38) + 0.0045;
    art.beam(
        Vec3::new(0.0, -0.382, z),
        Vec3::new(0.0, 0.382, z),
        Vec2::splat(0.0016),
        Vec2::splat(0.0016),
        string,
    );
    // A better bow's grip is held in a collar at either end, the upper one
    // with a stone in it, and a legendary one is lettered up both limbs.
    grip_collars(
        art,
        [
            (0.056, 0.001, 0.015, 0.018),
            (0.064, 0.0015, 0.0168, 0.0185),
            (0.082, 0.0038, 0.0142, 0.0135),
        ],
    );
    stones(art, Vec3::new(0.0146, 0.0715, 0.0025), 0.0056);
    for s in [-1.0, 1.0] {
        let at = |y: f32| (Vec3::new(0.0, s * y, bend(y)), 0.924 * size(y).0);
        letters(art, at(0.1), at(0.192), 0.0095, 5);
    }
}

/// A mage's staff: a gnarled, knotted shaft with an iron butt and a bound
/// grip for the lower hand, splitting at the top into four roots that
/// clutch a glowing crystal. About 1.05 long.
pub(super) fn staff(art: &mut Art) {
    let shoe = art.fitting(HEAD);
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
    art.smooth(75.0, |a| {
        a.with_grain(Vec3::Y, |a| a.sweep(&path, 7, 0.0, Vec3::Z, true, wood));
    });
    art.lathe(
        Affine3A::IDENTITY,
        &[(-0.25, 0.016), (-0.2, 0.0228)],
        8,
        PI / 8.0,
        shoe,
    );
    grip_wrap(art, Affine3A::IDENTITY, -0.07, 0.07, 0.0225);

    // Four roots on the diagonals, curling over the crystal.
    for k in 0..4 {
        let a = PI / 4.0 + k as f32 * PI / 2.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let curl = Vec3::new(a.cos(), 0.0, a.sin());
        let p = |r: f32, y: f32, c: f32| out * r + Vec3::Y * y + curl * c;
        art.smooth(80.0, |art| {
            art.with_grain(Vec3::Y, |a| {
                a.sweep(
                    &[
                        (p(0.014, 0.62, 0.0), 0.012, 0.012),
                        (p(0.038, 0.665, 0.0), 0.0098, 0.0098),
                        (p(0.05, 0.718, 0.005), 0.0078, 0.0078),
                        (p(0.038, 0.772, 0.011), 0.0055, 0.0055),
                        (p(0.014, 0.808, 0.016), 0.0, 0.0),
                    ],
                    4,
                    0.0,
                    Vec3::Z,
                    true,
                    root,
                );
            });
        });
    }
    cut_crystal(
        art,
        Affine3A::IDENTITY,
        &[(0.652, 0.0), (0.712, 0.037), (0.75, 0.034), (0.855, 0.0)],
        6,
        PI / 6.0,
    );
    crystal_pin(art, Vec3::Y * 0.652, Vec3::Y * 0.855, 0.036);
    // A better staff has a ring of its shoe's metal under the roots, and a
    // legendary one its maker's letters up the shaft.
    fine_band(art, 0.583, 0.603, 0.0258);
    letters(
        art,
        (Vec3::new(0.0032, 0.228, -0.0014), 0.0189),
        (Vec3::new(-0.0065, 0.326, 0.0057), 0.0184),
        0.0105,
        5,
    );
}

/// A bone wand: a brass pommel, a bound grip, a tapering carved bone rod
/// and a brass cup holding a small glowing crystal. About 0.39 long.
pub(super) fn wand(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let bone = Mat::new(layer::BONE, 0.8, 0.74, 0.62);
    let id = Affine3A::IDENTITY;
    art.smooth(55.0, |a| {
        a.lathe(
            id,
            &[
                (-0.076, 0.0),
                (-0.074, 0.006),
                (-0.07, 0.0088),
                (-0.058, 0.0095),
                (-0.052, 0.0072),
            ],
            8,
            PI / 8.0,
            brass,
        );
    });
    bound_grip(
        art,
        id,
        &[(-0.054, 0.0078), (0.0, 0.0088), (0.056, 0.0078)],
        8,
        SWORD_GRIP,
    );
    art.smooth(45.0, |a| {
        a.lathe(
            id,
            &[
                (0.054, 0.0088),
                (0.057, 0.0096),
                (0.063, 0.0096),
                (0.066, 0.0088),
            ],
            8,
            PI / 8.0,
            brass,
        );
    });
    art.smooth(70.0, |a| {
        a.revolve(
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
            8,
            PI / 8.0,
            false,
            bone,
        );
    });
    // The cup and three little claws round the crystal.
    art.smooth(55.0, |a| {
        a.lathe(id, &[(0.244, 0.0046), (0.257, 0.0075)], 8, PI / 8.0, brass);
    });
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        art.cone(
            out * 0.0068 + Vec3::Y * 0.255,
            out * 0.0055 + Vec3::Y * 0.281,
            0.0022,
            3,
            brass,
        );
    }
    cut_crystal(
        art,
        id,
        &[(0.252, 0.0), (0.276, 0.0105), (0.315, 0.0)],
        6,
        0.0,
    );
    crystal_pin(art, Vec3::Y * 0.252, Vec3::Y * 0.315, 0.0105);
    // A legendary wand is lettered up the rod, between its two beads.
    letters(
        art,
        (Vec3::Y * 0.113, 0.0055),
        (Vec3::Y * 0.166, 0.005),
        0.0054,
        5,
    );
}

// ---------------------------------------------------------------------------
// What makes the poles, the bows and the casters' things finer
// ([`super::finery`]), for the plain ones here and their forms.

/// How bright each facet of a caster's crystal is as it goes round, so that
/// a glowing one still shows it was cut.
const FACETS: [f32; 6] = [1.0, 0.72, 0.9, 0.64, 0.96, 0.78];

/// A caster's crystal, turned through `profile` from its foot to its tip:
/// frost blue ([`CRYSTAL`]), and on an epic or a legendary thing, whose cut
/// stone it is, glowing, brighter from facet to facet and towards the tip.
pub(super) fn cut_crystal(
    art: &mut Art,
    xf: Affine3A,
    profile: &[(f32, f32)],
    sides: usize,
    phase: f32,
) {
    if !art.jewelled() {
        art.revolve(xf, profile, sides, phase, false, CRYSTAL);
        return;
    }
    let corner = |(y, r): (f32, f32), k: usize| {
        let a = phase + TAU * k as f32 / sides as f32;
        xf.transform_point3(Vec3::new(r * a.sin(), y, -r * a.cos()))
    };
    let last = (profile.len() - 2).max(1) as f32;
    for (i, w) in profile.windows(2).enumerate() {
        let high = 0.62 + 0.38 * i as f32 / last;
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            art.quad(
                [
                    corner(w[0], k1),
                    corner(w[0], k),
                    corner(w[1], k),
                    corner(w[1], k1),
                ],
                glows(high * FACETS[(k + i) % FACETS.len()]),
            );
        }
    }
}

/// The pin of metal a glowing crystal is grown on, hidden in it from its
/// foot to its tip: what glows is drawn apart from the thing itself, which
/// without its pin would end where its crystal begins. For the ones whose
/// crystal is their very tip.
pub(super) fn crystal_pin(art: &mut Art, foot: Vec3, tip: Vec3, r: f32) {
    if !art.jewelled() {
        return;
    }
    let m = art.fitting(HEAD);
    art.revolve(
        along(foot, tip, 1.0, 1.0),
        &[(0.03, 0.0), (0.36, 0.55 * r), (1.0, 0.0)],
        3,
        0.0,
        false,
        m,
    );
}

/// A band more round the haft than a plain thing has, from `y0` to `y1` and
/// `r` out, of the fitting metal: a rare thing's, or a better one's.
pub(super) fn fine_band(art: &mut Art, y0: f32, y1: f32, r: f32) {
    if !art.fine(Rarity::Rare) {
        return;
    }
    let m = art.fitting(HEAD);
    art.smooth(40.0, |a| {
        a.revolve(
            Affine3A::IDENTITY,
            &[(y0, 0.92 * r), ((y0 + y1) / 2.0, 1.03 * r), (y1, 0.92 * r)],
            8,
            PI / 8.0,
            false,
            m,
        );
    });
}

/// The collars a rare bow's grip, or a better one's, is held in: one round
/// each limb through `rings`, `(how far out, how far back, half width, half
/// depth)` from the grip outward.
pub(super) fn grip_collars(art: &mut Art, rings: [(f32, f32, f32, f32); 3]) {
    if !art.fine(Rarity::Rare) {
        return;
    }
    let m = art.fitting(HEAD);
    for s in [-1.0f32, 1.0] {
        let path = rings.map(|(y, z, rx, rz)| (Vec3::new(0.0, s * y, z), rx, rz));
        art.smooth(50.0, |a| a.sweep(&path, 8, PI / 8.0, Vec3::Z, false, m));
    }
}

/// A stone standing out along `out` as [`stone`] sets one, but straight in
/// the fitting metal under it, with only a thin rim round it if `rimmed`:
/// for what has few triangles to spare. The rim takes twelve and the stone
/// none, for all of it glows.
pub(super) fn set_stone(art: &mut Art, at: Vec3, out: Vec3, r: f32, rimmed: bool) {
    if !art.jewelled() {
        return;
    }
    let out = out.normalize();
    let xf = along(at - out * 0.3 * r, at + out * 0.7 * r, r, r);
    if rimmed {
        let rim = art.fitting(GOLD);
        art.revolve(xf, &[(0.0, 1.4), (0.46, 1.02)], 6, 0.0, false, rim);
    }
    for (lo, hi, k) in [
        ((0.22, 1.0), (0.82, 0.58), 0.7),
        ((0.82, 0.58), (0.82, 0.0), 1.0),
    ] {
        art.revolve(xf, &[lo, hi], 6, 0.0, false, glows(k));
    }
}

/// [`set_stone`] on either side of a thing, `at` and across from it.
pub(super) fn set_stones(art: &mut Art, at: Vec3, r: f32, rimmed: bool) {
    for side in [-1.0f32, 1.0] {
        let p = Vec3::new(side * at.x, at.y, at.z);
        set_stone(art, p, Vec3::X * side, r, rimmed);
    }
}

/// A legendary thing's letters up either side of a haft, a limb or a stock:
/// `count` of them, `size` across, along its middle line from `a` towards
/// `b`, each end given with how far out to +-X its side is there.
pub(super) fn letters(art: &mut Art, a: (Vec3, f32), b: (Vec3, f32), size: f32, count: usize) {
    for side in [-1.0f32, 1.0] {
        let at = |(p, x): (Vec3, f32)| p + Vec3::X * (side * x);
        runes(art, at(a), at(b) - at(a), Vec3::X * side, size, count, 0.8);
    }
}

/// A legendary thing's thread of inlay along either side of it, `wide`
/// across, through `path`, given as [`letters`]' ends are.
pub(super) fn thread(art: &mut Art, path: &[(Vec3, f32)], wide: f32) {
    for side in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = path
            .iter()
            .map(|&(p, x)| p + Vec3::X * (side * x))
            .collect();
        inlay(art, &line, Vec3::X * side, wide, 0.7);
    }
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

    art.smooth(80.0, |a| {
        a.with_grain(Vec3::Z, |a| {
            a.tube(
                Vec3::new(0.0, 0.0, 0.215),
                Vec3::new(0.0, 0.0, -0.172),
                r,
                r,
                5,
                shaft,
            );
        });
    });
    art.limb(
        Vec3::new(0.0, 0.0, -0.15),
        Vec3::new(0.0, 0.0, -0.175),
        0.0056,
        0.0058,
        5,
        HEAD,
    );
    // A flat broadhead, broad up and down and thin side to side, its two
    // edges ground to nothing: modelled pointing up and turned to fly
    // along -Z.
    art.plate(
        Affine3A::from_rotation_translation(
            Quat::from_rotation_x(-PI / 2.0),
            Vec3::new(0.0, 0.0, -0.172),
        ),
        &[
            [(0.0, 0.063, 0.0), (0.0, 0.063, 0.0), (0.0, 0.063, 0.0)],
            [
                (-0.0135, 0.022, 0.0),
                (0.0, 0.022, 0.0026),
                (0.0135, 0.022, 0.0),
            ],
            [(-0.005, 0.0, 0.0), (0.0, 0.0, 0.0028), (0.005, 0.0, 0.0)],
        ],
        &[HEAD, HEAD],
        false,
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
    // The tail, dimming as it thins: smooth, so it reads as light.
    art.smooth(80.0, |art| {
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
    });
    // Baked shading: lighter facing up and to the right, so the facets
    // read without a light.
    art.bake(first, |n, _| 0.85 + 0.3 * n.y + 0.12 * n.x);
}

/// A monk's quarterstaff: a long plain haft, shod in iron at both ends,
/// bound where the two hands hold it. Standing on its lower grip, a fifth
/// of the way up: grip on the origin, the long end up +Y. About 1.17 long.
pub(super) fn quarterstaff(art: &mut Art) {
    let shoe = art.fitting(HEAD);
    let id = Affine3A::IDENTITY;
    let ash = Mat::new(layer::WOOD, 0.82, 0.7, 0.58);
    turned(art, id, &[(-0.2, 0.0165), (0.87, 0.0165)], false, ash);
    // The iron shoes, a little proud of the wood.
    art.smooth(60.0, |a| {
        a.lathe(
            id,
            &[
                (-0.25, 0.0),
                (-0.248, 0.011),
                (-0.24, 0.0185),
                (-0.19, 0.0185),
                (-0.185, 0.0168),
            ],
            8,
            PI / 8.0,
            shoe,
        );
        a.lathe(
            id,
            &[
                (0.86, 0.0168),
                (0.865, 0.0185),
                (0.915, 0.0185),
                (0.923, 0.011),
                (0.925, 0.0),
            ],
            8,
            PI / 8.0,
            shoe,
        );
    });
    // Where the hands go: the lower at the origin, the upper a forearm on.
    grip_wrap(art, id, -0.07, 0.07, 0.0185);
    grip_wrap(art, id, 0.3, 0.4, 0.0185);
    // A better staff is banded inside its shoes, with a stone in the upper
    // one; a legendary one is lettered above the hands.
    fine_band(art, 0.822, 0.841, 0.02);
    fine_band(art, -0.166, -0.147, 0.02);
    stones(art, Vec3::new(0.0172, 0.89, 0.0), 0.0078);
    letters(
        art,
        (Vec3::Y * 0.409, 0.01535),
        (Vec3::Y * 0.54, 0.01535),
        0.0115,
        6,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::WeaponKind;

    /// Vertices of `mesh` painted from `rect` of the gear sheet.
    fn painted(mesh: &MeshData, rect: Rect) -> Vec<Vertex> {
        let [u0, v0] = rect.uv(0.0, 0.0);
        let [u1, v1] = rect.uv(1.0, 1.0);
        mesh.vertices
            .iter()
            .filter(|v| v.layer == layer::GEAR)
            .filter(|v| (u0..=u1).contains(&v.uv[0]) && (v0..=v1).contains(&v.uv[1]))
            .copied()
            .collect()
    }

    #[test]
    fn painted_edges_lie_on_the_modelled_edges() {
        // Every corner of the sword's blade on the gear sheet's edge
        // columns is on the blade's edge (no thickness), and every corner
        // on its middle is thickest.
        let mut art = Art::new(SWORD_DENSITY);
        sword(&mut art, SWORD_STEEL, SWORD_GUARD, SWORD_GRIP, true);
        let blade = painted(&art.mesh, BLADE);
        assert!(blade.len() > 50);
        let left = BLADE.uv(0.0, 0.0)[0];
        for v in &blade {
            if (v.uv[0] - left).abs() < 1e-5 {
                assert!(v.position[0].abs() < 1e-5, "edge at {:?}", v.position);
            }
        }
        // The axe's ground bevel is out at its edge, in front.
        let axe = build(Model::Axe);
        let bevel: Vec<Vertex> = painted(&axe, AXE)
            .into_iter()
            .filter(|v| v.uv[0] < AXE.uv(AXE_BEVEL, 0.0)[0] + 1e-5)
            .collect();
        assert!(!bevel.is_empty());
        let z = bevel.iter().map(|v| v.position[2]).sum::<f32>() / bevel.len() as f32;
        assert!(z < -0.1, "bevel at z {z}");
    }

    #[test]
    fn grips_are_bound_and_round() {
        // Each held weapon's grip at the origin wears the wound thong, and
        // is smooth-shaded: the corners of each of its faces lean their
        // own ways, as on a rounded form, rather than sharing one normal.
        let [u0, v0] = GRIP.uv(0.0, 0.0);
        let [u1, v1] = GRIP.uv(1.0, 1.0);
        let on_grip = |v: &Vertex| {
            v.layer == layer::GEAR && (u0..=u1).contains(&v.uv[0]) && (v0..=v1).contains(&v.uv[1])
        };
        for m in WeaponKind::ALL.map(|k| k.def().model) {
            let mesh = build(m);
            let (mut faces, mut rounded) = (0, 0);
            for t in mesh.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]);
                if !(on_grip(&a) && on_grip(&b) && on_grip(&c)) || a.normal[1].abs() > 0.5 {
                    continue;
                }
                faces += 1;
                let n = [a, b, c].map(|v| Vec3::from(v.normal));
                if n[0].dot(n[1]) < 0.999 || n[0].dot(n[2]) < 0.999 {
                    rounded += 1;
                }
            }
            assert!(faces >= 16, "{} has no bound grip ({faces})", m.name());
            assert!(
                rounded == faces,
                "{}: {rounded} of {faces} rounded",
                m.name()
            );
        }
    }
}
