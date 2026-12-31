//! Tests of the sheet: that what it says is what the fight does.

use super::*;
use crate::{
    enchants::Enchantment,
    items::{Attributes, BELT_SIZE, Class, Consumable, ItemId, ItemIds, sample_character},
    loot::{Smith, starting_character},
    modifiers::Modification,
    races::Race,
    rng::Rng,
    training,
};

/// `ch` with everything their class can learn trained.
fn learned(mut ch: Character) -> Character {
    training::refresh(&mut ch);
    let class = ch.class;
    for (i, perk) in ch.perks.iter_mut().enumerate() {
        // Of a pick, the first.
        if training::rival(class, i).is_none_or(|r| r > i) {
            perk.state = PerkState::Trained;
        }
    }
    ch
}

/// `ch` with `kind` in the main hand in place of whatever was there, and
/// nothing in the off hand.
fn holding(mut ch: Character, kind: WeaponKind) -> Character {
    let _ = ch.inventory.take(Place::Equipped(Slot::OffHand));
    let _ = ch.inventory.take(Place::Equipped(Slot::MainHand));
    let (mut rng, mut ids) = (Rng::new(7), ItemIds::starting_at(5000));
    let weapon = Smith::new(&mut rng, &mut ids, ch.class, 3).weapon(kind, Rarity::Rare);
    assert!(
        ch.inventory
            .restore(Place::Equipped(Slot::MainHand), weapon)
    );
    ch
}

/// `ch` with nothing in either hand.
fn bare(mut ch: Character) -> Character {
    let _ = ch.inventory.take(Place::Equipped(Slot::OffHand));
    let _ = ch.inventory.take(Place::Equipped(Slot::MainHand));
    ch
}

/// A plain piece for `slot` that carries `enchants` and nothing else.
fn charm(id: u32, name: &str, kind: ItemKind, enchants: &[(Enchant, u32)]) -> Item {
    Item {
        id: ItemId(id),
        name: name.to_string(),
        rarity: Rarity::Epic,
        kind,
        bonuses: Attributes::ZERO,
        item_level: 1,
        enchants: enchants
            .iter()
            .map(|&(kind, power)| Enchantment { kind, power })
            .collect(),
        modifiers: Vec::new(),
    }
}

/// `ch` wearing `item` in `slot`, in place of whatever was there.
fn wearing(mut ch: Character, slot: Slot, item: Item) -> Character {
    let _ = ch.inventory.take(Place::Equipped(slot));
    assert!(ch.inventory.restore(Place::Equipped(slot), item));
    ch
}

/// `ch` with every enchant there is on a ring, a little of each.
fn enchanted(ch: Character) -> Character {
    let all: Vec<(Enchant, u32)> = Enchant::ALL.into_iter().map(|e| (e, 12)).collect();
    wearing(
        ch,
        Slot::RingLeft,
        charm(9000, "Ring of Everything", ItemKind::Ring, &all),
    )
}

/// A plain piece for `slot` that carries `modifiers` and nothing else.
fn token(id: u32, name: &str, kind: ItemKind, modifiers: &[(Modifier, u32)]) -> Item {
    let modifiers = modifiers.iter();
    Item {
        modifiers: modifiers
            .map(|&(kind, power)| Modification { kind, power })
            .collect(),
        ..charm(id, name, kind, &[])
    }
}

/// `ch` with every modifier an item lists on a ring, a little of each.
fn modified(ch: Character) -> Character {
    let mut all: Vec<(Modifier, u32)> = Modifier::ALL.into_iter().map(|m| (m, 12)).collect();
    all.retain(|&(m, _)| m != Modifier::AllAttributes);
    wearing(
        ch,
        Slot::RingRight,
        token(9001, "Ring of All Else", ItemKind::Ring, &all),
    )
}

/// `ch` with `kind` of rest taken, its buff still running.
fn rested(mut ch: Character, kind: rest::Kind) -> Character {
    ch.rests.take(kind, 3);
    ch
}

/// `ch` with their trait well counted up.
fn counted(mut ch: Character) -> Character {
    ch.trait_state.rage = 60.0;
    ch.trait_state.frenzy = 90.0;
    ch.trait_state.stacks = 47;
    ch.trait_state.surges = 9;
    ch.trait_state.floors = 6;
    ch
}

/// A good many characters, of every class and trait, dressed and armed and
/// rested every which way.
fn everyone() -> Vec<Character> {
    let mut out = Vec::new();
    for class in Class::ALL {
        let traits: Vec<Option<Trait>> = std::iter::once(None)
            .chain(Trait::of(class).map(Some))
            .collect();
        for run_trait in traits {
            let with = |mut ch: Character| {
                ch.run_trait = run_trait;
                ch.specialty = mastery::settle(class, run_trait, ch.specialty);
                ch
            };
            out.push(with(Character::new("Plain", class)));
            let mut ids = ItemIds::new();
            out.push(with(starting_character(class, 3, &mut ids)));
            for seed in 1..=2 {
                let ch = with(sample_character(class, seed));
                out.push(ch.clone());
                out.push(counted(learned(ch.clone())));
                out.push(rested(learned(ch.clone()), rest::Kind::Long));
                out.push(enchanted(rested(ch.clone(), rest::Kind::Short)));
                out.push(bare(enchanted(learned(ch.clone()))));
                out.push(modified(enchanted(learned(ch.clone()))));
                out.push(bare(modified(ch.clone())));
                for kind in [
                    WeaponKind::Sword,
                    WeaponKind::Greataxe,
                    WeaponKind::Bow,
                    WeaponKind::Staff,
                    WeaponKind::Dagger,
                ] {
                    let mut armed = holding(counted(learned(ch.clone())), kind);
                    armed.level = 15;
                    out.push(modified(armed.clone()));
                    out.push(armed);
                }
            }
        }
    }
    // Every relic worn and every bargain struck.
    let (mut dice, mut ids) = (Rng::new(5), ItemIds::starting_at(9000));
    for (i, relic) in Relic::ALL.into_iter().enumerate() {
        let class = Class::ALL[i % Class::ALL.len()];
        let mut ch = learned(sample_character(class, 1));
        ch.bargains = Bargain::ALL.to_vec();
        ch.bargains.retain(|b| b.def().lasts != Lasts::Once);
        let item = crate::loot::relic(relic, class, 4, &mut dice, &mut ids);
        // Some want both hands, or the one beside them.
        if matches!(
            item.kind,
            ItemKind::Weapon { .. } | ItemKind::OffHand { .. }
        ) {
            ch = bare(ch);
        }
        let slot = item.slots()[0];
        out.push(wearing(ch, slot, item));
    }
    // Of every race, dealt out among them.
    let mut rng = Rng::new(29);
    for ch in &mut out {
        ch.race = Race::ALL[rng.below(6) as usize];
    }
    out
}

/// A word on who `ch` is, for a failing assertion.
fn who(ch: &Character) -> String {
    format!(
        "{:?} {:?} {:?} level {} holding {:?}",
        ch.race,
        ch.class,
        ch.run_trait,
        ch.level,
        ch.inventory.held()
    )
}

#[test]
fn every_line_s_parts_come_to_what_the_fight_has() {
    for ch in everyone() {
        let (_, keys) = bonuses(&ch);
        for r in reckon(&ch, 3, &keys) {
            let slack = match r.line.stat {
                // Whole points, rounded by the fight.
                Stat::Health | Stat::Mana => 0.5 + 1e-3,
                _ => 1e-3 * r.engine.abs().max(1.0),
            };
            assert!(
                (r.tally - r.engine).abs() <= slack,
                "{:?} of {}: the parts come to {}, the fight has {} ({:?})",
                r.line.stat,
                who(&ch),
                r.tally,
                r.engine,
                r.line.parts,
            );
        }
    }
}

#[test]
fn the_lines_are_all_there_in_order_and_point_at_real_bonuses() {
    for ch in everyone() {
        let sheet = Sheet::of(&ch, 3);
        let stats: Vec<Stat> = sheet.lines.iter().map(|l| l.stat).collect();
        assert_eq!(stats, Stat::ALL, "{}", who(&ch));
        for line in &sheet.lines {
            assert_eq!(line.group, line.stat.group());
            assert!(!line.parts.is_empty() || line.stat == Stat::Armour);
            for part in &line.parts {
                assert!(!part.name.is_empty(), "{:?} of {}", line.stat, who(&ch));
                assert!(!part.amount.is_empty());
                if let Some(i) = part.bonus {
                    assert!(i < sheet.bonuses.len());
                    // What a part comes from feeds the line it is a part of.
                    assert!(
                        sheet.bonuses[i].stats.contains(&line.stat),
                        "{} is a part of {:?} and does not say so ({})",
                        sheet.bonuses[i].name,
                        line.stat,
                        who(&ch)
                    );
                }
            }
        }
        for bonus in &sheet.bonuses {
            assert!(!bonus.name.is_empty() && !bonus.from.is_empty());
            assert!(!bonus.gives.is_empty(), "{} gives nothing", bonus.name);
            // One that is idle has nothing live to show for itself.
            // (But for a relic's price, which is asked all the same.)
            if bonus.idle.is_some() {
                let price = |g: &Gift| bonus.origin == Origin::Relic && g.tone == Tone::Bad;
                let still = |g: &Gift| g.live == price(g);
                assert!(bonus.gives.iter().all(still), "{}", bonus.name);
            }
        }
    }
}

#[test]
fn a_relic_that_can_do_nothing_says_why() {
    let idle = |ch: &Character, relic| {
        let mut ch = ch.clone();
        let (mut rng, mut ids) = (Rng::new(5), ItemIds::starting_at(9000));
        let item = crate::loot::relic(relic, ch.class, 4, &mut rng, &mut ids);
        let at = ch.inventory.add(item).unwrap();
        ch.inventory.equip(at).unwrap();
        let sheet = Sheet::of(&ch, 1);
        let mut all = sheet.bonuses.iter();
        let found = all.find(|b| b.from == "Relic").unwrap();
        assert_eq!(found.name, relic.def().name);
        assert_eq!(found.gives[0].live, found.idle.is_none());
        assert!(found.gives[1].live, "the price is paid all the same");
        found.idle.clone()
    };
    let of = |class| bare(Character::new("Test", class));
    let fighter = of(Class::Barbarian);
    let mut rich = fighter.clone();
    rich.currency = 1;
    let mage = of(Class::Mage);
    let cases = [
        (
            &fighter,
            Relic::Tollkeeper,
            Some("Needs coin in your purse"),
        ),
        (&rich, Relic::Tollkeeper, None),
        (
            &fighter,
            Relic::UnburiedCrown,
            Some("Nobody fights beside you"),
        ),
        (&of(Class::Necromancer), Relic::UnburiedCrown, None),
        (&fighter, Relic::Mirrorwall, None),
        (
            &holding(mage.clone(), WeaponKind::Wand),
            Relic::Mirrorwall,
            Some("Needs a melee weapon or bare hands to block with"),
        ),
        (&fighter, Relic::RedTithe, Some("Nothing you do takes mana")),
        (
            &holding(mage.clone(), WeaponKind::Staff),
            Relic::RedTithe,
            None,
        ),
        (&learned(mage), Relic::RedTithe, None),
        (&fighter, Relic::Winterhem, None),
    ];
    for (ch, relic, why) in cases {
        assert_eq!(idle(ch, relic).as_deref(), why, "{relic:?}");
    }
    // The Tollkeeper's figure is told as the coin stands.
    rich.currency = 375;
    let item = crate::loot::relic(
        Relic::Tollkeeper,
        rich.class,
        4,
        &mut Rng::new(5),
        &mut ItemIds::starting_at(9000),
    );
    let sheet = Sheet::of(&wearing(rich, Slot::MainHand, item), 1);
    let told = |b: &Bonus| b.gives.iter().any(|g| g.text == "Now +7.5% damage");
    assert!(sheet.bonuses.iter().any(told));
}

#[test]
fn everything_said_is_plain_ascii() {
    for ch in everyone() {
        let sheet = Sheet::of(&ch, 3);
        let mut said: Vec<&str> = Vec::new();
        for l in &sheet.lines {
            said.extend([l.label.as_str(), l.value.as_str(), l.what.as_str()]);
            said.extend(l.note.as_deref());
            said.extend(
                l.parts
                    .iter()
                    .flat_map(|p| [p.name.as_str(), p.amount.as_str()]),
            );
            said.extend(
                l.reaches
                    .iter()
                    .flat_map(|r| [r.what.as_str(), r.effect.as_str()]),
            );
        }
        for b in &sheet.bonuses {
            said.extend([b.name.as_str(), b.from.as_str()]);
            said.extend(b.idle.as_deref());
            said.extend(b.gives.iter().map(|g| g.text.as_str()));
            said.extend(
                b.reaches
                    .iter()
                    .flat_map(|r| [r.what.as_str(), r.effect.as_str()]),
            );
        }
        for text in said {
            assert!(
                text.is_ascii() && !text.is_empty(),
                "{text:?} ({})",
                who(&ch)
            );
        }
    }
}

/// Whether the modifier or the enchant `part` comes from is carried by what
/// is worn in `slot`.
fn carried_in(ch: &Character, keys: &[Key], part: &Part, slot: Slot) -> bool {
    let Some(item) = ch.inventory.equipped(slot) else {
        return false;
    };
    match part.bonus.map(|i| keys[i]) {
        Some(Key::Modifier(kind)) => item.modifiers.iter().any(|m| m.kind == kind),
        Some(Key::Enchant(kind)) => item.enchants.iter().any(|e| e.kind == kind),
        _ => false,
    }
}

#[test]
fn whatever_a_bonus_moves_names_it_among_its_parts() {
    // Take each bonus away in turn: every number that comes out different
    // must have said so, by a part of that bonus's own, by an attribute the
    // bonus moves, or (for a piece of gear) by a modifier or an enchant the
    // piece carries.
    for ch in everyone() {
        let (_, keys) = bonuses(&ch);
        let sheet = Sheet::of(&ch, 3);
        let now = Figures::of(&ch);
        for (i, key) in keys.iter().enumerate() {
            let Some(less) = without(&ch, *key) else {
                continue;
            };
            let changed = now.changes(&Figures::of(&less));
            let moved = |a: Attribute| changed.iter().any(|c| c.stat == Some(Stat::Attribute(a)));
            for change in &changed {
                let Some(stat) = change.stat else { continue };
                let line = sheet.line(stat).expect("a line");
                let told = line.parts.iter().any(|p| {
                    p.bonus == Some(i)
                        || matches!(p.origin, Origin::Attribute(a) if moved(a))
                        || matches!(key, Key::Item(slot) if carried_in(&ch, &keys, p, *slot))
                });
                assert!(
                    told,
                    "{} moves {:?} ({} to {}) of {} and no part says so: {:?}",
                    sheet.bonuses[i].name,
                    stat,
                    change.without,
                    change.now,
                    who(&ch),
                    line.parts
                );
                // And the bonus lights that number.
                assert!(sheet.bonuses[i].stats.contains(&stat));
            }
        }
    }
}

#[test]
fn a_bonus_says_what_it_changes_with_and_without() {
    let mut ch = learned(Character::new("Test", Class::Barbarian));
    ch.health = ch.max_health();
    let sheet = Sheet::of(&ch, 1);
    let hide = sheet
        .bonuses
        .iter()
        .find(|b| b.name == "Thick Hide")
        .expect("the perk");
    assert_eq!(hide.origin, Origin::Perk);
    assert_eq!(hide.from, "Perk");
    assert_eq!(hide.stats, [Stat::Health]);
    assert!(hide.idle.is_none() && hide.gives[0].live);
    // 50 and 10 a point of 14 Vitality, and 15% more.
    assert_eq!(ch.max_health(), 219);
    assert_eq!(
        hide.reaches,
        [Reach {
            what: "Health".to_string(),
            effect: "219, 190 without".to_string(),
            tone: Tone::Good,
        }]
    );
    let health = sheet.line(Stat::Health).unwrap();
    let said: Vec<(&str, &str)> = health
        .parts
        .iter()
        .map(|p| (p.name.as_str(), p.amount.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            ("Everyone", "50"),
            ("Vitality 14", "+140"),
            ("Thick Hide", "+15%")
        ]
    );
    // The part points back at the perk.
    let at = sheet.bonuses.iter().position(|b| b.name == "Thick Hide");
    assert_eq!(health.parts[2].bonus, at);
}

#[test]
fn an_attribute_says_where_its_points_come_from_and_what_they_do() {
    let mut ch = Character::new("Test", Class::Barbarian);
    assert!(ch.gain_xp(100) == 1 && ch.spend_point(Attribute::Strength));
    let mut bonus = Attributes::ZERO;
    bonus.set(Attribute::Strength, 4);
    bonus.set(Attribute::Agility, -2);
    let ring = Item {
        bonuses: bonus,
        ..charm(1, "Band of the Ox", ItemKind::Ring, &[])
    };
    let ch = rested(wearing(ch, Slot::RingLeft, ring), rest::Kind::Long);
    let sheet = Sheet::of(&ch, 1);
    let strength = sheet.line(Stat::Attribute(Attribute::Strength)).unwrap();
    // 15, one spent, four worn: 20, and a fifth more for the sleep.
    assert_eq!(strength.value, "24");
    assert_eq!(strength.rested, Some(rest::Kind::Long));
    let said: Vec<(Origin, &str, &str)> = strength
        .parts
        .iter()
        .map(|p| (p.origin, p.name.as_str(), p.amount.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            (Origin::Class, "Barbarian", "15"),
            (Origin::Level, "Points spent", "+1"),
            (Origin::Gear(Rarity::Epic), "Band of the Ox", "+4"),
            (Origin::Rest(rest::Kind::Long), "Well Rested", "+4"),
        ]
    );
    // Bare hands go by Strength: 28% more at 24.
    assert_eq!(
        strength.reaches,
        [Reach {
            what: "Damage".to_string(),
            effect: format!("+28%, {} in all", sheet.line(Stat::Damage).unwrap().value),
            tone: Tone::Good,
        }]
    );
    // The ring's cost is told as one, and what it does to the rest.
    let agility = sheet.line(Stat::Attribute(Attribute::Agility)).unwrap();
    let ring_part = agility.parts.iter().find(|p| p.name == "Band of the Ox");
    assert_eq!(
        ring_part.map(|p| (p.amount.as_str(), p.tone)),
        Some(("-2", Tone::Bad))
    );
    let band = sheet
        .bonuses
        .iter()
        .find(|b| b.name == "Band of the Ox")
        .unwrap();
    assert_eq!(band.from, "On the left hand");
    for stat in [
        Stat::Attribute(Attribute::Strength),
        Stat::Attribute(Attribute::Agility),
        Stat::Stamina,
        Stat::StaminaRegen,
        Stat::Damage,
        Stat::Pace,
    ] {
        assert!(band.stats.contains(&stat), "{stat:?}");
        assert!(
            band.reaches.iter().any(|r| r.what == stat.label()),
            "{stat:?}: {:?}",
            band.reaches
        );
    }
    // The rest comes first, with its time, and moves every attribute.
    let rest = &sheet.bonuses[0];
    assert_eq!(rest.name, "Well Rested");
    assert!(rest.from.starts_with("Long rest, ") && rest.from.ends_with(" left"));
    for a in Attribute::ALL {
        assert!(rest.stats.contains(&Stat::Attribute(a)));
    }
}

#[test]
fn what_needs_another_weapon_says_so_and_goes_quiet() {
    // A Mage with a staff: the passive and the perks on magic all count.
    let mage = holding(
        learned(Character::new("Test", Class::Mage)),
        WeaponKind::Staff,
    );
    let sheet = Sheet::of(&mage, 1);
    let books = sheet
        .bonuses
        .iter()
        .find(|b| b.name == "Cracked the Books")
        .unwrap();
    assert_eq!(books.from, "Mage's passive");
    assert!(books.idle.is_none());
    for stat in [Stat::Mana, Stat::Damage, Stat::Speed] {
        assert!(books.stats.contains(&stat), "{stat:?}");
        assert!(books.reaches.iter().any(|r| r.what == stat.label()));
    }
    let damage = sheet.line(Stat::Damage).unwrap();
    assert!(damage.parts.iter().any(|p| p.name.starts_with("Wisdom ")));
    assert!(
        damage
            .parts
            .iter()
            .any(|p| p.name == "Cracked the Books" && p.amount == "+20%")
    );
    let magic: Vec<&Bonus> = sheet
        .bonuses
        .iter()
        .filter(|b| b.origin == Origin::Perk && b.stats.contains(&Stat::Damage))
        .collect();
    assert!(!magic.is_empty() && magic.iter().all(|b| b.idle.is_none()));

    // The same Mage with a sword: Strength's now, and the magic is idle.
    let mage = holding(mage, WeaponKind::Sword);
    let sheet = Sheet::of(&mage, 1);
    let damage = sheet.line(Stat::Damage).unwrap();
    assert!(damage.parts.iter().any(|p| p.name.starts_with("Strength ")));
    assert!(!damage.parts.iter().any(|p| p.name == "Cracked the Books"));
    let idle: Vec<&str> = sheet
        .bonuses
        .iter()
        .filter_map(|b| b.idle.as_deref())
        .collect();
    assert!(
        idle.contains(&"Needs a staff or a wand in hand"),
        "{idle:?}"
    );
    // Wisdom still shortens the wait, so it is never without work.
    let wisdom = sheet.line(Stat::Attribute(Attribute::Wisdom)).unwrap();
    assert!(wisdom.reaches.iter().any(|r| r.what == "Skill wait"));
    // Nothing in hand goes by Intelligence's speed, but it is still mana.
    let mind = sheet
        .line(Stat::Attribute(Attribute::Intelligence))
        .unwrap();
    assert!(mind.reaches.iter().any(|r| r.what == "Mana"));

    // A Barbarian with a staff: Strength has nothing to work on, and says
    // what the staff goes by.
    let barbarian = holding(Character::new("Test", Class::Barbarian), WeaponKind::Staff);
    let sheet = Sheet::of(&barbarian, 1);
    let strength = sheet.line(Stat::Attribute(Attribute::Strength)).unwrap();
    assert_eq!(strength.reaches.len(), 1);
    assert_eq!(strength.reaches[0].what, "Nothing in hand");
    assert!(strength.reaches[0].effect.ends_with("goes by Wisdom"));
}

/// `ch` with the perk called `name` alone trained of all of them.
fn trained(mut ch: Character, name: &str) -> Character {
    training::refresh(&mut ch);
    let one = ch.perks.iter_mut().find(|p| p.name == name);
    one.expect("it is one of theirs").state = PerkState::Trained;
    ch
}

#[test]
fn a_perk_that_answers_the_fight_is_not_idle_for_changing_no_number() {
    let of = |class| starting_character(class, 3, &mut ItemIds::starting_at(1));
    let idle = |ch: &Character, name: &str| {
        let sheet = Sheet::of(ch, 1);
        let bonus = sheet.bonuses.into_iter().find(|b| b.name == name);
        bonus.expect("it is trained").idle
    };
    for (class, name) in [
        (Class::Barbarian, "Last Stand"),
        (Class::Ranger, "Barbed Arrows"),
        (Class::Mage, "Deep Well"),
    ] {
        assert_eq!(idle(&trained(of(class), name), name), None, "{name}");
    }
    // One that is about a skill wants it learned, and one about shots
    // wants something in hand to loose them.
    let (one, other) = ("Avalanche", "Barbed Arrows");
    let ch = trained(of(Class::Barbarian), one);
    assert_eq!(idle(&ch, one).as_deref(), Some("Needs Whirl trained"));
    assert_eq!(idle(&trained(ch, "Whirl"), one), None);
    let ch = holding(trained(of(Class::Ranger), other), WeaponKind::Sword);
    assert_eq!(idle(&ch, other).as_deref(), Some("Needs a bow in hand"));
    // And one that lives off a state wants what leaves an enemy in it.
    for (class, name, wants, maker) in [
        (
            Class::Barbarian,
            "Butcher",
            "Needs Heavy Hands trained",
            "Heavy Hands",
        ),
        (
            Class::Barbarian,
            "Red Mist",
            "Needs Heavy Hands trained",
            "Heavy Hands",
        ),
        (
            Class::Swashbuckler,
            "Thousand Cuts",
            "Needs Cut and Thrust trained",
            "Cut and Thrust",
        ),
        (
            Class::Mage,
            "Shatter",
            "Needs Arcane Mastery trained",
            "Arcane Mastery",
        ),
        (
            Class::Monk,
            "Falling Stones",
            "Needs Palm Strike trained",
            "Open Palm",
        ),
    ] {
        let ch = trained(of(class), name);
        assert_eq!(idle(&ch, name).as_deref(), Some(wants), "{name}");
        assert_eq!(idle(&trained(ch, maker), name), None, "{name}");
    }
    // A wand's bolt has no blast to widen.
    let ch = trained(of(Class::Mage), "Still Waters");
    assert_eq!(
        idle(&holding(ch.clone(), WeaponKind::Wand), "Still Waters").as_deref(),
        Some("Needs a staff in hand")
    );
    assert_eq!(idle(&holding(ch, WeaponKind::Staff), "Still Waters"), None);
    // What Deep Freeze adds is Nova's, and no part of the weapon's damage.
    let ch = trained(trained(of(Class::Mage), "Deep Freeze"), "Nova");
    let i = ch.perks.iter().position(|p| p.name == "Deep Freeze");
    assert!(perk_more(&ch, i.unwrap()).is_empty());
}

#[test]
fn damage_a_perk_adds_now_and_then_is_told_apart_from_the_rest() {
    // Every one that a class has, trained along with all it could need,
    // each of a pick in its turn.
    let mut seen = 0;
    for class in Class::ALL {
        for side in [0, 1] {
            let mut ch = starting_character(class, 3, &mut ItemIds::starting_at(1));
            ch.level = 20;
            training::learn_all(&mut ch, side);
            let sheet = Sheet::of(&ch, 1);
            let line = sheet.lines.iter().find(|l| l.stat == Stat::Damage);
            let parts = &line.unwrap().parts;
            for (i, perk) in ch.perks.iter().enumerate() {
                let rules = training::def_of(&ch, i).unwrap().rules;
                let more = rules.iter().filter(|r| matches!(r, Rule::More(..)));
                let said = perk_more(&ch, i);
                if perk.state != PerkState::Trained {
                    assert!(said.is_empty());
                    continue;
                }
                assert!(said.len() <= more.count(), "{}", perk.name);
                seen += said.len();
                for words in &said {
                    let (amount, when) = words.split_once(' ').unwrap();
                    assert!(amount.starts_with('+') && amount.ends_with('%'), "{words}");
                    assert!(when.len() > 5, "{}: {words:?}", perk.name);
                }
                for words in &said {
                    let one = |p: &Part| p.name == perk.name && p.amount == *words;
                    assert!(parts.iter().any(one), "{}: {words}", perk.name);
                }
            }
        }
    }
    assert!(seen > 6, "{seen}");
    let ch = starting_character(Class::Ranger, 3, &mut ItemIds::starting_at(1));
    let ch = trained(ch, "Steady Aim");
    let i = ch.perks.iter().position(|p| p.name == "Steady Aim");
    assert_eq!(perk_more(&ch, i.unwrap()), ["+30% to those at full health"]);
}

#[test]
fn a_skill_is_listed_with_its_key_its_cost_and_whether_it_can_be_used() {
    let ch = holding(
        learned(Character::new("Test", Class::Barbarian)),
        WeaponKind::Axe,
    );
    let sheet = Sheet::of(&ch, 1);
    let whirl = sheet.bonuses.iter().find(|b| b.name == "Whirl").unwrap();
    assert_eq!(whirl.from, "Skill on Z");
    assert!(whirl.idle.is_none());
    assert!(whirl.stats.contains(&Stat::Cooldown));
    assert!(whirl.gives.iter().any(|g| g.text.starts_with("Costs ")));
    // The wait is told where Wisdom sets it.
    let wait = sheet.line(Stat::Cooldown).unwrap();
    assert!(wait.reaches.iter().any(|r| r.what == "Whirl (Z)"));
    assert!(wait.reaches.iter().any(|r| r.what == "War Cry (X)"));
    // With a bow the swing cannot be made; the bellow still can.
    let ch = holding(ch, WeaponKind::Bow);
    let sheet = Sheet::of(&ch, 1);
    let whirl = sheet.bonuses.iter().find(|b| b.name == "Whirl").unwrap();
    assert_eq!(whirl.idle.as_deref(), Some("Needs a melee weapon in hand"));
    assert!(whirl.gives.iter().all(|g| !g.live));
    let cry = sheet.bonuses.iter().find(|b| b.name == "War Cry").unwrap();
    assert!(cry.idle.is_none());
}

#[test]
fn what_is_worn_is_listed_at_its_total_with_what_carries_them() {
    let ring =
        |id, name: &str, power| token(id, name, ItemKind::Ring, &[(Modifier::Learning, power)]);
    let gloves = token(
        3,
        "Gloves of Iron",
        ItemKind::Armour {
            slot: Slot::Hands,
            armour: 2,
        },
        &[(Modifier::BareHands, 4)],
    );
    let mut ch = Character::new("Test", Class::Monk);
    ch.race = Race::Orc;
    let ch = holding(ch, WeaponKind::Mace);
    let ch = wearing(ch, Slot::RingLeft, ring(1, "First Ring", 20));
    let ch = wearing(ch, Slot::RingRight, ring(2, "Second Ring", 20));
    let ch = wearing(ch, Slot::Hands, gloves);
    let sheet = Sheet::of(&ch, 1);
    let scholar = sheet
        .bonuses
        .iter()
        .find(|b| b.name == "Experience")
        .unwrap();
    assert_eq!(scholar.origin, Origin::Modifier);
    assert_eq!(scholar.from, "On First Ring, Second Ring");
    // Forty worn, thirty counts.
    assert_eq!(scholar.gives[0].text, "+30% experience");
    assert!(scholar.gives[1].text.contains("30%") && scholar.gives[1].text.contains("40"));
    assert_eq!(scholar.stats, [Stat::Learning]);
    assert_eq!(sheet.line(Stat::Learning).unwrap().value, "130%");
    assert_eq!(scholar.reaches[0].effect, "130%, 100% without");
    // Hardened hands want the hands empty.
    let iron = sheet
        .bonuses
        .iter()
        .find(|b| b.name == "Hardened hands")
        .unwrap();
    assert!(
        iron.idle
            .as_deref()
            .is_some_and(|why| why.starts_with("Needs bare hands"))
    );
    // Empty them and it is in the damage and in the guard.
    let sheet = Sheet::of(&bare(ch), 1);
    let iron = sheet
        .bonuses
        .iter()
        .find(|b| b.name == "Hardened hands")
        .unwrap();
    assert!(iron.idle.is_none());
    assert!(iron.stats.contains(&Stat::Damage) && iron.stats.contains(&Stat::Guard));
    let damage = sheet.line(Stat::Damage).unwrap();
    assert!(
        damage
            .parts
            .iter()
            .any(|p| p.name == "Hardened hands" && p.amount == "+4")
    );
    assert_eq!(sheet.line(Stat::Guard).unwrap().value, "70%");
}

#[test]
fn an_enchant_with_nothing_to_work_on_says_why() {
    let ring = [
        (Enchant::Contagion, 50),
        (Enchant::Resolve, 5),
        (Enchant::Practised, 20),
    ];
    let worn_by = |class, trained: bool, kind: Option<WeaponKind>| {
        let ch = Character::new("Test", class);
        let ch = if trained { learned(ch) } else { ch };
        let ch = match kind {
            Some(kind) => holding(ch, kind),
            None => bare(ch),
        };
        let ring = charm(1, "Ring", ItemKind::Ring, &ring);
        Sheet::of(&wearing(ch, Slot::RingLeft, ring), 1)
    };
    let idle = |sheet: &Sheet, kind: Enchant| {
        let mut all = sheet.bonuses.iter();
        let found = all.find(|b| b.name == kind.name()).expect("it is worn");
        assert!(found.gives.iter().all(|g| g.live == found.idle.is_none()));
        found.idle.clone()
    };
    // Contagion hands on what its bearer leaves on an enemy.
    for (class, trained, kind, why) in [
        (Class::Rogue, false, Some(WeaponKind::Dagger), None),
        (Class::Rogue, false, Some(WeaponKind::Bow), Some("a dagger")),
        (Class::Rogue, false, None, Some("a dagger")),
        (Class::Necromancer, true, Some(WeaponKind::Wand), None),
        (
            Class::Necromancer,
            false,
            Some(WeaponKind::Wand),
            Some("Death Mark trained"),
        ),
        (
            Class::Necromancer,
            true,
            Some(WeaponKind::Mace),
            Some("a staff or a wand"),
        ),
        (Class::Barbarian, true, Some(WeaponKind::Axe), None),
        (
            Class::Barbarian,
            true,
            Some(WeaponKind::Bow),
            Some("poisons, bleeds or marks"),
        ),
        (
            Class::Barbarian,
            false,
            Some(WeaponKind::Axe),
            Some("poisons, bleeds or marks"),
        ),
    ] {
        let said = idle(&worn_by(class, trained, kind), Enchant::Contagion);
        let what = format!("{class:?} {trained} {kind:?}: {said:?}");
        match why {
            Some(why) => assert!(said.is_some_and(|s| s.contains(why)), "{what}"),
            None => assert_eq!(said, None, "{what}"),
        }
    }
    // Brittle wants a chill on them, by a perk that can work with what is in
    // hand or by Rimed.
    for (class, trained, kind, rimed, why) in [
        (Class::Ranger, false, WeaponKind::Bow, false, true),
        (Class::Ranger, false, WeaponKind::Bow, true, false),
        (Class::Mage, true, WeaponKind::Staff, false, false),
        (Class::Mage, true, WeaponKind::Sword, false, true),
        (Class::Barbarian, true, WeaponKind::Axe, false, true),
        (Class::Barbarian, true, WeaponKind::Axe, true, false),
    ] {
        let ch = Character::new("Test", class);
        let ch = holding(if trained { learned(ch) } else { ch }, kind);
        let mut ring = vec![(Enchant::Brittle, 50)];
        ring.extend(rimed.then_some((Enchant::Rimed, 2)));
        let ring = charm(1, "Ring", ItemKind::Ring, &ring);
        let sheet = Sheet::of(&wearing(ch, Slot::RingLeft, ring), 1);
        let said = idle(&sheet, Enchant::Brittle);
        let want = why.then(|| "Needs something that chills".to_string());
        assert_eq!(said, want, "{class:?} {trained} {kind:?} {rimed}");
        let mut all = sheet.bonuses.iter();
        let it = all.find(|b| b.name == "Brittle").unwrap();
        let told = it.reaches.iter().map(|r| r.effect.as_str());
        assert_eq!(told.collect::<Vec<_>>(), ["150%"][..usize::from(!why)]);
    }
    // Pack wants company, and multiplies what else they deal.
    for (class, trait_, company) in [
        (Class::Necromancer, None, true),
        (Class::Swashbuckler, Some(Trait::Captain), true),
        (Class::Swashbuckler, None, false),
    ] {
        let mut ch = Character::new("Test", class);
        ch.run_trait = trait_;
        let mut ring = charm(1, "Ring", ItemKind::Ring, &[(Enchant::Pack, 20)]);
        ring.modifiers = token(1, "", ItemKind::Ring, &[(Modifier::Companions, 5)]).modifiers;
        let sheet = Sheet::of(&wearing(ch, Slot::RingLeft, ring), 1);
        let said = idle(&sheet, Enchant::Pack);
        let want = (!company).then(|| "Nobody fights beside you".to_string());
        assert_eq!(said, want, "{class:?}");
        let mut all = sheet.bonuses.iter();
        let it = all.find(|b| b.name == "Pack").unwrap();
        let told = it.reaches.iter().map(|r| r.effect.as_str());
        assert_eq!(told.collect::<Vec<_>>(), ["126%"][..usize::from(company)]);
    }
    // Resolve wants something to block with, and is then told of among the
    // parts of the skills' wait.
    for (kind, blocks) in [
        (Some(WeaponKind::Sword), true),
        (None, true),
        (Some(WeaponKind::Bow), false),
        (Some(WeaponKind::Staff), false),
    ] {
        let sheet = worn_by(Class::Barbarian, false, kind);
        let said = idle(&sheet, Enchant::Resolve);
        assert_eq!(said.is_none(), blocks, "{kind:?}: {said:?}");
        let wait = sheet.line(Stat::Cooldown).unwrap();
        let part = wait.parts.iter().find(|p| p.name == "Resolve");
        let amount = part.map(|p| p.amount.as_str());
        assert_eq!(amount, blocks.then_some("-5% at a block"), "{kind:?}");
    }
    // Practised wants a skill to use, and is then among the parts of the
    // damage.
    for (trained, why) in [(true, None), (false, Some("Needs a skill trained"))] {
        let sheet = worn_by(Class::Mage, trained, Some(WeaponKind::Staff));
        assert_eq!(idle(&sheet, Enchant::Practised).as_deref(), why);
        let damage = sheet.line(Stat::Damage).unwrap();
        let part = damage.parts.iter().find(|p| p.name == "Practised");
        let amount = part.map(|p| p.amount.as_str());
        assert_eq!(amount, trained.then_some("+20% after a skill"));
    }
}

#[test]
fn rending_is_told_by_the_blood_it_draws_and_a_whole_dose_is_a_perk_s() {
    let bleeds = |ch: Character| {
        let blood = [(Enchant::Rending, 50)];
        let ch = wearing(ch, Slot::RingLeft, charm(1, "Ring", ItemKind::Ring, &blood));
        let sheet = Sheet::of(&ch, 1);
        let damage = sheet.line(Stat::Damage).unwrap();
        assert!(damage.parts.iter().any(|p| p.name == "Rending"));
        let dose = combat::rules::BLEED_DOSE * poison::dose(&ch).0;
        let mut all = sheet.bonuses.into_iter();
        let it = all.find(|b| b.name == "Rending").unwrap();
        let told = it.reaches.into_iter().find(|r| r.what == "Bleeding");
        (dose, told.map(|r| r.effect))
    };
    let ch = holding(Character::new("Test", Class::Barbarian), WeaponKind::Axe);
    let (dose, told) = bleeds(ch.clone());
    let now = format!("{:.1} health a second a dose", 0.5 * dose);
    assert_eq!(
        told,
        Some(format!("{now}, 0.0 health a second a dose without"))
    );
    // One whose blows open whole wounds has no harder ones for it.
    assert_eq!(bleeds(learned(ch)).1, None);
}

#[test]
fn defiant_wants_a_ward_from_gear_a_passive_or_a_race() {
    let worn_by = |class, race, perk: Option<&str>, kind, ring: &[(Enchant, u32)]| {
        let mut ch = Character::new("Test", class);
        ch.race = race;
        let ch = perk.into_iter().fold(ch, trained);
        let ring = charm(1, "Ring", ItemKind::Ring, ring);
        let sheet = Sheet::of(&wearing(holding(ch, kind), Slot::RingLeft, ring), 1);
        let idle = |b: &&Bonus| b.name == "Defiant";
        let why = sheet.bonuses.iter().find(idle).unwrap().idle.clone();
        let parts = &sheet.line(Stat::Damage).unwrap().parts;
        let part = parts.iter().find(|p| p.name == "Defiant");
        assert_eq!(
            part.map(|p| p.amount.as_str()),
            why.is_none().then_some("+20% while warded")
        );
        why
    };
    let (alone, braced) = (
        &[(Enchant::Defiant, 20)][..],
        &[(Enchant::Defiant, 20), (Enchant::Bracing, 8)][..],
    );
    let (staff, bow) = (WeaponKind::Staff, WeaponKind::Bow);
    let why = Some("Needs something that wards you".to_string());
    let monk = |perk, kind| worn_by(Class::Monk, Race::Elf, perk, kind, alone);
    assert_eq!(monk(None, WeaponKind::Mace), why);
    assert_eq!(monk(Some("Stone Body"), WeaponKind::Mace), None);
    // Which is for a parry, and a bow makes none.
    assert_eq!(monk(Some("Stone Body"), bow), why);
    let mage = |race, ring| worn_by(Class::Mage, race, None, staff, ring);
    assert_eq!(mage(Race::Elf, alone), why);
    assert_eq!(mage(Race::Elf, braced), None);
    for race in [Race::Human, Race::Skeleton] {
        assert_eq!(mage(race, alone), None, "{race:?}");
    }
}

#[test]
fn bracing_says_how_much_each_potion_carried_wards_for() {
    let mut ch = Character::new("Test", Class::Mage);
    for i in 0..BELT_SIZE {
        let _ = ch.inventory.take(Place::Belt(i));
    }
    let ring = charm(1, "Ring", ItemKind::Ring, &[(Enchant::Bracing, 10)]);
    let mut ch = wearing(ch, Slot::RingLeft, ring);
    let said = |ch: &Character| {
        let sheet = Sheet::of(ch, 1);
        let bracing = sheet.bonuses.iter().find(|b| b.name == "Bracing").unwrap();
        let of = |r: &Reach| (r.what.clone(), r.effect.clone());
        bracing.reaches.iter().map(of).collect::<Vec<_>>()
    };
    assert_eq!(said(&ch), []);
    // An elixir is no potion of that kind, nor is a tonic.
    for (id, what) in [
        (2, Consumable::HealthPotion(40)),
        (3, Consumable::ManaPotion(20)),
        (4, Consumable::SightElixir),
        (5, Consumable::FightersTonic),
    ] {
        let vial = charm(id, "Vial", ItemKind::Consumable(what), &[]);
        ch.inventory.add(vial).unwrap();
    }
    let ward = points(0.1 * ch.max_health() as f32);
    let each = format!("Each wards you for {ward} health");
    assert_eq!(said(&ch), [("2 potions carried".to_string(), each)]);
}

#[test]
fn modifiers_are_listed_at_their_total_and_name_the_numbers_they_move() {
    let find = |sheet: &Sheet, kind: Modifier| -> Bonus {
        let mut all = sheet.bonuses.iter();
        let found = all.find(|b| b.origin == Origin::Modifier && b.name == kind.def().name);
        found.unwrap_or_else(|| panic!("{kind:?}")).clone()
    };
    let cap = Modifier::RangedDamage.def().cap;
    let left = token(
        1,
        "First Ring",
        ItemKind::Ring,
        &[(Modifier::RangedDamage, cap)],
    );
    let right = [
        (Modifier::RangedDamage, 5),
        (Modifier::MagicOnHit, 4),
        (Modifier::Companions, 5),
        (Modifier::MeleeDamage, 1),
    ];
    let right = token(2, "Second Ring", ItemKind::Ring, &right);
    let ch = Character::new("Test", Class::Ranger);
    let ch = wearing(ch, Slot::RingLeft, left);
    let ch = wearing(ch, Slot::RingRight, right);
    let armed = |kind| {
        let kind = ItemKind::Weapon {
            kind,
            min_damage: 4,
            max_damage: 8,
        };
        let weapon = charm(4, "Plain Weapon", kind, &[]);
        wearing(ch.clone(), Slot::MainHand, weapon)
    };
    let ch = armed(WeaponKind::Bow);

    // Both rings' worth, held to the cap, and named in the bow's damage.
    let sheet = Sheet::of(&ch, 1);
    let ranged = find(&sheet, Modifier::RangedDamage);
    assert_eq!(ranged.from, "On First Ring, Second Ring");
    assert_eq!(ranged.gives[0].text, Modifier::RangedDamage.describe(cap));
    assert!(ranged.gives[1].text.contains(&(cap + 5).to_string()));
    assert!(ranged.idle.is_none() && ranged.stats == [Stat::Damage]);
    let damage = sheet.line(Stat::Damage).unwrap();
    let part = |name: &str| {
        let mut parts = damage.parts.iter();
        parts.find(|p| p.name == name).map(|p| p.amount.as_str())
    };
    assert_eq!(part("Ranged damage"), Some(&*format!("+{cap}%")));
    let said = format!("+{} a direct hit", points(enchants::Gear::of(&ch).runed));
    assert_eq!(part("Magic on hit"), Some(&*said));
    // The ring itself lists what it carries.
    let ring = sheet.bonuses.iter().find(|b| b.name == "Second Ring");
    assert_eq!(ring.map(|r| r.gives.len()), Some(4));
    // With nobody to help, that one is idle.
    let alone = find(&sheet, Modifier::Companions);
    assert_eq!(alone.idle.as_deref(), Some("Nobody fights beside you"));

    // An axe leaves the bow's idle, and a hundredth more on a blow is not
    // idle however it rounds.
    let sheet = Sheet::of(&armed(WeaponKind::Axe), 1);
    let ranged = find(&sheet, Modifier::RangedDamage);
    assert_eq!(ranged.idle.as_deref(), Some("Needs a bow in hand"));
    assert!(ranged.gives.iter().all(|g| !g.live) && ranged.stats.is_empty());
    assert!(find(&sheet, Modifier::MeleeDamage).idle.is_none());

    // A Necromancer has company, and skills to wait for.
    let sheet = Sheet::of(&modified(Character::new("Test", Class::Necromancer)), 1);
    let raised = find(&sheet, Modifier::Companions);
    assert!(raised.idle.is_none());
    assert_eq!(raised.reaches[0].what, "Companions' damage");
    let sooner = find(&sheet, Modifier::Cooldown);
    assert_eq!(sooner.stats, [Stat::Cooldown]);
    assert_eq!(sooner.reaches[0].tone, Tone::Good);
    let wait = sheet.line(Stat::Cooldown).unwrap();
    let part = wait.parts.last().unwrap();
    assert_eq!(
        (part.name.as_str(), part.tone),
        ("Skill cooldown", Tone::Good)
    );
}

#[test]
fn a_trait_tells_what_it_has_counted_and_what_that_is_worth() {
    let mut ch = Character::new("Test", Class::Barbarian);
    ch.run_trait = Some(Trait::Alexithymia);
    ch.trait_state.stacks = 40;
    let sheet = Sheet::of(&ch, 1);
    let it = sheet
        .bonuses
        .iter()
        .find(|b| b.origin == Origin::Trait)
        .unwrap();
    assert_eq!(
        (it.name.as_str(), it.from.as_str()),
        ("Alexithymia", "Trait")
    );
    assert!(it.gives.iter().any(|g| g.text == "Kills: 40"));
    assert!(it.gives.iter().any(|g| g.tone == Tone::Bad));
    // Forty kills: 80 health, four steps of pace, two of attack speed.
    for stat in [Stat::Health, Stat::Pace, Stat::Speed] {
        assert!(it.stats.contains(&stat), "{stat:?}");
    }
    let health = sheet.line(Stat::Health).unwrap();
    assert!(
        health
            .parts
            .iter()
            .any(|p| p.name == "Alexithymia" && p.amount == "+80")
    );
    let pace = sheet.line(Stat::Pace).unwrap();
    assert!(
        pace.parts
            .iter()
            .any(|p| p.name == "Alexithymia" && p.amount == "+16%")
    );
    // A trait of another class does nothing, and is not listed.
    ch.run_trait = Some(Trait::Powersurge);
    let sheet = Sheet::of(&ch, 1);
    assert!(sheet.bonuses.iter().all(|b| b.origin != Origin::Trait));
}

#[test]
fn armour_is_told_by_the_piece_and_against_the_floor_s_blows() {
    let ch = sample_character(Class::Barbarian, 1);
    let sheet = Sheet::of(&ch, 2);
    let armour = sheet.line(Stat::Armour).unwrap();
    assert_eq!(armour.value, ch.inventory.armour().to_string());
    let worn = ch.inventory.worn().filter(|i| i.armour() > 0).count();
    assert_eq!(armour.parts.len(), worn);
    assert!(
        armour
            .note
            .as_deref()
            .is_some_and(|n| n.starts_with("turns "))
    );
    assert!(armour.reaches.iter().any(|r| r.what == "A skeleton's blow"));
    // The same armour turns less of a deeper floor's blows.
    let share = |depth| turns(ch.inventory.armour(), depth);
    assert!(share(9) < share(2));
    // Nobody is told of armour they have none of.
    let sheet = Sheet::of(&Character::new("Test", Class::Mage), 1);
    let armour = sheet.line(Stat::Armour).unwrap();
    assert!(armour.note.is_none() && armour.parts.is_empty() && armour.reaches.is_empty());
}

#[test]
fn the_sheet_of_a_new_character_is_short_and_sound() {
    let ch = Character::new("Test", Class::Ranger);
    let sheet = Sheet::of(&ch, 1);
    // Nothing worn, trained or picked: nothing to list but their race.
    let origins: Vec<Origin> = sheet.bonuses.iter().map(|b| b.origin).collect();
    assert_eq!(origins, [Origin::Race]);
    assert_eq!(sheet.line(Stat::Damage).unwrap().value, "1-2");
    assert!(sheet.lines.iter().all(|l| l.rested.is_none()));
}
