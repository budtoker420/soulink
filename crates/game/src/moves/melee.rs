//! How a set of moves is played: the weapon's grip at every moment of a
//! swing, a charge, a guard, a block and a parry. What the moves are is each
//! weapon's own (see [`super::one_handed`] and [`super::two_handed`]).

use std::f32::consts::TAU;

use engine::glam::{Mat4, Vec3};

use super::{Grip, attack_phases, skill_overlay, smooth, snap, sway, turn_of};
use crate::{
    combat::{CHARGE_START, Fighter, GUARD_BREAK_TIME, Outcome, Stance, Stroke, Swing},
    skills::Skill,
};

/// How a weapon travels to a [`Key`] from the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ease {
    /// From standing to standing: a draw back, a carry home.
    Smooth,
    /// Quickening all the way, to arrive at full speed: a blow falling.
    In,
    /// At full speed from the start, slowing to a stop: a blow carrying
    /// through.
    Out,
    /// At one speed throughout: the middle of a spin.
    Even,
}

impl Ease {
    fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Smooth => smooth(t),
            Ease::In => t * t,
            Ease::Out => 1.0 - (1.0 - t) * (1.0 - t),
            Ease::Even => t,
        }
    }
}

/// A place a move passes through: the weapon is at `grip` when `at` (0 to 1)
/// of the windup, or of the recovery, is done.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub at: f32,
    pub grip: Grip,
    pub ease: Ease,
}

/// Shorthand for a [`Key`], for the tables.
pub const fn key(at: f32, ease: Ease, grip: Grip) -> Key {
    Key { at, grip, ease }
}

/// One swing or thrust, as the places it passes through in order.
///
/// The windup starts from rest (a heavy from where its charge held it) and
/// its last key, at 1, is where the weapon is as the blow lands, whatever
/// the weapon's timing: so it is to be crossing what it hits then. The
/// recovery starts from there and ends back at rest, which is not written
/// down. The way home is the short way round: a weapon that has turned most
/// of a circle finishes the circle, and does not unwind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub windup: &'static [Key],
    pub recover: &'static [Key],
}

/// Everything a kind of swung weapon does in the player's hands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moveset {
    /// Held ready.
    pub rest: Grip,
    /// The chain's first step, its second, and its third, the finisher:
    /// each in one or more ways, taken in turn (see [`turn_of`]).
    pub steps: [&'static [Move]; 3],
    /// Where a heavy is held back as it charges.
    pub charged: Grip,
    /// How a heavy comes through from there.
    pub heavy: &'static [Move],
    /// The guard, up.
    pub guard: Grip,
}

impl Moveset {
    /// Every way this weapon makes `stroke`.
    pub fn ways(&self, stroke: Stroke) -> &'static [Move] {
        match stroke {
            Stroke::Light { step: 2 } => self.steps[1],
            Stroke::Light { step: 3 } | Stroke::Finisher => self.steps[2],
            Stroke::Heavy { .. } => self.heavy,
            Stroke::Light { .. } => self.steps[0],
        }
    }
}

/// `home`, turned by as many whole turns as bring it nearest to `from`.
fn nearest_turn(home: Grip, from: Grip) -> Grip {
    let near = |h: f32, f: f32| h + TAU * ((f - h) / TAU).round();
    Grip {
        pos: home.pos,
        pitch: near(home.pitch, from.pitch),
        roll: near(home.roll, from.roll),
        yaw: near(home.yaw, from.yaw),
    }
}

/// The grip `p` (0 to 1) of the way through `keys`, setting out from `from`;
/// past the last of them, on the way `home` if there is one.
fn along(keys: &[Key], from: Grip, home: Option<Grip>, p: f32) -> Grip {
    let (mut at, mut grip) = (0.0, from);
    for k in keys {
        if p < k.at {
            return grip.lerp(k.grip, k.ease.at((p - at) / (k.at - at).max(1e-4)));
        }
        (at, grip) = (k.at, k.grip);
    }
    match home {
        Some(home) => grip.lerp(
            nearest_turn(home, grip),
            smooth((p - at) / (1.0 - at).max(1e-4)),
        ),
        None => grip,
    }
}

impl Move {
    /// The grip `windup` (0 to 1) of the way to the blow, from `start`; or,
    /// that done, `recover` of the way from it to `rest`.
    pub fn grip(&self, start: Grip, rest: Grip, windup: f32, recover: f32) -> Grip {
        if windup < 1.0 {
            along(self.windup, start, None, windup)
        } else {
            let landed = self.windup.last().map_or(start, |k| k.grip);
            along(self.recover, landed, Some(rest), recover)
        }
    }
}

/// A broken guard: knocked down low to the right.
const BROKEN: Grip = Grip::new(0.32, -0.5, -0.42, -1.25, -0.45, 0.0);

/// Where a charge of `charge` (0 to 1) holds the weapon: deeper as it fills,
/// and shaking.
fn held_back(set: &Moveset, charge: f32, time: f32) -> Grip {
    let tremble = 0.004 * charge * (time * 47.0).sin();
    Grip {
        pos: set.charged.pos + Vec3::new(0.03, 0.03 + tremble, 0.03) * charge,
        pitch: set.charged.pitch + 0.15 * charge,
        ..set.charged
    }
}

/// Where a swung weapon is held right now, by its own `set` of moves. A
/// swing's keys are timed against the windup and the recovery apart, so the
/// weapon crosses what it hits as the blow lands, whatever its timing; a
/// heavy has already drawn back while it charged, so its windup is all blow.
/// The guard eases the weapon across the body; a parry snaps it out, a block
/// jolts it back towards the eye, and a broken guard drops it low for as
/// long as the break lasts.
pub fn melee_grip(set: &Moveset, fighter: &Fighter, time: f32, moving: bool) -> Grip {
    let (windup, recover) = attack_phases(fighter);
    let at_rest = Grip {
        pos: set.rest.pos + sway(time, moving),
        ..set.rest
    };
    let mut grip = match (fighter.swing, fighter.charge()) {
        (Swing::Ready, Some(charge)) => {
            let into = fighter.held.unwrap_or(0.0) - CHARGE_START;
            at_rest.lerp(held_back(set, charge, time), smooth(into / 0.12))
        }
        (Swing::Ready, None) => at_rest,
        // A skill moves the weapon its own way: Whirl round the whole view;
        // Master Stroke as the weapon's own heavy; the rest move the body, the weapon carried with it (see
        // [`skill_overlay`]).
        (_, _) if fighter.acting == Some(Skill::Whirl) => whirl_grip(at_rest, windup, recover),
        (_, _) if fighter.acting == Some(Skill::MasterStroke) => {
            master_grip(set, fighter, at_rest, time, windup, recover)
        }
        (_, _) if fighter.acting.is_some() => at_rest,
        _ => {
            let start = match fighter.stroke {
                Stroke::Heavy { charge } => held_back(set, charge, time),
                _ => at_rest,
            };
            let ways = set.ways(fighter.stroke);
            ways[turn_of(fighter, ways.len())].grip(start, at_rest, windup, recover)
        }
    };

    if fighter.guard_ease > 0.0 {
        grip = grip.lerp(set.guard, smooth(fighter.guard_ease));
    }
    match fighter.recoil {
        Some((Outcome::Parried, age)) => {
            let s = snap(age, 0.03, 0.05);
            grip.pos += Vec3::new(0.05, 0.06, -0.06) * s;
            grip.roll -= 0.55 * s;
            grip.pitch += 0.2 * s;
        }
        Some((Outcome::Blocked, age)) => {
            let s = snap(age, 0.02, 0.07);
            grip.pos += Vec3::new(0.0, -0.03, 0.07) * s;
            grip.pitch += 0.25 * s;
        }
        _ => {}
    }
    if let Stance::Broken { t } = fighter.stance {
        let age = GUARD_BREAK_TIME - t;
        let k = smooth(age / 0.06) * smooth(t / 0.12);
        grip = grip.lerp(BROKEN, k);
    }
    grip
}

/// Whirl: drawn far back out to the right, the blade lying level, swept
/// across the whole view to cross its middle as the blow lands, and on
/// round out to the left and away; then let drop out of sight below and
/// brought back up to rest. The camera stays where it is: the blade alone
/// goes round.
const WHIRL_BACK: Grip = Grip::new(0.36, -0.1, -0.36, -1.35, 0.0, -1.75);
const WHIRL_ACROSS: Grip = Grip::new(0.04, -0.2, -0.46, -1.57, 0.0, 0.0);
const WHIRL_ROUND: Grip = Grip::new(-0.38, -0.24, -0.34, -1.57, 0.0, 1.75);
const WHIRL_DOWN: Grip = Grip::new(-0.12, -0.62, -0.42, -2.5, 0.0, 0.6);
/// Where Whirl's beats fall: drawn back by this share of the windup; gone
/// round out to the left, and then dropped, by these shares of the
/// recovery.
const WHIRL_DRAWN: f32 = 0.55;
const WHIRL_GONE: f32 = 0.35;
const WHIRL_DROPPED: f32 = 0.55;

/// The grip `windup` (0 to 1) of the way through a whirl's windup, or
/// `recover` of the way through its recovery. Quickening into the middle
/// and slowing out of it, so it sweeps through rather than stopping there.
fn whirl_grip(rest: Grip, windup: f32, recover: f32) -> Grip {
    if windup < 1.0 {
        if windup < WHIRL_DRAWN {
            rest.lerp(WHIRL_BACK, smooth(windup / WHIRL_DRAWN))
        } else {
            let x = (windup - WHIRL_DRAWN) / (1.0 - WHIRL_DRAWN);
            WHIRL_BACK.lerp(WHIRL_ACROSS, x * x)
        }
    } else if recover < WHIRL_GONE {
        let x = recover / WHIRL_GONE;
        WHIRL_ACROSS.lerp(WHIRL_ROUND, 1.0 - (1.0 - x) * (1.0 - x))
    } else if recover < WHIRL_DROPPED {
        let x = (recover - WHIRL_GONE) / (WHIRL_DROPPED - WHIRL_GONE);
        WHIRL_ROUND.lerp(WHIRL_DOWN, smooth(x))
    } else {
        let x = (recover - WHIRL_DROPPED) / (1.0 - WHIRL_DROPPED);
        WHIRL_DOWN.lerp(rest, smooth(x))
    }
}

/// The share of a Master Stroke's windup in which the weapon is snatched
/// back to where a full charge would have held it; the rest is the blow.
const MASTER_DRAWN: f32 = 0.4;

/// A Master Stroke with a swung weapon, `windup` (0 to 1) of the way to the
/// blow or `recover` of the way through its recovery: the weapon's own
/// heavy, from a charge that is snatched and not held.
fn master_grip(
    set: &Moveset,
    fighter: &Fighter,
    rest: Grip,
    time: f32,
    windup: f32,
    recover: f32,
) -> Grip {
    let charged = held_back(set, 1.0, time);
    if windup < MASTER_DRAWN {
        return rest.lerp(charged, smooth(windup / MASTER_DRAWN));
    }
    let blow = (windup - MASTER_DRAWN) / (1.0 - MASTER_DRAWN);
    set.heavy[turn_of(fighter, set.heavy.len())].grip(charged, rest, blow, recover)
}

/// A swung weapon's transform in view space (see [`melee_grip`]).
pub fn melee_pose(set: &Moveset, fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    skill_overlay(
        fighter,
        melee_grip(set, fighter, time, moving).matrix(),
        time,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::CHARGE_FULL,
        items::WeaponKind,
        moves::{ViewPose, testing::*},
    };

    /// Every swung weapon and its set.
    fn sets() -> Vec<(WeaponKind, &'static Moveset)> {
        WeaponKind::ALL
            .into_iter()
            .filter_map(|k| match k.def().view {
                ViewPose::Swung(set) => Some((k, set)),
                _ => None,
            })
            .collect()
    }

    const STROKES: [Stroke; 4] = [
        Stroke::Light { step: 1 },
        Stroke::Light { step: 2 },
        Stroke::Finisher,
        Stroke::Heavy { charge: 1.0 },
    ];

    /// The grip of `kind` as `fighter` holds it, and a point half a tile up
    /// it.
    fn grip_and_tip(kind: WeaponKind, fighter: &Fighter) -> (Vec3, Vec3) {
        let m = held_pose(kind, fighter, 0.0);
        (at(m, Vec3::ZERO), at(m, Vec3::Y * 0.5))
    }

    /// The same, of a sword.
    fn sword(fighter: &Fighter) -> (Vec3, Vec3) {
        grip_and_tip(WeaponKind::Sword, fighter)
    }

    #[test]
    fn every_set_is_written_down_in_order() {
        for (kind, set) in sets() {
            for stroke in STROKES {
                let ways = set.ways(stroke);
                assert!(!ways.is_empty(), "{kind:?} {stroke:?}");
                assert!(ways.len() % 3 != 0, "{kind:?} {stroke:?}: see turn_of");
                for m in ways {
                    let ats = |keys: &[Key]| keys.iter().map(|k| k.at).collect::<Vec<_>>();
                    let (w, r) = (ats(m.windup), ats(m.recover));
                    assert_eq!(w.last(), Some(&1.0), "{kind:?} {stroke:?} never lands");
                    for ats in [&w, &r] {
                        assert!(ats.iter().all(|&a| a > 0.0 && a <= 1.0), "{ats:?}");
                        assert!(ats.is_sorted_by(|a, b| a < b), "{ats:?}");
                    }
                    assert!(r.last().is_none_or(|&a| a < 0.9), "no time to come home");
                }
            }
        }
    }

    #[test]
    fn every_stroke_starts_and_ends_at_rest_and_never_jumps() {
        for (kind, set) in sets() {
            let rest = held_pose(kind, &fighter_with(kind, Swing::Ready), 0.0);
            for stroke in STROKES {
                for way in 0..set.ways(stroke).len() {
                    let pose = |p: f32| held_pose(kind, &mid_stroke(kind, stroke, way, p), 0.0);
                    let name = format!("{kind:?} {stroke:?} {way}");
                    // A heavy starts from where its charge held it.
                    if matches!(stroke, Stroke::Heavy { .. }) {
                        let charged = Fighter {
                            held: Some(CHARGE_FULL),
                            ..fighter_with(kind, Swing::Ready)
                        };
                        assert!(
                            pose(0.0).abs_diff_eq(held_pose(kind, &charged, 0.0), 1e-3),
                            "{name}"
                        );
                    } else {
                        assert!(pose(0.0).abs_diff_eq(rest, 1e-3), "{name}");
                    }
                    assert!(pose(1.0).abs_diff_eq(rest, 1e-3), "{name}");
                    let tip = |p| at(pose(p), Vec3::Y * 0.5);
                    for i in 0..400 {
                        let p = i as f32 / 400.0;
                        let step = tip(p).distance(tip(p + 1.0 / 400.0));
                        assert!(step < 0.12, "{name} jumps {step} at {p}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_blow_lands_in_the_middle_of_the_view_still_moving() {
        for (kind, set) in sets() {
            let (low, high) = crate::models::bounds(kind.def().model);
            let (foot, head) = (low.y, high.y);
            for stroke in STROKES {
                for way in 0..set.ways(stroke).len() {
                    let name = format!("{kind:?} {stroke:?} {way}");
                    let f = mid_stroke(kind, stroke, way, 0.0);
                    let (windup, recover) = f.swing_times();
                    let total = windup + recover;
                    let pose =
                        |t: f32| held_pose(kind, &mid_stroke(kind, stroke, way, t / total), 0.0);
                    // Some of the weapon crosses the middle of the picture.
                    let nearest = (0..=20)
                        .map(|i| {
                            let y = foot + (head - foot) * i as f32 / 20.0;
                            let p = at(pose(windup), Vec3::Y * y);
                            on_screen(p, 16.0 / 9.0).length()
                        })
                        .fold(f32::MAX, f32::min);
                    assert!(nearest < 0.45, "{name} lands {nearest} from the middle");
                    let tip = |t: f32| at(pose(t), Vec3::Y * 0.5);
                    let moved = tip(windup * 0.85).distance(tip(windup));
                    assert!(moved > 0.05, "{name} is still as it lands: {moved}");
                }
            }
        }
    }

    #[test]
    fn the_ways_of_a_stroke_are_taken_in_turn_and_all_differ() {
        for (kind, set) in sets() {
            // Every stroke of a set, every way: no two look alike.
            let mut all = Vec::new();
            for stroke in STROKES {
                for way in 0..set.ways(stroke).len() {
                    let poses = [0.15, 0.3, 0.45, 0.6]
                        .map(|p| held_pose(kind, &mid_stroke(kind, stroke, way, p), 0.0));
                    all.push((format!("{stroke:?} {way}"), poses));
                }
            }
            for (i, (a, pa)) in all.iter().enumerate() {
                for (b, pb) in &all[i + 1..] {
                    let same = pa.iter().zip(pb).all(|(a, b)| a.abs_diff_eq(*b, 0.1));
                    assert!(!same, "{kind:?}: {a} looks like {b}");
                }
            }
        }
        // A third step without the stamina for the finisher looks the same.
        let plain = mid_stroke(WeaponKind::Sword, Stroke::Light { step: 3 }, 0, 0.0);
        let finisher = mid_stroke(WeaponKind::Sword, Stroke::Finisher, 0, 0.0);
        let set = |f: &Fighter| sets()[0].1.ways(f.stroke).to_vec();
        assert_eq!(set(&plain), set(&finisher));
    }

    #[test]
    fn a_weapon_turned_most_of_a_circle_finishes_it() {
        let rest = Grip::new(0.0, 0.0, 0.0, 0.0, 0.2, 0.0);
        let turned = Grip { roll: 5.5, ..rest };
        assert!((nearest_turn(rest, turned).roll - (0.2 + TAU)).abs() < 1e-5);
        assert_eq!(nearest_turn(rest, Grip { roll: 2.0, ..rest }), rest);
    }

    #[test]
    fn every_held_pose_stays_in_front_of_the_eye() {
        for (kind, set) in sets() {
            let mut fighters = Vec::new();
            for stroke in STROKES {
                for way in 0..set.ways(stroke).len() {
                    for i in 0..=40 {
                        fighters.push(mid_stroke(kind, stroke, way, i as f32 / 40.0));
                    }
                }
            }
            for i in 0..=10 {
                let k = i as f32 / 10.0;
                let f = fighter_with(kind, Swing::Ready);
                fighters.push(Fighter {
                    held: Some(CHARGE_START + 0.6 * k),
                    ..f.clone()
                });
                fighters.push(Fighter {
                    stance: Stance::Broken {
                        t: GUARD_BREAK_TIME * k,
                    },
                    ..f.clone()
                });
                fighters.push(Fighter {
                    guard_ease: k,
                    recoil: Some((Outcome::Parried, 0.2 * k)),
                    ..f
                });
            }
            for f in &fighters {
                let (g, t) = grip_and_tip(kind, f);
                assert!(g.z < -0.15 && t.z < -0.1, "{kind:?}: {g} {t} for {f:?}");
            }
        }
    }

    #[test]
    fn a_heavy_draws_back_and_holds_then_comes_through_big() {
        let rest = sword(&Fighter::default());
        let charging = |charge: f32| Fighter {
            held: Some(CHARGE_START + 0.12 + charge * (CHARGE_FULL - CHARGE_START - 0.12)),
            ..Fighter::default()
        };
        let (g0, t0) = sword(&charging(0.0));
        let (_, t1) = sword(&charging(1.0));
        // Drawn back: up, to the right and pulled well back towards the eye.
        assert!(t0.y > rest.1.y + 0.05 && g0.x > rest.0.x, "{g0} {t0}");
        assert!(t0.z > rest.1.z + 0.3, "{t0} vs {}", rest.1);
        // Deeper as it fills.
        assert!(t1.z > t0.z && t1.y >= t0.y - 0.01, "{t0} {t1}");
        // Held: the same pose a moment later, bar a tremble.
        let later = Fighter {
            held: charging(0.5).held.map(|h| h + 0.05),
            ..Fighter::default()
        };
        assert!((sword(&later).0 - sword(&charging(0.5)).0).length() < 0.05);
        // Loosed, it starts where the charge held it and lands further
        // across than a light.
        let heavy = Stroke::Heavy { charge: 1.0 };
        let loosed = sword(&Fighter {
            stroke: heavy,
            swing: Swing::WindingUp { t: 0.0 },
            ..Fighter::default()
        });
        assert!((loosed.1 - t0).length() < 0.15, "{loosed:?} vs {t0}");
        // Right through, it ends further across and lower than a light.
        let through = |s: Stroke| {
            let f = mid_stroke(WeaponKind::Sword, s, 0, 0.0);
            let (_, recover) = f.swing_times();
            let r = 0.22;
            sword(&Fighter {
                swing: Swing::Recovering { t: r * recover },
                ..f
            })
            .1
        };
        let (big, light) = (through(heavy), through(Stroke::Light { step: 1 }));
        assert!(big.x < light.x && big.y < light.y, "{big} {light}");
    }

    #[test]
    fn the_guard_raises_the_weapon_across_the_body() {
        let rest = sword(&Fighter::default());
        let up = Fighter {
            stance: crate::combat::Stance::Guarding { t: 0.5 },
            guard_ease: 1.0,
            ..Fighter::default()
        };
        let (g, t) = sword(&up);
        // Level, pointing left across the middle, higher than at rest.
        assert!(t.x < g.x - 0.3, "{g} {t}");
        assert!((t.y - g.y).abs() < 0.1, "{g} {t}");
        assert!(g.y > rest.0.y + 0.1);
        // Half raised is between the two.
        let half = Fighter {
            guard_ease: 0.5,
            ..up.clone()
        };
        let (_, mid) = sword(&half);
        assert!(mid.x < rest.1.x && mid.x > t.x);
        // A parry snaps it out sharply; a block jolts it back towards the eye.
        let parried = Fighter {
            recoil: Some((Outcome::Parried, 0.03)),
            ..up.clone()
        };
        let blocked = Fighter {
            recoil: Some((Outcome::Blocked, 0.02)),
            ..up.clone()
        };
        let (pg, _) = sword(&parried);
        let (bg, _) = sword(&blocked);
        assert!((pg - g).length() > 0.05, "{pg} {g}");
        assert!(pg.y > g.y);
        assert!(bg.z > g.z + 0.04, "{bg} {g}");
        // Both settle back into the guard.
        let settled = Fighter {
            recoil: Some((Outcome::Parried, 0.24)),
            ..up.clone()
        };
        assert!((sword(&settled).0 - g).length() < 0.02);
    }

    #[test]
    fn a_broken_guard_drops_the_weapon_low_until_it_passes() {
        let rest = sword(&Fighter::default());
        let broken = |left: f32| Fighter {
            stance: crate::combat::Stance::Broken { t: left },
            ..Fighter::default()
        };
        let (g, t) = sword(&broken(GUARD_BREAK_TIME * 0.5));
        assert!(g.y < rest.0.y - 0.15 && t.y < rest.1.y - 0.2, "{g} {t}");
        // Back at rest as it ends.
        let (g, _) = sword(&broken(0.001));
        assert!((g - rest.0).length() < 0.02);
    }

    #[test]
    fn a_whirl_sweeps_the_blade_across_the_whole_view_and_on_round() {
        for kind in [WeaponKind::Sword, WeaponKind::Mace, WeaponKind::Greataxe] {
            let f = |p| mid_skill(Skill::Whirl, Some(kind), p);
            let (windup, recover) = f(0.0).swing_times();
            let total = windup + recover;
            let tip = |p: f32| at(held_pose(kind, &f(p), 0.0), Vec3::Y * 0.5);
            let rest = tip(0.0);
            // Drawn far back out to the right...
            let back = tip(WHIRL_DRAWN * windup / total);
            assert!(back.x > rest.x + 0.3, "{kind:?}: {back} vs {rest}");
            // ...crossing the middle as the blow lands...
            let lands = tip(windup / total);
            assert!(lands.x.abs() < 0.2, "{kind:?}: {lands}");
            // ...and on round out to the left, out of sight at either end.
            let round = tip((windup + WHIRL_GONE * recover) / total);
            assert!(round.x < -0.6, "{kind:?}: {round}");
            for (end, side) in [(back, 1.0), (round, -1.0)] {
                let seen = on_screen(end, 4.0 / 3.0);
                assert!(seen.x * side > 1.0, "{kind:?}: {end} is {seen} on screen");
            }
            // Through the middle it never stops: the windup's last stretch
            // and the recovery's first both move it far.
            let just_before = tip((windup * 0.9) / total);
            let just_after = tip((windup + 0.1 * recover) / total);
            assert!(just_before.x > lands.x + 0.05 && just_after.x < lands.x - 0.05);
        }
    }
}
