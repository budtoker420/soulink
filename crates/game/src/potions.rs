//! What potions do: drinking from the belt, and the sight elixir's work
//! while it lasts. Pure logic over the fight's live numbers and the floor,
//! so it is tested without a window.
//!
//! The belt is drunk from with [`BELT_KEYS`] in normal play, or from the
//! inventory screen; either way it comes down to [`drink_from`].

use dungeon::Floor;
use engine::{InputState, KeyCode, glam::Vec2};

use crate::{
    combat::Fighter,
    items::{BELT_SIZE, Character, Consumable, ItemKind, Place},
    poison::{COATED_HITS, OILED_HITS},
};

/// Seconds a sight elixir lasts, counted in play: it stands still while the
/// inventory screen pauses the dungeon.
pub const SIGHT_TIME: f32 = 30.0;
/// How near the player, in tiles from the middle of the door's tile, a
/// secret door must be for the sight elixir to reveal it. It sees through
/// walls: that is the point of it.
pub const SIGHT_RADIUS: f32 = 4.5;
/// What the player is told when the sight elixir runs out.
pub const SIGHT_ENDED: &str = "The sight elixir wears off";

/// The keys that drink from belt cells 1 to 6 in normal play.
pub const BELT_KEYS: [KeyCode; BELT_SIZE] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
];

/// The belt cell whose key was pressed this tick, if any (the first, if
/// several were).
pub fn belt_key(input: &InputState) -> Option<usize> {
    BELT_KEYS.iter().position(|&k| input.was_pressed(k))
}

/// Effects of potions that last a while. They belong to the player, not
/// the floor: a sight elixir drunk on one floor carries down the stairs and
/// keeps working on the next for whatever time it has left. Death ends
/// them with the run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Effects {
    /// Seconds of sight elixir left; 0 when none is active.
    sight: f32,
}

/// What one tick of [`Effects::tick`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffectsTick {
    /// The tiles of the secret doors the sight elixir revealed; the floor
    /// mesh must be rebuilt if there are any.
    pub revealed: Vec<(u32, u32)>,
    /// The sight elixir ran out this tick.
    pub sight_ended: bool,
}

impl Effects {
    /// Seconds of sight elixir left, 0 if none is active.
    pub fn sight_left(&self) -> f32 {
        self.sight
    }

    /// Whether a sight elixir is working.
    pub fn sight_active(&self) -> bool {
        self.sight > 0.0
    }

    /// Effects with `seconds` of sight elixir still to run, as a saved run
    /// had them. Never more than one elixir's worth.
    pub fn with_sight(seconds: f32) -> Self {
        Self {
            sight: if seconds.is_finite() {
                seconds.clamp(0.0, SIGHT_TIME)
            } else {
                0.0
            },
        }
    }

    /// Starts the sight elixir, or restarts its time if one is already
    /// working.
    pub fn start_sight(&mut self) {
        self.sight = SIGHT_TIME;
    }

    /// One tick of play: while the sight elixir works, reveal every secret
    /// door within [`SIGHT_RADIUS`] of `pos`, then run its time down by
    /// `dt`. Not called while the inventory screen is open.
    pub fn tick(&mut self, floor: &mut Floor, pos: Vec2, dt: f32) -> EffectsTick {
        let mut out = EffectsTick::default();
        if !self.sight_active() {
            return out;
        }
        out.revealed = reveal_near(floor, pos, SIGHT_RADIUS);
        self.sight -= dt.max(0.0);
        if self.sight <= 0.0 {
            self.sight = 0.0;
            out.sight_ended = true;
        }
        out
    }
}

/// Reveals every secret door whose tile's middle is within `radius` tiles
/// of `pos`. Returns the tiles of those it revealed.
pub fn reveal_near(floor: &mut Floor, pos: Vec2, radius: f32) -> Vec<(u32, u32)> {
    let mut revealed = Vec::new();
    for (x, y) in floor.secret_doors() {
        let middle = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        if middle.distance(pos) <= radius && floor.reveal_secret_door(x, y) {
            revealed.push((x, y));
        }
    }
    revealed
}

/// How a try at drinking went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drink {
    /// Drunk and used up. What it did, for the player, e.g.
    /// "Health Potion  +40 health".
    Drank(String),
    /// Not drunk and not used up, and why, e.g. "You are not hurt".
    Refused(&'static str),
    /// Nothing there to drink.
    Nothing,
}

impl Drink {
    /// What to tell the player, if anything.
    pub fn message(&self) -> Option<&str> {
        match self {
            Drink::Drank(text) => Some(text),
            Drink::Refused(why) => Some(why),
            Drink::Nothing => None,
        }
    }
}

/// Drinks the item at `place` in `character`'s inventory, working on the
/// live numbers in `fighter` and the lasting `effects`. A potion that is
/// drunk is gone from the inventory; one that is refused stays where it is.
pub fn drink_from(
    place: Place,
    character: &mut Character,
    fighter: &mut Fighter,
    effects: &mut Effects,
) -> Drink {
    let Some(item) = character.inventory.get(place) else {
        return Drink::Nothing;
    };
    let ItemKind::Consumable(what) = item.kind else {
        return Drink::Refused("That is not something to drink");
    };
    if let Some(refused) = not_for(what, character) {
        return refused;
    }
    let mending = crate::traits::boons(character).potions - 1.0;
    match drink(what, &item.name, mending, fighter, effects) {
        Ok(text) => {
            // It was there a moment ago, so this cannot fail.
            let _ = character.inventory.take(place);
            Drink::Drank(text)
        }
        Err(why) => Drink::Refused(why),
    }
}

/// The refusal `character` meets with if `what` is of no use to their class
/// (see [`crate::items::ConsumableDef::class`]).
pub fn not_for(what: Consumable, character: &Character) -> Option<Drink> {
    let class = what.def().class?;
    (class != character.class).then_some(Drink::Refused("You do not know the use of it"))
}

/// What drinking `what` (called `name`) does: health and mana potions
/// restore their amount at once, and `mending` (the share that is worn) more
/// of it (health, as much of that as they are healed by), never past
/// the maximum, and are refused at full or when dead; a tonic fills stamina
/// up in the same way, whatever is worn; a sight elixir starts
/// (or restarts) its time, which nothing worn touches. With Bracing worn
/// one that restores wards the drinker too ([`braces`]). Returns what to
/// tell the player, or why it was refused, in which case nothing changed.
pub fn drink(
    what: Consumable,
    name: &str,
    mending: f32,
    fighter: &mut Fighter,
    effects: &mut Effects,
) -> Result<String, &'static str> {
    if fighter.is_dead() {
        return Err("You are dead");
    }
    let mended = |amount: u32| mended(amount, mending);
    let drunk = match what {
        Consumable::HealthPotion(amount) => {
            let amount = mended(amount) as f32 * fighter.race.def().mending * fighter.healing;
            let amount = (amount.round() as u32).max(1);
            let gain = restore(&mut fighter.health, fighter.max_health, amount)
                .ok_or("You are not hurt")?;
            Ok(format!("{name}  +{gain} health"))
        }
        Consumable::ManaPotion(amount) => {
            let gain = restore(&mut fighter.mana, fighter.max_mana, mended(amount))
                .ok_or("Your mana is full")?;
            Ok(format!("{name}  +{gain} mana"))
        }
        Consumable::SightElixir => {
            effects.start_sight();
            Ok(format!(
                "{name}  hidden doors show for {}s",
                SIGHT_TIME as u32
            ))
        }
        // Set down, not drunk: the world it opens a way out of sees to it
        // (see `World::drink_belt`).
        Consumable::Waystone => Err("A waystone is set down, not drunk"),
        // As for the waystone: what it does it does to the floor round the
        // thrower.
        Consumable::SmokeBomb => Err("A smoke bomb is thrown, not drunk"),
        Consumable::VenomVial => {
            if fighter.venom <= 0.0 {
                return Err("It wants a light weapon in hand");
            }
            if fighter.coated >= COATED_HITS {
                return Err("The blade is coated already");
            }
            fighter.coated = COATED_HITS;
            Ok(format!(
                "{name}  your next {COATED_HITS} hits poison harder"
            ))
        }
        Consumable::FightersTonic => {
            let all = fighter.max_stamina.ceil() as u32;
            let gain = restore(&mut fighter.stamina, fighter.max_stamina, all)
                .ok_or("Your stamina is full")?;
            Ok(format!("{name}  +{gain} stamina"))
        }
        Consumable::BarbedOil => {
            if fighter.oiled >= OILED_HITS {
                return Err("The weapon is oiled already");
            }
            fighter.oiled = OILED_HITS;
            Ok(format!(
                "{name}  your next {OILED_HITS} hits cause bleeding"
            ))
        }
        // As for the smoke bomb: each is the world's to see to.
        Consumable::FrostFlask => Err("A frost flask is thrown, not drunk"),
        Consumable::BlackCandle => Err("A black candle is lit, not drunk"),
        Consumable::FloorChart => Err("A floor chart is read, not drunk"),
    };
    if drunk.is_ok() && braces(what, fighter) {
        // Of their health and not of the potion's amount, so it is worth as
        // much to a race that potions mend by half.
        fighter.ward(fighter.gear.bracing);
    }
    drunk
}

/// Whether drinking `what` wards `fighter`: with Bracing worn, a potion that
/// restores health or mana does.
pub fn braces(what: Consumable, fighter: &Fighter) -> bool {
    fighter.gear.bracing > 0.0 && what.amount().is_some()
}

/// What a potion of `amount` restores with `mending` (a share: 0.25 is a
/// quarter more) worn, to the nearest whole point. A potion is drunk seldom
/// and its amount is large, so rounding costs the enchant next to nothing.
pub fn mended(amount: u32, mending: f32) -> u32 {
    if !(mending.is_finite() && mending > 0.0) {
        return amount;
    }
    // A float-to-integer cast saturates.
    ((amount as f64 * (1.0 + f64::from(mending))).round() as u32).max(amount)
}

/// Adds `amount` to `value`, never past `max`. Returns the rise in the
/// number the HUD shows (which rounds up), or `None`, changing nothing, if
/// the HUD already shows it full.
fn restore(value: &mut f32, max: f32, amount: u32) -> Option<u32> {
    let shown = |v: f32| v.max(0.0).ceil();
    if shown(*value) >= max {
        return None;
    }
    let before = shown(*value);
    *value = (*value + amount as f32).min(max);
    Some((shown(*value) - before) as u32)
}

/// Puts one `what` in the first cell of the belt, in place of whatever was
/// there.
#[cfg(test)]
pub(crate) fn on_the_belt(world: &mut crate::world::World, what: Consumable) {
    use crate::items::{Attributes, Item, ItemId, Rarity};
    let inventory = &mut world.character.inventory;
    inventory.clear(Place::Belt(0));
    let item = Item {
        id: ItemId(900),
        name: what.def().name.to_string(),
        rarity: Rarity::Common,
        kind: ItemKind::Consumable(what),
        bonuses: Attributes::ZERO,
        item_level: 1,
        enchants: Vec::new(),
        modifiers: Vec::new(),
    };
    assert!(inventory.restore(Place::Belt(0), item));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        inventory_ui::{self, Layout},
        items::{Attributes, Class, Item, ItemId, Rarity},
        run::Run,
        world::{Phase, World},
    };
    use dungeon::Tile;
    use engine::MouseButton;

    const DT: f32 = 1.0 / 60.0;

    fn potion(id: u32, name: &str, what: Consumable) -> Item {
        Item {
            id: ItemId(id),
            name: name.to_string(),
            rarity: Rarity::Common,
            kind: ItemKind::Consumable(what),
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    fn hurt_fighter() -> Fighter {
        Fighter {
            health: 30.0,
            max_health: 100.0,
            mana: 5.0,
            max_mana: 50.0,
            ..Fighter::default()
        }
    }

    /// A character with exactly `belt` on its belt, in order, and nothing
    /// else.
    fn with_belt(belt: &[Item]) -> Character {
        let mut ch = Character::new("Tester", Class::Mage);
        set_belt(&mut ch, belt);
        ch
    }

    fn set_belt(ch: &mut Character, belt: &[Item]) {
        for i in 0..BELT_SIZE {
            let _ = ch.inventory.take(Place::Belt(i));
        }
        for (i, item) in belt.iter().enumerate() {
            let at = ch.inventory.add(item.clone()).expect("room in the pack");
            ch.inventory
                .move_item(at, Place::Belt(i))
                .expect("onto the belt");
        }
    }

    fn belt_names(ch: &Character) -> Vec<Option<String>> {
        (0..BELT_SIZE)
            .map(|i| ch.inventory.get(Place::Belt(i)).map(|it| it.name.clone()))
            .collect()
    }

    #[test]
    fn a_health_potion_heals_its_amount_and_is_used_up() {
        let mut ch = with_belt(&[potion(1, "Health Potion", Consumable::HealthPotion(40))]);
        let mut f = hurt_fighter();
        let mut fx = Effects::default();
        let got = drink_from(Place::Belt(0), &mut ch, &mut f, &mut fx);
        assert_eq!(got, Drink::Drank("Health Potion  +40 health".to_string()));
        assert_eq!(f.health, 70.0);
        assert!(ch.inventory.get(Place::Belt(0)).is_none(), "used up");
        assert_eq!(f.mana, 5.0, "mana untouched");
    }

    #[test]
    fn healing_never_passes_the_maximum() {
        let mut ch = with_belt(&[potion(
            1,
            "Greater Health Potion",
            Consumable::HealthPotion(80),
        )]);
        let mut f = hurt_fighter();
        f.health = 88.5;
        let got = drink_from(Place::Belt(0), &mut ch, &mut f, &mut Effects::default());
        // The HUD showed 89; it now shows 100.
        assert_eq!(got.message(), Some("Greater Health Potion  +11 health"));
        assert_eq!(f.health, f.max_health);
    }

    #[test]
    fn a_mana_potion_restores_mana_up_to_the_maximum() {
        let mut ch = with_belt(&[
            potion(1, "Mana Potion", Consumable::ManaPotion(30)),
            potion(2, "Mana Potion", Consumable::ManaPotion(30)),
        ]);
        let mut f = hurt_fighter();
        let mut fx = Effects::default();
        let got = drink_from(Place::Belt(0), &mut ch, &mut f, &mut fx);
        assert_eq!(got.message(), Some("Mana Potion  +30 mana"));
        assert_eq!(f.mana, 35.0);
        let got = drink_from(Place::Belt(1), &mut ch, &mut f, &mut fx);
        assert_eq!(got.message(), Some("Mana Potion  +15 mana"));
        assert_eq!(f.mana, f.max_mana);
        assert_eq!(f.health, 30.0, "health untouched");
        assert_eq!(belt_names(&ch), vec![None; BELT_SIZE]);
    }

    #[test]
    fn a_modifier_worn_makes_potions_restore_more() {
        let charm = |id, kind, power| Item {
            id: ItemId(id),
            name: "Charm".to_string(),
            rarity: Rarity::Epic,
            kind,
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: vec![crate::modifiers::Modification {
                kind: crate::modifiers::Modifier::Potions,
                power,
            }],
        };
        let mut ch = with_belt(&[
            potion(1, "Health Potion", Consumable::HealthPotion(40)),
            potion(2, "Mana Potion", Consumable::ManaPotion(20)),
            potion(3, "Health Potion", Consumable::HealthPotion(40)),
        ]);
        // In the pack it does nothing.
        let at = ch.inventory.add(charm(10, ItemKind::Amulet, 25)).unwrap();
        let mut f = hurt_fighter();
        let mut fx = Effects::default();
        let got = drink_from(Place::Belt(0), &mut ch, &mut f, &mut fx);
        assert_eq!(got.message(), Some("Health Potion  +40 health"));
        // Worn, a quarter more: 50 for 40, 25 for 20.
        ch.inventory.equip(at).unwrap();
        f.health = 30.0;
        let got = drink_from(Place::Belt(2), &mut ch, &mut f, &mut fx);
        assert_eq!(got.message(), Some("Health Potion  +50 health"));
        assert_eq!(f.health, 80.0);
        let got = drink_from(Place::Belt(1), &mut ch, &mut f, &mut fx);
        assert_eq!(got.message(), Some("Mana Potion  +25 mana"));
        assert_eq!(f.mana, 30.0);
        // Rounded to a whole point, never less than the potion's own.
        assert_eq!(mended(40, 0.0), 40);
        assert_eq!(mended(40, f32::NAN), 40);
        assert_eq!(mended(40, 0.15), 46);
        assert_eq!(mended(u32::MAX, 0.5), u32::MAX);
    }

    #[test]
    fn bracing_wards_whoever_drinks_by_their_health_and_not_by_the_potion() {
        let drunk = |what, race| {
            let mut f = hurt_fighter();
            f.race = race;
            f.gear.bracing = 0.1;
            let drunk = drink(what, "Potion", 0.0, &mut f, &mut Effects::default());
            (drunk.is_ok(), f.knack.ward)
        };
        use crate::races::Race::{Human, Skeleton};
        for (what, race) in [
            (Consumable::HealthPotion(40), Human),
            (Consumable::HealthPotion(80), Human),
            (Consumable::HealthPotion(40), Skeleton),
            (Consumable::ManaPotion(10), Human),
        ] {
            assert_eq!(drunk(what, race), (true, 10.0), "{what:?} {race:?}");
        }
        assert_eq!(drunk(Consumable::SightElixir, Human), (true, 0.0));
        // Refused, it gives nothing; not worn, it keeps no Ward going.
        let mut f = hurt_fighter();
        (f.health, f.gear.bracing) = (f.max_health, 0.1);
        let potion = Consumable::HealthPotion(40);
        let drink = |f: &mut Fighter| drink(potion, "", 0.0, f, &mut Effects::default());
        assert!(drink(&mut f).is_err());
        assert_eq!(f.knack.ward, 0.0);
        (f.health, f.gear.bracing) = (1.0, 0.0);
        (f.knack.ward, f.knack.ward_left) = (5.0, 1.0);
        assert!(drink(&mut f).is_ok());
        assert_eq!((f.knack.ward, f.knack.ward_left), (5.0, 1.0));
    }

    #[test]
    fn a_tonic_fills_stamina_up_whatever_is_worn_and_is_kept_when_it_is_full() {
        let belt = potion(1, "Fighter's Tonic", Consumable::FightersTonic);
        let mut ch = with_belt(&[belt]);
        let mut f = hurt_fighter();
        (f.stamina, f.max_stamina, f.gear.bracing) = (12.5, 130.5, 0.1);
        let mut fx = Effects::default();
        let got = drink_from(Place::Belt(0), &mut ch, &mut f, &mut fx);
        assert_eq!(got.message(), Some("Fighter's Tonic  +118 stamina"));
        assert_eq!((f.stamina, f.health, f.mana), (130.5, 30.0, 5.0));
        assert_eq!(f.knack.ward, 0.0, "it holds no amount, so it braces nobody");
        assert_eq!(ch.inventory.get(Place::Belt(0)), None);
        // Full, or dead, it stays on the belt.
        set_belt(&mut ch, &[potion(2, "", Consumable::FightersTonic)]);
        let mut again = |f: &mut Fighter| drink_from(Place::Belt(0), &mut ch, f, &mut fx);
        assert_eq!(again(&mut f), Drink::Refused("Your stamina is full"));
        (f.stamina, f.health) = (0.0, 0.0);
        assert_eq!(again(&mut f), Drink::Refused("You are dead"));
        assert!(ch.inventory.get(Place::Belt(0)).is_some());
    }

    #[test]
    fn oil_goes_on_any_weapon_until_it_is_changed_or_the_wearer_falls() {
        for class in Class::ALL {
            let mut world = World::with_class(Run::new(1), class);
            on_the_belt(&mut world, Consumable::BarbedOil);
            let got = world.drink_belt(0);
            assert!(matches!(got, Drink::Drank(_)), "{class:?}: {got:?}");
            assert_eq!(world.combat.fighter.oiled, OILED_HITS);
            // Fresh, it wants no more; part gone, it is made up to the full.
            on_the_belt(&mut world, Consumable::BarbedOil);
            let got = world.drink_belt(0);
            assert_eq!(got, Drink::Refused("The weapon is oiled already"));
            assert!(world.character.inventory.get(Place::Belt(0)).is_some());
            world.combat.fighter.oiled = 3;
            assert!(matches!(world.drink_belt(0), Drink::Drank(_)));
            assert_eq!(world.combat.fighter.oiled, OILED_HITS);
            // It stays on through a change of anything else.
            let chest = Place::Equipped(crate::items::Slot::Chest);
            let _ = world.character.inventory.take(chest);
            world.apply_gear();
            assert_eq!(world.combat.fighter.oiled, OILED_HITS, "{class:?}");
            // Another weapon has none, even one of the same kind.
            let hand = Place::Equipped(crate::items::Slot::MainHand);
            let mut other = world.character.inventory.take(hand).unwrap();
            other.id = ItemId(901);
            assert!(world.character.inventory.restore(hand, other));
            world.apply_gear();
            assert_eq!(world.combat.fighter.oiled, 0, "{class:?}");
            // And neither oil nor venom outlasts a fall.
            let fighter = &mut world.combat.fighter;
            (fighter.oiled, fighter.coated) = (5, 5);
            fighter.rise();
            assert_eq!((fighter.oiled, fighter.coated), (0, 0));
        }
    }

    #[test]
    fn refused_potions_are_not_used_up() {
        let belt = [
            potion(1, "Health Potion", Consumable::HealthPotion(40)),
            potion(2, "Mana Potion", Consumable::ManaPotion(30)),
            potion(3, "Sight Elixir", Consumable::SightElixir),
        ];
        // Full health and mana.
        let mut ch = with_belt(&belt);
        let mut f = Fighter::default();
        let mut fx = Effects::default();
        let before = ch.clone();
        assert_eq!(
            drink_from(Place::Belt(0), &mut ch, &mut f, &mut fx),
            Drink::Refused("You are not hurt")
        );
        assert_eq!(
            drink_from(Place::Belt(1), &mut ch, &mut f, &mut fx),
            Drink::Refused("Your mana is full")
        );
        // A sliver short of full still shows full on the HUD: not hurt.
        f.health -= 0.25;
        assert_eq!(
            drink_from(Place::Belt(0), &mut ch, &mut f, &mut fx),
            Drink::Refused("You are not hurt")
        );
        // No mana pool at all is a full one.
        f.mana = 0.0;
        f.max_mana = 0.0;
        assert_eq!(
            drink_from(Place::Belt(1), &mut ch, &mut f, &mut fx),
            Drink::Refused("Your mana is full")
        );
        assert_eq!(ch, before);

        // The dead drink nothing, the elixir included.
        let mut dead = hurt_fighter();
        dead.health = 0.0;
        for i in 0..3 {
            let got = drink_from(Place::Belt(i), &mut ch, &mut dead, &mut fx);
            assert_eq!(got, Drink::Refused("You are dead"));
        }
        assert_eq!(dead.health, 0.0);
        assert!(!fx.sight_active());
        assert_eq!(ch, before);
    }

    #[test]
    fn an_empty_cell_gives_nothing_and_says_nothing() {
        let mut ch = with_belt(&[]);
        let mut f = hurt_fighter();
        let got = drink_from(Place::Belt(3), &mut ch, &mut f, &mut Effects::default());
        assert_eq!(got, Drink::Nothing);
        assert_eq!(got.message(), None);
        assert_eq!(f, hurt_fighter());
    }

    #[test]
    fn the_sight_elixir_starts_restarts_and_runs_out() {
        let mut ch = with_belt(&[
            potion(1, "Sight Elixir", Consumable::SightElixir),
            potion(2, "Sight Elixir", Consumable::SightElixir),
        ]);
        let mut f = Fighter::default();
        let mut fx = Effects::default();
        assert!(!fx.sight_active());
        let got = drink_from(Place::Belt(0), &mut ch, &mut f, &mut fx);
        assert!(matches!(got, Drink::Drank(_)), "{got:?}");
        assert!(got.message().unwrap().starts_with("Sight Elixir"));
        assert_eq!(fx.sight_left(), SIGHT_TIME);

        let mut floor = Run::new(1).generate_floor();
        let far = Vec2::new(-100.0, -100.0);
        for _ in 0..60 {
            assert_eq!(fx.tick(&mut floor, far, 0.25), EffectsTick::default());
        }
        assert_eq!(fx.sight_left(), SIGHT_TIME - 15.0);
        // Another one restarts the time rather than adding to it.
        drink_from(Place::Belt(1), &mut ch, &mut f, &mut fx);
        assert_eq!(fx.sight_left(), SIGHT_TIME);
        // It runs out, says so once, and then does nothing.
        let mut ended = 0;
        for _ in 0..((SIGHT_TIME / 0.25) as u32 + 4) {
            ended += u32::from(fx.tick(&mut floor, far, 0.25).sight_ended);
        }
        assert_eq!(ended, 1);
        assert!(!fx.sight_active());
        assert_eq!(fx.sight_left(), 0.0);
    }

    #[test]
    fn the_sight_elixir_reveals_near_doors_and_leaves_far_ones() {
        let mut checked = 0;
        for seed in 1..=30 {
            let mut floor = Run::new(seed).generate_floor();
            let doors = floor.secret_doors();
            let Some(&(x, y)) = doors.first() else {
                continue;
            };
            let door = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let far: Vec<_> = doors
                .iter()
                .filter(|&&(fx, fy)| {
                    Vec2::new(fx as f32 + 0.5, fy as f32 + 0.5).distance(door) > SIGHT_RADIUS + 1.0
                })
                .copied()
                .collect();
            checked += 1;
            let mut fx = Effects::default();
            // Nothing happens without the elixir, however close.
            assert!(fx.tick(&mut floor, door, DT).revealed.is_empty());
            assert_eq!(floor.tile(x as i32, y as i32), Tile::SecretDoor);

            fx.start_sight();
            // Just out of range: still hidden.
            let outside = door + Vec2::new(SIGHT_RADIUS + 0.1, 0.0);
            let near_others = doors.iter().any(|&(ox, oy)| {
                Vec2::new(ox as f32 + 0.5, oy as f32 + 0.5).distance(outside) <= SIGHT_RADIUS
            });
            if !near_others {
                assert!(fx.tick(&mut floor, outside, DT).revealed.is_empty());
                assert_eq!(floor.tile(x as i32, y as i32), Tile::SecretDoor);
            }
            // In range: revealed, once.
            let inside = door + Vec2::new(SIGHT_RADIUS - 0.1, 0.0);
            assert!(fx.tick(&mut floor, inside, DT).revealed.contains(&(x, y)));
            assert_eq!(floor.tile(x as i32, y as i32), Tile::Door);
            assert!(fx.tick(&mut floor, inside, DT).revealed.is_empty());
            // Far doors stay hidden.
            for (fx_, fy) in far {
                assert_eq!(floor.tile(fx_ as i32, fy as i32), Tile::SecretDoor);
            }
        }
        assert!(checked >= 10, "only {checked} floors had a secret door");
    }

    // The belt in play, through the world.

    /// A world with nothing hostile in it, its player hurt, a health potion
    /// on belt cell 1, a mana potion on cell 3 and a sight elixir on cell 6.
    fn calm_world() -> World {
        let mut world = World::new(Run::new(7));
        world.combat.enemies.clear();
        set_belt(
            &mut world.character,
            &[
                potion(101, "Health Potion", Consumable::HealthPotion(20)),
                potion(102, "Second Health Potion", Consumable::HealthPotion(20)),
                potion(103, "Mana Potion", Consumable::ManaPotion(10)),
            ],
        );
        let elixir = potion(104, "Sight Elixir", Consumable::SightElixir);
        let at = world.character.inventory.add(elixir).unwrap();
        world
            .character
            .inventory
            .move_item(at, Place::Belt(5))
            .unwrap();
        world.combat.fighter.health = 10.0;
        world
    }

    fn press(world: &mut World, key: KeyCode) {
        let mut input = InputState::default();
        input.key(key, true);
        world.tick(&input, DT);
    }

    /// The player's health, less the trickle that came back by itself in
    /// the few ticks a test runs.
    fn health(world: &World) -> f32 {
        let health = world.combat.fighter.health;
        assert!(health - health.floor() < 0.1, "{health}");
        health.floor()
    }

    fn idle(world: &mut World, ticks: u32) {
        let input = InputState::default();
        for _ in 0..ticks {
            world.tick(&input, DT);
        }
    }

    #[test]
    fn belt_keys_map_to_their_cells() {
        assert_eq!(belt_key(&InputState::default()), None);
        for (i, &key) in BELT_KEYS.iter().enumerate() {
            let mut input = InputState::default();
            input.key(key, true);
            assert_eq!(belt_key(&input), Some(i));
            // Held, not newly pressed: nothing.
            input.end_tick();
            assert_eq!(belt_key(&input), None);
        }
    }

    #[test]
    fn number_keys_drink_the_right_cell_in_play() {
        let mut world = calm_world();
        // Key 2 drinks cell 2 and leaves cell 1 alone.
        press(&mut world, KeyCode::Digit2);
        assert_eq!(health(&world), 30.0);
        assert!(world.character.inventory.get(Place::Belt(1)).is_none());
        assert!(world.character.inventory.get(Place::Belt(0)).is_some());
        assert_eq!(world.notice(), Some("Second Health Potion  +20 health"));
        // An empty cell does nothing and says nothing new.
        press(&mut world, KeyCode::Digit2);
        assert_eq!(health(&world), 30.0);
        assert_eq!(world.notice(), Some("Second Health Potion  +20 health"));
        // Full mana: refused, kept, and the player is told.
        press(&mut world, KeyCode::Digit3);
        assert!(world.character.inventory.get(Place::Belt(2)).is_some());
        assert_eq!(world.notice(), Some("Your mana is full"));
        // Key 6 starts the elixir.
        press(&mut world, KeyCode::Digit6);
        assert!(world.effects.sight_active());
        assert!(world.character.inventory.get(Place::Belt(5)).is_none());
    }

    #[test]
    fn number_keys_do_nothing_outside_normal_play() {
        // The inventory screen is up.
        let mut world = calm_world();
        world.inventory_open = true;
        press(&mut world, KeyCode::Digit1);
        assert_eq!(world.combat.fighter.health, 10.0);
        assert!(world.character.inventory.get(Place::Belt(0)).is_some());

        // Fading out on the stairs, and fading in below.
        for phase in [Phase::Leaving { t: 0.0 }, Phase::Arriving { t: 0.0 }] {
            let mut world = calm_world();
            world.phase = phase;
            press(&mut world, KeyCode::Digit1);
            assert!(
                world.character.inventory.get(Place::Belt(0)).is_some(),
                "{phase:?}"
            );
        }

        // Dead.
        let mut world = calm_world();
        world.combat.fighter.health = 0.0;
        world.phase = Phase::Dead { t: 0.0 };
        press(&mut world, KeyCode::Digit1);
        assert!(world.character.inventory.get(Place::Belt(0)).is_some());
        assert_eq!(world.combat.fighter.health, 0.0);
    }

    #[test]
    fn drinking_from_the_inventory_screen() {
        let mut world = calm_world();
        world.inventory_open = true;
        // Right-click belt cell 1 on the screen.
        let cell = Layout::new(inventory_ui::DESIGN_W, inventory_ui::DESIGN_H).belt[0];
        let mut input = InputState::default();
        input.set_cursor_pos(Some(cell.center()));
        input.mouse_button(MouseButton::Right, true);
        world.tick(&input, DT);
        assert!(world.inventory_open);
        assert_eq!(world.combat.fighter.health, 30.0);
        assert!(world.character.inventory.get(Place::Belt(0)).is_none());
        // Told on the screen, not on the HUD behind it.
        assert_eq!(world.notice(), None);
    }

    #[test]
    fn the_elixir_reveals_as_the_player_walks_and_pauses_with_the_screen() {
        let mut checked = 0;
        for seed in 1..=30 {
            let mut world = World::new(Run::new(seed));
            world.combat.enemies.clear();
            let Some(&(x, y)) = world.floor.secret_doors().first() else {
                continue;
            };
            checked += 1;
            set_belt(
                &mut world.character,
                &[potion(1, "Sight Elixir", Consumable::SightElixir)],
            );
            world.mesh_uploaded_for_test();
            press(&mut world, KeyCode::Digit1);
            assert!(world.effects.sight_active());
            // Open the screen: the elixir's time stands still.
            world.inventory_open = true;
            let left = world.effects.sight_left();
            idle(&mut world, 120);
            assert_eq!(world.effects.sight_left(), left);
            world.inventory_open = false;

            // Stand next to the door: it shows itself and the mesh is redone.
            world.mesh_uploaded_for_test();
            let door = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            world.player.pos = door + Vec2::new(1.0, 0.0);
            world.player.prev_pos = world.player.pos;
            idle(&mut world, 1);
            assert_eq!(world.floor.tile(x as i32, y as i32), Tile::Door);
            assert!(world.mesh_dirty());

            // It runs out, and says so.
            idle(&mut world, (SIGHT_TIME / DT) as u32 + 2);
            assert!(!world.effects.sight_active());
            assert_eq!(world.notice(), Some(SIGHT_ENDED));
            if checked >= 3 {
                break;
            }
        }
        assert!(checked >= 3);
    }

    #[test]
    fn the_elixir_carries_down_the_stairs() {
        let mut world = calm_world();
        world.effects.start_sight();
        world.player.pos = Vec2::new(
            world.floor.stairs.0 as f32 + 0.5,
            world.floor.stairs.1 as f32 + 0.5,
        );
        press(&mut world, crate::world::USE_KEY);
        idle(&mut world, (2.0 * crate::world::FADE_TIME / DT) as u32 + 4);
        assert_eq!(world.run.depth, 2);
        assert!(world.effects.sight_active());
    }
}
