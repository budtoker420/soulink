//! Active skills (spec 4.6): what a class does on a key, for stamina or mana,
//! and then has to wait to do again. Pure game logic.
//!
//! Every skill is one row of [`Skill::def`]: what it is called, which of the
//! [`SLOTS`] it goes in, what it costs, how long before it can be used
//! again, what has to be in hand, and how long it takes. The table is one
//! match with no catch-all, so a skill without a row does not compile.
//!
//! A skill is learned from the trainer like a perk: it is a row of its
//! class's [`crate::training::catalogue`] that names it
//! ([`crate::training::PerkDef::skill`]), and [`crate::training::skills`]
//! says which a character has. What it does in the fight is the fight's own
//! business ([`crate::combat::Fighter::skills`] and what follows from it).

use crate::{
    combat::{Attack, Weapon},
    sigils::Sigil,
};

/// How many skills a character can have ready at once: one to a key.
pub const SLOTS: usize = 2;

/// What the screens call each slot's key (the keys themselves are the
/// world's, [`crate::world::SKILL_KEYS`]).
pub const KEY_NAMES: [&str; SLOTS] = ["Z", "X"];

/// Something a class does on a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Skill {
    /// Barbarian: a swing all the way round.
    Whirl,
    /// Barbarian: a bellow that throws what is near off its footing.
    WarCry,
    /// Ranger: three arrows at once, fanned.
    Volley,
    /// Ranger: one arrow that flies on through what it strikes.
    PiercingShot,
    /// Mage: a blast all round.
    Nova,
    /// Mage: a step through the air.
    Blink,
}

/// What a skill takes as it starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cost {
    Stamina(f32),
    Mana(f32),
}

/// What has to be in hand for a skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Needs {
    /// A melee weapon or bare hands.
    Melee,
    /// A bow.
    Bow,
    /// A staff or a wand.
    Focus,
    /// Whatever is in hand will do.
    Nothing,
}

impl Needs {
    /// Whether `weapon` will do.
    pub fn met_by(self, weapon: &Weapon) -> bool {
        match self {
            Needs::Melee => weapon.attack == Attack::Melee,
            Needs::Bow => weapon.attack == Attack::Ranged,
            Needs::Focus => weapon.attack == Attack::Magic,
            Needs::Nothing => true,
        }
    }

    /// What is wanted, in words that follow "needs": "a bow".
    pub fn words(self) -> &'static str {
        match self {
            Needs::Melee => "a melee weapon",
            Needs::Bow => "a bow",
            Needs::Focus => "a staff or a wand",
            Needs::Nothing => "nothing",
        }
    }
}

/// How long a part of a skill takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Time {
    /// This many times the weapon's own windup (or recovery), so a quick
    /// weapon is quick at it and whatever quickens the weapon quickens it.
    Weapon(f32),
    /// This many seconds, whatever is in hand.
    Fixed(f32),
}

impl Time {
    /// In seconds, with a weapon whose own time for this part is `own`.
    pub fn seconds(self, own: f32) -> f32 {
        match self {
            Time::Weapon(times) => own * times,
            Time::Fixed(seconds) => seconds,
        }
    }
}

/// Everything about a skill but what it does to an enemy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkillDef {
    /// What it is called on the screens: "War Cry".
    pub name: &'static str,
    /// What it does, in a line for the trainer's screen.
    pub description: &'static str,
    /// Which key it goes on: an index into [`KEY_NAMES`].
    pub slot: usize,
    /// What it takes as it starts.
    pub cost: Cost,
    /// Seconds before it can be used again, before Wisdom
    /// ([`crate::derived::cooldown`]).
    pub cooldown: f32,
    /// What has to be in hand.
    pub needs: Needs,
    /// From the key to the moment it takes effect.
    pub windup: Time,
    /// From then until the weapon is free again.
    pub recover: Time,
    /// The picture that stands for it.
    pub sigil: Sigil,
}

/// Why a skill did not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// It was used too lately.
    Cooldown,
    /// Not the stamina for it.
    Stamina,
    /// Not the mana for it.
    Mana,
    /// The wrong thing in hand.
    Weapon,
}

impl Refusal {
    /// A line for the player, about `skill`.
    pub fn message(self, skill: Skill) -> String {
        let def = skill.def();
        match self {
            Refusal::Cooldown => format!("{} is not ready", def.name),
            Refusal::Stamina => format!("Too winded for {}", def.name),
            Refusal::Mana => format!("Not enough mana for {}", def.name),
            Refusal::Weapon => format!("{} needs {}", def.name, def.needs.words()),
        }
    }
}

impl Skill {
    pub const ALL: [Skill; 6] = [
        Skill::Whirl,
        Skill::WarCry,
        Skill::Volley,
        Skill::PiercingShot,
        Skill::Nova,
        Skill::Blink,
    ];

    /// The skill's row.
    pub const fn def(self) -> &'static SkillDef {
        match self {
            Skill::Whirl => &SkillDef {
                name: "Whirl",
                description: "A swing all the way round, at everything in reach.",
                slot: 0,
                cost: Cost::Stamina(30.0),
                cooldown: 8.0,
                needs: Needs::Melee,
                windup: Time::Weapon(1.25),
                recover: Time::Weapon(1.35),
                sigil: Sigil::Whirl,
            },
            Skill::WarCry => &SkillDef {
                name: "War Cry",
                description: "A bellow that throws everything near off its footing.",
                slot: 1,
                cost: Cost::Stamina(20.0),
                cooldown: 20.0,
                needs: Needs::Nothing,
                windup: Time::Fixed(0.25),
                recover: Time::Fixed(0.4),
                sigil: Sigil::WarCry,
            },
            Skill::Volley => &SkillDef {
                name: "Volley",
                description: "Three arrows at once, spread in a fan.",
                slot: 0,
                cost: Cost::Stamina(20.0),
                cooldown: 8.0,
                needs: Needs::Bow,
                windup: Time::Weapon(1.0),
                recover: Time::Weapon(1.0),
                sigil: Sigil::Volley,
            },
            Skill::PiercingShot => &SkillDef {
                name: "Piercing Shot",
                description: "A hard-drawn arrow that flies on through all it strikes.",
                slot: 1,
                cost: Cost::Stamina(25.0),
                cooldown: 12.0,
                needs: Needs::Bow,
                windup: Time::Weapon(1.5),
                recover: Time::Weapon(1.0),
                sigil: Sigil::PiercingShot,
            },
            Skill::Nova => &SkillDef {
                name: "Nova",
                description: "A blast all round that hurts and hurls back what is near.",
                slot: 0,
                cost: Cost::Mana(20.0),
                cooldown: 10.0,
                needs: Needs::Focus,
                windup: Time::Fixed(0.35),
                recover: Time::Fixed(0.45),
                sigil: Sigil::Nova,
            },
            Skill::Blink => &SkillDef {
                name: "Blink",
                description: "A step through the air the way you are moving, stopped only by walls.",
                slot: 1,
                cost: Cost::Mana(14.0),
                cooldown: 10.0,
                needs: Needs::Nothing,
                windup: Time::Fixed(0.0),
                recover: Time::Fixed(0.2),
                sigil: Sigil::Blink,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{FISTS, SWORD},
        items::{Class, WeaponKind},
        training,
    };

    #[test]
    fn every_skill_is_whole() {
        let mut names = std::collections::HashSet::new();
        let mut sigils = std::collections::HashSet::new();
        for skill in Skill::ALL {
            let def = skill.def();
            assert!(names.insert(def.name), "{} twice", def.name);
            assert!(sigils.insert(def.sigil), "{} shares a sigil", def.name);
            assert!(!def.description.is_empty() && def.description.is_ascii());
            assert!(def.slot < SLOTS, "{}", def.name);
            assert!(def.cooldown > 0.0, "{}", def.name);
            match def.cost {
                Cost::Stamina(c) | Cost::Mana(c) => assert!(c > 0.0, "{}", def.name),
            }
            for time in [def.windup, def.recover] {
                assert!(time.seconds(0.4) >= 0.0, "{}", def.name);
            }
            for why in [
                Refusal::Cooldown,
                Refusal::Stamina,
                Refusal::Mana,
                Refusal::Weapon,
            ] {
                assert!(why.message(skill).contains(def.name));
            }
        }
        assert_eq!(names.len(), Skill::ALL.len());
    }

    #[test]
    fn every_class_can_learn_one_skill_for_each_key() {
        let mut taught = Vec::new();
        for class in Class::ALL {
            let mine: Vec<Skill> = training::catalogue(class)
                .iter()
                .filter_map(|d| d.skill)
                .collect();
            for slot in 0..SLOTS {
                let n = mine.iter().filter(|s| s.def().slot == slot).count();
                assert_eq!(n, 1, "{class:?} has {n} skills for {}", KEY_NAMES[slot]);
            }
            taught.extend(mine);
        }
        // Every skill is some class's, and no two classes share one.
        for skill in Skill::ALL {
            assert_eq!(taught.iter().filter(|&&s| s == skill).count(), 1);
        }
    }

    #[test]
    fn a_skill_needs_what_it_says() {
        let bow = Weapon::of(WeaponKind::Bow, 5.0);
        let staff = Weapon::of(WeaponKind::Staff, 5.0);
        let wand = Weapon::of(WeaponKind::Wand, 5.0);
        for (needs, takes) in [
            (Needs::Melee, vec![SWORD, FISTS]),
            (Needs::Bow, vec![bow]),
            (Needs::Focus, vec![staff, wand]),
            (Needs::Nothing, vec![SWORD, FISTS, bow, staff, wand]),
        ] {
            for w in [SWORD, FISTS, bow, staff, wand] {
                assert_eq!(needs.met_by(&w), takes.contains(&w), "{needs:?} {w:?}");
            }
            assert!(!needs.words().is_empty());
        }
        assert_eq!(Time::Weapon(1.5).seconds(0.4), 0.4 * 1.5);
        assert_eq!(Time::Fixed(0.25).seconds(0.4), 0.25);
    }
}
