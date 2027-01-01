//! What a character's attributes do in play (spec 4.6): pure game logic.
//!
//! Each attribute turns into a multiplier on something the fight already
//! has: Strength on the damage of melee and ranged weapons (and bare hands),
//! Wisdom on the damage of magic weapons, Dexterity on how fast melee and
//! ranged weapons attack and how near enemies notice from, Intelligence on how fast magic weapons cast,
//! Agility on how fast the player walks and runs, how much stamina they
//! have and how fast it comes back, and Vitality on how fast health comes
//! back. Vitality and Intelligence also set maximum health and mana, which
//! [`Character`] works out itself.
//!
//! Attributes are totals: base plus gear ([`Character::attributes`]), so a
//! point from levelling and a point from a ring count the same. Every
//! multiplier is exactly 1 at [`NEUTRAL`], moves a fixed step per point
//! either way, and is clamped, so cursed gear or huge totals can never make
//! damage or timings zero, negative or absurd.
//!
//! Trained perks ([`crate::training::Boons`]) work on top of what the
//! attributes give: [`weapon`], [`movement`], [`cooldown`],
//! [`max_stamina`], [`stamina_regen`] and [`damage_range`] count both.

use crate::{
    combat::{self, Attack, FISTS, HEALTH_REGEN, MAX_STAMINA, Weapon},
    items::{Attribute, Attributes, Character, ItemKind, OffHandKind, Slot, WeaponKind},
};

/// The attribute value at which every multiplier is 1.
pub const NEUTRAL: i32 = 10;

/// Strength and Wisdom: damage gained (or lost) per point from [`NEUTRAL`].
pub const DAMAGE_PER_POINT: f32 = 0.02;
/// Damage and spell power never go outside this range.
pub const DAMAGE_RANGE: (f32, f32) = (0.5, 4.0);

/// Dexterity and Intelligence: attack or casting speed per point.
pub const SPEED_PER_POINT: f32 = 0.01;
/// Attack and casting speed never go outside this range. At the top, bare
/// hands (the quickest weapon) still wind up for several ticks, and every
/// fixed window in the fight (the chain, the press buffer, the charge, the
/// parry) is measured from the swing's ends, not against its length.
pub const SPEED_RANGE: (f32, f32) = (0.7, 1.6);

/// Agility: walking and running speed per point.
pub const MOVE_PER_POINT: f32 = 0.01;
/// Movement speed never goes outside this range.
pub const MOVE_RANGE: (f32, f32) = (0.8, 1.4);

/// Agility: maximum stamina per point, as a share of
/// [`MAX_STAMINA`]: one point of stamina.
pub const STAMINA_PER_POINT: f32 = 0.0125;
/// Maximum stamina, before trained perks, never goes outside this range of
/// [`MAX_STAMINA`]. At the bottom a dodge and a heavy swing can still both
/// be paid for from full.
pub const STAMINA_RANGE: (f32, f32) = (0.75, 1.5);

/// Agility: how fast stamina comes back, per point.
pub const STAMINA_REGEN_PER_POINT: f32 = 0.01;
/// How fast stamina comes back, before trained perks, never goes outside
/// this range.
pub const STAMINA_REGEN_RANGE: (f32, f32) = (0.8, 1.4);

/// Vitality: how fast health comes back, per point.
pub const HEALTH_REGEN_PER_POINT: f32 = 0.03;
/// How fast health comes back never goes outside this range of
/// [`HEALTH_REGEN`]: always a trickle, never a potion's work.
pub const HEALTH_REGEN_RANGE: (f32, f32) = (0.4, 3.0);

/// Wisdom: how much shorter a skill's cooldown is, per point.
pub const COOLDOWN_PER_POINT: f32 = 0.01;
/// A skill's cooldown never goes outside this range of its own length: the
/// wisest still wait, and a fool does not wait for ever.
pub const COOLDOWN_RANGE: (f32, f32) = (0.6, 1.25);

/// Dexterity: how much nearer enemies notice from, per point.
pub const STEALTH_PER_POINT: f32 = 0.02;
/// How far off enemies notice from never goes outside this range of their
/// own: the clumsy are no louder than anyone.
pub const STEALTH_RANGE: (f32, f32) = (0.5, 1.0);

/// What a set of attributes does in play, as multipliers. All 1 with every
/// attribute at [`NEUTRAL`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Derived {
    /// Strength: the damage of melee and ranged weapons and of bare hands is
    /// multiplied by this.
    pub damage: f32,
    /// Wisdom: the damage of magic weapons (staff, wand) is multiplied by
    /// this.
    pub spell_power: f32,
    /// Dexterity: the windup and recovery of melee and ranged weapons are
    /// divided by this.
    pub attack_speed: f32,
    /// Intelligence: the windup and recovery of magic weapons are divided by
    /// this.
    pub cast_speed: f32,
    /// Agility: walking and running speed are multiplied by this.
    pub movement: f32,
    /// Agility: maximum stamina is [`MAX_STAMINA`] times this.
    pub max_stamina: f32,
    /// Agility: stamina comes back this many times as fast.
    pub stamina_regen: f32,
    /// Vitality: health comes back at [`HEALTH_REGEN`] times this.
    pub health_regen: f32,
    /// Wisdom: a skill's cooldown ([`crate::skills::SkillDef::cooldown`])
    /// runs this many times as long: under 1 for the wise.
    pub cooldown: f32,
    /// Dexterity: enemies notice from this many times as far off.
    pub stealth: f32,
}

/// `1 + per_point * (value - NEUTRAL)`, clamped to `range`. Worked in `f32`
/// so no attribute value, however extreme, can overflow.
fn multiplier(value: i32, per_point: f32, (low, high): (f32, f32)) -> f32 {
    (1.0 + per_point * (value as f32 - NEUTRAL as f32)).clamp(low, high)
}

impl Derived {
    /// What attributes all at [`NEUTRAL`] give: changes nothing.
    #[cfg(test)]
    pub const NEUTRAL: Derived = Derived {
        damage: 1.0,
        spell_power: 1.0,
        attack_speed: 1.0,
        cast_speed: 1.0,
        movement: 1.0,
        max_stamina: 1.0,
        stamina_regen: 1.0,
        health_regen: 1.0,
        cooldown: 1.0,
        stealth: 1.0,
    };

    /// The multipliers `attributes` (totals, gear included) give.
    pub fn of(attributes: &Attributes) -> Derived {
        let get = |a| attributes.get(a);
        Derived {
            damage: multiplier(get(Attribute::Strength), DAMAGE_PER_POINT, DAMAGE_RANGE),
            spell_power: multiplier(get(Attribute::Wisdom), DAMAGE_PER_POINT, DAMAGE_RANGE),
            attack_speed: multiplier(get(Attribute::Dexterity), SPEED_PER_POINT, SPEED_RANGE),
            cast_speed: multiplier(get(Attribute::Intelligence), SPEED_PER_POINT, SPEED_RANGE),
            movement: multiplier(get(Attribute::Agility), MOVE_PER_POINT, MOVE_RANGE),
            max_stamina: multiplier(get(Attribute::Agility), STAMINA_PER_POINT, STAMINA_RANGE),
            stamina_regen: multiplier(
                get(Attribute::Agility),
                STAMINA_REGEN_PER_POINT,
                STAMINA_REGEN_RANGE,
            ),
            health_regen: multiplier(
                get(Attribute::Vitality),
                HEALTH_REGEN_PER_POINT,
                HEALTH_REGEN_RANGE,
            ),
            cooldown: multiplier(get(Attribute::Wisdom), -COOLDOWN_PER_POINT, COOLDOWN_RANGE),
            stealth: multiplier(get(Attribute::Dexterity), -STEALTH_PER_POINT, STEALTH_RANGE),
        }
    }

    /// The multiplier on the damage of a weapon that attacks by `attack`:
    /// spell power for magic, Strength's for everything else.
    pub fn damage_for(&self, attack: Attack) -> f32 {
        match attack {
            Attack::Magic => self.spell_power,
            Attack::Melee | Attack::Ranged => self.damage,
        }
    }

    /// The divisor on the windup and recovery of a weapon that attacks by
    /// `attack`: casting speed for magic, attack speed for everything else.
    pub fn speed_for(&self, attack: Attack) -> f32 {
        match attack {
            Attack::Magic => self.cast_speed,
            Attack::Melee | Attack::Ranged => self.attack_speed,
        }
    }

    /// `weapon` as these attributes wield it: its damage scaled, its windup
    /// and recovery shortened (or drawn out). Nothing else about it changes.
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

/// The kind of weapon in `character`'s main hand, if any.
pub fn held(character: &Character) -> Option<WeaponKind> {
    character.inventory.held()
}

/// The damage range of what is in `character`'s main hand, before the
/// attributes: the weapon's own, or bare hands' with the class's own
/// points and the modifiers' added to both ends (see
/// [`crate::classes::ClassDef::bare_hands`] and [`iron_hands`]).
fn base_damage(character: &Character) -> (u32, u32) {
    let (low, high) = character.inventory.damage();
    let bare = character.inventory.equipped(Slot::MainHand).is_none();
    let class = if bare {
        character.class.def().bare_hands
    } else {
        0
    };
    let iron = iron_hands(character).saturating_add(class);
    (low.saturating_add(iron), high.saturating_add(iron))
}

/// The weapon in `character`'s main hand as combat sees it, before the
/// attributes: how it handles from its kind (bare hands without one), its
/// damage from the middle of the item's range, until hits roll.
pub fn base_weapon(character: &Character) -> Weapon {
    let (low, high) = base_damage(character);
    let damage = ((low as f32 + high as f32) / 2.0).max(1.0);
    match held(character) {
        Some(kind) => Weapon::of(kind, damage),
        None => Weapon { damage, ..FISTS },
    }
}

/// The weapon `character` fights with: [`base_weapon`] as their total
/// attributes wield it, then as their trained perks do
/// ([`crate::training::Boons::weapon`]).
pub fn weapon(character: &Character) -> Weapon {
    let wielded = Derived::of(&character.attributes()).weapon(base_weapon(character));
    crate::traits::boons(character).weapon(wielded)
}

/// How fast `character` walks and runs, as a multiplier: Agility's, then
/// their trained perks'.
pub fn movement(character: &Character) -> f32 {
    Derived::of(&character.attributes()).movement * crate::traits::boons(character).movement
}

/// How long `character` waits between uses of a skill, as a multiplier on
/// the skill's own cooldown: Wisdom's, then what modifiers take off it.
pub fn cooldown(character: &Character) -> f32 {
    Derived::of(&character.attributes()).cooldown * crate::traits::boons(character).cooldown
}

/// From how many times as far off as anyone `character` is noticed, by
/// Dexterity alone.
pub fn stealth(character: &Character) -> f32 {
    Derived::of(&character.attributes()).stealth
}

/// `character`'s stamina when rested: [`MAX_STAMINA`] as their Agility has
/// it, then what their trained perks add.
pub fn max_stamina(character: &Character) -> f32 {
    MAX_STAMINA * Derived::of(&character.attributes()).max_stamina
        + crate::traits::boons(character).max_stamina
}

/// How fast `character`'s stamina comes back, as a multiplier on
/// [`crate::combat::STAMINA_REGEN`]: Agility's, then their trained perks'.
pub fn stamina_regen(character: &Character) -> f32 {
    Derived::of(&character.attributes()).stamina_regen
        * crate::traits::boons(character).stamina_regen
}

/// The health `character` gets back each second, alive: [`HEALTH_REGEN`]
/// as their Vitality has it, then their race, then what all healing is worth
/// to them.
pub fn health_regen(character: &Character) -> f32 {
    HEALTH_REGEN
        * Derived::of(&character.attributes()).health_regen
        * character.race.def().mending
        * crate::traits::boons(character).healing
}

/// Whether `character` carries a shield in the off hand.
pub fn shielded(character: &Character) -> bool {
    matches!(
        character.inventory.equipped(Slot::OffHand).map(|i| i.kind),
        Some(ItemKind::OffHand {
            kind: OffHandKind::Shield,
            ..
        })
    )
}

/// The share of a blocked blow that a bare-handed guard lets through with
/// anything worn that hardens bare hands (0.6 without).
pub const IRON_BLOCK: f32 = 0.3;

/// The points of damage that what `character` wears adds to their bare
/// hands: none with a weapon in them.
pub fn iron_hands(character: &Character) -> u32 {
    if character.inventory.equipped(Slot::MainHand).is_some() {
        return 0;
    }
    crate::traits::boons(character).bare_hands as u32
}

/// The share of a blocked blow that gets through `character`'s guard: what
/// is in their hands sets it ([`combat::block_share`]), a modifier makes a
/// bare-handed guard as good as a weapon's, and their trained perks close
/// it further.
pub fn block_share(character: &Character) -> f32 {
    let bare = held(character).is_none();
    let block = combat::block_share(bare, shielded(character));
    let block = if bare && iron_hands(character) > 0 {
        block.min(IRON_BLOCK)
    } else {
        block
    };
    block * crate::traits::boons(character).guard
}

/// The damage range `character` deals, as the character sheet should show
/// it: the equipped weapon's range (bare hands' without one) scaled by
/// Strength, or by Wisdom for a magic weapon, and by any trained perk on
/// it, rounded to whole points, at least 1.
pub fn damage_range(character: &Character) -> (u32, u32) {
    let attack = base_weapon(character).attack;
    let scale = Derived::of(&character.attributes()).damage_for(attack)
        * crate::traits::boons(character).damage_for(attack);
    let (low, high) = base_damage(character);
    let low = ((low as f32 * scale).round() as u32).max(1);
    let high = ((high as f32 * scale).round() as u32).max(low);
    (low, high)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::SWORD,
        items::{Class, Item, ItemId, ItemKind, Rarity},
    };

    /// Attributes all at [`NEUTRAL`] but `a`, which is `value`.
    fn only(a: Attribute, value: i32) -> Attributes {
        let mut attributes = Attributes([NEUTRAL; 6]);
        attributes.set(a, value);
        attributes
    }

    /// The eight multipliers, in field order.
    fn fields(d: Derived) -> [f32; 8] {
        [
            d.damage,
            d.spell_power,
            d.attack_speed,
            d.cast_speed,
            d.movement,
            d.max_stamina,
            d.stamina_regen,
            d.health_regen,
        ]
    }

    /// Which fields each attribute moves.
    fn fields_of(a: Attribute) -> &'static [usize] {
        match a {
            Attribute::Strength => &[0],
            Attribute::Wisdom => &[1],
            Attribute::Dexterity => &[2],
            Attribute::Intelligence => &[3],
            Attribute::Agility => &[4, 5, 6],
            Attribute::Vitality => &[7],
        }
    }

    /// A character of `class` at `base`, holding a plain `kind` dealing
    /// `low` to `high`, or nothing.
    fn wielding(base: Attributes, kind: Option<WeaponKind>, (low, high): (u32, u32)) -> Character {
        let mut c = Character::new("Test", Class::Barbarian);
        c.base = base;
        if let Some(kind) = kind {
            let item = Item {
                id: ItemId(1),
                name: "Test weapon".to_string(),
                rarity: Rarity::Common,
                kind: ItemKind::Weapon {
                    kind,
                    min_damage: low,
                    max_damage: high,
                },
                bonuses: Attributes::ZERO,
                item_level: 1,
                enchants: Vec::new(),
                modifiers: Vec::new(),
            };
            let at = c.inventory.add(item).unwrap();
            c.inventory.equip(at).unwrap();
        }
        c
    }

    #[test]
    fn hardened_hands_add_their_points_to_bare_hands_and_to_nothing_held() {
        let neutral = Attributes([NEUTRAL; 6]);
        let gloves = |id| Item {
            id: ItemId(id),
            name: "Test gloves".to_string(),
            rarity: Rarity::Rare,
            kind: ItemKind::Armour {
                slot: Slot::Hands,
                armour: 1,
            },
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: vec![crate::modifiers::Modification {
                kind: crate::modifiers::Modifier::BareHands,
                power: 4,
            }],
        };
        let mut bare = wielding(neutral, None, (0, 0));
        assert_eq!(base_weapon(&bare).damage, 1.5);
        assert_eq!(damage_range(&bare), (1, 2));
        let at = bare.inventory.add(gloves(7)).unwrap();
        // In the pack they do nothing.
        assert_eq!(base_weapon(&bare).damage, 1.5);
        bare.inventory.equip(at).unwrap();
        // Four more at both ends, and they handle as bare hands still.
        assert_eq!(
            base_weapon(&bare),
            Weapon {
                damage: 5.5,
                ..FISTS
            }
        );
        assert_eq!(damage_range(&bare), (5, 6));
        // Strength scales the lot, the points included.
        let mut strong = wielding(only(Attribute::Strength, 20), None, (0, 0));
        let at = strong.inventory.add(gloves(7)).unwrap();
        strong.inventory.equip(at).unwrap();
        assert!((weapon(&strong).damage - 5.5 * 1.2).abs() < 1e-4);
        assert_eq!(damage_range(&strong), (6, 7));

        // A sword in the hand is a sword, gloves or no.
        let mut armed = wielding(neutral, Some(WeaponKind::Sword), (6, 10));
        let at = armed.inventory.add(gloves(7)).unwrap();
        armed.inventory.equip(at).unwrap();
        assert_eq!(base_weapon(&armed), Weapon::of(WeaponKind::Sword, 8.0));
        assert_eq!(damage_range(&armed), (6, 10));
    }

    #[test]
    fn everything_is_neutral_at_ten() {
        let d = Derived::of(&Attributes([NEUTRAL; 6]));
        assert_eq!(d, Derived::NEUTRAL);
        for w in [
            SWORD,
            FISTS,
            Weapon::of(WeaponKind::Bow, 7.0),
            Weapon::of(WeaponKind::Staff, 9.0),
        ] {
            assert_eq!(d.weapon(w), w);
        }
    }

    #[test]
    fn each_attribute_moves_only_its_own_numbers() {
        let neutral = fields(Derived::NEUTRAL);
        for a in Attribute::ALL {
            for value in [-40, 0, 9, 11, 25, 200] {
                let moved = fields(Derived::of(&only(a, value)));
                for (i, (&got, &was)) in moved.iter().zip(&neutral).enumerate() {
                    if fields_of(a).contains(&i) {
                        assert_ne!(got, was, "{a:?} at {value} left field {i} alone");
                    } else {
                        assert_eq!(got, was, "{a:?} at {value} moved field {i}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_step_per_point_is_as_documented() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(close(
            Derived::of(&only(Attribute::Strength, 15)).damage,
            1.1
        ));
        assert!(close(
            Derived::of(&only(Attribute::Wisdom, 5)).spell_power,
            0.9
        ));
        assert!(close(
            Derived::of(&only(Attribute::Dexterity, 30)).attack_speed,
            1.2
        ));
        assert!(close(
            Derived::of(&only(Attribute::Intelligence, 0)).cast_speed,
            0.9
        ));
        let quick = Derived::of(&only(Attribute::Agility, 20));
        assert!(close(quick.movement, 1.1));
        // A point of Agility is a point of stamina.
        assert!(close(quick.max_stamina * MAX_STAMINA, MAX_STAMINA + 10.0));
        assert!(close(quick.stamina_regen, 1.1));
        assert!(close(
            Derived::of(&only(Attribute::Vitality, 20)).health_regen,
            1.3
        ));
    }

    #[test]
    fn more_of_an_attribute_is_never_worse() {
        for a in Attribute::ALL {
            let mut last = fields(Derived::of(&only(a, -300)));
            for value in -299..=400 {
                let now = fields(Derived::of(&only(a, value)));
                for (n, l) in now.iter().zip(&last) {
                    assert!(n >= l, "{a:?} fell at {value}");
                }
                last = now;
            }
        }
    }

    #[test]
    fn every_multiplier_is_clamped_and_finite() {
        let ranges = [
            DAMAGE_RANGE,
            DAMAGE_RANGE,
            SPEED_RANGE,
            SPEED_RANGE,
            MOVE_RANGE,
            STAMINA_RANGE,
            STAMINA_REGEN_RANGE,
            HEALTH_REGEN_RANGE,
        ];
        for values in [[i32::MIN; 6], [i32::MAX; 6], [-1000; 6], [1000; 6], [0; 6]] {
            let d = fields(Derived::of(&Attributes(values)));
            for (v, (low, high)) in d.iter().zip(ranges) {
                assert!(v.is_finite() && *v > 0.0, "{values:?} gave {v}");
                assert!((low..=high).contains(v), "{values:?} gave {v}");
            }
        }
        // The ends are reached, not just approached.
        let lowest = Derived::of(&Attributes([i32::MIN; 6]));
        let highest = Derived::of(&Attributes([i32::MAX; 6]));
        assert_eq!(lowest.damage, DAMAGE_RANGE.0);
        assert_eq!(highest.damage, DAMAGE_RANGE.1);
        assert_eq!(lowest.attack_speed, SPEED_RANGE.0);
        assert_eq!(highest.cast_speed, SPEED_RANGE.1);
        assert_eq!(lowest.movement, MOVE_RANGE.0);
        assert_eq!(highest.movement, MOVE_RANGE.1);
        assert_eq!(lowest.max_stamina, STAMINA_RANGE.0);
        assert_eq!(highest.max_stamina, STAMINA_RANGE.1);
        assert_eq!(lowest.stamina_regen, STAMINA_REGEN_RANGE.0);
        assert_eq!(highest.stamina_regen, STAMINA_REGEN_RANGE.1);
        assert_eq!(lowest.health_regen, HEALTH_REGEN_RANGE.0);
        assert_eq!(highest.health_regen, HEALTH_REGEN_RANGE.1);
    }

    #[test]
    fn the_least_stamina_still_pays_for_a_dodge_and_a_heavy() {
        use crate::combat::{DODGE_COST, HEAVY_COST};
        let least = MAX_STAMINA * STAMINA_RANGE.0;
        assert!(least >= DODGE_COST + HEAVY_COST, "{least}");
    }

    #[test]
    fn strength_hits_harder_with_steel_and_wisdom_with_magic() {
        let strong = Derived::of(&only(Attribute::Strength, 35));
        let wise = Derived::of(&only(Attribute::Wisdom, 35));
        let staff = Weapon::of(WeaponKind::Staff, 10.0);
        let wand = Weapon::of(WeaponKind::Wand, 10.0);
        let bow = Weapon::of(WeaponKind::Bow, 10.0);
        for steel in [SWORD, FISTS, bow, Weapon::of(WeaponKind::Greataxe, 10.0)] {
            assert!((strong.weapon(steel).damage - steel.damage * 1.5).abs() < 1e-4);
            assert_eq!(wise.weapon(steel).damage, steel.damage);
        }
        for magic in [staff, wand] {
            assert!((wise.weapon(magic).damage - magic.damage * 1.5).abs() < 1e-4);
            assert_eq!(strong.weapon(magic).damage, magic.damage);
        }
    }

    #[test]
    fn dexterity_brings_noticing_nearer_within_bounds() {
        let of = |dex| Derived::of(&only(Attribute::Dexterity, dex)).stealth;
        for (dex, want) in [
            (-50, 1.0),
            (6, 1.0),
            (10, 1.0),
            (20, 0.8),
            (35, 0.5),
            (900, 0.5),
        ] {
            assert!((of(dex) - want).abs() < 1e-6, "{dex}: {}", of(dex));
        }
    }

    #[test]
    fn dexterity_quickens_steel_and_intelligence_quickens_casting() {
        let deft = Derived::of(&only(Attribute::Dexterity, 35));
        let clever = Derived::of(&only(Attribute::Intelligence, 35));
        let staff = Weapon::of(WeaponKind::Staff, 10.0);
        let bow = Weapon::of(WeaponKind::Bow, 10.0);
        for steel in [SWORD, FISTS, bow] {
            let quick = deft.weapon(steel);
            assert!((quick.windup - steel.windup / 1.25).abs() < 1e-6);
            assert!((quick.recover - steel.recover / 1.25).abs() < 1e-6);
            assert_eq!(clever.weapon(steel), steel);
        }
        let quick = clever.weapon(staff);
        assert!((quick.windup - staff.windup / 1.25).abs() < 1e-6);
        assert!((quick.recover - staff.recover / 1.25).abs() < 1e-6);
        assert_eq!(deft.weapon(staff), staff);
        // Only damage and timing change.
        let whole = Derived::of(&Attributes([60; 6])).weapon(SWORD);
        assert_eq!(
            Weapon {
                damage: SWORD.damage,
                windup: SWORD.windup,
                recover: SWORD.recover,
                ..whole
            },
            SWORD
        );
    }

    #[test]
    fn attack_speed_worn_quickens_steel_and_bows_alike() {
        use crate::modifiers::{Modifier, test_support};
        let neutral = Attributes([NEUTRAL; 6]);
        let speed = 1.0 + test_support::most(Modifier::AttackSpeed);
        for (kind, by) in [
            (Some(WeaponKind::Axe), speed),
            (Some(WeaponKind::Bow), speed),
            (None, speed),
            // Magic has a modifier of its own.
            (Some(WeaponKind::Staff), 1.0),
        ] {
            let mut ch = wielding(neutral, kind, (4, 8));
            let plain = weapon(&ch);
            let cap = Modifier::AttackSpeed.def().cap;
            test_support::wear(&mut ch, &[(Modifier::AttackSpeed, cap)]);
            let quick = weapon(&ch);
            assert!((quick.windup - plain.windup / by).abs() < 1e-5, "{kind:?}");
            assert!((quick.recover - plain.recover / by).abs() < 1e-5);
            assert_eq!(quick.damage, plain.damage);
        }
    }

    #[test]
    fn the_quickest_swing_still_takes_several_ticks() {
        // Bare hands are the quickest weapon there is; at the fastest the
        // attributes allow, the blow still lands ticks after it starts.
        let tick = 1.0 / 60.0;
        let fastest = Derived::of(&Attributes([i32::MAX; 6]));
        let fists = fastest.weapon(FISTS);
        assert!(fists.windup >= 3.0 * tick, "{}", fists.windup);
        assert!(fists.recover >= 3.0 * tick, "{}", fists.recover);
    }

    #[test]
    fn everything_that_quickens_a_weapon_at_once_leaves_it_two_ticks_of_windup() {
        use crate::{
            enchants::Enchant,
            items::{PerkState, Place},
            modifiers::{Modifier::*, test_support},
            traits::{self, Trait},
        };
        let kinds = || WeaponKind::ALL.into_iter().map(Some).chain([None]);
        let mut under = Vec::new();
        for class in Class::ALL {
            for t in Trait::of(class).map(Some).chain([None]) {
                for kind in kinds() {
                    let held = wielding(Attributes([i32::MAX / 4; 6]), kind, (4, 8));
                    let mut ch = Character::new("Test", class);
                    ch.base = held.base;
                    if let Some(it) = held.inventory.equipped(Slot::MainHand) {
                        let hand = Place::Equipped(Slot::MainHand);
                        assert!(ch.inventory.restore(hand, it.clone()));
                    }
                    ch.level = 60;
                    ch.run_trait = t;
                    ch.specialty = kind.filter(|_| class == Class::Apprentice);
                    crate::training::refresh(&mut ch);
                    for perk in &mut ch.perks {
                        perk.state = PerkState::Trained;
                    }
                    ch.trait_state.frenzy = traits::RAGE_MAX;
                    ch.trait_state.stacks = traits::STACK_MAX;
                    let caps = [AttackSpeed, CastSpeed].map(|m| (m, m.def().cap));
                    test_support::wear(&mut ch, &caps);
                    let mut fighter = combat::Fighter {
                        weapon: weapon(&ch),
                        flurry: crate::enchants::FLURRY_MAX,
                        ..combat::Fighter::default()
                    };
                    fighter.knack.quick = combat::rules::QUICK_CAP;
                    fighter.gear.flurry = Enchant::Flurry.cap() as f32 / 100.0;
                    let ticks = fighter.swing_times().0 * 60.0;
                    // Over one is two: a windup ends on a tick. Measured,
                    // 1.50 for a frenzied Barbarian with a dagger.
                    if ticks <= 1.0 {
                        under.push(format!("{class:?} {t:?} {kind:?}: {ticks:.2}"));
                    }
                }
            }
        }
        assert!(under.is_empty(), "{under:#?}");
    }

    #[test]
    fn the_classes_start_where_their_attributes_put_them() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-6;
        // STR, VIT, AGI, DEX, INT, WIS: Barbarian 15 14 8 9 5 6.
        let b = Derived::of(&Class::Barbarian.base_attributes());
        assert!(close(b.damage, 1.10) && close(b.spell_power, 0.92));
        assert!(close(b.attack_speed, 0.99) && close(b.cast_speed, 0.95));
        assert!(close(b.movement, 0.98));
        assert!(close(b.max_stamina * MAX_STAMINA, 78.0) && close(b.stamina_regen, 0.98));
        assert!(close(b.health_regen, 1.12));
        // Ranger 9 10 14 15 7 8.
        let r = Derived::of(&Class::Ranger.base_attributes());
        assert!(close(r.damage, 0.98) && close(r.spell_power, 0.96));
        assert!(close(r.attack_speed, 1.05) && close(r.cast_speed, 0.97));
        assert!(close(r.movement, 1.04));
        assert!(close(r.max_stamina * MAX_STAMINA, 84.0) && close(r.stamina_regen, 1.04));
        assert!(close(r.health_regen, 1.0));
        // Mage 5 5 8 9 15 14.
        let m = Derived::of(&Class::Mage.base_attributes());
        assert!(close(m.damage, 0.90) && close(m.spell_power, 1.08));
        assert!(close(m.attack_speed, 0.99) && close(m.cast_speed, 1.05));
        assert!(close(m.movement, 0.98));
        assert!(close(m.max_stamina * MAX_STAMINA, 78.0) && close(m.stamina_regen, 0.98));
        assert!(close(m.health_regen, 0.85));
    }

    #[test]
    fn stamina_and_health_come_from_the_total_attributes() {
        use crate::combat::STAMINA_REGEN;
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let neutral = wielding(Attributes([NEUTRAL; 6]), None, (0, 0));
        assert!(close(max_stamina(&neutral), MAX_STAMINA));
        assert!(close(stamina_regen(&neutral), 1.0));
        assert!(close(health_regen(&neutral), HEALTH_REGEN));
        // Agility is stamina and how fast it comes back, and nothing to
        // health; Vitality the other way round.
        let quick = wielding(only(Attribute::Agility, 30), None, (0, 0));
        assert!(close(max_stamina(&quick), MAX_STAMINA + 20.0));
        assert!(close(
            stamina_regen(&quick) * STAMINA_REGEN,
            STAMINA_REGEN * 1.2
        ));
        assert!(close(health_regen(&quick), HEALTH_REGEN));
        let hale = wielding(only(Attribute::Vitality, 30), None, (0, 0));
        assert!(close(max_stamina(&hale), MAX_STAMINA));
        assert!(close(stamina_regen(&hale), 1.0));
        assert!(close(health_regen(&hale), HEALTH_REGEN * 1.6));
        // Health never stops coming back, and never floods in.
        for vitality in [i32::MIN, -50, 0, 400, i32::MAX] {
            let rate = health_regen(&wielding(only(Attribute::Vitality, vitality), None, (0, 0)));
            assert!(rate > 0.0 && rate <= HEALTH_REGEN * HEALTH_REGEN_RANGE.1);
        }
    }

    #[test]
    fn the_weapon_in_hand_is_scaled_by_the_total_attributes() {
        let neutral = Attributes([NEUTRAL; 6]);
        let axe = wielding(neutral, Some(WeaponKind::Axe), (6, 10));
        assert_eq!(base_weapon(&axe), Weapon::of(WeaponKind::Axe, 8.0));
        assert_eq!(weapon(&axe), base_weapon(&axe));
        // Bare hands: a fist with the inventory's bare-handed damage.
        let bare = wielding(neutral, None, (0, 0));
        assert_eq!(
            base_weapon(&bare),
            Weapon {
                damage: 1.5,
                ..FISTS
            }
        );

        let strong = wielding(
            only(Attribute::Strength, 20),
            Some(WeaponKind::Axe),
            (6, 10),
        );
        assert!((weapon(&strong).damage - 8.0 * 1.2).abs() < 1e-5);
        // A gear bonus counts the same as a base point.
        let mut ringed = wielding(neutral, Some(WeaponKind::Axe), (6, 10));
        let mut bonus = Attributes::ZERO;
        bonus.set(Attribute::Strength, 10);
        let ring = Item {
            id: ItemId(2),
            name: "Test ring".to_string(),
            rarity: Rarity::Rare,
            kind: ItemKind::Ring,
            bonuses: bonus,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        let at = ringed.inventory.add(ring).unwrap();
        ringed.inventory.equip(at).unwrap();
        assert_eq!(weapon(&ringed), weapon(&strong));
    }

    #[test]
    fn the_damage_range_is_what_the_player_deals() {
        let neutral = Attributes([NEUTRAL; 6]);
        assert_eq!(
            damage_range(&wielding(neutral, Some(WeaponKind::Sword), (6, 10))),
            (6, 10)
        );
        assert_eq!(damage_range(&wielding(neutral, None, (0, 0))), (1, 2));
        // Strength for steel, Wisdom for magic, and not the other way round.
        let strong = only(Attribute::Strength, 35);
        let wise = only(Attribute::Wisdom, 35);
        assert_eq!(
            damage_range(&wielding(strong, Some(WeaponKind::Sword), (6, 10))),
            (9, 15)
        );
        assert_eq!(
            damage_range(&wielding(wise, Some(WeaponKind::Sword), (6, 10))),
            (6, 10)
        );
        assert_eq!(
            damage_range(&wielding(wise, Some(WeaponKind::Staff), (6, 10))),
            (9, 15)
        );
        assert_eq!(
            damage_range(&wielding(strong, Some(WeaponKind::Staff), (6, 10))),
            (6, 10)
        );
        assert_eq!(
            damage_range(&wielding(strong, Some(WeaponKind::Bow), (4, 8))),
            (6, 12)
        );
        // Never below 1, however weak.
        let feeble = Attributes([-100; 6]);
        assert_eq!(damage_range(&wielding(feeble, None, (0, 0))), (1, 1));
        let (low, high) = damage_range(&wielding(feeble, Some(WeaponKind::Mace), (3, 9)));
        assert!(low >= 1 && high >= low);
        // The middle of the range shown is the damage the fight uses.
        let c = wielding(strong, Some(WeaponKind::Sword), (6, 10));
        let (low, high) = damage_range(&c);
        assert!(((low + high) as f32 / 2.0 - weapon(&c).damage).abs() < 0.5 + 1e-4);
    }
}
