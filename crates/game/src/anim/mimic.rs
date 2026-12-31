//! How a mimic stands and moves. Each function answers for it where
//! [`super`] asks every kind in turn; see the one of the same name there for
//! what is asked.
//!
//! Idle, it is a chest, and everything in it is folded away. Once it is up
//! it is a box on four hands, each put down on a place of its own on the
//! floor and its limb bent to reach it, as a spider's feet are ([`footed`]).
//! Its lid is its head: `nod` shuts it and a nod back throws it open.

use super::*;
use crate::models::{GAPING, RAISED};

/// Where its hands are on the floor: the front pair and then the hind, each
/// right and then left, as far as the wrist.
type Hands = [[Vec3; 2]; 2];

const SIDES: [usize; 2] = [part::RIGHT, part::LEFT];

fn joints() -> Joints {
    models::MIMIC_RIG.joints
}

fn hind() -> [[Vec3; 3]; 2] {
    joints().legs.expect("a mimic has hind limbs")
}

/// Its hands where they stand at rest, each pair moved `by` so far out to
/// its own side, up and ahead.
fn placed(by: [[f32; 3]; 2]) -> Hands {
    let mut hands = [joints().arms, hind()].map(|pair| pair.map(|limb| limb[2]));
    for (pair, [out, up, ahead]) in hands.iter_mut().zip(by) {
        pair[part::RIGHT] += Vec3::new(out, up, -ahead);
        pair[part::LEFT] += Vec3::new(-out, up, -ahead);
    }
    hands
}

/// Its box, lid and tongue as they are in `body`, riding `height` over where
/// it stands at rest, and each of its hands at its place in `hands`.
fn on_its_hands(body: Pose, height: f32, hands: Hands) -> Pose {
    let mut pose = Pose { lift: 0.0, ..body };
    let root = tipped(&pose, height);
    let hips = root.inverse();
    let box_now = (root * bent(&joints(), &pose)).inverse();
    pose.arms = SIDES.map(|side| {
        reach(
            joints().arms[side],
            side,
            box_now.transform_point3(hands[0][side]),
        )
    });
    // The hind elbows bend as knees do, the other way.
    pose.legs = SIDES.map(|side| {
        let limb = reach(hind()[side], side, hips.transform_point3(hands[1][side]));
        Limb {
            bend: -limb.bend,
            ..limb
        }
    });
    riding(pose, hind(), height)
}

/// Its tongue, `up` over the rim (its first stretch, from straight down) and
/// hanging `down` from there, swung `aside` to its right.
fn lolling(up: f32, down: f32, aside: f32) -> Limb {
    Limb {
        turn: TONGUE_LIES + aside,
        ..limb(up, 0.0, down - up)
    }
}

/// How far off straight ahead the tongue was modelled.
const TONGUE_LIES: f32 = 0.43;

/// Its insides as they are when it is up: the tongue as `tongue` has it, and
/// what is behind the boards pushed out between them, a little further each
/// in turn as it works, by `clock`.
fn insides(tongue: Limb, clock: f32) -> [[Limb; 2]; 2] {
    let pushed = |turn: f32, late: f32| Limb {
        turn: turn + 0.07 * (clock * 2.1 + late).sin(),
        ..limb(FRAC_PI_2 + 0.08 * (clock * 2.6 + late).sin(), 0.0, 0.95)
    };
    [
        [tongue, pushed(FRAC_PI_2, 0.0)],
        [pushed(FRAC_PI_2, 2.1), pushed(0.0, 4.2)],
    ]
}

/// A chest, its lid lifted by `lid` radians: down on the floor with its limbs
/// doubled up inside it, its tongue folded across it and nothing showing.
fn tucked(lid: f32) -> Pose {
    let folded = |swing: f32, bend: f32, turn: f32| Limb {
        turn,
        ..limb(swing, 0.0, bend)
    };
    let kept_in = |turn: f32| Limb {
        turn,
        ..limb(1.5, 0.0, 0.35)
    };
    let pose = Pose {
        nod: GAPING - lid,
        arms: [folded(1.7, -4.1, -1.7); 2],
        legs: [folded(1.6, 4.1, -0.5); 2],
        middle: [
            [
                Limb {
                    turn: FRAC_PI_2,
                    ..limb(1.6, 0.0, -3.3)
                },
                kept_in(-FRAC_PI_2),
            ],
            [kept_in(-FRAC_PI_2), kept_in(PI)],
        ],
        ..Pose::UPRIGHT
    };
    riding(pose, hind(), -RAISED)
}

/// Up on its hands, its lid thrown back.
pub(super) fn stand() -> Pose {
    ready(0.0)
}

/// Its blows beside its bite, each drawn back, landed and carried through.
pub(super) fn blow(_who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    Some(match manner {
        // Sunk back between its elbows, looking out from under its lid; then
        // flung out flat with that coming down ahead of it.
        Manner::Lunge => [
            on_its_hands(
                Pose {
                    advance: -0.2,
                    pitch: 0.02,
                    nod: 0.85,
                    middle: insides(lolling(2.0, 0.8, 0.0), 0.0),
                    ..Pose::UPRIGHT
                },
                -0.055,
                placed([[0.07, 0.0, 0.08], [0.04, 0.0, -0.03]]),
            ),
            on_its_hands(
                Pose {
                    advance: 0.27,
                    pitch: -0.2,
                    nod: 0.62,
                    middle: insides(lolling(2.0, 1.35, 0.0), 1.0),
                    ..Pose::UPRIGHT
                },
                0.0,
                placed([[0.0, 0.05, 0.2], [-0.02, 0.0, -0.1]]),
            ),
            on_its_hands(
                Pose {
                    advance: 0.27,
                    pitch: -0.2,
                    nod: GAPING - 0.15,
                    middle: insides(lolling(2.2, 1.25, 0.1), 2.0),
                    ..Pose::UPRIGHT
                },
                -0.02,
                placed([[0.02, 0.0, 0.2], [-0.02, 0.0, -0.06]]),
            ),
        ],
        // Its tongue reared up out of it, its hands left where they are, and
        // lashed straight out over the rim.
        Manner::Jab => [
            on_its_hands(
                Pose {
                    advance: -0.05,
                    pitch: 0.2,
                    roll: -0.1,
                    nod: -0.45,
                    middle: insides(lolling(3.0, 3.9, 0.0), 0.0),
                    ..Pose::UPRIGHT
                },
                0.05,
                placed([[0.0; 3]; 2]),
            ),
            on_its_hands(
                Pose {
                    advance: 0.08,
                    pitch: -0.1,
                    nod: -0.2,
                    middle: insides(lolling(2.0, 1.62, -0.3), 1.0),
                    ..Pose::UPRIGHT
                },
                0.01,
                placed([[0.0, 0.0, 0.05], [0.0; 3]]),
            ),
            on_its_hands(
                Pose {
                    advance: 0.08,
                    pitch: -0.1,
                    roll: 0.06,
                    nod: -0.1,
                    middle: insides(lolling(2.05, 1.2, 0.3), 2.0),
                    ..Pose::UPRIGHT
                },
                0.01,
                placed([[0.0, 0.0, 0.05], [0.0; 3]]),
            ),
        ],
        // The tongue still out, it tips over on one side and bites from
        // there.
        Manner::Double => [
            on_its_hands(
                Pose {
                    advance: 0.05,
                    pitch: 0.08,
                    roll: 0.26,
                    twist: -0.2,
                    nod: -0.6,
                    middle: insides(lolling(2.1, 1.5, -0.1), 1.5),
                    ..Pose::UPRIGHT
                },
                0.03,
                placed([[0.02, 0.0, 0.05], [0.0; 3]]),
            ),
            on_its_hands(
                Pose {
                    advance: 0.2,
                    pitch: -0.2,
                    roll: -0.24,
                    twist: 0.3,
                    nod: GAPING - 0.2,
                    middle: insides(lolling(2.3, 1.2, -0.3), 2.0),
                    ..Pose::UPRIGHT
                },
                0.02,
                placed([[0.03, 0.022, 0.13], [-0.005, 0.0, 0.03]]),
            ),
            on_its_hands(
                Pose {
                    advance: 0.16,
                    pitch: -0.12,
                    roll: -0.3,
                    twist: 0.5,
                    nod: GAPING - 0.06,
                    middle: insides(lolling(2.3, 1.0, -0.5), 3.0),
                    ..Pose::UPRIGHT
                },
                0.01,
                placed([[0.03, 0.012, 0.12], [0.0, 0.0, 0.03]]),
            ),
        ],
        Manner::Sweep | Manner::Crush => return None,
    })
}

fn ready(clock: f32) -> Pose {
    let body = Pose {
        pitch: 0.05,
        middle: insides(lolling(2.2, 0.53, 0.0), clock),
        ..Pose::UPRIGHT
    };
    on_its_hands(body, 0.006, placed([[0.0; 3]; 2]))
}

/// Awake and going nowhere, which is not [`idle`]: its jaws working and its
/// tongue feeling about, rocking on its hands.
pub(super) fn gaping(clock: f32) -> Pose {
    let (rock, sway) = ((clock * 1.7).sin(), (clock * 1.13).sin());
    // Every so often a shudder goes through the lid.
    let shaken = smooth(((clock * 0.9).sin() - 0.72) / 0.2) * (clock * 41.0).sin();
    let tongue = lolling(
        2.2 + 0.05 * rock,
        0.53 + 0.16 * (clock * 2.3).sin(),
        0.32 * sway,
    );
    let body = Pose {
        pitch: 0.05 + 0.03 * rock,
        roll: 0.045 * sway,
        nod: -0.04 + 0.1 * (clock * 2.3).sin() + 0.06 * shaken,
        middle: insides(tongue, clock),
        ..Pose::UPRIGHT
    };
    on_its_hands(body, 0.006 + 0.008 * rock, placed([[0.0; 3]; 2]))
}

/// Reared back on its hind hands, the front ones off the floor and spread,
/// its lid as far back as it goes.
pub(super) fn drawn_back() -> Pose {
    let body = Pose {
        advance: -0.06,
        pitch: 0.3,
        nod: -0.5,
        middle: insides(lolling(2.75, 1.5, -0.2), 0.0),
        ..Pose::UPRIGHT
    };
    let hands = placed([[0.02, 0.32, -0.08], [0.0; 3]]);
    on_its_hands(body, 0.09, hands)
}

/// Flung forward on to what it bites, the lid slammed down across it.
pub(super) fn landed() -> Pose {
    let body = Pose {
        advance: 0.2,
        pitch: -0.27,
        nod: GAPING - 0.2,
        middle: insides(lolling(2.3, 1.25, 0.1), 1.0),
        ..Pose::UPRIGHT
    };
    let hands = placed([[0.02, 0.022, 0.15], [-0.005, 0.0, 0.03]]);
    on_its_hands(body, 0.03, hands)
}

/// Worrying at it: jaws to, wrenched round and up.
pub(super) fn carried_through() -> Pose {
    let body = Pose {
        advance: 0.15,
        pitch: -0.12,
        roll: 0.16,
        twist: 0.3,
        nod: GAPING - 0.06,
        middle: insides(lolling(2.3, 1.0, 0.5), 2.0),
        ..Pose::UPRIGHT
    };
    let hands = placed([[0.03, 0.012, 0.12], [0.0, 0.0, 0.03]]);
    on_its_hands(body, 0.02, hands)
}

/// Knocked back on its end, its lid hanging loose and askew behind it.
pub(super) fn reeling() -> Pose {
    let body = Pose {
        advance: -0.16,
        pitch: 0.28,
        roll: -0.17,
        nod: -0.82,
        look: 0.16,
        middle: insides(lolling(2.6, 0.9, 0.75), 3.0),
        ..Pose::UPRIGHT
    };
    let hands = placed([[0.15, 0.07, -0.03], [0.05, 0.0, -0.06]]);
    on_its_hands(body, 0.0, hands)
}

/// A scuttle: short quick steps, waddling.
pub(super) fn gait() -> Gait {
    Gait {
        stride: 0.36,
        knee: 0.045,
        arm: 0.0,
        twist: 0.09,
        rock: 0.1,
        lean: 0.04,
    }
}

/// A bounding gallop.
pub(super) fn run_gait() -> Gait {
    Gait {
        stride: 0.62,
        knee: 0.07,
        arm: 0.0,
        twist: 0.05,
        rock: 0.06,
        lean: 0.06,
    }
}

/// How far either way of its place a hand goes at `gait`: as far as
/// [`steps`] takes it that it does.
fn step_of(gait: &Gait) -> f32 {
    let [root, elbow, wrist] = hind()[part::RIGHT];
    (root.distance(elbow) + elbow.distance(wrist)) * gait.stride.sin()
}

/// Going over the floor, each hand `late` (of the front pair and the hind,
/// right and left) radians behind `phase`: back with the ground while it is
/// down, and picked up as it comes through.
fn stepping(gait: &Gait, phase: f32, late: [[f32; 2]; 2]) -> Hands {
    let far = step_of(gait);
    let mut hands = placed([[0.0; 3]; 2]);
    for (pair, late) in hands.iter_mut().zip(late) {
        for (hand, late) in pair.iter_mut().zip(late) {
            let (s, c) = (phase - late).sin_cos();
            hand.y += gait.knee * c.max(0.0);
            hand.z -= far * s.asin() / FRAC_PI_2;
        }
    }
    hands
}

/// Waddling along, the hand across from each going with it, the box thrown
/// from side to side over them and the lid clapping.
pub(super) fn walking(_pose: Pose, gait: &Gait, phase: f32) -> Pose {
    let (s, c) = phase.sin_cos();
    let bob = (2.0 * phase).cos();
    let tongue = lolling(2.2 + 0.06 * bob, 0.53 - 0.2 * bob, 0.35 * c);
    let body = Pose {
        pitch: 0.03 - gait.lean + 0.03 * bob,
        roll: gait.rock * c,
        twist: gait.twist * s,
        nod: 0.12 + 0.16 * bob,
        middle: insides(tongue, 2.0 * phase),
        ..Pose::UPRIGHT
    };
    let hands = stepping(gait, phase, [[0.0, PI], [PI, 0.0]]);
    on_its_hands(body, 0.008 + 0.01 * bob, hands)
}

/// Bounding after a player: both hind hands, and then both in front, the
/// whole box thrown up between and its lid flung open as it goes over.
pub(super) fn running(_pose: Pose, gait: &Gait, phase: f32) -> Pose {
    let (s, c) = phase.sin_cos();
    // Up off its hind hands, over, and down on the front ones.
    let up = 0.5 - 0.5 * (phase + 0.6).cos();
    let tongue = lolling(2.5 + 0.1 * s, 0.9 + 0.55 * c, 0.3 * (phase + 1.0).sin());
    let body = Pose {
        pitch: 0.19 * s - gait.lean,
        roll: gait.rock * (phase + 0.4).cos(),
        twist: gait.twist * c,
        nod: 0.1 - 0.42 * s,
        middle: insides(tongue, 2.0 * phase),
        ..Pose::UPRIGHT
    };
    // Neither pair quite together.
    let hands = stepping(gait, phase, [[0.0, 0.35], [2.6, 2.95]]);
    on_its_hands(body, 0.012 + 0.045 * up, hands)
}

/// It has no charge. Were it ever set to one: down on its elbows.
pub(super) fn gathered() -> Pose {
    crouched(0.5)
}

pub(super) fn braced() -> Pose {
    crouched(1.0)
}

/// Sunk between its elbows, `k` of the way (0 to 1), its lid half to.
fn crouched(k: f32) -> Pose {
    let body = Pose {
        advance: -0.05 * k,
        pitch: -0.06 * k,
        nod: 0.45 * k,
        middle: insides(lolling(2.2, 0.53, 0.0), 0.0),
        ..Pose::UPRIGHT
    };
    let hands = placed([[0.02 * k, 0.0, 0.03 * k], [0.02 * k, 0.0, 0.0]]);
    on_its_hands(body, -0.06 * k, hands)
}

/// Rushing, `gone` tiles of the way; `phase` is where its stride then is.
pub(super) fn charging(_gone: f32, phase: f32) -> Pose {
    super::run(EnemyKind::Mimic, phase)
}

pub(super) fn worked_up(_feat: Feat) -> Pose {
    drawn_back()
}

pub(super) fn let_go(_feat: Feat) -> Pose {
    landed()
}

/// Seconds from one lift of its lid to the next, more or less, and by how
/// much: a hair.
const BREATHES: f32 = 8.0;
const A_HAIR: f32 = 0.055;

/// A chest standing where a chest might. It neither sways nor breathes; but
/// every six to ten seconds the lid comes up by a hair, stays there while a
/// breath might take, and settles.
pub(super) fn idle(_pose: Pose, clock: f32) -> Pose {
    let beat = clock / BREATHES;
    // Never quite when it is looked for.
    let late = 0.5 + 0.12 * (2.4 * beat.floor()).sin();
    let t = (beat - beat.floor() - late) * BREATHES;
    tucked(A_HAIR * smooth(t / 0.5) * (1.0 - smooth((t - 1.1) / 0.35)))
}

/// Dying: it rears once more and comes down on its boards, its hands flung
/// out flat round it, its lid back off its hinge and its tongue out across
/// the floor. What is left is a broken chest.
pub(super) fn dying(from: Pose, p: f32) -> Pose {
    let reared = Pose {
        pitch: 0.2,
        roll: 0.12,
        nod: -0.6,
        middle: insides(lolling(2.7, 1.9, 0.5), 0.0),
        ..Pose::UPRIGHT
    };
    let reared = on_its_hands(reared, 0.02, placed([[0.02, 0.1, 0.03], [0.03, 0.0, 0.0]]));
    let mut burst = insides(lolling(2.36, 0.72, 0.16), 0.0);
    // What was behind the boards has gone slack and fallen out.
    burst[0][part::LEFT].swing = 1.1;
    burst[1] = burst[1].map(|limb| Limb {
        swing: 1.2,
        bend: 1.3,
        ..limb
    });
    let down = Pose {
        roll: 0.07,
        twist: 0.1,
        nod: -0.78,
        look: 0.2,
        middle: burst,
        ..Pose::UPRIGHT
    };
    // Low enough that one edge of it is on the floor.
    let down = on_its_hands(
        down,
        0.022 - RAISED,
        placed([[0.075, -0.03, 0.06], [0.08, -0.03, -0.05]]),
    );
    let fall = ((p - 0.28) / 0.42).clamp(0.0, 1.0);
    from.mix(reared, smooth(p / 0.3)).mix(down, fall * fall)
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::glam::Vec2;

    /// Every corner of every triangle of it in `pose`, with the part that is
    /// of and its number there.
    fn corners(pose: &Pose, elite: bool) -> Vec<(usize, usize, Vec3)> {
        let at = part_transforms(&joints(), pose);
        let parts = models::MIMIC_RIG.parts(elite);
        let mut out = Vec::new();
        for (part, mesh) in parts.iter().enumerate() {
            for (i, &v) in mesh.indices.iter().enumerate() {
                let p = Vec3::from(mesh.vertices[v as usize].position);
                out.push((part, i, at[part].transform_point3(p)));
            }
        }
        out
    }

    #[test]
    fn idle_it_is_a_chest_to_the_eye() {
        let real = [Model::Chest, Model::ChestLid].map(models::build);
        let shut = tucked(0.0);
        for (part, i, p) in corners(&shut, false) {
            // The body is part 0 and the lid part 1, as their meshes are.
            let its = real.get(part).and_then(|m| Some((m, *m.indices.get(i)?)));
            match its {
                // Its boards are where a chest's are, to the width of a hair...
                Some((mesh, v)) => {
                    let off = p.distance(Vec3::from(mesh.vertices[v as usize].position));
                    assert!(off < 1e-4, "part {part}, {i}: {off} off");
                }
                // ...and nothing else of it is to be seen.
                None => assert!(models::mimic_inside(p), "part {part} shows at {p}"),
            }
        }
        // And there it stands: nothing of it moves but the lid, that by a
        // hair, and for little of the time.
        let mut lifts = Vec::new();
        let (mut up, mut n) = (0, 0);
        for i in 0..6000 {
            let clock = i as f32 * 0.02;
            let pose = idle(stand(), clock);
            assert_eq!(Pose { nod: 0.0, ..pose }, Pose { nod: 0.0, ..shut });
            let lid = shut.nod - pose.nod;
            assert!((0.0..=A_HAIR + 1e-4).contains(&lid), "{lid}");
            n += 1;
            if lid > 0.5 * A_HAIR {
                up += 1;
                if lifts.last().is_none_or(|&last| clock - last > 2.0) {
                    lifts.push(clock);
                }
            }
        }
        assert!(up * 5 < n, "{up} of {n}");
        for w in lifts.windows(2) {
            assert!((6.0..=10.0).contains(&(w[1] - w[0])), "{w:?}");
        }
    }

    #[test]
    fn an_elite_shut_is_only_a_richer_chest() {
        // What shows of its gear is iron on its lid.
        for (part, _, p) in corners(&tucked(0.0), true) {
            let outside = !models::mimic_inside(p);
            let proud = p.x.abs() > 0.301 || p.z.abs() > 0.25 || p.y > 0.42 || p.y < -0.0015;
            assert!(!proud, "part {part} at {p}");
            assert!(!outside || part <= part::HEAD, "part {part} shows at {p}");
        }
    }

    #[test]
    fn up_it_is_never_taken_for_a_chest_again() {
        let kind = EnemyKind::Mimic;
        for i in 0..400 {
            let clock = i as f32 * 0.05;
            for pose in [waiting(kind, clock), walk(kind, clock), run(kind, clock)] {
                let at = part_transforms(&joints(), &pose);
                // Its boards off the floor...
                let foot = at[part::TORSO]
                    .transform_point3(Vec3::new(0.0, RAISED, 0.0))
                    .y;
                assert!(foot > 0.05, "{clock}: {foot}");
                // ...and its mouth open, wider than any chest lifts its lid.
                assert!(pose.nod < GAPING - 0.35, "{clock}: {}", pose.nod);
            }
        }
    }

    #[test]
    fn one_at_the_player_s_heel_goes_there_on_its_hands() {
        let mut ally = Enemy::new(EnemyKind::Mimic, false, 1, Vec2::new(4.0, 4.0));
        ally.mind = Mind::Idle;
        assert!(ally.disguised());
        assert!(pose_of(&ally, 0.0, 0).nod > GAPING - A_HAIR - 1e-4);
        ally.prev_pos = ally.pos + Vec2::new(0.0, 0.02);
        for i in 0..40 {
            assert!(pose_of(&ally, 0.1 * i as f32, 0).nod < GAPING - 0.35);
        }
    }

    #[test]
    fn nothing_of_it_goes_through_the_floor() {
        let kind = EnemyKind::Mimic;
        let mut poses = vec![
            ("stand", stand()),
            ("back", drawn_back()),
            ("bite", landed()),
            ("worry", carried_through()),
            ("reel", reeling()),
            ("brace", braced()),
        ];
        for i in 0..24 {
            let phase = TAU * i as f32 / 24.0;
            poses.push(("walk", walk(kind, phase)));
            poses.push(("run", run(kind, phase)));
        }
        for i in 0..=10 {
            poses.push(("dying", dying(stand(), i as f32 / 10.0)));
        }
        for (name, pose) in &poses {
            for (part, _, p) in corners(pose, true) {
                assert!(p.y > -0.045, "{name}: part {part} at {p}");
                assert!(p.y < 1.0, "{name}: part {part} at {p}");
            }
        }
    }

    #[test]
    fn its_bite_is_a_lid_thrown_back_and_slammed() {
        let (ready, back, bite) = (stand(), drawn_back(), landed());
        assert!(back.nod < ready.nod - 0.4 && bite.nod > ready.nod + 0.7);
        // And it goes out to it: the front of its lid, much further than
        // where it stands.
        let lip = |pose: &Pose| {
            let at = part_transforms(&joints(), pose)[part::HEAD];
            // The front edge of the lid as it is modelled, open.
            let open = Vec3::new(0.0, 0.36 * GAPING.sin(), -0.36 * GAPING.cos());
            at.transform_point3(joints().neck + open)
        };
        assert!(
            lip(&bite).z < lip(&ready).z - 0.3,
            "{} {}",
            lip(&bite),
            lip(&ready)
        );
        assert!(lip(&bite).z < lip(&back).z - 0.45);
    }

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        blows::checks::well_struck(
            EnemyKind::Mimic,
            &[
                (Manner::Lunge, part::HEAD),
                (Manner::Jab, part::middle(0, part::RIGHT) + 1),
                (Manner::Double, part::HEAD),
            ],
        );
    }
}
