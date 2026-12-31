//! Icons for the screens: every kind of item, the glyph an empty slot
//! shows, the character sheet's own marks (experience, health, mana, coin)
//! and the class emblems (spec 4.8: no painted art).
//!
//! An item's icon is a picture of its own model, taken at startup
//! ([`crate::icon_sheet`]). The few marks that are not a thing, and the class
//! emblems, are carved ([`crate::etching`]). An icon fills a square [`GRID`]
//! units a side, and the caller picks the size of a unit in screen pixels.
//! The sight elixir has a second, small picture 12 pixels square, written
//! out in [`art`] and drawn when a unit is an odd number of pixels, so that
//! at 1 it sits in a line of text.

mod art;

use engine::{Color, Ui};

pub use crate::pixel_art::Style;
use crate::{
    actors::ground_model,
    etching::{self, Mark},
    forms::Form,
    gear::Base,
    icon_sheet,
    items::{BackKind, Class, Consumable, Item, OffHandKind, Rarity, Slot, Valuable, WeaponKind},
    models::Model,
    pixel_art::{self, Inks},
    relief::Piece,
    sigils::signs,
    trophies::Trophy,
};

/// Grid units across (and down) an item icon.
pub const GRID: f32 = 12.0;
/// Grid units across (and down) a class emblem.
pub const EMBLEM_GRID: f32 = 16.0;

/// Pixels across (and down) a small picture: one to a grid unit.
const SMALL: usize = 12;

/// A small picture, for a line of text.
type Small = [&'static str; SMALL];

/// Something the screen can draw as an icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Icon {
    /// The thing itself, as it lies on the floor: what an item shows.
    Thing(Model),
    Weapon(WeaponKind),
    OffHand(OffHandKind),
    /// What is worn on the back.
    Back(BackKind),
    /// An armour piece for this armour slot.
    Armour(Slot),
    Amulet,
    Ring,
    Trinket,
    /// A boss's trophy: a horn taken from it, bound in brass, on a cord.
    Trophy,
    /// A lantern for the belt.
    Lantern,
    /// A consumable: a flask, the sight elixir's vial or a waystone.
    Potion(Consumable),
    /// A valuable: jewellery that is only for selling.
    Valuable(Valuable),
    /// Info tiles.
    Star,
    Heart,
    Drop,
    Coins,
}

/// The icon for an item.
pub fn item_icon(item: &Item) -> Icon {
    Icon::Thing(ground_model(item))
}

/// The glyph an empty equipment slot shows: what goes there.
pub fn slot_icon(slot: Slot) -> Icon {
    match slot {
        Slot::MainHand => Icon::Weapon(WeaponKind::Sword),
        Slot::OffHand => Icon::OffHand(OffHandKind::Shield),
        Slot::Neck => Icon::Amulet,
        Slot::RingLeft | Slot::RingRight => Icon::Ring,
        Slot::Trinket => Icon::Trinket,
        Slot::Back => Icon::Back(BackKind::Cloak),
        Slot::Lantern => Icon::Lantern,
        armour => Icon::Armour(armour),
    }
}

impl Icon {
    /// The model whose picture ([`crate::icon_sheet`]) it is; `None` for
    /// the marks that are not a thing ([`Icon::pieces`]).
    fn model(self) -> Option<Model> {
        Some(match self {
            Icon::Thing(model) => model,
            Icon::Weapon(kind) => Model::Arm(Form::plain(kind), Rarity::Common),
            Icon::OffHand(kind) => match kind {
                OffHandKind::Shield => Model::Gear(Base::Shield, Rarity::Common),
                OffHandKind::Focus => Model::Gear(Base::Skull, Rarity::Common),
                OffHandKind::Torch => Model::HandTorch,
            },
            Icon::Back(BackKind::Cloak) => Model::Gear(Base::Cloak, Rarity::Common),
            Icon::Back(BackKind::Quiver) => Model::Gear(Base::Quiver, Rarity::Common),
            Icon::Armour(slot) => match slot {
                Slot::Head => Model::Gear(Base::Helm, Rarity::Common),
                Slot::Shoulders => Model::Gear(Base::Pauldrons, Rarity::Common),
                Slot::Chest => Model::Gear(Base::Cuirass, Rarity::Common),
                Slot::Hands => Model::Gear(Base::Gauntlets, Rarity::Common),
                Slot::Waist => Model::Gear(Base::Belt, Rarity::Common),
                Slot::Legs => Model::Gear(Base::Greaves, Rarity::Common),
                Slot::Feet => Model::Gear(Base::Boots, Rarity::Common),
                other => return slot_icon(other).model(),
            },
            Icon::Amulet => Model::Gear(Base::Amulet, Rarity::Common),
            Icon::Ring => Model::Gear(Base::Ring, Rarity::Common),
            Icon::Trinket => Model::Gear(Base::Idol, Rarity::Common),
            Icon::Trophy => Model::Trophy(Trophy::Horn),
            Icon::Lantern => Model::Lantern,
            Icon::Potion(what) => match what {
                Consumable::HealthPotion(_) => Model::HealthPotion,
                Consumable::ManaPotion(_) => Model::ManaPotion,
                Consumable::SightElixir => Model::SightElixir,
                Consumable::Waystone => Model::Waystone,
                Consumable::SmokeBomb => Model::SmokeBomb,
                Consumable::VenomVial => Model::VenomVial,
                Consumable::FightersTonic => Model::FightersTonic,
                Consumable::FrostFlask => Model::FrostFlask,
                Consumable::BarbedOil => Model::BarbedOil,
                Consumable::BlackCandle => Model::BlackCandle,
                Consumable::FloorChart => Model::FloorChart,
            },
            Icon::Valuable(kind) => Model::Prize(kind),
            Icon::Star | Icon::Heart | Icon::Drop | Icon::Coins => return None,
        })
    }

    /// Its picture as pieces to be carved ([`crate::relief`]), for the marks
    /// that are not a thing.
    pub(crate) fn pieces(self) -> Option<Vec<Piece>> {
        match self {
            Icon::Star => Some(signs::star()),
            Icon::Heart => Some(signs::heart()),
            Icon::Drop => Some(signs::drop()),
            Icon::Coins => Some(signs::coins()),
            _ => None,
        }
    }

    /// Its small picture, if it has one.
    fn small(self) -> Option<&'static Small> {
        match self {
            Icon::Potion(Consumable::SightElixir) => Some(&art::VIAL_SMALL),
            _ => None,
        }
    }
}

/// Draws `icon` with its top-left at (`x`, `y`), `u` screen pixels per
/// grid unit: an even whole number, or for coin and the sight elixir any
/// whole number. `accent` colours gems, glows and runes (the screen passes
/// the rarity colour).
pub fn draw(ui: &mut Ui, icon: Icon, x: f32, y: f32, u: f32, accent: Color, style: Style) {
    let inks = Inks {
        accent,
        liquid: Color::TRANSPARENT,
    };
    if let Some(small) = icon.small().filter(|_| u % 2.0 != 0.0) {
        pixel_art::draw(ui, small, x, y, u, style, &inks);
    } else if let Some(model) = icon.model() {
        icon_sheet::draw(ui, model, x, y, u * GRID, accent, style);
    } else {
        etching::draw(ui, Mark::Sign(icon), x, y, u * GRID, Color::WHITE, style);
    }
}

/// Draws the emblem of `class` with its top-left at (`x`, `y`), `u` pixels
/// per emblem grid unit, multiplied by `tint`: white for one that is lit.
pub fn draw_emblem(ui: &mut Ui, class: Class, x: f32, y: f32, u: f32, tint: Color) {
    let size = u * EMBLEM_GRID;
    etching::draw(ui, Mark::Emblem(class), x, y, size, tint, Style::Full);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::{blocks, is_letter};

    const MARKS: [Icon; 4] = [Icon::Star, Icon::Heart, Icon::Drop, Icon::Coins];

    fn quads(icon: Icon, u: f32, style: Style) -> usize {
        let mut ui = Ui::new(128, 128);
        draw(&mut ui, icon, 0.0, 0.0, u, Color::WHITE, style);
        ui.quad_count()
    }

    #[test]
    fn a_mark_is_one_picture_in_its_colours_or_in_one() {
        for icon in MARKS {
            assert_eq!(quads(icon, 2.0, Style::Full), 1, "{icon:?}");
            assert_eq!(quads(icon, 2.0, Style::Mono(Color::WHITE)), 1, "{icon:?}");
        }
    }

    #[test]
    fn a_thing_is_one_picture_and_its_glow_another() {
        for (icon, glows) in [
            (Icon::Weapon(WeaponKind::Sword), 0),
            (Icon::Potion(Consumable::Waystone), 1),
            (Icon::Ring, 1),
        ] {
            assert_eq!(quads(icon, 4.0, Style::Full), 1 + glows, "{icon:?}");
            assert_eq!(quads(icon, 4.0, Style::Mono(Color::WHITE)), 1);
        }
        for slot in Slot::ALL {
            assert!(slot_icon(slot).model().is_some(), "{slot:?}");
            assert_eq!(Icon::Armour(slot).model(), slot_icon(slot).model());
        }
    }

    #[test]
    fn the_elixir_has_a_small_picture_for_a_line_of_text() {
        let elixir = Icon::Potion(Consumable::SightElixir);
        let art = elixir.small().unwrap();
        for row in art {
            assert_eq!(row.len(), SMALL, "{row}");
            assert!(row.bytes().all(|l| l == b'.' || is_letter(l)), "{row}");
        }
        let n = blocks(art).len();
        assert_eq!(quads(elixir, 1.0, Style::Full), n);
        assert_eq!(quads(elixir, 3.0, Style::Full), n);
        assert_ne!(quads(elixir, 2.0, Style::Full), n);
        assert!(Icon::Coins.small().is_none());
    }
}
