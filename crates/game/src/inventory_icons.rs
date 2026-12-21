//! Icons for the screens: every kind of item, the glyph an empty slot
//! shows, the character sheet's own marks (experience, health, mana, coin)
//! and the class emblems (spec 4.8: no painted art).
//!
//! An item's icon is a picture 24 pixels square, written out a letter a
//! pixel ([`crate::pixel_art`]) and kept in [`art`]: outlined, lit from the
//! upper left, its gem or glow in the item's rarity colour. It fills a
//! square [`GRID`] units a side, and the caller picks the size of a unit
//! in screen pixels: 2 draws the picture as it is, 4 at twice the size,
//! and so on by even numbers. Coin and the sight elixir have a second,
//! small picture 12 pixels square, drawn when a unit is an odd number of
//! pixels, so that at 1 they sit in a line of text.
//!
//! Class emblems are built from flat rectangles on a 16 x 16 grid
//! ([`EMBLEM_GRID`]).

pub(crate) mod art;

use engine::{Color, Ui};

pub use crate::pixel_art::Style;
use crate::{
    items::{BackKind, Class, Consumable, Item, ItemKind, OffHandKind, Slot, Valuable, WeaponKind},
    pixel_art::{self, Inks},
};

/// Grid units across (and down) an item icon.
pub const GRID: f32 = 12.0;
/// Grid units across (and down) a class emblem.
pub const EMBLEM_GRID: f32 = 16.0;

/// Pixels across (and down) an item's picture: two to a grid unit.
const ART: usize = 24;
/// Pixels across (and down) a small picture: one to a grid unit.
const SMALL: usize = 12;

/// An item's picture: its rows from the top, a letter a pixel.
pub(crate) type Art = [&'static str; ART];
/// A small picture, for a line of text.
type Small = [&'static str; SMALL];

/// What is in a potion's flask, by what it restores.
const HEALTH: Color = Color::rgb8(154, 32, 26);
const MANA: Color = Color::rgb8(68, 108, 172);
/// The emblems' one fixed colour: the glint in the Mage's eye.
const BONE: Color = Color::rgb8(198, 186, 152);

/// Something the screen can draw as an icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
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
    match item.kind {
        ItemKind::Weapon { kind, .. } => Icon::Weapon(kind),
        ItemKind::OffHand { kind, .. } => Icon::OffHand(kind),
        ItemKind::Back { kind, .. } => Icon::Back(kind),
        ItemKind::Armour { slot, .. } => Icon::Armour(slot),
        ItemKind::Amulet => Icon::Amulet,
        ItemKind::Ring => Icon::Ring,
        ItemKind::Trinket => Icon::Trinket,
        ItemKind::Trophy => Icon::Trophy,
        ItemKind::Lantern => Icon::Lantern,
        ItemKind::Consumable(c) => Icon::Potion(c),
        ItemKind::Valuable(v) => Icon::Valuable(v),
    }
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
    /// Its picture.
    fn art(self) -> &'static Art {
        match self {
            Icon::Weapon(kind) => kind.def().icon,
            Icon::OffHand(kind) => match kind {
                OffHandKind::Shield => &art::SHIELD,
                OffHandKind::Focus => &art::FOCUS,
                OffHandKind::Torch => &art::TORCH,
            },
            Icon::Back(kind) => match kind {
                BackKind::Cloak => &art::CLOAK,
                BackKind::Quiver => &art::QUIVER,
            },
            Icon::Armour(slot) => match slot {
                Slot::Head => &art::HELM,
                Slot::Shoulders => &art::PAULDRONS,
                Slot::Chest => &art::CUIRASS,
                Slot::Hands => &art::GAUNTLET,
                Slot::Waist => &art::BELT,
                Slot::Legs => &art::GREAVES,
                Slot::Feet => &art::BOOTS,
                // Not an armour slot: what does go there.
                Slot::MainHand => &art::SWORD,
                Slot::OffHand => &art::SHIELD,
                Slot::Neck => &art::AMULET,
                Slot::RingLeft | Slot::RingRight => &art::RING,
                Slot::Trinket => &art::TRINKET,
                Slot::Back => Icon::Back(BackKind::Cloak).art(),
                Slot::Lantern => Icon::Lantern.art(),
            },
            Icon::Amulet => &art::AMULET,
            Icon::Ring => &art::RING,
            Icon::Trinket => &art::TRINKET,
            Icon::Trophy => &art::TROPHY,
            Icon::Lantern => &art::LANTERN,
            Icon::Potion(Consumable::SightElixir) => &art::VIAL,
            Icon::Potion(Consumable::Waystone) => &art::WAYSTONE,
            Icon::Potion(Consumable::HealthPotion(_) | Consumable::ManaPotion(_)) => &art::FLASK,
            Icon::Valuable(kind) => kind.def().icon,
            Icon::Star => &art::STAR,
            Icon::Heart => &art::HEART,
            Icon::Drop => &art::DROP,
            Icon::Coins => &art::COINS,
        }
    }

    /// Its small picture, if it has one.
    fn small(self) -> Option<&'static Small> {
        match self {
            Icon::Coins => Some(&art::COINS_SMALL),
            Icon::Potion(Consumable::SightElixir) => Some(&art::VIAL_SMALL),
            _ => None,
        }
    }

    /// What fills its flask, for the potions that are one flask in two
    /// colours. The sight elixir's colours are its own, and a waystone is
    /// no flask: its rune glows a colour of its own.
    fn liquid(self) -> Color {
        match self {
            Icon::Potion(Consumable::HealthPotion(_)) => HEALTH,
            Icon::Potion(Consumable::ManaPotion(_)) => MANA,
            _ => Color::TRANSPARENT,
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
        liquid: icon.liquid(),
    };
    // Two of the picture's pixels to a grid unit.
    let px = u / (ART as f32 / GRID);
    match icon.small() {
        Some(small) if px.fract() != 0.0 => pixel_art::draw(ui, small, x, y, u, style, &inks),
        _ => pixel_art::draw(ui, icon.art(), x, y, px, style, &inks),
    }
}

/// Which of an emblem's inks a [`Stroke`] is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// The emblem's own colour.
    Ink,
    /// Its details.
    Accent,
    /// The dark of an eye socket or a pupil.
    Hole,
    /// A glint, always bone.
    Bone,
}

/// One rectangle of an emblem, in grid units from its top-left: x, y,
/// width, height and ink. An emblem is drawn stroke by stroke, in order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke(pub f32, pub f32, pub f32, pub f32, pub Ink);

/// Draws the emblem of `class` (its row's strokes) with its top-left at
/// (`x`, `y`), `u` pixels per emblem grid unit, in `ink` with `accent`
/// details.
pub fn draw_emblem(ui: &mut Ui, class: Class, x: f32, y: f32, u: f32, ink: Color, accent: Color) {
    let hole = Color::rgb8(30, 12, 10);
    for &Stroke(gx, gy, gw, gh, which) in class.def().emblem {
        let c = match which {
            Ink::Ink => ink,
            Ink::Accent => accent,
            Ink::Hole => hole,
            Ink::Bone => BONE,
        };
        ui.rect(x + gx * u, y + gy * u, gw * u, gh * u, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::{Block, HOLE, OUTLINE, blocks, is_letter};

    /// Every icon there is, each kind of everything.
    fn every_icon() -> Vec<Icon> {
        let mut icons = vec![
            Icon::Amulet,
            Icon::Ring,
            Icon::Trinket,
            Icon::Trophy,
            Icon::Lantern,
            Icon::Potion(Consumable::HealthPotion(0)),
            Icon::Potion(Consumable::ManaPotion(0)),
            Icon::Potion(Consumable::SightElixir),
            Icon::Potion(Consumable::Waystone),
            Icon::Star,
            Icon::Heart,
            Icon::Drop,
            Icon::Coins,
        ];
        icons.extend(WeaponKind::ALL.map(Icon::Weapon));
        icons.extend(OffHandKind::ALL.map(Icon::OffHand));
        icons.extend(BackKind::ALL.map(Icon::Back));
        icons.extend(Slot::ALL.map(Icon::Armour));
        icons.extend(Valuable::ALL.map(Icon::Valuable));
        icons
    }

    fn quads(icon: Icon, u: f32, style: Style) -> usize {
        let mut ui = Ui::new(128, 128);
        draw(&mut ui, icon, 0.0, 0.0, u, Color::WHITE, style);
        ui.quad_count()
    }

    #[test]
    fn every_picture_is_square_in_known_letters_with_room_for_its_outline() {
        for icon in every_icon() {
            let art = icon.art();
            for (y, row) in art.iter().enumerate() {
                assert_eq!(row.len(), ART, "{icon:?} row {y}");
                for (x, &letter) in row.as_bytes().iter().enumerate() {
                    assert!(letter == b'.' || is_letter(letter), "{icon:?} {row:?}");
                    // Only the outline reaches the picture's edge.
                    let edge = x == 0 || y == 0 || x == ART - 1 || y == ART - 1;
                    assert!(
                        !edge || letter == b'.' || letter == OUTLINE,
                        "{icon:?} ({x}, {y})"
                    );
                }
            }
            if let Some(small) = icon.small() {
                for row in small {
                    assert_eq!(row.len(), SMALL, "{icon:?}");
                    assert!(row.bytes().all(|l| l == b'.' || is_letter(l)), "{icon:?}");
                }
            }
        }
    }

    #[test]
    fn every_shape_is_outlined_all_round() {
        for icon in every_icon() {
            let art = icon.art();
            let at = |x: i32, y: i32| {
                let inside = (0..ART as i32).contains(&x) && (0..ART as i32).contains(&y);
                if inside {
                    art[y as usize].as_bytes()[x as usize]
                } else {
                    b'.'
                }
            };
            for y in 0..ART as i32 {
                for x in 0..ART as i32 {
                    let here = at(x, y);
                    if here == b'.' || here == OUTLINE {
                        continue;
                    }
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        assert_ne!(at(x + dx, y + dy), b'.', "{icon:?} bare at ({x}, {y})");
                    }
                }
            }
        }
    }

    #[test]
    fn kinds_of_item_have_pictures_of_their_own() {
        // The two flasks are one picture in two colours; a slot that takes
        // no armour shows what it does take. Every other picture is its own.
        let mut seen: Vec<(Icon, &Art)> = Vec::new();
        for icon in every_icon() {
            let same_by_design = matches!(icon, Icon::Potion(Consumable::ManaPotion(_)))
                || matches!(icon, Icon::Armour(s) if slot_icon(s) != icon);
            if same_by_design {
                continue;
            }
            for (other, art) in &seen {
                assert_ne!(*art, icon.art(), "{icon:?} and {other:?}");
            }
            seen.push((icon, icon.art()));
        }
        assert_eq!(seen.len(), 37);
        for slot in Slot::ALL {
            assert_eq!(Icon::Armour(slot).art(), slot_icon(slot).art(), "{slot:?}");
        }
        let health = Icon::Potion(Consumable::HealthPotion(0));
        let mana = Icon::Potion(Consumable::ManaPotion(0));
        assert_eq!(health.art(), mana.art());
        assert_ne!(health.liquid(), mana.liquid());
    }

    #[test]
    fn a_picture_is_drawn_whole_and_a_silhouette_without_its_lines() {
        for icon in every_icon() {
            let all = blocks(icon.art());
            let lines = all
                .iter()
                .filter(|b| b.letter == OUTLINE || b.letter == HOLE)
                .count();
            assert!(lines > 0, "{icon:?} has no outline");
            for u in [2.0, 4.0, 6.0] {
                assert_eq!(quads(icon, u, Style::Full), all.len(), "{icon:?}");
                let mono = quads(icon, u, Style::Mono(Color::WHITE));
                assert_eq!(mono, all.len() - lines, "{icon:?}");
            }
            // Enough of it to read, and never more rectangles than a
            // screen full of them can bear.
            let inked: usize = all.iter().map(|b| b.w * b.h).sum();
            assert!(inked >= 90, "{icon:?} is too slight: {inked}");
            assert!(all.len() <= 260, "{icon:?}: {} rectangles", all.len());
        }
    }

    #[test]
    fn it_fills_its_square_at_every_size_asked_of_it() {
        let reach = |icon: Icon, u: f32| {
            let px = u / 2.0;
            let art: Vec<&str> = match icon.small() {
                Some(small) if px.fract() != 0.0 => small.to_vec(),
                _ => icon.art().to_vec(),
            };
            let per = if art.len() == SMALL { u } else { px };
            blocks(&art)
                .iter()
                .map(|b| ((b.x + b.w) as f32 * per).max((b.y + b.h) as f32 * per))
                .fold(0.0, f32::max)
        };
        for icon in every_icon() {
            for u in [1.0, 2.0, 3.0, 4.0, 6.0] {
                assert!(reach(icon, u) <= GRID * u, "{icon:?} at {u}");
            }
        }
    }

    #[test]
    fn a_waystone_is_a_stone_whose_rune_glows_the_portal_s_green() {
        let stone = Icon::Potion(Consumable::Waystone);
        // No flask, so nothing fills it, and its rune is not its rarity.
        assert_eq!(stone.liquid(), Color::TRANSPARENT);
        let letters = || stone.art().iter().flat_map(|row| row.bytes());
        assert!(letters().all(|l| !matches!(l, b'A' | b'a' | b'Q' | b'q' | b'U')));
        // The rune is cut tall in its face, a stroke a pixel wide.
        let rune: Vec<Block> = blocks(stone.art())
            .into_iter()
            .filter(|b| b.letter == b'N')
            .collect();
        let lit: usize = rune.iter().map(|b| b.w * b.h).sum();
        assert!((12..=30).contains(&lit), "{lit} lit pixels");
        let top = rune.iter().map(|b| b.y).min().unwrap();
        let bottom = rune.iter().map(|b| b.y + b.h).max().unwrap();
        assert!(bottom - top >= 7, "the rune is {} tall", bottom - top);
        // Its colour leans as the portal's light does: most green, then
        // blue, least red.
        let [r, g, b] = crate::pixel_art::ink(b'N').unwrap();
        let light = crate::town_art::PORTAL_LIGHT;
        assert!(light.y > light.z && light.z > light.x);
        assert!(g > b && b > r, "{:?}", [r, g, b]);
    }

    #[test]
    fn a_torch_and_a_lantern_burn_in_their_own_colours_above_the_wood_and_inside_the_frame() {
        let torch = Icon::OffHand(OffHandKind::Torch);
        let fire = |l: u8| matches!(l, b'E' | b'e' | b'Y' | b'H');
        for icon in [torch, Icon::Lantern] {
            // Plain tools: fire is fire, whatever the rarity, and no flask.
            assert_eq!(icon.liquid(), Color::TRANSPARENT);
            let letters = || icon.art().iter().flat_map(|row| row.bytes());
            assert!(letters().all(|l| !matches!(l, b'A' | b'a' | b'Q' | b'q' | b'U')));
            let lit = letters().filter(|&l| fire(l)).count();
            assert!(lit >= 30, "{icon:?}: {lit} pixels of fire");
        }
        // The torch's flame stands up off its head, all of it over the
        // brand it burns on.
        let rows_of = |icon: Icon, f: &dyn Fn(u8) -> bool| -> Vec<usize> {
            let art = icon.art();
            (0..ART).filter(|&y| art[y].bytes().any(f)).collect()
        };
        // Told by its ember: the heart of a flame is also brass in the light,
        // as on the lantern's rims.
        let ember = |l: u8| matches!(l, b'E' | b'e');
        let flame = rows_of(torch, &ember);
        let wood = rows_of(torch, &|l| matches!(l, b'W' | b'w'));
        assert!(flame.last() < wood.first(), "{flame:?} over {wood:?}");
        // The lantern's burns behind its pane: brass on either side of every
        // row of it, and its roof and ring above.
        let art = Icon::Lantern.art();
        let glow = rows_of(Icon::Lantern, &ember);
        for &y in &glow {
            let row = art[y].as_bytes();
            let first = row.iter().position(|&l| ember(l)).unwrap();
            let last = row.iter().rposition(|&l| ember(l)).unwrap();
            assert!(row[..first].contains(&b'G'), "row {y}");
            assert!(row[last..].contains(&b'g'), "row {y}");
        }
        let brass = rows_of(Icon::Lantern, &|l| matches!(l, b'G' | b'g'));
        assert!(brass.first() < glow.first());
    }

    #[test]
    fn coin_and_the_elixir_have_a_small_picture_for_a_line_of_text() {
        let coins = Icon::Coins;
        let elixir = Icon::Potion(Consumable::SightElixir);
        for icon in [coins, elixir] {
            let small = icon.small().expect("a small picture");
            let n = blocks(small).len();
            assert_eq!(
                quads(icon, 1.0, Style::Full),
                n,
                "{icon:?} in a line of text"
            );
            assert_eq!(quads(icon, 3.0, Style::Full), n, "{icon:?} at an odd size");
            // At an even size, the full picture.
            assert_eq!(quads(icon, 2.0, Style::Full), blocks(icon.art()).len());
            assert_ne!(n, blocks(icon.art()).len());
        }
        assert!(Icon::Heart.small().is_none());
    }
}
