//! The forms weapons are made in: every named blade, axe, bow and staff,
//! each one row in one table ([`Form::def`]).
//!
//! A [`WeaponKind`] says how a weapon fights: its swing, its reach, its
//! sounds. A form is which weapon of that kind it is: a "Falchion" and a
//! "Sword" are both swung as swords, but they are called, shaped and
//! pictured as themselves. Each form is modelled on its own
//! ([`crate::models::Model::Arm`]), and that one model is what is held,
//! what lies on the floor and what the inventory pictures, so a name and
//! its picture cannot disagree.
//!
//! As with [`crate::gear::Base`], an item does not say which form it is but
//! for its name, and [`Form::of_item`] reads it back from there; a save has
//! nothing new to write.
//!
//! To add a form: its variant in [`Form`] and in [`Form::ALL`], its row,
//! and its model in [`crate::models`]' arsenal.

use crate::{
    gear::named,
    items::{Attribute, Item, ItemKind},
    weapons::WeaponKind,
};

/// A named weapon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Form {
    // Swords.
    Sword,
    Blade,
    Falchion,
    Longsword,
    Scimitar,
    Rapier,
    Broadsword,
    Gladius,
    Flamberge,
    // Axes.
    Axe,
    Hatchet,
    Cleaver,
    Tomahawk,
    Broadaxe,
    Francisca,
    Sickle,
    // Maces.
    Mace,
    Morningstar,
    Flail,
    Club,
    Cudgel,
    Hammer,
    // Greataxes.
    Greataxe,
    Executioner,
    Bardiche,
    Halberd,
    Poleaxe,
    Glaive,
    // Bows.
    Bow,
    Longbow,
    Recurve,
    Shortbow,
    Warbow,
    Hornbow,
    // Staves.
    Staff,
    Stave,
    Crook,
    Crosier,
    Gnarlroot,
    Deathshead,
    // Wands.
    Wand,
    Rod,
    Sceptre,
    Talon,
    Antler,
    Spindle,
    // Quarterstaves.
    Quarterstaff,
    Bo,
    Longstaff,
    Khakkhara,
    Jo,
    Bourdon,
    // Spears.
    Spear,
    Pike,
    Partisan,
    Trident,
    Harpoon,
    Javelin,
    // Warhammers.
    Warhammer,
    Maul,
    Sledge,
    Mallet,
    Lucerne,
    Crowbill,
    // Crossbows.
    Crossbow,
    Arbalest,
    Latchbow,
    Repeater,
    Handbow,
    Stonebow,
    // Daggers.
    Dagger,
    Dirk,
    Stiletto,
    Kris,
    Kukri,
    Baselard,
    Poniard,
}

/// Everything that is one form's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormDef {
    /// What a weapon of it is called, after its rarity's or its enchant's
    /// word: "Falchion".
    pub name: &'static str,
    /// How it fights.
    pub kind: WeaponKind,
    /// How hard it hits, against the usual for its kind: 1 for most.
    pub damage: f32,
    /// The attribute it favours: one of it always carries one bonus on
    /// this, beside what its rarity rolls. What the lighter forms have in
    /// place of a little damage.
    pub own: Option<Attribute>,
    /// How often it is made, against the other forms of its kind.
    pub weight: f32,
}

const fn row(
    name: &'static str,
    kind: WeaponKind,
    damage: f32,
    own: Option<Attribute>,
    weight: f32,
) -> FormDef {
    FormDef {
        name,
        kind,
        damage,
        own,
        weight,
    }
}

impl Form {
    /// Every form, in declaration order. The first of each kind is the
    /// plain one: what enemies carry, and what stands for the kind.
    pub const ALL: &[Form] = &[
        Form::Sword,
        Form::Blade,
        Form::Falchion,
        Form::Longsword,
        Form::Scimitar,
        Form::Rapier,
        Form::Broadsword,
        Form::Gladius,
        Form::Flamberge,
        Form::Axe,
        Form::Hatchet,
        Form::Cleaver,
        Form::Tomahawk,
        Form::Broadaxe,
        Form::Francisca,
        Form::Sickle,
        Form::Mace,
        Form::Morningstar,
        Form::Flail,
        Form::Club,
        Form::Cudgel,
        Form::Hammer,
        Form::Greataxe,
        Form::Executioner,
        Form::Bardiche,
        Form::Halberd,
        Form::Poleaxe,
        Form::Glaive,
        Form::Bow,
        Form::Longbow,
        Form::Recurve,
        Form::Shortbow,
        Form::Warbow,
        Form::Hornbow,
        Form::Staff,
        Form::Stave,
        Form::Crook,
        Form::Crosier,
        Form::Gnarlroot,
        Form::Deathshead,
        Form::Wand,
        Form::Rod,
        Form::Sceptre,
        Form::Talon,
        Form::Antler,
        Form::Spindle,
        Form::Quarterstaff,
        Form::Bo,
        Form::Longstaff,
        Form::Khakkhara,
        Form::Jo,
        Form::Bourdon,
        Form::Spear,
        Form::Pike,
        Form::Partisan,
        Form::Trident,
        Form::Harpoon,
        Form::Javelin,
        Form::Warhammer,
        Form::Maul,
        Form::Sledge,
        Form::Mallet,
        Form::Lucerne,
        Form::Crowbill,
        Form::Crossbow,
        Form::Arbalest,
        Form::Latchbow,
        Form::Repeater,
        Form::Handbow,
        Form::Stonebow,
        Form::Dagger,
        Form::Dirk,
        Form::Stiletto,
        Form::Kris,
        Form::Kukri,
        Form::Baselard,
        Form::Poniard,
    ];

    /// Its row.
    pub const fn def(self) -> &'static FormDef {
        use Attribute::{Agility, Dexterity, Intelligence, Strength, Vitality, Wisdom};
        use WeaponKind as K;
        match self {
            Self::Sword => &const { row("Sword", K::Sword, 1.0, None, 10.0) },
            Self::Blade => &const { row("Blade", K::Sword, 0.95, Some(Agility), 10.0) },
            Self::Falchion => &const { row("Falchion", K::Sword, 1.04, None, 10.0) },
            Self::Longsword => &const { row("Longsword", K::Sword, 1.06, None, 8.0) },
            Self::Scimitar => &const { row("Scimitar", K::Sword, 0.95, Some(Agility), 8.0) },
            Self::Rapier => &const { row("Rapier", K::Sword, 0.9, Some(Dexterity), 6.0) },
            Self::Broadsword => &const { row("Broadsword", K::Sword, 0.98, Some(Vitality), 7.0) },
            Self::Gladius => &const { row("Gladius", K::Sword, 0.94, Some(Dexterity), 8.0) },
            Self::Flamberge => &const { row("Flamberge", K::Sword, 1.08, None, 4.0) },
            Self::Axe => &const { row("Axe", K::Axe, 1.0, None, 10.0) },
            Self::Hatchet => &const { row("Hatchet", K::Axe, 0.93, Some(Dexterity), 10.0) },
            Self::Cleaver => &const { row("Cleaver", K::Axe, 1.02, None, 10.0) },
            Self::Tomahawk => &const { row("Tomahawk", K::Axe, 0.93, Some(Agility), 7.0) },
            Self::Broadaxe => &const { row("Broadaxe", K::Axe, 1.07, None, 7.0) },
            Self::Francisca => &const { row("Francisca", K::Axe, 0.98, Some(Strength), 6.0) },
            Self::Sickle => &const { row("Sickle", K::Axe, 0.9, Some(Dexterity), 6.0) },
            Self::Mace => &const { row("Mace", K::Mace, 1.0, None, 10.0) },
            Self::Morningstar => &const { row("Morningstar", K::Mace, 1.05, None, 10.0) },
            Self::Flail => &const { row("Flail", K::Mace, 1.02, None, 10.0) },
            Self::Club => &const { row("Club", K::Mace, 0.96, Some(Vitality), 8.0) },
            Self::Cudgel => &const { row("Cudgel", K::Mace, 0.92, Some(Agility), 8.0) },
            Self::Hammer => &const { row("Hammer", K::Mace, 0.97, Some(Strength), 8.0) },
            Self::Greataxe => &const { row("Greataxe", K::Greataxe, 1.0, None, 10.0) },
            Self::Executioner => &const { row("Executioner", K::Greataxe, 1.08, None, 10.0) },
            Self::Bardiche => &const { row("Bardiche", K::Greataxe, 1.03, None, 10.0) },
            Self::Halberd => &const { row("Halberd", K::Greataxe, 0.96, Some(Vitality), 8.0) },
            Self::Poleaxe => &const { row("Poleaxe", K::Greataxe, 0.95, Some(Strength), 7.0) },
            Self::Glaive => &const { row("Glaive", K::Greataxe, 0.93, Some(Agility), 7.0) },
            Self::Bow => &const { row("Bow", K::Bow, 1.0, None, 10.0) },
            Self::Longbow => &const { row("Longbow", K::Bow, 1.05, None, 10.0) },
            Self::Recurve => &const { row("Recurve", K::Bow, 0.97, Some(Dexterity), 10.0) },
            Self::Shortbow => &const { row("Shortbow", K::Bow, 0.95, Some(Dexterity), 9.0) },
            Self::Warbow => &const { row("Warbow", K::Bow, 1.08, None, 6.0) },
            Self::Hornbow => &const { row("Hornbow", K::Bow, 0.95, Some(Agility), 6.0) },
            Self::Staff => &const { row("Staff", K::Staff, 1.0, None, 10.0) },
            Self::Stave => &const { row("Stave", K::Staff, 1.03, None, 10.0) },
            Self::Crook => &const { row("Crook", K::Staff, 0.96, Some(Vitality), 10.0) },
            Self::Crosier => &const { row("Crosier", K::Staff, 0.94, Some(Wisdom), 7.0) },
            Self::Gnarlroot => &const { row("Gnarlroot", K::Staff, 1.05, None, 7.0) },
            Self::Deathshead => {
                &const { row("Deathshead", K::Staff, 0.94, Some(Intelligence), 6.0) }
            }
            Self::Wand => &const { row("Wand", K::Wand, 1.0, None, 10.0) },
            Self::Rod => &const { row("Rod", K::Wand, 1.04, None, 10.0) },
            Self::Sceptre => &const { row("Sceptre", K::Wand, 0.95, Some(Wisdom), 10.0) },
            Self::Talon => &const { row("Talon", K::Wand, 1.05, None, 7.0) },
            Self::Antler => &const { row("Antler", K::Wand, 0.95, Some(Vitality), 7.0) },
            Self::Spindle => &const { row("Spindle", K::Wand, 0.95, Some(Intelligence), 7.0) },
            Self::Quarterstaff => &const { row("Quarterstaff", K::Quarterstaff, 1.0, None, 10.0) },
            Self::Bo => &const { row("Bo", K::Quarterstaff, 0.96, Some(Agility), 10.0) },
            Self::Longstaff => &const { row("Longstaff", K::Quarterstaff, 1.05, None, 10.0) },
            Self::Khakkhara => {
                &const { row("Khakkhara", K::Quarterstaff, 0.95, Some(Wisdom), 7.0) }
            }
            Self::Jo => &const { row("Jo", K::Quarterstaff, 0.92, Some(Dexterity), 8.0) },
            Self::Bourdon => &const { row("Bourdon", K::Quarterstaff, 0.96, Some(Vitality), 8.0) },
            Self::Spear => &const { row("Spear", K::Spear, 1.0, None, 10.0) },
            Self::Pike => &const { row("Pike", K::Spear, 1.05, None, 10.0) },
            Self::Partisan => &const { row("Partisan", K::Spear, 0.97, Some(Strength), 10.0) },
            Self::Trident => &const { row("Trident", K::Spear, 1.04, None, 7.0) },
            Self::Harpoon => &const { row("Harpoon", K::Spear, 0.97, Some(Vitality), 7.0) },
            Self::Javelin => &const { row("Javelin", K::Spear, 0.91, Some(Agility), 9.0) },
            Self::Warhammer => &const { row("Warhammer", K::Warhammer, 1.0, None, 10.0) },
            Self::Maul => &const { row("Maul", K::Warhammer, 1.08, None, 10.0) },
            Self::Sledge => &const { row("Sledge", K::Warhammer, 1.02, None, 10.0) },
            Self::Mallet => &const { row("Mallet", K::Warhammer, 0.96, Some(Vitality), 8.0) },
            Self::Lucerne => &const { row("Lucerne", K::Warhammer, 0.95, Some(Dexterity), 7.0) },
            Self::Crowbill => &const { row("Crowbill", K::Warhammer, 0.97, Some(Strength), 7.0) },
            Self::Crossbow => &const { row("Crossbow", K::Crossbow, 1.0, None, 10.0) },
            Self::Arbalest => &const { row("Arbalest", K::Crossbow, 1.08, None, 10.0) },
            Self::Latchbow => &const { row("Latchbow", K::Crossbow, 0.95, Some(Agility), 10.0) },
            Self::Repeater => &const { row("Repeater", K::Crossbow, 0.94, Some(Dexterity), 6.0) },
            Self::Handbow => &const { row("Handbow", K::Crossbow, 0.91, Some(Dexterity), 8.0) },
            Self::Stonebow => &const { row("Stonebow", K::Crossbow, 0.96, Some(Strength), 6.0) },
            Self::Dagger => &const { row("Dagger", K::Dagger, 1.0, None, 10.0) },
            Self::Dirk => &const { row("Dirk", K::Dagger, 1.03, None, 9.0) },
            Self::Stiletto => &const { row("Stiletto", K::Dagger, 0.94, Some(Agility), 8.0) },
            Self::Kris => &const { row("Kris", K::Dagger, 0.93, Some(Wisdom), 6.0) },
            Self::Kukri => &const { row("Kukri", K::Dagger, 1.06, None, 7.0) },
            Self::Baselard => &const { row("Baselard", K::Dagger, 0.96, Some(Strength), 7.0) },
            Self::Poniard => &const { row("Poniard", K::Dagger, 0.95, Some(Dexterity), 7.0) },
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    pub fn kind(self) -> WeaponKind {
        self.def().kind
    }

    /// Every form of `kind`, in [`Form::ALL`]'s order.
    pub fn of(kind: WeaponKind) -> impl Iterator<Item = Form> {
        Self::ALL.iter().copied().filter(move |f| f.kind() == kind)
    }

    /// The plain form of `kind`: the first.
    pub fn plain(kind: WeaponKind) -> Form {
        Self::of(kind).next().expect("every kind has a form")
    }

    /// The form `item` was made in, read back from its name (see
    /// [`named`]); the plain one of its kind if its name says none. `None`
    /// for what is not a weapon.
    pub fn of_item(item: &Item) -> Option<Form> {
        let ItemKind::Weapon { kind, .. } = item.kind else {
            return None;
        };
        Some(named(&item.name, Self::of(kind), Form::name).unwrap_or_else(|| Self::plain(kind)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_forms_led_by_its_own_name() {
        for kind in WeaponKind::ALL {
            assert!(Form::of(kind).count() >= 6, "{kind:?}");
            assert_eq!(Form::plain(kind).name(), kind.name());
        }
        let total: usize = WeaponKind::ALL.map(|k| Form::of(k).count()).iter().sum();
        assert_eq!(total, Form::ALL.len());
    }

    #[test]
    fn rows_are_whole_and_apart() {
        for (i, f) in Form::ALL.iter().enumerate() {
            let d = f.def();
            assert!(!d.name.is_empty() && d.name.is_ascii(), "{f:?}");
            assert!(d.weight > 0.0, "{f:?}");
            assert!((0.85..=1.1).contains(&d.damage), "{f:?}");
            assert!(d.name.len() <= 13, "{f:?} leaves no room for an ending");
            for other in &Form::ALL[i + 1..] {
                assert_ne!(f, other, "twice");
                assert_ne!(d.name, other.name(), "{f:?} {other:?}");
            }
        }
    }

    #[test]
    fn a_favoured_attribute_is_paid_for_in_damage() {
        // One bonus is worth about a twentieth of a weapon: what has one
        // hits a little softer than its kind does, and what has none is
        // never the poorer for it.
        for &f in Form::ALL {
            let d = f.def();
            match d.own {
                Some(_) => assert!(d.damage < 1.0, "{f:?}"),
                None => assert!(d.damage >= 1.0, "{f:?}"),
            }
        }
        // So no kind drifts from what its plain form deals.
        for kind in WeaponKind::ALL {
            let (sum, weight) = Form::of(kind).fold((0.0, 0.0), |(s, w), f| {
                let d = f.def();
                (s + d.damage * d.weight, w + d.weight)
            });
            let mean: f32 = sum / weight;
            assert!((0.97..=1.01).contains(&mean), "{kind:?}: {mean}");
        }
    }
}
