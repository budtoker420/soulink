//! How a slag golem stands and moves. Each function answers for it where
//! [`super`] asks every kind in turn; see the one of the same name there for
//! what is asked.
//!
//! It is iron and slag on short legs, and every part of it is heavy: it
//! stamps, its arms swing after it like loads on a crane, and what it lifts
//! it has to get under first.

use super::*;

/// What its left hand does at its own grate, in the space it is modelled in
/// and moving with its trunk: where the wrist is as the tines go in between
/// the bars, and as they come out with what they have raked.
const IN_THE_GRATE: Vec3 = Vec3::new(-0.17, 0.72, -0.47);
const OUT_OF_IT: Vec3 = Vec3::new(-0.19, 0.66, -0.56);

/// Square on bent legs, stooped by what hangs from its shoulders.
pub(super) fn stand() -> Pose {
    Pose {
        bow: 0.1,
        nod: -0.06,
        arms: [limb(0.18, 0.07, 0.24), limb(0.24, 0.13, 0.38)],
        legs: [limb(0.36, 0.12, 0.64); 2],
        ..Pose::UPRIGHT
    }
}

/// Its blows beside its plain one, each drawn back, landed and carried
/// through.
pub(super) fn blow(_who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let ready = stand();
    Some(match manner {
        // The boulder hung out level at the end of its arm, the whole boiler turned
        // away after it, and swung right round the front.
        Manner::Sweep => [
            Pose {
                roll: 0.08,
                bow: 0.14,
                twist: -1.1,
                nod: 0.0,
                look: 0.85,
                arms: [limb(1.3, 0.6, 0.1), limb(0.9, 0.1, 0.8)],
                legs: [limb(0.05, 0.24, 0.45), limb(0.66, 0.24, 0.9)],
                ..ready
            },
            Pose {
                advance: 0.1,
                roll: -0.04,
                bow: 0.26,
                twist: 0.45,
                nod: -0.1,
                look: -0.3,
                arms: [limb(1.5, 0.15, 0.05), limb(-0.2, 0.8, 0.4)],
                legs: [limb(0.1, 0.2, 0.52), limb(0.7, 0.2, 0.95)],
                ..ready
            },
            Pose {
                advance: 0.1,
                roll: -0.09,
                bow: 0.28,
                twist: 1.05,
                nod: -0.1,
                look: -0.7,
                arms: [limb(1.35, -0.25, 0.2), limb(-0.35, 0.8, 0.4)],
                legs: [limb(0.1, 0.2, 0.52), limb(0.7, 0.2, 0.95)],
                ..ready
            },
        ],
        // The rake pulled back to its side and thrust straight out, tines first,
        // the boulder kept low behind.
        Manner::Jab => [
            Pose {
                bow: 0.02,
                twist: 0.5,
                nod: 0.05,
                look: -0.4,
                arms: [limb(0.6, 0.12, 0.4), limb(-0.15, 0.35, 1.75)],
                legs: [limb(0.55, 0.16, 0.75), limb(0.15, 0.16, 0.5)],
                ..ready
            },
            Pose {
                advance: 0.12,
                bow: 0.24,
                twist: -0.5,
                nod: -0.1,
                look: 0.4,
                arms: [limb(-0.2, 0.35, 0.5), limb(1.45, 0.0, 0.05)],
                legs: [limb(0.1, 0.16, 0.5), limb(0.7, 0.16, 0.95)],
                ..ready
            },
            Pose {
                advance: 0.12,
                bow: 0.26,
                twist: -0.58,
                nod: -0.1,
                look: 0.45,
                arms: [limb(-0.25, 0.35, 0.5), limb(1.35, 0.0, 0.15)],
                legs: [limb(0.1, 0.16, 0.5), limb(0.7, 0.16, 0.95)],
                ..ready
            },
        ],
        // The rake still out where it was thrust, the boulder heaved straight up
        // over its head on the other arm; then down in front, bent double over it.
        // (One fist, where its slam is both.)
        Manner::Crush => [
            Pose {
                advance: 0.04,
                pitch: 0.05,
                roll: -0.1,
                bow: -0.2,
                twist: -0.3,
                nod: 0.1,
                look: 0.25,
                arms: [limb(3.0, 0.12, 0.15), limb(1.1, 0.25, 0.3)],
                legs: [limb(0.2, 0.2, 0.4), limb(0.5, 0.2, 0.6)],
                ..ready
            },
            Pose {
                advance: 0.14,
                bow: 0.72,
                twist: 0.22,
                nod: -0.4,
                look: -0.1,
                arms: [limb(1.12, 0.0, 0.1), limb(0.1, 0.7, 0.5)],
                legs: [limb(0.4, 0.24, 0.85), limb(0.6, 0.24, 0.95)],
                ..ready
            },
            Pose {
                advance: 0.14,
                bow: 0.78,
                twist: 0.26,
                nod: -0.38,
                look: -0.1,
                arms: [limb(1.06, -0.02, 0.1), limb(0.05, 0.7, 0.5)],
                legs: [limb(0.44, 0.24, 0.92), limb(0.64, 0.24, 1.02)],
                ..ready
            },
        ],
        Manner::Lunge | Manner::Double => return None,
    })
}

/// Wound right round behind the boulder of its fist, out wide and up, the
/// rake put out before it to steady it.
pub(super) fn drawn_back() -> Pose {
    Pose {
        pitch: 0.06,
        roll: 0.08,
        bow: -0.14,
        twist: -0.55,
        nod: 0.08,
        look: 0.4,
        arms: [limb(2.3, 0.75, 0.45), limb(0.6, 0.3, 0.5)],
        legs: [limb(0.12, 0.2, 0.5), limb(0.62, 0.18, 0.72)],
        ..stand()
    }
}

/// The whole weight of it hauled round and down in front.
pub(super) fn landed() -> Pose {
    Pose {
        advance: 0.13,
        roll: -0.05,
        bow: 0.42,
        twist: 0.5,
        nod: -0.18,
        look: -0.35,
        arms: [limb(1.18, 0.1, 0.12), limb(-0.35, 0.55, 0.4)],
        legs: [limb(0.1, 0.16, 0.52), limb(0.72, 0.16, 1.0)],
        ..stand()
    }
}

/// Dragged on round after it.
pub(super) fn carried_through() -> Pose {
    let hit = landed();
    Pose {
        roll: -0.1,
        bow: 0.46,
        twist: 0.82,
        arms: [limb(1.02, -0.18, 0.1), hit.arms[1]],
        ..hit
    }
}

/// Knocked back on its heels, what it has for hands flung wide.
pub(super) fn reeling() -> Pose {
    Pose {
        advance: -0.14,
        pitch: 0.1,
        roll: 0.04,
        bow: -0.26,
        twist: 0.26,
        nod: 0.52,
        look: -0.2,
        arms: [limb(0.35, 1.15, 0.3), limb(0.55, 1.35, 0.5)],
        legs: [limb(0.06, 0.24, 0.4), limb(0.72, 0.24, 0.8)],
        ..stand()
    }
}

/// A slow stamp, rolling from one foot to the other, the arms swung by it.
pub(super) fn gait() -> Gait {
    Gait {
        stride: 0.64,
        knee: 0.75,
        arm: 0.34,
        twist: 0.2,
        rock: 0.075,
        lean: 0.05,
    }
}

/// The same with its weight thrown forward into it.
pub(super) fn run_gait() -> Gait {
    Gait {
        stride: 0.98,
        knee: 1.05,
        arm: 0.42,
        twist: 0.27,
        rock: 0.085,
        lean: 0.2,
    }
}

/// Walking, given what the walk every kind shares makes of it: a jolt as
/// each foot comes down, and the arms a little behind the legs.
pub(super) fn walking(pose: Pose, gait: &Gait, phase: f32) -> Pose {
    trodden(pose, gait, phase, 0.35)
}

/// Running a player down: heavier still, its fists trailing.
pub(super) fn running(mut pose: Pose, gait: &Gait, phase: f32) -> Pose {
    let ready = stand();
    for (arm, was) in pose.arms.iter_mut().zip(ready.arms) {
        arm.bend = was.bend + 0.2;
        arm.out += 0.08;
    }
    trodden(pose, gait, phase, 0.45)
}

/// `pose` with the weight of the step in it: the trunk jolted down over each
/// foot as it lands, and the arms, which hang from it, `late` radians after
/// the legs that swing them.
fn trodden(mut pose: Pose, gait: &Gait, phase: f32, late: f32) -> Pose {
    let landing = (2.0 * phase).sin().max(0.0).powi(3);
    pose.bow += 0.06 * landing;
    pose.nod += 0.08 * landing;
    for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
        let (now, then) = (phase.sin(), (phase - late).sin());
        pose.arms[side].swing += sign * gait.arm * (now - then);
        pose.arms[side].out += 0.05 * landing;
    }
    pose
}

/// It has no charge. Were it ever set to one: down behind its fists.
pub(super) fn gathered() -> Pose {
    Pose {
        pitch: 0.05,
        bow: -0.12,
        nod: -0.15,
        arms: [limb(0.45, 0.6, 0.7), limb(0.45, 0.65, 0.8)],
        ..stand()
    }
}

pub(super) fn braced() -> Pose {
    Pose {
        bow: 0.4,
        twist: -0.18,
        nod: -0.2,
        look: 0.15,
        arms: [limb(0.42, 0.3, 0.45), limb(0.55, 0.3, 0.6)],
        legs: [limb(0.3, 0.16, 0.85), limb(0.8, 0.16, 1.1)],
        ..stand()
    }
}

/// Rushing, `gone` tiles of the way; `phase` is where its stride then is.
pub(super) fn charging(_gone: f32, phase: f32) -> Pose {
    let mut pose = super::run(EnemyKind::SlagGolem, phase);
    pose.bow += 0.16;
    pose
}

pub(super) fn worked_up(feat: Feat) -> Pose {
    match feat {
        // Leant back with the gob held up behind its flue, the boulder of
        // the other fist put forward against the weight of it.
        Feat::Lob => Pose {
            advance: -0.05,
            pitch: 0.1,
            bow: -0.16,
            twist: 0.62,
            nod: 0.1,
            look: -0.5,
            arms: [limb(0.95, 0.25, 0.35), limb(2.55, 0.5, 0.85)],
            legs: [limb(0.72, 0.18, 0.86), limb(0.1, 0.2, 0.5)],
            ..stand()
        },
        // Both fists heaved up over its head, its back bent to get them
        // there and its grate thrust out.
        _ => Pose {
            pitch: 0.06,
            bow: -0.24,
            nod: 0.12,
            arms: [limb(2.3, 0.42, 1.0), limb(2.3, 0.42, 0.95)],
            legs: [limb(0.42, 0.22, 0.86), limb(0.34, 0.22, 0.74)],
            ..stand()
        },
    }
}

pub(super) fn let_go(feat: Feat) -> Pose {
    match feat {
        // The arm come over and straight, the trunk after it.
        Feat::Lob => Pose {
            advance: 0.1,
            bow: 0.32,
            twist: -0.5,
            nod: -0.25,
            look: 0.35,
            arms: [limb(-0.35, 0.45, 0.4), limb(2.0, 0.05, 0.1)],
            legs: [limb(0.82, 0.16, 0.95), limb(-0.05, 0.16, 0.4)],
            ..stand()
        },
        // Both down on the floor before its feet, bent double over them.
        _ => Pose {
            advance: 0.08,
            bow: 0.72,
            nod: -0.42,
            arms: [limb(1.12, 0.06, 0.16), limb(1.2, 0.08, 0.2)],
            legs: [limb(0.72, 0.24, 1.22), limb(0.66, 0.24, 1.14)],
            ..stand()
        },
    }
}

/// Stooped over its own grate with the rake in it to the wrist, `drawn` of
/// the way (0 to 1) to having raked out what it was after.
pub(super) fn stoking(drawn: f32) -> Pose {
    let arm = models::SLAG_GOLEM_RIG.joints.arms[part::LEFT];
    let raking = reach(arm, part::LEFT, IN_THE_GRATE.lerp(OUT_OF_IT, drawn));
    Pose {
        bow: 0.2 - 0.12 * drawn,
        twist: -0.14 + 0.2 * drawn,
        nod: 0.36 - 0.2 * drawn,
        look: -0.1,
        arms: [limb(0.05, 0.42, 0.35), raking],
        legs: [limb(0.46, 0.18, 0.84); 2],
        ..stand()
    }
}

/// Standing about, given its stand with a breath in it: the bellows working,
/// slowly, so that the whole of it leans and settles; now and then it looks
/// down at its fire.
pub(super) fn idle(mut pose: Pose, clock: f32) -> Pose {
    let draught = (clock * 0.9).sin();
    pose.bow += 0.025 * draught;
    pose.pitch += 0.012 * draught;
    pose.roll = 0.022 * (clock * 0.43).sin();
    for (arm, sign) in pose.arms.iter_mut().zip([1.0, -1.0]) {
        arm.swing += 0.05 * (clock * 0.9 - 0.7).sin() + 0.02 * sign * (clock * 0.43).cos();
    }
    let minds = smooth(((clock * 0.27).sin() - 0.6) / 0.25);
    pose.look = 0.3 * (clock * 0.31).sin() * (1.0 - minds);
    pose.nod += 0.34 * minds;
    pose
}

/// The fire goes out of it, and there is nothing else to hold it up: its
/// knees go, it sits down on them in a heap, and what was hung on it comes
/// off.
pub(super) fn dying(from: Pose, p: f32) -> Pose {
    let sagged = Pose {
        advance: 0.0,
        pitch: 0.0,
        roll: 0.05,
        bow: 0.34,
        twist: 0.05,
        nod: 0.7,
        look: 0.0,
        arms: [limb(0.42, 0.12, 0.05), limb(0.4, 0.14, 0.08)],
        legs: [limb(0.85, 0.3, 1.5), limb(0.8, 0.34, 1.45)],
        ..from
    };
    let down = Pose {
        lift: -0.11,
        roll: 0.16,
        bow: 0.52,
        twist: 0.14,
        nod: 1.0,
        look: 0.35,
        arms: [limb(1.05, 0.55, 0.35), limb(0.75, 0.7, 0.6)],
        legs: [limb(1.5, 0.75, 2.2), limb(1.45, 0.85, 2.3)],
        crumble: 0.42,
        ..sagged
    };
    // It stands a moment as the light goes, and then nothing stops it.
    let fall = ((p - 0.3) / 0.6).clamp(0.0, 1.0);
    from.mix(sagged, smooth(p / 0.42)).mix(down, fall * fall)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        blows::checks::well_struck(
            EnemyKind::SlagGolem,
            &[
                (Manner::Sweep, part::forearm(part::RIGHT)),
                (Manner::Jab, part::forearm(part::LEFT)),
                (Manner::Crush, part::forearm(part::RIGHT)),
            ],
        );
    }
}
