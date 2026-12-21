//! Training in [Town] (spec 4.1b, 4.6): the perks and skills each class can
//! learn, the level that makes each trainable, and paying the trainer to
//! learn one. Pure game logic; the screen is [`crate::trainer_ui`].
//!
//! [`crate::items::Character::perks`] is the character's own list: one
//! [`Perk`] for each entry of their class's [`catalogue`], in its order, kept
//! in line by [`refresh`]. A brand-new character's list is empty (a level 1
//! character has nothing to show); it is filled the first time a level is
//! gained, and by [`refresh`] or [`train`] whenever they are called.
//!
//! Every perk is passive: once trained it works for good, on numbers the
//! fight already has ([`Boons`]). Active skills are still to come (spec 9).

use crate::{
    combat::{Attack, Weapon},
    items::{Character, Class, Perk, PerkState},
};

/// One thing a trainer can teach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerkDef {
    pub name: &'static str,
    /// What it does, in a line for the trainer's screen.
    pub description: &'static str,
    /// The character level that makes it trainable.
    pub level: u32,
    /// What the trainer asks, in coin.
    pub price: u64,
}

/// What a perk does in play, as a share more (or, for the guard, less) of
/// something the fight already has.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// Maximum health, as a share more.
    MaxHealth(f32),
    /// Maximum mana, as a share more.
    MaxMana(f32),
    /// Maximum stamina, in points more.
    MaxStamina(f32),
    /// Damage with melee weapons and bare hands, as a share more.
    MeleeDamage(f32),
    /// Damage with bows, as a share more.
    RangedDamage(f32),
    /// Damage with staves and wands, as a share more.
    SpellPower(f32),
    /// Speed of a bow's draw and loose, as a share more.
    RangedSpeed(f32),
    /// Speed of casting with a staff or wand, as a share more.
    CastSpeed(f32),
    /// Walking and running speed, as a share more.
    Movement(f32),
    /// How fast stamina comes back, as a share more.
    StaminaRegen(f32),
    /// How fast mana comes back, as a share more.
    ManaRegen(f32),
    /// The share of a blocked blow that gets through, as a share less.
    Guard(f32),
}

/// The trainer's prices, by the level a perk needs: dearer the further on.
pub const PRICE_LEVEL_2: u64 = 150;
pub const PRICE_LEVEL_4: u64 = 550;
pub const PRICE_LEVEL_6: u64 = 1100;
pub const PRICE_LEVEL_9: u64 = 2800;

const fn perk(name: &'static str, description: &'static str, level: u32, price: u64) -> PerkDef {
    PerkDef {
        name,
        description,
        level,
        price,
    }
}

/// The Barbarian: a heavy hitter but slow. Harder to bring down, harder
/// blows, wind for more of them, and a guard that holds.
const BARBARIAN: [PerkDef; 4] = [
    perk("Thick Hide", "15% more maximum health.", 2, PRICE_LEVEL_2),
    perk(
        "Heavy Hands",
        "12% more damage with melee weapons and bare hands.",
        4,
        PRICE_LEVEL_4,
    ),
    perk(
        "Second Wind",
        "Stamina comes back 35% faster.",
        6,
        PRICE_LEVEL_6,
    ),
    perk(
        "Bulwark",
        "A blocked blow lets 40% less of its damage through.",
        9,
        PRICE_LEVEL_9,
    ),
];
const BARBARIAN_EFFECTS: [Effect; 4] = [
    Effect::MaxHealth(0.15),
    Effect::MeleeDamage(0.12),
    Effect::StaminaRegen(0.35),
    Effect::Guard(0.4),
];

/// The Ranger: excels with bows. Harder shots, quicker feet, a quicker
/// draw, and the wind to keep running.
const RANGER: [PerkDef; 4] = [
    perk("Steady Aim", "12% more damage with bows.", 2, PRICE_LEVEL_2),
    perk("Fleet Foot", "Walks and runs 8% faster.", 4, PRICE_LEVEL_4),
    perk(
        "Quick Draw",
        "Draws and looses a bow 12% faster.",
        6,
        PRICE_LEVEL_6,
    ),
    perk("Long Wind", "25 more maximum stamina.", 9, PRICE_LEVEL_9),
];
const RANGER_EFFECTS: [Effect; 4] = [
    Effect::RangedDamage(0.12),
    Effect::Movement(0.08),
    Effect::RangedSpeed(0.12),
    Effect::MaxStamina(25.0),
];

/// The Mage: a master of magic but physically incapable. Every perk is
/// magic.
const MAGE: [PerkDef; 4] = [
    perk("Deep Well", "25% more maximum mana.", 2, PRICE_LEVEL_2),
    perk(
        "Quick Tongue",
        "Casts with a staff or wand 12% faster.",
        4,
        PRICE_LEVEL_4,
    ),
    perk(
        "Wellspring",
        "Mana comes back 50% faster.",
        6,
        PRICE_LEVEL_6,
    ),
    perk(
        "Arcane Mastery",
        "15% more damage with staves and wands.",
        9,
        PRICE_LEVEL_9,
    ),
];
const MAGE_EFFECTS: [Effect; 4] = [
    Effect::MaxMana(0.25),
    Effect::CastSpeed(0.12),
    Effect::ManaRegen(0.5),
    Effect::SpellPower(0.15),
];

/// Everything a character of `class` can learn, in the order it is shown.
pub fn catalogue(class: Class) -> &'static [PerkDef] {
    match class {
        Class::Barbarian => &BARBARIAN,
        Class::Ranger => &RANGER,
        Class::Mage => &MAGE,
    }
}

/// What the `index`th entry of `class`'s [`catalogue`] does once trained.
pub fn effect(class: Class, index: usize) -> Option<Effect> {
    let effects: &[Effect] = match class {
        Class::Barbarian => &BARBARIAN_EFFECTS,
        Class::Ranger => &RANGER_EFFECTS,
        Class::Mage => &MAGE_EFFECTS,
    };
    effects.get(index).copied()
}

/// Brings `ch.perks` in line with their class's [`catalogue`] and their
/// level: one entry each, in order; what was trained stays trained, what
/// the level now allows becomes trainable. Call it for a new character and
/// after every level gained.
pub fn refresh(ch: &mut Character) {
    let defs = catalogue(ch.class);
    let trained: Vec<bool> = (0..defs.len())
        .map(|i| {
            ch.perks
                .get(i)
                .is_some_and(|p| p.state == PerkState::Trained)
        })
        .collect();
    ch.perks = defs
        .iter()
        .zip(trained)
        .map(|(def, trained)| Perk {
            name: def.name.to_string(),
            state: if trained {
                PerkState::Trained
            } else if ch.level >= def.level {
                PerkState::Trainable
            } else {
                PerkState::Locked(def.level)
            },
        })
        .collect();
}

/// Why the trainer would not teach something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainError {
    /// The character has not reached the level for it.
    Locked(u32),
    /// Already learned.
    Trained,
    /// Not enough coin.
    CannotAfford,
    /// No such entry.
    Nothing,
}

impl TrainError {
    /// A line for the player.
    pub fn message(self) -> String {
        match self {
            TrainError::Locked(level) => format!("Come back at level {level}"),
            TrainError::Trained => "Already learned".to_string(),
            TrainError::CannotAfford => "Not enough coin".to_string(),
            TrainError::Nothing => "Nothing there".to_string(),
        }
    }
}

/// Pays the trainer for the `index`th entry of the character's class's
/// [`catalogue`] and learns it, for good. Nothing changes if it fails,
/// except that the character's list is brought in line ([`refresh`]).
/// What it changes in the fight reaches it when the world next brings the
/// fighter in line with the character.
pub fn train(ch: &mut Character, index: usize) -> Result<(), TrainError> {
    refresh(ch);
    let def = catalogue(ch.class).get(index).ok_or(TrainError::Nothing)?;
    match ch.perks[index].state {
        PerkState::Trained => return Err(TrainError::Trained),
        PerkState::Locked(level) => return Err(TrainError::Locked(level)),
        PerkState::Trainable => {}
    }
    if ch.currency < def.price {
        return Err(TrainError::CannotAfford);
    }
    ch.currency = ch.currency.saturating_sub(def.price);
    ch.perks[index].state = PerkState::Trained;
    Ok(())
}

/// What a character's trained perks do in play, all together: multipliers
/// on what the fight already has (1 for none) and stamina added (0 for
/// none). Perks work on top of what attributes give (see
/// [`crate::derived`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Boons {
    /// Maximum health is multiplied by this.
    pub max_health: f32,
    /// Maximum mana is multiplied by this.
    pub max_mana: f32,
    /// Maximum stamina has this added.
    pub max_stamina: f32,
    /// The damage of melee weapons and bare hands is multiplied by this.
    pub melee_damage: f32,
    /// The damage of bows is multiplied by this.
    pub ranged_damage: f32,
    /// The damage of staves and wands is multiplied by this.
    pub spell_power: f32,
    /// The windup and recovery of melee weapons are divided by this.
    pub melee_speed: f32,
    /// The windup and recovery of bows are divided by this.
    pub ranged_speed: f32,
    /// The windup and recovery of staves and wands are divided by this.
    pub cast_speed: f32,
    /// Walking and running speed are multiplied by this.
    pub movement: f32,
    /// Stamina comes back this many times as fast.
    pub stamina_regen: f32,
    /// Mana comes back this many times as fast.
    pub mana_regen: f32,
    /// The share of a blocked blow that gets through is multiplied by this.
    pub guard: f32,
}

impl Boons {
    /// No perks: changes nothing.
    pub const NONE: Boons = Boons {
        max_health: 1.0,
        max_mana: 1.0,
        max_stamina: 0.0,
        melee_damage: 1.0,
        ranged_damage: 1.0,
        spell_power: 1.0,
        melee_speed: 1.0,
        ranged_speed: 1.0,
        cast_speed: 1.0,
        movement: 1.0,
        stamina_regen: 1.0,
        mana_regen: 1.0,
        guard: 1.0,
    };

    /// These boons with `effect` added: shares multiply, so two perks on
    /// the same number compound.
    pub fn with(mut self, effect: Effect) -> Boons {
        match effect {
            Effect::MaxHealth(s) => self.max_health *= 1.0 + s,
            Effect::MaxMana(s) => self.max_mana *= 1.0 + s,
            Effect::MaxStamina(n) => self.max_stamina += n,
            Effect::MeleeDamage(s) => self.melee_damage *= 1.0 + s,
            Effect::RangedDamage(s) => self.ranged_damage *= 1.0 + s,
            Effect::SpellPower(s) => self.spell_power *= 1.0 + s,
            Effect::RangedSpeed(s) => self.ranged_speed *= 1.0 + s,
            Effect::CastSpeed(s) => self.cast_speed *= 1.0 + s,
            Effect::Movement(s) => self.movement *= 1.0 + s,
            Effect::StaminaRegen(s) => self.stamina_regen *= 1.0 + s,
            Effect::ManaRegen(s) => self.mana_regen *= 1.0 + s,
            Effect::Guard(s) => self.guard *= (1.0 - s).max(0.0),
        }
        self
    }

    /// The multiplier on the damage of a weapon that attacks by `attack`.
    pub fn damage_for(&self, attack: Attack) -> f32 {
        match attack {
            Attack::Melee => self.melee_damage,
            Attack::Ranged => self.ranged_damage,
            Attack::Magic => self.spell_power,
        }
    }

    /// The divisor on the windup and recovery of a weapon that attacks by
    /// `attack`.
    pub fn speed_for(&self, attack: Attack) -> f32 {
        match attack {
            Attack::Melee => self.melee_speed,
            Attack::Ranged => self.ranged_speed,
            Attack::Magic => self.cast_speed,
        }
    }

    /// `weapon` as these boons wield it: its damage scaled, its windup and
    /// recovery shortened. Nothing else about it changes.
    pub fn weapon(&self, weapon: Weapon) -> Weapon {
        let speed = self.speed_for(weapon.attack);
        Weapon {
            damage: weapon.damage * self.damage_for(weapon.attack),
            windup: weapon.windup / speed,
            recover: weapon.recover / speed,
            ..weapon
        }
    }
}

impl Default for Boons {
    fn default() -> Self {
        Boons::NONE
    }
}

/// What `ch`'s trained perks do in play. A perk counts only when it is
/// trained and stands where its class's [`catalogue`] puts it, by name.
pub fn boons(ch: &Character) -> Boons {
    catalogue(ch.class)
        .iter()
        .enumerate()
        .filter(|(i, def)| {
            ch.perks
                .get(*i)
                .is_some_and(|p| p.state == PerkState::Trained && p.name == def.name)
        })
        .filter_map(|(i, _)| effect(ch.class, i))
        .fold(Boons::NONE, Boons::with)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{FISTS, SWORD};
    use crate::items::WeaponKind;

    fn at_level(class: Class, level: u32, coin: u64) -> Character {
        let mut ch = Character::new("Test", class);
        ch.level = level;
        ch.currency = coin;
        refresh(&mut ch);
        ch
    }

    #[test]
    fn each_class_has_four_perks_spread_over_the_first_two_layers() {
        let mut names = std::collections::HashSet::new();
        for class in Class::ALL {
            let defs = catalogue(class);
            assert_eq!(defs.len(), 4, "{class:?}");
            // Trainable from level 2 to about 10, and dearer further on.
            assert_eq!(defs[0].level, 2);
            assert!((9..=10).contains(&defs[3].level));
            for w in defs.windows(2) {
                assert!(w[0].level < w[1].level && w[0].price < w[1].price);
            }
            for (i, def) in defs.iter().enumerate() {
                assert!(names.insert(def.name), "{} twice", def.name);
                assert!(!def.description.is_empty() && def.description.is_ascii());
                assert!(effect(class, i).is_some());
            }
            assert_eq!(effect(class, defs.len()), None);
        }
    }

    #[test]
    fn the_list_follows_the_level_and_keeps_what_was_trained() {
        for class in Class::ALL {
            let defs = catalogue(class);
            let mut ch = Character::new("Test", class);
            // A new character has nothing to show, and level 1 nothing to
            // train.
            assert!(ch.perks.is_empty());
            refresh(&mut ch);
            assert_eq!(ch.perks.len(), defs.len());
            for (perk, def) in ch.perks.iter().zip(defs) {
                assert_eq!(perk.name, def.name);
                assert_eq!(perk.state, PerkState::Locked(def.level));
            }
            // Gaining a level fills it in by itself.
            let mut fresh = Character::new("Test", class);
            assert_eq!(fresh.gain_xp(100), 1);
            assert_eq!(fresh.perks[0].state, PerkState::Trainable);
            assert_eq!(fresh.perks[1].state, PerkState::Locked(defs[1].level));
            // What was trained stays trained, whatever the level says.
            let mut ch = at_level(class, 5, 10_000);
            train(&mut ch, 1).unwrap();
            ch.level = 1;
            refresh(&mut ch);
            assert_eq!(ch.perks[1].state, PerkState::Trained);
            assert_eq!(ch.perks[0].state, PerkState::Locked(defs[0].level));
            // Refreshing twice is refreshing once.
            let once = ch.clone();
            refresh(&mut ch);
            assert_eq!(ch, once);
        }
    }

    #[test]
    fn training_takes_the_price_and_lasts() {
        for class in Class::ALL {
            let defs = catalogue(class);
            let mut ch = at_level(class, 10, 100_000);
            for (i, def) in defs.iter().enumerate() {
                let before = ch.currency;
                assert_eq!(train(&mut ch, i), Ok(()));
                assert_eq!(ch.currency, before - def.price);
                assert_eq!(ch.perks[i].state, PerkState::Trained);
            }
            // Exactly the price is enough.
            let mut exact = at_level(class, 2, defs[0].price);
            assert_eq!(train(&mut exact, 0), Ok(()));
            assert_eq!(exact.currency, 0);
        }
    }

    #[test]
    fn a_refusal_changes_nothing() {
        for class in Class::ALL {
            let defs = catalogue(class);
            let check = |ch: &Character, index: usize, want: TrainError| {
                let mut c = ch.clone();
                assert_eq!(train(&mut c, index), Err(want));
                assert_eq!(&c, ch);
                assert!(!want.message().is_empty());
            };
            let ch = at_level(class, 4, 100_000);
            check(&ch, 2, TrainError::Locked(defs[2].level));
            check(&ch, defs.len(), TrainError::Nothing);
            check(&ch, usize::MAX, TrainError::Nothing);
            let poor = at_level(class, 4, defs[1].price - 1);
            check(&poor, 1, TrainError::CannotAfford);
            let mut done = ch.clone();
            train(&mut done, 0).unwrap();
            check(&done, 0, TrainError::Trained);
        }
        assert_eq!(TrainError::Locked(6).message(), "Come back at level 6");
    }

    #[test]
    fn nothing_trained_changes_nothing() {
        for class in Class::ALL {
            assert_eq!(boons(&Character::new("Test", class)), Boons::NONE);
            assert_eq!(boons(&at_level(class, 20, 0)), Boons::NONE);
        }
        for w in [SWORD, FISTS, Weapon::of(WeaponKind::Bow, 7.0)] {
            assert_eq!(Boons::NONE.weapon(w), w);
        }
        assert_eq!(Boons::default(), Boons::NONE);
    }

    #[test]
    fn a_perk_counts_only_under_its_own_name() {
        let mut ch = at_level(Class::Barbarian, 10, 0);
        ch.perks[0] = Perk {
            name: "Something Else".to_string(),
            state: PerkState::Trained,
        };
        assert_eq!(boons(&ch), Boons::NONE);
    }

    #[test]
    fn a_weapon_perk_touches_only_its_own_kind_of_weapon() {
        let bow = Weapon::of(WeaponKind::Bow, 10.0);
        let staff = Weapon::of(WeaponKind::Staff, 10.0);
        let axe = Weapon::of(WeaponKind::Axe, 10.0);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        for (effect, hits) in [
            (Effect::MeleeDamage(0.12), axe),
            (Effect::RangedDamage(0.12), bow),
            (Effect::SpellPower(0.15), staff),
            (Effect::RangedSpeed(0.12), bow),
            (Effect::CastSpeed(0.12), staff),
        ] {
            let b = Boons::NONE.with(effect);
            for w in [axe, bow, staff, FISTS] {
                let got = b.weapon(w);
                if w == hits || (w == FISTS && matches!(effect, Effect::MeleeDamage(_))) {
                    assert_ne!(got, w, "{effect:?} left {w:?} alone");
                } else {
                    assert_eq!(got, w, "{effect:?} moved {w:?}");
                }
                // Damage or speed, never both.
                let damage = matches!(
                    effect,
                    Effect::MeleeDamage(_) | Effect::RangedDamage(_) | Effect::SpellPower(_)
                );
                if damage {
                    assert_eq!((got.windup, got.recover), (w.windup, w.recover));
                } else {
                    assert!(close(got.damage, w.damage));
                }
            }
        }
        // Two perks on one number compound.
        let twice = Boons::NONE
            .with(Effect::Movement(0.1))
            .with(Effect::Movement(0.1));
        assert!(close(twice.movement, 1.21));
        assert_eq!(Boons::NONE.with(Effect::Guard(2.0)).guard, 0.0);
    }
}

/// Each perk at work in the world: it changes exactly what it says, and
/// nothing else.
#[cfg(test)]
mod in_the_world {
    use super::*;
    use crate::{
        combat::{self, MANA_REGEN, STAMINA_DELAY, STAMINA_REGEN, Stance},
        player::WALK_SPEED,
        run::Run,
        world::World,
    };
    use engine::{InputState, KeyCode, glam::Vec2};

    const DT: f32 = 1.0 / 60.0;

    /// A world with no enemies, playing `class` at level 10 with coin to
    /// train anything.
    fn calm(class: Class) -> World {
        let mut world = World::with_class(Run::new(1), class);
        world.combat.enemies.clear();
        world.character.level = 10;
        world.character.currency = 100_000;
        refresh(&mut world.character);
        world
    }

    fn learn(world: &mut World, index: usize) {
        train(&mut world.character, index).unwrap();
        world.apply_gear();
    }

    fn run_ticks(world: &mut World, keys: &[KeyCode], ticks: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..ticks {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    /// Every number a perk might change, as the world has it.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Numbers([f32; 10]);

    const NAMES: [&str; 10] = [
        "max health",
        "max mana",
        "max stamina",
        "damage",
        "windup",
        "recovery",
        "guard",
        "stamina regen",
        "mana regen",
        "movement",
    ];

    fn numbers(world: &World) -> Numbers {
        let f = &world.combat.fighter;
        Numbers([
            f.max_health,
            f.max_mana,
            f.max_stamina,
            f.weapon.damage,
            f.weapon.windup,
            f.weapon.recover,
            f.block_share,
            f.stamina_regen,
            f.mana_regen,
            crate::derived::movement(&world.character),
        ])
    }

    /// What `effect` should make of `before`.
    fn expected(before: Numbers, effect: Effect) -> Numbers {
        let mut n = before.0;
        match effect {
            Effect::MaxHealth(s) => n[0] = (n[0] * (1.0 + s)).round(),
            Effect::MaxMana(s) => n[1] = (n[1] * (1.0 + s)).round(),
            Effect::MaxStamina(add) => n[2] += add,
            Effect::MeleeDamage(s) | Effect::RangedDamage(s) | Effect::SpellPower(s) => {
                n[3] *= 1.0 + s
            }
            Effect::RangedSpeed(s) | Effect::CastSpeed(s) => {
                n[4] /= 1.0 + s;
                n[5] /= 1.0 + s;
            }
            Effect::Guard(s) => n[6] *= 1.0 - s,
            Effect::StaminaRegen(s) => n[7] *= 1.0 + s,
            Effect::ManaRegen(s) => n[8] *= 1.0 + s,
            Effect::Movement(s) => n[9] *= 1.0 + s,
        }
        Numbers(n)
    }

    #[test]
    fn each_perk_changes_exactly_what_it_says() {
        for class in Class::ALL {
            for (i, def) in catalogue(class).iter().enumerate() {
                let mut world = calm(class);
                let before = numbers(&world);
                learn(&mut world, i);
                let after = numbers(&world);
                let want = expected(before, effect(class, i).unwrap());
                let mut moved = 0;
                for k in 0..NAMES.len() {
                    let (got, want, was) = (after.0[k], want.0[k], before.0[k]);
                    assert!(
                        (got - want).abs() <= 1e-4 * want.abs().max(1.0),
                        "{}: {} is {got}, not {want}",
                        def.name,
                        NAMES[k]
                    );
                    moved += usize::from(got != was);
                }
                assert!(moved >= 1, "{} changed nothing", def.name);
                // The fight's weapon is the one the character sheet shows.
                assert_eq!(
                    world.combat.fighter.weapon,
                    crate::derived::weapon(&world.character)
                );
            }
        }
    }

    #[test]
    fn heavy_hands_shows_on_the_sheet() {
        let mut world = calm(Class::Barbarian);
        let (low, high) = crate::derived::damage_range(&world.character);
        learn(&mut world, 1);
        let (l, h) = crate::derived::damage_range(&world.character);
        assert!(l >= low && h > high, "{low}-{high} to {l}-{h}");
    }

    #[test]
    fn thick_hide_and_deep_well_raise_the_pools() {
        let mut barbarian = calm(Class::Barbarian);
        let health = barbarian.character.max_health();
        learn(&mut barbarian, 0);
        assert_eq!(
            barbarian.character.max_health(),
            (health as f32 * 1.15).round() as u32
        );
        assert_eq!(
            barbarian.combat.fighter.max_health,
            barbarian.character.max_health() as f32
        );
        let mut mage = calm(Class::Mage);
        let mana = mage.character.max_mana();
        learn(&mut mage, 0);
        assert_eq!(
            mage.character.max_mana(),
            (mana as f32 * 1.25).round() as u32
        );
        // Room to fill, not filled: drinking and resting do that.
        assert!(mage.combat.fighter.mana < mage.combat.fighter.max_mana);
    }

    #[test]
    fn second_wind_and_long_wind_bring_more_stamina_back() {
        let regained = |class: Class, perk: Option<usize>, seconds: f32| {
            let mut world = calm(class);
            if let Some(i) = perk {
                learn(&mut world, i);
            }
            world.combat.fighter.stamina = 0.0;
            world.combat.fighter.rested = STAMINA_DELAY;
            run_ticks(&mut world, &[], (seconds / DT).round() as u32);
            world.combat.fighter.stamina
        };
        // What the class's own Agility gives, the perks work on top of.
        let agility = |class: Class| crate::derived::Derived::of(&class.base_attributes());
        let rate = STAMINA_REGEN * agility(Class::Barbarian).stamina_regen;
        let plain = regained(Class::Barbarian, None, 1.0);
        let winded = regained(Class::Barbarian, Some(2), 1.0);
        assert!((plain - rate).abs() < 0.5, "{plain}");
        assert!((winded - rate * 1.35).abs() < 0.5, "{winded}");
        // Long Wind: more to fill, and it fills.
        let rested = combat::MAX_STAMINA * agility(Class::Ranger).max_stamina;
        let full = regained(Class::Ranger, Some(3), 10.0);
        assert_eq!(full, rested + 25.0);
        assert_eq!(regained(Class::Ranger, None, 10.0), rested);
    }

    #[test]
    fn wellspring_brings_mana_back_faster() {
        let regained = |perk: bool| {
            let mut world = calm(Class::Mage);
            if perk {
                learn(&mut world, 2);
            }
            world.combat.fighter.mana = 0.0;
            run_ticks(&mut world, &[], 120);
            world.combat.fighter.mana
        };
        let (plain, quick) = (regained(false), regained(true));
        assert!((plain - 2.0 * MANA_REGEN).abs() < 0.1, "{plain}");
        assert!((quick - 3.0 * MANA_REGEN).abs() < 0.1, "{quick}");
    }

    #[test]
    fn fleet_foot_walks_further() {
        let walked = |perk: bool| {
            let mut world = calm(Class::Ranger);
            if perk {
                learn(&mut world, 1);
            }
            let start = world.player.pos;
            run_ticks(&mut world, &[KeyCode::KeyW], 30);
            (
                world.player.pos.distance(start),
                crate::derived::movement(&world.character),
            )
        };
        let (plain, pace) = walked(false);
        let (fleet, quick) = walked(true);
        assert!((quick / pace - 1.08).abs() < 1e-5);
        for (went, pace) in [(plain, pace), (fleet, quick)] {
            let expected = WALK_SPEED * pace * DT * 30.0;
            assert!((went - expected).abs() < 1e-3, "{went} for {expected}");
        }
    }

    #[test]
    fn bulwark_holds_back_more_of_a_blocked_blow() {
        let taken = |perk: bool| {
            let mut world = calm(Class::Barbarian);
            if perk {
                learn(&mut world, 3);
            }
            let f = &mut world.combat.fighter;
            f.stance = Stance::Guarding { t: 1.0 };
            let before = f.health;
            let ahead = Vec2::new(0.0, -1.0);
            // What the armour the run starts in lets by reaches the guard.
            let past_armour = f.armoured(20.0);
            assert!(past_armour < 20.0);
            let outcome = f.receive(20.0, ahead, ahead, &mut Vec::new());
            assert_eq!(outcome, combat::Outcome::Blocked);
            (before - f.health, past_armour)
        };
        let ((plain, past_armour), (held, _)) = (taken(false), taken(true));
        assert!(
            (plain - past_armour * combat::WEAPON_BLOCK).abs() < 1e-4,
            "{plain}"
        );
        assert!((held - plain * 0.6).abs() < 1e-4, "{held}");
    }
}
