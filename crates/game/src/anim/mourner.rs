//! How a mourner stands and moves. Each function answers for it where
//! [`super`] asks every kind in turn; see the one of the same name there for
//! what is asked.
//!
//! She has no legs to be seen. She drifts, her skirts coming on after her,
//! and everything she does with the rest of her is done with her back, her
//! long arms and her jaw.

use super::*;

/// The places of her hinges (see [`models::Joints::hinges`]).
const JAW: usize = 0;
const VEIL: usize = 1;
const SKIRT: usize = 2;
const HEM: usize = 3;

/// What her jaw, the tail of her veil, and the two halves of her skirts are
/// tipped to: the veil and the skirts hang back by it.
fn hung(jaw: f32, veil: f32, skirt: f32, hem: f32) -> [[f32; 2]; HINGES] {
    let mut hinges = [[0.0; 2]; HINGES];
    hinges[JAW][0] = jaw;
    hinges[VEIL][0] = veil;
    hinges[SKIRT][0] = skirt;
    hinges[HEM][0] = hem;
    hinges
}

/// The arms bent so that each wrist is `[in from its shoulder, up, ahead]`
/// of its shoulder, as modelled, their elbows down.
fn hands_at(right: [f32; 3], left: [f32; 3]) -> [Limb; 2] {
    let arms = models::MOURNER_RIG.joints.arms;
    [(0, right), (1, left)].map(|(side, [inward, up, ahead])| {
        let [shoulder, elbow, wrist] = arms[side];
        let (a, b) = (shoulder.distance(elbow), elbow.distance(wrist));
        // In the plane the arm bends in, which leans in over the chest.
        let down = (-up).signum() * inward.hypot(up);
        let far = down.hypot(ahead).clamp(0.05, a + b - 1e-3);
        let corner = |near: f32, other: f32| {
            let cos = (near * near + far * far - other * other) / (2.0 * near * far);
            cos.clamp(-1.0, 1.0).acos()
        };
        limb(
            ahead.atan2(down) - corner(a, b),
            -(inward / up.abs().max(1e-3)).atan() * (-up).signum(),
            corner(a, b) + corner(b, a),
        )
    })
}

/// Both forearms turned so that their palms are `turn` round from facing
/// front to facing in.
fn palms(arms: [Limb; 2], turn: f32) -> [Limb; 2] {
    let [right, left] = arms;
    [right.rolled(turn), left.rolled(-turn)]
}

/// Bowed, her head hanging, her hands half open before her.
pub(super) fn stand() -> Pose {
    Pose {
        bow: 0.2,
        nod: 0.24,
        arms: palms([limb(0.32, 0.06, 0.62), limb(0.4, 0.02, 0.78)], 0.9),
        hinges: hung(0.12, -0.14, 0.0, 0.0),
        ..Pose::UPRIGHT
    }
}

/// Her blows beside her plain one, each drawn back, landed and carried
/// through.
pub(super) fn blow(_who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    Some(match manner {
        // Both hands folded up by her cheeks like a mantis's; the left put
        // straight out at whoever's eyes, and the right dropped back for
        // what comes next.
        Manner::Jab => {
            let hit = Pose {
                advance: 0.12,
                pitch: -0.06,
                bow: 0.2,
                twist: -0.42,
                nod: -0.06,
                look: 0.36,
                arms: [
                    limb(-0.7, 0.4, 0.4).rolled(1.6),
                    limb(1.72, -0.08, 0.04).rolled(-2.4),
                ],
                hinges: hung(0.4, -0.2, 0.06, 0.08),
                ..stand()
            };
            [
                Pose {
                    pitch: 0.05,
                    bow: 0.04,
                    twist: 0.42,
                    nod: 0.12,
                    look: -0.36,
                    arms: [
                        limb(1.05, 0.55, 2.05).rolled(1.6),
                        limb(0.95, 0.85, 2.1).rolled(-1.6),
                    ],
                    hinges: hung(0.2, 0.0, -0.03, 0.0),
                    ..stand()
                },
                hit,
                Pose {
                    twist: -0.52,
                    bow: 0.27,
                    ..hit
                },
            ]
        }
        // The left still out in their face, and the right come up from
        // behind her hip under it, nails first.
        Manner::Double => {
            let hit = Pose {
                advance: 0.14,
                lift: 0.03,
                bow: 0.02,
                twist: 0.42,
                nod: -0.02,
                look: -0.3,
                arms: [
                    limb(1.5, -0.14, 0.3).rolled(2.4),
                    limb(0.2, 0.5, 0.6).rolled(-1.2),
                ],
                hinges: hung(0.65, 0.02, 0.06, 0.1),
                ..stand()
            };
            [
                Pose {
                    advance: 0.08,
                    pitch: -0.04,
                    bow: 0.38,
                    twist: -0.48,
                    nod: -0.18,
                    look: 0.5,
                    arms: [
                        limb(-0.75, 0.5, 0.3).rolled(1.6),
                        limb(1.8, -0.1, 0.1).rolled(-2.4),
                    ],
                    hinges: hung(0.5, -0.35, 0.02, 0.05),
                    ..stand()
                },
                hit,
                Pose {
                    bow: -0.12,
                    twist: 0.62,
                    arms: [limb(2.2, -0.3, 0.45).rolled(2.4), hit.arms[1]],
                    ..hit
                },
            ]
        }
        // Down on her own skirts with both arms swept up behind her and her
        // face put forward; and then the whole length of her, hands first.
        Manner::Lunge => {
            let hit = Pose {
                advance: 0.16,
                lift: 0.06,
                pitch: -0.3,
                bow: 0.82,
                nod: -0.85,
                arms: palms([limb(2.5, 0.02, 0.05), limb(2.35, 0.06, 0.12)], 2.4),
                hinges: hung(1.0, -0.45, 0.24, 0.3),
                ..stand()
            };
            [
                Pose {
                    advance: -0.14,
                    pitch: 0.04,
                    bow: 1.05,
                    nod: -0.9,
                    arms: palms([limb(-1.1, 0.62, 0.3), limb(-0.95, 0.7, 0.35)], 1.4),
                    hinges: hung(0.7, -0.9, -0.06, 0.04),
                    squash: 0.88,
                    ..stand()
                },
                hit,
                Pose {
                    bow: 0.98,
                    arms: palms([limb(2.0, -0.2, 0.3), limb(1.85, -0.16, 0.4)], 2.0),
                    hinges: hung(0.5, -0.6, 0.12, 0.2),
                    ..hit
                },
            ]
        }
        _ => return None,
    })
}
/// Drawn up, one hand of nails right back over her head, the other out
/// before her to take hold.
pub(super) fn drawn_back() -> Pose {
    let [_, left] = palms([Limb::default(), limb(1.25, 0.12, 0.35)], 2.2);
    Pose {
        pitch: 0.06,
        bow: -0.16,
        twist: -0.5,
        nod: 0.02,
        look: 0.42,
        arms: [limb(2.55, 0.34, 0.75).rolled(2.6), left],
        hinges: hung(0.5, -0.1, -0.06, 0.02),
        ..stand()
    }
}

/// The nails brought down across the front of her.
pub(super) fn landed() -> Pose {
    Pose {
        advance: 0.1,
        pitch: -0.08,
        bow: 0.46,
        twist: 0.36,
        nod: -0.2,
        look: -0.2,
        arms: [
            limb(1.42, -0.16, 0.14).rolled(2.6),
            limb(0.1, 0.4, 0.5).rolled(-1.2),
        ],
        hinges: hung(0.62, -0.3, 0.1, 0.12),
        ..stand()
    }
}

pub(super) fn carried_through() -> Pose {
    Pose {
        bow: 0.62,
        twist: 0.62,
        look: -0.4,
        arms: [
            limb(0.52, -0.5, 0.3).rolled(2.2),
            limb(-0.25, 0.45, 0.5).rolled(-1.2),
        ],
        hinges: hung(0.4, -0.4, 0.05, 0.16),
        ..landed()
    }
}

/// Struck back off her balance with her arms thrown out and her head
/// lolling: a keening stops here.
pub(super) fn reeling() -> Pose {
    Pose {
        advance: -0.08,
        lift: 0.03,
        pitch: 0.22,
        bow: -0.22,
        twist: 0.25,
        nod: 0.55,
        look: -0.35,
        arms: [
            limb(0.5, 1.05, 0.7).rolled(1.0),
            limb(0.2, 0.9, 0.95).rolled(-1.0),
        ],
        hinges: hung(0.42, 0.1, -0.22, -0.16),
        ..Pose::UPRIGHT
    }
}

/// She has no legs to walk on: she drifts.
pub(super) fn gait() -> Gait {
    Gait {
        stride: 0.0,
        knee: 0.0,
        arm: 0.05,
        twist: 0.05,
        rock: 0.03,
        lean: 0.05,
    }
}

pub(super) fn run_gait() -> Gait {
    Gait {
        arm: 0.1,
        twist: 0.08,
        rock: 0.045,
        lean: 0.1,
        ..gait()
    }
}

/// Her skirts blown back `by` as she goes, the hem of them after the rest,
/// and swinging from side to side with her.
fn trailing(pose: &mut Pose, by: f32, phase: f32) {
    let sway = |lag: f32| (phase - lag).sin();
    pose.hinges[SKIRT] = [by + 0.03 * sway(0.6), 0.07 * sway(0.8)];
    pose.hinges[HEM] = [1.1 * by + 0.07 * sway(1.5), 0.1 * sway(1.7)];
    pose.hinges[VEIL] = [-pose.bow + 1.6 * by + 0.05 * sway(1.2), 0.06 * sway(1.0)];
}

/// Drifting, one hand feeling ahead of her and the other left behind.
pub(super) fn walking(mut pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    pose.lift += 0.02 + 0.012 * (phase * 0.7).sin();
    pose.pitch -= 0.05;
    pose.nod += 0.05 * (phase - 0.7).sin();
    pose.arms = palms(
        [
            limb(0.82 + 0.06 * phase.sin(), 0.04, 0.6),
            limb(-0.12 + 0.05 * phase.cos(), 0.2, 0.35),
        ],
        1.4,
    );
    trailing(&mut pose, 0.13, phase);
    pose
}

/// Blown along at a slant with both arms out for whoever is there.
pub(super) fn running(mut pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    pose.lift += 0.035 + 0.015 * (phase * 1.4).sin();
    pose.pitch -= 0.16;
    pose.nod = -0.1 + 0.05 * (phase - 0.7).sin();
    pose.arms = palms(
        [
            limb(1.42 + 0.08 * phase.sin(), 0.1, 0.18),
            limb(1.2 - 0.08 * phase.sin(), 0.14, 0.4),
        ],
        2.4,
    );
    trailing(&mut pose, 0.24, phase);
    pose.hinges[JAW][0] = 0.35;
    pose
}

/// Doubled over arms folded hard on her belly, her face hidden.
pub(super) fn gathered() -> Pose {
    Pose {
        bow: 0.92,
        nod: 0.55,
        arms: palms(hands_at([0.15, -0.24, 0.1], [0.14, -0.2, 0.13]), 0.2),
        hinges: hung(0.0, -0.75, 0.0, 0.02),
        ..Pose::UPRIGHT
    }
}

pub(super) fn braced() -> Pose {
    Pose {
        advance: 0.04,
        bow: 0.62,
        nod: -0.3,
        arms: palms([limb(-0.2, 0.3, 0.4), limb(-0.1, 0.34, 0.5)], 1.4),
        hinges: hung(0.3, -0.5, 0.08, 0.1),
        ..Pose::UPRIGHT
    }
}

/// Rushing, `gone` tiles of the way; `phase` is where its stride then is.
pub(super) fn charging(_gone: f32, phase: f32) -> Pose {
    Pose {
        advance: 0.1,
        ..super::run(EnemyKind::Mourner, phase)
    }
}

/// The top of her keening: bent back with her throat to the roof, her jaw
/// down on her chest and both arms straight out from her sides.
pub(super) fn worked_up(_feat: Feat) -> Pose {
    Pose {
        lift: 0.05,
        pitch: 0.05,
        bow: -0.42,
        nod: -0.72,
        arms: palms([limb(0.1, 1.42, 0.12), limb(0.05, 1.5, 0.12)], -0.4),
        hinges: hung(1.0, 0.45, -0.1, -0.16),
        ..Pose::UPRIGHT
    }
}

/// Let go: flung forward over it, her arms thrown up and out as far as they
/// reach.
pub(super) fn let_go(_feat: Feat) -> Pose {
    Pose {
        lift: 0.07,
        advance: 0.08,
        bow: 0.12,
        nod: -0.62,
        arms: palms([limb(0.5, 2.1, 0.05), limb(0.45, 2.2, 0.05)], 0.6),
        hinges: hung(1.15, 0.5, 0.16, 0.3),
        ..Pose::UPRIGHT
    }
}

/// The shares of a keening by which she is doubled up over it, and by which
/// she has risen with it to her full height; what is left is letting it go.
const DOUBLED: f32 = 0.2;
const RISEN: f32 = 0.88;

/// Keening, `p` of the way (0 to 1) from `from`: down over her folded arms,
/// then up out of them as it climbs, slowly at first, shaking harder and
/// harder, her jaw coming open before the rest of her does.
pub(super) fn keening(from: Pose, p: f32, clock: f32) -> Pose {
    let rise = ((p - DOUBLED) / (RISEN - DOUBLED)).clamp(0.0, 1.0);
    let up = 0.35 * rise + 0.65 * smooth(rise);
    let mut pose = from
        .mix(gathered(), smooth(p / DOUBLED))
        .mix(worked_up(Feat::Keen), up);
    pose.hinges[JAW][0] = pose.hinges[JAW][0].max(smooth(1.6 * rise));
    let loosed = ((p - RISEN) / (1.0 - RISEN)).clamp(0.0, 1.0);
    let shaking = rise * (1.0 - loosed);
    pose.roll += 0.03 * shaking * (clock * 29.0).sin();
    pose.look += 0.07 * shaking * (clock * 37.0).sin();
    pose.hinges[HEM][1] += 0.12 * shaking * (clock * 9.0).sin();
    pose.mix(let_go(Feat::Keen), loosed * loosed)
}

/// Weeping into her hands, her back going with it; now and then a sob
/// catches, and she lifts her face out of them to see who is there.
pub(super) fn idle(_pose: Pose, clock: f32) -> Pose {
    let slow = clock * 0.62;
    // Sobs come three or four together, and then a long breath.
    let sob = (clock * 5.2).sin().max(0.0).powi(2) * (0.35 + 0.65 * (slow * 1.3).sin().max(0.0));
    let weeping = Pose {
        bow: 0.42 + 0.06 * sob + 0.02 * slow.sin(),
        nod: 0.5 + 0.09 * sob,
        look: 0.05 * (slow * 0.7).sin(),
        roll: 0.02 * (slow * 0.9).sin(),
        arms: palms(
            hands_at([0.055, 0.005, 0.175], [0.062, -0.012, 0.165]),
            0.12,
        ),
        hinges: hung(0.16 + 0.2 * sob, -0.36, 0.0, 0.02 * slow.cos()),
        ..Pose::UPRIGHT
    };
    let aware = Pose {
        bow: 0.24,
        nod: -0.12,
        look: 0.45 * (slow * 0.37).cos().signum(),
        arms: palms(hands_at([0.05, -0.14, 0.2], [0.055, -0.17, 0.18]), 0.4),
        hinges: hung(0.34, -0.2, 0.0, 0.0),
        ..weeping
    };
    let looks = smooth(((slow * 0.74).sin() - 0.72) / 0.2);
    weeping.mix(aware, looks)
}

/// Dying: her back goes, and she folds down into her own skirts as if there
/// had been nothing else in them, her arms out along the floor before her.
pub(super) fn dying(from: Pose, p: f32) -> Pose {
    let sunk = Pose {
        advance: 0.02,
        pitch: 0.0,
        roll: 0.05,
        bow: 0.75,
        twist: 0.12,
        nod: 0.75,
        look: 0.1,
        arms: palms([limb(0.9, 0.2, 0.5), limb(0.6, 0.35, 0.8)], 1.6),
        squash: 0.55,
        hinges: hung(0.5, -0.5, -0.05, -0.1),
        ..from
    };
    let heap = Pose {
        advance: 0.06,
        roll: 0.09,
        bow: 1.5,
        twist: 0.3,
        nod: 0.35,
        look: 0.5,
        arms: palms([limb(2.7, 0.35, 0.15), limb(2.35, 0.7, 0.5)], 2.6),
        squash: 0.24,
        hinges: hung(0.75, -0.25, 0.1, 0.05),
        ..sunk
    };
    from.mix(sunk, smooth(p / 0.55))
        .mix(heap, smooth((p - 0.35) / 0.55))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIND: EnemyKind = EnemyKind::Mourner;

    fn placed(pose: &Pose) -> [Mat4; part::COUNT] {
        part_transforms(&models::MOURNER_RIG.joints, pose)
    }

    fn wrists(pose: &Pose) -> [Vec3; 2] {
        let parts = placed(pose);
        [0, 1].map(|s| {
            let at = models::MOURNER_RIG.joints.arms[s][2];
            parts[part::forearm(s)].transform_point3(at)
        })
    }

    /// The crown of her head and the point of her chin.
    fn face(pose: &Pose) -> (Vec3, Vec3) {
        let parts = placed(pose);
        (
            parts[part::HEAD].transform_point3(Vec3::new(0.0, 1.09, -0.035)),
            parts[part::hinged(JAW)].transform_point3(Vec3::new(0.0, 0.91, -0.11)),
        )
    }

    #[test]
    fn she_weeps_into_her_hands_and_now_and_then_looks_up() {
        let (mut hidden, mut out) = (0, 0);
        for i in 0..600 {
            let pose = idle(stand(), i as f32 * 0.1);
            let parts = placed(&pose);
            let mouth = parts[part::HEAD].transform_point3(Vec3::new(0.0, 0.98, -0.12));
            let [r, l] = wrists(&pose);
            let off = r.distance(mouth).max(l.distance(mouth));
            if off < 0.14 {
                hidden += 1;
            }
            if off > 0.17 && pose.nod < 0.1 {
                out += 1;
            }
        }
        assert!(hidden > 350 && out > 20, "{hidden} {out}");
    }

    #[test]
    fn a_keening_starts_doubled_up_and_ends_as_tall_and_wide_as_she_goes() {
        let ready = stand();
        let at = |p: f32| keening(ready, p, 0.0);
        let crown = |p: f32| face(&at(p)).0.y;
        let wide = |p: f32| {
            let [r, l] = wrists(&at(p));
            r.x - l.x
        };
        assert!(crown(DOUBLED) < crown(0.0) - 0.15, "{}", crown(DOUBLED));
        assert!(
            crown(0.8) > crown(0.0) - 0.02,
            "{} {}",
            crown(0.8),
            crown(0.0)
        );
        assert!(wide(DOUBLED) < 0.25 && wide(0.86) > 0.85, "{}", wide(0.86));
        // Rising all the way to her full height, so that how far it has got
        // can be read; there she only bends back.
        for i in 0..9 {
            let p = DOUBLED + 0.05 * i as f32;
            assert!(crown(p + 0.05) > crown(p) - 0.01, "{p}");
        }
        // Her mouth comes open first, and a great deal wider than for a blow.
        assert!(at(0.6).hinges[JAW][0] > 0.6);
        assert!(at(1.0).hinges[JAW][0] > 1.6 * drawn_back().hinges[JAW][0]);
        // Thrown up over her head, and nothing like the rake of her nails.
        let [r, l] = wrists(&at(1.0));
        let [_, low] = wrists(&drawn_back());
        assert!(r.y > 1.05 && l.y > 1.05 && low.y < 1.0, "{r} {l} {low}");
    }

    #[test]
    fn her_skirts_stay_over_the_floor_and_hang_however_she_bows() {
        let mesh = models::build_parts(Model::Mourner, false).unwrap();
        let lowest = |pose: &Pose| {
            let parts = placed(pose);
            [part::hinged(SKIRT), part::hinged(HEM)]
                .into_iter()
                .flat_map(|i| {
                    let m = parts[i];
                    mesh[i]
                        .vertices
                        .iter()
                        .map(move |v| m.transform_point3(v.position.into()).y)
                })
                .fold(f32::MAX, f32::min)
        };
        for name in POSE_NAMES {
            let low = lowest(&named(KIND, name).unwrap());
            // Dragging on it a little, where she leans into her going.
            assert!((-0.075..0.12).contains(&low), "{name}: {low}");
        }
        let (up, bowed) = (placed(&stand()), placed(&gathered()));
        let hem = Vec3::new(0.0, 0.0, 0.07);
        let at = |parts: &[Mat4; part::COUNT]| parts[part::hinged(HEM)].transform_point3(hem);
        assert!(at(&up).distance(at(&bowed)) < 0.03);
    }

    #[test]
    fn she_dies_into_a_heap_of_her_own_cloth() {
        let mesh = models::build_parts(Model::Mourner, false).unwrap();
        let parts = placed(&dying(stand(), 1.0));
        let tops = mesh.iter().zip(parts).flat_map(|(mesh, m)| {
            mesh.vertices
                .iter()
                .map(move |v| m.transform_point3(v.position.into()))
        });
        for p in tops {
            assert!(p.y < 0.36 && p.y > -0.08, "{p}");
        }
    }

    #[test]
    fn her_blows_are_told_apart_and_land_ahead_of_her() {
        blows::checks::well_struck(
            KIND,
            &[
                (Manner::Jab, part::forearm(part::LEFT)),
                (Manner::Double, part::forearm(part::RIGHT)),
                (Manner::Lunge, part::forearm(part::RIGHT)),
            ],
        );
        // Right down for the lunge, where a keening folds her arms.
        let crown = |name: &str| face(&named(KIND, name).unwrap()).0.y;
        assert!(crown("lunge-up") < crown("windup") - 0.15);
    }

    #[test]
    fn her_hands_go_out_one_after_the_other_or_both_at_once() {
        let at = |name: &str| wrists(&named(KIND, name).unwrap());
        let ([_, folded], [_, out]) = (at("jab-up"), at("jab"));
        assert!(out.z < folded.z - 0.25 && out.z < -0.4, "{folded} {out}");
        // The left is where the jab left it while the right comes up.
        let ([low, held], [up, _]) = (at("double-up"), at("double"));
        assert!(held.distance(out) < 0.16, "{held} {out}");
        assert!(
            low.z > 0.05 && up.y > low.y + 0.3 && up.z < -0.35,
            "{low} {up}"
        );
        let (back, thrown) = (at("lunge-up"), at("lunge"));
        for s in [0, 1] {
            assert!(
                back[s].z > 0.05 && thrown[s].z < -0.6,
                "{back:?} {thrown:?}"
            );
        }
    }
}
