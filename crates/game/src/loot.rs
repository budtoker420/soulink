//! What drops: the items an enemy leaves behind or a chest holds, and the
//! kit a character starts a run with. Pure logic, no graphics.
//!
//! Every roll takes its randomness from the [`Rng`] it is given and its ids
//! from the run's [`ItemIds`], so the same seed gives the same loot.
//!
//! An item is built the way spec 4.5 describes: a base type (a kind of
//! weapon, off-hand piece, back piece, armour slot, jewel or consumable), a
//! rarity tier
//! and rolled bonus properties, all scaled by the floor depth it was found
//! on. The numbers are chosen against the enemies in `combat`:
//!
//! - **Damage.** Each kind of weapon deals a set amount of damage per second
//!   of its own attack time, so a slow greataxe hits about twice as hard as
//!   a quick sword and the two are level over a fight; the bow deals about a
//!   quarter less, for fighting from range. A common sword, axe, mace, bow,
//!   staff or wand fells an ordinary first-floor skeleton in four to eight
//!   blows before the attributes (a greataxe in three or four). Damage grows
//!   10% a floor and each rarity tier adds about 15%: slower than enemy
//!   health grows, so a player keeps level only with rarer finds, attribute
//!   points and perks together. Armour on gear grows as enemy damage does.
//! - **How much.** An ordinary enemy drops something one time in five on
//!   the first floor, an elite most times, a chest always one item, a secret
//!   chest one and sometimes two or three, a sub-boss two or three and a
//!   boss four to six, each of those three led by a piece of gear. Deeper
//!   floors hold more enemies, so each one's gear thins to match while its
//!   potions do not. A first floor pays out about two and a half health
//!   potions and twelve pieces of gear in all (eleven for the Mage, whose
//!   mana potions take the place of some), most of them from its nine or so
//!   chests: about five in ordinary rooms and two in each of its two secret
//!   rooms, where an elite is sometimes sealed in too. A smashed barrel, crate
//!   or urn holds one item about one time in twenty-two at any depth, so a
//!   floor's fifty or so add about one health potion and one piece of gear.
//! - **Rarity.** Each source has a luck factor (breakable < ordinary enemy <
//!   elite < chest < secret chest < sub-boss < boss), raised a little by
//!   depth. Luck lifts the odds of every tier above common, the higher tiers
//!   most. A sub-boss's lead piece is never below uncommon and a boss's
//!   never below rare, so the best gear comes from them. Legendaries are all
//!   but unseen from ordinary enemies, about one piece in fifty from the
//!   first layer's boss, and nearer one in twelve from a boss deep down.
//! - **What kind of item.** Gear leans towards the class: most weapons and
//!   off-hand pieces are ones the class fights with, most of what is made
//!   for the back is what the class wears there (a quiver or a cloak for
//!   the Ranger, a cloak for the others), and every piece's first bonus is
//!   on an attribute the class leans on. The Ranger's bow takes both hands,
//!   so most of what would have been an off-hand piece is made for the back
//!   instead. Health potions are the
//!   only healing, sized to restore about a quarter to a third of a starting
//!   character's health on the first floor; mana potions turn up mostly for
//!   the Mage; sight elixirs are uncommon; a waystone, which opens a
//!   portal to town and back, turns up about once every two or three
//!   floors, from chests and enemies but never from a breakable.
//! - **Lights.** A torch turns up now and then in a chest or a smashed
//!   barrel, crate or urn, about one every floor or two; a lantern comes
//!   only from a chest or a layer's boss, about once a layer of five
//!   floors. Each is drawn for after the rest of what a source holds, so
//!   it never takes another item's place.
//! - **Enchants.** A rare piece carries one, an epic two, a legendary three
//!   ([`enchants::count`]), all different and all of kinds its own kind may
//!   carry ([`enchants::pool`]). Each leans towards what suits the class as
//!   weapons do: most of the time it is one the class gets something from,
//!   otherwise any. An enchanted piece is named for what it does in place
//!   of a dark word: "Leeching Greataxe", "Barbed Hauberk of the Reaver". The
//!   kit a run starts with, potions, trophies, torches and lanterns carry
//!   none.

use crate::{
    combat::{self, EnemyKind},
    enchants::{self, Enchant, Enchantment},
    items::{
        Attribute, Attributes, BackKind, Character, Class, Consumable, Item, ItemIds, ItemKind,
        LightSource, OffHandKind, Place, Rarity, Slot, WeaponKind,
    },
    rng::Rng,
};

/// Where loot comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    /// A slain enemy.
    Enemy { kind: EnemyKind, elite: bool },
    /// A chest. `secret` chests stand in secret rooms and pay out best.
    Chest { secret: bool },
    /// A barrel, a crate or an urn, smashed open. There are many on a
    /// floor, so most hold nothing and none more than one item.
    Breakable,
}

/// Rolls what `source` yields on a floor at `depth` (1 is the first floor),
/// for a character of `class`.
///
/// What callers may rely on:
/// - a chest, a sub-boss and a boss always yield at least one item;
/// - an ordinary enemy often yields nothing;
/// - never more than [`MAX_DROP`] items;
/// - every item has a fresh id from `ids` and `item_level == depth`, but a
///   torch or a lantern, a plain tool of the first floor's level wherever
///   it is found.
pub fn roll(
    source: Source,
    depth: u32,
    class: Class,
    rng: &mut Rng,
    ids: &mut ItemIds,
) -> Vec<Item> {
    let odds = Odds::of(source, class, depth);
    let count = drop_count(source, odds.total() / 100.0, rng);
    let luck = luck(source);
    let mut smith = Smith::new(rng, ids, class, depth);
    let mut items: Vec<Item> = (0..count)
        .map(|i| {
            // The sources that are a fight or a find in themselves always
            // lead with a piece of gear worth comparing, and a sub-boss's or
            // boss's is never below its floor.
            if i == 0 && promises_gear(source) {
                let rarity = smith.rarity_at_least(luck, lead_floor(source));
                return smith.gear(rarity);
            }
            match smith.rng.weighted(&odds.weights()) {
                1 => smith.waystone(),
                2 => smith.health_potion(),
                3 => smith.mana_potion(),
                4 => smith.sight_elixir(),
                _ => {
                    let rarity = smith.rarity(luck);
                    smith.gear(rarity)
                }
            }
        })
        .collect();
    // A light is drawn for last, so everything else a source gives comes
    // out as it did before torches and lanterns were found. It comes on top
    // of the rest where there is room: a breakable that held nothing, any
    // chest, a boss that left fewer than the most.
    if let Some(which) = smith.light_find(source)
        && items.len() < room(source)
    {
        items.push(smith.light(which));
    }
    items
}

/// The most items `source` holds with a light found among them: one for a
/// breakable, as ever, else [`MAX_DROP`].
fn room(source: Source) -> usize {
    match source {
        Source::Breakable => 1,
        _ => MAX_DROP,
    }
}

/// The chance a source holds a torch, and the chance it holds a lantern,
/// beside whatever else it gives. A floor's breakables and chests come to
/// about a torch every floor or two; a lantern comes only from a chest or
/// a layer's boss, about once a layer of five floors (see
/// `a_torch_turns_up_every_floor_or_two_and_a_lantern_about_once_a_layer`).
/// Enemies but the boss carry neither.
fn light_odds(source: Source) -> (f32, f32) {
    match source {
        Source::Breakable => (TORCH_BREAKABLE, 0.0),
        Source::Chest { secret: false } => (TORCH_CHEST, LANTERN_CHEST),
        Source::Chest { secret: true } => (TORCH_CHEST, LANTERN_SECRET),
        Source::Enemy {
            kind: EnemyKind::Lord,
            ..
        } => (0.0, LANTERN_BOSS),
        Source::Enemy { .. } => (0.0, 0.0),
    }
}

/// A torch's chance in a breakable that held nothing else, and in a chest.
const TORCH_BREAKABLE: f32 = 0.006;
const TORCH_CHEST: f32 = 0.04;
/// A lantern's chance in a chest, a secret chest and a layer's boss.
const LANTERN_CHEST: f32 = 0.01;
const LANTERN_SECRET: f32 = 0.02;
const LANTERN_BOSS: f32 = 0.15;

/// The most items one [`roll`] gives.
pub const MAX_DROP: usize = 6;

/// The chance an ordinary (not elite) enemy on the first floor drops
/// anything at all.
const ENEMY_DROP_CHANCE: f32 = 0.2;
/// The chance an elite on the first floor drops anything at all.
const ELITE_DROP_CHANCE: f32 = 0.8;
/// The chance a breakable holds anything at all, at any depth. A floor
/// holds about fifty, so together they give about one health potion and
/// one piece of gear (see [`Odds::of`]).
const BREAKABLE_DROP_CHANCE: f32 = 0.045;

/// How many items `source` yields: a sure number, then a chain of chances
/// for one more, each tried only if the one before came off. `thinning`
/// scales an ordinary enemy's first chance (see [`Odds::of`]).
fn drop_count(source: Source, thinning: f32, rng: &mut Rng) -> usize {
    let (sure, first, more): (usize, f32, &[f32]) = match source {
        // A boss ends a layer of five floors, so it pays the most.
        Source::Enemy {
            kind: EnemyKind::Lord,
            ..
        } => (4, 0.5, &[0.2]),
        Source::Enemy {
            kind: EnemyKind::Brute,
            ..
        } => (2, 0.5, &[]),
        Source::Enemy { elite: true, .. } => (0, ELITE_DROP_CHANCE * thinning, &[0.2]),
        Source::Enemy { .. } => (0, ENEMY_DROP_CHANCE * thinning, &[]),
        // Floors hold several chests each (about five ordinary ones at any
        // depth, and two in every secret room: four on the first four
        // floors, rising to eight from the ninth), so a chest gives one item
        // and a secret one sometimes more.
        Source::Chest { secret: false } => (1, 0.0, &[]),
        Source::Chest { secret: true } => (1, 0.35, &[0.1]),
        // Many stand on a floor, so one seldom holds anything, never more
        // than one item, and its odds do not thin with depth: the number of
        // breakables does not grow.
        Source::Breakable => (0, BREAKABLE_DROP_CHANCE, &[]),
    };
    let mut n = sure;
    for p in std::iter::once(first).chain(more.iter().copied()) {
        if !rng.chance(p) {
            break;
        }
        n += 1;
    }
    n.min(MAX_DROP)
}

/// Whether the first item from `source` is always gear: the secret chest,
/// the sub-boss and the boss.
fn promises_gear(source: Source) -> bool {
    match source {
        Source::Enemy { kind, .. } => kind.is_boss_tier(),
        Source::Chest { secret } => secret,
        Source::Breakable => false,
    }
}

/// The lowest rarity the first item from `source` can be: uncommon from a
/// sub-boss, rare from a boss, else any.
fn lead_floor(source: Source) -> Rarity {
    match source {
        Source::Enemy {
            kind: EnemyKind::Brute,
            ..
        } => Rarity::Uncommon,
        Source::Enemy {
            kind: EnemyKind::Lord,
            ..
        } => Rarity::Rare,
        _ => Rarity::Common,
    }
}

/// How lucky a source's rarity rolls are, before depth: 1 for an ordinary
/// enemy. See [`Smith::rarity`]. The sub-boss and the boss are the best
/// sources in the game, ahead of the secret chest. The secret chest is as
/// lucky as it can be while a sub-boss still clearly beats it (see
/// `the_best_gear_comes_from_bosses`) and it still gives under one
/// legendary in twenty however deep (see `legendaries_stay_a_real_event`).
fn luck(source: Source) -> f32 {
    match source {
        Source::Enemy { kind, elite } => {
            let base = match kind {
                EnemyKind::Skeleton | EnemyKind::Ghoul => 1.0,
                EnemyKind::Brute => 4.0,
                EnemyKind::Lord => 5.0,
            };
            if elite { base * 1.6 } else { base }
        }
        Source::Chest { secret: false } => 1.9,
        Source::Chest { secret: true } => 3.4,
        Source::Breakable => 0.7,
    }
}

/// How many times as many ordinary enemies a floor at `depth` holds as the
/// first floor does. The dungeon packs rooms with 25 enemies per thousand
/// tiles on the first floor and 2 more per floor down, up to 60 floors
/// down; floors stay the same size.
fn crowding(depth: u32) -> f32 {
    (25.0 + 2.0 * depth.max(1).saturating_sub(1).min(60) as f32) / 25.0
}

/// The weights for what one item from a source is: gear or one of the
/// four consumables.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Odds {
    gear: f32,
    waystone: f32,
    health: f32,
    mana: f32,
    sight: f32,
}

impl Odds {
    /// For a first-floor source the weights add up to 100. Deeper floors
    /// hold more ordinary enemies, so each one's share of gear and of
    /// waystones thins to match and a floor's worth of enemies pays about
    /// the same of both at any depth; their potions do not thin, since more
    /// enemies hurt more.
    fn of(source: Source, class: Class, depth: u32) -> Self {
        // Per hundred items: (health, sight, waystone, mana for a Mage, mana
        // for anyone else), and gear the rest. Only magic weapons spend mana
        // for now, so mana potions are mostly the Mage's, and they take the
        // place of gear rather than of health potions. A waystone is a find:
        // about one every two or three floors, a little likelier from what
        // is harder to reach or to fell, and never from a breakable.
        let (health, sight, waystone, mage_mana, other_mana) = match source {
            Source::Enemy { kind, .. } if kind.is_boss_tier() => {
                (14.0, 3.0, WAYSTONE_BOSS, 8.0, 2.0)
            }
            Source::Enemy { elite: true, .. } => (24.0, 5.0, WAYSTONE_ELITE, 15.0, 3.0),
            Source::Enemy { .. } => (28.0, 4.0, WAYSTONE_ENEMY, 20.0, 3.0),
            Source::Chest { secret: false } => (18.0, 5.0, WAYSTONE_CHEST, 14.0, 3.0),
            Source::Chest { secret: true } => (12.0, 8.0, WAYSTONE_SECRET, 8.0, 2.0),
            // Health potions and gear about evenly: what little a floor's
            // breakables hold is about one of each.
            Source::Breakable => (44.0, 4.0, 0.0, 12.0, 4.0),
        };
        let mana = if class == Class::Mage {
            mage_mana
        } else {
            other_mana
        };
        let thin = match source {
            Source::Enemy { kind, .. } if !kind.is_boss_tier() => crowding(depth),
            _ => 1.0,
        };
        Self {
            gear: (100.0 - health - sight - mana - waystone) / thin,
            waystone: waystone / thin,
            health,
            mana,
            sight,
        }
    }

    /// The sum of the weights: 100, or less where gear has thinned.
    fn total(&self) -> f32 {
        self.gear + self.waystone + self.health + self.mana + self.sight
    }

    /// In the order [`roll`] reads them: gear, waystone, health, mana,
    /// sight. The waystone sits next to gear, whose place it takes, so
    /// the odds of the potions fall where they did before it came in.
    fn weights(&self) -> [f32; 5] {
        [self.gear, self.waystone, self.health, self.mana, self.sight]
    }
}

/// A waystone's weight among a hundred items from an ordinary enemy (thinned
/// with depth as its gear is), an elite, a sub-boss or boss, a chest and a
/// secret chest. With a floor's chests opened and its enemies fought, they
/// come to about one waystone every two or three floors at any depth (see
/// `a_waystone_turns_up_every_two_or_three_floors`).
const WAYSTONE_ENEMY: f32 = 1.5;
const WAYSTONE_ELITE: f32 = 3.0;
const WAYSTONE_BOSS: f32 = 4.0;
const WAYSTONE_CHEST: f32 = 2.0;
const WAYSTONE_SECRET: f32 = 6.0;

// ---- scaling ----------------------------------------------------------------

/// Weapon damage grows by this much per floor. With rarer finds, attribute
/// points and perks on top, a player who keeps up hits harder by about as
/// much as enemy health grows ([`combat::HEALTH_DEPTH`]).
const DEPTH_SCALING: f32 = 0.10;
/// Bonuses grow by this much per floor.
const BONUS_SCALING: f32 = 0.12;
/// Rarity luck grows by this much per floor...
const LUCK_PER_DEPTH: f32 = 0.05;
/// ...up to this many times its first-floor value.
const LUCK_DEPTH_CAP: f32 = 3.0;

/// How much harder weapons hit at `depth` than on the first floor.
fn depth_scale(depth: u32) -> f32 {
    1.0 + DEPTH_SCALING * depth.max(1).saturating_sub(1) as f32
}

/// How much more armour gear carries at `depth` than on the first floor: as
/// much more as enemies hit there ([`combat::DAMAGE_DEPTH`]), so a kit that
/// keeps pace turns the same share of their blows.
fn armour_scale(depth: u32) -> f32 {
    1.0 + combat::DAMAGE_DEPTH * depth.max(1).saturating_sub(1) as f32
}

/// Health potions grow by this much per floor: as what an enemy's blow
/// takes after the armour of a kit that keeps pace, so a potion mends
/// about as many blows at any depth.
const HEALTH_POTION_DEPTH: f32 = 0.3;

/// Damage per second of attack time of a common weapon on the first floor,
/// at the middle of its range. Two-handers get a little extra for giving up
/// the off-hand; the bow about a quarter less than a sword, for fighting
/// from range; magic a little more for costing mana.
fn damage_per_second(kind: WeaponKind) -> f32 {
    match kind {
        WeaponKind::Sword | WeaponKind::Axe | WeaponKind::Mace => 18.0,
        WeaponKind::Greataxe => 19.0,
        WeaponKind::Bow => 13.0,
        WeaponKind::Staff => 17.0,
        WeaponKind::Wand => 19.0,
    }
}

/// Seconds from one attack with `kind` to the next, as combat swings it.
fn attack_time(kind: WeaponKind) -> f32 {
    let w = combat::Weapon::of(kind, 1.0);
    w.windup + w.recover
}

/// How much harder each rarity tier hits than a common.
fn rarity_damage(rarity: Rarity) -> f32 {
    [1.0, 1.15, 1.3, 1.5, 1.75][rarity as usize]
}

/// How much more armour each rarity tier gives than a common.
fn rarity_armour(rarity: Rarity) -> f32 {
    [1.0, 1.2, 1.4, 1.65, 1.95][rarity as usize]
}

/// The middle of the damage range of a weapon of `kind` and `rarity` at
/// `depth`, before its own roll.
pub(crate) fn weapon_mid(kind: WeaponKind, rarity: Rarity, depth: u32) -> f32 {
    damage_per_second(kind) * attack_time(kind) * depth_scale(depth) * rarity_damage(rarity)
}

/// A whole-number damage range whose middle is `mid` (to the nearest half),
/// spreading a quarter of `mid` either side.
fn damage_range(mid: f32) -> (u32, u32) {
    let sum = (mid * 2.0).round().max(2.0) as u32;
    let half = (mid * 0.25).round().max(1.0) as u32;
    let min = (sum / 2).saturating_sub(half).max(1);
    (min, sum - min)
}

/// Armour of a common piece in `slot` on the first floor.
fn base_armour(slot: Slot) -> f32 {
    match slot {
        Slot::Head => 4.0,
        Slot::Shoulders => 3.0,
        Slot::Chest => 8.0,
        Slot::Hands => 2.0,
        Slot::Waist => 2.0,
        Slot::Legs => 5.0,
        _ => 3.0,
    }
}

/// Armour of a common shield on the first floor.
const SHIELD_ARMOUR: f32 = 6.0;
/// Armour of a common cloak on the first floor: cloth, as little as a belt.
const CLOAK_ARMOUR: f32 = 2.0;

/// Health restored by a first-floor health potion: about a quarter of a
/// starting Barbarian's health, a third of a Ranger's.
const HEALTH_POTION: f32 = 45.0;
/// Mana restored by a first-floor mana potion: about two fifths of a
/// starting Mage's.
const MANA_POTION: f32 = 35.0;

/// A potion's strength at `depth`: `base`, grown by `per_floor` for every
/// floor down, rounded to a multiple of five.
fn potion_amount(base: f32, per_floor: f32, depth: u32) -> u32 {
    let grown = 1.0 + per_floor * depth.max(1).saturating_sub(1) as f32;
    ((base * grown / 5.0).round() * 5.0) as u32
}

/// The word naming a potion's size at `depth`: "Minor " on the first
/// floors, then none, then "Greater ", then "Superior ".
fn potion_size(depth: u32) -> &'static str {
    match depth {
        0..=3 => "Minor ",
        4..=9 => "",
        10..=19 => "Greater ",
        _ => "Superior ",
    }
}

// ---- the smith ----------------------------------------------------------------

/// Every kind of weapon.
pub const WEAPONS: [WeaponKind; 7] = [
    WeaponKind::Sword,
    WeaponKind::Axe,
    WeaponKind::Mace,
    WeaponKind::Greataxe,
    WeaponKind::Bow,
    WeaponKind::Staff,
    WeaponKind::Wand,
];

/// The weapons `class` fights with. The Ranger uses bows only (spec 4.6).
fn class_weapons(class: Class) -> &'static [WeaponKind] {
    match class {
        Class::Barbarian => &[
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Greataxe,
        ],
        Class::Ranger => &[WeaponKind::Bow],
        Class::Mage => &[WeaponKind::Staff, WeaponKind::Wand],
    }
}

/// The off-hand piece that goes with `class`'s weapons. The Ranger has
/// none: a bow takes both hands.
pub(crate) fn class_off_hand(class: Class) -> Option<OffHandKind> {
    match class {
        Class::Barbarian => Some(OffHandKind::Shield),
        Class::Ranger => None,
        Class::Mage => Some(OffHandKind::Focus),
    }
}

/// What `class` wears on its back. Anyone may wear a cloak; the quiver is
/// the Ranger's.
pub(crate) fn class_backs(class: Class) -> &'static [BackKind] {
    match class {
        Class::Ranger => &[BackKind::Quiver, BackKind::Cloak],
        Class::Barbarian | Class::Mage => &[BackKind::Cloak],
    }
}

/// The weapon `class` starts a run with.
fn starter_weapon_kind(class: Class) -> WeaponKind {
    match class {
        Class::Barbarian => WeaponKind::Axe,
        Class::Ranger => WeaponKind::Bow,
        Class::Mage => WeaponKind::Wand,
    }
}

/// The off-hand pieces gear is rolled from. A torch is not among them: it
/// is a plain tool, made by [`Smith::torch`].
const ROLLED_OFF_HANDS: [OffHandKind; 2] = [OffHandKind::Shield, OffHandKind::Focus];

/// The chance a weapon, an off-hand piece or a piece for the back is one
/// the class uses.
const CLASS_LEAN: f32 = 0.8;

/// Weights for what kind of gear a piece is: weapon, off-hand, armour,
/// amulet, ring, trinket, back. The back counts for about as much as any
/// one of the seven armour slots.
const GEAR_WEIGHTS: [f32; 7] = [24.0, 8.0, 48.0, 6.0, 9.0, 5.0, 7.0];

/// Rarity weights before luck, common first. Luck multiplies tier `i` by
/// `luck^i`, so legendaries, tiny at a luck of 1, gain on every other tier
/// as luck grows: a real event from a deep boss, all but unseen from an
/// ordinary enemy.
const RARITY_BASE: [f32; 5] = [100.0, 35.0, 10.0, 2.5, 0.02];

/// Name words for common items.
const PLAIN_WORDS: [&str; 6] = ["Rusted", "Tarnished", "Worn", "Chipped", "Mouldy", "Dented"];
/// Name words for uncommon and better.
const DARK_WORDS: [&str; 12] = [
    "Grim", "Bone", "Ashen", "Wraith", "Hollow", "Blighted", "Gloom", "Grave", "Cinder", "Dread",
    "Bleak", "Raven",
];
/// Name endings for epics and legendaries.
const SUFFIXES: [&str; 7] = [
    "of Embers",
    "of the Crypt",
    "of Dread",
    "of the Pale King",
    "of Ruin",
    "of Ash",
    "of Lost Souls",
];

/// The longest name the smith gives, in characters.
pub const NAME_MAX: usize = 37;

fn weapon_names(kind: WeaponKind) -> &'static [&'static str] {
    match kind {
        WeaponKind::Sword => &["Blade", "Sword", "Falchion"],
        WeaponKind::Axe => &["Hatchet", "Axe", "Cleaver"],
        WeaponKind::Mace => &["Mace", "Morningstar", "Flail"],
        // Not "Reaver": that word is an enchant's now, and a greataxe
        // called one would seem to carry it.
        WeaponKind::Greataxe => &["Greataxe", "Executioner", "Bardiche"],
        WeaponKind::Bow => &["Longbow", "Bow", "Recurve"],
        WeaponKind::Staff => &["Staff", "Stave", "Crook"],
        WeaponKind::Wand => &["Wand", "Rod", "Sceptre"],
    }
}

fn off_hand_names(kind: OffHandKind) -> &'static [&'static str] {
    match kind {
        OffHandKind::Shield => &["Shield", "Buckler", "Pavise"],
        OffHandKind::Focus => &["Skull", "Tome", "Orb", "Grimoire"],
        OffHandKind::Torch => &["Torch"],
    }
}

fn back_names(kind: BackKind) -> &'static [&'static str] {
    match kind {
        BackKind::Cloak => &["Cloak", "Cape", "Shroud", "Mantle"],
        BackKind::Quiver => &["Quiver", "Arrow Case"],
    }
}

fn armour_names(slot: Slot) -> &'static [&'static str] {
    match slot {
        Slot::Head => &["Helm", "Hood", "Coif", "Crown"],
        Slot::Shoulders => &["Pauldrons", "Mantle", "Spaulders"],
        Slot::Chest => &["Hauberk", "Cuirass", "Robe", "Brigandine", "Jerkin"],
        Slot::Hands => &["Gauntlets", "Gloves", "Grips"],
        Slot::Waist => &["Girdle", "Belt", "Sash"],
        Slot::Legs => &["Greaves", "Leggings", "Tassets"],
        _ => &["Boots", "Sabatons", "Treads"],
    }
}

fn jewel_names(kind: ItemKind) -> &'static [&'static str] {
    match kind {
        ItemKind::Amulet => &["Amulet", "Talisman", "Pendant"],
        ItemKind::Ring => &["Ring", "Band", "Signet"],
        _ => &["Idol", "Charm", "Relic", "Fetish"],
    }
}

/// A torch for the off hand: a plain tool that lights the dark round
/// whoever holds it.
pub fn torch(id: crate::items::ItemId) -> Item {
    tool(
        id,
        "Torch",
        ItemKind::OffHand {
            kind: OffHandKind::Torch,
            armour: 0,
        },
    )
}

/// A lantern for the belt: a plain tool that lights a bit more than a
/// torch and takes no hand.
pub fn lantern(id: crate::items::ItemId) -> Item {
    tool(id, "Lantern", ItemKind::Lantern)
}

/// A common item with no roll, no bonuses and no enchants, of the first
/// floor's level whatever the depth, so it is worth the same everywhere.
fn tool(id: crate::items::ItemId, name: &str, kind: ItemKind) -> Item {
    Item {
        id,
        name: name.to_string(),
        rarity: Rarity::Common,
        kind,
        bonuses: Attributes::ZERO,
        item_level: 1,
        enchants: Vec::new(),
    }
}

/// Makes items for one character's class at one depth: names, rarities,
/// damage, armour and bonuses. Every item takes the next id from `ids`.
pub(crate) struct Smith<'a> {
    pub(crate) rng: &'a mut Rng,
    ids: &'a mut ItemIds,
    class: Class,
    /// The floor depth items are made for; also their item level.
    pub(crate) depth: u32,
}

impl<'a> Smith<'a> {
    pub(crate) fn new(rng: &'a mut Rng, ids: &'a mut ItemIds, class: Class, depth: u32) -> Self {
        Self {
            rng,
            ids,
            class,
            depth,
        }
    }

    /// A rarity, with `luck` (1 for an ordinary enemy) raised by depth.
    pub(crate) fn rarity(&mut self, luck: f32) -> Rarity {
        self.rarity_at_least(luck, Rarity::Common)
    }

    /// A rarity as [`Smith::rarity`] rolls it, but never below `floor`: the
    /// tiers under it are struck out and the rest keep their odds against
    /// each other. One roll, so it stays deterministic for the stream.
    pub(crate) fn rarity_at_least(&mut self, luck: f32, floor: Rarity) -> Rarity {
        let deeper =
            (1.0 + LUCK_PER_DEPTH * self.depth.max(1).saturating_sub(1) as f32).min(LUCK_DEPTH_CAP);
        let mut weights = rarity_weights(luck * deeper);
        weights[..floor as usize].fill(0.0);
        Rarity::ALL[self.rng.weighted(&weights)]
    }

    /// A piece of gear of `rarity`, of any kind, leaning towards the class.
    pub(crate) fn gear(&mut self, rarity: Rarity) -> Item {
        match self.rng.weighted(&GEAR_WEIGHTS) {
            0 => {
                let kind = self.lean(class_weapons(self.class), &WEAPONS);
                self.weapon(kind, rarity)
            }
            1 => match class_off_hand(self.class) {
                Some(own) => {
                    let kind = self.lean(&[own], &ROLLED_OFF_HANDS);
                    self.off_hand(kind, rarity)
                }
                // Both hands are on the bow: mostly something for the back
                // in its place.
                None if self.rng.chance(CLASS_LEAN) => self.back_piece(rarity),
                None => {
                    let kind = *self.rng.pick(&ROLLED_OFF_HANDS);
                    self.off_hand(kind, rarity)
                }
            },
            2 => {
                let slot = *self.rng.pick(&Slot::ARMOUR);
                self.armour(slot, rarity)
            }
            3 => self.jewel(ItemKind::Amulet, rarity),
            4 => self.jewel(ItemKind::Ring, rarity),
            5 => self.jewel(ItemKind::Trinket, rarity),
            _ => self.back_piece(rarity),
        }
    }

    /// Something for the back, leaning towards what the class wears there.
    fn back_piece(&mut self, rarity: Rarity) -> Item {
        let kind = self.lean(class_backs(self.class), &BackKind::ALL);
        self.back(kind, rarity)
    }

    /// One of `own` most of the time, else one of the rest of `all`.
    fn lean<T: Copy + PartialEq>(&mut self, own: &[T], all: &[T]) -> T {
        let others: Vec<T> = all.iter().copied().filter(|k| !own.contains(k)).collect();
        if others.is_empty() || self.rng.chance(CLASS_LEAN) {
            *self.rng.pick(own)
        } else {
            *self.rng.pick(&others)
        }
    }

    /// A weapon of `kind` and `rarity`, its damage rolled a little either
    /// side of the usual for its depth.
    pub(crate) fn weapon(&mut self, kind: WeaponKind, rarity: Rarity) -> Item {
        let mid = weapon_mid(kind, rarity, self.depth) * self.rng.range(0.94, 1.06);
        self.make_weapon(kind, rarity, mid, false)
    }

    /// A plain common weapon with no bonuses and no roll: what a run starts
    /// with.
    fn starter_weapon(&mut self, kind: WeaponKind) -> Item {
        let mid = weapon_mid(kind, Rarity::Common, self.depth);
        self.make_weapon(kind, Rarity::Common, mid, true)
    }

    fn make_weapon(&mut self, kind: WeaponKind, rarity: Rarity, mid: f32, plain: bool) -> Item {
        let (min_damage, max_damage) = damage_range(mid);
        let item = ItemKind::Weapon {
            kind,
            min_damage,
            max_damage,
        };
        self.make(weapon_names(kind), rarity, item, plain)
    }

    /// An off-hand piece. Shields carry armour; a focus carries one more
    /// bonus instead.
    pub(crate) fn off_hand(&mut self, kind: OffHandKind, rarity: Rarity) -> Item {
        let armour = match kind {
            OffHandKind::Shield => self.armour_value(SHIELD_ARMOUR, rarity),
            OffHandKind::Focus | OffHandKind::Torch => 0,
        };
        self.make(
            off_hand_names(kind),
            rarity,
            ItemKind::OffHand { kind, armour },
            false,
        )
    }

    /// A piece for the back. A cloak carries a little armour; a quiver
    /// carries one more bonus instead.
    pub(crate) fn back(&mut self, kind: BackKind, rarity: Rarity) -> Item {
        let armour = match kind {
            BackKind::Cloak => self.armour_value(CLOAK_ARMOUR, rarity),
            BackKind::Quiver => 0,
        };
        self.make(
            back_names(kind),
            rarity,
            ItemKind::Back { kind, armour },
            false,
        )
    }

    /// An armour piece for `slot`, which should be one of [`Slot::ARMOUR`].
    pub(crate) fn armour(&mut self, slot: Slot, rarity: Rarity) -> Item {
        let armour = self.armour_value(base_armour(slot), rarity);
        self.make(
            armour_names(slot),
            rarity,
            ItemKind::Armour { slot, armour },
            false,
        )
    }

    /// A plain common armour piece with no bonuses and no roll, named for
    /// the class where it shows (a Mage starts in a robe).
    fn starter_armour(&mut self, slot: Slot) -> Item {
        let armour = (base_armour(slot) * armour_scale(self.depth)).round() as u32;
        let names: &[&str] = match (slot, self.class) {
            (Slot::Chest, Class::Barbarian) => &["Hauberk"],
            (Slot::Chest, Class::Ranger) => &["Jerkin"],
            (Slot::Chest, Class::Mage) => &["Robe"],
            _ => armour_names(slot),
        };
        self.make(
            names,
            Rarity::Common,
            ItemKind::Armour { slot, armour },
            true,
        )
    }

    /// `base` armour grown by depth and rarity, rolled a little either side.
    fn armour_value(&mut self, base: f32, rarity: Rarity) -> u32 {
        let value = base * armour_scale(self.depth) * rarity_armour(rarity);
        (value * self.rng.range(0.9, 1.1)).round().max(1.0) as u32
    }

    /// An amulet, ring or trinket (`kind` says which). These carry one more
    /// bonus than other gear, having nothing else.
    pub(crate) fn jewel(&mut self, kind: ItemKind, rarity: Rarity) -> Item {
        self.make(jewel_names(kind), rarity, kind, false)
    }

    /// A health potion sized for the depth.
    pub(crate) fn health_potion(&mut self) -> Item {
        let amount = potion_amount(HEALTH_POTION, HEALTH_POTION_DEPTH, self.depth);
        let name = format!("{}Health Potion", potion_size(self.depth));
        self.consumable(name, Consumable::HealthPotion(amount))
    }

    /// A mana potion sized for the depth.
    pub(crate) fn mana_potion(&mut self) -> Item {
        let amount = potion_amount(MANA_POTION, DEPTH_SCALING, self.depth);
        let name = format!("{}Mana Potion", potion_size(self.depth));
        self.consumable(name, Consumable::ManaPotion(amount))
    }

    /// An elixir that shows secret doors for a while.
    pub(crate) fn sight_elixir(&mut self) -> Item {
        self.consumable("Sight Elixir".to_string(), Consumable::SightElixir)
    }

    /// A waystone: set down, it opens a portal to town and back.
    pub(crate) fn waystone(&mut self) -> Item {
        self.consumable("Waystone".to_string(), Consumable::Waystone)
    }

    /// A torch for the off hand (see [`torch`]). Nothing is rolled.
    pub(crate) fn torch(&mut self) -> Item {
        torch(self.ids.next())
    }

    /// A lantern for the belt (see [`lantern`]). Nothing is rolled.
    pub(crate) fn lantern(&mut self) -> Item {
        lantern(self.ids.next())
    }

    /// Which light `source` holds, if any ([`light_odds`]). One draw from
    /// the stream, and none at all from a source that never holds either.
    fn light_find(&mut self, source: Source) -> Option<LightSource> {
        let (torch, lantern) = light_odds(source);
        if torch + lantern <= 0.0 {
            return None;
        }
        let u = self.rng.unit();
        if u < lantern {
            Some(LightSource::Lantern)
        } else if u < lantern + torch {
            Some(LightSource::Torch)
        } else {
            None
        }
    }

    /// The light `which`, made (see [`torch`] and [`lantern`]).
    fn light(&mut self, which: LightSource) -> Item {
        match which {
            LightSource::Torch => self.torch(),
            LightSource::Lantern => self.lantern(),
        }
    }

    fn consumable(&mut self, name: String, what: Consumable) -> Item {
        Item {
            id: self.ids.next(),
            name,
            rarity: Rarity::Common,
            kind: ItemKind::Consumable(what),
            bonuses: Attributes::ZERO,
            item_level: self.depth,
            enchants: Vec::new(),
        }
    }

    /// A new item with a rolled name (from the `base` names) and, unless
    /// `plain`, rolled bonuses.
    fn make(&mut self, base: &[&str], rarity: Rarity, kind: ItemKind, plain: bool) -> Item {
        let id = self.ids.next();
        let base = *self.rng.pick(base);
        let name = match rarity {
            Rarity::Common => format!("{} {base}", self.rng.pick(&PLAIN_WORDS)),
            Rarity::Uncommon | Rarity::Rare => format!("{} {base}", self.rng.pick(&DARK_WORDS)),
            Rarity::Epic | Rarity::Legendary => format!(
                "{} {base} {}",
                self.rng.pick(&DARK_WORDS),
                self.rng.pick(&SUFFIXES)
            ),
        };
        let bonuses = if plain {
            Attributes::ZERO
        } else {
            let only_bonuses = matches!(
                kind,
                ItemKind::Amulet
                    | ItemKind::Ring
                    | ItemKind::Trinket
                    | ItemKind::OffHand { armour: 0, .. }
                    | ItemKind::Back { armour: 0, .. }
            );
            self.bonuses(rarity, only_bonuses)
        };
        // Drawn after everything else, and the name above drawn even when
        // the enchants replace it, so a common or uncommon piece comes out
        // of a stream exactly as it did before there were enchants.
        let enchants = if plain {
            Vec::new()
        } else {
            self.enchants(&kind, rarity)
        };
        let name = enchanted_name(base, &enchants).unwrap_or(name);
        Item {
            id,
            name,
            rarity,
            kind,
            bonuses,
            item_level: self.depth,
            enchants,
        }
    }

    /// As many enchants as `rarity` carries, each of a different kind that
    /// `kind` may carry. Each is one that suits the class [`CLASS_LEAN`] of
    /// the time when any is left that does, otherwise any that is left, so
    /// a kind the class gets nothing from turns up seldom but does turn up.
    /// Its power is rolled for the rarity and the depth.
    fn enchants(&mut self, kind: &ItemKind, rarity: Rarity) -> Vec<Enchantment> {
        let mut left = enchants::pool(kind);
        let mut out = Vec::new();
        for _ in 0..enchants::count(rarity) {
            if left.is_empty() {
                break;
            }
            let suited: Vec<Enchant> = left
                .iter()
                .copied()
                .filter(|e| e.suits(self.class))
                .collect();
            let chosen = if !suited.is_empty() && self.rng.chance(CLASS_LEAN) {
                *self.rng.pick(&suited)
            } else {
                *self.rng.pick(&left)
            };
            left.retain(|&e| e != chosen);
            let power = chosen.power(rarity, self.depth, self.rng.unit());
            out.push(Enchantment {
                kind: chosen,
                power,
            });
        }
        out
    }

    /// Rarity sets how many attributes get a bonus and how big, depth makes
    /// them bigger; the first is always one the class leans on. `extra`
    /// adds one more bonus, for pieces that carry nothing else.
    fn bonuses(&mut self, rarity: Rarity, extra: bool) -> Attributes {
        let (count, lo, hi) = match rarity {
            Rarity::Common => (1, 1, 1),
            Rarity::Uncommon => (2, 1, 2),
            Rarity::Rare => (3, 1, 3),
            Rarity::Epic => (4, 2, 3),
            Rarity::Legendary => (5, 2, 4),
        };
        let count = (count + usize::from(extra)).min(Attribute::ALL.len());
        let mut order = Attribute::ALL;
        self.rng.shuffle(&mut order);
        let primary = *self.rng.pick(&self.class.primary_attributes());
        if let Some(p) = order.iter().position(|&a| a == primary) {
            order.swap(0, p);
        }
        let mut out = Attributes::ZERO;
        for a in order.into_iter().take(count) {
            out.set(a, self.bonus(lo, hi));
        }
        out
    }

    /// One bonus: `lo` to `hi` on the first floor, grown with depth. The
    /// grown value is rounded up or down by chance, in proportion to its
    /// fraction, so bonuses grow smoothly with depth on average.
    fn bonus(&mut self, lo: u32, hi: u32) -> i32 {
        let scale = 1.0 + BONUS_SCALING * self.depth.max(1).saturating_sub(1) as f32;
        let v = self.rng.int(lo, hi) as f32 * scale;
        let up = self.rng.chance(v.fract());
        (v.floor() as i32 + i32::from(up)).max(1)
    }

    /// The trophy a layer's boss leaves a Big Game Hunter (see [`trophy`]).
    fn trophy(&mut self) -> Item {
        let id = self.ids.next();
        let name = format!("{} of the {BOSS_NAME}", self.rng.pick(&TROPHY_PARTS));
        let leans = self.class.primary_attributes();
        let mut rest: Vec<Attribute> = Attribute::ALL
            .into_iter()
            .filter(|a| !leans.contains(a))
            .collect();
        self.rng.shuffle(&mut rest);
        let mut bonuses = Attributes::ZERO;
        let (lo, hi) = TROPHY_LEANS;
        for a in leans {
            bonuses.set(a, self.bonus(lo, hi));
        }
        let (lo, hi) = TROPHY_REST;
        for a in rest.into_iter().take(TROPHY_REST_COUNT) {
            bonuses.set(a, self.bonus(lo, hi));
        }
        Item {
            id,
            name,
            rarity: Rarity::Legendary,
            kind: ItemKind::Trophy,
            bonuses,
            item_level: self.depth,
            enchants: Vec::new(),
        }
    }
}

/// The name of a piece called `base` that carries `enchants`, saying at a
/// glance what it does: the first enchant's word before it, and with more
/// than one the second's after it ("Barbed Hauberk of the Reaver"), unless that
/// would pass [`NAME_MAX`]. `None` for a piece without enchants, which keeps
/// the name it was given.
fn enchanted_name(base: &str, enchants: &[Enchantment]) -> Option<String> {
    let first = enchants.first()?;
    let short = format!("{} {base}", first.kind.prefix());
    Some(match enchants.get(1) {
        Some(second) => {
            let long = format!("{short} {}", second.kind.suffix());
            if long.len() <= NAME_MAX { long } else { short }
        }
        None => short,
    })
}

/// Rarity weights, common first, for a roll with `luck`.
fn rarity_weights(luck: f32) -> [f32; 5] {
    std::array::from_fn(|i| RARITY_BASE[i] * luck.powi(i as i32))
}

/// Salts the stream [`enchanted_kit`] is made from.
const KIT_SALT: u64 = 0xE7C4_A27D;

/// A piece of gear for every slot `class` fills, made for `depth`, each
/// rare, epic or legendary in turn, so every piece is enchanted: for
/// looking at enchants worn and at work (`--enchanted`), not for play.
pub fn enchanted_kit(class: Class, depth: u32, seed: u64, ids: &mut ItemIds) -> Vec<Item> {
    let mut rng = Rng::for_floor(seed, depth, KIT_SALT ^ class as u64);
    let mut smith = Smith::new(&mut rng, ids, class, depth.max(1));
    let rarities = [Rarity::Rare, Rarity::Epic, Rarity::Legendary];
    let mut turn = 0;
    let mut next = || {
        turn += 1;
        rarities[turn % rarities.len()]
    };
    let weapon = starter_weapon_kind(class);
    let mut kit = vec![smith.weapon(weapon, next())];
    if let Some(kind) = class_off_hand(class).filter(|_| !weapon.two_handed()) {
        kit.push(smith.off_hand(kind, next()));
    }
    kit.push(smith.back(class_backs(class)[0], next()));
    for slot in Slot::ARMOUR {
        kit.push(smith.armour(slot, next()));
    }
    for kind in [
        ItemKind::Amulet,
        ItemKind::Ring,
        ItemKind::Ring,
        ItemKind::Trinket,
    ] {
        kit.push(smith.jewel(kind, next()));
    }
    kit
}

// ---- the starting character -------------------------------------------------------

/// Names a new character may get.
const NAMES: [&str; 8] = [
    "Varric", "Morwen", "Edric", "Sable", "Corvin", "Ysolde", "Brand", "Hesk",
];

/// Salts the starting character's stream so it never lines up with a floor's.
const STARTER_SALT: u64 = 0x57A2_7E25;

/// A new level 1 character of `class` with the kit a run starts with.
/// Deterministic for a seed; its items take their ids from `ids`.
///
/// The kit: a plain common weapon of the class's own kind in the main hand
/// (Barbarian an axe, Ranger a bow, Mage a wand), a plain chest piece and
/// sometimes one more plain piece of armour, none of them with bonuses; two
/// health potions on the belt, and for the Mage a mana potion as well; a
/// torch in the pack and nothing else there, to take in hand in place of
/// the off-hand piece (or the bow) when the dark calls for it. Base
/// attributes, no trait, no perks, no experience or currency, full health
/// and mana.
pub fn starting_character(class: Class, seed: u64, ids: &mut ItemIds) -> Character {
    let mut rng = Rng::for_floor(seed, 0, STARTER_SALT ^ class as u64);
    let name = *rng.pick(&NAMES);
    let mut character = Character::new(name, class);

    let mut smith = Smith::new(&mut rng, ids, class, 1);
    let mut gear = vec![
        smith.starter_weapon(starter_weapon_kind(class)),
        smith.starter_armour(Slot::Chest),
    ];
    if smith.rng.chance(0.5) {
        let slot = *smith.rng.pick(&[Slot::Feet, Slot::Hands, Slot::Head]);
        gear.push(smith.starter_armour(slot));
    }
    let mut belt = vec![smith.health_potion(), smith.health_potion()];
    if class == Class::Mage {
        belt.push(smith.mana_potion());
    }
    // Made last and from no roll, so the rest of the kit is what it was.
    let torch = smith.torch();

    // An empty inventory has room for all of it, and each piece goes in its
    // own slot, so none of this can be refused.
    let inv = &mut character.inventory;
    for item in gear {
        let at = inv.add(item).expect("an empty pack has room");
        inv.equip(at).expect("starting gear fits its slot");
    }
    for (cell, item) in belt.into_iter().enumerate() {
        let at = inv.add(item).expect("an empty pack has room");
        inv.move_item(at, Place::Belt(cell))
            .expect("potions go on the belt");
    }
    inv.add(torch).expect("an empty pack has room");
    character.health = character.max_health();
    character.mana = character.max_mana();
    character
}

// ---- the Big Game Hunter's trophy -------------------------------------------------

/// What a layer's boss is called on the screen (`hud::enemy_name`): its
/// trophy is named for it.
const BOSS_NAME: &str = "Lord of the Layer";

/// What a trophy is taken from the lord: it is crowned and horned, its
/// hands are clawed, and its eyes burn in its helm.
const TROPHY_PARTS: [&str; 6] = [
    "Horn",
    "Crown",
    "Burning Eye",
    "Severed Claw",
    "Broken Crown",
    "Gilded Horn",
];

/// A trophy's bonus to each attribute the class leans on (the hunter's
/// Dexterity and Agility), on the first floor: more than any legendary
/// gives.
const TROPHY_LEANS: (u32, u32) = (4, 6);
/// How many of the other attributes a trophy adds to as well, and by how
/// much on the first floor: as a legendary does.
const TROPHY_REST_COUNT: usize = 3;
const TROPHY_REST: (u32, u32) = (2, 4);

/// The trophy a layer's boss leaves a Big Game Hunter (spec 4.6), made for
/// `class` at `depth`: a legendary [`ItemKind::Trophy`], worn in the
/// Trinket slot, named for the part of the lord it was taken from. Its
/// bonuses lean hard on the class's own attributes (for the hunter,
/// Dexterity and Agility) and touch three others, all grown with depth as
/// other loot's are. The merchant pays far more for it than for a trinket
/// (see `shop::TROPHY_WORTH`). Deterministic for the state of `rng`; takes
/// one id from `ids`.
pub fn trophy(class: Class, depth: u32, rng: &mut Rng, ids: &mut ItemIds) -> Item {
    Smith::new(rng, ids, class, depth).trophy()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{Combat, enemy_stats},
        items::{BACKPACK_SIZE, BELT_SIZE},
    };
    use dungeon::{GenParams, SpawnKind};
    use std::collections::HashSet;

    const ORDINARY: [EnemyKind; 2] = [EnemyKind::Skeleton, EnemyKind::Ghoul];

    const BREAKABLE: Source = Source::Breakable;
    const ENEMY: Source = Source::Enemy {
        kind: EnemyKind::Skeleton,
        elite: false,
    };
    const ELITE: Source = Source::Enemy {
        kind: EnemyKind::Skeleton,
        elite: true,
    };
    const CHEST: Source = Source::Chest { secret: false };
    const SECRET: Source = Source::Chest { secret: true };
    const SUB_BOSS: Source = Source::Enemy {
        kind: EnemyKind::Brute,
        elite: false,
    };
    const BOSS: Source = Source::Enemy {
        kind: EnemyKind::Lord,
        elite: false,
    };

    /// Every source, weakest rarity luck first.
    const SOURCES: [Source; 9] = [
        BREAKABLE,
        ENEMY,
        Source::Enemy {
            kind: EnemyKind::Ghoul,
            elite: false,
        },
        ELITE,
        Source::Enemy {
            kind: EnemyKind::Ghoul,
            elite: true,
        },
        CHEST,
        SECRET,
        SUB_BOSS,
        BOSS,
    ];

    /// One source of each standing, from the worst gear to the best, named
    /// for tables.
    const LADDER: [(&str, Source); 7] = [
        ("breakable", BREAKABLE),
        ("enemy", ENEMY),
        ("elite", ELITE),
        ("chest", CHEST),
        ("secret chest", SECRET),
        ("sub-boss", SUB_BOSS),
        ("boss", BOSS),
    ];

    fn must_pay(source: Source) -> bool {
        match source {
            Source::Chest { .. } => true,
            Source::Enemy { kind, .. } => kind.is_boss_tier(),
            Source::Breakable => false,
        }
    }

    /// Rolls `source` `n` times from one stream and gathers every item.
    fn many(source: Source, depth: u32, class: Class, n: usize, seed: u64) -> Vec<Item> {
        let mut rng = Rng::new(seed);
        let mut ids = ItemIds::new();
        (0..n)
            .flat_map(|_| roll(source, depth, class, &mut rng, &mut ids))
            .collect()
    }

    /// Whether `item` is a piece of rolled gear: not a consumable, nor a
    /// torch or a lantern, which are plain tools found beside the rest.
    fn is_gear(item: &Item) -> bool {
        !item.is_consumable() && item.light().is_none()
    }

    fn mean_rarity(items: &[Item]) -> f32 {
        let gear: Vec<&Item> = items.iter().filter(|it| is_gear(it)).collect();
        gear.iter().map(|it| it.rarity as usize as f32).sum::<f32>() / gear.len() as f32
    }

    fn mid_damage(item: &Item) -> f32 {
        match item.kind {
            ItemKind::Weapon {
                min_damage,
                max_damage,
                ..
            } => (min_damage + max_damage) as f32 / 2.0,
            _ => panic!("{} is not a weapon", item.name),
        }
    }

    /// Hits to bring `health` to nothing at `damage` a hit, as
    /// `World::apply_gear` reckons a hit.
    fn blows(damage: f32, health: f32) -> u32 {
        (health / damage.max(1.0)).ceil() as u32
    }

    fn assert_sane(item: &Item, depth: u32) {
        let s = item.summary();
        assert!(s.len() <= 60, "{s:?} too long");
        assert!(s.bytes().all(|b| (b' '..=b'~').contains(&b)), "{s:?}");
        assert!(
            !item.name.is_empty() && item.name.len() <= NAME_MAX,
            "{}",
            item.name
        );
        assert!(item.name.bytes().all(|b| (b' '..=b'~').contains(&b)));
        assert_enchants_sane(item);
        if item.light().is_some() {
            assert_plain_tool(item);
            return;
        }
        assert_eq!(item.item_level, depth, "{}", item.name);
        if item.is_consumable() {
            assert_eq!(item.rarity, Rarity::Common);
            assert!(item.bonuses.is_zero());
        } else {
            assert!(!item.bonuses.is_zero(), "{}", item.name);
            assert!(item.bonuses.0.iter().all(|&v| v >= 0));
            assert!(!item.slots().is_empty(), "{}", item.name);
        }
        match item.kind {
            ItemKind::Weapon {
                min_damage,
                max_damage,
                ..
            } => assert!(0 < min_damage && min_damage <= max_damage),
            ItemKind::Armour { slot, armour } => {
                assert!(slot.is_armour());
                assert!(armour > 0);
            }
            ItemKind::OffHand { kind, armour } => {
                assert_eq!(armour > 0, kind == OffHandKind::Shield)
            }
            ItemKind::Back { kind, armour } => {
                assert_eq!(armour > 0, kind == BackKind::Cloak)
            }
            ItemKind::Consumable(Consumable::HealthPotion(n) | Consumable::ManaPotion(n)) => {
                assert!(n > 0)
            }
            _ => {}
        }
    }

    /// A piece carries as many enchants as its rarity gives, all different,
    /// each of a kind it may carry and of a power its rarity and depth can
    /// roll; a potion or a trophy carries none.
    fn assert_enchants_sane(item: &Item) {
        let want = match item.kind {
            ItemKind::Consumable(_) | ItemKind::Trophy => 0,
            _ => enchants::count(item.rarity),
        };
        assert_eq!(
            item.enchants.len(),
            want,
            "{}: {:?}",
            item.name,
            item.enchants
        );
        for (i, e) in item.enchants.iter().enumerate() {
            assert!(e.kind.fits(&item.kind), "{}: {:?}", item.name, e.kind);
            assert!(
                item.enchants[i + 1..].iter().all(|o| o.kind != e.kind),
                "{}: {:?} twice",
                item.name,
                e.kind
            );
            let depth = item.item_level;
            let (lo, hi) = (
                e.kind.power(item.rarity, depth, 0.0),
                e.kind.power(item.rarity, depth, 1.0),
            );
            assert!((lo..=hi).contains(&e.power), "{}: {e:?}", item.name);
        }
    }

    /// A torch or a lantern is a plain tool wherever it comes from: common,
    /// of the first floor's level, with no armour, bonuses or enchants, and
    /// named for what it is.
    fn assert_plain_tool(item: &Item) {
        let which = item.light().expect("a light");
        let (name, kind) = match which {
            LightSource::Torch => (
                "Torch",
                ItemKind::OffHand {
                    kind: OffHandKind::Torch,
                    armour: 0,
                },
            ),
            LightSource::Lantern => ("Lantern", ItemKind::Lantern),
        };
        assert_eq!((item.name.as_str(), item.kind), (name, kind));
        assert_eq!(item.rarity, Rarity::Common, "{}", item.name);
        assert_eq!(item.item_level, 1, "{}", item.name);
        assert!(item.bonuses.is_zero() && item.enchants.is_empty());
        assert_eq!(item.armour(), 0);
        let slot = match which {
            LightSource::Torch => Slot::OffHand,
            LightSource::Lantern => Slot::Lantern,
        };
        assert_eq!(item.slots(), &[slot]);
    }

    // ---- roll: the contract -------------------------------------------------

    #[test]
    fn roll_is_deterministic() {
        for source in SOURCES {
            for class in Class::ALL {
                for depth in [1, 4, 17] {
                    let go = || {
                        let mut rng = Rng::new(99);
                        let mut ids = ItemIds::new();
                        (0..20)
                            .map(|_| roll(source, depth, class, &mut rng, &mut ids))
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(go(), go());
                }
            }
        }
        let a = many(Source::Chest { secret: false }, 1, Class::Ranger, 10, 1);
        let b = many(Source::Chest { secret: false }, 1, Class::Ranger, 10, 2);
        assert_ne!(a, b);
    }

    #[test]
    fn roll_keeps_its_contract() {
        let mut ids = ItemIds::new();
        let mut seen = HashSet::new();
        for class in Class::ALL {
            for depth in [0, 1, 2, 3, 5, 8, 13, 25, 60, 200] {
                let mut rng = Rng::for_floor(7, depth, class as u64);
                for source in SOURCES {
                    for _ in 0..150 {
                        let items = roll(source, depth, class, &mut rng, &mut ids);
                        assert!(items.len() <= MAX_DROP);
                        if source == BREAKABLE {
                            assert!(items.len() <= 1, "a breakable held {}", items.len());
                        }
                        if must_pay(source) {
                            assert!(!items.is_empty(), "{source:?} paid nothing");
                        }
                        for item in &items {
                            assert!(seen.insert(item.id), "id {:?} twice", item.id);
                            assert_sane(item, depth);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn promised_gear_comes_first() {
        for source in SOURCES.into_iter().filter(|&s| promises_gear(s)) {
            let mut rng = Rng::new(3);
            let mut ids = ItemIds::new();
            for _ in 0..300 {
                let items = roll(source, 2, Class::Mage, &mut rng, &mut ids);
                assert!(is_gear(&items[0]), "{source:?}");
            }
        }
    }

    #[test]
    fn a_sub_boss_or_boss_leads_with_gear_above_its_floor() {
        for (source, floor) in [(SUB_BOSS, Rarity::Uncommon), (BOSS, Rarity::Rare)] {
            assert_eq!(lead_floor(source), floor);
            for depth in [0, 1, 2, 5, 10, 25, 200] {
                let mut rng = Rng::new(depth as u64);
                let mut ids = ItemIds::new();
                let mut at_floor = 0;
                for _ in 0..2000 {
                    let items = roll(source, depth, Class::Barbarian, &mut rng, &mut ids);
                    let lead = &items[0];
                    assert!(is_gear(lead), "{source:?} led with {}", lead.name);
                    assert!(
                        lead.rarity >= floor,
                        "{source:?} depth {depth}: {}",
                        lead.name
                    );
                    at_floor += usize::from(lead.rarity == floor);
                }
                // A real minimum, not a fixed tier: the floor itself still
                // turns up, and so does better.
                assert!(
                    (1..2000).contains(&at_floor),
                    "{source:?} depth {depth}: {at_floor} at the floor"
                );
            }
        }
        // Everything else may lead with anything.
        for source in [ENEMY, ELITE, CHEST, SECRET, BREAKABLE] {
            assert_eq!(lead_floor(source), Rarity::Common);
        }
        // Only the lead is held up: the rest of a boss's gear rolls freely.
        let rest: Vec<Item> = {
            let mut rng = Rng::new(4);
            let mut ids = ItemIds::new();
            (0..3000)
                .flat_map(|_| roll(BOSS, 1, Class::Ranger, &mut rng, &mut ids).split_off(1))
                .collect()
        };
        assert!(
            rest.iter()
                .any(|it| it.rarity == Rarity::Common && is_gear(it))
        );
    }

    #[test]
    fn breakables_mostly_hold_nothing_at_any_depth() {
        for depth in [1, 5, 10, 40] {
            let mut rng = Rng::new(15);
            let mut ids = ItemIds::new();
            let n = 20_000;
            let empty = (0..n)
                .filter(|_| roll(BREAKABLE, depth, Class::Ranger, &mut rng, &mut ids).is_empty())
                .count();
            let share = empty as f32 / n as f32;
            assert!(
                (0.94..0.97).contains(&share),
                "depth {depth}: empty {share}"
            );
        }
    }

    #[test]
    fn ordinary_enemies_mostly_drop_nothing() {
        for kind in ORDINARY {
            let source = Source::Enemy { kind, elite: false };
            let mut rng = Rng::new(5);
            let mut ids = ItemIds::new();
            let n = 10_000;
            let empty = (0..n)
                .filter(|_| roll(source, 1, Class::Barbarian, &mut rng, &mut ids).is_empty())
                .count();
            let share = empty as f32 / n as f32;
            assert!((0.77..0.83).contains(&share), "{kind:?} empty {share}");
        }
    }

    #[test]
    fn item_counts_rise_with_the_source() {
        let mean = |source| many(source, 1, Class::Ranger, 4000, 8).len() as f32 / 4000.0;
        let counts = LADDER.map(|(name, source)| (name, mean(source)));
        println!("items per roll on the first floor: {counts:?}");
        assert!(counts.windows(2).all(|w| w[0].1 < w[1].1), "{counts:?}");
        // A boss always gives four, and sometimes five or six (now and then
        // with a lantern among them).
        let boss = counts[6].1;
        assert!((4.5..4.75).contains(&boss), "boss {boss}");
    }

    // ---- rarity ---------------------------------------------------------------

    /// What share of `source`'s gear at `depth` falls in each rarity tier,
    /// and its mean tier, from rolling it until it has given `gear` pieces.
    fn rarity_odds(source: Source, depth: u32, gear: usize, seed: u64) -> ([f32; 5], f32) {
        let mut rng = Rng::new(seed);
        let mut ids = ItemIds::new();
        let mut tiers = [0usize; 5];
        let mut n = 0;
        // A breakable mostly holds nothing, so give up rather than spin if
        // a source pays no gear at all.
        for _ in 0..gear * 100 {
            for item in roll(source, depth, Class::Ranger, &mut rng, &mut ids) {
                if is_gear(&item) {
                    tiers[item.rarity as usize] += 1;
                    n += 1;
                }
            }
            if n >= gear {
                break;
            }
        }
        let shares = tiers.map(|t| t as f32 / n.max(1) as f32);
        let mean = (0..5).map(|i| i as f32 * shares[i]).sum();
        (shares, mean)
    }

    /// One source's row of a rarity table: its name, its share of gear in
    /// each tier and its mean tier.
    type Row = (&'static str, [f32; 5], f32);

    /// Gear gets better with the source, from a smashed barrel up to a boss,
    /// on every floor; a sub-boss clearly beats a secret chest and a boss
    /// clearly beats a sub-boss.
    #[test]
    fn the_best_gear_comes_from_bosses() {
        // Print every table first, so a failure still shows them all.
        let tables: Vec<(u32, Vec<Row>)> = [1, 5, 10, 20]
            .into_iter()
            .map(|depth| {
                let table = LADDER
                    .iter()
                    .map(|&(name, source)| {
                        let (shares, mean) = rarity_odds(source, depth, 300_000, 77);
                        (name, shares, mean)
                    })
                    .collect();
                (depth, table)
            })
            .collect();
        for (depth, table) in &tables {
            println!("depth {depth}: common uncommon rare epic legendary | mean");
            for (name, s, mean) in table {
                println!(
                    "  {name:>12}: {:5.1}% {:5.1}% {:5.1}% {:5.1}% {:5.2}% | {mean:.2}",
                    s[0] * 100.0,
                    s[1] * 100.0,
                    s[2] * 100.0,
                    s[3] * 100.0,
                    s[4] * 100.0
                );
            }
        }
        for (depth, table) in &tables {
            for w in table.windows(2) {
                assert!(
                    w[0].2 < w[1].2,
                    "depth {depth}: {} {} not below {} {}",
                    w[0].0,
                    w[0].2,
                    w[1].0,
                    w[1].2
                );
            }
            // Clearly, not by a hair: a sixth of a tier or more on average,
            // even deep down, where every good source crowds towards epic.
            // There the boss leads the sub-boss by 0.171, so the tables
            // are rolled many times over to measure it steadily.
            let mean = |name: &str| table.iter().find(|r| r.0 == name).unwrap().2;
            let (secret, sub_boss, boss) = (mean("secret chest"), mean("sub-boss"), mean("boss"));
            const SIXTH: f32 = 1.0 / 6.0;
            assert!(
                sub_boss - secret > SIXTH,
                "depth {depth}: {secret} {sub_boss}"
            );
            assert!(boss - sub_boss > SIXTH, "depth {depth}: {sub_boss} {boss}");
            // A breakable's gear is mostly common, more so than an enemy's.
            let (breakable, enemy) = (table[0].1, table[1].1);
            assert!(
                breakable[0] > 0.55 && breakable[0] > enemy[0],
                "depth {depth}: {breakable:?}"
            );
        }
    }

    /// A secret chest beats a plain chest, and a sub-boss beats a secret
    /// chest, not just on average but tier by tier: at every depth a larger
    /// share of its gear is uncommon or better, rare or better, epic or
    /// better, and legendary.
    #[test]
    fn a_secret_chest_sits_between_a_chest_and_a_sub_boss() {
        // The share of gear at `tier` or better.
        let at_least = |shares: &[f32; 5], tier: usize| shares[tier..].iter().sum::<f32>();
        for depth in [1, 3, 5, 10, 20, 40] {
            let [chest, secret, sub_boss] =
                [CHEST, SECRET, SUB_BOSS].map(|source| rarity_odds(source, depth, 40_000, 31).0);
            for tier in 1..5 {
                let (c, s, b) = (
                    at_least(&chest, tier),
                    at_least(&secret, tier),
                    at_least(&sub_boss, tier),
                );
                assert!(
                    c < s && s < b,
                    "depth {depth}, {:?} or better: chest {c}, secret {s}, sub-boss {b}",
                    Rarity::ALL[tier]
                );
            }
        }
    }

    #[test]
    fn rarity_rises_with_depth() {
        for source in [BREAKABLE, ENEMY, CHEST, BOSS] {
            let mut last = -1.0;
            for depth in [1, 5, 12, 25, 40] {
                let n = if source == BREAKABLE { 300_000 } else { 6000 };
                let m = mean_rarity(&many(source, depth, Class::Mage, n, 4));
                assert!(m > last, "{source:?} depth {depth}: {m} after {last}");
                last = m;
            }
        }
    }

    /// The share of `source`'s gear at `depth` that is legendary.
    fn legendary_share(source: Source, depth: u32) -> f32 {
        rarity_odds(source, depth, 60_000, 6).0[4]
    }

    #[test]
    fn legendaries_stay_a_real_event() {
        // Nothing but a sub-boss or boss gives more than one piece in twenty
        // as a legendary, however deep.
        for (_, source) in &LADDER[..5] {
            let luck = luck(*source);
            for depth_luck in [1.0, 2.0, LUCK_DEPTH_CAP] {
                let w = rarity_weights(luck * depth_luck);
                let share = w[4] / w.iter().sum::<f32>();
                assert!(share < 0.05, "{source:?} luck x {depth_luck}: {share}");
            }
        }
        // Rare from the first layer's boss, which stands on the fifth floor...
        let first = legendary_share(BOSS, 5);
        assert!((0.01..0.03).contains(&first), "first boss {first}");
        // ...more common with every layer down, and a real event deep down.
        let mut last = first;
        for depth in [10, 25, 60] {
            let share = legendary_share(BOSS, depth);
            println!("boss legendaries at depth {depth}: {share}");
            assert!(share > last, "depth {depth}: {share} after {last}");
            last = share;
        }
        assert!((0.06..0.12).contains(&last), "deep boss {last}");
        // And all but unseen from an ordinary enemy on the first floor.
        let enemy = legendary_share(ENEMY, 1);
        assert!(enemy < 0.001, "enemy {enemy}");
    }

    #[test]
    fn ordinary_enemies_drop_mostly_commons_on_the_first_floor() {
        let w = rarity_weights(1.0);
        let total: f32 = w.iter().sum();
        assert!(w[0] / total > 0.6);
        assert!((w[3] + w[4]) / total < 0.03);
    }

    // ---- damage, armour, bonuses ---------------------------------------------

    #[test]
    fn kinds_are_level_in_damage_over_time() {
        let dps = |kind| weapon_mid(kind, Rarity::Common, 1) / attack_time(kind);
        for kind in WEAPONS {
            if kind != WeaponKind::Bow {
                assert!((16.5..=19.5).contains(&dps(kind)), "{kind:?} {}", dps(kind));
            }
        }
        // The bow, loosed from safety, deals about three quarters of what a
        // sword does.
        let bow = dps(WeaponKind::Bow) / dps(WeaponKind::Sword);
        assert!((0.7..=0.75).contains(&bow), "{bow}");
        // Slower kinds hit harder.
        let mut melee = [
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Greataxe,
        ];
        melee.sort_by(|a, b| attack_time(*a).total_cmp(&attack_time(*b)));
        let hits: Vec<f32> = melee
            .iter()
            .map(|&k| weapon_mid(k, Rarity::Common, 1))
            .collect();
        assert!(hits.windows(2).all(|w| w[0] < w[1]), "{hits:?}");
    }

    #[test]
    fn a_common_weapon_alone_falls_behind_its_depth() {
        // A common one-hander, bow or magic weapon, rolled anywhere in its
        // range, before the attributes, fells an ordinary first-floor
        // skeleton in four to eight blows, the greataxe in three or four.
        let mut rng = Rng::new(12);
        let mut ids = ItemIds::new();
        let mean_blows = |depth: u32, kind, rng: &mut Rng, ids: &mut ItemIds| {
            let skeleton = enemy_stats(EnemyKind::Skeleton, false, depth).max_health;
            let mut smith = Smith::new(rng, ids, Class::Barbarian, depth);
            let all: Vec<u32> = (0..20)
                .map(|_| blows(mid_damage(&smith.weapon(kind, Rarity::Common)), skeleton))
                .collect();
            let band = if kind == WeaponKind::Greataxe {
                3..=4
            } else {
                4..=8
            };
            if depth == 1 {
                for n in &all {
                    assert!(band.contains(n), "{kind:?}: {n} blows");
                }
            }
            all.iter().sum::<u32>() as f32 / all.len() as f32
        };
        // Deeper down the same common weapon takes far more: enemy health
        // grows faster than a weapon's damage does with its depth alone. A
        // player keeps level with rarer finds, attribute points and perks
        // together (spec 4.4).
        for kind in WEAPONS {
            let first = mean_blows(1, kind, &mut rng, &mut ids);
            let tenth = mean_blows(10, kind, &mut rng, &mut ids);
            assert!(tenth > 2.5 * first, "{kind:?}: {first} then {tenth}");
        }
    }

    #[test]
    fn armour_follows_enemy_damage_with_depth() {
        for depth in [1, 2, 7, 30] {
            let want = enemy_stats(EnemyKind::Skeleton, false, depth).damage
                / EnemyKind::Skeleton.base().damage;
            assert!((armour_scale(depth) - want).abs() < 1e-5, "depth {depth}");
        }
    }

    /// The mean of `f` over `n` items made by `make` at each depth and
    /// rarity.
    fn grid(
        n: usize,
        make: impl Fn(&mut Smith<'_>, Rarity) -> Item,
        f: impl Fn(&Item) -> f32,
    ) -> Vec<Vec<f32>> {
        let mut rng = Rng::new(31);
        let mut ids = ItemIds::new();
        [1, 3, 6, 12, 25]
            .into_iter()
            .map(|depth| {
                let mut smith = Smith::new(&mut rng, &mut ids, Class::Ranger, depth);
                Rarity::ALL
                    .into_iter()
                    .map(|r| (0..n).map(|_| f(&make(&mut smith, r))).sum::<f32>() / n as f32)
                    .collect()
            })
            .collect()
    }

    fn assert_grows(grid: &[Vec<f32>], what: &str) {
        for row in grid {
            assert!(
                row.windows(2).all(|w| w[0] < w[1]),
                "{what} by rarity: {row:?}"
            );
        }
        for r in 0..Rarity::ALL.len() {
            assert!(
                grid.windows(2).all(|w| w[0][r] < w[1][r]),
                "{what} by depth: {grid:?}"
            );
        }
    }

    #[test]
    fn damage_armour_and_bonuses_grow_with_depth_and_rarity() {
        let damage = grid(60, |s, r| s.weapon(WeaponKind::Bow, r), mid_damage);
        assert_grows(&damage, "damage");
        let armour = grid(60, |s, r| s.armour(Slot::Chest, r), |it| it.armour() as f32);
        assert_grows(&armour, "armour");
        let shield = grid(
            60,
            |s, r| s.off_hand(OffHandKind::Shield, r),
            |it| it.armour() as f32,
        );
        assert_grows(&shield, "shield armour");
        let cloak = grid(
            200,
            |s, r| s.back(BackKind::Cloak, r),
            |it| it.armour() as f32,
        );
        assert_grows(&cloak, "cloak armour");
        let total = |it: &Item| it.bonuses.0.iter().sum::<i32>() as f32;
        let bonuses = grid(200, |s, r| s.jewel(ItemKind::Ring, r), total);
        assert_grows(&bonuses, "bonuses");
        // More bonuses with each tier, not just bigger ones.
        let mut rng = Rng::new(2);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Mage, 4);
        for (i, r) in Rarity::ALL.into_iter().enumerate() {
            let it = smith.armour(Slot::Legs, r);
            assert_eq!(it.bonuses.0.iter().filter(|&&v| v != 0).count(), i + 1);
            let ring = smith.jewel(ItemKind::Ring, r);
            assert_eq!(ring.bonuses.0.iter().filter(|&&v| v != 0).count(), i + 2);
            // A cloak has its armour; a quiver, having none, one more bonus.
            let cloak = smith.back(BackKind::Cloak, r);
            assert_eq!(cloak.bonuses.0.iter().filter(|&&v| v != 0).count(), i + 1);
            let quiver = smith.back(BackKind::Quiver, r);
            assert_eq!(quiver.bonuses.0.iter().filter(|&&v| v != 0).count(), i + 2);
        }
    }

    #[test]
    fn first_floor_bonuses_stay_small() {
        let mut rng = Rng::new(17);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Barbarian, 1);
        for _ in 0..500 {
            for (r, top) in [
                (Rarity::Common, 1),
                (Rarity::Uncommon, 2),
                (Rarity::Rare, 3),
            ] {
                let it = smith.gear(r);
                assert!(it.bonuses.0.iter().all(|&v| v <= top), "{}", it.name);
            }
        }
    }

    #[test]
    fn gear_leans_towards_the_class() {
        for class in Class::ALL {
            let mut rng = Rng::new(40);
            let mut ids = ItemIds::new();
            let mut smith = Smith::new(&mut rng, &mut ids, class, 3);
            let gear: Vec<Item> = (0..4000).map(|_| smith.gear(Rarity::Uncommon)).collect();
            let weapons: Vec<WeaponKind> = gear
                .iter()
                .filter_map(|it| match it.kind {
                    ItemKind::Weapon { kind, .. } => Some(kind),
                    _ => None,
                })
                .collect();
            let own = weapons
                .iter()
                .filter(|k| class_weapons(class).contains(k))
                .count() as f32
                / weapons.len() as f32;
            assert!((0.75..0.85).contains(&own), "{class:?} own weapons {own}");
            assert!(own < 1.0, "off-class weapons still turn up");
            let off: Vec<OffHandKind> = gear
                .iter()
                .filter_map(|it| match it.kind {
                    ItemKind::OffHand { kind, .. } => Some(kind),
                    _ => None,
                })
                .collect();
            let off_share = off.len() as f32 / gear.len() as f32;
            match class_off_hand(class) {
                Some(own) => {
                    let own_off =
                        off.iter().filter(|&&k| k == own).count() as f32 / off.len() as f32;
                    assert!(
                        (0.7..0.9).contains(&own_off),
                        "{class:?} own off-hands {own_off}"
                    );
                    assert!((0.05..0.1).contains(&off_share), "{class:?} {off_share}");
                }
                // Both hands on the bow: few off-hand pieces, though some.
                None => assert!((0.005..0.03).contains(&off_share), "{class:?} {off_share}"),
            }
            // What is made for the back is mostly what the class wears
            // there, and the Ranger, with no off-hand piece, gets more.
            let backs: Vec<BackKind> = gear
                .iter()
                .filter_map(|it| match it.kind {
                    ItemKind::Back { kind, .. } => Some(kind),
                    _ => None,
                })
                .collect();
            let back_share = backs.len() as f32 / gear.len() as f32;
            let quivers = backs.iter().filter(|&&k| k == BackKind::Quiver).count() as f32
                / backs.len() as f32;
            if class == Class::Ranger {
                assert!((0.09..0.16).contains(&back_share), "{class:?} {back_share}");
                assert!((0.4..0.6).contains(&quivers), "{class:?} quivers {quivers}");
            } else {
                assert!(
                    (0.045..0.085).contains(&back_share),
                    "{class:?} {back_share}"
                );
                assert!((0.1..0.3).contains(&quivers), "{class:?} quivers {quivers}");
            }
            // Every piece has a bonus on an attribute the class leans on.
            let [p, q] = class.primary_attributes();
            for it in &gear {
                assert!(
                    it.bonuses.get(p) > 0 || it.bonuses.get(q) > 0,
                    "{}",
                    it.name
                );
            }
            // Every kind of gear turns up. (A lantern is a tool, not
            // rolled gear; so is a torch.)
            for slot in Slot::ALL.into_iter().filter(|&s| s != Slot::Lantern) {
                assert!(gear.iter().any(|it| it.slots().contains(&slot)), "{slot:?}");
            }
            assert!(gear.iter().all(|it| it.light().is_none()));
        }
    }

    // ---- enchants ---------------------------------------------------------------

    /// `n` pieces of gear of `rarity` made for `class` at `depth` from a
    /// stream of `seed`.
    fn pieces(class: Class, rarity: Rarity, depth: u32, n: usize, seed: u64) -> Vec<Item> {
        let mut rng = Rng::new(seed);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, class, depth);
        (0..n).map(|_| smith.gear(rarity)).collect()
    }

    #[test]
    fn every_rarity_carries_its_count_of_different_enchants_that_fit() {
        for class in Class::ALL {
            for depth in [1, 4, 17, 60] {
                for rarity in Rarity::ALL {
                    let gear = pieces(class, rarity, depth, 1500, depth as u64);
                    for it in &gear {
                        assert_enchants_sane(it);
                        assert_eq!(it.enchants.len(), enchants::count(rarity));
                    }
                    // Every kind of piece gets them, the back and the
                    // jewellery as well as weapons and armour.
                    if rarity >= Rarity::Rare {
                        // (But a lantern, a plain tool.)
                        for slot in Slot::ALL.into_iter().filter(|&s| s != Slot::Lantern) {
                            assert!(
                                gear.iter()
                                    .any(|it| it.slots().contains(&slot) && !it.enchants.is_empty()),
                                "{class:?} {rarity:?} {slot:?}"
                            );
                        }
                    }
                }
            }
        }
        // The counts themselves: none below rare, then one more a tier.
        assert_eq!(Rarity::ALL.map(enchants::count), [0, 0, 1, 2, 3]);
    }

    #[test]
    fn a_class_s_enchants_lean_to_what_suits_it() {
        for class in Class::ALL {
            // A rare carries one, so each is a single choice from its pool.
            let gear = pieces(class, Rarity::Rare, 5, 20_000, 61);
            // Only pools with something the class gets nothing from say
            // anything about the lean.
            let (mut suited, mut n, mut blind) = (0usize, 0usize, 0.0f32);
            for it in &gear {
                let pool = enchants::pool(&it.kind);
                let fits = pool.iter().filter(|e| e.suits(class)).count();
                if fits == pool.len() {
                    continue;
                }
                n += 1;
                suited += usize::from(it.enchants[0].kind.suits(class));
                // What a choice that did not lean would give.
                blind += fits as f32 / pool.len() as f32;
            }
            let (share, blind) = (suited as f32 / n as f32, blind / n as f32);
            // Suited CLASS_LEAN of the time, and the rest from the whole pool.
            let want = CLASS_LEAN + (1.0 - CLASS_LEAN) * blind;
            println!("{class:?}: {share:.3} suited, {want:.3} wanted, {blind:.3} blind");
            assert!(
                (share - want).abs() < 0.02,
                "{class:?}: {share} against {want}"
            );
            assert!(share > blind + 0.1, "{class:?}: {share} against {blind}");
            // What the class gets nothing from still turns up now and then.
            assert!(suited < n, "{class:?}");
        }
        // Across all of a class's gear, by far the most of what it finds is
        // of use to it.
        for class in Class::ALL {
            let gear = pieces(class, Rarity::Legendary, 5, 4000, 62);
            let all: Vec<Enchant> = gear
                .iter()
                .flat_map(|it| it.enchants.iter().map(|e| e.kind))
                .collect();
            let share = all.iter().filter(|e| e.suits(class)).count() as f32 / all.len() as f32;
            assert!(share > 0.9, "{class:?}: {share}");
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_enchants() {
        for class in Class::ALL {
            for rarity in [Rarity::Rare, Rarity::Epic, Rarity::Legendary] {
                let a = pieces(class, rarity, 7, 200, 5);
                let b = pieces(class, rarity, 7, 200, 5);
                let enchants = |gear: &[Item]| -> Vec<Vec<Enchantment>> {
                    gear.iter().map(|it| it.enchants.clone()).collect()
                };
                assert_eq!(enchants(&a), enchants(&b));
                assert_eq!(a, b);
                // Another seed, other enchants.
                assert_ne!(enchants(&a), enchants(&pieces(class, rarity, 7, 200, 6)));
            }
        }
        // Powers are spread across what the rarity can roll, not stuck.
        let gear = pieces(Class::Barbarian, Rarity::Epic, 3, 2000, 8);
        let powers: HashSet<(Enchant, u32)> = gear
            .iter()
            .flat_map(|it| it.enchants.iter().map(|e| (e.kind, e.power)))
            .collect();
        let leech: HashSet<u32> = powers
            .iter()
            .filter(|(k, _)| *k == Enchant::Leeching)
            .map(|&(_, p)| p)
            .collect();
        assert!(leech.len() >= 3, "{leech:?}");
    }

    #[test]
    fn deeper_pieces_carry_more_points_of_damage_but_the_same_shares() {
        let mean = |depth: u32, want: Enchant| {
            let gear = pieces(Class::Mage, Rarity::Legendary, depth, 3000, 12);
            let powers: Vec<u32> = gear
                .iter()
                .flat_map(|it| it.enchants.iter())
                .filter(|e| e.kind == want)
                .map(|e| e.power)
                .collect();
            powers.iter().sum::<u32>() as f32 / powers.len() as f32
        };
        // Runed grows as a weapon's damage does; a share such as Leeching
        // does not need to.
        let (shallow, deep) = (mean(1, Enchant::Runed), mean(11, Enchant::Runed));
        assert!((deep / shallow - 2.0).abs() < 0.25, "{shallow} {deep}");
        let (shallow, deep) = (mean(1, Enchant::Leeching), mean(11, Enchant::Leeching));
        assert!((deep - shallow).abs() < 0.5, "{shallow} {deep}");
    }

    #[test]
    fn an_enchanted_piece_is_named_for_what_it_does() {
        let mut long = 0;
        for class in Class::ALL {
            for rarity in Rarity::ALL {
                for it in pieces(class, rarity, 6, 800, 21) {
                    assert!(
                        it.name.len() <= NAME_MAX && it.name.is_ascii(),
                        "{}",
                        it.name
                    );
                    let Some(first) = it.enchants.first() else {
                        // No enchant, so named as ever: a word before the
                        // base, plain for a common and dark for an uncommon.
                        let (word, _) = it.name.split_once(' ').unwrap();
                        let words: &[&str] = match rarity {
                            Rarity::Common => &PLAIN_WORDS,
                            _ => &DARK_WORDS,
                        };
                        assert!(words.contains(&word), "{}", it.name);
                        assert!(!SUFFIXES.iter().any(|s| it.name.ends_with(s)));
                        continue;
                    };
                    // The first enchant's word leads, and no dark word or
                    // old ending is left.
                    let prefix = format!("{} ", first.kind.prefix());
                    assert!(it.name.starts_with(&prefix), "{}", it.name);
                    let rest = &it.name[prefix.len()..];
                    let next = rest.split(' ').next().unwrap();
                    assert!(!DARK_WORDS.contains(&next), "{}", it.name);
                    assert!(!SUFFIXES.iter().any(|s| it.name.ends_with(s)));
                    match it.enchants.get(1) {
                        None => assert!(!rest.contains(" of "), "{}", it.name),
                        Some(second) => {
                            let suffix = format!(" {}", second.kind.suffix());
                            if it.name.ends_with(&suffix) {
                                assert!(it.name.len() <= NAME_MAX);
                            } else {
                                // Only dropped where it would not fit.
                                assert!(it.name.len() + suffix.len() > NAME_MAX, "{}", it.name);
                                long += 1;
                            }
                        }
                    }
                }
            }
        }
        // As the brief has them, and the longest kept short.
        let e = |kind, power| Enchantment { kind, power };
        assert_eq!(
            enchanted_name("Greataxe", &[e(Enchant::Leeching, 5)]).as_deref(),
            Some("Leeching Greataxe")
        );
        assert_eq!(
            enchanted_name(
                "Hauberk",
                &[
                    e(Enchant::Thorns, 50),
                    e(Enchant::Reaver, 9),
                    e(Enchant::Vigil, 120)
                ]
            )
            .as_deref(),
            Some("Barbed Hauberk of the Reaver")
        );
        assert_eq!(
            enchanted_name(
                "Executioner",
                &[e(Enchant::GiantSlayer, 10), e(Enchant::Sundering, 25)]
            )
            .as_deref(),
            Some("Giant-slaying Executioner")
        );
        assert_eq!(enchanted_name("Helm", &[]), None);
        println!("{long} names too long for their ending");
    }

    // ---- consumables ------------------------------------------------------------

    #[test]
    fn potions_grow_with_depth_and_are_named_for_it() {
        let mut rng = Rng::new(1);
        let mut ids = ItemIds::new();
        let mut last = (0, 0);
        for depth in 1..=60 {
            let mut smith = Smith::new(&mut rng, &mut ids, Class::Mage, depth);
            let (h, m) = (smith.health_potion(), smith.mana_potion());
            let (
                ItemKind::Consumable(Consumable::HealthPotion(hp)),
                ItemKind::Consumable(Consumable::ManaPotion(mp)),
            ) = (h.kind, m.kind)
            else {
                panic!("not potions: {h:?} {m:?}");
            };
            assert!(hp >= last.0 && mp >= last.1, "depth {depth}");
            assert!(hp % 5 == 0 && mp % 5 == 0);
            last = (hp, mp);
            assert!(h.name.ends_with("Health Potion") && m.name.ends_with("Mana Potion"));
            assert_sane(&h, depth);
            assert_sane(&m, depth);
        }
        let name = |depth| {
            let mut rng = Rng::new(1);
            let mut ids = ItemIds::new();
            Smith::new(&mut rng, &mut ids, Class::Ranger, depth)
                .health_potion()
                .name
        };
        assert_eq!(name(1), "Minor Health Potion");
        assert_eq!(name(5), "Health Potion");
        assert_eq!(name(12), "Greater Health Potion");
        assert_eq!(name(30), "Superior Health Potion");
    }

    #[test]
    fn a_first_floor_potion_restores_a_quarter_to_a_third() {
        let amount = potion_amount(HEALTH_POTION, HEALTH_POTION_DEPTH, 1) as f32;
        for class in [Class::Barbarian, Class::Ranger] {
            let health = Character::new("Test", class).max_health() as f32;
            let share = amount / health;
            assert!((0.23..=0.34).contains(&share), "{class:?} {share}");
        }
        // The Mage, with the least health, gets the most from one.
        let mage = Character::new("Test", Class::Mage).max_health() as f32;
        assert!((0.34..=0.5).contains(&(amount / mage)));
    }

    #[test]
    fn mana_potions_are_mostly_the_mages() {
        let share = |class| {
            let items = many(Source::Chest { secret: false }, 2, class, 20_000, 9);
            let count = |want: fn(&Consumable) -> bool| {
                items
                    .iter()
                    .filter(|it| matches!(it.kind, ItemKind::Consumable(c) if want(&c)))
                    .count() as f32
            };
            let health = count(|c| matches!(c, Consumable::HealthPotion(_)));
            let mana = count(|c| matches!(c, Consumable::ManaPotion(_)));
            let sight = count(|c| matches!(c, Consumable::SightElixir));
            (mana / health, sight / health)
        };
        let (mage, _) = share(Class::Mage);
        assert!(mage > 0.6, "{mage}");
        for class in [Class::Barbarian, Class::Ranger] {
            let (mana, sight) = share(class);
            assert!(mana < 0.25, "{class:?} {mana}");
            assert!(sight > 0.1 && sight < 0.5, "{class:?} sight {sight}");
        }
    }

    // ---- a whole floor's pay-out -------------------------------------------------

    /// What pays out on the floor at `depth` generated from `seed`: its
    /// enemies as combat populates it, and its chests, secret or not, by
    /// the room they stand in.
    fn floor_sources(seed: u64, depth: u32) -> Vec<Source> {
        let floor = dungeon::generate(
            seed,
            &GenParams {
                depth,
                ..GenParams::default()
            },
        );
        let mut combat = Combat::new();
        combat.populate(&floor, seed);
        let mut sources: Vec<Source> = combat
            .enemies
            .iter()
            .map(|e| Source::Enemy {
                kind: e.kind,
                elite: e.elite,
            })
            .collect();
        sources.extend(floor.spawns_of(SpawnKind::Chest).map(|s| Source::Chest {
            secret: floor.room_at(s.x, s.y).is_some_and(|r| r.secret),
        }));
        sources
    }

    /// Expected health potions and gear pieces from one floor at `depth` for
    /// `class`, averaged over `floors` generated floors (see
    /// [`floor_sources`]).
    fn floor_payout(depth: u32, class: Class, floors: u64) -> (f32, f32, f32) {
        let (mut health, mut gear, mut all) = (0usize, 0usize, 0usize);
        let mut ids = ItemIds::new();
        for seed in 0..floors {
            let mut rng = Rng::for_floor(seed, depth, 0x100);
            for source in floor_sources(seed, depth) {
                for item in roll(source, depth, class, &mut rng, &mut ids) {
                    all += 1;
                    match item.kind {
                        ItemKind::Consumable(Consumable::HealthPotion(_)) => health += 1,
                        _ if is_gear(&item) => gear += 1,
                        _ => {}
                    }
                }
            }
        }
        let per = |n: usize| n as f32 / floors as f32;
        (per(health), per(gear), per(all))
    }

    #[test]
    fn a_first_floor_pays_two_to_three_potions_and_about_a_dozen_pieces_of_gear() {
        // Nine or so chests (about five ordinary, two in each of the two
        // secret rooms) give most of it. Measured: about 12.5 pieces of gear
        // and 16 items in all, and about 11 pieces for the Mage, whose mana
        // potions take the place of some; the bands leave about a piece
        // either side.
        for class in Class::ALL {
            let (health, gear, all) = floor_payout(1, class, 120);
            println!(
                "depth 1 {class:?}: {health:.2} health potions, {gear:.2} gear, {all:.2} items"
            );
            assert!((2.0..=3.0).contains(&health), "{class:?}: {health} potions");
            assert!((10.0..=13.5).contains(&gear), "{class:?}: {gear} gear");
            assert!((15.0..=17.0).contains(&all), "{class:?}: {all} items");
        }
    }

    #[test]
    fn deeper_floors_pay_more_potions_but_not_a_pack_of_gear() {
        // More enemies stand on deeper floors, so they hand out more potions,
        // but their gear thins to match. Secret rooms do not thin: there are
        // two on the first four floors and four from the ninth, each with two
        // chests and sometimes an elite, so gear still rises by about half
        // (measured: about 13 pieces on the first floor, 20 from the
        // thirteenth).
        let (_, first_gear, _) = floor_payout(1, Class::Barbarian, 60);
        for depth in [3, 8, 13, 23] {
            let (health, gear, _) = floor_payout(depth, Class::Barbarian, 60);
            println!("depth {depth}: {health:.2} health potions, {gear:.2} gear");
            assert!(health >= 2.0, "depth {depth}: {health} potions");
            assert!(gear < 1.8 * first_gear, "depth {depth}: {gear} gear");
        }
    }

    #[test]
    fn a_floors_breakables_add_about_a_potion_and_a_piece_of_gear() {
        // About fifty stand on a floor at any depth.
        const PER_FLOOR: f32 = 50.0;
        let n = 100_000;
        for class in Class::ALL {
            for depth in [1, 5, 10, 40] {
                let items = many(BREAKABLE, depth, class, n, 23);
                let per_floor = |count: usize| count as f32 / n as f32 * PER_FLOOR;
                let health = per_floor(
                    items
                        .iter()
                        .filter(|it| {
                            matches!(it.kind, ItemKind::Consumable(Consumable::HealthPotion(_)))
                        })
                        .count(),
                );
                let gear = per_floor(items.iter().filter(|it| is_gear(it)).count());
                println!("breakables, {class:?} depth {depth}: {health:.2} health, {gear:.2} gear");
                assert!(
                    (0.8..1.2).contains(&health),
                    "{class:?} depth {depth}: {health}"
                );
                assert!(
                    (0.8..1.35).contains(&gear),
                    "{class:?} depth {depth}: {gear}"
                );
            }
        }
    }

    /// Waystones from one floor at `depth` for `class`, averaged over
    /// `floors` generated floors (see [`floor_sources`]), and how many of
    /// them came from chests.
    fn floor_waystones(depth: u32, class: Class, floors: u64) -> (f32, f32) {
        let (mut all, mut chests) = (0usize, 0usize);
        let mut ids = ItemIds::new();
        for seed in 0..floors {
            let mut rng = Rng::for_floor(seed, depth, 0x200);
            for source in floor_sources(seed, depth) {
                let found = roll(source, depth, class, &mut rng, &mut ids)
                    .iter()
                    .filter(|it| it.kind == ItemKind::Consumable(Consumable::Waystone))
                    .count();
                all += found;
                if matches!(source, Source::Chest { .. }) {
                    chests += found;
                }
            }
        }
        (all as f32 / floors as f32, chests as f32 / floors as f32)
    }

    #[test]
    fn a_waystone_turns_up_every_two_or_three_floors() {
        // Measured over 600 floors: about 0.38 a floor over the first layer
        // (0.33 on an ordinary floor, 0.5 on the boss's), 0.4 on the third
        // floor of the second layer, 0.6 on its boss's and about 0.53 from
        // the thirteenth floor down, where there are twice the secret
        // rooms; about half from chests. The bands: one in two to three
        // floors over the first layer, and on any one floor between one in
        // four and about three in four.
        for class in Class::ALL {
            let mut first_layer = 0.0;
            for depth in [1, 2, 3, 4, 5, 10, 23] {
                let (all, chests) = floor_waystones(depth, class, 300);
                println!(
                    "depth {depth} {class:?}: {all:.2} waystones a floor, {chests:.2} from chests"
                );
                assert!(
                    (0.25..=0.72).contains(&all),
                    "{class:?} depth {depth}: {all}"
                );
                // Both chests and enemies give them.
                assert!(
                    (0.25..=0.75).contains(&(chests / all)),
                    "{class:?} depth {depth}: {chests} of {all} from chests"
                );
                if depth <= crate::run::FLOORS_PER_LAYER {
                    first_layer += all / crate::run::FLOORS_PER_LAYER as f32;
                }
            }
            assert!(
                (0.33..=0.47).contains(&first_layer),
                "{class:?}: {first_layer} a floor over the first layer"
            );
        }
    }

    #[test]
    fn waystones_come_from_chests_and_enemies_but_never_from_breakables() {
        let share = |source: Source, depth: u32| {
            let n = 40_000;
            let found = many(source, depth, Class::Ranger, n, 31)
                .iter()
                .filter(|it| it.kind == ItemKind::Consumable(Consumable::Waystone))
                .count();
            found as f32 / n as f32
        };
        // Waystones a roll on the first floor, least first, each in a band
        // round what its weight and its count of items that are not its
        // promised gear give: a little likelier from a secret chest than an
        // ordinary one, likelier again from an elite, and likeliest from
        // the sub-boss and the boss.
        let ladder = [
            ("enemy", ENEMY, 0.0015, 0.0045),
            ("chest", CHEST, 0.015, 0.025),
            ("secret chest", SECRET, 0.018, 0.03),
            ("elite", ELITE, 0.022, 0.036),
            ("sub-boss", SUB_BOSS, 0.045, 0.075),
            ("boss", BOSS, 0.12, 0.17),
        ];
        let rates = ladder.map(|(name, source, lo, hi)| {
            let rate = share(source, 1);
            println!("{name}: {rate:.4} waystones a roll");
            assert!((lo..=hi).contains(&rate), "{name}: {rate}");
            rate
        });
        assert!(rates.windows(2).all(|w| w[0] < w[1]), "{rates:?}");
        // An ordinary enemy's thin with depth as its gear does, so a
        // floor's crowd pays about the same.
        let (first, deep) = (share(ENEMY, 1), share(ENEMY, 21));
        assert!(deep < first && deep > first / 3.0, "{first} {deep}");
        for depth in [1, 10, 40] {
            assert_eq!(share(BREAKABLE, depth), 0.0, "depth {depth}");
        }
        // Each is a plain stone, made for where it was found.
        let stone = many(BOSS, 7, Class::Mage, 200, 5)
            .into_iter()
            .find(|it| it.kind == ItemKind::Consumable(Consumable::Waystone))
            .expect("a boss gives a waystone now and then");
        assert_eq!(stone.name, "Waystone");
        assert_eq!(stone.item_level, 7);
        assert_sane(&stone, 7);
    }

    // ---- torches and lanterns ---------------------------------------------------

    /// About how many barrels, crates and urns stand on a floor.
    const BREAKABLES_A_FLOOR: usize = 50;

    /// Torches and lanterns from one floor at `depth`, averaged over
    /// `floors` generated floors: its enemies and chests (see
    /// [`floor_sources`]) and its breakables, all smashed.
    fn floor_lights(depth: u32, floors: u64) -> (f32, f32) {
        let (mut torches, mut lanterns) = (0usize, 0usize);
        let mut ids = ItemIds::new();
        for seed in 0..floors {
            let mut rng = Rng::for_floor(seed, depth, 0x300);
            let mut sources = floor_sources(seed, depth);
            sources.extend([BREAKABLE; BREAKABLES_A_FLOOR]);
            for source in sources {
                for item in roll(source, depth, Class::Barbarian, &mut rng, &mut ids) {
                    match item.light() {
                        Some(LightSource::Torch) => torches += 1,
                        Some(LightSource::Lantern) => lanterns += 1,
                        None => {}
                    }
                }
            }
        }
        let per = |n: usize| n as f32 / floors as f32;
        (per(torches), per(lanterns))
    }

    #[test]
    fn a_torch_turns_up_every_floor_or_two_and_a_lantern_about_once_a_layer() {
        // Measured over 400 floors: about 0.65 torches a floor over the
        // first layer and 0.8 deeper down, where there are more secret
        // rooms; about 0.8 lanterns over the first layer, the boss's floor
        // giving the most, and 0.2 to 0.3 a floor deeper down.
        let mut first_layer = 0.0;
        for depth in [1, 2, 3, 4, 5, 10, 23] {
            let (torches, lanterns) = floor_lights(depth, 400);
            println!("depth {depth}: {torches:.2} torches, {lanterns:.3} lanterns a floor");
            assert!(
                (0.5..=1.0).contains(&torches),
                "depth {depth}: {torches} torches"
            );
            assert!(lanterns < 0.4, "depth {depth}: {lanterns} lanterns");
            if depth <= crate::run::FLOORS_PER_LAYER {
                first_layer += lanterns;
            }
        }
        assert!(
            (0.5..=1.3).contains(&first_layer),
            "{first_layer} lanterns over the first layer"
        );
    }

    #[test]
    fn lights_come_from_chests_breakables_and_the_boss_only() {
        // (torches, lanterns) a roll on the first floor and deep down.
        let rates = |source: Source, depth: u32| {
            let n = 40_000;
            let items = many(source, depth, Class::Mage, n, 41);
            let count = |which| items.iter().filter(|it| it.light() == Some(which)).count();
            (
                count(LightSource::Torch) as f32 / n as f32,
                count(LightSource::Lantern) as f32 / n as f32,
            )
        };
        for depth in [1, 12] {
            // No enemy carries one but a layer's boss, who never has a torch.
            for source in [ENEMY, ELITE, SUB_BOSS] {
                assert_eq!(rates(source, depth), (0.0, 0.0), "{source:?}");
            }
            let (torch, lantern) = rates(BOSS, depth);
            assert_eq!(torch, 0.0);
            assert!((0.11..0.16).contains(&lantern), "boss {lantern}");
            // A breakable now and then holds a torch, never a lantern.
            let (torch, lantern) = rates(BREAKABLE, depth);
            assert!((0.004..0.008).contains(&torch), "breakable {torch}");
            assert_eq!(lantern, 0.0);
            // A chest a torch about one time in twenty-five, a lantern
            // seldom, and a secret chest twice as often.
            let (torch, chest) = rates(CHEST, depth);
            assert!((0.035..0.045).contains(&torch), "chest {torch}");
            let (torch, secret) = rates(SECRET, depth);
            assert!((0.035..0.045).contains(&torch), "secret chest {torch}");
            assert!((0.007..0.013).contains(&chest), "chest {chest}");
            assert!((0.016..0.024).contains(&secret), "secret chest {secret}");
        }
        // Found deep down, each is the plain tool a first floor's is.
        let deep: Vec<Item> = [CHEST, SECRET, BOSS]
            .into_iter()
            .flat_map(|source| many(source, 30, Class::Ranger, 3000, 8))
            .filter(|it| it.light().is_some())
            .collect();
        for which in [LightSource::Torch, LightSource::Lantern] {
            assert!(deep.iter().any(|it| it.light() == Some(which)), "{which:?}");
        }
        for it in &deep {
            assert_sane(it, 30);
        }
    }

    #[test]
    fn a_light_found_takes_no_other_item_s_place() {
        // A light is drawn for after everything else, so it comes last, on
        // top of what the source gives: a chest or a boss still gives its
        // own besides.
        for source in [BREAKABLE, CHEST, SECRET, BOSS] {
            let mut rng = Rng::new(17);
            let mut ids = ItemIds::new();
            let mut lit = 0;
            for _ in 0..20_000 {
                let items = roll(source, 3, Class::Ranger, &mut rng, &mut ids);
                let at = items.iter().position(|it| it.light().is_some());
                if let Some(at) = at {
                    assert_eq!(at, items.len() - 1, "{source:?}: the light is last");
                    lit += 1;
                }
                if must_pay(source) {
                    assert!(items.iter().any(|it| it.light().is_none()));
                }
            }
            assert!(lit > 0, "{source:?} gave no light");
        }
    }

    #[test]
    fn the_kit_s_torch_takes_a_free_off_hand_or_puts_the_bow_away() {
        for class in Class::ALL {
            let mut c = starting_character(class, 3, &mut ItemIds::new());
            let main = c.inventory.equipped(Slot::MainHand).unwrap().clone();
            assert_eq!(c.inventory.equip(Place::Backpack(0)), Ok(Slot::OffHand));
            assert_eq!(c.inventory.light(), Some(LightSource::Torch));
            if main.two_handed() {
                // The bow takes both hands, so it comes off for the torch.
                assert!(c.inventory.equipped(Slot::MainHand).is_none());
                assert!(c.inventory.items().any(|(_, it)| *it == main));
            } else {
                assert_eq!(c.inventory.equipped(Slot::MainHand), Some(&main));
            }
            assert_inventory_rules(&c);
        }
    }

    // ---- the starting character ---------------------------------------------------

    fn assert_inventory_rules(c: &Character) {
        let inv = &c.inventory;
        for s in Slot::ALL {
            if let Some(it) = inv.equipped(s) {
                assert!(it.slots().contains(&s), "{} in {s:?}", it.name);
            }
        }
        for i in 0..BELT_SIZE {
            if let Some(it) = inv.get(Place::Belt(i)) {
                assert!(it.is_consumable(), "{} on the belt", it.name);
            }
        }
        if inv.off_hand_blocked() {
            assert!(inv.equipped(Slot::OffHand).is_none());
        }
        let mut ids = HashSet::new();
        for (_, it) in inv.items() {
            assert!(ids.insert(it.id), "duplicate id {:?}", it.id);
        }
    }

    #[test]
    fn the_enchanted_kit_fills_every_slot_with_enchanted_gear() {
        for class in Class::ALL {
            let kit = |seed| enchanted_kit(class, 3, seed, &mut ItemIds::new());
            assert_eq!(kit(1), kit(1), "{class:?}");
            let mut c = Character::new("Test", class);
            for item in kit(1) {
                assert!(!item.enchants.is_empty(), "{}", item.name);
                assert_eq!(item.item_level, 3);
                let at = c.inventory.add(item).unwrap();
                c.inventory.equip(at).unwrap();
            }
            // Every slot but an off hand a two-hander leaves no room for,
            // and the lantern's, which takes a plain tool.
            for slot in Slot::ALL {
                let worn = c.inventory.equipped(slot).is_some();
                let free = (slot == Slot::OffHand && c.inventory.off_hand_blocked())
                    || slot == Slot::Lantern;
                assert!(worn || free, "{class:?}: nothing in {slot:?}");
            }
        }
    }

    #[test]
    fn starting_character_is_deterministic() {
        for class in Class::ALL {
            for seed in [0, 1, 42, u64::MAX] {
                let a = starting_character(class, seed, &mut ItemIds::new());
                let b = starting_character(class, seed, &mut ItemIds::new());
                assert_eq!(a, b);
            }
            let names: HashSet<String> = (0..50)
                .map(|seed| starting_character(class, seed, &mut ItemIds::new()).name)
                .collect();
            assert!(names.len() > 3);
        }
    }

    #[test]
    fn starting_character_has_a_plain_kit() {
        for class in Class::ALL {
            for seed in 0..100 {
                let mut ids = ItemIds::new();
                let c = starting_character(class, seed, &mut ids);
                assert_inventory_rules(&c);
                assert_eq!(c.class, class);
                assert!(NAMES.contains(&c.name.as_str()));
                assert_eq!(c.level, 1);
                assert_eq!(c.xp, 0);
                assert_eq!(c.currency, 0);
                assert!(c.perks.is_empty());
                assert_eq!(c.run_trait, None);
                assert_eq!(c.base, class.base_attributes());
                assert_eq!(c.attributes(), c.base, "the kit has no bonuses");
                assert_eq!(c.health, c.max_health());
                assert_eq!(c.mana, c.max_mana());

                let inv = &c.inventory;
                let main = inv.equipped(Slot::MainHand).expect("a weapon in hand");
                let ItemKind::Weapon { kind, .. } = main.kind else {
                    panic!("main hand holds {:?}", main.kind);
                };
                assert_eq!(kind, starter_weapon_kind(class));
                assert!(class_weapons(class).contains(&kind));
                assert_eq!(main.rarity, Rarity::Common);
                if kind.two_handed() {
                    assert!(inv.equipped(Slot::OffHand).is_none());
                }
                let armour: Vec<&Item> = Slot::ARMOUR
                    .iter()
                    .filter_map(|&s| inv.equipped(s))
                    .collect();
                assert!((1..=2).contains(&armour.len()));
                assert!(inv.equipped(Slot::Chest).is_some());
                let worn = Slot::ALL
                    .iter()
                    .filter(|&&s| inv.equipped(s).is_some())
                    .count();
                assert_eq!(worn, 1 + armour.len());
                // No light is worn: the torch waits in the pack.
                assert_eq!(inv.light(), None);
                assert_eq!(inv.free_backpack_cells(), BACKPACK_SIZE - 1);
                let torch = inv.get(Place::Backpack(0)).expect("a torch in the pack");
                assert_eq!(torch.light(), Some(LightSource::Torch));
                assert_plain_tool(torch);
                let belt: Vec<&Item> = (0..BELT_SIZE)
                    .filter_map(|i| inv.get(Place::Belt(i)))
                    .collect();
                let health = belt
                    .iter()
                    .filter(|it| {
                        matches!(it.kind, ItemKind::Consumable(Consumable::HealthPotion(_)))
                    })
                    .count();
                let mana = belt
                    .iter()
                    .filter(|it| matches!(it.kind, ItemKind::Consumable(Consumable::ManaPotion(_))))
                    .count();
                assert_eq!(health, 2);
                assert_eq!(mana, usize::from(class == Class::Mage));
                assert_eq!(belt.len(), health + mana);

                for (_, it) in inv.items() {
                    assert_eq!(it.rarity, Rarity::Common);
                    assert!(it.bonuses.is_zero(), "{}", it.name);
                    assert!(it.enchants.is_empty(), "{}", it.name);
                    assert_eq!(it.item_level, 1);
                    let s = it.summary();
                    assert!(s.len() <= 60 && s.is_ascii(), "{s}");
                    assert!(it.name.len() <= NAME_MAX && it.name.is_ascii());
                }
                // The run's ids moved on past every one the kit used.
                let top = inv.items().map(|(_, it)| it.id).max().unwrap();
                assert!(ids.next() > top);
            }
        }
    }

    #[test]
    fn a_starter_weapon_fells_a_skeleton_in_five_to_eight_blows() {
        let skeleton = enemy_stats(EnemyKind::Skeleton, false, 1).max_health;
        let ghoul = enemy_stats(EnemyKind::Ghoul, false, 1).max_health;
        for class in Class::ALL {
            for seed in 0..20 {
                let c = starting_character(class, seed, &mut ItemIds::new());
                let main = c.inventory.equipped(Slot::MainHand).unwrap();
                let hit = mid_damage(main);
                let n = blows(hit, skeleton);
                assert!((5..=8).contains(&n), "{class:?}: {hit} a hit, {n} blows");
                assert!(blows(hit, ghoul) <= n);
            }
        }
    }

    #[test]
    fn ids_stay_unique_across_a_run() {
        let mut ids = ItemIds::new();
        let c = starting_character(Class::Mage, 5, &mut ids);
        let mut seen: HashSet<_> = c.inventory.items().map(|(_, it)| it.id).collect();
        let mut rng = Rng::new(5);
        for depth in 1..=10 {
            for source in SOURCES {
                for item in roll(source, depth, Class::Mage, &mut rng, &mut ids) {
                    assert!(seen.insert(item.id));
                }
            }
        }
    }

    /// A trophy made for `class` at `depth` from a fresh stream of `seed`.
    fn a_trophy(class: Class, depth: u32, seed: u64) -> Item {
        trophy(class, depth, &mut Rng::new(seed), &mut ItemIds::new())
    }

    #[test]
    fn a_trophy_is_the_same_from_the_same_stream() {
        for seed in 0..20 {
            assert_eq!(
                a_trophy(Class::Ranger, 5, seed),
                a_trophy(Class::Ranger, 5, seed)
            );
        }
        // The stream moves on past it, and the next is another.
        let (mut rng, mut ids) = (Rng::new(3), ItemIds::new());
        let first = trophy(Class::Ranger, 10, &mut rng, &mut ids);
        let second = trophy(Class::Ranger, 10, &mut rng, &mut ids);
        assert_ne!(first.id, second.id);
        assert_ne!((first.name, first.bonuses), (second.name, second.bonuses));
        // Some variety in the names.
        let names: HashSet<String> = (0..40)
            .map(|s| a_trophy(Class::Ranger, 5, s).name)
            .collect();
        assert!(names.len() >= 4, "{names:?}");
    }

    #[test]
    fn a_trophy_is_a_legendary_worn_as_a_trinket_and_named_for_the_lord() {
        let lord = combat::Enemy::new(EnemyKind::Lord, false, 5, engine::glam::Vec2::ZERO);
        let lord = crate::hud::enemy_name(&lord);
        assert_eq!(lord, BOSS_NAME);
        for depth in [1, 5, 10, 25, 60] {
            for seed in 0..30 {
                let t = a_trophy(Class::Ranger, depth, seed);
                assert_sane(&t, depth);
                assert_eq!(t.kind, ItemKind::Trophy);
                assert_eq!(t.rarity, Rarity::Legendary);
                assert_eq!(t.slots(), &[Slot::Trinket]);
                assert!(t.name.ends_with(&format!(" of the {lord}")), "{}", t.name);
                assert!(t.summary().starts_with("Legendary Trophy  +"));
            }
        }
        // It goes on, and in the trinket's place.
        let mut ch = Character::new("Test", Class::Ranger);
        let at = ch.inventory.add(a_trophy(Class::Ranger, 5, 1)).unwrap();
        assert_eq!(ch.inventory.equip(at), Ok(Slot::Trinket));
        assert!(ch.inventory.equipped(Slot::Trinket).is_some());
    }

    #[test]
    fn a_trophy_leans_on_the_hunter_s_dexterity_and_agility() {
        let (dex, agi) = (Attribute::Dexterity, Attribute::Agility);
        for seed in 0..50 {
            let t = a_trophy(Class::Ranger, 1, seed);
            let b = t.bonuses;
            assert!((4..=6).contains(&b.get(dex)) && (4..=6).contains(&b.get(agi)));
            // Three more besides, smaller.
            let rest: Vec<i32> = Attribute::ALL
                .into_iter()
                .filter(|&a| a != dex && a != agi)
                .map(|a| b.get(a))
                .filter(|&v| v != 0)
                .collect();
            assert_eq!(rest.len(), TROPHY_REST_COUNT, "{}", t.name);
            assert!(rest.iter().all(|v| (2..=4).contains(v)), "{rest:?}");
        }
        // More than a legendary trinket gives them, on average, as deep.
        let sum = |items: &[Item]| {
            items
                .iter()
                .map(|i| (i.bonuses.get(dex) + i.bonuses.get(agi)) as f32)
                .sum::<f32>()
                / items.len() as f32
        };
        let trophies: Vec<Item> = (0..200).map(|s| a_trophy(Class::Ranger, 5, s)).collect();
        let mut rng = Rng::new(9);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Ranger, 5);
        let trinkets: Vec<Item> = (0..200)
            .map(|_| smith.jewel(ItemKind::Trinket, Rarity::Legendary))
            .collect();
        assert!(sum(&trophies) > 1.5 * sum(&trinkets));
    }

    #[test]
    fn a_trophy_grows_with_depth() {
        let total = |depth: u32| -> i32 {
            (0..100)
                .map(|s| {
                    a_trophy(Class::Ranger, depth, s)
                        .bonuses
                        .0
                        .iter()
                        .sum::<i32>()
                })
                .sum()
        };
        let (first, fifth, tenth, deep) = (total(1), total(5), total(10), total(30));
        assert!(first < fifth && fifth < tenth && tenth < deep);
        // As other loot's bonuses grow: 12% a floor.
        let expect = 1.0 + BONUS_SCALING * 9.0;
        let grown = tenth as f32 / first as f32;
        assert!((grown - expect).abs() < 0.1, "{grown} against {expect}");
    }
}
