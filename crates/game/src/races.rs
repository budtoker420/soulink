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
    items::Attributes,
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
#[allow(dead_code)] // Until the fight, the screens and the sounds read it all.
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
    /// How much higher its voice is than a man's, as a multiple of pitch.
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
                gives: "A killing blow leaves you at 1 health, warded, once every 3 minutes. A kill mends 3% of your health.",
                costs: Some("Health potions, and health's own return, are worth half."),
                dungeon: "The dead notice you from half as far.",
                sigil: Sigil::Skeleton,
                rules: SKELETON_RULES,
                noticed_by_dead: 0.5,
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
                gives: "Blows from behind deal 20% more. 25% more coin found.",
                costs: Some("Every keeper in town asks 15% more."),
                dungeon: "Its dead carry more coin for you, and its keepers know your kind.",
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
                eyes: 0.92,
                voice: 0.78,
                names: [
                    "Grosh", "Urzog", "Magra", "Thokk", "Brakka", "Yazga", "Drog", "Shura",
                ],
                ..PLAIN
            },
        }
    }

    #[allow(dead_code)] // Until the screens say it.
    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// The race a save writes as `key`.
    pub fn from_key(key: &str) -> Option<Race> {
        Self::ALL.into_iter().find(|r| r.def().key == key)
    }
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
}
