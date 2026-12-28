//! The races a character may be (spec 4.6), in one table: [`Race::def`]
//! gives each one [`RaceDef`] row, and the rest of the game reads its facts
//! from there. Any race may be any class.
//!
//! A race is its attributes, a gift, what the gift costs, and one way the
//! dungeon treats it otherwise. What it does to the numbers is [`Effect`]s
//! and what it does in the fight is [`Rule`]s, as a trained passive's are;
//! what neither can say is a field here, asked about where it counts.
//!
//! To add a race: add its variant to [`Race`] and to [`Race::ALL`], write
//! its row in [`Race::def`], and draw its sigil and its figure
//! ([`crate::doll`]).

use crate::{
    combat::rules::{By, Does, If, Rule, When, on},
    items::{Attributes, Class},
    sigils::Sigil,
    training::Effect,
};

/// The races (spec 4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Race {
    #[default]
    Human,
    Elf,
    Skeleton,
    Gnome,
    Goblin,
    Orc,
}

/// Everything about one race. A share or a multiple that changes nothing is
/// as [`PLAIN`] has it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)] // Until the screens and the sounds read it all.
pub struct RaceDef {
    /// What it is called on the screens: "Orc".
    pub name: &'static str,
    /// The word a save writes for it. It never changes once saves carry it.
    pub key: &'static str,
    /// What it is known for, in a line.
    pub identity: &'static str,
    /// What it adds to the class's starting attributes, or takes off them.
    pub attributes: Attributes,
    /// What its gift is called, and what it gives.
    pub gift: &'static str,
    pub gives: &'static str,
    /// What it costs, if anything.
    pub costs: Option<&'static str>,
    /// How the dungeon, or the town over it, treats it otherwise.
    pub dungeon: &'static str,
    /// The picture that stands for it and for its gift.
    pub sigil: Sigil,
    /// What it does to the numbers, as a trained perk would.
    pub effects: &'static [Effect],
    /// What it does in the fight, as a trained perk would.
    pub rules: &'static [Rule],
    /// From how far enemies notice it, as a multiple; and the dead among
    /// them ([`crate::combat::EnemyKind::is_undead`]), on top of that.
    pub noticed: f32,
    pub noticed_by_dead: f32,
    /// What health potions and health's own return are worth to it, as a
    /// multiple.
    pub mending: f32,
    /// Experience earned and coin found, as a multiple.
    pub learning: f32,
    pub coin: f32,
    /// What the trainer asks of it, and what the keepers do, in hundredths
    /// of the price.
    pub training_price: u64,
    pub shop_price: u64,
    /// How near a secret door shows itself to it, in tiles; 0 for never.
    pub finds_doors: f32,
    /// Whether it is too light to spring a trap's plate.
    pub light_tread: bool,
    /// How high its eyes are, in tiles.
    pub eyes: f32,
    /// How much higher its voice is than a man's, or a skeleton's rattle
    /// than the dungeon's skeletons', as a multiple of pitch.
    pub voice: f32,
    /// Names it may be given, to pick from at random.
    pub names: [&'static str; 8],
}

/// A row that changes nothing, to fill in.
const PLAIN: RaceDef = RaceDef {
    name: "",
    key: "",
    identity: "",
    attributes: Attributes::ZERO,
    gift: "",
    gives: "",
    costs: None,
    dungeon: "",
    sigil: Sigil::Human,
    effects: &[],
    rules: &[],
    noticed: 1.0,
    noticed_by_dead: 1.0,
    mending: 1.0,
    learning: 1.0,
    coin: 1.0,
    training_price: 100,
    shop_price: 100,
    finds_doors: 0.0,
    light_tread: false,
    eyes: crate::player::EYE_HEIGHT,
    voice: 1.0,
    names: [""; 8],
};

// What each does in the fight. (Made by function calls, so they cannot be
// written into the rows below.)
const HUMAN_RULES: &[Rule] = &[Rule::On(on(When::Low, Does::Ward(0.1)).every(60.0))];
const SKELETON_RULES: &[Rule] = &[
    Rule::On(on(When::Brink, Does::Stand(0.15)).every(180.0)),
    Rule::On(on(When::Slew, Does::Heal(0.03)).every(1.0)),
];
const GNOME_RULES: &[Rule] = &[Rule::On(on(When::Used, Does::Quicken(0.15, 3.0)))];
const ORC_RULES: &[Rule] = &[
    Rule::On(on(When::Low, Does::Cow(2.5)).every(45.0)),
    Rule::On(on(When::Low, Does::Quicken(0.25, 6.0)).every(45.0)),
];

impl Race {
    /// Every race, in the order the creator shows them.
    pub const ALL: [Race; 6] = [
        Race::Human,
        Race::Elf,
        Race::Skeleton,
        Race::Gnome,
        Race::Goblin,
        Race::Orc,
    ];

    /// Its row in the table.
    pub const fn def(self) -> &'static RaceDef {
        match self {
            Self::Human => &RaceDef {
                name: "Human",
                key: "human",
                identity: "Good at nothing in particular, and quick to learn.",
                gift: "Grit",
                gives: "Falling below 30% health wards you for 10% of it, once a minute. 10% more experience.",
                dungeon: "The trainer asks 10% less.",
                sigil: Sigil::Human,
                rules: HUMAN_RULES,
                learning: 1.1,
                training_price: 90,
                names: [
                    "Varric", "Morwen", "Edric", "Sable", "Corvin", "Ysolde", "Brand", "Hesk",
                ],
                ..PLAIN
            },
            Self::Elf => &RaceDef {
                name: "Elf",
                key: "elf",
                identity: "Quiet, quick and easily broken.",
                // STR, VIT, AGI, DEX, INT, WIS
                attributes: Attributes([-1, -2, 1, 2, 0, 0]),
                gift: "Light Foot",
                gives: "Enemies notice you from 30% nearer. The unaware take 25% more from you.",
                costs: Some("10% less maximum health."),
                dungeon: "Secret doors within 1.5 tiles show themselves.",
                sigil: Sigil::Elf,
                effects: &[Effect::MaxHealth(-0.1)],
                rules: &[Rule::More(By::Any, [If::Unaware, If::Always], 0.25)],
                noticed: 0.7,
                finds_doors: 1.5,
                eyes: 0.86,
                voice: 1.1,
                names: [
                    "Aelith", "Caldor", "Faelar", "Ithiel", "Liora", "Naeris", "Sylwen", "Thalen",
                ],
                ..PLAIN
            },
            Self::Skeleton => &RaceDef {
                name: "Skeleton",
                key: "skeleton",
                identity: "Died once already, and did not care for it.",
                attributes: Attributes([0, -2, 0, 1, 1, 0]),
                gift: "Put Back Together",
                gives: "A killing blow leaves you at 1 health, warded, once every 3 minutes. A blow that kills mends 3% of your health.",
                costs: Some("Health potions, and health's own return, are worth half."),
                dungeon: "The dead notice you from half as far.",
                sigil: Sigil::Skeleton,
                rules: SKELETON_RULES,
                noticed_by_dead: 0.5,
                // Lower than the bones of the dungeon's own dead.
                voice: 0.82,
                mending: 0.5,
                names: [
                    "Ossian",
                    "Marrow",
                    "Rattle",
                    "Mortimer",
                    "Clack",
                    "Tibia",
                    "Old Yorick",
                    "Femke",
                ],
                ..PLAIN
            },
            Self::Gnome => &RaceDef {
                name: "Gnome",
                key: "gnome",
                identity: "Small, clever and short of breath.",
                attributes: Attributes([-2, -1, 0, 0, 2, 1]),
                gift: "Tinker's Mind",
                gives: "Skills are ready 8% sooner. Using one quickens you by 15% for 3 seconds.",
                costs: Some("12 less maximum stamina."),
                dungeon: "Too light to spring the plate of a trap.",
                sigil: Sigil::Gnome,
                effects: &[Effect::Cooldown(0.08), Effect::MaxStamina(-12.0)],
                rules: GNOME_RULES,
                light_tread: true,
                eyes: 0.62,
                voice: 1.35,
                names: [
                    "Fizzwick", "Nib", "Tock", "Brindle", "Pim", "Wizzle", "Dabble", "Quill",
                ],
                ..PLAIN
            },
            Self::Goblin => &RaceDef {
                name: "Goblin",
                key: "goblin",
                identity: "Light fingers, and no manners at all.",
                attributes: Attributes([-1, 0, 2, 1, 0, -2]),
                gift: "Dirty Fighter",
                gives: "Blows from behind deal 20% more.",
                costs: Some("Every keeper in town asks 15% more."),
                dungeon: "You find 25% more coin in it.",
                sigil: Sigil::Goblin,
                rules: &[Rule::More(By::Any, [If::Behind, If::Always], 0.2)],
                coin: 1.25,
                shop_price: 115,
                eyes: 0.66,
                voice: 1.25,
                names: [
                    "Snik", "Grubb", "Mazzit", "Pok", "Skarn", "Vexa", "Nogg", "Ziggle",
                ],
                ..PLAIN
            },
            Self::Orc => &RaceDef {
                name: "Orc",
                key: "orc",
                identity: "Big, loud and at its best when losing.",
                attributes: Attributes([2, 1, 0, 0, -1, -2]),
                gift: "Blood Up",
                gives: "Falling below 30% health staggers everyone within 2.5 tiles and quickens you by 25% for 6 seconds, once every 45 seconds.",
                costs: Some("Skills take 10% longer to be ready."),
                dungeon: "Loud: enemies notice you from 25% further.",
                sigil: Sigil::Orc,
                effects: &[Effect::Cooldown(-0.1)],
                rules: ORC_RULES,
                noticed: 1.25,
                // As high as clears a lintel, looking straight up under one.
                eyes: 0.88,
                voice: 0.78,
                names: [
                    "Grosh", "Urzog", "Magra", "Thokk", "Brakka", "Yazga", "Drog", "Shura",
                ],
                ..PLAIN
            },
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// One of this race and of `class`, as the screens say it: "Orc
    /// Barbarian".
    pub fn and_class(self, class: Class) -> String {
        format!("{} {}", self.name(), class.name())
    }

    /// The race a save writes as `key`.
    pub fn from_key(key: &str) -> Option<Race> {
        Self::ALL.into_iter().find(|r| r.def().key == key)
    }
}

/// The longest there is of [`Race::and_class`], for the screens' tests of
/// the room they have for it.
#[cfg(test)]
pub(crate) fn longest_who() -> String {
    let all = Race::ALL
        .into_iter()
        .flat_map(|r| Class::ALL.map(|c| r.and_class(c)));
    all.max_by_key(String::len).expect("there are some")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_whole_and_apart() {
        for (i, r) in Race::ALL.into_iter().enumerate() {
            let d = r.def();
            for words in [d.name, d.identity, d.gift, d.gives, d.dungeon] {
                assert!(!words.is_empty() && words.is_ascii(), "{r:?}");
            }
            assert!(d.key.chars().all(|c| c.is_ascii_lowercase()), "{r:?}");
            assert_eq!(Race::from_key(d.key), Some(r));
            // What it is given in one attribute is taken off another.
            assert_eq!(d.attributes.0.iter().sum::<i32>(), 0, "{r:?}");
            assert!(d.names.iter().all(|n| !n.is_empty() && n.is_ascii()));
            for other in &Race::ALL[i + 1..] {
                assert_ne!(d.key, other.def().key);
                assert_ne!(d.sigil, other.def().sigil);
            }
        }
        assert_eq!(Race::from_key("Orc"), None);
        // Whoever is asked for by no name at all is Human, and Human bends
        // no attribute: a save from before races reads as it was.
        assert_eq!(Race::default(), Race::Human);
        assert_eq!(Race::Human.def().attributes, Attributes::ZERO);
    }

    #[test]
    fn save_keys_stay_as_saves_have_them() {
        let keys = Race::ALL.map(|r| r.def().key);
        assert_eq!(keys, ["human", "elf", "skeleton", "gnome", "goblin", "orc"]);
    }

    // ----- what each does ------------------------------------------------------

    use crate::{
        combat::{
            Combat, EnemyKind, Event, Mind, Stroke,
            rules::tests::{HERE, NORTH, before, fight, foe, go, nearly, struck, swing},
        },
        items::{Character, Class, Consumable, ItemKind, WeaponKind},
        shop::{Keeper, Stock},
        skills::Cost,
        training,
    };

    fn of(race: Race, class: Class) -> Character {
        let mut ch = Character::new("Test", class);
        ch.race = race;
        ch
    }

    /// A fight with nothing in it but `race`.
    fn hands(race: Race) -> Combat {
        let mut c = fight(&[], WeaponKind::Sword);
        c.fighter.race = race;
        let ch = of(race, Class::Barbarian);
        c.fighter.take_rules(training::rules(&ch));
        c
    }

    /// `c`'s player, at full health, is struck down to `share` of it by one
    /// who stands `tiles` away. Whether their race answered.
    fn brought_to(c: &mut Combat, share: f32, tiles: f32) -> bool {
        c.enemies = vec![foe(EnemyKind::Skeleton, before(tiles))];
        let f = &mut c.fighter;
        f.health = f.max_health;
        let blow = f.knack.ward + (1.0 - share) * f.max_health;
        let sigil = f.race.def().sigil;
        let (_, events) = struck(c, 0, blow, None);
        let theirs = |e: &Event| matches!(e, Event::Perk { sigil: s, .. } if *s == sigil);
        events.iter().any(theirs)
    }

    #[test]
    fn grit_wards_a_human_brought_low_once_a_minute() {
        let mut c = hands(Race::Human);
        assert!(!brought_to(&mut c, 0.35, 1.0));
        assert!(brought_to(&mut c, 0.25, 1.0));
        nearly(c.fighter.knack.ward, 0.1 * c.fighter.max_health);
        assert!(!brought_to(&mut c, 0.25, 1.0));
        go(&mut c, Default::default(), 60.5);
        assert!(brought_to(&mut c, 0.25, 1.0));
    }

    #[test]
    fn a_skeleton_is_put_back_together_once_and_mends_by_killing() {
        let mut c = hands(Race::Skeleton);
        assert!(brought_to(&mut c, -5.0, 1.0));
        assert_eq!(c.fighter.health, 1.0);
        nearly(c.fighter.knack.ward, 0.15 * c.fighter.max_health);
        // A blow that kills, then another before the second is out.
        for healed in [6.0, 0.0] {
            c.fighter.health = 100.0;
            c.enemies = vec![foe(EnemyKind::Skeleton, before(0.9))];
            c.enemies[0].health = 1.0;
            swing(&mut c, Stroke::Light { step: 1 });
            assert!(!c.enemies[0].is_alive());
            nearly(c.fighter.health, 100.0 + healed);
        }
        assert!(!brought_to(&mut c, -5.0, 1.0));
        assert!(c.fighter.is_dead());
    }

    #[test]
    fn an_orc_brought_low_staggers_those_near_and_is_quicker() {
        for (tiles, reached) in [(2.0, true), (3.5, false)] {
            let mut c = hands(Race::Orc);
            assert!(brought_to(&mut c, 0.25, tiles));
            nearly(c.fighter.haste(), 1.25);
            go(&mut c, Default::default(), 0.05);
            assert_eq!(c.enemies[0].is_staggered(), reached, "{tiles}");
            go(&mut c, Default::default(), 6.0);
            nearly(c.fighter.haste(), 1.0);
            assert!(!brought_to(&mut c, 0.25, tiles));
        }
    }

    #[test]
    fn a_gnome_is_quicker_for_using_a_skill() {
        let mut ch = of(Race::Gnome, Class::Barbarian);
        ch.level = 20;
        training::learn_all(&mut ch, 0);
        let mut c = hands(Race::Gnome);
        c.fighter.skills = training::skills(&ch);
        nearly(c.fighter.haste(), 1.0);
        crate::combat::rules::tests::skill(&mut c, 0);
        nearly(c.fighter.haste(), 1.15);
    }

    #[test]
    fn elves_strike_the_unaware_harder_and_goblins_strike_backs_harder() {
        let dealt = |race, unaware: bool, behind: bool| {
            let mut c = hands(race);
            let mut e = foe(EnemyKind::Skeleton, before(0.9));
            if unaware {
                e.mind = Mind::Idle;
            }
            if behind {
                e.face(NORTH);
            }
            c.enemies.push(e);
            swing(&mut c, Stroke::Light { step: 1 });
            1000.0 - c.enemies[0].health
        };
        for (race, unaware, behind, by) in [
            (Race::Elf, false, false, 1.0),
            (Race::Elf, true, false, 1.25),
            (Race::Elf, false, true, 1.0),
            (Race::Goblin, false, false, 1.0),
            (Race::Goblin, true, false, 1.0),
            (Race::Goblin, false, true, 1.2),
        ] {
            let plain = dealt(Race::Human, unaware, behind);
            assert!(plain > 0.0);
            nearly(dealt(race, unaware, behind), by * plain);
        }
    }

    #[test]
    fn each_is_noticed_from_as_far_as_it_says() {
        let notices = |race, kind, share: f32| {
            let mut c = hands(race);
            let mut e = foe(kind, HERE);
            e.mind = Mind::Idle;
            // Past hearing, and in the hall.
            e.stats.notice = 4.0;
            e.pos = before(4.0 * share);
            c.enemies.push(e);
            go(&mut c, Default::default(), 0.05);
            c.enemies[0].mind != Mind::Idle
        };
        let (living, dead) = (EnemyKind::Rat, EnemyKind::Skeleton);
        assert!(!living.is_undead() && dead.is_undead());
        for (race, kind, reach) in [
            (Race::Human, living, 1.0),
            (Race::Human, dead, 1.0),
            (Race::Elf, living, 0.7),
            (Race::Skeleton, living, 1.0),
            (Race::Skeleton, dead, 0.5),
            (Race::Orc, living, 1.25),
        ] {
            assert!(notices(race, kind, reach - 0.04), "{race:?} {kind:?}");
            assert!(!notices(race, kind, reach + 0.04), "{race:?} {kind:?}");
        }
    }

    #[test]
    fn potions_and_rest_are_worth_half_to_a_skeleton() {
        let healed = |race| {
            let mut f = hands(race).fighter;
            f.health = 10.0;
            let potion = Consumable::HealthPotion(40);
            crate::potions::drink(potion, "Potion", 0.0, &mut f, &mut Default::default()).unwrap();
            f.health - 10.0
        };
        assert_eq!((healed(Race::Human), healed(Race::Skeleton)), (40.0, 20.0));
        // Nor is it their lower Vitality alone.
        let mut man = of(Race::Human, Class::Monk);
        let bones = of(Race::Skeleton, Class::Monk);
        man.base = bones.attributes_unrested();
        nearly(
            crate::derived::health_regen(&bones),
            0.5 * crate::derived::health_regen(&man),
        );
    }

    #[test]
    fn every_race_can_pay_for_every_class_s_skills() {
        for class in Class::ALL {
            for race in Race::ALL {
                let mut ch = of(race, class);
                ch.level = 20;
                training::learn_all(&mut ch, 0);
                for skill in training::skills(&ch).into_iter().flatten() {
                    let (cost, has) = match skill.def().cost {
                        Cost::Stamina(n) => (n, crate::derived::max_stamina(&ch)),
                        Cost::Mana(n) => (n, ch.max_mana() as f32),
                    };
                    assert!(has >= cost, "{race:?} {class:?}: {cost} of {has}");
                }
            }
        }
    }

    #[test]
    fn what_a_goblin_is_asked_is_what_they_pay() {
        for keeper in [Keeper::Merchant, Keeper::Jeweller, Keeper::Smuggler] {
            let (mut man, mut goblin) = (
                of(Race::Human, Class::Rogue),
                of(Race::Goblin, Class::Rogue),
            );
            let mut ids = crate::items::ItemIds::new();
            let dear = crate::items::sample_character(Class::Rogue, 3);
            let mut goods: Vec<_> = dear.inventory.worn().cloned().collect();
            goods.retain(|i| !matches!(i.kind, ItemKind::Consumable(_)));
            for item in &mut goods {
                item.id = ids.next();
            }
            let unknown = vec![goods[0].id];
            let stock = Stock {
                items: goods,
                unknown,
                ..Stock::default()
            };
            for (i, item) in stock.items.iter().enumerate() {
                let plain = keeper.asks(&man, &stock, item);
                let asked = keeper.asks(&goblin, &stock, item);
                assert_eq!(asked, plain * 115 / 100, "{}", item.name);
                for (ch, price) in [(&mut man, plain), (&mut goblin, asked)] {
                    ch.currency = price;
                    keeper.buy(ch, &mut stock.clone(), i).unwrap();
                    assert_eq!(ch.currency, 0, "{}", item.name);
                }
            }
        }
    }

    // ----- in the dungeon ------------------------------------------------------

    use crate::{growth::Deed, run::Run, world::World};
    use engine::{InputState, glam::Vec2};

    fn world(seed: u64, race: Race) -> World {
        let mut world = World::new(Run::new(seed));
        world.be("", race);
        world.combat.enemies.clear();
        world
    }

    #[test]
    fn humans_learn_more_and_goblins_find_more() {
        let earned = |race| {
            let mut world = world(1, race);
            let held = world.character.currency;
            let deed = Deed::Slew {
                kind: EnemyKind::Lord,
                elite: false,
            };
            let xp = world.award(deed, 7);
            (xp as f64, (world.character.currency - held) as f64)
        };
        let (xp, coin) = earned(Race::Elf);
        let near = |got: f64, want: f64| assert!((got - want).abs() < 1.0, "{got}, not {want}");
        let (more, same) = earned(Race::Human);
        near(more, 1.1 * xp);
        near(same, coin);
        let (same, more) = earned(Race::Goblin);
        near(same, xp);
        near(more, 1.25 * coin);
    }

    #[test]
    fn an_elf_sees_a_secret_door_from_beside_it_and_is_paid_for_it() {
        let mut checked = 0;
        for seed in 1..=6 {
            for race in [Race::Human, Race::Elf] {
                let mut world = world(seed, race);
                let Some(&(x, y)) = world.floor.secret_doors().first() else {
                    continue;
                };
                let floor = &world.floor;
                let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .map(|(ox, oy)| (x as i32 + ox, y as i32 + oy));
                let at = beside
                    .into_iter()
                    .find(|&(x, y)| floor.tile(x, y).is_walkable())
                    .unwrap();
                world.player.pos = Vec2::new(at.0 as f32 + 0.5, at.1 as f32 + 0.5);
                world.tick(&InputState::default(), 1.0 / 60.0);
                let shown = world.floor.tile(x as i32, y as i32) == dungeon::Tile::Door;
                assert_eq!(shown, race == Race::Elf, "seed {seed}");
                assert_eq!(world.character.xp > 0, shown, "seed {seed}");
                checked += 1;
            }
        }
        assert!(checked >= 6, "{checked}");
    }
}
