//! Every kind of weapon, and everything that differs from one kind to the
//! next, in one table: [`WeaponKind::def`] gives each kind one
//! [`WeaponDef`] row, and the rest of the game reads its facts from there.
//!
//! To add a kind of weapon: add its variant to [`WeaponKind`] and to
//! [`WeaponKind::ALL`], write its row in [`WeaponKind::def`], and give it
//! what is genuinely new about it: a model to hold (a [`Model`] and its
//! mesh), an icon (in [`crate::inventory_icons`]), a set of moves (in
//! [`crate::moves`]), and a new [`Hold`] or [`Hand`] only if none of those
//! there already fits. The
//! compiler points at each match that has to learn of it.

use std::f32::consts::PI;

use crate::{
    anim::Hold,
    combat::{Arms, Attack, ShotKind, Volley, Weapon},
    items::{AttackKind, Class},
    models::Model,
    moves::{ViewPose, one_handed, two_handed},
    sound::Hand,
};

/// The kind of weapon. Decides its attack kind (spec 4.3) and handedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponKind {
    Sword,
    Axe,
    Mace,
    /// Two-handed.
    Greataxe,
    /// Two-handed, ranged.
    Bow,
    /// Two-handed, magic.
    Staff,
    /// One-handed, magic.
    Wand,
    /// Two-handed, melee: the Monk's.
    Quarterstaff,
    /// Two-handed: the longest reach, a narrow thrust.
    Spear,
    /// Two-handed: the slowest and heaviest blow there is.
    Warhammer,
    /// Two-handed, ranged: a bow for the Ranger, slow to span.
    Crossbow,
    /// One-handed: the quickest blow, the lightest and the shortest.
    Dagger,
}

/// Everything about one kind of weapon that is not the item's own roll.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponDef {
    /// What it is called on the screens: "Sword".
    pub name: &'static str,
    /// The word a save writes for it. It never changes once saves carry
    /// it, whatever becomes of the name.
    pub save_key: &'static str,
    /// Melee, ranged or magic (spec 4.3).
    pub attack: AttackKind,
    /// Whether it leaves no hand for the off-hand slot.
    pub two_handed: bool,
    /// Whether it is a one-handed blade: what a Swashbuckler is quick with
    /// ([`crate::mastery`]). Not an axe or a mace.
    pub blade: bool,
    /// The classes that fight with it: their loot leans to it and the
    /// merchant keeps it for them (spec 4.6).
    pub classes: &'static [Class],
    /// Damage per second of attack time of a common one on the first
    /// floor, at the middle of its range. Two-handers get a little extra
    /// for giving up the off-hand; the bow about a quarter less than a
    /// sword, for fighting from range; magic a little more for costing
    /// mana.
    pub damage_per_second: f32,
    /// How it handles in the player's hand. Its damage is the item's, so
    /// it is 0 here.
    pub handling: Weapon,
    /// How it changes the way an enemy carrying it fights. The heavier the
    /// weapon the harder and further it hits and the longer the blow takes
    /// to come, so the warning grows with the danger.
    pub arms: Arms,
    /// How often an enemy turns up carrying it.
    pub spawn: Spawn,
    /// What the HUD calls a skeleton carrying it, when it sets it apart:
    /// those that shoot are fought differently.
    pub enemy_title: Option<&'static str>,
    /// The model held, and lying in the world.
    pub model: Model,
    /// How an enemy holds it.
    pub hold: Hold,
    /// What it sounds like in the player's hand.
    pub hand: Hand,
    /// How the player's view shows it held.
    pub view: ViewPose,
    /// How far off the model viewer stands from it, in tiles.
    pub preview: f32,
}

/// Spawn weights of a weapon an enemy may carry (see
/// [`crate::combat::enemy_weapon`]), against coming bare-handed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spawn {
    /// Its weight for an ordinary enemy.
    pub ordinary: f32,
    /// Its weight for an elite.
    pub elite: f32,
    /// The first floor it turns up on; 0 for any.
    pub from_depth: u32,
}

impl WeaponKind {
    /// Every kind of weapon, in the order loot and spawns roll them.
    pub const ALL: [WeaponKind; 12] = [
        WeaponKind::Sword,
        WeaponKind::Axe,
        WeaponKind::Mace,
        WeaponKind::Greataxe,
        WeaponKind::Bow,
        WeaponKind::Staff,
        WeaponKind::Wand,
        WeaponKind::Quarterstaff,
        WeaponKind::Spear,
        WeaponKind::Warhammer,
        WeaponKind::Crossbow,
        WeaponKind::Dagger,
    ];

    /// Its row in the table. Each row is a constant the compiler keeps for
    /// the life of the program, so it holds plain values and arithmetic
    /// only: no calls.
    pub const fn def(self) -> &'static WeaponDef {
        match self {
            Self::Sword => &WeaponDef {
                name: "Sword",
                save_key: "sword",
                attack: AttackKind::Melee,
                two_handed: false,
                blade: true,
                classes: &[
                    Class::Barbarian,
                    Class::Apprentice,
                    Class::Swashbuckler,
                    Class::Rogue,
                ],
                damage_per_second: 18.0,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 1.15,
                    half_arc: 50.0 * PI / 180.0,
                    windup: 0.12,
                    recover: 0.33,
                    knockback: 0.22,
                    impact: 10.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.2,
                    reach: 0.75,
                    windup: 1.0,
                    recover: 1.0,
                    half_arc: 55.0,
                    volley: None,
                },
                spawn: Spawn {
                    ordinary: 24.0,
                    elite: 20.0,
                    from_depth: 0,
                },
                enemy_title: None,
                model: Model::Sword,
                hold: Hold::Sword,
                hand: Hand::Light,
                view: ViewPose::Swung(&one_handed::SWORD),
                preview: 0.75,
            },
            // Slower than a sword, and it shoves harder.
            Self::Axe => &WeaponDef {
                name: "Axe",
                save_key: "axe",
                attack: AttackKind::Melee,
                two_handed: false,
                blade: false,
                classes: &[Class::Barbarian, Class::Apprentice],
                damage_per_second: 18.0,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 1.1,
                    half_arc: 50.0 * PI / 180.0,
                    windup: 0.16,
                    recover: 0.4,
                    knockback: 0.28,
                    impact: 12.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.35,
                    reach: 0.7,
                    windup: 1.25,
                    recover: 1.15,
                    half_arc: 55.0,
                    volley: None,
                },
                spawn: Spawn {
                    ordinary: 14.0,
                    elite: 18.0,
                    from_depth: 0,
                },
                enemy_title: None,
                model: Model::Axe,
                hold: Hold::Axe,
                hand: Hand::Hatchet,
                view: ViewPose::Swung(&one_handed::AXE),
                preview: 0.75,
            },
            // Slowest of the one-handers; staggers by sheer weight.
            Self::Mace => &WeaponDef {
                name: "Mace",
                save_key: "mace",
                attack: AttackKind::Melee,
                two_handed: false,
                blade: false,
                classes: &[Class::Barbarian, Class::Apprentice],
                damage_per_second: 18.0,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 1.05,
                    half_arc: 45.0 * PI / 180.0,
                    windup: 0.2,
                    recover: 0.45,
                    knockback: 0.38,
                    impact: 16.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.5,
                    reach: 0.65,
                    windup: 1.5,
                    recover: 1.3,
                    half_arc: 45.0,
                    volley: None,
                },
                spawn: Spawn {
                    ordinary: 9.0,
                    elite: 15.0,
                    from_depth: 0,
                },
                enemy_title: None,
                model: Model::Mace,
                hold: Hold::Mace,
                hand: Hand::Heavy,
                view: ViewPose::Swung(&one_handed::MACE),
                preview: 0.75,
            },
            // Long, wide and ponderous.
            Self::Greataxe => &WeaponDef {
                name: "Greataxe",
                save_key: "greataxe",
                attack: AttackKind::Melee,
                two_handed: true,
                blade: false,
                classes: &[Class::Barbarian],
                damage_per_second: 19.0,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 1.4,
                    half_arc: 70.0 * PI / 180.0,
                    windup: 0.3,
                    recover: 0.6,
                    knockback: 0.45,
                    impact: 22.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.8,
                    reach: 1.0,
                    windup: 2.0,
                    recover: 1.6,
                    half_arc: 70.0,
                    volley: None,
                },
                spawn: Spawn {
                    ordinary: 3.0,
                    elite: 20.0,
                    from_depth: 0,
                },
                enemy_title: None,
                model: Model::Greataxe,
                hold: Hold::Greataxe,
                hand: Hand::Cleaver,
                view: ViewPose::Swung(&two_handed::GREATAXE),
                preview: 1.0,
            },
            Self::Bow => &WeaponDef {
                name: "Bow",
                save_key: "bow",
                attack: AttackKind::Ranged,
                two_handed: true,
                blade: false,
                classes: &[Class::Ranger, Class::Apprentice],
                damage_per_second: 13.0,
                handling: Weapon {
                    attack: Attack::Ranged,
                    damage: 0.0,
                    reach: 1.15,
                    half_arc: 50.0 * PI / 180.0,
                    windup: 0.35,
                    recover: 0.25,
                    knockback: 0.1,
                    impact: 8.0,
                    shot_speed: 16.0,
                    shot_range: 11.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 0.85,
                    reach: 0.0,
                    windup: 2.0,
                    recover: 1.5,
                    half_arc: 20.0,
                    volley: Some(Volley {
                        shot: ShotKind::Arrow,
                        range: 8.0,
                        speed: 11.0,
                        splash: 0.0,
                    }),
                },
                spawn: Spawn {
                    ordinary: 14.0,
                    elite: 12.0,
                    from_depth: 0,
                },
                enemy_title: Some("Skeleton Archer"),
                model: Model::Bow,
                hold: Hold::Bow,
                hand: Hand::Bow,
                view: ViewPose::Bow,
                preview: 1.0,
            },
            // A slow, heavy bolt that bursts.
            Self::Staff => &WeaponDef {
                name: "Staff",
                save_key: "staff",
                attack: AttackKind::Magic,
                two_handed: true,
                blade: false,
                classes: &[Class::Mage, Class::Apprentice, Class::Necromancer],
                damage_per_second: 17.0,
                handling: Weapon {
                    attack: Attack::Magic,
                    damage: 0.0,
                    reach: 1.15,
                    half_arc: 50.0 * PI / 180.0,
                    windup: 0.3,
                    recover: 0.45,
                    knockback: 0.15,
                    impact: 12.0,
                    shot_speed: 9.0,
                    shot_range: 9.0,
                    splash: 1.1,
                    mana_cost: 6.2,
                },
                arms: Arms {
                    damage: 1.2,
                    reach: 0.0,
                    windup: 2.6,
                    recover: 2.0,
                    half_arc: 20.0,
                    volley: Some(Volley {
                        shot: ShotKind::Bolt,
                        range: 8.0,
                        speed: 6.5,
                        splash: 0.9,
                    }),
                },
                // Only from the second floor down.
                spawn: Spawn {
                    ordinary: 3.0,
                    elite: 8.0,
                    from_depth: 2,
                },
                enemy_title: Some("Skeleton Mage"),
                model: Model::Staff,
                hold: Hold::Staff,
                hand: Hand::Staff,
                view: ViewPose::Staff,
                preview: 1.15,
            },
            // A quick, cheap dart; an enemy's is weak, too.
            Self::Wand => &WeaponDef {
                name: "Wand",
                save_key: "wand",
                attack: AttackKind::Magic,
                two_handed: false,
                blade: false,
                classes: &[Class::Mage, Class::Apprentice, Class::Necromancer],
                damage_per_second: 19.0,
                handling: Weapon {
                    attack: Attack::Magic,
                    damage: 0.0,
                    reach: 1.15,
                    half_arc: 50.0 * PI / 180.0,
                    windup: 0.14,
                    recover: 0.26,
                    knockback: 0.05,
                    impact: 5.0,
                    shot_speed: 12.0,
                    shot_range: 8.0,
                    splash: 0.0,
                    mana_cost: 2.8,
                },
                arms: Arms {
                    damage: 0.6,
                    reach: 0.0,
                    windup: 1.5,
                    recover: 1.2,
                    half_arc: 20.0,
                    volley: Some(Volley {
                        shot: ShotKind::Bolt,
                        range: 7.0,
                        speed: 9.0,
                        splash: 0.0,
                    }),
                },
                // Only from the second floor down.
                spawn: Spawn {
                    ordinary: 3.0,
                    elite: 2.0,
                    from_depth: 2,
                },
                enemy_title: Some("Skeleton Mage"),
                model: Model::Wand,
                hold: Hold::Wand,
                hand: Hand::Wand,
                view: ViewPose::Wand,
                preview: 0.55,
            },
            // Quick, long and wide, but light: it keeps a crowd off more
            // than it knocks one down.
            Self::Quarterstaff => &WeaponDef {
                name: "Quarterstaff",
                save_key: "quarterstaff",
                attack: AttackKind::Melee,
                two_handed: true,
                blade: false,
                classes: &[Class::Monk],
                damage_per_second: 19.0,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 1.35,
                    half_arc: 65.0 * PI / 180.0,
                    windup: 0.13,
                    recover: 0.34,
                    knockback: 0.16,
                    impact: 9.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.2,
                    reach: 0.95,
                    windup: 1.0,
                    recover: 1.0,
                    half_arc: 65.0,
                    volley: None,
                },
                // No enemy carries one: it is the Monk's.
                spawn: Spawn {
                    ordinary: 0.0,
                    elite: 0.0,
                    from_depth: 0,
                },
                enemy_title: None,
                model: Model::Quarterstaff,
                hold: Hold::Quarterstaff,
                hand: Hand::Pole,
                view: ViewPose::Swung(&two_handed::QUARTERSTAFF),
                preview: 1.1,
            },
            // The longest reach there is, in a narrow thrust that comes
            // quickly back; it holds a foe off rather than throwing it.
            Self::Spear => &WeaponDef {
                name: "Spear",
                save_key: "spear",
                attack: AttackKind::Melee,
                two_handed: true,
                blade: false,
                classes: &[Class::Barbarian],
                damage_per_second: 19.0,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 1.65,
                    half_arc: 22.0 * PI / 180.0,
                    windup: 0.15,
                    recover: 0.34,
                    knockback: 0.14,
                    impact: 9.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.25,
                    reach: 1.15,
                    windup: 1.2,
                    recover: 0.95,
                    half_arc: 25.0,
                    volley: None,
                },
                spawn: Spawn {
                    ordinary: 6.0,
                    elite: 8.0,
                    from_depth: 0,
                },
                enemy_title: None,
                model: Model::Spear,
                hold: Hold::Spear,
                hand: Hand::Light,
                view: ViewPose::Swung(&two_handed::SPEAR),
                preview: 1.15,
            },
            // The slowest and heaviest: short for a two-hander, and every
            // blow breaks a foe's footing.
            Self::Warhammer => &WeaponDef {
                name: "Warhammer",
                save_key: "warhammer",
                attack: AttackKind::Melee,
                two_handed: true,
                blade: false,
                classes: &[Class::Barbarian],
                // A little less over time than the greataxe, for the poise
                // it breaks; and a blow no heavier than its finisher can bear
                // without felling a ghoul outright.
                damage_per_second: 17.5,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 1.2,
                    half_arc: 55.0 * PI / 180.0,
                    windup: 0.3,
                    recover: 0.7,
                    knockback: 0.6,
                    impact: 30.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 2.0,
                    reach: 0.8,
                    windup: 2.3,
                    recover: 1.8,
                    half_arc: 60.0,
                    volley: None,
                },
                // Only from the second floor down.
                spawn: Spawn {
                    ordinary: 2.0,
                    elite: 14.0,
                    from_depth: 2,
                },
                enemy_title: None,
                model: Model::Warhammer,
                hold: Hold::Warhammer,
                hand: Hand::Heavy,
                view: ViewPose::Swung(&two_handed::WARHAMMER),
                preview: 1.0,
            },
            // Slow to span, its bolt flying faster and further than an
            // arrow and hitting far harder, so it is level with the bow
            // over time.
            Self::Crossbow => &WeaponDef {
                name: "Crossbow",
                save_key: "crossbow",
                attack: AttackKind::Ranged,
                two_handed: true,
                blade: false,
                classes: &[Class::Ranger],
                damage_per_second: 13.0,
                handling: Weapon {
                    attack: Attack::Ranged,
                    damage: 0.0,
                    reach: 1.15,
                    half_arc: 50.0 * PI / 180.0,
                    windup: 0.32,
                    recover: 0.95,
                    knockback: 0.22,
                    impact: 16.0,
                    shot_speed: 24.0,
                    shot_range: 15.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.4,
                    reach: 0.0,
                    windup: 2.4,
                    recover: 2.4,
                    half_arc: 20.0,
                    volley: Some(Volley {
                        shot: ShotKind::Arrow,
                        range: 9.0,
                        speed: 14.0,
                        splash: 0.0,
                    }),
                },
                // Only from the second floor down.
                spawn: Spawn {
                    ordinary: 4.0,
                    elite: 6.0,
                    from_depth: 2,
                },
                enemy_title: Some("Skeleton Crossbowman"),
                model: Model::Crossbow,
                hold: Hold::Crossbow,
                hand: Hand::Bow,
                view: ViewPose::Crossbow,
                preview: 1.0,
            },
            // Three stabs to a sword's two, from a step nearer: a little
            // more damage for standing there, and hardly a shove.
            Self::Dagger => &WeaponDef {
                name: "Dagger",
                save_key: "dagger",
                attack: AttackKind::Melee,
                two_handed: false,
                blade: true,
                classes: &[Class::Rogue],
                damage_per_second: 19.0,
                handling: Weapon {
                    attack: Attack::Melee,
                    damage: 0.0,
                    reach: 0.95,
                    half_arc: 40.0 * PI / 180.0,
                    windup: 0.08,
                    recover: 0.24,
                    knockback: 0.1,
                    impact: 6.0,
                    shot_speed: 0.0,
                    shot_range: 0.0,
                    splash: 0.0,
                    mana_cost: 0.0,
                },
                arms: Arms {
                    damage: 1.0,
                    reach: 0.62,
                    windup: 0.85,
                    recover: 0.75,
                    half_arc: 45.0,
                    volley: None,
                },
                // Only from the second floor down.
                spawn: Spawn {
                    ordinary: 6.0,
                    elite: 4.0,
                    from_depth: 2,
                },
                enemy_title: None,
                model: Model::Dagger,
                hold: Hold::Dagger,
                hand: Hand::Knife,
                view: ViewPose::Swung(&one_handed::DAGGER),
                preview: 0.55,
            },
        }
    }

    pub fn two_handed(self) -> bool {
        self.def().two_handed
    }

    pub fn attack(self) -> AttackKind {
        self.def().attack
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// The weapons `class` fights with, in [`WeaponKind::ALL`]'s order. The
    /// Ranger uses bows only, the crossbow among them (spec 4.6).
    pub fn of_class(class: Class) -> Vec<WeaponKind> {
        Self::ALL
            .into_iter()
            .filter(|k| k.def().classes.contains(&class))
            .collect()
    }

    /// The weapon `class` sets out with: what
    /// [`crate::loot::starting_character`] gives it and the class screen
    /// shows.
    pub fn starting(class: Class) -> WeaponKind {
        class.def().weapon
    }

    /// The kind of weapon whose model is `model`, if it is one.
    pub fn of_model(model: Model) -> Option<WeaponKind> {
        Self::ALL.into_iter().find(|k| k.def().model == model)
    }

    /// The kind of weapon a save writes as `key`.
    pub fn from_save_key(key: &str) -> Option<WeaponKind> {
        Self::ALL.into_iter().find(|k| k.def().save_key == key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_holds_every_kind_once_in_declaration_order() {
        // Each kind and the one declared after it. Exhaustive, so a new
        // kind breaks this until it is linked in where it was declared.
        let next = |k: WeaponKind| match k {
            WeaponKind::Sword => Some(WeaponKind::Axe),
            WeaponKind::Axe => Some(WeaponKind::Mace),
            WeaponKind::Mace => Some(WeaponKind::Greataxe),
            WeaponKind::Greataxe => Some(WeaponKind::Bow),
            WeaponKind::Bow => Some(WeaponKind::Staff),
            WeaponKind::Staff => Some(WeaponKind::Wand),
            WeaponKind::Wand => Some(WeaponKind::Quarterstaff),
            WeaponKind::Quarterstaff => Some(WeaponKind::Spear),
            WeaponKind::Spear => Some(WeaponKind::Warhammer),
            WeaponKind::Warhammer => Some(WeaponKind::Crossbow),
            WeaponKind::Crossbow => Some(WeaponKind::Dagger),
            WeaponKind::Dagger => None,
        };
        let mut declared = vec![WeaponKind::Sword];
        while let Some(k) = declared.last().copied().and_then(next) {
            assert!(!declared.contains(&k), "{k:?} twice");
            declared.push(k);
        }
        assert_eq!(declared, WeaponKind::ALL);
    }

    #[test]
    fn rows_are_whole_and_apart() {
        for (i, k) in WeaponKind::ALL.into_iter().enumerate() {
            let d = k.def();
            assert!(!d.name.is_empty(), "{k:?}");
            // A save key is one lower-case word, and no two share one.
            assert!(
                !d.save_key.is_empty()
                    && d.save_key
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c == '-'),
                "{k:?}"
            );
            for other in &WeaponKind::ALL[i + 1..] {
                assert_ne!(d.save_key, other.def().save_key, "{k:?} {other:?}");
                assert_ne!(d.model, other.def().model, "{k:?} {other:?}");
            }
            assert_eq!(WeaponKind::from_save_key(d.save_key), Some(k));
            assert_eq!(WeaponKind::of_model(d.model), Some(k));
            // Its damage is the item's.
            assert_eq!(d.handling.damage, 0.0, "{k:?}");
            assert_ne!(d.hold, Hold::Empty, "{k:?}");
            assert_ne!(d.hand, Hand::Fists, "{k:?}");
            // Only what shoots is named for it.
            assert_eq!(d.enemy_title.is_some(), d.arms.volley.is_some(), "{k:?}");
        }
    }

    #[test]
    fn save_keys_stay_as_saves_have_them() {
        // Saves already carry these words: a kind keeps its key for good.
        for (k, key) in [
            (WeaponKind::Sword, "sword"),
            (WeaponKind::Axe, "axe"),
            (WeaponKind::Mace, "mace"),
            (WeaponKind::Greataxe, "greataxe"),
            (WeaponKind::Bow, "bow"),
            (WeaponKind::Staff, "staff"),
            (WeaponKind::Wand, "wand"),
            (WeaponKind::Quarterstaff, "quarterstaff"),
            (WeaponKind::Spear, "spear"),
            (WeaponKind::Warhammer, "warhammer"),
            (WeaponKind::Crossbow, "crossbow"),
            (WeaponKind::Dagger, "dagger"),
        ] {
            assert_eq!(k.def().save_key, key);
        }
    }

    #[test]
    fn every_class_starts_with_one_of_its_own_weapons() {
        for class in Class::ALL {
            let own = WeaponKind::of_class(class);
            assert!(!own.is_empty(), "{class:?}");
            assert!(own.contains(&WeaponKind::starting(class)), "{class:?}");
        }
    }
}
