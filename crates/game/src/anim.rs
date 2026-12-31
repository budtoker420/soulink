//! How creatures move. A creature's mesh is cut into rigid parts (see
//! [`models::part`]): torso, head, and two-part arms and legs. A [`Pose`]
//! is a handful of joint angles; this module chooses the pose for whatever
//! an enemy is doing (standing, walking, running, drawing back for a blow,
//! striking, gathering itself to charge, charging, flinching, reeling,
//! dying) and turns it into one transform per part.
//!
//! Nothing here is stored between frames: a pose is a pure function of the
//! enemy's state and the clock, so it can be tested without a window.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use engine::glam::{Mat4, Quat, Vec3};

use crate::{
    actors::standing,
    combat::{
        BLOCKED_TIME, DEATH_TIME, Enemy, EnemyKind, Feat, HURT_TIME, LAIR_HASTE, Manner, Mind,
        RISE_TIME, TRACKING,
    },
    hook,
    items::WeaponKind,
    models::{self, Joints, Model, part},
    poison::Lasting,
};

mod blows;
mod cinder_drake;
mod grub;
mod mimic;
mod mourner;
mod slag_golem;

/// How much bigger an elite stands than its ordinary kind.
pub const ELITE_SCALE: f32 = 1.15;
/// An elite is told apart by its size and the gear it wears (see
/// [`models::build_parts`]), not by a recolour: this only darkens it a shade.
pub const ELITE_TINT: Vec3 = Vec3::new(0.88, 0.86, 0.84);
/// The flash of something that has just been hit.
pub const HURT_TINT: Vec3 = Vec3::new(1.0, 0.3, 0.3);
/// What something with all the poison in it that it can hold comes to: a
/// sick green, over whatever else it is.
pub const POISON_TINT: Vec3 = Vec3::new(0.5, 1.15, 0.4);
/// What one with a Death Mark on it comes to: the pallor of a corpse, dim,
/// grey and cold, where poison is a warmer green and brighter, and the raised are
/// brighter again and have a light of their own.
pub const MARK_TINT: Vec3 = Vec3::new(0.5, 0.74, 0.62);
/// What one bleeding as hard as it can comes to: its own blood all down it,
/// duller than the flash of a hit and there as long as it bleeds.
pub const BLEED_TINT: Vec3 = Vec3::new(0.86, 0.4, 0.34);
/// What a chilled one comes to: rimed over, a blue brighter than life that
/// nothing else down there is.
pub const CHILL_TINT: Vec3 = Vec3::new(0.62, 0.92, 1.4);
/// What one that has heard a mourner's keening comes to: paler than life and
/// violet with it, a colour nothing else down here goes. It fades over the
/// last second of it.
pub const KEENED_TINT: Vec3 = Vec3::new(1.4, 0.95, 1.62);
/// Seconds before a Death Mark runs out that it begins to fade.
const MARK_FADES: f32 = 2.0;
/// What a slain bloat's skin comes to as it is about to burst: lit sickly
/// yellow-green from within.
pub const SWELL_TINT: Vec3 = Vec3::new(1.75, 1.8, 0.75);

/// The share of a windup spent drawing back; the rest is the blow coming
/// down, so that it arrives as the windup ends and the damage lands.
const DRAW_BACK: f32 = 0.7;
/// Seconds the blow carries on through after it lands.
const FOLLOW_THROUGH: f32 = 0.12;
/// Seconds to come back to a ready stance after the follow-through.
const SETTLE: f32 = 0.4;
/// Seconds after a crossbow's shot by which it is dipped, by which its
/// string has been hauled back, and by which it is up again: all of it well
/// inside the long recovery it has (see [`crate::combat::Arms::recover`]).
const DIPPED: f32 = 0.35;
const HAULED: f32 = 1.05;
const SPANNED: f32 = 1.55;
/// The arm that spans a crossbow, once the string is back at the nut.
const HAUL: Limb = limb(0.25, -1.07, 1.33);
/// Seconds a staggered enemy takes to be thrown into its reel.
const REEL_IN: f32 = 0.08;
/// Seconds at the end of a stagger spent finding its feet again.
const REEL_OUT: f32 = 0.2;
/// The share of a brace spent gathering itself (the ghoul dropping flat,
/// the brute rearing to roar, the lord turning side on) before it settles,
/// by the time its facing locks, into the set it charges from.
const GATHER: f32 = 0.35;
/// Seconds of brace, and tiles of charge, taken for a kind that has no
/// charge of its own, should one ever be in those minds.
const STAND_IN_BRACE: f32 = 0.5;
const STAND_IN_CHARGE: f32 = 5.0;
/// Tiles a charge takes to come out of its brace into its full stride.
const BREAK_OUT: f32 = 0.5;
/// The share of a feat's windup spent working up to it, and where in it the
/// feat begins to come down.
const FEAT_UP: f32 = 0.55;
const FEAT_DOWN: f32 = 0.85;
/// The share of a burst bloat's dying its belly takes to cave in.
const CAVE_IN: f32 = 0.2;
/// How high a pouncing ghoul's leap carries it, in tiles, and the share of
/// its pounce's length the leap takes before it is down and skidding.
const LEAP_HEIGHT: f32 = 0.16;
const LEAP_SHARE: f32 = 0.7;
/// How far through a windup a shield starts to swing out of the way of the
/// blow behind it. It is aside as the facing locks, at [`TRACKING`], which
/// is when it stops turning anything (see [`Enemy::guarding`]).
const SHIELD_OPENS: f32 = 0.42;
/// Tiles of charge the preview shows (`--pose charge`): well into its
/// stride, or the top of a ghoul's leap.
const CHARGE_SHOWN: f32 = 1.6;

/// The model an enemy kind wears.
pub fn model_of(kind: EnemyKind) -> Model {
    kind.def().rig.model
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How a creature holds the weapon it carries, which shapes its poses. A
/// kind of weapon has a hold of its own wherever it is fought with in a way
/// of its own, so that what is coming can be told from how it is drawn back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Hold {
    /// Nothing but what it was modelled with.
    #[default]
    Empty,
    /// In the right hand, low and forward: cut slantwise across the body.
    Sword,
    /// In the right hand, its head up ahead: hacked down from the shoulder.
    Axe,
    /// Upright before the right shoulder: clubbed down from over the head.
    Mace,
    /// Both hands, across the chest: swung round level from the right.
    Greataxe,
    /// Both hands, upright: heaved overhead and brought straight down.
    Warhammer,
    /// Both hands, its long end ahead: struck round level.
    Quarterstaff,
    /// Both hands, slanting up ahead: levelled and thrust.
    Spear,
    /// A bow in the left hand, drawn with the right.
    Bow,
    /// The stock in the left hand and the trigger in the right: shouldered
    /// to shoot, and dipped to be spanned again.
    Crossbow,
    /// A staff carried upright in the right hand.
    Staff,
    /// In the right hand: raised by the head, then pointed.
    Wand,
    /// Turned over in the right fist, point down: raised by the ear and
    /// stabbed down.
    Dagger,
}

impl Hold {
    /// How `weapon` is held, as its row in [`crate::weapons`] says.
    pub fn of(weapon: Option<WeaponKind>) -> Hold {
        weapon.map_or(Hold::Empty, |k| k.def().hold)
    }

    /// The side of the hand the weapon is in.
    fn side(self) -> usize {
        match self {
            Hold::Bow | Hold::Crossbow => part::LEFT,
            _ => part::RIGHT,
        }
    }

    /// How far the forearm of the holding hand is swung forward of hanging
    /// straight down in the standing pose: what the weapon's set in the
    /// hand is worked out against (see [`held`]).
    fn rest(self) -> f32 {
        let arm = self.arms(Key::Stand, Way::First, [limb(0.0, 0.0, 0.0); 2])[self.side()];
        arm.swing + arm.bend
    }

    /// Whether the other hand is on the weapon too, at rest as in a blow.
    fn both_hands(self) -> bool {
        matches!(
            self,
            Hold::Greataxe | Hold::Warhammer | Hold::Quarterstaff | Hold::Spear | Hold::Crossbow
        )
    }

    /// The share of a walk's arm swing each arm keeps, right then left: a
    /// hand with a weapon in it is held steadier, and two hands on one
    /// weapon go only where the body takes them, or they would swing off
    /// it.
    fn arm_swing(self, side: usize) -> f32 {
        let [right, left] = match self {
            Hold::Empty => [1.0, 1.0],
            Hold::Sword | Hold::Wand => [0.35, 1.0],
            Hold::Axe => [0.25, 1.0],
            Hold::Dagger => [0.5, 0.6],
            Hold::Mace | Hold::Staff => [0.15, 1.0],
            Hold::Greataxe
            | Hold::Warhammer
            | Hold::Quarterstaff
            | Hold::Spear
            | Hold::Crossbow => [0.0, 0.0],
            Hold::Bow => [1.0, 0.3],
        };
        if side == part::RIGHT { right } else { left }
    }

    /// Whether the windup is a draw or a cast and not a blow: the body
    /// stays upright behind it.
    fn shoots(self) -> bool {
        matches!(self, Hold::Bow | Hold::Crossbow | Hold::Staff | Hold::Wand)
    }

    /// The arms of a key pose with this hold, given the bare-handed ones.
    /// Where both hands are on the weapon the free arm's angles put its
    /// hand on the haft (or the trigger).
    fn arms(self, key: Key, way: Way, bare: [Limb; 2]) -> [Limb; 2] {
        let [right, left] = bare;
        match (self, key, way) {
            (Hold::Empty, ..) => bare,
            // The point low and forward; cocked out over the right
            // shoulder; cut down level in front; on down past the left hip.
            (Hold::Sword, Key::Stand, _) => [limb(-0.12, 0.22, 0.99), left],
            (Hold::Sword, Key::DrawnBack, Way::First) => [limb(1.64, -0.71, 1.39), left],
            (Hold::Sword, Key::Landed, Way::First) => [limb(0.66, -0.54, 1.11), left],
            (Hold::Sword, Key::Through, Way::First) => [limb(0.29, -0.67, 0.93), left],
            // Backhanded: up across the face over the left shoulder, and
            // down and out to the right.
            (Hold::Sword, Key::DrawnBack, Way::Second) => {
                [limb(1.71, 0.75, 1.08), limb(0.1, 0.45, 0.7)]
            }
            (Hold::Sword, Key::Landed, Way::Second) => {
                [limb(1.36, 0.86, 0.0), limb(-0.2, 0.35, 0.6)]
            }
            (Hold::Sword, Key::Through, Way::Second) => {
                [limb(0.33, 0.98, 0.63), limb(-0.1, 0.4, 0.6)]
            }
            (Hold::Sword, Key::Reeling, _) => [limb(0.5, 1.1, 0.5), left],
            // The haft level with the head up ahead; laid back over the
            // shoulder, elbow up, the left hand measuring the blow; hacked
            // down in front, and on to the shins.
            (Hold::Axe, Key::Stand, _) => [limb(-0.09, 0.36, 1.57), left],
            (Hold::Axe, Key::DrawnBack, _) => [limb(1.71, -0.35, 1.71), limb(1.1, 0.1, 0.35)],
            (Hold::Axe, Key::Landed, _) => [limb(0.52, 0.26, 1.01), left],
            (Hold::Axe, Key::Through, _) => [limb(-0.09, -0.01, 1.12), left],
            (Hold::Axe, Key::Reeling, _) => [limb(0.4, 1.0, 1.1), left],
            // The head up by the ear; the whole arm thrown up overhead and
            // the other out against the weight; down at arm's length.
            (Hold::Mace, Key::Stand, _) => [limb(-0.2, 0.18, 2.22), left],
            (Hold::Mace, Key::DrawnBack, _) => [limb(2.05, 0.05, 0.69), limb(0.45, 0.85, 0.5)],
            (Hold::Mace, Key::Landed, _) => [limb(1.13, -0.01, 0.0), left],
            (Hold::Mace, Key::Through, _) => [limb(0.77, -0.11, 0.0), left],
            (Hold::Mace, Key::Reeling, _) => [limb(0.3, 0.6, 1.3), left],
            // Across the chest, head up by the left shoulder; hauled back
            // over the right one; round level at arm's length, and on round
            // past the left side.
            (Hold::Greataxe, Key::Stand, _) => [limb(0.03, 0.07, 1.59), limb(0.51, -1.0, 0.62)],
            (Hold::Greataxe, Key::DrawnBack, _) => [limb(0.63, -1.1, 1.71), limb(2.27, 1.25, 0.49)],
            (Hold::Greataxe, Key::Landed, _) => [limb(1.08, -0.93, 0.0), limb(1.13, -1.0, 0.28)],
            (Hold::Greataxe, Key::Through, _) => [limb(0.58, -0.85, 0.0), limb(0.77, 0.14, 0.62)],
            (Hold::Greataxe, Key::Reeling, _) => [limb(0.6, 0.9, 1.0), left],
            // Upright before the right shoulder; both arms straight up and
            // the head hung behind the skull; straight down in front.
            (Hold::Warhammer, Key::Stand, _) => [limb(0.12, -0.12, 1.82), limb(-0.02, -1.0, 1.4)],
            (Hold::Warhammer, Key::DrawnBack, _) => [limb(1.97, 0.19, 0.5), limb(2.26, 0.55, 0.6)],
            (Hold::Warhammer, Key::Landed, _) => [limb(0.84, -0.49, 0.0), limb(0.87, -0.76, 0.29)],
            (Hold::Warhammer, Key::Through, _) => [limb(0.78, -0.45, 0.0), limb(0.82, -0.67, 0.28)],
            (Hold::Warhammer, Key::Reeling, _) => [limb(0.4, 0.45, 1.3), left],
            // The long end ahead at the height of the face; swung back out
            // to the right at the shoulder; round level to the front, and
            // on round.
            (Hold::Quarterstaff, Key::Stand, _) => [limb(-0.1, 0.24, 1.87), limb(0.47, -1.0, 0.48)],
            (Hold::Quarterstaff, Key::DrawnBack, _) => {
                [limb(0.27, -1.1, 2.38), limb(2.31, 1.3, 0.71)]
            }
            (Hold::Quarterstaff, Key::Landed, _) => {
                [limb(0.05, -0.06, 1.62), limb(0.62, -1.0, 0.35)]
            }
            (Hold::Quarterstaff, Key::Through, _) => {
                [limb(-0.35, -0.12, 1.95), limb(0.49, -1.0, 0.39)]
            }
            (Hold::Quarterstaff, Key::Reeling, _) => [limb(0.3, 0.45, 1.3), left],
            // Point up ahead; the elbow drawn back and the point levelled
            // at the hip; the arm run out straight behind it. The forearm
            // keeps to the line of the haft all the way, so the point goes
            // forward and not down.
            (Hold::Spear, Key::Stand, _) => [limb(-0.01, -0.19, 2.1), limb(1.97, 1.3, 0.25)],
            (Hold::Spear, Key::DrawnBack, Way::First) => {
                [limb(-0.4, 0.51, 2.4), limb(0.69, -1.0, 0.58)]
            }
            (Hold::Spear, Key::Landed, _) => [limb(0.63, -0.59, 1.25), limb(1.04, -1.0, 0.23)],
            (Hold::Spear, Key::Through, _) => [limb(0.67, -0.66, 1.27), limb(1.08, -1.0, 0.17)],
            // From the shoulder, down at the mark: the elbow out high, the
            // haft by the jaw.
            (Hold::Spear, Key::DrawnBack, Way::Second) => {
                [limb(-0.5, 1.26, 2.4), limb(0.78, -1.0, 0.11)]
            }
            (Hold::Spear, Key::Reeling, _) => [limb(0.2, 0.4, 1.6), left],
            // The bow hangs level at the left side; comes up at arm's
            // length as the right hand draws to the cheek; the right hand
            // flies back off the string.
            (Hold::Bow, Key::Stand, _) => [right, limb(0.15, 0.12, 0.3)],
            (Hold::Bow, Key::DrawnBack, _) => [limb(1.0, 0.25, 2.0), limb(1.5, 0.0, 0.07)],
            (Hold::Bow, Key::Landed, _) => [limb(1.0, 0.3, 1.9), limb(1.5, 0.0, 0.07)],
            (Hold::Bow, Key::Through, _) => [limb(0.6, 0.55, 1.2), limb(1.35, 0.0, 0.1)],
            (Hold::Bow, Key::Reeling, _) => [right, limb(0.4, 0.9, 0.5)],
            // Pointed at the floor ahead, both hands on it; up to the right
            // shoulder and levelled; kicked back into it; dipped nose down
            // with the right hand gone to the string.
            (Hold::Crossbow, Key::Stand, _) => [limb(-0.58, -0.51, 1.94), limb(0.14, -0.69, 1.03)],
            (Hold::Crossbow, Key::DrawnBack, _) => {
                [limb(-0.24, -1.0, 1.78), limb(0.74, -0.6, 1.23)]
            }
            (Hold::Crossbow, Key::Landed, _) => [limb(0.13, -1.0, 1.32), limb(0.8, -0.62, 1.15)],
            (Hold::Crossbow, Key::Through, _) => [limb(1.01, -0.58, 0.04), limb(0.97, -0.6, 0.18)],
            (Hold::Crossbow, Key::Reeling, _) => [right, limb(0.4, 0.8, 0.8)],
            // The staff upright in front of the right hip; lifted; tipped
            // forward as the bolt leaves it.
            (Hold::Staff, Key::Stand, _) => [limb(0.0, 0.15, 1.0), left],
            (Hold::Staff, Key::DrawnBack, _) => [limb(0.9, 0.2, 0.35), limb(0.9, 0.3, 0.8)],
            (Hold::Staff, Key::Landed, _) => [limb(1.0, 0.0, 0.0), limb(0.2, 0.4, 0.5)],
            (Hold::Staff, Key::Through, _) => [limb(0.8, 0.0, 0.0), limb(0.1, 0.4, 0.4)],
            (Hold::Staff, Key::Reeling, _) => [limb(0.6, 0.9, 0.8), left],
            // Held out level from the elbow; drawn up beside the head, its
            // tip in the air, the left hand marking the mark; flung out
            // straight at it, and flicked on down.
            (Hold::Wand, Key::Stand, _) => [limb(-0.15, 0.31, 1.71), left],
            (Hold::Wand, Key::DrawnBack, _) => [limb(1.18, -0.1, 1.92), limb(1.15, 0.05, 0.4)],
            (Hold::Wand, Key::Landed, _) => [limb(1.7, -0.29, 0.0), limb(-0.3, 0.35, 0.6)],
            (Hold::Wand, Key::Through, _) => [limb(1.47, -0.53, 0.0), limb(-0.35, 0.35, 0.5)],
            (Hold::Wand, Key::Reeling, _) => [limb(0.5, 1.1, 0.7), left],
            // Both fists up before the ribs, as one who boxes; the knife
            // up by the ear and the other hand out to catch hold; driven
            // down in front, and dragged on to the hip.
            (Hold::Dagger, Key::Stand, _) => [limb(0.05, 0.22, 1.45), limb(0.35, 0.1, 1.3)],
            (Hold::Dagger, Key::DrawnBack, _) => [limb(1.75, 0.35, 1.35), limb(1.05, 0.0, 0.45)],
            (Hold::Dagger, Key::Landed, _) => [limb(1.1, -0.35, 0.1), limb(0.5, 0.2, 1.2)],
            (Hold::Dagger, Key::Through, _) => [limb(0.6, -0.4, 0.25), limb(0.35, 0.3, 1.2)],
            (Hold::Dagger, Key::Reeling, _) => [limb(0.6, 1.0, 1.0), left],
        }
    }

    /// The key pose `pose` (bare-handed) as it is with this hold, the blow
    /// made `way`.
    fn shape(self, key: Key, way: Way, pose: Pose) -> Pose {
        let pose = Pose {
            arms: self.arms(key, way, pose.arms),
            ..pose
        };
        match (self, key, way) {
            // Wound up to the right behind it and let go to the left, or
            // the other way about; the skull stays on its mark.
            (Hold::Sword, Key::DrawnBack, Way::First) => Pose {
                twist: -0.6,
                look: 0.35,
                ..pose
            },
            (Hold::Sword, Key::Landed, Way::First) => Pose { twist: 0.4, ..pose },
            (Hold::Sword, Key::Through, Way::First) => Pose {
                twist: 0.75,
                look: -0.4,
                ..pose
            },
            (Hold::Sword, Key::DrawnBack, Way::Second) => Pose {
                twist: 0.6,
                look: -0.45,
                ..pose
            },
            (Hold::Sword, Key::Landed, Way::Second) => Pose {
                twist: 0.05,
                ..pose
            },
            (Hold::Sword, Key::Through, Way::Second) => Pose {
                twist: -0.45,
                look: 0.3,
                ..pose
            },
            (Hold::Axe, Key::DrawnBack, _) => Pose {
                bow: -0.14,
                twist: -0.35,
                look: 0.2,
                ..pose
            },
            (Hold::Axe, Key::Landed, _) => Pose {
                bow: 0.42,
                twist: 0.2,
                ..pose
            },
            (Hold::Axe, Key::Through, _) => Pose {
                bow: 0.65,
                twist: 0.35,
                ..pose
            },
            // Bent back under it, then the weight dropped with it onto
            // bent knees.
            (Hold::Mace, Key::DrawnBack, _) => Pose {
                pitch: 0.15,
                bow: -0.26,
                twist: -0.15,
                nod: 0.2,
                legs: [limb(-0.3, 0.12, 0.3), limb(0.4, 0.12, 0.35)],
                ..pose
            },
            (Hold::Mace, Key::Landed, _) => Pose {
                bow: 0.5,
                twist: 0.15,
                legs: [limb(-0.3, 0.06, 0.4), limb(0.6, 0.06, 0.75)],
                ..pose
            },
            (Hold::Mace, Key::Through, _) => Pose {
                bow: 0.68,
                twist: 0.2,
                legs: [limb(-0.25, 0.06, 0.5), limb(0.65, 0.06, 0.9)],
                ..pose
            },
            // Turned right away on wide feet, and all the way round.
            (Hold::Greataxe, Key::DrawnBack, _) => Pose {
                pitch: 0.12,
                twist: -0.85,
                look: 0.7,
                legs: [limb(-0.3, 0.12, 0.3), limb(0.4, 0.12, 0.35)],
                ..pose
            },
            (Hold::Greataxe, Key::Landed, _) => Pose {
                bow: 0.4,
                twist: 0.15,
                legs: [limb(-0.4, 0.1, 0.3), limb(0.55, 0.1, 0.6)],
                ..pose
            },
            (Hold::Greataxe, Key::Through, _) => Pose {
                bow: 0.4,
                twist: 0.85,
                look: -0.5,
                ..pose
            },
            // Square on, arched back as far as it goes under the head of
            // it; then folded over it nearly to its knees.
            (Hold::Warhammer, Key::DrawnBack, _) => Pose {
                pitch: 0.15,
                bow: -0.3,
                twist: 0.0,
                nod: 0.25,
                legs: [limb(-0.3, 0.16, 0.35), limb(0.35, 0.16, 0.35)],
                ..pose
            },
            (Hold::Warhammer, Key::Landed, _) => Pose {
                bow: 0.62,
                twist: 0.0,
                nod: -0.3,
                legs: [limb(-0.05, 0.14, 0.75), limb(0.8, 0.14, 1.1)],
                ..pose
            },
            (Hold::Warhammer, Key::Through, _) => Pose {
                bow: 0.78,
                twist: 0.0,
                nod: -0.4,
                legs: [limb(0.05, 0.14, 0.95), limb(0.95, 0.14, 1.3)],
                ..pose
            },
            // Upright, all of it in the turn of the shoulders.
            (Hold::Quarterstaff, Key::DrawnBack, _) => Pose {
                pitch: 0.04,
                bow: 0.0,
                twist: -0.85,
                look: 0.7,
                ..pose
            },
            (Hold::Quarterstaff, Key::Landed, _) => Pose {
                bow: 0.2,
                twist: 0.2,
                ..pose
            },
            (Hold::Quarterstaff, Key::Through, _) => Pose {
                bow: 0.25,
                twist: 0.85,
                look: -0.5,
                ..pose
            },
            // Side on and sunk on both knees behind the point; then a long
            // lunge after it.
            (Hold::Spear, Key::DrawnBack, Way::First) => Pose {
                advance: -0.1,
                pitch: 0.0,
                bow: 0.1,
                twist: -0.5,
                look: 0.45,
                nod: -0.05,
                legs: [limb(-0.1, 0.06, 0.8), limb(0.75, 0.06, 1.0)],
                ..pose
            },
            // Side on and drawn up tall.
            (Hold::Spear, Key::DrawnBack, Way::Second) => Pose {
                advance: -0.1,
                twist: -0.75,
                look: 0.65,
                legs: [limb(-0.3, 0.05, 0.35), limb(0.4, 0.05, 0.35)],
                ..pose
            },
            (Hold::Spear, Key::Landed, _) => Pose {
                advance: 0.22,
                bow: if way == Way::First { 0.25 } else { 0.4 },
                twist: 0.05,
                legs: [limb(-0.55, 0.03, 0.1), limb(0.65, 0.03, 0.6)],
                ..pose
            },
            (Hold::Spear, Key::Through, _) => Pose {
                advance: 0.25,
                bow: if way == Way::First { 0.3 } else { 0.5 },
                twist: 0.12,
                legs: [limb(-0.55, 0.03, 0.1), limb(0.7, 0.03, 0.7)],
                ..pose
            },
            // Shooting, it stands its ground: upright, square to its
            // mark, left foot forward, no lunge.
            (Hold::Bow, Key::DrawnBack | Key::Landed | Key::Through, _) => Pose {
                advance: 0.0,
                pitch: 0.04,
                bow: -0.04,
                twist: 0.0,
                nod: 0.0,
                legs: [limb(-0.25, 0.03, 0.2), limb(0.35, 0.03, 0.15)],
                ..pose
            },
            // The same, but the stock's shoulder turned back and the skull
            // down behind it; the shot rocks it.
            (Hold::Crossbow, Key::DrawnBack, _) => Pose {
                pitch: 0.03,
                bow: 0.0,
                twist: -0.45,
                nod: 0.05,
                look: 0.4,
                ..pose
            },
            (Hold::Crossbow, Key::Landed, _) => Pose {
                advance: 0.0,
                pitch: 0.07,
                bow: -0.04,
                twist: -0.5,
                nod: 0.0,
                look: 0.45,
                legs: [limb(-0.25, 0.03, 0.2), limb(0.35, 0.03, 0.15)],
                ..pose
            },
            // Bent over it to span it.
            (Hold::Crossbow, Key::Through, _) => Pose {
                advance: 0.0,
                pitch: 0.0,
                bow: 0.5,
                twist: -0.1,
                nod: 0.2,
                look: 0.1,
                legs: [limb(-0.1, 0.05, 0.4), limb(0.6, 0.05, 0.75)],
                ..pose
            },
            (Hold::Staff, Key::DrawnBack, _) => Pose {
                pitch: 0.08,
                bow: -0.1,
                twist: -0.15,
                nod: -0.1,
                ..pose
            },
            (Hold::Staff, Key::Landed | Key::Through, _) => Pose {
                advance: 0.05,
                bow: if key == Key::Landed { 0.3 } else { 0.35 },
                twist: 0.1,
                nod: 0.0,
                legs: [limb(-0.25, 0.03, 0.15), limb(0.35, 0.03, 0.3)],
                ..pose
            },
            // A duellist's turn of the shoulders, and half a step into it.
            (Hold::Wand, Key::DrawnBack, _) => Pose {
                pitch: 0.06,
                twist: -0.35,
                nod: 0.0,
                look: 0.3,
                ..pose
            },
            (Hold::Wand, Key::Landed | Key::Through, _) => Pose {
                advance: 0.05,
                bow: if key == Key::Landed { 0.15 } else { 0.2 },
                twist: if key == Key::Landed { 0.1 } else { 0.2 },
                nod: 0.0,
                legs: [limb(-0.3, 0.03, 0.1), limb(0.4, 0.03, 0.35)],
                ..pose
            },
            // Up on its toes, then all its weight dropped in behind the point.
            (Hold::Dagger, Key::DrawnBack, _) => Pose {
                bow: -0.05,
                twist: -0.5,
                look: 0.4,
                ..pose
            },
            (Hold::Dagger, Key::Landed, _) => Pose {
                advance: 0.12,
                bow: 0.4,
                twist: 0.35,
                look: -0.15,
                ..pose
            },
            (Hold::Dagger, Key::Through, _) => Pose {
                advance: 0.14,
                bow: 0.55,
                twist: 0.5,
                look: -0.25,
                ..pose
            },
            _ => pose,
        }
    }
}

/// Which of the ways a hold has of making its blow. Those with only one
/// make it the same either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Way {
    #[default]
    First,
    Second,
}

/// The moments of a blow, and the reel, that each kind and each hold has a
/// pose of its own for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    Stand,
    DrawnBack,
    Landed,
    Through,
    Reeling,
}

/// Whose pose it is: a kind of enemy, how it holds what it carries and which
/// way it strikes with it. A bare [`EnemyKind`] stands for that kind
/// empty-handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Figure {
    pub kind: EnemyKind,
    pub hold: Hold,
    pub way: Way,
    /// How it strikes this blow, if not its plain one (see [`blows`]).
    pub manner: Option<Manner>,
}

impl Figure {
    /// `enemy`, with a way of striking that is its own for life: taken from
    /// the seed it was made with, which nothing that happens to it changes,
    /// so it cannot change in the middle of a blow either.
    pub fn of(enemy: &Enemy) -> Figure {
        let way = if (enemy.loot_seed >> 17) & 1 == 0 {
            Way::First
        } else {
            Way::Second
        };
        let manner = match enemy.mind {
            Mind::WindingUp { .. } => enemy.manner,
            Mind::Recovering { .. } => enemy.struck,
            _ => None,
        };
        Figure {
            way,
            manner,
            ..Figure::armed(enemy.kind, enemy.weapon)
        }
    }

    /// A `kind` carrying `weapon`, if it is a kind that uses weapons,
    /// striking the first way.
    pub fn armed(kind: EnemyKind, weapon: Option<WeaponKind>) -> Figure {
        Figure {
            kind,
            hold: Hold::of(weapon.filter(|_| kind.can_wield())),
            way: Way::First,
            manner: None,
        }
    }
}

impl From<EnemyKind> for Figure {
    fn from(kind: EnemyKind) -> Self {
        Figure {
            kind,
            hold: Hold::Empty,
            way: Way::First,
            manner: None,
        }
    }
}

/// The angles of one arm or leg, in radians.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Limb {
    /// How far the upper part swings forward from hanging straight down.
    /// Past a quarter turn it is raised; past a half turn it is over the top
    /// and reaching back.
    pub swing: f32,
    /// How far it is held out sideways, away from the body.
    pub out: f32,
    /// How far the elbow or knee is bent: an elbow folds the forearm
    /// forward and up, a knee folds the shin back.
    pub bend: f32,
    /// How far the lower part is rolled about its own length, anticlockwise
    /// seen from above as it hangs: what brings the face of a shield
    /// strapped along a forearm round to the front. 0 as it was modelled.
    pub roll: f32,
    /// How far round to its own side the whole of it is turned from dead
    /// ahead, bending in that plane: how the legs of a thing with eight of
    /// them are splayed. Nothing else turns its limbs so.
    pub turn: f32,
}

const fn limb(swing: f32, out: f32, bend: f32) -> Limb {
    Limb {
        swing,
        out,
        bend,
        roll: 0.0,
        turn: 0.0,
    }
}

impl Limb {
    /// The same, its lower part rolled `roll` (see [`Limb::roll`]).
    const fn rolled(self, roll: f32) -> Limb {
        Limb { roll, ..self }
    }

    fn mix(self, to: Limb, t: f32) -> Limb {
        let f = |a: f32, b: f32| a + (b - a) * t;
        Limb {
            swing: f(self.swing, to.swing),
            out: f(self.out, to.out),
            bend: f(self.bend, to.bend),
            roll: f(self.roll, to.roll),
            turn: f(self.turn, to.turn),
        }
    }
}

/// The most parts a creature has hinged on it besides its head and limbs.
pub const HINGES: usize = part::COUNT - part::hinged(0);

/// How a wyvern holds its neck, its jaw, its tail and its wings. All of it
/// is nothing as modelled, and nothing else has any of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coils {
    /// Each length of the neck, from the trunk up: tipped down, and turned
    /// to its left. The head goes on from there by its own nod and look.
    pub neck: [[f32; 2]; 2],
    /// How far the jaw is dropped, over what it hangs open.
    pub jaw: f32,
    /// Each length of the tail, from the trunk out: raised and swept to its
    /// right, both as against the floor and not the length before it. The
    /// tail is never let through the floor.
    pub tail: [[f32; 2]; 3],
    /// How far each wing is spread, right then left: 0 folded, 1 with its
    /// fingers as far apart as they go.
    pub open: [f32; 2],
    /// The whole of it wheeled round to its left where it stands.
    pub wheel: f32,
}

impl Coils {
    const NONE: Coils = Coils {
        neck: [[0.0; 2]; 2],
        jaw: 0.0,
        tail: [[0.0; 2]; 3],
        open: [0.0; 2],
        wheel: 0.0,
    };

    fn mix(self, to: Coils, t: f32) -> Coils {
        let f = |a: f32, b: f32| a + (b - a) * t;
        let pair = |a: [f32; 2], b: [f32; 2]| [f(a[0], b[0]), f(a[1], b[1])];
        Coils {
            neck: [0, 1].map(|i| pair(self.neck[i], to.neck[i])),
            jaw: f(self.jaw, to.jaw),
            tail: [0, 1, 2].map(|i| pair(self.tail[i], to.tail[i])),
            open: pair(self.open, to.open),
            wheel: f(self.wheel, to.wheel),
        }
    }
}

/// A creature's whole stance. Angles are radians; distances are tiles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Raised off the ground, on top of whatever keeps its feet on the floor.
    pub lift: f32,
    /// Shifted forward, the way it faces.
    pub advance: f32,
    /// The whole body tipped back about its feet (negative tips it forward).
    pub pitch: f32,
    /// The whole body tipped to its right.
    pub roll: f32,
    /// The torso bent forward over the hips, legs staying put.
    pub bow: f32,
    /// The torso turned to its left over the hips.
    pub twist: f32,
    /// The head tipped down.
    pub nod: f32,
    /// The head turned to its left.
    pub look: f32,
    /// Right arm, then left.
    pub arms: [Limb; 2],
    /// Right leg, then left.
    pub legs: [Limb; 2],
    /// The two pairs of legs a spider has between its front ones, which are
    /// its arms, and its hind ones (see [`Joints::middle`]): each pair right
    /// and then left. They hang from the torso and bend as arms do.
    pub middle: [[Limb; 2]; 2],
    /// How far each of the parts a creature has hinged on it besides (see
    /// [`Joints::hinges`]) is tipped down in front, as a nodding head is,
    /// and turned to its left.
    pub hinges: [[f32; 2]; HINGES],
    /// What only a wyvern has to move (see [`Joints::wyvern`]).
    pub coils: Coils,
    /// Height as a share of its full height: the dead sink.
    pub squash: f32,
    /// 0 whole, 1 fallen apart in a heap.
    pub crumble: f32,
    /// The trunk blown up with gas: 0 as modelled, 1 about to burst, -1
    /// burst and caved in.
    pub swell: f32,
}

impl Pose {
    const UPRIGHT: Pose = Pose {
        lift: 0.0,
        advance: 0.0,
        pitch: 0.0,
        roll: 0.0,
        bow: 0.0,
        twist: 0.0,
        nod: 0.0,
        look: 0.0,
        arms: [limb(0.0, 0.0, 0.0); 2],
        legs: [limb(0.0, 0.0, 0.0); 2],
        middle: [[limb(0.0, 0.0, 0.0); 2]; 2],
        hinges: [[0.0; 2]; HINGES],
        coils: Coils::NONE,
        squash: 1.0,
        crumble: 0.0,
        swell: 0.0,
    };

    /// This pose `t` of the way to `to`.
    pub fn mix(self, to: Pose, t: f32) -> Pose {
        let f = |a: f32, b: f32| a + (b - a) * t;
        Pose {
            lift: f(self.lift, to.lift),
            advance: f(self.advance, to.advance),
            pitch: f(self.pitch, to.pitch),
            roll: f(self.roll, to.roll),
            bow: f(self.bow, to.bow),
            twist: f(self.twist, to.twist),
            nod: f(self.nod, to.nod),
            look: f(self.look, to.look),
            arms: [0, 1].map(|i| self.arms[i].mix(to.arms[i], t)),
            legs: [0, 1].map(|i| self.legs[i].mix(to.legs[i], t)),
            middle: [0, 1].map(|p| [0, 1].map(|i| self.middle[p][i].mix(to.middle[p][i], t))),
            hinges: std::array::from_fn(|i| [0, 1].map(|k| f(self.hinges[i][k], to.hinges[i][k]))),
            coils: self.coils.mix(to.coils, t),
            squash: f(self.squash, to.squash),
            crumble: f(self.crumble, to.crumble),
            swell: f(self.swell, to.swell),
        }
    }
}

// ---------------------------------------------------------------------------
// The poses of each kind.

/// A bloat's wasted arm bent round in front of it, its palm on the seam.
const CLUTCHING: Limb = Limb {
    turn: -1.03,
    ..limb(-0.22, 0.88, 1.17)
};

/// Standing ready, weight even.
fn stand(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    let kind = who.kind;
    let pose = match kind {
        EnemyKind::Mimic => mimic::stand(),
        EnemyKind::Mourner => mourner::stand(),
        EnemyKind::Grub => grub::stand(),
        EnemyKind::SlagGolem => slag_golem::stand(),
        EnemyKind::CinderDrake => cinder_drake::stand(),
        EnemyKind::Wight => Pose {
            // Slumped on its feet, the shield hanging down its left side,
            // the sword's point at the floor.
            bow: 0.06,
            nod: 0.14,
            arms: [limb(-0.05, 0.1, 0.15), limb(0.05, 0.14, 0.12)],
            legs: [limb(0.0, 0.04, 0.06); 2],
            ..Pose::UPRIGHT
        },
        EnemyKind::Spider => footed(Pose::UPRIGHT, 0.0, stood([[0.0; 3]; 4])),
        // Hunched on its toes with its knees by its elbows, its long hands
        // hanging half curled before them, its chin up.
        EnemyKind::Imp => Pose {
            bow: 0.2,
            nod: -0.14,
            arms: [limb(0.36, 0.24, 0.6), limb(0.28, 0.28, 0.7)],
            legs: [limb(0.98, 0.17, 1.62); 2],
            ..Pose::UPRIGHT
        },
        // Square and heavy on his feet, stooped a little, the cleaver held
        // low before him and the hook hanging from the other fist.
        EnemyKind::Gaoler => Pose {
            bow: 0.08,
            arms: [limb(0.12, 0.3, 0.6), limb(0.1, 0.34, 0.4)],
            legs: [limb(0.06, 0.13, 0.14); 2],
            ..Pose::UPRIGHT
        },
        // Upright and stiff, arms hanging, claws a little forward.
        EnemyKind::Skeleton => Pose {
            bow: 0.05,
            arms: [limb(0.08, 0.1, 0.4), limb(0.0, 0.1, 0.3)],
            legs: [limb(0.0, 0.03, 0.06); 2],
            ..Pose::UPRIGHT
        },
        // On all fours: its arms are its forelegs, set under its shoulders
        // with the elbows back, its hind legs folded under its haunches.
        EnemyKind::Rat => Pose {
            arms: [limb(-0.59, 0.1, 1.11); 2],
            legs: [limb(0.83, 0.3, 1.8); 2],
            ..Pose::UPRIGHT
        },
        // On all fours like her young, but propped on it: the forelegs
        // splayed under the weight, the hams folded wide of the belly.
        EnemyKind::Broodmother => Pose {
            arms: [limb(-0.38, 0.18, 0.76); 2],
            legs: [limb(0.72, 0.3, 1.54); 2],
            ..Pose::UPRIGHT
        },
        // Crouched on bent legs, long arms hanging forward.
        EnemyKind::Ghoul => Pose {
            arms: [limb(0.5, 0.2, 0.6); 2],
            legs: [limb(0.75, 0.15, 1.12); 2],
            ..Pose::UPRIGHT
        },
        // Dragged down in front by its gut and over to one side by its arm,
        // its knees giving under it all, the wasted hand holding the seam
        // shut.
        EnemyKind::Bloat => Pose {
            roll: 0.05,
            bow: 0.1,
            nod: 0.05,
            arms: [limb(0.14, 0.22, 0.14), CLUTCHING],
            legs: [limb(0.3, 0.15, 0.5), limb(0.16, 0.2, 0.3)],
            ..Pose::UPRIGHT
        },
        // Feet wide, the club resting back on its right shoulder.
        EnemyKind::Brute => Pose {
            arms: [limb(0.1, 0.25, 2.5), limb(0.1, 0.25, 0.4)],
            legs: [limb(0.05, 0.16, 0.12); 2],
            ..Pose::UPRIGHT
        },
        // Hunched on short bowed legs, its fists hanging by its ankles.
        EnemyKind::CaveTroll => Pose {
            bow: 0.2,
            nod: -0.16,
            arms: [limb(0.2, 0.2, 0.36), limb(0.08, 0.24, 0.42)],
            legs: [limb(0.49, 0.14, 0.91); 2],
            ..Pose::UPRIGHT
        },
        // Sword low and forward in the right hand, the left half raised.
        EnemyKind::Lord => Pose {
            arms: [limb(0.45, 0.15, 0.6), limb(0.3, 0.2, 0.9)],
            ..Pose::UPRIGHT
        },
        // Both gauntlets together before its belly, the maul's head hung
        // just off the floor ahead of its feet.
        EnemyKind::TombGuardian => Pose {
            arms: [limb(0.3, -0.49, 0.34), limb(-0.22, -0.64, 1.18)],
            legs: [limb(0.05, 0.12, 0.1); 2],
            ..Pose::UPRIGHT
        },

        // Very upright, the crozier stood before its right shoulder, the
        // left hand half raised.
        EnemyKind::BoneAbbot => Pose {
            arms: [limb(0.2, 0.15, 1.5), limb(0.35, 0.15, 0.9)],
            ..Pose::UPRIGHT
        },
    };
    who.hold.shape(Key::Stand, who.way, pose)
}

/// Drawn back as far as it goes, the blow about to fall: the warning the
/// player reads.
fn drawn_back(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    if let Some(blow) = blows::of(who) {
        return blow[0];
    }
    let kind = who.kind;
    let base = stand(who);
    let pose = match kind {
        EnemyKind::Mimic => mimic::drawn_back(),
        EnemyKind::Mourner => mourner::drawn_back(),
        EnemyKind::Grub => grub::drawn_back(),
        EnemyKind::SlagGolem => slag_golem::drawn_back(),
        EnemyKind::CinderDrake => cinder_drake::drawn_back(),
        EnemyKind::Wight => Pose {
            // The sword heaved up and back over its shoulder, and the
            // shield swung out to its left like a door, all of it open.
            pitch: 0.07,
            bow: -0.08,
            twist: -0.55,
            look: 0.5,
            nod: 0.05,
            arms: [limb(2.25, 0.3, 0.75), limb(0.1, 0.4, 2.55).rolled(-0.05)],
            legs: [limb(-0.25, 0.05, 0.2), limb(0.38, 0.05, 0.3)],
            ..base
        },
        EnemyKind::Spider => reared(),
        // Hopped up straight, the right claw spread out high beside its ear
        // and the left up before its face.
        EnemyKind::Imp => Pose {
            pitch: 0.08,
            bow: -0.12,
            twist: -0.42,
            look: 0.35,
            nod: 0.05,
            arms: [limb(2.05, -0.5, 1.0), limb(1.0, 0.25, 1.5)],
            legs: [limb(0.55, 0.16, 1.1), limb(0.8, 0.16, 1.2)],
            ..base
        },
        // The cleaver heaved up behind his head, its blade hanging back
        // over the shoulder, his other side turned to the player.
        EnemyKind::Gaoler => Pose {
            pitch: 0.1,
            bow: -0.14,
            twist: -0.42,
            nod: 0.12,
            look: 0.3,
            arms: [limb(2.35, 0.3, 0.8), limb(0.65, 0.35, 0.8)],
            legs: [limb(-0.25, 0.13, 0.25), limb(0.35, 0.13, 0.25)],
            ..base
        },
        // Right claw up behind the head, left foot forward.
        EnemyKind::Skeleton => Pose {
            pitch: 0.1,
            bow: -0.1,
            twist: -0.4,
            nod: 0.1,
            arms: [limb(2.7, 0.35, 0.9), limb(0.6, 0.2, 0.8)],
            legs: [limb(-0.25, 0.03, 0.2), limb(0.35, 0.03, 0.15)],
            ..base
        },
        // Reared up on its haunches, forepaws raised, jaws at the player.
        EnemyKind::Rat => Pose {
            bow: -0.62,
            nod: 0.4,
            arms: [limb(1.15, 0.3, 0.7); 2],
            legs: [limb(0.95, 0.35, 1.95); 2],
            ..base
        },
        // Heaved up off her forelegs, paws hooked, her head kept down on
        // the player with the teeth leading.
        EnemyKind::Broodmother => Pose {
            bow: -0.55,
            nod: 0.4,
            arms: [limb(1.35, 0.3, 0.8), limb(1.1, 0.35, 0.9)],
            legs: [limb(0.8, 0.35, 1.7); 2],
            ..base
        },
        // Reared up on its haunches, both claws high and wide.
        EnemyKind::Ghoul => Pose {
            pitch: 0.12,
            bow: -0.25,
            nod: -0.3,
            arms: [limb(2.3, 0.6, 1.0); 2],
            legs: [limb(0.9, 0.15, 1.4); 2],
            ..base
        },
        // Hauled right back with the whole of its weight, to get that arm
        // up over the hump.
        EnemyKind::Bloat => Pose {
            pitch: 0.1,
            roll: -0.1,
            bow: -0.24,
            twist: -0.3,
            nod: 0.1,
            look: 0.2,
            arms: [limb(2.7, 0.35, 0.5), CLUTCHING],
            legs: [limb(-0.12, 0.18, 0.25), limb(0.3, 0.2, 0.3)],
            ..base
        },
        // The club heaved up and back over its head.
        EnemyKind::Brute => Pose {
            pitch: 0.12,
            bow: -0.2,
            twist: -0.25,
            arms: [limb(2.6, 0.3, 0.7), limb(0.7, 0.3, 0.9)],
            legs: [limb(-0.2, 0.16, 0.25), limb(0.3, 0.16, 0.2)],
            ..base
        },
        // Wound back round one side, that fist cocked up over its head and
        // the other braced low.
        EnemyKind::CaveTroll => Pose {
            pitch: 0.06,
            bow: -0.22,
            twist: -0.42,
            nod: 0.2,
            look: 0.25,
            arms: [limb(1.85, -0.3, 2.3), limb(0.3, 0.35, 0.5)],
            legs: [limb(0.3, 0.18, 0.95), limb(0.85, 0.18, 1.2)],
            ..base
        },
        // Risen, the sword straight up, the left hand marking its prey.
        EnemyKind::Lord => Pose {
            lift: 0.05,
            pitch: 0.08,
            twist: -0.4,
            arms: [limb(2.9, 0.3, 0.5), limb(1.0, 0.3, 0.6)],
            ..base
        },
        // The maul swung up one-handed and back off its right shoulder, the
        // left hand let go of it and held out for balance.
        EnemyKind::TombGuardian => Pose {
            pitch: 0.08,
            bow: -0.1,
            twist: -0.45,
            arms: [limb(1.9, -0.5, 1.5), limb(0.7, 0.3, 0.9)],
            legs: [limb(-0.2, 0.14, 0.25), limb(0.3, 0.14, 0.2)],
            ..base
        },

        // Turned away, the crozier drawn back level out to its right, its
        // foot at the player.
        EnemyKind::BoneAbbot => Pose {
            lift: 0.04,
            pitch: 0.08,
            bow: -0.05,
            twist: -0.35,
            look: 0.25,
            arms: [limb(1.8, -1.0, 1.0), limb(0.7, 0.2, 0.7)],
            ..base
        },
    };
    who.hold.shape(Key::DrawnBack, who.way, pose)
}

/// The instant the blow lands.
fn landed(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    if let Some(blow) = blows::of(who) {
        return blow[1];
    }
    let kind = who.kind;
    let base = stand(who);
    let pose = match kind {
        EnemyKind::Mimic => mimic::landed(),
        EnemyKind::Mourner => mourner::landed(),
        EnemyKind::Grub => grub::landed(),
        EnemyKind::SlagGolem => slag_golem::landed(),
        EnemyKind::CinderDrake => cinder_drake::landed(),
        EnemyKind::Wight => Pose {
            // Its whole weight dropped in behind the edge, the shield flung
            // back past its side.
            advance: 0.14,
            bow: 0.4,
            twist: 0.45,
            nod: -0.2,
            look: -0.3,
            arms: [limb(0.95, -0.25, 0.2), limb(-0.5, 0.4, 0.9).rolled(-0.3)],
            legs: [limb(-0.45, 0.04, 0.1), limb(0.55, 0.04, 0.55)],
            ..base
        },
        EnemyKind::Spider => bitten(),
        // Thrown forward off its back foot, the claw raked down across.
        EnemyKind::Imp => Pose {
            advance: 0.13,
            bow: 0.42,
            twist: 0.48,
            look: -0.3,
            nod: -0.25,
            arms: [limb(1.5, -0.2, 0.15), limb(-0.3, 0.55, 0.6)],
            legs: [limb(0.25, 0.14, 0.8), limb(1.15, 0.14, 1.35)],
            ..base
        },
        // His weight dropped in behind it onto the left foot, the blade
        // coming down edge first.
        EnemyKind::Gaoler => Pose {
            advance: 0.13,
            bow: 0.42,
            twist: 0.35,
            nod: -0.1,
            arms: [limb(1.15, -0.12, 0.12), limb(-0.25, 0.4, 0.5)],
            legs: [limb(-0.35, 0.13, 0.15), limb(0.45, 0.13, 0.5)],
            ..base
        },
        // Lunging onto the left foot, the claw raking forward.
        EnemyKind::Skeleton => Pose {
            advance: 0.12,
            bow: 0.35,
            twist: 0.45,
            nod: -0.1,
            arms: [limb(1.5, -0.15, 0.2), limb(-0.4, 0.25, 0.5)],
            legs: [limb(-0.45, 0.03, 0.1), limb(0.5, 0.03, 0.5)],
            ..base
        },
        // Thrown forward off its hind legs, teeth first, paws reaching.
        EnemyKind::Rat => Pose {
            advance: 0.14,
            bow: 0.02,
            nod: -0.2,
            arms: [limb(1.25, 0.15, 0.1); 2],
            legs: [limb(0.3, 0.25, 1.1); 2],
            ..base
        },
        // All that weight thrown forward off her hams behind her teeth.
        EnemyKind::Broodmother => Pose {
            advance: 0.18,
            bow: 0.04,
            nod: -0.15,
            arms: [limb(1.05, 0.38, 0.1), limb(0.9, 0.42, 0.2)],
            legs: [limb(0.3, 0.3, 0.95); 2],
            ..base
        },
        // Sprung forward off its legs, both claws and the jaws arriving.
        EnemyKind::Ghoul => Pose {
            advance: 0.2,
            bow: 0.3,
            nod: 0.2,
            arms: [limb(1.6, -0.1, 0.2); 2],
            legs: [limb(0.5, 0.15, 0.7); 2],
            ..base
        },
        // All of it thrown forward after the arm as it comes over, the
        // other flung out behind.
        EnemyKind::Bloat => Pose {
            advance: 0.14,
            roll: 0.08,
            bow: 0.42,
            twist: 0.3,
            nod: -0.1,
            arms: [limb(1.4, -0.05, 0.05), limb(-0.6, 0.8, 0.6)],
            legs: [limb(-0.25, 0.14, 0.2), limb(0.5, 0.16, 0.6)],
            ..base
        },
        // Bent double behind the club as it comes down.
        EnemyKind::Brute => Pose {
            advance: 0.12,
            bow: 0.5,
            twist: 0.3,
            arms: [limb(1.2, 0.0, 0.0), limb(-0.3, 0.35, 0.5)],
            legs: [limb(-0.3, 0.16, 0.15), limb(0.4, 0.16, 0.45)],
            ..base
        },
        // The fist come over and down, its whole back behind it.
        EnemyKind::CaveTroll => Pose {
            advance: 0.14,
            bow: 0.42,
            twist: 0.4,
            nod: -0.15,
            arms: [limb(1.15, -0.05, 0.1), limb(-0.3, 0.4, 0.5)],
            legs: [limb(0.1, 0.18, 0.75), limb(0.85, 0.18, 1.1)],
            ..base
        },
        // Swept down and forward, leaning into the cut.
        EnemyKind::Lord => Pose {
            advance: 0.15,
            pitch: -0.12,
            bow: 0.1,
            twist: 0.4,
            arms: [limb(1.55, -0.2, 0.1), limb(-0.3, 0.4, 0.4)],
            ..base
        },
        // The maul brought round and down at arm's length, all of it
        // turned in behind the blow.
        EnemyKind::TombGuardian => Pose {
            advance: 0.1,
            bow: 0.35,
            twist: 0.5,
            arms: [limb(1.0, 0.0, 0.4), limb(-0.3, 0.35, 0.5)],
            legs: [limb(-0.3, 0.14, 0.15), limb(0.4, 0.14, 0.45)],
            ..base
        },

        // The crozier swept round and down across it.
        EnemyKind::BoneAbbot => Pose {
            advance: 0.15,
            pitch: -0.12,
            bow: 0.1,
            twist: 0.5,
            arms: [limb(1.1, -0.1, 0.1), limb(-0.3, 0.4, 0.4)],
            ..base
        },
    };
    who.hold.shape(Key::Landed, who.way, pose)
}

/// Where the blow ends up once it has carried through.
fn carried_through(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    if let Some(blow) = blows::of(who) {
        return blow[2];
    }
    let kind = who.kind;
    let hit = landed(who);
    let pose = match kind {
        EnemyKind::Mimic => mimic::carried_through(),
        EnemyKind::Mourner => mourner::carried_through(),
        EnemyKind::Grub => grub::carried_through(),
        EnemyKind::SlagGolem => slag_golem::carried_through(),
        EnemyKind::CinderDrake => cinder_drake::carried_through(),
        EnemyKind::Wight => Pose {
            advance: 0.16,
            bow: 0.54,
            twist: 0.7,
            look: -0.45,
            arms: [limb(0.45, -0.45, 0.25), hit.arms[1]],
            ..hit
        },
        EnemyKind::Spider => worrying(),
        EnemyKind::Imp => Pose {
            bow: 0.52,
            twist: 0.7,
            arms: [limb(0.75, -0.6, 0.35), hit.arms[1]],
            ..hit
        },
        // Down past his knee with it, hanging over the blow.
        EnemyKind::Gaoler => Pose {
            advance: 0.15,
            bow: 0.58,
            twist: 0.55,
            arms: [limb(0.62, -0.3, 0.1), hit.arms[1]],
            ..hit
        },
        EnemyKind::Skeleton => Pose {
            advance: 0.14,
            bow: 0.45,
            twist: 0.6,
            arms: [limb(0.6, -0.5, 0.3), hit.arms[1]],
            ..hit
        },
        // The bite worried downwards, the paws coming to the floor.
        EnemyKind::Rat => Pose {
            advance: 0.16,
            bow: 0.06,
            nod: 0.3,
            arms: [limb(0.5, 0.15, 0.3); 2],
            ..hit
        },
        // Dragging what she has bitten down and back.
        EnemyKind::Broodmother => Pose {
            advance: 0.18,
            bow: 0.1,
            nod: 0.35,
            look: -0.2,
            arms: [limb(0.45, 0.2, 0.3); 2],
            ..hit
        },
        EnemyKind::Ghoul => Pose {
            advance: 0.24,
            bow: 0.45,
            arms: [limb(0.7, -0.25, 0.3); 2],
            ..hit
        },
        // Down after it, until its own gut stops it.
        EnemyKind::Bloat => Pose {
            advance: 0.16,
            bow: 0.6,
            twist: 0.4,
            arms: [limb(1.0, -0.1, 0.05), limb(-0.8, 0.7, 0.4)],
            legs: [limb(-0.05, 0.16, 0.5), limb(0.6, 0.18, 0.85)],
            ..hit
        },
        EnemyKind::Brute => Pose {
            bow: 0.6,
            arms: [limb(0.9, -0.1, 0.0), hit.arms[1]],
            ..hit
        },
        // On into the floor.
        EnemyKind::CaveTroll => Pose {
            bow: 0.52,
            twist: 0.5,
            arms: [limb(0.95, -0.1, 0.05), hit.arms[1]],
            ..hit
        },
        EnemyKind::Lord => Pose {
            twist: 0.6,
            bow: 0.15,
            arms: [limb(0.85, -0.5, 0.1), hit.arms[1]],
            ..hit
        },
        EnemyKind::TombGuardian => Pose {
            bow: 0.4,
            twist: 0.7,
            arms: [limb(0.8, -0.15, 0.35), hit.arms[1]],
            ..hit
        },

        EnemyKind::BoneAbbot => Pose {
            bow: 0.15,
            twist: 0.7,
            arms: [limb(0.75, -0.4, 0.1), hit.arms[1]],
            ..hit
        },
    };
    who.hold.shape(Key::Through, who.way, pose)
}

/// Thrown off balance: reeling back with its weight on a back foot, arms
/// flung wide to catch itself, head hanging. Held for the whole stagger,
/// unlike the brief [`flinch`] every hit causes.
fn reeling(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    let kind = who.kind;
    let base = stand(who);
    let pose = match kind {
        EnemyKind::Mimic => mimic::reeling(),
        EnemyKind::Mourner => mourner::reeling(),
        EnemyKind::Grub => grub::reeling(),
        EnemyKind::SlagGolem => slag_golem::reeling(),
        EnemyKind::CinderDrake => cinder_drake::reeling(),
        EnemyKind::Wight => Pose {
            // Its guard beaten open: the shield thrown out wide with the
            // arm it is strapped to and dragging it round, nothing before
            // its body.
            advance: -0.15,
            pitch: 0.28,
            roll: -0.1,
            bow: 0.0,
            twist: 0.35,
            nod: 0.6,
            look: 0.3,
            arms: [limb(0.3, 0.9, 0.5), limb(0.7, 1.3, 0.5).rolled(0.5)],
            legs: [limb(-0.4, 0.08, 0.3), limb(0.3, 0.08, 0.3)],
            ..base
        },
        EnemyKind::Spider => sprawled(),
        // Knocked head over heels, or nearly: on one heel, everything it
        // has flung out.
        EnemyKind::Imp => Pose {
            lift: 0.03,
            advance: -0.16,
            pitch: 0.34,
            roll: 0.12,
            bow: -0.06,
            twist: 0.12,
            nod: 0.55,
            look: -0.35,
            arms: [limb(0.45, 1.4, 0.15), limb(0.3, 1.45, 0.2)],
            legs: [limb(0.4, 0.25, 0.85), limb(1.2, 0.3, 1.15)],
            ..base
        },
        // Rocked back on his heels with both arms flung out, his chin on
        // his chest.
        EnemyKind::Gaoler => Pose {
            advance: -0.13,
            pitch: 0.27,
            roll: -0.1,
            bow: -0.02,
            twist: 0.25,
            nod: 0.5,
            look: -0.2,
            arms: [limb(0.3, 1.35, 0.25), limb(0.2, 1.4, 0.25)],
            legs: [limb(-0.35, 0.18, 0.35), limb(0.3, 0.18, 0.3)],
            ..base
        },
        // Rocked back onto the right foot, skull lolling, arms splayed.
        EnemyKind::Skeleton => Pose {
            advance: -0.15,
            pitch: 0.3,
            roll: 0.08,
            bow: 0.05,
            twist: 0.25,
            nod: 0.6,
            look: -0.3,
            arms: [limb(0.6, 1.2, 0.3), limb(0.3, 1.0, 0.6)],
            legs: [limb(-0.4, 0.06, 0.3), limb(0.3, 0.06, 0.25)],
            ..base
        },
        // Bowled back onto its rump, forelegs splayed, snout hanging.
        EnemyKind::Rat => Pose {
            advance: -0.12,
            bow: -0.5,
            roll: 0.12,
            nod: 0.6,
            look: -0.35,
            arms: [limb(0.35, 1.4, 0.1), limb(0.2, 1.3, 0.2)],
            legs: [limb(1.0, 0.4, 2.0), limb(0.7, 0.45, 1.6)],
            ..base
        },
        // Rolled back on her hams, a foreleg off the floor, head swinging.
        EnemyKind::Broodmother => Pose {
            advance: -0.2,
            pitch: 0.05,
            bow: -0.42,
            roll: 0.1,
            nod: 0.6,
            look: -0.35,
            arms: [limb(0.35, 1.25, 0.15), limb(0.1, 1.1, 0.25)],
            legs: [limb(0.95, 0.4, 1.9), limb(0.75, 0.45, 1.6)],
            ..base
        },
        // Knocked up off its crouch, claws thrown out, head down.
        EnemyKind::Ghoul => Pose {
            // Its feet are behind its hips: tipping back would sink them.
            lift: 0.045,
            advance: -0.15,
            pitch: 0.32,
            roll: -0.1,
            bow: 0.05,
            nod: 0.55,
            look: 0.3,
            arms: [limb(0.9, 1.25, 0.3), limb(0.7, 1.35, 0.4)],
            legs: [limb(0.2, 0.2, 0.7), limb(0.85, 0.2, 1.1)],
            ..base
        },
        // Its gut swung away with it and its arms out after that, the light
        // one highest, its head thrown over on its neck.
        EnemyKind::Bloat => Pose {
            lift: 0.03,
            advance: -0.14,
            pitch: 0.28,
            roll: 0.16,
            bow: 0.0,
            twist: -0.35,
            nod: 0.5,
            look: 0.35,
            arms: [limb(0.3, 1.3, 0.15), limb(0.5, 1.5, 0.35)],
            legs: [limb(-0.35, 0.2, 0.3), limb(0.3, 0.2, 0.3)],
            ..base
        },
        // The club flung up and out, the great body sagging back.
        EnemyKind::Brute => Pose {
            advance: -0.12,
            pitch: 0.28,
            roll: 0.1,
            bow: 0.0,
            twist: 0.3,
            nod: 0.5,
            arms: [limb(1.0, 1.3, 0.6), limb(0.4, 1.3, 0.4)],
            legs: [limb(-0.35, 0.22, 0.35), limb(0.3, 0.22, 0.3)],
            ..base
        },
        // Its top half has gone over backwards and is taking the rest with
        // it, the long arms flung out to catch at the walls.
        EnemyKind::CaveTroll => Pose {
            lift: 0.045,
            advance: -0.16,
            pitch: 0.2,
            roll: 0.1,
            bow: -0.22,
            twist: 0.3,
            nod: 0.55,
            arms: [limb(0.45, 1.25, 0.35), limb(0.1, 1.35, 0.3)],
            legs: [limb(0.1, 0.24, 0.6), limb(0.75, 0.24, 0.95)],
            ..base
        },
        // Hurled back through the air, sword arm thrown wide, head bowed.
        EnemyKind::Lord | EnemyKind::BoneAbbot => Pose {
            advance: -0.15,
            pitch: 0.3,
            roll: -0.12,
            bow: 0.05,
            twist: -0.3,
            nod: 0.6,
            arms: [limb(0.5, 1.3, 0.2), limb(0.6, 1.2, 0.5)],
            ..base
        },
        // Rocked back stiff as a post, one gauntlet torn off the maul and
        // the other flung out with it.
        EnemyKind::TombGuardian => Pose {
            lift: 0.02,
            advance: -0.12,
            pitch: 0.22,
            roll: 0.05,
            bow: -0.05,
            twist: 0.25,
            nod: 0.5,
            arms: [limb(0.8, 1.1, 0.5), limb(0.4, 1.2, 0.4)],
            legs: [limb(-0.3, 0.18, 0.3), limb(0.25, 0.18, 0.25)],
            ..base
        },
    };
    who.hold.shape(Key::Reeling, who.way, pose)
}

/// The roll that brings a shield square to the front as it is held up,
/// allowing for how far the shoulders behind it are turned.
const SQUARE: f32 = FRAC_PI_2 - 0.45;

/// On guard: the shoulder turned in behind the shield and the forearm
/// upright, so that it stands square before the body from the shins to the
/// chin and the eyes look over the top of it; the sword held low and back.
/// Only for a kind that carries a shield (see [`crate::combat::Guard`]).
fn guarded(who: impl Into<Figure>) -> Pose {
    let ready = stand(who);
    Pose {
        bow: 0.06,
        twist: -0.45,
        nod: 0.05,
        look: 0.4,
        arms: [
            limb(-0.55, 0.2, 0.75),
            limb(0.45, -0.12, 2.69).rolled(SQUARE),
        ],
        legs: [limb(-0.18, 0.06, 0.2), limb(0.3, 0.06, 0.35)],
        ..ready
    }
}

/// How an enemy that has seen the player holds itself between one thing and
/// the next, and what it comes back to: on guard if it has a shield to be
/// behind, and otherwise as it stands.
fn rest(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    if who.kind.guard().is_some() {
        guarded(who)
    } else {
        stand(who)
    }
}

/// Coming on behind a shield, `phase` radians through the cycle of `gait`:
/// the legs go and the rest hardly does, the shield kept upright however
/// far the body leans to it.
fn behind_shield(who: Figure, gait: &Gait, phase: f32) -> Pose {
    let mut pose = guarded(who);
    let (s, c) = phase.sin_cos();
    for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
        pose.legs[side] = limb(
            0.05 + sign * gait.stride * s,
            0.05,
            0.16 + gait.knee * (sign * c).max(0.0),
        );
    }
    pose.arms[part::RIGHT].swing -= gait.arm * s;
    pose.arms[part::LEFT].swing += gait.lean;
    pose.twist -= gait.twist * s;
    pose.roll += gait.rock * s;
    pose.bow += gait.lean;
    pose.nod -= 0.7 * gait.lean;
    pose
}

/// Awake but going nowhere: what `rest` is when it is held. On guard, the
/// eyes stay on the player and the shield shifts a little.
fn waiting(who: impl Into<Figure>, clock: f32) -> Pose {
    let who: Figure = who.into();
    // Its idling is a chest's: once up it is not to be taken for one.
    if who.kind == EnemyKind::Mimic {
        return mimic::gaping(clock);
    }
    if who.kind.guard().is_none() {
        return idle(who, clock);
    }
    let mut pose = guarded(who);
    let shift = (clock * 1.1).sin();
    pose.roll += 0.012 * shift;
    pose.bow += 0.012 * (clock * 0.7).sin();
    pose.arms[part::LEFT].out += 0.02 * shift;
    pose.arms[part::RIGHT].swing += 0.04 * (clock * 0.7).cos();
    pose
}

/// A windup `p` of the way through, drawn as `pose`, by something with a
/// shield that began it as `from`: the shield stays up before it as it was
/// until just before the blow is let go, then swings aside.
fn opening(from: Pose, mut pose: Pose, p: f32) -> Pose {
    let open = smooth((p - SHIELD_OPENS) / (TRACKING - SHIELD_OPENS));
    pose.arms[part::LEFT] = from.arms[part::LEFT].mix(pose.arms[part::LEFT], open);
    pose
}

/// Jolted by a blow on its shield, `h` from 1 (just struck) down to 0: the
/// shield driven back against the shoulder behind it, still upright, the
/// head ducked down behind the rim, all of it rocked back a step.
fn jolted(mut pose: Pose, h: f32) -> Pose {
    let h = h.clamp(0.0, 1.0);
    let h = h * h;
    pose.advance -= 0.05 * h;
    pose.pitch += 0.07 * h;
    pose.bow -= 0.05 * h;
    pose.nod += 0.16 * h;
    pose.twist += 0.1 * h;
    let shield = &mut pose.arms[part::LEFT];
    shield.swing -= 0.25 * h;
    shield.bend += 0.25 * h;
    pose
}

/// How a kind walks: how far its thighs swing either way, how far a knee
/// folds as its foot comes through, how far its arms swing, how far its
/// shoulders turn and its body rocks, and how far it leans into the walk.
struct Gait {
    stride: f32,
    knee: f32,
    arm: f32,
    twist: f32,
    rock: f32,
    lean: f32,
}

fn gait(kind: EnemyKind) -> Gait {
    match kind {
        EnemyKind::Mimic => mimic::gait(),
        EnemyKind::Mourner => mourner::gait(),
        EnemyKind::Grub => grub::gait(),
        EnemyKind::SlagGolem => slag_golem::gait(),
        EnemyKind::CinderDrake => cinder_drake::gait(),
        EnemyKind::Wight => Gait {
            // A heavy, level tread, all of it kept behind the shield.
            stride: 0.5,
            knee: 0.55,
            arm: 0.1,
            twist: 0.05,
            rock: 0.025,
            lean: 0.05,
        },
        // Quick little steps, too many to count. (What its legs do is
        // [`crawl`]'s; only the stride is asked for.)
        EnemyKind::Spider => Gait {
            stride: 0.175,
            knee: 0.0,
            arm: 0.0,
            twist: 0.0,
            rock: 0.0,
            lean: 0.0,
        },
        // A scamper: quick little steps on its toes, all elbows.
        EnemyKind::Imp => Gait {
            stride: 0.5,
            knee: 0.65,
            arm: 0.35,
            twist: 0.12,
            rock: 0.05,
            lean: 0.08,
        },
        // A tread that comes down hard: short, and rolling from foot to
        // foot.
        EnemyKind::Gaoler => Gait {
            stride: 0.45,
            knee: 0.55,
            arm: 0.24,
            twist: 0.14,
            rock: 0.055,
            lean: 0.05,
        },
        EnemyKind::Skeleton => Gait {
            stride: 0.6,
            knee: 0.8,
            arm: 0.45,
            twist: 0.1,
            rock: 0.02,
            lean: 0.1,
        },
        // A scurry: short quick steps, the body level, the rump swaying.
        EnemyKind::Rat => Gait {
            stride: 0.5,
            knee: 0.7,
            arm: 0.45,
            twist: 0.06,
            rock: 0.03,
            lean: 0.0,
        },
        // Her young's trot at a sow's pace, her belly rolling with it.
        EnemyKind::Broodmother => Gait {
            stride: 0.4,
            knee: 0.5,
            arm: 0.38,
            twist: 0.07,
            rock: 0.05,
            lean: 0.0,
        },
        EnemyKind::Ghoul => Gait {
            stride: 0.65,
            knee: 0.6,
            arm: 0.3,
            twist: 0.08,
            rock: 0.04,
            lean: 0.0,
        },
        // A lurch: short steps, all of it thrown over onto each.
        EnemyKind::Bloat => Gait {
            stride: 0.36,
            knee: 0.5,
            arm: 0.1,
            twist: 0.12,
            rock: 0.09,
            lean: 0.05,
        },
        EnemyKind::Brute => Gait {
            stride: 0.45,
            knee: 0.55,
            arm: 0.2,
            twist: 0.12,
            rock: 0.07,
            lean: 0.06,
        },
        // On its knuckles as much as on its feet, a shoulder thrown
        // forward with each fist.
        EnemyKind::CaveTroll => Gait {
            stride: 0.36,
            knee: 0.5,
            arm: 0.42,
            twist: 0.2,
            rock: 0.06,
            lean: 0.08,
        },
        // It has no legs to show: it drifts.
        EnemyKind::Lord | EnemyKind::BoneAbbot => Gait {
            stride: 0.0,
            knee: 0.0,
            arm: 0.06,
            twist: 0.04,
            rock: 0.025,
            lean: 0.07,
        },
        // The tread of something never meant to walk: short, slow, stiff
        // steps, all its weight thrown over each, its hands on the maul.
        EnemyKind::TombGuardian => Gait {
            stride: 0.38,
            knee: 0.5,
            arm: 0.0,
            twist: 0.05,
            rock: 0.055,
            lean: 0.05,
        },
    }
}

/// How a kind runs a player down: a longer stride with the knees folding
/// higher, the arms pumping, and a lean into it. The ghoul's lope is
/// already its run.
fn run_gait(kind: EnemyKind) -> Gait {
    match kind {
        EnemyKind::Mimic => mimic::run_gait(),
        EnemyKind::Mourner => mourner::run_gait(),
        EnemyKind::Grub => grub::run_gait(),
        EnemyKind::SlagGolem => slag_golem::run_gait(),
        EnemyKind::CinderDrake => cinder_drake::run_gait(),
        EnemyKind::Wight => Gait {
            stride: 0.62,
            knee: 0.85,
            arm: 0.18,
            twist: 0.07,
            rock: 0.035,
            lean: 0.14,
        },
        EnemyKind::Spider => Gait {
            stride: 0.24,
            ..gait(kind)
        },
        // The same, flat out.
        EnemyKind::Imp => Gait {
            stride: 0.7,
            knee: 0.95,
            arm: 0.3,
            twist: 0.16,
            rock: 0.06,
            lean: 0.42,
        },
        // A lumbering run, thrown from side to side by the weight of him.
        EnemyKind::Gaoler => Gait {
            stride: 0.62,
            knee: 1.05,
            arm: 0.45,
            twist: 0.24,
            rock: 0.08,
            lean: 0.24,
        },
        EnemyKind::Skeleton => Gait {
            stride: 0.85,
            knee: 1.45,
            arm: 0.8,
            twist: 0.16,
            rock: 0.03,
            lean: 0.32,
        },
        // The same, at full stretch.
        EnemyKind::Rat => Gait {
            stride: 0.75,
            knee: 0.9,
            arm: 0.65,
            twist: 0.08,
            rock: 0.04,
            lean: 0.0,
        },
        EnemyKind::Broodmother => Gait {
            stride: 0.58,
            knee: 0.75,
            arm: 0.55,
            twist: 0.09,
            rock: 0.045,
            lean: 0.0,
        },
        EnemyKind::Ghoul => gait(kind),
        // It can hardly hurry: the same lurch, quicker, falling after its
        // own gut.
        EnemyKind::Bloat => Gait {
            stride: 0.46,
            knee: 0.7,
            arm: 0.12,
            twist: 0.18,
            rock: 0.11,
            lean: 0.2,
        },
        EnemyKind::Brute => Gait {
            stride: 0.62,
            knee: 1.05,
            arm: 0.45,
            twist: 0.16,
            rock: 0.08,
            lean: 0.26,
        },
        EnemyKind::CaveTroll => Gait {
            stride: 0.52,
            knee: 0.9,
            arm: 0.62,
            twist: 0.22,
            rock: 0.07,
            lean: 0.2,
        },
        // Its robe hangs to the floor: it leans from there (see [`run`]),
        // hardly at all over the waist.
        EnemyKind::Lord | EnemyKind::BoneAbbot => Gait {
            stride: 0.0,
            knee: 0.0,
            arm: 0.14,
            twist: 0.06,
            rock: 0.035,
            lean: 0.08,
        },
        // The same tread, leant into.
        EnemyKind::TombGuardian => Gait {
            stride: 0.55,
            knee: 0.9,
            arm: 0.0,
            twist: 0.08,
            rock: 0.07,
            lean: 0.2,
        },
    }
}

/// How fast a kind's walk cycle turns, in radians per second, at `speed`
/// tiles per second: fast enough that its feet keep up with the ground.
fn cadence(kind: EnemyKind, speed: f32) -> f32 {
    steps(kind, gait(kind).stride, speed)
}

/// How fast a kind's run turns, as [`cadence`] does its walk.
fn run_cadence(kind: EnemyKind, speed: f32) -> f32 {
    steps(kind, run_gait(kind).stride, speed)
}

/// Radians per second of a cycle whose thighs swing `stride` either way,
/// at `speed` tiles per second.
fn steps(kind: EnemyKind, stride: f32, speed: f32) -> f32 {
    let legs = models::joints(model_of(kind)).and_then(|j| j.legs);
    let Some([[hip, knee, ankle], _]) = legs else {
        return 3.0;
    };
    let length = hip.distance(knee) + knee.distance(ankle);
    // One cycle is two steps, each covering the leg's swing fore and aft.
    let ground = 4.0 * length * stride.sin();
    if ground > 1e-3 {
        TAU * speed / ground
    } else {
        3.0
    }
}

/// A rat's scurry, `phase` radians through the cycle, over `pose` with its
/// body and hind thighs already swung: a trot, each foreleg moving with the
/// hind leg across from it. The hind shin keeps the foot under the body
/// however the thigh swings, so the back stays level, and a forepaw is
/// tucked up as it comes through.
fn scurry(kind: EnemyKind, mut pose: Pose, gait: &Gait, phase: f32) -> Pose {
    let ready = stand(kind);
    let (s, c) = phase.sin_cos();
    for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
        pose.legs[side].bend += 0.6 * sign * gait.stride * s;
        pose.arms[side] = ready.arms[side];
        pose.arms[side].swing -= sign * gait.arm * s;
        pose.arms[side].bend += gait.knee * (-sign * c).max(0.0);
    }
    // Bounding a little, and nosing along.
    pose.lift += 0.012 * gait.stride * (1.0 - (2.0 * phase).cos());
    pose.nod = ready.nod + 0.06 * (2.0 * phase).sin();
    pose
}

/// A troll going along on its knuckles, `phase` radians through the cycle,
/// over `pose` with its body and legs already swung: each arm reaches with
/// the leg across from it, is lifted as it comes through, and hangs straight
/// down from the leaning body between.
fn knuckled(kind: EnemyKind, mut pose: Pose, gait: &Gait, phase: f32) -> Pose {
    let ready = stand(kind);
    let (s, c) = phase.sin_cos();
    for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
        let through = (-sign * c).max(0.0);
        pose.arms[side] = ready.arms[side];
        pose.arms[side].swing += gait.lean - sign * gait.arm * s - 0.25 * through;
        pose.arms[side].bend += (0.45 + gait.lean) * through;
    }
    pose
}

/// What a bloat's weight does to its walk, `phase` radians through the
/// cycle: it comes down hard on the side of its heavy arm, the gut swings
/// over each foot after the rest of it, and the arm is dragged along behind.
fn lurch(pose: &mut Pose, phase: f32) {
    let after = (phase - 0.8).sin();
    pose.bow += 0.07 * phase.sin().max(0.0);
    pose.roll += 0.04 * after;
    pose.twist -= 0.08 * after;
    pose.swell += 0.05 * (2.0 * phase - 0.8).sin();
    pose.arms[part::RIGHT].swing -= 0.22 + 0.08 * after;
}

/// Walking, `phase` radians through the cycle.
fn walk(who: impl Into<Figure>, phase: f32) -> Pose {
    let who: Figure = who.into();
    let kind = who.kind;
    let gait = gait(kind);
    let mut pose = stand(who);
    let (s, c) = phase.sin_cos();
    for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
        pose.legs[side].swing += sign * gait.stride * s;
        // The knee folds while that foot is coming through to the front.
        pose.legs[side].bend += gait.knee * (sign * c).max(0.0);
        // Arms swing against the legs.
        pose.arms[side].swing -= sign * gait.arm * s * who.hold.arm_swing(side);
    }
    pose.twist -= gait.twist * s;
    pose.roll += gait.rock * s;
    pose.bow += gait.lean;
    match kind {
        EnemyKind::Mimic => pose = mimic::walking(pose, &gait, phase),
        EnemyKind::Mourner => pose = mourner::walking(pose, &gait, phase),
        EnemyKind::Grub => pose = grub::walking(pose, &gait, phase),
        EnemyKind::SlagGolem => pose = slag_golem::walking(pose, &gait, phase),
        EnemyKind::CinderDrake => pose = cinder_drake::walking(pose, &gait, phase),
        EnemyKind::Wight => pose = behind_shield(who, &gait, phase),
        EnemyKind::Spider => pose = scuttle([0.0, 1.0], phase),
        // Bobbing along, its hands paddling at its chest.
        EnemyKind::Imp => {
            pose.lift += 0.006 * (1.0 - (2.0 * phase).cos());
            for arm in &mut pose.arms {
                arm.swing += 0.2;
                arm.bend += 0.35;
            }
        }
        // The cleaver is carried rather than swung.
        EnemyKind::Gaoler => pose.arms[0].swing += 0.6 * gait.arm * s,
        EnemyKind::Skeleton => {}
        EnemyKind::Rat | EnemyKind::Broodmother => pose = scurry(kind, pose, &gait, phase),
        // Claws out in front as it lopes.
        EnemyKind::Ghoul => {
            for arm in &mut pose.arms {
                arm.swing += 0.4;
                arm.bend -= 0.2;
            }
        }
        EnemyKind::Bloat => lurch(&mut pose, phase),
        // The club stays on the shoulder: that arm hardly swings.
        EnemyKind::Brute => pose.arms[0].swing += gait.arm * s * 0.7,
        EnemyKind::CaveTroll => pose = knuckled(kind, pose, &gait, phase),
        // Bobbing as it drifts, the left hand reaching.
        EnemyKind::Lord | EnemyKind::BoneAbbot => {
            pose.lift += 0.02 * (phase * 0.7).sin();
            pose.arms[1] = limb(0.9, 0.2, 0.5);
        }
        // Its hands stay on the maul.
        EnemyKind::TombGuardian => {}
    }
    pose
}

/// The tomb guardian's arms at a run: the maul held up clear of its feet as
/// it leans.
const CARRY: [Limb; 2] = [limb(0.41, -0.61, 0.67), limb(-0.05, -0.79, 1.31)];

/// Running a player down, `phase` radians through the cycle: as a walk,
/// but the stride longer, the knees folding higher, the free arms pumping
/// with the elbows bent, and the body leant well into it with the head
/// up to see where it goes. The ghoul lopes as it always does.
fn run(who: impl Into<Figure>, phase: f32) -> Pose {
    let who: Figure = who.into();
    let kind = who.kind;
    if kind == EnemyKind::Ghoul {
        return walk(who, phase);
    }
    let gait = run_gait(kind);
    let ready = stand(who);
    let mut pose = ready;
    let (s, c) = phase.sin_cos();
    for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
        pose.legs[side].swing += sign * gait.stride * s;
        pose.legs[side].bend += gait.knee * (sign * c).max(0.0);
        let free = who.hold.arm_swing(side);
        pose.arms[side].swing -= sign * gait.arm * s * free;
        pose.arms[side].bend += 0.7 * free;
    }
    // A weapon in one hand is carried a little higher at a run, clear of the
    // stride. One in both is up already.
    let raised = if who.hold.both_hands() { 0.0 } else { 0.2 };
    pose.arms = steady(who, pose.arms, gait.lean + raised);
    pose.twist -= gait.twist * s;
    pose.roll += gait.rock * s;
    pose.bow += gait.lean;
    pose.nod -= 0.7 * gait.lean;
    match kind {
        EnemyKind::Mimic => pose = mimic::running(pose, &gait, phase),
        EnemyKind::Mourner => pose = mourner::running(pose, &gait, phase),
        EnemyKind::Grub => pose = grub::running(pose, &gait, phase),
        EnemyKind::SlagGolem => pose = slag_golem::running(pose, &gait, phase),
        EnemyKind::CinderDrake => pose = cinder_drake::running(pose, &gait, phase),
        EnemyKind::Wight => pose = behind_shield(who, &gait, phase),
        EnemyKind::Spider => pose = crawl([0.0, 1.0], phase, step_of(&gait), -0.012),
        // Bounding, its claws up over its shoulders and flapping.
        EnemyKind::Imp => {
            pose.lift += 0.008 * (1.0 - (2.0 * phase).cos());
            for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
                pose.arms[side] = limb(
                    1.15 - sign * gait.arm * s,
                    -0.35 - 0.1 * (2.0 * phase).sin(),
                    1.35,
                );
            }
        }
        // The cleaver up by his ear as he comes, only bouncing there.
        EnemyKind::Gaoler => {
            pose.arms[0] = limb(0.5 + 0.12 * (2.0 * phase).sin(), 0.4, 1.7);
        }
        EnemyKind::Skeleton | EnemyKind::Ghoul => {}
        // The wasted hand let go of the seam to reach for who it is after.
        EnemyKind::Bloat => {
            pose.arms = [
                limb(0.1 - gait.arm * s, 0.3, 0.12),
                limb(1.0 + gait.arm * s, 0.3, 0.5 + 0.2 * c.max(0.0)),
            ];
            lurch(&mut pose, phase);
        }
        EnemyKind::Rat | EnemyKind::Broodmother => pose = scurry(kind, pose, &gait, phase),
        // The club stays on its shoulder, bouncing a little; the free fist
        // pumps.
        EnemyKind::Brute => {
            pose.arms[0] = ready.arms[0];
            pose.arms[0].swing -= 0.25 * gait.arm * s;
        }
        EnemyKind::CaveTroll => pose = knuckled(kind, pose, &gait, phase),
        // Tipped into a quicker drift, bobbing, the greatsword held low and
        // forward at its side and the left hand reaching.
        EnemyKind::Lord | EnemyKind::BoneAbbot => {
            pose.pitch -= 0.14;
            pose.lift += 0.02 + 0.02 * (phase * 1.4).sin();
            pose.arms[0] = ready.arms[0];
            pose.arms[0].swing += 0.35 - 0.3 * gait.arm * s;
            pose.arms[1] = limb(1.1 - gait.arm * s, 0.2, 0.4);
        }
        // The maul hefted a little higher, in both hands still.
        EnemyKind::TombGuardian => pose.arms = CARRY,
    }
    pose
}

/// `arms` holding a weapon as they were while the body bows `bow` over
/// it, not tipped down with it; a free hand goes where the body takes it.
fn steady(who: Figure, mut arms: [Limb; 2], bow: f32) -> [Limb; 2] {
    for (side, arm) in arms.iter_mut().enumerate() {
        arm.swing += (1.0 - who.hold.arm_swing(side)) * bow;
    }
    arms
}

/// The first of gathering itself to charge: the ghoul drops flat on its
/// belly, the brute rears up roaring with its arms flung wide, the lord
/// rises and turns side on, the troll beats its chest.
fn gathered(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    let base = stand(who);
    let armed = who.hold != Hold::Empty;
    match who.kind {
        EnemyKind::Mimic => mimic::gathered(),
        EnemyKind::Mourner => mourner::gathered(),
        EnemyKind::Grub => grub::gathered(),
        EnemyKind::SlagGolem => slag_golem::gathered(),
        EnemyKind::CinderDrake => cinder_drake::gathered(),
        EnemyKind::Wight => Pose {
            // Sinking down behind the shield.
            bow: 0.16,
            nod: -0.05,
            arms: [limb(-0.5, 0.2, 0.8), limb(0.6, -0.12, 2.64).rolled(SQUARE)],
            legs: [limb(0.3, 0.08, 0.85), limb(0.75, 0.08, 1.05)],
            ..guarded(who)
        },
        EnemyKind::Spider => crouched(0.5),
        // Dropped on its haunches, its hands flat before it.
        EnemyKind::Imp => Pose {
            bow: 0.34,
            nod: -0.3,
            arms: [limb(0.95, 0.35, 0.4); 2],
            legs: [limb(1.2, 0.25, 1.98); 2],
            ..base
        },
        // Shoulders up and head down, both arms hanging wide.
        EnemyKind::Gaoler => Pose {
            bow: 0.2,
            nod: -0.1,
            arms: [limb(0.3, 0.55, 0.6), limb(0.25, 0.6, 0.5)],
            legs: [limb(0.45, 0.17, 0.85); 2],
            ..base
        },
        // Sinking onto bent knees, hands loose.
        EnemyKind::Skeleton => Pose {
            bow: 0.25,
            nod: -0.15,
            arms: if armed {
                steady(who, base.arms, 0.25)
            } else {
                [limb(0.3, 0.2, 0.6), limb(0.25, 0.2, 0.6)]
            },
            legs: [limb(0.5, 0.05, 0.9); 2],
            ..base
        },
        // Sinking low on all fours, nose up.
        EnemyKind::Rat => Pose {
            nod: -0.2,
            arms: [limb(-0.95, 0.2, 1.98); 2],
            legs: [limb(1.02, 0.33, 2.24); 2],
            ..base
        },
        // Settling back on her hams, nose down, taking the measure of it.
        EnemyKind::Broodmother => Pose {
            nod: 0.1,
            arms: [limb(-0.75, 0.24, 1.5); 2],
            legs: [limb(1.12, 0.36, 2.02); 2],
            ..base
        },
        // Flattened to the floor, claws spread on the stone, eyes up.
        EnemyKind::Ghoul => Pose {
            pitch: -0.04,
            bow: 0.35,
            nod: -0.4,
            arms: [limb(0.35, 0.35, 0.25); 2],
            legs: [limb(1.05, 0.2, 1.65); 2],
            ..base
        },
        // Squatting under its own weight, the heavy arm out to steady it.
        EnemyKind::Bloat => Pose {
            bow: 0.15,
            nod: -0.1,
            arms: [limb(0.3, 0.6, 0.3), CLUTCHING],
            legs: [limb(0.5, 0.2, 0.9); 2],
            ..base
        },
        // Rocked back, chest out, head thrown back in a roar, the club off
        // its shoulder and both arms flung out wide.
        EnemyKind::Brute | EnemyKind::TombGuardian => Pose {
            pitch: 0.08,
            bow: -0.2,
            nod: -0.45,
            arms: [limb(0.5, 0.75, 2.0), limb(0.8, 0.95, 0.5)],
            legs: [limb(-0.15, 0.2, 0.2), limb(0.25, 0.2, 0.3)],
            ..base
        },
        // Reared up to its full height with its head back, bellowing, its
        // fists going at its chest.
        EnemyKind::CaveTroll => Pose {
            pitch: 0.05,
            bow: -0.24,
            nod: -0.5,
            arms: [limb(0.75, 0.55, 1.95); 2],
            legs: [limb(0.3, 0.2, 0.6), limb(0.45, 0.2, 0.8)],
            ..base
        },
        // Risen a little, turned side on with its blade side away, the
        // left hand coming up; the head stays on its prey.
        EnemyKind::Lord | EnemyKind::BoneAbbot => Pose {
            lift: 0.04,
            pitch: 0.05,
            twist: -0.45,
            look: 0.4,
            nod: -0.05,
            arms: [limb(0.1, 0.25, 1.0), limb(1.0, 0.15, 0.35)],
            ..base
        },
    }
}

/// Set to charge, the moment before it goes: low and coiled, all of it
/// pointed at the player and nothing raised to strike. The ghoul crouched
/// to spring with its claws swept back; the brute with its head and left
/// shoulder lowered like a bull's, the club tucked on its shoulder and its
/// back foot pawing; the lord side on and leant in, the greatsword drawn
/// back low at its hip with the point aimed ahead, its left hand marking
/// its prey. Told apart from a windup at a glance: a windup raises the
/// weapon high, a brace keeps everything low.
fn braced(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    let base = stand(who);
    let armed = who.hold != Hold::Empty;
    match who.kind {
        EnemyKind::Mimic => mimic::braced(),
        EnemyKind::Mourner => mourner::braced(),
        EnemyKind::Grub => grub::braced(),
        EnemyKind::SlagGolem => slag_golem::braced(),
        EnemyKind::CinderDrake => cinder_drake::braced(),
        EnemyKind::Wight => Pose {
            // Its shoulder set to the back of it.
            bow: 0.3,
            nod: -0.15,
            arms: [limb(-0.6, 0.2, 0.8), limb(0.7, -0.12, 2.74).rolled(SQUARE)],
            legs: [limb(0.2, 0.08, 0.95), limb(0.95, 0.08, 1.3)],
            ..guarded(who)
        },
        EnemyKind::Spider => crouched(1.0),
        // Coiled lower still, its claws swept back.
        EnemyKind::Imp => Pose {
            advance: -0.04,
            bow: 0.5,
            nod: -0.5,
            arms: [limb(-0.75, 0.35, 0.7); 2],
            legs: [limb(1.3, 0.25, 2.15); 2],
            ..base
        },
        // Sunk low behind his left shoulder, the cleaver held back.
        EnemyKind::Gaoler => Pose {
            bow: 0.46,
            nod: -0.32,
            arms: [limb(-0.35, 0.35, 0.8), limb(0.5, 0.25, 0.9)],
            legs: [limb(-0.1, 0.17, 0.55), limb(0.65, 0.17, 1.1)],
            ..base
        },
        // A sprinter's set: the left foot forward, the body low over it.
        EnemyKind::Skeleton => Pose {
            bow: 0.4,
            nod: -0.3,
            arms: if armed {
                steady(who, base.arms, 0.4)
            } else {
                [limb(-0.4, 0.2, 0.9), limb(0.6, 0.15, 0.9)]
            },
            legs: [limb(-0.2, 0.05, 0.6), limb(0.7, 0.05, 1.2)],
            ..base
        },
        // Flat to the floor, all four legs folded under it.
        EnemyKind::Rat => Pose {
            nod: -0.25,
            arms: [limb(-1.15, 0.25, 2.33); 2],
            legs: [limb(1.13, 0.35, 2.46); 2],
            ..base
        },
        // Crouched to spring, her belly flat on the stone, her chin just
        // off it and her eyes up.
        EnemyKind::Broodmother => Pose {
            advance: -0.05,
            bow: 0.06,
            nod: -0.18,
            arms: [limb(-1.0, 0.28, 2.04); 2],
            legs: [limb(1.35, 0.4, 2.3); 2],
            ..base
        },
        EnemyKind::Ghoul => Pose {
            pitch: -0.06,
            advance: -0.05,
            bow: 0.5,
            nod: -0.6,
            arms: [limb(-0.55, 0.35, 0.9); 2],
            legs: [limb(1.2, 0.22, 1.95); 2],
            ..base
        },
        // Hunched low over its gut, the heavy arm hanging back.
        EnemyKind::Bloat => Pose {
            bow: 0.45,
            nod: -0.3,
            arms: [limb(-0.3, 0.45, 0.3), limb(1.0, 0.2, 0.6)],
            legs: [limb(0.6, 0.2, 1.05); 2],
            ..base
        },
        EnemyKind::Brute | EnemyKind::TombGuardian => Pose {
            bow: 0.5,
            twist: -0.35,
            nod: 0.3,
            look: -0.15,
            arms: [limb(0.0, 0.3, 2.5), limb(0.5, 0.15, 1.35)],
            legs: [limb(-0.35, 0.18, 0.25), limb(0.45, 0.18, 0.7)],
            ..base
        },
        // Down on both sets of knuckles, the stone of its back and crown
        // turned to the player like a ram.
        EnemyKind::CaveTroll => Pose {
            bow: 0.5,
            nod: 0.35,
            arms: [limb(0.22, 0.3, 0.8), limb(0.32, 0.3, 0.7)],
            legs: [limb(0.85, 0.2, 1.3), limb(0.5, 0.2, 0.95)],
            ..base
        },
        EnemyKind::Lord | EnemyKind::BoneAbbot => Pose {
            advance: -0.08,
            bow: 0.2,
            twist: -0.65,
            look: 0.55,
            nod: 0.05,
            arms: [limb(-0.35, 0.3, 1.75), limb(1.4, 0.1, 0.15)],
            ..base
        },
    }
}

/// Gathering itself to charge, `p` of the way (0 to 1) through its brace:
/// from `from` into the gathering, then by the time its facing locks (at
/// [`TRACKING`]) into the set it goes from, held there and alive until it
/// goes: the ghoul quivering, the brute pawing the stone, the lord drawing
/// its blade a little further back. `clock` is this enemy's own.
fn bracing(who: impl Into<Figure>, from: Pose, p: f32, clock: f32) -> Pose {
    let who: Figure = who.into();
    let p = p.clamp(0.0, 1.0);
    let gather = smooth(p / GATHER);
    let set = smooth((p - GATHER) / (TRACKING - GATHER));
    let mut pose = from.mix(gathered(who), gather).mix(braced(who), set);
    match who.kind {
        EnemyKind::Mimic | EnemyKind::Mourner | EnemyKind::Grub => {}
        EnemyKind::SlagGolem | EnemyKind::CinderDrake => {}
        EnemyKind::Wight => {}
        EnemyKind::Spider => {}
        // Its rump going from side to side, like a cat's.
        EnemyKind::Imp => pose.twist += 0.05 * set * (clock * 15.0).sin(),
        EnemyKind::Gaoler => {}
        EnemyKind::Skeleton | EnemyKind::Rat | EnemyKind::Bloat => {}
        // Her hindquarters shuffling as she finds her footing.
        EnemyKind::Broodmother => {
            pose.roll += 0.015 * set * (clock * 11.0).sin();
            pose.twist += 0.025 * set * (clock * 11.0).cos();
        }
        EnemyKind::Ghoul => {
            pose.roll += 0.03 * set * (clock * 37.0).sin();
            pose.bow += 0.03 * set * (clock * 29.0).sin();
        }
        EnemyKind::Brute | EnemyKind::TombGuardian => {
            let paw = clock * 8.0;
            pose.legs[0].swing += 0.25 * gather * paw.sin();
            pose.legs[0].bend += 0.5 * gather * paw.cos().max(0.0);
        }
        // Its fists drum on its chest, then a foot drags at the floor.
        EnemyKind::CaveTroll => {
            for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
                pose.arms[side].bend -= 0.35 * gather * (1.0 - set) * (sign * clock * 17.0).sin();
            }
            let paw = clock * 7.0;
            pose.legs[0].swing -= 0.2 * set * paw.sin().max(0.0);
            pose.legs[0].bend += 0.35 * set * paw.sin().max(0.0);
        }
        EnemyKind::Lord | EnemyKind::BoneAbbot => {
            pose.arms[0].swing -= 0.15 * smooth((p - TRACKING) / (1.0 - TRACKING))
        }
    }
    pose
}

/// Charging, `gone` tiles along: out of its brace into the rush. A ghoul
/// leaps, stretched out flat with its claws reaching and its legs trailing,
/// and comes down claws first to skid the rest of the way. The brute runs
/// bent double behind its lowered head and shoulder. The lord lunges, tipped
/// far forward, the greatsword thrust out level ahead of it. A skeleton,
/// a rat or a bloat, which have no charge, only run.
fn charging(who: impl Into<Figure>, gone: f32) -> Pose {
    let who: Figure = who.into();
    let kind = who.kind;
    let gone = gone.max(0.0);
    let length = kind.charge().map_or(STAND_IN_CHARGE, |c| c.distance);
    // Its stride keeps up with the ground it covers.
    let phase = gone * run_cadence(kind, 1.0);
    let base = stand(who);
    let rush = match kind {
        EnemyKind::Mimic => mimic::charging(gone, phase),
        EnemyKind::Mourner => mourner::charging(gone, phase),
        EnemyKind::Grub => grub::charging(gone, phase),
        EnemyKind::SlagGolem => slag_golem::charging(gone, phase),
        EnemyKind::CinderDrake => cinder_drake::charging(gone, phase),
        EnemyKind::Wight => Pose {
            advance: 0.06,
            ..run(who, phase)
        },
        EnemyKind::Spider => Pose {
            advance: 0.08,
            ..run(who, phase)
        },
        EnemyKind::Imp => run(who, phase),
        EnemyKind::Gaoler => run(who, phase),
        EnemyKind::Skeleton => run(who, phase),
        EnemyKind::Rat => Pose {
            advance: 0.08,
            ..run(who, phase)
        },
        // A pounce, as the ghoul's, but carried nose up into the air and
        // nose down out of it, the forelegs reaching and the hind ones
        // left out behind.
        EnemyKind::Broodmother => {
            let leap = length * LEAP_SHARE;
            let turn = std::f32::consts::PI * (gone / leap).min(1.0);
            let flying = Pose {
                lift: 0.05 + 1.2 * LEAP_HEIGHT * turn.sin(),
                advance: 0.18,
                pitch: 0.1 * turn.cos(),
                nod: -0.2,
                arms: [limb(1.2, 0.42, 0.1), limb(1.0, 0.45, 0.2)],
                legs: [limb(-0.75, 0.25, 0.35), limb(-0.6, 0.25, 0.4)],
                ..base
            };
            flying.mix(landed(who), smooth((gone - leap) / 0.6))
        }
        EnemyKind::Ghoul => {
            let leap = length * LEAP_SHARE;
            let flying = Pose {
                lift: LEAP_HEIGHT * (std::f32::consts::PI * (gone / leap).min(1.0)).sin(),
                pitch: -0.4,
                bow: 0.2,
                nod: -0.55,
                arms: [limb(2.0, 0.25, 0.15); 2],
                legs: [limb(-0.25, 0.15, 0.4); 2],
                ..base
            };
            flying.mix(landed(who), smooth((gone - leap) / 0.6))
        }
        EnemyKind::Bloat => run(who, phase),
        EnemyKind::Brute | EnemyKind::TombGuardian => {
            let mut pose = run(who, phase);
            pose.bow += 0.28;
            pose.twist -= 0.3;
            pose.nod = 0.25;
            pose.arms[1] = limb(0.5, 0.2, 1.35);
            pose
        }
        // Bent double, its head down behind the stone of its crown and its
        // fists pounding along under it.
        EnemyKind::CaveTroll => {
            let mut pose = run(who, phase);
            pose.bow += 0.26;
            pose.nod = 0.35;
            for arm in &mut pose.arms {
                arm.out += 0.25;
                arm.swing += 0.15;
                arm.bend += 0.75;
            }
            pose
        }
        EnemyKind::Lord | EnemyKind::BoneAbbot => Pose {
            lift: 0.06,
            advance: 0.1,
            pitch: -0.26,
            bow: 0.1,
            twist: 0.35,
            nod: -0.2,
            look: -0.3,
            arms: [limb(1.65, -0.05, 0.05), limb(-0.45, 0.5, 0.3)],
            ..base
        },
    };
    braced(who).mix(rush, smooth(gone / BREAK_OUT))
}

/// Worked up to `feat` as far as it goes, the moment before it comes: the
/// warning the player reads, and told apart from a blow's.
fn worked_up(who: impl Into<Figure>, feat: Feat) -> Pose {
    let who: Figure = who.into();
    let back = drawn_back(who);
    match who.kind {
        EnemyKind::Mimic => return mimic::worked_up(feat),
        EnemyKind::Mourner => return mourner::worked_up(feat),
        EnemyKind::Grub => return grub::worked_up(feat),
        EnemyKind::SlagGolem => return slag_golem::worked_up(feat),
        EnemyKind::CinderDrake => return cinder_drake::worked_up(feat),
        _ => {}
    }
    match (who.kind, feat) {
        // Leant right back with the fire held up behind its head in one
        // hand, the other marking where it is to go.
        (EnemyKind::Imp, Feat::Lob) => Pose {
            advance: -0.05,
            pitch: 0.12,
            bow: -0.2,
            twist: -0.6,
            nod: 0.12,
            look: 0.5,
            arms: [limb(2.75, -0.05, 0.95), limb(0.95, 1.4, 0.1)],
            legs: [limb(0.6, 0.16, 1.35), limb(1.05, 0.16, 1.2)],
            ..stand(who)
        },
        (_, Feat::Lob) => worked_up(who, Feat::Spell),
        (_, Feat::Keen | Feat::Dive | Feat::Erupt | Feat::Breath) => gathered(who),
        // Balled up on its haunches as small as it goes, its arms folded in
        // and its chin tucked down, the crown of its head to the player.
        (EnemyKind::Imp, Feat::Blink) => Pose {
            bow: 0.62,
            nod: 0.45,
            arms: [limb(0.7, 0.6, 1.7), limb(0.6, 0.65, 1.8)],
            legs: [limb(1.4, 0.2, 2.1); 2],
            lift: 0.15 * BALLED_SINK,
            squash: 0.85,
            ..stand(who)
        },
        // Nothing else blinks: crouched, as if it were about to charge.
        (_, Feat::Blink) => gathered(who),
        // Going round over his head at the end of a raised left arm, that
        // shoulder turned back and the cleaver held out against the pull.
        (_, Feat::Hook) => Pose {
            pitch: 0.06,
            bow: -0.08,
            twist: 0.35,
            nod: 0.05,
            look: -0.3,
            arms: [limb(0.35, 0.6, 0.7), limb(2.6, 0.3, 0.2)],
            legs: [limb(0.3, 0.16, 0.25), limb(-0.25, 0.16, 0.25)],
            ..stand(who)
        },
        // Sunk on bent knees, both hands heaving the maul up over the helm.
        (EnemyKind::TombGuardian, Feat::Slam) => Pose {
            pitch: 0.04,
            bow: -0.1,
            twist: 0.0,
            nod: 0.05,
            arms: [limb(1.75, 0.7, 1.7), limb(1.76, 1.13, 1.53)],
            legs: [limb(0.75, 0.3, 1.5), limb(0.9, 0.3, 1.6)],
            ..back
        },
        // The crozier held straight up before it at arm's length, the left
        // hand swept back.
        (EnemyKind::BoneAbbot, Feat::Spell) => Pose {
            pitch: 0.04,
            bow: -0.1,
            twist: -0.25,
            look: 0.2,
            nod: -0.1,
            arms: [limb(1.2, 0.1, 0.42), limb(-0.5, 0.5, 0.5)],
            ..back
        },
        // Both arms flung up and wide and the head thrown back, lifting the
        // dead out of the floor.
        (EnemyKind::BoneAbbot, Feat::Summons) => Pose {
            pitch: 0.06,
            bow: -0.2,
            twist: 0.0,
            look: 0.0,
            nod: -0.4,
            arms: [limb(2.0, -0.8, 0.0), limb(0.2, 2.2, 0.3)],
            ..back
        },
        // Both fists heaved up behind its head at once, chest and chin to
        // the roof: its windup lifts only the one, and looks at the player.
        (EnemyKind::CaveTroll, Feat::Slam) => Pose {
            pitch: 0.08,
            bow: -0.34,
            nod: -0.55,
            arms: [limb(1.95, -0.08, 2.1); 2],
            legs: [limb(0.85, 0.24, 1.35); 2],
            ..stand(who)
        },
        // Right up on her hind legs with her forelegs spread and her head
        // flung back, shrieking: to bite she only half rears, head down.
        (EnemyKind::Broodmother, Feat::Summons) => Pose {
            bow: -1.05,
            nod: -0.6,
            arms: [limb(0.75, 1.15, 0.5), limb(0.6, 1.1, 0.6)],
            legs: [limb(0.5, 0.32, 1.1); 2],
            ..stand(who)
        },
        // Whatever it brings down on the floor held as high as it goes.
        (_, Feat::Slam) => Pose {
            pitch: 0.14,
            bow: -0.3,
            nod: -0.2,
            arms: [limb(2.8, 0.25, 0.4); 2],
            ..back
        },
        (_, Feat::Spell) => Pose {
            arms: [limb(2.4, 0.2, 0.4), limb(1.5, 0.1, 0.2)],
            ..back
        },
        (_, Feat::Summons) => Pose {
            nod: -0.5,
            arms: [limb(2.0, 0.9, 0.3); 2],
            ..back
        },
    }
}

/// The instant `feat` comes off.
fn let_go(who: impl Into<Figure>, feat: Feat) -> Pose {
    let who: Figure = who.into();
    let hit = landed(who);
    match who.kind {
        EnemyKind::Mimic => return mimic::let_go(feat),
        EnemyKind::Mourner => return mourner::let_go(feat),
        EnemyKind::Grub => return grub::let_go(feat),
        EnemyKind::SlagGolem => return slag_golem::let_go(feat),
        EnemyKind::CinderDrake => return cinder_drake::let_go(feat),
        _ => {}
    }
    match (who.kind, feat) {
        // The arm come right over and let go at the top of its reach, up on
        // its toes behind it.
        (EnemyKind::Imp, Feat::Lob) => Pose {
            advance: 0.08,
            pitch: -0.05,
            bow: 0.3,
            twist: 0.45,
            nod: -0.35,
            look: -0.3,
            arms: [limb(2.0, -0.12, 0.08), limb(-0.45, 0.5, 0.5)],
            legs: [limb(0.2, 0.14, 0.55), limb(0.95, 0.14, 1.1)],
            ..stand(who)
        },
        (_, Feat::Lob) => let_go(who, Feat::Spell),
        (_, Feat::Keen | Feat::Dive | Feat::Erupt | Feat::Breath) => stand(who),
        // Here it is: up on the toes of one foot with the other kicked out
        // at the player, both arms flung up wide and its head thrown back,
        // laughing.
        (EnemyKind::Imp, Feat::Blink) => Pose {
            pitch: 0.06,
            roll: 0.1,
            bow: -0.16,
            nod: -0.4,
            arms: [limb(0.0, 2.3, 0.3), limb(0.0, 2.0, 0.45)],
            legs: [limb(0.15, 0.1, 0.3), limb(1.3, 0.35, 0.75)],
            ..stand(who)
        },
        // Nothing else blinks, and would only be standing there.
        (_, Feat::Blink) => stand(who),
        // Flung out along his arm, all of him turned in behind it.
        (_, Feat::Hook) => Pose {
            advance: 0.12,
            bow: 0.3,
            twist: -0.5,
            nod: -0.15,
            look: 0.35,
            arms: [limb(-0.35, 0.5, 0.6), limb(1.65, 0.05, 0.05)],
            legs: [limb(-0.4, 0.15, 0.2), limb(0.5, 0.15, 0.5)],
            ..stand(who)
        },
        // Down on its right knee behind the maul, its head on the floor.
        (EnemyKind::TombGuardian, Feat::Slam) => Pose {
            advance: 0.1,
            bow: 0.42,
            twist: 0.0,
            nod: -0.15,
            arms: [limb(0.7, -0.75, 0.46), limb(0.21, -0.98, 1.17)],
            legs: [limb(-0.35, 0.14, 1.0), limb(0.95, 0.16, 1.05)],
            ..hit
        },
        // The crozier thrust out at the player, the left hand with it.
        (EnemyKind::BoneAbbot, Feat::Spell) => Pose {
            advance: 0.12,
            pitch: -0.1,
            bow: 0.3,
            twist: 0.2,
            nod: -0.3,
            arms: [limb(0.9, 0.0, 0.05), limb(1.3, 0.1, 0.1)],
            ..hit
        },
        // Both arms dropped, the crozier's foot brought down on the floor.
        (EnemyKind::BoneAbbot, Feat::Summons) => Pose {
            advance: 0.0,
            pitch: 0.0,
            bow: 0.2,
            twist: 0.0,
            nod: 0.1,
            arms: [limb(0.55, 0.2, 1.15), limb(0.3, 0.5, 0.3)],
            ..hit
        },
        // Both fists into the floor in front of it, squatting behind them.
        (EnemyKind::CaveTroll, Feat::Slam) => Pose {
            advance: 0.1,
            bow: 0.72,
            nod: -0.3,
            arms: [limb(1.52, -0.12, 0.05); 2],
            legs: [limb(1.1, 0.26, 1.6); 2],
            ..stand(who)
        },
        // Dropped back on all fours, forelegs wide, her head hanging.
        (EnemyKind::Broodmother, Feat::Summons) => Pose {
            advance: 0.08,
            bow: 0.12,
            nod: 0.25,
            arms: [limb(-0.45, 0.42, 1.0); 2],
            legs: [limb(0.75, 0.32, 1.55); 2],
            ..stand(who)
        },
        // Down on the floor with both hands, bent double.
        (_, Feat::Slam) => Pose {
            bow: 0.75,
            arms: [limb(0.9, 0.05, 0.0); 2],
            ..hit
        },
        (_, Feat::Spell) => Pose {
            arms: [limb(1.5, 0.1, 0.1), limb(1.4, 0.3, 0.1)],
            ..hit
        },
        (_, Feat::Summons) => Pose {
            bow: 0.1,
            arms: [limb(0.9, 0.7, 0.4); 2],
            ..hit
        },
    }
}

/// The share of a lob's windup by which its fire has been scooped up, and by
/// which the arm is as far back with it as it goes.
const SCOOPED: f32 = 0.34;
const LOB_BACK: f32 = 0.74;
/// The share of it by which a slag golem has its rake in its own grate.
const RAKED_IN: f32 = 0.2;

/// Bent right down over fire coming up in the cup of its right hand, close
/// to the floor, the left curled round it and its eyes on the player. For an
/// imp: a slag golem has its own in its belly to rake out, and nothing else
/// throws fire, and would only stand there.
fn scooping(who: impl Into<Figure>) -> Pose {
    let who: Figure = who.into();
    if who.kind == EnemyKind::SlagGolem {
        return slag_golem::stoking(0.0);
    }
    let ready = stand(who);
    if who.kind != EnemyKind::Imp {
        return ready;
    }
    Pose {
        bow: 0.5,
        twist: 0.22,
        nod: -0.5,
        look: -0.15,
        arms: [limb(0.95, 0.05, 0.7), limb(1.05, -0.1, 0.9)],
        legs: [limb(1.17, 0.24, 1.92); 2],
        ..ready
    }
}

/// Backing off from the player with its face to them, `phase` radians
/// through the cycle: the scamper run backwards, leaning away, its claws up
/// between the two of them.
fn backing(who: impl Into<Figure>, phase: f32) -> Pose {
    let who: Figure = who.into();
    let mut pose = walk(who, -phase);
    pose.pitch += 0.08;
    pose.bow -= 0.16;
    pose.nod += 0.1;
    let s = phase.sin();
    pose.arms = [
        limb(1.15 + 0.12 * s, -0.2, 1.25),
        limb(1.0 - 0.12 * s, -0.25, 1.35),
    ];
    pose
}

/// Whether `enemy` is going backwards: the last step it took was away from
/// where it faces.
fn going_back(enemy: &Enemy) -> bool {
    (enemy.pos - enemy.prev_pos).dot(enemy.facing()) < 0.0
}

/// The share of a blink's windup by which one is balled up for it, and from
/// which it is squeezed smaller still.
const BALLED: f32 = 0.45;
const SQUEEZED: f32 = 0.7;
/// Its height as it goes, and as it comes out again, as a share of what it
/// has balled up.
const GONE_SMALL: f32 = 0.55;
/// How far an imp's hips sink when it balls up, in tiles. A squash leaves
/// that as it was, and would put the feet through the floor, so it is
/// lifted by the share of this that it is squashed by.
const BALLED_SINK: f32 = 0.057;
/// Seconds after coming out of a blink by which it has sprung open, by which
/// it is down again from the hop it comes out with, and by which it has had
/// its laugh and begins to settle.
const SPRUNG_OPEN: f32 = 0.07;
const HOPPED: f32 = 0.18;
const LAUGHED: f32 = 0.2;
/// How high that hop is, in tiles.
const BLINK_HOP: f32 = 0.06;
/// Seconds it takes over all of that, for a kind that has no blink of its
/// own, should one ever be spent after one.
const STAND_IN_BLINK: f32 = 0.35;

/// Balled up to blink and squeezed `k` of the way (0 to 1) down to nothing,
/// or as near as it comes.
fn balled(who: impl Into<Figure>, k: f32) -> Pose {
    let mut pose = worked_up(who, Feat::Blink);
    let lost = pose.squash * (1.0 - GONE_SMALL) * k;
    pose.squash -= lost;
    pose.lift += BALLED_SINK * lost;
    pose
}

/// Gathering itself to blink, `p` of the way (0 to 1): snatched in on
/// itself, held there quaking, and squeezed smaller until it is gone at 1.
/// It never opens out of that where it was: it does so where it comes out.
fn vanishing(who: impl Into<Figure>, from: Pose, p: f32, clock: f32) -> Pose {
    let who: Figure = who.into();
    let k = ((p - SQUEEZED) / (1.0 - SQUEEZED)).clamp(0.0, 1.0);
    let tight = smooth(p / BALLED);
    let mut pose = from.mix(balled(who, k * k), tight);
    pose.roll += 0.05 * tight * (clock * 62.0).sin();
    pose
}

/// Out of a blink for `t` seconds: sprung open out of the ball it went as
/// with a hop, stretched past its height for a moment, shaking with
/// laughter, and back to `to` as it is done being spent.
fn popped_out(who: impl Into<Figure>, to: Pose, t: f32) -> Pose {
    let who: Figure = who.into();
    let t = t.max(0.0);
    let spent = who.kind.blink().map_or(STAND_IN_BLINK, |b| b.recover);
    let mut jeer = let_go(who, Feat::Blink);
    let shaking = (t * 58.0).sin();
    jeer.bow += 0.05 * shaking;
    jeer.nod -= 0.08 * shaking;
    let mut pose = balled(who, 1.0).mix(jeer, smooth(t / SPRUNG_OPEN));
    let hop = (PI * (t / HOPPED).min(1.0)).sin();
    pose.lift += BLINK_HOP * hop;
    pose.squash += 0.14 * hop;
    pose.mix(to, smooth((t - LAUGHED) / (spent - LAUGHED).max(0.01)))
}

/// Working up to `feat`, `p` of the way (0 to 1): raised, held there
/// shaking with it, and let go so that it arrives at 1. (One that blinks is
/// gone at 1 instead: see [`vanishing`].)
fn performing(who: impl Into<Figure>, from: Pose, feat: Feat, p: f32, clock: f32) -> Pose {
    let who: Figure = who.into();
    let p = p.clamp(0.0, 1.0);
    if feat == Feat::Blink {
        return vanishing(who, from, p, clock);
    }
    if feat == Feat::Keen {
        return mourner::keening(from, p, clock);
    }
    if feat == Feat::Dive {
        return grub::diving(from, p, clock);
    }
    let up = smooth(p / FEAT_UP);
    let mut pose = if feat == Feat::Lob {
        // Down for the fire first, and then back with it.
        let mut fetched = from.mix(scooping(who), smooth(p / SCOOPED));
        if who.kind == EnemyKind::SlagGolem {
            // In between the bars, and dragged out through them.
            let (into, out) = (
                smooth(p / RAKED_IN),
                smooth((p - RAKED_IN) / (SCOOPED - RAKED_IN)),
            );
            fetched = from.mix(slag_golem::stoking(out), into);
        }
        fetched.mix(
            worked_up(who, feat),
            smooth((p - SCOOPED) / (LOB_BACK - SCOOPED)),
        )
    } else {
        from.mix(worked_up(who, feat), up)
    };
    pose.roll += 0.015 * up * (clock * 31.0).sin();
    if let (Feat::Hook, Some(hook)) = (feat, who.kind.hook()) {
        // The fist leads the hook round, a quarter turn ahead of it.
        let (s, c) = hook::angle(p * hook.windup, hook.windup).sin_cos();
        pose.arms[part::LEFT].swing += 0.1 * up * s;
        pose.arms[part::LEFT].out += 0.12 * up * c;
        pose.twist += 0.05 * up * c;
    }
    let down = ((p - FEAT_DOWN) / (1.0 - FEAT_DOWN)).clamp(0.0, 1.0);
    pose.mix(let_go(who, feat), down * down)
}

/// Spent, `t` seconds after `feat` came off: held a moment where it ended,
/// then back to `to`.
fn spent(who: impl Into<Figure>, to: Pose, feat: Feat, t: f32) -> Pose {
    let_go(who, feat).mix(to, smooth((t.max(0.0) - FOLLOW_THROUGH) / SETTLE))
}

/// Seconds a thrown hook's thrower takes to settle behind his arm.
const BRACE_FOR_IT: f32 = 0.2;
/// How fast one hauls on a chain, hand over hand, in radians a second.
const HAUL_PACE: f32 = 11.0;
/// Seconds one who has missed takes to bend to his chain, and to straighten
/// again with it in his hand.
const BEND_TO_IT: f32 = 0.3;

/// With its hook out for `t` seconds: stood braced behind the arm it threw
/// with while the hook flies, and once it has `caught`, leant right back on
/// planted feet, hauling hand over hand. `clock` is this enemy's own.
fn hauling(who: impl Into<Figure>, caught: bool, t: f32, clock: f32) -> Pose {
    let who: Figure = who.into();
    let base = stand(who);
    if !caught {
        let braced = Pose {
            advance: 0.06,
            bow: 0.1,
            twist: -0.42,
            nod: -0.05,
            look: 0.35,
            arms: [limb(-0.1, 0.55, 0.7), limb(1.42, 0.05, 0.06)],
            legs: [limb(-0.4, 0.16, 0.2), limb(0.45, 0.16, 0.4)],
            ..base
        };
        return let_go(who, Feat::Hook).mix(braced, smooth(t / BRACE_FOR_IT));
    }
    // 1 with the left hand out for a new hold, -1 with it back at his hip.
    let (reach, _) = (clock * HAUL_PACE).sin_cos();
    Pose {
        advance: -0.08,
        pitch: 0.24,
        bow: 0.02 + 0.09 * reach,
        twist: -0.28 * reach,
        nod: 0.1,
        look: 0.24 * reach,
        arms: [
            limb(0.75 - 0.4 * reach, -0.18, 0.9 + 0.35 * reach),
            limb(0.75 + 0.5 * reach, -0.05, 0.8 - 0.6 * reach),
        ],
        legs: [limb(0.25, 0.18, 0.45), limb(0.6, 0.18, 0.35)],
        ..base
    }
}

/// Dragging a hook that caught nothing back in, `t` seconds into the
/// `length` it takes: bent over the chain and pulling it in along the floor
/// arm over arm, head down and wide open, then back to `to`.
fn dragging(who: impl Into<Figure>, to: Pose, t: f32, length: f32, clock: f32) -> Pose {
    let who: Figure = who.into();
    let reach = (clock * 0.6 * HAUL_PACE).sin();
    let bent = Pose {
        advance: 0.04,
        bow: 0.5 + 0.08 * reach,
        twist: -0.22 * reach,
        nod: 0.22,
        look: 0.12 * reach,
        arms: [
            limb(0.55 - 0.3 * reach, 0.0, 0.7 + 0.3 * reach),
            limb(0.6 + 0.45 * reach, 0.05, 0.6 - 0.45 * reach),
        ],
        legs: [limb(-0.15, 0.18, 0.35), limb(0.5, 0.18, 0.7)],
        ..stand(who)
    };
    let down = let_go(who, Feat::Hook).mix(bent, smooth(t / BEND_TO_IT));
    down.mix(to, smooth((t - (length - BEND_TO_IT)) / BEND_TO_IT))
}

/// Standing about, breathing and looking round. `clock` is this enemy's own.
fn idle(who: impl Into<Figure>, clock: f32) -> Pose {
    let who: Figure = who.into();
    let kind = who.kind;
    let mut pose = stand(who);
    let breath = (clock * 1.3).sin();
    pose.bow += 0.02 * breath;
    for arm in &mut pose.arms {
        arm.swing += 0.03 * breath;
    }
    match kind {
        EnemyKind::Mimic => pose = mimic::idle(pose, clock),
        EnemyKind::Mourner => pose = mourner::idle(pose, clock),
        EnemyKind::Grub => pose = grub::idle(pose, clock),
        EnemyKind::SlagGolem => pose = slag_golem::idle(pose, clock),
        EnemyKind::CinderDrake => pose = cinder_drake::idle(pose, clock),
        EnemyKind::Wight => {
            // It does not breathe. Its head turns a little way, slowly, as
            // if it had forgotten what for, and the shield drags at it.
            pose = stand(who);
            pose.look = 0.3 * (clock * 0.32).sin();
            pose.nod += 0.05 * (clock * 0.23).sin();
            pose.roll = -0.012 + 0.012 * (clock * 0.5).sin();
            pose.arms[part::LEFT].swing += 0.03 * (clock * 0.5).cos();
        }
        EnemyKind::Spider => pose = lurking(clock),
        // Never still: shifting from foot to foot, its head darting about,
        // and now and then hugging itself over some joke of its own.
        EnemyKind::Imp => {
            let shift = (clock * 2.1).sin();
            pose.roll = 0.05 * shift;
            pose.twist = 0.08 * (clock * 1.05).sin();
            for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
                let up = (sign * shift).max(0.0);
                pose.legs[side].swing += 0.16 * up;
                pose.legs[side].bend += 0.3 * up;
                pose.arms[side].swing += 0.08 * (clock * 1.7 + sign).sin();
            }
            pose.look = 0.4 * (clock * 0.8).sin() + 0.18 * (clock * 2.7).sin();
            pose.nod += 0.08 * (clock * 1.9).sin();
            let glee = smooth(((clock * 0.55).sin() - 0.72) / 0.18);
            let hug = Pose {
                bow: 0.42 + 0.035 * (clock * 26.0).sin(),
                nod: 0.05,
                look: 0.0,
                arms: [limb(0.75, 0.3, 1.5), limb(0.65, 0.35, 1.6)],
                ..pose
            };
            pose = pose.mix(hug, glee);
        }
        // Shifting from foot to foot, looking slowly about, and now and
        // then down at the hook as he weighs it in his hand.
        EnemyKind::Gaoler => {
            pose.bow += 0.02 * breath;
            pose.roll = 0.03 * (clock * 0.55).sin();
            let weighs = smooth(((clock * 0.31).sin() - 0.55) / 0.3);
            pose.look = 0.3 * (clock * 0.37).sin() * (1.0 - weighs) + 0.3 * weighs;
            pose.nod += 0.28 * weighs;
            pose.arms[1].bend += (0.45 + 0.1 * (clock * 3.1).sin()) * weighs;
        }
        // A slow sweep of the skull from side to side.
        EnemyKind::Skeleton => pose.look = 0.4 * (clock * 0.45).sin(),
        // Nosing about, whiskers going; now and then it sits up on its
        // haunches to sniff the air.
        EnemyKind::Rat => {
            let up = smooth(((clock * 0.6).sin() - 0.75) / 0.2);
            let sat = Pose {
                bow: -0.5,
                nod: 0.15,
                arms: [limb(0.5, 0.05, 1.5); 2],
                legs: [limb(1.0, 0.35, 2.05); 2],
                ..pose
            };
            pose = pose.mix(sat, up);
            pose.look = (1.0 - 0.6 * up) * 0.35 * (clock * 0.8).sin();
            pose.nod += 0.1 * (clock * 1.1).sin() * (1.0 - up) + 0.03 * (clock * 19.0).sin();
        }
        // Too heavy to sit up: her flanks heave, her head swings low from
        // side to side, and she stops to snuff at the air.
        EnemyKind::Broodmother => {
            pose.bow += 0.012 * breath;
            pose.roll = 0.02 * (clock * 0.6).sin();
            pose.look = 0.4 * (clock * 0.45).sin();
            let snuff = smooth(((clock * 0.7).sin() - 0.6) / 0.25);
            pose.nod = 0.12 - (0.4 + 0.04 * (clock * 19.0).sin()) * snuff;
        }
        // Restless: head darting, weight shifting.
        EnemyKind::Ghoul => {
            pose.look = 0.35 * (clock * 0.9).sin() + 0.15 * (clock * 2.3).sin();
            pose.nod = 0.1 * (clock * 1.7).sin();
            pose.roll = 0.03 * (clock * 0.8).sin();
        }
        // Swaying on its feet, the gas shifting in it, head lolling.
        EnemyKind::Bloat => {
            pose.swell = 0.07 * (clock * 1.1).sin();
            pose.roll += 0.04 * (clock * 0.7).sin();
            pose.nod += 0.07 + 0.08 * (clock * 0.7).cos();
            pose.look = 0.22 * (clock * 0.4).sin();
            pose.arms[part::RIGHT].out += 0.05 * (clock * 0.7 - 0.9).sin();
        }
        // Heavy breathing, shifting from foot to foot.
        EnemyKind::Brute => {
            pose.bow += 0.02 * breath;
            pose.roll = 0.025 * (clock * 0.6).sin();
            pose.look = 0.2 * (clock * 0.3).sin();
        }
        // Slow as a bellows, rocking on its feet, the fists swinging and
        // the little head turning after sounds.
        EnemyKind::CaveTroll => {
            pose.bow += 0.03 * breath;
            pose.roll = 0.03 * (clock * 0.5).sin();
            pose.look = 0.35 * (clock * 0.37).sin();
            for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
                pose.arms[side].swing += 0.05 * (clock * 0.5 + sign).sin();
            }
        }
        // Hanging in the air, almost still.
        EnemyKind::Lord | EnemyKind::BoneAbbot => {
            pose.lift = 0.015 * (clock * 0.9).sin();
            pose.look = 0.15 * (clock * 0.25).sin();
        }
        // As still as it lay: it does not breathe, and only the helm turns.
        EnemyKind::TombGuardian => {
            pose = stand(who);
            pose.look = 0.25 * (clock * 0.35).sin();
        }
    }
    pose
}

/// Home again and mending, with `missing` of its health (0 to 1) still to
/// come back: sunk over itself with its head down and its breath coming
/// hard, and drawing itself up as it mends, to stand as it does at any other
/// time once it is whole. `clock` is this enemy's own.
fn mending(who: impl Into<Figure>, missing: f32, clock: f32) -> Pose {
    // Half dead or worse it is bowed as far as it goes, which is not as
    // far as one that has set itself behind a blow: any lower, and what the
    // bigger of them carry is through the floor. It is its head that hangs.
    let bowed = smooth(2.0 * missing);
    let breath = (clock * MEND_BREATH).sin();
    let k = bowed * (0.85 + 0.15 * breath);
    let mut pose = set_for(idle(who, clock), 0.6 * k);
    pose.nod += 0.45 * k;
    pose
}

/// How fast one that is mending breathes, in radians a second.
const MEND_BREATH: f32 = 6.0;

/// Winding up a blow, `p` of the way (0 to 1): draw back, then bring it
/// down so that it arrives at 1. Once its facing locks (at [`TRACKING`])
/// it sets itself: leans in over a planted front foot and dips its head at
/// the way the blow will go, so the player can see it has committed.
fn winding_up(who: impl Into<Figure>, from: Pose, p: f32) -> Pose {
    let who: Figure = who.into();
    let p = p.clamp(0.0, 1.0);
    let mut back = from.mix(drawn_back(who), smooth(p / DRAW_BACK));
    // The blow starts slow and arrives fast.
    let down = ((p - DRAW_BACK) / (1.0 - DRAW_BACK)).clamp(0.0, 1.0);
    if who.hold.shoots() {
        // A draw or a cast is held, and let go only as it ends.
        return back.mix(landed(who), down.powi(6));
    }
    // Setting itself; the landing pose takes over as the blow comes down.
    let set = smooth((p - TRACKING) / (DRAW_BACK - TRACKING)) * (1.0 - down);
    back = set_for(back, set);
    if who.hold == Hold::Spear {
        // A point already on its mark is kept on it as the body tips.
        let tipped = drawn_back(who);
        let lean =
            (tipped.pitch - set_for(tipped, set).pitch) + (set_for(tipped, set).bow - tipped.bow);
        back.arms = steady(who, back.arms, lean);
    }
    back.mix(landed(who), down * down)
}

/// `pose` with the body set `k` of the way (0 to 1) behind a blow whose
/// facing has locked: leaning in, head dipped at the target.
fn set_for(mut pose: Pose, k: f32) -> Pose {
    pose.advance += 0.07 * k;
    pose.pitch -= 0.12 * k;
    pose.bow += 0.12 * k;
    pose.nod += 0.2 * k;
    pose
}

/// Recovering, `t` seconds after the blow: carry through, then come back to
/// `to`. A crossbow is spanned again on the way.
fn recovering(who: impl Into<Figure>, to: Pose, t: f32) -> Pose {
    let who: Figure = who.into();
    let t = t.max(0.0);
    if who.hold == Hold::Crossbow {
        let mut dipped = landed(who).mix(carried_through(who), smooth(t / DIPPED));
        let haul = smooth((t - DIPPED) / (HAULED - DIPPED));
        dipped.arms[part::RIGHT] = dipped.arms[part::RIGHT].mix(HAUL, haul);
        return dipped.mix(to, smooth((t - HAULED) / (SPANNED - HAULED)));
    }
    let through = landed(who).mix(carried_through(who), smooth(t / FOLLOW_THROUGH));
    through.mix(to, smooth((t - FOLLOW_THROUGH) / SETTLE))
}

/// Staggered, `t` seconds into a stagger of `length`: thrown into the reel,
/// held there swaying, then finding its feet again as it ends, back at
/// `to`.
fn staggered(who: impl Into<Figure>, to: Pose, t: f32, length: f32) -> Pose {
    let t = t.clamp(0.0, length.max(0.0));
    let mut reel = reeling(who);
    // Teetering while it hangs off balance.
    let teeter = (t * 11.0).sin() * 0.06;
    reel.roll += teeter;
    reel.pitch += 0.5 * teeter.abs();
    let thrown = to.mix(reel, smooth(t / REEL_IN));
    let out = REEL_OUT.min(length * 0.4);
    let found = if out > 0.0 {
        smooth((t - (length - out)) / out)
    } else {
        1.0
    };
    thrown.mix(to, found)
}

/// Slain and swelling, `p` of the way (0 to 1) to bursting: the trunk
/// blowing up, a little at first and then fast, the arms forced out and up
/// by it and the head back, gaping, all of it shuddering harder and harder.
/// `clock` is this enemy's own.
fn swelling(from: Pose, p: f32, clock: f32) -> Pose {
    let p = p.clamp(0.0, 1.0);
    let full = Pose {
        advance: 0.0,
        pitch: 0.06,
        roll: 0.0,
        bow: -0.2,
        nod: -0.6,
        arms: [limb(0.4, 1.0, 0.2), limb(0.5, 1.5, 0.6)],
        legs: [limb(0.2, 0.3, 0.34); 2],
        swell: 1.0,
        ..from
    };
    let mut pose = from.mix(full, smooth(p * 1.4));
    pose.swell = 0.4 * smooth(p / 0.35) + 0.6 * p * p;
    let shudder = 0.05 * p;
    pose.roll += shudder * (clock * 47.0).sin();
    pose.twist += shudder * (clock * 39.0).sin();
    pose.look += 2.0 * shudder * (clock * 31.0).sin();
    pose
}

/// Dying, `p` of the way (0 to 1).
fn dying(kind: EnemyKind, from: Pose, p: f32) -> Pose {
    let p = p.clamp(0.0, 1.0);
    match kind {
        EnemyKind::Mimic => mimic::dying(from, p),
        EnemyKind::Mourner => mourner::dying(from, p),
        EnemyKind::Grub => grub::dying(from, p),
        EnemyKind::SlagGolem => slag_golem::dying(from, p),
        EnemyKind::CinderDrake => cinder_drake::dying(from, p),
        EnemyKind::Wight => {
            // Down on its knees, and over on its back with its arms wide,
            // the shield flat on the floor beside it.
            let knelt = Pose {
                bow: 0.35,
                nod: 0.6,
                arms: [limb(0.1, 0.3, 0.3), limb(0.2, 0.35, 0.4).rolled(-0.6)],
                legs: [limb(0.1, 0.1, 1.55), limb(0.35, 0.1, 1.75)],
                ..from
            };
            let fallen = Pose {
                lift: 0.07,
                pitch: 1.47,
                bow: -0.05,
                twist: 0.0,
                nod: -0.2,
                look: 0.5,
                arms: [
                    limb(0.05, 0.75, 0.05).rolled(-FRAC_PI_2),
                    limb(0.1, 0.55, 0.1).rolled(-1.4),
                ],
                legs: [limb(0.5, 0.2, 0.9), limb(0.15, 0.15, 0.25)],
                squash: 0.85,
                ..from
            };
            from.mix(knelt, smooth(p / 0.45))
                .mix(fallen, smooth((p - 0.35) / 0.55))
        }
        EnemyKind::Spider => curling(from, p),
        // Knocked over on its side and curled up there like a cinder, its
        // knees to its chin.
        EnemyKind::Imp => {
            let fallen = Pose {
                lift: 0.15,
                roll: 1.4,
                bow: 0.7,
                nod: 0.35,
                look: 0.0,
                twist: 0.0,
                arms: [limb(1.0, 0.2, 1.5), limb(0.8, 0.1, 1.7)],
                legs: [limb(1.75, 0.1, 2.3), limb(1.55, 0.1, 2.1)],
                squash: 0.9,
                ..from
            };
            from.mix(fallen, smooth(p * 1.5))
        }
        // His knees go, and then he pitches over them onto his face.
        EnemyKind::Gaoler => {
            let knelt = Pose {
                bow: 0.35,
                nod: 0.45,
                arms: [limb(0.1, 0.3, 0.2), limb(0.2, 0.3, 0.3)],
                legs: [limb(0.3, 0.16, 1.85); 2],
                ..from
            };
            let fallen = Pose {
                lift: 0.17,
                pitch: -1.45,
                roll: 0.06,
                bow: -0.04,
                nod: -0.15,
                look: 0.5,
                arms: [limb(2.6, 0.35, 0.1), limb(2.5, 0.7, 0.15)],
                legs: [limb(-0.06, 0.2, 0.05), limb(0.02, 0.12, 0.2)],
                squash: 0.9,
                ..from
            };
            from.mix(knelt, smooth(p / 0.45))
                .mix(fallen, smooth((p - 0.35) / 0.6))
        }
        // Whatever held the bones together lets go.
        EnemyKind::Skeleton => Pose {
            crumble: p,
            pitch: 0.25 * smooth(p),
            ..from
        },
        // Burst: the belly caves in at once and what is left drops where it
        // stood.
        EnemyKind::Bloat => Pose {
            swell: -smooth(p / CAVE_IN),
            crumble: p,
            pitch: 0.2 * smooth(p),
            ..from
        },
        // Knocked over onto its side, legs curling up.
        EnemyKind::Rat => {
            let fallen = Pose {
                lift: 0.04,
                roll: 1.5,
                bow: 0.0,
                nod: -0.25,
                arms: [limb(0.3, 0.0, 0.9), limb(0.0, 0.2, 1.2)],
                legs: [limb(0.75, 0.1, 1.7), limb(0.45, 0.2, 1.4)],
                squash: 0.85,
                ..from
            };
            from.mix(fallen, smooth(p * 1.4))
        }
        // Over on her side all at once, and settling, legs out stiff.
        EnemyKind::Broodmother => {
            let fallen = Pose {
                lift: 0.15,
                pitch: -0.17,
                roll: 1.5,
                nod: 0.2,
                arms: [limb(0.35, 0.1, 0.5), limb(0.1, 0.25, 0.7)],
                legs: [limb(0.55, 0.15, 1.2), limb(0.3, 0.3, 0.9)],
                squash: 0.85,
                ..from
            };
            from.mix(fallen, smooth(p * 1.3))
        }
        // Its legs fold under it and it comes down on its face where it
        // stood, a heap of stones again.
        EnemyKind::CaveTroll => {
            let fallen = Pose {
                lift: 0.05,
                bow: 1.05,
                roll: 0.1,
                twist: -0.15,
                nod: 0.2,
                look: 0.4,
                arms: [limb(2.35, 0.6, 0.2), limb(2.2, 0.8, 0.4)],
                legs: [limb(1.3, 0.55, 2.55), limb(1.2, 0.5, 2.5)],
                squash: 0.85,
                ..from
            };
            from.mix(fallen, smooth(p * p * 1.2))
        }
        // Knees give, arms fly out, and it goes over backwards.
        _ => {
            let fallen = Pose {
                pitch: 1.45,
                bow: -0.2,
                nod: -0.5,
                arms: [limb(0.1, 0.9, 0.3); 2],
                legs: [limb(0.5, 0.2, 1.0); 2],
                squash: 0.5,
                ..from
            };
            let mut pose = from.mix(fallen, smooth(p));
            pose.squash = 1.0 - 0.5 * p * p;
            pose
        }
    }
}

/// Knocked by a hit, `h` from 1 (just struck) down to 0: rocked back, head
/// snapped away, arms thrown wide.
fn flinch(mut pose: Pose, h: f32) -> Pose {
    let h = h.clamp(0.0, 1.0);
    let h = h * h;
    pose.pitch += 0.16 * h;
    pose.bow -= 0.18 * h;
    pose.nod -= 0.45 * h;
    pose.advance -= 0.05 * h;
    for arm in &mut pose.arms {
        arm.out += 0.35 * h;
    }
    pose
}

/// The pose of `enemy` at `time`. `seed` sets it apart from its fellows, so
/// a pack does not move in step.
pub fn pose_of(enemy: &Enemy, time: f32, seed: usize) -> Pose {
    let kind = enemy.kind;
    let who = Figure::of(enemy);
    let offset = seed as f32 * 2.4;
    let clock = time + offset;
    let moving = enemy.pos.distance_squared(enemy.prev_pos) > 1e-10;
    let pose = match enemy.mind {
        // One raised to the player's side is idle at their heel: it goes
        // after them on its hands, and not gliding as a chest.
        Mind::Idle if moving && kind == EnemyKind::Mimic => {
            walk(who, time * cadence(kind, enemy.pace()) + offset)
        }
        Mind::Idle => idle(who, clock),
        // Round the player, facing them: going the way it goes, and not the
        // way it faces.
        Mind::Chasing if moving && enemy.circling().is_some() && kind == EnemyKind::Spider => {
            scuttle(heading(enemy), time * cadence(kind, enemy.pace()) + offset)
        }
        Mind::Chasing if moving && kind == EnemyKind::Imp && going_back(enemy) => {
            backing(who, time * cadence(kind, enemy.pace()) + offset)
        }
        Mind::Chasing if moving && enemy.running => {
            run(who, time * run_cadence(kind, enemy.pace()) + offset)
        }
        Mind::Chasing if moving => walk(who, time * cadence(kind, enemy.pace()) + offset),
        Mind::Chasing => waiting(who, clock),
        // Hurrying home: its run, as many times quicker as it goes.
        Mind::Returning { .. } if moving => {
            let flat_out = enemy.stats.run.max(enemy.stats.speed);
            let turns = run_cadence(kind, flat_out) * LAIR_HASTE;
            run(who, time * turns + offset)
        }
        Mind::Returning { .. } => {
            let missing = 1.0 - enemy.health / enemy.stats.max_health.max(1.0);
            mending(who, missing, clock)
        }
        Mind::WindingUp { .. } => {
            let p = enemy.windup_progress().unwrap_or(0.0);
            // Straight on from the blow before it, or from its guard.
            let from = match enemy.follows() {
                Some(before) => landed(Figure {
                    manner: Some(before),
                    ..who
                }),
                None => rest(who),
            };
            let pose = winding_up(who, from, p);
            match kind.guard() {
                Some(_) => opening(from, pose, p),
                None => pose,
            }
        }
        Mind::Bracing { t } => {
            let p = enemy
                .brace_progress()
                .unwrap_or_else(|| (t / STAND_IN_BRACE).clamp(0.0, 1.0));
            bracing(who, stand(who), p, clock)
        }
        Mind::Charging { gone } => charging(who, gone),
        // Coming up out of the floor, having been called.
        Mind::Recovering { .. } if enemy.rising > 0.0 => {
            let ready = stand(who);
            let under = models::joints(model_of(kind)).map_or(1.0, |j| j.neck.y) * 1.4;
            Pose {
                lift: ready.lift - under * smooth(enemy.rising / RISE_TIME),
                ..ready
            }
        }
        Mind::Recovering { t } => match enemy.after {
            Some(Feat::Hook) => {
                let length = kind.hook().map_or(0.0, |h| h.recover);
                let since = enemy.since_feat().map_or(t, |(_, since)| since);
                dragging(who, stand(who), since, length, clock)
            }
            Some(Feat::Blink) => {
                let since = enemy.since_feat().map_or(t, |(_, since)| since);
                popped_out(who, stand(who), since)
            }
            Some(Feat::Erupt) => {
                let length = kind.feat_recover(Feat::Erupt).unwrap_or(0.0);
                let since = enemy.since_feat().map_or(t, |(_, since)| since);
                grub::sprawled(stand(who), since, length, clock)
            }
            Some(feat) => spent(who, stand(who), feat, t),
            None if kind == EnemyKind::Spider => springing(t),
            None => {
                let since = enemy.since_blow().map_or(t, |(_, since)| since);
                recovering(who, rest(who), since)
            }
        },
        Mind::Performing { feat, .. } => {
            let p = enemy.feat_progress().map_or(0.0, |(_, p)| p);
            performing(who, stand(who), feat, p, clock)
        }
        Mind::Staggered { t, length } => staggered(who, rest(who), t, length),
        Mind::Hauling { t } => hauling(who, enemy.chain.is_some_and(|c| c.caught), t, clock),
        // Its fire pouring out of it, `p` of the way through the breath.
        Mind::Breathing { t } => {
            let p = kind.breath().map_or(1.0, |b| (t / b.lasts).clamp(0.0, 1.0));
            cinder_drake::breathing(p, clock)
        }
        // Under the floor, where nothing sees it.
        Mind::Tunnelling { .. } => stand(who),
        Mind::Swelling { .. } => swelling(stand(who), enemy.swell_progress().unwrap_or(0.0), clock),
        Mind::Dying { t } => dying(kind, rest(who), t / DEATH_TIME),
    };
    if enemy.blocked > 0.0 && enemy.is_alive() {
        // What the shield took was not taken by what is behind it.
        jolted(pose, enemy.blocked / BLOCKED_TIME)
    } else if enemy.hurt > 0.0 && enemy.is_alive() {
        flinch(pose, enemy.hurt / HURT_TIME)
    } else {
        pose
    }
}

/// The poses [`named`] knows.
pub const POSE_NAMES: [&str; 61] = [
    "stand",
    "idle",
    "walk",
    "stride",
    "run",
    "windup",
    "strike",
    "through",
    "windup-2",
    "strike-2",
    "through-2",
    "gather",
    "brace",
    "charge",
    "hurt",
    "stagger",
    "swell",
    "dying",
    "dead",
    "slam-up",
    "slam",
    "spell-up",
    "spell",
    "summons-up",
    "summons",
    "mend",
    "guard",
    "sidle",
    "spring",
    "back",
    "scoop",
    "lob-up",
    "lob",
    "blink-up",
    "blink",
    "hook-up",
    "hook",
    "haul",
    "drag",
    "keen-up",
    "keen",
    "dive-up",
    "dive",
    "erupt",
    "breath-up",
    "breath",
    "jab-up",
    "jab",
    "jab-through",
    "lunge-up",
    "lunge",
    "lunge-through",
    "sweep-up",
    "sweep",
    "sweep-through",
    "crush-up",
    "crush",
    "crush-through",
    "double-up",
    "double",
    "double-through",
];

/// One of a kind's poses by name (see [`POSE_NAMES`]), for looking at it
/// in the model preview. `windup-2`, `strike-2` and `through-2` are a blow
/// made the other way, by a weapon that has one (see [`Way`]); `idle` is a
/// mimic passing for a chest; `walk` and `stride` are the two halves of a step;
/// `gather` and `brace` the two parts of gathering itself to charge;
/// `swell` the moment before a slain bloat bursts; `slam`, `spell` and
/// `summons` a boss's feats as they come off, and with `-up` the moment
/// before; `mend` a boss home again and at its lowest, before it has mended
/// (see [`Mind::Returning`]); `guard` how it holds itself once it is after
/// the player; `sidle` a spider circling to its right and `spring` its
/// spring back from a bite, for which any other kind walks and follows
/// through; `back` is going backwards, and `scoop`, `lob-up` and `lob` an
/// imp's throw from first to last; `blink-up` and `blink` an imp gathered
/// in to blink and flung open where it comes out; `hook-up` and `hook` the
/// gaoler's hook whirled and let go; `haul` and `drag` it being hauled in with the
/// player on it, and with nothing.
pub fn named(who: impl Into<Figure>, name: &str) -> Option<Pose> {
    let who: Figure = who.into();
    let kind = who.kind;
    let ready = stand(who);
    let other = Figure {
        way: Way::Second,
        ..who
    };
    for (manner, poses) in blows::NAMES {
        let who = Figure {
            manner: Some(manner),
            ..who
        };
        if let Some(n) = poses.iter().position(|&pose| pose == name) {
            return Some([drawn_back(who), landed(who), carried_through(who)][n]);
        }
    }
    Some(match name {
        "stand" => ready,
        "idle" => idle(who, 0.0),
        "walk" => walk(who, TAU / 4.0),
        "stride" => walk(who, 0.0),
        "run" => run(who, TAU / 4.0),
        "gather" => gathered(who),
        "brace" => braced(who),
        "charge" => charging(who, CHARGE_SHOWN),
        "windup" => drawn_back(who),
        "strike" => landed(who),
        "through" => carried_through(who),
        "windup-2" => drawn_back(other),
        "strike-2" => landed(other),
        "through-2" => carried_through(other),
        "hurt" => flinch(ready, 1.0),
        "stagger" => reeling(who),
        "swell" => swelling(ready, 1.0, 0.0),
        "dying" => dying(kind, ready, 0.5),
        "dead" => dying(kind, ready, 1.0),
        "slam-up" => worked_up(who, Feat::Slam),
        "slam" => let_go(who, Feat::Slam),
        "spell-up" => worked_up(who, Feat::Spell),
        "spell" => let_go(who, Feat::Spell),
        "summons-up" => worked_up(who, Feat::Summons),
        "summons" => let_go(who, Feat::Summons),
        // At the bottom of a breath, as low as it ever is.
        "mend" => mending(who, 1.0, FRAC_PI_2 / MEND_BREATH),
        "guard" => rest(who),
        "sidle" if kind == EnemyKind::Spider => scuttle([1.0, 0.0], TAU / 4.0),
        "sidle" => walk(who, TAU / 4.0),
        "spring" if kind == EnemyKind::Spider => sprung(),
        "spring" => carried_through(who),
        "back" => backing(who, TAU / 4.0),
        "scoop" => scooping(who),
        "lob-up" => worked_up(who, Feat::Lob),
        "lob" => let_go(who, Feat::Lob),
        "blink-up" => worked_up(who, Feat::Blink),
        "blink" => let_go(who, Feat::Blink),
        "hook-up" => worked_up(who, Feat::Hook),
        "hook" => let_go(who, Feat::Hook),
        "haul" => hauling(who, true, 0.0, 0.0),
        "drag" => dragging(who, ready, 0.5, 1.5, 0.0),
        "keen-up" => worked_up(who, Feat::Keen),
        "keen" => let_go(who, Feat::Keen),
        "dive-up" => worked_up(who, Feat::Dive),
        "dive" => let_go(who, Feat::Dive),
        "erupt" => let_go(who, Feat::Erupt),
        "breath-up" => worked_up(who, Feat::Breath),
        "breath" => let_go(who, Feat::Breath),
        _ => return None,
    })
}

/// The enemy kind that wears `model`, if any does.
pub fn kind_of(model: Model) -> Option<EnemyKind> {
    EnemyKind::ALL
        .into_iter()
        .find(|&kind| model_of(kind) == model)
}

// ---------------------------------------------------------------------------
// The spider, which goes on eight legs: its poses say where its feet are,
// and its legs are bent to reach them.

/// A foot of each of its legs: the front pair, the two between and the hind
/// pair, each right and then left, where the joint above the point is.
type Feet = [[Vec3; 2]; 4];

/// The hips, knees and feet of its legs as modelled, in the order of
/// [`Feet`].
fn spider_legs() -> [[[Vec3; 3]; 2]; 4] {
    let joints = models::SPIDER_RIG.joints;
    let [second, third] = *joints.middle().expect("a spider has eight legs");
    let hind = joints.legs.expect("a spider has hind legs");
    [joints.arms, second, third, hind]
}

/// Its feet where they stand at rest, each pair moved `by` so far out to
/// its own side, up and ahead.
fn stood(by: [[f32; 3]; 4]) -> Feet {
    let mut feet = spider_legs().map(|pair| pair.map(|leg| leg[2]));
    for (pair, [out, up, ahead]) in feet.iter_mut().zip(by) {
        pair[part::RIGHT] += Vec3::new(out, up, -ahead);
        pair[part::LEFT] += Vec3::new(-out, up, -ahead);
    }
    feet
}

/// `leg` on `side` bent so that its foot is at `to`, its knee up: as near
/// as it can come to it, if it is out of reach.
fn reach([hip, knee, ankle]: [Vec3; 3], side: usize, to: Vec3) -> Limb {
    let sign = if side == part::RIGHT { 1.0 } else { -1.0 };
    let (a, b) = (hip.distance(knee), knee.distance(ankle));
    let off = to - hip;
    let flat = off.x.hypot(off.z);
    let far = off.length().clamp((a - b).abs() + 0.01, a + b - 1e-3);
    // Angles from straight down: the line from the hip to the foot, with
    // the thigh over it and the shin under it.
    let line = flat.atan2(-off.y);
    let corner = |near: f32, other: f32| {
        let cos = (near * near + far * far - other * other) / (2.0 * near * far);
        cos.clamp(-1.0, 1.0).acos()
    };
    let (swing, shin) = (line + corner(a, b), line - corner(b, a));
    Limb {
        turn: (sign * off.x).atan2(-off.z),
        ..limb(swing, 0.0, shin - swing)
    }
}

/// `pose` with its lift set so that the trunk of a spider, or anything else
/// whose `hind` legs are splayed as a spider's are, rides `height` over where
/// it stands at rest, whatever those legs are doing.
fn riding(mut pose: Pose, hind: [[Vec3; 3]; 2], height: f32) -> Pose {
    let foot = |side: usize| {
        let (leg, limb) = (hind[side], pose.legs[side]);
        chain(leg, side, limb, limb.swing - limb.bend, splayed(leg))
            .2
            .y
    };
    let sole = hind[part::RIGHT][2].y;
    pose.lift = height - (sole - foot(part::RIGHT).min(foot(part::LEFT)));
    pose
}

/// A spider with its trunk and head as they are in `body`, riding `height`
/// over where it stands at rest, and every foot at its place in `feet`.
fn footed(body: Pose, height: f32, feet: Feet) -> Pose {
    let mut pose = Pose { lift: 0.0, ..body };
    let root = tipped(&pose, height);
    // The hind legs go with the hips and the rest with what bends over them.
    let hips = root.inverse();
    let trunk = (root * bent(&models::SPIDER_RIG.joints, &pose)).inverse();
    let legs = spider_legs();
    let sides = [part::RIGHT, part::LEFT];
    let bend = |n: usize, from: Mat4| {
        sides.map(|side| reach(legs[n][side], side, from.transform_point3(feet[n][side])))
    };
    pose.arms = bend(0, trunk);
    pose.middle = [bend(1, trunk), bend(2, trunk)];
    // Its hind knees bend as knees do, the other way to elbows.
    pose.legs = bend(3, hips).map(|leg| Limb {
        bend: -leg.bend,
        ..leg
    });
    riding(pose, legs[3], height)
}

/// The share of a spider's stillness that a leg's twitch takes.
const TWITCH: f32 = 0.34;
/// How high a spider's foot is picked up as it comes through, and how far
/// behind the pair ahead of it each pair steps, in radians of the cycle.
const PICKED_UP: f32 = 0.045;
const RIPPLE: f32 = 0.35;

/// A spider going over the floor towards `way` (so much of it to its right,
/// so much ahead), wherever it is facing, `phase` radians through the
/// cycle: four feet down and pushing while the other four come through,
/// each next to one of the other lot. A foot covers `reach` either way of
/// where it stands, and is still on the stone for as long as it is down.
fn crawl([right, ahead]: [f32; 2], phase: f32, reach: f32, height: f32) -> Pose {
    let mut feet = stood([[0.0; 3]; 4]);
    for (n, pair) in feet.iter_mut().enumerate() {
        for (side, foot) in pair.iter_mut().enumerate() {
            let other = if (n + side) % 2 == 0 { 0.0 } else { PI };
            let (s, c) = (phase + other - RIPPLE * n as f32).sin_cos();
            // Even going back, as the ground is; the same coming forward.
            let gone = reach * s.asin() / FRAC_PI_2;
            *foot += Vec3::new(right * gone, PICKED_UP * c.max(0.0), -ahead * gone);
        }
    }
    let (s, c) = phase.sin_cos();
    let body = Pose {
        // Leaning the way it goes, and rocking from one four to the other.
        bow: 0.05 * ahead,
        roll: 0.06 * right + 0.03 * s,
        twist: 0.05 * s,
        nod: -0.05 * ahead + 0.03 * (2.0 * phase).sin(),
        ..Pose::UPRIGHT
    };
    footed(body, height + 0.005 * (c * c - s * s), feet)
}

/// A spider sunk down where it stands: its trunk low between its knees.
/// Every so often one leg or another is lifted and tried on the floor.
fn lurking(clock: f32) -> Pose {
    let mut feet = stood([[0.01, 0.0, 0.0]; 4]);
    let beat = clock * 0.55;
    let t = beat - beat.floor();
    // All eight in turn, and none next to the last.
    let which = (3 * beat.floor() as i64).rem_euclid(8) as usize;
    // Two taps, and then still again.
    if t < TWITCH {
        let tap = (2.0 * TAU * t / TWITCH).sin().max(0.0);
        feet[which / 2][which % 2].y += 0.035 * tap;
    }
    let body = Pose {
        look: 0.14 * (clock * 0.5).sin(),
        nod: 0.06 + 0.03 * (clock * 1.1).sin(),
        ..Pose::UPRIGHT
    };
    footed(body, -0.022 + 0.004 * (clock * 1.3).sin(), feet)
}

/// Which way an enemy is going over the floor, whichever way it faces: how
/// much of it to its own right and how much ahead.
fn heading(enemy: &Enemy) -> [f32; 2] {
    let gone = (enemy.pos - enemy.prev_pos).normalize_or_zero();
    let (s, c) = enemy.yaw.sin_cos();
    [gone.x * c + gone.y * s, gone.x * s - gone.y * c]
}

/// How far either way of its place a spider's foot goes as it walks or
/// runs, by its `gait`: as far as [`steps`] takes it that it does, so that
/// a foot that is down stays where it is on the stone.
fn step_of(gait: &Gait) -> f32 {
    let [hip, knee, ankle] = spider_legs()[3][part::RIGHT];
    (hip.distance(knee) + knee.distance(ankle)) * gait.stride.sin()
}

/// A spider scuttling towards `way` (see [`crawl`]) at its walk.
fn scuttle(way: [f32; 2], phase: f32) -> Pose {
    crawl(way, phase, step_of(&gait(EnemyKind::Spider)), 0.0)
}

/// A spider springing away backwards, off the floor: its trunk thrown up
/// and back and all eight legs bunched up ahead of it.
fn sprung() -> Pose {
    let feet = stood([
        [-0.045, 0.1, -0.07],
        [-0.06, 0.09, 0.05],
        [-0.06, 0.07, 0.07],
        [-0.03, 0.03, 0.1],
    ]);
    let body = Pose {
        bow: -0.32,
        nod: 0.2,
        ..Pose::UPRIGHT
    };
    footed(body, 0.07, feet)
}

/// Seconds a spider's spring back takes to leave the floor, to be over and
/// to be taken up by its legs; and how long it is then spent, sunk between
/// its knees, before it gathers itself again.
const SPRUNG: f32 = 0.05;
const SPRING: f32 = 0.16;
const TAKEN_UP: f32 = 0.26;
const SPENT: f32 = 0.42;

/// A spider that has bitten, `t` seconds after: whether or not it landed it
/// springs back out of it at once (see [`crate::combat::Skirmish`]), comes
/// down low with its legs wide, heaving, and is on its feet again after.
fn springing(t: f32) -> Pose {
    let t = t.max(0.0);
    let away = bitten().mix(sprung(), smooth(t / SPRUNG));
    let mut feet = stood([
        [0.04, 0.0, 0.03],
        [0.05, 0.0, 0.0],
        [0.05, 0.0, 0.0],
        [0.03, 0.0, 0.03],
    ]);
    for pair in &mut feet {
        // Dug in after a slide back.
        for foot in pair {
            foot.z -= 0.03;
        }
    }
    let body = Pose {
        nod: 0.05,
        ..Pose::UPRIGHT
    };
    let heave = 0.008 * (t * 26.0).sin();
    let down = away.mix(
        footed(body, -0.04 + heave, feet),
        smooth((t - SPRING) / (TAKEN_UP - SPRING)),
    );
    down.mix(stand(EnemyKind::Spider), smooth((t - SPENT) / 0.25))
}

/// How high the trunk of a dead spider lies: on its back, sunk in.
const ON_ITS_BACK: f32 = 0.14;

/// A spider dead: over on its back and flattened, its legs folded in
/// together over its belly.
fn curled() -> Pose {
    // Out to the knee, and in from there to the middle.
    let fold = |turn: f32, more: f32| Limb {
        turn,
        ..limb(1.25 + more, 0.0, -1.75 - more)
    };
    let hind = |turn: f32, more: f32| Limb {
        turn,
        ..limb(1.3 + more, 0.0, 1.75 + more)
    };
    Pose {
        roll: 2.85,
        nod: 0.4,
        arms: [fold(0.7, 0.0), fold(0.6, 0.12)],
        middle: [
            [fold(1.25, 0.1), fold(1.15, 0.0)],
            [fold(1.8, 0.0), fold(1.95, 0.15)],
        ],
        legs: [hind(2.45, 0.1), hind(2.35, 0.0)],
        squash: 0.66,
        ..Pose::UPRIGHT
    }
}

/// A spider reared up to bite: its trunk tipped back on its hind legs, the
/// front pair flung up and wide with their red undersides to the player and
/// the pair behind them coming up after, its fangs spread over it all.
fn reared() -> Pose {
    let feet = stood([
        [0.055, 0.47, 0.03],
        [0.04, 0.2, 0.12],
        [0.02, 0.0, 0.03],
        [0.03, 0.0, 0.0],
    ]);
    let body = Pose {
        advance: -0.03,
        bow: -0.5,
        nod: 0.3,
        ..Pose::UPRIGHT
    };
    footed(body, 0.035, feet)
}

/// The bite: pitched forward off its hind legs onto the player, fangs first
/// and the front legs come down either side to hold on.
fn bitten() -> Pose {
    let feet = stood([
        [-0.04, 0.05, 0.22],
        [-0.02, 0.0, 0.16],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -0.02],
    ]);
    let body = Pose {
        advance: 0.15,
        bow: 0.06,
        nod: -0.25,
        ..Pose::UPRIGHT
    };
    footed(body, 0.0, feet)
}

/// The fangs dragged down through what they are in, the front legs hugging
/// it in under them.
fn worrying() -> Pose {
    let feet = stood([
        [-0.07, 0.02, 0.15],
        [-0.03, 0.0, 0.14],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -0.02],
    ]);
    let body = Pose {
        advance: 0.16,
        bow: 0.05,
        nod: 0.12,
        look: -0.18,
        ..Pose::UPRIGHT
    };
    footed(body, -0.012, feet)
}

/// Knocked half over onto its abdomen, its legs thrown out every way.
fn sprawled() -> Pose {
    let mut feet = stood([
        [0.17, 0.27, -0.09],
        [0.07, 0.15, -0.09],
        [0.05, 0.0, -0.08],
        [0.07, 0.0, -0.03],
    ]);
    // No two of them alike.
    feet[0][part::LEFT].y += 0.09;
    feet[1][part::RIGHT].y += 0.07;
    feet[2][part::LEFT] += Vec3::new(-0.02, 0.07, 0.03);
    let body = Pose {
        advance: -0.12,
        bow: -0.5,
        roll: 0.22,
        nod: 0.55,
        look: -0.3,
        ..Pose::UPRIGHT
    };
    footed(body, 0.03, feet)
}

/// Sunk down with its legs drawn in, `low` (0 to 1) of the way to the
/// floor, all of it pointed at the player.
fn crouched(low: f32) -> Pose {
    let feet = stood([
        [-0.01 * low, 0.0, -0.04 * low],
        [-0.03 * low, 0.0, 0.0],
        [-0.03 * low, 0.0, 0.0],
        [-0.02 * low, 0.0, 0.03 * low],
    ]);
    let body = Pose {
        nod: -0.2 * low,
        ..Pose::UPRIGHT
    };
    footed(body, -0.055 * low, feet)
}

/// Dying, `p` of the way (0 to 1), from `from`: its legs fold in together
/// under it, and it goes over onto its back with them in the air.
fn curling(from: Pose, p: f32) -> Pose {
    let over = smooth((p - 0.12) * 1.5);
    let fold = smooth(p * 2.2);
    let dead = curled();
    let body = from.mix(dead, over);
    let legs = from.mix(dead, fold);
    let pose = Pose {
        arms: legs.arms,
        middle: legs.middle,
        legs: legs.legs,
        ..body
    };
    // Thrown up off the floor as they fold, high enough to clear it.
    let spasm = 0.14 * (PI * (p / 0.7).min(1.0)).sin();
    riding(pose, spider_legs()[3], ON_ITS_BACK * over + spasm)
}

// ---------------------------------------------------------------------------
// From a pose to a transform for each part.

/// A turn of `q` about the point `pivot`.
fn about(pivot: Vec3, q: Quat) -> Mat4 {
    Mat4::from_translation(pivot) * Mat4::from_quat(q) * Mat4::from_translation(-pivot)
}

/// The transforms of the two parts of an arm or a leg whose joints were
/// modelled at `[root, middle, end]`, with the upper part swung to `upper`
/// radians forward of straight down and the lower to `lower`, both held
/// `out` to the side. `splay` is the turn about the upright that the limb
/// was modelled with (none but a spider's has one, see [`splayed`]). Also
/// returns where the end (wrist or ankle) is now.
fn chain(
    [root, middle, end]: [Vec3; 3],
    side: usize,
    limb: Limb,
    lower: f32,
    splay: Quat,
) -> (Mat4, Mat4, Vec3) {
    let sign = if side == 0 { 1.0 } else { -1.0 };
    let spread = Quat::from_rotation_y(-sign * limb.turn) * Quat::from_rotation_z(sign * limb.out);
    // Each part is first turned from the way it was modelled to hanging
    // straight down, so the angles mean the same for every creature.
    let ahead = splay.inverse();
    let hang = |from: Vec3, to: Vec3| {
        let way = ahead * (to - from).normalize_or(Vec3::NEG_Y);
        Quat::from_rotation_arc(way, Vec3::NEG_Y) * ahead
    };
    let upper_turn = spread * Quat::from_rotation_x(limb.swing) * hang(root, middle);
    let lower_turn = spread
        * Quat::from_rotation_x(lower)
        * Quat::from_rotation_y(limb.roll)
        * hang(middle, end);
    let middle_now = root + upper_turn * (middle - root);
    let end_now = middle_now + lower_turn * (end - middle);
    let upper = about(root, upper_turn);
    let lower = Mat4::from_translation(middle_now)
        * Mat4::from_quat(lower_turn)
        * Mat4::from_translation(-middle);
    (upper, lower, end_now)
}

/// The turn about the upright from dead ahead to the way a splayed leg was
/// modelled.
fn splayed([root, _, end]: [Vec3; 3]) -> Quat {
    let out = end - root;
    Quat::from_rotation_y(-out.x.atan2(-out.z))
}

/// The torso of a creature with `joints` in `pose`, bent and turned over
/// its hips.
fn bent(joints: &Joints, pose: &Pose) -> Mat4 {
    about(
        joints.waist,
        Quat::from_rotation_y(pose.twist) * Quat::from_rotation_x(-pose.bow),
    )
}

/// The whole of a creature in `pose` tipped and moved from where it was
/// modelled, its hips riding `ride` higher than they were.
fn tipped(pose: &Pose, ride: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(0.0, pose.lift + ride, -pose.advance))
        * Mat4::from_rotation_x(pose.pitch)
        * Mat4::from_rotation_z(-pose.roll)
        * Mat4::from_scale(Vec3::new(1.0, pose.squash, 1.0))
}

/// Where a part comes to rest when a creature falls apart: a direction to
/// scatter in and an axis to tumble about, different for every part.
fn scatter(index: usize) -> (Vec3, Vec3) {
    let a = index as f32 * 2.4;
    let b = index as f32 * 1.7 + 0.5;
    (
        Vec3::new(a.sin(), 0.0, a.cos()),
        Vec3::new(b.cos(), 0.3, b.sin()).normalize(),
    )
}

/// A trunk blown up by `swell` (see [`Pose::swell`]): grown about the back
/// of the belly, sideways and forward far more than upward, so that the gut
/// bears down on whoever is in front of it and the head and the limbs it is
/// hung with stay on it.
fn swollen(joints: &Joints, swell: f32) -> Mat4 {
    if swell == 0.0 {
        return Mat4::IDENTITY;
    }
    let middle = joints.waist.lerp(joints.neck, 0.2).with_z(0.08);
    let (wide, high) = if swell > 0.0 { (0.3, 0.1) } else { (0.4, 0.2) };
    let scale = Vec3::new(1.0 + wide * swell, 1.0 + high * swell, 1.0 + wide * swell);
    Mat4::from_translation(middle) * Mat4::from_scale(scale) * Mat4::from_translation(-middle)
}

/// The transform of every part of a creature with `joints` in `pose`, in
/// its own model space (origin between the feet, facing -Z).
pub fn part_transforms(joints: &Joints, pose: &Pose) -> [Mat4; part::COUNT] {
    let mut out = [Mat4::IDENTITY; part::COUNT];
    // Where each part hinges, as modelled: what it tumbles about if the
    // creature falls apart.
    let mut hinge = [joints.waist; part::COUNT];
    hinge[part::HEAD] = joints.neck;
    // Only the legs of a thing with eight of them are splayed, and only a
    // wyvern's limbs bend in a plane of their own.
    let middle = joints.middle();
    let wyvern = joints.wyvern();
    let splay = |leg: [Vec3; 3]| match (middle, wyvern) {
        (Some(_), _) => splayed(leg),
        (_, Some(_)) => cinder_drake::plane(leg),
        _ => Quat::IDENTITY,
    };

    // Legs first: they decide how high the hips ride. Whichever foot is
    // lower stays on the floor.
    let mut ride = 0.0;
    if let Some(legs) = joints.legs {
        let sole = legs
            .iter()
            .map(|leg| leg[2].y)
            .fold(f32::INFINITY, f32::min);
        let mut lowest = f32::INFINITY;
        for (side, leg) in legs.into_iter().enumerate() {
            let limb = pose.legs[side];
            let (thigh, shin, ankle) = chain(leg, side, limb, limb.swing - limb.bend, splay(leg));
            out[part::thigh(side)] = thigh;
            out[part::shin(side)] = shin;
            hinge[part::thigh(side)] = leg[0];
            hinge[part::shin(side)] = leg[1];
            lowest = lowest.min(ankle.y);
        }
        ride = sole - lowest;
    }

    let root = tipped(pose, ride);
    let torso = bent(joints, pose);
    out[part::TORSO] = torso * swollen(joints, pose.swell);
    out[part::HEAD] = torso
        * about(
            joints.neck,
            Quat::from_rotation_y(pose.look) * Quat::from_rotation_x(-pose.nod),
        );
    for (side, arm) in joints.arms.into_iter().enumerate() {
        let limb = match wyvern {
            Some(_) => cinder_drake::over_the_floor(side, pose.arms[side], root * torso),
            None => pose.arms[side],
        };
        let (upper, lower, _) = chain(arm, side, limb, limb.swing + limb.bend, splay(arm));
        out[part::arm(side)] = torso * upper;
        out[part::forearm(side)] = torso * lower;
        hinge[part::arm(side)] = arm[0];
        hinge[part::forearm(side)] = arm[1];
    }
    for (pair, legs) in middle.into_iter().flatten().enumerate() {
        for (side, &leg) in legs.iter().enumerate() {
            let limb = pose.middle[pair][side];
            let (upper, lower, _) = chain(leg, side, limb, limb.swing + limb.bend, splay(leg));
            let at = part::middle(pair, side);
            out[at] = torso * upper;
            out[at + 1] = torso * lower;
            hinge[at] = leg[0];
            hinge[at + 1] = leg[1];
        }
    }

    for (i, h) in joints.hinges().iter().enumerate() {
        let [tip, turn] = pose.hinges[i];
        let on = h.on.map_or(Mat4::IDENTITY, |part| out[part]);
        let q = Quat::from_rotation_y(turn) * Quat::from_rotation_x(-tip);
        out[part::hinged(i)] = on * about(h.at, q);
        hinge[part::hinged(i)] = h.at;
    }

    for m in &mut out {
        *m = root * *m;
    }
    if let Some(wyvern) = wyvern {
        cinder_drake::uncoil(wyvern, joints, pose, root * torso, &mut out);
    }

    if pose.crumble > 0.0 {
        let c = pose.crumble.clamp(0.0, 1.0);
        for (index, m) in out.iter_mut().enumerate() {
            let at = m.transform_point3(hinge[index]);
            let (way, axis) = scatter(index);
            // Falling gathers speed; the scatter and the tumble ease out.
            let fall = (at.y - 0.04).max(0.0) * c * c;
            let eased = smooth(c);
            let shift = way * (0.16 * eased) - Vec3::Y * fall;
            let tumble = Quat::from_axis_angle(axis, 1.6 * eased);
            *m = Mat4::from_translation(shift) * about(at, tumble) * *m;
        }
    }
    out
}

/// How much smaller than in the player's hands a weapon is in a creature's:
/// they are built for a grip the size of the player's, and a skeleton
/// stands under a tile tall.
pub const HELD_SCALE: f32 = 0.82;

/// Where the weapon a creature carries sits: the [`part`] whose hand holds
/// it, and the weapon's transform in the creature's model space as that
/// part was modelled, so that the part's own transform carries it along
/// (weapons are modelled standing on their grip, business end up +Y, edge
/// or bit towards -Z; the bow's string towards +Z). `None` for a kind that
/// carries nothing but what it was modelled with.
pub fn held(kind: EnemyKind, weapon: WeaponKind) -> Option<(usize, Mat4)> {
    let who = Figure::armed(kind, Some(weapon));
    if who.hold == Hold::Empty {
        return None;
    }
    let joints = models::joints(model_of(kind))?;
    let side = who.hold.side();
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    // In the curl of the fingers, below the wrist of the hanging arm.
    let palm = joints.arms[side][2] + Vec3::new(-0.012 * sx, -0.062, -0.002);
    // The forearm was modelled hanging, and stands swung `rest` forward of
    // that. Each turn below sets the weapon as it should stand then:
    // tipped forward from upright (about X), leant to the creature's left
    // (about Z), and first turned in the grip (about its own haft) where
    // which way its edge or its bolt goes matters. The arms of a hold and
    // its turn here are fitted to each other: change one and the blow no
    // longer goes where it should.
    let turned = |forward: f32, left: f32, about: f32| {
        Quat::from_rotation_x(-who.hold.rest())
            * Quat::from_rotation_z(left)
            * Quat::from_rotation_x(-forward)
            * Quat::from_rotation_y(about)
    };
    let stood = |forward: f32, left: f32| turned(forward, left, 0.0);
    let turn = match who.hold {
        Hold::Empty => return None,
        // Point forward and a little down.
        Hold::Sword => stood(1.92, 0.0),
        // The head up ahead, the haft square enough to the forearm to hack
        // with.
        Hold::Axe => stood(0.99, -0.41),
        // Upright by the ear.
        Hold::Mace => stood(-0.21, -0.19),
        // Up across the chest to the left shoulder, the bits turned to lie
        // flat when it comes round.
        Hold::Greataxe => turned(0.46, 0.44, 0.69),
        // Upright, its face ahead.
        Hold::Warhammer => turned(-0.36, 0.13, -0.3),
        // The long end ahead and up.
        Hold::Quarterstaff => stood(1.0, -0.15),
        // The haft along the forearm, near enough.
        Hold::Spear => stood(0.93, 0.36),
        // Level along the hanging forearm, string up: upright, string to
        // the archer, once the arm is held out.
        Hold::Bow => Quat::from_rotation_x(-FRAC_PI_2),
        // Nose down ahead: level, once it is at the shoulder.
        Hold::Crossbow => turned(0.58, -0.66, 0.04),
        // Upright, a touch outwards.
        Hold::Staff => stood(0.0, -0.06),
        // Level ahead, and still in line with the arm held out straight.
        Hold::Wand => stood(1.35, -0.53),
        // Out of the bottom of the fist, square to the forearm.
        Hold::Dagger => stood(3.35, 0.0),
    };
    let grip = Mat4::from_translation(palm)
        * Mat4::from_quat(turn)
        * Mat4::from_scale(Vec3::splat(HELD_SCALE));
    Some((part::forearm(side), grip))
}

/// How strongly the Death Mark on `enemy` shows: 1 for most of its time,
/// fading to 0 over the last [`MARK_FADES`] seconds of it, and 0 for one
/// with none on it or one already falling.
pub fn mark_strength(enemy: &Enemy) -> f32 {
    if !enemy.is_marked() || !enemy.is_alive() {
        return 0.0;
    }
    (enemy.marked / MARK_FADES).clamp(0.0, 1.0)
}

/// The top of `enemy`'s head in the world, wherever its pose has put that:
/// `parts` are its own, from [`enemy_parts`]. As high over its neck as the
/// top of the model it is drawn with stands over it.
pub fn crown(enemy: &Enemy, parts: &[Mat4; part::COUNT]) -> Vec3 {
    let model = model_of(enemy.kind);
    let joints = models::joints(model).expect("every enemy kind is a posable model");
    let scale = if enemy.elite { ELITE_SCALE } else { 1.0 };
    let over = (models::bounds(model).1.y - joints.neck.y).max(0.0) * scale;
    parts[part::HEAD].transform_point3(joints.neck) + Vec3::Y * over
}

/// Where and how each part of `enemy` is drawn at `time`, `alpha` of the
/// way from its previous tick to its latest: a world transform for every
/// [`part`], and the tint they all share. `seed` is anything that differs
/// between enemies, so a pack does not move in step.
pub fn enemy_parts(
    enemy: &Enemy,
    alpha: f32,
    time: f32,
    seed: usize,
) -> ([Mat4; part::COUNT], Vec3) {
    let pos = enemy.prev_pos.lerp(enemy.pos, alpha.clamp(0.0, 1.0));
    let scale = if enemy.elite { ELITE_SCALE } else { 1.0 };
    let mut tint = if enemy.elite { ELITE_TINT } else { Vec3::ONE };
    if let Mind::Dying { t } = enemy.mind {
        // The dead go dark.
        tint *= 1.0 - 0.85 * (t / DEATH_TIME).clamp(0.0, 1.0);
    } else {
        // Under what else may be wrong with it, which must still be seen.
        tint = tint.lerp(tint * MARK_TINT, mark_strength(enemy));
        tint = tint.lerp(KEENED_TINT, 0.8 * enemy.quickened.clamp(0.0, 1.0));
        if let Some(p) = enemy.swell_progress() {
            // The skin stretched thin, what is under it glowing through in
            // quickening throbs.
            tint = tint.lerp(SWELL_TINT, p * throb(p));
        }
        // Each is there from the first of it, and fades as it runs out.
        tint = tint.lerp(CHILL_TINT, 0.7 * enemy.chilled.clamp(0.0, 1.0));
        if let Some(on) = enemy.ails.get(Lasting::Bleed) {
            tint = tint.lerp(BLEED_TINT, (0.55 + 0.3 * on.share) * on.left.min(1.0));
        }
        if let Some(on) = enemy.ails.get(Lasting::Poison) {
            // Seen from the first dose, and fading as it runs out.
            let fading = on.left.min(1.0);
            tint = tint.lerp(POISON_TINT, (0.35 + 0.45 * on.share) * fading);
        }
        if enemy.hurt > 0.0 {
            tint = tint.lerp(HURT_TINT, (enemy.hurt / HURT_TIME).clamp(0.0, 1.0));
        }
    }
    let joints = models::joints(model_of(enemy.kind)).expect("every enemy kind is a posable model");
    let world = standing(pos, enemy.yaw) * Mat4::from_scale(Vec3::splat(scale));
    let parts = part_transforms(&joints, &pose_of(enemy, time, seed));
    (parts.map(|m| world * m), tint)
}

/// How bright a bloat is, `p` of the way to bursting, against the most it
/// has come to by then: throbbing, and quicker and quicker.
fn throb(p: f32) -> f32 {
    0.75 + 0.25 * (40.0 * p * p).cos()
}

/// How much brighter than at rest what glows on one gathered to blink
/// does, against how it was made, and the share of its windup it takes to
/// come up to that.
const BLINK_GLOW: f32 = 1.3;
const BLINK_LIT: f32 = 0.4;
/// The same for one bringing its fists down on the floor, and the seconds it
/// takes to cool after.
const SLAM_GLOW: f32 = 0.8;
const SLAM_COOLS: f32 = 0.9;

/// How brightly what glows on `enemy` by its own light (see
/// [`models::Rig::glow_parts`]) does so at `time`, against how it was made:
/// breathing slowly, as embers do, blown up bright by the fire it gathers to
/// throw or the blow it works up to bring down on the floor, flaring at once as
/// it gathers itself to blink (the warning, for a
/// body balled up small in the dark) and still hot where it comes out,
/// blazing up for a moment where it is struck, and gone out with it when it
/// dies. A bloat's is dark until it is slain and swelling, and then comes up
/// in the throbs its skin does. `seed` as for [`enemy_parts`].
pub fn glow_of(enemy: &Enemy, time: f32, seed: usize) -> Vec3 {
    if enemy.kind == EnemyKind::Bloat {
        let lit = |p: f32| (0.35 * smooth(p / 0.25) + 0.75 * p) * throb(p);
        return Vec3::splat(enemy.swell_progress().map_or(0.0, lit));
    }
    let clock = time + seed as f32 * 2.4;
    let mut glow = 0.88 + 0.12 * (clock * 1.6).sin();
    match enemy.feat_progress() {
        Some((Feat::Lob, p)) => glow += 0.7 * smooth(p),
        Some((Feat::Slam, p)) => glow += SLAM_GLOW * smooth(p),
        // Lit by the time it may go early, from a shot.
        Some((Feat::Blink, p)) => glow += BLINK_GLOW * smooth(p / BLINK_LIT),
        _ => {}
    }
    if let (Some((Feat::Blink, t)), Some(blink)) = (enemy.since_feat(), enemy.kind.blink()) {
        glow += BLINK_GLOW * (1.0 - t / blink.recover).clamp(0.0, 1.0);
    }
    if let Some((Feat::Slam, t)) = enemy.since_feat() {
        glow += SLAM_GLOW * (1.0 - t / SLAM_COOLS).clamp(0.0, 1.0);
    }
    glow += 0.6 * (enemy.hurt / HURT_TIME).clamp(0.0, 1.0);
    if let Mind::Dying { t } = enemy.mind {
        glow *= (1.0 - 1.15 * t / DEATH_TIME).clamp(0.0, 1.0).powi(2);
    }
    Vec3::splat(glow)
}

/// The fire an imp or a slag golem is gathering to throw: where it is in the
/// cup of the hand that `parts` (from [`enemy_parts`]) puts it in, and how much
/// of it there is, from 0 to 1. None while it gathers none.
pub fn gathering_fire(enemy: &Enemy, parts: &[Mat4; part::COUNT]) -> Option<(Vec3, f32)> {
    let (Feat::Lob, p) = enemy.feat_progress()? else {
        return None;
    };
    let (side, palm) = match enemy.kind {
        EnemyKind::SlagGolem => (part::LEFT, models::RAKE_PALM),
        _ => (part::RIGHT, models::IMP_PALM),
    };
    let hand = parts[part::forearm(side)];
    let grown = smooth((p - 0.4 * SCOOPED) / (0.9 * LOB_BACK));
    (grown > 0.0).then(|| (hand.transform_point3(palm), grown))
}

/// The share of drawing its breath by which a drake's fire shows between its
/// teeth.
const LEAKS: f32 = 0.6;

/// Where the mouth of a cinder drake is that `parts` (from [`enemy_parts`])
/// are the parts of: where its fire comes out.
pub fn drake_mouth(parts: &[Mat4; part::COUNT]) -> Vec3 {
    parts[part::HEAD].transform_point3(models::DRAKE_MOUTH)
}

/// The fire that leaks out of a drake's mouth as it draws breath to let it
/// all go: where, and how much of it there is, from 0 to 1.
pub fn leaking_fire(enemy: &Enemy, parts: &[Mat4; part::COUNT]) -> Option<(Vec3, f32)> {
    let (Feat::Breath, p) = enemy.feat_progress()? else {
        return None;
    };
    let grown = smooth((p - LEAKS) / (1.0 - LEAKS));
    (grown > 0.0).then(|| (drake_mouth(parts), grown))
}

/// How far up it the heat in a drake has climbed as it draws breath, part by
/// part from its chest to its head, as a share of the windup: when each
/// begins to light.
const CLIMBS: [(usize, f32); 4] = [
    (part::TORSO, 0.0),
    (part::NECK, 0.22),
    (part::NECK + 1, 0.42),
    (part::HEAD, 0.6),
];
/// How much brighter each is than at rest once the heat has come to it.
const LIT_THROAT: f32 = 1.9;

/// How much brighter than the rest of it (see [`glow_of`]) `part` of `enemy`
/// glows: the same all over, but for a drake with its fire in its throat.
pub fn glow_in(enemy: &Enemy, part: usize) -> f32 {
    if enemy.breathing().is_some() {
        return LIT_THROAT;
    }
    let Some((Feat::Breath, p)) = enemy.feat_progress() else {
        return 1.0;
    };
    CLIMBS
        .iter()
        .find(|(at, _)| *at == part)
        .map_or(1.0, |(_, from)| {
            1.0 + (LIT_THROAT - 1.0) * smooth((p - from) / 0.3)
        })
}

#[cfg(test)]
mod tests {
    use engine::glam::Vec2;

    use super::*;

    const KINDS: [EnemyKind; EnemyKind::ALL.len()] = EnemyKind::ALL;

    fn joints_of(kind: EnemyKind) -> Joints {
        models::joints(model_of(kind)).unwrap()
    }

    fn enemy(kind: EnemyKind, mind: Mind) -> Enemy {
        let mut e = Enemy::new(kind, false, 1, Vec2::new(5.0, 5.0));
        e.mind = mind;
        e
    }

    /// Where what it strikes with is in `pose`, in model space: the right
    /// wrist, but for a drake, which stands on its own and bites.
    fn wrist(kind: EnemyKind, pose: &Pose) -> Vec3 {
        let j = joints_of(kind);
        if kind == EnemyKind::CinderDrake {
            return drake_mouth(&part_transforms(&j, pose));
        }
        part_transforms(&j, pose)[part::forearm(part::RIGHT)].transform_point3(j.arms[0][2])
    }

    /// Where the wrist on `side` is.
    pub(super) fn wrist_of(kind: EnemyKind, pose: &Pose, side: usize) -> Vec3 {
        let j = joints_of(kind);
        part_transforms(&j, pose)[part::forearm(side)].transform_point3(j.arms[side][2])
    }

    /// Where every joint of a creature is in `pose`, the neck first and then
    /// the waist.
    pub(super) fn joints_in(kind: EnemyKind, pose: &Pose) -> Vec<Vec3> {
        let j = joints_of(kind);
        let parts = part_transforms(&j, pose);
        assert!(parts.iter().all(|m| m.is_finite()), "{kind:?}");
        let mut points = vec![
            parts[part::HEAD].transform_point3(j.neck),
            parts[part::TORSO].transform_point3(j.waist),
        ];
        for (side, arm) in j.arms.into_iter().enumerate() {
            points.push(parts[part::forearm(side)].transform_point3(arm[2]));
            points.push(parts[part::arm(side)].transform_point3(arm[1]));
        }
        for (side, leg) in j.legs.into_iter().flatten().enumerate() {
            points.push(parts[part::shin(side)].transform_point3(leg[2]));
            points.push(parts[part::thigh(side)].transform_point3(leg[1]));
        }
        points
    }

    /// The whole of `who`'s blow as it is seen, from `from` to standing
    /// again.
    pub(super) fn moments(who: Figure, from: Pose) -> Vec<Pose> {
        let along = |i: i32| i as f32 / 30.0;
        let after = |i| recovering(who, stand(who), along(i) * (FOLLOW_THROUGH + SETTLE));
        let before = (0..=30).map(|i| winding_up(who, from, along(i)));
        before.chain((0..=30).map(after)).collect()
    }

    /// Where the two ankles are.
    fn ankles(kind: EnemyKind, pose: &Pose) -> Option<[Vec3; 2]> {
        let j = joints_of(kind);
        let parts = part_transforms(&j, pose);
        j.legs
            .map(|legs| [0, 1].map(|side| parts[part::shin(side)].transform_point3(legs[side][2])))
    }

    #[test]
    fn limbs_stay_joined_at_elbows_and_knees() {
        for kind in KINDS {
            let j = joints_of(kind);
            for pose in [
                stand(kind),
                walk(kind, 1.0),
                run(kind, 1.0),
                drawn_back(kind),
                landed(kind),
                carried_through(kind),
                reeling(kind),
                gathered(kind),
                braced(kind),
                bracing(kind, stand(kind), 0.8, 3.3),
                charging(kind, 0.3),
                charging(kind, CHARGE_SHOWN),
                charging(kind, 4.2),
            ] {
                let parts = part_transforms(&j, &pose);
                for (side, arm) in j.arms.into_iter().enumerate() {
                    let upper = parts[part::arm(side)].transform_point3(arm[1]);
                    let lower = parts[part::forearm(side)].transform_point3(arm[1]);
                    assert!(upper.distance(lower) < 1e-4, "{kind:?} elbow {side}");
                }
                for (side, leg) in j.legs.into_iter().flatten().enumerate() {
                    let upper = parts[part::thigh(side)].transform_point3(leg[1]);
                    let lower = parts[part::shin(side)].transform_point3(leg[1]);
                    assert!(upper.distance(lower) < 1e-4, "{kind:?} knee {side}");
                }
                assert!(parts.iter().all(|m| m.is_finite()));
            }
        }
    }

    #[test]
    fn a_hanging_limb_points_straight_down_and_swings_forward() {
        // The drake's wings are longer than its shoulders are high, and are
        // held up out of the floor.
        for kind in KINDS.into_iter().filter(|&k| k != EnemyKind::CinderDrake) {
            let j = joints_of(kind);
            let [shoulder, elbow, end] = j.arms[0];
            let reach = shoulder.distance(elbow) + elbow.distance(end);
            // Measured from the shoulder, wherever standing straight puts it.
            let arm_from_shoulder = |pose: &Pose| {
                let at = part_transforms(&j, pose)[part::arm(part::RIGHT)];
                wrist(kind, pose) - at.transform_point3(shoulder)
            };
            let hanging = arm_from_shoulder(&Pose::UPRIGHT);
            assert!(
                (hanging + Vec3::Y * reach).length() < 1e-3,
                "{kind:?}: {hanging}"
            );
            // A quarter turn of swing points it straight ahead (-Z).
            let mut pose = Pose::UPRIGHT;
            pose.arms[0].swing = TAU / 4.0;
            let ahead = arm_from_shoulder(&pose);
            assert!(
                (ahead + Vec3::Z * reach).length() < 1e-3,
                "{kind:?}: {ahead}"
            );
            // Out is away from the body on both sides.
            let mut pose = Pose::UPRIGHT;
            pose.arms = [limb(0.0, 0.5, 0.0); 2];
            let parts = part_transforms(&j, &pose);
            let right = parts[part::forearm(part::RIGHT)].transform_point3(j.arms[0][2]);
            let left = parts[part::forearm(part::LEFT)].transform_point3(j.arms[1][2]);
            assert!(right.x > j.arms[0][0].x + 0.05 && left.x < j.arms[1][0].x - 0.05);
        }
    }

    #[test]
    fn the_lower_foot_stays_on_the_floor() {
        // The drake goes on its claws, heel and toe of which its ankles are
        // well over: its own tests see to those.
        for kind in KINDS.into_iter().filter(|&k| k != EnemyKind::CinderDrake) {
            let Some(legs) = joints_of(kind).legs else {
                continue;
            };
            let sole = legs[0][2].y.min(legs[1][2].y);
            let mut poses = vec![
                stand(kind),
                drawn_back(kind),
                landed(kind),
                reeling(kind),
                gathered(kind),
                braced(kind),
            ];
            poses.extend((0..16).map(|i| walk(kind, i as f32 * TAU / 16.0)));
            // Every run but the mimic's, which bounds.
            if kind != EnemyKind::Mimic {
                poses.extend((0..16).map(|i| run(kind, i as f32 * TAU / 16.0)));
            }
            poses.extend((0..=20).map(|i| bracing(kind, stand(kind), i as f32 / 20.0, i as f32)));
            // Every charge but the ghoul's and the broodmother's, which leap,
            // and the mimic's, which is its run.
            if !matches!(
                kind,
                EnemyKind::Ghoul | EnemyKind::Broodmother | EnemyKind::Mimic
            ) {
                poses.extend((0..24).map(|i| charging(kind, i as f32 * 0.3)));
            }
            for pose in poses {
                let [right, left] = ankles(kind, &pose).unwrap();
                // Rocking from side to side tips the feet a little.
                assert!(
                    (right.y.min(left.y) - sole).abs() < 0.03,
                    "{kind:?}: ankles at {} and {}, sole {sole}",
                    right.y,
                    left.y
                );
            }
        }
    }

    #[test]
    fn walking_swings_the_legs_against_each_other_and_the_arms_against_the_legs() {
        for kind in [
            EnemyKind::Skeleton,
            EnemyKind::Ghoul,
            EnemyKind::Bloat,
            EnemyKind::Imp,
            EnemyKind::Brute,
            EnemyKind::Wight,
            EnemyKind::Gaoler,
        ] {
            let quarter = walk(kind, TAU / 4.0);
            let [right, left] = ankles(kind, &quarter).unwrap();
            assert!(right.z < left.z - 0.1, "{kind:?}: right foot not forward");
            let [right, left] = ankles(kind, &walk(kind, 3.0 * TAU / 4.0)).unwrap();
            assert!(left.z < right.z - 0.1, "{kind:?}: left foot not forward");
            // With the right foot forward, the right arm is back.
            assert!(quarter.arms[0].swing < quarter.arms[1].swing);
            // A foot coming through is lifted clear of the floor.
            let [right, left] = ankles(kind, &walk(kind, 0.0)).unwrap();
            assert!(right.y > left.y + 0.02, "{kind:?}: the swinging foot drags");
        }
        // Faster creatures step faster, and every cadence is sane.
        for kind in KINDS {
            let slow = cadence(kind, 1.0);
            assert!(
                slow.is_finite() && slow > 1.0 && slow < 20.0,
                "{kind:?}: {slow}"
            );
            assert!(cadence(kind, 2.0) >= slow);
        }
    }

    #[test]
    fn a_blow_is_drawn_back_high_then_lands_low_and_ahead() {
        for kind in KINDS {
            let j = joints_of(kind);
            let shoulder = j.arms[0][0];
            let ready = wrist(kind, &stand(kind));
            let back = wrist(kind, &drawn_back(kind));
            let hit = wrist(kind, &landed(kind));
            assert!(back.y > shoulder.y, "{kind:?}: hand not raised: {back}");
            // The drake's head goes back over its shoulders, there being no
            // room over it to go up into.
            if kind == EnemyKind::CinderDrake {
                assert!(back.z > ready.z + 0.3, "{back} from {ready}");
            } else {
                assert!(back.y > ready.y + 0.1);
            }
            assert!(hit.y < back.y - 0.15, "{kind:?}: blow does not come down");
            assert!(hit.z < back.z - 0.15, "{kind:?}: blow does not go forward");
            assert!(hit.z < ready.z, "{kind:?}: blow does not reach");

            // The windup runs from the ready stance to the landing, with the
            // hand at its highest part way through.
            let from = stand(kind);
            assert_eq!(winding_up(kind, from, 0.0), from);
            let end = winding_up(kind, from, 1.0);
            assert!((wrist(kind, &end) - hit).length() < 1e-4);
            // At the top of the draw it has set itself behind the blow.
            let peak = wrist(kind, &winding_up(kind, from, DRAW_BACK));
            let set = wrist(kind, &set_for(drawn_back(kind), 1.0));
            assert!((peak - set).length() < 1e-4);
            assert!(kind == EnemyKind::CinderDrake || set.y > ready.y + 0.1);
            // Recovery starts where the windup ended and comes back to rest.
            assert!((wrist(kind, &recovering(kind, from, 0.0)) - hit).length() < 1e-4);
            let rested = recovering(kind, from, FOLLOW_THROUGH + SETTLE);
            assert!((wrist(kind, &rested) - ready).length() < 1e-4);
        }
    }

    #[test]
    fn a_committed_blow_leans_in_the_way_it_will_go() {
        for kind in KINDS {
            let j = joints_of(kind);
            let head = |pose: &Pose| part_transforms(&j, pose)[part::HEAD].transform_point3(j.neck);
            let from = stand(kind);
            // Before its facing locks it is only drawing back; once locked
            // its head comes forward (-Z) over the blow.
            let tracking = winding_up(kind, from, TRACKING);
            let set = winding_up(kind, from, DRAW_BACK);
            assert_eq!(
                tracking,
                from.mix(drawn_back(kind), smooth(TRACKING / DRAW_BACK))
            );
            assert!(
                head(&set).z < head(&drawn_back(kind)).z - 0.05,
                "{kind:?}: {} vs {}",
                head(&set),
                head(&drawn_back(kind))
            );
        }
    }

    #[test]
    fn a_stagger_reels_back_arms_wide_head_down_and_holds() {
        for kind in KINDS {
            let j = joints_of(kind);
            let parts = |pose: &Pose| part_transforms(&j, pose);
            let head = |pose: &Pose| parts(pose)[part::HEAD].transform_point3(j.neck);
            let spread = |pose: &Pose| {
                let p = parts(pose);
                let right = p[part::forearm(part::RIGHT)].transform_point3(j.arms[0][2]);
                let left = p[part::forearm(part::LEFT)].transform_point3(j.arms[1][2]);
                right.x - left.x
            };
            let ready = stand(kind);
            let hurt = flinch(ready, 1.0);
            let reel = reeling(kind);
            assert_ne!(reel, ready, "{kind:?}");
            assert_ne!(reel, hurt, "{kind:?}");
            // Rocked back further than a flinch throws it (it faces -Z).
            assert!(head(&reel).z > head(&ready).z + 0.08, "{kind:?}");
            assert!(head(&reel).z > head(&hurt).z + 0.05, "{kind:?}");
            // Arms flung wider than standing or flinching.
            assert!(spread(&reel) > spread(&ready) + 0.15, "{kind:?}");
            assert!(spread(&reel) > spread(&hurt) + 0.1, "{kind:?}");
            // Its head hangs, where a flinch snaps it up; and a mimic's,
            // which is a lid, hangs open.
            let hangs = if kind == EnemyKind::Mimic {
                reel.nod < hurt.nod - 0.2
            } else {
                reel.nod > 0.4
            };
            assert!(hangs && hurt.nod < 0.0, "{kind:?}");

            // Held from just after it is thrown until just before the end,
            // starting and ending at the ready stance.
            for length in [0.4, 0.5, 0.8, 0.9] {
                assert_eq!(staggered(kind, ready, 0.0, length), ready);
                let end = staggered(kind, ready, length, length);
                assert!((head(&end) - head(&ready)).length() < 1e-4);
                let out = REEL_OUT.min(length * 0.4);
                let mut t = REEL_IN;
                while t <= length - out {
                    let pose = staggered(kind, ready, t, length);
                    assert!(
                        head(&pose).z > head(&ready).z + 0.06,
                        "{kind:?} not reeling {t} into {length}"
                    );
                    assert!(spread(&pose) > spread(&ready) + 0.1);
                    t += 0.02;
                }
            }

            // And that is what a staggered enemy shows.
            let e = enemy(
                kind,
                Mind::Staggered {
                    t: 0.2,
                    length: 0.5,
                },
            );
            assert_eq!(pose_of(&e, 1.0, 0), staggered(kind, rest(kind), 0.2, 0.5));
        }
    }

    #[test]
    fn a_feat_is_plain_to_see_coming_and_comes_back_to_rest() {
        for kind in KINDS {
            let ready = stand(kind);
            for feat in Feat::ALL {
                if kind.feat_windup(feat).is_none() {
                    continue;
                }
                let (up, off) = (worked_up(kind, feat), let_go(kind, feat));
                assert_ne!(up, ready, "{kind:?} {feat:?}");
                assert_ne!(up, drawn_back(kind), "{kind:?} {feat:?}: as a blow");
                assert_ne!(up, off, "{kind:?} {feat:?}");
                if feat == Feat::Blink {
                    // Gone and out again, and not through one into the
                    // other: it has a test of its own.
                    continue;
                }
                // From rest, to where it comes off, to rest again.
                assert_eq!(performing(kind, ready, feat, 0.0, 0.0), ready);
                let end = performing(kind, ready, feat, 1.0, 0.0);
                assert!((wrist(kind, &end) - wrist(kind, &off)).length() < 1e-3);
                assert_eq!(spent(kind, ready, feat, 0.0), off);
                let rested = spent(kind, ready, feat, FOLLOW_THROUGH + SETTLE);
                assert!((wrist(kind, &rested) - wrist(kind, &ready)).length() < 1e-3);
            }
        }
    }

    #[test]
    fn one_called_up_climbs_out_of_the_floor() {
        for kind in [EnemyKind::Skeleton, EnemyKind::Rat] {
            let j = joints_of(kind);
            let head = |rising: f32| {
                let mut e = enemy(kind, Mind::Recovering { t: 0.0 });
                e.rising = rising;
                enemy_parts(&e, 1.0, 0.0, 0).0[part::HEAD]
                    .transform_point3(j.neck)
                    .y
            };
            assert!(head(RISE_TIME) < 0.0, "{kind:?}: {}", head(RISE_TIME));
            assert!(head(RISE_TIME) < head(0.5 * RISE_TIME));
            assert!(head(0.01 * RISE_TIME) > 0.9 * j.neck.y, "{kind:?}");
        }
    }

    #[test]
    fn poses_have_names_for_the_preview() {
        for kind in KINDS {
            assert_eq!(kind_of(model_of(kind)), Some(kind));
            for name in POSE_NAMES {
                assert!(named(kind, name).is_some(), "{name}");
            }
            assert_eq!(named(kind, "stand"), Some(stand(kind)));
            assert_ne!(named(kind, "walk"), named(kind, "stride"));
            assert_eq!(named(kind, "moonwalk"), None);
        }
        assert_eq!(kind_of(Model::Chest), None);
    }

    #[test]
    fn enemies_stand_where_they_are_between_ticks() {
        let mut e = enemy(EnemyKind::Skeleton, Mind::Idle);
        e.pos = Vec2::new(2.0, 2.0);
        e.prev_pos = Vec2::new(1.0, 2.0);
        let (parts, tint) = enemy_parts(&e, 0.5, 0.0, 0);
        assert_eq!(tint, Vec3::ONE);
        let j = joints_of(EnemyKind::Skeleton);
        let waist = parts[part::TORSO].transform_point3(j.waist);
        assert!((waist.x - 1.5).abs() < 0.05 && (waist.z - 2.0).abs() < 0.05);
        // Upright: its head is above its hips, its feet on the floor.
        let head = parts[part::HEAD].transform_point3(j.neck);
        assert!(head.y > waist.y + 0.2);
        let legs = j.legs.unwrap();
        let ankle = parts[part::shin(part::LEFT)].transform_point3(legs[1][2]);
        assert!(ankle.y > 0.0 && ankle.y < 0.12, "{ankle}");
    }

    #[test]
    fn it_faces_the_way_it_is_turned() {
        // Facing east (yaw a quarter turn), a raised right hand in front of
        // it is to the east of its shoulders.
        let mut e = enemy(EnemyKind::Lord, Mind::Recovering { t: 0.0 });
        e.yaw = TAU / 4.0;
        let j = joints_of(EnemyKind::Lord);
        let (parts, _) = enemy_parts(&e, 1.0, 0.0, 0);
        let hand = parts[part::forearm(part::RIGHT)].transform_point3(j.arms[0][2]);
        assert!(hand.x > 5.2, "{hand}");
    }

    #[test]
    fn elites_are_bigger_and_tinted_and_hits_flash_and_flinch() {
        let plain = enemy(EnemyKind::Ghoul, Mind::Idle);
        let mut elite = plain.clone();
        elite.elite = true;
        let j = joints_of(EnemyKind::Ghoul);
        let height = |e: &Enemy| {
            enemy_parts(e, 1.0, 0.0, 0).0[part::HEAD]
                .transform_point3(j.neck)
                .y
        };
        assert!(height(&elite) > height(&plain) * 1.1);
        assert_eq!(enemy_parts(&elite, 1.0, 0.0, 0).1, ELITE_TINT);

        let mut hurt = plain.clone();
        hurt.hurt = HURT_TIME;
        let (parts, tint) = enemy_parts(&hurt, 1.0, 0.0, 0);
        assert_eq!(tint, HURT_TINT);
        // Knocked back: its head is behind (+Z, it faces north) where it was.
        let before = enemy_parts(&plain, 1.0, 0.0, 0).0[part::HEAD].transform_point3(j.neck);
        let after = parts[part::HEAD].transform_point3(j.neck);
        assert!(after.z > before.z + 0.03, "{before} to {after}");
    }

    #[test]
    fn a_marked_enemy_is_pale_till_the_mark_fades_and_like_neither_the_poisoned_nor_the_raised() {
        use crate::combat::DEATH_MARK_TIME;
        let plain = enemy(EnemyKind::Ghoul, Mind::Idle);
        let tint = |marked: f32| {
            let mut e = plain.clone();
            e.marked = marked;
            enemy_parts(&e, 1.0, 0.0, 0).1
        };
        assert_eq!(tint(DEATH_MARK_TIME), MARK_TINT);
        assert_eq!(tint(MARK_FADES), MARK_TINT);
        let half = tint(MARK_FADES / 2.0);
        assert!(half.x > MARK_TINT.x && half.x < 1.0, "{half}");
        assert_eq!(tint(0.0), Vec3::ONE);
        // Cold and dim, with more blue in it than red, where poison is the
        // other way about and brighter than life, as the raised are.
        assert!(MARK_TINT.max_element() < 1.0 && MARK_TINT.z > MARK_TINT.x);
        assert!(POISON_TINT.y > 1.0 && POISON_TINT.z < POISON_TINT.x);
        // A fallen one is marked no longer, to the eye.
        let mut dead = plain.clone();
        dead.marked = DEATH_MARK_TIME;
        dead.mind = Mind::Dying { t: 0.0 };
        assert_eq!(mark_strength(&dead), 0.0);
        // A blow still flashes on it.
        let mut hurt = plain;
        (hurt.marked, hurt.hurt) = (DEATH_MARK_TIME, HURT_TIME);
        assert_eq!(enemy_parts(&hurt, 1.0, 0.0, 0).1, HURT_TINT);
    }

    #[test]
    fn those_who_heard_her_keening_are_pale_violet_till_it_runs_out() {
        let tint = |seconds: f32| {
            let mut e = enemy(EnemyKind::Ghoul, Mind::Idle);
            e.quickened = seconds;
            enemy_parts(&e, 1.0, 0.0, 0).1
        };
        let heard = tint(5.0);
        assert!(heard.z > heard.x && heard.x > heard.y, "{heard}");
        assert_eq!(heard, tint(1.0));
        assert!(tint(0.5).z < heard.z && tint(0.0) == Vec3::ONE);
        // Not to be taken for anything else that may be on one.
        for other in [
            POISON_TINT,
            BLEED_TINT,
            CHILL_TINT,
            MARK_TINT,
            HURT_TINT,
            SWELL_TINT,
        ] {
            assert!(KEENED_TINT.distance(other) > 0.6, "{other}");
        }
    }

    #[test]
    fn the_bleeding_are_red_and_the_chilled_blue_till_it_runs_out() {
        let plain = enemy(EnemyKind::Ghoul, Mind::Idle);
        let tint = |e: &Enemy| enemy_parts(e, 1.0, 0.0, 0).1;
        let chilled = |seconds: f32| {
            let mut e = plain.clone();
            e.chilled = seconds;
            tint(&e)
        };
        let cold = chilled(4.0);
        assert!(cold.z > 1.0 && cold.x < 0.8 && cold == chilled(1.0));
        assert!(chilled(0.5).x > cold.x && chilled(0.0) == Vec3::ONE);

        let mut bled = plain.clone();
        bled.ails.dose(Lasting::Bleed, 2.0);
        let red = tint(&bled);
        assert!(red.x > 1.4 * red.y && red.x < 1.0, "{red}");
        // A blow still flashes over it, and each is told from poison and
        // from a mark at a glance.
        let mut hurt = bled.clone();
        hurt.hurt = HURT_TIME;
        assert_eq!(tint(&hurt), HURT_TINT);
        for (a, b) in [
            (BLEED_TINT, POISON_TINT),
            (BLEED_TINT, MARK_TINT),
            (CHILL_TINT, POISON_TINT),
            (CHILL_TINT, MARK_TINT),
            (CHILL_TINT, BLEED_TINT),
        ] {
            assert!(a.distance(b) > 0.4, "{a} and {b}");
        }
        // The dead are done with both.
        bled.chilled = 4.0;
        bled.mind = Mind::Dying { t: 0.0 };
        assert_eq!(tint(&bled), Vec3::ONE);
    }

    #[test]
    fn the_dead_fall_and_go_dark() {
        for kind in KINDS {
            let j = joints_of(kind);
            let (parts, tint) =
                enemy_parts(&enemy(kind, Mind::Dying { t: DEATH_TIME }), 1.0, 0.0, 0);
            let head = parts[part::HEAD].transform_point3(j.neck);
            let standing = enemy_parts(&enemy(kind, Mind::Chasing), 1.0, 0.0, 0).0[part::HEAD]
                .transform_point3(j.neck);
            // A box is as high as it is on the floor or off it: it is down
            // when it is back on its boards.
            let low = if kind == EnemyKind::Mimic { 0.8 } else { 0.45 };
            assert!(head.y < standing.y * low, "{kind:?} still standing: {head}");
            assert!(tint.max_element() < 0.2);
            assert!(parts.iter().all(|m| m.is_finite()));
        }
        // A skeleton comes apart: its parts end up strewn, not in one piece.
        let j = joints_of(EnemyKind::Skeleton);
        let pose = dying(EnemyKind::Skeleton, stand(EnemyKind::Skeleton), 1.0);
        let parts = part_transforms(&j, &pose);
        let skull = parts[part::HEAD].transform_point3(j.neck);
        let hand = parts[part::forearm(part::RIGHT)].transform_point3(j.arms[0][1]);
        assert!(skull.y < 0.1 && hand.y < 0.1, "{skull} {hand}");
        assert!(Vec2::new(skull.x - hand.x, skull.z - hand.z).length() > 0.1);
    }

    #[test]
    fn a_pack_does_not_move_in_step_and_every_state_is_finite() {
        for kind in KINDS {
            let mut e = enemy(kind, Mind::Chasing);
            e.prev_pos = e.pos - Vec2::new(0.0, 0.02);
            assert_ne!(pose_of(&e, 1.0, 0), pose_of(&e, 1.0, 1));
            assert_ne!(pose_of(&e, 1.0, 0), pose_of(&e, 1.2, 0));
            for mind in [
                Mind::Idle,
                Mind::Chasing,
                Mind::WindingUp { t: 0.1 },
                Mind::WindingUp { t: 100.0 },
                Mind::Recovering { t: -100.0 },
                Mind::Recovering { t: 0.05 },
                Mind::Staggered {
                    t: 0.2,
                    length: 0.5,
                },
                Mind::Staggered {
                    t: 100.0,
                    length: 0.8,
                },
                Mind::Staggered {
                    t: 0.0,
                    length: 0.0,
                },
                Mind::Performing {
                    feat: Feat::Slam,
                    t: -1.0,
                },
                Mind::Performing {
                    feat: Feat::Spell,
                    t: 0.5,
                },
                Mind::Performing {
                    feat: Feat::Summons,
                    t: 100.0,
                },
                Mind::Performing {
                    feat: Feat::Hook,
                    t: 0.4,
                },
                Mind::Performing {
                    feat: Feat::Blink,
                    t: 0.2,
                },
                Mind::Hauling { t: 0.0 },
                Mind::Hauling { t: 100.0 },
                Mind::Swelling { t: 0.0 },
                Mind::Swelling { t: 0.5 },
                Mind::Swelling { t: 100.0 },
                Mind::Dying { t: 0.3 },
                Mind::Dying { t: 100.0 },
                Mind::Bracing { t: -1.0 },
                Mind::Bracing { t: 0.0 },
                Mind::Bracing { t: 0.2 },
                Mind::Bracing { t: 100.0 },
                Mind::Charging { gone: -1.0 },
                Mind::Charging { gone: 0.0 },
                Mind::Charging { gone: 1.3 },
                Mind::Charging { gone: 100.0 },
                Mind::Returning { t: 0.0 },
                Mind::Returning { t: 2.5 },
                Mind::Returning { t: 100.0 },
            ] {
                for running in [false, true] {
                    e.mind = mind;
                    e.running = running;
                    e.hurt = 0.1;
                    let (parts, tint) = enemy_parts(&e, 0.5, 1234.5, 7);
                    assert!(parts.iter().all(|m| m.is_finite()), "{kind:?} {mind:?}");
                    assert!(tint.is_finite());
                }
            }
        }
    }

    #[test]
    fn a_slain_bloat_blows_up_plainly_then_caves_in() {
        let kind = EnemyKind::Bloat;
        let j = joints_of(kind);
        // How far its flank stands from its middle, `tint` with it.
        let girth = |mind| {
            let (parts, tint) = enemy_parts(&enemy(kind, mind), 1.0, 0.0, 0);
            let at = |x| parts[part::TORSO].transform_point3(Vec3::new(x, 0.55, 0.0));
            ((at(0.22) - at(-0.22)).length(), tint)
        };
        let fuse = kind.burst().unwrap().fuse;
        let (alive, plain) = girth(Mind::Chasing);
        let mut last = alive;
        for i in 1..=10 {
            let (now, _) = girth(Mind::Swelling {
                t: fuse * i as f32 / 10.0,
            });
            assert!(now > last, "{i}: {now} after {last}");
            last = now;
        }
        assert!(last > alive * 1.25, "{last} from {alive}");
        assert!(girth(Mind::Swelling { t: fuse }).1.y > plain.y * 1.2);
        let (husk, dark) = girth(Mind::Dying { t: DEATH_TIME });
        assert!(husk < alive * 0.7 && dark.y < plain.y * 0.3, "{husk}");
        // Its feet stay on the floor and its arms are forced out while it
        // swells.
        let ready = part_transforms(&j, &stand(kind));
        let full = part_transforms(&j, &named(kind, "swell").unwrap());
        let wrist =
            |m: &[Mat4; part::COUNT]| m[part::forearm(part::RIGHT)].transform_point3(j.arms[0][2]);
        assert!(wrist(&full).x > wrist(&ready).x + 0.05);
        let ankle = |m: &[Mat4; part::COUNT]| {
            m[part::shin(part::RIGHT)].transform_point3(j.legs.unwrap()[0][2])
        };
        assert!((ankle(&full).y - ankle(&ready).y).abs() < 0.03);
        // What is behind the stitches lights up as it swells, more by the
        // end than at first, and at no other time.
        let glow = |mind| glow_of(&enemy(kind, mind), 0.0, 0).x;
        let (early, late) = (0.3 * fuse, fuse);
        assert!(glow(Mind::Swelling { t: early }) > 0.2);
        assert!(glow(Mind::Swelling { t: late }) > glow(Mind::Swelling { t: early }));
        for mind in [Mind::Idle, Mind::Chasing, Mind::Dying { t: 0.0 }] {
            assert_eq!(glow(mind), 0.0);
        }
        // Nothing else is ever drawn swollen, but by the breath a drake
        // draws.
        let others = KINDS.into_iter().filter(|&k| k != kind);
        for other in others.filter(|&k| k != EnemyKind::CinderDrake) {
            for name in POSE_NAMES.iter().filter(|n| **n != "swell") {
                assert_eq!(named(other, name).unwrap().swell, 0.0, "{other:?}");
            }
        }
    }

    // ----- behind a shield ----------------------------------------------------

    /// Where the middle of the wight's shield is in `pose`, the way it
    /// faces and the way its top points, and where the breast behind it is.
    fn shield_in(pose: &Pose) -> (Vec3, Vec3, Vec3, Vec3) {
        let j = joints_of(EnemyKind::Wight);
        let parts = part_transforms(&j, pose);
        let arm = parts[part::forearm(part::LEFT)];
        (
            arm.transform_point3(models::SHIELD_AT),
            arm.transform_vector3(Vec3::NEG_X).normalize(),
            arm.transform_vector3(Vec3::NEG_Y).normalize(),
            parts[part::TORSO].transform_point3(Vec3::new(0.0, 0.69, -0.088)),
        )
    }

    fn wight(mind: Mind) -> Pose {
        pose_of(&enemy(EnemyKind::Wight, mind), 0.0, 0)
    }

    /// The pose `p` of the way through a wight's windup.
    fn wight_winding(p: f32) -> Pose {
        let windup = EnemyKind::Wight.base().windup;
        wight(Mind::WindingUp { t: p * windup })
    }

    #[test]
    fn a_wight_on_guard_stands_its_shield_before_it_and_looks_over() {
        let j = joints_of(EnemyKind::Wight);
        let mut poses = vec![rest(EnemyKind::Wight), wight(Mind::Chasing)];
        for i in 0..16 {
            let phase = i as f32 * TAU / 16.0;
            poses.push(walk(EnemyKind::Wight, phase));
            poses.push(run(EnemyKind::Wight, phase));
            poses.push(waiting(EnemyKind::Wight, i as f32));
        }
        let [half_wide, half_high] = models::SHIELD_HALF;
        for pose in poses {
            let (middle, faces, top, breast) = shield_in(&pose);
            // Square on and upright, in front of the breast and across it.
            assert!(faces.z < -0.97 && top.y > 0.97, "{faces} {top}");
            assert!(middle.z < breast.z - 0.08, "{middle} {breast}");
            assert!((middle.x - breast.x).abs() < 0.7 * half_wide, "{middle}");
            // Up to under the eyes, no higher, and well off the floor.
            let head = part_transforms(&j, &pose)[part::HEAD];
            let eyes = head.transform_point3(Vec3::new(0.0, 0.875, -0.083));
            let rim = middle.y + half_high;
            assert!((eyes.y - 0.08..eyes.y).contains(&rim), "{rim} {eyes}");
            assert!(middle.y - half_high > 0.15);
            // The sword waits lower than the elbow, at its side.
            let hand = wrist(EnemyKind::Wight, &pose);
            assert!(hand.y < 0.55 && hand.z > middle.z + 0.15, "{hand}");
        }
    }

    #[test]
    fn a_wight_unaware_has_its_shield_down_at_its_side() {
        for t in 0..12 {
            let e = enemy(EnemyKind::Wight, Mind::Idle);
            assert!(!e.guarding());
            let pose = pose_of(&e, t as f32, 0);
            let (middle, faces, top, breast) = shield_in(&pose);
            assert!(middle.x < breast.x - 0.18, "{middle} {breast}");
            // Hung the other way up from the arm, its face outwards.
            assert!(faces.x < -0.9 && top.y < -0.9, "{faces} {top}");
            let (up, ..) = shield_in(&wight(Mind::Chasing));
            assert!(up.x > middle.x + 0.15 && up.z < middle.z - 0.15);
        }
    }

    #[test]
    fn a_wight_s_shield_is_up_until_the_blow_is_let_go_and_then_out_of_its_way() {
        let open = |pose: &Pose| {
            let (middle, faces, _, breast) = shield_in(pose);
            (middle.x < breast.x - 0.15, faces.z)
        };
        for i in 0..=20 {
            let p = i as f32 / 20.0;
            let mut e = enemy(EnemyKind::Wight, Mind::Idle);
            e.mind = Mind::WindingUp {
                t: p * e.stats.windup,
            };
            let (aside, faces) = open(&pose_of(&e, 0.0, 0));
            if p <= SHIELD_OPENS {
                assert!(e.guarding() && !aside && faces < -0.9, "{p}: {faces}");
            }
            if !e.guarding() {
                assert!(aside && faces > -0.75, "{p}: {faces}");
            }
        }
        // The sword is up over it by then, and it is on guard again once it
        // has come back from the blow.
        assert!(wrist(EnemyKind::Wight, &wight_winding(TRACKING)).y > 0.85);
        let back = wight(Mind::Recovering {
            t: FOLLOW_THROUGH + SETTLE,
        });
        assert!((shield_in(&back).0 - shield_in(&rest(EnemyKind::Wight)).0).length() < 1e-3);
        // Through the cut and just after it, the shield is behind the breast.
        for spent in [
            wight_winding(1.0),
            wight(Mind::Recovering { t: 0.05 }),
            wight(Mind::Recovering { t: FOLLOW_THROUGH }),
        ] {
            let (middle, _, _, breast) = shield_in(&spent);
            assert!(middle.z > breast.z + 0.15, "{middle} {breast}");
        }
    }

    #[test]
    fn a_blow_on_the_shield_jolts_it_back_still_up_and_a_broken_guard_is_wide_open() {
        let mut e = enemy(EnemyKind::Wight, Mind::Chasing);
        let before = shield_in(&pose_of(&e, 0.0, 0)).0;
        e.blocked = BLOCKED_TIME;
        // Whatever got through does not throw the shield aside.
        e.hurt = HURT_TIME;
        let (middle, faces, top, breast) = shield_in(&pose_of(&e, 0.0, 0));
        assert!(middle.z > before.z + 0.08, "{before} to {middle}");
        assert!(faces.z < -0.95 && top.y > 0.95, "{faces} {top}");
        assert!(middle.z < breast.z);
        e.blocked = 0.0;
        e.hurt = 0.0;
        assert_eq!(shield_in(&pose_of(&e, 0.0, 0)).0, before);

        let length = EnemyKind::Wight.guard().unwrap().broken;
        let (middle, _, _, breast) = shield_in(&wight(Mind::Staggered { t: 0.3, length }));
        assert!(middle.x < breast.x - 0.28, "{middle} {breast}");
        assert!(middle.z > breast.z - 0.05, "{middle} {breast}");
    }

    #[test]
    fn a_wight_s_shield_and_sword_keep_off_the_floor_and_its_dead_lie_on_it() {
        let j = joints_of(EnemyKind::Wight);
        let parts = models::build_parts(Model::Wight, false).unwrap();
        let lowest = |pose: &Pose, side: usize| {
            let at = part_transforms(&j, pose)[part::forearm(side)];
            parts[part::forearm(side)]
                .vertices
                .iter()
                .map(|v| at.transform_point3(Vec3::from(v.position)).y)
                .fold(f32::MAX, f32::min)
        };
        for name in POSE_NAMES {
            if matches!(name, "dying" | "dead") {
                continue;
            }
            let pose = named(EnemyKind::Wight, name).unwrap();
            for side in [part::RIGHT, part::LEFT] {
                assert!(
                    lowest(&pose, side) > 0.01,
                    "{name}: {}",
                    lowest(&pose, side)
                );
            }
        }
        // Flat on its back: the shield lies near the floor, face up.
        let dead = wight(Mind::Dying { t: DEATH_TIME });
        let (middle, faces, ..) = shield_in(&dead);
        assert!(middle.y < 0.3 && faces.y > 0.85, "{middle} {faces}");
    }

    // ----- the spider ---------------------------------------------------------

    /// Where each of a spider's feet is in `pose`, as [`Feet`].
    fn spider_feet(pose: &Pose) -> Feet {
        let parts = part_transforms(&joints_of(EnemyKind::Spider), pose);
        let legs = spider_legs();
        let part = |n: usize, side: usize| match n {
            0 => part::forearm(side),
            3 => part::shin(side),
            _ => part::middle(n - 1, side) + 1,
        };
        [0, 1, 2, 3]
            .map(|n| [0, 1].map(|side| parts[part(n, side)].transform_point3(legs[n][side][2])))
    }

    /// The lowest point of a spider in `pose`.
    fn spider_lowest(pose: &Pose) -> f32 {
        static PARTS: std::sync::OnceLock<Vec<Vec<Vec3>>> = std::sync::OnceLock::new();
        let parts = PARTS.get_or_init(|| {
            let cut = models::build_parts(Model::Spider, false).unwrap();
            cut.iter()
                .map(|m| m.vertices.iter().map(|v| v.position.into()).collect())
                .collect()
        });
        let at = part_transforms(&joints_of(EnemyKind::Spider), pose);
        parts
            .iter()
            .zip(at)
            .flat_map(|(points, m)| points.iter().map(move |&p| m.transform_point3(p).y))
            .fold(f32::INFINITY, f32::min)
    }

    /// The height of a spider's foot when it is down.
    const SOLE: f32 = 0.03;

    #[test]
    fn a_spider_stands_as_it_was_modelled_with_its_legs_joined_at_the_knees() {
        let kind = EnemyKind::Spider;
        let j = joints_of(kind);
        for (i, at) in part_transforms(&j, &stand(kind)).into_iter().enumerate() {
            for p in [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z] {
                let off = at.transform_point3(p).distance(p);
                assert!(off < 3e-3, "part {i}: {off}");
            }
        }
        for name in POSE_NAMES.into_iter().filter(|n| *n != "swell") {
            let parts = part_transforms(&j, &named(kind, name).unwrap());
            for (pair, legs) in j.middle().unwrap().iter().enumerate() {
                for (side, leg) in legs.iter().enumerate() {
                    let at = part::middle(pair, side);
                    let hip = parts[part::TORSO].transform_point3(leg[0]);
                    assert!(parts[at].transform_point3(leg[0]).distance(hip) < 1e-4);
                    let upper = parts[at].transform_point3(leg[1]);
                    let lower = parts[at + 1].transform_point3(leg[1]);
                    assert!(upper.distance(lower) < 1e-4, "{name}: knee {pair} {side}");
                }
            }
        }
        // Nothing else has them, but for what a mimic has inside it.
        for other in KINDS.into_iter().filter(|&k| k != EnemyKind::Spider) {
            let has = joints_of(other).middle().is_some();
            assert_eq!(has, other == EnemyKind::Mimic, "{other:?}");
        }
    }

    #[test]
    fn a_spider_scuttles_sideways_facing_its_prey_and_its_feet_do_not_slide() {
        let kind = EnemyKind::Spider;
        for (way, speed, run_at) in [
            ([1.0, 0.0], 2.1, false),
            ([-1.0, 0.0], 2.1, false),
            ([0.0, 1.0], 2.1, false),
            ([0.0, -1.0], 1.0, false),
            ([0.0, 1.0], 3.2, true),
        ] {
            let (cycle, step) = if run_at {
                (run_cadence(kind, speed), step_of(&run_gait(kind)))
            } else {
                (cadence(kind, speed), step_of(&gait(kind)))
            };
            let pose = |t: f32| crawl(way, t * cycle, step, 0.0);
            let dt = 1e-3;
            for i in 0..48 {
                let t = i as f32 / 48.0 * TAU / cycle;
                let (now, next) = (spider_feet(&pose(t)), spider_feet(&pose(t + dt)));
                assert!(spider_lowest(&pose(t)) > -0.012, "{way:?} {i}");
                let mut down = 0;
                for (a, b) in now.iter().flatten().zip(next.iter().flatten()) {
                    assert!(a.y > SOLE - 1e-3, "{way:?} {i}: {a}");
                    if a.y > SOLE + 2e-5 || b.y > SOLE + 2e-5 {
                        continue;
                    }
                    // A foot that is down goes back under it just as fast
                    // as it goes over the floor.
                    down += 1;
                    let gone = (*b - *a) / dt;
                    let ground = -speed * Vec3::new(way[0], 0.0, -way[1]);
                    assert!((gone - ground).length() < 0.1, "{way:?} {i}: {gone}");
                }
                assert!((3..=5).contains(&down), "{way:?} {i}: {down} feet down");
            }
        }
    }

    #[test]
    fn a_spider_circling_one_way_is_the_mirror_of_one_circling_the_other() {
        for i in 0..12 {
            let phase = i as f32 * TAU / 12.0;
            let (right, left) = (scuttle([1.0, 0.0], phase), scuttle([-1.0, 0.0], phase + PI));
            let (a, b) = (spider_feet(&right), spider_feet(&left));
            for n in 0..4 {
                for side in [part::RIGHT, part::LEFT] {
                    let mirrored = b[n][1 - side] * Vec3::new(-1.0, 1.0, 1.0);
                    assert!(a[n][side].distance(mirrored) < 1e-3, "{i}: leg {n} {side}");
                }
            }
        }
        // And so it is drawn: going east is going to its right only while
        // it faces north, and it goes sideways only as it circles.
        let off = |e: &Enemy, to: &Pose| {
            let (a, b) = (spider_feet(&pose_of(e, 1.0, 0)), spider_feet(to));
            let gaps = a.iter().flatten().zip(b.iter().flatten());
            gaps.map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
        };
        let mut e = enemy(EnemyKind::Spider, Mind::Chasing);
        for (yaw, east) in [(0.0, [1.0, 0.0]), (PI, [-1.0, 0.0])] {
            e.yaw = yaw;
            e.prev_pos = e.pos - Vec2::new(0.03, 0.0);
            let phase = cadence(e.kind, e.pace());
            let ahead = walk(EnemyKind::Spider, phase);
            let round = scuttle(east, phase);
            assert!(off(&e, &ahead) < 1e-3 && off(&e, &round) > 0.02);
            e.sidle = 1.0;
            assert!(off(&e, &ahead) > 0.02 && off(&e, &round) < 1e-3);
            e.sidle = 0.0;
        }
    }

    #[test]
    fn a_spider_rears_on_its_hind_legs_and_bites_downwards() {
        let kind = EnemyKind::Spider;
        let j = joints_of(kind);
        let up = drawn_back(kind);
        let feet = spider_feet(&up);
        // The front pair high over its head and wide, the next off the
        // floor and lower, the rest planted.
        let neck = |pose: &Pose| part_transforms(&j, pose)[part::HEAD].transform_point3(j.neck);
        for side in [part::RIGHT, part::LEFT] {
            assert!(feet[0][side].y > neck(&up).y + 0.2, "{}", feet[0][side]);
            assert!(feet[1][side].y > 0.15 && feet[1][side].y < feet[0][side].y - 0.15);
            for leg in [feet[2], feet[3]] {
                assert!((leg[side].y - SOLE).abs() < 2e-3, "{}", leg[side]);
            }
        }
        assert!(neck(&up).y > neck(&stand(kind)).y + 0.07);
        // The bite throws all of it forward and down again.
        assert!(neck(&landed(kind)).z < neck(&up).z - 0.15);
        assert!(neck(&landed(kind)).y < neck(&up).y - 0.07);
        // Nothing of it goes into the floor on the way there or after.
        for i in 0..=20 {
            let p = i as f32 / 20.0;
            let low = spider_lowest(&winding_up(kind, stand(kind), p));
            assert!(low > -0.03, "windup {p}: {low}");
            let low = spider_lowest(&springing(p));
            assert!(low > -0.015, "after {p}: {low}");
        }
        for name in [
            "strike", "through", "stagger", "gather", "brace", "sidle", "spring",
        ] {
            let low = spider_lowest(&named(kind, name).unwrap());
            assert!(low > -0.01, "{name}: {low}");
        }
    }

    #[test]
    fn a_spider_springs_back_from_its_bite_and_is_spent_low_before_it_stands() {
        let kind = EnemyKind::Spider;
        let shown = |t: f32| pose_of(&enemy(kind, Mind::Recovering { t }), 1.0, 0);
        assert_eq!(shown(0.0), bitten());
        // Off the floor with every foot, its legs bunched in from where
        // they stand.
        let air = spider_feet(&shown(SPRING * 0.6));
        let rest = spider_legs();
        for n in 0..4 {
            for side in [part::RIGHT, part::LEFT] {
                assert!(air[n][side].y > SOLE + 0.02, "leg {n}: {}", air[n][side]);
                assert!(air[n][side].x.abs() < rest[n][side][2].x.abs(), "leg {n}");
            }
        }
        // Then down, and lower than it stands.
        let j = joints_of(kind);
        let neck = |pose: &Pose| {
            part_transforms(&j, pose)[part::HEAD]
                .transform_point3(j.neck)
                .y
        };
        let spent = shown(0.4);
        assert!(neck(&spent) < neck(&stand(kind)) - 0.025);
        for foot in spider_feet(&spent).iter().flatten() {
            assert!((foot.y - SOLE).abs() < 5e-3, "{foot}");
        }
        // And on its feet by the end of what it is given to recover.
        assert_eq!(shown(kind.base().recover), stand(kind));
    }

    #[test]
    fn a_spider_waits_low_and_now_and_then_tries_a_leg_on_the_floor() {
        let mut tried = [false; 8];
        let mut still = 0;
        for i in 0..1200 {
            let pose = idle(EnemyKind::Spider, i as f32 * 0.05);
            let feet = spider_feet(&pose);
            let up: Vec<usize> = (0..8)
                .filter(|&k| feet[k / 2][k % 2].y > SOLE + 2e-3)
                .collect();
            assert!(up.len() <= 1, "{i}: {up:?}");
            still += usize::from(up.is_empty());
            for k in up {
                tried[k] = true;
            }
        }
        assert!(tried.iter().filter(|t| **t).count() >= 6, "{tried:?}");
        assert!(still > 700, "{still}");
    }

    #[test]
    fn a_slain_spider_ends_on_its_back_with_its_legs_folded_over_it() {
        let kind = EnemyKind::Spider;
        let parts = part_transforms(&joints_of(kind), &dying(kind, stand(kind), 1.0));
        assert!(parts[part::TORSO].transform_vector3(Vec3::Y).y < -0.5);
        let feet = spider_feet(&dying(kind, stand(kind), 1.0));
        let middle = parts[part::TORSO].transform_point3(Vec3::new(0.0, 0.1, -0.05));
        for foot in feet.iter().flatten() {
            assert!(foot.y > middle.y, "{foot} under {middle}");
            assert!(foot.distance(middle) < 0.24, "{foot} from {middle}");
        }
        assert_eq!(
            dying(kind, stand(kind), 0.0),
            riding(stand(kind), spider_legs()[3], 0.0)
        );
        for i in 0..=20 {
            let low = spider_lowest(&dying(kind, stand(kind), i as f32 / 20.0));
            assert!(low > -0.07, "{i}: {low}");
        }
    }

    /// An imp `p` of the way through its lob.
    fn lobbing(p: f32) -> Enemy {
        let windup = EnemyKind::Imp.lob().unwrap().windup;
        enemy(
            EnemyKind::Imp,
            Mind::Performing {
                feat: Feat::Lob,
                t: p * windup,
            },
        )
    }

    #[test]
    fn an_imp_scoops_its_fire_up_and_throws_it_overarm_and_that_is_no_swipe() {
        let kind = EnemyKind::Imp;
        let j = joints_of(kind);
        let shoulder = j.arms[0][0].y;
        let hand = |p: f32| wrist(kind, &pose_of(&lobbing(p), 0.0, 0));
        // Down by the floor for the fire, up behind its head with it, and
        // let go high and well out in front.
        let (low, back, gone) = (hand(SCOOPED), hand(LOB_BACK), hand(1.0));
        assert!(low.y < 0.17 && low.z < -0.1, "{low}");
        assert!(back.y > shoulder + 0.1, "{back}");
        assert!(back.z > low.z + 0.15, "{back}");
        assert!(gone.y > shoulder + 0.05, "{gone}");
        assert!(gone.z < back.z - 0.2, "{gone}");
        // The other hand marks the mark: straight at the player.
        let parts = part_transforms(&j, &worked_up(kind, Feat::Lob));
        let left = parts[part::forearm(part::LEFT)];
        let at = left.transform_point3(j.arms[1][2]) - left.transform_point3(j.arms[1][1]);
        assert!(at.normalize().z < -0.9, "{at}");
        // A swipe holds its claw out wide, a lob over its head; and it comes
        // down where a lob lets go up high.
        let (swipe, lob) = (drawn_back(kind), worked_up(kind, Feat::Lob));
        assert!(wrist(kind, &swipe).x > wrist(kind, &lob).x + 0.04);
        assert!(wrist(kind, &landed(kind)).y < gone.y - 0.1);
    }

    #[test]
    fn an_imp_gathers_fire_in_its_hand_and_lets_go_of_it_and_smoulders() {
        let fire = |e: &Enemy| gathering_fire(e, &enemy_parts(e, 1.0, 0.0, 0).0);
        let mut last = 0.0;
        for i in 1..=10 {
            let (at, grown) = fire(&lobbing(i as f32 / 10.0)).unwrap_or((Vec3::Y, 0.0));
            assert!(grown >= last && grown <= 1.0, "{i}: {grown} after {last}");
            assert!((0.02..1.2).contains(&at.y), "{at}");
            last = grown;
        }
        assert!(last > 0.99, "{last}");
        assert!(fire(&lobbing(0.0)).is_none());
        assert!(fire(&enemy(EnemyKind::Imp, Mind::Chasing)).is_none());
        // What glows in it is always a little alive, brightest as it throws,
        // and goes out with it.
        let glow = |e: &Enemy| glow_of(e, 0.0, 0).x;
        let alive = glow(&enemy(EnemyKind::Imp, Mind::Idle));
        assert!((0.7..1.1).contains(&alive));
        assert!(glow(&lobbing(1.0)) > 1.5 * alive);
        // Balled up to blink it flares at once, for the warning, and it
        // comes out hot and cools as it settles.
        let blink = EnemyKind::Imp.blink().unwrap();
        let going = |t: f32| {
            let feat = Feat::Blink;
            glow(&enemy(EnemyKind::Imp, Mind::Performing { feat, t }))
        };
        assert!(going(0.0) < 1.1 * alive);
        assert!(going(blink.least) > 2.0 * alive && going(blink.windup) > 2.0 * alive);
        let out = |since: f32| {
            let recover = EnemyKind::Imp.base().recover;
            let t = recover - blink.recover + since;
            let mut e = enemy(EnemyKind::Imp, Mind::Recovering { t });
            e.after = Some(Feat::Blink);
            glow(&e)
        };
        assert!(out(0.0) > 2.0 * alive && out(0.5 * blink.recover) < out(0.0));
        assert!(out(blink.recover) < 1.1 * alive);
        assert!(glow(&enemy(EnemyKind::Imp, Mind::Dying { t: DEATH_TIME })) == 0.0);
    }

    /// How high the highest and the lowest points of an imp are in `pose`,
    /// and how far apart its wrists are.
    fn imp_size(pose: &Pose) -> (f32, f32, f32) {
        static PARTS: std::sync::OnceLock<Vec<Vec<Vec3>>> = std::sync::OnceLock::new();
        let parts = PARTS.get_or_init(|| {
            let cut = models::build_parts(Model::Imp, false).unwrap();
            cut.iter()
                .map(|m| m.vertices.iter().map(|v| v.position.into()).collect())
                .collect()
        });
        let j = joints_of(EnemyKind::Imp);
        let at = part_transforms(&j, pose);
        let (mut top, mut low) = (f32::MIN, f32::MAX);
        for (points, m) in parts.iter().zip(&at) {
            for &p in points {
                let y = m.transform_point3(p).y;
                (top, low) = (top.max(y), low.min(y));
            }
        }
        let hands = [0, 1].map(|side| at[part::forearm(side)].transform_point3(j.arms[side][2]));
        (top, low, hands[0].distance(hands[1]))
    }

    #[test]
    fn an_imp_balls_up_to_blink_and_that_is_neither_its_swipe_nor_its_lob() {
        let kind = EnemyKind::Imp;
        let ready = stand(kind);
        let windup = kind.blink().unwrap().windup;
        let going = |p: f32| {
            let mind = Mind::Performing {
                feat: Feat::Blink,
                t: p * windup,
            };
            pose_of(&enemy(kind, mind), 0.0, 0)
        };
        assert_eq!(going(0.0), ready);
        // Lower than it stands, and than either of the others, with both
        // hands held in where they raise one high.
        let up = worked_up(kind, Feat::Blink);
        let (top, _, _) = imp_size(&up);
        assert!(top < 0.75 * imp_size(&ready).0, "{top}");
        for other in [drawn_back(kind), worked_up(kind, Feat::Lob)] {
            assert!(top < 0.65 * imp_size(&other).0, "{top}");
            assert!(wrist(kind, &up).y < wrist(kind, &other).y - 0.15);
        }
        // In on itself by half way, and only ever smaller from there until
        // it is gone: it does not open out where it was.
        let mut last = imp_size(&going(0.5)).0;
        assert!((last - top).abs() < 0.03, "{last} and {top}");
        for i in 6..=10 {
            let (now, _, _) = imp_size(&going(i as f32 / 10.0));
            assert!(now < last + 0.01, "{i}: {now} after {last}");
            last = now;
        }
        assert!(last < 0.65 * top, "{last} from {top}");
    }

    #[test]
    fn an_imp_springs_out_of_a_blink_jeering_and_is_done_as_it_is_spent() {
        let kind = EnemyKind::Imp;
        let ready = stand(kind);
        let recover = kind.blink().unwrap().recover;
        // `since` seconds after it came out, as the fight counts them.
        let out = |since: f32| {
            let mut e = enemy(kind, Mind::Chasing);
            e.after = Some(Feat::Blink);
            e.mind = Mind::Recovering {
                t: e.stats.recover - recover + since,
            };
            pose_of(&e, 0.0, 0)
        };
        let (tall, _, narrow) = imp_size(&ready);
        // It comes out as small as it went.
        let gone = performing(kind, ready, Feat::Blink, 1.0, 0.0);
        let (went, came) = (imp_size(&gone).0, imp_size(&out(0.0)).0);
        assert!((went - came).abs() < 0.01, "{went} and {came}");
        // Then all at once it is bigger than it stands, hands up and wide,
        // and its head back.
        for since in [SPRUNG_OPEN, 0.5 * (SPRUNG_OPEN + LAUGHED), LAUGHED] {
            let pose = out(since);
            let (top, _, wide) = imp_size(&pose);
            assert!(top > tall + 0.08, "{since}: {top} from {tall}");
            assert!(wide > narrow + 0.15, "{since}: {wide} from {narrow}");
            assert!(pose.nod + pose.bow < ready.nod + ready.bow - 0.3);
        }
        // Not a lob let go, and not a reel.
        let jeer = let_go(kind, Feat::Blink);
        assert!(imp_size(&jeer).0 > imp_size(&let_go(kind, Feat::Lob)).0 + 0.03);
        assert!(jeer.nod < reeling(kind).nod - 0.6);
        // Back to its stand as it is free to go, without a jump on the way.
        let mut last = out(LAUGHED);
        for i in 1..=15 {
            let now = out(LAUGHED + (recover - LAUGHED) * i as f32 / 15.0);
            assert!(wrist(kind, &now).distance(wrist(kind, &last)) < 0.08, "{i}");
            last = now;
        }
        assert!(wrist(kind, &last).distance(wrist(kind, &ready)) < 1e-3);
        assert!((imp_size(&last).0 - tall).abs() < 1e-3);
    }

    #[test]
    fn a_blinking_imp_stays_out_of_the_floor() {
        let kind = EnemyKind::Imp;
        let ready = stand(kind);
        for i in 0..=20 {
            let k = i as f32 / 20.0;
            let going = performing(kind, ready, Feat::Blink, k, 0.0);
            let coming = popped_out(kind, ready, k * STAND_IN_BLINK);
            for (what, pose) in [("going", going), ("coming", coming)] {
                let (_, low, _) = imp_size(&pose);
                assert!(low > -0.02, "{what} {k}: {low}");
            }
        }
    }

    #[test]
    fn an_imp_backs_off_with_its_face_to_the_player() {
        // It faces north, and has gone south, and then north.
        let mut e = enemy(EnemyKind::Imp, Mind::Chasing);
        let mut step = |south: f32| {
            e.prev_pos = e.pos - Vec2::new(0.0, south);
            pose_of(&e, 0.7, 0)
        };
        let (off, on) = (step(0.03), step(-0.03));
        assert_ne!(off, on);
        // Leaning away from where it faces, claws up before it.
        assert!(off.bow < on.bow - 0.1 && off.pitch > on.pitch);
        let hand = |pose: &Pose| wrist(EnemyKind::Imp, pose);
        assert!(hand(&off).y > hand(&on).y + 0.05);
        // Its feet go the other way about.
        let [a, b] = [0.3, 0.6].map(|t| backing(EnemyKind::Imp, t).legs[0].swing);
        let [c, d] = [0.3, 0.6].map(|t| walk(EnemyKind::Imp, t).legs[0].swing);
        assert!((b - a) * (d - c) < 0.0);
    }

    #[test]
    fn a_gaoler_s_hook_is_told_from_his_cleaver_and_his_haul_from_his_throw() {
        let kind = EnemyKind::Gaoler;
        let j = joints_of(kind);
        let fists = |pose: &Pose| {
            let parts = part_transforms(&j, pose);
            [0, 1].map(|side| parts[part::forearm(side)].transform_point3(j.arms[side][2]))
        };
        let shoulder = j.arms[0][0].y;
        // The cleaver goes up in his right hand, the hook in his left, and
        // never both at once.
        let [right, left] = fists(&drawn_back(kind));
        assert!(right.y > shoulder + 0.1 && left.y < shoulder);
        let [right, left] = fists(&worked_up(kind, Feat::Hook));
        assert!(left.y > shoulder + 0.2 && right.y < shoulder);
        // With the hook flying he stands with that arm out along the chain.
        let mut e = enemy(kind, Mind::Hauling { t: 0.4 });
        let chain = crate::combat::Chain {
            tip: e.pos - Vec2::new(0.0, 3.0),
            prev_tip: e.pos - Vec2::new(0.0, 3.0),
            dir: Vec2::new(0.0, -1.0),
            out: 3.0,
            caught: false,
            spent: false,
            down: false,
        };
        e.chain = Some(chain);
        let head = |pose: &Pose| part_transforms(&j, pose)[part::HEAD].transform_point3(j.neck);
        let out = pose_of(&e, 1.0, 0);
        let [_, left] = fists(&out);
        assert!(left.z < -0.4 && (left.y - shoulder).abs() < 0.15, "{left}");
        // Once it has bitten he leans back from it, and his hands go to and
        // fro past each other.
        e.chain = Some(crate::combat::Chain {
            caught: true,
            ..chain
        });
        let mut ahead = [0, 0];
        for i in 0..30 {
            let haul = pose_of(&e, 1.0 + i as f32 * 0.05, 0);
            assert!(head(&haul).z > head(&out).z + 0.1);
            let [right, left] = fists(&haul);
            ahead[usize::from(left.z < right.z)] += 1;
        }
        assert!(ahead[0] > 5 && ahead[1] > 5, "{ahead:?}");
        // A miss leaves him bent over his chain, not stood ready, until he
        // has it in again.
        let recover = kind.hook().unwrap().recover;
        e.chain = None;
        e.after = Some(Feat::Hook);
        e.mind = Mind::Recovering { t: 0.5 * recover };
        let bent = pose_of(&e, 1.0, 0);
        assert!(head(&bent).y < head(&stand(kind)).y - 0.05);
        assert!(head(&bent).z < head(&stand(kind)).z - 0.1);
        e.mind = Mind::Recovering { t: recover };
        let [now, ready] = [pose_of(&e, 1.0, 0), stand(kind)].map(|p| fists(&p));
        assert!((0..2).all(|i| now[i].distance(ready[i]) < 1e-3));
    }

    // ----- closing the distance -----------------------------------------------

    /// Every kind, whether it has a charge or not, in every moment of a
    /// brace and a charge and every step of a run: what [`pose_of`] can
    /// give while an enemy closes in.
    fn closing_in(who: impl Into<Figure>) -> Vec<(String, Pose)> {
        let who: Figure = who.into();
        let mut poses = vec![
            ("gather".to_string(), gathered(who)),
            ("brace".to_string(), braced(who)),
        ];
        for i in 0..=20 {
            let p = i as f32 / 20.0;
            poses.push((format!("bracing {p}"), bracing(who, stand(who), p, p * 7.3)));
        }
        for i in 0..=40 {
            let gone = i as f32 * 0.25;
            poses.push((format!("charging {gone}"), charging(who, gone)));
        }
        for i in 0..16 {
            let phase = i as f32 * TAU / 16.0;
            poses.push((format!("run {phase}"), run(who, phase)));
        }
        poses
    }

    #[test]
    fn nothing_goes_through_the_floor_while_closing_in() {
        for kind in KINDS {
            for (what, pose) in closing_in(kind) {
                for p in joints_in(kind, &pose) {
                    assert!(p.y > 0.02, "{kind:?} {what}: {p}");
                }
            }
        }
    }

    #[test]
    fn a_brace_keeps_low_where_a_windup_raises_the_blow() {
        // The player has to tell "about to rush me from across the room"
        // from "about to hit me" at a glance: a windup's hand goes up over
        // the shoulder, a brace's stays down, and the whole body is lower.
        for kind in KINDS {
            let j = joints_of(kind);
            let shoulder = j.arms[0][0].y;
            let head = |pose: &Pose| part_transforms(&j, pose)[part::HEAD].transform_point3(j.neck);
            let set = braced(kind);
            let windup = drawn_back(kind);
            assert!(
                wrist(kind, &set).y < shoulder,
                "{kind:?}: {}",
                wrist(kind, &set)
            );
            assert!(
                wrist(kind, &windup).y > wrist(kind, &set).y + 0.25,
                "{kind:?}"
            );
            assert!(head(&set).y < head(&windup).y - 0.04, "{kind:?}");
            // (What hangs in the air on its robe only leans in.)
            if joints_of(kind).legs.is_some() {
                assert!(head(&set).y < head(&stand(kind)).y - 0.04, "{kind:?}");
            }
            assert_ne!(gathered(kind), set, "{kind:?}");
        }
    }

    #[test]
    fn a_brace_gathers_then_sets_by_the_time_it_locks_and_the_charge_breaks_out_of_it() {
        for kind in KINDS {
            let j = joints_of(kind);
            let head = |pose: &Pose| part_transforms(&j, pose)[part::HEAD].transform_point3(j.neck);
            let from = stand(kind);
            assert_eq!(bracing(kind, from, 0.0, 1.7), from, "{kind:?}");
            // Gathered a third of the way in, set from the moment its
            // facing locks; the quiver, the paw or the last of the draw
            // on top of that moves it a little and no more.
            for clock in [0.0, 0.4, 1.3, 2.9] {
                let at = |p: f32| head(&bracing(kind, from, p, clock));
                assert!(
                    at(GATHER).distance(head(&gathered(kind))) < 0.03,
                    "{kind:?}"
                );
                for p in [TRACKING, 0.8, 1.0] {
                    assert!(at(p).distance(head(&braced(kind))) < 0.03, "{kind:?} {p}");
                }
            }
            // A charge sets off from where the brace left it, and is in its
            // stride with its head well forward of standing by the time it
            // has broken out.
            assert_eq!(charging(kind, 0.0), braced(kind), "{kind:?}");
            assert_eq!(charging(kind, -2.0), braced(kind), "{kind:?}");
            let away = head(&charging(kind, BREAK_OUT + 0.3));
            assert!(away.z < head(&from).z - 0.05, "{kind:?}: {away}");

            // And that is what a bracing and a charging enemy show, a kind
            // with no charge as well as one with.
            let mut e = enemy(kind, Mind::Bracing { t: 0.0 });
            assert_eq!(pose_of(&e, 1.0, 0), from, "{kind:?}");
            let brace = kind.charge().map_or(STAND_IN_BRACE, |c| c.brace);
            e.mind = Mind::Bracing { t: brace * 0.9 };
            let clock = 1.0 + 3.0 * 2.4;
            assert_eq!(pose_of(&e, 1.0, 3), bracing(kind, from, 0.9, clock));
            e.mind = Mind::Charging { gone: 1.1 };
            assert_eq!(pose_of(&e, 1.0, 3), charging(kind, 1.1));
        }
    }

    #[test]
    fn a_ghoul_pounces_through_the_air_and_comes_down_claws_first() {
        let kind = EnemyKind::Ghoul;
        let j = joints_of(kind);
        let legs = j.legs.unwrap();
        let sole = legs[0][2].y.min(legs[1][2].y);
        let lowest = |pose: &Pose| {
            let parts = part_transforms(&j, pose);
            let feet = [0, 1].map(|s| parts[part::shin(s)].transform_point3(legs[s][2]).y);
            let hands = [0, 1].map(|s| parts[part::forearm(s)].transform_point3(j.arms[s][2]).y);
            feet.into_iter().chain(hands).fold(f32::INFINITY, f32::min)
        };
        let length = kind.charge().unwrap().distance;
        let leap = length * LEAP_SHARE;
        // Clear of the floor through the middle of the leap...
        let top = charging(kind, leap * 0.5);
        assert!(lowest(&top) > sole + 0.08, "{}", lowest(&top));
        // ...stretched out, claws reaching ahead of its head...
        let parts = part_transforms(&j, &top);
        let claw = parts[part::forearm(part::RIGHT)].transform_point3(j.arms[0][2]);
        let head = parts[part::HEAD].transform_point3(j.neck);
        assert!(claw.z < head.z - 0.05, "{claw} {head}");
        // ...and down on the floor again, skidding, once the leap is done.
        let down = charging(kind, length);
        assert_eq!(down.lift, 0.0);
        let [right, left] = ankles(kind, &down).unwrap();
        assert!((right.y.min(left.y) - sole).abs() < 0.03);
    }

    #[test]
    fn the_broodmother_springs_clear_of_the_floor_and_lands_on_her_hind_feet() {
        let kind = EnemyKind::Broodmother;
        let j = joints_of(kind);
        let legs = j.legs.unwrap();
        let sole = legs[0][2].y;
        let length = kind.charge().unwrap().distance;
        // All four feet off the floor through the middle of the leap, the
        // hind ones left behind her and the fore ones ahead...
        let parts = part_transforms(&j, &charging(kind, length * LEAP_SHARE * 0.5));
        for side in [part::RIGHT, part::LEFT] {
            let hind = parts[part::shin(side)].transform_point3(legs[side][2]);
            let fore = parts[part::forearm(side)].transform_point3(j.arms[side][2]);
            assert!(hind.y > sole + 0.1 && fore.y > sole + 0.1, "{hind} {fore}");
            assert!(fore.z < j.arms[side][2].z - 0.1, "{fore}");
            assert!(hind.z > legs[side][2].z + 0.05, "{hind}");
        }
        // ...and down again by the end of it.
        let [right, left] = ankles(kind, &charging(kind, length)).unwrap();
        assert!((right.y.min(left.y) - sole).abs() < 0.03);
    }

    #[test]
    fn the_caves_bosses_feats_are_not_their_blows() {
        // The troll lifts one fist for a blow and both for a slam, and
        // brings both down on the floor.
        let kind = EnemyKind::CaveTroll;
        let j = joints_of(kind);
        let fists = |pose: &Pose| {
            let parts = part_transforms(&j, pose);
            [0, 1].map(|side| parts[part::forearm(side)].transform_point3(j.arms[side][2]))
        };
        let shoulder = j.arms[0][0].y;
        let [right, left] = fists(&drawn_back(kind));
        assert!(right.y > shoulder + 0.15 && left.y < shoulder - 0.3);
        let [right, left] = fists(&worked_up(kind, Feat::Slam));
        assert!(right.y > shoulder + 0.15 && left.y > shoulder + 0.15);
        for fist in fists(&let_go(kind, Feat::Slam)) {
            assert!(fist.y < 0.3 && fist.z < -0.5, "{fist}");
        }
        // The broodmother rears far higher to call than to bite.
        let kind = EnemyKind::Broodmother;
        let j = joints_of(kind);
        let neck = |pose: &Pose| part_transforms(&j, pose)[part::HEAD].transform_point3(j.neck);
        let (bite, call) = (drawn_back(kind), worked_up(kind, Feat::Summons));
        assert!(neck(&call).y > neck(&bite).y + 0.15);
        assert!(call.nod < -0.4 && bite.nod > 0.2);
        assert!(neck(&let_go(kind, Feat::Summons)).y < neck(&stand(kind)).y);
    }

    /// Where the lord's sword point is in `pose`, in model space.
    fn sword_point(pose: &Pose) -> Vec3 {
        let parts = models::build_parts(Model::Lord, false).unwrap();
        let blade = &parts[part::forearm(part::RIGHT)];
        let wrist = joints_of(EnemyKind::Lord).arms[0][2];
        let point = blade
            .vertices
            .iter()
            .filter(|v| v.layer == crate::textures::layer::SKIN_LORD)
            .map(|v| Vec3::from(v.position))
            .max_by(|a, b| a.distance(wrist).total_cmp(&b.distance(wrist)))
            .unwrap();
        part_transforms(&joints_of(EnemyKind::Lord), pose)[part::forearm(part::RIGHT)]
            .transform_point3(point)
    }

    #[test]
    fn the_lord_draws_its_blade_back_low_and_lunges_point_first() {
        let set = sword_point(&braced(EnemyKind::Lord));
        let lunge = sword_point(&charging(EnemyKind::Lord, CHARGE_SHOWN));
        let up = sword_point(&drawn_back(EnemyKind::Lord));
        // Drawn back low, still aimed ahead, never in the floor...
        assert!(set.y > 0.15 && set.y < 0.9, "{set}");
        assert!(set.y < up.y - 0.8, "{set} {up}");
        // ...then thrust out well ahead of it, level, as it goes.
        assert!(lunge.z < set.z - 0.4, "{lunge} {set}");
        assert!(lunge.z < -1.0 && lunge.y > 0.4, "{lunge}");
        for (what, pose) in closing_in(EnemyKind::Lord) {
            assert!(
                sword_point(&pose).y > 0.05,
                "{what}: {}",
                sword_point(&pose)
            );
        }
    }

    #[test]
    fn a_run_strides_longer_and_leans_further_than_a_walk_and_turns_quicker() {
        for kind in [
            EnemyKind::Skeleton,
            EnemyKind::Brute,
            EnemyKind::Lord,
            EnemyKind::Gaoler,
        ] {
            let (w, r) = (walk(kind, TAU / 4.0), run(kind, TAU / 4.0));
            assert!(r.bow + -r.pitch > w.bow - w.pitch + 0.1, "{kind:?}");
            let stats = kind.base();
            assert!(
                run_cadence(kind, stats.run) >= cadence(kind, stats.speed),
                "{kind:?}"
            );
            if kind != EnemyKind::Lord {
                let reach = |p: &Pose| p.legs[0].swing - p.legs[1].swing;
                assert!(reach(&r) > reach(&w) + 0.3, "{kind:?}");
                let [right, left] = ankles(kind, &run(kind, 0.0)).unwrap();
                let [wr, wl] = ankles(kind, &walk(kind, 0.0)).unwrap();
                assert!(
                    right.y - left.y > wr.y - wl.y + 0.02,
                    "{kind:?}: knee not up"
                );
            }
        }
        // The ghoul's lope is already its run.
        assert_eq!(run(EnemyKind::Ghoul, 1.3), walk(EnemyKind::Ghoul, 1.3));
        assert_eq!(
            run_cadence(EnemyKind::Ghoul, 2.5),
            cadence(EnemyKind::Ghoul, 2.5)
        );

        // A running enemy that is moving runs; one at its fighting pace
        // walks; one standing still does neither.
        for kind in KINDS {
            let mut e = enemy(kind, Mind::Chasing);
            // Going the way it faces, which is north.
            e.prev_pos = e.pos + Vec2::new(0.0, 0.02);
            let (time, seed) = (3.0, 2);
            let offset = seed as f32 * 2.4;
            assert_eq!(
                pose_of(&e, time, seed),
                walk(kind, time * cadence(kind, e.stats.speed) + offset)
            );
            e.running = true;
            assert_eq!(
                pose_of(&e, time, seed),
                run(kind, time * run_cadence(kind, e.pace()) + offset)
            );
            e.prev_pos = e.pos;
            assert_eq!(pose_of(&e, time, seed), waiting(kind, time + offset));
        }
    }

    #[test]
    fn a_boss_hurries_home_and_draws_itself_up_as_it_mends() {
        let (time, seed) = (3.0, 2);
        let clock = time + seed as f32 * 2.4;
        for kind in KINDS.into_iter().filter(|k| k.is_boss()) {
            let j = joints_of(kind);
            // The crown of its head, a hand above its neck: it is its head
            // that hangs.
            let crown = j.neck + Vec3::Y * 0.2;
            let head = |pose: &Pose| part_transforms(&j, pose)[part::HEAD].transform_point3(crown);
            let mut e = enemy(kind, Mind::Returning { t: 1.0 });
            // On its way: its run, twice as quick as after a player, and the
            // same whether or not it was running as it turned.
            e.prev_pos = e.pos - Vec2::new(0.0, 0.05);
            let turns = 2.0 * run_cadence(kind, e.stats.run);
            let hurrying = run(kind, time * turns + seed as f32 * 2.4);
            for running in [false, true] {
                e.running = running;
                assert_eq!(pose_of(&e, time, seed), hurrying, "{kind:?}");
            }
            // Home: bowed low at first, higher the more has come back, and
            // as it waits at any other time once it is whole.
            e.prev_pos = e.pos;
            let mut last = 0.0;
            for share in [0.1, 0.6, 0.8, 1.0] {
                e.health = share * e.stats.max_health;
                let pose = pose_of(&e, time, seed);
                let high = head(&pose).y;
                assert!(high > last, "{kind:?} at {share}: {high} after {last}");
                last = high;
                // Never with a hand through the floor.
                let parts = part_transforms(&j, &pose);
                for side in [part::LEFT, part::RIGHT] {
                    let hand = parts[part::forearm(side)].transform_point3(j.arms[side][2]);
                    assert!(hand.y > 0.0, "{kind:?} at {share}: {hand}");
                }
            }
            assert_eq!(pose_of(&e, time, seed), idle(kind, clock));
            // And not to be taken for its warning of a blow or a charge.
            e.health = 0.1 * e.stats.max_health;
            let low = head(&pose_of(&e, time, seed));
            assert!(low.y < head(&stand(kind)).y - 0.02, "{kind:?}");
        }
    }

    // ----- weapons in hand ----------------------------------------------------

    /// Where a skeleton's `weapon` is in `pose`: its grip, and the way its
    /// business end points.
    pub(super) fn weapon_in(weapon: WeaponKind, pose: &Pose) -> (Vec3, Vec3) {
        let (part, grip) = held(EnemyKind::Skeleton, weapon).unwrap();
        let at = part_transforms(&joints_of(EnemyKind::Skeleton), pose)[part] * grip;
        (
            at.transform_point3(Vec3::ZERO),
            at.transform_vector3(Vec3::Y).normalize(),
        )
    }

    fn armed_pose(weapon: WeaponKind, name: &str) -> Pose {
        named(Figure::armed(EnemyKind::Skeleton, Some(weapon)), name).unwrap()
    }

    #[test]
    fn only_a_kind_that_uses_weapons_holds_one() {
        for weapon in WeaponKind::ALL {
            assert!(held(EnemyKind::Skeleton, weapon).is_some());
            for kind in [
                EnemyKind::Ghoul,
                EnemyKind::Bloat,
                EnemyKind::Brute,
                EnemyKind::Lord,
                EnemyKind::Wight,
                EnemyKind::Gaoler,
            ] {
                assert_eq!(held(kind, weapon), None);
                // And it stands just as it would without.
                assert_eq!(
                    named(Figure::armed(kind, Some(weapon)), "stand"),
                    named(kind, "stand")
                );
            }
        }
        assert_eq!(Figure::from(EnemyKind::Skeleton).hold, Hold::Empty);
    }

    #[test]
    fn a_weapon_stays_in_the_hand_through_every_pose() {
        let j = joints_of(EnemyKind::Skeleton);
        for weapon in WeaponKind::ALL {
            let (part, _) = held(EnemyKind::Skeleton, weapon).unwrap();
            let side = if part == part::forearm(part::LEFT) {
                part::LEFT
            } else {
                part::RIGHT
            };
            // What looses a shaft is in the left hand, everything else in
            // the right.
            assert_eq!(
                side == part::LEFT,
                matches!(weapon, WeaponKind::Bow | WeaponKind::Crossbow)
            );
            for name in POSE_NAMES {
                let pose = armed_pose(weapon, name);
                let (grip, way) = weapon_in(weapon, &pose);
                let wrist = part_transforms(&j, &pose)[part].transform_point3(j.arms[side][2]);
                assert!(grip.is_finite() && way.is_finite());
                // A hand's length below the wrist, whatever the arm does.
                let gap = grip.distance(wrist);
                assert!((0.05..0.08).contains(&gap), "{weapon:?} {name}: {gap}");
            }
        }
    }

    #[test]
    fn a_blade_is_carried_low_raised_high_and_brought_down_ahead() {
        for weapon in [
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Greataxe,
        ] {
            let length = 0.4;
            let tip = |name: &str| {
                let (grip, way) = weapon_in(weapon, &armed_pose(weapon, name));
                grip + way * length
            };
            let (rest, back, hit) = (tip("stand"), tip("windup"), tip("strike"));
            // Raised over its head for the warning...
            assert!(back.y > 0.95, "{weapon:?}: {back}");
            assert!(back.y > hit.y + 0.3, "{weapon:?}");
            // (A greataxe is carried with its head up by the shoulder
            // already, and a mace by the ear; the rest hang low.)
            if !matches!(weapon, WeaponKind::Greataxe | WeaponKind::Mace) {
                assert!(back.y > rest.y + 0.2, "{weapon:?}");
            }
            // ...and brought down well out in front (forward is -Z).
            assert!(hit.z < -0.35, "{weapon:?}: {hit}");
            assert!(hit.z < rest.z - 0.1 && hit.z < back.z - 0.2, "{weapon:?}");
            assert!((0.2..0.8).contains(&hit.y), "{weapon:?}: {hit}");
        }
    }

    /// Every pose a skeleton with `weapon` passes through: at rest, on the
    /// move, and all the way through a blow, made either way.
    fn every_moment(weapon: WeaponKind) -> Vec<(String, Pose)> {
        let first = Figure::armed(EnemyKind::Skeleton, Some(weapon));
        let mut poses = closing_in(first);
        // (The feats are a boss's: nothing with a weapon in hand has one.)
        let its_own = POSE_NAMES.iter().take_while(|n| !n.starts_with("slam"));
        for name in its_own.filter(|n| !n.starts_with('d')) {
            poses.push((name.to_string(), named(first, name).unwrap()));
        }
        for i in 0..16 {
            let phase = i as f32 * TAU / 16.0;
            poses.push((format!("walk {phase}"), walk(first, phase)));
        }
        for way in [Way::First, Way::Second] {
            let who = Figure { way, ..first };
            for i in 0..=40 {
                let p = i as f32 / 40.0;
                poses.push((format!("{way:?} {p}"), winding_up(who, stand(who), p)));
                let t = p * SPANNED;
                let after = recovering(who, stand(who), t);
                poses.push((format!("{way:?} {t} after"), after));
            }
        }
        poses
    }

    /// Where every corner of a skeleton's `weapon` is in `pose`.
    pub(super) fn corners(mesh: &[Vec3], weapon: WeaponKind, pose: &Pose) -> Vec<Vec3> {
        let (part, grip) = held(EnemyKind::Skeleton, weapon).unwrap();
        let at = part_transforms(&joints_of(EnemyKind::Skeleton), pose)[part] * grip;
        mesh.iter().map(|&p| at.transform_point3(p)).collect()
    }

    pub(super) fn mesh_of(weapon: WeaponKind) -> Vec<Vec3> {
        let mesh = models::build(weapon.def().model);
        mesh.vertices.iter().map(|v| v.position.into()).collect()
    }

    pub(super) fn highest(points: &[Vec3]) -> f32 {
        points.iter().map(|p| p.y).fold(f32::MIN, f32::max)
    }

    #[test]
    fn no_weapon_goes_through_the_floor_or_is_held_through_the_ceiling() {
        for weapon in WeaponKind::ALL {
            let mesh = mesh_of(weapon);
            for (what, pose) in every_moment(weapon) {
                let points = corners(&mesh, weapon, &pose);
                let low = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                assert!(low > 0.0, "{weapon:?} {what}: {low}");
                // One swung over the top may brush the roof in passing.
                if !POSE_NAMES.contains(&what.as_str()) {
                    continue;
                }
                let high = highest(&points) * ELITE_SCALE;
                assert!(high < 1.5 + 0.03, "{weapon:?} {what}: {high}");
            }
        }
    }

    /// How far a skeleton's free hand is from the haft of `weapon`, which
    /// it is on somewhere between the grip and `up` along it.
    pub(super) fn off_the_haft(weapon: WeaponKind, pose: &Pose, up: f32) -> f32 {
        let j = joints_of(EnemyKind::Skeleton);
        let palm = j.arms[part::LEFT][2] + Vec3::new(0.012, -0.062, -0.002);
        let hand = part_transforms(&j, pose)[part::forearm(part::LEFT)].transform_point3(palm);
        let (grip, way) = weapon_in(weapon, pose);
        let along = (hand - grip).dot(way).clamp(0.0, up * HELD_SCALE);
        hand.distance(grip + way * along)
    }

    #[test]
    fn a_long_haft_has_both_hands_on_it() {
        for (weapon, up) in [
            (WeaponKind::Greataxe, 0.45),
            (WeaponKind::Warhammer, 0.45),
            (WeaponKind::Quarterstaff, 0.6),
            (WeaponKind::Spear, 0.6),
        ] {
            for name in [
                "stand",
                "windup",
                "strike",
                "through",
                "windup-2",
                "strike-2",
                "through-2",
                "walk",
                "run",
            ] {
                let off = off_the_haft(weapon, &armed_pose(weapon, name), up);
                assert!(off < 0.15, "{weapon:?} {name}: {off}");
            }
        }
    }

    /// The business end of a skeleton's `weapon` in `pose`.
    pub(super) fn point_of(weapon: WeaponKind, pose: &Pose) -> Vec3 {
        let (grip, way) = weapon_in(weapon, pose);
        grip + way * models::bounds(weapon.def().model).1.y * HELD_SCALE
    }

    #[test]
    fn a_spear_is_levelled_and_thrust() {
        let weapon = WeaponKind::Spear;
        // Carried with its point up out of the way.
        assert!(weapon_in(weapon, &armed_pose(weapon, "stand")).1.y > 0.4);
        for way in [Way::First, Way::Second] {
            let who = Figure {
                way,
                ..Figure::armed(EnemyKind::Skeleton, Some(weapon))
            };
            let at = |p: f32| winding_up(who, stand(who), p);
            // From fully drawn back to landed the point never leaves the
            // mark, and it goes forward far more than down or across.
            for i in 0..=10 {
                let p = DRAW_BACK + (1.0 - DRAW_BACK) * i as f32 / 10.0;
                let (_, aim) = weapon_in(weapon, &at(p));
                assert!(aim.z < -0.94, "{way:?} {p}: {aim}");
            }
            let gone = point_of(weapon, &at(1.0)) - point_of(weapon, &at(DRAW_BACK));
            assert!(gone.z < -0.4, "{way:?}: {gone}");
            assert!(gone.z < -4.0 * gone.y.abs(), "{way:?}: {gone}");
            assert!(gone.z < -1.2 * gone.x.abs(), "{way:?}: {gone}");
        }
    }

    #[test]
    fn heavier_heads_go_higher_and_the_warhammers_highest() {
        let top = |weapon: WeaponKind| {
            highest(&corners(
                &mesh_of(weapon),
                weapon,
                &armed_pose(weapon, "windup"),
            ))
        };
        let hammer = top(WeaponKind::Warhammer);
        for weapon in [
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Greataxe,
            WeaponKind::Quarterstaff,
            WeaponKind::Spear,
        ] {
            let other = top(weapon);
            assert!(hammer > other + 0.02, "{weapon:?}: {other} to {hammer}");
        }
        // And it comes down straight, onto the lowest mark of any.
        let weapon = WeaponKind::Warhammer;
        let [back, hit, end] =
            ["windup", "strike", "through"].map(|n| point_of(weapon, &armed_pose(weapon, n)));
        assert!(back.y - hit.y > 0.7, "{back} to {hit}");
        assert!((back.x - hit.x).abs() < 0.35, "{back} to {hit}");
        assert!(end.y < 0.25, "{end}");
    }

    #[test]
    fn a_greataxe_and_a_quarterstaff_come_round_from_the_side() {
        for weapon in [WeaponKind::Greataxe, WeaponKind::Quarterstaff] {
            let [back, hit, end] =
                ["windup", "strike", "through"].map(|n| point_of(weapon, &armed_pose(weapon, n)));
            // Out on its right, in front of it, and round on its left.
            assert!(back.x > 0.35 && back.z > 0.2, "{weapon:?}: {back}");
            assert!(hit.x.abs() < 0.2 && hit.z < -0.7, "{weapon:?}: {hit}");
            assert!(end.x < -0.5, "{weapon:?}: {end}");
            assert!((hit.y - end.y).abs() < 0.3, "{weapon:?}: {hit} to {end}");
        }
    }

    #[test]
    fn a_wand_and_a_crossbow_point_at_the_mark_as_they_shoot() {
        let wand = |name: &str| weapon_in(WeaponKind::Wand, &armed_pose(WeaponKind::Wand, name));
        // Up beside its head first, where the light gathers at its tip.
        let (hand, up) = wand("windup");
        assert!(up.y > 0.9 && hand.y > 0.8, "{hand} {up}");
        let (hand, aim) = wand("strike");
        assert!(aim.z < -0.98 && hand.z < -0.4, "{hand} {aim}");

        let bolt = |name: &str| {
            let pose = armed_pose(WeaponKind::Crossbow, name);
            let (part, grip) = held(EnemyKind::Skeleton, WeaponKind::Crossbow).unwrap();
            let at = part_transforms(&joints_of(EnemyKind::Skeleton), &pose)[part] * grip;
            at.transform_vector3(Vec3::NEG_Z).normalize()
        };
        // Levelled from the end of the draw on, its prod level too.
        for name in ["windup", "strike"] {
            assert!(bolt(name).z < -0.98, "{name}: {}", bolt(name));
            let pose = armed_pose(WeaponKind::Crossbow, name);
            assert!(weapon_in(WeaponKind::Crossbow, &pose).1.y > 0.97, "{name}");
        }
        assert!(bolt("stand").y < -0.5, "carried nose down");
        assert!(bolt("through").y < -0.8, "dipped to be spanned");
    }

    #[test]
    fn a_crossbow_is_spanned_and_up_again_before_its_next_shot() {
        let e = enemy(EnemyKind::Skeleton, Mind::Idle).wielding(WeaponKind::Crossbow);
        assert!(SPANNED < e.stats.recover);
        let who = Figure::of(&e);
        let ready = stand(who);
        let up = recovering(who, ready, SPANNED);
        assert!((up.bow - ready.bow).abs() < 1e-4);
        assert!((up.arms[1].bend - ready.arms[1].bend).abs() < 1e-4);
        // The string hand comes up its stock from the prod.
        let j = joints_of(EnemyKind::Skeleton);
        let hand = |t: f32| {
            let pose = recovering(who, ready, t);
            part_transforms(&j, &pose)[part::forearm(part::RIGHT)]
                .transform_point3(j.arms[part::RIGHT][2])
        };
        assert!(hand(HAULED).y > hand(DIPPED).y + 0.07);
    }

    #[test]
    fn every_weapon_that_is_held_its_own_way_looks_it() {
        for (i, a) in WeaponKind::ALL.into_iter().enumerate() {
            for b in WeaponKind::ALL.into_iter().skip(i + 1) {
                assert_ne!(a.def().hold, b.def().hold, "{a:?} {b:?}");
                // Told apart by what the player reads: where the weapon is
                // and which way it points as it is drawn back.
                let [(ga, wa), (gb, wb)] = [a, b].map(|w| weapon_in(w, &armed_pose(w, "windup")));
                let apart = ga.distance(gb) + 0.4 * wa.distance(wb);
                assert!(apart > 0.12, "{a:?} {b:?}: {apart}");
            }
        }
    }

    #[test]
    fn an_enemy_has_one_way_of_striking_for_life() {
        let of = |weapon: WeaponKind, seed: u64| {
            let mut e = enemy(EnemyKind::Skeleton, Mind::WindingUp { t: 0.2 }).wielding(weapon);
            e.loot_seed = seed;
            e
        };
        let (one, other) = (0, 1 << 17);
        for weapon in WeaponKind::ALL {
            // Only the sword and the spear have a second way.
            let two = matches!(weapon, WeaponKind::Sword | WeaponKind::Spear);
            let [a, b] = [one, other].map(|seed| pose_of(&of(weapon, seed), 1.0, 0));
            assert_eq!(a != b, two, "{weapon:?}");
            assert_eq!(
                armed_pose(weapon, "windup") != armed_pose(weapon, "windup-2"),
                two
            );
        }
        // Nothing done to it in the middle of a blow turns it to the other.
        for seed in [one, other] {
            let mut e = of(WeaponKind::Sword, seed);
            let way = Figure::of(&e);
            e.health *= 0.5;
            e.poise = 1.0;
            e.pos.x += 0.3;
            e.yaw = 1.0;
            assert_eq!(Figure::of(&e), way);
            e.mind = Mind::Recovering { t: 0.1 };
            assert_eq!(Figure::of(&e), way);
        }
        // Bare hands know only the one.
        let bare = Figure::from(EnemyKind::Skeleton);
        let second = Figure {
            way: Way::Second,
            ..bare
        };
        assert_eq!(drawn_back(bare), drawn_back(second));
        // Both backhand and forehand are raised to be seen.
        let up = |name: &str| point_of(WeaponKind::Sword, &armed_pose(WeaponKind::Sword, name));
        let (fore, back) = (up("windup"), up("windup-2"));
        assert!(fore.y > 1.1 && back.y > 1.1, "{fore} {back}");
        assert!(fore.x > 0.3 && back.x < -0.2, "{fore} {back}");
    }

    #[test]
    fn a_bow_hangs_level_and_stands_upright_at_full_draw() {
        let (_, rest) = weapon_in(WeaponKind::Bow, &armed_pose(WeaponKind::Bow, "stand"));
        let (grip, drawn) = weapon_in(WeaponKind::Bow, &armed_pose(WeaponKind::Bow, "windup"));
        assert!(rest.y.abs() < 0.6, "carried at the side: {rest}");
        assert!(drawn.y > 0.97, "upright to shoot: {drawn}");
        // Held out ahead at about shoulder height.
        assert!(grip.z < -0.25 && (0.6..0.9).contains(&grip.y), "{grip}");
        // The string hand comes back near the skull.
        let pose = armed_pose(WeaponKind::Bow, "windup");
        let hand = wrist(EnemyKind::Skeleton, &pose);
        assert!(hand.y > 0.7 && hand.z > grip.z + 0.15, "{hand}");
        // Shooting, it does not lunge.
        assert_eq!(armed_pose(WeaponKind::Bow, "strike").advance, 0.0);
    }

    #[test]
    fn a_staff_is_carried_upright_off_the_floor_and_tips_forward_to_cast() {
        let low = models::bounds(Model::Staff).0.y * HELD_SCALE;
        let top = models::bounds(Model::Staff).1.y * HELD_SCALE;
        let (grip, way) = weapon_in(WeaponKind::Staff, &armed_pose(WeaponKind::Staff, "stand"));
        assert!(way.y > 0.97, "{way}");
        assert!(grip.y + low > 0.05, "its butt is in the floor");
        let (raised, _) = weapon_in(WeaponKind::Staff, &armed_pose(WeaponKind::Staff, "windup"));
        assert!(raised.y > grip.y + 0.07);
        // Its head stays under the ceiling, even an elite's.
        assert!((raised.y + top) * ELITE_SCALE < 1.5 + 0.03);
        let (_, cast) = weapon_in(WeaponKind::Staff, &armed_pose(WeaponKind::Staff, "strike"));
        assert!(cast.z < -0.2 && cast.y > 0.8, "{cast}");
    }

    #[test]
    fn an_armed_enemy_is_posed_with_its_weapon_in_every_state() {
        for weapon in WeaponKind::ALL {
            let mut e = enemy(EnemyKind::Skeleton, Mind::Idle).wielding(weapon);
            let bare = enemy(EnemyKind::Skeleton, Mind::Idle);
            // It does not stand as an empty-handed one does.
            assert_ne!(pose_of(&e, 0.0, 0), pose_of(&bare, 0.0, 0), "{weapon:?}");
            for mind in [
                Mind::Idle,
                Mind::Chasing,
                Mind::WindingUp { t: 0.2 },
                Mind::WindingUp { t: 100.0 },
                Mind::Recovering { t: 0.05 },
                Mind::Staggered {
                    t: 0.2,
                    length: 0.5,
                },
                Mind::Dying { t: 0.3 },
            ] {
                e.mind = mind;
                e.prev_pos = e.pos - Vec2::new(0.0, 0.02);
                let (parts, tint) = enemy_parts(&e, 0.5, 12.5, 3);
                assert!(parts.iter().all(|m| m.is_finite()) && tint.is_finite());
            }
            // A draw or a cast is held until the last moment; a blow is
            // well on its way down by then.
            e.mind = Mind::WindingUp {
                t: e.stats.windup * 0.9,
            };
            let late = pose_of(&e, 0.0, 0);
            let who = Figure::of(&e);
            let (from, at) = (drawn_back(who), landed(who));
            let from = point_of(weapon, &from);
            let gone = point_of(weapon, &late).distance(from);
            let all = point_of(weapon, &at).distance(from);
            if who.hold.shoots() {
                assert!(gone < 0.2 * all + 0.01, "{weapon:?}: {gone} of {all}");
            } else {
                assert!(gone > 0.3 * all, "{weapon:?}: {gone} of {all}");
            }
        }
    }
}
