//! Relics (spec 4.5): one-off legendary pieces, each with a name, a make and
//! a rule no other piece has, in one table: [`Relic::def`].
//!
//! A relic is known by its name, as a trophy is ([`crate::trophies`]), so a
//! save says nothing more of one than of any other piece, and a relic must
//! never be renamed. It has a legendary's numbers but one enchant: its rule
//! takes the place of the other two. One may be worn at a time.
//!
//! What it does to the numbers is [`Effect`]s, and what a row of data can say
//! of the fight is [`Rule`]s, as a passive's are. The rest is asked about
//! where it counts, as [`Twist::Relic`], and lives in `combat/relics.rs`.

use crate::{
    classes::Wearer,
    combat::rules::{By, Does, Rule, Twist, When, on},
    forms::Form,
    gear::{Base, Make},
    items::{Inventory, Item, OffHandKind, WeaponKind},
    rng::Rng,
    training::Effect,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Relic {
    Homeward,
    Twinspite,
    Thirdfall,
    OpenVein,
    Tollkeeper,
    UnburiedCrown,
    Mirrorwall,
    HollowHands,
    Gravewalkers,
    Winterhem,
    RedTithe,
    SecondGrave,
}

/// What a relic is made as.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Made {
    Weapon(Form),
    Gear(Base),
}

impl Made {
    /// The name of the make.
    pub fn name(self) -> &'static str {
        match self {
            Made::Weapon(form) => form.name(),
            Made::Gear(base) => base.name(),
        }
    }
}

/// Everything that is one relic's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelicDef {
    /// The whole of the item's name, the name of its make among it: how it is
    /// known. Never changed once a save may carry it.
    pub name: &'static str,
    /// The word the command line knows it by (`--relic`).
    pub key: &'static str,
    pub made: Made,
    /// What its rule gives, and what that costs, each in a line.
    pub rule: &'static str,
    pub catch: &'static str,
    pub effects: &'static [Effect],
    pub rules: &'static [Rule],
}

impl Relic {
    pub const ALL: [Relic; 12] = [
        Relic::Homeward,
        Relic::Twinspite,
        Relic::Thirdfall,
        Relic::OpenVein,
        Relic::Tollkeeper,
        Relic::UnburiedCrown,
        Relic::Mirrorwall,
        Relic::HollowHands,
        Relic::Gravewalkers,
        Relic::Winterhem,
        Relic::RedTithe,
        Relic::SecondGrave,
    ];

    /// Its row in the table.
    pub const fn def(self) -> &'static RelicDef {
        match self {
            Self::Homeward => &RelicDef {
                name: "Homeward Longbow",
                key: "homeward",
                made: Made::Weapon(Form::Longbow),
                rule: "Arrows fly back to you, hitting again for a fifth of the damage",
                catch: "It draws 20% slower",
                effects: &[Effect::RangedSpeed(-0.2)],
                rules: &[],
            },
            Self::Twinspite => &RelicDef {
                name: "Twinspite Wand",
                key: "twinspite",
                made: Made::Weapon(Form::Wand),
                rule: "A bolt that hits splits in two, and each half seeks someone else",
                catch: "The first hit deals 10% less",
                effects: &[],
                rules: &[],
            },
            Self::Thirdfall => &RelicDef {
                name: "Thirdfall Warhammer",
                key: "thirdfall",
                made: Made::Weapon(Form::Warhammer),
                rule: "Every third blow in a row lands twice",
                catch: "The other two deal 10% less",
                effects: &[],
                rules: &[],
            },
            Self::OpenVein => &RelicDef {
                name: "Open Vein Dirk",
                key: "open-vein",
                made: Made::Weapon(Form::Dirk),
                rule: "Its blows cause bleeding, which goes deeper and never stops",
                catch: "Its blows deal 25% less",
                effects: &[Effect::MeleeDamage(-0.25)],
                rules: const { &[Rule::On(on(When::Landed, Does::Bleed(1)).by(By::Swing))] },
            },
            Self::Tollkeeper => &RelicDef {
                name: "Tollkeeper's Longsword",
                key: "tollkeeper",
                made: Made::Weapon(Form::Longsword),
                rule: "1% more damage for every 50 coin you carry, up to 30%",
                catch: "A blow that hurts you spills a twentieth of it",
                effects: &[],
                rules: &[],
            },
            Self::UnburiedCrown => &RelicDef {
                name: "Crown of the Unburied",
                key: "unburied",
                made: Made::Gear(Base::Crown),
                rule: "The raised last twice as long, and companions deal 50% more",
                catch: "All that heals you heals half",
                effects: &[Effect::Companions(0.5), Effect::Healing(-0.5)],
                rules: &[],
            },
            Self::Mirrorwall => &RelicDef {
                name: "Mirrorwall Shield",
                key: "mirrorwall",
                made: Made::Gear(Base::Shield),
                rule: "Shots you block or parry fly back the way they came",
                catch: "Blocks cost 50% more stamina, up to a third of yours for a shot",
                effects: &[],
                rules: &[],
            },
            Self::HollowHands => &RelicDef {
                name: "Gloves of the Hollow Hand",
                key: "hollow-hand",
                made: Made::Gear(Base::Gloves),
                rule: "A dodge at the last moment is a parry, whatever is in hand",
                catch: "You cannot raise a guard",
                effects: &[],
                rules: &[],
            },
            Self::Gravewalkers => &RelicDef {
                name: "Gravewalker Boots",
                key: "gravewalker",
                made: Made::Gear(Base::Boots),
                rule: "Enemies notice you from half as far",
                catch: "You cannot run",
                effects: &[Effect::Quiet(0.5)],
                rules: &[],
            },
            Self::Winterhem => &RelicDef {
                name: "Winterhem Cloak",
                key: "winterhem",
                made: Made::Gear(Base::Cloak),
                rule: "Every 5 seconds a dodge leaves a burst of cold where it began",
                catch: "Dodging costs 20% more stamina",
                effects: &[],
                rules: &[],
            },
            Self::RedTithe => &RelicDef {
                name: "Red Tithe Amulet",
                key: "red-tithe",
                made: Made::Gear(Base::Amulet),
                rule: "The mana you are short of is paid in health",
                catch: "It will take you down to 1 health",
                effects: &[],
                rules: &[],
            },
            Self::SecondGrave => &RelicDef {
                name: "Second Grave Ring",
                key: "second-grave",
                made: Made::Gear(Base::Ring),
                rule: "Once a floor, a killing blow leaves you at 20% health",
                catch: "10% less maximum health",
                effects: &[Effect::MaxHealth(-0.1)],
                rules: &[],
            },
        }
    }

    pub fn from_key(key: &str) -> Option<Relic> {
        Self::ALL.into_iter().find(|r| r.def().key == key)
    }

    /// Which relic `item` is, if it is one.
    pub fn of_item(item: &Item) -> Option<Relic> {
        Self::ALL.into_iter().find(|r| r.def().name == item.name)
    }

    /// The relic worn, if any.
    pub fn worn(inventory: &Inventory) -> Option<Relic> {
        inventory.worn().find_map(Self::of_item)
    }

    /// What it does in the fight: its rows, and itself for what they cannot
    /// say.
    pub fn rules(self) -> impl Iterator<Item = Rule> {
        let own = Rule::Twist(Twist::Relic(self));
        self.def().rules.iter().copied().chain([own])
    }

    /// Whether `who` could make use of it. By the class, the trait and the
    /// Apprentice's weapon alone, which last the run, so that what a run
    /// deals ([`dealt`]) does not change with a lesson.
    pub fn suits(self, who: Wearer) -> bool {
        let spends_mana = who.kin().def().spends_mana;
        let made = match self.def().made {
            Made::Weapon(form) => who.armed && who.weapons().contains(&form.kind()),
            Made::Gear(base) => !(who.light && base.def().make.is_some_and(Make::is_heavy)),
        };
        made && match self {
            Self::Tollkeeper => who.coin,
            Self::UnburiedCrown => who.companions,
            // A guard wants a melee weapon, and a shield a hand.
            Self::Mirrorwall => {
                who.kin().def().off_hand == Some(OffHandKind::Shield)
                    || who.specialty == Some(WeaponKind::Sword)
            }
            Self::RedTithe => spends_mana,
            _ => true,
        }
    }
}

/// Salts the stream the relics of a run are shuffled by.
const DEALT_SALT: u64 = 0x4E1C_D3A1;

/// The `n`th relic the run of `seed` has for `who`: none comes twice. The
/// first is an altar's, and each after it the boss's of that layer, counted
/// from 1.
pub fn dealt(seed: u64, who: Wearer, n: usize) -> Option<Relic> {
    let mut all: Vec<Relic> = Relic::ALL.into_iter().filter(|r| r.suits(who)).collect();
    Rng::for_floor(seed, 0, DEALT_SALT).shuffle(&mut all);
    all.get(n).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        derived::{self, Derived},
        items::{Character, Class, Consumable, InvError, ItemIds, PerkState, Place, Rarity, Slot},
        loot,
        potions::{self, Effects},
        run::Run,
        world::World,
    };

    fn made(relic: Relic, depth: u32) -> Item {
        let (mut rng, mut ids) = (Rng::new(7), ItemIds::new());
        loot::relic(relic, Class::Barbarian, depth, &mut rng, &mut ids)
    }

    #[test]
    fn a_relic_is_known_by_its_name_and_made_as_its_make() {
        for relic in Relic::ALL {
            let item = made(relic, 6);
            assert_eq!(Relic::of_item(&item), Some(relic));
            assert_eq!(item.rarity, Rarity::Legendary);
            assert_eq!(item.enchants.len(), 1, "{relic:?}");
            match relic.def().made {
                Made::Weapon(form) => assert_eq!(Form::of_item(&item), Some(form)),
                Made::Gear(base) => assert_eq!(Base::of_item(&item), Some(base)),
            }
            let def = relic.def();
            assert!(def.name.len() <= loot::NAME_MAX, "{relic:?}");
            for line in [def.name, def.key, def.rule, def.catch] {
                assert!(!line.is_empty() && line.is_ascii(), "{relic:?}");
            }
            assert_eq!(Relic::from_key(def.key), Some(relic));
        }
    }

    #[test]
    fn one_can_be_started_with_whatever_is_in_its_way() {
        for relic in Relic::ALL {
            // An axe and a shield, or a bow in both hands.
            for class in [Class::Barbarian, Class::Ranger] {
                let mut world = World::with_class(Run::new(1), class);
                let carried = world.character.inventory.items().count();
                assert!(world.give_relic(relic), "{relic:?}, {class:?}");
                let inventory = &world.character.inventory;
                assert_eq!(Relic::worn(inventory), Some(relic));
                assert_eq!(inventory.items().count(), carried + 1);
            }
        }
    }

    #[test]
    fn a_lesson_or_a_piece_of_gear_changes_no_deal() {
        for class in Class::ALL {
            let mut ch = loot::starting_character(class, 3, &mut ItemIds::new());
            let deal = |ch: &Character| -> Vec<Relic> {
                let who = Wearer::of(ch);
                (0..).map_while(|n| dealt(3, who, n)).collect()
            };
            let before = deal(&ch);
            (ch.level, ch.currency) = (30, 0);
            crate::training::refresh(&mut ch);
            for perk in &mut ch.perks {
                perk.state = PerkState::Trained;
            }
            let mut ids = ItemIds::starting_at(900);
            for item in loot::enchanted_kit(class, 9, 3, &mut ids) {
                let at = ch.inventory.add(item).unwrap();
                ch.inventory.equip(at).unwrap();
            }
            ch.bargains = crate::altars::Bargain::ALL.to_vec();
            assert_eq!(deal(&ch), before, "{class:?}");
        }
    }

    /// What the boss of `depth` leaves someone of `class` in the run of
    /// `seed`, all of it: what it rolls as anything does, and then a relic
    /// if there is one.
    fn left(seed: u64, depth: u32, class: Class) -> Vec<Item> {
        let mut world = World::with_class(Run::at_depth(seed, depth), class);
        world.combat.enemies.retain(|e| e.kind.is_boss());
        assert_eq!(world.combat.enemies.len(), 1, "one boss at {depth}");
        world.combat.chests.clear();
        let boss = &world.combat.enemies[0];
        let (kind, elite) = (boss.kind, boss.elite);
        let mut rng = Rng::for_floor(seed, depth, boss.loot_seed);
        let source = loot::Source::Enemy { kind, elite };
        let who = Wearer::of(&world.character);
        let rolled = loot::roll(source, depth, who, &mut rng, &mut ItemIds::new());
        world.loot_everything();
        let lying = world.ground.items().iter();
        let left: Vec<Item> = lying.map(|g| g.item.clone()).collect();
        let sort = |it: &Item| (it.name.clone(), it.bonuses, it.enchants.clone());
        let mine: Vec<_> = left.iter().map(sort).take(rolled.len()).collect();
        assert_eq!(mine, rolled.iter().map(sort).collect::<Vec<_>>());
        assert!(
            left[rolled.len()..]
                .iter()
                .all(|it| Relic::of_item(it).is_some())
        );
        left
    }

    #[test]
    fn a_layer_s_boss_leaves_the_relic_dealt_to_it_half_the_time() {
        let class = Class::Barbarian;
        let (mut found, runs) = (0, 40);
        for seed in 0..runs {
            for layer in [1, 2] {
                let items = left(seed, layer * 5, class);
                let relics: Vec<Relic> = items.iter().filter_map(Relic::of_item).collect();
                let due = dealt(seed, class.into(), layer as usize);
                assert!(relics.is_empty() || relics == [due.unwrap()], "{relics:?}");
                found += relics.len();
            }
        }
        let share = found as f32 / (2 * runs) as f32;
        assert!((0.35..0.65).contains(&share), "{share}");
        // Past the end of the deal there is none.
        for seed in 0..8 {
            let layers = (0..).map_while(|n| dealt(seed, class.into(), n)).count();
            let items = left(seed, 5 * layers as u32, class);
            assert!(items.iter().all(|it| Relic::of_item(it).is_none()));
        }
    }

    #[test]
    fn no_other_loot_and_no_keeper_has_one() {
        let mut ids = ItemIds::new();
        let none = |items: &[Item]| {
            for item in items {
                assert_eq!(Relic::of_item(item), None, "{}", item.name);
            }
        };
        for class in Class::ALL {
            let mut rng = Rng::new(class as u64);
            for depth in [1, 5, 40] {
                let mut smith = loot::Smith::new(&mut rng, &mut ids, class, depth);
                for _ in 0..1500 {
                    none(&[smith.gear(Rarity::Legendary), smith.gear(Rarity::Epic)]);
                }
                for seed in 0..12 {
                    none(&loot::enchanted_kit(class, depth, seed, &mut ids));
                    for keeper in crate::shop::Keeper::ALL {
                        none(&keeper.for_visit(seed, depth, class, &mut ids).items);
                    }
                }
            }
        }
    }

    #[test]
    fn one_sold_can_be_bought_back() {
        use crate::shop::{Keeper, Stock};
        let mut ch = Character::new("Test", Class::Barbarian);
        let relic = made(Relic::SecondGrave, 5);
        let at = ch.inventory.add(relic.clone()).unwrap();
        ch.inventory.equip(at).unwrap();
        let worn = Place::Equipped(Slot::RingLeft);
        let mut stock = Stock::default();
        let paid = Keeper::Merchant.sell(&mut ch, &mut stock, worn).unwrap();
        assert!(paid > 0 && Relic::worn(&ch.inventory).is_none());
        let back = Keeper::Merchant.buy_back(&mut ch, &mut stock, 0).unwrap();
        assert_eq!(ch.inventory.get(back), Some(&relic));
    }

    #[test]
    fn one_is_worn_at_a_time_whichever_way_it_is_tried() {
        let mut ids = ItemIds::starting_at(50);
        let mut rng = Rng::new(3);
        let mut one = |r| loot::relic(r, Class::Barbarian, 3, &mut rng, &mut ids);
        let mut inv = Inventory::new();
        let cloak = inv.add(one(Relic::Winterhem)).unwrap();
        inv.equip(cloak).unwrap();
        let ring = inv.add(one(Relic::SecondGrave)).unwrap();
        let before = inv.clone();
        let finger = Place::Equipped(Slot::RingRight);
        assert_eq!(inv.equip(ring), Err(InvError::OneRelic));
        assert_eq!(inv.move_item(ring, finger), Err(InvError::OneRelic));
        assert_eq!(inv, before);
        // With the first off, the second goes on.
        inv.unequip(Slot::Back).unwrap();
        inv.equip(ring).unwrap();
        assert_eq!(Relic::worn(&inv), Some(Relic::SecondGrave));

        // One for another in the same slot, either way, or for one that a
        // two-hander takes off.
        let mut inv = Inventory::new();
        let main = Place::Equipped(Slot::MainHand);
        for relic in [Relic::Tollkeeper, Relic::OpenVein] {
            let at = inv.add(one(relic)).unwrap();
            inv.equip(at).unwrap();
            assert_eq!(Relic::worn(&inv), Some(relic));
        }
        inv.move_item(Place::Backpack(0), main).unwrap();
        assert_eq!(Relic::worn(&inv), Some(Relic::Tollkeeper));
        inv.move_item(main, Place::Backpack(0)).unwrap();
        assert_eq!(Relic::worn(&inv), Some(Relic::OpenVein));
        let _ = inv.take(main);
        for relic in [Relic::Mirrorwall, Relic::Homeward] {
            let at = inv.add(one(relic)).unwrap();
            inv.equip(at).unwrap();
            assert_eq!(Relic::worn(&inv), Some(relic));
        }

        // A save with two on is laid out as it is: the first counts, and
        // either can be taken off, but no third put on.
        let mut inv = Inventory::new();
        assert!(inv.restore(Place::Equipped(Slot::Back), one(Relic::Winterhem)));
        assert!(inv.restore(Place::Equipped(Slot::Head), one(Relic::UnburiedCrown)));
        assert_eq!(Relic::worn(&inv), Some(Relic::UnburiedCrown));
        let third = inv.add(one(Relic::SecondGrave)).unwrap();
        assert_eq!(inv.equip(third), Err(InvError::OneRelic));
        inv.unequip(Slot::Head).unwrap();
        assert_eq!(Relic::worn(&inv), Some(Relic::Winterhem));
    }

    #[test]
    fn everything_that_heals_goes_by_what_healing_is_worth() {
        let mut world = World::with_class(Run::new(1), Class::Barbarian);
        let whole = world.character.clone();
        let crown = made(Relic::UnburiedCrown, 1);
        let head = Place::Equipped(Slot::Head);
        let _ = world.character.inventory.take(head);
        assert!(world.character.inventory.restore(head, crown));
        world.apply_gear();
        let halved = derived::health_regen(&world.character) / derived::health_regen(&whole);
        let vitality = |ch: &Character| Derived::of(&ch.attributes()).health_regen;
        let expected = 0.5 * vitality(&world.character) / vitality(&whole);
        assert!((halved - expected).abs() < 1e-4, "{halved}");

        let mut drunk = |healing: f32| {
            let f = &mut world.combat.fighter;
            (f.healing, f.max_health, f.health) = (healing, 200.0, 10.0);
            let potion = Consumable::HealthPotion(40);
            potions::drink(potion, "", 0.0, f, &mut Effects::default()).unwrap();
            f.health - 10.0
        };
        assert_eq!((drunk(1.0), drunk(0.5)), (40.0, 20.0));
    }

    #[test]
    fn a_run_deals_everyone_several_and_none_twice() {
        for class in Class::ALL {
            for seed in 0..20 {
                let who = Wearer::from(class);
                let run: Vec<Relic> = (0..).map_while(|n| dealt(seed, who, n)).collect();
                // A Monk, with no shield and no mana, has the fewest.
                assert!(run.len() >= 4, "{class:?} has {}", run.len());
                for (i, relic) in run.iter().enumerate() {
                    assert!(relic.suits(who) && !run[i + 1..].contains(relic));
                }
            }
        }
    }
}
