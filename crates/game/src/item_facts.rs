//! Everything there is to say about an item in words: what the inventory's
//! tooltip tells of it. Pure game logic; the screen draws it.
//!
//! [`kind_line`] says what sort of thing it is and [`facts`] the rest, one
//! short line to each. Both read the tables the game itself plays by (how a
//! weapon handles, what a swing costs, what a keeper pays), so a line says
//! what the fight and the shop do. What an item is enchanted with, and how
//! it compares with what is worn, are the screen's to add.
//!
//! No line is longer than [`LINE_MAX`], the width of the tooltip's card,
//! for anything loot can make.

use crate::{
    combat::{ARROW_COST, Attack, FINISHER_COST, HEAVY_COST, LIGHT_COST, SHIELD_BLOCK, Weapon},
    frost,
    items::{Attribute, Consumable, Item, ItemKind, LightSource, OffHandKind},
    modifiers::Modifier,
    poison,
    potions::SIGHT_TIME,
    run::Run,
    shop::Keeper,
    smoke,
    weapons::WeaponKind,
};

/// The longest a line may be, in characters.
#[cfg(test)]
const LINE_MAX: usize = 40;

/// What a line is to the player: what colour it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// What the item is or does.
    Plain,
    /// An attribute it raises, or a modifier it carries.
    Bonus,
    /// An attribute it lowers.
    Penalty,
    /// What it sells for.
    Worth,
}

/// One line about an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub text: String,
    pub tone: Tone,
}

impl Fact {
    fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}

/// What sort of thing `item` is: its rarity and kind, and the hands it
/// takes or where it is worn when the kind does not say. "Rare Greataxe,
/// two-handed", "Uncommon Chest armour". A consumable, a torch and a
/// lantern are always common, so theirs is left out: "Health potion".
pub fn kind_line(item: &Item) -> String {
    let r = item.rarity.name();
    match item.kind {
        ItemKind::Weapon { kind, .. } => {
            let hands = if kind.two_handed() { "two" } else { "one" };
            format!("{r} {}, {hands}-handed", kind.name())
        }
        ItemKind::OffHand {
            kind: kind @ OffHandKind::Torch,
            ..
        } => format!("{}, off hand", kind.name()),
        ItemKind::OffHand { kind, .. } => format!("{r} {}, off hand", kind.name()),
        ItemKind::Back { kind, .. } => format!("{r} {}, worn on the back", kind.name()),
        ItemKind::Armour { slot, .. } => format!("{r} {} armour", slot.name()),
        ItemKind::Amulet => format!("{r} Amulet"),
        ItemKind::Ring => format!("{r} Ring"),
        ItemKind::Trinket => format!("{r} Trinket"),
        ItemKind::Trophy => format!("{r} Trophy, worn as a trinket"),
        ItemKind::Lantern => "Lantern".to_string(),
        ItemKind::Consumable(what) => name_and_effect(what).0,
        ItemKind::Valuable(what) => format!("{r} {}", what.name()),
    }
}

/// [`facts_for`] anyone but a Thief.
#[cfg(test)]
pub fn facts(item: &Item) -> Vec<Fact> {
    facts_for(item, false)
}

/// Everything else about `item` itself, one short line each, in reading
/// order: what it does, how a weapon handles, every bonus and penalty, the
/// floor it was made for and what it sells for. The numbers are the item's
/// own, before the wearer's attributes, perks and enchants. Whoever pays
/// most for it is not the same for a Thief (`thief`) as for anyone else.
pub fn facts_for(item: &Item, thief: bool) -> Vec<Fact> {
    let mut out: Vec<Fact> = effect(item)
        .into_iter()
        .map(|text| Fact::new(Tone::Plain, text))
        .collect();
    out.extend(bonuses(item));
    // A plain tool is the same from every floor, a potion says what it
    // holds, and what is only for selling says what it fetches: the floor
    // tells more only about what is worn.
    if !item.slots().is_empty() && item.light().is_none() {
        let made = Run::at_depth(0, item.item_level);
        let text = format!(
            "Made for layer {}, floor {}",
            made.layer(),
            made.floor_in_layer()
        );
        out.push(Fact::new(Tone::Plain, text));
    }
    if item.is_valuable() {
        out.push(Fact::new(Tone::Plain, "Good only for selling"));
    }
    let (keeper, paid) = Keeper::best_for_whom(item, thief);
    if paid > 0 {
        let who = keeper.def().name.to_ascii_lowercase();
        let text = format!("Sells for {paid} coin to the {who}");
        out.push(Fact::new(Tone::Worth, text));
    }
    out
}

/// What `item` gives its wearer beyond its own numbers: its attribute
/// bonuses, those all six share told as one and then only what each has
/// beyond it, and its modifiers.
pub fn bonuses(item: &Item) -> Vec<Fact> {
    let shared = Attribute::ALL.map(|a| item.bonuses.get(a));
    let shared = shared.into_iter().fold(i32::MAX, i32::min).max(0);
    let mut out = Vec::new();
    if shared > 0 {
        let text = Modifier::AllAttributes.describe(shared as u32);
        out.push(Fact::new(Tone::Bonus, text));
    }
    for a in Attribute::ALL {
        let v = item.bonuses.get(a) - shared;
        let tone = match v {
            0 => continue,
            1.. => Tone::Bonus,
            _ => Tone::Penalty,
        };
        out.push(Fact::new(tone, format!("{v:+} {}", a.name())));
    }
    let modifiers = item.modifiers.iter();
    out.extend(modifiers.map(|m| Fact::new(Tone::Bonus, m.kind.describe(m.power))));
    out
}

/// What `item` does: a weapon's damage and handling, the armour a piece
/// gives, the light a light gives, what a consumable does when used.
fn effect(item: &Item) -> Vec<String> {
    let mut out = Vec::new();
    if let ItemKind::Weapon {
        kind,
        min_damage,
        max_damage,
    } = item.kind
    {
        out.push(format!("{min_damage}-{max_damage} damage"));
        out.extend(handling(kind));
    }
    if item.armour() > 0 {
        out.push(format!("{} armour", item.armour()));
    }
    if let ItemKind::OffHand {
        kind: OffHandKind::Shield,
        ..
    } = item.kind
    {
        let stopped = (1.0 - SHIELD_BLOCK) * 100.0;
        out.push(format!("Stops {stopped:.0}% of a blow you block"));
    }
    match item.light() {
        Some(LightSource::Torch) => out.push("Lights the way".to_string()),
        Some(LightSource::Lantern) => {
            out.push("Lights the way, further than a torch".to_string());
            out.push("Hangs at the belt, both hands free".to_string());
        }
        None => {}
    }
    if let ItemKind::Consumable(what) = item.kind {
        out.push(name_and_effect(what).1);
        match what {
            Consumable::SightElixir => {
                out.push(format!("Near you, through walls, for {SIGHT_TIME:.0}s"));
            }
            Consumable::Waystone => out.push("Will not open while a boss stands".to_string()),
            Consumable::SmokeBomb => {
                out.push(format!(
                    "Within {:.0} paces, for {:.0}s",
                    smoke::REACH,
                    smoke::LOST_TIME
                ));
                out.push("Bosses are not fooled".to_string());
            }
            Consumable::VenomVial => out.push(format!("For {} hits", poison::COATED_HITS)),
            Consumable::FrostFlask => out.push(format!(
                "Within {:.1} paces, for {:.0}s",
                frost::REACH,
                frost::CHILL_TIME
            )),
            Consumable::BarbedOil => {
                out.push(format!("For {} hits, with any weapon", poison::OILED_HITS));
            }
            Consumable::BlackCandle => out.push("On the one you look at".to_string()),
            Consumable::FloorChart => out.push("As far as you could walk".to_string()),
            Consumable::HealthPotion(_) | Consumable::ManaPotion(_) | Consumable::FightersTonic => {
            }
        }
        if let Some(class) = what.def().class {
            out.push(format!("Only a {} can use it", class.name()));
        }
    }
    out
}

/// A consumable's own summary ([`crate::items::ConsumableDef::summary`]) in
/// its two parts, what it is and what it does, each begun with a capital:
/// "Sight elixir" and "Reveals secret doors".
fn name_and_effect(what: Consumable) -> (String, String) {
    let summary = what.summary();
    let (name, does) = summary.split_once("  ").unwrap_or((&summary, ""));
    let mut does = does.to_string();
    if let Some(first) = does.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    (name.to_string(), does)
}

/// How a weapon of `kind` fights, in three lines: its speed, weight and
/// reach, what an attack costs, and the attributes behind it.
fn handling(kind: WeaponKind) -> [String; 3] {
    let w = kind.def().handling;
    let costs = match w.attack {
        Attack::Melee => {
            format!("Stamina: {LIGHT_COST} light, {FINISHER_COST} finisher, {HEAVY_COST} heavy")
        }
        // Only a melee weapon can be raised to guard.
        Attack::Ranged => format!("{ARROW_COST} stamina a shot, cannot block"),
        Attack::Magic => format!("{} mana a cast, cannot block", w.mana_cost),
    };
    let (damage, speed) = driven_by(w.attack);
    [
        feel(&w),
        costs,
        format!("Damage by {}, speed by {}", damage.name(), speed.name()),
    ]
}

/// The attributes that set the damage and the speed of a weapon that
/// attacks by `attack` (see [`crate::derived::Derived::weapon`]).
fn driven_by(attack: Attack) -> (Attribute, Attribute) {
    match attack {
        Attack::Melee | Attack::Ranged => (Attribute::Strength, Attribute::Dexterity),
        Attack::Magic => (Attribute::Wisdom, Attribute::Intelligence),
    }
}

/// How `w` feels in the hand, against the other weapons: how soon it can
/// attack again, whether its blows are heavy enough to break a foe's
/// footing early, how far it reaches or shoots, and an arc or a burst worth
/// the telling. "Slow and weighty, long reach, wide arc".
fn feel(w: &Weapon) -> String {
    let mut out = match w.windup + w.recover {
        t if t < 0.35 => "Very quick",
        t if t < 0.5 => "Quick",
        t if t < 0.7 => "Measured",
        _ => "Slow",
    }
    .to_string();
    if w.impact >= 16.0 {
        out.push_str(" and weighty");
    }
    if w.attack == Attack::Melee {
        out.push_str(match w.reach {
            r if r >= 1.6 => ", very long reach",
            r if r >= 1.3 => ", long reach",
            r if r >= 1.0 => ", short reach",
            _ => ", very short reach",
        });
        out.push_str(match w.half_arc.to_degrees() {
            a if a < 30.0 => ", narrow arc",
            a if a > 60.0 => ", wide arc",
            _ => "",
        });
    } else {
        out.push_str(match w.shot_range {
            r if r >= 14.0 => ", very long range",
            r if r >= 10.0 => ", long range",
            _ => ", fair range",
        });
        if w.splash > 0.0 {
            out.push_str(", bursts on landing");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        bestiary::{Rank, reigning},
        derived::{Derived, NEUTRAL},
        items::{Attributes, BackKind, Class, ItemId, ItemIds, Rarity, Slot},
        loot::{FOR_ANYONE, Smith, Source, Trove, lantern, roll, torch, trophy},
        modifiers::Modification,
        rng::Rng,
        valuables::Valuable,
        waystone,
    };

    fn item(kind: ItemKind, rarity: Rarity, bonuses: [i32; 6]) -> Item {
        Item {
            id: ItemId(1),
            name: "Thing".to_string(),
            rarity,
            kind,
            bonuses: Attributes(bonuses),
            item_level: 7,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    fn weapon(kind: WeaponKind) -> ItemKind {
        ItemKind::Weapon {
            kind,
            min_damage: 14,
            max_damage: 22,
        }
    }

    /// Its lines, as text.
    fn lines(item: &Item) -> Vec<String> {
        facts(item).into_iter().map(|f| f.text).collect()
    }

    #[test]
    fn every_kind_of_item_says_what_it_is_and_does() {
        use ItemKind as K;
        let made = "Made for layer 2, floor 2";
        // What it is, how rare, the line for that, the first fact, and
        // whether the floor it was made for is told.
        for (kind, rarity, is, first, floor) in [
            (
                weapon(WeaponKind::Greataxe),
                Rarity::Rare,
                "Rare Greataxe, two-handed",
                "14-22 damage",
                true,
            ),
            (
                weapon(WeaponKind::Wand),
                Rarity::Common,
                "Common Wand, one-handed",
                "14-22 damage",
                true,
            ),
            (
                K::OffHand {
                    kind: OffHandKind::Shield,
                    armour: 9,
                },
                Rarity::Epic,
                "Epic Shield, off hand",
                "9 armour",
                true,
            ),
            (
                K::OffHand {
                    kind: OffHandKind::Focus,
                    armour: 0,
                },
                Rarity::Epic,
                "Epic Focus, off hand",
                made,
                true,
            ),
            (
                K::OffHand {
                    kind: OffHandKind::Torch,
                    armour: 0,
                },
                Rarity::Common,
                "Torch, off hand",
                "Lights the way",
                false,
            ),
            (
                K::Back {
                    kind: BackKind::Cloak,
                    armour: 3,
                },
                Rarity::Common,
                "Common Cloak, worn on the back",
                "3 armour",
                true,
            ),
            (
                K::Back {
                    kind: BackKind::Quiver,
                    armour: 0,
                },
                Rarity::Common,
                "Common Quiver, worn on the back",
                made,
                true,
            ),
            (
                K::Armour {
                    slot: Slot::Chest,
                    armour: 12,
                },
                Rarity::Uncommon,
                "Uncommon Chest armour",
                "12 armour",
                true,
            ),
            (K::Amulet, Rarity::Rare, "Rare Amulet", made, true),
            (K::Ring, Rarity::Rare, "Rare Ring", made, true),
            (K::Trinket, Rarity::Rare, "Rare Trinket", made, true),
            (
                K::Trophy,
                Rarity::Legendary,
                "Legendary Trophy, worn as a trinket",
                made,
                true,
            ),
            (
                K::Lantern,
                Rarity::Common,
                "Lantern",
                "Lights the way, further than a torch",
                false,
            ),
            (
                K::Consumable(Consumable::HealthPotion(40)),
                Rarity::Common,
                "Health potion",
                "+40 health",
                false,
            ),
            (
                K::Consumable(Consumable::ManaPotion(30)),
                Rarity::Common,
                "Mana potion",
                "+30 mana",
                false,
            ),
            (
                K::Consumable(Consumable::SightElixir),
                Rarity::Common,
                "Sight elixir",
                "Reveals secret doors",
                false,
            ),
            (
                K::Consumable(Consumable::Waystone),
                Rarity::Common,
                "Waystone",
                "Opens a portal to town and back",
                false,
            ),
            (
                K::Consumable(Consumable::SmokeBomb),
                Rarity::Common,
                "Smoke bomb",
                "Enemies near you lose you",
                false,
            ),
            (
                K::Consumable(Consumable::VenomVial),
                Rarity::Common,
                "Venom vial",
                "Your poison is twice as strong",
                false,
            ),
            (
                K::Consumable(Consumable::FightersTonic),
                Rarity::Common,
                "Fighter's tonic",
                "Refills your stamina",
                false,
            ),
            (
                K::Consumable(Consumable::FrostFlask),
                Rarity::Common,
                "Frost flask",
                "Chills enemies where it bursts",
                false,
            ),
            (
                K::Consumable(Consumable::BarbedOil),
                Rarity::Common,
                "Barbed oil",
                "Your hits cause bleeding",
                false,
            ),
            (
                K::Consumable(Consumable::BlackCandle),
                Rarity::Common,
                "Black candle",
                "Puts a Death Mark on an enemy",
                false,
            ),
            (
                K::Consumable(Consumable::FloorChart),
                Rarity::Common,
                "Floor chart",
                "Maps the floor around you",
                false,
            ),
            (
                K::Valuable(Valuable::Brooch),
                Rarity::Rare,
                "Rare Brooch",
                "Good only for selling",
                false,
            ),
        ] {
            let it = item(kind, rarity, [0; 6]);
            assert_eq!(kind_line(&it), is);
            let said = lines(&it);
            assert_eq!(said[0], first, "{is}");
            assert_eq!(said.iter().any(|l| l == made), floor, "{is}: {said:?}");
        }
    }

    #[test]
    fn a_weapon_reads_from_its_damage_to_its_price() {
        let axe = item(
            weapon(WeaponKind::Greataxe),
            Rarity::Rare,
            [3, 0, -1, 0, 0, 2],
        );
        let (keeper, paid) = Keeper::best_for(&axe);
        assert_eq!(keeper, Keeper::Merchant);
        let price = format!("Sells for {paid} coin to the merchant");
        let want = [
            (Tone::Plain, "14-22 damage"),
            (Tone::Plain, "Slow and weighty, long reach, wide arc"),
            (Tone::Plain, "Stamina: 6 light, 12 finisher, 28 heavy"),
            (Tone::Plain, "Damage by Strength, speed by Dexterity"),
            (Tone::Bonus, "+3 Strength"),
            (Tone::Penalty, "-1 Agility"),
            (Tone::Bonus, "+2 Wisdom"),
            (Tone::Plain, "Made for layer 2, floor 2"),
            (Tone::Worth, &price),
        ];
        assert_eq!(facts(&axe), want.map(|(tone, text)| Fact::new(tone, text)));
    }

    #[test]
    fn what_all_six_attributes_share_is_one_line_and_modifiers_follow() {
        let bonus = |ring: &Item| -> Vec<(Tone, String)> {
            let told = facts(ring).into_iter();
            told.filter(|f| matches!(f.tone, Tone::Bonus | Tone::Penalty))
                .map(|f| (f.tone, f.text))
                .collect()
        };
        let mut ring = item(ItemKind::Ring, Rarity::Rare, [2, 5, 2, 2, 3, 2]);
        ring.modifiers = [(Modifier::RangedDamage, 5), (Modifier::Cooldown, 3)]
            .map(|(kind, power)| Modification { kind, power })
            .to_vec();
        let good = |text: &str| (Tone::Bonus, text.to_string());
        assert_eq!(
            bonus(&ring),
            [
                good("+2 to all attributes"),
                good("+3 Vitality"),
                good("+1 Intelligence"),
                good("+5% ranged damage"),
                good("Skills ready 3% sooner"),
            ]
        );
        // One of the six left out, or lowered, and nothing is shared.
        for lacking in [0, -1] {
            let ring = item(ItemKind::Ring, Rarity::Rare, [2, 2, 2, 2, 2, lacking]);
            let told = bonus(&ring);
            assert_eq!(told[0], good("+2 Strength"));
            assert_eq!(told.len(), 5 + usize::from(lacking != 0));
        }
    }

    #[test]
    fn each_weapon_is_told_apart_by_how_it_handles() {
        for (kind, want) in [
            (WeaponKind::Sword, "Quick, short reach"),
            (WeaponKind::Axe, "Measured, short reach"),
            (WeaponKind::Mace, "Measured and weighty, short reach"),
            (
                WeaponKind::Greataxe,
                "Slow and weighty, long reach, wide arc",
            ),
            (WeaponKind::Bow, "Measured, long range"),
            (WeaponKind::Staff, "Slow, fair range, bursts on landing"),
            (WeaponKind::Wand, "Quick, fair range"),
            (WeaponKind::Quarterstaff, "Quick, long reach, wide arc"),
            (WeaponKind::Spear, "Quick, very long reach, narrow arc"),
            (WeaponKind::Warhammer, "Slow and weighty, short reach"),
            (WeaponKind::Crossbow, "Slow and weighty, very long range"),
            (WeaponKind::Dagger, "Very quick, very short reach"),
        ] {
            assert_eq!(handling(kind)[0], want, "{kind:?}");
        }
        assert_eq!(
            handling(WeaponKind::Bow)[1],
            "7 stamina a shot, cannot block"
        );
        assert_eq!(
            handling(WeaponKind::Staff)[1],
            "6.2 mana a cast, cannot block"
        );
    }

    #[test]
    fn the_attributes_named_are_the_ones_that_move_the_weapon() {
        for kind in WeaponKind::ALL {
            let w = Weapon::of(kind, 10.0);
            let (damage, speed) = driven_by(w.attack);
            for a in Attribute::ALL {
                let mut more = Attributes([NEUTRAL; 6]);
                more.set(a, NEUTRAL + 10);
                let by = Derived::of(&more).weapon(w);
                assert_eq!(by.damage > w.damage, a == damage, "{kind:?} {a:?}");
                assert_eq!(by.windup < w.windup, a == speed, "{kind:?} {a:?}");
                assert_eq!(by.recover < w.recover, a == speed, "{kind:?} {a:?}");
            }
        }
    }

    #[test]
    fn a_thing_is_sold_to_whoever_pays_most_and_what_nobody_buys_has_no_price() {
        let brooch = item(ItemKind::Valuable(Valuable::Brooch), Rarity::Rare, [0; 6]);
        let (keeper, paid) = Keeper::best_for(&brooch);
        assert_eq!(keeper, Keeper::Jeweller);
        assert_eq!(
            facts(&brooch),
            [
                Fact::new(Tone::Plain, "Good only for selling"),
                Fact::new(
                    Tone::Worth,
                    format!("Sells for {paid} coin to the jeweller")
                ),
            ]
        );
        // A price line for just what somebody pays for.
        for it in everything(3) {
            let priced = facts(&it).iter().filter(|f| f.tone == Tone::Worth).count();
            assert_eq!(priced == 1, Keeper::best_for(&it).1 > 0, "{}", it.name);
            assert!(priced <= 1, "{}", it.name);
        }
    }

    /// Loot of every sort at `depth`, for every class: what every kind of
    /// source gives over a few seeds, and each kind of weapon, armour and
    /// the rest made at each rarity.
    fn everything(depth: u32) -> Vec<Item> {
        let mut ids = ItemIds::new();
        let mut out = vec![torch(ids.next()), lantern(ids.next())];
        let boss = Source::Enemy {
            kind: reigning(Rank::Boss, depth),
            elite: false,
        };
        let sources = [
            boss,
            Source::Chest { secret: true },
            Source::Breakable,
            Source::Trove(Trove::Coffer),
            Source::Trove(Trove::Reliquary),
        ];
        for class in Class::ALL {
            for seed in [1, 7, 42] {
                let mut rng = Rng::for_floor(seed, depth, class as u64);
                for source in sources {
                    for _ in 0..8 {
                        out.extend(roll(source, depth, class, &mut rng, &mut ids));
                    }
                }
                out.push(trophy(class, depth, &mut rng, &mut ids));
                out.push(waystone::stone(ids.next(), depth));
                let mut smith = Smith::new(&mut rng, &mut ids, class, depth);
                out.push(smith.health_potion());
                out.push(smith.mana_potion());
                out.push(smith.sight_elixir());
                out.push(smith.smoke_bomb());
                out.push(smith.venom_vial());
                out.extend(FOR_ANYONE.map(|make| make(&mut smith)));
                for rarity in Rarity::ALL {
                    out.extend(WeaponKind::ALL.map(|k| smith.weapon(k, rarity)));
                    out.extend(OffHandKind::ALL.map(|k| smith.off_hand(k, rarity)));
                    out.extend(BackKind::ALL.map(|k| smith.back(k, rarity)));
                    out.extend(Slot::ARMOUR.map(|s| smith.armour(s, rarity)));
                    let jewels = [ItemKind::Ring, ItemKind::Amulet, ItemKind::Trinket];
                    out.extend(jewels.map(|k| smith.jewel(k, rarity)));
                    out.extend(Valuable::ALL.map(|v| smith.valuable_of(v, rarity)));
                }
            }
        }
        out
    }

    #[test]
    fn every_line_of_real_loot_fits_and_no_bonus_is_missed() {
        for depth in 1..=30 {
            for it in everything(depth) {
                let facts = facts(&it);
                let kind = kind_line(&it);
                for line in facts.iter().map(|f| &f.text).chain([&kind]) {
                    assert!(
                        (1..=LINE_MAX).contains(&line.len()),
                        "{}: {line:?}",
                        it.name
                    );
                    assert!(line.bytes().all(|b| (b' '..=b'~').contains(&b)), "{line:?}");
                }
                assert!(!facts.is_empty(), "{}", it.name);
                // What the lines say of each attribute comes to what it
                // has, and each modifier has its line.
                let said: Vec<&str> = facts
                    .iter()
                    .filter(|f| matches!(f.tone, Tone::Bonus | Tone::Penalty))
                    .map(|f| f.text.as_str())
                    .collect();
                for a in Attribute::ALL {
                    let told: i32 = said
                        .iter()
                        .filter_map(|l| l.split_once(' '))
                        .filter(|&(_, what)| what == a.name() || what == "to all attributes")
                        .map(|(n, _)| n.parse::<i32>().unwrap())
                        .sum();
                    assert_eq!(told, it.bonuses.get(a), "{a:?} of {}: {said:?}", it.name);
                }
                for m in &it.modifiers {
                    let line = m.kind.describe(m.power);
                    assert!(said.contains(&line.as_str()), "{line} of {}", it.name);
                }
            }
        }
    }
}
