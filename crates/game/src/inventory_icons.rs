//! Procedural icons for the inventory screen: every item kind, the empty-slot
//! glyphs, the info-tile symbols and the class emblems, each built from a
//! handful of flat rectangles on a small grid (spec 4.8: no painted art).
//!
//! Icons are drawn on a 12 x 12 grid ([`GRID`]); the caller picks the size of
//! one grid unit in pixels, ideally a whole number so edges stay crisp.
//! Class emblems use a 16 x 16 grid ([`EMBLEM_GRID`]).

#![allow(dead_code)]

use engine::{Color, Ui};

use crate::items::{Class, Consumable, Item, ItemKind, OffHandKind, Slot, WeaponKind};

/// Grid units across (and down) an item icon.
pub const GRID: f32 = 12.0;
/// Grid units across (and down) a class emblem.
pub const EMBLEM_GRID: f32 = 16.0;

// The palette (docs/ART.md 2.3, 2.5): dull steel, dark iron, worn wood and
// leather, tarnished brass, old bone, blood red and a cold frost blue. The
// brightest touch is a soft sheen, never pure white.
const STEEL: Color = Color::rgb8(156, 156, 148);
const STEEL_DK: Color = Color::rgb8(100, 100, 96);
const IRON: Color = Color::rgb8(62, 60, 58);
const WOOD: Color = Color::rgb8(116, 84, 54);
const WOOD_DK: Color = Color::rgb8(78, 57, 38);
const LEATHER: Color = Color::rgb8(108, 78, 54);
const LEATHER_DK: Color = Color::rgb8(72, 52, 38);
const GOLD: Color = Color::rgb8(172, 140, 80);
const BONE: Color = Color::rgb8(198, 186, 152);
const DARK: Color = Color::rgb8(20, 17, 14);
const BLOOD: Color = Color::rgb8(132, 32, 24);
const STONE: Color = Color::rgb8(110, 106, 96);
const GLASS: Color = Color::rgb8(130, 138, 140);
const WHITE: Color = Color::rgb8(212, 210, 196);
const HEALTH: Color = Color::rgb8(154, 32, 26);
const MANA: Color = Color::rgb8(68, 108, 172);
const FROST_HI: Color = Color::rgb8(152, 178, 206);

/// Something the screen can draw as an icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Weapon(WeaponKind),
    OffHand(OffHandKind),
    /// An armour piece for this armour slot.
    Armour(Slot),
    Amulet,
    Ring,
    Trinket,
    /// A boss's trophy: a horn taken from it, bound in gold, on a cord.
    Trophy,
    Potion(Consumable),
    /// Info tiles.
    Star,
    Heart,
    Drop,
    Coins,
}

/// How to colour an icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    /// Its own colours.
    Full,
    /// One flat colour: a silhouette, for empty-slot glyphs and ghosts.
    Mono(Color),
}

/// The icon for an item.
pub fn item_icon(item: &Item) -> Icon {
    match item.kind {
        ItemKind::Weapon { kind, .. } => Icon::Weapon(kind),
        ItemKind::OffHand { kind, .. } => Icon::OffHand(kind),
        ItemKind::Armour { slot, .. } => Icon::Armour(slot),
        ItemKind::Amulet => Icon::Amulet,
        ItemKind::Ring => Icon::Ring,
        ItemKind::Trinket => Icon::Trinket,
        ItemKind::Trophy => Icon::Trophy,
        ItemKind::Consumable(c) => Icon::Potion(c),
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
        armour => Icon::Armour(armour),
    }
}

/// Draws rectangles in grid units relative to an origin.
struct Pen<'a> {
    ui: &'a mut Ui,
    x: f32,
    y: f32,
    u: f32,
    mono: Option<Color>,
}

impl Pen<'_> {
    fn r(&mut self, gx: f32, gy: f32, gw: f32, gh: f32, c: Color) {
        let c = self.mono.unwrap_or(c);
        self.ui.rect(
            self.x + gx * self.u,
            self.y + gy * self.u,
            gw * self.u,
            gh * self.u,
            c,
        );
    }

    /// A detail that only shows in full colour (it would vanish into a
    /// silhouette anyway, or punch a hole in it).
    fn detail(&mut self, gx: f32, gy: f32, gw: f32, gh: f32, c: Color) {
        if self.mono.is_none() {
            self.r(gx, gy, gw, gh, c);
        }
    }
}

/// Draws `icon` with its top-left at (`x`, `y`), `u` pixels per grid unit.
/// `accent` colours gems, glows and runes (the screen passes the rarity
/// colour).
pub fn draw(ui: &mut Ui, icon: Icon, x: f32, y: f32, u: f32, accent: Color, style: Style) {
    let mono = match style {
        Style::Full => None,
        Style::Mono(c) => Some(c),
    };
    let mut p = Pen { ui, x, y, u, mono };
    match icon {
        Icon::Weapon(k) => weapon(&mut p, k, accent),
        Icon::OffHand(k) => off_hand(&mut p, k, accent),
        Icon::Armour(s) => armour(&mut p, s, accent),
        Icon::Amulet => amulet(&mut p, accent),
        Icon::Ring => ring(&mut p, accent),
        Icon::Trinket => trinket(&mut p, accent),
        Icon::Trophy => trophy(&mut p, accent),
        Icon::Potion(c) => potion(&mut p, c),
        Icon::Star => star(&mut p),
        Icon::Heart => heart(&mut p),
        Icon::Drop => drop(&mut p),
        Icon::Coins => coins(&mut p),
    }
}

fn weapon(p: &mut Pen, kind: WeaponKind, accent: Color) {
    match kind {
        WeaponKind::Sword => {
            p.r(5.0, 0.0, 2.0, 8.0, STEEL);
            p.detail(6.0, 1.0, 1.0, 7.0, STEEL_DK);
            p.detail(5.0, 0.0, 0.5, 0.5, DARK);
            p.detail(6.5, 0.0, 0.5, 0.5, DARK);
            p.r(2.0, 8.0, 8.0, 1.0, GOLD);
            p.r(2.0, 7.0, 1.0, 1.0, GOLD);
            p.r(9.0, 7.0, 1.0, 1.0, GOLD);
            p.r(5.0, 9.0, 2.0, 2.0, LEATHER);
            p.r(4.5, 11.0, 3.0, 1.0, GOLD);
        }
        WeaponKind::Axe => {
            p.r(5.0, 1.0, 1.0, 11.0, WOOD);
            p.r(5.0, 9.0, 1.0, 2.0, LEATHER_DK);
            p.r(3.0, 2.0, 2.0, 2.0, STEEL_DK);
            p.r(6.0, 2.0, 2.0, 4.0, STEEL_DK);
            p.r(8.0, 1.0, 2.0, 6.0, STEEL);
            p.r(10.0, 1.5, 1.0, 5.0, STEEL);
            p.detail(10.5, 1.5, 0.5, 5.0, WHITE);
            p.r(4.5, 0.5, 2.0, 1.0, STEEL_DK);
        }
        WeaponKind::Mace => {
            p.r(5.5, 4.0, 1.0, 7.0, WOOD);
            p.r(5.5, 8.0, 1.0, 3.0, LEATHER);
            p.r(5.0, 11.0, 2.0, 1.0, STEEL_DK);
            p.r(4.0, 1.0, 4.0, 4.0, STEEL);
            p.detail(5.0, 2.0, 2.0, 2.0, STEEL_DK);
            p.r(2.5, 1.5, 1.5, 3.0, STEEL_DK);
            p.r(8.0, 1.5, 1.5, 3.0, STEEL_DK);
            p.r(4.5, 0.0, 3.0, 1.0, STEEL_DK);
            p.r(4.5, 5.0, 3.0, 0.5, STEEL_DK);
        }
        WeaponKind::Greataxe => {
            p.r(5.5, 0.0, 1.0, 12.0, WOOD);
            p.r(5.5, 8.0, 1.0, 3.0, LEATHER_DK);
            p.r(5.0, 1.5, 2.0, 4.0, STEEL_DK);
            p.r(2.0, 1.0, 3.0, 5.0, STEEL);
            p.r(1.0, 0.5, 1.0, 6.0, STEEL);
            p.r(7.0, 1.0, 3.0, 5.0, STEEL);
            p.r(10.0, 0.5, 1.0, 6.0, STEEL);
            p.detail(1.0, 0.5, 0.5, 6.0, WHITE);
            p.detail(10.5, 0.5, 0.5, 6.0, WHITE);
            p.detail(5.5, 6.5, 1.0, 0.5, accent);
        }
        WeaponKind::Bow => {
            p.r(5.0, 0.0, 2.0, 1.0, WOOD);
            p.r(4.0, 1.0, 1.0, 2.0, WOOD);
            p.r(3.0, 3.0, 1.0, 6.0, WOOD);
            p.r(4.0, 9.0, 1.0, 2.0, WOOD);
            p.r(5.0, 11.0, 2.0, 1.0, WOOD);
            p.r(2.5, 5.0, 1.5, 2.0, LEATHER_DK);
            p.r(7.0, 0.5, 0.34, 11.0, BONE);
            // A nocked arrow.
            p.r(3.0, 5.67, 7.0, 0.67, WOOD_DK);
            p.r(10.0, 5.17, 1.5, 1.67, STEEL);
            p.r(7.34, 5.0, 1.5, 0.67, BLOOD);
            p.r(7.34, 6.34, 1.5, 0.67, BLOOD);
        }
        WeaponKind::Staff => {
            p.r(5.5, 3.0, 1.0, 9.0, WOOD);
            p.r(5.5, 7.0, 1.0, 2.0, LEATHER_DK);
            p.r(4.0, 1.0, 1.0, 3.0, WOOD_DK);
            p.r(7.0, 1.0, 1.0, 3.0, WOOD_DK);
            p.r(4.5, 0.0, 3.0, 1.0, WOOD_DK);
            p.detail(3.5, 0.5, 5.0, 4.0, accent.with_alpha(0.25));
            p.r(5.0, 1.0, 2.0, 2.0, accent);
            p.detail(5.2, 1.2, 0.6, 0.6, WHITE);
        }
        WeaponKind::Wand => {
            p.r(2.0, 9.0, 2.0, 2.0, WOOD_DK);
            p.r(3.5, 7.5, 2.0, 2.0, WOOD);
            p.r(5.0, 6.0, 2.0, 2.0, WOOD);
            p.r(6.5, 4.5, 1.5, 1.5, GOLD);
            p.r(8.0, 1.5, 1.0, 4.0, accent);
            p.r(6.5, 3.0, 4.0, 1.0, accent);
            p.detail(8.0, 3.0, 1.0, 1.0, WHITE);
            p.r(10.5, 0.5, 0.67, 0.67, accent);
            p.r(10.0, 5.5, 0.67, 0.67, accent);
            p.r(5.5, 1.0, 0.67, 0.67, accent);
        }
    }
}

fn off_hand(p: &mut Pen, kind: OffHandKind, accent: Color) {
    match kind {
        OffHandKind::Shield => {
            // Heater shield: gold rim, iron face, blood cross.
            p.r(1.5, 0.5, 9.0, 6.5, GOLD);
            p.r(2.5, 7.0, 7.0, 2.0, GOLD);
            p.r(3.5, 9.0, 5.0, 1.0, GOLD);
            p.r(4.5, 10.0, 3.0, 1.0, GOLD);
            p.r(5.5, 11.0, 1.0, 0.75, GOLD);
            p.detail(2.25, 1.25, 7.5, 5.75, IRON);
            p.detail(3.25, 7.0, 5.5, 1.75, IRON);
            p.detail(4.25, 8.75, 3.5, 1.0, IRON);
            p.detail(5.25, 9.75, 1.5, 1.0, IRON);
            p.detail(5.5, 2.0, 1.0, 7.0, BLOOD);
            p.detail(3.25, 4.0, 5.5, 1.0, BLOOD);
        }
        OffHandKind::Focus => {
            // A skull with glowing eyes.
            p.r(4.0, 1.0, 4.0, 1.0, BONE);
            p.r(3.0, 2.0, 6.0, 5.0, BONE);
            p.r(4.0, 7.0, 4.0, 2.0, BONE);
            p.r(4.5, 9.0, 3.0, 1.0, BONE);
            p.detail(4.0, 4.0, 1.5, 1.5, DARK);
            p.detail(6.5, 4.0, 1.5, 1.5, DARK);
            p.detail(4.5, 4.5, 0.67, 0.67, accent);
            p.detail(7.0, 4.5, 0.67, 0.67, accent);
            p.detail(5.67, 6.0, 0.67, 1.0, DARK);
            p.detail(5.0, 8.0, 0.34, 1.0, DARK);
            p.detail(6.67, 8.0, 0.34, 1.0, DARK);
            p.r(2.0, 10.0, 8.0, 1.5, WOOD_DK);
            p.detail(2.0, 10.0, 8.0, 0.5, GOLD);
        }
        OffHandKind::Quiver => {
            p.r(4.5, 0.0, 0.5, 4.0, WOOD);
            p.r(6.0, 0.5, 0.5, 3.5, WOOD);
            p.r(7.5, 0.0, 0.5, 4.0, WOOD);
            p.r(4.0, 0.0, 1.5, 1.5, BLOOD);
            p.r(5.5, 0.5, 1.5, 1.5, BONE);
            p.r(7.0, 0.0, 1.5, 1.5, BLOOD);
            p.r(3.5, 3.0, 5.0, 1.0, LEATHER_DK);
            p.r(4.0, 4.0, 4.0, 7.0, LEATHER);
            p.r(4.5, 11.0, 3.0, 1.0, LEATHER_DK);
            p.detail(4.0, 6.0, 4.0, 0.5, GOLD);
            p.detail(4.0, 9.0, 4.0, 0.5, GOLD);
            p.detail(5.0, 4.0, 0.5, 7.0, LEATHER_DK);
        }
    }
}

fn armour(p: &mut Pen, slot: Slot, accent: Color) {
    match slot {
        Slot::Head => {
            p.r(3.0, 1.0, 6.0, 1.0, STEEL);
            p.r(2.0, 2.0, 8.0, 6.0, STEEL);
            p.r(2.0, 8.0, 2.5, 2.5, STEEL_DK);
            p.r(7.5, 8.0, 2.5, 2.5, STEEL_DK);
            p.detail(2.5, 4.5, 3.0, 1.0, DARK);
            p.detail(6.5, 4.5, 3.0, 1.0, DARK);
            p.r(5.5, 4.0, 1.0, 5.0, STEEL_DK);
            p.detail(3.0, 2.0, 1.0, 2.0, WHITE);
            p.r(5.0, 0.0, 2.0, 1.0, accent);
        }
        Slot::Shoulders => {
            // A pair of layered pauldrons joined by a strap.
            for (x, flip) in [(0.5, false), (6.5, true)] {
                let edge = if flip { x + 4.0 } else { x };
                p.r(x + 0.5, 2.0, 4.0, 1.0, STEEL);
                p.r(x, 3.0, 5.0, 3.0, STEEL);
                p.r(x, 6.0, 5.0, 1.0, STEEL_DK);
                p.r(x, 7.0, 5.0, 1.5, STEEL);
                p.r(x, 8.5, 5.0, 0.5, STEEL_DK);
                p.r(x + 0.5, 9.0, 4.0, 1.5, STEEL);
                p.detail(edge, 3.0, 1.0, 3.0, WHITE);
            }
            p.r(5.5, 3.5, 1.0, 1.5, LEATHER);
            p.detail(2.5, 4.0, 1.0, 1.0, accent);
            p.detail(8.5, 4.0, 1.0, 1.0, accent);
        }
        Slot::Chest => {
            p.r(2.0, 1.0, 3.0, 3.0, STEEL_DK);
            p.r(7.0, 1.0, 3.0, 3.0, STEEL_DK);
            p.r(3.0, 3.0, 6.0, 7.0, STEEL);
            p.r(2.5, 4.0, 7.0, 4.0, STEEL);
            p.r(3.5, 10.0, 5.0, 1.5, STEEL_DK);
            p.detail(5.67, 4.0, 0.67, 5.0, STEEL_DK);
            p.detail(3.5, 4.0, 1.0, 3.0, WHITE);
            p.detail(5.5, 3.0, 1.0, 1.0, accent);
        }
        Slot::Hands => {
            for (i, top) in [2.0, 1.0, 1.0, 2.0].into_iter().enumerate() {
                p.r(3.0 + i as f32 * 1.25, top, 1.0, 5.0 - top, STEEL);
            }
            p.r(3.0, 5.0, 5.0, 4.5, STEEL);
            p.r(8.0, 5.5, 2.0, 1.5, STEEL);
            p.r(9.0, 4.5, 1.0, 1.5, STEEL);
            p.r(2.5, 9.5, 6.0, 2.0, LEATHER_DK);
            p.detail(3.0, 6.5, 5.0, 0.5, STEEL_DK);
            p.detail(2.5, 9.5, 6.0, 0.5, accent);
        }
        Slot::Waist => {
            // A belt seen flat: strap, holes, a big square buckle.
            p.r(0.5, 4.5, 11.0, 3.0, LEATHER);
            p.detail(0.5, 4.5, 11.0, 0.5, LEATHER_DK);
            p.detail(0.5, 7.0, 11.0, 0.5, LEATHER_DK);
            p.r(3.5, 3.0, 5.0, 6.0, GOLD);
            p.detail(4.5, 4.0, 3.0, 4.0, LEATHER_DK);
            p.detail(4.5, 5.75, 3.5, 0.5, GOLD);
            for x in [9.0, 10.5] {
                p.detail(x, 5.75, 0.5, 0.5, DARK);
            }
            p.detail(1.25, 5.5, 1.0, 1.0, accent);
        }
        Slot::Legs => {
            p.r(2.5, 0.5, 7.0, 2.0, LEATHER_DK);
            p.r(2.5, 2.5, 3.0, 8.5, STEEL);
            p.r(6.5, 2.5, 3.0, 8.5, STEEL);
            p.r(2.0, 5.5, 4.0, 1.5, STEEL_DK);
            p.r(6.0, 5.5, 4.0, 1.5, STEEL_DK);
            p.r(2.0, 10.5, 3.5, 1.0, STEEL_DK);
            p.r(6.5, 10.5, 3.5, 1.0, STEEL_DK);
            p.detail(5.5, 1.0, 1.0, 1.0, accent);
        }
        Slot::Feet => {
            p.r(3.5, 1.0, 5.0, 1.5, LEATHER_DK);
            p.r(4.0, 2.5, 4.0, 6.0, LEATHER);
            p.r(4.0, 8.0, 6.0, 3.0, LEATHER);
            p.r(8.5, 8.5, 2.0, 2.5, STEEL_DK);
            p.r(3.5, 11.0, 7.0, 1.0, LEATHER_DK);
            p.detail(4.0, 5.0, 4.0, 0.5, accent);
        }
        // Not an armour slot; draw the slot's own glyph.
        other => draw_slot_fallback(p, other, accent),
    }
}

fn draw_slot_fallback(p: &mut Pen, slot: Slot, accent: Color) {
    match slot_icon(slot) {
        Icon::Weapon(k) => weapon(p, k, accent),
        Icon::OffHand(k) => off_hand(p, k, accent),
        Icon::Amulet => amulet(p, accent),
        Icon::Ring => ring(p, accent),
        _ => trinket(p, accent),
    }
}

fn amulet(p: &mut Pen, accent: Color) {
    for (i, (x, y)) in [(1.5, 0.5), (2.5, 2.0), (3.5, 3.5)].into_iter().enumerate() {
        p.r(x, y, 1.0, 1.0, GOLD);
        p.r(10.5 - x, y, 1.0, 1.0, GOLD);
        if i < 2 {
            p.r(x + 0.5, y + 1.0, 0.5, 0.5, GOLD);
            p.r(10.5 - x, y + 1.0, 0.5, 0.5, GOLD);
        }
    }
    p.r(4.5, 5.0, 3.0, 1.0, GOLD);
    p.r(4.0, 6.0, 4.0, 4.0, GOLD);
    p.r(5.0, 10.0, 2.0, 1.0, GOLD);
    p.detail(4.75, 6.75, 2.5, 2.5, accent);
    p.detail(5.0, 7.0, 0.67, 0.67, WHITE);
}

fn ring(p: &mut Pen, accent: Color) {
    p.r(3.5, 5.0, 5.0, 1.0, GOLD);
    p.r(3.5, 10.0, 5.0, 1.0, GOLD);
    p.r(2.5, 6.0, 1.0, 4.0, GOLD);
    p.r(8.5, 6.0, 1.0, 4.0, GOLD);
    p.r(4.0, 2.0, 4.0, 3.0, GOLD);
    p.detail(4.5, 1.5, 3.0, 3.0, accent);
    p.detail(4.75, 1.75, 0.75, 0.75, WHITE);
}

fn trinket(p: &mut Pen, accent: Color) {
    // A rune-carved standing stone.
    p.r(4.0, 1.0, 4.0, 1.0, STONE);
    p.r(3.0, 2.0, 6.0, 8.0, STONE);
    p.r(2.5, 4.0, 7.0, 5.0, STONE);
    p.r(3.5, 10.0, 5.0, 1.0, STONE);
    p.detail(3.0, 9.0, 6.0, 1.0, STEEL_DK);
    p.detail(5.5, 3.0, 1.0, 6.0, accent);
    p.detail(4.0, 4.0, 1.5, 1.0, accent);
    p.detail(6.5, 6.0, 1.5, 1.0, accent);
    p.r(2.0, 11.0, 8.0, 1.0, WOOD_DK);
}

fn trophy(p: &mut Pen, accent: Color) {
    // A lord's horn, hollow end up at the left, curving down to its point
    // at the right, hung from a leather cord.
    p.r(2.75, 0.5, 6.25, 0.5, LEATHER);
    p.r(2.75, 0.5, 0.5, 2.0, LEATHER);
    p.r(8.5, 0.5, 0.5, 8.0, LEATHER);
    for (x, y, w, h) in [
        (1.5, 2.0, 3.5, 3.0),
        (3.5, 3.5, 3.0, 3.0),
        (5.0, 5.0, 2.5, 2.5),
        (6.5, 6.5, 2.0, 2.0),
        (7.5, 8.0, 1.5, 1.5),
        (8.5, 9.25, 1.0, 1.25),
        (9.25, 10.25, 0.75, 1.0),
    ] {
        p.r(x, y, w, h, BONE);
    }
    // Shadow along its underside, and the hollow of its open end.
    p.detail(1.5, 4.5, 2.0, 0.5, STONE);
    p.detail(3.5, 6.0, 1.5, 0.5, STONE);
    p.detail(5.0, 7.0, 1.5, 0.5, STONE);
    p.detail(6.5, 8.0, 1.0, 0.5, STONE);
    p.detail(1.5, 2.5, 0.75, 2.0, DARK);
    // The gold band it was bound with, and a stone set in it.
    p.r(4.5, 3.0, 1.0, 4.0, GOLD);
    p.detail(4.5, 4.5, 1.0, 1.0, accent);
}

fn potion(p: &mut Pen, c: Consumable) {
    match c {
        Consumable::HealthPotion(_) | Consumable::ManaPotion(_) => {
            let liquid = match c {
                Consumable::HealthPotion(_) => HEALTH,
                _ => MANA,
            };
            p.r(4.75, 0.25, 2.5, 1.5, WOOD);
            p.r(5.0, 1.75, 2.0, 2.0, GLASS);
            p.r(4.0, 3.75, 4.0, 1.0, GLASS);
            p.r(3.0, 4.75, 6.0, 6.0, GLASS);
            p.r(2.25, 5.75, 7.5, 4.0, GLASS);
            p.r(4.0, 10.75, 4.0, 0.75, GLASS);
            p.detail(3.0, 6.25, 6.0, 4.5, liquid);
            p.detail(2.25, 6.25, 7.5, 3.5, liquid);
            p.detail(4.0, 10.75, 4.0, 0.75, liquid);
            p.detail(3.5, 6.25, 5.0, 0.5, liquid.with_alpha(0.6));
            p.detail(3.25, 7.0, 0.75, 2.0, WHITE.with_alpha(0.7));
        }
        Consumable::SightElixir => {
            let liquid = Color::rgb8(124, 160, 80);
            p.r(4.75, 0.0, 2.5, 1.25, WOOD);
            p.r(4.25, 1.25, 3.5, 0.75, GLASS);
            p.r(4.5, 2.0, 3.0, 9.0, GLASS);
            p.r(5.0, 11.0, 2.0, 0.75, GLASS);
            p.detail(4.5, 4.5, 3.0, 6.5, liquid);
            p.detail(5.0, 11.0, 2.0, 0.75, liquid);
            p.detail(5.0, 6.5, 2.0, 1.25, BONE);
            p.detail(5.67, 6.67, 0.67, 0.9, DARK);
            p.detail(4.75, 2.5, 0.5, 1.5, WHITE.with_alpha(0.7));
        }
    }
}

fn star(p: &mut Pen) {
    p.r(5.0, 0.5, 2.0, 11.0, GOLD);
    p.r(0.5, 5.0, 11.0, 2.0, GOLD);
    p.r(3.0, 3.0, 6.0, 6.0, GOLD);
    p.detail(4.5, 4.5, 3.0, 3.0, Color::rgb8(214, 188, 124));
}

fn heart(p: &mut Pen) {
    let red = HEALTH;
    p.r(2.0, 2.0, 3.0, 1.0, red);
    p.r(7.0, 2.0, 3.0, 1.0, red);
    p.r(1.0, 3.0, 10.0, 4.0, red);
    p.r(2.0, 7.0, 8.0, 1.0, red);
    p.r(3.0, 8.0, 6.0, 1.0, red);
    p.r(4.0, 9.0, 4.0, 1.0, red);
    p.r(5.0, 10.0, 2.0, 1.0, red);
    p.detail(2.5, 3.5, 1.5, 1.0, Color::rgb8(190, 98, 82));
}

fn drop(p: &mut Pen) {
    let blue = MANA;
    p.r(5.5, 0.5, 1.0, 1.0, blue);
    p.r(5.0, 1.5, 2.0, 1.5, blue);
    p.r(4.0, 3.0, 4.0, 2.0, blue);
    p.r(3.0, 5.0, 6.0, 4.0, blue);
    p.r(4.0, 9.0, 4.0, 1.5, blue);
    p.detail(4.0, 6.0, 1.0, 2.0, FROST_HI);
}

fn coins(p: &mut Pen) {
    let dark = Color::rgb8(116, 90, 50);
    for i in 0..4 {
        let y = 9.5 - i as f32 * 1.75;
        p.r(1.0, y, 6.0, 1.75, GOLD);
        p.detail(1.0, y + 1.25, 6.0, 0.5, dark);
    }
    p.r(7.0, 6.5, 4.0, 5.0, GOLD);
    p.r(6.5, 7.5, 5.0, 3.0, GOLD);
    p.detail(8.5, 8.0, 1.0, 2.0, dark);
}

/// Draws the emblem of `class` with its top-left at (`x`, `y`), `u` pixels
/// per emblem grid unit, in `ink` with `accent` details.
pub fn draw_emblem(ui: &mut Ui, class: Class, x: f32, y: f32, u: f32, ink: Color, accent: Color) {
    let mut p = Pen {
        ui,
        x,
        y,
        u,
        mono: None,
    };
    let hole = Color::rgb8(30, 12, 10);
    match class {
        Class::Barbarian => {
            // A horned skull.
            p.r(1.0, 1.0, 2.0, 4.0, ink);
            p.r(2.0, 5.0, 3.0, 2.0, ink);
            p.r(13.0, 1.0, 2.0, 4.0, ink);
            p.r(11.0, 5.0, 3.0, 2.0, ink);
            p.r(0.5, 0.0, 1.0, 1.0, ink);
            p.r(14.5, 0.0, 1.0, 1.0, ink);
            p.r(5.0, 3.0, 6.0, 1.0, ink);
            p.r(4.0, 4.0, 8.0, 7.0, ink);
            p.r(5.0, 11.0, 6.0, 3.0, ink);
            p.r(5.0, 6.0, 2.0, 2.0, hole);
            p.r(9.0, 6.0, 2.0, 2.0, hole);
            p.r(5.5, 6.5, 1.0, 1.0, accent);
            p.r(9.5, 6.5, 1.0, 1.0, accent);
            p.r(7.5, 9.0, 1.0, 1.5, hole);
            for i in 0..3 {
                p.r(6.0 + i as f32 * 1.5, 12.0, 0.5, 2.0, hole);
            }
        }
        Class::Ranger => {
            // A drawn bow with an arrow on the string.
            p.r(6.0, 0.5, 2.0, 1.0, ink);
            p.r(4.5, 1.5, 1.5, 2.0, ink);
            p.r(3.5, 3.5, 1.5, 3.0, ink);
            p.r(3.0, 6.5, 1.5, 3.0, ink);
            p.r(3.5, 9.5, 1.5, 3.0, ink);
            p.r(4.5, 12.5, 1.5, 2.0, ink);
            p.r(6.0, 14.5, 2.0, 1.0, ink);
            p.r(2.5, 7.0, 2.5, 2.0, accent);
            p.r(7.5, 1.0, 0.5, 6.0, accent);
            p.r(7.5, 9.0, 0.5, 6.0, accent);
            p.r(8.0, 6.5, 1.0, 3.0, accent);
            p.r(6.0, 7.5, 8.0, 1.0, ink);
            p.r(13.0, 6.5, 1.0, 3.0, ink);
            p.r(14.0, 7.0, 1.0, 2.0, ink);
            p.r(15.0, 7.5, 0.75, 1.0, ink);
            p.r(5.0, 6.0, 2.0, 1.5, accent);
            p.r(5.0, 8.5, 2.0, 1.5, accent);
        }
        Class::Mage => {
            // An open eye under a crown of rays.
            p.r(7.5, 0.5, 1.0, 3.0, ink);
            p.r(3.0, 2.0, 1.0, 2.0, ink);
            p.r(12.0, 2.0, 1.0, 2.0, ink);
            p.r(0.5, 5.0, 2.0, 1.0, ink);
            p.r(13.5, 5.0, 2.0, 1.0, ink);
            p.r(2.0, 8.0, 12.0, 2.0, ink);
            p.r(3.0, 7.0, 10.0, 4.0, ink);
            p.r(5.0, 6.0, 6.0, 6.0, ink);
            p.r(6.0, 7.0, 4.0, 4.0, accent);
            p.r(7.0, 8.0, 2.0, 2.0, hole);
            p.r(6.5, 7.5, 0.75, 0.75, BONE);
            p.r(6.0, 13.0, 4.0, 1.0, ink);
            p.r(7.0, 14.0, 2.0, 1.5, ink);
        }
    }
}
