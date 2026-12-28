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
    /// Monk: one blow that drives what it lands on back.
    PalmStrike,
    /// Monk: a few breaths of taking blows and keeping their force.
    IronBody,
    /// Apprentice: the one stroke it has drilled, with no charge or draw.
    MasterStroke,
    /// Apprentice: a while in which its own weapon costs nothing to use.
    SecondNature,
    /// Necromancer: a mark on one enemy, which gets up when it falls.
    DeathMark,
    /// Necromancer: everything raised bursts where it stands.
    Unbind,
    /// Swashbuckler: a dash behind the point.
    Lunge,
    /// Swashbuckler: the blade held up for the next blow, which is answered.
    EnGarde,
    /// Rogue: a step to behind an enemy.
    Shadowstep,
    /// Rogue: a stab that takes at once what the poison had still to take.
    CoupDeGrace,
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
    /// A one-handed blade: a sword or a dagger.
    Blade,
    /// The one kind of weapon its bearer has made their own.
    Own,
    /// Whatever is in hand will do.
    Nothing,
}

/// What is in hand, as a skill asks about it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InHand {
    pub weapon: Weapon,
    /// It is a one-handed blade ([`crate::weapons::WeaponDef::blade`]).
    pub blade: bool,
    /// It is the kind its bearer has made their own
    /// ([`crate::items::Character::specialty`]).
    pub own: bool,
}

impl InHand {
    /// A weapon of `kind` dealing `damage`, in the hand of one who has made
    /// that kind their own.
    #[cfg(test)]
    pub fn own(kind: crate::weapons::WeaponKind, damage: f32) -> InHand {
        InHand {
            weapon: Weapon::of(kind, damage),
            blade: kind.def().blade,
            own: true,
        }
    }

    /// `weapon` and nothing more known of it: no blade, and nobody's own.
    #[cfg(test)]
    pub fn plain(weapon: Weapon) -> InHand {
        InHand {
            weapon,
            blade: false,
            own: false,
        }
    }
}

impl Needs {
    /// Whether what is in `hand` will do.
    pub fn met_by(self, hand: &InHand) -> bool {
        match self {
            Needs::Melee => hand.weapon.attack == Attack::Melee,
            Needs::Bow => hand.weapon.attack == Attack::Ranged,
            Needs::Focus => hand.weapon.attack == Attack::Magic,
            Needs::Blade => hand.blade,
            Needs::Own => hand.own,
            Needs::Nothing => true,
        }
    }

    /// What is wanted, in words that follow "needs": "a bow".
    pub fn words(self) -> &'static str {
        match self {
            Needs::Melee => "a melee weapon",
            Needs::Bow => "a bow",
            Needs::Focus => "a staff or a wand",
            Needs::Blade => "a sword or a dagger",
            Needs::Own => "your own weapon",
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
    /// No one to do it to: nobody in the way of a skill done to one enemy,
    /// or none of the raised standing for one done to them.
    Target,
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
            Refusal::Target => format!("No one for {}", def.name),
        }
    }
}

impl Skill {
    pub const ALL: [Skill; 16] = [
        Skill::Whirl,
        Skill::WarCry,
        Skill::Volley,
        Skill::PiercingShot,
        Skill::Nova,
        Skill::Blink,
        Skill::PalmStrike,
        Skill::IronBody,
        Skill::MasterStroke,
        Skill::SecondNature,
        Skill::DeathMark,
        Skill::Unbind,
        Skill::Lunge,
        Skill::EnGarde,
        Skill::Shadowstep,
        Skill::CoupDeGrace,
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
            Skill::PalmStrike => &SkillDef {
                name: "Palm Strike",
                description: "One blow that drives its mark back, and harder into a wall.",
                slot: 0,
                cost: Cost::Stamina(22.0),
                cooldown: 7.0,
                needs: Needs::Melee,
                windup: Time::Weapon(1.1),
                recover: Time::Weapon(1.3),
                sigil: Sigil::PalmStrike,
            },
            Skill::IronBody => &SkillDef {
                name: "Iron Body",
                description: "For a few breaths blows land half as hard, and their force goes into the next blow.",
                slot: 1,
                cost: Cost::Stamina(25.0),
                cooldown: 20.0,
                needs: Needs::Nothing,
                windup: Time::Fixed(0.2),
                recover: Time::Fixed(0.3),
                sigil: Sigil::IronBody,
            },
            Skill::MasterStroke => &SkillDef {
                name: "Master Stroke",
                description: "The one stroke drilled past counting: a heavy blow, a hard arrow or a hard bolt, at once.",
                slot: 0,
                cost: Cost::Stamina(15.0),
                cooldown: 8.0,
                needs: Needs::Own,
                windup: Time::Weapon(0.8),
                recover: Time::Weapon(1.2),
                sigil: Sigil::MasterStroke,
            },
            Skill::SecondNature => &SkillDef {
                name: "Second Nature",
                description: "For 8 seconds your own weapon attacks for nothing, and each hit hurries the Master Stroke.",
                slot: 1,
                cost: Cost::Stamina(20.0),
                cooldown: 22.0,
                needs: Needs::Own,
                windup: Time::Fixed(0.15),
                recover: Time::Fixed(0.25),
                sigil: Sigil::SecondNature,
            },
            Skill::DeathMark => &SkillDef {
                name: "Death Mark",
                description: "Marks one enemy: it is hurt more, the raised go for it, and it rises when it falls.",
                slot: 0,
                cost: Cost::Mana(16.0),
                cooldown: 12.0,
                needs: Needs::Focus,
                windup: Time::Fixed(0.25),
                recover: Time::Fixed(0.3),
                sigil: Sigil::DeathMark,
            },
            Skill::Unbind => &SkillDef {
                name: "Unbind",
                description: "Every one of the raised bursts where it stands, and what that slays may rise.",
                slot: 1,
                cost: Cost::Mana(22.0),
                cooldown: 16.0,
                needs: Needs::Nothing,
                windup: Time::Fixed(0.3),
                recover: Time::Fixed(0.4),
                sigil: Sigil::Unbind,
            },
            Skill::Lunge => &SkillDef {
                name: "Lunge",
                description: "A dash behind the point at the first enemy in the way; with a blade the chain follows.",
                slot: 0,
                cost: Cost::Stamina(18.0),
                cooldown: 6.0,
                needs: Needs::Melee,
                windup: Time::Fixed(0.25),
                recover: Time::Weapon(1.0),
                sigil: Sigil::Lunge,
            },
            Skill::EnGarde => &SkillDef {
                name: "En Garde",
                description: "The blade held up: the next blow from the front is turned and answered with a thrust.",
                slot: 1,
                cost: Cost::Stamina(15.0),
                cooldown: 12.0,
                needs: Needs::Melee,
                windup: Time::Fixed(1.0),
                recover: Time::Fixed(0.5),
                sigil: Sigil::EnGarde,
            },
            Skill::Shadowstep => &SkillDef {
                name: "Shadowstep",
                description: "A step to behind an enemy near at hand, who never sees the next blow coming.",
                slot: 0,
                cost: Cost::Stamina(18.0),
                cooldown: 9.0,
                needs: Needs::Nothing,
                windup: Time::Fixed(0.0),
                recover: Time::Fixed(0.2),
                sigil: Sigil::Shadowstep,
            },
            Skill::CoupDeGrace => &SkillDef {
                name: "Coup de Grace",
                description: "A stab that takes at once all the poison had still to take, and more.",
                slot: 1,
                cost: Cost::Stamina(20.0),
                cooldown: 14.0,
                needs: Needs::Blade,
                windup: Time::Weapon(1.0),
                recover: Time::Weapon(1.3),
                sigil: Sigil::CoupDeGrace,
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
                Refusal::Target,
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
            for (slot, key) in KEY_NAMES.iter().enumerate() {
                let n = mine.iter().filter(|s| s.def().slot == slot).count();
                assert_eq!(n, 1, "{class:?} has {n} skills for {key}");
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
                let hand = InHand::plain(w);
                assert_eq!(needs.met_by(&hand), takes.contains(&w), "{needs:?} {w:?}");
            }
            assert!(!needs.words().is_empty());
        }
        // A blade is a sword or a dagger and nothing else, whoever holds
        // it; a weapon is someone's own only if they have made it so.
        for kind in WeaponKind::ALL {
            let (plain, own) = (InHand::plain(Weapon::of(kind, 5.0)), InHand::own(kind, 5.0));
            let blade = matches!(kind, WeaponKind::Sword | WeaponKind::Dagger);
            assert_eq!(Needs::Blade.met_by(&own), blade, "{kind:?}");
            assert!(!Needs::Blade.met_by(&plain), "{kind:?}");
            assert!(Needs::Own.met_by(&own) && !Needs::Own.met_by(&plain));
        }
        assert!(!Needs::Own.met_by(&InHand::plain(FISTS)));
        for needs in [Needs::Blade, Needs::Own] {
            assert!(!needs.words().is_empty());
        }

        assert_eq!(Time::Weapon(1.5).seconds(0.4), 0.4 * 1.5);
        assert_eq!(Time::Fixed(0.25).seconds(0.4), 0.25);
    }
}

/// The skills in the running game: learned from the trainer's list, on
/// their keys, through the world's own tick.
#[cfg(test)]
mod in_the_world {
    use super::*;
    use crate::{
        combat::{self, Enemy, EnemyKind, Event},
        derived,
        items::Class,
        run::Run,
        save::format::Save,
        training,
        world::{SKILL_KEYS, World},
    };
    use engine::InputState;

    const DT: f32 = 1.0 / 60.0;
    /// Where Wisdom stands among a character's attributes.
    const WISDOM: usize = 5;

    /// A world with no enemies, playing `class` at a level that makes
    /// everything trainable, with coin for all of it.
    fn calm(class: Class) -> World {
        let mut world = World::with_class(Run::new(1), class);
        world.combat.enemies.clear();
        world.combat.props.clear();
        world.character.level = 10;
        world.character.currency = 100_000;
        training::refresh(&mut world.character);
        world
    }

    /// The classes that have skills to learn: every one of them.
    fn skilled() -> impl Iterator<Item = Class> {
        Class::ALL
            .into_iter()
            .filter(|&c| training::catalogue(c).iter().any(|d| d.skill.is_some()))
    }

    /// Pays the trainer for both of the class's skills.
    fn learn_both(world: &mut World) -> [Skill; SLOTS] {
        let class = world.character.class;
        let mut learned = Vec::new();
        for (i, def) in training::catalogue(class).iter().enumerate() {
            if let Some(skill) = def.skill {
                training::train(&mut world.character, i).unwrap();
                learned.push(skill);
            }
        }
        world.apply_gear();
        learned.sort_by_key(|s| s.def().slot);
        learned.try_into().expect("two skills a class")
    }

    /// One tick with `slot`'s key pressed, then `seconds` with none.
    fn press(world: &mut World, slot: usize, seconds: f32) -> Vec<Event> {
        let mut input = InputState::default();
        input.key(SKILL_KEYS[slot], true);
        world.tick(&input, DT);
        let mut events = world.events.clone();
        input.end_tick();
        input.key(SKILL_KEYS[slot], false);
        for _ in 0..(seconds / DT).round() as u32 {
            world.tick(&input, DT);
            events.extend(world.events.iter().copied());
            input.end_tick();
        }
        events
    }

    fn landed(events: &[Event], skill: Skill) -> usize {
        events
            .iter()
            .filter(|e| matches!(e, Event::SkillLanded { skill: s, .. } if *s == skill))
            .count()
    }

    #[test]
    fn the_keys_do_nothing_until_a_skill_is_trained() {
        for class in Class::ALL {
            let mut world = calm(class);
            assert_eq!(world.combat.fighter.skills, [None; SLOTS]);
            for (slot, key) in KEY_NAMES.iter().enumerate() {
                let fighter = world.combat.fighter.clone();
                let events = press(&mut world, slot, 0.2);
                assert!(events.is_empty(), "{class:?} {key}: {events:?}");
                assert_eq!(world.notice(), None);
                assert_eq!(world.combat.fighter.swing, fighter.swing);
                assert_eq!(world.combat.fighter.stamina, fighter.stamina);
            }
        }
    }

    #[test]
    fn each_class_s_skills_go_on_their_keys_once_paid_for_and_work() {
        for class in skilled() {
            let mut world = calm(class);
            let coin = world.character.currency;
            let skills = learn_both(&mut world);
            assert_eq!(
                world.character.currency,
                coin - training::SKILL_PRICES.iter().sum::<u64>() * 9 / 10,
                "a Human pays a tenth less"
            );
            assert_eq!(world.combat.fighter.skills, skills.map(Some));
            assert_eq!(training::skills(&world.character), skills.map(Some));
            for (slot, skill) in skills.into_iter().enumerate() {
                let def = skill.def();
                assert_eq!(def.slot, slot);
                // The class sets out with what its skills need in hand.
                assert_eq!(
                    world.combat.fighter.skill_refusal(slot),
                    None,
                    "{}",
                    def.name
                );
                // One with no one to be done to on an empty floor is
                // refused for that, with nothing spent, and is tried where
                // its own tests give it someone.
                let (at, forward) = (world.player.pos, world.player.forward());
                if world.combat.lacking(&world.floor, skill, at, forward) {
                    let why = Refusal::Target;
                    let events = press(&mut world, slot, 0.1);
                    assert_eq!(events, [Event::SkillRefused { skill, why }]);
                    assert_eq!(world.notice(), Some(why.message(skill).as_str()));
                    assert_eq!(world.combat.fighter.cooldowns[slot], 0.0);
                    continue;
                }
                let events = press(&mut world, slot, 1.5);
                assert_eq!(events[0], Event::SkillStarted { skill });
                assert_eq!(landed(&events, skill), 1, "{}", def.name);
                let refused = |e: &Event| matches!(e, Event::SkillRefused { .. });
                assert!(!events.iter().any(refused), "{}", def.name);
                // It waits as long as its row and the character's Wisdom
                // say, and says so if asked again too soon.
                let length = def.cooldown * derived::cooldown(&world.character);
                assert_eq!(world.combat.fighter.cooldown_lengths[slot], length);
                assert!(world.combat.fighter.cooldowns[slot] > length - 1.6);
                let again = press(&mut world, slot, 0.1);
                assert_eq!(
                    again,
                    [Event::SkillRefused {
                        skill,
                        why: Refusal::Cooldown
                    }]
                );
                assert_eq!(
                    world.notice(),
                    Some(Refusal::Cooldown.message(skill).as_str())
                );
            }
        }
    }

    #[test]
    fn a_whirl_fells_what_stands_behind_and_a_war_cry_stops_a_blow() {
        let mut world = calm(Class::Barbarian);
        learn_both(&mut world);
        let here = world.player.pos;
        let back = -world.player.forward();
        let mut ghoul = Enemy::new(EnemyKind::Ghoul, false, 1, here + back * 0.9);
        ghoul.health = 5.0;
        world.combat.enemies.push(ghoul);
        let kills = world.kills;
        press(&mut world, 0, 1.0);
        assert_eq!(world.kills, kills + 1);

        // A skeleton come to strike is thrown off its footing instead.
        let ahead = world.player.pos + world.player.forward() * 1.5;
        world
            .combat
            .enemies
            .push(Enemy::new(EnemyKind::Skeleton, false, 1, ahead));
        let health = world.combat.fighter.health;
        let events = press(&mut world, 1, 0.6);
        assert_eq!(landed(&events, Skill::WarCry), 1);
        let foe = world.combat.enemies.last().unwrap();
        assert!(foe.is_staggered(), "{:?}", foe.mind);
        assert_eq!(world.combat.fighter.health, health);
    }

    #[test]
    fn a_volley_puts_three_arrows_in_the_air_and_a_piercing_shot_one() {
        let mut world = calm(Class::Ranger);
        learn_both(&mut world);
        let fired = |events: &[Event]| {
            events
                .iter()
                .filter(|e| matches!(e, Event::ShotFired { .. }))
                .count()
        };
        assert_eq!(fired(&press(&mut world, 0, 1.2)), combat::VOLLEY_ARROWS);
        assert_eq!(fired(&press(&mut world, 1, 1.2)), 1);
        // Without the bow neither will start, and each says what it wants.
        world.combat.fighter.weapon = combat::SWORD;
        world.combat.fighter.cooldowns = [0.0; SLOTS];
        let events = press(&mut world, 0, 0.1);
        assert_eq!(
            events,
            [Event::SkillRefused {
                skill: Skill::Volley,
                why: Refusal::Weapon
            }]
        );
        assert_eq!(world.notice(), Some("Volley needs a bow"));
    }

    #[test]
    fn a_nova_hurls_back_what_crowds_the_mage_and_a_blink_is_not_smeared() {
        let mut world = calm(Class::Mage);
        learn_both(&mut world);
        let here = world.player.pos;
        let side = world.player.forward().perp();
        for d in [side, -side] {
            world
                .combat
                .enemies
                .push(Enemy::new(EnemyKind::Skeleton, false, 1, here + d * 1.2));
        }
        let health = world.combat.enemies[0].health;
        let mana = world.combat.fighter.mana;
        let events = press(&mut world, 0, 1.0);
        assert_eq!(landed(&events, Skill::Nova), 1);
        for e in &world.combat.enemies {
            assert!(e.health < health, "{}", e.health);
            assert!(e.pos.distance(here) > 1.5, "not thrown back: {}", e.pos);
        }
        assert!(world.combat.fighter.mana < mana);

        // The step is taken in one tick, and the eye goes with it at once.
        world.combat.enemies.clear();
        let from = world.player.pos;
        let mut input = InputState::default();
        input.key(SKILL_KEYS[1], true);
        world.tick(&input, DT);
        input.end_tick();
        input.key(SKILL_KEYS[1], false);
        world.tick(&input, DT);
        let gone = world.player.pos.distance(from);
        assert!(
            gone > 0.2 && gone <= combat::BLINK_DISTANCE + 1e-3,
            "{gone}"
        );
        assert_eq!(world.player.prev_pos, world.player.pos);
        assert!(!crate::collision::overlaps_wall(
            &world.floor,
            world.player.pos,
            crate::player::RADIUS
        ));
    }

    #[test]
    fn wisdom_shortens_the_wait_and_gear_changes_do_not_reset_it() {
        let mut world = calm(Class::Mage);
        learn_both(&mut world);
        let scale = derived::cooldown(&world.character);
        assert!(scale < 1.0, "a Mage is wise: {scale}");
        assert_eq!(world.combat.fighter.cooldown_scale, scale);
        // Wiser still, the next one is shorter; the one running is not
        // touched, by that or by anything else that brings the fighter in
        // line with the character.
        press(&mut world, 1, 0.5);
        let running = world.combat.fighter.cooldowns;
        world.character.base.0[WISDOM] += 10;
        world.apply_gear();
        assert_eq!(world.combat.fighter.cooldowns, running);
        let wiser = derived::cooldown(&world.character);
        assert!((wiser - (scale - 0.1)).abs() < 1e-5, "{wiser}");
        press(&mut world, 0, 0.5);
        assert_eq!(
            world.combat.fighter.cooldown_lengths[0],
            Skill::Nova.def().cooldown * wiser
        );
        // A fool waits longer, and no one waits outside the limits.
        let barbarian = calm(Class::Barbarian);
        assert!(derived::cooldown(&barbarian.character) > 1.0);
        let (low, high) = derived::COOLDOWN_RANGE;
        world.character.base.0[WISDOM] += 500;
        assert_eq!(derived::cooldown(&world.character), low);
        world.character.base.0[WISDOM] -= 5000;
        assert_eq!(derived::cooldown(&world.character), high);
    }

    #[test]
    fn a_cooldown_modifier_worn_has_a_skill_ready_sooner() {
        use crate::modifiers::{Modifier, test_support};
        // Seconds from the press to the skill being ready again.
        let wait = |worn: &[(Modifier, u32)]| {
            let mut world = calm(Class::Barbarian);
            learn_both(&mut world);
            test_support::wear(&mut world.character, worn);
            world.apply_gear();
            press(&mut world, 0, 0.0);
            let mut waited = 0.0;
            while world.combat.fighter.cooldowns[0] > 0.0 {
                world.tick(&InputState::default(), DT);
                waited += DT;
                assert!(waited < 60.0);
            }
            waited
        };
        let (plain, sooner) = (
            wait(&[]),
            wait(&[(Modifier::Cooldown, Modifier::Cooldown.def().cap)]),
        );
        let want = plain * (1.0 - test_support::most(Modifier::Cooldown));
        assert!((sooner - want).abs() < 0.05, "{sooner} for {want}");
    }

    /// Every skill that strengthens the player for a while, and for how
    /// long. A Death Mark is on an enemy, and Wisdom alone could always keep
    /// one up.
    fn strengthening() -> [(Skill, f32); 5] {
        let on_guard = Skill::EnGarde.def().windup.seconds(0.0);
        [
            // With all that Flow State adds.
            (
                Skill::SecondNature,
                combat::SECOND_NATURE_TIME + combat::FLOW_MOST,
            ),
            (Skill::IronBody, combat::IRON_TIME),
            (Skill::Shadowstep, combat::UNSEEN_TIME),
            (Skill::WarCry, combat::WAR_CRY_STAGGER),
            (Skill::EnGarde, on_guard),
        ]
    }

    /// The least a wait can be scaled to: as wise as can be, with all the
    /// cooldown gear can give.
    fn shortest() -> f32 {
        use crate::modifiers::{Modifier, test_support};
        derived::COOLDOWN_RANGE.0 * (1.0 - test_support::most(Modifier::Cooldown))
    }

    #[test]
    fn no_skill_strengthens_the_player_for_longer_than_its_shortest_wait() {
        let over: Vec<String> = strengthening()
            .into_iter()
            .filter_map(|(skill, lasts)| {
                let wait = skill.def().cooldown * shortest();
                (lasts > wait).then(|| format!("{skill:?} lasts {lasts} s of {wait:.2}"))
            })
            .collect();
        assert!(over.is_empty(), "{over:?}");
    }

    #[test]
    fn nor_for_longer_than_a_wait_that_resolve_cuts_with_every_block_it_counts() {
        use crate::{combat::Outcome, enchants::Enchant};
        let north = engine::glam::Vec2::NEG_Y;
        let grid = crate::grid::AsciiGrid::new(&["###", "#.#", "###"]);
        let mut pos = engine::glam::Vec2::new(1.5, 1.5);
        let guard = combat::Controls {
            guard: true,
            ..Default::default()
        };
        let mut over = Vec::new();
        for (skill, lasts) in strengthening() {
            // The skill has just taken hold. The guard is up from the first,
            // a blow comes whenever Resolve would count one, and there is
            // health and stamina for every one of them: more than anyone
            // could do.
            let slot = skill.def().slot;
            let wait = skill.def().cooldown * shortest();
            let mut c = combat::Combat::new();
            let f = &mut c.fighter;
            f.gear.resolve = Enchant::Resolve.def().cap as f32 / 100.0;
            (f.cooldowns[slot], f.cooldown_lengths[slot]) = (wait, wait);
            match skill {
                Skill::SecondNature => f.nature = lasts,
                Skill::IronBody => f.iron = lasts,
                _ => {}
            }
            f.stance = combat::Stance::Guarding { t: 1.0 };
            let mut waited = 0.0;
            while c.fighter.cooldowns[slot] > 0.0 {
                c.tick(&grid, &mut pos, north, guard, DT, &mut Vec::new());
                waited += DT;
                assert!(waited < 60.0, "{skill:?} never came back");
                let f = &mut c.fighter;
                (f.health, f.stamina) = (f.max_health, f.max_stamina);
                if f.resolved <= 0.0 {
                    let outcome = f.receive(1.0, north, north, &mut Vec::new());
                    assert_eq!(outcome, Outcome::Blocked);
                }
            }
            if lasts > waited {
                over.push(format!("{skill:?} lasts {lasts} s of {waited:.2}"));
            }
        }
        assert!(over.is_empty(), "{over:?}");
    }

    #[test]
    fn a_trained_skill_is_saved_by_its_key_and_comes_back_on_its_key() {
        for class in skilled() {
            let mut world = calm(class);
            let skills = learn_both(&mut world);
            press(&mut world, 0, 0.3);
            let save = world.to_save(0).expect("a living character is saved");
            let text = save.to_text();
            let line = text
                .lines()
                .find(|l| l.starts_with("trained ="))
                .expect("a trained line");
            for def in training::catalogue(class) {
                assert_eq!(
                    line.split_whitespace().any(|w| w == def.key),
                    def.skill.is_some(),
                    "{line}"
                );
            }
            let back = World::from_save(&Save::parse(&text).unwrap());
            assert_eq!(back.combat.fighter.skills, skills.map(Some));
            // A wait is over in a moment and is not kept.
            assert_eq!(back.combat.fighter.cooldowns, [0.0; SLOTS]);
            assert_eq!(back.combat.fighter.acting, None);
        }
    }
}
