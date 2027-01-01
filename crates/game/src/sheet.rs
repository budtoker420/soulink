//! What a character's numbers are, where each comes from and what it works
//! on as they stand (spec 4.6): pure game logic, for the character screen
//! ([`crate::character_ui`]).
//!
//! A [`Sheet`] is two lists. Its [`Line`]s are the numbers: the six
//! attributes and what the fight makes of them, each with the parts it is
//! made up of, in the order they are applied. Its [`Bonus`]es are everything
//! the character has that moves a number or does something in a fight: a
//! rest's buff, the run's trait, the class's passive, the perks and skills
//! trained, the gear worn and the modifiers and enchants on it, each with
//! what it gives and what in the kit it works on right now. A part that comes
//! from a bonus says which ([`Part::bonus`]), and a bonus says which numbers
//! it feeds ([`Bonus::stats`]), so the screen can light the one from the
//! other.
//!
//! Nothing here decides anything: every figure is asked of the code the
//! fight itself goes by ([`crate::derived`], [`crate::traits`],
//! [`crate::enchants`], [`crate::mastery`]), so the sheet cannot say one
//! thing and the fight do another. What a bonus works on is found the plain
//! way: the character is reckoned again without it ([`without`]), and
//! whatever comes out different is its doing.

use crate::{
    altars::{Bargain, Lasts},
    bestiary::{self, Rank},
    combat::{
        self, ARROW_COST, Attack, DODGE_COST, EnemyKind, HEALTH_REGEN, HEAVY_COST, HEM_COST,
        MANA_REGEN, MAX_STAMINA, STAMINA_REGEN, Stroke, Weapon,
        rules::{By, Does, If, Rule, Twist, When},
    },
    derived::{self, Derived},
    enchants::{self, Enchant, Unit},
    item_facts,
    items::{
        Attribute, Character, Class, Item, ItemKind, OffHandKind, PerkState, Place, Rarity, Slot,
        WeaponKind,
    },
    mastery,
    modifiers::{self, Modifier},
    player::{RUN_SPEED, WALK_SPEED},
    poison, purse,
    relics::Relic,
    rest,
    sigils::Sigil,
    skills::{Cost, InHand, KEY_NAMES, Needs, Skill},
    training::{self, Effect},
    traits::{self, Trait},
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
    /// A perk or a skill trained.
    Perk,
    /// The class's passive.
    Passive,
    /// Their race.
    Race,
    /// The run's trait.
    Trait,
    /// The relic worn: its rule, and the piece itself.
    Relic,
    /// A bargain struck at an altar.
    Bargain,
    /// A modifier worn.
    Modifier,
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
    /// How much of a blocked blow the guard stops.
    Guard,
    /// Walking and running speed.
    Pace,
    /// Experience earned.
    Learning,
    /// Coin found.
    Coin,
}

impl Stat {
    /// Every number a sheet has a line for, in the order shown.
    pub const ALL: [Stat; 20] = [
        Stat::Attribute(Attribute::Strength),
        Stat::Attribute(Attribute::Vitality),
        Stat::Attribute(Attribute::Agility),
        Stat::Attribute(Attribute::Dexterity),
        Stat::Attribute(Attribute::Intelligence),
        Stat::Attribute(Attribute::Wisdom),
        Stat::Health,
        Stat::Mana,
        Stat::Stamina,
        Stat::HealthRegen,
        Stat::ManaRegen,
        Stat::StaminaRegen,
        Stat::Damage,
        Stat::Speed,
        Stat::Cooldown,
        Stat::Armour,
        Stat::Guard,
        Stat::Pace,
        Stat::Learning,
        Stat::Coin,
    ];

    /// The heading it is listed under.
    pub fn group(self) -> Group {
        match self {
            Stat::Attribute(_) => Group::Attributes,
            Stat::Health
            | Stat::Mana
            | Stat::Stamina
            | Stat::HealthRegen
            | Stat::ManaRegen
            | Stat::StaminaRegen => Group::Vitals,
            Stat::Damage | Stat::Speed | Stat::Cooldown => Group::Offence,
            Stat::Armour | Stat::Guard | Stat::Pace => Group::Defence,
            Stat::Learning | Stat::Coin => Group::Fortune,
        }
    }

    /// What the list calls it.
    pub fn label(self) -> &'static str {
        match self {
            Stat::Attribute(a) => a.name(),
            Stat::Health => "Health",
            Stat::Mana => "Mana",
            Stat::Stamina => "Stamina",
            Stat::HealthRegen => "Health back",
            Stat::ManaRegen => "Mana back",
            Stat::StaminaRegen => "Stamina back",
            Stat::Damage => "Damage",
            Stat::Speed => "Attack time",
            Stat::Cooldown => "Skill wait",
            Stat::Armour => "Armour",
            Stat::Guard => "Guard",
            Stat::Pace => "Pace",
            Stat::Learning => "Experience",
            Stat::Coin => "Coin",
        }
    }

    /// What the number is, in a line.
    fn what(self) -> &'static str {
        match self {
            Stat::Attribute(Attribute::Strength) => {
                "Damage with melee weapons, bows and bare hands: 2% a point from 10."
            }
            Stat::Attribute(Attribute::Vitality) => {
                "10 health a point, and health comes back 3% faster a point from 10."
            }
            Stat::Attribute(Attribute::Agility) => {
                "A point of stamina a point, and 1% of pace and of stamina's return, from 10."
            }
            Stat::Attribute(Attribute::Dexterity) => {
                "Attack speed but for magic: 1% a point from 10. Noticed from 2% nearer a point."
            }
            Stat::Attribute(Attribute::Intelligence) => {
                "5 mana a point, and casting speed with a staff or a wand: 1% a point from 10."
            }
            Stat::Attribute(Attribute::Wisdom) => {
                "Damage with a staff or a wand: 2% a point from 10. Skills wait 1% less a point."
            }
            Stat::Health => "The health you have when whole.",
            Stat::Mana => "The mana you have when full.",
            Stat::Stamina => "The stamina you have when rested.",
            Stat::HealthRegen => "Health that comes back each second, all the time.",
            Stat::ManaRegen => "Mana that comes back each second.",
            Stat::StaminaRegen => {
                "Stamina that comes back each second, once you have stopped spending it."
            }
            Stat::Damage => "What one blow of what is in hand deals, before the enemy's part.",
            Stat::Speed => "How long one blow of what is in hand takes, start to finish.",
            Stat::Cooldown => "How long a skill is waited for, against its own time.",
            Stat::Armour => {
                "Turns a share of every blow that lands or is blocked: more of a light one."
            }
            Stat::Guard => "The share of a blocked blow that the guard stops.",
            Stat::Pace => "How fast you walk and run, against anyone's pace.",
            Stat::Learning => "What experience earned is worth, against its plain worth.",
            Stat::Coin => "What coin found is worth, against its plain worth.",
        }
    }
}

/// One part of what a number is made up of.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub origin: Origin,
    /// What it comes from, by name: "Barbarian", "Points spent",
    /// "Rusted Helm", "Strength 18", "Thick Hide", "Well Rested".
    pub name: String,
    /// What it adds, as it is applied: "15", "+2", "+16%", "6-10". A part
    /// that counts only some of the time says when ("+20% to the
    /// staggered") and is left out of the line's value.
    pub amount: String,
    pub tone: Tone,
    /// The entry of [`Sheet::bonuses`] it is, if it is one of them.
    pub bonus: Option<usize>,
}

/// Something in the kit that a number or a bonus works on as things stand.
#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    /// What it works on: "Notched Greataxe", "Whirl (Z)", "Health".
    pub what: String,
    /// What it does to it: "230, 200 without".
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
    /// "0.52 s", "104%".
    pub value: String,
    /// A few words after the value, if there are any: "turns 31%".
    pub note: Option<String>,
    /// Whether the value stands above or below what it would be with
    /// nothing added, for the numbers that are a share of a plain one.
    pub tone: Tone,
    /// The rest whose buff has moved it, if one has.
    pub rested: Option<rest::Kind>,
    /// What the number is, in a line.
    pub what: String,
    /// What it is made up of, in the order applied. Those that always
    /// count come to the value.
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
    /// The picture that stands for it, for those that have one: perks,
    /// skills, the passive and the trait.
    pub sigil: Option<Sigil>,
    /// The slot it is worn in, for a piece of gear: where the screen finds
    /// its picture.
    pub slot: Option<Slot>,
    /// Where it comes from, in a few words: "Perk", "Skill on Z",
    /// "Mage's passive", "Trait", "Worn on the head", "On Notched
    /// Greataxe", "Long rest, 8:12 left".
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
    /// The numbers, grouped ([`Line::group`]) and in the order shown
    /// ([`Stat::ALL`]).
    pub lines: Vec<Line>,
    /// The bonuses, in the order shown: a rest's buff, the trait, the
    /// passive, perks and skills, gear, modifiers, enchants.
    pub bonuses: Vec<Bonus>,
}

impl Sheet {
    /// The sheet of `ch`, facing the floor at `depth`: what the armour worn
    /// is worth is measured against the blows struck there.
    pub fn of(ch: &Character, depth: u32) -> Sheet {
        let (mut bonuses, keys) = bonuses(ch);
        let now = Figures::of(ch);
        let reckoned = reckon(ch, depth, &keys);
        // A part as a reach tells it: what it adds, and for one that always
        // counts what the number comes to with it.
        let told = |r: &Reckoned, at: usize| {
            let part = &r.line.parts[at];
            Reach {
                what: r.line.label.clone(),
                effect: if r.sometimes.contains(&at) {
                    part.amount.clone()
                } else {
                    format!("{}, {} in all", part.amount, r.line.value)
                },
                tone: part.tone,
            }
        };
        let parts_of = |pick: &dyn Fn(&Part) -> bool| -> Vec<Reach> {
            reckoned
                .iter()
                .flat_map(|r| {
                    (0..r.line.parts.len())
                        .filter(|&at| pick(&r.line.parts[at]))
                        .map(move |at| told(r, at))
                })
                .collect()
        };
        let mut rested = Vec::new();
        // What each bonus works on: whatever comes out different without it.
        for (i, key) in keys.iter().enumerate() {
            let less = without(ch, *key).map(|less| Figures::of(&less));
            let changed: Vec<Change> = match &less {
                Some(less) => now.changes(less),
                None => Vec::new(),
            };
            let direct = |stat: Stat| {
                reckoned
                    .iter()
                    .any(|r| r.line.stat == stat && r.line.parts.iter().any(|p| p.bonus == Some(i)))
            };
            let bonus = &mut bonuses[i];
            bonus.stats = Stat::ALL
                .into_iter()
                .filter(|&s| {
                    bonus.stats.contains(&s)
                        || direct(s)
                        || changed.iter().any(|c| c.stat == Some(s))
                })
                .collect();
            let mut reaches: Vec<Reach> = match &less {
                Some(_) => changed.iter().map(Change::reach).collect(),
                // What cannot be taken away to see is told by its parts.
                None => parts_of(&|p| p.bonus == Some(i)),
            };
            reaches.append(&mut bonus.reaches);
            bonus.reaches = reaches;
            if let Key::Rest(kind) = key {
                rested = changed
                    .iter()
                    .filter_map(|c| Some((c.stat?, *kind)))
                    .collect();
            }
            let plain = match key {
                // One with a rule that can answer the fight has work to do,
                // whatever the figures say.
                Key::Perk(at) => training::def_of(ch, *at).is_some_and(|def| {
                    def.skill.is_none() && def.rules.iter().all(|r| rule_wants(ch, r).is_some())
                }),
                Key::Modifier(_) => true,
                _ => false,
            };
            // By the figures themselves: a little may round to no change.
            if plain && bonus.idle.is_none() && less.is_some_and(|less| now.same(&less)) {
                bonus.idle = Some(why_idle(ch, *key));
            }
            if bonus.idle.is_some() {
                for gift in &mut bonus.gives {
                    // A relic asks its price whether or not its rule helps.
                    gift.live = *key == Key::Relic && gift.tone == Tone::Bad;
                }
            }
        }
        // What each attribute works on: the numbers it is a part of.
        let mut works: Vec<(Attribute, Vec<Reach>)> = Vec::new();
        for a in Attribute::ALL {
            let mut reaches = parts_of(&|p| p.origin == Origin::Attribute(a));
            reaches.extend(attribute_reaches(ch, a));
            if reaches.is_empty() {
                reaches.push(nothing_in_hand(ch, a));
            }
            works.push((a, reaches));
        }
        let mut lines: Vec<Line> = reckoned.into_iter().map(|r| r.line).collect();
        for line in &mut lines {
            if let Stat::Attribute(a) = line.stat
                && let Some((_, reaches)) = works.iter_mut().find(|(b, _)| *b == a)
            {
                line.reaches = std::mem::take(reaches);
            }
            line.rested = rested
                .iter()
                .find(|(stat, _)| *stat == line.stat)
                .map(|(_, kind)| *kind);
        }
        Sheet { lines, bonuses }
    }

    /// The line for `stat`, if the sheet has one.
    pub fn line(&self, stat: Stat) -> Option<&Line> {
        self.lines.iter().find(|l| l.stat == stat)
    }
}

// ---------------------------------------------------------------------------
// What a bonus is, and the character without it
// ---------------------------------------------------------------------------

/// Which of the character's bonuses one is: what [`without`] takes away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    /// The rest's buff that counts.
    Rest(rest::Kind),
    Trait,
    Race,
    Passive,
    Relic,
    Bargain(Bargain),
    /// The perk or skill at this place in the character's list.
    Perk(usize),
    /// What is worn in this slot.
    Item(Slot),
    /// Everything worn of one modifier.
    Modifier(Modifier),
    Enchant(Enchant),
}

/// `ch` as they would stand without the bonus `key` names, everything else
/// as it is. None for what cannot be taken away: their race, and the class's
/// passive.
fn without(ch: &Character, key: Key) -> Option<Character> {
    let mut less = ch.clone();
    match key {
        Key::Rest(_) => {
            let rests = &ch.rests;
            less.rests = rest::Rests::restored(rests.short_on(), rests.long_in(), [0.0, 0.0]);
        }
        Key::Trait => less.run_trait = None,
        Key::Race | Key::Passive => return None,
        // The same piece under its make's own name is no relic.
        Key::Relic => {
            for slot in Slot::ALL {
                let at = Place::Equipped(slot);
                if let Ok(mut item) = less.inventory.take(at) {
                    if let Some(relic) = Relic::of_item(&item) {
                        item.name = relic.def().made.name().to_string();
                    }
                    less.inventory.restore(at, item);
                }
            }
        }
        Key::Bargain(bargain) => less.bargains.retain(|b| *b != bargain),
        Key::Perk(i) => less.perks.get_mut(i)?.state = PerkState::Trainable,
        Key::Item(slot) => {
            less.inventory.take(Place::Equipped(slot)).ok()?;
        }
        Key::Modifier(_) | Key::Enchant(_) => {
            for slot in Slot::ALL {
                let at = Place::Equipped(slot);
                if let Ok(mut item) = less.inventory.take(at) {
                    item.modifiers.retain(|m| key != Key::Modifier(m.kind));
                    item.enchants.retain(|e| key != Key::Enchant(e.kind));
                    less.inventory.restore(at, item);
                }
            }
        }
    }
    Some(less)
}

/// The trait `ch` has, if it is one their class has: the only kind that
/// does anything ([`traits`] goes by the same).
fn live_trait(ch: &Character) -> Option<Trait> {
    ch.run_trait.filter(|t| t.class() == ch.class)
}

/// Minutes and seconds: "8:12".
fn clock(seconds: f32) -> String {
    let left = seconds.max(0.0).ceil() as u32;
    format!("{}:{:02}", left / 60, left % 60)
}

/// A share as it is said: 1.16 is "+16%", 0.6 is "-40%", and half a
/// percent is kept ("+2.5%").
fn share(factor: f32) -> String {
    let percent = (factor - 1.0) * 100.0;
    let tenths = (percent * 10.0).round() / 10.0;
    if tenths == 0.0 {
        "+0%".to_string()
    } else if (tenths - tenths.round()).abs() < 0.05 {
        format!("{tenths:+.0}%")
    } else {
        format!("{tenths:+.1}%")
    }
}

/// A multiple as the list gives it: 1.04 is "104%".
fn percent(factor: f32) -> String {
    format!("{:.0}%", factor * 100.0)
}

/// A count with one decimal when it has one to show: "3", "2.5".
fn points(value: f32) -> String {
    let tenths = (value * 10.0).round() / 10.0;
    if (tenths - tenths.round()).abs() < 0.05 {
        format!("{tenths:.0}")
    } else {
        format!("{tenths:.1}")
    }
}

/// The tone of a multiple that is better the higher it is.
fn tone_of(factor: f32) -> Tone {
    if factor > 1.0005 {
        Tone::Good
    } else if factor < 0.9995 {
        Tone::Bad
    } else {
        Tone::Plain
    }
}

/// The tone of something added that is better the more there is of it.
fn tone_added(amount: f32) -> Tone {
    tone_of(1.0 + amount)
}

/// What is in `ch`'s main hand, by name: the item's, or "Bare hands".
fn in_hand(ch: &Character) -> String {
    match ch.inventory.equipped(Slot::MainHand) {
        Some(item) => item.name.clone(),
        None => "Bare hands".to_string(),
    }
}

/// What a skill asks about the hand, for `ch` as they stand (as the world
/// tells the fight, see [`crate::world`]).
fn hand(ch: &Character) -> InHand {
    let held = ch.inventory.held();
    InHand {
        weapon: derived::weapon(ch),
        blade: held.is_some_and(|kind| kind.def().blade),
        own: held.is_some() && held == ch.specialty,
    }
}

/// The skills `ch` has trained, each with the name of its key.
fn skills(ch: &Character) -> Vec<(Skill, &'static str)> {
    training::skills(ch)
        .into_iter()
        .zip(KEY_NAMES)
        .filter_map(|(skill, key)| Some((skill?, key)))
        .collect()
}

/// What a piece worn counts as: a relic is told from any other.
fn worn_origin(item: &Item) -> Origin {
    match Relic::of_item(item) {
        Some(_) => Origin::Relic,
        None => Origin::Gear(item.rarity),
    }
}

/// Where a piece worn in `slot` is, in a few words.
fn worn_where(slot: Slot) -> &'static str {
    match slot {
        Slot::Head => "Worn on the head",
        Slot::Neck => "Worn round the neck",
        Slot::Shoulders => "Worn on the shoulders",
        Slot::Chest => "Worn on the chest",
        Slot::Hands => "Worn on the hands",
        Slot::Waist => "Worn at the waist",
        Slot::Legs => "Worn on the legs",
        Slot::Feet => "Worn on the feet",
        Slot::MainHand => "In the main hand",
        Slot::OffHand => "In the off hand",
        Slot::RingLeft => "On the left hand",
        Slot::RingRight => "On the right hand",
        Slot::Trinket => "Carried as a trinket",
        Slot::Back => "Worn on the back",
        Slot::Lantern => "Hung at the belt",
    }
}

/// What `skill` wants before `ch` can use it, if it wants anything: to be
/// trained, or something in hand.
fn skill_wants(ch: &Character, skill: Skill) -> Option<String> {
    let def = skill.def();
    if !training::skills(ch).contains(&Some(skill)) {
        Some(format!("Needs {} trained", def.name))
    } else if !def.needs.met_by(&hand(ch)) {
        Some(format!("Needs {} in hand", def.needs.words()))
    } else {
        None
    }
}

/// What `ch` has to have trained for an enemy ever to be as `state` says:
/// one of their perks that leaves it so of itself, if the class has any.
fn state_wants(ch: &Character, state: If) -> Option<String> {
    let makes = |rule: &Rule| match rule {
        Rule::On(on) if !on.given.contains(&state) => match on.does {
            Does::Bleed(_) => state == If::Bleeding,
            Does::Chill(_) => state == If::Chilled,
            _ => false,
        },
        _ => false,
    };
    let makers = || {
        let defs = training::catalogue(ch.class).iter().enumerate();
        defs.filter(|(_, def)| def.rules.iter().any(makes))
    };
    let (_, first) = makers().next()?;
    let trained = |i: usize| {
        ch.perks
            .get(i)
            .is_some_and(|p| p.state == PerkState::Trained)
    };
    (!makers().any(|(i, _)| trained(i))).then(|| format!("Needs {} trained", first.name))
}

/// What is said of whatever wants a guard, in Hollow Hands.
pub const NO_GUARD: &str = "Hollow hands raise no guard";

/// Whether `ch` wears Hollow Hands, and so has no guard to raise.
fn no_guard(ch: &Character) -> bool {
    Relic::worn(&ch.inventory) == Some(Relic::HollowHands)
}

/// What a perk's `rule` wants before it can ever answer as `ch` stands, if
/// it wants anything: a skill trained, or something in hand.
fn rule_wants(ch: &Character, rule: &Rule) -> Option<String> {
    let attack = derived::weapon(ch).attack;
    let needs = |met: bool, what: &str| (!met).then(|| format!("Needs {what}"));
    let melee = || needs(attack == Attack::Melee, "a melee weapon or bare hands");
    let bow = || needs(attack == Attack::Ranged, "a bow in hand");
    let magic = || needs(attack == Attack::Magic, "a staff or a wand in hand");
    let venom = || needs(poison::venom(ch) > 0.0, "a dagger or a sword in hand");
    let any_skill = || needs(!skills(ch).is_empty(), "a skill trained");
    let by = |by: By| match by {
        By::Any => None,
        By::Swing | By::Finisher | By::Heavy => melee(),
        By::Arrow => bow(),
        By::Bolt | By::Magic => magic(),
        By::Skill(skill) => skill_wants(ch, skill),
    };
    let given = |given: &[If; 2]| {
        given.iter().find_map(|g| match g {
            If::Poisoned | If::Steeped if ch.class == Class::Rogue => venom(),
            If::Marked if ch.class == Class::Necromancer => skill_wants(ch, Skill::DeathMark),
            If::Bleeding | If::Chilled => state_wants(ch, *g),
            If::Iron => skill_wants(ch, Skill::IronBody),
            If::Own => needs(hand(ch).own, "your own weapon in hand"),
            _ => None,
        })
    };
    match rule {
        Rule::On(on) => by(on.by)
            .or_else(|| given(&on.given))
            .or_else(|| match on.when {
                When::Blocked if no_guard(ch) => Some(NO_GUARD.to_string()),
                // The dodge parries, with anything in hand.
                When::Parried if no_guard(ch) => None,
                When::Blocked | When::Parried => melee(),
                When::Withered => venom(),
                When::Used => any_skill(),
                _ => None,
            })
            .or_else(|| match on.does {
                Does::Hurry(_) => any_skill(),
                Does::Loose => needs(attack != Attack::Melee, "a bow in hand"),
                Does::Sooner(skill, _) | Does::Ready(skill, _) => skill_wants(ch, skill),
                _ => None,
            }),
        Rule::More(kind, when, _) | Rule::Slay(kind, when) => by(*kind).or_else(|| given(when)),
        Rule::Twist(twist) => match twist {
            Twist::BloodPrice => any_skill(),
            Twist::Avalanche => skill_wants(ch, Skill::Whirl),
            Twist::CarryThrough | Twist::Stillness => bow(),
            Twist::FullQuiver => skill_wants(ch, Skill::Volley),
            Twist::ThroughAndThrough => skill_wants(ch, Skill::PiercingShot),
            Twist::Echo | Twist::Overchannel => magic(),
            Twist::StillWaters => needs(derived::weapon(ch).splash > 0.0, "a staff in hand"),
            Twist::RedMist => state_wants(ch, If::Bleeding),
            // What slams an enemy is a Palm Strike or Open Palm's finisher.
            Twist::FallingStones => melee().or_else(|| {
                let hurls = |r: &Rule| matches!(r, Rule::On(on) if on.does == Does::Hurl);
                let palm = ch.perks.iter().enumerate().any(|(i, p)| {
                    p.state == PerkState::Trained
                        && training::def_of(ch, i).is_some_and(|d| d.rules.iter().any(hurls))
                });
                skill_wants(ch, Skill::PalmStrike).filter(|_| !palm)
            }),
            Twist::Afterimage => skill_wants(ch, Skill::Blink),
            Twist::Unbowed | Twist::ReturningTide | Twist::Rooted | Twist::SeaLegs => melee(),
            Twist::EmptyVessel => skill_wants(ch, Skill::IronBody),
            Twist::EchoingStroke => skill_wants(ch, Skill::MasterStroke),
            Twist::FlowState => skill_wants(ch, Skill::SecondNature),
            Twist::NoRest | Twist::SecondBurial => skill_wants(ch, Skill::Unbind),
            Twist::BladeDance => skill_wants(ch, Skill::EnGarde),
            Twist::Festering | Twist::LongGoodbye => venom(),
            Twist::Relic(_) => None,
            Twist::GlassSkin
            | Twist::LastRites
            | Twist::Legion
            | Twist::Champion
            | Twist::BloodTithe
            | Twist::Procession
            | Twist::Brawler
            | Twist::SoftSoles => None,
        },
    }
}

/// `more`, the share a [`Rule::More`] adds, with when it does: "+30% to
/// those at full health". Empty for a condition no such rule goes by.
fn more_words(given: &[If; 2], more: f32) -> String {
    let when = given.iter().find_map(|g| {
        Some(match *g {
            If::Staggered => "to the staggered".to_string(),
            If::Unaware => "to the unaware".to_string(),
            If::Bleeding => "to the bleeding".to_string(),
            If::Chilled => "to the chilled".to_string(),
            If::Poisoned => "to the poisoned".to_string(),
            If::Marked => "to the marked".to_string(),
            If::Whole => "to those at full health".to_string(),
            If::Weak(share) => format!("to those under {:.0}% health", share * 100.0),
            If::Big => "to elites and bosses".to_string(),
            If::Behind => "from behind".to_string(),
            If::Mana(share) => format!("with over {:.0}% of your mana", share * 100.0),
            If::Unhurt(seconds) => format!("once unhurt for {seconds:.0} s"),
            If::Alone => "with one enemy near".to_string(),
            If::Nth(n) => format!("every {n}th hit in a row"),
            If::Always | If::Steeped | If::Own | If::Iron | If::Attended => return None,
        })
    });
    format!("{} {}", share(1.0 + more), when.unwrap_or_default())
}

/// Every share of damage that `rules`, a perk's or a race's, add some of the
/// time with what is in hand, as the sheet says it. What it adds to one skill
/// alone is none of the weapon's.
fn more_of(ch: &Character, rules: &[Rule]) -> Vec<String> {
    rules
        .iter()
        .filter(|rule| rule_wants(ch, rule).is_none())
        .filter_map(|rule| match rule {
            Rule::More(By::Skill(_), ..) => None,
            Rule::More(_, given, more) => Some(more_words(given, *more)),
            _ => None,
        })
        .collect()
}

/// [`more_of`] `ch`'s perk at `i`, if it is trained.
fn perk_more(ch: &Character, i: usize) -> Vec<String> {
    if ch.perks[i].state != PerkState::Trained {
        return Vec::new();
    }
    more_of(ch, training::def_of(ch, i).map_or(&[], |def| def.rules))
}

/// Why a perk or a modifier that changes nothing as `ch` stands does not:
/// what its first effect wants in hand, or else its first rule.
fn why_idle(ch: &Character, key: Key) -> String {
    let effect = match key {
        Key::Perk(i) => training::def_of(ch, i).and_then(|def| def.effects.first().copied()),
        Key::Modifier(kind) => kind.effect(1),
        _ => None,
    };
    match effect {
        Some(Effect::MeleeDamage(_)) => "Needs a melee weapon or bare hands".to_string(),
        Some(Effect::RangedDamage(_) | Effect::RangedSpeed(_)) => "Needs a bow in hand".to_string(),
        Some(Effect::SpellPower(_) | Effect::CastSpeed(_)) => {
            "Needs a staff or a wand in hand".to_string()
        }
        Some(Effect::AttackSpeed(_)) => "Does nothing for a staff or a wand".to_string(),
        Some(Effect::Companions(_)) => "Nobody fights beside you".to_string(),
        Some(Effect::Poison(_)) => "Needs something that poisons or bleeds".to_string(),
        Some(Effect::BareHands(_)) => "Needs bare hands: there is a weapon in them".to_string(),
        _ => match key {
            Key::Perk(i) => training::def_of(ch, i)
                .and_then(|def| def.rules.first())
                .and_then(|rule| rule_wants(ch, rule)),
            _ => None,
        }
        .unwrap_or("Changes nothing as you stand".to_string()),
    }
}

/// Where a power that counts for `counts` comes from, when each worn item
/// has `power` of it: the pieces that carry some, by name, and what is said
/// of it if more is worn than counts.
fn carried(
    ch: &Character,
    unit: Unit,
    counts: u32,
    power: impl Fn(&Item) -> u32,
) -> (String, Option<Gift>) {
    let worn = ch.inventory.worn().map(|item| (&item.name, power(item)));
    let on: Vec<_> = worn.filter(|&(_, power)| power > 0).collect();
    let raw = on.iter().fold(0, |sum: u32, on| sum.saturating_add(on.1));
    let most = match unit {
        Unit::Percent => format!("{counts}%"),
        Unit::Points => counts.to_string(),
    };
    let held = (raw > counts).then(|| Gift {
        text: format!("Held to {most}, the most that counts: {raw} is worn"),
        tone: Tone::Plain,
        live: true,
    });
    let names: Vec<&str> = on.iter().map(|(name, _)| name.as_str()).collect();
    (format!("On {}", names.join(", ")), held)
}

/// The bonuses `ch` has, in the order shown, with which is which. What each
/// works on and which numbers it feeds are filled in by [`Sheet::of`].
fn bonuses(ch: &Character) -> (Vec<Bonus>, Vec<Key>) {
    let mut out: Vec<Bonus> = Vec::new();
    let mut keys: Vec<Key> = Vec::new();
    let gift = |text: String, tone: Tone| Gift {
        text,
        tone,
        live: true,
    };
    let held = ch.inventory.held();

    // A rest's buff.
    if let Some((kind, left)) = ch.rests.buff() {
        let def = kind.def();
        keys.push(Key::Rest(kind));
        out.push(Bonus {
            origin: Origin::Rest(kind),
            name: def.buff.to_string(),
            sigil: None,
            slot: None,
            from: format!("{}, {} left", def.name, clock(left)),
            gives: vec![gift(
                format!("Every attribute {}% higher", def.percent),
                Tone::Good,
            )],
            stats: Vec::new(),
            reaches: Vec::new(),
            idle: None,
        });
    }

    // The run's trait.
    if let Some(t) = live_trait(ch) {
        let def = t.def();
        let mut gives = vec![gift(def.gives.to_string(), Tone::Good)];
        gives.extend(def.costs.map(|c| gift(c.to_string(), Tone::Bad)));
        if let Some(gauge) = traits::gauge(ch) {
            let mut label = gauge.label.to_lowercase();
            if let Some(first) = label.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            gives.push(gift(format!("{label}: {}", gauge.value), Tone::Plain));
        }
        let mut reaches = Vec::new();
        let steal = traits::life_steal(ch);
        if steal > 0.0 {
            reaches.push(Reach {
                what: in_hand(ch),
                effect: format!("{:.0}% of its damage comes back as health", steal * 100.0),
                tone: Tone::Good,
            });
        }
        keys.push(Key::Trait);
        out.push(Bonus {
            origin: Origin::Trait,
            name: def.name.to_string(),
            sigil: Some(def.sigil),
            slot: None,
            from: "Trait".to_string(),
            gives,
            stats: Vec::new(),
            reaches,
            idle: None,
        });
    }

    // The relic worn, and the bargains struck.
    if let Some(relic) = Relic::worn(&ch.inventory) {
        let def = relic.def();
        let mut gives = vec![
            gift(def.rule.to_string(), Tone::Good),
            gift(def.catch.to_string(), Tone::Bad),
        ];
        if relic == Relic::Tollkeeper && ch.currency > 0 {
            let now = share(1.0 + purse::toll(ch));
            gives.push(gift(format!("Now {now} damage"), Tone::Plain));
        }
        keys.push(Key::Relic);
        out.push(Bonus {
            origin: Origin::Relic,
            name: def.name.to_string(),
            sigil: Some(Sigil::Relic),
            slot: None,
            from: "Relic".to_string(),
            gives,
            stats: Vec::new(),
            reaches: Vec::new(),
            idle: relic_idle(ch, relic).map(str::to_string),
        });
    }
    for &bargain in &ch.bargains {
        let def = bargain.def();
        let lasts = match def.lasts {
            Lasts::Run => "for good",
            Lasts::Floor => "until you leave this floor",
            Lasts::Once => "done",
        };
        keys.push(Key::Bargain(bargain));
        out.push(Bonus {
            origin: Origin::Bargain,
            name: def.name.to_string(),
            sigil: Some(Sigil::Bargain),
            slot: None,
            from: format!("Bargain, {lasts}"),
            gives: vec![
                gift(def.gift.to_string(), Tone::Good),
                gift(format!("Price: {}", def.price), Tone::Bad),
            ],
            stats: Vec::new(),
            reaches: Vec::new(),
            idle: None,
        });
    }

    // Their race.
    {
        let def = ch.race.def();
        let mut gives = vec![gift(def.gives.to_string(), Tone::Good)];
        gives.extend(def.costs.map(|c| gift(c.to_string(), Tone::Bad)));
        gives.push(gift(def.dungeon.to_string(), Tone::Plain));
        keys.push(Key::Race);
        out.push(Bonus {
            origin: Origin::Race,
            name: def.gift.to_string(),
            sigil: Some(def.sigil),
            slot: None,
            from: format!("{}'s gift", def.name),
            gives,
            stats: Vec::new(),
            reaches: Vec::new(),
            idle: None,
        });
    }

    // The class's passive.
    if let Some(passive) = traits::passive(ch.class) {
        let mut gives = vec![gift(passive.description.to_string(), Tone::Good)];
        let mut idle = None;
        match passive.sigil {
            Sigil::WeaponSpecialization => {
                if let Some(own) = ch.specialty {
                    gives.push(gift(
                        format!("Your own: the {}", own.name().to_lowercase()),
                        Tone::Plain,
                    ));
                }
                match held {
                    Some(kind) => {
                        let (damage, speed) = mastery::with(ch, kind);
                        let tone = tone_of(damage * speed);
                        gives.push(gift(
                            format!(
                                "{} in hand: {} damage, {} speed",
                                kind.name(),
                                share(damage),
                                share(speed)
                            ),
                            tone,
                        ));
                    }
                    None => idle = Some("Bare hands are no kind of weapon".to_string()),
                }
            }
            Sigil::Seadog => {
                if mastery::flow(ch) > 0.0 {
                    gives.push(gift(
                        format!(
                            "A blow that lands saves {:.0}% of its recovery",
                            mastery::flow(ch) * 100.0
                        ),
                        Tone::Good,
                    ));
                } else {
                    idle = Some("Needs a sword or a dagger in hand".to_string());
                }
            }
            Sigil::PoisonedWeapon => {
                let venom = poison::venom(ch);
                if venom > 0.0 {
                    gives.push(gift(
                        format!("A dose takes {venom:.1} health a second"),
                        Tone::Good,
                    ));
                } else {
                    idle = Some("Needs a dagger or a sword in hand".to_string());
                }
            }
            Sigil::PutridMagic => {
                if let Some(raising) = traits::raising(ch) {
                    gives.push(gift(
                        format!(
                            "{}% of your kills rise, {} at once, for {} s",
                            points(raising.chance * 100.0),
                            raising.most,
                            points(raising.life)
                        ),
                        Tone::Good,
                    ));
                }
            }
            _ => {}
        }
        keys.push(Key::Passive);
        out.push(Bonus {
            origin: Origin::Passive,
            name: passive.name.to_string(),
            sigil: Some(passive.sigil),
            slot: None,
            from: format!("{}'s passive", ch.class.name()),
            gives,
            stats: Vec::new(),
            reaches: Vec::new(),
            idle,
        });
    }

    // Perks and skills trained.
    let hand = hand(ch);
    for i in 0..ch.perks.len() {
        if ch.perks[i].state != PerkState::Trained {
            continue;
        }
        let Some(def) = training::def_of(ch, i) else {
            continue;
        };
        let mut gives = vec![gift(
            def.description.to_string(),
            if def.skill.is_some() {
                Tone::Plain
            } else {
                Tone::Good
            },
        )];
        let (mut from, mut idle, mut reaches) = ("Perk".to_string(), None, Vec::new());
        let mut stats = Vec::new();
        reaches.extend(perk_more(ch, i).into_iter().map(|effect| Reach {
            what: in_hand(ch),
            effect,
            tone: Tone::Good,
        }));
        if let Some(skill) = def.skill {
            let s = skill.def();
            from = format!("Skill on {}", KEY_NAMES.get(s.slot).copied().unwrap_or("?"));
            let wait = s.cooldown * derived::cooldown(ch);
            let cost = match s.cost {
                Cost::Stamina(v) => format!("{v:.0} stamina"),
                Cost::Mana(v) => format!("{v:.0} mana"),
            };
            gives.push(gift(
                format!("Costs {cost}, ready every {} s", points(wait)),
                Tone::Plain,
            ));
            stats = vec![
                Stat::Cooldown,
                match s.cost {
                    Cost::Stamina(_) => Stat::Stamina,
                    Cost::Mana(_) => Stat::Mana,
                },
            ];
            if !s.needs.met_by(&hand) {
                idle = Some(format!("Needs {} in hand", s.needs.words()));
            } else {
                let short = match s.cost {
                    Cost::Stamina(v) => v > derived::max_stamina(ch),
                    Cost::Mana(v) => v > ch.max_mana() as f32,
                };
                if short {
                    idle = Some(format!("Costs {cost}: more than you have when full"));
                } else if s.needs != Needs::Nothing {
                    reaches.push(Reach {
                        what: in_hand(ch),
                        effect: "It is done with what is in hand".to_string(),
                        tone: Tone::Plain,
                    });
                }
            }
        }
        keys.push(Key::Perk(i));
        out.push(Bonus {
            origin: Origin::Perk,
            name: def.name.to_string(),
            sigil: Some(def.sigil),
            slot: None,
            from,
            gives,
            stats,
            reaches,
            idle,
        });
    }

    // Gear worn.
    for slot in Slot::ALL {
        let Some(item) = ch.inventory.equipped(slot) else {
            continue;
        };
        let mut gives = Vec::new();
        if let ItemKind::Weapon {
            kind,
            min_damage,
            max_damage,
        } = item.kind
        {
            gives.push(gift(
                format!("{min_damage}-{max_damage} damage: {}", kind.name()),
                Tone::Plain,
            ));
        }
        if item.armour() > 0 {
            gives.push(gift(format!("{} armour", item.armour()), Tone::Good));
        }
        if matches!(
            item.kind,
            ItemKind::OffHand {
                kind: OffHandKind::Shield,
                ..
            }
        ) {
            gives.push(gift(
                format!(
                    "A blow blocked on it loses {:.0}%",
                    (1.0 - combat::SHIELD_BLOCK) * 100.0
                ),
                Tone::Good,
            ));
        }
        for fact in item_facts::bonuses(item) {
            let tone = match fact.tone {
                item_facts::Tone::Penalty => Tone::Bad,
                _ => Tone::Good,
            };
            gives.push(gift(fact.text, tone));
        }
        for e in &item.enchants {
            gives.push(gift(
                format!("{}: {}", e.kind.name(), e.kind.describe(e.power)),
                Tone::Good,
            ));
        }
        if item.light().is_some() {
            gives.push(gift("Lights the dark".to_string(), Tone::Plain));
        }
        if gives.is_empty() {
            continue;
        }
        keys.push(Key::Item(slot));
        out.push(Bonus {
            origin: worn_origin(item),
            name: item.name.clone(),
            sigil: None,
            slot: Some(slot),
            from: worn_where(slot).to_string(),
            gives,
            stats: Vec::new(),
            reaches: Vec::new(),
            idle: None,
        });
    }

    // Modifiers worn, each at its total.
    for m in modifiers::worn(&ch.inventory) {
        let def = m.kind.def();
        let (from, held) = carried(ch, def.unit, m.power, |item| {
            let same = item.modifiers.iter().filter(|x| x.kind == m.kind);
            same.fold(0, |sum, x| sum.saturating_add(x.power))
        });
        let mut gives = vec![gift(m.kind.describe(m.power), Tone::Good)];
        gives.extend(held);
        keys.push(Key::Modifier(m.kind));
        out.push(Bonus {
            origin: Origin::Modifier,
            name: def.name.to_string(),
            sigil: None,
            slot: None,
            from,
            gives,
            stats: Vec::new(),
            reaches: Vec::new(),
            idle: None,
        });
    }

    // Enchants worn, each at its total.
    let worn = enchants::worn(&ch.inventory);
    for e in worn.iter() {
        let (from, held) = carried(ch, e.kind.unit(), e.power, |item| {
            let same = item.enchants.iter().filter(|x| x.kind == e.kind);
            same.fold(0, |sum, x| sum.saturating_add(x.power))
        });
        let mut gives = vec![gift(e.kind.describe(e.power), Tone::Good)];
        gives.extend(held);
        let (idle, reaches) = enchant_kit(ch, e.kind, &worn);
        keys.push(Key::Enchant(e.kind));
        out.push(Bonus {
            origin: Origin::Enchant,
            name: e.kind.name().to_string(),
            sigil: None,
            slot: None,
            from,
            gives,
            stats: Vec::new(),
            reaches,
            idle,
        });
    }
    (out, keys)
}

/// Whether a passive of `ch`'s does what `what` asks about to an enemy of
/// itself, with what is in hand.
fn leaves(ch: &Character, what: impl Fn(Does) -> bool) -> bool {
    let attack = derived::base_weapon(ch).attack;
    training::rules(ch).any(|(_, rule)| match rule {
        Rule::On(r) => {
            what(r.does)
                && !r.given.contains(&If::Marked)
                && !r.given.contains(&If::Bleeding)
                && match r.by {
                    By::Swing | By::Finisher | By::Heavy => attack == Attack::Melee,
                    By::Arrow => attack == Attack::Ranged,
                    By::Bolt | By::Magic => attack == Attack::Magic,
                    By::Any | By::Skill(_) => true,
                }
        }
        _ => false,
    })
}

/// Whether anyone fights beside `ch`: the raised, or a deckhand.
fn accompanied(ch: &Character) -> bool {
    traits::raising(ch).is_some() || traits::has_deckhand(ch)
}

/// Why the rule of `relic` can do nothing as `ch` stands, where that is
/// plain.
fn relic_idle(ch: &Character, relic: Relic) -> Option<&'static str> {
    let attack = derived::base_weapon(ch).attack;
    match relic {
        Relic::Tollkeeper if ch.currency == 0 => Some("Needs coin in your purse"),
        Relic::UnburiedCrown if !accompanied(ch) => Some("Nobody fights beside you"),
        Relic::Mirrorwall if attack != Attack::Melee => {
            Some("Needs a melee weapon or bare hands to block with")
        }
        Relic::RedTithe => {
            let skill = |(s, _): (Skill, _)| matches!(s.def().cost, Cost::Mana(_));
            let spends = attack == Attack::Magic || skills(ch).into_iter().any(skill);
            (!spends).then_some("Nothing you do takes mana")
        }
        _ => None,
    }
}

/// Whether anything gives `ch` a Ward as they stand: Bracing worn, or a
/// passive or their race.
fn warded(ch: &Character) -> bool {
    enchants::Gear::of(ch).bracing > 0.0
        || training::rules(ch).any(|(_, rule)| {
            let wards = matches!(rule, Rule::On(r)
                if matches!(r.does, Does::Ward(_) | Does::Stand(_)));
            wards && rule_wants(ch, &rule).is_none()
        })
}

/// Why the enchant `kind` counts for nothing as `ch` stands, if it does
/// not, and what in the kit it works on that no number of the sheet's
/// tells.
fn enchant_kit(
    ch: &Character,
    kind: Enchant,
    worn: &enchants::Worn,
) -> (Option<String>, Vec<Reach>) {
    let mut reaches = Vec::new();
    let mut idle = None;
    let reach = |effect: String| Reach {
        what: in_hand(ch),
        effect,
        tone: Tone::Good,
    };
    match kind {
        Enchant::Leeching => {
            let (low, high) = derived::damage_range(ch);
            let shot = derived::base_weapon(ch).attack != Attack::Melee;
            let leech = worn.share(kind)
                * if shot {
                    enchants::LEECH_SHOT_SHARE
                } else {
                    1.0
                };
            reaches.push(reach(format!(
                "{} to {} health back a hit",
                points(low as f32 * leech),
                points(high as f32 * leech)
            )));
        }
        Enchant::Contagion => {
            let mark = Skill::DeathMark;
            let needs = mark.def().needs;
            let laces = enchants::Gear::of(ch).rending > 0.0
                || leaves(ch, |does| {
                    matches!(does, Does::Bleed(_) | Does::Poison(_) | Does::Mark(_))
                });
            idle = match ch.class {
                _ if laces => None,
                Class::Rogue if poison::venom(ch) <= 0.0 => {
                    Some("Needs a dagger or a sword in hand".to_string())
                }
                Class::Necromancer if !training::skills(ch).contains(&Some(mark)) => {
                    Some(format!("Needs {} trained", mark.def().name))
                }
                Class::Necromancer if !needs.met_by(&hand(ch)) => {
                    Some(format!("Needs {} in hand", needs.words()))
                }
                Class::Rogue | Class::Necromancer => None,
                _ => Some("Needs something that poisons, bleeds or marks".to_string()),
            };
        }
        Enchant::Brittle => {
            let chills = |rule: Rule| {
                matches!(rule, Rule::On(r) if matches!(r.does, Does::Chill(_)))
                    && rule_wants(ch, &rule).is_none()
            };
            let set_up =
                worn.power(Enchant::Rimed) > 0 || training::rules(ch).any(|(_, r)| chills(r));
            if set_up {
                reaches.push(Reach {
                    what: "Impact on the chilled".to_string(),
                    effect: percent(traits::boons(ch).impact * (1.0 + worn.share(kind))),
                    tone: Tone::Good,
                });
            } else {
                idle = Some("Needs something that chills".to_string());
            }
        }
        Enchant::Pack => {
            if accompanied(ch) {
                reaches.push(Reach {
                    what: "Companions' damage to the staggered".to_string(),
                    effect: percent(traits::boons(ch).companions * (1.0 + worn.share(kind))),
                    tone: Tone::Good,
                });
            } else {
                idle = Some("Nobody fights beside you".to_string());
            }
        }
        Enchant::Resolve if no_guard(ch) => idle = Some(NO_GUARD.to_string()),
        Enchant::Resolve if derived::base_weapon(ch).attack != Attack::Melee => {
            idle = Some("Needs a melee weapon or bare hands to block with".to_string());
        }
        Enchant::Bracing => {
            let potions = ch
                .inventory
                .items()
                .filter(|(_, item)| {
                    matches!(item.kind, ItemKind::Consumable(c) if c.amount().is_some())
                })
                .count();
            if potions > 0 {
                let s = if potions == 1 { "" } else { "s" };
                let ward = worn.share(kind).min(combat::rules::WARD_CAP) * ch.max_health() as f32;
                reaches.push(Reach {
                    what: format!("{potions} potion{s} carried"),
                    effect: format!("Each wards you for {} health", points(ward)),
                    tone: Tone::Good,
                });
            }
        }
        Enchant::Defiant if !warded(ch) => {
            idle = Some("Needs something that wards you".to_string());
        }
        Enchant::Practised if skills(ch).is_empty() => {
            idle = Some("Needs a skill trained".to_string());
        }
        _ => {}
    }
    (idle, reaches)
}

// ---------------------------------------------------------------------------
// The figures, for telling what a bonus changes
// ---------------------------------------------------------------------------

/// One figure of a character's, to set against the same figure without a
/// bonus.
#[derive(Debug, Clone, PartialEq)]
struct Figure {
    /// The line it is the value of, if it is one.
    stat: Option<Stat>,
    label: String,
    /// As the sheet says it.
    text: String,
    /// For telling better from worse: the more the better, unless
    /// [`Figure::less_is_better`].
    score: f32,
    less_is_better: bool,
}

/// A figure a bonus changes: as it is, and as it would be without.
#[derive(Debug, Clone, PartialEq)]
struct Change {
    stat: Option<Stat>,
    label: String,
    now: String,
    without: String,
    tone: Tone,
}

impl Change {
    fn reach(&self) -> Reach {
        Reach {
            what: self.label.clone(),
            effect: format!("{}, {} without", self.now, self.without),
            tone: self.tone,
        }
    }
}

/// Every figure of a character's that a bonus might move: the sheet's lines
/// first, in order, then what is told only of the bonus that makes it.
#[derive(Debug, Clone, PartialEq)]
struct Figures(Vec<Figure>);

impl Figures {
    fn of(ch: &Character) -> Figures {
        let mut out = Vec::new();
        let mut push = |stat: Option<Stat>, label: &str, text: String, score: f32, less: bool| {
            out.push(Figure {
                stat,
                label: label.to_string(),
                text,
                score,
                less_is_better: less,
            });
        };
        for stat in Stat::ALL {
            let (text, score) = value_of(ch, stat);
            let less = matches!(stat, Stat::Speed | Stat::Cooldown);
            push(Some(stat), stat.label(), text, score, less);
        }
        let gear = enchants::Gear::of(ch);
        let magic = runed_text(gear.runed);
        push(None, "Magic on hit", magic, gear.runed, false);
        // A Rogue's own, or what another's passive leaves, off the weapon.
        let venom =
            if ch.class != Class::Rogue && leaves(ch, |does| matches!(does, Does::Poison(_))) {
                poison::DOSE * poison::dose(ch).1
            } else {
                poison::venom(ch)
            };
        push(
            None,
            "Poison",
            format!("{venom:.1} health a second a dose"),
            venom,
            false,
        );
        // What a passive or, a share of that, Rending leaves, off the weapon.
        let whole = leaves(ch, |does| matches!(does, Does::Bleed(_)));
        let strength = if whole { 1.0 } else { gear.rending };
        let wound = combat::rules::BLEED_DOSE * poison::dose(ch).0 * strength;
        push(
            None,
            "Bleeding",
            format!("{wound:.1} health a second a dose"),
            wound,
            false,
        );
        let raising = traits::raising(ch);
        let rise = raising.map_or(0.0, |r| r.chance);
        push(
            None,
            "Kills that rise",
            format!("{}%", points(rise * 100.0)),
            rise,
            false,
        );
        let most = raising.map_or(0, |r| r.most);
        push(
            None,
            "The raised",
            format!("{most} at once"),
            most as f32,
            false,
        );
        let life = raising.map_or(0.0, |r| r.life);
        push(
            None,
            "The raised last",
            format!("{} s", points(life)),
            life,
            false,
        );
        // Whoever fights beside them, if anyone does.
        let (blows, share) = if raising.is_some() || traits::has_deckhand(ch) {
            let share = traits::boons(ch).companions;
            (percent(share), share)
        } else {
            ("none".to_string(), 0.0)
        };
        push(None, "Companions' damage", blows, share, false);
        // What gear alone moves, and no line tells.
        let boons = traits::boons(ch);
        for (label, by, less) in [
            ("Impact on footing", boons.impact, false),
            ("Noticed from", boons.noticed * derived::stealth(ch), true),
            ("Potions restore", boons.potions, false),
            ("Healing is worth", boons.healing, false),
            ("Damage taken", boons.harm, true),
            ("Luck with finds", boons.luck, false),
        ] {
            push(None, label, percent(by), by, less);
        }
        let steal = traits::life_steal(ch);
        push(None, "Life steal", percent(steal), steal, false);
        Figures(out)
    }

    /// Whether no figure of `less` is other than its own, by however little.
    fn same(&self, less: &Figures) -> bool {
        self.0.iter().zip(&less.0).all(|(a, b)| a.score == b.score)
    }

    /// The figures of `self` that `less` (the same character without a
    /// bonus) has otherwise, as the sheet says them.
    fn changes(&self, less: &Figures) -> Vec<Change> {
        self.0
            .iter()
            .zip(&less.0)
            .filter(|(now, without)| now.text != without.text)
            .map(|(now, without)| {
                let better = if now.less_is_better {
                    now.score < without.score
                } else {
                    now.score > without.score
                };
                let tone = if now.score == without.score {
                    Tone::Plain
                } else if better {
                    Tone::Good
                } else {
                    Tone::Bad
                };
                Change {
                    stat: now.stat,
                    label: now.label.clone(),
                    now: now.text.clone(),
                    without: without.text.clone(),
                    tone,
                }
            })
            .collect()
    }
}

/// The points of magic a hit, as they are said.
fn runed_text(runed: f32) -> String {
    format!("{} damage more a direct hit", points(runed))
}

/// The time one light blow of `weapon` takes, start to finish.
fn blow_time(weapon: &Weapon) -> f32 {
    weapon.windup + weapon.recover
}

/// What experience earned is worth to `ch`, as a multiple.
fn learning(ch: &Character) -> f32 {
    traits::boons(ch).learning * traits::learning(ch) as f32 * ch.race.def().learning
}

/// What coin found is worth to `ch`, as a multiple.
fn coin(ch: &Character) -> f32 {
    (crate::purse::found(ch, false) * traits::finds_coin(ch)) as f32 * ch.race.def().coin
}

/// The share of an ordinary blow on the floor at `depth` that `armour`
/// points turn, in whole percent: a skeleton's, the commonest foe's.
fn turns(armour: u32, depth: u32) -> u32 {
    let blow = combat::enemy_stats(EnemyKind::Skeleton, false, depth).damage;
    (combat::turned(armour as f32, blow) * 100.0).round() as u32
}

/// The value of `ch`'s `stat` as the fight has it, as the list says it and
/// as a number.
fn value_of(ch: &Character, stat: Stat) -> (String, f32) {
    let rate = |per_second: f32| {
        let text = if per_second < 2.0 {
            format!("{per_second:.2}/s")
        } else {
            format!("{per_second:.1}/s")
        };
        (text, per_second)
    };
    match stat {
        Stat::Attribute(a) => {
            let v = ch.attributes().get(a);
            (v.to_string(), v as f32)
        }
        Stat::Health => {
            let v = ch.max_health();
            (v.to_string(), v as f32)
        }
        Stat::Mana => {
            let v = ch.max_mana();
            (v.to_string(), v as f32)
        }
        Stat::Stamina => {
            let v = derived::max_stamina(ch);
            (format!("{v:.0}"), v)
        }
        Stat::HealthRegen => rate(derived::health_regen(ch)),
        Stat::ManaRegen => rate(MANA_REGEN * traits::boons(ch).mana_regen),
        Stat::StaminaRegen => rate(STAMINA_REGEN * derived::stamina_regen(ch)),
        Stat::Damage => {
            let (low, high) = derived::damage_range(ch);
            (format!("{low}-{high}"), derived::weapon(ch).damage)
        }
        Stat::Speed => {
            let t = blow_time(&derived::weapon(ch));
            (format!("{t:.2} s"), t)
        }
        Stat::Cooldown => {
            let v = derived::cooldown(ch);
            (percent(v), v)
        }
        Stat::Armour => {
            let v = ch.inventory.armour();
            (v.to_string(), v as f32)
        }
        Stat::Guard => {
            let v = 1.0 - derived::block_share(ch);
            (percent(v), v)
        }
        Stat::Pace => {
            let v = derived::movement(ch);
            (percent(v), v)
        }
        Stat::Learning => {
            let v = learning(ch);
            (percent(v), v)
        }
        Stat::Coin => {
            let v = coin(ch);
            (percent(v), v)
        }
    }
}

// ---------------------------------------------------------------------------
// The lines, part by part
// ---------------------------------------------------------------------------

/// A line with the value its parts come to, to be set against the fight's.
struct Reckoned {
    line: Line,
    /// Which of the line's parts count only some of the time.
    sometimes: Vec<usize>,
    /// What the parts that always count come to. The tests set it against
    /// the fight's.
    #[cfg_attr(not(test), allow(dead_code))]
    tally: f32,
    /// The fight's own figure for the same thing.
    #[cfg_attr(not(test), allow(dead_code))]
    engine: f32,
}

/// Something that gives the effects a perk does: a trained perk, a
/// modifier worn, the class's passive or the run's trait.
struct Giver {
    key: Key,
    origin: Origin,
    name: &'static str,
    effects: Vec<Effect>,
}

/// Everything of `ch`'s that gives effects, in the order the fight counts
/// them ([`traits::boons`]).
fn givers(ch: &Character) -> Vec<Giver> {
    let mut out = Vec::new();
    for i in 0..ch.perks.len() {
        if ch.perks[i].state != PerkState::Trained {
            continue;
        }
        if let Some(def) = training::def_of(ch, i) {
            out.push(Giver {
                key: Key::Perk(i),
                origin: Origin::Perk,
                name: def.name,
                effects: def.effects.to_vec(),
            });
        }
    }
    for m in modifiers::worn(&ch.inventory) {
        out.push(Giver {
            key: Key::Modifier(m.kind),
            origin: Origin::Modifier,
            name: m.kind.def().name,
            effects: m.kind.effect(m.power).into_iter().collect(),
        });
    }
    out.push(Giver {
        key: Key::Race,
        origin: Origin::Race,
        name: ch.race.name(),
        effects: ch.race.def().effects.to_vec(),
    });
    if let Some(passive) = traits::passive(ch.class) {
        out.push(Giver {
            key: Key::Passive,
            origin: Origin::Passive,
            name: passive.name,
            effects: passive.effects.to_vec(),
        });
    }
    if let Some(relic) = Relic::worn(&ch.inventory) {
        out.push(Giver {
            key: Key::Relic,
            origin: Origin::Relic,
            name: relic.def().name,
            effects: relic.def().effects.to_vec(),
        });
    }
    for &bargain in &ch.bargains {
        out.push(Giver {
            key: Key::Bargain(bargain),
            origin: Origin::Bargain,
            name: bargain.def().name,
            effects: bargain.def().effects.to_vec(),
        });
    }
    if let Some(t) = live_trait(ch) {
        out.push(Giver {
            key: Key::Trait,
            origin: Origin::Trait,
            name: t.def().name,
            effects: t.def().effects.to_vec(),
        });
    }
    out
}

/// The parts of one line as they are counted up.
struct Tally<'a> {
    keys: &'a [Key],
    value: f32,
    parts: Vec<Part>,
    /// Which of the parts count only some of the time.
    sometimes: Vec<usize>,
}

impl<'a> Tally<'a> {
    fn new(keys: &'a [Key]) -> Self {
        Tally {
            keys,
            value: 0.0,
            parts: Vec::new(),
            sometimes: Vec::new(),
        }
    }

    fn index(&self, key: Option<Key>) -> Option<usize> {
        let key = key?;
        self.keys.iter().position(|k| *k == key)
    }

    fn part(
        &mut self,
        origin: Origin,
        name: impl Into<String>,
        amount: String,
        tone: Tone,
        key: Option<Key>,
    ) {
        let bonus = self.index(key);
        self.parts.push(Part {
            origin,
            name: name.into(),
            amount,
            tone,
            bonus,
        });
    }

    /// What it starts from: `value`, said as `amount`.
    fn base(
        &mut self,
        origin: Origin,
        name: impl Into<String>,
        value: f32,
        amount: String,
        key: Option<Key>,
    ) {
        self.value = value;
        self.part(origin, name, amount, Tone::Plain, key);
    }

    /// `delta` added, said as a signed whole number; left out when nothing,
    /// unless it is an attribute's, which is told even when it adds none.
    fn add(&mut self, origin: Origin, name: impl Into<String>, delta: f32, key: Option<Key>) {
        self.value += delta;
        if delta != 0.0 || matches!(origin, Origin::Attribute(_)) && key.is_none() {
            let amount = format!(
                "{}{}",
                if delta < 0.0 { "-" } else { "+" },
                points(delta.abs())
            );
            self.part(origin, name, amount, tone_added(delta), key);
        }
    }

    /// Multiplied by `factor`, said as a share more or less. `better` says
    /// whether more is for the better.
    fn times(
        &mut self,
        origin: Origin,
        name: impl Into<String>,
        factor: f32,
        better: bool,
        key: Option<Key>,
    ) {
        self.value *= factor;
        let tone = match tone_of(factor) {
            Tone::Plain => Tone::Plain,
            Tone::Good if better => Tone::Good,
            Tone::Bad if !better => Tone::Good,
            _ => Tone::Bad,
        };
        self.part(origin, name, share(factor), tone, key);
    }

    /// A part that counts only some of the time: told, and left out of the
    /// value.
    fn sometimes(
        &mut self,
        origin: Origin,
        name: impl Into<String>,
        amount: String,
        key: Option<Key>,
    ) {
        self.sometimes.push(self.parts.len());
        self.part(origin, name, amount, Tone::Good, key);
    }

    /// Every effect of `givers` that `pick` takes, each as points more.
    fn points(&mut self, givers: &[Giver], pick: impl Fn(Effect) -> Option<f32>) {
        for g in givers {
            for n in g.effects.iter().filter_map(|&e| pick(e)) {
                self.add(g.origin, g.name, n, Some(g.key));
            }
        }
    }

    /// Every effect of `givers` that `pick` takes, each as a share more.
    fn shares(&mut self, givers: &[Giver], better: bool, pick: impl Fn(Effect) -> Option<f32>) {
        for g in givers {
            for s in g.effects.iter().filter_map(|&e| pick(e)) {
                self.times(g.origin, g.name, 1.0 + s, better, Some(g.key));
            }
        }
    }
}

/// An attribute at its total, as a part names it: "Strength 18".
fn attribute_name(ch: &Character, a: Attribute) -> String {
    format!("{} {}", a.name(), ch.attributes().get(a))
}

/// Every line of `ch`'s sheet, in [`Stat::ALL`]'s order, with what its parts
/// come to and what the fight has. `keys` are the character's bonuses, in
/// [`bonuses`]' order.
fn reckon(ch: &Character, depth: u32, keys: &[Key]) -> Vec<Reckoned> {
    let attrs = ch.attributes();
    let d = Derived::of(&attrs);
    let givers = givers(ch);
    let gear = enchants::Gear::of(ch);
    let base = derived::base_weapon(ch);
    let attack = base.attack;
    let held = ch.inventory.held();
    let weapon_item = ch.inventory.equipped(Slot::MainHand);
    let state = &ch.trait_state;
    let race = ch.race.def();
    let the_trait = live_trait(ch);
    let trait_name = the_trait.map_or("", |t| t.def().name);
    let enchant = |kind: Enchant| (Origin::Enchant, kind.name(), Some(Key::Enchant(kind)));

    let mut out = Vec::new();
    let mut finish =
        |stat: Stat, t: Tally, note: Option<String>, tone: Tone, reaches: Vec<Reach>| {
            let (value, engine) = value_of(ch, stat);
            out.push(Reckoned {
                line: Line {
                    stat,
                    group: stat.group(),
                    label: stat.label().to_string(),
                    value,
                    note,
                    tone,
                    rested: None,
                    what: stat.what().to_string(),
                    parts: t.parts,
                    reaches,
                },
                sometimes: t.sometimes,
                tally: t.value,
                engine,
            });
        };

    // The six attributes: the class's, the race's, the points spent, the
    // gear, the trait, and a rest on top of all of it.
    for a in Attribute::ALL {
        let mut t = Tally::new(keys);
        let class = ch.class.base_attributes().get(a);
        t.base(
            Origin::Class,
            ch.class.name(),
            class as f32,
            class.to_string(),
            None,
        );
        t.add(
            Origin::Race,
            ch.race.name(),
            race.attributes.get(a) as f32,
            Some(Key::Race),
        );
        t.add(
            Origin::Level,
            "Points spent",
            ch.base.get(a).saturating_sub(class) as f32,
            None,
        );
        for slot in Slot::ALL {
            if let Some(item) = ch.inventory.equipped(slot) {
                let n = item.bonuses.get(a) as f32;
                t.add(
                    worn_origin(item),
                    item.name.as_str(),
                    n,
                    Some(Key::Item(slot)),
                );
            }
        }
        t.add(
            Origin::Trait,
            trait_name,
            traits::attributes(ch).get(a) as f32,
            Some(Key::Trait),
        );
        if let Some((kind, _)) = ch.rests.buff() {
            let more = attrs.get(a) - ch.attributes_unrested().get(a);
            t.add(
                Origin::Rest(kind),
                kind.def().buff,
                more as f32,
                Some(Key::Rest(kind)),
            );
        }
        finish(Stat::Attribute(a), t, None, Tone::Plain, Vec::new());
    }

    // Health: 50 and 10 a point of Vitality, a modifier's points, a share
    // more from perks, and what a trait adds outright.
    {
        let mut t = Tally::new(keys);
        t.base(Origin::Rule, "Everyone", 50.0, "50".to_string(), None);
        let vitality = attrs.get(Attribute::Vitality).max(0) as f32;
        t.add(
            Origin::Attribute(Attribute::Vitality),
            attribute_name(ch, Attribute::Vitality),
            10.0 * vitality,
            None,
        );
        // A Believer's Wisdom counts as Vitality here: Wisdom's doing, by
        // the trait's leave.
        t.add(
            Origin::Attribute(Attribute::Wisdom),
            format!("{}, by {trait_name}", attribute_name(ch, Attribute::Wisdom)),
            10.0 * traits::vitality(ch),
            Some(Key::Trait),
        );
        t.points(&givers, |e| match e {
            Effect::Health(n) => Some(n),
            _ => None,
        });
        t.shares(&givers, true, |e| match e {
            Effect::MaxHealth(s) => Some(s),
            _ => None,
        });
        t.add(
            Origin::Trait,
            trait_name,
            traits::bonus_health(ch),
            Some(Key::Trait),
        );
        finish(Stat::Health, t, None, Tone::Plain, Vec::new());
    }

    // Mana: 10 and 5 a point of Intelligence, and a share more from perks.
    {
        let mut t = Tally::new(keys);
        t.base(Origin::Rule, "Everyone", 10.0, "10".to_string(), None);
        let mind = attrs.get(Attribute::Intelligence).max(0) as f32;
        t.add(
            Origin::Attribute(Attribute::Intelligence),
            attribute_name(ch, Attribute::Intelligence),
            5.0 * mind,
            None,
        );
        t.shares(&givers, true, |e| match e {
            Effect::MaxMana(s) => Some(s),
            _ => None,
        });
        let mut reaches = Vec::new();
        let wielded = derived::weapon(ch);
        if wielded.mana_cost > 0.0 {
            reaches.push(Reach {
                what: in_hand(ch),
                effect: format!(
                    "{:.0} mana a cast: {:.0} casts from full",
                    wielded.mana_cost,
                    (ch.max_mana() as f32 / wielded.mana_cost).floor()
                ),
                tone: Tone::Plain,
            });
        }
        for (skill, key) in skills(ch) {
            if let Cost::Mana(cost) = skill.def().cost {
                reaches.push(Reach {
                    what: format!("{} ({key})", skill.def().name),
                    effect: format!("{cost:.0} mana a use"),
                    tone: Tone::Plain,
                });
            }
        }
        finish(Stat::Mana, t, None, Tone::Plain, reaches);
    }

    // Stamina: 80 as Agility has it, and what perks add outright.
    {
        let mut t = Tally::new(keys);
        t.base(
            Origin::Rule,
            "Everyone",
            MAX_STAMINA,
            format!("{MAX_STAMINA:.0}"),
            None,
        );
        t.add(
            Origin::Attribute(Attribute::Agility),
            attribute_name(ch, Attribute::Agility),
            MAX_STAMINA * (d.max_stamina - 1.0),
            None,
        );
        t.points(&givers, |e| match e {
            Effect::MaxStamina(n) => Some(n),
            _ => None,
        });
        let dodge = if Relic::worn(&ch.inventory) == Some(Relic::Winterhem) {
            DODGE_COST * HEM_COST
        } else {
            DODGE_COST
        };
        let mut reaches = vec![Reach {
            what: "A dodge".to_string(),
            effect: format!("{dodge:.0} stamina"),
            tone: Tone::Plain,
        }];
        match attack {
            Attack::Melee => reaches.push(Reach {
                what: format!("A heavy blow of {}", in_hand(ch)),
                effect: format!("{HEAVY_COST:.0} stamina"),
                tone: Tone::Plain,
            }),
            Attack::Ranged => reaches.push(Reach {
                what: format!("An arrow from {}", in_hand(ch)),
                effect: format!("{ARROW_COST:.0} stamina"),
                tone: Tone::Plain,
            }),
            Attack::Magic => {}
        }
        for (skill, key) in skills(ch) {
            if let Cost::Stamina(cost) = skill.def().cost {
                reaches.push(Reach {
                    what: format!("{} ({key})", skill.def().name),
                    effect: format!("{cost:.0} stamina a use"),
                    tone: Tone::Plain,
                });
            }
        }
        finish(Stat::Stamina, t, None, Tone::Plain, reaches);
    }

    // Health's return: a trickle as Vitality has it, and Vigil's share more
    // while nobody has noticed.
    {
        let mut t = Tally::new(keys);
        t.base(
            Origin::Rule,
            "Everyone",
            HEALTH_REGEN,
            format!("{HEALTH_REGEN:.2}/s"),
            None,
        );
        t.times(
            Origin::Attribute(Attribute::Vitality),
            attribute_name(ch, Attribute::Vitality),
            d.health_regen,
            true,
            None,
        );
        if race.mending != 1.0 {
            t.times(Origin::Race, race.name, race.mending, true, Some(Key::Race));
        }
        t.shares(&givers, true, |e| match e {
            Effect::Healing(s) => Some(s),
            _ => None,
        });
        if gear.vigil > 0.0 {
            let (origin, name, key) = enchant(Enchant::Vigil);
            t.sometimes(
                origin,
                name,
                format!("{} while unnoticed", share(1.0 + gear.vigil)),
                key,
            );
        }
        let tone = tone_of(t.value / HEALTH_REGEN);
        finish(Stat::HealthRegen, t, None, tone, Vec::new());
    }

    // Mana's return: the same for all, a share more from perks.
    {
        let mut t = Tally::new(keys);
        t.base(
            Origin::Rule,
            "Everyone",
            MANA_REGEN,
            format!("{MANA_REGEN:.1}/s"),
            None,
        );
        t.shares(&givers, true, |e| match e {
            Effect::ManaRegen(s) => Some(s),
            _ => None,
        });
        let tone = tone_of(t.value / MANA_REGEN);
        finish(Stat::ManaRegen, t, None, tone, Vec::new());
    }

    // Stamina's return: Agility's share, then the perks'.
    {
        let mut t = Tally::new(keys);
        t.base(
            Origin::Rule,
            "Everyone",
            STAMINA_REGEN,
            format!("{STAMINA_REGEN:.1}/s"),
            None,
        );
        t.times(
            Origin::Attribute(Attribute::Agility),
            attribute_name(ch, Attribute::Agility),
            d.stamina_regen,
            true,
            None,
        );
        t.shares(&givers, true, |e| match e {
            Effect::StaminaRegen(s) => Some(s),
            _ => None,
        });
        let tone = tone_of(t.value / STAMINA_REGEN);
        finish(Stat::StaminaRegen, t, None, tone, Vec::new());
    }

    // What the hands make of the weapon in them: an Apprentice's own kind
    // or any other, a Swashbuckler's blade.
    let (own_damage, own_speed) = held.map_or((1.0, 1.0), |kind| mastery::with(ch, kind));
    let passive_name = traits::passive(ch.class).map_or("", |p| p.name);
    // An Apprentice bound to spells loses more of a weapon that is not
    // magic, on top of what any other kind loses: the trait's part of it.
    let spellbound = ch.class == crate::classes::Class::Apprentice
        && held.is_some_and(|kind| ch.specialty != Some(kind))
        && the_trait == Some(Trait::SpellSpecialization)
        && attack != Attack::Magic;
    let bound = if spellbound {
        1.0 - mastery::SPELLBOUND
    } else {
        1.0
    };

    // Damage: the weapon's range (or the fists'), then Strength or Wisdom,
    // then every share on that way of attacking.
    {
        let mut t = Tally::new(keys);
        let (low, high) = ch.inventory.damage();
        let middle = (low + high) as f32 / 2.0;
        match weapon_item {
            Some(item) => t.base(
                worn_origin(item),
                item.name.as_str(),
                middle,
                format!("{low}-{high}"),
                Some(Key::Item(Slot::MainHand)),
            ),
            None => {
                t.base(
                    Origin::Rule,
                    "Bare hands",
                    middle,
                    format!("{low}-{high}"),
                    None,
                );
                t.add(
                    Origin::Class,
                    ch.class.name(),
                    ch.class.def().bare_hands as f32,
                    None,
                );
                t.points(&givers, |e| match e {
                    Effect::BareHands(n) => Some(n),
                    _ => None,
                });
            }
        }
        let by = match attack {
            Attack::Magic => Attribute::Wisdom,
            Attack::Melee | Attack::Ranged => Attribute::Strength,
        };
        t.times(
            Origin::Attribute(by),
            attribute_name(ch, by),
            d.damage_for(attack),
            true,
            None,
        );
        t.shares(&givers, true, |e| match (attack, e) {
            (Attack::Melee, Effect::MeleeDamage(s))
            | (Attack::Ranged, Effect::RangedDamage(s))
            | (Attack::Magic, Effect::SpellPower(s)) => Some(s),
            _ => None,
        });
        if own_damage != 1.0 {
            t.times(
                Origin::Passive,
                passive_name,
                own_damage / bound,
                true,
                Some(Key::Passive),
            );
            if spellbound {
                t.times(Origin::Trait, trait_name, bound, true, Some(Key::Trait));
            }
        }
        // What counts only some of the time.
        if gear.runed > 0.0 {
            t.sometimes(
                Origin::Modifier,
                Modifier::MagicOnHit.def().name,
                format!("+{} a direct hit", points(gear.runed)),
                Some(Key::Modifier(Modifier::MagicOnHit)),
            );
        }
        for (i, perk) in ch.perks.iter().enumerate() {
            for amount in perk_more(ch, i) {
                t.sometimes(Origin::Perk, &perk.name, amount, Some(Key::Perk(i)));
            }
        }
        for amount in more_of(ch, race.rules) {
            t.sometimes(Origin::Race, race.name, amount, Some(Key::Race));
        }
        let mut some = |kind: Enchant, amount: String| {
            let (origin, name, key) = enchant(kind);
            t.sometimes(origin, name, amount, key);
        };
        if gear.cruel > 0.0 {
            some(
                Enchant::Cruel,
                format!(
                    "{} to the staggered, who reel longer",
                    share(1.0 + gear.cruel)
                ),
            );
        }
        if gear.rending > 0.0 {
            let wound = combat::rules::BLEED_DOSE * poison::dose(ch).0 * gear.rending;
            some(
                Enchant::Rending,
                format!("bleeds the staggered for {wound:.1} a second"),
            );
        }
        if gear.ambush > 0.0 {
            some(
                Enchant::Ambush,
                format!("{} to the unaware", share(1.0 + gear.ambush)),
            );
        }
        if gear.giant > 0.0 {
            some(
                Enchant::GiantSlayer,
                format!("{} to elites and bosses", share(1.0 + gear.giant)),
            );
        }
        if gear.steady > 0.0 {
            some(
                Enchant::Steady,
                format!("{} standing still", share(1.0 + gear.steady)),
            );
        }
        if gear.berserk > 0.0 {
            some(
                Enchant::Berserk,
                format!("up to {} as health falls", share(1.0 + gear.berserk)),
            );
        }
        if gear.defiant > 0.0 && warded(ch) {
            some(
                Enchant::Defiant,
                format!("{} while warded", share(1.0 + gear.defiant)),
            );
        }
        if gear.riposte > 0.0 {
            some(
                Enchant::Riposte,
                format!("{} after a parry", share(1.0 + gear.riposte)),
            );
        }
        if gear.practised > 0.0 && !skills(ch).is_empty() {
            some(
                Enchant::Practised,
                format!("{} after a skill", share(1.0 + gear.practised)),
            );
        }
        let big = traits::big_game(ch);
        if big != 1.0 {
            t.sometimes(
                Origin::Trait,
                trait_name,
                format!("{} to elites and bosses", share(big)),
                Some(Key::Trait),
            );
        }
        let (lo, hi) = derived::damage_range(ch);
        let scaled = |n: u32, by: f32| ((n as f32 * by).round() as u32).max(1);
        let mut reaches = Vec::new();
        let mut blow = |what: &str, low: f32, high: f32| {
            reaches.push(Reach {
                what: what.to_string(),
                effect: format!("{}-{}", scaled(lo, low), scaled(hi, high)),
                tone: Tone::Plain,
            });
        };
        match attack {
            Attack::Melee => {
                blow("A light blow", 1.0, 1.0);
                let finisher = Stroke::Finisher.damage();
                blow("The chain's third blow", finisher, finisher);
                blow(
                    "A heavy blow, by its charge",
                    Stroke::Heavy { charge: 0.0 }.damage(),
                    Stroke::Heavy { charge: 1.0 }.damage(),
                );
            }
            Attack::Ranged => blow("An arrow", 1.0, 1.0),
            Attack::Magic => blow("A bolt", 1.0, 1.0),
        }
        let in_hand_now = hand(ch);
        for (skill, key) in skills(ch) {
            let needs = skill.def().needs;
            if needs != Needs::Nothing && needs.met_by(&in_hand_now) {
                reaches.push(Reach {
                    what: format!("{} ({key})", skill.def().name),
                    effect: "Goes by this damage".to_string(),
                    tone: Tone::Plain,
                });
            }
        }
        // The tally is the middle of the range as the fight has it.
        finish(Stat::Damage, t, None, Tone::Plain, reaches);
    }

    // Attack time: the weapon's own, quickened by Dexterity or
    // Intelligence and by every share on that way of attacking.
    {
        let mut t = Tally::new(keys);
        let own = blow_time(&base);
        let kind_name = held.map_or("Bare hands", WeaponKind::name);
        let weapon_key = weapon_item.map(|_| Key::Item(Slot::MainHand));
        t.base(
            Origin::Rule,
            kind_name,
            own,
            format!("{own:.2} s"),
            weapon_key,
        );
        let by = match attack {
            Attack::Magic => Attribute::Intelligence,
            Attack::Melee | Attack::Ranged => Attribute::Dexterity,
        };
        // Speed divides the time: a part is told as the speed it adds.
        let mut speed = 1.0;
        let mut quicken = |t: &mut Tally, origin, name: &str, factor: f32, key| {
            speed *= factor;
            t.times(origin, name, factor, true, key);
        };
        quicken(
            &mut t,
            Origin::Attribute(by),
            &attribute_name(ch, by),
            d.speed_for(attack),
            None,
        );
        for g in &givers {
            for e in &g.effects {
                let s = match (attack, *e) {
                    (Attack::Melee | Attack::Ranged, Effect::AttackSpeed(s))
                    | (Attack::Ranged, Effect::RangedSpeed(s))
                    | (Attack::Magic, Effect::CastSpeed(s)) => s,
                    _ => continue,
                };
                quicken(&mut t, g.origin, g.name, 1.0 + s, Some(g.key));
            }
        }
        if own_speed != 1.0 {
            quicken(
                &mut t,
                Origin::Passive,
                passive_name,
                own_speed / bound,
                Some(Key::Passive),
            );
            if spellbound {
                quicken(&mut t, Origin::Trait, trait_name, bound, Some(Key::Trait));
            }
        }
        if attack != Attack::Magic {
            // What a trait has counted: rage burning, kills stacked.
            let counted = match the_trait {
                Some(Trait::Bloodinfused) => {
                    1.0 + traits::FRENZY_SPEED * (state.frenzy / traits::RAGE_MAX).clamp(0.0, 1.0)
                }
                Some(Trait::Alexithymia) => {
                    1.0 + traits::STACK_SPEED * (state.stacks / traits::STACKS_PER_SPEED) as f32
                }
                _ => 1.0,
            };
            if counted != 1.0 {
                quicken(&mut t, Origin::Trait, trait_name, counted, Some(Key::Trait));
            }
        }
        t.value = own / speed;
        if gear.flurry > 0.0 {
            let (origin, name, key) = enchant(Enchant::Flurry);
            t.sometimes(
                origin,
                name,
                format!(
                    "{} a hit in a row, up to {}",
                    share(1.0 + gear.flurry),
                    enchants::FLURRY_MAX
                ),
                key,
            );
        }
        let flow = mastery::flow(ch);
        if flow > 0.0 {
            t.sometimes(
                Origin::Passive,
                passive_name,
                format!("{:.0}% of recovery saved on a hit", flow * 100.0),
                Some(Key::Passive),
            );
        }
        let wielded = derived::weapon(ch);
        let reaches = vec![
            Reach {
                what: match attack {
                    Attack::Melee => "The swing",
                    Attack::Ranged => "The draw",
                    Attack::Magic => "The cast",
                }
                .to_string(),
                effect: format!("{:.2} s to land", wielded.windup),
                tone: Tone::Plain,
            },
            Reach {
                what: "The recovery".to_string(),
                effect: format!("{:.2} s before the next", wielded.recover),
                tone: Tone::Plain,
            },
        ];
        let note = format!("{} a second", points(1.0 / blow_time(&wielded).max(1e-3)));
        // Quicker than the weapon's own time is for the better.
        let tone = tone_of(own / t.value.max(1e-6));
        finish(Stat::Speed, t, Some(note), tone, reaches);
    }

    // A skill's wait: Wisdom's, less what modifiers take off it.
    {
        let mut t = Tally::new(keys);
        t.base(
            Origin::Rule,
            "A skill's own time",
            1.0,
            "100%".to_string(),
            None,
        );
        t.times(
            Origin::Attribute(Attribute::Wisdom),
            attribute_name(ch, Attribute::Wisdom),
            d.cooldown,
            false,
            None,
        );
        t.shares(&givers, false, |e| match e {
            Effect::Cooldown(s) => Some(-s),
            _ => None,
        });
        // Only what can guard blocks.
        if gear.resolve > 0.0 && attack == Attack::Melee {
            let (origin, name, key) = enchant(Enchant::Resolve);
            t.sometimes(
                origin,
                name,
                format!("{} at a block", share(1.0 - gear.resolve)),
                key,
            );
        }
        let reaches = skills(ch)
            .into_iter()
            .map(|(skill, key)| Reach {
                what: format!("{} ({key})", skill.def().name),
                effect: format!(
                    "Ready every {} s",
                    points(skill.def().cooldown * derived::cooldown(ch))
                ),
                tone: Tone::Plain,
            })
            .collect();
        let tone = tone_of(1.0 / t.value.max(1e-6));
        finish(Stat::Cooldown, t, None, tone, reaches);
    }

    // Armour: every piece that carries any.
    {
        let mut t = Tally::new(keys);
        for slot in Slot::ALL {
            if let Some(item) = ch.inventory.equipped(slot) {
                t.add(
                    worn_origin(item),
                    item.name.as_str(),
                    item.armour() as f32,
                    Some(Key::Item(slot)),
                );
            }
        }
        let armour = ch.inventory.armour();
        let mut reaches = Vec::new();
        if armour > 0 {
            let heavy = match dungeon::floor_kind(depth) {
                dungeon::FloorKind::Boss => Rank::Boss,
                _ => Rank::SubBoss,
            };
            let heaviest = bestiary::reigning(heavy, depth);
            for (what, kind) in [
                ("A ghoul's blow", EnemyKind::Ghoul),
                ("A skeleton's blow", EnemyKind::Skeleton),
                ("The heaviest blow of this floor's kind", heaviest),
            ] {
                let blow = combat::enemy_stats(kind, false, depth).damage;
                reaches.push(Reach {
                    what: what.to_string(),
                    effect: format!("{:.0}% turned", combat::turned(armour as f32, blow) * 100.0),
                    tone: Tone::Plain,
                });
            }
            reaches.push(Reach {
                what: "Any blow".to_string(),
                effect: format!("{:.0}% turned at most", combat::ARMOUR_CAP * 100.0),
                tone: Tone::Plain,
            });
        }
        let note = (armour > 0).then(|| format!("turns {}%", turns(armour, depth)));
        finish(Stat::Armour, t, note, Tone::Plain, reaches);
    }

    // The guard: what is in the hands, what hardens bare ones, then perks.
    {
        let mut t = Tally::new(keys);
        let stopped = |through: f32| format!("{:.0}% stopped", (1.0 - through) * 100.0);
        // The tally is the share that gets through, as the fight has it.
        let bare = held.is_none();
        let off = ch.inventory.equipped(Slot::OffHand);
        let through = combat::block_share(bare, derived::shielded(ch));
        match off.filter(|_| derived::shielded(ch)) {
            Some(shield) => t.base(
                worn_origin(shield),
                shield.name.as_str(),
                through,
                stopped(through),
                Some(Key::Item(Slot::OffHand)),
            ),
            None if bare => t.base(Origin::Rule, "Bare arms", through, stopped(through), None),
            None => t.base(
                Origin::Rule,
                "A weapon's guard",
                through,
                stopped(through),
                Some(Key::Item(Slot::MainHand)),
            ),
        }
        if derived::iron_hands(ch) > 0 && through > derived::IRON_BLOCK {
            t.value = derived::IRON_BLOCK;
            let hardens = |e: &Effect| matches!(e, Effect::BareHands(_));
            if let Some(g) = givers.iter().find(|g| g.effects.iter().any(hardens)) {
                t.part(g.origin, g.name, stopped(t.value), Tone::Good, Some(g.key));
            }
        }
        for g in &givers {
            for e in &g.effects {
                if let Effect::Guard(s) = *e {
                    t.value *= (1.0 - s).max(0.0);
                    t.part(
                        g.origin,
                        g.name,
                        format!("{:.0}% less gets through", s * 100.0),
                        Tone::Good,
                        Some(g.key),
                    );
                }
            }
        }
        // Set against the fight's as the share stopped, as the line says it.
        t.value = 1.0 - t.value;
        let note = no_guard(ch).then(|| NO_GUARD.to_string());
        finish(Stat::Guard, t, note, Tone::Plain, Vec::new());
    }

    // Pace: Agility's share, the perks', and what a trait has counted.
    {
        let mut t = Tally::new(keys);
        t.base(Origin::Rule, "Everyone", 1.0, "100%".to_string(), None);
        t.times(
            Origin::Attribute(Attribute::Agility),
            attribute_name(ch, Attribute::Agility),
            d.movement,
            true,
            None,
        );
        t.shares(&givers, true, |e| match e {
            Effect::Movement(s) => Some(s),
            _ => None,
        });
        if the_trait == Some(Trait::Alexithymia) {
            let stacked =
                1.0 + traits::STACK_PACE * (state.stacks / traits::STACKS_PER_PACE) as f32;
            if stacked != 1.0 {
                t.times(Origin::Trait, trait_name, stacked, true, Some(Key::Trait));
            }
        }
        let pace = derived::movement(ch);
        let reaches = vec![
            Reach {
                what: "Walking".to_string(),
                effect: format!("{:.2} tiles a second", WALK_SPEED * pace),
                tone: Tone::Plain,
            },
            Reach {
                what: "Running".to_string(),
                effect: format!("{:.2} tiles a second", RUN_SPEED * pace),
                tone: Tone::Plain,
            },
        ];
        let tone = tone_of(t.value);
        finish(Stat::Pace, t, None, tone, reaches);
    }

    // Experience: the race's share, a trait's and the modifiers'.
    {
        let mut t = Tally::new(keys);
        t.base(Origin::Rule, "Everyone", 1.0, "100%".to_string(), None);
        if race.learning != 1.0 {
            t.times(
                Origin::Race,
                race.name,
                race.learning,
                true,
                Some(Key::Race),
            );
        }
        let taught = traits::learning(ch) as f32;
        if taught != 1.0 {
            t.times(Origin::Trait, trait_name, taught, true, Some(Key::Trait));
        }
        t.shares(&givers, true, |e| match e {
            Effect::Learning(s) => Some(s),
            _ => None,
        });
        let tone = tone_of(t.value);
        finish(Stat::Learning, t, None, tone, Vec::new());
    }

    // Coin: the modifiers' share, the race's, what a trait keeps of it, and Plunder's on the
    // kills it marks.
    {
        let mut t = Tally::new(keys);
        t.base(Origin::Rule, "Everyone", 1.0, "100%".to_string(), None);
        t.shares(&givers, true, |e| match e {
            Effect::Coin(s) => Some(s),
            _ => None,
        });
        if race.coin != 1.0 {
            t.times(Origin::Race, race.name, race.coin, true, Some(Key::Race));
        }
        let kept = traits::finds_coin(ch) as f32;
        if kept != 1.0 {
            t.times(Origin::Trait, trait_name, kept, true, Some(Key::Trait));
        }
        if gear.plunder > 0.0 {
            let (origin, name, key) = enchant(Enchant::Plunder);
            t.sometimes(
                origin,
                name,
                format!(
                    "{} from a kill by a heavy or the chain's third",
                    share(1.0 + gear.plunder)
                ),
                key,
            );
        }
        let tone = tone_of(t.value);
        finish(Stat::Coin, t, None, tone, Vec::new());
    }

    out
}

/// What `a` works on that is no part of a line: the raised a Necromancer's
/// Intelligence keeps and for how long, and how many of its kills its Wisdom
/// brings back.
fn attribute_reaches(ch: &Character, a: Attribute) -> Vec<Reach> {
    let mut out = Vec::new();
    if a == Attribute::Intelligence
        && let Some(raising) = traits::raising(ch)
    {
        out.push(Reach {
            what: "The raised".to_string(),
            effect: format!("{} at once", raising.most),
            tone: Tone::Plain,
        });
        out.push(Reach {
            what: "The raised last".to_string(),
            effect: format!("{} s", points(raising.life)),
            tone: Tone::Plain,
        });
    }
    if a == Attribute::Wisdom {
        if let Some(raising) = traits::raising(ch) {
            out.push(Reach {
                what: "Kills that rise".to_string(),
                effect: format!("{}%", points(raising.chance * 100.0)),
                tone: Tone::Plain,
            });
        }
        let gear = enchants::Gear::of(ch);
        if gear.runed > 0.0 {
            out.push(Reach {
                what: "Magic on hit".to_string(),
                effect: runed_text(gear.runed),
                tone: Tone::Plain,
            });
        }
        if poison::venom(ch) > 0.0 {
            out.push(Reach {
                what: "Poison".to_string(),
                effect: format!("{:.1} health a second a dose", poison::venom(ch)),
                tone: Tone::Plain,
            });
        }
    }
    out
}

/// What is said of an attribute that works on nothing in the kit as it
/// stands: which attribute the weapon in hand goes by in its place.
fn nothing_in_hand(ch: &Character, a: Attribute) -> Reach {
    let other = match a {
        Attribute::Strength => "Wisdom",
        Attribute::Dexterity => "Intelligence",
        _ => "another attribute",
    };
    Reach {
        what: "Nothing in hand".to_string(),
        effect: format!("{} goes by {other}", in_hand(ch)),
        tone: Tone::Plain,
    }
}

#[cfg(test)]
mod tests;
