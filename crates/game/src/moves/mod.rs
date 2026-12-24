//! How the weapon in the player's hands moves: where it is held at rest, how
//! it is drawn back, brought through and carried home, how it guards. Only
//! the picture is decided here; when a blow lands, how far it reaches and
//! what it does are the weapon's own (see [`crate::weapons`] and
//! [`crate::combat`]).
//!
//! Nothing here is stored between frames: a pose is a pure function of the
//! fighter's state and the clock, so it can be tested without a window.
//!
//! - [`melee`]: how a set of moves is played, and what every swung weapon
//!   shares (a broken guard, a parry's kick, Whirl).
//! - [`one_handed`] and [`two_handed`]: each swung weapon's own set.
//! - [`fencing`]: the Swashbuckler's skills.
//! - [`shooting`]: bows, crossbows, staffs and wands.
//!
//! `--moves <file.png>` pictures every move of the weapon in hand, moment by
//! moment.

mod fencing;
pub mod melee;
pub mod one_handed;
pub mod shooting;
pub mod two_handed;

use engine::glam::{Mat4, Vec3};

pub use melee::{Moveset, melee_pose};
pub use shooting::{arrows_in_hand, bow_pose, caster_pose, crossbow_pose};

use crate::{
    combat::{Attack, CHARGE_FULL, CHARGE_START, Fighter, Outcome, Stance, Stroke, Swing},
    items::WeaponKind,
    skills::Skill,
};

/// The share of a windup by which a swung weapon has turned from showing its
/// flat to leading with its edge.
const DRAWN_BY: f32 = 0.6;

/// How the player's view shows a weapon held: swung, drawn or cast. Each
/// kind of weapon names its own (see [`crate::weapons`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewPose {
    /// Swung or thrust, each kind by a set of moves of its own (see
    /// [`melee`]).
    Swung(&'static Moveset),
    /// Drawn and loosed (see [`shooting::bow_pose`]).
    Bow,
    /// Spanned and loosed (see [`shooting::crossbow_pose`]).
    Crossbow,
    /// A long caster, gripped low (see [`shooting::caster_pose`]).
    Staff,
    /// A short caster, held up at the side (see [`shooting::caster_pose`]).
    Wand,
}

/// Which of a weapon's `count` ways of making the same stroke this one is:
/// they are taken in turn, so that no two alike follow each other. A chain
/// is three strokes long, so a count that three divides would show the same
/// one at the same step for ever; keep to two, or four.
pub fn turn_of(fighter: &Fighter, count: usize) -> usize {
    fighter.strokes as usize % count.max(1)
}

/// A held weapon's transform in view space, posed as `view` says.
pub fn view_pose(view: ViewPose, fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    match view {
        ViewPose::Swung(set) => melee_pose(set, fighter, time, moving),
        ViewPose::Bow => bow_pose(fighter, time, moving),
        ViewPose::Crossbow => crossbow_pose(fighter, time, moving),
        ViewPose::Staff | ViewPose::Wand => caster_pose(view, fighter, time, moving),
    }
}

pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where a held weapon is and how it is turned, in view space (camera at the
/// origin looking down -Z, +X right, +Y up): the grip's position, then turns
/// about Y (`yaw`), Z (`roll`, positive tips the blade left) and X (`pitch`,
/// positive tips it back towards the eye), applied in that order to a model
/// standing upright with its grip at the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grip {
    pub pos: Vec3,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
}

impl Grip {
    pub const fn new(x: f32, y: f32, z: f32, pitch: f32, roll: f32, yaw: f32) -> Self {
        Self {
            pos: Vec3::new(x, y, z),
            pitch,
            roll,
            yaw,
        }
    }

    /// `k` of the way from this grip to `other`.
    pub fn lerp(self, other: Grip, k: f32) -> Grip {
        let mix = |a: f32, b: f32| a + (b - a) * k;
        Grip {
            pos: self.pos.lerp(other.pos, k),
            pitch: mix(self.pitch, other.pitch),
            roll: mix(self.roll, other.roll),
            yaw: mix(self.yaw, other.yaw),
        }
    }

    pub fn matrix(self) -> Mat4 {
        Mat4::from_translation(self.pos)
            * Mat4::from_rotation_y(self.yaw)
            * Mat4::from_rotation_z(self.roll)
            * Mat4::from_rotation_x(self.pitch)
    }
}

/// How far through the windup the attack is (0 to 1) and how far through
/// the recovery after it (0 to 1). Both 0 at rest.
fn attack_phases(fighter: &Fighter) -> (f32, f32) {
    let (windup, recover) = fighter.swing_times();
    match fighter.swing {
        Swing::Ready => (0.0, 0.0),
        Swing::WindingUp { t } => ((t / windup.max(1e-3)).clamp(0.0, 1.0), 0.0),
        Swing::Recovering { t } => (1.0, (t / recover.max(1e-3)).clamp(0.0, 1.0)),
    }
}

/// How much of a spell has gathered in the weapon in hand, 0 to 1: nothing
/// at rest, rising ever faster through the windup of a cast, and gone the
/// moment it leaves, since what gathered is the bolt. A weapon that casts
/// nothing gathers nothing, nor does a dry cast, which has no windup.
pub fn gathered(fighter: &Fighter) -> f32 {
    if fighter.weapon.attack != crate::combat::Attack::Magic {
        return 0.0;
    }
    match weapon_phases(fighter) {
        (windup, recover) if windup < 1.0 && recover == 0.0 => windup * windup,
        _ => 0.0,
    }
}

/// A sharp rise and a quick fall over `age` seconds: 0, up to 1 after
/// `rise`, back towards 0 with time constant `fall`.
fn snap(age: f32, rise: f32, fall: f32) -> f32 {
    if age < rise {
        age / rise
    } else {
        (-(age - rise) / fall).exp()
    }
}

/// How far through the skill under way the body is, 0 to 1 and back to
/// 0: the windup's share of it, then held, then let go over the rest of
/// the recovery. `hold` is the share of the recovery it is held for.
fn skill_ease(windup: f32, recover: f32, hold: f32) -> f32 {
    if windup < 1.0 {
        smooth(windup)
    } else if recover < hold {
        1.0
    } else {
        1.0 - smooth((recover - hold) / (1.0 - hold))
    }
}

/// A Death Mark in the hand: whatever is held is run straight out at the
/// one marked and its head tipped down onto them, held there a moment as
/// the mark settles, and brought back.
fn death_mark_hand(fighter: &Fighter, pose: Mat4) -> Mat4 {
    let (windup, recover) = attack_phases(fighter);
    let k = skill_ease(windup, recover, 0.4);
    about_grip(
        pose,
        Vec3::new(-0.03, 0.05, -0.1) * k,
        Mat4::from_rotation_x(-0.55 * k),
    )
}

/// An Unbind in the hand: hauled up high through the windup, as if every
/// string were gathered into it at once, then snatched down as they are cut
/// and let come back up to rest.
fn unbind_hand(fighter: &Fighter, pose: Mat4) -> Mat4 {
    /// The share of the recovery the snatch takes to come down.
    const SNATCH: f32 = 0.15;
    let (windup, recover) = attack_phases(fighter);
    let up = skill_ease(windup, recover, 0.0);
    let snatch = if windup < 1.0 {
        0.0
    } else if recover < SNATCH {
        smooth(recover / SNATCH)
    } else {
        1.0 - smooth((recover - SNATCH) / (1.0 - SNATCH))
    };
    about_grip(
        pose,
        Vec3::new(0.0, 0.13 * up - 0.16 * snatch, 0.02 * up),
        Mat4::from_rotation_x(0.3 * up - 0.5 * snatch),
    )
}

/// `pose` turned by `turn` about its own grip and moved by `shift`, both in
/// view space.
fn about_grip(pose: Mat4, shift: Vec3, turn: Mat4) -> Mat4 {
    let grip = pose.transform_point3(Vec3::ZERO);
    Mat4::from_translation(grip + shift) * turn * Mat4::from_translation(-grip) * pose
}

/// What a skill that moves the body does to whatever is held, laid over
/// the weapon's own pose. War Cry throws it out wide and up as the chest
/// opens, top tipped outward, shaking with the bellow while it is held,
/// then brings it back; Blink dips it quickly as the body drops through
/// the air, and lets it come back up. Shadowstep dips it quicker and turns
/// it as the body turns, and Coup de Grace drives it in and twists it (see
/// [`coup_beat`]). Anything else leaves it as it is.
fn skill_overlay(fighter: &Fighter, pose: Mat4, time: f32) -> Mat4 {
    let (windup, recover) = attack_phases(fighter);
    match fighter.acting {
        Some(Skill::WarCry) => {
            let k = skill_ease(windup, recover, 0.3);
            let shake = 0.005 * k * (time * 41.0).sin();
            about_grip(
                pose,
                Vec3::new(0.12, 0.13 + shake, 0.03) * k,
                Mat4::from_rotation_z(-0.5 * k) * Mat4::from_rotation_x(0.3 * k),
            )
        }
        Some(Skill::Blink) => {
            // No windup: it drops at once and comes back over the recovery.
            let k = if recover < 0.3 {
                smooth(recover / 0.3)
            } else {
                1.0 - smooth((recover - 0.3) / 0.7)
            };
            about_grip(
                pose,
                Vec3::new(0.0, -0.08, 0.03) * k,
                Mat4::from_rotation_x(-0.25 * k),
            )
        }
        // STAND-IN: the palm strike's
        Some(Skill::PalmStrike) => {
            // Drawn in to the hip, then driven straight out ahead and in to
            // the middle of the view, the foot of a long weapon first, to
            // be furthest out as it lands; held there a moment, and home.
            const DRAWN: f32 = 0.6;
            const HELD: f32 = 0.2;
            let (back, out) = if windup < DRAWN {
                (smooth(windup / DRAWN), 0.0)
            } else {
                let gone = ((windup - DRAWN) / (1.0 - DRAWN)).powi(2);
                let home = smooth((recover - HELD) / (1.0 - HELD));
                (1.0 - gone, gone * (1.0 - home))
            };
            about_grip(
                pose,
                Vec3::new(0.04, -0.03, 0.09) * back + Vec3::new(-0.16, 0.1, -0.3) * out,
                Mat4::from_rotation_x(0.2 * back + 0.85 * out),
            )
        }
        // STAND-IN: iron body's
        Some(Skill::IronBody) => {
            // Drawn in close across the chest and held there, braced.
            let k = skill_ease(windup, recover, 0.4);
            about_grip(
                pose,
                Vec3::new(-0.13, -0.03, 0.05) * k,
                Mat4::from_rotation_z(0.4 * k),
            )
        }
        // STAND-IN: the master stroke's
        Some(Skill::MasterStroke) => master_shot(fighter, pose, windup, recover),
        // STAND-IN: second nature's
        Some(Skill::SecondNature) => salute(pose, skill_ease(windup, recover, 0.2)),
        // STAND-IN: the death mark's
        Some(Skill::DeathMark) => death_mark_hand(fighter, pose),
        // STAND-IN: unbind's
        Some(Skill::Unbind) => unbind_hand(fighter, pose),
        // STAND-IN: the lunge's
        Some(Skill::Lunge) => fencing::lunge_pose(fighter, pose),
        // STAND-IN: en garde's
        Some(Skill::EnGarde) => fencing::en_garde_pose(fighter, pose, time),
        // STAND-IN: shadowstep's
        Some(Skill::Shadowstep) => {
            // As a Blink, but sooner down and turned with the body.
            let k = if recover < 0.2 {
                smooth(recover / 0.2)
            } else {
                1.0 - smooth((recover - 0.2) / 0.8)
            };
            about_grip(
                pose,
                Vec3::new(-0.06, -0.12, 0.04) * k,
                Mat4::from_rotation_y(0.45 * k) * Mat4::from_rotation_x(-0.3 * k),
            )
        }
        // STAND-IN: the coup de grace's
        Some(Skill::CoupDeGrace) => {
            let (shift, tip, twist) = coup_beat(windup, recover);
            about_grip(
                pose,
                shift,
                Mat4::from_rotation_z(twist) * Mat4::from_rotation_x(tip),
            )
        }
        _ => pose,
    }
}

/// Coup de Grace, from where the blade is held at rest: how far the hand has
/// moved, how far the point has tipped forward and how far the blade has
/// turned about its own length, in radians. Drawn back to the hip with the
/// point on the mark, driven in to the hilt, turned there, and brought home.
fn coup_beat(windup: f32, recover: f32) -> (Vec3, f32, f32) {
    const REST: (Vec3, f32, f32) = (Vec3::ZERO, 0.0, 0.0);
    const DRAWN: (Vec3, f32, f32) = (Vec3::new(0.02, -0.04, 0.15), -0.6, -0.5);
    const LANDS: (Vec3, f32, f32) = (Vec3::new(-0.11, 0.03, -0.1), -0.75, -0.5);
    const HILT: (Vec3, f32, f32) = (Vec3::new(-0.15, 0.05, -0.22), -0.8, -0.4);
    const TWISTED: (Vec3, f32, f32) = (Vec3::new(-0.13, 0.04, -0.19), -0.75, 1.5);
    let (from, to, k) = if windup < 0.45 {
        (REST, DRAWN, smooth(windup / 0.45))
    } else if windup < 1.0 {
        let x = (windup - 0.45) / 0.55;
        (DRAWN, LANDS, x * x)
    } else if recover < 0.15 {
        let x = 1.0 - recover / 0.15;
        (LANDS, HILT, 1.0 - x * x)
    } else if recover < 0.45 {
        (HILT, TWISTED, smooth((recover - 0.15) / 0.3))
    } else {
        (TWISTED, REST, smooth((recover - 0.45) / 0.55))
    };
    let mix = |a: f32, b: f32| a + (b - a) * k;
    (from.0.lerp(to.0, k), mix(from.1, to.1), mix(from.2, to.2))
}

/// What a Master Stroke adds to the bow's, the staff's or the wand's own
/// shot, played through as ever: it is drawn in close to the eye as it
/// gathers, and kicks up hard as it goes. A swung weapon's is its own heavy
/// (see [`melee`]) and is left as it is.
fn master_shot(fighter: &Fighter, pose: Mat4, windup: f32, recover: f32) -> Mat4 {
    if fighter.is_melee() {
        return pose;
    }
    let (close, kick) = if windup < 1.0 {
        (smooth(windup), 0.0)
    } else {
        let gone = (recover / 0.6).min(1.0);
        (
            1.0 - smooth(recover / 0.25),
            (gone * std::f32::consts::PI).sin(),
        )
    };
    about_grip(
        pose,
        Vec3::new(-0.04, 0.015, 0.05) * close + Vec3::new(0.0, 0.04, 0.04) * kick,
        Mat4::from_rotation_x(0.22 * kick),
    )
}

/// Second Nature: whatever is held is brought up and in before the face, as
/// if in salute, by `k` (0 to 1), and let down again.
fn salute(pose: Mat4, k: f32) -> Mat4 {
    about_grip(
        pose,
        Vec3::new(-0.08, 0.09, 0.03) * k,
        Mat4::from_rotation_z(0.3 * k) * Mat4::from_rotation_x(0.2 * k),
    )
}

/// What a skill with no move of its own yet does to whatever is held: it is
/// lifted a little and tipped back through the windup, held, and let down
/// over the recovery. One with no windup goes up at once as its recovery
/// begins.
// STAND-IN: until each of the later classes' skills has its own.
fn stand_in(fighter: &Fighter, pose: Mat4) -> Mat4 {
    let (windup, recover) = attack_phases(fighter);
    let (drawn, _) = fighter.swing_times();
    let k = if drawn > 0.0 {
        skill_ease(windup, recover, 0.3)
    } else if recover < 0.3 {
        smooth(recover / 0.3)
    } else {
        1.0 - smooth((recover - 0.3) / 0.7)
    };
    about_grip(
        pose,
        Vec3::new(0.0, 0.07, 0.02) * k,
        Mat4::from_rotation_x(0.3 * k),
    )
}

/// How far through its own attack the weapon is, as [`attack_phases`];
/// but a skill that moves the body leaves the weapon at rest in the hand.
fn weapon_phases(fighter: &Fighter) -> (f32, f32) {
    match fighter.acting {
        Some(Skill::WarCry | Skill::Blink) => (0.0, 0.0),
        // STAND-IN: the palm strike's
        Some(Skill::PalmStrike) => (0.0, 0.0),
        // STAND-IN: iron body's
        Some(Skill::IronBody) => (0.0, 0.0),
        // STAND-IN: the master stroke's
        Some(Skill::MasterStroke) => attack_phases(fighter),
        // STAND-IN: second nature's
        Some(Skill::SecondNature) => (0.0, 0.0),
        // STAND-IN: the death mark's
        Some(Skill::DeathMark) => (0.0, 0.0),
        // STAND-IN: unbind's
        Some(Skill::Unbind) => (0.0, 0.0),
        // STAND-IN: the lunge's
        Some(Skill::Lunge) => (0.0, 0.0),
        // STAND-IN: en garde's
        Some(Skill::EnGarde) => (0.0, 0.0),
        // STAND-IN: shadowstep's
        Some(Skill::Shadowstep) => (0.0, 0.0),
        // STAND-IN: the coup de grace's
        Some(Skill::CoupDeGrace) => (0.0, 0.0),
        _ => attack_phases(fighter),
    }
}

/// The idle sway of anything held, in view space. On the move it bobs
/// about as often as a sprinting player's feet land (see the footsteps in
/// [`crate::sound`]).
pub fn sway(time: f32, moving: bool) -> Vec3 {
    let rate = if moving { 8.5 } else { 1.6 };
    let size = if moving { 0.012 } else { 0.004 };
    Vec3::new(
        (time * rate * 0.5).sin() * size,
        (time * rate).sin().abs() * size,
        0.0,
    )
}

/// How far a weapon is turned about its own length in the hand at rest, in
/// radians, so that the flat of it shows: the wide side of an axe, the bend
/// of a crook. A bow or a crossbow is turned by its own pose.
fn shown_turn(kind: WeaponKind) -> f32 {
    match kind {
        WeaponKind::Bow | WeaponKind::Crossbow => 0.0,
        WeaponKind::Sword => 0.55,
        _ => 0.95,
    }
}

/// How much of [`shown_turn`] is left to a weapon right now, 0 to 1: all of
/// it at rest, none once it is drawn back, so that a cut always leads with
/// the edge, and all of it again as it comes home.
fn at_ease(fighter: &Fighter) -> f32 {
    let (windup, recover) = weapon_phases(fighter);
    let swing = if recover > 0.0 {
        smooth((recover - 0.3) / 0.7)
    } else {
        1.0 - smooth(windup / DRAWN_BY)
    };
    let charge = match (fighter.swing, fighter.charge()) {
        (Swing::Ready, Some(_)) => {
            let into = fighter.held.unwrap_or(0.0) - crate::combat::CHARGE_START;
            1.0 - smooth(into / 0.12)
        }
        // A heavy has drawn back already as it charged.
        (Swing::WindingUp { .. }, _) if matches!(fighter.stroke, Stroke::Heavy { .. }) => 0.0,
        _ => 1.0,
    };
    swing.min(charge)
}

/// A weapon of `kind` turned about its length as it is held right now.
pub fn turned(kind: WeaponKind, fighter: &Fighter) -> Mat4 {
    Mat4::from_rotation_y(shown_turn(kind) * at_ease(fighter))
}

/// One thing a weapon does in the hand, to be pictured (`--moves`).
#[derive(Debug, Clone)]
pub struct Showing {
    /// "cut 1", "heavy", "shot 2".
    pub name: String,
    /// The fighter doing it, from the start to the end of it.
    pub moments: Vec<Fighter>,
}

/// How many moments of each thing are pictured.
pub const MOMENTS: usize = 10;

/// `fighter` (at rest) `windup` (0 to 1) of the way through the windup of
/// the attack it is set up for, or, that done, `recover` of the way through
/// its recovery.
fn at_moment(fighter: &Fighter, windup: f32, recover: f32) -> Fighter {
    let (w, r) = fighter.swing_times();
    Fighter {
        swing: if windup < 1.0 {
            Swing::WindingUp { t: windup * w }
        } else {
            Swing::Recovering { t: recover * r }
        },
        ..fighter.clone()
    }
}

/// Everything the weapon `fighter` holds does in the hand, every way it does
/// it, moment by moment.
pub fn showings(view: ViewPose, fighter: &Fighter) -> Vec<Showing> {
    // Four moments up to the blow, then six as it carries through and home.
    const WINDUP: [f32; 4] = [0.3, 0.6, 0.8, 0.95];
    const RECOVER: [f32; 6] = [0.0, 0.12, 0.25, 0.45, 0.65, 0.85];
    let through = |f: &Fighter| -> Vec<Fighter> {
        WINDUP
            .iter()
            .map(|&w| at_moment(f, w, 0.0))
            .chain(RECOVER.iter().map(|&r| at_moment(f, 1.0, r)))
            .collect()
    };
    let mut all = Vec::new();
    if fighter.weapon.attack != Attack::Melee {
        for i in 0..shooting::ways(view) {
            all.push(Showing {
                name: format!("shot {}", i + 1),
                moments: through(&Fighter {
                    strokes: i as u32,
                    ..fighter.clone()
                }),
            });
        }
        return all;
    }
    let ViewPose::Swung(set) = view else {
        return all;
    };
    let strokes = [
        ("first", Stroke::Light { step: 1 }),
        ("second", Stroke::Light { step: 2 }),
        ("finisher", Stroke::Finisher),
        ("heavy", Stroke::Heavy { charge: 1.0 }),
    ];
    for (name, stroke) in strokes {
        for i in 0..set.ways(stroke).len() {
            all.push(Showing {
                name: format!("{name} {}", i + 1),
                moments: through(&Fighter {
                    stroke,
                    strokes: i as u32,
                    ..fighter.clone()
                }),
            });
        }
    }
    let share = |i: usize| i as f32 / (MOMENTS - 1) as f32;
    all.push(Showing {
        name: "charge".into(),
        moments: (0..MOMENTS)
            .map(|i| Fighter {
                held: Some(CHARGE_START + (CHARGE_FULL - CHARGE_START) * share(i)),
                ..fighter.clone()
            })
            .collect(),
    });
    // The guard goes up, then takes a blow, then turns one aside.
    all.push(Showing {
        name: "guard".into(),
        moments: (0..MOMENTS)
            .map(|i| Fighter {
                stance: Stance::Guarding { t: 0.1 * i as f32 },
                guard_ease: (i as f32 / 3.0).min(1.0),
                recoil: match i {
                    4..=6 => Some((Outcome::Blocked, 0.02 + 0.05 * (i - 4) as f32)),
                    7..=9 => Some((Outcome::Parried, 0.03 + 0.05 * (i - 7) as f32)),
                    _ => None,
                },
                ..fighter.clone()
            })
            .collect(),
    });
    all
}

/// What the tests of this module and its children share.
#[cfg(test)]
pub mod testing {
    use super::*;
    use crate::combat::FISTS;

    pub fn at(m: Mat4, p: Vec3) -> Vec3 {
        m.transform_point3(p)
    }

    /// Where `p` in view space falls in a picture of `aspect`, from -1 to 1
    /// across and up, through the game's camera.
    pub fn on_screen(p: Vec3, aspect: f32) -> engine::glam::Vec2 {
        let tan = (engine::Camera::default().fov_y / 2.0).tan();
        engine::glam::Vec2::new(p.x / (-p.z * tan * aspect), p.y / (-p.z * tan))
    }

    pub fn fighter_with(kind: WeaponKind, swing: Swing) -> Fighter {
        Fighter {
            weapon: crate::combat::Weapon::of(kind, 5.0),
            swing,
            ..Fighter::default()
        }
    }

    /// A fighter holding `kind` (fists for `None`), `p` of the way (0 to 1)
    /// through `skill`, its windup then its recovery.
    pub fn mid_skill(skill: Skill, kind: Option<WeaponKind>, p: f32) -> Fighter {
        let f = Fighter {
            weapon: kind.map_or(FISTS, |k| crate::combat::Weapon::of(k, 5.0)),
            acting: Some(skill),
            ..Fighter::default()
        };
        let (windup, recover) = f.swing_times();
        let t = p.clamp(0.0, 1.0) * (windup + recover);
        Fighter {
            swing: if t < windup {
                Swing::WindingUp { t }
            } else {
                Swing::Recovering { t: t - windup }
            },
            ..f
        }
    }

    /// The same fighter at rest, or swinging its weapon in the ordinary way
    /// `p` of the way through.
    pub fn at_rest(f: &Fighter) -> Fighter {
        Fighter {
            acting: None,
            swing: Swing::Ready,
            ..f.clone()
        }
    }
    pub fn swinging(f: &Fighter, p: f32) -> Fighter {
        let plain = at_rest(f);
        let (windup, recover) = plain.swing_times();
        let t = p * (windup + recover);
        Fighter {
            swing: if t < windup {
                Swing::WindingUp { t }
            } else {
                Swing::Recovering { t: t - windup }
            },
            ..plain
        }
    }

    /// The held pose of `f` with `kind` in hand, as the view draws it.
    pub fn held_pose(kind: WeaponKind, f: &Fighter, time: f32) -> Mat4 {
        view_pose(kind.def().view, f, time, false)
    }

    /// A fighter with `kind` in hand, `p` of the way (0 to 1) through the
    /// `way`th way it makes `stroke`, windup then recovery.
    pub fn mid_stroke(kind: WeaponKind, stroke: Stroke, way: usize, p: f32) -> Fighter {
        let f = Fighter {
            stroke,
            strokes: way as u32,
            ..fighter_with(kind, Swing::Ready)
        };
        swinging(&f, p)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn a_weapon_shows_its_flat_at_rest_and_leads_with_its_edge() {
        for kind in WeaponKind::ALL {
            let w = crate::combat::Weapon::of(kind, 5.0);
            let turn = |swing| turned(kind, &fighter_with(kind, swing));
            // Where the edge points, in the hand: forward is -z.
            let edge = |swing| turn(swing).transform_vector3(Vec3::NEG_Z);
            let rest = edge(Swing::Ready);
            match kind {
                WeaponKind::Bow | WeaponKind::Crossbow => {
                    assert_eq!(turn(Swing::Ready), Mat4::IDENTITY);
                }
                _ => assert!(rest.x < -0.4, "{kind:?} {rest}"),
            }
            let lands = edge(Swing::WindingUp { t: w.windup });
            assert!((lands - Vec3::NEG_Z).length() < 1e-3, "{kind:?} {lands}");
            let home = edge(Swing::Recovering { t: w.recover });
            assert!((home - rest).length() < 1e-3, "{kind:?} {home}");
        }
        // No jump as a charge begins, or as it is let go.
        let held = |t| Fighter {
            held: Some(t),
            ..Fighter::default()
        };
        assert!((at_ease(&held(CHARGE_START + 1e-4)) - 1.0).abs() < 1e-3);
        assert!(at_ease(&held(CHARGE_START + 0.2)) < 1e-3);
        assert!(
            at_ease(&mid_stroke(
                WeaponKind::Sword,
                Stroke::Heavy { charge: 1.0 },
                0,
                0.0
            )) < 1e-3
        );
    }

    /// Every skill with each weapon it can be used with.
    fn skills_in_hand() -> Vec<(Skill, WeaponKind)> {
        let mut all = Vec::new();
        for skill in Skill::ALL {
            for kind in WeaponKind::ALL {
                if skill
                    .def()
                    .needs
                    .met_by(&crate::skills::InHand::own(kind, 5.0))
                {
                    all.push((skill, kind));
                }
            }
        }
        all
    }

    #[test]
    fn a_skill_shows_in_the_hand_and_not_as_a_swing() {
        let all = skills_in_hand();
        // Every skill can be pictured with every kind of weapon it takes.
        for skill in Skill::ALL {
            assert!(all.iter().any(|&(s, _)| s == skill), "{skill:?}");
        }
        for (skill, kind) in all {
            let rest = held_pose(kind, &at_rest(&mid_skill(skill, Some(kind), 0.0)), 0.0);
            let mut moved = false;
            for i in 0..=40 {
                let p = i as f32 / 40.0;
                let f = mid_skill(skill, Some(kind), p);
                let pose = held_pose(kind, &f, 0.0);
                // Finite all through, and never inside the eye.
                assert!(pose.is_finite(), "{skill:?} {kind:?} at {p}");
                let grip = at(pose, Vec3::ZERO);
                let tip = at(pose, Vec3::Y * 0.5);
                assert!(
                    grip.z < -0.15 && tip.z < -0.1,
                    "{skill:?} {kind:?} at {p}: {grip} {tip}"
                );
                moved |= !pose.abs_diff_eq(rest, 0.05);
                // Not an ordinary swing at the same point: a skill that
                // moves the body leaves the weapon's own swing alone, and
                // the weapon's own skills move it their own way.
                if (0.3..=0.6).contains(&p) {
                    let plain = held_pose(kind, &swinging(&f, p), 0.0);
                    assert!(!pose.abs_diff_eq(plain, 0.02), "{skill:?} {kind:?} at {p}");
                }
            }
            assert!(moved, "{skill:?} {kind:?} never leaves rest");
            // It starts and ends at rest, so nothing pops.
            for p in [0.0, 1.0] {
                let pose = held_pose(kind, &mid_skill(skill, Some(kind), p), 0.0);
                assert!(pose.abs_diff_eq(rest, 1e-3), "{skill:?} {kind:?} at {p}");
            }
        }
    }

    #[test]
    fn a_war_cry_throws_whatever_is_held_wide_and_up() {
        for kind in [
            WeaponKind::Sword,
            WeaponKind::Bow,
            WeaponKind::Staff,
            WeaponKind::Wand,
        ] {
            let f = |p| mid_skill(Skill::WarCry, Some(kind), p);
            let (windup, recover) = f(0.0).swing_times();
            let grip = |p: f32| at(held_pose(kind, &f(p), 0.0), Vec3::ZERO);
            let rest = grip(0.0);
            let cried = grip(windup / (windup + recover));
            assert!(
                cried.y > rest.y + 0.08 && cried.x > rest.x + 0.08,
                "{kind:?}: {cried} vs {rest}"
            );
        }
    }

    #[test]
    fn a_blink_dips_the_hand_and_lets_it_come_back() {
        for kind in [WeaponKind::Sword, WeaponKind::Bow, WeaponKind::Staff] {
            let f = |p| mid_skill(Skill::Blink, Some(kind), p);
            let grip = |p: f32| at(held_pose(kind, &f(p), 0.0), Vec3::ZERO);
            let rest = grip(0.0);
            let dipped = grip(0.3);
            assert!(dipped.y < rest.y - 0.05, "{kind:?}: {dipped} vs {rest}");
        }
    }

    #[test]
    fn a_shadowstep_is_down_sooner_than_a_blink() {
        for kind in [WeaponKind::Sword, WeaponKind::Dagger, WeaponKind::Bow] {
            let height = |skill, p| {
                let f = mid_skill(skill, Some(kind), p);
                at(held_pose(kind, &f, 0.0), Vec3::ZERO).y
            };
            let (step, blink) = (height(Skill::Shadowstep, 0.15), height(Skill::Blink, 0.15));
            assert!(step < blink - 0.02, "{kind:?}: {step} vs {blink}");
        }
    }

    #[test]
    fn a_coup_de_grace_is_drawn_back_driven_in_and_twisted() {
        for kind in [WeaponKind::Sword, WeaponKind::Dagger] {
            let f = |p| mid_skill(Skill::CoupDeGrace, Some(kind), p);
            let (windup, recover) = f(0.0).swing_times();
            let total = windup + recover;
            let pose = |p: f32| held_pose(kind, &f(p), 0.0);
            let grip = |p: f32| at(pose(p), Vec3::ZERO);
            let rest = grip(0.0);
            assert!(grip(0.45 * windup / total).z > rest.z + 0.1, "{kind:?}");
            let hilt = (windup + 0.15 * recover) / total;
            assert!(grip(hilt).z < rest.z - 0.15, "{kind:?}");
            // The point leads all the way in.
            assert!(at(pose(hilt), Vec3::Y * 0.5).z < grip(hilt).z - 0.4);
            // Then it turns about its own length, going nowhere much.
            let twisted = (windup + 0.45 * recover) / total;
            assert!(grip(twisted).distance(grip(hilt)) < 0.06, "{kind:?}");
            let side = |p| pose(p).transform_vector3(Vec3::X);
            assert!(side(hilt).dot(side(twisted)) < 0.4, "{kind:?}");
        }
    }

    #[test]
    fn everything_a_weapon_does_can_be_pictured() {
        for kind in WeaponKind::ALL {
            let all = showings(kind.def().view, &fighter_with(kind, Swing::Ready));
            assert!(!all.is_empty(), "{kind:?}");
            for s in all {
                assert_eq!(s.moments.len(), MOMENTS, "{kind:?} {}", s.name);
                for f in &s.moments {
                    assert!(held_pose(kind, f, 0.0).is_finite(), "{kind:?} {}", s.name);
                }
            }
        }
    }
}
