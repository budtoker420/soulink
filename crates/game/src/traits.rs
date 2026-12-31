//! Traits and starting passives (spec 4.6): what a class may be given for
//! nothing at the start of a run, and what it does in play. Pure game logic.
//!
//! A **trait** is picked on the class screen, one for the run or none
//! ([`Character::run_trait`]). It is free, needs no training, and reshapes
//! how the class plays. Some of them keep a count as the run goes
//! ([`TraitState`]): rage stored, kills stacked, surges taken. The world
//! tells this module what happened ([`on_kill`], [`tick`], [`loose`]) and
//! asks it what that is worth ([`boons`], [`attributes`], [`life_steal`] and
//! the rest); nothing here knows about the world.
//!
//! A **passive** comes with the class itself ([`passive`]). The
//! Barbarian, the Ranger and the Monk have none.
//!
//! The numbers are the class ideas document's drafts, fitted to this game's
//! scale (a point of Vitality is 10 health here), and will be tuned.

use crate::{
    allies::Raising,
    combat::{
        EnemyKind, Rank,
        rules::{Rule, Twist},
    },
    gear::Base,
    items::{Attribute, Attributes, Character, Class, WeaponKind},
    mastery, modifiers,
    relics::Relic,
    sigils::Sigil,
    training::{self, Boons, Effect},
};

/// A trait: one may be picked for a run, from the class's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trait {
    /// Barbarian: kills store rage, loosed for attack speed and life steal.
    Bloodinfused,
    /// Barbarian: kills stack health, pace and attack speed while they last.
    Alexithymia,
    /// Ranger: harder blows on elites and bosses, and a boss's trophy.
    BigGameHunter,
    /// Mage: kills by magic add Wisdom and Intelligence; far less health.
    Powersurge,
    /// Mage: Wisdom gives health; less spell power.
    Believer,
    /// Monk: no weapon, and Strength for every floor completed.
    Ironfist,
    /// Monk: double experience, and no coin found.
    MastersDisciple,
    /// Apprentice: more of every attribute; nothing heavier than leather.
    WellDisciplined,
    /// Apprentice: the weapon it masters is a staff or a wand.
    SpellSpecialization,
    /// Necromancer: some of the raised are elites; so are more of the living.
    Gravelord,
    /// Swashbuckler: a deckhand who fights alongside.
    Captain,
    /// Swashbuckler: a flintlock, and coin for a kill with it.
    Parrrley,
    /// Rogue: treasure for payment and better luck; no coin found.
    Barter,
    /// Rogue: the black market in place of the merchants.
    Thief,
}

// Bloodinfused.

/// The most rage that can be stored.
pub const RAGE_MAX: f32 = 150.0;
/// Rage from slaying an ordinary enemy, an elite, a sub-boss and a boss.
pub const RAGE_KILL: f32 = 15.0;
pub const RAGE_ELITE: f32 = 30.0;
pub const RAGE_SUB_BOSS: f32 = 75.0;
pub const RAGE_BOSS: f32 = 150.0;
/// The least stored rage that can be loosed.
pub const RAGE_MIN: f32 = 30.0;
/// Rage burned each second once loosed: a full store lasts ten seconds.
pub const RAGE_BURN: f32 = 15.0;
/// Attack speed, as a share more, with a full store burning. It falls away
/// as the rage burns down.
pub const FRENZY_SPEED: f32 = 0.4;
/// The share of damage dealt that comes back as health, with a full store
/// burning. It falls away the same.
pub const FRENZY_STEAL: f32 = 0.25;

// Alexithymia.

/// The most kills that stack.
pub const STACK_MAX: u32 = 60;
/// Maximum health each stack is worth, given as health on the spot.
pub const STACK_HEALTH: f32 = 2.0;
/// Every this many stacks quicken the feet by [`STACK_PACE`].
pub const STACKS_PER_PACE: u32 = 10;
pub const STACK_PACE: f32 = 0.04;
/// Every this many stacks quicken the weapon by [`STACK_SPEED`].
pub const STACKS_PER_SPEED: u32 = 20;
pub const STACK_SPEED: f32 = 0.06;
/// Seconds without a kill before the stacks begin to go. (The draft's one
/// second does not last from one room to the next.)
pub const STACK_GRACE: f32 = 6.0;
/// Seconds between one stack going and the next, once they have begun to.
pub const STACK_DECAY: f32 = 1.5;

// Powersurge.

/// Wisdom and Intelligence from each kill by magic.
pub const SURGE_WISDOM: i32 = 2;
pub const SURGE_INTELLIGENCE: i32 = 1;
/// The most kills that count: layers are endless, the surge is not.
pub const SURGE_CAP: u32 = 20;
/// The share of maximum health the trait costs.
pub const SURGE_HEALTH: f32 = 0.6;

// Believer.

/// The Vitality a point of Wisdom is worth, for maximum health alone.
pub const BELIEVER_VITALITY: f32 = 0.7;
/// The share of spell power the trait costs.
pub const BELIEVER_POWER: f32 = 0.4;

// Big Game Hunter.

/// Damage to elites, sub-bosses and bosses, as a share more.
pub const BIG_GAME: f32 = 0.25;

// Ironfist.

/// Strength from each floor completed bare-handed.
pub const IRON_STRENGTH: i32 = 2;
/// The most floors that count: five layers' worth.
pub const IRON_CAP: u32 = 25;

// Master's Disciple.

/// Experience earned, as a share more.
pub const DISCIPLE_XP: f32 = 1.0;
/// Coin found, as a share less: all of it.
pub const DISCIPLE_COIN: f32 = 1.0;

// Putrid Magic.

/// The chance that one slain by the Necromancer's own blow gets up, before
/// any Wisdom.
pub const RAISE_CHANCE: f32 = 0.4;
/// Added to that chance for each point of Wisdom.
pub const RISES_PER_WISDOM: f32 = 0.005;
/// How many times as often a kill rises for one with Legion trained.
pub const LEGION_RISES: f32 = 1.5;
/// The Unburied Crown: how many times as long the raised last.
const CROWN_LIFE: f32 = 2.0;
/// How many stand at once: this many for each point of Intelligence, and
/// never fewer than one.
pub const RAISED_PER_INTELLIGENCE: f32 = 0.2;
/// Seconds one lasts, before any Intelligence.
pub const RAISED_LIFE: f32 = 10.0;
/// Seconds longer one lasts for each point of Intelligence.
pub const RAISED_LIFE_PER_INTELLIGENCE: f32 = 0.5;

// Gravelord.

/// The chance that one that gets up is an elite.
pub const GRAVELORD_ELITE: f32 = 0.25;
/// How much more common elites are among the living, as a share more.
pub const GRAVELORD_FOES: f32 = 0.6;
/// The Intelligence the trait costs.
pub const GRAVELORD_INTELLIGENCE: i32 = 7;

// Well Disciplined.

/// Points added to every attribute.
pub const DISCIPLINE: i32 = 3;

// Spell Specialization. What it takes from steel and string is with the
// rest of what a weapon is worth in practised hands, in `crate::mastery`.

/// Points added to Intelligence and to Wisdom.
pub const SPELL_LEARNING: i32 = 4;

// Barter.

/// Coin found, as a share less: all of it.
pub const BARTER_COIN: f32 = 1.0;
/// Luck with loot, as a share more (see [`loot_luck`]).
pub const BARTER_LUCK: f32 = 1.5;

/// Everything about a trait that is not what it counts: one row each,
/// reached by [`Trait::def`]. What a trait does with its count as the run
/// goes ([`on_kill`], [`tick`], [`boons`], [`gauge`]) is code, and stays
/// with that code.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraitDef {
    pub name: &'static str,
    /// The word a save knows it by: lower-case ASCII, no spaces. Never
    /// changed once shipped, or the files that picked it cannot be read.
    pub key: &'static str,
    /// The class whose trait it is.
    pub class: Class,
    /// What it gives, in a line or two.
    pub gives: &'static str,
    /// What it costs, in a line, if anything.
    pub costs: Option<&'static str>,
    /// The picture that stands for it.
    pub sigil: Sigil,
    /// What it does to the numbers for as long as it is held, whatever it
    /// has counted, as a trained perk would.
    pub effects: &'static [Effect],
    /// The share of the damage dealt that comes back as health with a full
    /// store of rage burning ([`life_steal`]); 0 for a trait that steals
    /// none.
    pub frenzy_steal: f32,
    /// Damage to elites, sub-bosses and bosses, as a share more
    /// ([`big_game`]).
    pub big_game: f32,
    /// The Vitality a point of Wisdom is worth, for maximum health alone
    /// ([`vitality`]).
    pub wisdom_vitality: f32,
    /// Whether a layer's boss leaves a trophy ([`leaves_trophy`]).
    pub trophy: bool,
    /// Whether it forbids taking up a weapon ([`weaponless`]).
    pub weaponless: bool,
    /// All experience earned, as a share more ([`learning`]).
    pub xp: f32,
    /// All coin found, as a share less ([`finds_coin`]); coin from selling
    /// is not found.
    pub coin_lost: f32,
}

impl Trait {
    /// Every trait, in the order the class screen offers them.
    pub const ALL: [Trait; 14] = [
        Trait::Bloodinfused,
        Trait::Alexithymia,
        Trait::BigGameHunter,
        Trait::Powersurge,
        Trait::Believer,
        Trait::Ironfist,
        Trait::MastersDisciple,
        Trait::WellDisciplined,
        Trait::SpellSpecialization,
        Trait::Gravelord,
        Trait::Captain,
        Trait::Parrrley,
        Trait::Barter,
        Trait::Thief,
    ];

    /// Its row: everything about it that is not what it counts.
    pub fn def(self) -> &'static TraitDef {
        match self {
            Self::Bloodinfused => &TraitDef {
                name: "Bloodinfused",
                key: "bloodinfused",
                class: Class::Barbarian,
                gives: "Kills store rage, up to 150. Loosed, it gives attack speed and life steal that fade.",
                costs: None,
                sigil: Sigil::Bloodinfused,
                effects: &[],
                frenzy_steal: FRENZY_STEAL,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Alexithymia => &TraitDef {
                name: "Alexithymia",
                key: "alexithymia",
                class: Class::Barbarian,
                gives: "Each kill stacks 2 health; every ten, 4% pace; every twenty, 6% attack speed.",
                costs: Some("The stacks fall away when the killing stops."),
                sigil: Sigil::Alexithymia,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::BigGameHunter => &TraitDef {
                name: "Big Game Hunter",
                key: "big-game-hunter",
                class: Class::Ranger,
                gives: "25% more damage to elites and bosses. A layer's boss leaves a trophy to wear or sell.",
                costs: None,
                sigil: Sigil::BigGameHunter,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: BIG_GAME,
                wisdom_vitality: 0.0,
                trophy: true,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Powersurge => &TraitDef {
                name: "Powersurge",
                key: "powersurge",
                class: Class::Mage,
                gives: "Each kill by magic adds 2 Wisdom and 1 Intelligence, up to 20 kills.",
                costs: Some("60% less maximum health."),
                sigil: Sigil::Powersurge,
                effects: &[Effect::MaxHealth(-SURGE_HEALTH)],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Believer => &TraitDef {
                name: "Believer",
                key: "believer",
                class: Class::Mage,
                gives: "Each point of Wisdom gives health as 0.7 of Vitality does.",
                costs: Some("40% less spell power."),
                sigil: Sigil::Believer,
                effects: &[Effect::SpellPower(-BELIEVER_POWER)],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: BELIEVER_VITALITY,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Ironfist => &TraitDef {
                name: "Ironfist",
                key: "ironfist",
                class: Class::Monk,
                gives: "Each floor completed bare-handed adds 2 Strength, up to 25 floors.",
                costs: Some("No weapon can be equipped."),
                sigil: Sigil::Ironfist,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: true,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::MastersDisciple => &TraitDef {
                name: "Master's Disciple",
                key: "masters-disciple",
                class: Class::Monk,
                gives: "100% more experience from everything.",
                costs: Some("100% less coin found: only selling pays."),
                sigil: Sigil::MastersDisciple,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: DISCIPLE_XP,
                coin_lost: DISCIPLE_COIN,
            },
            Self::WellDisciplined => &TraitDef {
                name: "Well Disciplined",
                key: "well-disciplined",
                class: Class::Apprentice,
                gives: "3 more points in every attribute.",
                costs: Some("No plate and no mail can be worn."),
                sigil: Sigil::WellDisciplined,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::SpellSpecialization => &TraitDef {
                name: "Spell Specialization",
                key: "spell-specialization",
                class: Class::Apprentice,
                gives: "Specialises in a staff or a wand. 4 more Intelligence and Wisdom.",
                costs: Some("Weapons of steel and string deal 30% less, 30% slower, again."),
                sigil: Sigil::SpellSpecialization,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Gravelord => &TraitDef {
                name: "Gravelord",
                key: "gravelord",
                class: Class::Necromancer,
                gives: "25% of the raised rise as elites.",
                costs: Some("7 less Intelligence, and more elites to face."),
                sigil: Sigil::Gravelord,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Captain => &TraitDef {
                name: "Captain",
                key: "captain",
                class: Class::Swashbuckler,
                gives: "A deckhand fights beside you, and strikes twice when you do.",
                costs: None,
                sigil: Sigil::Captain,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Parrrley => &TraitDef {
                name: "Parrrley",
                key: "parrrley",
                class: Class::Swashbuckler,
                gives: "A flintlock on R, 5.5 seconds to reload. A kill with it pays 40% more coin.",
                costs: None,
                sigil: Sigil::Parrrley,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
            Self::Barter => &TraitDef {
                name: "Barter",
                key: "barter",
                class: Class::Rogue,
                gives: "Merchants take treasure as payment, and luck with loot is 150% better.",
                costs: Some("100% less coin found."),
                sigil: Sigil::Barter,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: BARTER_COIN,
            },
            Self::Thief => &TraitDef {
                name: "Thief",
                key: "thief",
                class: Class::Rogue,
                gives: "A black market trader sells for less, and sells what only a Rogue can use.",
                costs: Some("Honest merchants will not trade, and not every piece is identified."),
                sigil: Sigil::Thief,
                effects: &[],
                frenzy_steal: 0.0,
                big_game: 0.0,
                wisdom_vitality: 0.0,
                trophy: false,
                weaponless: false,
                xp: 0.0,
                coin_lost: 0.0,
            },
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// The class whose trait it is.
    pub fn class(self) -> Class {
        self.def().class
    }

    /// The traits `class` may pick from, in the order they are shown.
    pub fn of(class: Class) -> impl Iterator<Item = Trait> {
        Trait::ALL.into_iter().filter(move |t| t.class() == class)
    }

    /// The trait a save calls `key`.
    pub fn from_key(key: &str) -> Option<Trait> {
        Trait::ALL.into_iter().find(|t| t.def().key == key)
    }

    /// The trait called `name`, however it is cased and whether its words
    /// are run together, spaced or hyphenated ("big-game-hunter").
    pub fn from_name(name: &str) -> Option<Trait> {
        let plain = |s: &str| -> String {
            s.chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_lowercase())
                .collect()
        };
        let wanted = plain(name);
        Trait::ALL.into_iter().find(|t| plain(t.name()) == wanted)
    }

    /// What it gives, in a line or two.
    pub fn gives(self) -> &'static str {
        self.def().gives
    }

    /// What it costs, in a line, if anything.
    pub fn costs(self) -> Option<&'static str> {
        self.def().costs
    }

    /// Whether whoever has it wears nothing heavier than leather
    /// ([`refuses`]).
    pub fn wears_light(self) -> bool {
        self == Trait::WellDisciplined
    }
}

/// What a class has from the start, whatever else is picked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Passive {
    pub name: &'static str,
    /// What it does, in a line or two.
    pub description: &'static str,
    /// The picture that stands for it.
    pub sigil: Sigil,
    /// What it does to the numbers, as a trained perk would.
    pub effects: &'static [Effect],
}

/// The Mage's: decades in a tower. A fifth more of everything magic. What it
/// costs is already in the class's attributes: the Mage's Vitality of 5 is
/// the 12 of someone who trained, less the draft's 7.
pub(crate) const CRACKED_THE_BOOKS: Passive = Passive {
    name: "Cracked the Books",
    description: "20% more mana, spell power and casting speed. The years indoors show in the Vitality.",
    sigil: Sigil::CrackedTheBooks,
    effects: &[
        Effect::MaxMana(0.2),
        Effect::SpellPower(0.2),
        Effect::CastSpeed(0.2),
    ],
};

/// The Apprentice's: one kind of weapon, picked before setting out, that
/// grows harder and quicker with experience, and every other the worse for it.
pub(crate) const WEAPON_SPECIALIZATION: Passive = Passive {
    name: "Weapon Specialization",
    description: "One kind of weapon grows with you. Any other is 40% weaker and slower.",
    sigil: Sigil::WeaponSpecialization,
    effects: &[],
};

/// The Necromancer's: the slain get up again, for a while, on its side.
pub(crate) const PUTRID_MAGIC: Passive = Passive {
    name: "Putrid Magic",
    description: "What you slay may rise and fight for you a while: more often with Wisdom, more at once and for longer with Intelligence.",
    sigil: Sigil::PutridMagic,
    effects: &[],
};

/// The Swashbuckler's: one-handed blades, quicker with experience, each blow
/// that lands running on into the next.
pub(crate) const SEADOG: Passive = Passive {
    name: "Seadog",
    description: "One-handed blades quicken with experience, and a blow that lands chains into the next.",
    sigil: Sigil::Seadog,
    effects: &[],
};

/// The Rogue's: light weapons carry a poison that builds with every hit.
pub(crate) const POISONED_WEAPON: Passive = Passive {
    name: "Poisoned Weapon",
    description: "Light weapons poison for 3 seconds, longer and stronger with every hit.",
    sigil: Sigil::PoisonedWeapon,
    effects: &[],
};

/// The kinds of weapon `class` may specialise in with `run_trait`, the first
/// of them its own unless another is picked: any it fights with for an
/// Apprentice, or only the magic ones with Spell Specialization. None for
/// every other class.
pub fn specialties(class: Class, run_trait: Option<Trait>) -> &'static [WeaponKind] {
    match (class, run_trait) {
        (Class::Apprentice, Some(Trait::SpellSpecialization)) => {
            &[WeaponKind::Staff, WeaponKind::Wand]
        }
        (Class::Apprentice, _) => &[
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Bow,
            WeaponKind::Staff,
            WeaponKind::Wand,
        ],
        _ => &[],
    }
}

/// The passive `class` starts with, if it has one.
pub fn passive(class: Class) -> Option<&'static Passive> {
    class.def().passive
}

/// What a trait has counted up this run. All nothing for a trait that keeps
/// no count, and for no trait.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TraitState {
    /// Bloodinfused: rage stored, 0 to [`RAGE_MAX`].
    pub rage: f32,
    /// Bloodinfused: rage loosed and still burning, 0 to [`RAGE_MAX`].
    pub frenzy: f32,
    /// Alexithymia: kills stacked, 0 to [`STACK_MAX`].
    pub stacks: u32,
    /// Alexithymia: seconds since the last kill, while there are stacks.
    pub since_kill: f32,
    /// Powersurge: kills by magic counted, 0 to [`SURGE_CAP`].
    pub surges: u32,
    /// Ironfist: floors completed bare-handed, 0 to [`IRON_CAP`].
    pub floors: u32,
    /// Parrrley: seconds until the flintlock is loaded again (see
    /// [`crate::flintlock`]). Not saved: a game taken up again finds it
    /// loaded.
    pub reload: f32,
    /// Parrrley: seconds a press of the trait's key still waits for a hand
    /// to be free. Not saved.
    pub trigger: f32,
}

/// The character's trait, if it is one their class has.
fn live(ch: &Character) -> Option<Trait> {
    ch.run_trait.filter(|t| t.class() == ch.class)
}

/// How much of a full store of rage is burning, 0 to 1.
fn frenzy_share(state: &TraitState) -> f32 {
    (state.frenzy / RAGE_MAX).clamp(0.0, 1.0)
}

/// An enemy the player slew, as a trait sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kill {
    pub kind: EnemyKind,
    pub elite: bool,
    /// Whether magic did it: a staff's or a wand's bolt, or its blast.
    pub magic: bool,
    /// Whether it counts where a trait counts kills one by one: always but
    /// for one of a pack, of which about one kill a pack does (see
    /// [`EnemyKind::kill_counts`]).
    pub counts: bool,
}

/// What a kill did for the character's trait.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gain {
    /// The character's numbers moved (maximum health, attributes, pace,
    /// attack speed): the fight must be brought in line with them.
    pub changed: bool,
    /// Health given on the spot, once the fight is in line.
    pub health: f32,
    /// Powersurge: the kill was a surge taken (it added Wisdom and
    /// Intelligence), to be heard.
    pub surged: bool,
}

/// Tells the character's trait that they slew an enemy.
pub fn on_kill(ch: &mut Character, kill: Kill) -> Gain {
    let Some(t) = live(ch) else {
        return Gain::default();
    };
    let state = &mut ch.trait_state;
    match t {
        Trait::Bloodinfused => {
            let rage = match kill.kind.def().rank {
                Rank::Boss => RAGE_BOSS,
                Rank::SubBoss => RAGE_SUB_BOSS,
                Rank::Ordinary if kill.elite => RAGE_ELITE,
                // One of a pack stokes only its share.
                Rank::Ordinary => RAGE_KILL * kill.kind.kill_share(false),
            };
            state.rage = (state.rage + rage).min(RAGE_MAX);
            Gain::default()
        }
        Trait::Alexithymia => {
            // Any kill keeps the stacks standing.
            state.since_kill = 0.0;
            if !kill.counts || state.stacks >= STACK_MAX {
                return Gain::default();
            }
            state.stacks += 1;
            Gain {
                changed: true,
                health: STACK_HEALTH,
                surged: false,
            }
        }
        Trait::Powersurge => {
            if !kill.magic || !kill.counts || state.surges >= SURGE_CAP {
                return Gain::default();
            }
            state.surges += 1;
            Gain {
                changed: true,
                health: 0.0,
                surged: true,
            }
        }
        Trait::BigGameHunter
        | Trait::Believer
        | Trait::Ironfist
        | Trait::MastersDisciple
        | Trait::WellDisciplined
        | Trait::SpellSpecialization
        | Trait::Gravelord
        | Trait::Captain
        | Trait::Parrrley
        | Trait::Barter
        | Trait::Thief => Gain::default(),
    }
}

/// Tells the character's trait that they completed a floor: went down its
/// stairs, or through the portal its boss left. True if the character's
/// numbers moved, and the fight must be brought in line with them.
pub fn on_floor(ch: &mut Character) -> bool {
    let bare = ch
        .inventory
        .equipped(crate::items::Slot::MainHand)
        .is_none();
    match live(ch) {
        Some(Trait::Ironfist) if bare && ch.trait_state.floors < IRON_CAP => {
            ch.trait_state.floors += 1;
            true
        }
        _ => false,
    }
}

/// Runs the trait's clocks on by `dt` seconds of play: loosed rage burns
/// down, and stacks go when the killing has stopped. True if the character's
/// numbers moved, and the fight must be brought in line with them.
pub fn tick(ch: &mut Character, dt: f32) -> bool {
    if !dt.is_finite() || dt <= 0.0 {
        return false;
    }
    let Some(t) = live(ch) else {
        return false;
    };
    let state = &mut ch.trait_state;
    match t {
        Trait::Bloodinfused => {
            if state.frenzy <= 0.0 {
                return false;
            }
            state.frenzy = (state.frenzy - RAGE_BURN * dt).max(0.0);
            true
        }
        Trait::Alexithymia => {
            if state.stacks == 0 {
                state.since_kill = 0.0;
                return false;
            }
            state.since_kill += dt;
            let before = state.stacks;
            while state.stacks > 0 && state.since_kill >= STACK_GRACE {
                state.stacks -= 1;
                state.since_kill -= STACK_DECAY;
            }
            state.stacks != before
        }
        Trait::BigGameHunter
        | Trait::Powersurge
        | Trait::Believer
        | Trait::Ironfist
        | Trait::MastersDisciple
        | Trait::WellDisciplined
        | Trait::SpellSpecialization
        | Trait::Gravelord
        | Trait::Captain
        | Trait::Parrrley
        | Trait::Barter
        | Trait::Thief => false,
    }
}

/// What came of asking the trait to be loosed ([`loose`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loosed {
    /// The stored rage is burning.
    Frenzy,
    /// There is not enough stored to loose.
    TooLittle,
    /// The character's trait is not one that is loosed, or they have none.
    Nothing,
}

impl Loosed {
    /// A line for the player, if there is anything to say.
    pub fn message(self) -> Option<&'static str> {
        match self {
            Loosed::Frenzy => Some("The rage is loosed"),
            Loosed::TooLittle => Some("Not enough rage"),
            Loosed::Nothing => None,
        }
    }
}

/// Looses the character's trait, if it is one that is: Bloodinfused's stored
/// rage starts to burn, on top of any still burning.
pub fn loose(ch: &mut Character) -> Loosed {
    if live(ch) != Some(Trait::Bloodinfused) {
        return Loosed::Nothing;
    }
    let state = &mut ch.trait_state;
    if state.rage < RAGE_MIN {
        return Loosed::TooLittle;
    }
    state.frenzy = (state.frenzy + state.rage).min(RAGE_MAX);
    state.rage = 0.0;
    Loosed::Frenzy
}

/// Everything standing that scales the character's numbers: their trained
/// perks ([`training::boons`]), then the modifiers on what they wear
/// ([`modifiers::worn`]), then their race, then their class's passive, with what it
/// makes of the weapon in hand ([`mastery::practised`]), then the relic they
/// wear and the bargains they have struck, then their trait
/// as it stands now. What the fight and the character sheet go by.
pub fn boons(ch: &Character) -> Boons {
    let mut boons = modifiers::worn(&ch.inventory)
        .into_iter()
        .filter_map(|m| m.kind.effect(m.power))
        .fold(training::boons(ch), Boons::with);
    let race = ch.race.def().effects.iter().copied();
    boons = race.fold(boons, Boons::with);
    if let Some(passive) = passive(ch.class) {
        boons = passive.effects.iter().copied().fold(boons, Boons::with);
    }
    boons = mastery::practised(ch, boons);
    let relic = Relic::worn(&ch.inventory).map_or(&[][..], |r| r.def().effects);
    let struck = ch.bargains.iter().flat_map(|b| b.def().effects);
    boons = relic.iter().chain(struck).copied().fold(boons, Boons::with);
    let Some(t) = live(ch) else {
        return boons;
    };
    boons = t.def().effects.iter().copied().fold(boons, Boons::with);
    // What the trait has counted, for those that count.
    let state = &ch.trait_state;
    match t {
        Trait::Bloodinfused => {
            let speed = 1.0 + FRENZY_SPEED * frenzy_share(state);
            boons.melee_speed *= speed;
            boons.ranged_speed *= speed;
        }
        Trait::Alexithymia => {
            boons.movement *= 1.0 + STACK_PACE * (state.stacks / STACKS_PER_PACE) as f32;
            let speed = 1.0 + STACK_SPEED * (state.stacks / STACKS_PER_SPEED) as f32;
            boons.melee_speed *= speed;
            boons.ranged_speed *= speed;
        }
        Trait::BigGameHunter
        | Trait::Powersurge
        | Trait::Believer
        | Trait::Ironfist
        | Trait::MastersDisciple
        | Trait::WellDisciplined
        | Trait::SpellSpecialization
        | Trait::Gravelord
        | Trait::Captain
        | Trait::Parrrley
        | Trait::Barter
        | Trait::Thief => {}
    }
    boons
}

/// What the character's trait adds to their attributes, on top of their own
/// and their gear's: Powersurge's Wisdom and Intelligence, Ironfist's
/// Strength, Well Disciplined's little of everything and Spell
/// Specialization's Intelligence and Wisdom.
pub fn attributes(ch: &Character) -> Attributes {
    let mut added = Attributes::ZERO;
    if live(ch) == Some(Trait::Powersurge) {
        let surges = ch.trait_state.surges.min(SURGE_CAP) as i32;
        added.set(Attribute::Wisdom, SURGE_WISDOM * surges);
        added.set(Attribute::Intelligence, SURGE_INTELLIGENCE * surges);
    }
    if live(ch) == Some(Trait::Ironfist) {
        let floors = ch.trait_state.floors.min(IRON_CAP) as i32;
        added.set(Attribute::Strength, IRON_STRENGTH * floors);
    }
    if live(ch) == Some(Trait::Gravelord) {
        added.set(Attribute::Intelligence, -GRAVELORD_INTELLIGENCE);
    }
    if live(ch) == Some(Trait::WellDisciplined) {
        for a in Attribute::ALL {
            added.set(a, DISCIPLINE);
        }
    }
    if live(ch) == Some(Trait::SpellSpecialization) {
        added.set(Attribute::Intelligence, SPELL_LEARNING);
        added.set(Attribute::Wisdom, SPELL_LEARNING);
    }
    added
}

/// What the character's kills may bring back to fight for them: a
/// Necromancer's Putrid Magic, some of them elites for a Gravelord.
pub fn raising(ch: &Character) -> Option<Raising> {
    let has = passive(ch.class).is_some_and(|p| p.sigil == Sigil::PutridMagic);
    has.then(|| {
        let points = |a| ch.attributes().get(a).max(0) as f32;
        let mind = points(Attribute::Intelligence);
        let chance = RAISE_CHANCE + points(Attribute::Wisdom) * RISES_PER_WISDOM;
        let lord = live(ch) == Some(Trait::Gravelord);
        let most = ((mind * RAISED_PER_INTELLIGENCE + 1e-3) as usize).max(1);
        let has = |twist| training::rules(ch).any(|(_, rule)| rule == Rule::Twist(twist));
        Raising {
            chance: if has(Twist::Legion) {
                chance * LEGION_RISES
            } else {
                chance
            }
            .min(1.0),
            most: if has(Twist::Champion) {
                1
            } else {
                most + usize::from(has(Twist::Legion))
            },
            life: (RAISED_LIFE
                + mind * RAISED_LIFE_PER_INTELLIGENCE
                + training::boons(ch).raised_life)
                * if has(Twist::Relic(Relic::UnburiedCrown)) {
                    CROWN_LIFE
                } else {
                    1.0
                },
            elite: if lord { GRAVELORD_ELITE } else { 0.0 },
        }
    })
}

/// How much more common elites are for the character, as a share more: a
/// Gravelord angers the powers that be.
pub fn more_elites(ch: &Character) -> f32 {
    match live(ch) {
        Some(Trait::Gravelord) => GRAVELORD_FOES,
        _ => 0.0,
    }
}

/// Whether a deckhand fights beside the character: a Captain's.
pub fn has_deckhand(ch: &Character) -> bool {
    live(ch) == Some(Trait::Captain)
}

/// Whether the character's trait forbids them a weapon: Ironfist's.
pub fn weaponless(ch: &Character) -> bool {
    live(ch).is_some_and(|t| t.def().weaponless)
}

/// Why the character may not equip `item`, if their trait forbids it: a
/// line for the player. Ironfist takes up no weapon, and Well Disciplined
/// puts on no plate and no mail. A shield is carried, not worn, whatever it
/// is made of.
pub fn refuses(ch: &Character, item: &crate::items::Item) -> Option<String> {
    let t = live(ch)?;
    match item.kind {
        crate::items::ItemKind::Weapon { .. } if t.def().weaponless => {
            Some(format!("{} takes up no weapon", t.name()))
        }
        crate::items::ItemKind::Armour { .. } if t.wears_light() => {
            let make = Base::of_item(item)?.def().make?;
            make.is_heavy()
                .then(|| format!("{} wears no {}", t.name(), make.def().name.to_lowercase()))
        }
        _ => None,
    }
}

/// What the character's experience is multiplied by: twice as much for a
/// Master's Disciple, 1 for anyone else.
pub fn learning(ch: &Character) -> f64 {
    1.0 + f64::from(live(ch).map_or(0.0, |t| t.def().xp))
}

/// What of coin found the character keeps, as a multiple: none for a
/// Master's Disciple, all of it for anyone else.
pub fn finds_coin(ch: &Character) -> f64 {
    (1.0 - f64::from(live(ch).map_or(0.0, |t| t.def().coin_lost))).max(0.0)
}

/// Whether the keepers take treasure from the character in place of coin
/// ([`crate::barter`]).
pub fn barters(ch: &Character) -> bool {
    live(ch) == Some(Trait::Barter)
}

/// Whether the honest merchants know the character for a thief and turn
/// them away, and the black market deals with them ([`crate::black_market`]).
pub fn shunned(ch: &Character) -> bool {
    live(ch) == Some(Trait::Thief)
}

/// What luck with loot is multiplied by for one with `run_trait`: two and a
/// half times for one who barters, 1 for anyone else (see
/// [`crate::classes::Wearer::luck`]).
pub fn loot_luck(run_trait: Option<Trait>) -> f32 {
    if run_trait == Some(Trait::Barter) {
        1.0 + BARTER_LUCK
    } else {
        1.0
    }
}

/// Vitality the character has for maximum health alone, on top of their
/// own: a Believer's Wisdom.
pub fn vitality(ch: &Character) -> f32 {
    let share = live(ch).map_or(0.0, |t| t.def().wisdom_vitality);
    if share == 0.0 {
        return 0.0;
    }
    share * ch.attributes().get(Attribute::Wisdom).max(0) as f32
}

/// Maximum health added outright, after everything that scales it:
/// Alexithymia's stacks.
pub fn bonus_health(ch: &Character) -> f32 {
    if live(ch) == Some(Trait::Alexithymia) {
        STACK_HEALTH * ch.trait_state.stacks.min(STACK_MAX) as f32
    } else {
        0.0
    }
}

/// The share of the damage the character deals that comes back to them as
/// health: Bloodinfused's rage, while it burns.
pub fn life_steal(ch: &Character) -> f32 {
    let steal = live(ch).map_or(0.0, |t| t.def().frenzy_steal);
    if steal == 0.0 {
        return 0.0;
    }
    steal * frenzy_share(&ch.trait_state)
}

/// What the character's blows are multiplied by against elites, sub-bosses
/// and bosses: more for a Big Game Hunter, 1 for anyone else.
pub fn big_game(ch: &Character) -> f32 {
    1.0 + live(ch).map_or(0.0, |t| t.def().big_game)
}

/// Whether an enemy of `kind`, slain by the character, leaves them a trophy:
/// a layer's boss does, for a Big Game Hunter.
pub fn leaves_trophy(ch: &Character, kind: EnemyKind) -> bool {
    live(ch).is_some_and(|t| t.def().trophy) && kind.is_boss()
}

/// What the HUD shows of a trait that keeps a count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gauge {
    /// What is counted, in capitals: "RAGE".
    pub label: &'static str,
    /// How full the gauge is, 0 to 1.
    pub fill: f32,
    /// The count itself, to letter beside it.
    pub value: u32,
    /// At work right now (rage burning, stacks held): drawn brighter.
    pub lit: bool,
    /// Enough is stored to loose it with the trait key.
    pub ready: bool,
}

/// The gauge for the character's trait, if it keeps a count.
pub fn gauge(ch: &Character) -> Option<Gauge> {
    let state = &ch.trait_state;
    match live(ch)? {
        Trait::Bloodinfused => {
            // While it burns, the gauge is the fire; otherwise the store.
            let burning = state.frenzy > 0.0;
            let shown = if burning { state.frenzy } else { state.rage };
            Some(Gauge {
                label: "RAGE",
                fill: (shown / RAGE_MAX).clamp(0.0, 1.0),
                value: shown.round() as u32,
                lit: burning,
                ready: state.rage >= RAGE_MIN,
            })
        }
        Trait::Alexithymia => Some(Gauge {
            label: "KILLS",
            // How long the stacks have before the next one goes.
            fill: if state.stacks == 0 {
                0.0
            } else {
                (1.0 - state.since_kill / STACK_GRACE).clamp(0.0, 1.0)
            },
            value: state.stacks,
            lit: state.stacks > 0,
            ready: false,
        }),
        Trait::Powersurge => Some(Gauge {
            label: "SURGE",
            fill: state.surges.min(SURGE_CAP) as f32 / SURGE_CAP as f32,
            value: state.surges.min(SURGE_CAP),
            lit: state.surges > 0,
            ready: false,
        }),
        Trait::Ironfist => Some(Gauge {
            label: "IRON",
            fill: state.floors.min(IRON_CAP) as f32 / IRON_CAP as f32,
            value: state.floors.min(IRON_CAP),
            lit: state.floors > 0,
            ready: false,
        }),
        Trait::BigGameHunter
        | Trait::Believer
        | Trait::MastersDisciple
        | Trait::WellDisciplined
        | Trait::SpellSpecialization
        | Trait::Gravelord
        | Trait::Captain
        | Trait::Barter
        | Trait::Thief => None,
        Trait::Parrrley => Some(crate::flintlock::gauge(state)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{combat::Attack, derived};

    fn with(class: Class, t: Trait) -> Character {
        let mut ch = Character::new("Test", class);
        ch.run_trait = Some(t);
        ch.health = ch.max_health();
        ch.mana = ch.max_mana();
        ch
    }

    fn slew(kind: EnemyKind) -> Kill {
        Kill {
            kind,
            elite: false,
            magic: false,
            counts: true,
        }
    }

    const BY_MAGIC: Kill = Kill {
        kind: EnemyKind::Skeleton,
        elite: false,
        magic: true,
        counts: true,
    };

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn wisdom_raises_more_of_the_slain_and_intelligence_keeps_them_longer() {
        let mut ch = Character::new("Test", Class::Necromancer);
        let start = raising(&ch).unwrap();
        assert!(close(start.chance, 0.47) && close(start.life, 17.5));

        ch.base.set(Attribute::Wisdom, 24);
        let wise = raising(&ch).unwrap();
        assert!(close(wise.chance, start.chance + 0.05));
        assert_eq!((wise.life, wise.most), (start.life, start.most));

        ch.base.set(Attribute::Intelligence, 25);
        let clever = raising(&ch).unwrap();
        assert!(close(clever.life, start.life + 5.0));
        assert_eq!(clever.chance, wise.chance);

        ch.base.set(Attribute::Wisdom, 1000);
        assert_eq!(raising(&ch).unwrap().chance, 1.0);
    }

    #[test]
    fn all_holds_every_trait_once_in_the_order_they_are_declared() {
        // Each trait and the one declared after it. The match has an arm
        // for every trait, so a new one does not build until it is given
        // its place here, and then this fails until it is in `ALL`.
        fn after(t: Option<Trait>) -> Option<Trait> {
            match t {
                None => Some(Trait::Bloodinfused),
                Some(Trait::Bloodinfused) => Some(Trait::Alexithymia),
                Some(Trait::Alexithymia) => Some(Trait::BigGameHunter),
                Some(Trait::BigGameHunter) => Some(Trait::Powersurge),
                Some(Trait::Powersurge) => Some(Trait::Believer),
                Some(Trait::Believer) => Some(Trait::Ironfist),
                Some(Trait::Ironfist) => Some(Trait::MastersDisciple),
                Some(Trait::MastersDisciple) => Some(Trait::WellDisciplined),
                Some(Trait::WellDisciplined) => Some(Trait::SpellSpecialization),
                Some(Trait::SpellSpecialization) => Some(Trait::Gravelord),
                Some(Trait::Gravelord) => Some(Trait::Captain),
                Some(Trait::Captain) => Some(Trait::Parrrley),
                Some(Trait::Parrrley) => Some(Trait::Barter),
                Some(Trait::Barter) => Some(Trait::Thief),
                Some(Trait::Thief) => None,
            }
        }
        let declared: Vec<Trait> =
            std::iter::successors(after(None), |&t| after(Some(t))).collect();
        assert_eq!(declared, Trait::ALL);
    }

    #[test]
    fn every_trait_is_one_class_s_and_whole() {
        // Each class offers its own, in the order of `ALL`, and between
        // them they offer every trait once.
        let mut offered = Vec::new();
        for class in Class::ALL {
            for t in Trait::of(class) {
                assert_eq!(t.class(), class);
                offered.push(t);
            }
        }
        offered.sort_by_key(|t| Trait::ALL.iter().position(|a| a == t));
        assert_eq!(offered, Trait::ALL);
        let mut keys = std::collections::HashSet::new();
        for t in Trait::ALL {
            let def = t.def();
            assert!(!t.name().is_empty() && t.name().is_ascii());
            assert!(!t.gives().is_empty() && t.gives().is_ascii());
            assert!(t.costs().is_none_or(|c| !c.is_empty() && c.is_ascii()));
            // A key is one lower-case word a save can hold, and no other
            // trait's.
            let key = def.key;
            assert!(key.starts_with(|c: char| c.is_ascii_lowercase()), "{key:?}");
            assert!(
                key.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
                "{key:?}"
            );
            assert!(keys.insert(key), "{key:?} twice");
            assert_eq!(Trait::from_key(key), Some(t));
            assert_eq!(Trait::from_name(key), Some(t));
            for share in [def.frenzy_steal, def.big_game, def.wisdom_vitality] {
                assert!(share.is_finite() && share >= 0.0, "{t:?}");
            }
        }
        assert_eq!(Trait::from_key("Believer"), None);
    }

    #[test]
    fn the_words_say_the_numbers() {
        let says = |text: &str, n: f32| {
            let n = (n * 10.0).round() / 10.0;
            text.contains(&format!("{n}"))
        };
        let b = Trait::Bloodinfused.gives();
        assert!(says(b, RAGE_MAX));
        let a = Trait::Alexithymia.gives();
        assert!(says(a, STACK_HEALTH) && says(a, STACK_PACE * 100.0));
        assert!(says(a, STACK_SPEED * 100.0));
        assert!(says(Trait::BigGameHunter.gives(), BIG_GAME * 100.0));
        let p = Trait::Powersurge.gives();
        assert!(says(p, SURGE_WISDOM as f32) && says(p, SURGE_CAP as f32));
        assert!(says(
            Trait::Powersurge.costs().unwrap(),
            SURGE_HEALTH * 100.0
        ));
        assert!(says(Trait::Believer.gives(), BELIEVER_VITALITY));
        assert!(says(
            Trait::Believer.costs().unwrap(),
            BELIEVER_POWER * 100.0
        ));
        let passive = passive(Class::Mage).unwrap();
        assert!(passive.description.contains("20%") && passive.description.is_ascii());
        let i = Trait::Ironfist.gives();
        assert!(says(i, IRON_STRENGTH as f32) && says(i, IRON_CAP as f32));
        let d = Trait::MastersDisciple;
        assert!(says(d.gives(), DISCIPLE_XP * 100.0));
        assert!(says(d.costs().unwrap(), DISCIPLE_COIN * 100.0));
        let f = Trait::Parrrley.gives();
        assert!(says(f, crate::flintlock::RELOAD) && says(f, crate::flintlock::BOUNTY * 100.0));
    }

    #[test]
    fn ironfist_takes_up_no_weapon_and_grows_strong_on_floors_done_bare_handed() {
        let mut ch = with(Class::Monk, Trait::Ironfist);
        assert!(weaponless(&ch));
        let mut ids = crate::items::ItemIds::new();
        let mut rng = crate::rng::Rng::new(3);
        let mut smith = crate::loot::Smith::new(&mut rng, &mut ids, Class::Monk, 1);
        let staff = smith.weapon(
            crate::items::WeaponKind::Quarterstaff,
            crate::items::Rarity::Common,
        );
        let helm = smith.armour(crate::items::Slot::Head, crate::items::Rarity::Common);
        assert_eq!(
            refuses(&ch, &staff).as_deref(),
            Some("Ironfist takes up no weapon")
        );
        assert_eq!(refuses(&ch, &helm), None);
        assert_eq!(gauge(&ch).map(|g| g.value), Some(0));
        // Each floor done adds its Strength, up to its most.
        let strength = ch.attributes().get(Attribute::Strength);
        assert!(on_floor(&mut ch));
        assert!(on_floor(&mut ch));
        assert_eq!(ch.trait_state.floors, 2);
        let grown = ch.attributes().get(Attribute::Strength);
        assert_eq!(grown, strength + 2 * IRON_STRENGTH);
        assert_eq!(gauge(&ch).map(|g| g.value), Some(2));
        ch.trait_state.floors = IRON_CAP;
        assert!(!on_floor(&mut ch));
        assert_eq!(ch.trait_state.floors, IRON_CAP);
        assert_eq!(
            attributes(&ch).get(Attribute::Strength),
            IRON_STRENGTH * IRON_CAP as i32
        );
        // A floor done with a weapon in hand is not done bare-handed.
        let mut armed = with(Class::Monk, Trait::Ironfist);
        let at = armed.inventory.add(staff.clone()).unwrap();
        armed.inventory.equip(at).unwrap();
        assert!(!on_floor(&mut armed));
        // Without the trait, nobody is kept from a weapon or grows so.
        for t in [None, Some(Trait::MastersDisciple)] {
            let mut monk = Character::new("Test", Class::Monk);
            monk.run_trait = t;
            assert!(!weaponless(&monk) && refuses(&monk, &staff).is_none());
            assert!(!on_floor(&mut monk));
            assert_eq!(monk.trait_state, TraitState::default());
        }
        // Nor another class's character given it.
        let mut barbarian = with(Class::Barbarian, Trait::Ironfist);
        assert!(!weaponless(&barbarian) && !on_floor(&mut barbarian));
    }

    #[test]
    fn a_master_s_disciple_learns_twice_as_much_and_finds_no_coin() {
        let disciple = with(Class::Monk, Trait::MastersDisciple);
        assert_eq!((learning(&disciple), finds_coin(&disciple)), (2.0, 0.0));
        assert_eq!(gauge(&disciple), None);
        // It changes no number of the fight's.
        let plain = Character::new("Test", Class::Monk);
        assert_eq!(boons(&disciple), boons(&plain));
        assert_eq!(attributes(&disciple), Attributes::ZERO);
        for t in Trait::ALL
            .into_iter()
            .filter(|&t| t != Trait::MastersDisciple && t != Trait::Barter)
        {
            let ch = with(t.class(), t);
            assert_eq!((learning(&ch), finds_coin(&ch)), (1.0, 1.0), "{t:?}");
        }
        assert_eq!((learning(&plain), finds_coin(&plain)), (1.0, 1.0));
        // Only a Monk is a disciple.
        let ranger = with(Class::Ranger, Trait::MastersDisciple);
        assert_eq!((learning(&ranger), finds_coin(&ranger)), (1.0, 1.0));
    }

    #[test]
    fn a_trait_is_found_by_its_name_however_written() {
        for t in Trait::ALL {
            assert_eq!(Trait::from_name(t.name()), Some(t));
            assert_eq!(Trait::from_name(&t.name().to_uppercase()), Some(t));
        }
        assert_eq!(
            Trait::from_name("big-game-hunter"),
            Some(Trait::BigGameHunter)
        );
        assert_eq!(
            Trait::from_name("biggamehunter"),
            Some(Trait::BigGameHunter)
        );
        assert_eq!(Trait::from_name("steampunk"), None);
        assert_eq!(Trait::from_name(""), None);
    }

    #[test]
    fn no_trait_and_no_passive_change_nothing() {
        for class in [Class::Barbarian, Class::Ranger] {
            let mut ch = Character::new("Test", class);
            assert_eq!(boons(&ch), Boons::NONE);
            assert_eq!(attributes(&ch), Attributes::ZERO);
            assert_eq!((vitality(&ch), bonus_health(&ch)), (0.0, 0.0));
            assert_eq!((life_steal(&ch), big_game(&ch)), (0.0, 1.0));
            assert_eq!(gauge(&ch), None);
            let before = ch.clone();
            assert_eq!(on_kill(&mut ch, BY_MAGIC), Gain::default());
            assert!(!tick(&mut ch, 1.0));
            assert_eq!(loose(&mut ch), Loosed::Nothing);
            assert_eq!(ch, before);
            assert!(!leaves_trophy(&ch, EnemyKind::Lord));
        }
    }

    #[test]
    fn another_class_s_trait_does_nothing() {
        let mut ch = with(Class::Ranger, Trait::Powersurge);
        let plain = Character::new("Test", Class::Ranger);
        assert_eq!(ch.max_health(), plain.max_health());
        assert_eq!(on_kill(&mut ch, BY_MAGIC), Gain::default());
        assert_eq!(ch.trait_state, TraitState::default());
        assert_eq!(gauge(&ch), None);
    }

    #[test]
    fn the_mage_has_cracked_the_books() {
        let mage = Character::new("Test", Class::Mage);
        let b = boons(&mage);
        assert!(close(b.max_mana, 1.2) && close(b.spell_power, 1.2));
        assert!(close(b.cast_speed, 1.2));
        // Nothing else moves, and the perks alone still say nothing.
        assert_eq!(
            Boons {
                max_mana: 1.0,
                spell_power: 1.0,
                cast_speed: 1.0,
                ..b
            },
            Boons::NONE
        );
        assert_eq!(training::boons(&mage), Boons::NONE);
        // 10 + 5 x 15 Intelligence, and a fifth more.
        assert_eq!(mage.max_mana(), 102);
        // The cost is in the attributes already.
        assert_eq!(mage.attributes().get(Attribute::Vitality), 5);
        assert!(passive(Class::Barbarian).is_none() && passive(Class::Ranger).is_none());
    }

    #[test]
    fn bloodinfused_stores_rage_and_burns_it() {
        let mut ch = with(Class::Barbarian, Trait::Bloodinfused);
        assert_eq!(loose(&mut ch), Loosed::TooLittle);
        assert_eq!(on_kill(&mut ch, slew(EnemyKind::Skeleton)), Gain::default());
        assert_eq!(ch.trait_state.rage, RAGE_KILL);
        assert_eq!(loose(&mut ch), Loosed::TooLittle);
        on_kill(
            &mut ch,
            Kill {
                elite: true,
                ..slew(EnemyKind::Ghoul)
            },
        );
        assert_eq!(ch.trait_state.rage, RAGE_KILL + RAGE_ELITE);
        on_kill(&mut ch, slew(EnemyKind::Brute));
        assert_eq!(ch.trait_state.rage, RAGE_KILL + RAGE_ELITE + RAGE_SUB_BOSS);
        // Stored rage changes nothing until it is loosed, and never passes
        // the most there can be.
        assert_eq!(boons(&ch), Boons::NONE);
        assert_eq!(life_steal(&ch), 0.0);
        assert!(!tick(&mut ch, 5.0));
        on_kill(&mut ch, slew(EnemyKind::Lord));
        assert_eq!(ch.trait_state.rage, RAGE_MAX);
        let g = gauge(&ch).unwrap();
        assert!(g.ready && !g.lit && close(g.fill, 1.0) && g.value == 150);

        assert_eq!(loose(&mut ch), Loosed::Frenzy);
        assert_eq!(
            (ch.trait_state.rage, ch.trait_state.frenzy),
            (0.0, RAGE_MAX)
        );
        let b = boons(&ch);
        assert!(close(b.melee_speed, 1.0 + FRENZY_SPEED));
        assert!(close(b.ranged_speed, 1.0 + FRENZY_SPEED));
        assert_eq!(b.cast_speed, 1.0);
        assert!(close(life_steal(&ch), FRENZY_STEAL));
        let g = gauge(&ch).unwrap();
        assert!(g.lit && !g.ready);
        // Half burned, half the good of it.
        assert!(tick(&mut ch, RAGE_MAX / RAGE_BURN / 2.0));
        assert!(close(boons(&ch).melee_speed, 1.0 + FRENZY_SPEED / 2.0));
        assert!(close(life_steal(&ch), FRENZY_STEAL / 2.0));
        // Kills meanwhile go to the store, not the fire.
        on_kill(&mut ch, slew(EnemyKind::Skeleton));
        assert_eq!(ch.trait_state.rage, RAGE_KILL);
        // Burned out.
        assert!(tick(&mut ch, 100.0));
        assert_eq!(ch.trait_state.frenzy, 0.0);
        assert_eq!(boons(&ch), Boons::NONE);
        assert!(!tick(&mut ch, 1.0));
        // Loosing more onto what burns never passes a full store.
        ch.trait_state.rage = RAGE_MAX;
        loose(&mut ch);
        ch.trait_state.rage = RAGE_MAX;
        loose(&mut ch);
        assert_eq!(ch.trait_state.frenzy, RAGE_MAX);
    }

    #[test]
    fn the_frenzy_quickens_the_weapon_in_hand() {
        let mut ch = with(Class::Barbarian, Trait::Bloodinfused);
        let before = derived::weapon(&ch);
        assert_eq!(before.attack, Attack::Melee);
        ch.trait_state.rage = RAGE_MAX;
        loose(&mut ch);
        let after = derived::weapon(&ch);
        assert!(close(after.windup, before.windup / (1.0 + FRENZY_SPEED)));
        assert!(close(after.recover, before.recover / (1.0 + FRENZY_SPEED)));
        assert_eq!(after.damage, before.damage);
    }

    #[test]
    fn alexithymia_stacks_kills_and_lets_them_go() {
        let mut ch = with(Class::Barbarian, Trait::Alexithymia);
        let health = ch.max_health();
        let pace = derived::movement(&ch);
        for n in 1..=STACKS_PER_SPEED {
            let gain = on_kill(&mut ch, slew(EnemyKind::Ghoul));
            assert_eq!(
                gain,
                Gain {
                    changed: true,
                    health: STACK_HEALTH,
                    surged: false,
                }
            );
            assert_eq!(ch.trait_state.stacks, n);
            assert_eq!(ch.max_health(), health + (STACK_HEALTH as u32) * n);
        }
        let b = boons(&ch);
        assert!(close(b.movement, 1.0 + 2.0 * STACK_PACE));
        assert!(close(b.melee_speed, 1.0 + STACK_SPEED));
        assert!(close(
            derived::movement(&ch),
            pace * (1.0 + 2.0 * STACK_PACE)
        ));
        // Nothing goes while the killing is fresh.
        assert!(!tick(&mut ch, STACK_GRACE - 0.1));
        assert_eq!(ch.trait_state.stacks, STACKS_PER_SPEED);
        let g = gauge(&ch).unwrap();
        assert!(g.lit && g.value == STACKS_PER_SPEED && g.fill < 0.1);
        // A kill starts the wait again.
        on_kill(&mut ch, slew(EnemyKind::Ghoul));
        assert!(!tick(&mut ch, STACK_GRACE - 0.1));
        // Then one goes, and another every so often.
        assert!(tick(&mut ch, 0.2));
        assert_eq!(ch.trait_state.stacks, STACKS_PER_SPEED);
        assert!(tick(&mut ch, STACK_DECAY));
        assert_eq!(ch.trait_state.stacks, STACKS_PER_SPEED - 1);
        assert!(close(boons(&ch).melee_speed, 1.0));
        // Left long enough they all go, and the numbers with them.
        assert!(tick(&mut ch, 1000.0));
        assert_eq!(ch.trait_state.stacks, 0);
        assert_eq!(ch.max_health(), health);
        assert_eq!(boons(&ch), Boons::NONE);
        assert!(!tick(&mut ch, 1000.0));
        assert_eq!(ch.trait_state.since_kill, 0.0);
        assert!(!gauge(&ch).unwrap().lit);
    }

    #[test]
    fn alexithymia_stops_at_its_most() {
        let mut ch = with(Class::Barbarian, Trait::Alexithymia);
        for _ in 0..STACK_MAX {
            assert!(on_kill(&mut ch, slew(EnemyKind::Skeleton)).changed);
        }
        ch.trait_state.since_kill = 3.0;
        assert_eq!(on_kill(&mut ch, slew(EnemyKind::Skeleton)), Gain::default());
        assert_eq!(ch.trait_state.stacks, STACK_MAX);
        // But the kill still keeps them.
        assert_eq!(ch.trait_state.since_kill, 0.0);
    }

    #[test]
    fn powersurge_grows_on_kills_by_magic_at_a_cost_in_health() {
        let plain = Character::new("Test", Class::Mage);
        let mut ch = with(Class::Mage, Trait::Powersurge);
        assert_eq!(
            ch.max_health(),
            (plain.max_health() as f32 * (1.0 - SURGE_HEALTH)).round() as u32
        );
        assert_eq!(ch.attributes(), plain.attributes());
        // A kill by hand is nothing to it.
        assert_eq!(on_kill(&mut ch, slew(EnemyKind::Skeleton)), Gain::default());
        assert_eq!(ch.trait_state.surges, 0);
        let power = derived::weapon(&ch).damage;
        let mana = ch.max_mana();
        assert_eq!(
            on_kill(&mut ch, BY_MAGIC),
            Gain {
                changed: true,
                health: 0.0,
                surged: true,
            }
        );
        let (was, now) = (plain.attributes(), ch.attributes());
        assert_eq!(
            now.get(Attribute::Wisdom),
            was.get(Attribute::Wisdom) + SURGE_WISDOM
        );
        assert_eq!(
            now.get(Attribute::Intelligence),
            was.get(Attribute::Intelligence) + SURGE_INTELLIGENCE
        );
        // The character's own attributes are as they were.
        assert_eq!(ch.base, plain.base);
        assert!(ch.max_mana() > mana);
        assert_eq!(
            derived::weapon(&ch).damage,
            power,
            "bare hands are not magic"
        );
        // Only so many count.
        for _ in 0..3 * SURGE_CAP {
            on_kill(&mut ch, BY_MAGIC);
        }
        assert_eq!(ch.trait_state.surges, SURGE_CAP);
        assert_eq!(on_kill(&mut ch, BY_MAGIC), Gain::default());
        assert_eq!(
            ch.attributes().get(Attribute::Wisdom),
            was.get(Attribute::Wisdom) + SURGE_WISDOM * SURGE_CAP as i32
        );
        let g = gauge(&ch).unwrap();
        assert!(close(g.fill, 1.0) && g.value == SURGE_CAP && !g.ready);
        assert!(!tick(&mut ch, 1000.0));
        assert_eq!(ch.trait_state.surges, SURGE_CAP);
    }

    #[test]
    fn a_believer_s_wisdom_is_health_and_their_spells_are_weaker() {
        let plain = Character::new("Test", Class::Mage);
        let ch = with(Class::Mage, Trait::Believer);
        let wisdom = plain.attributes().get(Attribute::Wisdom) as f32;
        let vitality = plain.attributes().get(Attribute::Vitality) as f32;
        assert_eq!(
            ch.max_health(),
            (50.0 + 10.0 * (vitality + BELIEVER_VITALITY * wisdom)).round() as u32
        );
        assert!(ch.max_health() > plain.max_health());
        assert!(close(
            boons(&ch).spell_power,
            boons(&plain).spell_power * (1.0 - BELIEVER_POWER)
        ));
        assert_eq!(ch.max_mana(), plain.max_mana());
        assert_eq!(gauge(&ch), None);
    }

    #[test]
    fn a_pack_stokes_a_trait_as_one_enemy_does() {
        let rat = |counts| Kill {
            kind: EnemyKind::Rat,
            elite: false,
            magic: true,
            counts,
        };
        // Rage by the share: seven rats, two packs' worth, are two kills.
        let mut ch = with(Trait::Bloodinfused.class(), Trait::Bloodinfused);
        for _ in 0..7 {
            on_kill(&mut ch, rat(false));
        }
        assert!(close(ch.trait_state.rage, 2.0 * RAGE_KILL));
        // Whole numbers only for the one that counts.
        let mut ch = with(Trait::Alexithymia.class(), Trait::Alexithymia);
        ch.trait_state.since_kill = 3.0;
        on_kill(&mut ch, rat(false));
        assert_eq!((ch.trait_state.stacks, ch.trait_state.since_kill), (0, 0.0));
        on_kill(&mut ch, rat(true));
        assert_eq!(ch.trait_state.stacks, 1);
        let mut ch = with(Trait::Powersurge.class(), Trait::Powersurge);
        on_kill(&mut ch, rat(false));
        assert_eq!(ch.trait_state.surges, 0);
        on_kill(&mut ch, rat(true));
        assert_eq!(ch.trait_state.surges, 1);
    }

    #[test]
    fn a_big_game_hunter_hits_the_great_harder_and_takes_a_trophy() {
        let ch = with(Class::Ranger, Trait::BigGameHunter);
        assert!(close(big_game(&ch), 1.0 + BIG_GAME));
        assert_eq!(boons(&ch), Boons::NONE);
        assert!(leaves_trophy(&ch, EnemyKind::Lord));
        for kind in [
            EnemyKind::Skeleton,
            EnemyKind::Ghoul,
            EnemyKind::Bloat,
            EnemyKind::Imp,
            EnemyKind::Brute,
            EnemyKind::Gaoler,
        ] {
            assert!(!leaves_trophy(&ch, kind));
        }
        assert_eq!(gauge(&ch), None);
    }

    #[test]
    fn a_tick_of_no_time_is_nothing() {
        let mut ch = with(Class::Barbarian, Trait::Bloodinfused);
        ch.trait_state.frenzy = 50.0;
        for dt in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(!tick(&mut ch, dt));
            assert_eq!(ch.trait_state.frenzy, 50.0);
        }
    }
}

/// Each trait at work in the world: the kills reach it, its key looses it,
/// and what it does reaches the fight.
#[cfg(test)]
mod in_the_world {
    use super::*;
    use crate::{
        combat::{self, Enemy, Event, ShotKind, Stroke},
        derived,
        run::Run,
        save::format::Save,
        world::{TRAIT_KEY, World, slain_by_magic},
    };
    use engine::{InputState, KeyCode, glam::Vec2};

    const DT: f32 = 1.0 / 60.0;

    /// A world playing `class` with `t`, and one of its enemies to stand
    /// more of in front of the player.
    fn world(class: Class, t: Trait) -> (World, Enemy) {
        let mut world = World::with_trait(Run::new(2), class, Some(t));
        let template = world.combat.enemies[0].clone();
        world.combat.enemies.clear();
        world.player.yaw = 0.0;
        (world, template)
    }

    /// Stands an enemy a blow from death right in front of the player, and
    /// attacks until it falls.
    fn slay(world: &mut World, template: &Enemy) {
        let kills = world.kills;
        let mut enemy = template.clone();
        enemy.pos = world.player.pos + Vec2::new(0.0, -0.8);
        enemy.prev_pos = enemy.pos;
        enemy.health = 1.0;
        world.combat.enemies.push(enemy);
        let mut input = InputState::default();
        for i in 0..240 {
            input.key(KeyCode::KeyF, i % 2 == 0);
            world.tick(&input, DT);
            input.end_tick();
            if world.kills > kills {
                break;
            }
        }
        assert_eq!(world.kills, kills + 1, "the enemy still stands");
        // The body goes, and the weapon comes to rest.
        input.key(KeyCode::KeyF, false);
        for _ in 0..90 {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    fn wait(world: &mut World, seconds: f32) {
        let input = InputState::default();
        for _ in 0..(seconds / DT).ceil() as u32 {
            world.tick(&input, DT);
        }
    }

    fn press(world: &mut World, key: KeyCode) {
        let mut input = InputState::default();
        input.key(key, true);
        world.tick(&input, DT);
        input.end_tick();
    }

    #[test]
    fn a_trait_of_another_class_is_left_out() {
        let world = World::with_trait(Run::new(2), Class::Ranger, Some(Trait::Believer));
        assert_eq!(world.character.run_trait, None);
        let plain = World::with_class(Run::new(2), Class::Ranger);
        assert_eq!(world.character, plain.character);
    }

    #[test]
    fn bloodinfused_rage_is_stored_by_kills_and_loosed_on_its_key() {
        let (mut world, enemy) = world(Class::Barbarian, Trait::Bloodinfused);
        let at_rest = world.combat.fighter.weapon;
        slay(&mut world, &enemy);
        assert_eq!(world.character.trait_state.rage, RAGE_KILL);
        // Too little to loose: nothing happens but the telling.
        press(&mut world, TRAIT_KEY);
        assert_eq!(world.notice(), Loosed::TooLittle.message());
        assert_eq!(world.character.trait_state.rage, RAGE_KILL);
        assert_eq!(world.combat.fighter.weapon, at_rest);

        slay(&mut world, &enemy);
        assert_eq!(world.character.trait_state.rage, 2.0 * RAGE_KILL);
        press(&mut world, TRAIT_KEY);
        assert_eq!(world.notice(), Loosed::Frenzy.message());
        let state = world.character.trait_state;
        assert_eq!(state.rage, 0.0);
        assert!(state.frenzy > 0.0 && state.frenzy <= 2.0 * RAGE_KILL);
        let fighter = &world.combat.fighter;
        assert!(fighter.weapon.windup < at_rest.windup);
        assert!(fighter.life_steal > 0.0);
        assert_eq!(fighter.weapon, derived::weapon(&world.character));
        // It burns out, and the weapon is as it was.
        wait(&mut world, 2.0 * RAGE_KILL / RAGE_BURN + 0.5);
        assert_eq!(world.character.trait_state.frenzy, 0.0);
        assert_eq!(world.combat.fighter.weapon, at_rest);
        assert_eq!(world.combat.fighter.life_steal, 0.0);
    }

    #[test]
    fn alexithymia_stacks_reach_the_fight_and_fall_away() {
        let (mut world, enemy) = world(Class::Barbarian, Trait::Alexithymia);
        let health = world.combat.fighter.max_health;
        assert_eq!(world.combat.fighter.health, health);
        slay(&mut world, &enemy);
        slay(&mut world, &enemy);
        assert_eq!(world.character.trait_state.stacks, 2);
        let fighter = &world.combat.fighter;
        assert_eq!(fighter.max_health, health + 2.0 * STACK_HEALTH);
        // The health comes with the room for it.
        assert_eq!(fighter.health, fighter.max_health);
        wait(&mut world, STACK_GRACE + 2.0 * STACK_DECAY);
        assert_eq!(world.character.trait_state.stacks, 0);
        let fighter = &world.combat.fighter;
        assert_eq!((fighter.max_health, fighter.health), (health, health));
    }

    #[test]
    fn powersurge_takes_a_kill_by_the_wand() {
        let (mut world, enemy) = world(Class::Mage, Trait::Powersurge);
        let plain = World::with_class(Run::new(2), Class::Mage);
        let (was, mana) = (world.combat.fighter.weapon, world.combat.fighter.max_mana);
        assert_eq!(was.attack, combat::Attack::Magic);
        assert!(
            (world.combat.fighter.max_health
                - (plain.combat.fighter.max_health * (1.0 - SURGE_HEALTH)).round())
            .abs()
                < 1e-3
        );
        slay(&mut world, &enemy);
        assert_eq!(world.character.trait_state.surges, 1);
        let fighter = &world.combat.fighter;
        assert!(
            fighter.weapon.damage > was.damage,
            "more Wisdom, harder bolts"
        );
        assert!(fighter.weapon.windup < was.windup, "more Intelligence");
        assert!(fighter.max_mana > mana);
        assert_eq!(fighter.weapon, derived::weapon(&world.character));
    }

    #[test]
    fn powersurge_takes_a_kill_by_a_nova() {
        use crate::skills::Skill;
        let (mut world, enemy) = world(Class::Mage, Trait::Powersurge);
        let at = |off: Vec2| Enemy {
            pos: world.player.pos + off,
            prev_pos: world.player.pos + off,
            health: 1.0,
            ..enemy.clone()
        };
        world.combat.enemies = vec![at(Vec2::new(0.0, -0.8)), at(Vec2::new(0.0, 0.8))];
        let fighter = &mut world.combat.fighter;
        fighter.learn([Some(Skill::Nova), None]);
        fighter.mana = fighter.max_mana;
        press(&mut world, crate::world::SKILL_KEYS[0]);
        wait(&mut world, 0.5);
        assert_eq!(world.kills, 2);
        assert_eq!(world.character.trait_state.surges, 2);
    }

    #[test]
    fn only_a_bolt_s_kill_is_by_magic() {
        let died = Event::EnemyDied {
            kind: EnemyKind::Skeleton,
            elite: false,
            pos: Vec2::ZERO,
            loot_seed: 0,
        };
        let struck = Event::Struck {
            kind: EnemyKind::Skeleton,
            pos: Vec2::ZERO,
        };
        let shot = |kind| Event::ShotHit {
            kind,
            pos: Vec2::ZERO,
        };
        let spent = |kind| Event::ShotSpent {
            kind,
            pos: Vec2::ZERO,
        };
        let swing = Event::SwingHit {
            damage: 5.0,
            stroke: Stroke::Light { step: 1 },
        };
        // The blow that dealt it is the next one reported.
        assert!(slain_by_magic(&[struck, died, shot(ShotKind::Bolt)], 1));
        assert!(slain_by_magic(
            &[died, struck, died, spent(ShotKind::Bolt)],
            0
        ));
        assert!(!slain_by_magic(&[struck, died, shot(ShotKind::Arrow)], 1));
        assert!(!slain_by_magic(
            &[struck, died, swing, shot(ShotKind::Bolt)],
            1
        ));
        assert!(!slain_by_magic(&[shot(ShotKind::Bolt), struck, died], 2));
        assert!(!slain_by_magic(&[died], 0));
        assert!(!slain_by_magic(&[], 3));
    }

    #[test]
    fn a_believer_sets_out_with_the_health_and_the_weaker_spells() {
        let (world, _) = world(Class::Mage, Trait::Believer);
        let plain = World::with_class(Run::new(2), Class::Mage);
        let (fighter, was) = (&world.combat.fighter, &plain.combat.fighter);
        assert_eq!(fighter.max_health, world.character.max_health() as f32);
        assert!(fighter.max_health > was.max_health);
        assert_eq!(fighter.health, fighter.max_health);
        assert!((fighter.weapon.damage - was.weapon.damage * (1.0 - BELIEVER_POWER)).abs() < 1e-3);
    }

    #[test]
    fn a_big_game_hunter_s_boss_leaves_a_trophy() {
        // A boss floor.
        let run = Run::at_depth(4, 5);
        let mut hunter = World::with_trait(run, Class::Ranger, Some(Trait::BigGameHunter));
        let mut plain = World::with_class(run, Class::Ranger);
        assert!((hunter.combat.fighter.big_game - (1.0 + BIG_GAME)).abs() < 1e-6);
        assert_eq!(plain.combat.fighter.big_game, 1.0);
        hunter.loot_everything();
        plain.loot_everything();
        assert_eq!(
            hunter.ground.items().len(),
            plain.ground.items().len() + 1,
            "one thing more than the boss had"
        );
    }

    /// Stands the player on the stairs, takes them and waits to arrive.
    fn go_down(world: &mut World) {
        let (x, y) = world.floor.stairs;
        world.player = crate::player::Player::new(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), 0.0);
        world.combat.enemies.clear();
        assert_eq!(world.use_key(), crate::world::Used::Stairs);
        wait(world, crate::world::FADE_TIME + 0.1);
    }

    #[test]
    fn ironfist_sets_out_bare_handed_and_each_floor_down_makes_it_stronger() {
        let (mut monk, _) = world(Class::Monk, Trait::Ironfist);
        let hand = crate::items::Slot::MainHand;
        assert_eq!(monk.character.inventory.equipped(hand), None);
        assert_eq!(monk.held(), None);
        // The Monk without it sets out with its quarterstaff.
        let plain = World::with_class(Run::new(2), Class::Monk);
        assert!(plain.character.inventory.equipped(hand).is_some());
        // Its fists are the Monk's, harder than anyone else's.
        let fists = monk.combat.fighter.weapon;
        assert_eq!(fists.reach, combat::FISTS.reach);
        assert!(fists.damage > 3.0 * combat::FISTS.damage, "{fists:?}");
        let strength = monk.character.attributes().get(Attribute::Strength);
        go_down(&mut monk);
        assert_eq!(monk.run.depth, 2);
        assert_eq!(monk.character.trait_state.floors, 1);
        let now = monk.character.attributes().get(Attribute::Strength);
        assert_eq!(now, strength + IRON_STRENGTH);
        // The fight hits harder for it at once.
        assert!(monk.combat.fighter.weapon.damage > fists.damage);
        assert_eq!(monk.combat.fighter.weapon, derived::weapon(&monk.character));
        // Without the trait, a floor down is only a floor down.
        let (mut disciple, _) = world(Class::Monk, Trait::MastersDisciple);
        go_down(&mut disciple);
        assert_eq!(disciple.character.trait_state.floors, 0);
    }

    #[test]
    fn a_master_s_disciple_earns_twice_the_experience_and_no_coin_but_sells() {
        use crate::{combat::EnemyKind, growth::Deed};
        let deed = Deed::Slew {
            kind: EnemyKind::Skeleton,
            elite: true,
        };
        let (mut disciple, _) = world(Class::Monk, Trait::MastersDisciple);
        let mut plain = World::with_class(Run::new(2), Class::Monk);
        // Neither of a race whose tenth more would be rounded by chance.
        for w in [&mut disciple, &mut plain] {
            w.character.race = crate::races::Race::Elf;
        }
        let (mut xp, mut plain_xp) = (0, 0);
        for key in 0..40 {
            xp += disciple.award(deed, key);
            plain_xp += plain.award(deed, key);
        }
        assert_eq!(xp, 2 * plain_xp);
        assert!(plain.character.currency > 0, "coin is found without it");
        assert_eq!(disciple.character.currency, 0, "and none with it");
        // Coin from selling is not found, and still pays.
        let place = crate::items::Place::Equipped(crate::items::Slot::Chest);
        let mut stock = crate::shop::Stock::default();
        let paid = crate::shop::sell(&mut disciple.character, &mut stock, place).unwrap();
        assert!(paid > 0);
        assert_eq!(disciple.character.currency, paid);
    }

    #[test]
    fn the_trait_and_its_count_are_saved() {
        for (class, t) in [
            (Class::Barbarian, Trait::Bloodinfused),
            (Class::Barbarian, Trait::Alexithymia),
            (Class::Ranger, Trait::BigGameHunter),
            (Class::Mage, Trait::Powersurge),
            (Class::Mage, Trait::Believer),
            (Class::Monk, Trait::Ironfist),
            (Class::Monk, Trait::MastersDisciple),
        ] {
            let (mut world, _) = world(class, t);
            world.character.trait_state = TraitState {
                rage: 45.0,
                frenzy: 30.0,
                stacks: 7,
                since_kill: 2.0,
                surges: 3,
                floors: 4,
                ..TraitState::default()
            };
            world.apply_gear();
            let save = world.to_save(0).expect("the living can be saved");
            let back = Save::parse(&save.to_text()).expect("it reads back");
            assert_eq!(back.character.run_trait, Some(t));
            // What is over in a moment is not kept.
            assert_eq!(
                back.character.trait_state,
                TraitState {
                    frenzy: 0.0,
                    since_kill: 0.0,
                    ..world.character.trait_state
                }
            );
            let resumed = World::from_save(&back);
            assert_eq!(resumed.character.run_trait, Some(t));
            assert_eq!(
                resumed.combat.fighter.max_health,
                resumed.character.max_health() as f32
            );
        }
        // No trait, no word of one.
        let plain = World::with_class(Run::new(2), Class::Mage);
        let text = plain.to_save(0).unwrap().to_text();
        assert!(!text.contains("trait"));
        // Floors are written only once there are some, so a file from
        // before they were counted, three words long, reads as it did.
        {
            let (mut raging, _) = world(Class::Barbarian, Trait::Bloodinfused);
            raging.character.trait_state.rage = 45.0;
            let text = raging.to_save(0).unwrap().to_text();
            assert!(text.contains("\ntrait_state = 45 0 0\n"), "{text}");
            let back = Save::parse(&text).unwrap();
            assert_eq!(back.character.trait_state, raging.character.trait_state);
        }
        {
            let (mut iron, _) = world(Class::Monk, Trait::Ironfist);
            iron.character.trait_state.floors = 6;
            let text = iron.to_save(0).unwrap().to_text();
            assert!(text.contains("\ntrait_state = 0 0 0 6\n"), "{text}");
            let too_many = text.replace("trait_state = 0 0 0 6", "trait_state = 0 0 0 6 1");
            assert!(Save::parse(&too_many).is_err());
        }
        // A trait the class does not have is not read.
        let (world, _) = world(Class::Mage, Trait::Believer);
        let text = world.to_save(0).unwrap().to_text();
        let wrong = text.replace("trait = believer", "trait = bloodinfused");
        assert_ne!(wrong, text);
        assert!(Save::parse(&wrong).is_err());
    }
}
