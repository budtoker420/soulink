//! What a character's numbers are, where each comes from and what it works
//! on as they stand (spec 4.6): pure game logic, for the character screen
//! ([`crate::character_ui`]).
//!
//! A [`Sheet`] is two lists. Its [`Line`]s are the numbers: the six
//! attributes and what the fight makes of them, each with the parts it is
//! made up of, in the order they are applied. Its [`Bonus`]es are everything
//! the character has that moves a number or does something in a fight: the
//! gear worn, the perks trained, the class's passive, the run's trait, the
//! enchants worn and a rest's buff, each with what it gives and what in the
//! kit it works on right now. A part that comes from a bonus says which
//! ([`Part::bonus`]), and a bonus says which numbers it feeds
//! ([`Bonus::stats`]), so the screen can light the one from the other.
//!
//! Nothing here decides anything: every figure is asked of the code the
//! fight itself goes by ([`crate::derived`], [`crate::traits`],
//! [`crate::enchants`], [`crate::mastery`]), so the sheet cannot say one
//! thing and the fight do another.

// Until the game puts the screen up: the seam is laid first.
#![allow(dead_code)]

use crate::{
    items::{Attribute, Character, Rarity},
    rest,
    sigils::Sigil,
};

/// The kind of thing a part of a number, or a bonus, comes from. The screen
/// colours by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    /// What everyone has before anything is added: the rules' own figure.
    Rule,
    /// The class: what it starts with.
    Class,
    /// Levels gained: the points spent.
    Level,
    /// A piece of gear worn, of this rarity.
    Gear(Rarity),
    /// One of the six attributes, at its total.
    Attribute(Attribute),
    /// A perk trained.
    Perk,
    /// The class's passive.
    Passive,
    /// The run's trait.
    Trait,
    /// An enchant worn.
    Enchant,
    /// A rest's buff.
    Rest(rest::Kind),
}

/// Whether a figure is for the better or the worse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    /// Neither: a base, or a plain fact.
    Plain,
    Good,
    Bad,
}

/// The headings the numbers are listed under, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    Attributes,
    /// Health, mana and stamina, and how fast each comes back.
    Vitals,
    /// What the weapon in hand deals and how fast, and how often a skill
    /// is ready.
    Offence,
    /// Armour, the guard and the pace.
    Defence,
    /// What is earned: experience and coin.
    Fortune,
}

impl Group {
    pub const ALL: [Group; 5] = [
        Group::Attributes,
        Group::Vitals,
        Group::Offence,
        Group::Defence,
        Group::Fortune,
    ];

    /// The heading, as the screen letters it.
    pub fn name(self) -> &'static str {
        match self {
            Group::Attributes => "Attributes",
            Group::Vitals => "Vitals",
            Group::Offence => "Offence",
            Group::Defence => "Defence",
            Group::Fortune => "Fortune",
        }
    }
}

/// Which number a [`Line`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stat {
    Attribute(Attribute),
    Health,
    Mana,
    Stamina,
    HealthRegen,
    ManaRegen,
    StaminaRegen,
    /// What a blow of the weapon in hand deals.
    Damage,
    /// How long a blow of it takes, start to finish.
    Speed,
    /// How long a skill is waited for.
    Cooldown,
    Armour,
    /// How much of a blocked blow gets through.
    Guard,
    /// Walking and running speed.
    Pace,
    /// Experience earned.
    Learning,
    /// Coin found.
    Coin,
}

/// One part of what a number is made up of.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub origin: Origin,
    /// What it comes from, by name: "Barbarian", "Points spent",
    /// "Rusted Helm", "Strength 18", "Thick Hide", "Well Rested".
    pub name: String,
    /// What it adds, as it is applied: "15", "+2", "+16%", "6-10".
    pub amount: String,
    pub tone: Tone,
    /// The entry of [`Sheet::bonuses`] it is, if it is one of them.
    pub bonus: Option<usize>,
}

/// Something in the kit that a number or a bonus works on as things stand.
#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    /// What it works on: "Notched Greataxe", "Cleave (Z)", "Health".
    pub what: String,
    /// What it does to it: "14-22 a blow, 12-19 without".
    pub effect: String,
    pub tone: Tone,
}

/// One number of the character's.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub stat: Stat,
    pub group: Group,
    /// "Strength", "Health", "Damage".
    pub label: String,
    /// The number itself, as the list shows it: "18", "230", "9-15",
    /// "0.52 s", "+4%".
    pub value: String,
    /// A few words after the value, if there are any: "turns 31%".
    pub note: Option<String>,
    /// Whether the value stands above or below what it would be with
    /// nothing added.
    pub tone: Tone,
    /// The rest whose buff has raised it, if one has.
    pub rested: Option<rest::Kind>,
    /// What the number is, in a line.
    pub what: String,
    /// What it is made up of, in the order applied. They come to the value.
    pub parts: Vec<Part>,
    /// What in the kit it works on as things stand.
    pub reaches: Vec<Reach>,
}

/// One line on what a bonus gives.
#[derive(Debug, Clone, PartialEq)]
pub struct Gift {
    /// "20% more spell power", "+3 Strength".
    pub text: String,
    pub tone: Tone,
    /// Whether it counts for anything as the character stands: false for
    /// spell power with a sword in hand.
    pub live: bool,
}

/// Something the character has that moves a number or does something in a
/// fight.
#[derive(Debug, Clone, PartialEq)]
pub struct Bonus {
    pub origin: Origin,
    /// "Thick Hide", "Bloodinfused", "Leeching", "Rusted Helm",
    /// "Well Rested".
    pub name: String,
    /// The picture that stands for it, for those that have one: perks, the
    /// passive and the trait.
    pub sigil: Option<Sigil>,
    /// Where it comes from, in a few words: "Perk", "Barbarian's passive",
    /// "Trait", "Worn on the head", "On Notched Greataxe", "Long rest,
    /// 8:12 left".
    pub from: String,
    /// What it gives, line by line.
    pub gives: Vec<Gift>,
    /// The numbers it feeds, for the screen to light.
    pub stats: Vec<Stat>,
    /// What in the kit it works on as things stand.
    pub reaches: Vec<Reach>,
    /// Why none of it counts right now, if none does: "Needs a staff or a
    /// wand in hand".
    pub idle: Option<String>,
}

/// Everything the character screen says of a character.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sheet {
    /// The numbers, grouped ([`Line::group`]) and in the order shown.
    pub lines: Vec<Line>,
    /// The bonuses, in the order shown: gear, perks, the passive, the
    /// trait, enchants, a rest's buff.
    pub bonuses: Vec<Bonus>,
}

impl Sheet {
    /// The sheet of `ch`, facing the floor at `depth`: what the armour worn
    /// is worth is measured against the blows struck there.
    pub fn of(ch: &Character, depth: u32) -> Sheet {
        let _ = depth;
        let mut sheet = Sheet::default();
        // STAND-IN: the attributes alone, plainly. The rest is to come.
        let total = ch.attributes();
        for a in Attribute::ALL {
            let unrested = ch.attributes_unrested().get(a);
            let base = ch.base.get(a);
            let class = ch.class.base_attributes().get(a);
            let mut parts = vec![Part {
                origin: Origin::Class,
                name: ch.class.name().to_string(),
                amount: class.to_string(),
                tone: Tone::Plain,
                bonus: None,
            }];
            if base != class {
                parts.push(Part {
                    origin: Origin::Level,
                    name: "Points spent".to_string(),
                    amount: format!("{:+}", base - class),
                    tone: Tone::Good,
                    bonus: None,
                });
            }
            if unrested != base {
                parts.push(Part {
                    origin: Origin::Gear(Rarity::Common),
                    name: "Gear and trait".to_string(),
                    amount: format!("{:+}", unrested - base),
                    tone: if unrested > base {
                        Tone::Good
                    } else {
                        Tone::Bad
                    },
                    bonus: None,
                });
            }
            sheet.lines.push(Line {
                stat: Stat::Attribute(a),
                group: Group::Attributes,
                label: a.name().to_string(),
                value: total.get(a).to_string(),
                note: None,
                tone: Tone::Plain,
                rested: ch.rests.buff().map(|(kind, _)| kind),
                what: a.governs().to_string(),
                parts,
                reaches: Vec::new(),
            });
        }
        sheet
    }

    /// The line for `stat`, if the sheet has one.
    pub fn line(&self, stat: Stat) -> Option<&Line> {
        self.lines.iter().find(|l| l.stat == stat)
    }

    /// The lines under `group`, in the order shown.
    pub fn group(&self, group: Group) -> impl Iterator<Item = &Line> {
        self.lines.iter().filter(move |l| l.group == group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Class;

    #[test]
    fn a_new_character_has_a_line_for_every_attribute() {
        let ch = Character::new("Test", Class::Barbarian);
        let sheet = Sheet::of(&ch, 1);
        for a in Attribute::ALL {
            let line = sheet.line(Stat::Attribute(a)).expect("a line");
            assert_eq!(line.value, ch.attributes().get(a).to_string());
        }
    }
}
