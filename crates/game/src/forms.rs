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
    // Axes.
    Axe,
    Hatchet,
    Cleaver,
    // Maces.
    Mace,
    Morningstar,
    Flail,
    // Greataxes.
    Greataxe,
    Executioner,
    Bardiche,
    // Bows.
    Bow,
    Longbow,
    Recurve,
    // Staves.
    Staff,
    Stave,
    Crook,
    // Wands.
    Wand,
    Rod,
    Sceptre,
    // Quarterstaves.
    Quarterstaff,
    Bo,
    Longstaff,
    // Spears.
    Spear,
    Pike,
    Partisan,
    // Warhammers.
    Warhammer,
    Maul,
    Sledge,
    // Crossbows.
    Crossbow,
    Arbalest,
    Latchbow,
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
        Form::Axe,
        Form::Hatchet,
        Form::Cleaver,
        Form::Mace,
        Form::Morningstar,
        Form::Flail,
        Form::Greataxe,
        Form::Executioner,
        Form::Bardiche,
        Form::Bow,
        Form::Longbow,
        Form::Recurve,
        Form::Staff,
        Form::Stave,
        Form::Crook,
        Form::Wand,
        Form::Rod,
        Form::Sceptre,
        Form::Quarterstaff,
        Form::Bo,
        Form::Longstaff,
        Form::Spear,
        Form::Pike,
        Form::Partisan,
        Form::Warhammer,
        Form::Maul,
        Form::Sledge,
        Form::Crossbow,
        Form::Arbalest,
        Form::Latchbow,
    ];

    /// Its row.
    pub const fn def(self) -> &'static FormDef {
        use WeaponKind as K;
        match self {
            Self::Sword => &const { row("Sword", K::Sword, 1.0, None, 10.0) },
            Self::Blade => &const { row("Blade", K::Sword, 1.0, None, 10.0) },
            Self::Falchion => &const { row("Falchion", K::Sword, 1.0, None, 10.0) },
            Self::Axe => &const { row("Axe", K::Axe, 1.0, None, 10.0) },
            Self::Hatchet => &const { row("Hatchet", K::Axe, 1.0, None, 10.0) },
            Self::Cleaver => &const { row("Cleaver", K::Axe, 1.0, None, 10.0) },
            Self::Mace => &const { row("Mace", K::Mace, 1.0, None, 10.0) },
            Self::Morningstar => &const { row("Morningstar", K::Mace, 1.0, None, 10.0) },
            Self::Flail => &const { row("Flail", K::Mace, 1.0, None, 10.0) },
            Self::Greataxe => &const { row("Greataxe", K::Greataxe, 1.0, None, 10.0) },
            Self::Executioner => &const { row("Executioner", K::Greataxe, 1.0, None, 10.0) },
            Self::Bardiche => &const { row("Bardiche", K::Greataxe, 1.0, None, 10.0) },
            Self::Bow => &const { row("Bow", K::Bow, 1.0, None, 10.0) },
            Self::Longbow => &const { row("Longbow", K::Bow, 1.0, None, 10.0) },
            Self::Recurve => &const { row("Recurve", K::Bow, 1.0, None, 10.0) },
            Self::Staff => &const { row("Staff", K::Staff, 1.0, None, 10.0) },
            Self::Stave => &const { row("Stave", K::Staff, 1.0, None, 10.0) },
            Self::Crook => &const { row("Crook", K::Staff, 1.0, None, 10.0) },
            Self::Wand => &const { row("Wand", K::Wand, 1.0, None, 10.0) },
            Self::Rod => &const { row("Rod", K::Wand, 1.0, None, 10.0) },
            Self::Sceptre => &const { row("Sceptre", K::Wand, 1.0, None, 10.0) },
            Self::Quarterstaff => &const { row("Quarterstaff", K::Quarterstaff, 1.0, None, 10.0) },
            Self::Bo => &const { row("Bo", K::Quarterstaff, 1.0, None, 10.0) },
            Self::Longstaff => &const { row("Longstaff", K::Quarterstaff, 1.0, None, 10.0) },
            Self::Spear => &const { row("Spear", K::Spear, 1.0, None, 10.0) },
            Self::Pike => &const { row("Pike", K::Spear, 1.0, None, 10.0) },
            Self::Partisan => &const { row("Partisan", K::Spear, 1.0, None, 10.0) },
            Self::Warhammer => &const { row("Warhammer", K::Warhammer, 1.0, None, 10.0) },
            Self::Maul => &const { row("Maul", K::Warhammer, 1.0, None, 10.0) },
            Self::Sledge => &const { row("Sledge", K::Warhammer, 1.0, None, 10.0) },
            Self::Crossbow => &const { row("Crossbow", K::Crossbow, 1.0, None, 10.0) },
            Self::Arbalest => &const { row("Arbalest", K::Crossbow, 1.0, None, 10.0) },
            Self::Latchbow => &const { row("Latchbow", K::Crossbow, 1.0, None, 10.0) },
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
            assert!(Form::of(kind).count() >= 3, "{kind:?}");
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
}
