//! Altars and the bargains struck at them (spec 4.1f): a gift at a price,
//! both told before anything is accepted. Each bargain is one row
//! ([`Bargain::def`]).
//!
//! One that lasts is kept on the character ([`Character::bargains`]) and does
//! what its [`Effect`]s say, gift and price alike, for as long as it does.
//! One struck at once is over as it is struck, and leaves nothing here.

use engine::{InputState, Ui, glam::Vec2};

use crate::{
    altar_ui::Answer,
    classes::Wearer,
    combat, explored, ground,
    items::{Character, Item, ItemKind, Place, Rarity, Slot},
    loot::{self, Smith},
    purse::DEPTH_COIN,
    relics::{self, Relic},
    rng::Rng,
    sound::{self, Cue, Listener, SoundId},
    training::Effect,
    traits,
    world::{Phase, World},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bargain {
    Flesh,
    Breath,
    Relic,
    Mark,
    Lure,
    Exchange,
    Purse,
    Bell,
}

/// How long what was struck lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lasts {
    /// To the end of the run.
    Run,
    /// Until the floor is done with: down its stairs or through its boss's
    /// portal. A visit to [Town] does not end it.
    Floor,
    /// It is over as it is struck.
    Once,
}

impl Lasts {
    /// As the card tells it.
    pub const fn told(self) -> &'static str {
        match self {
            Self::Run => "To the end of the run",
            Self::Floor => "Until you leave this floor for good. A visit to town does not end it",
            Self::Once => "It is done at once, and not undone",
        }
    }
}

/// Everything that is one bargain's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BargainDef {
    pub name: &'static str,
    /// The word a save knows it by. Never changed once a save may carry it.
    pub key: &'static str,
    /// What is given and what is asked for it, each in a line.
    pub gift: &'static str,
    pub price: &'static str,
    pub lasts: Lasts,
    /// What it does to the numbers for as long as it lasts.
    pub effects: &'static [Effect],
}

impl Bargain {
    pub const ALL: [Bargain; 8] = [
        Bargain::Flesh,
        Bargain::Breath,
        Bargain::Relic,
        Bargain::Mark,
        Bargain::Lure,
        Bargain::Exchange,
        Bargain::Purse,
        Bargain::Bell,
    ];

    /// Its row in the table.
    pub const fn def(self) -> &'static BargainDef {
        match self {
            Self::Flesh => &BargainDef {
                name: "Flesh",
                key: "flesh",
                gift: "10% more damage",
                price: "15% of your maximum health",
                lasts: Lasts::Run,
                effects: &[
                    Effect::MaxHealth(-0.15),
                    Effect::MeleeDamage(0.1),
                    Effect::RangedDamage(0.1),
                    Effect::SpellPower(0.1),
                ],
            },
            Self::Breath => &BargainDef {
                name: "Breath",
                key: "breath",
                gift: "Skills are ready 10% sooner",
                price: "20 of your maximum stamina",
                lasts: Lasts::Run,
                effects: &[Effect::MaxStamina(-20.0), Effect::Cooldown(0.1)],
            },
            Self::Relic => &BargainDef {
                name: "Relic",
                key: "relic",
                gift: "A relic",
                price: "20% of your maximum health",
                lasts: Lasts::Run,
                effects: &[Effect::MaxHealth(-0.2)],
            },
            Self::Mark => &BargainDef {
                name: "Mark",
                key: "mark",
                gift: "Twice the coin",
                price: "You take 20% more damage",
                lasts: Lasts::Floor,
                effects: &[Effect::Coin(1.0), Effect::Harm(0.2)],
            },
            Self::Lure => &BargainDef {
                name: "Lure",
                key: "lure",
                gift: "Twice the luck with what you find",
                price: "Enemies notice you from 50% further",
                lasts: Lasts::Floor,
                effects: &[Effect::Luck(1.0), Effect::Quiet(-0.5)],
            },
            Self::Exchange => &BargainDef {
                name: "Exchange",
                key: "exchange",
                gift: "The same kind of weapon, one rarity better",
                price: "The weapon in your hand",
                lasts: Lasts::Once,
                effects: &[],
            },
            Self::Purse => &BargainDef {
                name: "Purse",
                key: "purse",
                gift: "An epic piece",
                price: "All of your coin",
                lasts: Lasts::Once,
                effects: &[],
            },
            Self::Bell => &BargainDef {
                name: "Bell",
                key: "bell",
                gift: "The whole floor on your map, its secrets too",
                price: "Everything on it comes for you",
                lasts: Lasts::Once,
                effects: &[],
            },
        }
    }

    pub fn from_key(key: &str) -> Option<Bargain> {
        Self::ALL.into_iter().find(|b| b.def().key == key)
    }
}

/// An altar on a floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Altar {
    pub pos: Vec2,
    /// The way its front faces.
    pub yaw: f32,
    /// What it offers, and what comes of that, is drawn from this.
    pub seed: u64,
    /// Whether its bargain has been struck.
    pub spent: bool,
}

/// The floor is done with, and what was struck until then with it. Whether
/// there was any.
pub fn on_floor(ch: &mut Character) -> bool {
    let had = ch.bargains.len();
    ch.bargains.retain(|b| b.def().lasts == Lasts::Run);
    ch.bargains.len() != had
}

/// The first floor whose altars have a relic to give.
const RELIC_FROM: u32 = 3;
/// The least coin a purse is taken for on the first floor. It grows with the
/// depth as all coin does ([`DEPTH_COIN`]).
const LEAST_PURSE: u64 = 60;
/// Salts the stream an altar's offer is drawn from, apart from the one that
/// what it gives is made with.
const OFFER_SALT: u64 = 0xA17A_40FF;

/// Why there is no bargaining at an altar whose bargain has been struck, and
/// with enemies about.
const SPENT: &str = "This altar has had its bargain";
const NOT_SAFE: &str = "You cannot bargain with enemies about";

/// The least coin a purse is taken for on the floor at `depth`.
fn least_purse(depth: u32) -> u64 {
    let deeper = 1.0 + f64::from(DEPTH_COIN) * f64::from(depth.max(1) - 1);
    (LEAST_PURSE as f64 * deeper).round() as u64
}

/// What an altar has to tell of the bargain it offers.
#[derive(Debug, Clone, PartialEq)]
pub struct Terms {
    pub bargain: Bargain,
    /// What is given and what is asked, as far as can be told beforehand.
    pub gift: String,
    pub price: String,
    /// Why it cannot be paid now, if it cannot.
    pub refused: Option<String>,
}

/// The gift of a bargain for `relic`: its name, its rule and its catch.
pub(crate) fn relic_gift(relic: Relic) -> String {
    let def = relic.def();
    format!("{}, a relic. {}. {}", def.name, def.rule, def.catch)
}

/// What the altar of `seed` offers `ch` on the floor at `depth` of the run of
/// `run_seed`. It goes by the class, the trait and the Apprentice's weapon,
/// which last the run, and by what has been struck already: never by what is
/// trained, worn or carried, so an altar offers the same at every visit.
fn offer(ch: &Character, seed: u64, depth: u32, run_seed: u64) -> Bargain {
    let mut all = Bargain::ALL;
    Rng::for_floor(seed, depth, OFFER_SALT).shuffle(&mut all);
    let worth_it = |bargain: &Bargain| match bargain {
        _ if ch.bargains.contains(bargain) => false,
        Bargain::Relic => {
            depth >= RELIC_FROM && relics::dealt(run_seed, Wearer::of(ch), 0).is_some()
        }
        Bargain::Mark | Bargain::Purse => traits::finds_coin(ch) > 0.0,
        Bargain::Exchange => !traits::weaponless(ch),
        _ => true,
    };
    // There is always the bell, which leaves nothing in force.
    all.into_iter().find(worth_it).unwrap_or(Bargain::Bell)
}

/// Seconds the coin a Purse is paid with is heard after the bargain struck:
/// clear of its first blow.
const COIN_AFTER: f32 = 0.15;

impl World {
    /// What the altar at `i` has to say, if it is still to be bargained at.
    pub(crate) fn terms(&self, i: usize) -> Option<Terms> {
        let altar = self.combat.altars.get(i).filter(|a| !a.spent)?;
        let (ch, depth) = (&self.character, self.run.depth);
        let bargain = offer(ch, altar.seed, depth, self.run.seed);
        let def = bargain.def();
        let mut terms = Terms {
            bargain,
            gift: def.gift.to_string(),
            price: def.price.to_string(),
            refused: None,
        };
        match bargain {
            Bargain::Relic => {
                if let Some(relic) = relics::dealt(self.run.seed, Wearer::of(ch), 0) {
                    terms.gift = relic_gift(relic);
                }
            }
            Bargain::Exchange => match ch.inventory.equipped(Slot::MainHand) {
                None => terms.refused = Some("There is no weapon in your hand".into()),
                // A relic is one too.
                Some(held) if held.rarity == Rarity::Legendary => {
                    terms.refused = Some("Nothing finer is made than what you hold".into());
                }
                Some(held) => {
                    let finer = finer(held.rarity).def().name;
                    terms.gift = format!("{}: {finer}", def.gift);
                    terms.price = format!("{}: {}", def.price, held.name);
                }
            },
            Bargain::Purse => {
                terms.price = format!("{}: {}", def.price, ch.currency);
                let least = least_purse(depth);
                if ch.currency < least {
                    terms.refused = Some(format!("It asks for at least {least} coin"));
                }
            }
            _ => {}
        }
        Some(terms)
    }

    /// The player turns to the altar at `i` of [`combat::Combat::altars`]:
    /// its card is put up, or they are told why there is none.
    pub(crate) fn approach_altar(&mut self, i: usize) {
        if self.phase != Phase::Playing || i >= self.combat.altars.len() {
            return;
        }
        if self.combat.altars[i].spent {
            return self.refuse(SPENT);
        }
        if self.disturbed() {
            return self.refuse(NOT_SAFE);
        }
        self.bargain = Some(i);
        self.altar_card.opened();
        self.inventory_open = false;
        self.character_open = false;
        self.close_full_map();
        self.hold_still();
    }

    /// One tick with an altar's card up. The dungeon is paused meanwhile.
    pub(crate) fn tick_bargain(&mut self, input: &InputState, dt: f32) {
        self.hold_still();
        let weighed = self.bargain.and_then(|i| Some((i, self.terms(i)?)));
        let Some((i, terms)) = weighed else {
            self.bargain = None;
            return;
        };
        match self.altar_card.update(&terms, input, dt) {
            None => return,
            Some(Answer::Strike) if terms.refused.is_some() => {
                self.touched = Some(sound::refused_cue());
                return;
            }
            Some(Answer::Strike) => self.strike(i, terms.bargain),
            Some(Answer::WalkAway) => {}
        }
        self.bargain = None;
        // The click that answered is not theirs to swing on.
        self.pause.hide();
    }

    /// Draws an altar's card, if one is up.
    pub(crate) fn draw_bargain(&self, ui: &mut Ui) {
        if let Some(terms) = self.bargain.and_then(|i| self.terms(i)) {
            self.altar_card.draw(ui, &terms);
        }
    }

    /// Strikes `bargain` at the altar at `i`: it is paid, what it gives is
    /// given, the altar is spent, and the game is saved, so that quitting
    /// takes none of it back.
    fn strike(&mut self, i: usize, bargain: Bargain) {
        let altar = self.combat.altars[i];
        self.combat.altars[i].spent = true;
        let who = Wearer::of(&self.character);
        let depth = self.run.depth;
        let mut rng = self.loot_rng(altar.seed);
        let mut cue = Cue::new(SoundId::BargainStruck);
        let me = Listener::of(&self.player);
        let given = match bargain {
            Bargain::Relic => relics::dealt(self.run.seed, who, 0)
                .map(|relic| loot::relic(relic, who, depth, &mut rng, &mut self.ids)),
            Bargain::Exchange => {
                let old = self
                    .character
                    .inventory
                    .take(Place::Equipped(Slot::MainHand));
                // What was on the blade goes with it.
                self.combat.fighter.coated = 0;
                self.combat.fighter.oiled = 0;
                old.ok().and_then(|old| {
                    let ItemKind::Weapon { kind, .. } = old.kind else {
                        return None;
                    };
                    let level = depth.max(old.item_level);
                    let mut smith = Smith::new(&mut rng, &mut self.ids, who, level);
                    Some(smith.weapon(kind, finer(old.rarity)))
                })
            }
            Bargain::Purse => {
                let all = std::mem::take(&mut self.character.currency);
                self.coin_feed.note(-i64::try_from(all).unwrap_or(i64::MAX));
                // Poured out on the stone as it is struck.
                if let Some(coin) = sound::coins_cue(all) {
                    self.sfx.play(coin.delay(COIN_AFTER), me, false);
                }
                let mut smith = Smith::new(&mut rng, &mut self.ids, who, depth);
                // Something they may put on.
                std::iter::repeat_with(|| smith.gear(Rarity::Epic))
                    .find(|item| traits::refuses(&self.character, item).is_none())
            }
            Bargain::Bell => {
                cue = Cue::new(SoundId::TownBell).rate(0.8).gain(4.0);
                self.ring_out();
                None
            }
            Bargain::Flesh | Bargain::Breath | Bargain::Mark | Bargain::Lure => None,
        };
        if bargain.def().lasts != Lasts::Once {
            self.character.bargains.push(bargain);
        }
        self.apply_gear();
        self.sfx.play(cue, me, false);
        self.notify(match bargain {
            Bargain::Bell => "The bell tolls  everything on this floor has heard it",
            _ => "The bargain is struck",
        });
        if let Some(item) = given {
            self.lay_gift(altar.pos, item);
        }
        self.save_now();
    }

    /// Lays `item` on the floor beside the altar at `pos`, on the player's
    /// side.
    fn lay_gift(&mut self, pos: Vec2, item: Item) {
        let toward = (self.player.pos - pos).try_normalize().unwrap_or(Vec2::Y);
        let beside = pos + toward * (combat::ALTAR_RADIUS + ground::CLEARANCE + 0.05);
        let best = self.lay_find(beside, toward, vec![item]);
        self.hear_drop(best);
    }

    /// The bell: every secret door on the floor is found and all of it is on
    /// the map, and then everything on it that can comes for the player, out
    /// of the rooms just opened too.
    fn ring_out(&mut self) {
        let mut doors = self.floor.secret_doors();
        doors.retain(|&(x, y)| self.floor.reveal_secret_door(x, y));
        self.found_secrets(&doors);
        self.explored
            .reveal_whole(&self.floor, explored::SIGHT_RADIUS);
        // Seen and heard with the next tick of the fight.
        self.combat
            .rouse_everyone(&self.floor, self.player.pos, &mut self.thrown);
    }

    /// The seed of an altar that offers the player `bargain` on this floor,
    /// if any does.
    fn seed_offering(&self, bargain: Bargain) -> Option<u64> {
        let (ch, run) = (&self.character, &self.run);
        (0..1000).find(|&seed| offer(ch, seed, run.depth, run.seed) == bargain)
    }

    /// Puts up the card of an altar that offers `bargain`, for picturing it
    /// (`--bargain`). False if none offers it to them here, or none stands
    /// on the floor nor can.
    pub fn picture_bargain(&mut self, bargain: Bargain) -> bool {
        let Some(seed) = self.seed_offering(bargain).filter(|_| self.stand_altar()) else {
            return false;
        };
        self.combat.altars[0].seed = seed;
        self.bargain = Some(0);
        true
    }
}

/// One rarity up, as far as they go.
fn finer(rarity: Rarity) -> Rarity {
    let up = rarity as usize + 1;
    Rarity::ALL.get(up).copied().unwrap_or(rarity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        altar_ui::tests::plate_at,
        combat::{Enemy, EnemyKind, Mind},
        ground::Ground,
        items::{Class, ItemIds, Perk, PerkState, WeaponKind},
        run::Run,
        save::format::{Save, Spot},
        training,
        traits::Trait,
        world::Travel,
    };
    use engine::{KeyCode, MouseButton};

    const DT: f32 = 1.0 / 60.0;

    /// Ticks `world` `n` times with `keys` pressed on the first and held.
    fn ticks(world: &mut World, keys: &[KeyCode], n: u32) {
        let mut input = InputState::default();
        for &key in keys {
            input.key(key, true);
        }
        for _ in 0..n {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    /// A run at `depth` with nobody on the floor and nothing lying about.
    fn calm(class: Class, depth: u32) -> World {
        let mut world = World::with_class(Run::at_depth(3, depth), class);
        world.combat.enemies.clear();
        world.ground = Ground::default();
        world
    }

    /// The altar of a fresh one put before the player that offers `bargain`.
    fn altar(world: &mut World, bargain: Bargain) -> usize {
        let seed = world.seed_offering(bargain);
        world.combat.altars.push(Altar {
            pos: world.player.pos + world.player.forward(),
            yaw: 0.0,
            seed: seed.unwrap_or_else(|| panic!("{bargain:?} is not offered")),
            spent: false,
        });
        world.combat.altars.len() - 1
    }

    /// Goes up to an altar that offers `bargain`, and presses E once the card
    /// has been up a while. Which altar it is.
    fn strike(world: &mut World, bargain: Bargain) -> usize {
        let i = altar(world, bargain);
        world.approach_altar(i);
        assert_eq!(world.bargain, Some(i), "{bargain:?}");
        ticks(world, &[], 30);
        ticks(world, &[KeyCode::KeyE], 1);
        i
    }

    /// The game `world` is, written to the text of a save and read back.
    fn through_a_file(world: &World) -> World {
        let text = world.to_save(1_800_000_000).unwrap().to_text();
        World::from_save(&Save::parse(&text).unwrap())
    }

    fn on_the_floor(world: &World) -> Vec<Item> {
        world
            .ground
            .items()
            .iter()
            .map(|on| on.item.clone())
            .collect()
    }

    #[test]
    fn what_lasts_gives_and_asks_as_it_says_until_it_ends() {
        for (bargain, class) in [
            (Bargain::Flesh, Class::Barbarian),
            (Bargain::Breath, Class::Ranger),
            (Bargain::Mark, Class::Mage),
            (Bargain::Lure, Class::Barbarian),
        ] {
            let mut world = calm(class, 2);
            let was = (
                world.combat.fighter.clone(),
                traits::boons(&world.character),
            );
            let i = strike(&mut world, bargain);
            assert_eq!(world.bargain, None);
            assert!(world.combat.altars[i].spent);
            assert_eq!(world.character.bargains, [bargain]);
            let is = (
                world.combat.fighter.clone(),
                traits::boons(&world.character),
            );
            match bargain {
                Bargain::Flesh => {
                    let lost = is.0.max_health / was.0.max_health;
                    assert!((lost - 0.85).abs() < 0.01, "{lost}");
                    let more = is.1.melee_damage / was.1.melee_damage;
                    assert!((more - 1.1).abs() < 0.02, "{more}");
                }
                Bargain::Breath => {
                    assert_eq!(is.0.max_stamina, was.0.max_stamina - 20.0);
                    assert!(is.0.cooldown_scale < was.0.cooldown_scale);
                }
                Bargain::Mark => {
                    assert_eq!(is.1.coin, 2.0 * was.1.coin);
                    assert!((is.0.harm - 1.2 * was.0.harm).abs() < 1e-4);
                }
                _ => {
                    assert_eq!(is.1.luck, 2.0 * was.1.luck);
                    assert_eq!(is.1.noticed, 1.5 * was.1.noticed);
                }
            }
            assert!(on_the_floor(&world).is_empty(), "{bargain:?}");
            // A visit to town ends none of it, and the stairs what they say.
            world.visit_town();
            world.leave_town();
            assert_eq!(world.character.bargains, [bargain]);
            assert!(world.combat.altars[i].spent);
            world.travel = Travel::Stairs;
            world.phase = Phase::Leaving { t: 0.0 };
            while matches!(world.phase, Phase::Leaving { .. }) {
                ticks(&mut world, &[], 1);
            }
            assert_eq!(world.run.depth, 3);
            let lasts = bargain.def().lasts == Lasts::Run;
            assert_eq!(!world.character.bargains.is_empty(), lasts);
            if !lasts {
                assert_eq!(world.combat.fighter.harm, was.0.harm);
            }
        }
    }

    #[test]
    fn a_relic_is_told_of_before_it_is_paid_for_and_then_given_once() {
        for class in Class::ALL {
            let mut world = calm(class, 3);
            let max = world.combat.fighter.max_health;
            let i = altar(&mut world, Bargain::Relic);
            let terms = world.terms(i).unwrap();
            strike(&mut world, Bargain::Relic);
            let given = on_the_floor(&world);
            assert_eq!(given.len(), 1);
            let relic = Relic::of_item(&given[0]).unwrap();
            assert_eq!(terms.gift, relic_gift(relic));
            let who = Wearer::of(&world.character);
            assert_eq!(relics::dealt(world.run.seed, who, 0), Some(relic));
            let lost = world.combat.fighter.max_health / max;
            assert!((lost - 0.8).abs() < 0.01, "{class:?}: {lost}");
            // Once a run, and none on the first two floors.
            for depth in [2, 9] {
                let ch = &mut world.character;
                if depth == 2 {
                    ch.bargains.clear();
                } else {
                    ch.bargains = vec![Bargain::Relic];
                }
                for seed in 0..200 {
                    assert_ne!(offer(ch, seed, depth, 3), Bargain::Relic);
                }
            }
        }
    }

    #[test]
    fn an_exchange_takes_the_weapon_and_gives_its_kind_a_rarity_better() {
        for (level, rarity) in [(1, Rarity::Common), (9, Rarity::Rare), (4, Rarity::Epic)] {
            let mut world = calm(Class::Barbarian, 4);
            let hand = Place::Equipped(Slot::MainHand);
            let _ = world.character.inventory.take(hand);
            let who = Wearer::of(&world.character);
            let mut smith_rng = Rng::new(7);
            let old = Smith::new(&mut smith_rng, &mut world.ids, who, level)
                .weapon(WeaponKind::Axe, rarity);
            assert!(world.character.inventory.restore(hand, old.clone()));
            world.apply_gear();
            (world.combat.fighter.oiled, world.combat.fighter.coated) = (3, 2);
            strike(&mut world, Bargain::Exchange);
            assert_eq!(world.character.inventory.equipped(Slot::MainHand), None);
            let f = &world.combat.fighter;
            assert_eq!((f.oiled, f.coated), (0, 0));
            let given = on_the_floor(&world);
            assert_eq!(given.len(), 1);
            let new = &given[0];
            assert_eq!(new.rarity as usize, rarity as usize + 1);
            assert_eq!(new.item_level, level.max(4));
            assert!(matches!(
                new.kind,
                ItemKind::Weapon {
                    kind: WeaponKind::Axe,
                    ..
                }
            ));
            assert!(world.character.bargains.is_empty());
        }
    }

    #[test]
    fn a_purse_takes_all_the_coin_and_gives_an_epic_they_can_wear() {
        for class in Class::ALL {
            for run_trait in Trait::of(class).map(Some).chain([None]) {
                let mut world = World::with_trait(Run::at_depth(3, 2), class, run_trait);
                if traits::finds_coin(&world.character) <= 0.0 {
                    continue;
                }
                world.combat.enemies.clear();
                world.ground = Ground::default();
                world.character.currency = 1000;
                strike(&mut world, Bargain::Purse);
                assert_eq!(world.character.currency, 0);
                let given = on_the_floor(&world);
                assert_eq!(given.len(), 1, "{class:?}");
                assert_eq!(given[0].rarity, Rarity::Epic);
                assert_eq!(traits::refuses(&world.character, &given[0]), None);
            }
        }
    }

    #[test]
    fn the_bell_shows_the_whole_floor_and_brings_everyone_who_can_come() {
        let mut rung = 0;
        for seed in 1..=12 {
            let mut world = World::new(Run::at_depth(seed, 3));
            world.combat.fighter.max_health = 1.0e9;
            world.combat.fighter.health = 1.0e9;
            let me = world.player.pos;
            world.combat.enemies.retain(|e| e.pos.distance(me) > 12.0);
            let mut mimic = Enemy::new(EnemyKind::Mimic, false, 3, me + Vec2::splat(0.7));
            mimic.loot_seed = 5;
            world.combat.enemies.push(mimic);
            if world.disturbed() {
                continue;
            }
            rung += 1;
            let hidden = world.floor.secret_doors().len();
            strike(&mut world, Bargain::Bell);
            assert!(hidden == 0 || world.xp_feed.gained > 0);
            assert!(world.floor.secret_doors().is_empty());
            for y in 0..world.floor.height {
                for x in 0..world.floor.width {
                    let open = world.floor.tile(x as i32, y as i32).is_walkable();
                    assert!(
                        !open || world.explored.is_seen(x as i32, y as i32),
                        "{seed}: {x} {y}"
                    );
                }
            }
            let (mimics, others): (Vec<_>, Vec<_>) = world
                .combat
                .enemies
                .iter()
                .partition(|e| e.kind == EnemyKind::Mimic);
            assert!(mimics.last().unwrap().disguised());
            assert!(!others.is_empty());
            for e in others {
                assert_ne!(e.mind, Mind::Idle, "{seed}: {:?} stayed", e.kind);
            }
            assert!(world.character.bargains.is_empty());
        }
        assert!(rung >= 6, "only {rung} floors were quiet enough");
    }

    #[test]
    fn a_boss_does_not_leave_its_room_for_the_bell() {
        let mut world = World::new(Run::at_depth(4, 5));
        world.combat.enemies.retain(|e| e.kind.is_boss());
        assert!(world.combat.boss_alive() && !world.disturbed());
        strike(&mut world, Bargain::Bell);
        assert_eq!(world.combat.enemies[0].mind, Mind::Idle);
    }

    #[test]
    fn what_cannot_be_paid_is_told_and_refused() {
        let mut world = calm(Class::Barbarian, 4);
        let hand = Place::Equipped(Slot::MainHand);
        let least = least_purse(4);
        assert_eq!((least_purse(1), least), (60, 96));
        let purse = altar(&mut world, Bargain::Purse);
        world.character.currency = least - 1;
        assert!(world.terms(purse).unwrap().refused.is_some());
        let exchange = altar(&mut world, Bargain::Exchange);
        let _ = world.character.inventory.take(hand);
        world.apply_gear();
        assert!(world.terms(exchange).unwrap().refused.is_some());
        let whole = world.to_save(1).unwrap().to_text();
        for i in [purse, exchange] {
            world.approach_altar(i);
            ticks(&mut world, &[], 30);
            ticks(&mut world, &[KeyCode::KeyE], 1);
            assert_eq!(world.bargain, Some(i), "it is still up");
            ticks(&mut world, &[KeyCode::Escape], 1);
            assert_eq!(world.bargain, None);
        }
        assert!(world.combat.altars.iter().all(|a| !a.spent));
        assert_eq!(world.to_save(1).unwrap().to_text(), whole);
        // Neither a legendary nor a relic is bettered.
        let (mut rng, mut ids) = (Rng::new(7), ItemIds::new());
        let who = Wearer::of(&world.character);
        let legend =
            Smith::new(&mut rng, &mut ids, who, 4).weapon(WeaponKind::Axe, Rarity::Legendary);
        let relic = loot::relic(Relic::Thirdfall, who, 4, &mut rng, &mut ids);
        for item in [legend, relic] {
            let _ = world.character.inventory.take(hand);
            assert!(world.character.inventory.restore(hand, item));
            assert!(world.terms(exchange).unwrap().refused.is_some());
        }
        // The rest ask for what everyone has.
        world.character.currency = least;
        assert_eq!(world.terms(purse).unwrap().refused, None);
        for bargain in [
            Bargain::Flesh,
            Bargain::Breath,
            Bargain::Relic,
            Bargain::Mark,
            Bargain::Lure,
            Bargain::Bell,
        ] {
            let i = altar(&mut world, bargain);
            assert_eq!(world.terms(i).unwrap().refused, None, "{bargain:?}");
        }
    }

    #[test]
    fn no_altar_bargains_in_a_fight_or_twice() {
        for bargain in Bargain::ALL {
            let mut world = calm(Class::Barbarian, 3);
            world.character.currency = 1000;
            let i = altar(&mut world, bargain);
            let near = world.player.pos + world.player.forward();
            let mut foe = Enemy::new(EnemyKind::ALL[0], false, 3, near);
            foe.mind = Mind::Chasing;
            world.combat.enemies = vec![foe];
            world.approach_altar(i);
            assert_eq!(world.bargain, None, "{bargain:?}");
            assert!(world.notice().unwrap().contains("enemies about"));
            world.combat.enemies.clear();
            world.combat.altars.clear();
            strike(&mut world, bargain);
            world.combat.enemies.clear();
            world.approach_altar(0);
            assert_eq!((world.bargain, world.terms(0)), (None, None));
        }
    }

    #[test]
    fn an_altar_offers_the_same_whatever_is_learned_worn_or_carried() {
        for class in Class::ALL {
            let world = calm(class, 4);
            let plain = world.character.clone();
            let mut grown = plain.clone();
            grown.level = 12;
            grown.perks = training::catalogue(class)
                .iter()
                .map(|def| Perk {
                    name: def.name.to_string(),
                    state: PerkState::Trained,
                })
                .collect();
            grown.currency = 5000;
            let hand = Place::Equipped(Slot::MainHand);
            let _ = grown.inventory.take(hand);
            for seed in 0..200 {
                for depth in [1, 3, 8] {
                    assert_eq!(offer(&plain, seed, depth, 3), offer(&grown, seed, depth, 3));
                }
            }
        }
    }

    #[test]
    fn every_bargain_is_offered_but_none_again_nor_one_worth_nothing() {
        let offered = |ch: &Character, depth| -> Vec<Bargain> {
            let all: Vec<_> = (0..400).map(|seed| offer(ch, seed, depth, 3)).collect();
            Bargain::ALL
                .into_iter()
                .filter(|b| all.contains(b))
                .collect()
        };
        let mut ch = calm(Class::Barbarian, 3).character;
        assert_eq!(offered(&ch, 3), Bargain::ALL);
        assert!(!offered(&ch, 2).contains(&Bargain::Relic));
        for bargain in Bargain::ALL {
            ch.bargains = vec![bargain];
            assert!(!offered(&ch, 3).contains(&bargain) || bargain.def().lasts == Lasts::Once);
        }
        let mut bare = calm(Class::Monk, 3).character;
        bare.run_trait = Some(Trait::Ironfist);
        assert!(!offered(&bare, 3).contains(&Bargain::Exchange));
        for (class, run_trait) in [
            (Class::Monk, Trait::MastersDisciple),
            (Class::Rogue, Trait::Barter),
        ] {
            let mut poor = calm(class, 3).character;
            poor.run_trait = Some(run_trait);
            assert_eq!(traits::finds_coin(&poor), 0.0);
            for bargain in [Bargain::Mark, Bargain::Purse] {
                assert!(!offered(&poor, 3).contains(&bargain));
            }
        }
    }

    #[test]
    fn an_altar_offers_the_same_after_a_save_and_a_visit_to_town() {
        for bargain in Bargain::ALL {
            let mut world = calm(Class::Barbarian, 3);
            world.character.currency = 1000;
            // The altar is one the floor is laid out with, or a save has
            // only its state to say: so its place is put back by hand.
            let i = altar(&mut world, bargain);
            let terms = world.terms(i);
            world.visit_town();
            world.leave_town();
            assert_eq!(world.terms(i), terms, "after a visit");
            let mut back = through_a_file(&world);
            back.combat.altars = world.combat.altars.clone();
            assert_eq!(back.terms(i), terms, "after a save");
        }
    }

    #[test]
    fn quitting_does_not_take_a_bargain_back() {
        let mut world = World::backdrop();
        world.open_front();
        world.begin(Class::Barbarian);
        let id = world.session.slot.clone().unwrap();
        world.leave_town();
        world.combat.enemies.clear();
        world.character.currency = 1000;
        strike(&mut world, Bargain::Flesh);
        strike(&mut world, Bargain::Purse);
        // What the file has, with nothing more written to it.
        let saved = world.session.saves.load(&id).unwrap();
        assert_eq!(saved.character.currency, 0);
        assert_eq!(saved.character.bargains, [Bargain::Flesh]);
        let Spot::Floor(floor) = saved.spot else {
            panic!("{:?}", saved.spot);
        };
        let spent = floor.altars_spent.unwrap_or_default();
        assert_eq!(spent.iter().filter(|&&s| s).count(), 2);
        let laid: Vec<_> = floor.ground.into_iter().map(|(item, _)| item).collect();
        assert_eq!(laid, on_the_floor(&world));
        assert_eq!(laid.len(), 1);
    }

    #[test]
    fn the_press_that_opened_the_card_does_not_strike_it() {
        let mut world = calm(Class::Barbarian, 3);
        let i = altar(&mut world, Bargain::Flesh);
        let mut input = InputState::default();
        input.key(KeyCode::KeyE, true);
        world.approach_altar(i);
        // Held, and pressed again at once.
        world.tick(&input, DT);
        assert_eq!(world.bargain, Some(i));
        assert!(engine::Game::wants_cursor(&world));
        ticks(&mut world, &[KeyCode::KeyE], 5);
        assert_eq!(world.bargain, Some(i));
        // Nothing moves while it is up, and no other screen opens over it.
        let was = (world.player.pos, world.played);
        ticks(
            &mut world,
            &[KeyCode::KeyW, KeyCode::KeyI, KeyCode::KeyM],
            30,
        );
        assert_eq!(world.player.pos, was.0);
        assert!(!world.inventory_open && !world.character_open);
        ticks(&mut world, &[KeyCode::Escape], 1);
        assert_eq!(world.bargain, None);
        assert!(!engine::Game::wants_cursor(&world), "nor is it left paused");
        assert!(!world.combat.altars[i].spent && world.character.bargains.is_empty());
    }

    #[test]
    fn the_use_key_goes_from_the_altar_to_the_card_and_back() {
        let mut tried = 0;
        for seed in 1..=12 {
            let mut world = World::new(Run::at_depth(seed, 1));
            world.combat.enemies.clear();
            world.ground = Ground::default();
            world.combat.altars.clear();
            if !world.stand_altar() {
                continue;
            }
            tried += 1;
            world.combat.altars[0].seed = world.seed_offering(Bargain::Flesh).unwrap();
            for (answer, spent) in [(KeyCode::Escape, false), (KeyCode::KeyE, true)] {
                // Held a while, as a key is.
                ticks(&mut world, &[KeyCode::KeyE], 30);
                assert_eq!(world.bargain, Some(0), "seed {seed}");
                assert!(!world.combat.altars[0].spent);
                ticks(&mut world, &[answer], 5);
                assert_eq!(world.bargain, None, "seed {seed}: up again at once");
                assert_eq!(world.combat.altars[0].spent, spent);
                assert_eq!(world.character.bargains.contains(&Bargain::Flesh), spent);
            }
            // Spent, it has no more to say.
            ticks(&mut world, &[KeyCode::KeyE], 2);
            assert_eq!(world.bargain, None);
        }
        assert!(tried >= 6, "{tried}");
    }

    #[test]
    fn a_click_on_a_plate_answers_and_swings_at_nothing() {
        for (answer, spent) in [(Answer::Strike, true), (Answer::WalkAway, false)] {
            let mut world = calm(Class::Barbarian, 3);
            let i = altar(&mut world, Bargain::Breath);
            world.approach_altar(i);
            world.draw_ui(&mut Ui::new(1280, 720));
            let at = plate_at((1280, 720), &world.terms(i).unwrap(), answer);
            ticks(&mut world, &[], 30);
            let mut input = InputState::default();
            input.set_cursor_pos(Some(at));
            input.mouse_button(MouseButton::Left, true);
            for _ in 0..3 {
                world.tick(&input, DT);
                input.end_tick();
            }
            assert_eq!(world.bargain, None);
            assert_eq!(world.combat.altars[i].spent, spent);
            assert!(world.combat.fighter.swing_progress().is_none());
        }
    }

    #[test]
    fn a_full_pack_loses_no_gift() {
        let mut world = calm(Class::Barbarian, 3);
        world.character.currency = 1000;
        let (mut rng, who) = (Rng::new(7), Wearer::of(&world.character));
        let mut smith = Smith::new(&mut rng, &mut world.ids, who, 1);
        while world
            .character
            .inventory
            .add(smith.gear(Rarity::Common))
            .is_ok()
        {}
        for (n, bargain) in [Bargain::Relic, Bargain::Purse, Bargain::Exchange]
            .into_iter()
            .enumerate()
        {
            strike(&mut world, bargain);
            assert_eq!(on_the_floor(&world).len(), n + 1);
        }
    }

    #[test]
    fn nobody_dies_of_a_price() {
        for class in Class::ALL {
            for health in [0.01, 1.0, f32::MAX] {
                let mut world = calm(class, 3);
                let f = &mut world.combat.fighter;
                f.health = health.min(f.max_health);
                strike(&mut world, Bargain::Flesh);
                strike(&mut world, Bargain::Relic);
                let f = &world.combat.fighter;
                assert!(f.health > 0.0 && f.health <= f.max_health && f.max_health >= 1.0);
                ticks(&mut world, &[], 30);
                assert_eq!(world.phase, Phase::Playing);
            }
        }
    }

    #[test]
    fn every_bargain_says_what_it_gives_and_what_it_asks() {
        for bargain in Bargain::ALL {
            let def = bargain.def();
            for line in [def.name, def.key, def.gift, def.price] {
                assert!(!line.is_empty() && line.is_ascii(), "{bargain:?}");
            }
            assert_eq!(Bargain::from_key(def.key), Some(bargain));
            // Only what lasts has anything to go on doing.
            assert_eq!(def.lasts == Lasts::Once, def.effects.is_empty());
        }
    }

    #[test]
    fn what_was_struck_until_the_stairs_ends_there() {
        let mut ch = Character::new("Ash", Class::Barbarian);
        let plain = traits::boons(&ch);
        ch.bargains = vec![Bargain::Flesh, Bargain::Mark];
        let struck = traits::boons(&ch);
        assert_eq!((struck.coin, struck.harm), (2.0 * plain.coin, 1.2));
        assert!(on_floor(&mut ch));
        assert_eq!(ch.bargains, [Bargain::Flesh]);
        let left = traits::boons(&ch);
        assert_eq!((left.coin, left.harm), (plain.coin, 1.0));
        assert_eq!(left.max_health, plain.max_health * 0.85);
        assert!(!on_floor(&mut ch));
    }
}
