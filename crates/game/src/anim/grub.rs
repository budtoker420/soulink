//! How a grub stands and moves. Each function answers for it where
//! [`super`] asks every kind in turn; see the one of the same name there for
//! what is asked.
//!
//! It is one long muscle. What it does it does by arching and stretching,
//! the bend running down it from end to end, and what it means by it is
//! told by its mouth: shut to a beak, or open like a flower.

use super::*;

/// The places of its hinges (see [`models::Joints::hinges`]): the three
/// lengths of it along the floor, and then the plates of its mouth.
const BELLY: usize = 0;
const HIND: usize = 1;
const TAIL: usize = 2;
const PLATES: usize = 3;
/// Which way each plate of its mouth opens: across to its right, and up.
const OPENS: [[f32; 2]; 5] = [
    [0.1045, 0.9945],
    [0.9613, 0.2756],
    [-0.9336, 0.3584],
    [-0.6691, -0.7431],
    [0.515, -0.8572],
];

/// Its back end bent by `spine` at the three places it bends (each more
/// than nothing lifts what is behind it) and swung to its left by `swung` at
/// each, and its mouth `open`: 0 is shut, 1 laid wide.
fn bent_to(spine: [f32; 3], swung: f32, open: f32) -> [[f32; 2]; HINGES] {
    let mut hinges = [[0.0; 2]; HINGES];
    hinges[BELLY] = [spine[0], swung];
    hinges[HIND] = [spine[1], swung];
    hinges[TAIL] = [spine[2], swung];
    for (i, [x, up]) in OPENS.into_iter().enumerate() {
        // No two of them quite together.
        let own = open * (1.05 - 0.07 * ((i * 3) % 5) as f32);
        hinges[PLATES + i] = [-own * up, -own * x];
    }
    hinges
}

/// Reared, its mouth all but shut, its claws hanging before it.
pub(super) fn stand() -> Pose {
    Pose {
        bow: 0.02,
        nod: 0.1,
        look: 0.08,
        arms: [limb(0.1, 0.05, 0.1), limb(-0.05, 0.0, 0.2)],
        hinges: bent_to([0.05, -0.05, 0.0], 0.14, 0.12),
        ..Pose::UPRIGHT
    }
}

/// Its blows beside its plain one, each drawn back, landed and carried
/// through.
pub(super) fn blow(_who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    Some(match manner {
        // Hauled back into a loop with its back standing up behind it and
        // its shut mouth low, on whoever it is; and let go like a spring.
        Manner::Lunge => {
            let hit = Pose {
                advance: 0.2,
                lift: 0.03,
                bow: 0.88,
                nod: -0.8,
                arms: [limb(2.6, -0.5, 0.0), limb(2.45, -0.55, 0.0)],
                hinges: bent_to([-0.02, -0.04, 0.03], 0.03, 1.1),
                ..Pose::UPRIGHT
            };
            [
                Pose {
                    advance: -0.16,
                    bow: 0.48,
                    nod: -0.3,
                    look: 0.05,
                    arms: [limb(-0.5, 0.35, 0.15), limb(-0.6, 0.3, 0.2)],
                    hinges: bent_to([0.72, -1.3, 0.55], 0.0, 0.0),
                    ..Pose::UPRIGHT
                },
                hit,
                Pose {
                    bow: 0.98,
                    nod: -0.62,
                    roll: 0.06,
                    twist: 0.12,
                    arms: [limb(2.5, -0.85, 0.0), limb(2.4, -0.95, 0.0)],
                    hinges: bent_to([0.1, -0.12, 0.04], 0.1, 0.25),
                    ..hit
                },
            ]
        }
        // Whipped round into a hook, tail and head to the same side with its
        // mouth agape; and flailed across the whole of what is before it.
        Manner::Sweep => {
            let hit = Pose {
                advance: 0.1,
                lift: 0.02,
                bow: 0.66,
                twist: 0.35,
                nod: -0.42,
                look: 0.2,
                roll: 0.06,
                arms: [limb(1.55, 0.9, 0.0), limb(1.35, 0.95, 0.0)],
                hinges: bent_to([0.08, -0.12, 0.05], 0.12, 1.0),
                ..Pose::UPRIGHT
            };
            [
                Pose {
                    advance: -0.04,
                    roll: -0.16,
                    bow: 0.24,
                    twist: -1.1,
                    nod: 0.12,
                    look: -0.42,
                    arms: [limb(0.75, 1.2, 0.0), limb(1.2, 0.2, 0.3)],
                    hinges: bent_to([0.05, -0.05, 0.0], -0.4, 0.7),
                    ..Pose::UPRIGHT
                },
                hit,
                Pose {
                    twist: 1.05,
                    look: 0.5,
                    roll: 0.14,
                    hinges: bent_to([0.08, -0.12, 0.05], 0.34, 0.6),
                    ..hit
                },
            ]
        }
        _ => return None,
    })
}
/// Drawn up tall over whoever it is, claws and mouth opening.
pub(super) fn drawn_back() -> Pose {
    Pose {
        advance: -0.05,
        bow: -0.5,
        twist: -0.12,
        nod: 0.42,
        look: 0.05,
        arms: [limb(1.75, 0.42, 0.25), limb(1.55, 0.4, 0.3)],
        hinges: bent_to([-0.04, 0.16, -0.1], -0.05, 0.62),
        ..Pose::UPRIGHT
    }
}

/// Come down mouth first, all of it that was up thrown forward.
pub(super) fn landed() -> Pose {
    Pose {
        advance: 0.14,
        lift: 0.03,
        bow: 0.72,
        twist: 0.06,
        nod: -0.52,
        arms: [limb(0.62, 0.1, 0.0), limb(0.5, 0.12, 0.05)],
        hinges: bent_to([0.12, -0.2, 0.05], 0.06, 1.0),
        ..Pose::UPRIGHT
    }
}

/// The plates driven shut on what they have got, and a wrench to one side.
pub(super) fn carried_through() -> Pose {
    Pose {
        bow: 0.88,
        twist: 0.3,
        nod: -0.35,
        look: 0.3,
        roll: 0.08,
        arms: [limb(0.1, 0.0, 0.3), limb(0.0, 0.05, 0.35)],
        hinges: bent_to([0.16, -0.22, 0.05], 0.16, 0.18),
        ..landed()
    }
}

/// Thrown back on itself and writhing, its claws flung wide.
pub(super) fn reeling() -> Pose {
    Pose {
        advance: -0.1,
        roll: 0.16,
        bow: -0.52,
        twist: 0.42,
        nod: 0.6,
        look: -0.4,
        arms: [limb(0.7, 1.15, 0.0), limb(0.4, 1.1, 0.0)],
        hinges: bent_to([0.3, -0.4, 0.3], -0.32, 0.8),
        ..Pose::UPRIGHT
    }
}

/// It has no legs: the way it goes is all its own.
pub(super) fn gait() -> Gait {
    Gait {
        stride: 0.0,
        knee: 0.0,
        arm: 0.0,
        twist: 0.0,
        rock: 0.0,
        lean: 0.0,
    }
}

pub(super) fn run_gait() -> Gait {
    gait()
}

/// One heave after another, `phase` radians through: the claws go out and
/// the front of it after them, they take hold, and the rest is hauled up
/// behind in an arch that runs down it to the tail. `hard` is how hard it
/// is going, from 0 to 1.
fn heaving(phase: f32, hard: f32) -> Pose {
    // 1 stretched right out, -1 gathered up.
    let (reach, _) = phase.sin_cos();
    let wave = |lag: f32| 0.5 - 0.5 * (phase - lag).sin();
    let size = 0.38 + 0.2 * hard;
    let arch = [0.0, 0.5, 1.0].map(|lag| size * wave(lag));
    Pose {
        advance: 0.05 * reach,
        bow: 0.14 + 0.2 * hard + (0.16 + 0.1 * hard) * reach,
        // It throws its weight from side to side as it pulls.
        twist: 0.13 * (0.5 * phase).cos(),
        roll: 0.05 * (0.5 * phase).cos(),
        nod: -0.1 - 0.2 * hard - 0.14 * reach,
        look: -0.1 * (0.5 * phase).cos(),
        arms: [
            limb(0.5 + 0.8 * hard + (0.66 - 0.2 * hard) * reach, 0.2, 0.1),
            limb(
                0.5 + 0.8 * hard + (0.66 - 0.2 * hard) * (phase - 0.5).sin(),
                0.2,
                0.1,
            ),
        ],
        hinges: bent_to(
            [arch[0], -1.6 * arch[1], 1.1 * arch[2]],
            0.13 * (0.5 * phase - 0.8).cos(),
            0.12 + 0.16 * hard + 0.08 * reach,
        ),
        ..Pose::UPRIGHT
    }
}

pub(super) fn walking(_pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    heaving(2.0 * phase, 0.0)
}

pub(super) fn running(_pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    heaving(3.0 * phase, 1.0)
}

/// Bunched up on itself.
pub(super) fn gathered() -> Pose {
    Pose {
        advance: -0.08,
        bow: -0.3,
        nod: 0.5,
        arms: [limb(0.5, 0.0, 0.5), limb(0.45, 0.0, 0.5)],
        hinges: bent_to([0.5, -0.95, 0.4], 0.0, 0.05),
        ..Pose::UPRIGHT
    }
}

pub(super) fn braced() -> Pose {
    Pose {
        advance: 0.05,
        bow: 0.36,
        nod: -0.24,
        arms: [limb(-0.3, 0.85, 0.1), limb(-0.35, 0.9, 0.1)],
        hinges: bent_to([0.35, -0.7, 0.35], 0.0, 0.25),
        ..Pose::UPRIGHT
    }
}

/// Rushing, `gone` tiles of the way; `phase` is where its stride then is.
pub(super) fn charging(_gone: f32, phase: f32) -> Pose {
    Pose {
        advance: 0.12,
        ..super::run(EnemyKind::Grub, phase)
    }
}

/// How far down it is with nothing of it left to see.
const UNDER: f32 = 0.95;

pub(super) fn worked_up(feat: Feat) -> Pose {
    if feat == Feat::Erupt {
        // Coiled in its hole.
        return Pose {
            lift: -UNDER,
            hinges: bent_to([-1.2, -0.3, 0.0], 0.0, 0.0),
            ..stand()
        };
    }
    // Reared to go down through the floor: shut to a pick, claws up by it.
    Pose {
        advance: -0.04,
        lift: 0.02,
        bow: -0.42,
        nod: 0.75,
        arms: [limb(2.0, -0.05, 0.1), limb(1.9, -0.05, 0.1)],
        hinges: bent_to([0.0, 0.1, -0.05], 0.0, 0.0),
        ..Pose::UPRIGHT
    }
}

pub(super) fn let_go(feat: Feat) -> Pose {
    if feat == Feat::Erupt {
        // Straight up out of the hole as far as it goes, everything open.
        return Pose {
            lift: 0.16,
            bow: -0.55,
            nod: -0.18,
            arms: [limb(1.5, 1.35, 0.0), limb(1.3, 1.45, 0.0)],
            hinges: bent_to([-1.15, -0.25, 0.1], 0.0, 1.15),
            ..Pose::UPRIGHT
        };
    }
    // Gone but for its tail, which goes in after it.
    Pose {
        advance: 0.14,
        lift: -0.44,
        bow: 1.72,
        nod: 0.45,
        arms: [limb(0.4, 0.4, 0.0), limb(0.4, 0.4, 0.0)],
        hinges: bent_to([0.62, 0.3, -0.1], 0.0, 0.1),
        ..Pose::UPRIGHT
    }
}

/// The shares of a dive by which it is reared, and by which its head is in
/// the floor and the rest of it arched over after.
const REARED: f32 = 0.42;
const HEAD_IN: f32 = 0.72;

/// Going down through the floor, `p` of the way (0 to 1) from `from`: up,
/// over and in, head first, the arch of it running back to its tail.
pub(super) fn diving(from: Pose, p: f32, clock: f32) -> Pose {
    let mut over = Pose {
        advance: 0.1,
        lift: -0.02,
        bow: 1.55,
        nod: 0.3,
        arms: [limb(1.2, 0.5, 0.0), limb(1.1, 0.5, 0.0)],
        hinges: bent_to([0.42, -0.5, 0.0], 0.0, 0.05),
        ..Pose::UPRIGHT
    };
    // Working its way in.
    over.look += 0.2 * (clock * 38.0).sin();
    let down = ((p - REARED) / (HEAD_IN - REARED)).clamp(0.0, 1.0);
    let sunk = ((p - HEAD_IN) / (1.0 - HEAD_IN)).clamp(0.0, 1.0);
    from.mix(worked_up(Feat::Dive), smooth(p / REARED))
        .mix(over, down * down)
        .mix(let_go(Feat::Dive), smooth(sunk))
}

/// Seconds it takes to come down once it has burst up, and to gather itself
/// off the floor at the end of lying there.
const FLOPS: f32 = 0.3;
const GATHERS: f32 = 0.35;

/// Out of the floor and spent, `t` seconds since it burst up, `length`
/// seconds in all before it is itself again (which is to be `ready`): it
/// goes over on its face and lies there heaving, all its soft length in the
/// open.
pub(super) fn sprawled(ready: Pose, t: f32, length: f32, clock: f32) -> Pose {
    let breath = (clock * 7.0).sin();
    let lying = Pose {
        advance: 0.06,
        lift: -0.02,
        roll: 0.1,
        bow: 0.94 + 0.03 * breath,
        twist: 0.16,
        nod: -0.3 + 0.05 * breath,
        look: 0.22,
        arms: [limb(0.2, 1.0, 0.1), limb(0.5, 0.75, 0.0)],
        hinges: bent_to([0.06 + 0.05 * breath, -0.1, 0.05], 0.3, 0.6 + 0.16 * breath),
        ..Pose::UPRIGHT
    };
    // Up for a moment, and then all at once.
    let over = ((t - 0.06) / (FLOPS - 0.06)).clamp(0.0, 1.0);
    let up = (t - (length - GATHERS)) / GATHERS;
    let_go(Feat::Erupt)
        .mix(lying, over * over)
        .mix(ready, smooth(up))
}

/// Questing: the raised part of it swung slowly about, this way and that,
/// tasting the air, its plates working; now and then it stops dead.
pub(super) fn idle(pose: Pose, clock: f32) -> Pose {
    let slow = clock * 0.8;
    let sweep = slow.sin() + 0.45 * (2.3 * slow + 1.0).sin();
    // Held where it is, listening through its belly.
    let still = smooth(((clock * 0.29).sin() - 0.55) / 0.2);
    let taste = (0.5 + 0.5 * (clock * 3.1).sin()) * (1.0 - still);
    let up = (1.37 * slow + 0.6).sin();
    let swells = (clock * 1.9).sin();
    Pose {
        bow: pose.bow + 0.12 * up - 0.06 * still,
        twist: 0.36 * sweep,
        nod: pose.nod - 0.2 * up,
        look: 0.26 * (slow - 0.6).sin() + 0.3 * (2.3 * slow + 0.3).sin() * (1.0 - still),
        arms: [
            limb(0.14 + 0.16 * (1.7 * slow).sin(), 0.05, 0.12),
            limb(-0.02 + 0.14 * (1.9 * slow + 2.0).sin(), 0.02, 0.2),
        ],
        hinges: bent_to(
            [0.08 + 0.05 * swells, -0.1 - 0.07 * swells, 0.04],
            0.14 + 0.06 * (0.7 * slow).sin(),
            0.08 + 0.3 * taste * taste,
        ),
        ..pose
    }
}

/// Dying: one last arch of it, then all of it slack at once, over on its
/// side with its mouth hanging open.
pub(super) fn dying(from: Pose, p: f32) -> Pose {
    let arched = Pose {
        lift: 0.02,
        roll: 0.2,
        bow: -0.4,
        twist: 0.2,
        nod: 0.8,
        arms: [limb(0.9, 0.5, 0.5), limb(1.0, 0.3, 0.6)],
        hinges: bent_to([0.45, -0.3, 0.5], 0.1, 0.9),
        ..from
    };
    let slack = Pose {
        advance: 0.05,
        lift: 0.13,
        roll: 1.32,
        bow: 0.72,
        twist: 0.0,
        nod: 0.4,
        look: 0.05,
        arms: [limb(0.5, 0.1, 0.5), limb(0.2, 0.0, 0.7)],
        hinges: bent_to([-0.18, 0.4, 0.45], 0.0, 0.55),
        ..arched
    };
    from.mix(arched, smooth(p / 0.3))
        .mix(slack, smooth((p - 0.25) / 0.5))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIND: EnemyKind = EnemyKind::Grub;

    fn placed(pose: &Pose) -> [Mat4; part::COUNT] {
        part_transforms(&models::GRUB_RIG.joints, pose)
    }

    /// Every corner of it in `pose`.
    fn all(pose: &Pose) -> Vec<Vec3> {
        let mesh = models::build_parts(Model::Grub, false).unwrap();
        let parts = placed(pose);
        mesh.iter()
            .zip(parts)
            .flat_map(|(mesh, m)| {
                mesh.vertices
                    .iter()
                    .map(move |v| m.transform_point3(v.position.into()))
            })
            .collect()
    }

    fn top(pose: &Pose) -> f32 {
        all(pose).iter().fold(f32::MIN, |top, p| top.max(p.y))
    }

    /// How far across its mouth is, from the end of one plate to that of the
    /// one furthest round from it.
    fn gape(pose: &Pose) -> f32 {
        let mesh = models::build_parts(Model::Grub, false).unwrap();
        let parts = placed(pose);
        let end = |i: usize| {
            let own = part::hinged(PLATES + i);
            let tip = mesh[own]
                .vertices
                .iter()
                .map(|v| Vec3::from(v.position))
                .min_by(|a, b| a.z.total_cmp(&b.z))
                .unwrap();
            parts[own].transform_point3(tip)
        };
        end(1).distance(end(3))
    }

    #[test]
    fn its_mouth_is_shut_till_it_means_it_and_opens_like_a_flower() {
        let [shut, warned, open] = [stand(), drawn_back(), landed()].map(|p| gape(&p));
        assert!(
            warned > 1.6 * shut && open > 1.2 * warned,
            "{shut} {warned} {open}"
        );
        assert!(gape(&let_go(Feat::Erupt)) > open);
        assert!(gape(&worked_up(Feat::Dive)) < shut);
    }

    #[test]
    fn it_heaves_itself_along_in_an_arch() {
        // The height its back gets to behind its waist, over a whole heave.
        let back = |phase: f32| {
            let parts = placed(&walk(KIND, phase));
            let hump = models::GRUB_RIG.joints.hinges()[HIND].at;
            parts[part::hinged(HIND)].transform_point3(hump).y
        };
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in 0..32 {
            let y = back(TAU * i as f32 / 32.0);
            (lo, hi) = (lo.min(y), hi.max(y));
        }
        assert!(hi > lo + 0.05, "{lo} {hi}");
        // And its tail comes along on the floor.
        for i in 0..16 {
            for pose in [walk, run].map(|f| f(KIND, TAU * i as f32 / 16.0)) {
                let lowest = all(&pose).iter().fold(f32::MAX, |low, p| low.min(p.y));
                assert!((-0.12..0.06).contains(&lowest), "{i}: {lowest}");
            }
        }
    }

    #[test]
    fn it_rears_and_goes_into_the_floor_head_first() {
        let ready = stand();
        let at = |p: f32| performing(KIND, ready, Feat::Dive, p, 0.0);
        let mouth =
            |p: f32| placed(&at(p))[part::HEAD].transform_point3(Vec3::new(0.0, 0.66, -0.4));
        assert!(mouth(REARED).y > mouth(0.0).y);
        assert!(mouth(HEAD_IN).y < 0.08, "{}", mouth(HEAD_IN));
        assert!(top(&at(HEAD_IN)) > 0.25, "its back still over the floor");
        // Nearly all of it gone, and what is left the hind end of it.
        let left: Vec<Vec3> = all(&at(1.0)).into_iter().filter(|p| p.y > 0.0).collect();
        assert!(left.len() < all(&ready).len() / 3, "{}", left.len());
        assert!(top(&at(1.0)) < 0.3, "{}", top(&at(1.0)));
    }

    #[test]
    fn it_bursts_up_to_its_full_height_and_then_lies_there() {
        let burst = let_go(Feat::Erupt);
        assert!(top(&burst) > top(&stand()) + 0.12, "{}", top(&burst));
        let feat = Feat::Erupt;
        let length = KIND.feat_recover(feat).unwrap();
        let at = |t: f32| sprawled(stand(), t, length, 0.0);
        assert_eq!(at(0.0), burst);
        // Flat out, head and all, for most of the time it is spent.
        for t in [0.4, 0.7, 1.0] {
            assert!(top(&at(t)) < 0.55 * top(&stand()), "{t}: {}", top(&at(t)));
        }
        let up = at(length);
        assert!((up.bow - stand().bow).abs() < 1e-4 && (up.lift - stand().lift).abs() < 1e-4);
    }

    #[test]
    fn it_dies_on_its_side_on_the_floor() {
        let dead = dying(stand(), 1.0);
        let all = all(&dead);
        let (lo, hi) = all.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p.y), hi.max(p.y))
        });
        assert!(lo > -0.12 && hi < 0.48, "{lo} {hi}");
        // Its back to one side of it.
        let parts = placed(&dead);
        let over = parts[part::hinged(BELLY)].transform_vector3(Vec3::Y);
        assert!(over.y < 0.45 && over.x.abs() > 0.8, "{over}");
    }

    /// The middle of its mouth.
    fn mouth(name: &str) -> Vec3 {
        let parts = placed(&named(KIND, name).unwrap());
        parts[part::HEAD].transform_point3(Vec3::new(0.0, 0.66, -0.4))
    }

    #[test]
    fn it_springs_out_of_a_loop_and_flails_from_side_to_side() {
        let [plain, coiled, hooked] = ["windup", "lunge-up", "sweep-up"].map(mouth);
        assert!(plain.distance(coiled) > 0.15, "{plain} {coiled}");
        assert!(hooked.x.abs() > 0.25, "{hooked}");
        // Its back stands up behind it, as it does for nothing else.
        let hump = |name: &str| {
            let at = models::GRUB_RIG.joints.hinges()[HIND].at;
            placed(&named(KIND, name).unwrap())[part::hinged(HIND)]
                .transform_point3(at)
                .y
        };
        assert!(hump("lunge-up") > hump("windup") + 0.12);
        let out = mouth("lunge");
        assert!(
            out.z < coiled.z - 0.3 && out.z < mouth("strike").z - 0.03,
            "{coiled} {out}"
        );
        let through = mouth("sweep-through");
        assert!(
            mouth("sweep").z < -0.4 && hooked.x * through.x < 0.0,
            "{hooked} {through}"
        );
        // Shut for the one and open for the other.
        let [shut, open] = ["lunge-up", "sweep-up"].map(|n| gape(&named(KIND, n).unwrap()));
        assert!(open > 1.6 * shut, "{shut} {open}");
    }

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        blows::checks::well_struck(
            KIND,
            &[(Manner::Lunge, part::HEAD), (Manner::Sweep, part::HEAD)],
        );
    }
}
