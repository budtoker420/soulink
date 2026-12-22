//! What a weapon is worth in hands that have made it their own (spec 4.6):
//! the Apprentice's one kind, and the Swashbuckler's one-handed blades. Pure
//! game logic.
//!
//! Both are class passives that go by the weapon in hand and grow with the
//! character's level. An Apprentice's own kind ([`Character::specialty`])
//! hits harder and quicker with every level; any other kind is weaker and
//! slower by a fixed share, for good. A Swashbuckler's blades only quicken,
//! and a blow of one that lands saves part of its recovery, so the next can
//! follow on at once ([`flow`]). Bare hands are no kind of weapon, and are
//! left alone.
//!
//! The numbers are the class ideas document's where it gives them (the 40%
//! and the 30%), and otherwise chosen against what the other classes deal a
//! second, floor by floor (see the tests in [`crate::shop`]).

use crate::{
    classes::Class,
    combat::Attack,
    items::{Character, WeaponKind},
    training::Boons,
    traits::{self, Trait},
};

/// The level from which an Apprentice's own weapon grows no more: about the
/// fourth layer's boss, for one who clears every floor.
pub const MASTERED_AT: u32 = 21;
/// Damage with their own kind of weapon, as a share more, for each level
/// past the first.
pub const MASTERY_DAMAGE: f32 = 0.01;
/// Attack speed with it, as a share more, for each level past the first.
pub const MASTERY_SPEED: f32 = 0.005;
/// What any other kind of weapon loses in an Apprentice's hands, of its
/// damage and of its speed alike.
pub const UNPRACTISED: f32 = 0.4;
/// What a weapon that is not magic loses on top of that, of both, with
/// Spell Specialization.
pub const SPELLBOUND: f32 = 0.3;

/// The level from which a Swashbuckler's blades quicken no more.
pub const SEASONED_AT: u32 = 21;
/// Attack speed with a one-handed blade, as a share more, for each level
/// past the first.
pub const SEASONED_SPEED: f32 = 0.005;
/// The share of its recovery a light blow or a finisher with a one-handed
/// blade saves by landing on an enemy, while there is the stamina to pay
/// for it in full: about a dozen blows from rest, and then the flurry is
/// over until the arm is rested.
pub const FLOW: f32 = 0.3;

/// How many levels of practice count at `level`, up to those at `most`.
fn practice(level: u32, most: u32) -> f32 {
    level.clamp(1, most).saturating_sub(1) as f32
}

/// What the character's hands make of the damage and of the speed of a
/// weapon of `kind`, each as a multiple: 1 and 1 for a class with no such
/// passive.
pub fn with(ch: &Character, kind: WeaponKind) -> (f32, f32) {
    match ch.class {
        Class::Apprentice if ch.specialty == Some(kind) => {
            let levels = practice(ch.level, MASTERED_AT);
            (1.0 + MASTERY_DAMAGE * levels, 1.0 + MASTERY_SPEED * levels)
        }
        Class::Apprentice => {
            let spellbound = ch.run_trait == Some(Trait::SpellSpecialization)
                && kind.def().handling.attack != Attack::Magic;
            let left = (1.0 - UNPRACTISED) * if spellbound { 1.0 - SPELLBOUND } else { 1.0 };
            (left, left)
        }
        Class::Swashbuckler if kind.def().blade => {
            (1.0, 1.0 + SEASONED_SPEED * practice(ch.level, SEASONED_AT))
        }
        Class::Barbarian
        | Class::Ranger
        | Class::Mage
        | Class::Monk
        | Class::Necromancer
        | Class::Swashbuckler
        | Class::Rogue => (1.0, 1.0),
    }
}

/// `boons` with what the character's hands make of the weapon in them
/// ([`with`]) added. It goes on that weapon's way of attacking alone, so a
/// swordsman's practice does nothing for the magic of a rune.
pub fn practised(ch: &Character, mut boons: Boons) -> Boons {
    let Some(kind) = ch.inventory.held() else {
        return boons;
    };
    let (damage, speed) = with(ch, kind);
    let (d, s) = match kind.def().handling.attack {
        Attack::Melee => (&mut boons.melee_damage, &mut boons.melee_speed),
        Attack::Ranged => (&mut boons.ranged_damage, &mut boons.ranged_speed),
        Attack::Magic => (&mut boons.spell_power, &mut boons.cast_speed),
    };
    *d *= damage;
    *s *= speed;
    boons
}

/// The share of its recovery a blow of the weapon in hand saves by landing:
/// [`FLOW`] for a Swashbuckler with a one-handed blade, 0 for anyone else.
pub fn flow(ch: &Character) -> f32 {
    let blade = ch.inventory.held().is_some_and(|kind| kind.def().blade);
    if ch.class == Class::Swashbuckler && blade {
        FLOW
    } else {
        0.0
    }
}

/// The kind of weapon a character of `class` with `run_trait` makes their
/// own when they ask for `asked`: that, if it is one they may
/// ([`traits::specialties`]), else the first they may. None for a class that
/// makes none its own.
pub fn settle(
    class: Class,
    run_trait: Option<Trait>,
    asked: Option<WeaponKind>,
) -> Option<WeaponKind> {
    let may = traits::specialties(class, run_trait);
    asked
        .filter(|kind| may.contains(kind))
        .or_else(|| may.first().copied())
}

/// What the class's passive is worth a second with the weapon in hand,
/// damage and speed together, for the character sheet: "+15%". None for a
/// passive that has nothing of the kind to say, and for bare hands.
pub fn standing(ch: &Character) -> Option<String> {
    let (damage, speed) = with(ch, ch.inventory.held()?);
    let share = ((damage * speed - 1.0) * 100.0).round() as i32;
    (share != 0).then(|| format!("{share:+}%"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        derived,
        items::{Attribute, ItemIds, Place, Rarity, Slot},
        loot::Smith,
        rng::Rng,
    };

    /// A character of `class` at `level` with a common weapon of `kind` in
    /// hand, or bare hands.
    fn holding(class: Class, level: u32, kind: Option<WeaponKind>) -> Character {
        let mut ch = Character::new("Test", class);
        ch.level = level;
        if let Some(kind) = kind {
            let (mut rng, mut ids) = (Rng::new(1), ItemIds::new());
            let weapon = Smith::new(&mut rng, &mut ids, class, 1).weapon(kind, Rarity::Common);
            let hand = Place::Equipped(Slot::MainHand);
            assert!(ch.inventory.restore(hand, weapon));
        }
        ch
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn an_apprentice_s_own_weapon_grows_with_every_level_to_a_cap() {
        let at = |level| {
            let ch = holding(Class::Apprentice, level, Some(WeaponKind::Sword));
            with(&ch, WeaponKind::Sword)
        };
        assert_eq!(at(1), (1.0, 1.0));
        let (damage, speed) = at(6);
        assert!(close(damage, 1.05) && close(speed, 1.025));
        for level in 1..MASTERED_AT {
            assert!(at(level + 1) > at(level), "level {level}");
        }
        let most = at(MASTERED_AT);
        assert!(close(most.0, 1.2) && close(most.1, 1.1), "{most:?}");
        assert_eq!(at(MASTERED_AT + 50), most);
    }

    #[test]
    fn any_other_weapon_is_weaker_and_slower_and_bare_hands_are_left_alone() {
        // The same axe in the same hands, made their own and not.
        let mut ch = holding(Class::Apprentice, 1, Some(WeaponKind::Axe));
        assert_eq!(ch.specialty, Some(WeaponKind::Sword));
        let other = derived::weapon(&ch);
        ch.specialty = Some(WeaponKind::Axe);
        let own = derived::weapon(&ch);
        assert!(close(other.damage, own.damage * 0.6), "{other:?} {own:?}");
        assert!(close(other.windup, own.windup / 0.6));
        assert!(close(other.recover, own.recover / 0.6));
        // It is no better at any level: it is not what they practise with.
        ch.specialty = Some(WeaponKind::Sword);
        ch.level = 40;
        assert!(close(derived::weapon(&ch).damage, other.damage));
        // Bare hands are no kind of weapon.
        let bare = holding(Class::Apprentice, 9, None);
        assert_eq!(practised(&bare, Boons::NONE), Boons::NONE);
        assert_eq!(standing(&bare), None);
    }

    #[test]
    fn practice_goes_on_the_weapon_s_own_way_of_attacking_alone() {
        let ch = holding(Class::Apprentice, 1, Some(WeaponKind::Bow));
        let boons = practised(&ch, Boons::NONE);
        assert_eq!(
            Boons {
                ranged_damage: 1.0,
                ranged_speed: 1.0,
                ..boons
            },
            Boons::NONE
        );
        assert!(close(boons.ranged_damage, 0.6) && close(boons.ranged_speed, 0.6));
    }

    #[test]
    fn spell_specialization_takes_more_from_steel_and_string_and_none_from_magic() {
        let mut ch = holding(Class::Apprentice, 1, Some(WeaponKind::Sword));
        ch.run_trait = Some(Trait::SpellSpecialization);
        ch.specialty = Some(WeaponKind::Wand);
        for kind in WeaponKind::ALL {
            let (damage, speed) = with(&ch, kind);
            assert_eq!(damage, speed, "{kind:?}");
            let left = match kind {
                WeaponKind::Wand => 1.0,
                // Not their own, but magic.
                WeaponKind::Staff => 0.6,
                _ => 0.6 * 0.7,
            };
            assert!(close(damage, left), "{kind:?}: {damage}");
        }
    }

    #[test]
    fn a_run_begins_with_the_weapon_picked_and_the_fight_goes_by_it() {
        use crate::{run::Run, world::World};
        let class = Class::Apprentice;
        let spells = Some(Trait::SpellSpecialization);
        let picks = [
            (None, None, WeaponKind::Sword),
            (None, Some(WeaponKind::Bow), WeaponKind::Bow),
            (spells, Some(WeaponKind::Bow), WeaponKind::Staff),
            (spells, Some(WeaponKind::Wand), WeaponKind::Wand),
        ];
        for (t, asked, own) in picks {
            let world = World::with_specialty(Run::new(4), class, t, asked);
            let ch = &world.character;
            assert_eq!((ch.run_trait, ch.specialty), (t, Some(own)));
            assert_eq!(ch.inventory.held(), Some(own));
            assert_eq!(world.combat.fighter.weapon, derived::weapon(ch));
            assert_eq!((ch.health, ch.mana), (ch.max_health(), ch.max_mana()));
        }
        // It is nothing to a class that makes no weapon its own.
        let mage = World::with_specialty(Run::new(4), Class::Mage, None, Some(WeaponKind::Sword));
        assert_eq!(mage.character.specialty, None);
        assert_eq!(mage.character.inventory.held(), Some(WeaponKind::Wand));
    }

    #[test]
    fn no_other_class_s_weapons_are_changed() {
        for class in Class::ALL.into_iter().filter(|&c| c != Class::Apprentice) {
            for kind in WeaponKind::ALL {
                let ch = holding(class, 9, Some(kind));
                if class == Class::Swashbuckler && kind.def().blade {
                    continue;
                }
                assert_eq!(with(&ch, kind), (1.0, 1.0), "{class:?} {kind:?}");
                assert_eq!((standing(&ch), flow(&ch)), (None, 0.0));
            }
        }
    }

    #[test]
    fn a_swashbuckler_s_blades_quicken_with_every_level_to_a_cap() {
        let sword = WeaponKind::Sword;
        let at = |level| with(&holding(Class::Swashbuckler, level, Some(sword)), sword);
        assert_eq!(at(1), (1.0, 1.0));
        for level in 1..SEASONED_AT {
            let (damage, speed) = at(level + 1);
            assert!(damage == 1.0 && speed > at(level).1, "level {level}");
        }
        assert!(close(at(SEASONED_AT).1, 1.1));
        assert_eq!(at(SEASONED_AT + 50), at(SEASONED_AT));
        // Blades alone: not an axe, a mace or anything in two hands, and
        // not bare hands.
        for kind in WeaponKind::ALL.map(Some).into_iter().chain([None]) {
            let ch = holding(Class::Swashbuckler, 9, kind);
            let blade = kind.is_some_and(|k| k.def().blade);
            assert_eq!(
                blade,
                kind == Some(sword) || kind == Some(WeaponKind::Dagger),
                "{kind:?}"
            );
            assert_eq!(flow(&ch) > 0.0, blade, "{kind:?}");
            assert_eq!(standing(&ch).is_some(), blade, "{kind:?}");
        }
    }

    #[test]
    fn only_a_kind_the_class_may_pick_is_made_its_own() {
        use WeaponKind::{Greataxe, Staff, Sword, Wand};
        let spells = Some(Trait::SpellSpecialization);
        let settled = |t, asked| settle(Class::Apprentice, t, asked);
        assert_eq!(settled(None, None), Some(Sword));
        assert_eq!(settled(None, Some(Wand)), Some(Wand));
        assert_eq!(settled(None, Some(Greataxe)), Some(Sword));
        assert_eq!(settled(spells, None), Some(Staff));
        assert_eq!(settled(spells, Some(Wand)), Some(Wand));
        assert_eq!(settled(spells, Some(Sword)), Some(Staff));
        for class in Class::ALL.into_iter().filter(|&c| c != Class::Apprentice) {
            assert_eq!(settle(class, None, Some(Sword)), None, "{class:?}");
        }
    }

    #[test]
    fn the_sheet_says_what_the_hands_make_of_the_weapon_in_them() {
        let said = |level, kind| standing(&holding(Class::Apprentice, level, Some(kind)));
        assert_eq!(said(1, WeaponKind::Sword), None, "nothing to say yet");
        assert_eq!(said(11, WeaponKind::Sword).as_deref(), Some("+15%"));
        assert_eq!(said(11, WeaponKind::Bow).as_deref(), Some("-64%"));
    }

    #[test]
    fn the_words_of_the_passive_and_the_traits_say_the_numbers() {
        let says = |text: &str, share: f32| text.contains(&format!("{:.0}%", share * 100.0));
        let passive = traits::passive(Class::Apprentice).unwrap();
        assert!(says(passive.description, UNPRACTISED));
        let spells = Trait::SpellSpecialization;
        assert!(says(spells.costs().unwrap(), SPELLBOUND));
        assert!(spells.gives().contains(&traits::SPELL_LEARNING.to_string()));
        let disciplined = Trait::WellDisciplined.gives();
        assert!(disciplined.contains(&traits::DISCIPLINE.to_string()));
        // And they are what the attributes get.
        let mut ch = Character::new("Test", Class::Apprentice);
        let plain = ch.attributes();
        ch.run_trait = Some(Trait::WellDisciplined);
        for a in Attribute::ALL {
            assert_eq!(ch.attributes().get(a), plain.get(a) + 3, "{a:?}");
        }
        ch.run_trait = Some(spells);
        for a in Attribute::ALL {
            let more = match a {
                Attribute::Intelligence | Attribute::Wisdom => 4,
                _ => 0,
            };
            assert_eq!(ch.attributes().get(a), plain.get(a) + more, "{a:?}");
        }
    }
}
