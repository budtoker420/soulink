//! Trinkets: small things carried for luck, for comfort or for no reason
//! anyone will give. No two share a shape.

use super::bench::*;
use super::*;
use crate::textures::regalia::{CARVING, DIAL, FUR, RUNES, WINDING};

const STOOD: IconView = IconView::new(24.0, 16.0, 0.0);

pub(super) fn work(base: Base) -> Work {
    match base {
        Base::Charm => Work::new(charm, Pose::Laid, IconView::new(8.0, 68.0, 0.0)).lit(charm_stone),
        Base::Relic => {
            Work::new(relic, Pose::Laid, IconView::new(14.0, 58.0, 42.0)).lit(relic_stone)
        }
        Base::Fetish => {
            Work::new(fetish, Pose::Laid, IconView::new(8.0, 70.0, 0.0)).lit(fetish_heart)
        }
        Base::Bauble => Work::new(bauble, Pose::Stood, STOOD).lit(bauble_heart),
        Base::Totem => {
            Work::new(totem, Pose::Stood, IconView::new(26.0, 12.0, 0.0)).lit(totem_eyes)
        }
        Base::Harefoot => {
            Work::new(harefoot, Pose::Laid, IconView::new(20.0, 62.0, 24.0)).lit(harefoot_stone)
        }
        Base::Knucklebones => Work::new(knucklebones, Pose::Stood, IconView::new(12.0, 48.0, 0.0))
            .lit(knucklebones_mark),
        Base::Whistle => {
            Work::new(whistle, Pose::Laid, IconView::new(16.0, 60.0, 46.0)).lit(whistle_ring)
        }
        Base::Vial => Work::new(vial, Pose::Stood, STOOD).lit(vial_draught),
        Base::Compass => {
            Work::new(compass, Pose::Stood, IconView::new(24.0, 48.0, 0.0)).lit(compass_needle)
        }
        Base::Dice => Work::new(dice, Pose::Stood, IconView::new(10.0, 38.0, 0.0)).lit(dice_pips),
        Base::Key => Work::new(key, Pose::Laid, IconView::new(10.0, 72.0, 40.0)).lit(key_stone),
        _ => Work::new(idol, Pose::Stood, STOOD).lit(idol_eyes),
    }
}

/// Green-black stone, as old idols are cut from.
const BASALT: Mat = Mat::new(layer::RAMPART, 0.5, 0.58, 0.48);
const BASALT_DARK: Mat = Mat::new(layer::RAMPART, 0.3, 0.36, 0.3);

/// A squat stone god sitting on its block with its hands on its knees: a
/// great square head under a stepped headdress, a broad flat nose, a slab
/// of a mouth.
fn idol(art: &mut Art) {
    let id = Affine3A::IDENTITY;
    art.taper(
        id,
        0.0,
        Vec2::new(0.068, 0.056),
        0.03,
        Vec2::new(0.062, 0.05),
        BASALT_DARK,
    );
    // Belly and back.
    art.smooth(35.0, |a| {
        a.lathe(
            Affine3A::from_scale_rotation_translation(
                Vec3::new(1.0, 1.0, 0.8),
                Quat::IDENTITY,
                Vec3::new(0.0, 0.0, 0.006),
            ),
            &[
                (0.03, 0.05),
                (0.05, 0.056),
                (0.08, 0.05),
                (0.105, 0.046),
                (0.118, 0.03),
            ],
            8,
            PI / 8.0,
            BASALT,
        );
    });
    art.mirrored(|a| {
        // Knees drawn up, shins down to square feet.
        a.taper(
            Affine3A::from_translation(Vec3::new(0.034, 0.0, -0.038)),
            0.03,
            Vec2::new(0.015, 0.014),
            0.068,
            Vec2::new(0.019, 0.018),
            BASALT,
        );
        a.block(
            Vec3::new(0.018, 0.03, -0.062),
            Vec3::new(0.052, 0.042, -0.034),
            BASALT_DARK,
        );
        // Arms from the shoulder, elbow out, hand on the knee.
        for (p, q, h0, h1) in [
            (
                Vec3::new(0.046, 0.108, 0.002),
                Vec3::new(0.066, 0.066, -0.006),
                0.0145,
                0.012,
            ),
            (
                Vec3::new(0.066, 0.07, -0.006),
                Vec3::new(0.04, 0.072, -0.05),
                0.012,
                0.0115,
            ),
        ] {
            a.beam(p, q, Vec2::splat(h0), Vec2::splat(h1), BASALT);
        }
    });
    // The head: wider at the jaw than the brow, set straight on the
    // shoulders.
    let head = Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.008));
    art.taper(
        head,
        0.112,
        Vec2::new(0.046, 0.036),
        0.182,
        Vec2::new(0.04, 0.032),
        BASALT,
    );
    art.taper(
        head,
        0.17,
        Vec2::new(0.047, 0.041),
        0.183,
        Vec2::new(0.047, 0.041),
        BASALT_DARK,
    );
    art.taper(
        head,
        0.183,
        Vec2::new(0.05, 0.035),
        0.202,
        Vec2::new(0.052, 0.036),
        BASALT,
    );
    art.taper(
        head,
        0.202,
        Vec2::new(0.033, 0.026),
        0.222,
        Vec2::new(0.026, 0.02),
        BASALT,
    );
    let z = -0.044;
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, z)),
        0.142,
        Vec2::new(0.013, 0.011),
        0.172,
        Vec2::new(0.006, 0.005),
        BASALT,
    );
    art.block(
        Vec3::new(-0.027, 0.12, z - 0.006),
        Vec3::new(0.027, 0.136, z + 0.008),
        BASALT_DARK,
    );
    for x in [-0.018, -0.006, 0.006, 0.018] {
        art.block(
            Vec3::new(x - 0.0045, 0.123, z - 0.0085),
            Vec3::new(x + 0.0045, 0.133, z - 0.004),
            IVORY,
        );
    }
    art.mirrored(|a| {
        front_poly(
            a,
            z - 0.0002,
            &[
                (0.011, 0.147),
                (0.034, 0.147),
                (0.034, 0.167),
                (0.011, 0.167),
            ],
            SOCKET,
        );
        a.block(
            Vec3::new(0.044, 0.132, -0.022),
            Vec3::new(0.053, 0.166, 0.004),
            BASALT_DARK,
        );
    });
}

fn idol_eyes(art: &mut Art) {
    art.mirrored(|a| {
        cabochon(
            a,
            Vec3::new(0.0225, 0.157, -0.043),
            0.0095,
            0.0065,
            0.0055,
            LIGHT,
        )
    });
}

/// A luck charm: a sickle moon of silver on a short loop of cord, a stone
/// held between its horns and two little stars swinging under it.
fn charm(art: &mut Art) {
    // The moon, its back to the viewer's left, as two arcs meeting in points.
    let n = 12;
    let (r, half) = (0.062, 2.35f32);
    let path: Vec<(Vec3, f32, f32)> = (0..=n)
        .map(|k| {
            let v = k as f32 / n as f32;
            let a = -half + 2.0 * half * v;
            // Nothing at all at its two points.
            let w = if k == 0 || k == n {
                0.0
            } else {
                (PI * v).sin()
            };
            let r = r - 0.008 * w;
            (
                Vec3::new(r * a.cos(), r * a.sin() * 0.98, 0.0),
                0.0195 * w.max(0.0).powf(0.8),
                0.0075 * w.max(0.0).powf(0.6),
            )
        })
        .collect();
    art.smooth(50.0, |a| a.sweep(&path, 6, 0.0, Vec3::Z, false, SILVER));
    // The cord loop, through an eye at the top of it.
    let eye = Vec3::new(0.02, 0.066, 0.0);
    art.transformed(
        Affine3A::from_translation(eye) * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0095), 0.0032, 8, 4, SILVER),
    );
    let loop_of: Vec<(Vec3, f32, f32)> = (0..12)
        .map(|k| {
            let a = TAU * k as f32 / 12.0;
            (
                eye + Vec3::new(0.024 * a.sin(), 0.042 - 0.04 * a.cos(), -0.004 * a.cos()),
                0.004,
                0.004,
            )
        })
        .collect();
    art.smooth(80.0, |a| {
        hoop_of(
            a,
            &loop_of,
            5,
            0.0,
            Vec3::Z,
            Mat::new(layer::CLOTH, 0.45, 0.12, 0.08),
        )
    });
    // The stone's setting, hung from the upper horn.
    let at = CHARM_STONE;
    collet(art, at + Vec3::Z * 0.006, Vec3::NEG_Z, 0.0155, 0.01, SILVER);
    chain(
        art,
        &[
            Vec3::new(-0.03, 0.045, 0.0),
            Vec3::new(-0.026, 0.034, 0.0),
            Vec3::new(-0.02, 0.022, 0.0),
        ],
        0.0045,
        SILVER,
    );
    // Two stars under it on links.
    for (x, top, long) in [(0.03f32, -0.045f32, 0.03f32), (-0.008, -0.058, 0.026)] {
        let from = Vec3::new(x, top, 0.0);
        let end = from - Vec3::Y * long;
        chain(art, &[from, from.lerp(end, 0.5), end], 0.004, SILVER);
        let c = end - Vec3::Y * 0.012;
        for k in 0..5 {
            let a = TAU * k as f32 / 5.0;
            let out = Vec3::new(a.sin(), a.cos(), 0.0);
            art.lathe(
                along(c - out * 0.002, c + out * 0.0165, 0.0062, 0.0042),
                &[(0.0, 1.0), (1.0, 0.0)],
                4,
                0.0,
                BRASS,
            );
        }
    }
}

const CHARM_STONE: Vec3 = Vec3::new(-0.012, 0.002, -0.002);

fn charm_stone(art: &mut Art) {
    cabochon(
        art,
        CHARM_STONE + Vec3::NEG_Z * 0.002,
        0.0175,
        0.0175,
        0.012,
        LIGHT,
    );
}

/// A saint's shin bone, wound in stained linen where it broke, capped at
/// both ends in gilt and tagged with a strip of writing.
fn relic(art: &mut Art) {
    let (foot, head) = (-0.12f32, 0.12f32);
    let bone = |y: f32, r: f32| (Vec3::new(0.006 * (y * 14.0).sin(), y, 0.0), r, 0.92 * r);
    art.smooth(70.0, |a| {
        a.sweep(
            &[
                bone(foot, 0.018),
                bone(-0.06, 0.0125),
                bone(0.06, 0.0125),
                bone(head, 0.018),
            ],
            8,
            0.0,
            Vec3::Z,
            true,
            IVORY,
        );
    });
    // Knobs of the joints, past the caps.
    for (y, s) in [(foot - 0.01, -1.0f32), (head + 0.01, 1.0)] {
        for x in [0.011, -0.011] {
            art.smooth(80.0, |a| {
                a.ball(
                    Vec3::new(x, y + s * 0.012, 0.0),
                    Vec3::new(0.0145, 0.0155, 0.0135),
                    6,
                    3,
                    IVORY,
                );
            });
        }
        // The gilt cap: two mouldings and a pierced edge.
        art.smooth(45.0, |a| {
            a.lathe(
                Affine3A::from_translation(Vec3::Y * y)
                    * Affine3A::from_scale(Vec3::new(1.0, s.abs(), 1.0)),
                &[
                    (-0.017, 0.0205),
                    (-0.012, 0.0235),
                    (0.006, 0.0205),
                    (0.011, 0.0235),
                    (0.016, 0.0205),
                ],
                8,
                0.0,
                BRASS,
            );
        });
    }
    // The linen, wound over the middle of it.
    art.wrapped(
        layer::REGALIA,
        WINDING,
        Vec3::Y * -0.05,
        Vec3::Y * 0.05,
        Vec3::NEG_Z,
        TAU / 2.0,
        |a| {
            a.smooth(70.0, |a| {
                a.lathe(
                    Affine3A::IDENTITY,
                    &[
                        (-0.05, 0.0165),
                        (-0.03, 0.0195),
                        (0.028, 0.02),
                        (0.05, 0.0165),
                    ],
                    9,
                    0.0,
                    PATCH,
                );
            });
        },
    );
    // A gilt band over the linen carries the stone.
    upright(
        art,
        0.0,
        0.0,
        &[(-0.0125, 0.0215), (0.0, 0.0245), (0.0125, 0.0215)],
        9,
        BRASS,
    );
    collet(
        art,
        Vec3::new(0.0, 0.0, -0.0205),
        Vec3::NEG_Z,
        0.0125,
        0.009,
        BRASS,
    );
    // The tag, on its thread.
    let slip = Mat::new(layer::BONE, 0.85, 0.72, 0.5);
    cord(
        art,
        &[
            Vec3::new(0.016, -0.034, -0.014),
            Vec3::new(0.034, -0.044, -0.004),
            Vec3::new(0.044, -0.056, 0.004),
        ],
        0.0022,
        3,
        CORD,
    );
    art.sheet(
        &[
            Vec3::new(0.036, -0.05, 0.002),
            Vec3::new(0.034, -0.1, 0.008),
            Vec3::new(0.056, -0.102, 0.008),
            Vec3::new(0.055, -0.052, 0.002),
        ],
        slip,
        slip,
    );
    for y in [-0.066, -0.08] {
        art.sheet(
            &[
                Vec3::new(0.039, y, 0.0028),
                Vec3::new(0.0385, y - 0.0028, 0.0032),
                Vec3::new(0.0525, y - 0.0028, 0.0032),
                Vec3::new(0.052, y, 0.0028),
            ],
            DARK_HIDE,
            DARK_HIDE,
        );
    }
}

fn relic_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.0, 0.0, -0.0275),
        0.0135,
        0.0135,
        0.009,
        LIGHT,
    );
}

/// A doll of sticks and straw somebody tied for harm: two sticks crossed
/// and lashed, a sacking head with stitched eyes, a straw skirt, and three
/// barred feathers in its crown.
fn fetish(art: &mut Art) {
    let straw = Mat::new(layer::WOOD, 1.15, 0.92, 0.55);
    let sacking = Mat::new(layer::CLOTH, 0.62, 0.47, 0.29);
    let twig = Mat::new(layer::WOOD, 0.62, 0.47, 0.36);
    art.with_grain(Vec3::Y, |a| {
        a.limb(
            Vec3::new(0.0, -0.12, 0.0),
            Vec3::new(0.0, 0.07, 0.0),
            0.0065,
            0.0065,
            5,
            twig,
        );
    });
    art.with_grain(Vec3::X, |a| {
        a.sweep(
            &[
                (Vec3::new(0.088, 0.032, 0.0), 0.0045, 0.0045),
                (Vec3::new(0.03, 0.018, -0.003), 0.0062, 0.0062),
                (Vec3::new(-0.034, 0.022, -0.003), 0.0062, 0.0062),
                (Vec3::new(-0.092, 0.014, 0.0), 0.0042, 0.0042),
            ],
            5,
            0.0,
            Vec3::Z,
            true,
            twig,
        );
    });
    // Twig fingers.
    for (s, y) in [(1.0f32, 0.033f32), (-1.0, 0.014)] {
        for lean in [0.55f32, 0.0, -0.55] {
            let from = Vec3::new(s * 0.086, y, 0.0);
            art.cone(
                from,
                from + Vec3::new(s * 0.024, 0.024 * lean, 0.0),
                0.0032,
                4,
                twig,
            );
        }
    }
    // The bundle of the body, and the skirt of straw under it.
    art.smooth(70.0, |a| {
        a.lathe(
            Affine3A::from_scale(Vec3::new(1.0, 1.0, 0.7)),
            &[
                (-0.046, 0.021),
                (-0.034, 0.026),
                (0.004, 0.024),
                (0.026, 0.028),
                (0.038, 0.014),
            ],
            8,
            0.0,
            sacking,
        );
    });
    for k in 0..9 {
        let u = k as f32 / 4.0 - 1.0;
        let from = Vec3::new(0.02 * u, -0.036, -0.012 * (1.0 - u * u) - 0.002);
        let to = Vec3::new(
            0.062 * u,
            -0.108 - 0.012 * ((k * 5 % 3) as f32),
            -0.012 * (1.0 - u * u),
        );
        art.with_grain(to - from, |a| {
            a.beam(
                from,
                to,
                Vec2::new(0.006, 0.002),
                Vec2::new(0.0085, 0.0014),
                straw,
            )
        });
    }
    // Lashings.
    for (a, b) in [
        ((0.024, 0.002), (-0.024, 0.034)),
        ((-0.024, 0.002), (0.024, 0.034)),
    ] {
        bar(
            art,
            &[
                Vec3::new(a.0, a.1, -0.012),
                Vec3::new(0.0, 0.018, -0.0215),
                Vec3::new(b.0, b.1, -0.012),
            ],
            0.0038,
            0.0035,
            CORD,
        );
    }
    bar(
        art,
        &[
            Vec3::new(0.026, -0.036, -0.008),
            Vec3::new(0.0, -0.038, -0.0195),
            Vec3::new(-0.026, -0.036, -0.008),
        ],
        0.0048,
        0.004,
        CORD,
    );
    // The head, tied off at the neck, two crossed stitches for eyes.
    art.smooth(80.0, |a| {
        a.ball(
            Vec3::new(0.0, 0.072, -0.002),
            Vec3::new(0.029, 0.032, 0.022),
            9,
            5,
            sacking,
        );
    });
    art.smooth(70.0, |a| {
        a.hoop(
            Vec3::new(0.0, 0.043, 0.0),
            Vec2::new(0.0165, 0.013),
            0.0042,
            8,
            4,
            CORD,
        )
    });
    for x in [0.0105, -0.0105] {
        strokes(
            art,
            -0.0245,
            0.0013,
            &[
                ((x - 0.005, 0.071), (x + 0.005, 0.081)),
                ((x - 0.005, 0.081), (x + 0.005, 0.071)),
            ],
            SOCKET,
        );
    }
    strokes(
        art,
        -0.0238,
        0.0013,
        &[((-0.01, 0.0585), (0.01, 0.06))],
        SOCKET,
    );
    for (lean, long, z, m) in [
        (0.0f32, 0.088f32, 0.004f32, dyed(0.95, 0.9, 0.8)),
        (0.5, 0.074, 0.001, dyed(0.75, 0.24, 0.16)),
        (-0.5, 0.074, 0.001, dyed(0.5, 0.44, 0.38)),
    ] {
        let foot = Vec3::new(0.018 * lean, 0.092, z);
        let d = Vec3::new(lean.sin(), lean.cos(), 0.0);
        feather(art, foot, foot + d * long, d.cross(Vec3::Z), 0.0125, m);
    }
}

fn fetish_heart(art: &mut Art) {
    cut(
        art,
        Vec3::new(0.0, 0.018, -0.0215),
        Vec3::NEG_Z,
        0.0105,
        0.008,
        6,
        LIGHT,
    );
}

const BAUBLE: Vec3 = Vec3::new(0.0, 0.082, 0.0);

/// A pretty useless thing: a ball of light caged in crossed hoops of brass,
/// with a crown on top, a ring in it, and a stubby foot to sit on.
fn bauble(art: &mut Art) {
    let r = 0.066;
    // Three hoops standing round it and one about its middle.
    for k in 0..3 {
        art.transformed(
            Affine3A::from_translation(BAUBLE)
                * Affine3A::from_rotation_y(PI * k as f32 / 3.0)
                * Affine3A::from_rotation_x(PI / 2.0),
            |a| {
                a.smooth(70.0, |a| {
                    a.hoop(Vec3::ZERO, Vec2::splat(r), 0.0045, 12, 3, BRASS)
                })
            },
        );
    }
    art.smooth(70.0, |a| {
        a.hoop(BAUBLE, Vec2::splat(r + 0.001), 0.0055, 12, 3, OLD_BRASS)
    });
    for k in 0..6 {
        let a = PI * k as f32 / 3.0;
        let out = Vec3::new(a.sin(), 0.0, a.cos());
        stud(art, BAUBLE + out * (r + 0.001), out, 0.0095, SILVER);
    }
    upright(
        art,
        0.0,
        0.0,
        &[(0.0, 0.028), (0.006, 0.03), (0.012, 0.016), (0.02, 0.012)],
        7,
        BRASS,
    );
    upright(
        art,
        0.0,
        0.0,
        &[(0.142, 0.017), (0.15, 0.021), (0.156, 0.011), (0.168, 0.0)],
        7,
        BRASS,
    );
    art.transformed(
        Affine3A::from_translation(Vec3::Y * 0.181) * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0145), 0.0032, 8, 3, BRASS),
    );
}

fn bauble_heart(art: &mut Art) {
    art.lathe(
        Affine3A::from_translation(BAUBLE),
        &[
            (-0.058, 0.0),
            (-0.034, 0.03),
            (0.0, 0.044),
            (0.034, 0.03),
            (0.058, 0.0),
        ],
        8,
        0.0,
        LIGHT,
    );
}

/// A carved post in three pieces one above another: a crouched beast at the
/// foot, a great face in the middle, and a bird with its wings out at the
/// head.
fn totem(art: &mut Art) {
    let wood = dyed(0.95, 0.76, 0.56);
    // The post, eight sided; its front half wears the face.
    let face = |art: &mut Art, y0: f32, y1: f32, r: f32, m: Mat| {
        art.wrapped(
            layer::REGALIA,
            CARVING,
            Vec3::Y * y0,
            Vec3::Y * y1,
            Vec3::NEG_Z,
            PI * 1.1,
            |a| {
                a.smooth(50.0, |a| {
                    a.lathe(
                        Affine3A::IDENTITY,
                        &[
                            (y0, r * 0.92),
                            (y0 + 0.004, r),
                            (y1 - 0.004, r),
                            (y1, r * 0.92),
                        ],
                        10,
                        0.0,
                        m,
                    );
                });
            },
        );
    };
    upright(
        art,
        0.0,
        0.0,
        &[(0.0, 0.044), (0.014, 0.044), (0.016, 0.036)],
        10,
        DARK_WOOD,
    );
    face(art, 0.014, 0.094, 0.038, dyed(0.78, 0.6, 0.44));
    face(art, 0.094, 0.186, 0.042, wood);
    // What stands off the big face: its nose, and ears like a bear's.
    art.beam(
        Vec3::new(0.0, 0.158, -0.043),
        Vec3::new(0.0, 0.136, -0.056),
        Vec2::new(0.0065, 0.005),
        Vec2::new(0.0115, 0.007),
        OAK,
    );
    art.beam(
        Vec3::new(0.0, 0.07, -0.039),
        Vec3::new(0.0, 0.054, -0.053),
        Vec2::new(0.008, 0.005),
        Vec2::new(0.005, 0.004),
        OAK,
    );
    art.mirrored(|a| {
        a.smooth(70.0, |a| {
            a.ball(
                Vec3::new(0.04, 0.18, 0.0),
                Vec3::new(0.014, 0.016, 0.01),
                5,
                3,
                OAK,
            )
        });
        // Forepaws of the beast at the foot.
        a.beam(
            Vec3::new(0.026, 0.05, -0.028),
            Vec3::new(0.02, 0.018, -0.042),
            Vec2::splat(0.0085),
            Vec2::splat(0.0075),
            DARK_WOOD,
        );
    });
    // The bird: a round head with a hooked beak, wings spread to the sides.
    art.smooth(60.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (0.186, 0.031),
                (0.206, 0.033),
                (0.222, 0.03),
                (0.238, 0.028),
                (0.252, 0.018),
                (0.258, 0.0),
            ],
            9,
            0.0,
            Mat::new(layer::WOOD, 0.98, 0.72, 0.5),
        );
        a.sweep(
            &[
                (Vec3::new(0.0, 0.236, -0.024), 0.0105, 0.0115),
                (Vec3::new(0.0, 0.234, -0.048), 0.0072, 0.0085),
                (Vec3::new(0.0, 0.219, -0.061), 0.0, 0.0),
            ],
            5,
            0.0,
            Vec3::Y,
            false,
            IVORY,
        );
    });
    let red = Mat::new(layer::WOOD, 0.75, 0.24, 0.16);
    art.mirrored(|a| {
        for (y, x, m) in [
            (0.222f32, 0.108f32, red),
            (0.208, 0.092, OAK),
            (0.195, 0.072, red),
        ] {
            a.beam(
                Vec3::new(0.024, y - 0.004, 0.004),
                Vec3::new(x, y + 0.006, 0.01),
                Vec2::new(0.0066, 0.0065),
                Vec2::new(0.0058, 0.0035),
                m,
            );
        }
    });
}

fn totem_eyes(art: &mut Art) {
    art.mirrored(|a| {
        // The big face's eyes, round the curve of the post.
        a.transformed(Affine3A::from_rotation_y(-0.42), |a| {
            cabochon(
                a,
                Vec3::new(0.0, 0.1515, -0.0405),
                0.0085,
                0.0085,
                0.005,
                LIGHT,
            );
        });
        a.smooth(80.0, |a| {
            a.ball(
                Vec3::new(0.0145, 0.242, -0.0235),
                Vec3::splat(0.0048),
                6,
                4,
                LIGHT,
            )
        });
    });
}

/// A hare's hind foot, brown over pale, dried in its bend, capped in silver
/// where it was cut and hung on a ring.
fn harefoot(art: &mut Art) {
    // The shank, down to the hock, and the long foot kicked out from it.
    let path = [
        (Vec3::new(0.0, 0.07, 0.0), 0.0175, 0.0175),
        (Vec3::new(0.008, 0.042, -0.002), 0.0215, 0.02),
        (Vec3::new(0.02, 0.012, -0.004), 0.025, 0.02),
        (Vec3::new(0.012, -0.022, -0.005), 0.0255, 0.0205),
        (Vec3::new(-0.018, -0.052, -0.005), 0.0265, 0.021),
        (Vec3::new(-0.05, -0.08, -0.004), 0.03, 0.0225),
        (Vec3::new(-0.074, -0.1, -0.002), 0.025, 0.019),
        (Vec3::new(-0.086, -0.11, 0.0), 0.0, 0.0),
    ];
    let first = art.mesh.vertices.len();
    art.smooth(80.0, |a| {
        a.sweep(&path, 10, 0.0, Vec3::Z, false, dyed(0.74, 0.53, 0.35))
    });
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, z] = v.position;
        let across = (x - y + 0.7 * z) * 7.0;
        v.uv = FUR.uv(0.5 + across, ((0.08 - y - 0.6 * x) / 0.26).clamp(0.0, 1.0));
        // Paler along the sole and at the toes.
        let sole = ((-0.045 - y - 0.75 * x) * 40.0).clamp(0.0, 1.0);
        let toes = ((-0.05 - x) * 30.0).clamp(0.0, 1.0);
        v.tint = v.tint.map(|c| c * (1.0 + 0.55 * sole.max(0.6 * toes)));
    }
    // The toes, and a claw to each.
    let way = Vec3::new(-0.77, -0.64, 0.0);
    let side = Vec3::new(0.64, -0.77, 0.0);
    for k in 0..4 {
        let u = k as f32 - 1.5;
        let at = Vec3::new(-0.07, -0.096, -0.011) + side * (u * 0.0125) - way * (0.004 * u * u);
        let first = art.mesh.vertices.len();
        art.smooth(80.0, |a| {
            a.ball(
                at,
                Vec3::new(0.0105, 0.0105, 0.012),
                5,
                3,
                dyed(0.98, 0.8, 0.58),
            )
        });
        for v in &mut art.mesh.vertices[first..] {
            v.uv = FUR.uv(v.position[0] * 9.0, 0.3 + v.position[1] * 2.0);
        }
        art.cone(
            at + way * 0.007,
            at + way * 0.026 + Vec3::Z * 0.004,
            0.0036,
            4,
            HOLLOW,
        );
    }
    // The cap.
    art.smooth(45.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (0.05, 0.0235),
                (0.054, 0.0255),
                (0.06, 0.0235),
                (0.082, 0.022),
                (0.092, 0.0155),
                (0.098, 0.0065),
                (0.104, 0.0),
            ],
            10,
            0.0,
            SILVER,
        );
    });
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, 0.114, 0.0))
            * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0145), 0.0032, 10, 4, SILVER),
    );
    collet(
        art,
        Vec3::new(0.0, 0.07, -0.0195),
        Vec3::NEG_Z,
        0.0082,
        0.007,
        SILVER,
    );
}

fn harefoot_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.0, 0.07, -0.0245),
        0.0092,
        0.0092,
        0.007,
        LIGHT,
    );
}

/// Five sheep's knucklebones, as they fell.
const BONES: [(f32, f32, f32, f32); 5] = [
    (0.0, -0.028, 0.3, 0.0),
    (0.066, 0.004, 1.5, 0.0),
    (-0.062, 0.012, 2.4, 0.0),
    (0.018, 0.058, 0.9, 0.0),
    (-0.006, 0.014, 2.0, 0.0285),
];

/// The game and what is told by it: five small bones thrown down, one of
/// them on top of the rest, each a waist between two knobs and two.
fn knucklebones(art: &mut Art) {
    for (k, (x, z, turn, y)) in BONES.into_iter().enumerate() {
        let shade = [1.0, 0.8, 0.92, 0.72, 1.05][k];
        // One is stained red: the one that counts.
        let m = if k == 1 {
            Mat::new(layer::BONE, 0.5, 0.17, 0.11)
        } else {
            Mat::new(layer::BONE, 0.92 * shade, 0.82 * shade, 0.64 * shade)
        };
        art.transformed(
            Affine3A::from_translation(Vec3::new(x, y, z)) * Affine3A::from_rotation_y(turn),
            |a| {
                a.smooth(80.0, |a| {
                    for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                        a.ball(
                            Vec3::new(0.0225 * sx, 0.0165, 0.0135 * sz),
                            Vec3::new(0.0125, 0.0165, 0.0135),
                            5,
                            3,
                            m,
                        );
                    }
                });
                a.beam(
                    Vec3::new(0.018, 0.0165, 0.0),
                    Vec3::new(-0.018, 0.0165, 0.0),
                    Vec2::new(0.0145, 0.0095),
                    Vec2::new(0.0145, 0.0095),
                    m,
                );
            },
        );
    }
}

/// The mark on the topmost: a light in the hollow of its waist.
fn knucklebones_mark(art: &mut Art) {
    let (x, z, turn, y) = BONES[4];
    art.transformed(
        Affine3A::from_translation(Vec3::new(x, y, z)) * Affine3A::from_rotation_y(turn),
        |a| {
            a.lathe(
                stem(Vec3::new(0.0, 0.0255, 0.0), Vec3::Y),
                &[(0.0, 0.0085), (0.0045, 0.0092), (0.0085, 0.005)],
                6,
                0.0,
                LIGHT,
            );
        },
    );
}

/// A bone whistle: a hollow wing bone with a cut mouth and four holes,
/// runes scratched along it, bound with cord to hang by.
fn whistle(art: &mut Art) {
    let (foot, head) = (-0.105f32, 0.105f32);
    art.smooth(70.0, |a| {
        a.sweep(
            &[
                (Vec3::new(0.0, foot, 0.0), 0.0215, 0.019),
                (Vec3::new(0.0, foot + 0.018, 0.0), 0.0165, 0.0155),
                (Vec3::new(0.003, -0.02, 0.0), 0.0145, 0.014),
                (Vec3::new(0.002, 0.06, 0.0), 0.0155, 0.0145),
                (Vec3::new(-0.001, head, 0.0), 0.017, 0.0125),
            ],
            9,
            0.0,
            Vec3::Z,
            true,
            IVORY,
        );
    });
    boss_hole(art, Vec3::new(0.0, foot - 0.0003, 0.0));
    // The window it speaks by, and the finger holes.
    front_poly(
        art,
        -0.0154,
        &[
            (-0.0085, 0.066),
            (0.0095, 0.066),
            (0.0085, 0.08),
            (-0.0075, 0.08),
        ],
        SOCKET,
    );
    for y in [0.028f32, 0.002, -0.024, -0.05] {
        let at = Vec3::new(0.0022, y, -0.0142);
        front_poly(
            art,
            at.z - 0.001,
            &oval(7, (at.x, at.y), 0.0052, 0.0052),
            SOCKET,
        );
    }
    // Runes down its side.
    art.transformed(Affine3A::from_rotation_y(-0.95), |a| {
        plaque(
            a,
            -0.0158,
            &[
                (-0.0065, -0.075),
                (0.0065, -0.075),
                (0.0065, 0.05),
                (-0.0065, 0.05),
            ],
            RUNES,
            dyed(1.05, 0.92, 0.7),
        );
    });
    // Two whippings of cord and the loop from the upper.
    for y in [0.046f32, 0.052, -0.072, -0.078] {
        art.smooth(70.0, |a| {
            a.hoop(
                Vec3::new(0.0015, y, 0.0),
                Vec2::new(0.0165, 0.0155),
                0.0033,
                9,
                3,
                CORD,
            )
        });
    }
    let away = Vec3::new(0.017, 0.049, 0.0);
    let ring: Vec<(Vec3, f32, f32)> = (0..12)
        .map(|k| {
            let a = TAU * k as f32 / 12.0;
            (
                away + Vec3::new(
                    0.034 - 0.034 * a.cos(),
                    0.026 * a.sin() - 0.014 * (1.0 - a.cos()),
                    0.008,
                ),
                0.0034,
                0.0034,
            )
        })
        .collect();
    art.smooth(80.0, |a| hoop_of(a, &ring, 4, 0.0, Vec3::Z, CORD));
}

fn boss_hole(art: &mut Art, at: Vec3) {
    art.lathe(
        stem(at, Vec3::NEG_Y),
        &[(0.0, 0.013), (0.0006, 0.013)],
        8,
        0.0,
        SOCKET,
    );
}

fn whistle_ring(art: &mut Art) {
    art.smooth(80.0, |a| {
        for y in [0.089f32, 0.096] {
            a.hoop(
                Vec3::new(-0.0005, y, 0.0),
                Vec2::new(0.0172, 0.0138),
                0.0025,
                12,
                4,
                LIGHT,
            );
        }
    });
}

/// A stoppered vial in a cage of silver wire, on a foot of its own.
fn vial(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[(0.0, 0.036), (0.005, 0.038), (0.01, 0.03), (0.016, 0.014)],
        8,
        SILVER,
    );
    art.smooth(60.0, |a| {
        a.revolve(
            Affine3A::IDENTITY,
            &[
                (0.016, 0.016),
                (0.036, 0.033),
                (0.052, 0.036),
                (0.075, 0.032),
                (0.1, 0.0185),
                (0.122, 0.0115),
                (0.146, 0.0115),
                (0.154, 0.015),
            ],
            10,
            0.0,
            true,
            GLASS_DARK,
        );
    });
    for k in 0..4 {
        let a = TAU * (k as f32 + 0.5) / 4.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let at = |r: f32, y: f32| (out * r + Vec3::Y * y, 0.0032, 0.0028);
        art.sweep(
            &[
                at(0.014, 0.014),
                at(0.031, 0.026),
                at(0.0395, 0.05),
                at(0.034, 0.08),
                at(0.0215, 0.1),
                at(0.0145, 0.12),
            ],
            3,
            0.0,
            out,
            false,
            SILVER,
        );
    }
    art.smooth(70.0, |a| {
        a.hoop(Vec3::Y * 0.052, Vec2::splat(0.0385), 0.0028, 10, 3, SILVER)
    });
    upright(
        art,
        0.0,
        0.0,
        &[(0.112, 0.0145), (0.118, 0.0165), (0.124, 0.0145)],
        7,
        SILVER,
    );
    // A skull of a stopper.
    art.smooth(70.0, |a| {
        a.ball(
            Vec3::new(0.0, 0.172, 0.0),
            Vec3::new(0.0165, 0.0165, 0.0175),
            7,
            4,
            IVORY,
        );
        a.taper(
            Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.005)),
            0.152,
            Vec2::new(0.0085, 0.0085),
            0.165,
            Vec2::new(0.0115, 0.011),
            IVORY,
        );
    });
    art.mirrored(|a| {
        front_poly(
            a,
            -0.0178,
            &oval(6, (0.0062, 0.171), 0.0042, 0.0046),
            SOCKET,
        );
    });
}

/// What is in it, to just over its shoulder.
fn vial_draught(art: &mut Art) {
    art.smooth(60.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (0.018, 0.0155),
                (0.026, 0.0282),
                (0.05, 0.0372),
                (0.072, 0.0345),
                (0.0735, 0.03),
            ],
            10,
            0.0,
            LIGHT,
        );
    });
}

/// How high the compass's card lies, and its radius.
const CARD: (f32, f32) = (0.024, 0.062);

/// A traveller's compass: a round brass box with its lid standing open, a
/// stained card inside.
fn compass(art: &mut Art) {
    let (high, r) = CARD;
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, r),
            (0.004, r + 0.008),
            (0.026, r + 0.008),
            (0.032, r + 0.003),
            (high, r),
        ],
        16,
        BRASS,
    );
    // The card, face up, north to the hinge.
    let face: Vec<Vec3> = oval(16, (0.0, 0.0), r + 0.001, r + 0.001)
        .iter()
        .map(|&(x, z)| Vec3::new(x, high + 0.0006, z))
        .collect();
    art.projected(
        layer::REGALIA,
        DIAL,
        Vec3::new(r, 0.0, r),
        Vec3::new(-2.0 * r, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -2.0 * r),
        |a| {
            for k in 1..face.len() - 1 {
                a.tri(face[0], face[k + 1], face[k], PATCH);
            }
        },
    );
    // The pin the needle turns on.
    upright(
        art,
        0.0,
        0.0,
        &[(high, 0.0055), (high + 0.005, 0.0055), (high + 0.011, 0.0)],
        6,
        BRASS,
    );
    // The hinge, and the lid stood up on it: its inside to the viewer.
    let hinge = Vec3::new(0.0, 0.03, r + 0.007);
    art.limb(
        hinge - Vec3::X * 0.016,
        hinge + Vec3::X * 0.016,
        0.0055,
        0.0055,
        6,
        BRASS,
    );
    let lid = Affine3A::from_translation(hinge) * Affine3A::from_rotation_x(0.42);
    art.transformed(lid, |a| {
        boss(
            a,
            Vec3::new(0.0, r + 0.008, 0.006),
            &[
                (-0.009, 0.4 * r),
                (-0.004, r * 0.92),
                (0.0, r + 0.008),
                (0.009, r + 0.008),
                (0.0095, r + 0.002),
                (0.0015, r - 0.002),
            ],
            16,
            OLD_BRASS,
        );
        // A mirror let into it, to sight by.
        front_poly(
            a,
            -0.0024,
            &oval(16, (0.0, r + 0.008), 0.72 * r, 0.72 * r),
            SILVER,
        );
    });
    // The ring it hangs by.
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, 0.016, -r - 0.018)),
        |a| a.hoop(Vec3::ZERO, Vec2::new(0.015, 0.011), 0.0035, 9, 4, BRASS),
    );
}

fn compass_needle(art: &mut Art) {
    let y = CARD.0 + 0.0065;
    art.transformed(Affine3A::from_rotation_y(0.5), |a| {
        let (long, half) = (0.05, 0.0078);
        for s in [1.0f32, -1.0] {
            up_quad(
                a,
                [
                    Vec3::new(half, y, 0.0),
                    Vec3::new(0.0, y + 0.0015, s * long),
                    Vec3::new(-half, y, 0.0),
                    Vec3::new(0.0, y + 0.003, 0.0),
                ],
                LIGHT,
            );
        }
    });
}

/// Half the side of a die, and where the two of them lie.
const DIE: f32 = 0.034;

fn die_at(k: usize) -> Affine3A {
    let (at, turn) = [
        (Vec3::new(0.04, DIE, 0.012), 0.42),
        (Vec3::new(-0.042, DIE, -0.012), -0.3),
    ][k];
    Affine3A::from_translation(at) * Affine3A::from_rotation_y(turn)
}

/// The pips of `n` on a face, in fractions of half its side.
fn pips(n: usize) -> &'static [(f32, f32)] {
    const P: f32 = 0.52;
    match n {
        1 => &[(0.0, 0.0)],
        2 => &[(-P, -P), (P, P)],
        3 => &[(-P, -P), (0.0, 0.0), (P, P)],
        4 => &[(-P, -P), (P, P), (-P, P), (P, -P)],
        5 => &[(-P, -P), (P, P), (-P, P), (P, -P), (0.0, 0.0)],
        _ => &[(-P, -P), (P, P), (-P, P), (P, -P), (-P, 0.0), (P, 0.0)],
    }
}

/// The three faces of a die that show, by which is up, in front and at the
/// viewer's left, and the turn that brings each to the front.
fn die_faces(k: usize) -> [(Quat, usize); 3] {
    let up = Quat::from_rotation_x(PI / 2.0);
    let side = Quat::from_rotation_y(PI / 2.0 * if k == 0 { 1.0 } else { -1.0 });
    let n = [[6, 3, 5], [5, 1, 4]][k];
    [(up, n[0]), (Quat::IDENTITY, n[1]), (side, n[2])]
}

/// A pair of old bone dice, their corners worn round, the pips of one drilled
/// and blacked.
fn dice(art: &mut Art) {
    for k in 0..2 {
        let bone = [
            Mat::new(layer::BONE, 0.95, 0.86, 0.66),
            Mat::new(layer::BONE, 0.45, 0.36, 0.3),
        ][k];
        art.transformed(die_at(k), |a| {
            // A cube with its edges taken off: each face, and the bevels.
            let (h, b) = (DIE, DIE - 0.006);
            a.smooth(50.0, |a| {
                a.lathe(
                    Affine3A::IDENTITY,
                    &[
                        (-h, b * 1.414),
                        (-b, h * 1.38),
                        (b, h * 1.38),
                        (h, b * 1.414),
                    ],
                    4,
                    PI / 4.0,
                    bone,
                );
            });
            for (turn, n) in die_faces(k).into_iter().filter(|_| k == 0) {
                a.transformed(Affine3A::from_quat(turn), |a| {
                    for &(x, y) in pips(n) {
                        front_poly(
                            a,
                            -h - 0.0005,
                            &oval(7, (x * h, y * h), 0.0062, 0.0062),
                            SOCKET,
                        );
                    }
                });
            }
        });
    }
}

/// The pips of the other, which nobody drilled.
fn dice_pips(art: &mut Art) {
    art.transformed(die_at(1), |a| {
        for (turn, n) in die_faces(1) {
            a.transformed(Affine3A::from_quat(turn), |a| {
                for &(x, y) in pips(n) {
                    front_poly(
                        a,
                        -DIE - 0.0007,
                        &oval(8, (x * DIE, y * DIE), 0.0064, 0.0064),
                        LIGHT,
                    );
                }
            });
        }
    });
}

/// A great iron key to a door nobody has found: a bow of three rings round
/// a stone, a knopped shank, and a bit cut in steps.
fn key(art: &mut Art) {
    let foot = -0.13;
    for (x, y) in [(0.0f32, 0.112f32), (0.03, 0.068), (-0.03, 0.068)] {
        art.transformed(
            Affine3A::from_translation(Vec3::new(x, y, 0.0)) * Affine3A::from_rotation_x(PI / 2.0),
            |a| {
                a.smooth(70.0, |a| {
                    a.hoop(Vec3::ZERO, Vec2::splat(0.0235), 0.0062, 10, 4, IRON)
                })
            },
        );
    }
    art.smooth(45.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (foot, 0.0065),
                (foot + 0.006, 0.0092),
                (0.008, 0.0095),
                (0.012, 0.016),
                (0.018, 0.016),
                (0.022, 0.0115),
                (0.029, 0.0185),
                (0.036, 0.0125),
                (0.05, 0.0105),
            ],
            8,
            0.0,
            IRON,
        );
    });
    // The bit: a plate with two wards cut out of it.
    for (y0, y1, x) in [
        (-0.122f32, -0.105f32, 0.052f32),
        (-0.105, -0.095, 0.026),
        (-0.095, -0.078, 0.052),
        (-0.078, -0.07, 0.034),
    ] {
        art.block(
            Vec3::new(0.004, y0, -0.0055),
            Vec3::new(x, y1, 0.0055),
            IRON,
        );
    }
    art.block(
        Vec3::new(0.042, -0.122, -0.0055),
        Vec3::new(0.056, -0.112, 0.0055),
        IRON,
    );
    collet(
        art,
        Vec3::new(0.0, 0.082, 0.004),
        Vec3::NEG_Z,
        0.0115,
        0.011,
        BRASS,
    );
}

fn key_stone(art: &mut Art) {
    cut(
        art,
        Vec3::new(0.0, 0.082, -0.0055),
        Vec3::NEG_Z,
        0.0128,
        0.009,
        8,
        LIGHT,
    );
}
