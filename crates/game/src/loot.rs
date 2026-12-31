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
//! - **What it is made as.** Every piece but a weapon is made as one of the
//!   bases for where it goes ([`crate::gear`]): a helm, a coif, a hood or a
//!   cowl for the head, a buckler or a tower shield, a tome or an orb. The
//!   base sets its name, how much of the usual armour it carries, and the
//!   attribute it always favours, if it has one. Most of the time the base
//!   is one that suits the class, as with weapons.
//! - **What kind of item.** Gear leans towards the class: most weapons and
//!   off-hand pieces are ones the class fights with, most of what is made
//!   for the back is what the class wears there (a quiver or a cloak for
//!   the Ranger, a cloak for the others), and every piece's first bonus is
//!   on an attribute the class leans on. The Ranger's bow takes both hands,
//!   so most of what would have been an off-hand piece is made for the back
//!   instead. Health potions are the
//!   only healing, sized to restore about a quarter to a third of a starting
//!   character's health on the first floor; mana potions turn up mostly for
//!   the Mage; sight elixirs are uncommon, and as often as one there is
//!   one of the [`FOR_ANYONE`] in its place; a waystone, which opens a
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
//! - **Valuables.** Jewellery that is only for selling
//!   ([`crate::valuables`]) is a find on top of the rest, as a light is:
//!   drawn for last, so it takes nothing's place. Its home is the
//!   [`Trove`], a coffer or a reliquary standing somewhere on a floor, of
//!   which most of what it holds is valuables; a chest holds one now and
//!   then, a secret chest more often, a sub-boss about one time in three
//!   and a layer's boss always. A floor pays about one and a half.

use crate::{
    bestiary::Rank,
    classes::Wearer,
    combat::{self, EnemyKind},
    enchants::{self, Enchant, Enchantment},
    forms::Form,
    gear::{Base, Make, Piece},
    items::{
        Attribute, Attributes, BackKind, Character, Class, Consumable, Item, ItemIds, ItemKind,
        LightSource, NameWords, OffHandKind, Rarity, Slot, Valuable, WeaponKind,
    },
    modifiers::{Modification, Modifier},
    relics::{Made, Relic},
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
    /// A coffer or a reliquary, broken open: few stand on a floor, each
    /// holds something, and most of it is valuables.
    Trove(Trove),
}

/// A container that is not a chest, standing here and there on a floor:
/// where the dungeon's valuables mostly are. Every kind and what sets it
/// apart is one [`TroveDef`] row ([`Trove::def`]); the thing that stands
/// on the floor is a prop ([`crate::decor::PropKind`]) that names its
/// trove.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trove {
    /// An iron-bound strongbox somebody hid and never came back for.
    Coffer,
    /// A gilt casket for a saint's bones, and for what was laid up with
    /// them: fewer, and richer.
    Reliquary,
}

/// Everything that is one kind of trove's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TroveDef {
    pub name: &'static str,
    /// How many things it holds: a sure number, then the chance of one
    /// more, and of one more again after that.
    pub holds: (usize, f32, f32),
    /// The share of what it holds that is valuables.
    pub valuables: f32,
    /// What the rest of what it holds is rolled as.
    pub rest: Source,
    /// How lucky its rarity rolls are, before depth: 1 for an ordinary
    /// enemy (see [`luck`]).
    pub luck: f32,
}

impl Trove {
    /// Every kind, in declaration order.
    #[cfg(test)]
    pub const ALL: [Trove; 2] = [Trove::Coffer, Trove::Reliquary];

    /// Its row. A coffer is as lucky as a chest and holds what a chest
    /// might where it holds no valuable; a reliquary is luckier than any
    /// chest in an ordinary room, and nearly all it holds is valuables.
    pub const fn def(self) -> &'static TroveDef {
        match self {
            Self::Coffer => &TroveDef {
                name: "Coffer",
                holds: (1, 0.25, 0.0),
                valuables: 0.6,
                rest: Source::Chest { secret: false },
                luck: 1.9,
            },
            Self::Reliquary => &TroveDef {
                name: "Reliquary",
                holds: (1, 0.4, 0.15),
                valuables: 0.85,
                rest: Source::Chest { secret: false },
                luck: 2.6,
            },
        }
    }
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
    who: impl Into<Wearer>,
    rng: &mut Rng,
    ids: &mut ItemIds,
) -> Vec<Item> {
    let who = who.into();
    let odds = Odds::of(source, who.kin(), depth);
    let count = drop_count(source, odds.total() / 100.0, rng);
    let luck = luck(source);
    let valuables = valuable_share(source);
    let mut smith = Smith::new(rng, ids, who, depth);
    let mut items: Vec<Item> = (0..count)
        .map(|i| {
            // The sources that are a fight or a find in themselves always
            // lead with a piece of gear worth comparing, and a sub-boss's or
            // boss's is never below its floor.
            if i == 0 && promises_gear(source) {
                let rarity = smith.rarity_at_least(luck, lead_floor(source));
                return smith.gear(rarity);
            }
            // A trove's own: most of what it holds is valuables. Nothing
            // is drawn for this from any other source, so theirs come out
            // as they did before there were troves.
            if valuables > 0.0 && smith.rng.chance(valuables) {
                let rarity = smith.rarity(luck);
                return smith.valuable(rarity);
            }
            match smith.rng.weighted(&odds.weights()) {
                1 => smith.waystone(),
                2 => smith.health_potion(),
                3 => smith.mana_potion(),
                4 => smith.elixir_find(),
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
    // And a valuable after even that, on the same terms: a find on top of
    // the rest, where there is room.
    let find = valuable_find(source);
    if find > 0.0 && smith.rng.chance(find) && items.len() < room(source) {
        let rarity = smith.rarity(luck);
        items.push(smith.valuable(rarity));
    }
    items
}

/// The share of a source's own items that are valuables: a trove's, and
/// nothing's else.
fn valuable_share(source: Source) -> f32 {
    match source {
        Source::Trove(trove) => trove.def().valuables,
        Source::Enemy { .. } | Source::Chest { .. } | Source::Breakable => 0.0,
    }
}

/// The chance a source holds one valuable beside whatever else it gives.
/// A trove's are among its own items ([`valuable_share`]), so it has none
/// on top. With a floor's troves they come to about one and a half
/// valuables a floor (see `a_floor_pays_a_valuable_or_two`).
fn valuable_find(source: Source) -> f32 {
    match source {
        Source::Trove(_) => 0.0,
        Source::Breakable => VALUABLE_BREAKABLE,
        Source::Chest { secret: false } => VALUABLE_CHEST,
        Source::Chest { secret: true } => VALUABLE_SECRET,
        Source::Enemy { kind, elite } => match kind.def().rank {
            Rank::Boss => VALUABLE_BOSS,
            Rank::SubBoss => VALUABLE_SUB_BOSS,
            Rank::Ordinary if elite => VALUABLE_ELITE,
            Rank::Ordinary => 0.0,
        },
    }
}

/// A valuable's chance in a smashed barrel, crate or urn, a chest and a
/// secret chest, and on an elite, a sub-boss and a layer's boss. An
/// ordinary enemy never carries one.
const VALUABLE_BREAKABLE: f32 = 0.003;
const VALUABLE_CHEST: f32 = 0.03;
const VALUABLE_SECRET: f32 = 0.1;
const VALUABLE_ELITE: f32 = 0.04;
const VALUABLE_SUB_BOSS: f32 = 0.35;
const VALUABLE_BOSS: f32 = 1.0;

/// The most items `source` holds with a light found among them: one for a
/// breakable, as ever, else [`MAX_DROP`].
fn room(source: Source) -> usize {
    match source {
        Source::Breakable => 1,
        Source::Enemy { .. } | Source::Chest { .. } | Source::Trove(_) => MAX_DROP,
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
        Source::Enemy { kind, .. } if kind.is_boss() => (0.0, LANTERN_BOSS),
        Source::Enemy { .. } => (0.0, 0.0),
        // A trove is for treasure, not tools.
        Source::Trove(_) => (0.0, 0.0),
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
/// anything at all; one of a pack has only its share of it.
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
        Source::Enemy { kind, elite } => match kind.def().rank {
            // A boss ends a layer of five floors, so it pays the most.
            Rank::Boss => (4, 0.5, &[0.2]),
            Rank::SubBoss => (2, 0.5, &[]),
            // What passes for a chest has swallowed what one would hold.
            Rank::Ordinary if kind.ambush().is_some() => {
                (1, if elite { 0.35 } else { 0.0 }, &[0.1])
            }
            Rank::Ordinary if elite => (0, ELITE_DROP_CHANCE * thinning, &[0.2]),
            // One of a pack has its share of the chance, so a pack drops
            // about what one enemy does.
            Rank::Ordinary => (
                0,
                ENEMY_DROP_CHANCE * kind.kill_share(false) * thinning,
                &[],
            ),
        },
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
        // Few stand on a floor, and none is empty.
        Source::Trove(trove) => {
            let (sure, first, second) = trove.def().holds;
            return n_of(sure, &[first, second], rng);
        }
    };
    let chain: Vec<f32> = std::iter::once(first).chain(more.iter().copied()).collect();
    n_of(sure, &chain, rng)
}

/// `sure`, and one more for each of `chain`'s chances that comes off, each
/// tried only if the one before did; never more than [`MAX_DROP`].
fn n_of(sure: usize, chain: &[f32], rng: &mut Rng) -> usize {
    let mut n = sure;
    for &p in chain {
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
        Source::Breakable | Source::Trove(_) => false,
    }
}

/// The lowest rarity the first item from `source` can be: uncommon from a
/// sub-boss, rare from a boss, else any.
fn lead_floor(source: Source) -> Rarity {
    match source {
        Source::Enemy { kind, .. } => match kind.def().rank {
            Rank::Boss => Rarity::Rare,
            Rank::SubBoss => Rarity::Uncommon,
            Rank::Ordinary => Rarity::Common,
        },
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
            let base = kind.def().luck;
            if elite { base * 1.6 } else { base }
        }
        Source::Chest { secret: false } => 1.9,
        Source::Chest { secret: true } => 3.4,
        Source::Breakable => 0.7,
        Source::Trove(trove) => trove.def().luck,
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
        // What a trove holds beside its valuables is rolled as its row
        // says.
        if let Source::Trove(trove) = source {
            return Self::of(trove.def().rest, class, depth);
        }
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
            Source::Trove(_) => unreachable!("a trove's odds are its row's"),
        };
        let mana = if class.def().spends_mana {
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
/// Tells an item's modifiers from everything else rolled for it.
const MODIFIER_SALT: u64 = 0x30D1_F1E5;
/// Tells what is found in a sight elixir's place from everything else.
const ELIXIR_SALT: u64 = 0xE11C_514E;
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

/// Seconds from one attack with `kind` to the next, as combat swings it.
fn attack_time(kind: WeaponKind) -> f32 {
    let w = combat::Weapon::of(kind, 1.0);
    w.windup + w.recover
}

/// How much harder each rarity tier hits than a common.
fn rarity_damage(rarity: Rarity) -> f32 {
    rarity.def().damage
}

/// How much more armour each rarity tier gives than a common.
fn rarity_armour(rarity: Rarity) -> f32 {
    rarity.def().armour
}

/// The middle of the damage range of a weapon of `kind` and `rarity` at
/// `depth`, before its own roll.
pub(crate) fn weapon_mid(kind: WeaponKind, rarity: Rarity, depth: u32) -> f32 {
    kind.def().damage_per_second * attack_time(kind) * depth_scale(depth) * rarity_damage(rarity)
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

/// The off-hand piece that goes with `class`'s weapons. The Ranger has
/// none: a bow takes both hands.
pub(crate) fn class_off_hand(class: Class) -> Option<OffHandKind> {
    class.def().off_hand
}

/// What `class` wears on its back. Anyone may wear a cloak; the quiver is
/// the Ranger's.
pub(crate) fn class_backs(class: Class) -> &'static [BackKind] {
    class.def().backs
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
        modifiers: Vec::new(),
    }
}

/// The consumables anyone can use that are found where a sight elixir might
/// have been, and sold in turns. The first is the only one the merchant
/// always has.
pub(crate) const FOR_ANYONE: [fn(&mut Smith<'_>) -> Item; 5] = [
    |smith| smith.fighters_tonic(),
    |smith| smith.frost_flask(),
    |smith| smith.barbed_oil(),
    |smith| smith.black_candle(),
    |smith| smith.floor_chart(),
];

/// Makes items for one character's class at one depth: names, rarities,
/// damage, armour and bonuses. Every item takes the next id from `ids`.
pub(crate) struct Smith<'a> {
    pub(crate) rng: &'a mut Rng,
    ids: &'a mut ItemIds,
    /// The class the goods lean to: whoever they are for's own, or the one
    /// nearest to how they fight ([`Wearer::kin`]).
    class: Class,
    /// The floor depth items are made for; also their item level.
    pub(crate) depth: u32,
    /// Whether the weapons it makes lean to the class's own: not for one
    /// who may take up none (Ironfist).
    armed: bool,
    /// The kinds of weapon it leans to ([`Wearer::weapons`]).
    weapons: Vec<WeaponKind>,
    /// Whether it makes no plate and no mail: for one who may not wear them
    /// (Well Disciplined).
    light: bool,
    /// How many times as lucky as anyone else whoever finds it is
    /// ([`Wearer::luck`]).
    fortune: f32,
    /// Whoever they are for, for what a modifier and an enchant ask.
    who: Wearer,
}

impl<'a> Smith<'a> {
    pub(crate) fn new(
        rng: &'a mut Rng,
        ids: &'a mut ItemIds,
        who: impl Into<Wearer>,
        depth: u32,
    ) -> Self {
        let who = who.into();
        Self {
            rng,
            ids,
            class: who.kin(),
            depth,
            armed: who.armed,
            weapons: who.weapons(),
            light: who.light,
            fortune: who.luck,
            who,
        }
    }

    /// A rarity, with `luck` (1 for an ordinary enemy) raised by depth and
    /// by who finds it, the two together no further than depth alone can
    /// take it: a Barter Rogue finds on the first floor what others do on
    /// the thirty-first, and never better than anyone could.
    pub(crate) fn rarity(&mut self, luck: f32) -> Rarity {
        self.rarity_at_least(luck, Rarity::Common)
    }

    /// A rarity as [`Smith::rarity`] rolls it, but never below `floor`: the
    /// tiers under it are struck out and the rest keep their odds against
    /// each other. One roll, so it stays deterministic for the stream.
    pub(crate) fn rarity_at_least(&mut self, luck: f32, floor: Rarity) -> Rarity {
        let deeper = 1.0 + LUCK_PER_DEPTH * self.depth.max(1).saturating_sub(1) as f32;
        let mut weights = rarity_weights(luck * (deeper * self.fortune).min(LUCK_DEPTH_CAP));
        weights[..floor as usize].fill(0.0);
        Rarity::ALL[self.rng.weighted(&weights)]
    }

    /// A piece of gear of `rarity`, of any kind, leaning towards the class.
    pub(crate) fn gear(&mut self, rarity: Rarity) -> Item {
        match self.rng.weighted(&GEAR_WEIGHTS) {
            0 => {
                let kind = if self.armed {
                    let own = self.weapons.clone();
                    self.lean(&own, &WeaponKind::ALL)
                } else {
                    *self.rng.pick(&WeaponKind::ALL)
                };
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
    /// No quiver for one who may take up no bow.
    fn back_piece(&mut self, rarity: Rarity) -> Item {
        let all: &[BackKind] = if self.armed {
            &BackKind::ALL
        } else {
            &[BackKind::Cloak]
        };
        let kind = self.lean(class_backs(self.class), all);
        self.back(kind, rarity)
    }

    /// A base for `piece` ([`crate::gear`]): one that suits the class
    /// [`CLASS_LEAN`] of the time, else one of the rest, drawn by the
    /// bases' weights either way. Never plate or mail for one who may not
    /// wear them.
    pub(crate) fn base(&mut self, piece: Piece) -> Base {
        let mut all = Base::of(piece);
        if self.light {
            all.retain(|b| !b.def().make.is_some_and(Make::is_heavy));
        }
        let (own, rest): (Vec<Base>, Vec<Base>) = all.iter().partition(|b| b.suits(self.class));
        let from = if rest.is_empty() || (!own.is_empty() && self.rng.chance(CLASS_LEAN)) {
            own
        } else {
            rest
        };
        let weights: Vec<f32> = from.iter().map(|b| b.def().weight).collect();
        from[self.rng.weighted(&weights)]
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

    /// A weapon of `kind` in one of its forms ([`crate::forms`]), drawn by
    /// their weights: named for it, hitting as hard as it does against the
    /// kind's usual `mid`, with a bonus on the attribute it favours.
    fn make_weapon(&mut self, kind: WeaponKind, rarity: Rarity, mid: f32, plain: bool) -> Item {
        let forms: Vec<Form> = Form::of(kind).collect();
        let weights: Vec<f32> = forms.iter().map(|f| f.def().weight).collect();
        let form = forms[self.rng.weighted(&weights)];
        // A plain weapon is the kind's usual, whatever it is called.
        let form = if plain { Form::plain(kind) } else { form };
        self.arm(form, rarity, mid * form.def().damage, plain)
    }

    /// A weapon made as `form`, its damage about `mid`.
    pub(crate) fn arm(&mut self, form: Form, rarity: Rarity, mid: f32, plain: bool) -> Item {
        let (min_damage, max_damage) = damage_range(mid);
        let item = ItemKind::Weapon {
            kind: form.kind(),
            min_damage,
            max_damage,
        };
        self.make_named(&[form.name()], rarity, item, plain, form.def().own)
    }

    /// An off-hand piece, made as one of its kind's bases. Shields carry
    /// armour, a buckler less and a tower shield more; a focus carries a
    /// bonus on the attribute it favours instead. (A torch is a plain
    /// tool: [`torch`].)
    pub(crate) fn off_hand(&mut self, kind: OffHandKind, rarity: Rarity) -> Item {
        if kind == OffHandKind::Torch {
            return self.torch();
        }
        let base = self.base(Piece::OffHand(kind));
        self.off_hand_as(base, kind, rarity)
    }

    /// [`Smith::off_hand`] made as `base`, one of `kind`'s.
    fn off_hand_as(&mut self, base: Base, kind: OffHandKind, rarity: Rarity) -> Item {
        let armour = match kind {
            OffHandKind::Shield => self.armour_value(SHIELD_ARMOUR * base.armour(), rarity),
            OffHandKind::Focus | OffHandKind::Torch => 0,
        };
        self.make_as(base, rarity, ItemKind::OffHand { kind, armour })
    }

    /// A piece for the back, made as one of its kind's bases. A cloak
    /// carries a little armour, a cape or a shroud less with a bonus of
    /// its own; a quiver carries a bonus on the attribute it favours
    /// instead.
    pub(crate) fn back(&mut self, kind: BackKind, rarity: Rarity) -> Item {
        let base = self.base(Piece::Back(kind));
        self.back_as(base, kind, rarity)
    }

    /// [`Smith::back`] made as `base`, one of `kind`'s.
    fn back_as(&mut self, base: Base, kind: BackKind, rarity: Rarity) -> Item {
        let armour = match kind {
            BackKind::Cloak => self.armour_value(CLOAK_ARMOUR * base.armour(), rarity),
            BackKind::Quiver => 0,
        };
        self.make_as(base, rarity, ItemKind::Back { kind, armour })
    }

    fn relic(&mut self, relic: Relic) -> Item {
        let mut item = self.legendary_as(relic.def().made);
        item.name = relic.def().name.to_string();
        item.enchants.truncate(1);
        item
    }

    /// A legendary piece made as `made`.
    pub(crate) fn legendary_as(&mut self, made: Made) -> Item {
        let rarity = Rarity::Legendary;
        match made {
            Made::Weapon(form) => {
                let mid = weapon_mid(form.kind(), rarity, self.depth) * form.def().damage;
                self.arm(form, rarity, mid, false)
            }
            Made::Gear(base) => match base.def().piece {
                Piece::Armour(_) => self.armour_as(base, rarity),
                Piece::OffHand(kind) => self.off_hand_as(base, kind, rarity),
                Piece::Back(kind) => self.back_as(base, kind, rarity),
                Piece::Amulet => self.make_as(base, rarity, ItemKind::Amulet),
                Piece::Ring => self.make_as(base, rarity, ItemKind::Ring),
                Piece::Trinket => self.make_as(base, rarity, ItemKind::Trinket),
            },
        }
    }

    /// An armour piece for `slot`, which should be one of [`Slot::ARMOUR`],
    /// made as one of the slot's bases: plate, mail, leather or cloth.
    pub(crate) fn armour(&mut self, slot: Slot, rarity: Rarity) -> Item {
        let base = self.base(Piece::Armour(slot));
        self.armour_as(base, rarity)
    }

    /// An armour piece made as `base`, which should be a base for an
    /// armour slot.
    pub(crate) fn armour_as(&mut self, base: Base, rarity: Rarity) -> Item {
        let Piece::Armour(slot) = base.def().piece else {
            unreachable!("{base:?} is not armour");
        };
        let armour = self.armour_value(base_armour(slot) * base.armour(), rarity);
        self.make_as(base, rarity, ItemKind::Armour { slot, armour })
    }

    /// A plain common armour piece with no bonuses and no roll, made as
    /// the class's own where it shows (a Mage starts in a robe) and
    /// otherwise as a base that suits it. It carries what its base does:
    /// a robe turns less than a hauberk from the first.
    fn starter_armour(&mut self, slot: Slot) -> Item {
        let base = match slot {
            Slot::Chest => self.class.def().chest,
            _ => self.base(Piece::Armour(slot)),
        };
        let armour = (base_armour(slot) * base.armour() * armour_scale(self.depth))
            .round()
            .max(1.0) as u32;
        self.make(
            &[base.name()],
            Rarity::Common,
            ItemKind::Armour { slot, armour },
            true,
        )
    }

    /// A plain common off-hand piece of `kind`, with no bonuses and no roll
    /// of its armour, made as the lightest of its bases: a buckler, where
    /// it is a shield.
    fn starter_off_hand(&mut self, kind: OffHandKind) -> Item {
        let base = Base::of(Piece::OffHand(kind))
            .into_iter()
            .min_by(|a, b| a.armour().total_cmp(&b.armour()))
            .expect("every off-hand piece has a base");
        let armour = match kind {
            OffHandKind::Shield => (SHIELD_ARMOUR * base.armour() * armour_scale(self.depth))
                .round()
                .max(1.0) as u32,
            OffHandKind::Focus | OffHandKind::Torch => 0,
        };
        let item = ItemKind::OffHand { kind, armour };
        self.make(&[base.name()], Rarity::Common, item, true)
    }

    /// `base` armour grown by depth and rarity, rolled a little either side.
    fn armour_value(&mut self, base: f32, rarity: Rarity) -> u32 {
        let value = base * armour_scale(self.depth) * rarity_armour(rarity);
        (value * self.rng.range(0.9, 1.1)).round().max(1.0) as u32
    }

    /// An amulet, ring or trinket (`kind` says which), made as one of its
    /// bases. These carry one more bonus than other gear, having nothing
    /// else: the one on the attribute the base favours.
    pub(crate) fn jewel(&mut self, kind: ItemKind, rarity: Rarity) -> Item {
        let piece = Piece::of(&kind).expect("an amulet, a ring or a trinket");
        let base = self.base(piece);
        self.make_as(base, rarity, kind)
    }

    /// A valuable of `rarity` (see [`crate::valuables`]): its kind drawn
    /// by the kinds' weights.
    pub(crate) fn valuable(&mut self, rarity: Rarity) -> Item {
        let kind = Valuable::ALL[self.rng.weighted(&Valuable::weights())];
        self.valuable_of(kind, rarity)
    }

    /// A valuable of `kind` and `rarity`, named for what its rarity makes
    /// it of ("Silver Brooch"). It carries no bonus and no enchant: its
    /// rarity is all its worth.
    pub(crate) fn valuable_of(&mut self, kind: Valuable, rarity: Rarity) -> Item {
        let word = *self.rng.pick(crate::valuables::words(rarity));
        Item {
            id: self.ids.next(),
            name: format!("{word} {}", kind.name()),
            rarity,
            kind: ItemKind::Valuable(kind),
            bonuses: Attributes::ZERO,
            item_level: self.depth,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    /// A health potion sized for the depth.
    pub(crate) fn health_potion(&mut self) -> Item {
        let amount = potion_amount(HEALTH_POTION, HEALTH_POTION_DEPTH, self.depth);
        self.consumable(Consumable::HealthPotion(amount))
    }

    /// A mana potion sized for the depth.
    pub(crate) fn mana_potion(&mut self) -> Item {
        let amount = potion_amount(MANA_POTION, DEPTH_SCALING, self.depth);
        self.consumable(Consumable::ManaPotion(amount))
    }

    /// An elixir that shows secret doors for a while.
    pub(crate) fn sight_elixir(&mut self) -> Item {
        self.consumable(Consumable::SightElixir)
    }

    /// What is found where a sight elixir might be: one half the time, else
    /// one of the [`FOR_ANYONE`]. Drawn apart, so everything else a seed
    /// gives comes out as it did when it was always the elixir.
    fn elixir_find(&mut self) -> Item {
        let mut apart = Rng::for_floor(self.rng.clone().next_u64(), self.depth, ELIXIR_SALT);
        if apart.chance(0.5) {
            self.sight_elixir()
        } else {
            apart.pick(&FOR_ANYONE)(self)
        }
    }

    /// A tonic that refills stamina.
    pub(crate) fn fighters_tonic(&mut self) -> Item {
        self.consumable(Consumable::FightersTonic)
    }

    /// A flask to throw, that chills where it bursts.
    pub(crate) fn frost_flask(&mut self) -> Item {
        self.consumable(Consumable::FrostFlask)
    }

    /// Oil for any weapon, that makes its hits bleed.
    pub(crate) fn barbed_oil(&mut self) -> Item {
        self.consumable(Consumable::BarbedOil)
    }

    /// A candle that puts a Death Mark on an enemy.
    pub(crate) fn black_candle(&mut self) -> Item {
        self.consumable(Consumable::BlackCandle)
    }

    /// A chart of the floor it is read on.
    pub(crate) fn floor_chart(&mut self) -> Item {
        self.consumable(Consumable::FloorChart)
    }

    /// A smoke bomb, for a Rogue to vanish in.
    pub(crate) fn smoke_bomb(&mut self) -> Item {
        self.consumable(Consumable::SmokeBomb)
    }

    /// A vial of venom for a Rogue's blades.
    pub(crate) fn venom_vial(&mut self) -> Item {
        self.consumable(Consumable::VenomVial)
    }

    /// A waystone: set down, it opens a portal to town and back.
    pub(crate) fn waystone(&mut self) -> Item {
        self.consumable(Consumable::Waystone)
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

    /// `what`, named for its kind, and for a potion, which holds an amount,
    /// with the word for its size at the depth before.
    fn consumable(&mut self, what: Consumable) -> Item {
        let size = if what.amount().is_some() {
            potion_size(self.depth)
        } else {
            ""
        };
        Item {
            id: self.ids.next(),
            name: format!("{size}{}", what.def().name),
            rarity: Rarity::Common,
            kind: ItemKind::Consumable(what),
            bonuses: Attributes::ZERO,
            item_level: self.depth,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    /// A new item of `kind` made as `base`: named for it, with rolled
    /// bonuses and one more on the attribute the base favours, if any.
    fn make_as(&mut self, base: Base, rarity: Rarity, kind: ItemKind) -> Item {
        self.make_named(&[base.name()], rarity, kind, false, base.def().own)
    }

    /// A new item with a rolled name (from the `base` names) and, unless
    /// `plain`, rolled bonuses.
    fn make(&mut self, base: &[&str], rarity: Rarity, kind: ItemKind, plain: bool) -> Item {
        self.make_named(base, rarity, kind, plain, None)
    }

    /// As [`Smith::make`], with one bonus more on `own` unless `plain`.
    fn make_named(
        &mut self,
        base: &[&str],
        rarity: Rarity,
        kind: ItemKind,
        plain: bool,
        own: Option<Attribute>,
    ) -> Item {
        let id = self.ids.next();
        let base = *self.rng.pick(base);
        let name = match rarity.def().name_words {
            NameWords::Plain => format!("{} {base}", self.rng.pick(&PLAIN_WORDS)),
            NameWords::Dark => format!("{} {base}", self.rng.pick(&DARK_WORDS)),
            NameWords::DarkWithEnding => format!(
                "{} {base} {}",
                self.rng.pick(&DARK_WORDS),
                self.rng.pick(&SUFFIXES)
            ),
        };
        let mut bonuses = if plain {
            Attributes::ZERO
        } else {
            self.bonuses(rarity, own)
        };
        // Drawn after everything else, and the name above drawn even when
        // the enchants replace it, so a common or uncommon piece comes out
        // of a stream exactly as it did before there were enchants.
        let enchants = if plain {
            Vec::new()
        } else {
            self.enchants(&kind, rarity)
        };
        let mut modifiers = if plain {
            Vec::new()
        } else {
            self.modifiers(&kind, rarity)
        };
        // All attributes is six bonuses like any others.
        modifiers.retain(|m| {
            let all = m.kind == Modifier::AllAttributes;
            if all {
                bonuses = bonuses.plus(Attributes([m.power as i32; 6]));
            }
            !all
        });
        let name = enchanted_name(base, &enchants).unwrap_or(name);
        Item {
            id,
            name,
            rarity,
            kind,
            bonuses,
            item_level: self.depth,
            enchants,
            modifiers,
        }
    }

    /// As many modifiers as `rarity` carries, chosen as [`Smith::enchants`]
    /// are, but never one that whoever it is for could not use. They come
    /// from a stream of their own beside the smith's, which is left as it
    /// was, so everything else made from a seed is what it always was.
    fn modifiers(&mut self, kind: &ItemKind, rarity: Rarity) -> Vec<Modification> {
        let mut rng = Rng::for_floor(self.rng.clone().next_u64(), self.depth, MODIFIER_SALT);
        let mut left: Vec<Modifier> = Modifier::ALL
            .into_iter()
            .filter(|m| m.fits(kind) && m.works_for(self.who))
            .collect();
        let mut out = Vec::new();
        for _ in 0..rarity.def().modifiers {
            let suited: Vec<Modifier> =
                left.iter().copied().filter(|m| m.suits(self.who)).collect();
            let from = if !suited.is_empty() && rng.chance(CLASS_LEAN) {
                &suited
            } else {
                &left
            };
            if from.is_empty() {
                break;
            }
            let chosen = *rng.pick(from);
            left.retain(|&m| m != chosen);
            let power = chosen.power(rarity, self.depth, rng.unit());
            out.push(Modification {
                kind: chosen,
                power,
            });
        }
        out
    }

    /// As many enchants as `rarity` carries, each of a different kind that
    /// `kind` may carry and whoever it is for could use
    /// ([`Enchant::works_for`]). Each is one that suits them
    /// [`CLASS_LEAN`] of the time when any is left that does, otherwise any
    /// that is left, so a kind they get nothing from turns up seldom
    /// but does turn up. Its power is rolled for the rarity and the depth.
    fn enchants(&mut self, kind: &ItemKind, rarity: Rarity) -> Vec<Enchantment> {
        let mut left = enchants::pool(kind);
        left.retain(|e| e.works_for(self.who));
        let mut out = Vec::new();
        for _ in 0..enchants::count(rarity) {
            if left.is_empty() {
                break;
            }
            let suited: Vec<Enchant> = left.iter().copied().filter(|e| e.suits(self.who)).collect();
            // Drawn whether or not it can matter, so that what someone has
            // trained never moves what is made after this.
            let leans = self.rng.chance(CLASS_LEAN);
            let chosen = if leans && !suited.is_empty() {
                *self.rng.pick(&suited)
            } else {
                *self.rng.pick(&left)
            };
            left.retain(|&e| e != chosen);
            let power = chosen.power(rarity, self.rng.unit());
            out.push(Enchantment {
                kind: chosen,
                power,
            });
        }
        out
    }

    /// Rarity sets how many attributes get a bonus and how big, depth makes
    /// them bigger; the first is always one the class leans on. `own` adds
    /// one more bonus, on the attribute the piece's base favours: the
    /// rolled ones go on the others, so no attribute gets two. A roll is
    /// drawn for each modifier too and thrown away: the one it took the
    /// place of.
    fn bonuses(&mut self, rarity: Rarity, own: Option<Attribute>) -> Attributes {
        let def = rarity.def();
        let (count, (lo, hi)) = (def.bonuses, def.bonus_range);
        let others = Attribute::ALL.len() - usize::from(own.is_some());
        let drawn = (count + def.modifiers).min(others);
        let mut order = Attribute::ALL;
        self.rng.shuffle(&mut order);
        let primary = *self.rng.pick(&self.class.primary_attributes());
        if let Some(p) = order.iter().position(|&a| a == primary) {
            order.swap(0, p);
        }
        let mut out = Attributes::ZERO;
        let rolled = order.into_iter().filter(|&a| Some(a) != own);
        for (i, a) in rolled.take(drawn).enumerate() {
            let bonus = self.bonus(lo, hi);
            if i < count {
                out.set(a, bonus);
            }
        }
        if let Some(a) = own {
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
        let boss = crate::bestiary::reigning(Rank::Boss, self.depth).def();
        let name = format!("{} of the {}", self.rng.pick(boss.trophies), boss.name);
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
            modifiers: Vec::new(),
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

/// The mean of one attribute bonus on a piece of `rarity` made for `depth`:
/// what each of its modifiers took the place of, and is worth.
pub(crate) fn mean_bonus(rarity: Rarity, depth: u32) -> f32 {
    let (lo, hi) = rarity.def().bonus_range;
    let scale = 1.0 + BONUS_SCALING * depth.max(1).saturating_sub(1) as f32;
    (lo + hi) as f32 / 2.0 * scale
}

/// Rarity weights, in [`Rarity::ALL`]'s order, for a roll with `luck`: each
/// rarity's drop weight, times `luck` to the power of its tier (its place
/// in that order). So legendaries, tiny at a luck of 1, gain on every other
/// tier as luck grows: a real event from a deep boss, all but unseen from
/// an ordinary enemy.
fn rarity_weights(luck: f32) -> [f32; Rarity::ALL.len()] {
    Rarity::ALL.map(|r| r.def().drop_weight * luck.powi(r as i32))
}

/// Salts the stream [`enchanted_kit`] is made from.
const KIT_SALT: u64 = 0xE7C4_A27D;

/// A valuable of every kind made for `depth`, each of the next rarity in
/// turn so every rarity is among them: for looking at valuables and at the
/// jeweller's prices (`--valuables`), not for play.
pub fn valuables_kit(class: Class, depth: u32, seed: u64, ids: &mut ItemIds) -> Vec<Item> {
    let mut rng = Rng::for_floor(seed, depth, KIT_SALT ^ 0x7A1);
    let mut smith = Smith::new(&mut rng, ids, class, depth);
    Valuable::ALL
        .into_iter()
        .enumerate()
        .map(|(i, kind)| smith.valuable_of(kind, Rarity::ALL[i % Rarity::ALL.len()]))
        .collect()
}

/// A piece of gear for every slot `class` fills, made for `depth`, each
/// rare, epic or legendary in turn, so every piece is enchanted: for
/// looking at enchants worn and at work (`--enchanted`), not for play.
pub fn enchanted_kit(
    who: impl Into<Wearer>,
    depth: u32,
    seed: u64,
    ids: &mut ItemIds,
) -> Vec<Item> {
    let who = who.into();
    let class = who.kin();
    let mut rng = Rng::for_floor(seed, depth, KIT_SALT ^ who.class as u64);
    let mut smith = Smith::new(&mut rng, ids, who, depth.max(1));
    let rarities = [Rarity::Rare, Rarity::Epic, Rarity::Legendary];
    let mut turn = 0;
    let mut next = || {
        turn += 1;
        rarities[turn % rarities.len()]
    };
    let weapon = who.starting();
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

/// A weapon of `form` and `rarity` made for `depth`: for looking at it in
/// the hand (`--hold`), not for play.
pub fn held_weapon(
    form: Form,
    rarity: Rarity,
    class: Class,
    depth: u32,
    seed: u64,
    ids: &mut ItemIds,
) -> Item {
    let mut rng = Rng::for_floor(seed, depth, KIT_SALT ^ 0xA2);
    let mid = weapon_mid(form.kind(), rarity, depth) * form.def().damage;
    Smith::new(&mut rng, ids, class, depth).arm(form, rarity, mid, false)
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
///
/// An Apprentice's is all for the kind of weapon they have made their own
/// ([`Wearer::kin`]): that weapon, what goes in the other hand with it if
/// it leaves one free (a shield, or a focus with a wand), the Mage's robe
/// and mana potion for a magic one, and no plate or mail for one who may
/// not wear them.
pub fn starting_character(who: impl Into<Wearer>, seed: u64, ids: &mut ItemIds) -> Character {
    let who = who.into();
    let class = who.class;
    let mut rng = Rng::for_floor(seed, 0, STARTER_SALT ^ class as u64);
    let name = *rng.pick(&NAMES);
    let mut character = Character::new(name, class);
    character.specialty = who.specialty;

    let mut smith = Smith::new(&mut rng, ids, who, 1);
    let mut gear = vec![
        smith.starter_weapon(who.starting()),
        smith.starter_armour(Slot::Chest),
    ];
    if smith.rng.chance(0.5) {
        let slot = *smith.rng.pick(&[Slot::Feet, Slot::Hands, Slot::Head]);
        gear.push(smith.starter_armour(slot));
    }
    let (health, mana) = who.kin().def().potions;
    let mut belt: Vec<Item> = (0..health).map(|_| smith.health_potion()).collect();
    belt.extend((0..mana).map(|_| smith.mana_potion()));
    // One who has practised with one kind of weapon has practised with what
    // goes beside it, too.
    if who.specialty.is_some_and(|kind| !kind.two_handed())
        && let Some(off) = class_off_hand(who.kin())
    {
        gear.push(smith.starter_off_hand(off));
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
    for item in belt {
        crate::ground::stow(inv, item).expect("an empty belt has room");
    }
    inv.add(torch).expect("an empty pack has room");
    character.health = character.max_health();
    character.mana = character.max_mana();
    character
}

// ---- the Big Game Hunter's trophy -------------------------------------------------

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

/// The relic `relic` (spec 4.5), made for `who` at `depth`: a legendary
/// piece of its make under its own name, with one enchant. Deterministic for
/// the state of `rng`; takes one id from `ids`.
pub fn relic(
    relic: Relic,
    who: impl Into<Wearer>,
    depth: u32,
    rng: &mut Rng,
    ids: &mut ItemIds,
) -> Item {
    Smith::new(rng, ids, who, depth).relic(relic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{Combat, enemy_stats},
        items::{BACKPACK_SIZE, BELT_SIZE, Place},
        traits::Trait,
    };
    use dungeon::{GenParams, SpawnKind};
    use std::collections::{HashMap, HashSet};

    const ORDINARY: [EnemyKind; 7] = [
        EnemyKind::Skeleton,
        EnemyKind::Ghoul,
        EnemyKind::Bloat,
        EnemyKind::Imp,
        EnemyKind::Gaoler,
        EnemyKind::Mourner,
        EnemyKind::Grub,
    ];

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
            Source::Trove(_) => true,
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
        !item.is_consumable() && item.light().is_none() && !item.is_valuable()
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
        assert_modifiers_sane(item);
        if item.light().is_some() {
            assert_plain_tool(item);
            return;
        }
        assert_eq!(item.item_level, depth, "{}", item.name);
        if item.is_valuable() {
            // Only for selling: nothing to wear, nothing it gives.
            assert!(item.bonuses.is_zero() && item.enchants.is_empty());
            assert!(item.slots().is_empty(), "{}", item.name);
            assert!(item.name.len() <= NAME_MAX, "{}", item.name);
            return;
        }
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
            ItemKind::Consumable(_) | ItemKind::Trophy | ItemKind::Valuable(_) => 0,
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
            let (lo, hi) = (
                e.kind.power(item.rarity, 0.0),
                e.kind.power(item.rarity, 1.0),
            );
            assert!((lo..=hi).contains(&e.power), "{}: {e:?}", item.name);
        }
    }

    /// The points of all attributes that went into `item`'s bonuses: nothing
    /// else gives a bonus to all six.
    fn all_attributes(item: &Item) -> i32 {
        item.bonuses.0.into_iter().min().unwrap()
    }

    /// A piece carries as many modifiers as its rarity gives, all different,
    /// each of a kind it may carry and of a power its rarity and depth can
    /// roll; one that is all attributes is in its bonuses and not listed. A
    /// potion, a trophy or a plain tool carries none.
    fn assert_modifiers_sane(item: &Item) {
        let want = match item.kind {
            ItemKind::Consumable(_) | ItemKind::Trophy | ItemKind::Valuable(_) => 0,
            _ => item.rarity.def().modifiers,
        };
        let mut had = item.modifiers.clone();
        if all_attributes(item) > 0 {
            had.push(Modification {
                kind: Modifier::AllAttributes,
                power: all_attributes(item) as u32,
            });
        }
        assert_eq!(had.len(), want, "{}: {had:?}", item.name);
        for (i, m) in had.iter().enumerate() {
            assert!(m.kind.fits(&item.kind), "{}: {m:?}", item.name);
            assert!(had[i + 1..].iter().all(|o| o.kind != m.kind), "{had:?}");
            let power = |t| m.kind.power(item.rarity, item.item_level, t);
            assert!((power(0.0)..=power(1.0)).contains(&m.power), "{m:?}");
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
        // Every one there is, so a new one is held to it as well.
        for kind in EnemyKind::ALL {
            let (floor, least) = match kind.def().rank {
                Rank::Boss => (Rarity::Rare, 4),
                Rank::SubBoss => (Rarity::Uncommon, 2),
                Rank::Ordinary => continue,
            };
            let source = Source::Enemy { kind, elite: false };
            assert_eq!(lead_floor(source), floor);
            for depth in [0, 1, 2, 5, 10, 25, 200] {
                let mut rng = Rng::new(depth as u64);
                let mut ids = ItemIds::new();
                let mut at_floor = 0;
                for _ in 0..2000 {
                    let items = roll(source, depth, Class::Barbarian, &mut rng, &mut ids);
                    assert!(items.len() >= least, "{source:?} gave {}", items.len());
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
    fn a_mimic_holds_what_a_chest_would() {
        let mimic = |elite| Source::Enemy {
            kind: EnemyKind::Mimic,
            elite,
        };
        for depth in [1, 12, 40] {
            let n = 500;
            assert_eq!(many(mimic(false), depth, Class::Mage, n, 4).len(), n);
            assert!(many(mimic(true), depth, Class::Mage, n, 4).len() > n);
        }
    }

    #[test]
    fn item_counts_rise_with_the_source() {
        let mean = |source| many(source, 1, Class::Ranger, 4000, 8).len() as f32 / 4000.0;
        let counts = LADDER.map(|(name, source)| (name, mean(source)));
        println!("items per roll on the first floor: {counts:?}");
        assert!(counts.windows(2).all(|w| w[0].1 < w[1].1), "{counts:?}");
        // A boss always gives four, and sometimes five or six (now and then
        // with a lantern among them), and a valuable on top wherever there
        // is room for one.
        let boss = counts[6].1;
        assert!((5.45..5.75).contains(&boss), "boss {boss}");
    }

    // ---- valuables and troves -------------------------------------------------

    /// What a floor's breakables and troves are rolled as, in the order they
    /// stand.
    fn floor_props(seed: u64, depth: u32) -> Vec<Source> {
        let floor = dungeon::generate(
            seed,
            &GenParams {
                depth,
                ..GenParams::default()
            },
        );
        let torches = crate::torches::place(&floor, seed);
        crate::decor::place(&floor, &torches, seed)
            .props
            .iter()
            .filter_map(|p| p.kind.holds())
            .collect()
    }

    /// The troves among them.
    fn floor_troves(seed: u64, depth: u32) -> Vec<Source> {
        let mut props = floor_props(seed, depth);
        props.retain(|s| matches!(s, Source::Trove(_)));
        props
    }

    #[test]
    fn a_trove_always_holds_something_and_mostly_valuables() {
        for trove in Trove::ALL {
            let source = Source::Trove(trove);
            let mut rng = Rng::new(5);
            let mut ids = ItemIds::new();
            let (mut items, mut valuables) = (0usize, 0usize);
            let rolls = 4000;
            for _ in 0..rolls {
                let held = roll(source, 2, Class::Barbarian, &mut rng, &mut ids);
                assert!(!held.is_empty() && held.len() <= 3, "{trove:?}");
                for item in &held {
                    assert_sane(item, 2);
                    // Treasure, not tools.
                    assert!(item.light().is_none(), "{}", item.name);
                }
                items += held.len();
                valuables += held.iter().filter(|i| i.is_valuable()).count();
            }
            let def = trove.def();
            let share = valuables as f32 / items as f32;
            assert!((share - def.valuables).abs() < 0.03, "{trove:?}: {share}");
            assert!(share > 0.5, "{trove:?}: mostly valuables");
            let mean = items as f32 / rolls as f32;
            let (sure, first, second) = def.holds;
            let want = sure as f32 + first + first * second;
            assert!((mean - want).abs() < 0.05, "{trove:?}: {mean} items");
        }
        // The reliquary is the richer: more in it, more of it valuables,
        // and of better make.
        let (coffer, reliquary) = (Trove::Coffer.def(), Trove::Reliquary.def());
        assert!(reliquary.valuables > coffer.valuables && reliquary.luck > coffer.luck);
        let rarity = |trove| {
            let all = many(Source::Trove(trove), 3, Class::Ranger, 4000, 9);
            let valuables: Vec<&Item> = all.iter().filter(|i| i.is_valuable()).collect();
            let sum: f32 = valuables.iter().map(|i| i.rarity as usize as f32).sum();
            sum / valuables.len() as f32
        };
        assert!(rarity(Trove::Reliquary) > rarity(Trove::Coffer));
    }

    #[test]
    fn a_valuable_is_named_for_what_its_rarity_makes_it_of() {
        let mut rng = Rng::new(3);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Mage, 4);
        let mut kinds = std::collections::HashSet::new();
        for _ in 0..400 {
            for rarity in Rarity::ALL {
                let item = smith.valuable(rarity);
                let ItemKind::Valuable(kind) = item.kind else {
                    panic!("{} is no valuable", item.name);
                };
                kinds.insert(kind);
                assert_eq!(item.rarity, rarity);
                let word = item.name.strip_suffix(kind.name()).unwrap().trim_end();
                assert!(rarity.def().valuable_words.contains(&word), "{}", item.name);
                assert_sane(&item, 4);
            }
        }
        // Every kind turns up.
        assert_eq!(kinds.len(), Valuable::ALL.len());
    }

    #[test]
    fn a_floor_pays_a_valuable_or_two() {
        // Most from its troves, a coffer or a reliquary here and there;
        // the rest from its chests, secret ones most. Measured on the first
        // floor: about 1.8 troves and 2.5 valuables.
        let floors = 120u64;
        let (mut from_troves, mut from_rest, mut troves) = (0usize, 0usize, 0usize);
        for seed in 0..floors {
            let mut ids = ItemIds::new();
            let mut rng = Rng::for_floor(seed, 1, 0x100);
            let count = |source, rng: &mut Rng, ids: &mut ItemIds| {
                roll(source, 1, Class::Barbarian, rng, ids)
                    .iter()
                    .filter(|i| i.is_valuable())
                    .count()
            };
            for source in floor_troves(seed, 1) {
                troves += 1;
                from_troves += count(source, &mut rng, &mut ids);
            }
            for source in floor_sources(seed, 1) {
                from_rest += count(source, &mut rng, &mut ids);
            }
        }
        let per = |n: usize| n as f32 / floors as f32;
        println!(
            "a first floor: {:.2} troves, {:.2} valuables from them and {:.2} from the rest",
            per(troves),
            per(from_troves),
            per(from_rest)
        );
        assert!((1.2..=2.6).contains(&per(troves)), "{} troves", per(troves));
        let all = per(from_troves + from_rest);
        assert!((1.5..=3.5).contains(&all), "{all} valuables");
        // The troves are where they mostly are.
        assert!(from_troves > from_rest);
    }

    #[test]
    fn an_ordinary_enemy_never_carries_a_valuable_and_a_boss_always_leaves_one() {
        for kind in ORDINARY {
            let items = many(
                Source::Enemy { kind, elite: false },
                3,
                Class::Mage,
                6000,
                2,
            );
            assert!(items.iter().all(|i| !i.is_valuable()), "{kind:?}");
        }
        let mut rng = Rng::new(21);
        let mut ids = ItemIds::new();
        let mut with = 0;
        let rolls = 2000;
        for _ in 0..rolls {
            let items = roll(BOSS, 5, Class::Mage, &mut rng, &mut ids);
            let n = items.iter().filter(|i| i.is_valuable()).count();
            // One at most, and always unless it left the most it can.
            assert!(n <= 1);
            assert!(n == 1 || items.len() == MAX_DROP);
            with += n;
        }
        // (Which it does about one time in six.)
        assert!(with * 5 > rolls * 4, "{with} of {rolls}");
    }

    // ---- bases ----------------------------------------------------------------

    #[test]
    fn gear_is_made_as_bases_that_mostly_suit_the_class() {
        for class in Class::ALL {
            let mut rng = Rng::new(31);
            let mut ids = ItemIds::new();
            let mut smith = Smith::new(&mut rng, &mut ids, class, 2);
            for slot in Slot::ARMOUR {
                let n = 2000;
                let mut suited = 0;
                let mut seen = HashSet::new();
                for _ in 0..n {
                    let base = smith.base(Piece::Armour(slot));
                    assert_eq!(base.def().piece, Piece::Armour(slot));
                    suited += usize::from(base.suits(class));
                    seen.insert(base);
                }
                let share = suited as f32 / n as f32;
                assert!(
                    (CLASS_LEAN - 0.04..=CLASS_LEAN + 0.04).contains(&share),
                    "{class:?} {slot:?}: {share}"
                );
                // Everything for the slot turns up, what suits and what
                // does not.
                assert_eq!(seen.len(), Base::of(Piece::Armour(slot)).len());
            }
        }
    }

    #[test]
    fn a_piece_carries_what_its_base_makes_of_it() {
        let mut rng = Rng::new(8);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Barbarian, 6);
        let mean = |smith: &mut Smith<'_>, base: Base| {
            let n = 200;
            let sum: u32 = (0..n)
                .map(|_| smith.armour_as(base, Rarity::Rare).armour())
                .sum();
            sum as f32 / n as f32
        };
        // Plate, mail, leather and cloth for the chest, by their makes.
        let (plate, mail) = (
            mean(&mut smith, Base::Cuirass),
            mean(&mut smith, Base::Hauberk),
        );
        let (leather, cloth) = (mean(&mut smith, Base::Jerkin), mean(&mut smith, Base::Robe));
        for (got, want) in [(plate, 1.25), (leather, 0.8), (cloth, 0.6)] {
            let share = got / mail;
            assert!((share - want).abs() < 0.03, "{share} for {want}");
        }
        // The name says which it is, and what gives up armour favours its
        // own attribute.
        let robe = smith.armour_as(Base::Robe, Rarity::Common);
        assert!(robe.name.ends_with("Robe"), "{}", robe.name);
        assert!(robe.bonuses.get(Attribute::Intelligence) > 0);
        let cuirass = smith.armour_as(Base::Cuirass, Rarity::Common);
        assert_eq!(cuirass.bonuses.0.iter().filter(|&&v| v != 0).count(), 1);
        // Every rolled piece is named for a base of its own piece, and a
        // shield's armour is its base's share of a shield's.
        for item in many(CHEST, 4, Class::Ranger, 3000, 12) {
            let Some(piece) = Piece::of(&item.kind) else {
                continue;
            };
            assert!(
                Base::of(piece).iter().any(|b| item.name.contains(b.name())),
                "{} is no {piece:?}",
                item.name
            );
        }
        let shield = |smith: &mut Smith<'_>| smith.off_hand(OffHandKind::Shield, Rarity::Common);
        let (mut bucklers, mut towers) = (Vec::new(), Vec::new());
        for _ in 0..400 {
            let it = shield(&mut smith);
            if it.name.ends_with("Buckler") {
                bucklers.push(it.armour());
            } else if it.name.ends_with("Tower Shield") {
                towers.push(it.armour());
            }
        }
        assert!(!bucklers.is_empty() && !towers.is_empty());
        assert!(bucklers.iter().max() < towers.iter().min());
        // A torch asked for as an off-hand piece is the plain tool.
        assert_plain_tool(&smith.off_hand(OffHandKind::Torch, Rarity::Epic));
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
        for kind in WeaponKind::ALL {
            if kind.attack() != crate::items::AttackKind::Ranged {
                assert!((16.5..=19.5).contains(&dps(kind)), "{kind:?} {}", dps(kind));
            }
        }
        // The bows, loosed from safety, deal about three quarters of what a
        // sword does: the crossbow's slow, heavy bolt as much over time as
        // the bow's arrows.
        for kind in [WeaponKind::Bow, WeaponKind::Crossbow] {
            let bow = dps(kind) / dps(WeaponKind::Sword);
            assert!((0.7..=0.75).contains(&bow), "{kind:?} {bow}");
        }
        // Slower kinds hit harder.
        let mut melee = [
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Greataxe,
            WeaponKind::Spear,
            WeaponKind::Warhammer,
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
        // skeleton in four to eight blows; the slow, heavy kinds (the
        // greataxe, the warhammer and the crossbow) in three or four.
        let mut rng = Rng::new(12);
        let mut ids = ItemIds::new();
        let mean_blows = |depth: u32, kind, rng: &mut Rng, ids: &mut ItemIds| {
            let skeleton = enemy_stats(EnemyKind::Skeleton, false, depth).max_health;
            let mut smith = Smith::new(rng, ids, Class::Barbarian, depth);
            let all: Vec<u32> = (0..20)
                .map(|_| blows(mid_damage(&smith.weapon(kind, Rarity::Common)), skeleton))
                .collect();
            let heavy = attack_time(kind) >= attack_time(WeaponKind::Greataxe);
            // The dagger, a third quicker than any other, in as many more.
            let quick = attack_time(kind) < 0.75 * attack_time(WeaponKind::Sword);
            let band = match (heavy, quick) {
                (true, _) => 3..=4,
                (_, true) => 6..=10,
                _ => 4..=8,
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
        for kind in WeaponKind::ALL {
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
        let count = |it: &Item| it.bonuses.0.iter().filter(|&&v| v != 0).count();
        for (i, r) in Rarity::ALL.into_iter().enumerate() {
            // One more a tier, but for those that modifiers took the place
            // of.
            let rolled = i + 1 - r.def().modifiers;
            // Mail has its armour and its rarity's bonuses; cloth gives up
            // armour for one more, on the attribute it favours.
            let mail = smith.armour_as(Base::Chausses, r);
            assert_eq!(count(&mail), rolled);
            let cloth = smith.armour_as(Base::Breeches, r);
            assert_eq!(count(&cloth), rolled + 1);
            assert!(cloth.bonuses.get(Attribute::Wisdom) > 0, "{}", cloth.name);
            assert!(cloth.armour() < mail.armour(), "{}", cloth.name);
            // A ring, having nothing else, always has its one more, unless
            // a modifier of it gives to all six.
            let ring = smith.jewel(ItemKind::Ring, r);
            let all = all_attributes(&ring) > 0;
            assert_eq!(count(&ring), if all { 6 } else { rolled + 1 });
            // And so has a quiver, which carries no armour.
            let quiver = smith.back(BackKind::Quiver, r);
            assert_eq!(count(&quiver), rolled + 1);
            assert_eq!(quiver.armour(), 0);
            // Whatever a piece is made as, no attribute gets two bonuses:
            // one more bonus at the most.
            let cloak = smith.back(BackKind::Cloak, r);
            let bonuses = count(&cloak);
            assert!((rolled..=rolled + 1).contains(&bonuses), "{}", cloak.name);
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
                // All attributes sits on top of a roll.
                let all = all_attributes(&it);
                assert!(it.bonuses.0.iter().all(|&v| v - all <= top), "{it:?}");
                let most = Modifier::AllAttributes.power(r, 1, 1.0) as i32;
                assert!(all <= most, "{it:?}");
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
                .filter(|k| Wearer::from(class).weapons().contains(k))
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
            // A class with no hand free for an off-hand piece (the Ranger,
            // the Monk) gets more for the back in its place.
            if class_off_hand(class).is_none() {
                assert!((0.09..0.16).contains(&back_share), "{class:?} {back_share}");
            } else {
                assert!(
                    (0.045..0.085).contains(&back_share),
                    "{class:?} {back_share}"
                );
            }
            if class_backs(class).contains(&BackKind::Quiver) {
                assert!((0.4..0.6).contains(&quivers), "{class:?} quivers {quivers}");
            } else {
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
    fn every_rarity_carries_its_count_of_modifiers_of_use_to_who_it_is_for() {
        let captain = Wearer::picked(Class::Swashbuckler, Some(Trait::Captain), None);
        for who in Class::ALL.into_iter().map(Wearer::from).chain([captain]) {
            for depth in [1, 5, 20] {
                let mut rng = Rng::new(depth as u64);
                let mut ids = ItemIds::new();
                let mut smith = Smith::new(&mut rng, &mut ids, who, depth);
                let mut seen = HashSet::new();
                for rarity in Rarity::ALL {
                    for _ in 0..1500 {
                        let it = smith.gear(rarity);
                        assert_modifiers_sane(&it);
                        seen.extend(it.modifiers.iter().map(|m| m.kind));
                    }
                }
                // Whatever could ever work for them turns up and nothing
                // else, but all attributes, which goes into the bonuses.
                for m in Modifier::ALL {
                    let theirs = m.works_for(who) && m != Modifier::AllAttributes;
                    assert_eq!(seen.contains(&m), theirs, "{who:?} {m:?}");
                }
            }
        }
    }

    #[test]
    fn an_enchant_is_only_made_for_those_who_could_ever_use_it() {
        // Shops and the black market have their goods of the same smith.
        for class in Class::ALL {
            for rarity in [Rarity::Rare, Rarity::Epic, Rarity::Legendary] {
                let gear = pieces(class, rarity, 5, 5000, 63);
                let seen: HashSet<Enchant> = gear
                    .iter()
                    .flat_map(|it| it.enchants.iter().map(|e| e.kind))
                    .collect();
                for e in Enchant::ALL {
                    let theirs = e.works_for(class);
                    assert_eq!(seen.contains(&e), theirs, "{class:?} {rarity:?} {e:?}");
                }
            }
        }
    }

    #[test]
    fn what_is_made_goes_by_the_trait_and_by_what_is_trained() {
        // Nothing for coin, for those who find none.
        for (class, t) in [
            (Class::Monk, Trait::MastersDisciple),
            (Class::Rogue, Trait::Barter),
        ] {
            let who = Wearer::picked(class, Some(t), None);
            assert!(!Modifier::Coin.works_for(who) && !Enchant::Plunder.works_for(who));
            assert!(Modifier::Coin.works_for(class) && Enchant::Plunder.works_for(class));
        }
        // Hardened hands, for those who fight with them.
        let ironfist = Wearer::picked(Class::Monk, Some(Trait::Ironfist), None);
        assert!(Modifier::BareHands.suits(ironfist) && Modifier::BareHands.suits(Class::Monk));
        assert!(!Modifier::BareHands.suits(Class::Barbarian));
        // And nothing on what they wear for a weapon they may not take up.
        let mut rng = Rng::new(9);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, ironfist, 5);
        for _ in 0..4_000 {
            let it = smith.gear(Rarity::Legendary);
            if matches!(it.kind, ItemKind::Weapon { .. }) {
                continue;
            }
            let listed = it.modifiers.iter().filter(|m| m.kind.works_for(ironfist));
            assert_eq!(listed.count(), it.modifiers.len(), "{it:?}");
            use Modifier::{CastSpeed, Poison, RangedDamage, SpellPower};
            let dead = [RangedDamage, SpellPower, CastSpeed, Poison];
            assert!(
                !it.modifiers.iter().any(|m| dead.contains(&m.kind)),
                "{it:?}"
            );
        }
        // A pick opens what pays it off, and only once it is trained.
        let mut ch = Character::new("Test", Class::Ranger);
        ch.race = crate::races::Race::Elf;
        ch.level = 20;
        let of = |ch: &Character| {
            let who = Wearer::of(ch);
            (
                Enchant::Contagion.suits(who),
                Modifier::Poison.suits(who),
                Enchant::Brittle.suits(who),
            )
        };
        assert_eq!(of(&ch), (false, false, false));
        // Barbed Arrows, and then the other of each two, Pinning Shot aside.
        crate::training::learn_all(&mut ch, 0);
        assert_eq!(of(&ch), (true, true, true));
        // A race's Ward counts too.
        ch.race = crate::races::Race::Human;
        assert!(Enchant::Defiant.suits(Wearer::of(&ch)));
        assert!(!Enchant::Defiant.suits(Class::Ranger));
    }

    #[test]
    fn the_same_seed_gives_the_same_modifiers() {
        for class in Class::ALL {
            for rarity in [Rarity::Uncommon, Rarity::Legendary] {
                let of = |seed: u64| -> Vec<Vec<Modification>> {
                    let gear = pieces(class, rarity, 7, 200, seed);
                    gear.into_iter().map(|it| it.modifiers).collect()
                };
                assert_eq!(of(5), of(5));
                assert_ne!(of(5), of(6));
            }
        }
    }

    #[test]
    fn weapons_lean_to_no_kind_for_one_who_takes_up_none() {
        let share = |who: Wearer| {
            let mut rng = Rng::new(71);
            let mut ids = ItemIds::new();
            let mut smith = Smith::new(&mut rng, &mut ids, who, 3);
            let kinds: Vec<WeaponKind> = (0..20_000)
                .filter_map(|_| match smith.gear(Rarity::Common).kind {
                    ItemKind::Weapon { kind, .. } => Some(kind),
                    _ => None,
                })
                .collect();
            let staves = kinds.iter().filter(|&&k| k == WeaponKind::Quarterstaff);
            (staves.count() as f32 / kinds.len() as f32, kinds.len())
        };
        let (armed, armed_n) = share(Class::Monk.into());
        let (bare, bare_n) = share(Wearer {
            armed: false,
            ..Class::Monk.into()
        });
        assert!((0.75..0.85).contains(&armed), "{armed}");
        // Every kind alike, and weapons still found to sell.
        let even = 1.0 / WeaponKind::ALL.len() as f32;
        assert!((bare - even).abs() < 0.03, "{bare}");
        assert!(bare_n * 10 > armed_n * 9, "{bare_n} against {armed_n}");
    }

    #[test]
    fn one_who_barters_finds_better_but_never_better_than_the_deepest_floors_give() {
        let mut ch = crate::items::Character::new("Test", Class::Rogue);
        ch.run_trait = Some(crate::traits::Trait::Barter);
        let lucky = Wearer::of(&ch);
        assert_eq!(lucky.luck, 2.5);
        // How often each rarity comes of a roll with the luck of a chest.
        let shares = |who: Wearer, depth: u32| {
            let (mut rng, mut ids) = (Rng::new(17), ItemIds::new());
            let mut smith = Smith::new(&mut rng, &mut ids, who, depth);
            let mut n = [0u32; Rarity::ALL.len()];
            for _ in 0..40_000 {
                n[smith.rarity(luck(Source::Chest { secret: false })) as usize] += 1;
            }
            n
        };
        let anyone = Wearer::from(Class::Rogue);
        // On the first floor, what others find on the thirty-first.
        assert_eq!(shares(lucky, 1), shares(anyone, 31));
        let (theirs, others) = (shares(lucky, 1), shares(anyone, 1));
        assert!(theirs[2..].iter().sum::<u32>() * 2 > others[2..].iter().sum::<u32>() * 3);
        // And however deep they go, no better than the depths give anyone.
        assert_eq!(shares(lucky, 60), shares(anyone, 60));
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
                let mut pool = enchants::pool(&it.kind);
                pool.retain(|e| e.works_for(class));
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
        let mean = |depth: u32, want: Modifier| {
            let gear = pieces(Class::Barbarian, Rarity::Legendary, depth, 3000, 12);
            let powers: Vec<u32> = gear
                .iter()
                .flat_map(|it| it.modifiers.iter())
                .filter(|m| m.kind == want)
                .map(|m| m.power)
                .collect();
            powers.iter().sum::<u32>() as f32 / powers.len() as f32
        };
        // Magic on hit grows as a weapon's damage does; a share does not
        // need to.
        let (shallow, deep) = (
            mean(1, Modifier::MagicOnHit),
            mean(11, Modifier::MagicOnHit),
        );
        assert!((deep / shallow - 2.0).abs() < 0.25, "{shallow} {deep}");
        let (shallow, deep) = (mean(1, Modifier::Impact), mean(11, Modifier::Impact));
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
                &[e(Enchant::GiantSlayer, 10), e(Enchant::Contagion, 50)]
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

    /// Whether `item` is one of the [`FOR_ANYONE`].
    fn for_anyone(item: &Item) -> bool {
        use Consumable::*;
        matches!(
            item.kind,
            ItemKind::Consumable(FightersTonic | FrostFlask | BarbedOil | BlackCandle | FloorChart)
        )
    }

    #[test]
    fn half_the_sight_elixirs_found_are_one_of_five_others_evenly() {
        let mut sight = 0.0;
        let mut each: HashMap<ItemKind, f32> = HashMap::new();
        for (source, depth) in [(CHEST, 1), (SECRET, 3), (ELITE, 8), (ENEMY, 12)] {
            for it in many(source, depth, Class::Ranger, 60_000, 17) {
                if it.kind == ItemKind::Consumable(Consumable::SightElixir) {
                    sight += 1.0;
                } else if for_anyone(&it) {
                    assert_sane(&it, depth);
                    *each.entry(it.kind).or_default() += 1.0;
                }
            }
        }
        let others: f32 = each.values().sum();
        let share = sight / (sight + others);
        assert!((0.48..0.52).contains(&share), "{share}");
        assert_eq!(each.len(), FOR_ANYONE.len());
        for (kind, n) in each {
            assert!((0.18..0.22).contains(&(n / others)), "{kind:?}: {n}");
        }
    }

    #[test]
    fn what_is_for_anyone_draws_nothing_from_the_stream() {
        // So whatever is found or laid out beside it is the same as ever.
        let mut ids = ItemIds::new();
        for seed in 0..50 {
            let mut rng = Rng::new(seed);
            let before = rng.clone();
            let mut smith = Smith::new(&mut rng, &mut ids, Class::Mage, 4);
            let found = smith.elixir_find();
            assert!(for_anyone(&found) || found.name == "Sight Elixir");
            assert!(FOR_ANYONE.iter().all(|make| for_anyone(&make(&mut smith))));
            assert_eq!(rng, before);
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
                    // A valuable is a find on top of the rest, counted
                    // apart (see `a_floor_pays_a_valuable_or_two`).
                    if item.is_valuable() {
                        continue;
                    }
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
        // and 17 items in all, and about 11 pieces for the Mage, whose mana
        // potions take the place of some; the bands leave about a piece
        // either side.
        for class in Class::ALL {
            let (health, gear, all) = floor_payout(1, class, 120);
            println!(
                "depth 1 {class:?}: {health:.2} health potions, {gear:.2} gear, {all:.2} items"
            );
            assert!((2.0..=3.0).contains(&health), "{class:?}: {health} potions");
            assert!((10.0..=13.5).contains(&gear), "{class:?}: {gear} gear");
            assert!((15.5..=18.0).contains(&all), "{class:?}: {all} items");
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
    fn a_layer_holds_a_couple_of_sight_elixirs_and_as_many_of_the_others() {
        // Measured: about two of each over the first layer, and three and a
        // half over the third.
        for class in [Class::Barbarian, Class::Mage] {
            for layer in [1, 3] {
                let (mut sight, mut others) = (0usize, 0usize);
                let runs = 60;
                let mut ids = ItemIds::new();
                for seed in 0..runs {
                    for depth in layer * 5 - 4..=layer * 5 {
                        let mut rng = Rng::for_floor(seed, depth, 0x300);
                        let mut sources = floor_sources(seed, depth);
                        sources.extend(floor_props(seed, depth));
                        for source in sources {
                            for it in roll(source, depth, class, &mut rng, &mut ids) {
                                others += usize::from(for_anyone(&it));
                                sight += usize::from(
                                    it.kind == ItemKind::Consumable(Consumable::SightElixir),
                                );
                            }
                        }
                    }
                }
                let per = |n: usize| n as f32 / runs as f32;
                println!(
                    "layer {layer} {class:?}: {:.2} sight elixirs, {:.2} others",
                    per(sight),
                    per(others)
                );
                assert!((1.3..4.5).contains(&per(sight)), "{class:?} {layer}");
                assert!((0.75..1.33).contains(&(others as f32 / sight as f32)));
            }
        }
    }

    #[test]
    fn a_pack_drops_what_one_enemy_does() {
        // Ordinary enemies one by one against packs of three and four.
        let n = 60_000;
        let rat = Source::Enemy {
            kind: EnemyKind::Rat,
            elite: false,
        };
        for depth in [1, 6] {
            let alone = many(ENEMY, depth, Class::Barbarian, n, 5).len() as f32;
            let pack = many(rat, depth, Class::Barbarian, n * 7 / 2, 6).len() as f32;
            assert!((pack / alone - 1.0).abs() < 0.06, "{depth}: {pack} {alone}");
        }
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
                let (all, chests) = floor_waystones(depth, class, 600);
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
        // giving the most, and 0.2 a floor deeper down, or about 0.3 on a
        // boss's.
        let mut first_layer = 0.0;
        for depth in [1, 2, 3, 4, 5, 10, 23] {
            let (torches, lanterns) = floor_lights(depth, 400);
            println!("depth {depth}: {torches:.2} torches, {lanterns:.3} lanterns a floor");
            assert!(
                (0.5..=1.0).contains(&torches),
                "depth {depth}: {torches} torches"
            );
            assert!(lanterns < 0.45, "depth {depth}: {lanterns} lanterns");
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
                // (Last but for a valuable, which is a find on top of the
                // rest in the same way and is drawn for after it.)
                let last = items.iter().rposition(|it| !it.is_valuable());
                if let Some(at) = at {
                    assert_eq!(Some(at), last, "{source:?}: the light is last");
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

    /// Every way an Apprentice may set out: each trait or none, with each
    /// kind of weapon it lets them make their own.
    fn every_apprentice() -> Vec<Wearer> {
        use crate::traits::specialties;
        let (class, mut all) = (Class::Apprentice, Vec::new());
        for t in std::iter::once(None).chain(Trait::of(class).map(Some)) {
            let own = specialties(class, t).iter();
            all.extend(own.map(|&kind| Wearer::picked(class, t, Some(kind))));
        }
        all
    }

    #[test]
    fn an_apprentice_sets_out_with_what_goes_with_their_own_weapon() {
        assert_eq!(every_apprentice().len(), 6 + 6 + 2);
        for who in every_apprentice() {
            let own = who.specialty.expect("one of their own");
            for seed in 0..40 {
                let c = starting_character(who, seed, &mut ItemIds::new());
                assert_inventory_rules(&c);
                assert_eq!(c.specialty, Some(own));
                assert_eq!(c.inventory.held(), Some(own));
                let beside = c.inventory.equipped(Slot::OffHand).map(|it| it.kind);
                let magic = own.attack() == crate::items::AttackKind::Magic;
                match beside {
                    None => assert!(own.two_handed(), "{own:?}"),
                    Some(ItemKind::OffHand { kind, armour }) => {
                        assert_eq!(kind == OffHandKind::Focus, magic, "{own:?}");
                        assert_eq!(kind == OffHandKind::Shield, armour > 0, "{own:?}");
                    }
                    Some(other) => panic!("{other:?} in the off hand"),
                }
                let mana =
                    |it: &Item| matches!(it.kind, ItemKind::Consumable(Consumable::ManaPotion(_)));
                assert_eq!(c.inventory.items().any(|(_, it)| mana(it)), magic);
                // Nothing in the kit is refused by the trait it goes with.
                for t in Trait::of(Class::Apprentice).filter(|t| t.wears_light() == who.light) {
                    let mut ch = c.clone();
                    ch.run_trait = Some(t);
                    for item in ch.inventory.worn() {
                        assert_eq!(crate::traits::refuses(&ch, item), None);
                    }
                }
            }
        }
    }

    #[test]
    fn an_apprentice_s_loot_leans_to_their_own_weapon_and_never_offers_what_they_cannot_wear() {
        for who in every_apprentice() {
            let own = who.specialty.expect("one of their own");
            let (mut rng, mut ids) = (Rng::new(5), ItemIds::new());
            let mut smith = Smith::new(&mut rng, &mut ids, who, 3);
            let gear: Vec<Item> = (0..3000).map(|_| smith.gear(Rarity::Common)).collect();
            let weapons: Vec<WeaponKind> = gear
                .iter()
                .filter_map(|it| match it.kind {
                    ItemKind::Weapon { kind, .. } => Some(kind),
                    _ => None,
                })
                .collect();
            let share = weapons.iter().filter(|&&k| k == own).count() as f32 / weapons.len() as f32;
            assert!((0.75..=0.85).contains(&share), "{own:?}: {share}");
            let heavy = gear
                .iter()
                .filter(|it| matches!(it.kind, ItemKind::Armour { .. }))
                .filter_map(|it| Base::of_item(it)?.def().make)
                .any(Make::is_heavy);
            assert_eq!(heavy, !who.light, "{who:?}");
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
                assert_eq!(kind, WeaponKind::starting(class));
                assert!(WeaponKind::of_class(class).contains(&kind));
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
                // Only one who has made a weapon their own sets out with
                // what goes beside it.
                let beside = inv.equipped(Slot::OffHand).is_some();
                assert_eq!(beside, c.specialty.is_some());
                assert_eq!(worn, 1 + armour.len() + usize::from(beside));
                // No light is worn: the torch waits in the pack.
                assert_eq!(inv.light(), None);
                assert_eq!(inv.free_backpack_cells(), BACKPACK_SIZE - 1);
                let torch = inv.get(Place::Backpack(0)).expect("a torch in the pack");
                assert_eq!(torch.light(), Some(LightSource::Torch));
                assert_plain_tool(torch);
                let belt: Vec<&Item> = inv
                    .items()
                    .filter_map(|(at, it)| matches!(at, Place::Belt(_)).then_some(it))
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
                assert_eq!(mana, usize::from(class.def().spends_mana));
                assert_eq!(belt.len(), health + mana);

                for (_, it) in inv.items() {
                    assert_eq!(it.rarity, Rarity::Common);
                    assert!(it.bonuses.is_zero(), "{}", it.name);
                    assert!(it.enchants.is_empty(), "{}", it.name);
                    assert!(it.modifiers.is_empty(), "{}", it.name);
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
                // A dagger takes a few more, and no longer over them.
                let ItemKind::Weapon { kind, .. } = main.kind else {
                    panic!("{class:?} starts with a weapon in hand");
                };
                let as_swords = n as f32 * attack_time(kind) / attack_time(WeaponKind::Sword);
                let quick = kind == WeaponKind::Dagger;
                assert!(
                    (5..=8).contains(&n) || quick && (4.0..=8.0).contains(&as_swords),
                    "{class:?}: {hit} a hit, {n} blows"
                );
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
    fn a_trophy_is_a_legendary_worn_as_a_trinket_and_named_for_its_boss() {
        for (depth, boss) in [
            (1, EnemyKind::Lord),
            (5, EnemyKind::Lord),
            (10, EnemyKind::BoneAbbot),
            (15, EnemyKind::CaveTroll),
            (20, EnemyKind::CinderDrake),
            (55, EnemyKind::CaveTroll),
        ] {
            let lord = combat::Enemy::new(boss, false, depth, engine::glam::Vec2::ZERO);
            let lord = crate::hud::enemy_name(&lord);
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
        let more = sum(&trophies) / sum(&trinkets);
        assert!(more > 1.4, "{more}");
        // And by far more than one that did not roll all attributes, which
        // comes near a trophy.
        let (_, plain): (Vec<Item>, Vec<Item>) =
            trinkets.into_iter().partition(|t| all_attributes(t) > 0);
        assert!(sum(&trophies) > 1.5 * sum(&plain));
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
