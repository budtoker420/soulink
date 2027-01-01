//! What a saved character's file holds, and the file's text.
//!
//! A save is plain `key = value` lines, like the settings file, with a key
//! repeated for each thing there are several of:
//!
//! ```text
//! version = 1
//! seed = 1234
//! depth = 3
//! class = barbarian
//! worn = 8 12 0 1 0 0 0 0 0 0 weapon axe 4 7 | Plain Axe
//! pack = 3 15 2 1 0 2 1 0 0 0 armour 3 9 thorns:52 | Barbed Hauberk
//! place = floor
//! enemy = 9f3c21aa04e1b7d2 14.5 9.5 1.2 18 0
//! kind = 9f3c21aa04e1b7d2 skeleton
//! ```
//!
//! A floor is not written out tile by tile. It is made again from the run's
//! seed and its depth, as it was the first time, and the file says only
//! what has changed on it since: who is left and where, which chests are
//! open, what is smashed, what lies about, what has been seen and which
//! secret doors found. A [`fingerprint`] of the floor as it was made goes
//! with them, so a file from a game whose floors came out differently is
//! known for one.
//!
//! Reading is strict where writing is exact: a file that is not a save, or
//! is from a newer game, is an error and is left alone, never guessed at.

use dungeon::Floor;
use engine::glam::Vec2;

use super::{SaveId, Summary, Where};
use crate::altars::Bargain;
use crate::enchants::{Enchant, Enchantment};
use crate::items::{
    Attributes, BACKPACK_SIZE, BELT_SIZE, BackKind, Character, Class, Consumable, Inventory, Item,
    ItemId, ItemKind, OffHandKind, Place, Rarity, Slot, WeaponKind,
};
use crate::modifiers::{Modification, Modifier};
use crate::races::Race;
use crate::rest::{self, Rests};
use crate::shop::Stock;
use crate::traits::Trait;

/// The format this game writes. A file saying a later one is not read.
pub const VERSION: u32 = 1;

/// One enemy still standing on a saved floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemyState {
    /// Which of the floor's enemies it is: the loot seed it was given when
    /// the floor was populated, which no two share.
    pub loot_seed: u64,
    pub pos: Vec2,
    pub yaw: f32,
    pub health: f32,
    /// Whether it had noticed the player.
    pub awake: bool,
    /// Seconds it had been swelling, if it was slain and yet to burst (see
    /// [`crate::combat::Mind::Swelling`]).
    pub swelling: Option<f32>,
}

/// What has changed on a floor of the dungeon since it was made.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FloorState {
    /// The [`fingerprint`] of the floor as it was made.
    pub fingerprint: u64,
    /// The enemies still standing. Any other the floor was made with is
    /// dead.
    pub enemies: Vec<EnemyState>,
    /// For each of those, its loot seed and the word for its kind: a floor
    /// the game now fills with others is another floor. Empty from a file
    /// written before kinds were, whose enemies are taken as they come.
    pub kinds: Vec<(u64, String)>,
    /// For each enemy that has called others up more times than its health
    /// alone would say (a boss made whole again, see
    /// [`crate::combat::Mind::Returning`]), its loot seed and how many
    /// times it has.
    pub calls: Vec<(u64, u32)>,
    /// The loot seed of each enemy that had let the player go and was on
    /// its way back to where it waits, or there and mending (see
    /// [`crate::combat::Mind::Returning`]).
    pub returning: Vec<u64>,
    /// For each of the floor's chests, in order, whether it is open.
    pub chests_open: Vec<bool>,
    /// For each of the floor's props, in order, the blows it can still
    /// take: 0 once smashed.
    pub props: Vec<u8>,
    /// What lies on the floor, and where.
    pub ground: Vec<(Item, Vec2)>,
    /// The size of the map of what has been seen, and the map, row by row.
    pub explored: (u32, u32, Vec<bool>),
    /// The secret doors found.
    pub doors_found: Vec<(u32, u32)>,
    /// The gates and barred doors opened.
    pub doors_opened: Vec<(u32, u32)>,
    /// The plates of the traps the player knows of.
    pub traps_known: Vec<(u32, u32)>,
    /// For each of the floor's wall torches, in order, whether it has been
    /// put out. Empty if none has.
    pub torches_out: Vec<bool>,
    /// For each of the floor's altars, in order, whether it is spent. `None`
    /// from a file written before there were any: that floor has none, so
    /// that nothing stands where something was left.
    pub altars_spent: Option<Vec<bool>>,
    /// Whether Second Grave has kept the player up here
    /// ([`crate::combat::Fighter::grave_spent`]).
    pub grave_spent: bool,
    /// The open portal: where it stands and the way it faces.
    pub portal: Option<(Vec2, f32)>,
    /// Whether that portal is one a waystone called up, and not one a
    /// fallen boss left.
    pub called: bool,
    /// How many secret rooms an elixir has found here.
    pub deeds: u64,
}

/// The floor a character visiting [Town] by waystone left behind, which
/// the town's portal takes them back to: the floor at the save's depth.
#[derive(Debug, Clone, PartialEq)]
pub struct Back {
    /// Where they stood on it as they stepped through, and the way they
    /// faced.
    pub pos: Vec2,
    pub yaw: f32,
    /// The floor as they left it.
    pub floor: FloorState,
}

/// Where a saved character is, and what of the place is theirs alone.
// One to a save, so the room the larger wastes is nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Spot {
    /// In [Town], with its portal leading to the floor at depth `leads_to`
    /// and the merchant's goods as they stand, with what the merchant was
    /// sold. On a visit by waystone (spec 4.1c), `back` is the floor they
    /// came from and go back to.
    Town {
        leads_to: u32,
        stock: Stock,
        /// The jeweller's, the same; `None` from a file written before
        /// there was a jeweller, whose goods are then laid out afresh.
        jewels: Option<Stock>,
        /// The black market's, the same, and which of its goods are
        /// unidentified: a Thief's, and `None` for anyone else.
        contraband: Option<Stock>,
        back: Option<Back>,
    },
    /// On the floor the run has reached.
    Floor(FloorState),
}

/// A saved character: a run in progress, to be carried on.
#[derive(Debug, Clone, PartialEq)]
pub struct Save {
    /// When it was written, in seconds since the Unix epoch.
    pub saved_at: u64,
    /// The run's seed and the floor it has reached (in [Town], the floor
    /// last left).
    pub seed: u64,
    pub depth: u32,
    /// Enemies slain this run.
    pub kills: u32,
    /// Whole seconds played ([`crate::world::World::played`]).
    pub played: u64,
    /// The day whose daily dungeon it is ([`crate::daily`]), if any.
    pub daily: Option<u32>,
    /// The id the run's next new item takes.
    pub next_item_id: u32,
    /// Who they are and what they carry. Their perks are as
    /// [`crate::training::refresh`] leaves them.
    pub character: Character,
    /// What the fight had of them.
    pub health: f32,
    pub mana: f32,
    pub stamina: f32,
    /// Where they stand and the way they look.
    pub pos: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    /// Seconds of sight elixir left.
    pub sight: f32,
    /// Hits left of what is on the weapon: a Venom Vial's coat, Barbed Oil.
    pub coats: [u8; 2],
    pub spot: Spot,
    /// They have fallen where they stand, and death is not the end of them
    /// ([`Character::permadeath`] is off): the game carried on from this
    /// save has them wake in [Town] at once (see [`crate::revive`]).
    pub fallen: bool,
}

impl Save {
    /// What a list says of this save, filed under `id`.
    pub fn summary(&self, id: SaveId) -> Summary {
        Summary {
            id,
            name: self.character.name.clone(),
            race: self.character.race,
            class: self.character.class,
            level: self.character.level,
            at: match &self.spot {
                Spot::Town { back: Some(_), .. } => Where::Visit { depth: self.depth },
                Spot::Town { leads_to, .. } => Where::Town {
                    leads_to: *leads_to,
                },
                Spot::Floor(_) => Where::Floor { depth: self.depth },
            },
            currency: self.character.currency,
            kills: self.kills,
            saved_at: self.saved_at,
            permadeath: self.character.permadeath,
            daily: self.daily,
            unread: None,
        }
    }
}

/// The character's name in the text of a file that cannot be read as a
/// save, if it says that much.
pub fn name_in(text: &str) -> Option<String> {
    let name = Lines::of(text).opt("name")?;
    (!name.is_empty()).then(|| name.to_string())
}

/// A number that names a floor as it was made: its size, its tiles, where
/// it is entered and left, and what was placed on it. Two floors that came
/// out the same have the same one; a floor made by a game that lays floors
/// out differently has, as near as makes no difference, another. (FNV-1a,
/// written out here so it never changes under a save.)
pub fn fingerprint(floor: &Floor) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |n: u64| {
        for byte in n.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    eat(u64::from(floor.width));
    eat(u64::from(floor.height));
    eat(u64::from(floor.depth));
    for pair in [floor.entrance, floor.stairs] {
        eat(u64::from(pair.0));
        eat(u64::from(pair.1));
    }
    for tile in floor.tiles() {
        eat(u64::from(u32::from(tile.to_char())));
    }
    for spawn in &floor.spawns {
        eat(u64::from(spawn.x));
        eat(u64::from(spawn.y));
        eat(u64::from(u32::from(spawn.kind.to_char())));
    }
    // What came in with gates, barred doors and traps. A floor with none
    // of them is named as it always was.
    let mut pair = |(x, y): (u32, u32)| {
        eat(u64::from(x));
        eat(u64::from(y));
    };
    for gate in &floor.gates {
        pair(gate.door);
        pair(gate.lever.at);
        pair((gate.lever.face.0 as u32, gate.lever.face.1 as u32));
    }
    for barred in &floor.barred {
        pair(barred.door);
        pair(barred.from);
    }
    for trap in &floor.traps {
        pair(trap.plate);
        pair(trap.slit);
        pair((trap.against.0 as u32, trap.against.1 as u32));
    }
    hash
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

/// A name as the file spells it: lower case, no spaces.
pub(super) fn word(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "-")
}

/// One item as the rest of a line: its id, rarity, level and six bonuses,
/// what it is, its enchants and its modifiers as `key:power` words, and after a bar its name.
/// An item without enchants is written as it was before there were any.
fn item_text(item: &Item) -> String {
    let kind = match item.kind {
        ItemKind::Weapon {
            kind,
            min_damage,
            max_damage,
        } => format!("weapon {} {min_damage} {max_damage}", kind.def().save_key),
        ItemKind::OffHand { kind, armour } => format!("offhand {} {armour}", word(kind.name())),
        ItemKind::Back { kind, armour } => format!("back {} {armour}", word(kind.name())),
        ItemKind::Armour { slot, armour } => format!("armour {} {armour}", slot.index()),
        ItemKind::Amulet => "amulet".to_string(),
        ItemKind::Ring => "ring".to_string(),
        ItemKind::Trinket => "trinket".to_string(),
        ItemKind::Trophy => "trophy".to_string(),
        ItemKind::Lantern => "lantern".to_string(),
        ItemKind::Consumable(what) => match what.amount() {
            Some(n) => format!("{} {n}", what.def().key),
            None => what.def().key.to_string(),
        },
        ItemKind::Valuable(what) => format!("valuable {}", what.def().key),
    };
    let rarity = item.rarity.def().key;
    let b = item.bonuses.0;
    let enchants: String = item
        .enchants
        .iter()
        .map(|e| format!(" {}:{}", e.kind.key(), e.power))
        .collect();
    let modifiers: String = item
        .modifiers
        .iter()
        .map(|m| format!(" {}:{}", m.kind.def().key, m.power))
        .collect();
    format!(
        "{} {rarity} {} {} {} {} {} {} {} {kind}{enchants}{modifiers} | {}",
        item.id.0,
        item.item_level,
        b[0],
        b[1],
        b[2],
        b[3],
        b[4],
        b[5],
        one_line(&item.name)
    )
}

/// `text` with nothing in it that would break a line of the file in two.
pub(super) fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ").trim().to_string()
}

/// The map of what has been seen as hexadecimal digits, four tiles to a
/// digit, the first tile in a digit's top bit.
fn bits_text(bits: &[bool]) -> String {
    bits.chunks(4)
        .map(|chunk| {
            let nibble = chunk
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, &on)| n | (u32::from(on) << (3 - i)));
            char::from_digit(nibble, 16).unwrap_or('0')
        })
        .collect()
}

/// Writes the lines that tell of a floor of the dungeon, each through
/// `line` as a key and its value.
/// A row of yes and no: "0110".
fn marks(all: &[bool]) -> String {
    all.iter().map(|&yes| if yes { '1' } else { '0' }).collect()
}

fn floor_lines(f: &FloorState, line: &mut impl FnMut(&str, String)) {
    line("floor", format!("{:016x}", f.fingerprint));
    for e in &f.enemies {
        let mut text = format!(
            "{:016x} {} {} {} {} {}",
            e.loot_seed,
            e.pos.x,
            e.pos.y,
            e.yaw,
            e.health,
            u8::from(e.awake)
        );
        // Written only of one about to burst, so that every other line
        // reads as it always did.
        if let Some(t) = e.swelling {
            text.push_str(&format!(" {t}"));
        }
        line("enemy", text);
    }
    // On lines of their own, which a game from before them passes over.
    for (loot_seed, kind) in &f.kinds {
        line("kind", format!("{loot_seed:016x} {kind}"));
    }
    // Written only of one made whole after calling, so that every other
    // floor reads as it always did and the version stands.
    for (loot_seed, times) in &f.calls {
        line("calls", format!("{loot_seed:016x} {times}"));
    }
    // And only of a boss on its way home, likewise.
    for loot_seed in &f.returning {
        line("returning", format!("{loot_seed:016x}"));
    }
    line("chests", marks(&f.chests_open));
    let props: Vec<String> = f.props.iter().map(u8::to_string).collect();
    line("props", props.join(" "));
    for (item, pos) in &f.ground {
        line("ground", format!("{} {} {}", pos.x, pos.y, item_text(item)));
    }
    let (w, h, bits) = &f.explored;
    line("explored", format!("{w} {h} {}", bits_text(bits)));
    for (x, y) in &f.doors_found {
        line("door", format!("{x} {y}"));
    }
    // Since gates and barred doors came in: a floor with none opened says
    // nothing of them, as no floor did before.
    for (x, y) in &f.doors_opened {
        line("opened", format!("{x} {y}"));
    }
    // Since traps came in, and only of those the player knows of, likewise.
    // What a plate is doing is not told: every trap comes back armed.
    for (x, y) in &f.traps_known {
        line("trap", format!("{x} {y}"));
    }
    // Since torches could be put out, and only once one has been.
    if f.torches_out.contains(&true) {
        line("snuffed", marks(&f.torches_out));
    }
    // Since altars came in, and of a floor without one too.
    if let Some(spent) = &f.altars_spent {
        line("altars", marks(spent));
    }
    // Written only once it has, as a boss's calls are.
    if f.grave_spent {
        line("grave", "spent".to_string());
    }
    if let Some((pos, yaw)) = f.portal {
        // A last word since waystones came in, on the portals they call
        // up; a boss's is written as it always was.
        let called = if f.called { " called" } else { "" };
        line("portal", format!("{} {} {yaw}{called}", pos.x, pos.y));
    }
    line("deeds", f.deeds.to_string());
}

impl Save {
    /// The save as the text of its file.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        let mut line = |key: &str, value: String| {
            out.push_str(key);
            out.push_str(" = ");
            out.push_str(&value);
            out.push('\n');
        };
        let ch = &self.character;
        line("version", VERSION.to_string());
        line("saved_at", self.saved_at.to_string());
        line("seed", self.seed.to_string());
        line("depth", self.depth.to_string());
        line("kills", self.kills.to_string());
        // Written since play was timed, and only once there is some of it.
        // Any other file reads as it always did and the version stands.
        if self.played > 0 {
            line("played", self.played.to_string());
        }
        // Written since there were daily dungeons, and only of a run in one.
        if let Some(day) = self.daily {
            line("daily", day.to_string());
        }
        line("next_item_id", self.next_item_id.to_string());
        line("name", one_line(&ch.name));
        // Written since there were races, and only of one who is not Human.
        // Any other file reads as it always did and the version stands.
        if ch.race != Race::Human {
            line("race", ch.race.def().key.to_string());
        }
        line("class", ch.class.def().key.to_string());
        if let Some(t) = ch.run_trait {
            line("trait", t.def().key.to_string());
            // What it has counted up. Rage that is burning and the wait
            // since the last kill are over in a moment, and not kept.
            let state = &ch.trait_state;
            let mut counted = format!("{} {} {}", state.rage, state.stacks, state.surges);
            // Floors completed, only where there are any: a file from
            // before they were counted has three words.
            if state.floors > 0 {
                counted.push_str(&format!(" {}", state.floors));
            }
            line("trait_state", counted);
        }
        if let Some(kind) = ch.specialty {
            line("specialty", kind.def().save_key.to_string());
        }
        // Written since there was a choice of it, and only of one whom death
        // is not the end of; and, of those, only where they have fallen and
        // are yet to wake. Any other file reads as it always did and the
        // version stands.
        if !ch.permadeath {
            line("permadeath", "0".to_string());
        }
        if self.fallen {
            line("fallen", "1".to_string());
        }
        line("level", ch.level.to_string());
        line("xp", ch.xp.to_string());
        line("points", ch.points.to_string());
        let b = ch.base.0;
        line(
            "base",
            format!("{} {} {} {} {} {}", b[0], b[1], b[2], b[3], b[4], b[5]),
        );
        line("currency", ch.currency.to_string());
        // Each perk learned by its key. Files from before keys wrote the
        // perk's place in the list instead, and still read
        // ([`perk_by_old_index`]).
        let trained: Vec<&str> = (0..ch.perks.len())
            .filter(|&i| ch.perks[i].state == crate::items::PerkState::Trained)
            .filter_map(|i| crate::training::catalogue(ch.class).get(i))
            .map(|def| def.key)
            .collect();
        line("trained", trained.join(" "));
        line("health", self.health.to_string());
        line("mana", self.mana.to_string());
        line("stamina", self.stamina.to_string());
        line("pos", format!("{} {}", self.pos.x, self.pos.y));
        line("yaw", self.yaw.to_string());
        line("pitch", self.pitch.to_string());
        line("sight", self.sight.to_string());
        // Written since Barbed Oil came in, and only with something on the
        // weapon. Any other file reads as it always did and the version
        // stands.
        if self.coats != [0; 2] {
            line("coats", format!("{} {}", self.coats[0], self.coats[1]));
        }
        // Written since resting came in, and only once a rest has been
        // taken: the floor of the last short one, the layer of the last
        // long one, and the seconds each buff has left. Any other file reads
        // as it always did and the version stands.
        let rests = &ch.rests;
        if *rests != Rests::default() {
            line(
                "rests",
                format!(
                    "{} {} {} {}",
                    rests.short_on(),
                    rests.long_in(),
                    rests.left(rest::Kind::Short),
                    rests.left(rest::Kind::Long)
                ),
            );
        }
        // Written since there were altars, and only of what still lasts.
        for bargain in &ch.bargains {
            line("bargain", bargain.def().key.to_string());
        }
        for (place, item) in ch.inventory.items() {
            let (key, cell) = match place {
                Place::Equipped(slot) => ("worn", slot.index()),
                Place::Backpack(cell) => ("pack", cell),
                Place::Belt(cell) => ("belt", cell),
            };
            line(key, format!("{cell} {}", item_text(item)));
        }
        match &self.spot {
            Spot::Town {
                leads_to,
                stock,
                jewels,
                contraband,
                back,
            } => {
                line("place", "town".to_string());
                line("leads_to", leads_to.to_string());
                for item in &stock.items {
                    line("stock", item_text(item));
                }
                // Written since keepers came to keep what they are sold
                // apart, here and for the others below: each piece, the
                // latest first.
                for item in &stock.sold {
                    line("sold", item_text(item));
                }
                // Written since the jeweller came to town: how many pieces
                // the jeweller has, so none left is told from a file that
                // never knew of one, and then each piece.
                if let Some(jewels) = jewels {
                    line("jeweller", jewels.items.len().to_string());
                    for item in &jewels.items {
                        line("jewel", item_text(item));
                    }
                    for item in &jewels.sold {
                        line("jewel_sold", item_text(item));
                    }
                }
                // Written since the black market opened, for a Thief: how
                // many pieces it has, each piece, and the ids of those
                // nobody has identified.
                if let Some(contraband) = contraband {
                    line("black_market", contraband.items.len().to_string());
                    for item in &contraband.items {
                        line("contraband", item_text(item));
                    }
                    for id in &contraband.unknown {
                        line("unidentified", id.0.to_string());
                    }
                    for item in &contraband.sold {
                        line("contraband_sold", item_text(item));
                    }
                }
                // Written since waystones came in: the floor a visit goes
                // back to, in the lines a floor always had.
                if let Some(back) = back {
                    line(
                        "back",
                        format!("{} {} {}", back.pos.x, back.pos.y, back.yaw),
                    );
                    floor_lines(&back.floor, &mut line);
                }
            }
            Spot::Floor(f) => {
                line("place", "floor".to_string());
                floor_lines(f, &mut line);
            }
        }
        format!("# A Soulink character. Written by the game; not meant to be edited.\n{out}")
    }
}

// ---------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------

/// The words of one value, taken one at a time.
struct Words<'a> {
    key: &'a str,
    words: std::str::SplitWhitespace<'a>,
}

impl<'a> Words<'a> {
    fn of(key: &'a str, value: &'a str) -> Self {
        Self {
            key,
            words: value.split_whitespace(),
        }
    }

    /// The next word as it stands.
    fn word(&mut self) -> Result<&'a str, String> {
        self.words
            .next()
            .ok_or_else(|| format!("{}: something is missing", self.key))
    }

    /// The next word as a number.
    fn num<T: std::str::FromStr>(&mut self) -> Result<T, String> {
        let word = self.word()?;
        word.parse()
            .map_err(|_| format!("{}: {word:?} is not a number it can be", self.key))
    }

    /// The next word as a number that is not infinite or not-a-number.
    fn float(&mut self) -> Result<f32, String> {
        let x: f32 = self.num()?;
        if x.is_finite() {
            Ok(x)
        } else {
            Err(format!("{}: a number is not finite", self.key))
        }
    }

    /// The next two words as a point.
    fn point(&mut self) -> Result<Vec2, String> {
        Ok(Vec2::new(self.float()?, self.float()?))
    }

    /// The next word as sixteen hexadecimal digits.
    fn hex(&mut self) -> Result<u64, String> {
        let word = self.word()?;
        u64::from_str_radix(word, 16).map_err(|_| format!("{}: {word:?} is not hex", self.key))
    }

    /// The next word, if there is one.
    fn next(&mut self) -> Option<&'a str> {
        self.words.next()
    }

    /// Nothing may be left over.
    fn end(mut self) -> Result<(), String> {
        match self.words.next() {
            None => Ok(()),
            Some(extra) => Err(format!("{}: {extra:?} is one thing too many", self.key)),
        }
    }
}

/// One item from the rest of a line (see [`item_text`]).
fn parse_item(key: &str, text: &str) -> Result<Item, String> {
    let (head, name) = text
        .split_once('|')
        .ok_or_else(|| format!("{key}: an item has no name"))?;
    let mut w = Words::of(key, head);
    let id = ItemId(w.num()?);
    let rarity: usize = w.num()?;
    let rarity = u32::try_from(rarity)
        .ok()
        .and_then(Rarity::from_key)
        .ok_or_else(|| format!("{key}: no such rarity as {rarity}"))?;
    let item_level = w.num()?;
    let mut bonuses = [0i32; 6];
    for b in &mut bonuses {
        *b = w.num()?;
    }
    let kind = match w.word()? {
        "weapon" => {
            let name = w.word()?;
            let kind = WeaponKind::from_save_key(name)
                .ok_or_else(|| format!("{key}: no such weapon as {name:?}"))?;
            ItemKind::Weapon {
                kind,
                min_damage: w.num()?,
                max_damage: w.num()?,
            }
        }
        "offhand" => {
            let name = w.word()?;
            // A quiver was an off-hand piece before there was a back to
            // wear it on, and a file from then still says so.
            if name == word(BackKind::Quiver.name()) {
                ItemKind::Back {
                    kind: BackKind::Quiver,
                    armour: w.num()?,
                }
            } else {
                let kind = *OffHandKind::ALL
                    .iter()
                    .find(|k| word(k.name()) == name)
                    .ok_or_else(|| format!("{key}: no such off-hand piece as {name:?}"))?;
                ItemKind::OffHand {
                    kind,
                    armour: w.num()?,
                }
            }
        }
        // Read since the back became a place to wear things; files from
        // before hold no such line, so they read as they always did and
        // the version stands.
        "back" => {
            let name = w.word()?;
            let kind = *BackKind::ALL
                .iter()
                .find(|k| word(k.name()) == name)
                .ok_or_else(|| format!("{key}: nothing called {name:?} is worn on the back"))?;
            ItemKind::Back {
                kind,
                armour: w.num()?,
            }
        }
        "armour" => {
            let slot: usize = w.num()?;
            let slot = *Slot::ALL
                .get(slot)
                .filter(|s| s.is_armour())
                .ok_or_else(|| format!("{key}: slot {slot} takes no armour"))?;
            ItemKind::Armour {
                slot,
                armour: w.num()?,
            }
        }
        "amulet" => ItemKind::Amulet,
        "ring" => ItemKind::Ring,
        "trinket" => ItemKind::Trinket,
        // Read since trophies came in; files from before hold none, so they
        // read as they always did and the version stands.
        "trophy" => ItemKind::Trophy,
        // Read since lanterns came in, as a torch is among the off-hand
        // pieces; files from before hold neither, so they read as they
        // always did and the version stands.
        "lantern" => ItemKind::Lantern,
        // Read since valuables came in; files from before hold none, so
        // they read as they always did and the version stands.
        "valuable" => {
            let name = w.word()?;
            let what = crate::valuables::Valuable::from_key(name)
                .ok_or_else(|| format!("{key}: no such valuable as {name:?}"))?;
            ItemKind::Valuable(what)
        }
        // A consumable by its key, and its amount after if it holds one.
        other => match Consumable::from_key(other) {
            Some(what) if what.amount().is_some() => {
                ItemKind::Consumable(what.with_amount(w.num()?))
            }
            Some(what) => ItemKind::Consumable(what),
            None => return Err(format!("{key}: no such kind of item as {other:?}")),
        },
    };
    // Read since enchants came in, and modifiers after them; a line from
    // before has nothing after what the item is, so it reads as it always
    // did and the version stands.
    let mut enchants: Vec<Enchantment> = Vec::new();
    let mut modifiers: Vec<Modification> = Vec::new();
    // Runed was an enchant once, and gave what magic on hit gives.
    let mut runed = 0;
    while let Some(word) = w.next() {
        let (name, power) = parse_power(key, word)?;
        if name == "runed" && matches!(kind, ItemKind::Weapon { .. }) {
            runed = power.max(1);
            continue;
        }
        if let Some(e) = Enchant::from_key(name).filter(|e| e.fits(&kind)) {
            if enchants.iter().all(|had| had.kind != e) {
                let power = power.clamp(1, e.cap());
                enchants.push(Enchantment { kind: e, power });
            }
        } else if let Some(m) = Modifier::from_key(name).filter(|m| m.may_stay_on(&kind))
            && modifiers.iter().all(|had| had.kind != m)
        {
            let power = power.clamp(1, m.def().cap);
            modifiers.push(Modification { kind: m, power });
        }
    }
    if runed > 0 {
        let kind = Modifier::MagicOnHit;
        match modifiers.iter_mut().find(|m| m.kind == kind) {
            Some(had) => had.power = had.power.saturating_add(runed),
            None => modifiers.push(Modification { kind, power: runed }),
        }
    }
    Ok(Item {
        id,
        name: name.trim().to_string(),
        rarity,
        kind,
        bonuses: Attributes(bonuses),
        item_level,
        enchants,
        modifiers,
    })
}

/// The key and the power of an enchant or a modifier, from its `key:power`
/// word. A word not in that shape is an error, as anything else malformed
/// is. A well-made one this game cannot put on the item (a key it does not
/// know, from a game whose enchants have changed, or a kind that cannot sit
/// there) is passed over by [`parse_item`], so the item is not lost for it;
/// so is the same kind twice, keeping the first. A power is held between 1
/// and the kind's cap, as the game would make it.
fn parse_power<'a>(key: &str, word: &'a str) -> Result<(&'a str, u32), String> {
    let (name, power) = word
        .split_once(':')
        .ok_or_else(|| format!("{key}: {word:?} is one thing too many"))?;
    let power: u32 = power
        .parse()
        .map_err(|_| format!("{key}: {word:?} has no power it can be"))?;
    Ok((name, power))
}

/// A cell number and then an item (a `worn`, `pack` or `belt` line).
fn parse_cell(key: &str, text: &str) -> Result<(usize, Item), String> {
    let text = text.trim_start();
    let (cell, rest) = text
        .split_once(' ')
        .ok_or_else(|| format!("{key}: something is missing"))?;
    let cell = cell
        .parse()
        .map_err(|_| format!("{key}: {cell:?} is not a cell"))?;
    Ok((cell, parse_item(key, rest)?))
}

/// The map of what has been seen back from its digits: `count` tiles.
fn parse_bits(key: &str, digits: &str, count: usize) -> Result<Vec<bool>, String> {
    if digits.len() != count.div_ceil(4) {
        return Err(format!("{key}: the map is the wrong size"));
    }
    let mut bits = Vec::with_capacity(count + 3);
    for c in digits.chars() {
        let nibble = c
            .to_digit(16)
            .ok_or_else(|| format!("{key}: {c:?} is not hex"))?;
        for i in 0..4 {
            bits.push(nibble & (1 << (3 - i)) != 0);
        }
    }
    bits.truncate(count);
    Ok(bits)
}

/// The key of the perk a file from before perk keys meant by `index` in a
/// `trained` line: its place in `class`'s list as the list stood then.
/// Pinned here, not read from the list, so a list that grows or is put in
/// another order still reads those files as they were written.
fn perk_by_old_index(class: Class, index: usize) -> Option<&'static str> {
    class.def().old_perks.get(index).copied()
}

/// The lines of a file, by key.
pub(super) struct Lines<'a> {
    lines: Vec<(&'a str, &'a str)>,
}

impl<'a> Lines<'a> {
    pub(super) fn of(text: &'a str) -> Self {
        let lines = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim(), value.trim()))
            .collect();
        Self { lines }
    }

    /// Every value given for `key`, in order.
    fn all(&self, key: &'a str) -> impl Iterator<Item = &'a str> + '_ {
        self.lines
            .iter()
            .filter(move |(k, _)| *k == key)
            .map(|(_, v)| *v)
    }

    /// The value given for `key`, if any (the last, if several).
    pub(super) fn opt(&self, key: &'a str) -> Option<&'a str> {
        self.all(key).last()
    }

    /// The value given for `key`, which must be there.
    pub(super) fn one(&self, key: &'a str) -> Result<&'a str, String> {
        self.opt(key).ok_or_else(|| format!("{key} is missing"))
    }

    /// Whether `key` is there, for a line written only when there is
    /// something to say, which then always says `value`.
    fn said(&self, key: &'a str, value: &str) -> Result<bool, String> {
        match self.opt(key) {
            None => Ok(false),
            Some(v) if v == value => Ok(true),
            Some(v) => Err(format!("{key}: {v:?} is not {value}, all it can be")),
        }
    }

    /// The single number given for `key`.
    pub(super) fn num<T: std::str::FromStr>(&self, key: &'a str) -> Result<T, String> {
        let mut w = Words::of(key, self.one(key)?);
        let n = w.num()?;
        w.end()?;
        Ok(n)
    }

    /// The single finite number given for `key`.
    fn float(&self, key: &'a str) -> Result<f32, String> {
        let mut w = Words::of(key, self.one(key)?);
        let x = w.float()?;
        w.end()?;
        Ok(x)
    }

    /// The class it is of.
    pub(super) fn class(&self) -> Result<Class, String> {
        let key = self.one("class")?;
        Class::from_key(key).ok_or_else(|| format!("class: no such class as {key:?}"))
    }

    /// The race it is of. A save says nothing of a Human's.
    pub(super) fn race(&self) -> Result<Race, String> {
        let Some(key) = self.opt("race") else {
            return Ok(Race::Human);
        };
        Race::from_key(key).ok_or_else(|| format!("race: no such race as {key:?}"))
    }

    /// The day whose daily dungeon it is of, if it is of one.
    pub(super) fn daily(&self) -> Result<Option<u32>, String> {
        self.opt("daily").map(|_| self.num("daily")).transpose()
    }

    /// The trait it names, if any, which must be one of `class`'s.
    pub(super) fn run_trait(&self, class: Class) -> Result<Option<Trait>, String> {
        let Some(name) = self.opt("trait") else {
            return Ok(None);
        };
        Trait::from_key(name)
            .or_else(|| Trait::from_name(name))
            .filter(|t| t.class() == class)
            .ok_or_else(|| format!("trait: {} has no trait called {name:?}", class.name()))
            .map(Some)
    }
}

impl Save {
    /// Reads a save from the text of its file. Anything missing or wrong
    /// is an error saying what; nothing is guessed.
    pub fn parse(text: &str) -> Result<Save, String> {
        let lines = Lines::of(text);
        let version: u32 = lines.num("version")?;
        if version == 0 || version > VERSION {
            return Err(format!(
                "it is from another version of the game (format {version}; this game reads {VERSION})"
            ));
        }
        let class = lines.class()?;
        let mut ch = Character::new(lines.one("name")?, class);
        ch.race = lines.race()?;
        if let Some(t) = lines.run_trait(class)? {
            ch.run_trait = Some(t);
            if let Some(counted) = lines.opt("trait_state") {
                let mut w = Words::of("trait_state", counted);
                let state = &mut ch.trait_state;
                state.rage = w.float()?.clamp(0.0, crate::traits::RAGE_MAX);
                state.stacks = w.num::<u32>()?.min(crate::traits::STACK_MAX);
                state.surges = w.num::<u32>()?.min(crate::traits::SURGE_CAP);
                if let Some(floors) = w.next() {
                    state.floors = floors
                        .parse::<u32>()
                        .map_err(|_| format!("trait_state: {floors:?} is not a number it can be"))?
                        .min(crate::traits::IRON_CAP);
                }
                w.end()?;
            }
        }
        // A file from before there was a choice has no such line: the first
        // of what the class and its trait allow, then.
        let asked = lines
            .opt("specialty")
            .map(|key| {
                WeaponKind::from_save_key(key)
                    .ok_or_else(|| format!("specialty: no such weapon as {key:?}"))
            })
            .transpose()?;
        ch.specialty = crate::mastery::settle(class, ch.run_trait, asked);
        // A file from before there was a choice has no such line, nor has
        // one of a character whose death is the end of them.
        ch.permadeath = !lines.said("permadeath", "0")?;
        ch.level = lines.num::<u32>("level")?.clamp(1, crate::items::MAX_LEVEL);
        ch.xp = lines.num("xp")?;
        ch.points = lines.num("points")?;
        let mut base = Words::of("base", lines.one("base")?);
        for value in &mut ch.base.0 {
            *value = base.num()?;
        }
        base.end()?;
        ch.currency = lines.num("currency")?;

        // What is learned: the list is made from the class and the level,
        // then the trained ones marked. Each is named by its key; a file
        // from before keys named it by its place in the list as it stood
        // then, which is read as it always was.
        crate::training::refresh(&mut ch);
        for name in lines.one("trained")?.split_whitespace() {
            let key = match name.parse::<usize>() {
                Ok(i) => perk_by_old_index(class, i)
                    .ok_or_else(|| format!("trained: the class has no perk {i}"))?,
                Err(_) => name,
            };
            let (i, _) = crate::training::by_key(class, key)
                .ok_or_else(|| format!("trained: the class has no perk {key:?}"))?;
            // Of a pair only one is ever had: the first that is named.
            let rival = crate::training::rival(class, i);
            if !rival.is_some_and(|r| ch.perks[r].state == crate::items::PerkState::Trained) {
                ch.perks[i].state = crate::items::PerkState::Trained;
            }
        }
        crate::training::refresh(&mut ch);

        let mut inventory = Inventory::new();
        let cells: [(&str, usize, fn(usize) -> Option<Place>); 3] = [
            ("worn", Slot::ALL.len(), |i| {
                Slot::ALL.get(i).map(|&s| Place::Equipped(s))
            }),
            ("pack", BACKPACK_SIZE, |i| Some(Place::Backpack(i))),
            ("belt", BELT_SIZE, |i| Some(Place::Belt(i))),
        ];
        for (key, size, place) in cells {
            for value in lines.all(key) {
                let (cell, item) = parse_cell(key, value)?;
                let mut place = place(cell)
                    .filter(|_| cell < size)
                    .ok_or_else(|| format!("{key}: there is no cell {cell}"))?;
                // A quiver held in the off hand, in a file from before it
                // went on the back: it goes there now. Such a file has
                // nothing else on the back to be in its way.
                if place == Place::Equipped(Slot::OffHand)
                    && matches!(item.kind, ItemKind::Back { .. })
                {
                    place = Place::Equipped(Slot::Back);
                }
                if !inventory.restore(place, item) {
                    return Err(format!("{key}: cell {cell} cannot hold what is in it"));
                }
            }
        }
        ch.inventory = inventory;

        let health = lines.float("health")?;
        let mana = lines.float("mana")?;
        ch.health = health.ceil().max(0.0) as u32;
        ch.mana = mana.max(0.0) as u32;

        // Read since resting came in; a file from before has no such line, or
        // one of a character who has never rested: no rest taken, then, and
        // no buff.
        let depth = lines.num::<u32>("depth")?.max(1);
        if let Some(value) = lines.opt("rests") {
            let mut w = Words::of("rests", value);
            // One taken deeper than the run has reached was never taken.
            let short_on = Some(w.num::<u32>()?).filter(|&on| on <= depth);
            let long_in = Some(w.num::<u32>()?).filter(|&layer| layer <= rest::layer_of(depth));
            let left = [w.float()?, w.float()?];
            w.end()?;
            ch.rests = Rests::restored(short_on.unwrap_or(0), long_in.unwrap_or(0), left);
        }

        // Read since there were altars; a file from before has no such line.
        ch.bargains = lines
            .all("bargain")
            .map(|key| {
                Bargain::from_key(key).ok_or_else(|| format!("bargain: no such one as {key:?}"))
            })
            .collect::<Result<_, _>>()?;

        let mut pos = Words::of("pos", lines.one("pos")?);
        let at = pos.point()?;
        pos.end()?;

        let items = |key| {
            lines
                .all(key)
                .map(|value| parse_item(key, value))
                .collect::<Result<Vec<_>, _>>()
        };
        let spot = match lines.one("place")? {
            "town" => Spot::Town {
                leads_to: lines.num::<u32>("leads_to")?.max(1),
                // What was sold is read since keepers came to keep it
                // apart, here and for the others below; a file from before
                // has no such lines, so it reads as it always did, with
                // nothing sold, and the version stands.
                stock: Stock {
                    items: items("stock")?,
                    sold: items("sold")?,
                    ..Stock::default()
                },
                // Read since the jeweller came to town; a file from before
                // has no such line, so it reads as it always did and the
                // version stands.
                jewels: match lines.opt("jeweller") {
                    None => None,
                    Some(_) => Some(Stock {
                        items: items("jewel")?,
                        sold: items("jewel_sold")?,
                        ..Stock::default()
                    }),
                },
                // Read since the black market opened; no such line in a file
                // from before, or in one that is not a Thief's.
                contraband: match lines.opt("black_market") {
                    None => None,
                    Some(_) => Some(Stock {
                        items: items("contraband")?,
                        unknown: lines
                            .all("unidentified")
                            .map(|value| {
                                let mut w = Words::of("unidentified", value);
                                let id = w.num::<u32>()?;
                                w.end()?;
                                Ok(ItemId(id))
                            })
                            .collect::<Result<_, String>>()?,
                        sold: items("contraband_sold")?,
                    }),
                },
                // Read since waystones came in; a file from before has no
                // such line, so it reads as it always did and the version
                // stands.
                back: match lines.opt("back") {
                    None => None,
                    Some(value) => {
                        let mut w = Words::of("back", value);
                        let (pos, yaw) = (w.point()?, w.float()?);
                        w.end()?;
                        Some(Back {
                            pos,
                            yaw,
                            floor: parse_floor(&lines)?,
                        })
                    }
                },
            },
            "floor" => Spot::Floor(parse_floor(&lines)?),
            other => return Err(format!("place: no such place as {other:?}")),
        };

        Ok(Save {
            saved_at: lines.num("saved_at")?,
            seed: lines.num("seed")?,
            depth,
            kills: lines.num("kills")?,
            // A file from before play was timed has no such line.
            played: match lines.opt("played") {
                None => 0,
                Some(_) => lines.num("played")?,
            },
            daily: lines.daily()?,
            next_item_id: lines.num::<u32>("next_item_id")?.max(1),
            character: ch,
            health,
            mana,
            stamina: lines.float("stamina")?,
            pos: at,
            yaw: lines.float("yaw")?,
            pitch: lines.float("pitch")?,
            sight: lines.float("sight")?.max(0.0),
            coats: match lines.opt("coats") {
                None => [0; 2],
                Some(value) => {
                    let mut w = Words::of("coats", value);
                    let coats = [w.num()?, w.num()?];
                    w.end()?;
                    coats
                }
            },
            spot,
            fallen: lines.said("fallen", "1")?,
        })
    }
}

/// The lines that tell of a floor of the dungeon.
fn parse_floor(lines: &Lines<'_>) -> Result<FloorState, String> {
    let mut print = Words::of("floor", lines.one("floor")?);
    let fingerprint = print.hex()?;
    print.end()?;

    let mut enemies = Vec::new();
    for value in lines.all("enemy") {
        let mut w = Words::of("enemy", value);
        enemies.push(EnemyState {
            loot_seed: w.hex()?,
            pos: w.point()?,
            yaw: w.float()?,
            health: w.float()?,
            awake: w.num::<u8>()? != 0,
            swelling: match w.next() {
                None => None,
                Some(t) => Some(
                    t.parse()
                        .ok()
                        .filter(|t: &f32| t.is_finite())
                        .ok_or_else(|| format!("enemy: {t:?} is not a number it can be"))?,
                ),
            },
        });
        w.end()?;
    }

    let mut kinds = Vec::new();
    for value in lines.all("kind") {
        let mut w = Words::of("kind", value);
        kinds.push((w.hex()?, w.word()?.to_string()));
        w.end()?;
    }

    let mut calls = Vec::new();
    for value in lines.all("calls") {
        let mut w = Words::of("calls", value);
        calls.push((w.hex()?, w.num::<u32>()?));
        w.end()?;
    }

    let mut returning = Vec::new();
    for value in lines.all("returning") {
        let mut w = Words::of("returning", value);
        returning.push(w.hex()?);
        w.end()?;
    }

    let marks = |key: &str, text: &str, not: &str| {
        let mark = |c| match c {
            '0' => Ok(false),
            '1' => Ok(true),
            other => Err(format!("{key}: {other:?} is neither {not}")),
        };
        text.chars().map(mark).collect::<Result<Vec<bool>, _>>()
    };
    let chests_open = marks("chests", lines.one("chests")?, "open nor shut")?;
    let torches_out = lines
        .opt("snuffed")
        .map(|text| marks("snuffed", text, "out nor burning"))
        .transpose()?
        .unwrap_or_default();
    let altars_spent = lines
        .opt("altars")
        .map(|text| marks("altars", text, "spent nor whole"))
        .transpose()?;
    let grave_spent = match lines.opt("grave") {
        None => false,
        Some("spent") => true,
        Some(other) => return Err(format!("grave: {other:?} is not spent")),
    };

    let props = lines
        .one("props")?
        .split_whitespace()
        .map(|w| {
            w.parse()
                .map_err(|_| format!("props: {w:?} is not a count of blows"))
        })
        .collect::<Result<_, _>>()?;

    let mut ground = Vec::new();
    for value in lines.all("ground") {
        // Two numbers, then the item with its own words and name.
        let mut parts = value.splitn(3, ' ');
        let mut point = |what: &str| -> Result<f32, String> {
            let word = parts
                .next()
                .ok_or_else(|| format!("ground: {what} is missing"))?;
            word.parse::<f32>()
                .ok()
                .filter(|x| x.is_finite())
                .ok_or_else(|| format!("ground: {word:?} is not a place"))
        };
        let pos = Vec2::new(point("x")?, point("y")?);
        let item = parts
            .next()
            .ok_or_else(|| "ground: the item is missing".to_string())?;
        ground.push((parse_item("ground", item)?, pos));
    }

    let mut map = Words::of("explored", lines.one("explored")?);
    let (w, h): (u32, u32) = (map.num()?, map.num()?);
    let count = (w as usize)
        .checked_mul(h as usize)
        .filter(|&n| n <= 1 << 20)
        .ok_or_else(|| "explored: the map is too big".to_string())?;
    // An empty map has no digits at all.
    let digits = if count == 0 { "" } else { map.word()? };
    let bits = parse_bits("explored", digits, count)?;
    map.end()?;

    let mut doors_found = Vec::new();
    for value in lines.all("door") {
        let mut w = Words::of("door", value);
        doors_found.push((w.num()?, w.num()?));
        w.end()?;
    }
    let mut doors_opened = Vec::new();
    for value in lines.all("opened") {
        let mut w = Words::of("opened", value);
        doors_opened.push((w.num()?, w.num()?));
        w.end()?;
    }
    let mut traps_known = Vec::new();
    for value in lines.all("trap") {
        let mut w = Words::of("trap", value);
        traps_known.push((w.num()?, w.num()?));
        w.end()?;
    }

    // A portal a waystone called up says so in a last word; a boss's has
    // none, as it never did.
    let (portal, called) = match lines.opt("portal") {
        None => (None, false),
        Some(value) => {
            let mut w = Words::of("portal", value);
            let portal = (w.point()?, w.float()?);
            let called = match w.next() {
                None => false,
                Some("called") => true,
                Some(other) => return Err(format!("portal: {other:?} is one thing too many")),
            };
            w.end()?;
            (Some(portal), called)
        }
    };

    Ok(FloorState {
        fingerprint,
        enemies,
        kinds,
        calls,
        returning,
        chests_open,
        props,
        ground,
        explored: (w, h, bits),
        doors_found,
        doors_opened,
        traps_known,
        torches_out,
        altars_spent,
        grave_spent,
        portal,
        called,
        deeds: lines.num("deeds")?,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        items::{ItemIds, PerkState, sample_character},
        loot,
    };

    /// A save with something in every part of it, on a floor.
    pub(crate) fn sample(class: Class) -> Save {
        let mut ch = sample_character(class, 7);
        crate::training::refresh(&mut ch);
        ch.level = 6;
        crate::training::refresh(&mut ch);
        ch.perks[1].state = crate::items::PerkState::Trained;
        ch.currency = 1234;
        ch.xp = 77;
        ch.points = 2;
        ch.rests = Rests::restored(8, 2, [123.5, 456.25]);
        let mut ids = ItemIds::starting_at(500);
        let lying = loot::starting_character(class, 3, &mut ids);
        let ground: Vec<(Item, Vec2)> = lying
            .inventory
            .items()
            .enumerate()
            .map(|(i, (_, item))| (item.clone(), Vec2::new(3.25 + i as f32, 8.75)))
            .collect();
        let bits: Vec<bool> = (0..35).map(|i| i % 3 == 0).collect();
        Save {
            saved_at: 1_800_000_123,
            seed: 0xDEAD_BEEF_0000_0042,
            depth: 8,
            kills: 41,
            played: 5000,
            daily: None,
            next_item_id: 600,
            health: ch.max_health() as f32 - 12.5,
            mana: 3.25,
            stamina: 40.5,
            character: ch,
            pos: Vec2::new(10.5, 4.125),
            yaw: 1.5707964,
            pitch: -0.25,
            sight: 12.5,
            coats: [3, 7],
            fallen: false,
            spot: Spot::Floor(FloorState {
                fingerprint: 0x0123_4567_89ab_cdef,
                enemies: vec![
                    EnemyState {
                        loot_seed: u64::MAX,
                        pos: Vec2::new(4.5, 5.5),
                        yaw: 0.1,
                        health: 17.0,
                        awake: true,
                        swelling: None,
                    },
                    EnemyState {
                        loot_seed: 3,
                        pos: Vec2::new(20.0, 9.333),
                        yaw: 6.0,
                        health: 0.5,
                        awake: false,
                        swelling: None,
                    },
                    EnemyState {
                        loot_seed: 4,
                        pos: Vec2::new(21.5, 9.0),
                        yaw: 2.5,
                        health: 0.0,
                        awake: true,
                        swelling: Some(0.35),
                    },
                ],
                kinds: vec![(u64::MAX, "tomb-guardian".to_string())],
                calls: vec![(u64::MAX, 2)],
                returning: vec![u64::MAX],
                chests_open: vec![true, false, true],
                props: vec![2, 0, 1, 3],
                ground,
                explored: (7, 5, bits),
                doors_found: vec![(3, 4), (11, 2)],
                doors_opened: vec![(7, 1), (2, 12)],
                traps_known: vec![(5, 9), (14, 3)],
                torches_out: vec![false, true],
                altars_spent: Some(vec![true]),
                grave_spent: true,
                portal: Some((Vec2::new(9.5, 9.5), 3.0)),
                called: false,
                deeds: 2,
            }),
        }
    }

    #[test]
    fn a_save_comes_back_from_its_text_exactly() {
        for class in Class::ALL {
            let save = sample(class);
            let text = save.to_text();
            let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
            // What the sheet shows of health and mana is worked out from
            // the fight's own numbers.
            let mut expected = save.clone();
            expected.character.health = save.health.ceil() as u32;
            expected.character.mana = save.mana as u32;
            assert_eq!(back, expected, "{text}");
            assert_eq!(back.to_text(), text, "writing it again changes nothing");
        }
    }

    #[test]
    fn numbers_past_all_sense_never_wrap_round() {
        let mut save = sample(Class::Mage);
        save.character.base = Attributes([i32::MAX; 6]);
        let places: Vec<Place> = save.character.inventory.items().map(|(at, _)| at).collect();
        for at in places {
            let mut item = save.character.inventory.take(at).unwrap();
            item.bonuses = Attributes([i32::MAX; 6]);
            if let ItemKind::OffHand { armour, .. }
            | ItemKind::Back { armour, .. }
            | ItemKind::Armour { armour, .. } = &mut item.kind
            {
                *armour = u32::MAX;
            }
            assert!(save.character.inventory.restore(at, item));
        }
        let text = save.to_text();
        let ch = Save::parse(&text).unwrap().character;
        assert!(ch.attributes().0.iter().all(|&n| n > 0));
        assert!(ch.inventory.armour() > 0);
        assert!(ch.max_health() > 0 && ch.max_mana() > 0);
        let least = text.replace(&i32::MAX.to_string(), &i32::MIN.to_string());
        let ch = Save::parse(&least).unwrap().character;
        assert!(ch.attributes().0.iter().all(|&n| n < 0));
    }

    /// `text` with its `rests` line saying `value` instead.
    fn with_rests(text: &str, value: &str) -> String {
        let line = text
            .lines()
            .find(|line| line.starts_with("rests ="))
            .expect("a rests line");
        text.replace(line, &format!("rests = {value}"))
    }

    #[test]
    fn rests_taken_and_what_is_left_of_them_are_kept() {
        let mut save = sample(Class::Ranger);
        let text = save.to_text();
        assert!(text.contains("\nrests = 8 2 123.5 456.25\n"), "{text}");
        assert!(text.contains("\nversion = 1\n"), "the version stands");
        // One buff or both, or neither with the rests still spent, on this
        // floor or one long left, and times no decimal hits exactly.
        let mut worn = Rests::default();
        worn.take(rest::Kind::Long, 8);
        worn.take(rest::Kind::Short, 8);
        for _ in 0..1000 {
            worn.tick(1.0 / 60.0);
        }
        for rests in [
            worn,
            Rests::restored(8, 0, [300.0, 0.0]),
            Rests::restored(0, 2, [0.0, 600.0]),
            Rests::restored(8, 2, [0.0, 0.0]),
            Rests::restored(3, 1, [0.0, 0.125]),
        ] {
            save.character.rests = rests;
            let text = save.to_text();
            let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
            assert_eq!(back.character.rests, rests);
            for kind in rest::Kind::ALL {
                assert_eq!(
                    back.character.rests.available(kind, save.depth),
                    rests.available(kind, save.depth)
                );
            }
            assert_eq!(back.to_text(), text);
        }
    }

    #[test]
    fn a_save_from_before_resting_reads_with_no_rest_taken() {
        let mut save = sample(Class::Mage);
        let text = save.to_text();
        let old: String = text
            .lines()
            .filter(|line| !line.starts_with("rests ="))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(old, text);
        let back = Save::parse(&old).unwrap_or_else(|e| panic!("{e}\n{old}"));
        assert_eq!(back.character.rests, Rests::default());
        // Whoever has never rested is written as they were before there was
        // any resting.
        save.character.rests = Rests::default();
        assert_eq!(save.to_text(), old);
        assert_eq!(back.to_text(), old);
    }

    #[test]
    fn a_file_from_before_oil_has_nothing_on_the_weapon() {
        let mut save = sample(Class::Rogue);
        let text = save.to_text();
        assert_eq!(Save::parse(&text).unwrap().coats, [3, 7]);
        let old = text.replace("coats = 3 7\n", "");
        assert_ne!(old, text);
        assert_eq!(Save::parse(&old).unwrap().coats, [0; 2]);
        // And with nothing on it a file is written as it was before.
        save.coats = [0; 2];
        assert_eq!(save.to_text(), old);
        for value in ["", "3", "3 7 1", "-1 7", "3 900", "3 some"] {
            let bad = text.replace("coats = 3 7", &format!("coats = {value}"));
            let err = Save::parse(&bad).unwrap_err();
            assert!(err.starts_with("coats:"), "{value:?}: {err}");
        }
    }

    #[test]
    fn a_rests_line_of_nonsense_is_refused_or_held_to_what_can_be() {
        // The sample is on floor 8, in the second layer.
        let text = sample(Class::Barbarian).to_text();
        for value in [
            "",
            "8",
            "8 2 10",
            "8 2 10 10 10",
            "8 2 10 10 rested",
            "eight 2 10 10",
            "-1 2 10 10",
            "8 -2 10 10",
            "8.5 2 10 10",
            "99999999999 2 10 10",
            "8 2 soon 10",
            "8 2 NaN 10",
            "8 2 10 inf",
            "8 2 10 -inf",
        ] {
            let err = Save::parse(&with_rests(&text, value)).unwrap_err();
            assert!(err.starts_with("rests:"), "{value:?}: {err}");
        }
        for (value, held) in [
            // No buff has longer than its rest gives, nor less than none.
            ("8 2 1000000000 1000000000", (8, 2, [300.0, 600.0])),
            ("8 2 -4 -0.5", (8, 2, [0.0, 0.0])),
            // Nobody has rested deeper than they have been.
            ("9 3 10 20", (0, 0, [10.0, 20.0])),
            ("4294967295 4294967295 0 0", (0, 0, [0.0, 0.0])),
        ] {
            let rests = Save::parse(&with_rests(&text, value))
                .unwrap_or_else(|e| panic!("{value:?}: {e}"))
                .character
                .rests;
            let (short_on, long_in, left) = held;
            assert_eq!(rests, Rests::restored(short_on, long_in, left), "{value:?}");
        }
    }

    /// `text` with its `trained` line saying `value` instead.
    fn with_trained(text: &str, value: &str) -> String {
        let line = text
            .lines()
            .find(|line| line.starts_with("trained ="))
            .expect("a trained line");
        text.replace(line, &format!("trained = {value}").trim_end())
    }

    #[test]
    fn trained_perks_are_written_by_their_keys() {
        for class in Class::ALL {
            let save = sample(class);
            let text = save.to_text();
            let keys: Vec<&str> = crate::training::catalogue(class)
                .iter()
                .zip(&save.character.perks)
                .filter(|(_, p)| p.state == PerkState::Trained)
                .map(|(d, _)| d.key)
                .collect();
            assert!(!keys.is_empty());
            let line = format!("\ntrained = {}\n", keys.join(" "));
            assert!(text.contains(&line), "{text}");
            let back = Save::parse(&text).unwrap();
            assert_eq!(back.character.perks, save.character.perks);
            // Every perk learned, in the list's order, and none.
            let mut all = save.clone();
            all.character.level = 60;
            crate::training::learn_all(&mut all.character, 1);
            let text = all.to_text();
            let picked = |i: usize| crate::training::rival(class, i).is_none_or(|r| r < i);
            let keys: Vec<&str> = crate::training::catalogue(class)
                .iter()
                .enumerate()
                .filter(|&(i, _)| picked(i))
                .map(|(_, d)| d.key)
                .collect();
            assert!(text.contains(&format!("\ntrained = {}\n", keys.join(" "))));
            assert_eq!(
                Save::parse(&text).unwrap().character.perks,
                all.character.perks
            );
            let mut none = save.clone();
            none.character.perks.clear();
            crate::training::refresh(&mut none.character);
            let text = none.to_text();
            assert!(text.contains("\ntrained = \n"), "{text}");
            assert_eq!(
                Save::parse(&text).unwrap().character.perks,
                none.character.perks
            );
        }
    }

    #[test]
    fn a_character_from_before_the_picks_has_their_rules_and_the_first_pick_open() {
        use crate::training::{PICK_LEVELS, def_of, train};
        for class in Class::ALL {
            // As 0.6.0 wrote a level 13 character with all there then was.
            let mut save = sample(class);
            save.character.level = 13;
            let first = crate::training::catalogue(class).iter();
            let first = first.filter(|d| d.level < PICK_LEVELS[0]);
            let keys: Vec<&str> = first.map(|d| d.key).collect();
            let text = with_trained(&save.to_text(), &keys.join(" "));
            let mut world = crate::world::World::from_save(&Save::parse(&text).unwrap());
            assert!(!world.combat.fighter.knack.rules.is_empty(), "{class:?}");
            let ch = &mut world.character;
            let open: Vec<usize> = (0..ch.perks.len())
                .filter(|&i| ch.perks[i].state == PerkState::Trainable)
                .collect();
            assert_eq!(open.len(), 2, "{class:?}");
            assert!(open.iter().all(|&i| def_of(ch, i).unwrap().level == 11));
            // And one of the two can be had.
            ch.currency = 4000;
            train(ch, open[1]).unwrap();
            assert_eq!(ch.perks[open[0]].state, PerkState::Closed);
        }
    }

    #[test]
    fn a_save_that_names_perks_by_number_still_reads() {
        // Before perks had keys, a file named each learned perk by its
        // place in the class's list: these, in this order.
        let old = [
            (
                Class::Barbarian,
                ["Thick Hide", "Heavy Hands", "Second Wind", "Bulwark"],
            ),
            (
                Class::Ranger,
                ["Steady Aim", "Fleet Foot", "Quick Draw", "Long Wind"],
            ),
            (
                Class::Mage,
                ["Deep Well", "Quick Tongue", "Wellspring", "Arcane Mastery"],
            ),
        ];
        for (class, names) in old {
            let text = sample(class).to_text();
            for (numbers, learned) in [
                ("1", vec![1]),
                ("0 3", vec![0, 3]),
                ("3 2 1 0", vec![0, 1, 2, 3]),
                ("", vec![]),
            ] {
                let old_text = with_trained(&text, numbers);
                let back = Save::parse(&old_text).unwrap_or_else(|e| panic!("{e}\n{old_text}"));
                let mut got: Vec<&str> = back
                    .character
                    .perks
                    .iter()
                    .filter(|p| p.state == PerkState::Trained)
                    .map(|p| p.name.as_str())
                    .collect();
                got.sort_unstable();
                let mut want: Vec<&str> = learned.iter().map(|&i| names[i]).collect();
                want.sort_unstable();
                assert_eq!(got, want, "{class:?} {numbers:?}");
                // Written again, it is written by key, and reads the same.
                let new_text = back.to_text();
                let line = new_text
                    .lines()
                    .find_map(|line| line.strip_prefix("trained ="))
                    .unwrap();
                assert!(line.split_whitespace().all(|w| w.parse::<usize>().is_err()));
                assert_eq!(Save::parse(&new_text).unwrap(), back);
            }
            // The numbers and the keys may be mixed, as nothing writes them.
            let key = crate::training::catalogue(class)[0].key;
            let mixed = with_trained(&text, &format!("{key} 1"));
            let back = Save::parse(&mixed).unwrap();
            assert_eq!(back.character.perks[0].state, PerkState::Trained);
            // The number is the perk's place as the list stood then, not
            // as it stands now with the skills among them.
            let second = back
                .character
                .perks
                .iter()
                .find(|p| p.name == names[1])
                .unwrap();
            assert_eq!(second.state, PerkState::Trained);
            let trained = |p: &&crate::items::Perk| p.state == PerkState::Trained;
            assert_eq!(back.character.perks.iter().filter(trained).count(), 2);
            assert!(text.contains("\nversion = 1\n"), "the version stands");
        }
    }

    #[test]
    fn a_perk_the_class_does_not_have_is_no_save() {
        let text = sample(Class::Ranger).to_text();
        for (value, says) in [
            ("4", "trained: the class has no perk 4"),
            ("99", "trained: the class has no perk 99"),
            (
                "thick-hide",
                "trained: the class has no perk \"thick-hide\"",
            ),
            (
                "no-such-perk",
                "trained: the class has no perk \"no-such-perk\"",
            ),
            (
                "Steady-Aim",
                "trained: the class has no perk \"Steady-Aim\"",
            ),
        ] {
            let err = Save::parse(&with_trained(&text, value)).unwrap_err();
            assert_eq!(err, says);
        }
    }

    #[test]
    fn every_old_perk_number_names_a_perk_of_today() {
        for class in Class::ALL {
            let mut i = 0;
            while let Some(key) = perk_by_old_index(class, i) {
                assert!(
                    crate::training::by_key(class, key).is_some(),
                    "{class:?} {i} is {key:?}"
                );
                i += 1;
            }
            // Four perks each before keys; the Monk came after them.
            let before = class.def().old_perks.len();
            assert_eq!(i, before, "{class:?}: four perks each, before keys");
        }
    }

    #[test]
    fn a_trait_is_written_by_its_key_as_it_always_was() {
        for t in crate::traits::Trait::ALL {
            // The key is the word the name always made, so files written
            // before and after keys are the same; less an apostrophe, which
            // a key cannot hold (Master's Disciple came after keys).
            assert_eq!(t.def().key, word(t.name()).replace('\'', ""));
            let mut save = sample(t.class());
            save.character.run_trait = Some(t);
            let text = save.to_text();
            assert!(text.contains(&format!("\ntrait = {}\n", t.def().key)));
            assert_eq!(Save::parse(&text).unwrap().character.run_trait, Some(t));
        }
    }

    #[test]
    fn an_apprentice_s_own_weapon_is_kept_and_a_save_without_one_takes_the_first() {
        use crate::traits::Trait;
        let mut save = sample(Class::Apprentice);
        save.character.run_trait = None;
        for kind in crate::traits::specialties(Class::Apprentice, None) {
            save.character.specialty = Some(*kind);
            let text = save.to_text();
            let line = format!("\nspecialty = {}\n", kind.def().save_key);
            assert!(text.contains(&line));
            let read = Save::parse(&text).unwrap().character;
            assert_eq!(read.specialty, Some(*kind));
            // As a file from before there was a choice.
            let old = text.replace(&line, "\n");
            let read = Save::parse(&old).unwrap().character;
            assert_eq!(read.specialty, Some(WeaponKind::Sword));
            // A word that is no weapon's is a broken file, and one the
            // trait does not allow gives way to the first that it does.
            let broken = text.replace(&line, "\nspecialty = spoon\n");
            assert!(Save::parse(&broken).unwrap_err().contains("specialty"));
        }
        save.character.run_trait = Some(Trait::SpellSpecialization);
        save.character.specialty = Some(WeaponKind::Axe);
        let read = Save::parse(&save.to_text()).unwrap().character;
        assert_eq!(read.specialty, Some(WeaponKind::Staff));
        // No other class writes the line.
        for class in Class::ALL.into_iter().filter(|&c| c != Class::Apprentice) {
            assert!(
                !sample(class).to_text().contains("\nspecialty"),
                "{class:?}"
            );
        }
    }

    #[test]
    fn a_death_that_is_not_the_end_is_kept_and_so_is_a_fall_yet_to_wake_from() {
        for class in Class::ALL {
            for (permadeath, fallen) in [(true, false), (false, false), (false, true)] {
                let mut save = sample(class);
                save.character.permadeath = permadeath;
                save.fallen = fallen;
                let text = save.to_text();
                assert_eq!(text.contains("\npermadeath = 0\n"), !permadeath, "{text}");
                assert_eq!(text.contains("\nfallen = 1\n"), fallen, "{text}");
                assert!(text.contains("\nversion = 1\n"), "the version stands");
                let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
                assert_eq!(back.character.permadeath, permadeath);
                assert_eq!(back.fallen, fallen);
                assert_eq!(back.to_text(), text, "writing it again changes nothing");
                let listed = back.summary(SaveId("x".to_string()));
                assert_eq!(listed.permadeath, permadeath);
            }
        }
    }

    #[test]
    fn a_save_of_a_floor_with_no_trap_known_says_nothing_of_traps() {
        let mut save = sample(Class::Monk);
        let told = save.to_text();
        assert!(told.contains("\ntrap = 5 9\ntrap = 14 3\n"), "{told}");
        assert_eq!(Save::parse(&told).unwrap().spot, save.spot);
        let Spot::Floor(floor) = &mut save.spot else {
            unreachable!()
        };
        floor.traps_known.clear();
        // As it was written before there were any, and as it still reads.
        let quiet = save.to_text();
        assert_eq!(told.replace("\ntrap = 5 9\ntrap = 14 3\n", "\n"), quiet);
        assert_eq!(Save::parse(&quiet).unwrap().spot, save.spot);
        for bad in ["", "5", "5 9 1", "-5 9", "a b"] {
            let text = told.replace("trap = 5 9", &format!("trap = {bad}"));
            assert!(Save::parse(&text).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_save_of_a_floor_with_every_torch_burning_says_nothing_of_torches() {
        let mut save = sample(Class::Monk);
        let told = save.to_text();
        assert!(told.contains("\nsnuffed = 01\n"), "{told}");
        assert_eq!(Save::parse(&told).unwrap().spot, save.spot);
        let bad = told.replace("snuffed = 01", "snuffed = 02");
        assert!(Save::parse(&bad).is_err());
        let Spot::Floor(floor) = &mut save.spot else {
            unreachable!()
        };
        floor.torches_out.clear();
        // As it was written before one could be put out, and still reads.
        let quiet = save.to_text();
        assert_eq!(told.replace("snuffed = 01\n", ""), quiet);
        assert_eq!(Save::parse(&quiet).unwrap().spot, save.spot);
    }

    #[test]
    fn bargains_spent_altars_and_a_spent_grave_come_back_and_a_save_from_before_has_none() {
        let mut save = sample(Class::Monk);
        save.character.bargains = vec![Bargain::Mark, Bargain::Flesh];
        let told = save.to_text();
        assert!(
            told.contains("\nbargain = mark\nbargain = flesh\n"),
            "{told}"
        );
        assert!(told.contains("\naltars = 1\n"), "{told}");
        assert!(told.contains("\ngrave = spent\n"), "{told}");
        let back = Save::parse(&told).unwrap();
        assert_eq!(back.character.bargains, save.character.bargains);
        assert_eq!(back.spot, save.spot);
        let old = told
            .replace("bargain = mark\nbargain = flesh\n", "")
            .replace("altars = 1\n", "")
            .replace("grave = spent\n", "");
        let back = Save::parse(&old).unwrap();
        assert!(back.character.bargains.is_empty());
        let Spot::Floor(floor) = back.spot else {
            unreachable!()
        };
        assert_eq!(floor.altars_spent, None);
        assert!(!floor.grave_spent);
        for (good, bad) in [
            ("bargain = mark", "bargain = soul"),
            ("altars = 1", "altars = 2"),
            ("grave = spent", "grave = dug"),
        ] {
            assert!(Save::parse(&told.replace(good, bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn every_race_comes_back_and_a_save_without_one_is_a_human_s() {
        for race in Race::ALL {
            let mut save = sample(Class::Mage);
            save.character.race = race;
            let text = save.to_text();
            // A Human's file is as it was before there were races.
            assert_eq!(text.contains("\nrace = "), race != Race::Human);
            let back = Save::parse(&text).unwrap();
            assert_eq!(back.character.race, race);
            assert_eq!(back.to_text(), text);
            assert_eq!(back.summary(SaveId("x".into())).race, race);
        }
        let broken = sample(Class::Mage)
            .to_text()
            .replace("\nclass = ", "\nrace = dwarf\nclass = ");
        assert!(Save::parse(&broken).unwrap_err().contains("race"));
    }

    #[test]
    fn time_played_comes_back_and_a_save_without_it_has_none() {
        let mut save = sample(Class::Mage);
        let text = save.to_text();
        assert!(text.contains("\nplayed = 5000\n"), "{text}");
        assert_eq!(Save::parse(&text).unwrap().played, 5000);
        // Without any the file is as it was before play was timed.
        save.played = 0;
        let old = save.to_text();
        assert_eq!(old, text.replace("\nplayed = 5000\n", "\n"));
        assert_eq!(Save::parse(&old).unwrap().played, 0);
        let bad = text.replace("played = 5000", "played = long");
        assert!(Save::parse(&bad).unwrap_err().starts_with("played:"));
    }

    #[test]
    fn the_day_of_a_daily_dungeon_comes_back_and_no_other_save_says_a_thing_of_it() {
        let mut save = sample(Class::Mage);
        let old = save.to_text();
        assert!(!old.contains("daily"), "{old}");
        assert_eq!(Save::parse(&old).unwrap().daily, None);
        save.daily = Some(20_819);
        let text = save.to_text();
        assert_eq!(text.replace("\ndaily = 20819\n", "\n"), old);
        let back = Save::parse(&text).unwrap();
        assert_eq!(back.daily, save.daily);
        assert_eq!(back.summary(SaveId("x".into())).daily, save.daily);
        for bad in ["", "-1", "today", "1 2", "4294967296"] {
            let bad = text.replace("daily = 20819", &format!("daily = {bad}"));
            assert!(Save::parse(&bad).unwrap_err().starts_with("daily:"));
        }
    }

    #[test]
    fn a_save_from_before_permadeath_was_a_choice_reads_as_one_death_ends() {
        let mut save = sample(Class::Monk);
        let old = save.to_text();
        // Whoever death is the end of is written as they were before there
        // was a choice of it: with neither line.
        assert!(
            !old.contains("permadeath") && !old.contains("fallen"),
            "{old}"
        );
        let back = Save::parse(&old).unwrap_or_else(|e| panic!("{e}\n{old}"));
        assert!(back.character.permadeath && !back.fallen);
        // The two lines are all that the choice adds to the file.
        save.character.permadeath = false;
        save.fallen = true;
        let rest = save
            .to_text()
            .replace("\npermadeath = 0\nfallen = 1\n", "\n");
        assert_eq!(rest, old);
    }

    #[test]
    fn a_permadeath_or_a_fallen_line_the_game_does_not_write_is_refused() {
        let text = sample(Class::Rogue).to_text();
        for (key, written) in [("permadeath", "0"), ("fallen", "1")] {
            assert!(Save::parse(&format!("{text}{key} = {written}\n")).is_ok());
            for value in ["", "2", "off", "on", "true", "-1", "0 1", "1 0", "NaN"] {
                let bad = format!("{text}{key} = {value}\n");
                let err = Save::parse(&bad).expect_err(value);
                assert!(err.starts_with(&format!("{key}:")), "{value:?}: {err}");
            }
        }
        // Nor what goes without saying, which is never written.
        assert!(Save::parse(&format!("{text}permadeath = 1\n")).is_err());
        assert!(Save::parse(&format!("{text}fallen = 0\n")).is_err());
    }

    #[test]
    fn a_save_in_town_keeps_the_merchants_goods() {
        let mut save = sample(Class::Mage);
        let mut ids = ItemIds::starting_at(900);
        let stock = crate::shop::Stock::for_visit(5, 2, Class::Mage, &mut ids);
        assert!(!stock.items.is_empty());
        save.spot = Spot::Town {
            leads_to: 6,
            stock: stock.clone(),
            jewels: None,
            contraband: None,
            back: None,
        };
        let back = Save::parse(&save.to_text()).unwrap();
        assert_eq!(
            back.spot,
            Spot::Town {
                leads_to: 6,
                stock,
                jewels: None,
                contraband: None,
                back: None
            }
        );
        // With nothing left on the stall, too.
        save.spot = Spot::Town {
            leads_to: 1,
            stock: Stock::default(),
            jewels: None,
            contraband: None,
            back: None,
        };
        assert_eq!(Save::parse(&save.to_text()).unwrap().spot, save.spot);
    }

    #[test]
    fn a_thief_s_save_keeps_the_black_market_and_what_nobody_has_identified() {
        let mut save = sample(Class::Rogue);
        save.character.run_trait = Some(crate::traits::Trait::Thief);
        let goods =
            crate::shop::Keeper::Smuggler.for_visit(5, 2, Class::Rogue, &mut ItemIds::new());
        assert!(!goods.unknown.is_empty());
        save.spot = Spot::Town {
            leads_to: 6,
            stock: Stock::default(),
            jewels: None,
            contraband: Some(goods),
            back: None,
        };
        let text = save.to_text();
        let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(back.spot, save.spot);
        assert_eq!(back.to_text(), text);
        // Without the lines it is a file from before, not one sold out.
        let before: String = text
            .lines()
            .filter(|l| {
                let key = l.split(' ').next().unwrap_or("");
                !["black_market", "contraband", "unidentified"].contains(&key)
            })
            .map(|l| format!("{l}\n"))
            .collect();
        let Spot::Town { contraband, .. } = Save::parse(&before).unwrap().spot else {
            unreachable!()
        };
        assert_eq!(contraband, None);
        let bad = text.replacen("\nunidentified = ", "\nunidentified = x", 1);
        assert!(Save::parse(&bad).is_err());
    }

    #[test]
    fn a_save_keeps_valuables_and_the_jewellers_goods() {
        let mut save = sample(Class::Barbarian);
        let mut ids = ItemIds::starting_at(700);
        // A valuable of every kind, every rarity among them, in the pack.
        let kit = crate::loot::valuables_kit(Class::Barbarian, 3, 11, &mut ids);
        assert_eq!(kit.len(), crate::items::Valuable::ALL.len());
        for cell in 0..crate::items::BACKPACK_SIZE {
            let _ = save.character.inventory.take(Place::Backpack(cell));
        }
        for item in &kit {
            save.character.inventory.add(item.clone()).unwrap();
        }
        let jewels = crate::shop::Keeper::Jeweller.for_visit(5, 2, Class::Barbarian, &mut ids);
        assert!(!jewels.items.is_empty());
        save.spot = Spot::Town {
            leads_to: 6,
            stock: Stock::default(),
            jewels: Some(jewels.clone()),
            contraband: None,
            back: None,
        };
        let text = save.to_text();
        for what in crate::items::Valuable::ALL {
            let word = format!(" valuable {} |", what.def().key);
            assert!(text.contains(&word), "{word:?} in\n{text}");
        }
        assert!(text.contains(&format!("\njeweller = {}\n", jewels.items.len())));
        let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(back.spot, save.spot);
        assert_eq!(back.to_text(), text, "writing it again changes nothing");
        for (cell, item) in kit.iter().enumerate() {
            assert_eq!(
                back.character.inventory.get(Place::Backpack(cell)),
                Some(item)
            );
        }
        // A jeweller with nothing left is told from a file that never knew
        // of one: the first keeps the empty counter, the second has the
        // goods laid out afresh.
        let Spot::Town { jewels, .. } = &mut save.spot else {
            unreachable!()
        };
        *jewels = Some(Stock::default());
        let sold_out = save.to_text();
        assert!(sold_out.contains("\njeweller = 0\n"));
        assert_eq!(Save::parse(&sold_out).unwrap().spot, save.spot);
        let before: String = sold_out
            .lines()
            .filter(|l| !l.starts_with("jeweller"))
            .map(|l| format!("{l}\n"))
            .collect();
        let Spot::Town { jewels, .. } = Save::parse(&before).unwrap().spot else {
            unreachable!()
        };
        assert_eq!(jewels, None);
        // A valuable this game does not know is an error, as any item is.
        let bad = text.replace(" valuable brooch |", " valuable tiara |");
        assert!(Save::parse(&bad).unwrap_err().contains("tiara"));
    }

    #[test]
    fn a_visit_by_waystone_keeps_the_floor_it_goes_back_to() {
        let mut save = sample(Class::Ranger);
        let Spot::Floor(floor) = save.spot.clone() else {
            panic!("the sample is on a floor");
        };
        // The floor they left has their own portal standing on it.
        let floor = FloorState {
            called: true,
            ..floor
        };
        save.spot = Spot::Town {
            leads_to: save.depth,
            stock: Stock::default(),
            jewels: None,
            contraband: None,
            back: Some(Back {
                pos: Vec2::new(14.25, 9.5),
                yaw: -1.5,
                floor,
            }),
        };
        let text = save.to_text();
        assert!(text.contains("\nplace = town\n"));
        assert!(text.contains("\nback = 14.25 9.5 -1.5\n"));
        assert!(text.contains("\nportal = 9.5 9.5 3 called\n"), "{text}");
        let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(back.spot, save.spot);
        assert_eq!(back.to_text(), text, "writing it again changes nothing");
        // The list says where they are, and where they are bound.
        assert_eq!(
            back.summary(SaveId("a".to_string())).at,
            Where::Visit { depth: save.depth }
        );
        // A visit with its floor gone missing, or half there, is no save.
        let broken: String = text
            .lines()
            .filter(|line| !line.starts_with("explored"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert!(Save::parse(&broken).unwrap_err().contains("explored"));
        for bad in ["back = 1 2", "back = 1 2 3 4", "back = 1 x 3"] {
            let text = text.replace("back = 14.25 9.5 -1.5", bad);
            assert!(Save::parse(&text).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_called_portal_is_told_from_a_boss_s_and_the_version_stands() {
        let mut save = sample(Class::Barbarian);
        let Spot::Floor(floor) = &mut save.spot else {
            panic!("the sample is on a floor");
        };
        // A boss's portal is written as it always was.
        assert!(!floor.called);
        assert!(save.to_text().contains("\nportal = 9.5 9.5 3\n"));
        let Spot::Floor(floor) = &mut save.spot else {
            unreachable!()
        };
        floor.called = true;
        let text = save.to_text();
        assert!(text.contains("\nportal = 9.5 9.5 3 called\n"));
        assert_eq!(Save::parse(&text).unwrap().spot, save.spot);
        assert!(text.contains("\nversion = 1\n"));
        // Any other last word is one thing too many.
        let bad = text.replace("3 called", "3 summoned");
        assert!(Save::parse(&bad).is_err());
        let bad = text.replace("3 called", "3 called twice");
        assert!(Save::parse(&bad).is_err());
        // A waystone itself is carried and comes back.
        let stone = Item {
            id: ItemId(4242),
            name: "Waystone".to_string(),
            rarity: Rarity::Common,
            kind: ItemKind::Consumable(Consumable::Waystone),
            bonuses: Attributes::ZERO,
            item_level: 3,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        let cell = (0..BELT_SIZE)
            .find(|&i| save.character.inventory.get(Place::Belt(i)).is_none())
            .expect("the sample's belt has a free cell");
        // A stack is its cell written once for each in it, in order.
        let mut stacked = save.character.clone();
        for id in 901..=903 {
            let one = Item {
                id: ItemId(id),
                ..stone.clone()
            };
            assert!(stacked.inventory.restore(Place::Belt(cell), one));
        }
        let mut held = save.clone();
        held.character = stacked;
        let text = held.to_text();
        assert_eq!(text.matches(&format!("belt = {cell} ")).count(), 3);
        let back = Save::parse(&text).unwrap();
        assert_eq!(back.character.inventory, held.character.inventory);
        // One more than a cell holds is a damaged file.
        let last = text
            .lines()
            .rfind(|l| l.starts_with(&format!("belt = {cell} ")))
            .unwrap();
        let four = text.replace(last, &format!("{last}\n{}", last.replace("903", "904")));
        assert!(Save::parse(&four).unwrap_err().contains("cannot hold"));
        assert!(
            save.character
                .inventory
                .restore(Place::Belt(cell), stone.clone())
        );
        let back = Save::parse(&save.to_text()).unwrap();
        assert_eq!(
            back.character.inventory.get(Place::Belt(cell)),
            Some(&stone)
        );
    }

    #[test]
    fn every_kind_of_item_comes_back() {
        let item = |id: u32, kind: ItemKind| Item {
            id: ItemId(id),
            name: format!("Thing {id} of the | Bar"),
            rarity: Rarity::ALL[id as usize % 5],
            kind,
            bonuses: Attributes([id as i32, -3, 0, 7, -1, 2]),
            item_level: id * 3,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        let mut kinds = vec![
            ItemKind::Amulet,
            ItemKind::Ring,
            ItemKind::Trinket,
            ItemKind::Trophy,
            ItemKind::Lantern,
            ItemKind::Consumable(Consumable::HealthPotion(40)),
            ItemKind::Consumable(Consumable::ManaPotion(25)),
            ItemKind::Consumable(Consumable::SightElixir),
        ];
        kinds.extend(WeaponKind::ALL.into_iter().map(|kind| ItemKind::Weapon {
            kind,
            min_damage: 3,
            max_damage: 9,
        }));
        kinds.extend(
            OffHandKind::ALL
                .into_iter()
                .map(|kind| ItemKind::OffHand { kind, armour: 4 }),
        );
        kinds.extend(
            BackKind::ALL
                .into_iter()
                .map(|kind| ItemKind::Back { kind, armour: 2 }),
        );
        kinds.extend(
            Slot::ARMOUR
                .into_iter()
                .map(|slot| ItemKind::Armour { slot, armour: 11 }),
        );
        for (i, kind) in kinds.into_iter().enumerate() {
            let it = item(i as u32 + 1, kind);
            let text = item_text(&it);
            // A bar in a name is kept: only the first bar parts the name off.
            assert_eq!(parse_item("item", &text), Ok(it), "{text}");
        }
    }

    #[test]
    fn what_is_worn_on_the_back_comes_back_there() {
        let piece = |id: u32, kind: BackKind, armour: u32| Item {
            id: ItemId(id),
            name: format!("Grim {}", kind.name()),
            rarity: Rarity::Rare,
            kind: ItemKind::Back { kind, armour },
            bonuses: Attributes([0, 1, 2, 0, 0, 0]),
            item_level: 3,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        for (worn, carried) in [
            (
                piece(7001, BackKind::Cloak, 3),
                piece(7002, BackKind::Quiver, 0),
            ),
            (
                piece(7001, BackKind::Quiver, 0),
                piece(7002, BackKind::Cloak, 3),
            ),
        ] {
            let mut save = sample(Class::Ranger);
            let inv = &mut save.character.inventory;
            let _ = inv.take(Place::Equipped(Slot::Back));
            let _ = inv.take(Place::Backpack(BACKPACK_SIZE - 1));
            assert!(inv.restore(Place::Equipped(Slot::Back), worn.clone()));
            assert!(inv.restore(Place::Backpack(BACKPACK_SIZE - 1), carried.clone()));
            let text = save.to_text();
            let slot = Slot::Back.index();
            assert!(text.contains(&format!("worn = {slot} 7001 ")), "{text}");
            let back = Save::parse(&text).expect("it reads back");
            assert_eq!(back.to_text(), text);
            let inv = &back.character.inventory;
            assert_eq!(inv.equipped(Slot::Back), Some(&worn));
            assert_eq!(inv.get(Place::Backpack(BACKPACK_SIZE - 1)), Some(&carried));
        }
    }

    #[test]
    fn a_quiver_from_before_the_back_slot_goes_on_the_back() {
        // A file from before the back was a place to wear things: no slot
        // past the trinket's, and a quiver an off-hand piece, here held
        // beside a sword and with another in the pack.
        let mut save = sample(Class::Ranger);
        let inv = &mut save.character.inventory;
        for slot in [Slot::MainHand, Slot::OffHand, Slot::Back] {
            let _ = inv.take(Place::Equipped(slot));
        }
        for cell in 0..BACKPACK_SIZE {
            let place = Place::Backpack(cell);
            let for_the_back = matches!(
                inv.get(place).map(|it| it.kind),
                Some(ItemKind::Back { .. })
            );
            if for_the_back || cell == BACKPACK_SIZE - 1 {
                let _ = inv.take(place);
            }
        }
        let text = save.to_text();
        assert!(
            !text.contains("quiver") && !text.contains("cloak"),
            "{text}"
        );
        let old = format!(
            "{text}worn = {} 8001 0 1 0 0 0 0 0 0 weapon sword 3 6 | Worn Sword\n\
             worn = {} 8002 1 2 0 0 0 2 0 0 offhand quiver 0 | Grim Quiver\n\
             pack = {} 8003 0 1 0 0 1 0 0 0 offhand quiver 0 | Worn Arrow Case\n",
            Slot::MainHand.index(),
            Slot::OffHand.index(),
            BACKPACK_SIZE - 1,
        );
        let back = Save::parse(&old).expect("an old file still reads");
        let inv = &back.character.inventory;
        assert!(inv.equipped(Slot::OffHand).is_none());
        let worn = inv.equipped(Slot::Back).expect("the quiver, on the back");
        assert_eq!((worn.id, worn.name.as_str()), (ItemId(8002), "Grim Quiver"));
        let quiver = ItemKind::Back {
            kind: BackKind::Quiver,
            armour: 0,
        };
        assert_eq!(worn.kind, quiver);
        assert_eq!(worn.bonuses, Attributes([0, 0, 0, 2, 0, 0]));
        let carried = inv.get(Place::Backpack(BACKPACK_SIZE - 1)).unwrap();
        assert_eq!((carried.id, carried.kind), (ItemId(8003), quiver));
        assert_eq!(
            inv.equipped(Slot::MainHand).map(|it| it.id),
            Some(ItemId(8001))
        );
        // Written again it is a piece for the back, in the back's own slot.
        let again = back.to_text();
        assert!(again.contains("back quiver 0 | Grim Quiver"), "{again}");
        assert!(!again.contains("offhand quiver"), "{again}");
        let once_more = Save::parse(&again).expect("and reads back again");
        assert_eq!(once_more.to_text(), again);
        assert_eq!(once_more.character.inventory, back.character.inventory);
    }

    #[test]
    fn a_relic_comes_back_itself_and_two_worn_still_load() {
        use crate::relics::Relic;
        let mut rng = crate::rng::Rng::new(11);
        let mut ids = ItemIds::starting_at(700);
        for relic in Relic::ALL {
            let mut save = sample(Class::Rogue);
            let item = loot::relic(relic, Class::Rogue, 5, &mut rng, &mut ids);
            save.character.inventory = crate::items::Inventory::new();
            let at = save.character.inventory.add(item).unwrap();
            save.character.inventory.equip(at).unwrap();
            let back = Save::parse(&save.to_text()).unwrap();
            assert_eq!(back.character.inventory, save.character.inventory);
            assert_eq!(Relic::worn(&back.character.inventory), Some(relic));
            // There should be no such save, but it is not lost if there is.
            let other = match relic {
                Relic::Winterhem => Relic::RedTithe,
                _ => Relic::Winterhem,
            };
            let item = loot::relic(other, Class::Rogue, 5, &mut rng, &mut ids);
            let slot = Place::Equipped(item.slots()[0]);
            assert!(save.character.inventory.restore(slot, item));
            let back = Save::parse(&save.to_text()).unwrap();
            assert_eq!(back.character.inventory, save.character.inventory);
        }
    }

    #[test]
    fn a_trophy_comes_back_a_trophy_worn_carried_or_lying() {
        let mut save = sample(Class::Ranger);
        let mut rng = crate::rng::Rng::new(11);
        let mut ids = ItemIds::starting_at(700);
        let mut trophy = || loot::trophy(Class::Ranger, 5, &mut rng, &mut ids);
        let (worn, carried, lying) = (trophy(), trophy(), trophy());
        let inv = &mut save.character.inventory;
        let _ = inv.take(Place::Equipped(Slot::Trinket));
        let at = inv.add(worn.clone()).unwrap();
        inv.equip(at).unwrap();
        inv.add(carried.clone()).unwrap();
        let Spot::Floor(floor) = &mut save.spot else {
            unreachable!("the sample is on a floor")
        };
        floor.ground.push((lying.clone(), Vec2::new(2.5, 6.5)));
        let text = save.to_text();
        assert!(text.contains(" trophy | "), "{text}");
        let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        let inv = &back.character.inventory;
        assert_eq!(inv.equipped(Slot::Trinket), Some(&worn));
        assert!(inv.items().any(|(_, it)| *it == carried));
        let Spot::Floor(floor) = &back.spot else {
            panic!("not on a floor")
        };
        assert!(floor.ground.iter().any(|(it, _)| *it == lying));
        assert_eq!(back.to_text(), text);
        // And sold to the merchant.
        save.spot = Spot::Town {
            leads_to: 6,
            stock: Stock {
                sold: vec![carried.clone()],
                ..Stock::default()
            },
            jewels: None,
            contraband: None,
            back: None,
        };
        let back = Save::parse(&save.to_text()).unwrap();
        assert_eq!(back.spot, save.spot);
        // A trinket written before trophies came in still reads as one.
        let old = item_text(&Item {
            kind: ItemKind::Trinket,
            ..worn.clone()
        });
        assert!(old.contains(" trinket | "));
        assert_eq!(parse_item("worn", &old).unwrap().kind, ItemKind::Trinket);
    }

    /// Takes every torch and lantern off `save`'s character and off the
    /// floor it is on.
    fn without_lights(save: &mut Save) {
        let inv = &mut save.character.inventory;
        let lit: Vec<Place> = inv
            .items()
            .filter(|(_, it)| it.light().is_some())
            .map(|(at, _)| at)
            .collect();
        for at in lit {
            let _ = inv.take(at);
        }
        if let Spot::Floor(floor) = &mut save.spot {
            floor.ground.retain(|(it, _)| it.light().is_none());
        }
    }

    #[test]
    fn a_torch_and_a_lantern_come_back_held_hung_carried_lying_and_on_the_stall() {
        let mut ids = ItemIds::starting_at(7100);
        let mut tool = |lantern: bool| {
            let id = ids.next();
            if lantern {
                loot::lantern(id)
            } else {
                loot::torch(id)
            }
        };
        let (held, hung) = (tool(false), tool(true));
        let (carried_torch, carried_lantern) = (tool(false), tool(true));
        let (lying_torch, lying_lantern) = (tool(false), tool(true));
        let mut save = sample(Class::Barbarian);
        without_lights(&mut save);
        let inv = &mut save.character.inventory;
        // A hand free for the torch.
        if inv.off_hand_blocked() {
            let _ = inv.take(Place::Equipped(Slot::MainHand));
        }
        let _ = inv.take(Place::Equipped(Slot::OffHand));
        let _ = inv.take(Place::Backpack(BACKPACK_SIZE - 1));
        let _ = inv.take(Place::Backpack(BACKPACK_SIZE - 2));
        assert!(inv.restore(Place::Equipped(Slot::OffHand), held.clone()));
        assert!(inv.restore(Place::Equipped(Slot::Lantern), hung.clone()));
        assert!(inv.restore(Place::Backpack(BACKPACK_SIZE - 1), carried_torch.clone()));
        assert!(inv.restore(Place::Backpack(BACKPACK_SIZE - 2), carried_lantern.clone()));
        let Spot::Floor(floor) = &mut save.spot else {
            unreachable!("the sample is on a floor")
        };
        floor
            .ground
            .push((lying_torch.clone(), Vec2::new(2.5, 6.5)));
        floor
            .ground
            .push((lying_lantern.clone(), Vec2::new(3.5, 6.25)));

        let text = save.to_text();
        // Each on a line of its own: the torch as an off-hand piece, the
        // lantern as a kind of its own in the last slot.
        let (off, lamp) = (Slot::OffHand.index(), Slot::Lantern.index());
        assert!(
            text.contains(&format!("worn = {off} {} ", held.id.0)),
            "{text}"
        );
        assert!(
            text.contains(&format!("worn = {lamp} {} ", hung.id.0)),
            "{text}"
        );
        assert!(text.contains(" offhand torch 0 | Torch\n"), "{text}");
        assert!(text.contains(" lantern | Lantern\n"), "{text}");
        let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(back.to_text(), text, "writing it again changes nothing");
        let inv = &back.character.inventory;
        assert_eq!(inv.equipped(Slot::OffHand), Some(&held));
        assert_eq!(inv.equipped(Slot::Lantern), Some(&hung));
        assert_eq!(
            inv.get(Place::Backpack(BACKPACK_SIZE - 1)),
            Some(&carried_torch)
        );
        assert_eq!(
            inv.get(Place::Backpack(BACKPACK_SIZE - 2)),
            Some(&carried_lantern)
        );
        assert_eq!(inv.light(), Some(crate::items::LightSource::Lantern));
        let Spot::Floor(floor) = &back.spot else {
            panic!("not on a floor")
        };
        for lying in [&lying_torch, &lying_lantern] {
            assert!(floor.ground.iter().any(|(it, _)| it == lying), "{lying:?}");
        }
        // And on the merchant's stall, as the merchant lays them out.
        let stock = crate::shop::Stock::for_visit(5, 3, Class::Barbarian, &mut ids);
        assert_eq!(
            stock.items.iter().filter(|it| it.light().is_some()).count(),
            2
        );
        save.spot = Spot::Town {
            leads_to: 11,
            stock,
            jewels: None,
            contraband: None,
            back: None,
        };
        let back = Save::parse(&save.to_text()).unwrap();
        assert_eq!(back.spot, save.spot);
    }

    #[test]
    fn a_save_from_before_lanterns_still_reads() {
        // A file written before there was a lantern's slot: fourteen slots
        // named by their places, none past the back's, and no torch or
        // lantern anywhere in it.
        let mut save = sample(Class::Ranger);
        without_lights(&mut save);
        let text = save.to_text();
        assert!(
            !text.contains("torch") && !text.contains("lantern"),
            "{text}"
        );
        // The lantern's slot came last, so every other slot is named by the
        // number it always was.
        assert_eq!(Slot::ALL.len(), 15);
        assert_eq!(Slot::ALL[14], Slot::Lantern);
        assert_eq!(Slot::Lantern.index(), 14);
        assert_eq!(Slot::Back.index(), 13);
        let worn: Vec<usize> = text
            .lines()
            .filter_map(|line| line.strip_prefix("worn = "))
            .map(|rest| rest.split(' ').next().unwrap().parse().unwrap())
            .collect();
        assert!(!worn.is_empty() && worn.iter().all(|&slot| slot < 14));
        let back = Save::parse(&text).expect("an old file still reads");
        assert_eq!(back.character.inventory, save.character.inventory);
        assert_eq!(back.character.inventory.light(), None);
        assert!(back.character.inventory.equipped(Slot::Lantern).is_none());
        assert!(text.contains("\nversion = 1\n"), "the version stands");
        let lantern = item_text(&loot::lantern(ItemId(9001)));
        // Hung in its slot, it reads.
        let hung = format!("{text}worn = 14 {lantern}\n");
        let back = Save::parse(&hung).expect("a lantern in its slot");
        assert_eq!(
            back.character.inventory.light(),
            Some(crate::items::LightSource::Lantern)
        );
        // A slot past the lantern's is no slot at all.
        let bad = format!("{text}worn = 15 {lantern}\n");
        assert!(Save::parse(&bad).unwrap_err().contains("no cell 15"));
        // A lantern is worn only in its own slot, and a torch only in the
        // off hand.
        for slot in [Slot::OffHand, Slot::Trinket, Slot::Back] {
            let odd = format!("{text}worn = {} {lantern}\n", slot.index());
            let odd = without_slot(&odd, slot);
            assert!(Save::parse(&odd).is_err(), "a lantern in {slot:?}");
        }
        let torch = item_text(&loot::torch(ItemId(9002)));
        let odd = without_slot(&format!("{text}worn = 14 {torch}\n"), Slot::Lantern);
        assert!(Save::parse(&odd).is_err(), "a torch at the belt");
    }

    /// `text` with no `worn` line but the last for `slot`, so whatever was
    /// worn there before does not stand in the way of what is tried there.
    fn without_slot(text: &str, slot: Slot) -> String {
        let prefix = format!("worn = {} ", slot.index());
        let lines: Vec<&str> = text.lines().collect();
        let last = lines.iter().rposition(|l| l.starts_with(&prefix));
        lines
            .into_iter()
            .enumerate()
            .filter(|&(i, l)| !l.starts_with(&prefix) || Some(i) == last)
            .map(|(_, l)| format!("{l}\n"))
            .collect()
    }

    /// A legendary piece of `kind` carrying `enchants`, each with its power.
    fn enchanted(id: u32, kind: ItemKind, enchants: &[(Enchant, u32)]) -> Item {
        Item {
            id: ItemId(id),
            name: "Leeching Greataxe of Cruelty".to_string(),
            rarity: Rarity::Legendary,
            kind,
            bonuses: Attributes([3, 0, 2, 0, 1, 4]),
            item_level: 9,
            enchants: enchants
                .iter()
                .map(|&(kind, power)| Enchantment { kind, power })
                .collect(),
            modifiers: Vec::new(),
        }
    }

    const GREATAXE: ItemKind = ItemKind::Weapon {
        kind: WeaponKind::Greataxe,
        min_damage: 30,
        max_damage: 44,
    };

    #[test]
    fn enchants_come_back_worn_carried_lying_and_on_the_stall() {
        let axe = enchanted(
            9001,
            GREATAXE,
            &[
                (Enchant::Leeching, 7),
                (Enchant::Cruel, 22),
                (Enchant::Rending, 60),
            ],
        );
        assert_eq!(
            item_text(&axe),
            "9001 4 9 3 0 2 0 1 4 weapon greataxe 30 44 leeching:7 cruel:22 rending:60 \
             | Leeching Greataxe of Cruelty"
        );
        let ring = enchanted(9002, ItemKind::Ring, &[(Enchant::Bracing, 8)]);
        let cloak = enchanted(
            9003,
            ItemKind::Back {
                kind: BackKind::Cloak,
                armour: 4,
            },
            &[(Enchant::Rimed, 2), (Enchant::Slipstream, 12)],
        );
        // Every enchant that may sit on every kind of piece comes back as
        // it went, in its order, from a line of its own.
        for (i, e) in Enchant::ALL.into_iter().enumerate() {
            for kind in [
                GREATAXE,
                ItemKind::Ring,
                ItemKind::Armour {
                    slot: Slot::Hands,
                    armour: 3,
                },
                ItemKind::OffHand {
                    kind: OffHandKind::Shield,
                    armour: 9,
                },
                ItemKind::Back {
                    kind: BackKind::Quiver,
                    armour: 0,
                },
            ] {
                if e.fits(&kind) {
                    let it = enchanted(i as u32 + 1, kind, &[(e, e.range().1)]);
                    assert_eq!(parse_item("pack", &item_text(&it)), Ok(it));
                }
            }
        }

        let mut save = sample(Class::Barbarian);
        let inv = &mut save.character.inventory;
        let _ = inv.take(Place::Equipped(Slot::MainHand));
        let _ = inv.take(Place::Equipped(Slot::OffHand));
        assert!(inv.restore(Place::Equipped(Slot::MainHand), axe.clone()));
        let _ = inv.take(Place::Backpack(BACKPACK_SIZE - 1));
        assert!(inv.restore(Place::Backpack(BACKPACK_SIZE - 1), ring.clone()));
        let Spot::Floor(floor) = &mut save.spot else {
            unreachable!("the sample is on a floor")
        };
        floor.ground.push((cloak.clone(), Vec2::new(1.5, 2.5)));
        let text = save.to_text();
        let back = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(back.to_text(), text, "writing it again changes nothing");
        let inv = &back.character.inventory;
        assert_eq!(inv.equipped(Slot::MainHand), Some(&axe));
        assert_eq!(inv.get(Place::Backpack(BACKPACK_SIZE - 1)), Some(&ring));
        let Spot::Floor(floor) = &back.spot else {
            panic!("not on a floor")
        };
        assert!(floor.ground.iter().any(|(it, _)| *it == cloak));
        // What the worn ones add up to is what was worn.
        assert_eq!(
            crate::enchants::worn(inv),
            crate::enchants::worn(&save.character.inventory)
        );

        // And on the merchant's stall, with what the merchant makes.
        let mut ids = ItemIds::starting_at(900);
        let stock: Vec<Item> = (0..20)
            .flat_map(|seed| crate::shop::Stock::for_visit(seed, 3, Class::Ranger, &mut ids).items)
            .chain([axe, ring, cloak])
            .collect();
        assert!(stock.iter().filter(|it| !it.enchants.is_empty()).count() > 3);
        save.spot = Spot::Town {
            leads_to: 11,
            stock: Stock::of(stock.clone()),
            jewels: None,
            contraband: None,
            back: None,
        };
        let back = Save::parse(&save.to_text()).unwrap();
        assert_eq!(
            back.spot,
            Spot::Town {
                leads_to: 11,
                stock: Stock::of(stock),
                jewels: None,
                contraband: None,
                back: None
            }
        );
    }

    #[test]
    fn real_loot_comes_back_enchants_and_names_and_all() {
        let mut ids = ItemIds::starting_at(1);
        let mut rng = crate::rng::Rng::new(19);
        let mut seen = 0;
        for class in Class::ALL {
            for depth in [1, 5, 12, 40] {
                let source = loot::Source::Enemy {
                    kind: crate::combat::EnemyKind::Lord,
                    elite: false,
                };
                for _ in 0..30 {
                    for it in loot::roll(source, depth, class, &mut rng, &mut ids) {
                        seen += it.enchants.len();
                        assert_eq!(parse_item("ground", &item_text(&it)), Ok(it));
                    }
                }
            }
        }
        assert!(seen > 100, "{seen}");
    }

    #[test]
    fn a_line_from_before_enchants_reads_as_it_did() {
        // An item without enchants is written exactly as before they came
        // in, so a file from then and one from now say the same of it.
        let plain = Item {
            enchants: Vec::new(),
            modifiers: Vec::new(),
            ..enchanted(77, GREATAXE, &[])
        };
        let old = "77 4 9 3 0 2 0 1 4 weapon greataxe 30 44 | Leeching Greataxe of Cruelty";
        assert_eq!(item_text(&plain), old);
        let read = parse_item("worn", old).unwrap();
        assert!(read.enchants.is_empty());
        assert_eq!(read, plain);
        // Every kind of line from then: what ends in a word and what ends
        // in a number.
        for old in [
            "5 3 2 0 1 0 0 0 0 ring | Grim Band",
            "6 0 1 0 0 0 0 0 0 sight | Sight Elixir",
            "7 2 4 1 0 0 2 0 0 armour 3 11 | Gloom Hauberk",
            "8 1 2 0 0 0 0 1 0 offhand quiver 0 | Grim Quiver",
        ] {
            let it = parse_item("pack", old).unwrap_or_else(|e| panic!("{e}: {old}"));
            assert!(it.enchants.is_empty() && it.modifiers.is_empty(), "{old}");
        }
        // And a whole file from then, with none anywhere, still reads, and
        // the version is as it was.
        let mut save = sample(Class::Ranger);
        let inv = &mut save.character.inventory;
        let places: Vec<Place> = inv.items().map(|(place, _)| place).collect();
        for place in places {
            let mut it = inv.take(place).unwrap();
            it.enchants.clear();
            it.modifiers.clear();
            assert!(inv.restore(place, it));
        }
        let Spot::Floor(floor) = &mut save.spot else {
            unreachable!("the sample is on a floor")
        };
        for (it, _) in &mut floor.ground {
            it.enchants.clear();
            it.modifiers.clear();
        }
        let text = save.to_text();
        assert!(!text.contains(':'), "{text}");
        assert!(text.contains("\nversion = 1\n"));
        assert_eq!(VERSION, 1);
        let back = Save::parse(&text).unwrap();
        assert!(
            back.character
                .inventory
                .items()
                .all(|(_, it)| it.enchants.is_empty() && it.modifiers.is_empty())
        );
    }

    #[test]
    fn a_bad_enchant_is_refused_and_a_strange_one_passed_over() {
        let line =
            |enchants: &str| format!("12 3 4 1 0 0 0 0 0 weapon axe 6 9{enchants} | Leeching Axe");
        let axe = |enchants: &[(Enchant, u32)]| Item {
            id: ItemId(12),
            name: "Leeching Axe".to_string(),
            rarity: Rarity::Epic,
            kind: ItemKind::Weapon {
                kind: WeaponKind::Axe,
                min_damage: 6,
                max_damage: 9,
            },
            bonuses: Attributes([1, 0, 0, 0, 0, 0]),
            item_level: 4,
            enchants: enchants
                .iter()
                .map(|&(kind, power)| Enchantment { kind, power })
                .collect(),
            modifiers: Vec::new(),
        };
        assert_eq!(
            parse_item("worn", &line(" leeching:5 cruel:20")),
            Ok(axe(&[(Enchant::Leeching, 5), (Enchant::Cruel, 20)]))
        );
        // What is not an enchant at all is an error, as anything else
        // malformed is, and says where.
        for bad in [
            " leeching",
            " leeching:",
            " leeching:x",
            " leeching:-3",
            " leeching:2.5",
            " leeching:5:6",
            " leeching:99999999999",
            " 11",
            " leeching:5 junk",
        ] {
            let err = parse_item("worn", &line(bad)).expect_err(bad);
            assert!(err.starts_with("worn: "), "{err:?}");
        }
        // What is well made but cannot be on it is passed over, and the axe
        // is kept: a key no enchant has, one that cannot sit on an axe, and
        // the same one twice, of which the first stands.
        for (strange, kept) in [
            (" nosuch:5", &[][..]),
            (" :5", &[]),
            (" LEECHING:5", &[]),
            (" thorns:50 leeching:5", &[(Enchant::Leeching, 5)]),
            (" leeching:5 leeching:8", &[(Enchant::Leeching, 5)]),
            (" mending:20 cruel:20", &[(Enchant::Cruel, 20)]),
        ] {
            assert_eq!(
                parse_item("worn", &line(strange)),
                Ok(axe(kept)),
                "{strange}"
            );
        }
        // A power is held to what the game could make: at least 1 and no
        // more than the kind's cap.
        assert_eq!(
            parse_item("worn", &line(" leeching:0 cruel:4000000000")),
            Ok(axe(&[
                (Enchant::Leeching, 1),
                (Enchant::Cruel, Enchant::Cruel.cap())
            ]))
        );
        // An enchant word after the bar is part of the name, not an enchant.
        let named = parse_item("worn", "12 3 4 1 0 0 0 0 0 weapon axe 6 9 | Axe cruel:20").unwrap();
        assert!(named.enchants.is_empty());
        assert_eq!(named.name, "Axe cruel:20");
        // A whole file with a bad one is refused, saying where.
        let good = sample(Class::Barbarian).to_text();
        let at = good.find("\nworn = ").unwrap() + 1;
        let end = at + good[at..].find(" |").unwrap();
        let bad = format!("{} leeching:x{}", &good[..end], &good[end..]);
        let err = Save::parse(&bad).expect_err(&bad);
        assert!(err.contains("worn"), "{err}");
        // A strange one in a whole file loses nothing else.
        let strange = format!("{} nosuch:9{}", &good[..end], &good[end..]);
        assert_eq!(Save::parse(&strange), Save::parse(&good));
    }

    #[test]
    fn what_were_enchants_once_come_back_as_modifiers_of_the_same_power() {
        use Modifier::*;
        let read = |kind: &str, words: &str| {
            let line = format!("31 4 9 3 0 2 0 1 4 {kind}{words} | Runed Thing of Gilt");
            let it = parse_item("worn", &line).expect(words);
            let again = parse_item("worn", &item_text(&it));
            assert_eq!(again.as_ref(), Ok(&it), "it is kept from then on");
            let enchants: Vec<_> = it.enchants.iter().map(|e| (e.kind, e.power)).collect();
            let modifiers: Vec<_> = it.modifiers.iter().map(|m| (m.kind, m.power)).collect();
            (enchants, modifiers)
        };
        let axe = "weapon greataxe 30 44";
        assert_eq!(
            read(axe, " runed:5 cruel:22 sundering:30 magic-on-hit:3"),
            (
                vec![(Enchant::Cruel, 22)],
                vec![(Impact, 30), (MagicOnHit, 8)]
            )
        );
        assert_eq!(read("weapon bow 3 5", " runed:4").1, [(MagicOnHit, 4)]);
        for jewel in ["amulet", "ring", "trinket"] {
            assert_eq!(
                read(jewel, " gilded:20 scholar:9 mending:25").1,
                [(Coin, 20), (Learning, 9), (Potions, 25)]
            );
        }
        assert_eq!(
            read("offhand focus 0", " mending:25 scholar:9").1,
            [(Potions, 25), (Learning, 9)]
        );
        let worn = |slot: Slot, words| read(&format!("armour {} 3", slot.index()), words).1;
        assert_eq!(worn(Slot::Head, " scholar:9"), [(Learning, 9)]);
        assert_eq!(worn(Slot::Waist, " mending:25"), [(Potions, 25)]);
        for slot in [Slot::Legs, Slot::Feet] {
            assert_eq!(worn(slot, " muffled:30"), [(Quiet, 30)]);
        }
        assert_eq!(
            read(&format!("armour {} 3", Slot::Hands.index()), " ironhand:9").1,
            [(BareHands, 9)]
        );
        assert_eq!(read("back cloak 4", " muffled:30").1, [(Quiet, 30)]);
    }

    #[test]
    fn modifiers_come_back_and_a_strange_one_is_passed_over() {
        use Modifier::*;
        let axe = |modifiers: &[(Modifier, u32)]| Item {
            modifiers: modifiers
                .iter()
                .map(|&(kind, power)| Modification { kind, power })
                .collect(),
            ..enchanted(31, GREATAXE, &[(Enchant::Cruel, 22)])
        };
        let line = |words: &str| {
            format!(
                "31 4 9 3 0 2 0 1 4 weapon greataxe 30 44{words} | Leeching Greataxe of Cruelty"
            )
        };
        // After the enchants, each by its key.
        let two = axe(&[(MeleeDamage, 2), (MagicOnHit, 3)]);
        assert_eq!(
            item_text(&two),
            line(" cruel:22 melee-damage:2 magic-on-hit:3")
        );
        assert_eq!(parse_item("worn", &item_text(&two)), Ok(two));
        // Every modifier an item lists comes back from a ring or whatever
        // else it may sit on, all but the one that is its bonuses.
        let mut back = 0;
        for m in Modifier::ALL {
            for kind in [
                GREATAXE,
                ItemKind::Trinket,
                ItemKind::Ring,
                ItemKind::OffHand {
                    kind: OffHandKind::Focus,
                    armour: 0,
                },
                ItemKind::Armour {
                    slot: Slot::Hands,
                    armour: 3,
                },
                ItemKind::Armour {
                    slot: Slot::Feet,
                    armour: 3,
                },
                ItemKind::Armour {
                    slot: Slot::Chest,
                    armour: 3,
                },
            ] {
                if m != AllAttributes && m.fits(&kind) {
                    let mut it = enchanted(32, kind, &[]);
                    let power = m.def().range.1;
                    it.modifiers = vec![Modification { kind: m, power }];
                    assert_eq!(parse_item("pack", &item_text(&it)), Ok(it));
                    back |= 1 << m as u32;
                }
            }
        }
        assert_eq!(u32::count_ones(back) as usize, Modifier::ALL.len() - 1);
        // What cannot be on it is passed over and the axe kept: a key no
        // modifier has, one that has no place on an axe, the one that is
        // never listed, and the same one twice, of which the first stands.
        for (strange, kept) in [
            (" cruel:22 nosuch:5", &[][..]),
            (" cruel:22 spell-power:4", &[]),
            (" cruel:22 all-attributes:3", &[]),
            (
                " cruel:22 melee-damage:2 melee-damage:1",
                &[(MeleeDamage, 2)],
            ),
        ] {
            let read = parse_item("worn", &line(strange));
            assert_eq!(read, Ok(axe(kept)), "{strange}");
        }
        // A power is held to at least 1 and no more than the cap.
        assert_eq!(
            parse_item(
                "worn",
                &line(" cruel:22 melee-damage:4000000000 attack-speed:0")
            ),
            Ok(axe(&[
                (MeleeDamage, MeleeDamage.def().cap),
                (AttackSpeed, 1)
            ]))
        );
    }

    #[test]
    fn a_name_cannot_break_the_file() {
        let mut save = sample(Class::Ranger);
        save.character.name = "Senna\nversion = 99\r\n".to_string();
        let back = Save::parse(&save.to_text()).unwrap();
        assert_eq!(back.character.name, "Senna version = 99");
    }

    #[test]
    fn the_map_packs_into_digits_and_back() {
        for count in [0usize, 1, 3, 4, 5, 8, 35, 64, 1000] {
            let bits: Vec<bool> = (0..count).map(|i| (i * 7 + i / 3) % 5 < 2).collect();
            let text = bits_text(&bits);
            assert_eq!(text.len(), count.div_ceil(4));
            assert_eq!(parse_bits("m", &text, count), Ok(bits));
        }
        assert_eq!(bits_text(&[true, false, false, false, true]), "88");
        assert!(parse_bits("m", "8", 5).is_err(), "too few digits");
        assert!(parse_bits("m", "zz", 8).is_err());
    }

    #[test]
    fn what_is_not_a_save_is_refused_and_says_why() {
        let good = sample(Class::Barbarian).to_text();
        assert!(Save::parse(&good).is_ok());
        for (bad, why) in [
            (String::new(), "version"),
            ("fps_cap = vsync\nvolume = 100\n".to_string(), "version"),
            (
                good.replace("version = 1", "version = 2"),
                "another version",
            ),
            (good.replace("class = barbarian", "class = bard"), "class"),
            (good.replace("\nseed = ", "\nsead = "), "seed"),
            (good.replace("\nhealth = ", "\nhealth = NaN #"), "health"),
            (good.replace("\nplace = floor", "\nplace = moon"), "place"),
            (good.replace("\nchests = 101", "\nchests = 1x1"), "chests"),
            (good.replace("\nworn = 8 ", "\nworn = 80 "), "worn"),
            (good.replace("\ndeeds = 2", ""), "deeds"),
        ] {
            let err = Save::parse(&bad).expect_err(&bad);
            assert!(err.contains(why), "{err:?} should speak of {why}");
        }
        // Lines it does not know are passed over, as in the settings file.
        let padded = format!("colour = mauve\n{good}\n  # a note\nnonsense\n");
        assert_eq!(Save::parse(&padded), Save::parse(&good));
    }

    #[test]
    fn a_saves_summary_says_who_and_where() {
        let save = sample(Class::Mage);
        let s = save.summary(SaveId("mage-1".to_string()));
        assert_eq!(s.id, SaveId("mage-1".to_string()));
        assert_eq!(s.name, save.character.name);
        assert_eq!((s.class, s.level), (Class::Mage, 6));
        assert_eq!(s.at, Where::Floor { depth: 8 });
        assert_eq!((s.currency, s.kills), (1234, 41));
        assert_eq!(s.saved_at, 1_800_000_123);
        let in_town = Save {
            spot: Spot::Town {
                leads_to: 11,
                stock: Stock::default(),
                jewels: None,
                contraband: None,
                back: None,
            },
            ..save
        };
        assert_eq!(
            in_town.summary(SaveId("x".to_string())).at,
            Where::Town { leads_to: 11 }
        );
    }

    #[test]
    fn a_floors_fingerprint_tells_floors_apart_and_ignores_what_is_found() {
        let floor = |seed, depth| crate::run::Run::at_depth(seed, depth).generate_floor();
        let a = fingerprint(&floor(5, 1));
        assert_eq!(a, fingerprint(&floor(5, 1)));
        assert_ne!(a, fingerprint(&floor(6, 1)));
        assert_ne!(a, fingerprint(&floor(5, 2)));
        // It names the floor as made: a found door changes it, which is why
        // a save takes it from the floor made afresh.
        let mut found = (1..50)
            .map(|seed| floor(seed, 3))
            .find(|f| !f.secret_doors().is_empty())
            .expect("some floor has a secret door");
        let before = fingerprint(&found);
        let (x, y) = found.secret_doors()[0];
        found.reveal_secret_door(x, y);
        assert_ne!(before, fingerprint(&found));
    }

    #[test]
    fn every_consumable_comes_back_written_as_it_always_was() {
        let written = [
            "health 40",
            "mana 40",
            "sight",
            "waystone",
            "smoke",
            "venom",
            "tonic",
            "frost",
            "oil",
            "candle",
            "chart",
        ];
        for (what, words) in Consumable::KINDS.into_iter().zip(written) {
            let it = Item {
                id: ItemId(7),
                name: "Thing".to_string(),
                rarity: Rarity::Common,
                kind: ItemKind::Consumable(what.with_amount(40)),
                bonuses: Attributes::ZERO,
                item_level: 2,
                enchants: Vec::new(),
                modifiers: Vec::new(),
            };
            let text = item_text(&it);
            assert_eq!(text, format!("7 0 2 0 0 0 0 0 0 {words} | Thing"));
            assert_eq!(parse_item("item", &text), Ok(it), "{text}");
        }
        assert_eq!(Consumable::KINDS.len(), written.len());
    }
}
