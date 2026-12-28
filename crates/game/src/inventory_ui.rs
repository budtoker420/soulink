//! The inventory screen: a full-screen modal over the dimmed 3D view, opened
//! with [`TOGGLE_KEY`].
//!
//! Left half: the character sheet (class emblem, name and level, the six
//! attributes, info tiles, perks, and under the perks what the run's trait
//! and the class's passive do). Points earned by levelling are spent on
//! the attribute tiles: each shows a "+" button while there are any, and the
//! keyboard selection can then reach the tiles too. Right half: the paper
//! doll (a plain cloaked figure, [`crate::doll`]) with every equipment slot
//! laid over the part of the body it is worn on, and the backpack. Along
//! the bottom: the belt, and a bar with the mouse and key hints, which gives
//! way to what an attribute, the armour or a perk pointed at does.
//!
//! What an item is, and what wearing it would change, is said in one place
//! only: the card beside its cell ([`item_card`]).
//!
//! It is made of the painted pieces [`crate::trim`] lays. The
//! layout is designed at 1280 x 720 ([`DESIGN_W`] x [`DESIGN_H`]) and scaled
//! by a whole number on bigger screens so it stays crisp ([`Layout`]); on a
//! smaller one it is all shrunk to fit ([`laid_out`]).
//!
//! Input handling is pure ([`InventoryScreen::update`] over a
//! [`ScreenInput`]) so it is tested without a window.

#![allow(dead_code)]

use std::cell::Cell;

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2};

use crate::{
    combat::{self, EnemyKind},
    doll,
    enchants::{self, Enchantment, Unit, Worn},
    hud::{self, Lettering},
    inventory_icons::{self as icons, Icon, Style},
    item_facts::{self, Tone},
    items::{
        Attribute, BACKPACK_SIZE, BELT_SIZE, Character, InvError, Item, OffHandKind, Perk,
        PerkState, Place, Rarity, Slot, WeaponKind,
    },
    modifiers::{self, Modification, Modifier},
    sigils::{self, Sigil},
    skills::{KEY_NAMES, Skill},
    sound::{Cue, Handling, SoundId, handle_cue, refused_cue},
    textures::panels,
    trainer_ui::{KEY_GAP, SKILL_TAG, boxed_rect, draw_boxed, key_tag, skill_facts, skill_wait},
    training,
    traits::{self, Trait},
    trim,
};

/// Opens and closes the screen. Escape closes it too.
pub const TOGGLE_KEY: KeyCode = KeyCode::KeyI;
/// Seconds a message stays in the status bar.
pub const MESSAGE_TIME: f32 = 2.0;
/// The size the layout is designed at, in pixels.
pub const DESIGN_W: u32 = 1280;
pub const DESIGN_H: u32 = 720;

/// The size this screen and the character screen are laid out at in a window
/// of `size`, never under the design's, and where `cursor` is on it.
pub(crate) fn laid_out(size: (u32, u32), cursor: Option<Vec2>) -> ((u32, u32), Option<Vec2>) {
    let (size, k) = engine::ui::fitted(size, (DESIGN_W, DESIGN_H));
    (size, cursor.map(|c| c / k))
}

/// How much the 3D scene behind the screen is darkened (0 to 1).
pub(crate) const DIM: f32 = 0.62;
/// Item cell size and the gap between pack and belt cells, at design size.
pub(crate) const CELL: f32 = 52.0;
pub(crate) const GAP: f32 = 6.0;

// The palette (docs/ART.md 2.3, 2.6): dark aged wood and leather, trim in
// tarnished bronze, bone text, a blood-red accent. Item rarity is the only
// strong colour. No pure black or white.
/// The gaps between the panel's boards.
pub(crate) const SOOT: Color = Color::rgb8(18, 15, 12);
/// Leather plates behind every group of things, and their lit top edge.
pub(crate) const LEATHER: Color = Color::rgb8(35, 28, 22);
pub(crate) const LEATHER_EDGE: Color = Color::rgb8(60, 48, 36);
/// Sunken item cells, and their rim.
pub(crate) const CELL_BG: Color = Color::rgb8(22, 18, 14);
pub(crate) const CELL_SHADE: Color = Color::rgb8(12, 10, 8);
pub(crate) const CELL_EDGE: Color = Color::rgb8(72, 58, 42);
/// Tarnished bronze trim.
pub(crate) const BRONZE: Color = Color::rgb8(116, 94, 60);
pub(crate) const BRONZE_DK: Color = Color::rgb8(70, 56, 38);
/// Old brass: headings, accents, the trainable perks.
pub(crate) const GOLD: Color = Color::rgb8(176, 146, 90);
/// The selection frame: the brightest brass on the screen, so it is found.
pub(crate) const SELECT: Color = Color::rgb8(206, 174, 108);
/// Text in the HUD's bone, and its quieter bone for what should not draw
/// the eye.
pub(crate) const BONE: Color = hud::TEXT;
pub(crate) const DIM_TEXT: Color = hud::TEXT_DIM;
pub(crate) const FAINT: Color = Color::rgb8(92, 80, 62);
pub(crate) const BLOOD: Color = Color::rgb8(122, 26, 20);
/// Blood light enough to read as text, as on the HUD.
pub(crate) const BLOOD_BRIGHT: Color = hud::TEXT_BLOOD;
/// Bonuses and penalties: a mossy green and a dull red.
pub(crate) const GOOD: Color = Color::rgb8(128, 166, 92);
pub(crate) const BAD: Color = Color::rgb8(188, 82, 60);
/// Enchants: verdigris, the green-blue bloom on old bronze and copper, for
/// what is worked into a piece of gear. It sits with the panel's tarnished
/// bronze and reads as something old and arcane, and it is none of the
/// rarity colours, the moss green of a bonus or the blood of a cost. The
/// name takes the full colour; what it does takes a paler one, so the name
/// leads; the glint's heart takes the palest.
pub(crate) const ENCHANT: Color = Color::rgb8(98, 178, 158);
pub(crate) const ENCHANT_TEXT: Color = Color::rgb8(150, 180, 164);
pub(crate) const ENCHANT_LIT: Color = Color::rgb8(186, 224, 206);
const GLYPH: Color = Color::rgb8(48, 39, 30);
pub(crate) const GHOST: Color = Color::rgb8(74, 63, 50);
/// The pale bone that edges catch the light towards.
pub(crate) const SHEEN: Color = Color::rgb8(214, 204, 178);

/// The standard rarity colours, pulled a little towards the muted palette
/// so they sit in the scene while staying easy to tell apart. A cell's
/// border takes its item's.
pub fn rarity_color(r: Rarity) -> Color {
    let [red, green, blue] = r.def().colour;
    Color::rgb8(red, green, blue)
}

/// Linear blend of two colours, `t` of the way from `a` to `b`.
pub(crate) fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::rgba(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// An axis-aligned rectangle in pixels, top-left origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0, 0.0);

    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn center(&self) -> Vec2 {
        Vec2::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Whether `p` is inside; the right and bottom edges are outside, so
    /// neighbouring rectangles never both contain a point.
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x < self.right() && p.y >= self.y && p.y < self.bottom()
    }

    /// Whether the two share any area (touching edges do not count).
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }

    /// Whether `o` lies wholly inside this one.
    pub fn encloses(&self, o: &Rect) -> bool {
        o.x >= self.x && o.y >= self.y && o.right() <= self.right() && o.bottom() <= self.bottom()
    }

    /// Shrunk by `d` on every side (grown if negative).
    pub fn inset(&self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
}

/// Where everything on the screen goes, for one screen size.
///
/// The design is 1280 x 720. On screens at least twice that in both
/// directions it is scaled up by a whole number (2 at 1440p, 3 at 4K), and
/// it is always centred.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub screen: (u32, u32),
    /// Whole-number pixel scale of the design.
    pub scale: u32,
    /// Screen position of the design's top-left corner.
    pub origin: Vec2,
    pub panel: Rect,
    pub close: Rect,
    pub portrait: Rect,
    /// Indexed by `Attribute::index()`.
    pub attributes: [Rect; 6],
    /// The "+" button in the top-right corner of each attribute tile, shown
    /// while there are points to spend. Indexed by `Attribute::index()`.
    pub plus: [Rect; 6],
    /// Where the header says how many points there are to spend: the right
    /// end of the level line, just above the attribute tiles.
    pub points: Rect,
    /// The info tiles, in [`draw_info`]'s order: experience across the
    /// whole row, then health, mana and stamina, then armour, damage and
    /// currency, three a row.
    pub info: [Rect; INFO_TILES],
    pub perks: Rect,
    /// The plate behind the paper doll.
    pub doll: Rect,
    /// Indexed by `Slot::index()`.
    pub equipment: [Rect; Slot::ALL.len()],
    pub pack: [Rect; BACKPACK_SIZE],
    pub belt: [Rect; BELT_SIZE],
    pub status: Rect,
}

/// The paper doll's plate at the design size, and the square its picture
/// fills on it.
const DOLL_PLATE: Rect = Rect::new(718.0, 22.0, 460.0, 380.0);
pub(crate) const DOLL_PICTURE: Rect = Rect::new(762.0, 26.0, 372.0, 372.0);
/// Columns of the paper doll's cells at the design size: under the hand it
/// holds out, down its middle, and the inner and outer ones on its other
/// side.
const DOLL_L: f32 = 754.0;
const DOLL_C: f32 = 922.0;
const DOLL_RI: f32 = 1000.0;
const DOLL_RO: f32 = 1090.0;
const PACK_X: f32 = 661.0;
const PACK_Y: f32 = 424.0;
const PACK_COLS: usize = 10;
const BELT_X: f32 = 32.0;
const BOTTOM_Y: f32 = 636.0;
/// The info tiles under the attributes, and their rows at the design size:
/// where the first starts, each one's height and the step to the next.
const INFO_TILES: usize = 7;
/// The Armour tile's place among the info tiles.
pub(crate) const ARMOUR_TILE: usize = 4;
const INFO_X: f32 = 32.0;
const INFO_Y: f32 = 228.0;
const INFO_W: f32 = 584.0;
const INFO_H: f32 = 48.0;
const INFO_STEP: f32 = 56.0;
/// Between two tiles side by side, and the width of each of three.
const INFO_GAP: f32 = 10.0;
const INFO_THIRD: f32 = (INFO_W - 2.0 * INFO_GAP) / 3.0;

/// An equipment cell at the design size: over the part of the doll it is
/// worn on.
fn equipment_design(slot: Slot) -> Rect {
    let row = |i: f32| 32.0 + i * (CELL + 26.0);
    let cell = |x: f32, y: f32| Rect::new(x, y, CELL, CELL);
    match slot {
        // Down the middle of the body, head to foot.
        Slot::Head => cell(DOLL_C, row(0.0)),
        Slot::Chest => cell(DOLL_C, row(1.0)),
        Slot::Waist => cell(DOLL_C, row(2.0)),
        Slot::Legs => cell(DOLL_C, row(3.0)),
        Slot::Feet => cell(DOLL_C, row(4.0)),
        // In the hand held out, which is a little above a row; the small
        // things in a column under it.
        Slot::MainHand => cell(DOLL_L, 64.0),
        Slot::RingLeft => cell(DOLL_L, row(2.0)),
        Slot::RingRight => cell(DOLL_L, row(3.0)),
        Slot::Trinket => cell(DOLL_L, row(4.0)),
        // Down the arm at the figure's side, to the lantern at its hip.
        Slot::Neck => cell(DOLL_RI, row(0.0)),
        Slot::Shoulders => cell(DOLL_RI, row(1.0)),
        Slot::Hands => cell(DOLL_RI, row(2.0)),
        Slot::Lantern => cell(DOLL_RI, row(3.0)),
        // Beyond that hand, and where the cloak hangs behind.
        Slot::OffHand => cell(DOLL_RO, row(2.0)),
        Slot::Back => cell(DOLL_RO, row(3.0)),
    }
}

impl Layout {
    pub fn new(screen_w: u32, screen_h: u32) -> Self {
        let scale = (screen_w / DESIGN_W).min(screen_h / DESIGN_H).max(1);
        let origin = Vec2::new(
            ((screen_w as f32 - (DESIGN_W * scale) as f32) / 2.0).floor(),
            ((screen_h as f32 - (DESIGN_H * scale) as f32) / 2.0).floor(),
        );
        let mut l = Self {
            screen: (screen_w, screen_h),
            scale,
            origin,
            panel: Rect::ZERO,
            close: Rect::ZERO,
            portrait: Rect::ZERO,
            attributes: [Rect::ZERO; 6],
            plus: [Rect::ZERO; 6],
            points: Rect::ZERO,
            info: [Rect::ZERO; INFO_TILES],
            perks: Rect::ZERO,
            doll: Rect::ZERO,
            equipment: [Rect::ZERO; Slot::ALL.len()],
            pack: [Rect::ZERO; BACKPACK_SIZE],
            belt: [Rect::ZERO; BELT_SIZE],
            status: Rect::ZERO,
        };
        l.panel = l.d(16.0, 12.0, 1248.0, 696.0);
        l.close = l.d(1220.0, 22.0, 28.0, 28.0);
        l.portrait = l.d(32.0, 28.0, 96.0, 96.0);
        l.points = l.d(466.0, 64.0, 150.0, 26.0);
        for i in 0..6 {
            let x = 34.0 + i as f32 * 98.0;
            l.attributes[i] = l.d(x, 136.0, 90.0, 80.0);
            l.plus[i] = l.d(x + 69.0, 141.0, 16.0, 16.0);
        }
        // Experience across the row, then the rest three a row.
        l.info = std::array::from_fn(|i| match i {
            0 => l.d(INFO_X, INFO_Y, INFO_W, INFO_H),
            _ => {
                let (col, row) = (((i - 1) % 3) as f32, ((i - 1) / 3 + 1) as f32);
                l.d(
                    INFO_X + col * (INFO_THIRD + INFO_GAP),
                    INFO_Y + row * INFO_STEP,
                    INFO_THIRD,
                    INFO_H,
                )
            }
        });
        // Down to the bottom of the pack's plate beside it, so the enchants
        // worn have a line under the trait and passive.
        l.perks = l.d(32.0, 418.0, 584.0, 182.0);
        l.doll = l.r(DOLL_PLATE);
        for slot in Slot::ALL {
            l.equipment[slot.index()] = l.r(equipment_design(slot));
        }
        for i in 0..BACKPACK_SIZE {
            let (col, row) = ((i % PACK_COLS) as f32, (i / PACK_COLS) as f32);
            l.pack[i] = l.d(
                PACK_X + col * (CELL + GAP),
                PACK_Y + row * (CELL + GAP),
                CELL,
                CELL,
            );
        }
        for i in 0..BELT_SIZE {
            l.belt[i] = l.d(BELT_X + i as f32 * (CELL + GAP), BOTTOM_Y, CELL, CELL);
        }
        l.status = l.d(392.0, BOTTOM_Y, 856.0, CELL);
        l
    }

    /// A rectangle given at the design size, on screen.
    pub fn d(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let k = self.k();
        Rect::new(self.origin.x + x * k, self.origin.y + y * k, w * k, h * k)
    }

    /// `r`, given at the design size, on screen.
    fn r(&self, r: Rect) -> Rect {
        self.d(r.x, r.y, r.w, r.h)
    }

    /// A point given at the design size, on screen.
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        self.origin + Vec2::new(x, y) * self.k()
    }

    /// The pixel scale as a float, for multiplying design offsets.
    pub fn k(&self) -> f32 {
        self.scale as f32
    }

    /// The text scale for `n` at the design size.
    pub fn t(&self, n: u32) -> u32 {
        n * self.scale
    }

    // The screen letters its text as the HUD does (art direction 2.7):
    // capitals, spaced by role.

    /// Headings and the character's name: the HUD's arrival banner.
    pub(crate) fn title(&self) -> Lettering {
        Lettering::title(self.scale)
    }

    /// Names, values and lines of text: twice the font, spaced as the HUD's
    /// numbers are.
    pub(crate) fn body(&self) -> Lettering {
        Lettering::plain(self.t(2))
    }

    /// Small notes and hints: the HUD's labels.
    pub(crate) fn label(&self) -> Lettering {
        Lettering::label(self.scale)
    }

    /// Small numbers and lines that have to be packed tight: the HUD's own
    /// numbers.
    pub(crate) fn small(&self) -> Lettering {
        Lettering::plain(self.scale)
    }

    /// The attribute tiles' big totals.
    pub(crate) fn big(&self) -> Lettering {
        Lettering::plain(self.t(3))
    }

    /// The cell of `place`, if it is a real place on the screen.
    pub fn cell(&self, place: Place) -> Option<Rect> {
        match place {
            Place::Equipped(s) => Some(self.equipment[s.index()]),
            Place::Backpack(i) => self.pack.get(i).copied(),
            Place::Belt(i) => self.belt.get(i).copied(),
        }
    }

    /// Every item cell with its place: equipment, then pack, then belt.
    pub fn cells(&self) -> impl Iterator<Item = (Place, Rect)> + '_ {
        all_places().map(|p| (p, self.cell(p).expect("every place has a cell")))
    }

    /// The rectangle of `focus`: its item cell, its attribute tile or the
    /// Armour tile.
    pub fn focus_rect(&self, focus: Focus) -> Option<Rect> {
        match focus {
            Focus::Cell(p) => self.cell(p),
            Focus::Attribute(a) => Some(self.attributes[a.index()]),
            Focus::Armour => Some(self.info[ARMOUR_TILE]),
        }
    }

    /// Every item cell, then, if `tiles`, every attribute tile, then, if
    /// `armour`, the Armour tile.
    fn targets(&self, tiles: bool, armour: bool) -> impl Iterator<Item = (Focus, Rect)> + '_ {
        let tiles = Attribute::ALL
            .into_iter()
            .zip(self.attributes)
            .filter(move |_| tiles)
            .map(|(a, r)| (Focus::Attribute(a), r));
        let armour = armour.then_some((Focus::Armour, self.info[ARMOUR_TILE]));
        self.cells()
            .map(|(p, r)| (Focus::Cell(p), r))
            .chain(tiles)
            .chain(armour)
    }
}

/// What the keyboard selection, the mouse or the status bar is on: an item
/// cell, one of the attribute tiles on the character sheet, or its Armour
/// tile, which the status bar explains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Cell(Place),
    Attribute(Attribute),
    Armour,
}

/// Every place an item can be: the 13 slots, the pack cells, the belt cells.
pub fn all_places() -> impl Iterator<Item = Place> {
    Slot::ALL
        .into_iter()
        .map(Place::Equipped)
        .chain((0..BACKPACK_SIZE).map(Place::Backpack))
        .chain((0..BELT_SIZE).map(Place::Belt))
}

/// The item cell under `pos` (screen pixels), if any.
pub fn hit_test(layout: &Layout, pos: Vec2) -> Option<Place> {
    layout
        .cells()
        .find(|(_, r)| r.contains(pos))
        .map(|(p, _)| p)
}

/// The item cell, attribute tile or Armour tile under `pos` (screen
/// pixels), if any. Tiles count whether or not there are points to spend:
/// hovering one describes it.
pub fn hit_focus(layout: &Layout, pos: Vec2) -> Option<Focus> {
    layout
        .targets(true, true)
        .find(|(_, r)| r.contains(pos))
        .map(|(f, _)| f)
}

/// An arrow-key direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub(crate) fn vec(self) -> Vec2 {
        match self {
            Dir::Up => Vec2::NEG_Y,
            Dir::Down => Vec2::Y,
            Dir::Left => Vec2::NEG_X,
            Dir::Right => Vec2::X,
        }
    }
}

/// The cell the selection moves to from `from` in `dir`: the nearest cell
/// centre that way, favouring ones in line. Uses the design-size layout so
/// it is the same at every resolution. Stays put if nothing is that way.
/// `skip_off_hand` leaves out the off-hand cell (blocked by a two-hander).
pub fn navigate(from: Place, dir: Dir, skip_off_hand: bool) -> Place {
    match step(Focus::Cell(from), dir, skip_off_hand, false, false) {
        Focus::Cell(p) => p,
        Focus::Attribute(_) | Focus::Armour => from,
    }
}

/// As [`navigate`], from a cell or a tile. The selection may land on the
/// Armour tile, to read what the armour worn is worth; `tiles` lets it land
/// on the attribute tiles too (while there are points to spend).
pub fn navigate_focus(from: Focus, dir: Dir, skip_off_hand: bool, tiles: bool) -> Focus {
    step(from, dir, skip_off_hand, tiles, true)
}

/// One step of the selection from `from` in `dir`, among the item cells,
/// the attribute tiles if `tiles` and the Armour tile if `armour`.
fn step(from: Focus, dir: Dir, skip_off_hand: bool, tiles: bool, armour: bool) -> Focus {
    let layout = Layout::new(DESIGN_W, DESIGN_H);
    let Some(start) = layout.focus_rect(from) else {
        return from;
    };
    let c = start.center();
    let d = dir.vec();
    let mut best: Option<(f32, Focus)> = None;
    let off_hand = Focus::Cell(Place::Equipped(Slot::OffHand));
    for (target, rect) in layout.targets(tiles, armour) {
        if target == from || (skip_off_hand && target == off_hand) {
            continue;
        }
        let v = rect.center() - c;
        let along = v.dot(d);
        let across = (v - d * along).length();
        // Within a cone of about 70 degrees either side of the direction.
        if along <= 1.0 || across > along * 2.75 {
            continue;
        }
        let score = along + across * 2.0;
        if best.is_none_or(|(s, _)| score < s) {
            best = Some((score, target));
        }
    }
    best.map_or(from, |(_, t)| t)
}

// ---------------------------------------------------------------------------
// Input and state
// ---------------------------------------------------------------------------

/// One tick's input for the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScreenInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// Equip or take off; on an attribute tile, spend a point on it.
    pub activate: bool,
    /// Pick up, or put down what is held.
    pub pick: bool,
    pub drop: bool,
    pub close: bool,
    /// It was Escape that asked to close: with something held it only lets
    /// go of it.
    pub escape: bool,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    pub left_click: bool,
    /// The left button is down, since this tick or an earlier one.
    pub left_held: bool,
    pub right_click: bool,
    /// A Shift key is down: a right click drops instead.
    pub shift: bool,
    /// The trade screen: over to its other tab.
    pub tab: bool,
    /// Notches the mouse wheel was turned, above 0 towards the top of a
    /// list.
    pub wheel: f32,
}

impl ScreenInput {
    pub fn from_input(input: &InputState) -> Self {
        let any = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            up: any(&[KeyCode::ArrowUp, KeyCode::KeyW]),
            down: any(&[KeyCode::ArrowDown, KeyCode::KeyS]),
            left: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
            right: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
            activate: any(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE]),
            pick: any(&[KeyCode::Space]),
            drop: any(&[KeyCode::KeyX]),
            close: any(&[TOGGLE_KEY, KeyCode::Escape]),
            escape: any(&[KeyCode::Escape]),
            // The cursor is reported all the time; the game frees it while
            // the screen is open.
            cursor: input.cursor_pos(),
            left_click: input.mouse_pressed(MouseButton::Left),
            left_held: input.mouse_held(MouseButton::Left),
            right_click: input.mouse_pressed(MouseButton::Right),
            shift: input.is_held(KeyCode::ShiftLeft) || input.is_held(KeyCode::ShiftRight),
            tab: any(&[KeyCode::Tab]),
            wheel: input.wheel(),
        }
    }
}

/// What a tick of the screen produced for the game.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScreenOutcome {
    /// Items the player dropped: the game puts them on the floor.
    pub dropped: Vec<Item>,
    /// The belt cell the player chose to use: the game drinks it, or sets
    /// a waystone down (the screen does not know the live health and mana,
    /// or whether a portal can open there), and reports back with
    /// [`InventoryScreen::tell`].
    pub drink: Option<usize>,
    /// The player closed the screen.
    pub close: bool,
    /// What was done sounds like this, if the screen can say: see
    /// [`crate::touch`].
    pub heard: Option<Cue>,
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct InventoryScreen {
    /// The selection's item cell, moved by the arrows and by the mouse
    /// going onto a cell. While `tile` is set the selection is on that tile
    /// instead, and comes back here.
    selected: Place,
    /// The tile the keyboard selection is on, if any: the Armour tile, or
    /// an attribute tile while there are points to spend. Never a cell.
    tile: Option<Focus>,
    /// A picked-up item waiting to be put down somewhere.
    held: Option<Place>,
    /// Where the press of the button that picked it up began, until that is
    /// let go: over another cell it is put down there.
    dragged: Option<Place>,
    /// Status-bar feedback and the seconds it has left.
    message: Option<String>,
    message_timer: f32,
    /// The cell or tile under the mouse, while the mouse is the latest
    /// thing used.
    hovered: Option<Focus>,
    /// The perk under the mouse, by index into the character's, while the
    /// mouse is the latest thing used: the status bar describes it.
    hovered_perk: Option<usize>,
    /// The mouse, not the keyboard, is the latest thing used. Where it
    /// happens to be when the screen opens is not a use of it, unless that
    /// is on a cell.
    mouse_used: bool,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for mouse hit tests in `update`.
    screen_size: Cell<(u32, u32)>,
}

/// What the screen says when a valuable is asked to be worn or used: it is
/// only for selling.
pub const VALUABLE_NOT_WORN: &str = "Only for selling: the jeweller pays most";

/// [`VALUABLE_NOT_WORN`], or for a Rogue whose trait makes something else of
/// a valuable, what that is.
fn valuable_note(ch: &Character) -> &'static str {
    if crate::traits::barters(ch) {
        "Not worn: it pays for goods in town"
    } else if crate::traits::shunned(ch) {
        "Only for selling: the black market takes it"
    } else {
        VALUABLE_NOT_WORN
    }
}

impl Default for InventoryScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl InventoryScreen {
    pub fn new() -> Self {
        Self {
            selected: Place::Backpack(0),
            tile: None,
            held: None,
            dragged: None,
            message: None,
            message_timer: 0.0,
            hovered: None,
            hovered_perk: None,
            mouse_used: false,
            cursor: None,
            screen_size: Cell::new((DESIGN_W, DESIGN_H)),
        }
    }

    /// Call as the screen opens: it is kept while closed, and must not
    /// remember where the mouse was, nor hold anything. The selection stays
    /// where it was left.
    pub fn opened(&mut self) {
        self.held = None;
        self.dragged = None;
        self.cursor = None;
        self.keyboard_used();
    }

    /// The keyboard takes over from the mouse, wherever that rests.
    fn keyboard_used(&mut self) {
        self.mouse_used = false;
        self.hovered = None;
        self.hovered_perk = None;
    }

    /// The perk the status bar describes, if the mouse is over one.
    pub fn hovered_perk(&self) -> Option<usize> {
        self.hovered_perk
    }

    /// The selected item cell: while the selection is on an attribute tile,
    /// the cell it goes back to.
    pub fn selected(&self) -> Place {
        self.selected
    }

    /// The keyboard selection: an item cell or a tile.
    pub fn focus(&self) -> Focus {
        self.tile.unwrap_or(Focus::Cell(self.selected))
    }

    /// The cell or tile under the mouse, while the mouse is the latest thing
    /// used.
    pub fn hovered(&self) -> Option<Focus> {
        self.hovered
    }

    pub fn held(&self) -> Option<Place> {
        self.held
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// What the status bar describes: the hovered cell or tile, else the
    /// selection.
    pub fn status_focus(&self) -> Focus {
        self.hovered.unwrap_or(self.focus())
    }

    /// The item cell the status bar describes: as [`Self::status_focus`],
    /// with the selected cell standing in for a tile.
    pub fn status_target(&self) -> Place {
        match self.status_focus() {
            Focus::Cell(p) => p,
            Focus::Attribute(_) | Focus::Armour => self.selected,
        }
    }

    /// The cell whose item the tooltip describes: the one under the mouse,
    /// or the selected one if the keyboard was used last. None while an
    /// item is held, or with the mouse or the selection off every cell. The
    /// cell may be empty.
    pub fn tooltip_place(&self) -> Option<Place> {
        let on = if self.mouse_used {
            self.hovered
        } else {
            Some(self.focus())
        };
        match on {
            Some(Focus::Cell(place)) if self.held.is_none() => Some(place),
            _ => None,
        }
    }

    /// Moves the selection to `focus`.
    fn set_focus(&mut self, focus: Focus) {
        match focus {
            Focus::Cell(p) => {
                self.selected = p;
                self.tile = None;
            }
            Focus::Attribute(_) | Focus::Armour => self.tile = Some(focus),
        }
    }

    /// With no points left the attribute tiles are not selectable: the
    /// selection goes back to the item cell it came from. The Armour tile
    /// stays selectable.
    fn settle_focus(&mut self, ch: &Character) {
        if ch.points == 0 && matches!(self.tile, Some(Focus::Attribute(_))) {
            self.tile = None;
        }
    }

    /// Spends a point on `a`, if there is one, and says what it came to.
    /// Spending is final.
    fn spend(&mut self, ch: &mut Character, a: Attribute, out: &mut ScreenOutcome) {
        if ch.spend_point(a) {
            out.heard = Some(Cue::new(SoundId::UiPress));
            let value = ch.attributes().get(a);
            self.say(format!("{} raised to {value}", a.name()));
        }
    }

    fn say(&mut self, text: impl Into<String>) {
        self.message = Some(text.into());
        self.message_timer = MESSAGE_TIME;
    }

    /// Says why something will not be done.
    fn refuse(&mut self, out: &mut ScreenOutcome, why: impl Into<String>) {
        self.say(why);
        out.heard = Some(refused_cue());
    }

    /// Shows `text` in the status bar, as the screen's own messages are:
    /// how the game answers a request the screen passed on, such as a
    /// drink.
    pub fn tell(&mut self, text: impl Into<String>) {
        self.say(text);
    }

    /// One tick. Mutates `ch`'s inventory; dropped items come back in the
    /// outcome for the game to put in the world.
    pub fn update(&mut self, ch: &mut Character, input: &ScreenInput, dt: f32) -> ScreenOutcome {
        let mut out = ScreenOutcome::default();
        if self.message.is_some() {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
        }
        if self.held.is_some_and(|h| ch.inventory.get(h).is_none()) {
            self.held = None;
        }
        if input.close {
            out.close = self.held.take().is_none() || !input.escape;
            return out;
        }
        self.settle_focus(ch);

        // The attribute tiles join the selection while there are points to
        // spend on them.
        let blocked = ch.inventory.off_hand_blocked();
        let tiles = ch.points > 0;
        for (pressed, dir) in [
            (input.up, Dir::Up),
            (input.down, Dir::Down),
            (input.left, Dir::Left),
            (input.right, Dir::Right),
        ] {
            if pressed {
                let to = navigate_focus(self.focus(), dir, blocked, tiles);
                self.set_focus(to);
                self.keyboard_used();
            }
        }

        // The mouse: moving it onto a cell selects that cell, so the keys
        // act on what is under it. Over a tile it only describes: Enter
        // there would spend a point for good. At rest it leaves the
        // selection to the arrows. Clicks act on the cell under the cursor,
        // or on a tile's "+" button.
        let ((w, h), at) = laid_out(self.screen_size.get(), input.cursor);
        let layout = Layout::new(w, h);
        let under = at.and_then(|c| hit_focus(&layout, c));
        let clicked = input.left_click || input.right_click;
        // (With the mouse in use, something else can only be under it at rest
        // if the screen changed size.)
        let resized = self.mouse_used && under != self.hovered;
        if clicked || resized || input.cursor != self.cursor {
            self.hovered = under;
            self.hovered_perk = at.and_then(|c| perk_at(&layout, ch, c));
            let on_cell = matches!(under, Some(Focus::Cell(_)));
            if on_cell && let Some(cell) = under {
                self.set_focus(cell);
            }
            self.mouse_used |= clicked || on_cell || self.cursor.is_some();
        }
        self.cursor = input.cursor;
        if input.left_click && at.is_some_and(|c| layout.close.contains(c)) {
            self.held = None;
            out.close = true;
            return out;
        }
        // Shift and a right click drop what is held, wherever the cursor
        // is, or else what is in the cell under it.
        let drop_click = input.right_click && input.shift;
        let drop_clicked =
            drop_click && (self.held.is_some() || matches!(under, Some(Focus::Cell(_))));
        if drop_clicked {
            self.drop(ch, &mut out);
        }
        match under {
            _ if drop_click => {}
            Some(Focus::Cell(place)) if clicked => {
                if input.left_click {
                    let empty_handed = self.held.is_none();
                    self.pick(ch, place, &mut out);
                    self.dragged = self.held.filter(|_| empty_handed);
                } else {
                    self.activate(ch, place, &mut out);
                }
            }
            Some(Focus::Attribute(a)) if input.left_click => {
                let on_plus = input
                    .cursor
                    .is_some_and(|c| layout.plus[a.index()].contains(c));
                if on_plus && ch.points > 0 {
                    self.set_focus(Focus::Attribute(a));
                    self.spend(ch, a, &mut out);
                }
            }
            _ => {}
        }

        // Let go over another cell, what the press picked up is put there,
        // or is back where it was if it may not be. Let go where it was, it
        // stays in hand for the next click.
        if !input.left_held
            && let Some(from) = self.dragged.take()
            && self.held == Some(from)
            && let Some(Focus::Cell(to)) = under
            && to != from
        {
            self.pick(ch, to, &mut out);
            self.held = None;
        }

        // With the mouse on a tile that is not selected, the keys would act
        // on an item out of sight while the status bar speaks of the tile:
        // they do nothing, but for dropping what is held.
        let aside = self
            .hovered
            .is_some_and(|h| !matches!(h, Focus::Cell(_)) && h != self.focus());
        let (activate, pick) = (input.activate && !aside, input.pick && !aside);
        // The drop key in the same tick as the click drops nothing more.
        let drop = input.drop && !drop_clicked && (!aside || self.held.is_some());
        if activate || pick || drop {
            self.keyboard_used();
        }
        // On an attribute tile, Enter spends a point; on the Armour tile it
        // does nothing. Picking up and dropping have nothing to act on
        // there, except dropping what is held.
        match self.focus() {
            focus @ (Focus::Attribute(_) | Focus::Armour) => {
                if activate && let Focus::Attribute(a) = focus {
                    self.spend(ch, a, &mut out);
                }
                if drop && self.held.is_some() {
                    self.drop(ch, &mut out);
                }
            }
            Focus::Cell(place) => {
                if activate {
                    self.activate(ch, place, &mut out);
                }
                if pick {
                    self.pick(ch, self.selected, &mut out);
                }
                if drop {
                    self.drop(ch, &mut out);
                }
            }
        }
        self.settle_focus(ch);
        out
    }

    fn is_blocked(&self, ch: &Character, place: Place) -> bool {
        place == Place::Equipped(Slot::OffHand) && ch.inventory.off_hand_blocked()
    }

    fn blocked_message(ch: &Character) -> String {
        match ch.inventory.equipped(Slot::MainHand) {
            Some(w) => format!("Both hands hold the {}", w.name),
            None => "Both hands are busy".to_string(),
        }
    }

    /// Why the item at `from` may not go to `to`, if the character's trait
    /// keeps it out of their hand (Ironfist and a weapon) or off their back
    /// (Well Disciplined and plate). What is at `to` lands at `from`, and
    /// is held to the same.
    fn refused(ch: &Character, from: Place, to: Place) -> Option<String> {
        let kept_off = |item: Place, at: Place| {
            let worn = matches!(at, Place::Equipped(_));
            traits::refuses(ch, ch.inventory.get(item).filter(|_| worn)?)
        };
        kept_off(from, to).or_else(|| kept_off(to, from))
    }

    /// Picks up the item at `place`, or puts the held one down there.
    fn pick(&mut self, ch: &mut Character, place: Place, out: &mut ScreenOutcome) {
        if self.is_blocked(ch, place) {
            self.refuse(out, Self::blocked_message(ch));
            return;
        }
        let from = self.held.unwrap_or(place);
        let how = match (from, place) {
            (from, to) if from == to => Handling::Moved,
            (_, Place::Equipped(_)) => Handling::PutOn,
            (Place::Equipped(_), _) => Handling::TakenOff,
            (Place::Backpack(_), Place::Belt(_)) => Handling::Belted,
            _ => Handling::Moved,
        };
        let handled = ch.inventory.get(from).map(|item| handle_cue(item, how));
        match self.held {
            None => {
                if ch.inventory.get(place).is_some() {
                    self.held = Some(place);
                    out.heard = handled;
                } else {
                    self.refuse(out, InvError::Empty.message());
                }
            }
            Some(from) if from == place => {
                self.held = None;
                out.heard = handled;
            }
            Some(from) if let Some(no) = Self::refused(ch, from, place) => self.refuse(out, no),
            Some(from) => match ch.inventory.move_item(from, place) {
                Ok(()) => {
                    self.held = None;
                    out.heard = handled;
                }
                Err(e) => self.refuse(out, e.message()),
            },
        }
    }

    /// Equips from the pack, takes off what is equipped, puts a potion (or
    /// a waystone) on the belt, or asks the game to use one from the belt.
    fn activate(&mut self, ch: &mut Character, place: Place, out: &mut ScreenOutcome) {
        if self.is_blocked(ch, place) {
            self.refuse(out, Self::blocked_message(ch));
            return;
        }
        let Some(item) = ch.inventory.get(place) else {
            self.refuse(out, InvError::Empty.message());
            return;
        };
        let name = item.name.clone();
        let consumable = item.is_consumable();
        let how = match place {
            Place::Equipped(_) => Handling::TakenOff,
            _ if consumable => Handling::Belted,
            _ => Handling::PutOn,
        };
        let handled = handle_cue(item, how);
        // A valuable goes nowhere but to market.
        if item.is_valuable() && matches!(place, Place::Backpack(_)) {
            self.refuse(out, valuable_note(ch));
            return;
        }
        let result = match place {
            Place::Equipped(slot) => ch
                .inventory
                .unequip(slot)
                .map(|_| format!("Took off {name}")),
            Place::Belt(i) => {
                // The game drinks it and says how it went.
                out.drink = Some(i);
                return;
            }
            Place::Backpack(_) if consumable => {
                let free = (0..BELT_SIZE).find(|&i| ch.inventory.get(Place::Belt(i)).is_none());
                let Some(i) = free else {
                    self.refuse(out, "Your belt is full");
                    return;
                };
                ch.inventory
                    .move_item(place, Place::Belt(i))
                    .map(|()| format!("{name} on the belt, key {}", i + 1))
            }
            Place::Backpack(_) => {
                if let Some(no) = traits::refuses(ch, item) {
                    self.refuse(out, no);
                    return;
                }
                ch.inventory
                    .equip(place)
                    .map(|_| format!("Equipped {name}"))
            }
        };
        match result {
            Ok(text) => {
                self.held = None;
                out.heard = Some(handled);
                self.say(text);
            }
            Err(e) => self.refuse(out, e.message()),
        }
    }

    /// Drops the held item, or else the selected one.
    fn drop(&mut self, ch: &mut Character, out: &mut ScreenOutcome) {
        let place = self.held.unwrap_or(self.selected);
        if self.is_blocked(ch, place) {
            self.refuse(out, Self::blocked_message(ch));
            return;
        }
        match ch.inventory.take(place) {
            Ok(item) => {
                self.held = None;
                self.say(format!("Dropped {}", item.name));
                out.heard = Some(handle_cue(&item, Handling::Dropped));
                out.dropped.push(item);
            }
            Err(e) => self.refuse(out, e.message()),
        }
    }

    /// What the status bar says for a character facing the floor at `depth`:
    /// what the perk, the attribute or the armour under the mouse or the
    /// selection does. On an item cell nothing, so the hints show: the
    /// item's card says all there is.
    fn status_text(&self, ch: &Character, depth: u32) -> Option<StatusText> {
        if let Some(i) = self.hovered_perk.filter(|&i| i < ch.perks.len()) {
            return Some(perk_status(ch, i));
        }
        let target = self.status_focus();
        match target {
            Focus::Cell(_) => None,
            Focus::Attribute(a) => {
                let (title, detail, left) = attribute_status(ch, a, target == self.focus());
                let mut tags = Vec::new();
                // What a rest adds to it, while its buff counts.
                let more = makeup(ch, a).rest;
                if more != 0
                    && let Some((kind, _)) = ch.rests.buff()
                {
                    let text = format!("{} {more:+}", kind.def().buff);
                    tags.push((text, hud::rest_color(kind)));
                }
                tags.extend(left.map(|t| (t, SELECT)));
                Some((title, GOLD, detail, tags))
            }
            Focus::Armour => Some(armour_status(ch.inventory.armour(), depth)),
        }
    }

    /// Draws the whole screen over whatever is already in `ui`, for a
    /// character facing the floor at `depth`: what the armour worn is worth
    /// is measured against the blows struck there.
    pub fn draw(&self, ui: &mut Ui, ch: &Character, depth: u32) {
        self.screen_size.set(ui.size());
        ui.at_least((DESIGN_W, DESIGN_H), |ui| self.draw_whole(ui, ch, depth));
    }

    /// [`InventoryScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, ch: &Character, depth: u32) {
        let l = Layout::new(ui.width(), ui.height());
        ui.fade_to_black(DIM);
        draw_panel(ui, &l);
        let target = self.status_focus();
        draw_header(ui, &l, ch);
        let lit = match target {
            Focus::Attribute(a) => Some(a),
            Focus::Cell(_) | Focus::Armour => None,
        };
        draw_attributes(ui, &l, ch, lit);
        draw_info(ui, &l, ch, depth);
        draw_perks(ui, &l, ch);

        draw_doll(ui, &l);
        draw_cell_labels(ui, &l, ch);
        for (place, rect) in l.cells() {
            let ghost = self.held == Some(place);
            match bare_slot(ch, place) {
                Some(slot) => draw_bare_slot(ui, &l, ch, slot, rect),
                None => draw_cell(ui, &l, ch, place, rect, ghost),
            }
            if let Place::Belt(i) = place {
                // The key that uses it in play, small in the corner.
                let (digit, k) = ((i + 1).to_string(), l.k());
                l.small()
                    .draw(ui, rect.x + 4.0 * k, rect.y + 3.0 * k, FAINT, &digit);
            }
        }
        let message = self.message.as_deref();
        let perk = self.hovered_perk.filter(|&i| i < ch.perks.len());
        plate(ui, &l, l.status);
        match self.status_text(ch, depth) {
            Some(text) => draw_status_lines(ui, &l, ch, text, message, self.held),
            None => draw_hints(ui, &l, ch, message, self.held),
        }
        close_button(ui, l.close, l.k());

        // Selection: a gold frame just outside the cell or tile. Hover: a
        // thin bone one.
        let k = l.k();
        if let Some(r) = l.focus_rect(self.focus()) {
            let o = r.inset(-3.0 * k);
            trim::chosen(ui, o, k, SELECT);
        }
        if let Some(h) = self.hovered.filter(|&h| h != self.focus())
            && let Some(r) = l.focus_rect(h)
        {
            let o = r.inset(-2.0 * k);
            ui.rect_outline(o.x, o.y, o.w, o.h, k, BONE);
        }
        if let Some(row) =
            perk.and_then(|i| perk_list(&l, ch).rows.into_iter().find(|r| r.index == i))
        {
            let o = row.rect;
            ui.rect_outline(o.x, o.y, o.w, o.h, k, BONE);
        }

        // The item under the mouse or the selection shows its card beside
        // it, unless something is being moved.
        if let Some(place) = self.tooltip_place()
            && let Some(card) = cell_card(&l, ch, place, depth)
        {
            draw_item_card(ui, &card, k);
        }

        // The held item floats at the cursor, or up and to the right of the
        // selected cell or tile.
        if let Some(item) = self.held.and_then(|h| ch.inventory.get(h)) {
            let size = CELL * k;
            let pos = match self.cursor {
                Some(c) => c - Vec2::splat(size * 0.3),
                None => {
                    let r = l.focus_rect(self.focus()).expect("selection has a rect");
                    Vec2::new(r.x + r.w * 0.55, r.y - size * 0.45)
                }
            };
            let r = Rect::new(pos.x.round(), pos.y.round(), size, size);
            trim::shadow(ui, r, 8.0, k, 0.8);
            draw_item_well(ui, &l, r, item);
        }
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Draws coloured pieces of text one after another from `x`, `gap` pixels
/// apart.
pub(crate) fn draw_runs(
    ui: &mut Ui,
    x: f32,
    y: f32,
    lt: Lettering,
    gap: f32,
    runs: &[(String, Color)],
) {
    let mut x = x;
    for (text, color) in runs {
        lt.draw(ui, x, y, *color, text);
        x += lt.width(text) + gap;
    }
}

pub(crate) fn runs_width(lt: Lettering, gap: f32, runs: &[(String, Color)]) -> f32 {
    let total: f32 = runs.iter().map(|(t, _)| lt.width(t)).sum();
    total + gap * runs.len().saturating_sub(1) as f32
}

/// Small L-shaped brackets on the four corners of `r`.
pub(crate) fn corner_ticks(ui: &mut Ui, r: Rect, len: f32, thick: f32, color: Color) {
    let (x0, y0, x1, y1) = (r.x, r.y, r.right(), r.bottom());
    // Top-left, top-right, bottom-left, bottom-right.
    ui.rect(x0, y0, len, thick, color);
    ui.rect(x0, y0, thick, len, color);
    ui.rect(x1 - len, y0, len, thick, color);
    ui.rect(x1 - thick, y0, thick, len, color);
    ui.rect(x0, y1 - thick, len, thick, color);
    ui.rect(x0, y1 - len, thick, len, color);
    ui.rect(x1 - len, y1 - thick, len, thick, color);
    ui.rect(x1 - thick, y1 - len, thick, len, color);
}

/// A dark leather plate with a thin tarnished-bronze trim and corner rivets.
fn plate(ui: &mut Ui, l: &Layout, r: Rect) {
    leather_plate(ui, r, l.k());
}

/// [`plate`] at pixel scale `k`, for other screens.
pub(crate) fn leather_plate(ui: &mut Ui, r: Rect, k: f32) {
    trim::plate(ui, r, k);
}

/// The backing panel: dark, aged boards in a worked-iron frame.
fn draw_panel(ui: &mut Ui, l: &Layout) {
    let k = l.k();
    board_panel(ui, l.panel, k);
    // Dividers between the halves and above the bottom row.
    let div = l.d(632.0, 28.0, 2.0, 572.0);
    ui.rect(div.x, div.y, div.w, div.h, BRONZE_DK);
    let bottom = l.d(32.0, 604.0, 1216.0, 1.0);
    ui.rect(bottom.x, bottom.y, bottom.w, bottom.h, BRONZE_DK);
}

/// Dark, aged boards in a worked-iron frame filling `p`, at pixel scale
/// `k`: the backing of this screen and of others like it.
pub(crate) fn board_panel(ui: &mut Ui, p: Rect, k: f32) {
    trim::shadow(ui, p, 16.0, k, 0.85);
    trim::boards(ui, p, k);
    trim::frame(ui, p, k);
}

/// The top of the character's name, at the design size.
const NAME_Y: f32 = 38.0;

/// A deep red field filling `r`, lit in the middle, with what `picture`
/// draws on it, in an iron frame with bronze brackets.
pub(crate) fn portrait(ui: &mut Ui, r: Rect, k: f32, picture: impl FnOnce(&mut Ui)) {
    ui.rect(r.x, r.y, r.w, r.h, Color::rgb8(38, 12, 9));
    trim::pool(ui, r.inset(-0.15 * r.w), Color::rgb8(132, 34, 24));
    picture(ui);
    hud::frame_outline(ui, r, 3.0 * k, k);
    let inner = r.inset(3.0 * k);
    ui.rect_outline(inner.x, inner.y, inner.w, inner.h, k, BRONZE_DK);
    corner_ticks(ui, r.inset(-3.0 * k), 8.0 * k, 2.0 * k, BRONZE);
}

/// Portrait with the class emblem; the name, level and class; the trait;
/// and under the rule the rest's buff that counts ([`rested_line`]).
fn draw_header(ui: &mut Ui, l: &Layout, ch: &Character) {
    let k = l.k();
    let r = l.portrait;
    portrait(ui, r, k, |ui| {
        let u = 5.0 * k;
        let size = icons::EMBLEM_GRID * u;
        let at = r.center() - Vec2::splat(size / 2.0);
        icons::draw_emblem(ui, ch.class, at.x, at.y, u, Color::WHITE);
    });

    let x = l.p(146.0, 0.0).x;
    let max_w = l.p(616.0, 0.0).x - x;
    let name = l.title().fit(&ch.name, max_w);
    l.title().draw(ui, x, l.p(0.0, NAME_Y).y, BONE, &name);
    let level = format!("Level {} {}", ch.level, ch.class.name());
    let level_y = l.p(0.0, 68.0).y;
    let level_w = if ch.points > 0 {
        // Unspent points, in the brightest brass, at the end of the level
        // line, just above the tiles they go on: a label, as the HUD has it.
        let p = l.points;
        let note = l.label().fit(&points_to_spend(ch.points), p.w);
        l.label()
            .draw_right(ui, p.right(), level_y + 5.0 * k, SELECT, &note);
        p.right() - l.label().width(&note) - x - 12.0 * k
    } else {
        max_w
    };
    l.body()
        .draw(ui, x, level_y, GOLD, &l.body().fit(&level, level_w));
    if let Some(t) = ch.run_trait {
        let line = l.body().fit(&format!("Trait: {}", t.name()), max_w);
        l.body().draw(ui, x, l.p(0.0, 94.0).y, DIM_TEXT, &line);
    }
    let bar = l.d(146.0, 118.0, 470.0, 2.0);
    trim::rule(ui, bar.x + bar.w / 2.0, bar.y, bar.w, k, BLOOD_BRIGHT);
    for (p, color) in rested_line(l, ch).into_iter().flatten() {
        l.label().draw(ui, p.rect.x, p.rect.y, color, &p.text);
    }
}

/// "3 points to spend", "1 point to spend".
fn points_to_spend(n: u32) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{n} point{s} to spend")
}

/// "3 points left", "1 point left".
fn points_left(n: u32) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{n} point{s} left")
}

/// The top of the line on what a rest has left, at the design size: under
/// the header's rule, over the attributes it raises.
const RESTED_Y: f32 = 122.0;
/// Air between the buff's name and its share on that line, at the design
/// size.
const RESTED_GAP: f32 = 12.0;

/// What the sheet says of the rest's buff that counts, if one does, over
/// the attributes it raises: its name and its share at the left end of the
/// line under the header ("Well Rested", "+20% attributes"), and the time
/// it has left at the right end ("8:12 left"), either side of the lozenge on the
/// rule.
pub(crate) fn rested_line(l: &Layout, ch: &Character) -> Option<[(Placed, Color); 3]> {
    let (kind, left) = ch.rests.buff()?;
    let def = kind.def();
    let label = l.label();
    let at = |x: f32, text: String| Placed {
        rect: Rect::new(x, l.p(0.0, RESTED_Y).y, label.width(&text), label.height()),
        text,
    };
    let name = at(l.p(146.0, 0.0).x, def.buff.to_string());
    let share = at(
        name.rect.right() + RESTED_GAP * l.k(),
        format!("+{}% attributes", def.percent),
    );
    let time = format!("{} left", hud::rest_time(left));
    let time = at(l.p(616.0, 0.0).x - label.width(&time), time);
    Some([
        (name, hud::rest_color(kind)),
        (share, DIM_TEXT),
        (time, BONE),
    ])
}

/// How an attribute's total is made up: the base, what gear and the run's
/// trait add to it (or take), and what a rest's buff adds to all of that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Makeup {
    pub base: i32,
    pub bonus: i32,
    pub rest: i32,
}

/// What `ch`'s `a` is made up of: the three come to its total.
pub(crate) fn makeup(ch: &Character, a: Attribute) -> Makeup {
    let base = ch.base.get(a);
    let unrested = ch.attributes_unrested().get(a);
    Makeup {
        base,
        bonus: unrested - base,
        rest: ch.attributes().get(a) - unrested,
    }
}

/// The colour a rest's buff is told in on the sheet, if one counts.
fn rested_color(ch: &Character) -> Option<Color> {
    ch.rests.buff().map(|(kind, _)| hud::rest_color(kind))
}

/// The small figures under an attribute's total: the base, the bonus and
/// what a rest adds, each but the base left out when it is nothing; the
/// rest's in its own colour.
pub(crate) fn makeup_runs(ch: &Character, a: Attribute) -> Vec<(String, Color)> {
    let m = makeup(ch, a);
    let mut runs = vec![(m.base.to_string(), DIM_TEXT)];
    if m.bonus != 0 {
        let c = if m.bonus > 0 { GOOD } else { BAD };
        runs.push((format!("{:+}", m.bonus), c));
    }
    if m.rest != 0 {
        runs.push((format!("{:+}", m.rest), rested_color(ch).unwrap_or(GOOD)));
    }
    runs
}

/// Air between the small figures under an attribute's total, at the design
/// size, and what it closes up to when there is no room for that.
const MAKEUP_GAP: f32 = 6.0;
const MAKEUP_TIGHT: f32 = 3.0;

/// The air between `runs` under an attribute's total in a tile `w` wide.
fn makeup_gap(l: &Layout, runs: &[(String, Color)], w: f32) -> f32 {
    let k = l.k();
    if runs_width(l.small(), MAKEUP_GAP * k, runs) <= w - 8.0 * k {
        MAKEUP_GAP * k
    } else {
        MAKEUP_TIGHT * k
    }
}

/// The six attribute tiles: the total, in a rest's own colour while one
/// raises it, then base, gear bonus and what the rest adds. While
/// there are points to spend each has a "+" button; `lit` is the tile the
/// selection, mouse or status bar is on, whose button is brighter.
fn draw_attributes(ui: &mut Ui, l: &Layout, ch: &Character, lit: Option<Attribute>) {
    let k = l.k();
    let total = ch.attributes();
    for ((a, r), b) in Attribute::ALL.into_iter().zip(l.attributes).zip(l.plus) {
        plate(ui, l, r);
        if ch.points > 0 {
            plus_button(ui, b, k, lit == Some(a));
        }
        let cx = r.x + r.w / 2.0;
        l.body()
            .draw_centered(ui, cx, r.y + 7.0 * k, GOLD, a.short());
        // A total a rest has raised is in that rest's colour, as what it
        // added is.
        let color = match rested_color(ch) {
            Some(c) if makeup(ch, a).rest != 0 => c,
            _ => BONE,
        };
        let value = total.get(a).to_string();
        l.big().draw_centered(ui, cx, r.y + 29.0 * k, color, &value);
        let runs = makeup_runs(ch, a);
        let gap = makeup_gap(l, &runs, r.w);
        let w = runs_width(l.small(), gap, &runs);
        draw_runs(ui, cx - w / 2.0, r.y + 63.0 * k, l.small(), gap, &runs);
    }
}

/// A small raised bronze button with a "+" on it, filling `b`; `lit` when
/// its tile has the focus.
fn plus_button(ui: &mut Ui, b: Rect, k: f32, lit: bool) {
    trim::button(ui, b, k, lit);
    let c = b.center();
    let sign = if lit { SHEEN } else { BONE };
    trim::at(ui, panels::PLUS, c.x, c.y, 0.8 * k, sign);
}

/// The info tiles' icons, labels and values, in [`Layout::info`]'s order:
/// experience, health, mana, stamina, armour, damage and currency.
pub(crate) fn info_tiles(ch: &Character) -> [(Icon, &'static str, String); INFO_TILES] {
    let next = ch.xp_for_next_level().max(1);
    // As dealt: the weapon's range with Strength or Wisdom counted, so a
    // point spent there shows at once.
    let (lo, hi) = crate::derived::damage_range(ch);
    [
        (Icon::Star, "Experience", format!("{} / {}", ch.xp, next)),
        (
            Icon::Heart,
            "Health",
            format!("{} / {}", ch.health, ch.max_health()),
        ),
        (
            Icon::Drop,
            "Mana",
            format!("{} / {}", ch.mana, ch.max_mana()),
        ),
        // Stamina is spent and won back in play, not kept on the character:
        // the sheet gives what Agility and the perks make of it when rested.
        (
            Icon::Armour(Slot::Feet),
            "Max stamina",
            max_stamina_text(ch),
        ),
        (
            Icon::OffHand(OffHandKind::Shield),
            "Armour",
            ch.inventory.armour().to_string(),
        ),
        (
            Icon::Weapon(WeaponKind::Sword),
            "Damage",
            format!("{lo}-{hi}"),
        ),
        (Icon::Coins, "Currency", ch.currency.to_string()),
    ]
}

/// `ch`'s stamina when rested, in whole points: "78".
pub(crate) fn max_stamina_text(ch: &Character) -> String {
    format!("{:.0}", crate::derived::max_stamina(ch))
}

/// `value` as an info tile `max_w` wide shows it: as it is, or with the
/// spaces around a slash dropped when that is what it takes to fit
/// ("1040/1040"), and only then cut short.
fn info_value(lt: Lettering, value: &str, max_w: f32) -> String {
    let value = if lt.width(value) > max_w {
        value.replace(" / ", "/")
    } else {
        value.to_string()
    };
    lt.fit(&value, max_w)
}

/// Where an info tile's label and value start, right of its icon, and the
/// room kept on its right, at the design size.
const INFO_TEXT_X: f32 = 54.0;
const INFO_TEXT_PAD: f32 = 10.0;
/// The top of an info tile's value, at the design size.
const INFO_VALUE_Y: f32 = 19.0;
/// Air between the Armour tile's points and the share they turn, at the
/// design size.
const ARMOUR_NOTE_GAP: f32 = 8.0;

// What the armour worn is worth. Armour turns a share of each blow, and the
// share depends on the blow (spec 4.3, [`combat::turned`]), so a bare number
// of points says little. The screens give the share instead, of the blows
// struck on the floor the character faces.

/// The blow the sheet measures armour against on the floor at `depth`: a
/// bare-handed skeleton's, the commonest foe's ordinary blow.
pub(crate) fn ordinary_blow(depth: u32) -> f32 {
    combat::enemy_stats(EnemyKind::Skeleton, false, depth).damage
}

/// The share of a blow of `blow` damage that `armour` points turn, as the
/// fight reckons it ([`combat::turned`]), in whole percent.
pub(crate) fn turned_percent(armour: u32, blow: f32) -> u32 {
    (combat::turned(armour as f32, blow) * 100.0).round() as u32
}

/// A line of text placed on the screen: where it goes and what it says.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Placed {
    pub rect: Rect,
    pub text: String,
}

/// What the Armour tile `tile` says after its points `value` (as drawn), in
/// the labels' lettering, on the value's line and level with its foot: the
/// share `armour` points turn of an ordinary blow on the floor at `depth`
/// ("turns 31%"), or only the share when the points leave no room for the
/// word. None if not even that fits.
pub(crate) fn armour_tile_note(
    l: &Layout,
    tile: Rect,
    value: &str,
    armour: u32,
    depth: u32,
) -> Option<Placed> {
    let k = l.k();
    let (body, label) = (l.body(), l.label());
    let x = tile.x + INFO_TEXT_X * k + body.width(value) + ARMOUR_NOTE_GAP * k;
    let right = tile.right() - INFO_TEXT_PAD * k;
    let y = tile.y + INFO_VALUE_Y * k + body.height() - label.height();
    let share = turned_percent(armour, ordinary_blow(depth));
    [format!("turns {share}%"), format!("{share}%")]
        .into_iter()
        .find(|t| x + label.width(t) <= right)
        .map(|text| Placed {
            rect: Rect::new(x, y, label.width(&text), label.height()),
            text,
        })
}

/// What the status bar says about the Armour tile, for `armour` points worn
/// facing the floor at `depth`: the share they turn of a ghoul's light
/// blow, of a skeleton's (the blow the tile measures) and of the heaviest
/// there, that of the layer's sub-boss, or of its boss on a boss floor; and that armour never
/// turns more than [`combat::ARMOUR_CAP`] of any blow.
pub(crate) fn armour_status(armour: u32, depth: u32) -> StatusText {
    let cap = format!("{:.0}% at most", combat::ARMOUR_CAP * 100.0);
    let share = |kind| turned_percent(armour, combat::enemy_stats(kind, false, depth).damage);
    let heavy = match dungeon::floor_kind(depth) {
        dungeon::FloorKind::Boss => crate::bestiary::Rank::Boss,
        _ => crate::bestiary::Rank::SubBoss,
    };
    let heavy = crate::bestiary::reigning(heavy, depth);
    let name = match heavy {
        EnemyKind::Lord => "a lord",
        EnemyKind::TombGuardian => "a guardian",
        EnemyKind::BoneAbbot => "an abbot",
        EnemyKind::Broodmother => "a broodmother",
        EnemyKind::CaveTroll => "a troll",
        _ => "a brute",
    };
    let detail = if armour == 0 {
        "Armour worn turns a share of every blow, more of a light one than a heavy one".to_string()
    } else {
        format!(
            "Turns {}% of a ghoul's blow, {}% of a skeleton's and {}% of {name}'s",
            share(EnemyKind::Ghoul),
            share(EnemyKind::Skeleton),
            share(heavy),
        )
    };
    ("Armour".to_string(), GOLD, detail, vec![(cap, DIM_TEXT)])
}

/// What wearing the item at `place` would do to the share of an ordinary
/// blow on the floor at `depth` that the armour worn turns, counting what
/// it would take off: "Turns 31% to 35%", or "Still turns 31%" when the
/// share stays. None for items that carry no armour and change none worn,
/// and for what cannot be worn or is worn already.
pub(crate) fn armour_change(ch: &Character, place: Place, depth: u32) -> Option<(String, Color)> {
    let item = ch.inventory.get(place)?;
    let after = ch.inventory.armour_if_equipped(place)?;
    let before = ch.inventory.armour();
    if item.armour() == 0 && after == before {
        return None;
    }
    let blow = ordinary_blow(depth);
    let (from, to) = (turned_percent(before, blow), turned_percent(after, blow));
    Some(match to.cmp(&from) {
        std::cmp::Ordering::Equal => (format!("Still turns {to}%"), DIM_TEXT),
        std::cmp::Ordering::Greater => (format!("Turns {from}% to {to}%"), GOOD),
        std::cmp::Ordering::Less => (format!("Turns {from}% to {to}%"), BAD),
    })
}

/// What wearing the item at `place` would do to the light carried, counting
/// what it would take off as [`crate::items::Inventory::compare`] does: a
/// torch lights the dark where there was none, a lantern is brighter than a
/// torch, and a shield or a two-hander in place of a torch puts its light
/// out. None when the light stays as it is, and for what cannot be worn or
/// is worn already.
pub(crate) fn light_change(ch: &Character, place: Place) -> Option<(String, Color)> {
    let inv = &ch.inventory;
    let item = inv.get(place)?;
    if matches!(place, Place::Equipped(_)) {
        return None;
    }
    let slot = *item.slots().first()?;
    let comes_off = |s: Slot| {
        s == slot
            || (s == Slot::OffHand && item.two_handed())
            || (s == Slot::MainHand && slot == Slot::OffHand && inv.off_hand_blocked())
    };
    let after = Slot::ALL
        .into_iter()
        .filter(|&s| !comes_off(s))
        .filter_map(|s| inv.equipped(s)?.light())
        .chain(item.light())
        .max();
    let before = inv.light();
    match (before, after) {
        _ if after == before => None,
        (None, Some(_)) => Some(("Lights the dark".to_string(), GOOD)),
        (_, None) => Some(("No light".to_string(), BAD)),
        _ if after > before => Some(("Brighter light".to_string(), GOOD)),
        _ => Some(("Dimmer light".to_string(), BAD)),
    }
}

/// Screen pixels to a grid unit of an info tile's icon, at the design
/// size: the picture at one screen pixel to each of its own.
const INFO_ICON_U: f32 = 2.0;
/// The same for an item in a cell: two screen pixels to each of the
/// picture's.
pub(crate) const CELL_ICON_U: f32 = 4.0;

/// Experience, health, mana, stamina, armour, damage and currency. The
/// armour is given with the share it turns of an ordinary blow on the floor
/// at `depth`.
fn draw_info(ui: &mut Ui, l: &Layout, ch: &Character, depth: u32) {
    let k = l.k();
    let next = ch.xp_for_next_level().max(1);
    for (i, ((icon, label, value), r)) in info_tiles(ch).into_iter().zip(l.info).enumerate() {
        plate(ui, l, r);
        // The picture as it is, in the middle of the room kept for it.
        icons::draw(
            ui,
            icon,
            r.x + 14.0 * k,
            r.y + 12.0 * k,
            INFO_ICON_U * k,
            GOLD,
            Style::Full,
        );
        let tx = r.x + INFO_TEXT_X * k;
        l.label().draw(ui, tx, r.y + 6.0 * k, DIM_TEXT, label);
        let max_w = r.right() - tx - INFO_TEXT_PAD * k;
        let value = info_value(l.body(), &value, max_w);
        l.body().draw(ui, tx, r.y + INFO_VALUE_Y * k, BONE, &value);
        if i == ARMOUR_TILE
            && let Some(note) = armour_tile_note(l, r, &value, ch.inventory.armour(), depth)
        {
            let at = note.rect;
            l.label().draw(ui, at.x, at.y, GOLD, &note.text);
        }
        if i == 0 {
            let bar = Rect::new(tx, r.y + 40.0 * k, max_w, 3.0 * k);
            let frac = (ch.xp as f32 / next as f32).clamp(0.0, 1.0);
            ui.rect(bar.x, bar.y, bar.w, bar.h, CELL_SHADE);
            ui.rect(bar.x, bar.y, (bar.w * frac).round(), bar.h, GOLD);
        }
    }
}

/// Where a perk's sigil goes in its row of the list: beside the name,
/// which starts 16 design pixels right of `x` with its top at `ty`.
pub(crate) fn perk_mark_rect(x: f32, ty: f32, k: f32) -> Rect {
    let side = sigils::GRID * k;
    Rect::new(x - 6.0 * k, ty - k, side, side)
}

/// The perks list, two columns, styled by state, a skill's sigil framed and
/// a skill learned tagged so with its key ([`perk_list`], [`perk_texts`]);
/// under it, in the same plate, what the run's trait and the class's
/// passive do, and the enchants worn.
fn draw_perks(ui: &mut Ui, l: &Layout, ch: &Character) {
    let k = l.k();
    let gifts = gifts_over(l, ch);
    let head = l.p(32.0, 398.0);
    l.title().draw(ui, head.x, head.y, GOLD, "Perks");
    if let Some(note) = perks_note(ch) {
        let right = l.p(616.0, 0.0).x;
        l.label()
            .draw_right(ui, right, head.y + 5.0 * k, DIM_TEXT, &note);
    }
    let r = l.perks;
    plate(ui, l, r);
    draw_gifts(ui, l, &gifts);
    // What the trait and the passive leave for the perks: all of the plate
    // when there are neither.
    let area = gifts.perks;
    if ch.perks.is_empty() {
        // A new character has none yet; say so rather than leave a void.
        let c = area.center();
        let y = c.y - l.body().height() / 2.0;
        l.body().draw_centered(ui, c.x, y, FAINT, "No perks yet");
        return;
    }
    let list = perk_list_in(l, area, &perks_on_show(ch));
    let label = l.label();
    for row in &list.rows {
        let perk = &ch.perks[row.index];
        let def = training::def_of(ch, row.index);
        // The perk's sigil, as the trainer shows it: a dim silhouette
        // while it is locked; a skill's in a frame, as a key's slot.
        let m = row.mark;
        crate::trainer_ui::draw_perk_mark(ui, def.map(|d| d.sigil), perk.state, m.x, m.y, k);
        if def.is_some_and(|d| d.skill.is_some()) {
            let f = m.inset(-k);
            ui.rect_outline(f.x, f.y, f.w, f.h, k, skill_frame(perk.state));
        }
        let t = perk_texts(l, list.form, row, perk, def.and_then(|d| d.skill));
        let lt = list.form.lettering(l);
        lt.draw(ui, t.name.x, t.name.y, t.name_color, &t.text);
        if let Some((r, note, color)) = &t.note {
            label.draw(ui, r.x, r.y, *color, note);
        }
        if let Some(([tag, key], key_name)) = t.marks {
            draw_boxed(ui, label, tag, SKILL_TAG, k, (BRONZE, GOLD));
            draw_boxed(ui, label, key, key_name, k, (BRONZE, BONE));
        }
        if let Some(rule) = row.rule {
            ui.rect(rule.x, rule.y, rule.w, rule.h, CELL_SHADE);
        }
    }
    if let Some((hidden, at)) = list.more {
        let more = format!("+{hidden} more");
        l.body().draw(ui, at.x, at.y, DIM_TEXT, &more);
    }
}

/// Which of `ch`'s perks the list shows, by index: those everyone of the
/// class learns, the one learned of each pick ([`training::rival`]), and the
/// two of the first pick open to them. What is closed or out of reach is not
/// there.
fn perks_on_show(ch: &Character) -> Vec<usize> {
    let n = ch.perks.len();
    let stands = |i: usize, state: PerkState| ch.perks[i].state == state;
    let open =
        (0..n).find(|&i| stands(i, PerkState::Trainable) && training::rival(ch.class, i).is_some());
    (0..n)
        .filter(|&i| {
            let rival = training::rival(ch.class, i);
            stands(i, PerkState::Trained)
                || rival.is_none()
                || open.is_some_and(|o| i == o || rival == Some(o))
        })
        .collect()
}

/// What the perks' heading says at its right: how many can be learned, a
/// pick counted once; or, with all the others learned, when the next pick
/// comes.
fn perks_note(ch: &Character) -> Option<String> {
    let at = |i: usize| ch.perks[i].state;
    let ready = (0..ch.perks.len())
        .filter(|&i| at(i) == PerkState::Trainable)
        .filter(|&i| training::rival(ch.class, i).is_none_or(|r| r > i))
        .count();
    if ready > 0 {
        return Some(format!("{ready} ready to train in town"));
    }
    let next = (0..ch.perks.len()).find(|&i| matches!(at(i), PerkState::Locked(_)))?;
    training::rival(ch.class, next)?;
    match at(next) {
        PerkState::Locked(level) => Some(format!("Next pick at level {level}")),
        _ => None,
    }
}

/// The frame round a skill's sigil on the sheet, in each state: as the
/// trainer frames its wells.
fn skill_frame(state: PerkState) -> Color {
    match state {
        PerkState::Trained => BRONZE,
        PerkState::Trainable => GOLD,
        PerkState::Locked(_) | PerkState::Closed => CELL_EDGE,
    }
}

/// One way of standing the perks list in the room the plate leaves it,
/// at the design size: the step from row to row, how far into its row the
/// words and the sigil sit, and whether the words are in the labels'
/// lettering rather than the names' own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PerkForm {
    pub pitch: f32,
    pub text: f32,
    pub mark: f32,
    pub compact: bool,
}

/// From the roomiest to the tightest: the list takes the first that shows
/// all there are to show, two columns of them, under what the trait, the
/// passive and the enchants worn need.
const PERK_FORMS: [PerkForm; 3] = [
    PerkForm {
        pitch: PERK_ROW,
        text: 5.0,
        mark: 4.0,
        compact: false,
    },
    PerkForm {
        pitch: 22.0,
        text: 3.0,
        mark: 2.0,
        compact: false,
    },
    PerkForm {
        pitch: PERK_ROW_TIGHT,
        text: 5.0,
        mark: 1.0,
        compact: true,
    },
];

impl PerkForm {
    /// The lettering of the perks' names.
    pub(crate) fn lettering(self, l: &Layout) -> Lettering {
        if self.compact { l.label() } else { l.body() }
    }

    /// From a row's top to the bottom of all it draws, on screen.
    fn depth(self, l: &Layout) -> f32 {
        let k = l.k();
        (self.text * k + self.lettering(l).height()).max((self.mark + sigils::GRID) * k)
    }

    /// Over and under the letters of a skill's tag and key, at the design
    /// size: a pixel less in the tightest rows.
    fn box_pad(self) -> f32 {
        if self.compact { 1.0 } else { 2.0 }
    }

    /// From the top of a name to the top of the small words beside it.
    fn note_drop(self, l: &Layout) -> f32 {
        if self.compact { 0.0 } else { 5.0 * l.k() }
    }
}

/// One perk on show in the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PerkRow {
    /// Which of the character's perks.
    pub index: usize,
    /// All the row draws on, for the mouse.
    pub rect: Rect,
    /// Where its sigil goes.
    pub mark: Rect,
    /// Where its name starts, and how far its words may run.
    pub text_x: f32,
    pub text_y: f32,
    pub right: f32,
    /// The thin rule under it, if another follows in its column.
    pub rule: Option<Rect>,
}

/// The perks list placed in its room.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PerkList {
    pub form: PerkForm,
    pub rows: Vec<PerkRow>,
    /// How many there was no room for, and where "+N more" goes.
    pub more: Option<(usize, Vec2)>,
}

/// `ch`'s perks list as the sheet lays it out, under the trait, the
/// passive and the enchants worn.
pub(crate) fn perk_list(l: &Layout, ch: &Character) -> PerkList {
    perk_list_in(l, gifts_over(l, ch).perks, &perks_on_show(ch))
}

/// The trait, the passive and the enchants worn of `ch`, laid out so that
/// the perks on show keep the rows they need, if there is any way to.
fn gifts_over(l: &Layout, ch: &Character) -> GiftsLayout {
    let rows = perks_on_show(ch).len().div_ceil(2).max(PERK_ROWS_KEPT);
    gifts_layout_with(l, &gifts(ch), &enchants::worn(&ch.inventory), rows)
}

/// The perks `on`, by index, laid out in `area`, the top of the perks plate:
/// two columns, the left filled first, in the roomiest form that shows them
/// all; if none does, as many as the tightest shows, the first of them left
/// out, and "+N more".
fn perk_list_in(l: &Layout, area: Rect, on: &[usize]) -> PerkList {
    let k = l.k();
    let n = on.len();
    let r = l.perks;
    let need = n.div_ceil(2).max(1);
    let top = 6.0 * k;
    let fits = |f: &PerkForm| top + (need - 1) as f32 * f.pitch * k + f.depth(l) < area.h;
    let (form, rows) = match PERK_FORMS.iter().find(|f| fits(f)) {
        Some(f) => (*f, need),
        None => {
            let f = PERK_FORMS[PERK_FORMS.len() - 1];
            let rows = ((area.h - top - f.depth(l)) / (f.pitch * k)).floor() + 1.0;
            (f, rows.max(1.0) as usize)
        }
    };
    let pitch = form.pitch * k;
    let col_w = r.w / 2.0;
    let capacity = rows * 2;
    let shown = if n > capacity { capacity - 1 } else { n };
    // Fill the left column first, so a short list reads top to bottom.
    let per_col = shown.div_ceil(2).max(1).min(rows);
    let reach_top = form.text.min(form.mark) * k - k;
    let reach = form.depth(l) + k - reach_top;
    let rows = (0..shown)
        .map(|i| {
            let (col, row) = (i / per_col, i % per_col);
            let left = r.x + col as f32 * col_w;
            let x = left + 12.0 * k;
            let y = area.y + top + row as f32 * pitch;
            let right = left + col_w - 12.0 * k;
            let side = sigils::GRID * k;
            let rule = (row + 1 < per_col && i + 1 < shown)
                .then(|| Rect::new(x, y + pitch - k, right - x, k));
            PerkRow {
                index: on[n - shown + i],
                rect: Rect::new(left + 4.0 * k, y + reach_top, col_w - 8.0 * k, reach),
                mark: Rect::new(x - 6.0 * k, y + form.mark * k, side, side),
                text_x: x + 16.0 * k,
                text_y: y + form.text * k,
                right,
                rule,
            }
        })
        .collect();
    let more = (shown < n).then(|| {
        let y = area.y + top + (per_col.max(1) - 1) as f32 * pitch + form.text * k;
        (n - shown, Vec2::new(r.x + col_w + 28.0 * k, y))
    });
    PerkList { form, rows, more }
}

/// The perk the mouse is over at `pos` on `ch`'s sheet, by index.
pub(crate) fn perk_at(l: &Layout, ch: &Character, pos: Vec2) -> Option<usize> {
    perk_list(l, ch)
        .rows
        .iter()
        .find(|r| r.rect.contains(pos))
        .map(|r| r.index)
}

/// The words of one perk's row, placed: its name, then at the right the
/// note on where it stands ("Train in town", "Lv 7") or, for a skill
/// learned, its tag and the key it is on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PerkTexts {
    pub name: Rect,
    pub text: String,
    pub name_color: Color,
    pub note: Option<(Rect, String, Color)>,
    pub marks: Option<([Rect; 2], &'static str)>,
}

/// Lays out the words of `row`, for `perk`, which is `skill` if it is one,
/// in `form`.
pub(crate) fn perk_texts(
    l: &Layout,
    form: PerkForm,
    row: &PerkRow,
    perk: &Perk,
    skill: Option<Skill>,
) -> PerkTexts {
    let k = l.k();
    let (lt, label) = (form.lettering(l), l.label());
    let note_y = row.text_y + form.note_drop(l);
    let (name_color, note, note_color) = match perk.state {
        PerkState::Trained => (BONE, String::new(), DIM_TEXT),
        PerkState::Trainable => (GOLD, "Train in town".to_string(), GOLD),
        PerkState::Locked(lv) => (FAINT, format!("Lv {lv}"), FAINT),
        PerkState::Closed => (FAINT, "Closed".to_string(), FAINT),
    };
    let mut used = 0.0;
    let mut note_out = None;
    let mut marks = None;
    match skill.filter(|_| perk.state == PerkState::Trained) {
        Some(skill) => {
            let pad = form.box_pad();
            let key_name = KEY_NAMES[skill.def().slot];
            let y = note_y - pad * k;
            let key_w = boxed_rect(label, key_name, 0.0, 0.0, k, pad).w;
            let key = boxed_rect(label, key_name, row.right - key_w, y, k, pad);
            let tag_w = boxed_rect(label, SKILL_TAG, 0.0, 0.0, k, pad).w;
            let tag_x = key.x - KEY_GAP * k - tag_w;
            let tag = boxed_rect(label, SKILL_TAG, tag_x, y, k, pad);
            used = row.right - tag.x + 8.0 * k;
            marks = Some(([tag, key], key_name));
        }
        None if !note.is_empty() => {
            let w = label.width(&note);
            used = w + 8.0 * k;
            let r = Rect::new(row.right - w, note_y, w, label.height());
            note_out = Some((r, note, note_color));
        }
        None => {}
    }
    let text = lt.fit(&perk.name, (row.right - row.text_x - used).max(0.0));
    let name = Rect::new(row.text_x, row.text_y, lt.width(&text), lt.height());
    PerkTexts {
        name,
        text,
        name_color,
        note: note_out,
        marks,
    }
}

/// What the status bar says about perk `i` of `ch`'s: its name, what it
/// does and where it stands; a skill says so, and its key, and after what
/// it does what it costs, waits (as `ch`'s Wisdom has it) and needs.
pub(crate) fn perk_status(ch: &Character, i: usize) -> StatusText {
    let Some(perk) = ch.perks.get(i) else {
        return ("Perks".to_string(), DIM_TEXT, String::new(), Vec::new());
    };
    let (color, state) = match perk.state {
        PerkState::Trained => (BONE, ("Learned".to_string(), DIM_TEXT)),
        PerkState::Trainable => (GOLD, ("Train in town".to_string(), GOLD)),
        PerkState::Locked(lv) => (FAINT, (format!("Locked until level {lv}"), FAINT)),
        PerkState::Closed => (FAINT, ("You chose the other".to_string(), FAINT)),
    };
    let mut tags = Vec::new();
    let detail = match training::def_of(ch, i) {
        Some(def) => match def.skill {
            Some(skill) => {
                tags.push((key_tag(skill), GOLD));
                let facts = skill_facts(skill, skill_wait(skill, ch), false);
                format!("{}   {}", def.description, facts.join(", "))
            }
            None => def.description.to_string(),
        },
        None => String::new(),
    };
    tags.push(state);
    (perk.name.clone(), color, detail, tags)
}

/// Height of one row of the perks list, at the design size.
const PERK_ROW: f32 = 26.0;
/// The tightest step from one row of the perks list to the next, at the
/// design size, for when the trait, the passive and the enchants worn leave
/// them little room: their names then in the labels' lettering.
const PERK_ROW_TIGHT: f32 = 18.0;
/// Room under the trait and passive, to the bottom of the perks plate, at
/// the design size.
const GIFT_PAD: f32 = 6.0;
/// Air under the rule between the perks and the trait and passive, at the
/// design size.
const GIFT_RULE_GAP: f32 = 6.0;
/// Air between the trait and the passive, at the design size.
const GIFT_GAP: f32 = 8.0;
/// Air under a trait's or passive's name before its description, at the
/// design size.
const GIFT_NAME_GAP: f32 = 3.0;
/// From the top of one line of a description to the next, beyond the
/// lettering's own height, at the design size.
const GIFT_LEADING: f32 = 2.0;
/// The most lines a description, or what a trait costs, is given before
/// it is cut short.
const GIFT_MAX_LINES: usize = 3;

/// What the sheet says of something given for nothing: the run's trait, or
/// the class's passive.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Gift {
    /// "Trait" or "Passive".
    pub kind: &'static str,
    pub name: &'static str,
    /// What it gives.
    pub gives: &'static str,
    /// What it costs, set apart in blood.
    pub costs: Option<&'static str>,
    /// What a trait that keeps a count stands at now ([`trait_standing`]).
    pub standing: Option<String>,
    /// The picture that stands for it, if it has one.
    pub sigil: Option<Sigil>,
}

/// What the character was given for nothing: the run's trait first, then
/// the class's passive. Empty for a character with neither.
pub(crate) fn gifts(ch: &Character) -> Vec<Gift> {
    let mut gifts = Vec::new();
    if let Some(t) = ch.run_trait {
        gifts.push(Gift {
            kind: "Trait",
            name: t.name(),
            gives: t.gives(),
            costs: t.costs(),
            standing: trait_standing(ch),
            sigil: Some(t.def().sigil),
        });
    }
    if let Some(p) = traits::passive(ch.class) {
        gifts.push(Gift {
            kind: "Passive",
            name: p.name,
            gives: p.description,
            costs: None,
            standing: crate::mastery::standing(ch),
            sigil: Some(p.sigil),
        });
    }
    gifts
}

/// What the character's trait, if it keeps a count, stands at now: "Rage 90
/// of 150" (and what still burns of rage loosed), "7 kills stacked",
/// "Surges 7 of 20". None for a trait that keeps no count, for no trait,
/// and for a trait that is not their class's.
pub(crate) fn trait_standing(ch: &Character) -> Option<String> {
    let t = ch.run_trait.filter(|t| t.class() == ch.class)?;
    let state = &ch.trait_state;
    let whole = |v: f32| v.max(0.0).round() as u32;
    match t {
        Trait::Bloodinfused => {
            let max = whole(traits::RAGE_MAX);
            let stored = format!("Rage {} of {max}", whole(state.rage));
            Some(if state.frenzy > 0.0 {
                format!("{stored}, {} burning", whole(state.frenzy).max(1))
            } else {
                stored
            })
        }
        Trait::Alexithymia => {
            let n = state.stacks;
            let s = if n == 1 { "" } else { "s" };
            Some(format!("{n} kill{s} stacked"))
        }
        Trait::Powersurge => Some(format!(
            "Surges {} of {}",
            state.surges.min(traits::SURGE_CAP),
            traits::SURGE_CAP
        )),
        Trait::Ironfist => Some(format!(
            "Floors {} of {}",
            state.floors.min(traits::IRON_CAP),
            traits::IRON_CAP
        )),
        Trait::BigGameHunter
        | Trait::Believer
        | Trait::MastersDisciple
        | Trait::WellDisciplined
        | Trait::SpellSpecialization
        | Trait::Gravelord
        | Trait::Captain
        | Trait::Barter
        | Trait::Thief => None,
        Trait::Parrrley => Some(
            if state.reload > 0.0 {
                "Reloading"
            } else {
                "Loaded"
            }
            .to_string(),
        ),
    }
}

/// `text` broken at spaces into lines at most `room` pixels wide in `lt`,
/// at most `max` of them: the last is cut short with ".." if the text goes
/// on past it. Wide gaps, which keep facts apart, stay as they are within a
/// line.
pub(crate) fn wrap_text(lt: Lettering, text: &str, room: f32, max: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        if lines.len() + 1 >= max {
            lines.push(lt.fit(rest, room));
            break;
        }
        // Where a word ends: a line may stop there.
        let mut ends = rest
            .match_indices(' ')
            .map(|(i, _)| i)
            .filter(|&i| !rest[..i].ends_with(' '))
            .chain([rest.len()]);
        let first = ends.next().unwrap_or(rest.len());
        let end = ends
            .take_while(|&i| lt.width(&rest[..i]) <= room)
            .last()
            .unwrap_or(first);
        lines.push(lt.fit(&rest[..end], room));
        rest = rest[end..].trim_start();
    }
    lines
}

/// One piece of text of the trait and passive, placed: where it goes, in
/// what lettering and colour.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GiftText {
    pub rect: Rect,
    pub text: String,
    pub lettering: Lettering,
    pub color: Color,
}

/// One trait or passive, placed: its sigil and its text (the name, what
/// it is and what it stands at on the right, then what it gives and costs).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlacedGift {
    /// Where its sigil goes: in line with the perks' own.
    pub marker: Rect,
    pub sigil: Option<Sigil>,
    pub texts: Vec<GiftText>,
    /// Everything it draws on.
    pub bounds: Rect,
}

/// The enchants worn, placed under the trait and passive: a glint where
/// the sigils go, then each enchant's name and total, strongest first, as
/// many lines as the plate can spare, and how many more there are.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlacedEnchants {
    /// Where the glint goes: in the sigils' column.
    pub marker: Rect,
    pub texts: Vec<GiftText>,
    /// Everything it draws on.
    pub bounds: Rect,
    /// How many enchants are named, of how many worn.
    pub shown: usize,
    pub worn: usize,
}

/// Where the trait and passive go in the perks plate, and what that leaves
/// for the perks.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GiftsLayout {
    /// The part of the plate left for the perks: all of it when there is
    /// nothing given and nothing worn.
    pub perks: Rect,
    /// The rule between the perks and the rest, if there is a rest.
    pub rule: Option<Rect>,
    pub gifts: Vec<PlacedGift>,
    /// The enchants worn, if any are.
    pub enchants: Option<PlacedEnchants>,
}

/// The most lines the enchants worn are given on the sheet, however much
/// room the plate has: the perks keep the rest.
const ENCHANT_MAX_LINES: usize = 3;
/// Air between one enchant and the next on a line of the sheet, at the
/// design size: two spaces' worth, so a name and its total read as one.
const ENCHANT_CHIP_GAP: f32 = 14.0;
/// The tightest rows the perks must keep of the plate, with the air over
/// them (two of the roomiest), so the six perks and skills everyone of a
/// class learns still show.
const PERK_ROWS_KEPT: usize = 3;

/// An enchant's total as the sheet shows it, in its own unit: "15%", "+3".
pub(crate) fn worn_value(e: &Enchantment) -> String {
    match e.kind.unit() {
        Unit::Percent => format!("{}%", e.power),
        Unit::Points => format!("+{}", e.power),
    }
}

/// The enchants in `worn`, strongest first: by their total against the
/// most one piece can carry of them, so a cap reached leads. Ties keep
/// [`enchants::Enchant::ALL`]'s order.
pub(crate) fn strongest_first(worn: &Worn) -> Vec<Enchantment> {
    let mut all: Vec<Enchantment> = worn.iter().collect();
    let strength = |e: &Enchantment| e.power as f32 / e.kind.range().1.max(1) as f32;
    all.sort_by(|a, b| strength(b).total_cmp(&strength(a)));
    all
}

/// Lays `gifts` out along the bottom of the perks plate, one under the
/// other across its width, and leaves the rest of the plate to the perks.
pub(crate) fn gifts_layout(l: &Layout, gifts: &[Gift]) -> GiftsLayout {
    gifts_layout_with(l, gifts, &Worn::NONE, PERK_ROWS_KEPT)
}

/// [`gifts_layout`] with the enchants in `worn` under the trait and the
/// passive, on as many lines as the perks can spare of `rows` of theirs (at
/// least one, at most [`ENCHANT_MAX_LINES`]).
pub(crate) fn gifts_layout_with(
    l: &Layout,
    gifts: &[Gift],
    worn: &Worn,
    rows: usize,
) -> GiftsLayout {
    let r = l.perks;
    if gifts.is_empty() && worn.is_empty() {
        return GiftsLayout {
            perks: r,
            rule: None,
            gifts: Vec::new(),
            enchants: None,
        };
    }
    let k = l.k();
    let (body, small, label) = (l.body(), l.small(), l.label());
    // As the perks: a sigil, then the text a little in.
    let x = r.x + 12.0 * k;
    let right = r.right() - 12.0 * k;
    let text_x = x + 16.0 * k;
    let room = right - text_x;
    let step = small.height() + GIFT_LEADING * k;

    // Laid out from a top of 0 first, then moved down into place.
    let mut placed = Vec::new();
    let mut y = 0.0;
    for (i, gift) in gifts.iter().enumerate() {
        if i > 0 {
            y += GIFT_GAP * k;
        }
        let top = y;
        let mut texts = Vec::new();
        let mut text = |rect: Rect, text: String, lettering: Lettering, color: Color| {
            texts.push(GiftText {
                rect,
                text,
                lettering,
                color,
            })
        };
        // On the right of the name, small: what it is, and before that
        // what it stands at.
        let note_y = y + (body.height() - label.height()) / 2.0;
        let kind_w = label.width(gift.kind);
        let kind = Rect::new(right - kind_w, note_y, kind_w, label.height());
        let mut name_right = kind.x - 12.0 * k;
        text(kind, gift.kind.to_string(), label, DIM_TEXT);
        if let Some(standing) = &gift.standing {
            let standing = label.fit(standing, room * 0.45);
            let w = label.width(&standing);
            let at = Rect::new(name_right - w, note_y, w, label.height());
            name_right = at.x - 12.0 * k;
            text(at, standing, label, GOLD);
        }
        let name = body.fit(gift.name, name_right - text_x);
        let name_rect = Rect::new(text_x, y, body.width(&name), body.height());
        text(name_rect, name, body, BONE);
        y += body.height() + GIFT_NAME_GAP * k;
        let paragraphs = [(Some(gift.gives), DIM_TEXT), (gift.costs, BLOOD_BRIGHT)];
        for (paragraph, color) in paragraphs {
            let Some(paragraph) = paragraph else { continue };
            for line in wrap_text(small, paragraph, room, GIFT_MAX_LINES) {
                let rect = Rect::new(text_x, y, small.width(&line), small.height());
                text(rect, line, small, color);
                y += step;
            }
        }
        // The last line needs no leading under it.
        y -= GIFT_LEADING * k;
        let marker = perk_mark_rect(x, top, k);
        let bounds = Rect::new(marker.x, marker.y, right - marker.x, y - marker.y);
        placed.push(PlacedGift {
            marker,
            sigil: gift.sigil,
            texts,
            bounds,
        });
    }

    // The enchants worn, under the rest, on what the perks can spare.
    let mut enchants = None;
    if !worn.is_empty() {
        if !placed.is_empty() {
            y += GIFT_GAP * k;
        }
        let keep = 6.0 + rows as f32 * PERK_ROW_TIGHT;
        let spare = r.h - GIFT_PAD * k - (GIFT_RULE_GAP + 1.0) * k - keep * k - y;
        let lines =
            (((spare + GIFT_LEADING * k) / step).floor().max(1.0) as usize).min(ENCHANT_MAX_LINES);
        let block = enchants_block(l, worn, x, right, y, lines);
        y = block.bounds.bottom();
        enchants = Some(block);
    }

    // Down into place, against the bottom of the plate; the perks keep what
    // is over the rule.
    let shift = r.bottom() - GIFT_PAD * k - y;
    let moved = |m: Rect| Rect::new(m.x, m.y + shift, m.w, m.h);
    for gift in &mut placed {
        gift.marker = moved(gift.marker);
        gift.bounds = moved(gift.bounds);
        for t in &mut gift.texts {
            t.rect = moved(t.rect);
        }
    }
    if let Some(block) = &mut enchants {
        block.marker = moved(block.marker);
        block.bounds = moved(block.bounds);
        for t in &mut block.texts {
            t.rect = moved(t.rect);
        }
    }
    let rule = Rect::new(x, shift - (GIFT_RULE_GAP + 1.0) * k, right - x, k);
    GiftsLayout {
        perks: Rect::new(r.x, r.y, r.w, rule.y - r.y),
        rule: Some(rule),
        gifts: placed,
        enchants,
    }
}

/// The enchants in `worn` laid out from a top of `top`, between the sigils'
/// column at `x` and `right`, on at most `lines` lines of the small
/// lettering: what they are on the right of the first, as the trait's is,
/// then each one's name and total, strongest first, and "+N more" for those
/// there is no room for.
fn enchants_block(
    l: &Layout,
    worn: &Worn,
    x: f32,
    right: f32,
    top: f32,
    lines: usize,
) -> PlacedEnchants {
    let k = l.k();
    let (small, label) = (l.small(), l.label());
    let text_x = x + 16.0 * k;
    let step = small.height() + GIFT_LEADING * k;
    let gap = ENCHANT_CHIP_GAP * k;
    // As wide as a space between letters, and the space's own gaps.
    let space = small.width("A A") - 2.0 * small.width("A");
    let all = strongest_first(worn);

    let kind = "Enchants";
    let kind_w = label.width(kind);
    let kind_rect = Rect::new(right - kind_w, top, kind_w, label.height());
    let line_end = |line: usize| {
        if line == 0 {
            kind_rect.x - 12.0 * k
        } else {
            right
        }
    };
    let chip_w = |e: &Enchantment| small.width(e.kind.name()) + space + small.width(&worn_value(e));

    // Each one named takes the line it fits on: (line, left edge).
    let mut placed: Vec<(usize, f32)> = Vec::new();
    let (mut line, mut at) = (0, text_x);
    for e in &all {
        let w = chip_w(e);
        if at + w > line_end(line) {
            if line + 1 >= lines {
                break;
            }
            (line, at) = (line + 1, text_x);
        }
        placed.push((line, at));
        at += w + gap;
    }
    // What is left over is counted at the end of the last line, making room
    // for it by naming fewer if it must.
    let mut more = None;
    if placed.len() < all.len() {
        loop {
            let text = format!("+{} more", all.len() - placed.len());
            let (line, at) = match placed.last() {
                Some(&(line, at)) => (line, at + chip_w(&all[placed.len() - 1]) + gap),
                None => (0, text_x),
            };
            if at + small.width(&text) <= line_end(line) || placed.is_empty() {
                more = Some((text, line, at));
                break;
            }
            placed.pop();
        }
    }

    let mut texts = vec![GiftText {
        rect: kind_rect,
        text: kind.to_string(),
        lettering: label,
        color: DIM_TEXT,
    }];
    let mut put = |text: String, at: f32, line: usize, color: Color| {
        let rect = Rect::new(
            at,
            top + line as f32 * step,
            small.width(&text),
            small.height(),
        );
        texts.push(GiftText {
            rect,
            text,
            lettering: small,
            color,
        });
    };
    for (e, &(line, at)) in all.iter().zip(&placed) {
        let name = e.kind.name();
        put(name.to_string(), at, line, ENCHANT);
        let value_x = at + small.width(name) + space;
        put(worn_value(e), value_x, line, ENCHANT_TEXT);
    }
    let last_line = match &more {
        Some((text, line, at)) => {
            put(text.clone(), *at, *line, DIM_TEXT);
            *line
        }
        None => placed.last().map_or(0, |&(line, _)| line),
    };

    // The glint stands in the sigils' column, its middle level with the
    // first line's.
    let side = 5.0 * GLINT_PX * k;
    let marker = Rect::new(
        x - 3.0 * k,
        (top + (small.height() - side) / 2.0).round(),
        side,
        side,
    );
    let bottom = (top + (last_line + 1) as f32 * step - GIFT_LEADING * k).max(marker.bottom());
    let bounds = Rect::new(marker.x, marker.y, right - marker.x, bottom - marker.y);
    PlacedEnchants {
        marker,
        texts,
        bounds,
        shown: placed.len(),
        worn: all.len(),
    }
}

/// The trait and passive under the perks, as [`gifts_layout`] places them:
/// a rule over them, and each with its sigil (a small brass diamond for
/// one that has none).
fn draw_gifts(ui: &mut Ui, l: &Layout, layout: &GiftsLayout) {
    let k = l.k();
    if let Some(rule) = layout.rule {
        ui.rect(rule.x, rule.y, rule.w, rule.h, CELL_SHADE);
    }
    for gift in &layout.gifts {
        let m = gift.marker;
        match gift.sigil {
            Some(sigil) => sigils::draw(ui, sigil, m.x, m.y, k, Style::Full),
            None => {
                let d = m.inset(4.0 * k);
                ui.rect(d.x + 2.0 * k, d.y, 4.0 * k, d.h, GOLD);
                ui.rect(d.x, d.y + 2.0 * k, d.w, 4.0 * k, GOLD);
            }
        }
        for t in &gift.texts {
            t.lettering.draw(ui, t.rect.x, t.rect.y, t.color, &t.text);
        }
    }
    if let Some(block) = &layout.enchants {
        draw_glint(ui, block.marker.x, block.marker.y, GLINT_PX * k);
        for t in &block.texts {
            t.lettering.draw(ui, t.rect.x, t.rect.y, t.color, &t.text);
        }
    }
}

/// Screen pixels to each of the glint's own, at the design size: an item
/// icon's in a cell, so it is drawn in the same pixels.
const GLINT_PX: f32 = CELL_ICON_U / 2.0;

/// The mark of an enchant: a small four-pointed glint in verdigris with a
/// pale heart, five of its pixels across with its top-left at (`x`, `y`),
/// `px` screen pixels to each, outlined in soot as the item icons are.
pub(crate) fn draw_glint(ui: &mut Ui, x: f32, y: f32, px: f32) {
    // The outline: the cross grown by a pixel all round.
    ui.rect(x + px, y, 3.0 * px, 5.0 * px, SOOT);
    ui.rect(x, y + px, 5.0 * px, 3.0 * px, SOOT);
    ui.rect(x + 2.0 * px, y + px, px, 3.0 * px, ENCHANT);
    ui.rect(x + px, y + 2.0 * px, 3.0 * px, px, ENCHANT);
    ui.rect(x + 2.0 * px, y + 2.0 * px, px, px, ENCHANT_LIT);
}

/// The glint an enchanted item's cell carries in its top-left corner, so
/// enchanted loot reads at a glance without a look at its card: the corner
/// a weapon laid on the slant leaves empty, inside the rarity border.
pub(crate) fn draw_enchant_mark(ui: &mut Ui, cell: Rect, k: f32) {
    let r = enchant_mark_rect(cell, k);
    draw_glint(ui, r.x, r.y, GLINT_PX * k);
}

/// Where [`draw_enchant_mark`] draws in `cell`.
pub(crate) fn enchant_mark_rect(cell: Rect, k: f32) -> Rect {
    let side = 5.0 * GLINT_PX * k;
    Rect::new(cell.x + 3.0 * k, cell.y + 3.0 * k, side, side)
}

/// The paper doll on its leather, for the equipment cells to lie over. The
/// cell chosen has a frame of its own, so nothing is marked here.
fn draw_doll(ui: &mut Ui, l: &Layout) {
    plate(ui, l, l.doll);
    doll::draw(ui, l.r(DOLL_PICTURE));
}

/// How much of the well of an empty equipment cell there is on the doll:
/// enough for the glyph in it to be read, little enough for the body behind
/// to go on through it.
const SHEER_WELL: f32 = 0.6;

/// The slot at `place` if it is one nothing is worn in, through which the
/// doll is seen. One whose item is picked up is not: it is still taken.
fn bare_slot(ch: &Character, place: Place) -> Option<Slot> {
    match place {
        Place::Equipped(slot) if ch.inventory.equipped(slot).is_none() => Some(slot),
        _ => None,
    }
}

/// An empty equipment cell over the doll: as [`draw_cell`]'s, but with the
/// doll showing through the well. Its glyph is paler than one in a solid
/// well, over a shadow of itself, so that it is read on cloth and leather
/// alike.
fn draw_bare_slot(ui: &mut Ui, l: &Layout, ch: &Character, slot: Slot, r: Rect) {
    let k = l.k();
    let tint = Color::rgb8(255, 255, 255).with_alpha(SHEER_WELL);
    trim::laid(ui, panels::WELL, r, k, tint, true);
    // A two-hander reaches into the off hand: show it there, as the glyph.
    let reaching = (slot == Slot::OffHand && ch.inventory.off_hand_blocked())
        .then(|| ch.inventory.equipped(Slot::MainHand))
        .flatten();
    let icon = reaching.map_or(icons::slot_icon(slot), icons::item_icon);
    let under = Rect::new(r.x + k, r.y + k, r.w, r.h);
    for (r, color) in [(under, SOOT.with_alpha(0.8)), (r, FAINT)] {
        draw_icon_in(ui, l, r, icon, color, Style::Mono(color));
    }
}

/// Section labels and backing plates: "Pack" with the free count, "Belt".
fn draw_cell_labels(ui: &mut Ui, l: &Layout, ch: &Character) {
    let k = l.k();
    let first = l.pack[0];
    let last = l.pack[PACK_COLS - 1];
    let y = first.y - 26.0 * k;
    l.title().draw(ui, first.x - 4.0 * k, y, GOLD, "Pack");
    let free = ch.inventory.free_backpack_cells();
    let note = format!("{free} of {BACKPACK_SIZE} free");
    let color = if free == 0 { BAD } else { DIM_TEXT };
    l.label()
        .draw_right(ui, last.right() + 4.0 * k, y + 5.0 * k, color, &note);
    let pack_plate = Rect::new(
        first.x - 8.0 * k,
        first.y - 8.0 * k,
        last.right() - first.x + 16.0 * k,
        l.pack[BACKPACK_SIZE - 1].bottom() - first.y + 16.0 * k,
    );
    plate(ui, l, pack_plate);

    let b0 = l.belt[0];
    let b1 = l.belt[BELT_SIZE - 1];
    l.title().draw(ui, b0.x, b0.y - 26.0 * k, GOLD, "Belt");
    let note = format!("Keys 1-{BELT_SIZE} in play");
    l.label()
        .draw_right(ui, b1.right(), b0.y - 21.0 * k, DIM_TEXT, &note);
    let belt_plate = Rect::new(
        b0.x - 6.0 * k,
        b0.y - 6.0 * k,
        b1.right() - b0.x + 12.0 * k,
        b0.h + 12.0 * k,
    );
    plate(ui, l, belt_plate);
}

/// An item's icon centred in `r`.
pub(crate) fn draw_item_icon(ui: &mut Ui, l: &Layout, r: Rect, item: &Item, style: Style) {
    draw_icon_in(
        ui,
        l,
        r,
        icons::item_icon(item),
        rarity_color(item.rarity),
        style,
    );
}

/// `item` in a sunken well filling `r`, rimmed in its rarity's colour with
/// a faint pool of the same behind it.
pub(crate) fn draw_item_well(ui: &mut Ui, l: &Layout, r: Rect, item: &Item) {
    let k = l.k();
    let rc = rarity_color(item.rarity);
    trim::well(ui, r, k);
    trim::pool(ui, r, rc.with_alpha(0.13));
    draw_item_icon(ui, l, r, item, Style::Full);
    trim::rim(ui, r, k, rc);
}

/// `icon` centred in `r` at the cell icon size.
pub(crate) fn draw_icon_in(
    ui: &mut Ui,
    l: &Layout,
    r: Rect,
    icon: Icon,
    accent: Color,
    style: Style,
) {
    let u = CELL_ICON_U * l.k();
    let size = icons::GRID * u;
    let x = (r.x + (r.w - size) / 2.0).round();
    let y = (r.y + (r.h - size) / 2.0).round();
    icons::draw(ui, icon, x, y, u, accent, style);
}

/// One item cell: a sunken well, the item's icon and a rarity border, or a
/// faint glyph of what belongs there. `ghost` dims the item (it is held).
pub(crate) fn draw_cell(
    ui: &mut Ui,
    l: &Layout,
    ch: &Character,
    place: Place,
    r: Rect,
    ghost: bool,
) {
    let k = l.k();
    trim::well(ui, r, k);
    let blocked = place == Place::Equipped(Slot::OffHand) && ch.inventory.off_hand_blocked();
    match ch.inventory.get(place) {
        Some(item) if !ghost => {
            draw_item_well(ui, l, r, item);
            if !item.enchants.is_empty() {
                draw_enchant_mark(ui, r, k);
            }
        }
        Some(item) => {
            draw_item_icon(ui, l, r, item, Style::Mono(GHOST));
        }
        None if blocked => {
            // The two-hander reaches into the off hand: show it ghosted.
            if let Some(weapon) = ch.inventory.equipped(Slot::MainHand) {
                draw_item_icon(ui, l, r, weapon, Style::Mono(GHOST));
            }
        }
        None => {
            if let Place::Equipped(slot) = place {
                draw_icon_in(ui, l, r, icons::slot_icon(slot), GLYPH, Style::Mono(GLYPH));
            }
        }
    }
}

/// Width of an item's card, at the design size: room inside its padding for
/// the longest line an enchant's description or a fact runs to (40 letters,
/// [`enchants::Enchant::describe`], [`item_facts::facts`]) in the small
/// lettering.
const CARD_W: f32 = 304.0;
/// Padding inside the card, at the design size.
const CARD_PAD: f32 = 10.0;
/// Air between the card and the cell it describes, at the design size.
const CARD_OFFSET: f32 = 10.0;
/// Air the card keeps from the edge of what holds it, at the design size:
/// more than its shadow reaches.
const CARD_MARGIN: f32 = 10.0;
/// Air under the item's name, and round the rules between the card's parts,
/// at the design size.
const CARD_GAP: f32 = 4.0;
const CARD_RULE_GAP: f32 = 6.0;
/// Air between one enchant and the next on the card, at the design size.
const CARD_ENCHANT_GAP: f32 = 6.0;
/// Air between two changes side by side on the card, at the design size.
const CARD_RUN_GAP: f32 = 12.0;
/// The most lines a fact, or what an enchant does, is given on the card
/// before it is cut short.
const CARD_MAX_LINES: usize = 2;
/// The most lines an item's name is given: enough that the longest name the
/// smith gives ([`crate::loot::NAME_MAX`]) is never cut.
const CARD_NAME_LINES: usize = 3;

/// A card, placed: a leather plate beside the cell it is about, the rules
/// between its parts, and its text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ItemCard {
    pub rect: Rect,
    pub rules: Vec<Rect>,
    pub texts: Vec<GiftText>,
}

/// A card being laid out from the top down, its top-left at (0, 0) until
/// [`CardDraft::place`] puts it beside its cell.
struct CardDraft {
    k: f32,
    w: f32,
    /// The foot of the last line put down.
    y: f32,
    rules: Vec<Rect>,
    texts: Vec<GiftText>,
}

impl CardDraft {
    /// An empty card `w` pixels wide, at pixel scale `k`.
    fn new(w: f32, k: f32) -> Self {
        Self {
            k,
            w,
            y: CARD_PAD * k,
            rules: Vec::new(),
            texts: Vec::new(),
        }
    }

    /// The width between the paddings.
    fn room(&self) -> f32 {
        self.w - 2.0 * CARD_PAD * self.k
    }

    /// `text` under what is there, `gap` (at the design size) below it, on
    /// at most `max` lines.
    fn text(&mut self, lt: Lettering, color: Color, gap: f32, text: &str, max: usize) {
        self.y += gap * self.k;
        for (i, text) in wrap_text(lt, text, self.room(), max)
            .into_iter()
            .enumerate()
        {
            if i > 0 {
                self.y += GIFT_LEADING * self.k;
            }
            self.put(lt, color, CARD_PAD * self.k, text);
            self.y += lt.height();
        }
    }

    /// `runs` one after another, `gap` (at the design size) below what is
    /// there, each in its colour and none broken, going on to the next line
    /// when one is full.
    fn runs(&mut self, lt: Lettering, gap: f32, runs: &[(String, Color)]) {
        self.y += gap * self.k;
        let pad = CARD_PAD * self.k;
        let mut x = pad;
        for (text, color) in runs {
            let w = lt.width(text);
            if x > pad && x + w > self.w - pad {
                x = pad;
                self.y += lt.height() + GIFT_LEADING * self.k;
            }
            self.put(lt, *color, x, text.clone());
            x += w + CARD_RUN_GAP * self.k;
        }
        self.y += lt.height();
    }

    fn put(&mut self, lettering: Lettering, color: Color, x: f32, text: String) {
        self.texts.push(GiftText {
            rect: Rect::new(x, self.y, lettering.width(&text), lettering.height()),
            text,
            lettering,
            color,
        });
    }

    /// A rule across the card, with air above and below it.
    fn rule(&mut self) {
        self.y += CARD_RULE_GAP * self.k;
        self.rules
            .push(Rect::new(CARD_PAD * self.k, self.y, self.room(), self.k));
        self.y += self.k + CARD_RULE_GAP * self.k;
    }

    /// The finished card beside `cell` and kept inside `bounds`: to the
    /// right of the cell, or to its left when there is no room on the
    /// right, its top level with the cell's and moved up if it would run
    /// off the bottom.
    fn place(mut self, cell: Rect, bounds: Rect) -> ItemCard {
        let k = self.k;
        let (w, h) = (self.w, self.y + CARD_PAD * k);
        let (margin, offset) = (CARD_MARGIN * k, CARD_OFFSET * k);
        let mut x = cell.right() + offset;
        if x + w > bounds.right() - margin {
            x = cell.x - offset - w;
        }
        let x = x
            .min(bounds.right() - margin - w)
            .max(bounds.x + margin)
            .round();
        let y = cell
            .y
            .min(bounds.bottom() - margin - h)
            .max(bounds.y + margin)
            .round();
        for r in self
            .rules
            .iter_mut()
            .chain(self.texts.iter_mut().map(|t| &mut t.rect))
        {
            r.x += x;
            r.y += y;
        }
        ItemCard {
            rect: Rect::new(x, y, w, h),
            rules: self.rules,
            texts: self.texts,
        }
    }
}

/// The colour a fact of `tone` is written in on a card.
fn tone_color(tone: Tone) -> Color {
    match tone {
        Tone::Plain => BONE,
        Tone::Bonus => GOOD,
        Tone::Penalty => BAD,
        Tone::Worth => GOLD,
    }
}

/// The card for `item` in the cell `cell`, laid out in `l`'s lettering and
/// kept inside `bounds`. It holds all there is to know of the item: its name
/// in its rarity's colour, what it is, and its facts; under a rule each
/// enchant, its name in verdigris and what it does; and under another
/// `standing`, how it stands to what is worn ([`worn_standing`]), if that is
/// for the card to say. A Thief (`thief`) sells to other people.
pub(crate) fn item_card(
    l: &Layout,
    item: &Item,
    thief: bool,
    standing: &[Vec<(String, Color)>],
    cell: Rect,
    bounds: Rect,
) -> ItemCard {
    let k = l.k();
    let (body, small) = (l.body(), l.small());
    let mut card = CardDraft::new(CARD_W * k, k);
    let rarity = rarity_color(item.rarity);
    card.text(body, rarity, 0.0, &item.name, CARD_NAME_LINES);
    let kind = item_facts::kind_line(item);
    card.text(small, DIM_TEXT, CARD_GAP, &kind, CARD_MAX_LINES);
    for (i, fact) in item_facts::facts_for(item, thief).iter().enumerate() {
        let gap = if i == 0 { CARD_RULE_GAP } else { CARD_GAP };
        let color = tone_color(fact.tone);
        card.text(small, color, gap, &fact.text, CARD_MAX_LINES);
    }
    if !item.enchants.is_empty() {
        card.rule();
        for (i, e) in item.enchants.iter().enumerate() {
            let gap = if i == 0 { 0.0 } else { CARD_ENCHANT_GAP };
            card.text(body, ENCHANT, gap, e.kind.name(), 1);
            let does = e.kind.describe(e.power);
            card.text(small, ENCHANT_TEXT, GIFT_NAME_GAP, &does, CARD_MAX_LINES);
        }
    }
    if !standing.is_empty() {
        card.rule();
        for (i, line) in standing.iter().enumerate() {
            card.runs(small, if i == 0 { 0.0 } else { CARD_GAP }, line);
        }
    }
    card.place(cell, bounds)
}

/// The card for `item`, one of a keeper's goods that is unidentified: what
/// it was made as and what sort of thing it is, and that nobody says more.
pub(crate) fn unknown_card(l: &Layout, item: &Item, cell: Rect, bounds: Rect) -> ItemCard {
    use crate::black_market;
    let k = l.k();
    let mut card = CardDraft::new(CARD_W * k, k);
    let name = black_market::masked(item).name;
    card.text(l.body(), BONE, 0.0, &name, CARD_NAME_LINES);
    let sort = black_market::sort_of(item);
    card.text(l.small(), DIM_TEXT, CARD_GAP, &sort, CARD_MAX_LINES);
    let note = black_market::UNKNOWN_NOTE;
    card.text(l.small(), GOLD, CARD_RULE_GAP, note, CARD_MAX_LINES);
    card.place(cell, bounds)
}

/// What holds this screen's cards: the panel down to the status bar, whose
/// messages and hints no card may hide.
fn card_bounds(l: &Layout) -> Rect {
    let p = l.panel;
    Rect::new(p.x, p.y, p.w, l.status.y - p.y)
}

/// The card for the cell at `place` on this screen, for a character facing
/// the floor at `depth` ([`place_card`]).
pub(crate) fn cell_card(l: &Layout, ch: &Character, place: Place, depth: u32) -> Option<ItemCard> {
    place_card(l, ch, place, depth, l.cell(place)?, card_bounds(l))
}

/// The card for what `ch`, facing the floor at `depth`, has at `place`,
/// shown in the cell `cell` of a screen that keeps it inside `bounds`: the
/// item there, or for a bare equipment cell what goes there and why nothing
/// can if a two-hander is in the way. None for an empty cell of the pack or
/// the belt.
pub(crate) fn place_card(
    l: &Layout,
    ch: &Character,
    place: Place,
    depth: u32,
    cell: Rect,
    bounds: Rect,
) -> Option<ItemCard> {
    if let Some(item) = ch.inventory.get(place) {
        let standing = worn_standing(ch, place, depth);
        let thief = crate::traits::shunned(ch);
        return Some(item_card(l, item, thief, &standing, cell, bounds));
    }
    let Place::Equipped(slot) = place else {
        return None;
    };
    let note = if slot == Slot::OffHand && ch.inventory.off_hand_blocked() {
        InventoryScreen::blocked_message(ch)
    } else {
        "Empty".to_string()
    };
    let k = l.k();
    let (body, small) = (l.body(), l.small());
    // No wider than its words need.
    let words = body.width(slot.name()).max(small.width(&note));
    let mut card = CardDraft::new((words + 2.0 * CARD_PAD * k).min(CARD_W * k), k);
    card.text(body, GOLD, 0.0, slot.name(), 1);
    card.text(small, DIM_TEXT, CARD_GAP, &note, CARD_MAX_LINES);
    Some(card.place(cell, bounds))
}

/// How the item at `place` stands to what is worn, as its card ends, line by
/// line: that it is worn, or why it cannot be, or what it would take the
/// place of and what wearing it would change, first of the damage dealt,
/// then of the attributes, of the share of a blow turned on the floor at
/// `depth` and the light carried, of the modifiers, and of the enchants.
/// Nothing for what is never worn.
pub(crate) fn worn_standing(ch: &Character, place: Place, depth: u32) -> Vec<Vec<(String, Color)>> {
    let Some(item) = ch.inventory.get(place) else {
        return Vec::new();
    };
    if matches!(place, Place::Equipped(_)) {
        return vec![vec![("Equipped".to_string(), GOLD)]];
    }
    if let Some(why) = traits::refuses(ch, item) {
        return vec![vec![(why, BAD)]];
    }
    let Some(tried) = tried_on(ch, place) else {
        return Vec::new();
    };
    let on = |id| tried.inventory.worn().any(|it| it.id == id);
    let off: Vec<Vec<_>> = ch
        .inventory
        .worn()
        .filter(|it| !on(it.id))
        .map(|it| vec![(it.name.clone(), rarity_color(it.rarity))])
        .collect();
    let heading = if off.is_empty() {
        "If worn"
    } else {
        "If worn, in place of"
    };
    let changes: Vec<Vec<_>> = [
        damage_change(ch, &tried).into_iter().collect(),
        attribute_changes(ch, place),
        guard_changes(ch, place, depth),
        modifier_changes(ch, &tried),
        enchant_changes(ch, &tried),
    ]
    .into_iter()
    .filter(|line: &Vec<_>| !line.is_empty())
    .collect();
    let mut lines = vec![vec![(heading.to_string(), GOLD)]];
    lines.extend(off);
    if changes.is_empty() {
        lines.push(vec![("No change".to_string(), DIM_TEXT)]);
    }
    lines.extend(changes);
    lines
}

/// `ch` with the item at `place` in the pack equipped, with the rest of the
/// pack out of the way of what comes off. None for what cannot be worn or is
/// worn already.
fn tried_on(ch: &Character, place: Place) -> Option<Character> {
    if !matches!(place, Place::Backpack(_)) {
        return None;
    }
    let mut trial = ch.clone();
    for i in 0..BACKPACK_SIZE {
        if Place::Backpack(i) != place {
            let _ = trial.inventory.take(Place::Backpack(i));
        }
    }
    trial.inventory.equip(place).ok()?;
    Some(trial)
}

/// What wearing the item at `place` would change of the attributes.
fn attribute_changes(ch: &Character, place: Place) -> Vec<(String, Color)> {
    let diff = ch.inventory.compare(place);
    Attribute::ALL
        .into_iter()
        .filter(|&a| diff.get(a) != 0)
        .map(|a| {
            let v = diff.get(a);
            let c = if v > 0 { GOOD } else { BAD };
            (format!("{v:+} {}", a.short()), c)
        })
        .collect()
}

/// What wearing the item at `place` would change of the armour's worth on
/// the floor at `depth`, and of the light.
fn guard_changes(ch: &Character, place: Place, depth: u32) -> Vec<(String, Color)> {
    armour_change(ch, place, depth)
        .into_iter()
        .chain(light_change(ch, place))
        .collect()
}

/// What `tried`, the character with something else on, deals against what
/// `ch` does, as the sheet's Damage tile gives it: "Damage 3-8 to 5-11".
/// None when it stays.
fn damage_change(ch: &Character, tried: &Character) -> Option<(String, Color)> {
    let (from, to) = (
        crate::derived::damage_range(ch),
        crate::derived::damage_range(tried),
    );
    let sum = |(low, high): (u32, u32)| u64::from(low) + u64::from(high);
    let color = match sum(to).cmp(&sum(from)) {
        _ if from == to => return None,
        std::cmp::Ordering::Greater => GOOD,
        std::cmp::Ordering::Equal => DIM_TEXT,
        std::cmp::Ordering::Less => BAD,
    };
    let text = format!("Damage {}-{} to {}-{}", from.0, from.1, to.0, to.1);
    Some((text, color))
}

/// How the enchants worn by `tried`, the character with something else on,
/// differ from `ch`'s, each held to its cap: "+20% Mending", "-3 Runed".
fn enchant_changes(ch: &Character, tried: &Character) -> Vec<(String, Color)> {
    let (from, to) = (
        enchants::worn(&ch.inventory),
        enchants::worn(&tried.inventory),
    );
    enchants::Enchant::ALL
        .into_iter()
        .filter_map(|e| power_change(e.name(), e.unit(), from.power(e), to.power(e), '+'))
        .collect()
}

/// How the modifiers worn differ, likewise: "+5% Ranged damage". A shorter
/// cooldown is a gain, and says so: "-3% Skill cooldown".
fn modifier_changes(ch: &Character, tried: &Character) -> Vec<(String, Color)> {
    let (from, to) = (
        modifiers::worn(&ch.inventory),
        modifiers::worn(&tried.inventory),
    );
    let power = |worn: &[Modification], kind| {
        let total = worn.iter().find(|m| m.kind == kind);
        total.map_or(0, |m| m.power)
    };
    Modifier::ALL
        .into_iter()
        .filter_map(|m| {
            let gain = if m == Modifier::Cooldown { '-' } else { '+' };
            power_change(
                m.def().name,
                m.def().unit,
                power(&from, m),
                power(&to, m),
                gain,
            )
        })
        .collect()
}

/// A power that goes `from` one figure `to` another, `gain` the sign more of
/// it is told with. None when it stays.
fn power_change(name: &str, unit: Unit, from: u32, to: u32, gain: char) -> Option<(String, Color)> {
    let (sign, color) = match to.cmp(&from) {
        std::cmp::Ordering::Equal => return None,
        std::cmp::Ordering::Greater => (gain, GOOD),
        std::cmp::Ordering::Less => (if gain == '+' { '-' } else { '+' }, BAD),
    };
    let unit = match unit {
        Unit::Percent => "%",
        Unit::Points => "",
    };
    let by = from.abs_diff(to);
    Some((format!("{sign}{by}{unit} {name}"), color))
}

/// Draws `card` at pixel scale `k`: a shadow under a leather plate, the
/// rules and the text.
pub(crate) fn draw_item_card(ui: &mut Ui, card: &ItemCard, k: f32) {
    let r = card.rect;
    ui.rect(r.x + 4.0 * k, r.y + 5.0 * k, r.w, r.h, SOOT.with_alpha(0.7));
    leather_plate(ui, r, k);
    for rule in &card.rules {
        ui.rect(rule.x, rule.y, rule.w, rule.h, BRONZE_DK);
    }
    for t in &card.texts {
        t.lettering.draw(ui, t.rect.x, t.rect.y, t.color, &t.text);
    }
}

/// What a status bar says about something: the title and its colour, the
/// detail line, and the runs on the right of the title.
pub(crate) type StatusText = (String, Color, String, Vec<(String, Color)>);

/// What the status bar says about an attribute tile: its name, what it
/// governs, and, with points to spend, how to spend them and how many are
/// left. Enter spends one only where the selection is, so it is told only
/// of a tile that is `chosen` and not of one the mouse is merely over.
pub fn attribute_status(
    ch: &Character,
    a: Attribute,
    chosen: bool,
) -> (String, String, Option<String>) {
    let governs = format!("Governs {}", a.governs().to_lowercase());
    if ch.points == 0 {
        return (a.name().to_string(), governs, None);
    }
    let with = if chosen { "Enter or +" } else { "+" };
    let detail = format!("{governs}   Raise it with {with}");
    (a.name().to_string(), detail, Some(points_left(ch.points)))
}

/// What the mouse and the keys do, a line each in the status bar. What is
/// on the belt is used, not only drunk: a waystone is set down.
const MOUSE_HINTS: &str =
    "Left click pick up/place   Right click equip/use   Shift + right click drop";
const KEY_HINTS: &str =
    "Arrows move   Enter equip/use   Space pick up/place   X drop   C character   I/Esc close";

/// The hints in the status bar; a message, or else what is held, takes the
/// first line from the mouse's.
fn draw_hints(ui: &mut Ui, l: &Layout, ch: &Character, message: Option<&str>, held: Option<Place>) {
    let (r, k) = (l.status, l.k());
    let (body, label) = (l.body(), l.label());
    let (x, room) = (r.x + 12.0 * k, r.w - 24.0 * k);
    let line1 = r.y + 7.0 * k;
    let holding = held
        .and_then(|h| ch.inventory.get(h))
        .map(|i| format!("Holding {}", i.name));
    match (message, holding) {
        (Some(m), _) => body.draw(ui, x, line1, BLOOD_BRIGHT, &body.fit(m, room)),
        (None, Some(h)) => body.draw(ui, x, line1, GOLD, &body.fit(&h, room)),
        (None, None) => label.draw(ui, x, line1 + 5.0 * k, DIM_TEXT, MOUSE_HINTS),
    }
    label.draw(ui, x, r.y + 33.0 * k, DIM_TEXT, KEY_HINTS);
}

/// Draws the status bar's two lines of text.
fn draw_status_lines(
    ui: &mut Ui,
    l: &Layout,
    ch: &Character,
    text: StatusText,
    message: Option<&str>,
    held: Option<Place>,
) {
    // What is held, on the right of the detail line.
    let note = held
        .and_then(|h| ch.inventory.get(h))
        .map(|i| (format!("Holding {}", i.name), GOLD));
    status_lines(ui, l, l.status, text, message, note);
}

/// The two lines of a status bar filling `r`: the title with `tag` on its
/// right; then `message` if there is one, else the detail with `note` on its
/// right. The town's screens draw theirs with it too.
pub(crate) fn status_lines(
    ui: &mut Ui,
    l: &Layout,
    r: Rect,
    text: StatusText,
    message: Option<&str>,
    note: Option<(String, Color)>,
) {
    let (title, title_color, detail, tag) = text;
    let k = l.k();
    let x = r.x + 12.0 * k;
    let right = r.right() - 12.0 * k;
    let line1 = r.y + 7.0 * k;
    let line2 = r.y + 30.0 * k;
    let body = l.body();
    let gap = 10.0 * k;

    // Line one: the name, and on the right the comparison or "Equipped".
    // The comparison drops to the small lettering if it would squeeze the
    // name. Wide gaps between comparison entries, so "+2 STR" reads as one.
    let (tag_lt, tag_gap) = status_tag_lettering(l, &tag, right - x);
    let tag_w = runs_width(tag_lt, tag_gap, &tag);
    let tag_y = line1 + (body.height() - tag_lt.height()) / 2.0;
    draw_runs(ui, right - tag_w, tag_y, tag_lt, tag_gap, &tag);
    let title_max = right
        - x
        - if tag.is_empty() {
            0.0
        } else {
            tag_w + gap * 2.0
        };
    body.draw(ui, x, line1, title_color, &body.fit(&title, title_max));

    // Line two: a message if there is one, else the summary (and the note:
    // what is held, say).
    match message {
        Some(m) => body.draw(ui, x, line2, BLOOD_BRIGHT, &body.fit(m, right - x)),
        None => {
            let words = note.as_ref().map(|(words, _)| words.as_str());
            let (words, lt, lines) = status_detail(l, right - x, &detail, words);
            if let Some((_, color)) = note {
                let label = l.label();
                label.draw_right(ui, right, line2 + 5.0 * k, color, &words);
            }
            let y = match lines.len() {
                _ if lt == body => line2,
                0 | 1 => line2 + 5.0 * k,
                _ => line2 - 3.0 * k,
            };
            for (i, line) in lines.iter().enumerate() {
                lt.draw(ui, x, y + i as f32 * 11.0 * k, DIM_TEXT, line);
            }
        }
    }
}

/// A status bar's `detail` as it is written in `room` pixels beside `note`,
/// and that note as it fits. A long one drops to the small lettering, and to
/// two lines of it, rather than lose its end.
pub(crate) fn status_detail(
    l: &Layout,
    room: f32,
    detail: &str,
    note: Option<&str>,
) -> (String, Lettering, Vec<String>) {
    let note = note.map_or(String::new(), |note| l.label().fit(note, room * 0.4));
    let left = match note.as_str() {
        "" => room,
        note => room - l.label().width(note) - 20.0 * l.k(),
    };
    let lt = status_detail_lettering(l, detail, left);
    let lines = wrap_text(lt, detail, left, DETAIL_LINES);
    (note, lt, lines)
}

/// Lines of the small lettering a status bar has room for under its title.
pub(crate) const DETAIL_LINES: usize = 2;

/// The lettering and gap for the status bar's comparison `tag` in a bar
/// `room` pixels wide: full size, or small if it would take more than
/// two fifths of the room.
pub(crate) fn status_tag_lettering(
    l: &Layout,
    tag: &[(String, Color)],
    room: f32,
) -> (Lettering, f32) {
    let k = l.k();
    if runs_width(l.body(), 24.0 * k, tag) <= room * 0.4 {
        (l.body(), 24.0 * k)
    } else {
        (l.small(), 10.0 * k)
    }
}

/// The lettering for the status bar's detail line, `room` pixels wide:
/// full size if it fits, else small.
pub(crate) fn status_detail_lettering(l: &Layout, detail: &str, room: f32) -> Lettering {
    if l.body().width(detail) <= room {
        l.body()
    } else {
        l.small()
    }
}

/// The close button filling `r` (28 x 28 at the design size): a cross
/// on bronze, at pixel scale `k`.
pub(crate) fn close_button(ui: &mut Ui, r: Rect, k: f32) {
    trim::button(ui, r, k, false);
    let c = r.center();
    trim::at(ui, panels::CROSS, c.x, c.y, k, BONE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enchants::Enchant;
    use crate::items::{Attributes, BackKind, Class, Consumable, ItemId, ItemKind};
    use crate::rest::Kind;

    const SIZES: [(u32, u32); 4] = [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];

    fn item(id: u32, name: &str, kind: ItemKind, bonus: [i32; 6]) -> Item {
        Item {
            id: ItemId(id),
            name: name.to_string(),
            rarity: Rarity::Rare,
            kind,
            bonuses: Attributes(bonus),
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    /// A Ranger with a sword, shield, helm, ring, potion and bow in pack
    /// cells 0 to 5, and a worn chest piece. Built from the public item API
    /// only, so it does not depend on `sample_character`.
    fn test_character() -> Character {
        let mut ch = Character::new("Tester", Class::Ranger);
        let inv = &mut ch.inventory;
        let sword = ItemKind::Weapon {
            kind: WeaponKind::Sword,
            min_damage: 2,
            max_damage: 5,
        };
        let shield = ItemKind::OffHand {
            kind: OffHandKind::Shield,
            armour: 4,
        };
        let helm = ItemKind::Armour {
            slot: Slot::Head,
            armour: 3,
        };
        let chest = ItemKind::Armour {
            slot: Slot::Chest,
            armour: 6,
        };
        let potion = ItemKind::Consumable(Consumable::HealthPotion(20));
        let bow = ItemKind::Weapon {
            kind: WeaponKind::Bow,
            min_damage: 3,
            max_damage: 7,
        };
        for it in [
            item(1, "Sword", sword, [2, 0, 0, -1, 0, 0]),
            item(2, "Shield", shield, [0, 1, 0, 0, 0, 0]),
            item(3, "Helm", helm, [0, 1, 0, 0, 0, 0]),
            item(4, "Ring", ItemKind::Ring, [0, 0, 0, 1, 0, 0]),
            item(5, "Potion", potion, [0; 6]),
            item(6, "Bow", bow, [0, 0, 1, 2, 0, 0]),
            item(7, "Chest", chest, [0, 2, 0, 0, 0, 0]),
        ] {
            inv.add(it).expect("room");
        }
        inv.equip(Place::Backpack(6)).expect("chest equips");
        ch
    }

    fn press(f: impl FnOnce(&mut ScreenInput)) -> ScreenInput {
        let mut i = ScreenInput::default();
        f(&mut i);
        i
    }

    fn name_at(ch: &Character, p: Place) -> Option<&str> {
        ch.inventory.get(p).map(|i| i.name.as_str())
    }

    /// How the item at `place` stands to what is worn, on the first floor,
    /// its lines run together.
    fn standing(ch: &Character, place: Place) -> Vec<(String, Color)> {
        worn_standing(ch, place, 1).into_iter().flatten().collect()
    }

    /// Whether the card of the item at `place` says each of `runs`, in its
    /// colour and in that order, whatever else it says between them.
    fn says_in_order(ch: &Character, place: Place, runs: &[(&str, Color)]) -> bool {
        let said = standing(ch, place);
        let mut said = said.iter();
        runs.iter()
            .all(|&(text, color)| said.any(|(t, c)| t == text && *c == color))
    }

    /// Every line of text on the card of the cell at `place`, on the first
    /// floor, none of it over the card's edge.
    fn card_words(ch: &Character, place: Place) -> Vec<String> {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let card = cell_card(&l, ch, place, 1).expect("a card");
        assert!(card.texts.iter().all(|t| card.rect.encloses(&t.rect)));
        card.texts.into_iter().map(|t| t.text).collect()
    }

    #[test]
    fn layout_fits_the_screen() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&l.panel), "{w}x{h}: panel {:?}", l.panel);
            for (p, r) in l.cells() {
                assert!(l.panel.encloses(&r), "{w}x{h}: {p:?} outside the panel");
            }
            for r in [l.close, l.portrait, l.perks, l.status, l.doll]
                .into_iter()
                .chain(l.attributes)
                .chain(l.info)
            {
                assert!(l.panel.encloses(&r), "{w}x{h}: {r:?} outside the panel");
            }
        }
        assert_eq!(Layout::new(1280, 720).scale, 1);
        assert_eq!(Layout::new(1920, 1080).scale, 1);
        assert_eq!(Layout::new(2560, 1440).scale, 2);
        assert_eq!(Layout::new(3840, 2160).scale, 3);
    }

    #[test]
    fn cells_do_not_overlap_each_other_or_other_parts() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let cells: Vec<_> = l.cells().collect();
            for (i, (pa, a)) in cells.iter().enumerate() {
                for (pb, b) in &cells[i + 1..] {
                    assert!(!a.overlaps(b), "{w}x{h}: {pa:?} overlaps {pb:?}");
                }
                for other in [l.close, l.portrait, l.perks, l.status]
                    .into_iter()
                    .chain(l.attributes)
                    .chain(l.info)
                {
                    assert!(!a.overlaps(&other), "{w}x{h}: {pa:?} overlaps {other:?}");
                }
            }
            let tiles: Vec<Rect> = [l.close, l.portrait, l.perks, l.status, l.doll]
                .into_iter()
                .chain(l.attributes)
                .chain(l.info)
                .collect();
            for (i, a) in tiles.iter().enumerate() {
                for b in &tiles[i + 1..] {
                    assert!(!a.overlaps(b), "{a:?} overlaps {b:?}");
                }
            }
        }
    }

    #[test]
    fn every_place_has_a_cell() {
        let l = Layout::new(1280, 720);
        assert_eq!(
            all_places().count(),
            Slot::ALL.len() + BACKPACK_SIZE + BELT_SIZE
        );
        for slot in Slot::ALL {
            assert!(l.cell(Place::Equipped(slot)).is_some());
        }
        for i in 0..BACKPACK_SIZE {
            assert!(l.cell(Place::Backpack(i)).is_some());
        }
        for i in 0..BELT_SIZE {
            assert!(l.cell(Place::Belt(i)).is_some());
        }
        assert!(l.cell(Place::Backpack(BACKPACK_SIZE)).is_none());
        assert!(l.cell(Place::Belt(BELT_SIZE)).is_none());
    }

    #[test]
    fn hit_test_round_trips_every_cell() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            for (p, r) in l.cells() {
                assert_eq!(hit_test(&l, r.center()), Some(p), "{w}x{h}");
                assert_eq!(
                    hit_test(&l, Vec2::new(r.x, r.y)),
                    Some(p),
                    "top-left corner"
                );
            }
            assert_eq!(hit_test(&l, Vec2::new(1.0, 1.0)), None);
            assert_eq!(hit_test(&l, l.status.center()), None);
            assert_eq!(hit_test(&l, l.portrait.center()), None);
        }
    }

    fn reachable(skip_off_hand: bool) -> Vec<Place> {
        reachable_from(InventoryScreen::new().selected(), skip_off_hand)
    }

    fn reachable_from(start: Place, skip_off_hand: bool) -> Vec<Place> {
        let mut seen = vec![start];
        let mut queue = vec![start];
        while let Some(p) = queue.pop() {
            for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let n = navigate(p, d, skip_off_hand);
                if !seen.contains(&n) {
                    seen.push(n);
                    queue.push(n);
                }
            }
        }
        seen
    }

    #[test]
    fn navigation_reaches_every_cell() {
        let seen = reachable(false);
        for p in all_places() {
            assert!(seen.contains(&p), "{p:?} unreachable");
        }
        // With a two-hander held, everything but the off hand.
        let off_hand = Place::Equipped(Slot::OffHand);
        let seen = reachable(true);
        assert!(!seen.contains(&off_hand));
        assert_eq!(seen.len(), all_places().count() - 1);
        // And so from any cell to any other: none is a dead end.
        for p in all_places() {
            let n = all_places().count();
            assert_eq!(reachable_from(p, false).len(), n, "from {p:?}");
            if p != off_hand {
                assert_eq!(reachable_from(p, true).len(), n - 1, "from {p:?}");
            }
        }
    }

    #[test]
    fn navigation_is_spatial() {
        let go = |p, d| navigate(p, d, false);
        assert_eq!(go(Place::Backpack(0), Dir::Right), Place::Backpack(1));
        assert_eq!(go(Place::Backpack(0), Dir::Down), Place::Backpack(10));
        assert_eq!(go(Place::Backpack(10), Dir::Up), Place::Backpack(0));
        assert_eq!(go(Place::Backpack(1), Dir::Left), Place::Backpack(0));
        assert_eq!(go(Place::Belt(0), Dir::Right), Place::Belt(1));
        assert_eq!(go(Place::Belt(0), Dir::Left), Place::Belt(0));
        let head = Place::Equipped(Slot::Head);
        assert_eq!(go(head, Dir::Down), Place::Equipped(Slot::Chest));
        assert_eq!(go(head, Dir::Up), head);
        assert_eq!(go(head, Dir::Right), Place::Equipped(Slot::Neck));
        // Down off the bottom of the doll lands in the pack.
        let feet = Place::Equipped(Slot::Feet);
        let below = go(feet, Dir::Down);
        assert!(matches!(below, Place::Backpack(_)), "{below:?}");
        assert_eq!(go(below, Dir::Up), feet);
    }

    /// The columns of the doll's cells, each from the top down.
    const MIDDLE: [Slot; 5] = [Slot::Head, Slot::Chest, Slot::Waist, Slot::Legs, Slot::Feet];
    const LEFT: [Slot; 4] = [
        Slot::MainHand,
        Slot::RingLeft,
        Slot::RingRight,
        Slot::Trinket,
    ];
    const RIGHT_INNER: [Slot; 4] = [Slot::Neck, Slot::Shoulders, Slot::Hands, Slot::Lantern];
    const RIGHT_OUTER: [Slot; 2] = [Slot::OffHand, Slot::Back];

    #[test]
    fn every_equipment_cell_lies_on_the_doll_s_plate_in_its_column() {
        let columns: [&[Slot]; 4] = [&LEFT, &MIDDLE, &RIGHT_INNER, &RIGHT_OUTER];
        // Every slot is in one of them, once.
        for slot in Slot::ALL {
            let n = columns.iter().flat_map(|c| *c).filter(|&&s| s == slot);
            assert_eq!(n.count(), 1, "{slot:?}");
        }
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            let cell = |s: Slot| l.equipment[s.index()];
            for (i, &slot) in Slot::ALL.iter().enumerate() {
                let r = cell(slot);
                assert_eq!((r.w, r.h), (CELL * k, CELL * k), "{w}x{h}: {slot:?}");
                // Clear of the plate's bronze edge.
                assert!(l.doll.inset(4.0 * k).encloses(&r), "{w}x{h}: {slot:?}");
                // Room between any two for the frame round the chosen one.
                for &other in &Slot::ALL[i + 1..] {
                    let near = cell(other).inset(-7.0 * k);
                    assert!(!r.overlaps(&near), "{w}x{h}: {slot:?} by {other:?}");
                }
            }
            for column in columns {
                for pair in column.windows(2) {
                    let (a, b) = (cell(pair[0]), cell(pair[1]));
                    assert_eq!(a.x, b.x, "{w}x{h}: {pair:?}");
                    assert!(a.bottom() < b.y, "{w}x{h}: {pair:?}");
                }
            }
            for pair in columns.windows(2) {
                assert!(cell(pair[0][0]).right() < cell(pair[1][0]).x, "{w}x{h}");
            }
        }
    }

    #[test]
    fn the_cells_lie_over_the_part_of_the_body_they_are_worn_on() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let cell = |s: Slot| l.equipment[s.index()];
            let picture = l.r(DOLL_PICTURE);
            assert_eq!(picture.w, picture.h, "{w}x{h}: the doll is square");
            assert!(l.doll.encloses(&picture), "{w}x{h}");
            // The body's five down the middle of the picture, all on it.
            let middle = picture.center().x;
            for slot in MIDDLE {
                assert_eq!(cell(slot).center().x, middle, "{w}x{h}: {slot:?}");
                assert!(picture.encloses(&cell(slot)), "{w}x{h}: {slot:?}");
            }
            // A hand each side of the body: the weapon's held out and up,
            // the other's level with the gloves.
            let (main, off) = (cell(Slot::MainHand), cell(Slot::OffHand));
            assert!(main.right() < cell(Slot::Chest).x, "{w}x{h}");
            assert!(off.x > cell(Slot::Chest).right(), "{w}x{h}");
            assert!(main.bottom() < off.y, "{w}x{h}");
            assert_eq!(off.y, cell(Slot::Hands).y, "{w}x{h}");
            // What goes with each part of the body is beside it.
            for (a, b) in [
                (Slot::Neck, Slot::Head),
                (Slot::Shoulders, Slot::Chest),
                (Slot::Hands, Slot::Waist),
                (Slot::RingLeft, Slot::Waist),
                (Slot::Lantern, Slot::Legs),
                (Slot::Back, Slot::Legs),
                (Slot::RingRight, Slot::Legs),
                (Slot::Trinket, Slot::Feet),
            ] {
                assert_eq!(cell(a).y, cell(b).y, "{w}x{h}: {a:?} by {b:?}");
            }
        }
    }

    #[test]
    fn the_arrows_walk_every_column_of_the_doll_in_order() {
        let eq = Place::Equipped;
        let check = |column: &[Slot], skip: bool| {
            let go = |p, d| navigate(p, d, skip);
            for pair in column.windows(2) {
                let (a, b) = (eq(pair[0]), eq(pair[1]));
                assert_eq!(go(a, Dir::Down), b, "down from {a:?}");
                assert_eq!(go(b, Dir::Up), a, "up from {b:?}");
            }
            // Nothing is above the top but in a further column; off the
            // bottom is the pack, and back up from there.
            let last = eq(*column.last().expect("a column"));
            let below = go(last, Dir::Down);
            assert!(matches!(below, Place::Backpack(0..PACK_COLS)), "{below:?}");
            assert_eq!(go(below, Dir::Up), last);
        };
        for column in [&MIDDLE[..], &LEFT, &RIGHT_INNER, &RIGHT_OUTER] {
            check(column, false);
        }
        for column in [&MIDDLE[..], &LEFT, &RIGHT_INNER] {
            check(column, true);
        }
        for slot in [Slot::MainHand, Slot::Head, Slot::Neck] {
            assert_eq!(navigate(eq(slot), Dir::Up, false), eq(slot), "the top");
        }
    }

    #[test]
    fn the_arrows_cross_the_doll_from_neighbour_to_neighbour() {
        use Slot::*;
        let eq = Place::Equipped;
        let rows: [(&[Slot], bool); 6] = [
            (&[MainHand, Head, Neck], false),
            (&[Chest, Shoulders], false),
            (&[RingLeft, Waist, Hands, OffHand], false),
            (&[RingRight, Legs, Lantern, Back], false),
            (&[Trinket, Feet], false),
            // The off hand blocked: the rows without it are as they were.
            (&[RingLeft, Waist, Hands], true),
        ];
        for (row, skip) in rows {
            for pair in row.windows(2) {
                let (a, b) = (eq(pair[0]), eq(pair[1]));
                assert_eq!(navigate(a, Dir::Right, skip), b, "right from {a:?}");
                assert_eq!(navigate(b, Dir::Left, skip), a, "left from {b:?}");
            }
        }
        // The arm held out is between the head's row and the chest's, and
        // is got to from either.
        assert_eq!(navigate(eq(Chest), Dir::Left, false), eq(MainHand));
        // Nothing is level with the neck or the shoulders further out: right
        // goes down the arm to the off hand, or past it if it is blocked.
        for slot in [Neck, Shoulders] {
            assert_eq!(navigate(eq(slot), Dir::Right, false), eq(OffHand));
            assert_eq!(navigate(eq(slot), Dir::Right, true), eq(Back));
        }
        assert_eq!(navigate(eq(OffHand), Dir::Up, false), eq(Shoulders));
        assert_eq!(navigate(eq(Hands), Dir::Right, true), eq(Back));
        assert_eq!(navigate(eq(Back), Dir::Up, true), eq(Hands));
    }

    /// The test character wearing `kind` on its back.
    fn wearing_on_the_back(kind: BackKind) -> Character {
        let mut ch = test_character();
        let armour = u32::from(kind == BackKind::Cloak);
        let back = item(20, kind.name(), ItemKind::Back { kind, armour }, [0; 6]);
        ch.inventory.add(back).expect("room");
        let at = all_places()
            .find(|&p| name_at(&ch, p) == Some(kind.name()))
            .expect("in the pack");
        assert_eq!(ch.inventory.equip(at), Ok(Slot::Back));
        ch
    }

    #[test]
    fn the_doll_is_seen_through_the_cells_nothing_is_worn_in() {
        // Only cells on the doll: the pack's and the belt's empty ones have
        // no doll behind them.
        let bare = |ch: &Character| -> Vec<Slot> {
            all_places().filter_map(|p| bare_slot(ch, p)).collect()
        };
        let but = |worn: &[Slot]| -> Vec<Slot> {
            let slots = Slot::ALL.into_iter();
            slots.filter(|s| !worn.contains(s)).collect()
        };
        let mut ch = test_character();
        assert_eq!(bare(&ch), but(&[Slot::Chest]));
        assert_eq!(ch.inventory.equip(Place::Backpack(0)), Ok(Slot::MainHand));
        assert_eq!(bare(&ch), but(&[Slot::Chest, Slot::MainHand]));
        // A two-hander only reaches into the off hand: nothing is worn there.
        let mut ch = test_character();
        assert_eq!(ch.inventory.equip(Place::Backpack(5)), Ok(Slot::MainHand));
        assert!(ch.inventory.off_hand_blocked());
        assert_eq!(bare(&ch), but(&[Slot::Chest, Slot::MainHand]));
        // Every one of them says what goes there, over its well.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        for slot in bare(&ch) {
            let r = l.equipment[slot.index()];
            let (mut cell, mut well) = (Ui::new(1280, 720), Ui::new(1280, 720));
            draw_bare_slot(&mut cell, &l, &ch, slot, r);
            trim::well(&mut well, r, l.k());
            assert!(cell.quad_count() > well.quad_count(), "{slot:?}");
        }
    }

    #[test]
    fn a_bow_does_not_block_the_back() {
        let mut ch = wearing_on_the_back(BackKind::Quiver);
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(5);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(name_at(&ch, Place::Equipped(Slot::MainHand)), Some("Bow"));
        assert!(ch.inventory.off_hand_blocked());
        assert_eq!(
            name_at(&ch, Place::Equipped(Slot::Back)),
            Some(BackKind::Quiver.name())
        );
        // The arrows still reach the back with the off hand skipped...
        let seen = reachable(true);
        assert!(seen.contains(&Place::Equipped(Slot::Back)));
        // ...and its cell draws the quiver in full, as any worn piece: as
        // many quads as with a one-handed sword in the hand.
        let cell_quads = |ch: &Character| {
            let l = Layout::new(DESIGN_W, DESIGN_H);
            let mut ui = Ui::new(DESIGN_W, DESIGN_H);
            let place = Place::Equipped(Slot::Back);
            draw_cell(&mut ui, &l, ch, place, l.cell(place).unwrap(), false);
            ui.quad_count()
        };
        let mut sword = wearing_on_the_back(BackKind::Quiver);
        sword.inventory.equip(Place::Backpack(0)).expect("sword");
        assert!(!sword.inventory.off_hand_blocked());
        assert_eq!(cell_quads(&ch), cell_quads(&sword));
        // Taking it off and putting it back on works with the bow held.
        let before = ch.clone();
        s.selected = Place::Equipped(Slot::Back);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert!(ch.inventory.equipped(Slot::Back).is_none());
        let at = all_places()
            .find(|&p| name_at(&ch, p) == Some(BackKind::Quiver.name()))
            .expect("in the pack");
        s.selected = at;
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(
            ch.inventory.equipped(Slot::Back),
            before.inventory.equipped(Slot::Back)
        );
    }

    /// The test character with a torch and a lantern in the pack, and where
    /// each is.
    fn with_lights() -> (Character, Place, Place) {
        let mut ch = test_character();
        let torch = ch.inventory.add(crate::loot::torch(ItemId(30))).unwrap();
        let lantern = ch.inventory.add(crate::loot::lantern(ItemId(31))).unwrap();
        (ch, torch, lantern)
    }

    #[test]
    fn the_lantern_hangs_at_the_hip_under_the_hand() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let cell = |s: Slot| l.equipment[s.index()];
            let (lantern, hands) = (cell(Slot::Lantern), cell(Slot::Hands));
            assert_eq!(lantern.x, hands.x, "{w}x{h}");
            assert!(hands.bottom() < lantern.y, "{w}x{h}");
            assert_eq!(lantern.y, cell(Slot::Legs).y, "{w}x{h}");
            assert!(l.doll.encloses(&lantern), "{w}x{h}");
        }
        // Empty, it shows a lantern and its name.
        assert_eq!(icons::slot_icon(Slot::Lantern), Icon::Lantern);
        let ch = test_character();
        let bare = Place::Equipped(Slot::Lantern);
        assert_eq!(card_words(&ch, bare), ["Lantern", "Empty"]);
        assert!(standing(&ch, bare).is_empty());
    }

    #[test]
    fn the_arrows_reach_the_lantern_and_leave_it_every_way() {
        let eq = Place::Equipped;
        let lantern = eq(Slot::Lantern);
        let go = |p, d| navigate(p, d, false);
        // Up and down the right inner column, and across to either side.
        assert_eq!(go(eq(Slot::Hands), Dir::Down), lantern);
        assert_eq!(go(lantern, Dir::Up), eq(Slot::Hands));
        assert_eq!(go(lantern, Dir::Left), eq(Slot::Legs));
        assert_eq!(go(eq(Slot::Legs), Dir::Right), lantern);
        assert_eq!(go(lantern, Dir::Right), eq(Slot::Back));
        assert_eq!(go(eq(Slot::Back), Dir::Left), lantern);
        // Down into the pack, and back up from the cell under it.
        let below = go(lantern, Dir::Down);
        assert!(matches!(below, Place::Backpack(_)), "{below:?}");
        assert_eq!(go(below, Dir::Up), lantern);
        // Nothing lies to the right of the back beside it but the pack's far
        // corner, below.
        let corner = Place::Backpack(PACK_COLS - 1);
        assert_eq!(go(eq(Slot::Back), Dir::Right), corner);
        assert_eq!(go(corner, Dir::Up), eq(Slot::Back));
        // A two-hander blocking the off hand changes none of it.
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            assert_eq!(navigate(lantern, d, true), go(lantern, d), "{d:?}");
        }
        assert!(reachable(true).contains(&lantern));
    }

    #[test]
    fn the_card_says_what_a_light_does_to_the_dark() {
        let (mut ch, torch, lantern) = with_lights();
        let says = |ch: &Character, p: Place, text: &str, color: Color| {
            standing(ch, p).contains(&(text.to_string(), color))
        };
        let lights = |ch: &Character, p: Place| {
            standing(ch, p)
                .iter()
                .any(|(t, _)| t.to_lowercase().contains("light"))
        };
        // What each is, in plain words, and no armour to speak of.
        let about = |place| {
            let item = ch.inventory.get(place).expect("a light");
            let mut lines = vec![item_facts::kind_line(item)];
            lines.extend(item_facts::facts(item).into_iter().map(|f| f.text));
            assert!(lines[0].starts_with(&item.name), "{lines:?}");
            // The card gives every one of them.
            let card = card_words(&ch, place).join(" ");
            assert!(lines.iter().all(|line| card.contains(line)), "{card}");
            lines.join(" ")
        };
        for place in [torch, lantern] {
            let about = about(place);
            assert!(about.contains("Lights the way"), "{about}");
            assert!(!about.contains("armour") && about.is_ascii(), "{about}");
        }
        assert!(about(torch).contains("off hand"));
        assert!(about(lantern).contains("both hands free"));
        // In the dark, either lights it, and neither touches the armour.
        for place in [torch, lantern] {
            assert!(says(&ch, place, "Lights the dark", GOOD));
            assert!(armour_change(&ch, place, 1).is_none());
        }
        // A shield in hand: the torch in its place lights the dark, but
        // the shield's armour and bonus come off with it.
        let shield = Place::Backpack(1);
        assert_eq!(name_at(&ch, shield), Some("Shield"));
        ch.inventory.equip(shield).unwrap();
        let (before, blow) = (ch.inventory.armour(), ordinary_blow(1));
        let (from, to) = (
            turned_percent(before, blow),
            turned_percent(before - 4, blow),
        );
        assert!(from > to);
        let turns = format!("Turns {from}% to {to}%");
        let changes = [
            ("-1 VIT", BAD),
            (turns.as_str(), BAD),
            ("Lights the dark", GOOD),
        ];
        let said = standing(&ch, torch);
        assert!(says_in_order(&ch, torch, &changes), "{said:?}");
        // The torch in hand: the shield would put it out, and so would the
        // bow, which takes both hands; the lantern is brighter.
        ch.inventory.equip(torch).unwrap();
        let shield = all_places()
            .find(|&p| name_at(&ch, p) == Some("Shield"))
            .unwrap();
        assert!(says(&ch, shield, "No light", BAD));
        assert!(says(&ch, Place::Backpack(5), "No light", BAD));
        assert!(says(&ch, lantern, "Brighter light", GOOD));
        // The lantern at the hip outshines the torch: putting the torch
        // away, or the shield in its hand, leaves the light as it is.
        ch.inventory.equip(lantern).unwrap();
        assert!(!lights(&ch, shield));
        assert!(!lights(&ch, Place::Backpack(5)));
        // And what is worn says only that.
        for slot in [Slot::OffHand, Slot::Lantern] {
            let worn = standing(&ch, Place::Equipped(slot));
            assert_eq!(worn, [("Equipped".to_string(), GOLD)]);
        }
    }

    #[test]
    fn arrow_keys_move_the_selection() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.update(&mut ch, &press(|i| i.right = true), 0.016);
        assert_eq!(s.selected(), Place::Backpack(1));
        s.update(&mut ch, &press(|i| i.down = true), 0.016);
        assert_eq!(s.selected(), Place::Backpack(11));
    }

    #[test]
    fn pick_up_and_place_moves_an_item() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(3);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(s.held(), Some(Place::Backpack(3)));
        s.selected = Place::Backpack(20);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(s.held(), None);
        assert_eq!(name_at(&ch, Place::Backpack(20)), Some("Ring"));
        assert_eq!(name_at(&ch, Place::Backpack(3)), None);

        // Onto an equipment slot.
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        s.selected = Place::Equipped(Slot::RingRight);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(name_at(&ch, Place::Equipped(Slot::RingRight)), Some("Ring"));

        // Picking the same place again puts it back down.
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert!(s.held().is_some());
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert!(s.held().is_none());
        assert_eq!(name_at(&ch, Place::Equipped(Slot::RingRight)), Some("Ring"));

        // Picking an empty cell says so.
        s.selected = Place::Backpack(29);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert!(s.held().is_none());
        assert_eq!(s.message(), Some(InvError::Empty.message()));
    }

    #[test]
    fn activate_equips_and_takes_off() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(0);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(name_at(&ch, Place::Equipped(Slot::MainHand)), Some("Sword"));
        assert_eq!(name_at(&ch, Place::Backpack(0)), None);
        assert!(s.message().is_some_and(|m| m.contains("Sword")));

        s.selected = Place::Equipped(Slot::Chest);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert!(ch.inventory.equipped(Slot::Chest).is_none());
        let back = all_places().find(|&p| name_at(&ch, p) == Some("Chest"));
        assert!(matches!(back, Some(Place::Backpack(_))));

        // A potion goes onto the first free belt cell, with its key.
        s.selected = Place::Backpack(4);
        let out = s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(name_at(&ch, Place::Belt(0)), Some("Potion"));
        assert_eq!(s.message(), Some("Potion on the belt, key 1"));
        assert_eq!(out.drink, None, "moving it is not drinking it");
    }

    #[test]
    fn a_valuable_is_neither_worn_nor_used_and_says_what_it_is_for() {
        let mut ch = test_character();
        let mut ids = crate::items::ItemIds::starting_at(500);
        let kit = crate::loot::valuables_kit(ch.class, 1, 3, &mut ids);
        let at = ch.inventory.add(kit[0].clone()).unwrap();
        let before = ch.clone();
        let mut s = InventoryScreen::new();
        s.selected = at;
        let out = s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(ch, before, "nothing moved");
        assert_eq!(out.drink, None);
        assert_eq!(s.message(), Some(VALUABLE_NOT_WORN));
        // Its line says what it is and where to take it, in its rarity's
        // name, and fits the status bar.
        for item in &kit {
            let line = item.summary();
            assert!(line.starts_with(item.rarity.name()), "{line}");
            assert!(line.contains("jeweller") && line.len() <= 60, "{line}");
            assert!(item.slots().is_empty() && item.armour() == 0);
        }
        // It goes in the pack, never on the belt.
        assert_eq!(
            ch.inventory.move_item(at, Place::Belt(0)),
            Err(InvError::NotConsumable)
        );
    }

    #[test]
    fn ironfist_will_not_take_a_weapon_in_hand() {
        let mut ch = test_character();
        ch.class = Class::Monk;
        ch.run_trait = Some(Trait::Ironfist);
        let before = ch.clone();
        let hand = Place::Equipped(Slot::MainHand);
        let no = "Ironfist takes up no weapon";
        // Not by Enter...
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(0);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(s.message(), Some(no));
        assert_eq!(ch, before);
        // ...nor carried to the hand.
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(s.held(), Some(Place::Backpack(0)));
        s.selected = hand;
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(s.message(), Some(no));
        assert_eq!(ch, before);
        // Put down anywhere else, it goes.
        s.selected = Place::Backpack(20);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(name_at(&ch, Place::Backpack(20)), Some("Sword"));
        // Anything else is worn as ever.
        s.selected = Place::Equipped(Slot::Chest);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert!(ch.inventory.equipped(Slot::Chest).is_none());
        // Without the trait the Monk takes it up.
        ch.run_trait = None;
        s.selected = Place::Backpack(20);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(name_at(&ch, hand), Some("Sword"));
    }

    #[test]
    fn activating_a_belt_cell_asks_the_game_to_drink_it() {
        let mut ch = test_character();
        ch.inventory
            .move_item(Place::Backpack(4), Place::Belt(2))
            .unwrap();
        let mut s = InventoryScreen::new();
        s.selected = Place::Belt(2);
        let before = ch.clone();
        let out = s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(out.drink, Some(2));
        // The screen leaves the drinking, and what to say, to the game.
        assert_eq!(ch, before);
        assert_eq!(s.message(), None);
        s.tell("Potion  +20 health");
        assert_eq!(s.message(), Some("Potion  +20 health"));

        // A right click on the cell asks the same.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let click = press(|i| {
            i.cursor = Some(l.belt[2].center());
            i.right_click = true;
        });
        assert_eq!(s.update(&mut ch, &click, 0.016).drink, Some(2));

        // An empty belt cell asks nothing and says so.
        s.selected = Place::Belt(4);
        let out = s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(out.drink, None);
        assert_eq!(s.message(), Some(InvError::Empty.message()));
    }

    #[test]
    fn no_hint_or_message_promises_drinking_later() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(4);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert!(s.message().is_some_and(|m| !m.contains("later")));
    }

    #[test]
    fn a_new_character_draws_sensibly() {
        // Level 1, no trait, no perks, nothing carried or worn.
        for class in Class::ALL {
            let ch = Character::new("Tester", class);
            assert!(ch.perks.is_empty() && ch.run_trait.is_none());
            for (w, h) in SIZES {
                let mut ui = Ui::new(w, h);
                let s = InventoryScreen::new();
                s.draw(&mut ui, &ch, 1);
                assert!(ui.quad_count() > 500, "{class:?} {w}x{h}");
            }
            // Every action on an empty inventory is refused politely.
            let mut ch = ch;
            let before = ch.clone();
            let mut s = InventoryScreen::new();
            for place in [
                Place::Backpack(0),
                Place::Belt(0),
                Place::Equipped(Slot::MainHand),
            ] {
                s.selected = place;
                for input in [
                    press(|i| i.activate = true),
                    press(|i| i.pick = true),
                    press(|i| i.drop = true),
                ] {
                    let out = s.update(&mut ch, &input, 0.016);
                    assert!(out.dropped.is_empty() && out.drink.is_none());
                    assert_eq!(s.message(), Some(InvError::Empty.message()));
                }
            }
            assert_eq!(ch, before);
        }
    }

    #[test]
    fn two_hander_blocks_the_off_hand() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(5);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(name_at(&ch, Place::Equipped(Slot::MainHand)), Some("Bow"));
        assert!(ch.inventory.off_hand_blocked());
        // The arrows skip the off hand...
        for start in [Slot::Hands, Slot::RingLeft, Slot::Neck] {
            s.selected = Place::Equipped(start);
            s.update(&mut ch, &press(|i| i.right = true), 0.016);
            assert_ne!(s.selected(), Place::Equipped(Slot::OffHand));
        }
        // ...and it refuses to act if it is selected anyway.
        let before = ch.clone();
        s.selected = Place::Equipped(Slot::OffHand);
        for input in [
            press(|i| i.pick = true),
            press(|i| i.activate = true),
            press(|i| i.drop = true),
        ] {
            s.update(&mut ch, &input, 0.016);
            assert_eq!(ch, before);
            assert!(s.message().is_some_and(|m| m.contains("Bow")));
        }
        // Equipping the shield from the pack takes the bow off.
        s.selected = Place::Backpack(1);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(name_at(&ch, Place::Equipped(Slot::OffHand)), Some("Shield"));
        assert!(!ch.inventory.off_hand_blocked());
    }

    #[test]
    fn drop_returns_the_item() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(2);
        let out = s.update(&mut ch, &press(|i| i.drop = true), 0.016);
        assert_eq!(out.dropped.len(), 1);
        assert_eq!(out.dropped[0].name, "Helm");
        assert!(ch.inventory.get(Place::Backpack(2)).is_none());
        // Dropping while holding drops the held item.
        s.selected = Place::Backpack(1);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        s.selected = Place::Backpack(25);
        let out = s.update(&mut ch, &press(|i| i.drop = true), 0.016);
        assert_eq!(out.dropped[0].name, "Shield");
        assert!(s.held().is_none());
        // Nothing to drop.
        let out = s.update(&mut ch, &press(|i| i.drop = true), 0.016);
        assert!(out.dropped.is_empty());
        assert_eq!(s.message(), Some(InvError::Empty.message()));
    }

    #[test]
    fn refused_move_shows_a_message_and_changes_nothing() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(3);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        let before = ch.clone();
        s.selected = Place::Equipped(Slot::Head);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(ch, before);
        assert_eq!(s.message(), Some(InvError::WrongSlot.message()));
        assert_eq!(s.held(), Some(Place::Backpack(3)), "still held");
        // A sword onto the belt.
        let mut s = InventoryScreen::new();
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        s.selected = Place::Belt(2);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert_eq!(ch, before);
        assert_eq!(s.message(), Some(InvError::NotConsumable.message()));
    }

    #[test]
    fn messages_expire() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(29);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert!(s.message().is_some());
        s.update(&mut ch, &ScreenInput::default(), 1.0);
        assert!(s.message().is_some());
        s.update(&mut ch, &ScreenInput::default(), 1.1);
        assert!(s.message().is_none());
    }

    #[test]
    fn close_and_key_mapping() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        let out = s.update(&mut ch, &press(|i| i.close = true), 0.016);
        assert!(out.close);
        assert!(s.held().is_none(), "closing lets go");
        // So does its button, to a click and not to the mouse alone.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let on = press(|i| i.cursor = Some(l.close.center()));
        assert!(!s.update(&mut ch, &on, 0.016).close);
        let click = ScreenInput {
            left_click: true,
            ..on
        };
        assert!(s.update(&mut ch, &click, 0.016).close);

        type Check = fn(&ScreenInput) -> bool;
        let cases: [(KeyCode, Check); 10] = [
            (KeyCode::KeyI, |i| i.close),
            (KeyCode::Escape, |i| i.close),
            (KeyCode::ArrowUp, |i| i.up),
            (KeyCode::KeyS, |i| i.down),
            (KeyCode::KeyA, |i| i.left),
            (KeyCode::ArrowRight, |i| i.right),
            (KeyCode::Enter, |i| i.activate),
            (KeyCode::KeyE, |i| i.activate),
            (KeyCode::Space, |i| i.pick),
            (KeyCode::KeyX, |i| i.drop),
        ];
        for (key, check) in cases {
            let mut input = InputState::default();
            input.key(key, true);
            let si = ScreenInput::from_input(&input);
            assert!(check(&si), "{key:?}");
            assert!(si.cursor.is_none() && !si.left_click && !si.right_click);
        }
        assert_eq!(
            ScreenInput::from_input(&InputState::default()),
            ScreenInput::default()
        );
    }

    #[test]
    fn escape_lets_go_of_what_is_held_before_it_closes() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        let mut input = InputState::default();
        input.key(KeyCode::Escape, true);
        let escape = ScreenInput::from_input(&input);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        assert!(s.held().is_some());
        assert!(!s.update(&mut ch, &escape, 0.016).close);
        assert_eq!(s.held(), None);
        assert_eq!(name_at(&ch, Place::Backpack(0)), Some("Sword"));
        assert!(s.update(&mut ch, &escape, 0.016).close);
    }

    #[test]
    fn what_is_dragged_is_put_down_where_the_button_is_let_go() {
        let drag = |from: Place, to: Place| {
            let mut ch = test_character();
            let mut s = InventoryScreen::new();
            let down = ScreenInput {
                left_click: true,
                left_held: true,
                ..over(from)
            };
            s.update(&mut ch, &down, 0.016);
            assert_eq!(s.held(), Some(from));
            let along = ScreenInput {
                left_held: true,
                ..over(to)
            };
            s.update(&mut ch, &along, 0.016);
            assert_eq!(s.held(), Some(from), "still in hand");
            s.update(&mut ch, &over(to), 0.016);
            (ch, s)
        };
        let (helm, head) = (Place::Backpack(2), Place::Equipped(Slot::Head));
        let (ch, s) = drag(helm, head);
        assert_eq!((name_at(&ch, head), s.held()), (Some("Helm"), None));
        // Where it may not go, it is back where it was.
        let (ch, s) = drag(helm, Place::Equipped(Slot::Feet));
        assert_eq!((name_at(&ch, helm), s.held()), (Some("Helm"), None));
        assert!(s.message().is_some());
        // Let go where it was, it waits for the next click.
        let (ch, s) = drag(helm, helm);
        assert_eq!((name_at(&ch, helm), s.held()), (Some("Helm"), Some(helm)));
    }

    #[test]
    fn from_input_reads_the_mouse() {
        let mut input = InputState::default();
        input.set_cursor_pos(Some(Vec2::new(40.0, 50.0)));
        input.mouse_button(MouseButton::Left, true);
        let si = ScreenInput::from_input(&input);
        assert_eq!(si.cursor, Some(Vec2::new(40.0, 50.0)));
        assert!(si.left_click && !si.right_click);
        input.end_tick();
        input.mouse_button(MouseButton::Right, true);
        let si = ScreenInput::from_input(&input);
        assert!(
            !si.left_click && si.right_click,
            "a held button is not a new click"
        );
    }

    #[test]
    fn mouse_hover_and_clicks() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let at = |p: Place| l.cell(p).unwrap().center();
        let click = |p: Place, left: bool| {
            press(|i| {
                i.cursor = Some(at(p));
                i.left_click = left;
                i.right_click = !left;
            })
        };
        // Hovering sets the status target and moves the selection with it.
        s.update(
            &mut ch,
            &press(|i| i.cursor = Some(at(Place::Backpack(2)))),
            0.016,
        );
        assert_eq!(s.status_target(), Place::Backpack(2));
        assert_eq!(s.selected(), Place::Backpack(2));
        // Left click picks up, a second left click elsewhere places.
        s.update(&mut ch, &click(Place::Backpack(2), true), 0.016);
        assert_eq!(s.held(), Some(Place::Backpack(2)));
        let head = Place::Equipped(Slot::Head);
        s.update(&mut ch, &click(head, true), 0.016);
        assert_eq!(name_at(&ch, head), Some("Helm"));
        // Right click acts like activate: take the helm off again.
        s.update(&mut ch, &click(head, false), 0.016);
        assert!(ch.inventory.equipped(Slot::Head).is_none());
        // Arrow keys take the status bar back from a resting mouse.
        s.update(
            &mut ch,
            &press(|i| {
                i.cursor = Some(at(head));
                i.down = true;
            }),
            0.016,
        );
        assert_eq!(s.status_target(), s.selected());
        assert_ne!(s.selected(), head);
    }

    /// The mouse at the middle of `p`'s cell on the design-size screen.
    fn over(p: Place) -> ScreenInput {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        press(|i| i.cursor = Some(l.cell(p).unwrap().center()))
    }

    /// The mouse on the screen but off every cell and tile.
    fn over_nothing() -> ScreenInput {
        let pos = Vec2::new(1.0, 1.0);
        assert_eq!(hit_focus(&Layout::new(DESIGN_W, DESIGN_H), pos), None);
        press(|i| i.cursor = Some(pos))
    }

    /// `input` with a Shift + right click.
    fn drop_click(input: ScreenInput) -> ScreenInput {
        ScreenInput {
            right_click: true,
            shift: true,
            ..input
        }
    }

    #[test]
    fn the_keys_act_on_what_the_mouse_is_over() {
        // Moved there before the key, or in the same tick.
        for same_tick in [false, true] {
            let mut ch = test_character();
            let mut s = InventoryScreen::new();
            let mut key = |s: &mut InventoryScreen, p, f: fn(&mut ScreenInput)| {
                let mut input = over(p);
                if !same_tick {
                    s.update(&mut ch, &input, 0.016);
                    assert_eq!(s.focus(), Focus::Cell(p));
                }
                f(&mut input);
                let out = s.update(&mut ch, &input, 0.016);
                assert_eq!(s.focus(), Focus::Cell(p));
                (out, ch.clone())
            };
            let (out, ch) = key(&mut s, Place::Backpack(2), |i| i.drop = true);
            assert_eq!(out.dropped.len(), 1);
            assert_eq!(out.dropped[0].name, "Helm");
            assert_eq!(name_at(&ch, Place::Backpack(0)), Some("Sword"));
            let (_, ch) = key(&mut s, Place::Backpack(0), |i| i.activate = true);
            assert_eq!(name_at(&ch, Place::Equipped(Slot::MainHand)), Some("Sword"));
            key(&mut s, Place::Backpack(3), |i| i.pick = true);
            assert_eq!(s.held(), Some(Place::Backpack(3)));
            let (_, ch) = key(&mut s, Place::Backpack(20), |i| i.pick = true);
            assert_eq!(name_at(&ch, Place::Backpack(20)), Some("Ring"));
        }
    }

    #[test]
    fn a_resting_mouse_leaves_the_selection_to_the_arrows() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        let rest = over(Place::Backpack(2));
        s.update(&mut ch, &rest, 0.016);
        let right = ScreenInput {
            right: true,
            ..rest
        };
        s.update(&mut ch, &right, 0.016);
        for _ in 0..3 {
            s.update(&mut ch, &rest, 0.016);
            assert_eq!(s.selected(), Place::Backpack(3), "from where it was");
        }
        let drop = ScreenInput { drop: true, ..rest };
        let out = s.update(&mut ch, &drop, 0.016);
        assert_eq!(out.dropped[0].name, "Ring");
        assert_eq!(name_at(&ch, Place::Backpack(2)), Some("Helm"));
        // Off every cell the selection stays on the last.
        s.update(&mut ch, &over(Place::Backpack(1)), 0.016);
        s.update(&mut ch, &over_nothing(), 0.016);
        assert_eq!(s.selected(), Place::Backpack(1));
        // A click with the resting mouse takes it back.
        s.update(&mut ch, &rest, 0.016);
        s.update(&mut ch, &right, 0.016);
        let click = ScreenInput {
            left_click: true,
            ..rest
        };
        s.update(&mut ch, &click, 0.016);
        assert_eq!(s.selected(), Place::Backpack(2));
        assert_eq!(s.held(), Some(Place::Backpack(2)));
    }

    #[test]
    fn the_mouse_selects_a_blocked_off_hand_which_refuses() {
        let mut ch = test_character();
        ch.inventory.equip(Place::Backpack(5)).expect("the bow");
        let off = Place::Equipped(Slot::OffHand);
        let before = ch.clone();
        let acts: [fn(&mut ScreenInput); 6] = [
            |i| i.drop = true,
            |i| i.activate = true,
            |i| i.pick = true,
            |i| i.left_click = true,
            |i| i.right_click = true,
            |i| *i = drop_click(*i),
        ];
        for act in acts {
            let mut s = InventoryScreen::new();
            s.update(&mut ch, &over(off), 0.016);
            assert_eq!(s.focus(), Focus::Cell(off));
            assert_eq!(s.message(), None, "only pointed at");
            let mut input = over(off);
            act(&mut input);
            let out = s.update(&mut ch, &input, 0.016);
            let refused = ScreenOutcome {
                heard: Some(refused_cue()),
                ..ScreenOutcome::default()
            };
            assert_eq!(out, refused);
            assert_eq!(ch, before);
            assert_eq!(s.focus(), Focus::Cell(off));
            assert!(s.message().is_some_and(|m| m.contains("Bow")));
        }
    }

    #[test]
    fn hovering_never_selects_a_tile() {
        let mut ch = with_points(2);
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let base = ch.base;
        for tile in l.attributes.into_iter().chain([l.info[ARMOUR_TILE]]) {
            let mut s = InventoryScreen::new();
            s.update(&mut ch, &over(Place::Backpack(29)), 0.016);
            let mut input = press(|i| i.cursor = Some(tile.center()));
            s.update(&mut ch, &input, 0.016);
            assert!(!matches!(s.status_focus(), Focus::Cell(_)), "described");
            assert_eq!(s.focus(), Focus::Cell(Place::Backpack(29)));
            assert_eq!(s.tooltip_place(), None);
            input.activate = true;
            s.update(&mut ch, &input, 0.016);
            assert_eq!((ch.base, ch.points), (base, 2), "nothing spent");
        }
    }

    #[test]
    fn shift_right_click_drops_what_is_under_the_mouse() {
        let mut ch = test_character();
        ch.inventory
            .move_item(Place::Backpack(4), Place::Belt(2))
            .unwrap();
        let mut s = InventoryScreen::new();
        // From the pack, off the body and off the belt: dropped, not
        // equipped, taken off or drunk.
        for (place, name) in [
            (Place::Backpack(2), "Helm"),
            (Place::Equipped(Slot::Chest), "Chest"),
            (Place::Belt(2), "Potion"),
        ] {
            let items = ch.inventory.items().count();
            let out = s.update(&mut ch, &drop_click(over(place)), 0.016);
            assert_eq!(out.dropped.len(), 1);
            assert_eq!(out.dropped[0].name, name);
            assert_eq!(out.drink, None);
            assert_eq!(s.message(), Some(format!("Dropped {name}").as_str()));
            assert_eq!(s.focus(), Focus::Cell(place));
            assert_eq!(ch.inventory.items().count(), items - 1);
        }
        // An empty cell says so, as the key does.
        let before = ch.clone();
        let out = s.update(&mut ch, &drop_click(over(Place::Belt(2))), 0.016);
        let refused = ScreenOutcome {
            heard: Some(refused_cue()),
            ..ScreenOutcome::default()
        };
        assert_eq!(out, refused);
        assert_eq!(s.message(), Some(InvError::Empty.message()));
        // Off every cell, or on a tile, nothing at all happens.
        let tile = Layout::new(DESIGN_W, DESIGN_H).info[ARMOUR_TILE].center();
        for input in [over_nothing(), press(|i| i.cursor = Some(tile))] {
            let mut s = InventoryScreen::new();
            let out = s.update(&mut ch, &drop_click(input), 0.016);
            assert_eq!(out, ScreenOutcome::default());
            assert_eq!(s.message(), None);
            assert_eq!(ch, before);
        }
        // Without Shift a right click equips, and Shift alone does nothing.
        let sword = over(Place::Backpack(0));
        let shift = ScreenInput {
            shift: true,
            ..sword
        };
        s.update(&mut ch, &shift, 0.016);
        assert_eq!(ch, before);
        let click = ScreenInput {
            right_click: true,
            ..sword
        };
        let out = s.update(&mut ch, &click, 0.016);
        assert!(out.dropped.is_empty());
        assert_eq!(name_at(&ch, Place::Equipped(Slot::MainHand)), Some("Sword"));
    }

    #[test]
    fn shift_right_click_drops_the_held_item_wherever_the_mouse_is() {
        let tile = Layout::new(DESIGN_W, DESIGN_H).attributes[0].center();
        for input in [
            over(Place::Backpack(1)),
            over(Place::Backpack(25)),
            over_nothing(),
            press(|i| i.cursor = Some(tile)),
            ScreenInput::default(),
        ] {
            // The drop key in the same tick does not drop a second thing.
            for drop in [false, true] {
                let mut ch = test_character();
                let mut s = InventoryScreen::new();
                s.update(&mut ch, &over(Place::Backpack(3)), 0.016);
                s.update(&mut ch, &press(|i| i.pick = true), 0.016);
                assert_eq!(s.held(), Some(Place::Backpack(3)));
                let items = ch.inventory.items().count();
                let input = ScreenInput {
                    drop,
                    ..drop_click(input)
                };
                let out = s.update(&mut ch, &input, 0.016);
                assert_eq!(out.dropped.len(), 1);
                assert_eq!(out.dropped[0].name, "Ring");
                assert_eq!(s.held(), None);
                assert_eq!(s.message(), Some("Dropped Ring"));
                assert_eq!(ch.inventory.items().count(), items - 1);
            }
        }
    }

    #[test]
    fn from_input_reads_either_shift() {
        for key in [KeyCode::ShiftLeft, KeyCode::ShiftRight] {
            let mut input = InputState::default();
            input.key(key, true);
            // Held from before the click.
            input.end_tick();
            input.mouse_button(MouseButton::Right, true);
            let si = ScreenInput::from_input(&input);
            assert!(si.shift && si.right_click, "{key:?}");
            input.key(key, false);
            assert!(!ScreenInput::from_input(&input).shift);
        }
    }

    #[test]
    fn the_tooltip_is_for_what_the_latest_thing_used_is_on() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        // As it opens: the selection, also with the mouse lying off it.
        assert_eq!(s.tooltip_place(), Some(Place::Backpack(0)));
        s.update(&mut ch, &over_nothing(), 0.016);
        s.update(&mut ch, &over_nothing(), 0.016);
        assert_eq!(s.tooltip_place(), Some(Place::Backpack(0)));
        // The mouse: the cell under it, and nothing off every cell.
        let rest = over(Place::Backpack(2));
        s.update(&mut ch, &rest, 0.016);
        assert_eq!(s.tooltip_place(), Some(Place::Backpack(2)));
        s.update(&mut ch, &over_nothing(), 0.016);
        assert_eq!(s.tooltip_place(), None);
        s.update(&mut ch, &rest, 0.016);
        s.update(&mut ch, &ScreenInput::default(), 0.016);
        assert_eq!(s.tooltip_place(), None, "out of the window");
        // The arrows, with the mouse at rest on a cell or off them all.
        for at in [rest, over_nothing()] {
            s.update(&mut ch, &over(Place::Backpack(1)), 0.016);
            s.update(&mut ch, &rest, 0.016);
            s.update(&mut ch, &at, 0.016);
            s.update(&mut ch, &ScreenInput { right: true, ..at }, 0.016);
            s.update(&mut ch, &at, 0.016);
            assert_eq!(s.tooltip_place(), Some(Place::Backpack(3)));
        }
        // A click off every cell is a use of the mouse.
        let click = ScreenInput {
            left_click: true,
            ..over_nothing()
        };
        s.update(&mut ch, &click, 0.016);
        assert_eq!(s.tooltip_place(), None);
        // Not while something is held, by either.
        s.update(&mut ch, &rest, 0.016);
        s.update(&mut ch, &ScreenInput { pick: true, ..rest }, 0.016);
        assert!(s.held().is_some());
        assert_eq!(s.tooltip_place(), None);
        s.update(&mut ch, &over(Place::Backpack(1)), 0.016);
        assert_eq!(s.tooltip_place(), None);
        let out = s.update(&mut ch, &drop_click(rest), 0.016);
        assert_eq!(out.dropped.len(), 1);
        // The cell stays the tooltip's though what was in it is gone.
        assert_eq!(s.tooltip_place(), Some(Place::Backpack(2)));
        // The selection on a tile.
        s.selected = Place::Belt(0);
        s.update(&mut ch, &ScreenInput { up: true, ..rest }, 0.016);
        assert_eq!(s.focus(), Focus::Armour);
        assert_eq!(s.tooltip_place(), None);
    }

    #[test]
    fn opening_again_forgets_the_mouse_and_lets_go() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        s.update(&mut ch, &over(Place::Backpack(2)), 0.016);
        s.update(&mut ch, &press(|i| i.pick = true), 0.016);
        s.update(&mut ch, &over_nothing(), 0.016);
        s.opened();
        assert_eq!(s.held(), None);
        assert_eq!(s.tooltip_place(), Some(Place::Backpack(2)));
        s.update(&mut ch, &over_nothing(), 0.016);
        assert_eq!(s.tooltip_place(), Some(Place::Backpack(2)));
        // Lying on a cell as the screen opens, it points at that cell.
        s.opened();
        s.update(&mut ch, &over(Place::Backpack(1)), 0.016);
        assert_eq!(s.selected(), Place::Backpack(1));
        assert_eq!(s.tooltip_place(), Some(Place::Backpack(1)));
    }

    #[test]
    fn a_screen_changing_size_moves_the_cells_under_a_resting_mouse() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        let rest = over(Place::Backpack(2));
        s.update(&mut ch, &rest, 0.016);
        s.screen_size.set((2560, 1440));
        s.update(&mut ch, &rest, 0.016);
        let under = hit_test(&Layout::new(2560, 1440), rest.cursor.unwrap());
        assert_ne!(under, Some(Place::Backpack(2)));
        assert_eq!(s.tooltip_place(), under);
    }

    #[test]
    fn in_a_small_window_the_mouse_is_on_what_is_drawn_under_it() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        // 0.625 of the size it is laid out at, which is 1280 x 960.
        s.draw(&mut Ui::new(800, 600), &ch, 1);
        let l = Layout::new(1280, 960);
        for place in [Place::Backpack(9), Place::Belt(0), Place::Backpack(2)] {
            let mut over = over(place);
            over.cursor = Some(l.cell(place).unwrap().center() * 0.625);
            s.update(&mut ch, &over, 0.016);
            assert_eq!(s.tooltip_place(), Some(place));
        }
    }

    #[test]
    fn fit_truncates_to_width() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let body = l.body();
        assert_eq!(body.fit("Short", 1000.0), "Short");
        let cut = body.fit("A very long item name indeed", 120.0);
        assert!(cut.ends_with(".."));
        assert!(body.width(&cut) <= 120.0);
        assert_eq!(body.fit("Anything", 1.0), "");
        // It measures the spaced capitals it draws, not plain lower case.
        let spaced = body.width("Short");
        assert_eq!(spaced, body.width("SHORT"));
        assert!(spaced > Ui::text_size(2, "Short").0 as f32);
        let cut = body.fit("Short", spaced - 1.0);
        assert!(cut.ends_with("..") && body.width(&cut) < spaced);
    }

    #[test]
    fn the_screen_letters_as_the_hud_does() {
        // Capitals, spaced: small text as the HUD's labels and numbers,
        // headings as its arrival banner.
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let s = hud::scale_for(w, h);
            assert_eq!(l.scale, s, "{w}x{h}");
            assert_eq!(l.label().scale, s);
            assert_eq!(l.label().spacing, hud::LABEL_SPACING * s);
            assert_eq!(l.small(), Lettering::plain(s));
            assert_eq!(l.title(), Lettering::title(s));
            assert_eq!(l.body().spacing, hud::PLAIN_SPACING * l.body().scale);
        }
        // Mixed case goes down as spaced capitals.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let mut ui = Ui::new(DESIGN_W, DESIGN_H);
        l.body().draw(&mut ui, 0.0, 0.0, BONE, "Ab");
        let mut caps = Ui::new(DESIGN_W, DESIGN_H);
        caps.text_spaced(0.0, 0.0, 2, 2, BONE, "AB");
        assert_eq!(format!("{ui:?}"), format!("{caps:?}"));
    }

    #[test]
    fn drawing_works_for_every_class_and_size() {
        for class in Class::ALL {
            let ch = crate::items::sample_character(class, 1);
            for (w, h) in SIZES {
                let mut ui = Ui::new(w, h);
                let mut s = InventoryScreen::new();
                s.held = Some(Place::Backpack(0));
                s.say("A message");
                s.draw(&mut ui, &ch, 1);
                assert!(ui.quad_count() > 500);
            }
        }
    }

    /// A sample character of the class whose trait `t` is, with it for the
    /// run and `count` stored, stacked or taken.
    fn with_trait(t: Trait, count: u32) -> Character {
        let mut ch = crate::items::sample_character(t.class(), 1);
        ch.run_trait = Some(t);
        let state = &mut ch.trait_state;
        (state.rage, state.stacks, state.surges) = (count as f32, count, count);
        ch
    }

    /// Every way the sheet's trait and passive can stand: each class with
    /// no trait, each trait empty and at its fullest, and rage burning.
    fn every_gift_case() -> Vec<Character> {
        let mut cases: Vec<Character> = Class::ALL
            .into_iter()
            .map(|c| {
                let mut ch = crate::items::sample_character(c, 1);
                ch.run_trait = None;
                ch
            })
            .collect();
        for t in Trait::ALL {
            cases.push(with_trait(t, 0));
            cases.push(with_trait(t, traits::STACK_MAX));
        }
        let mut burning = with_trait(Trait::Bloodinfused, 150);
        traits::loose(&mut burning);
        burning.trait_state.rage = traits::RAGE_MAX;
        cases.push(burning);
        cases
    }

    #[test]
    fn what_a_trait_stands_at() {
        let standing = |t, n| trait_standing(&with_trait(t, n));
        assert_eq!(
            standing(Trait::Bloodinfused, 90).as_deref(),
            Some("Rage 90 of 150")
        );
        assert_eq!(
            standing(Trait::Alexithymia, 7).as_deref(),
            Some("7 kills stacked")
        );
        assert_eq!(
            standing(Trait::Alexithymia, 1).as_deref(),
            Some("1 kill stacked")
        );
        assert_eq!(
            standing(Trait::Powersurge, 7).as_deref(),
            Some("Surges 7 of 20")
        );
        assert_eq!(
            standing(Trait::Powersurge, 99).as_deref(),
            Some("Surges 20 of 20")
        );
        assert_eq!(standing(Trait::BigGameHunter, 9), None);
        assert_eq!(standing(Trait::Believer, 9), None);
        // Loosed, the store empties and what burns is told too.
        let mut ch = with_trait(Trait::Bloodinfused, 90);
        traits::loose(&mut ch);
        assert_eq!(
            trait_standing(&ch).as_deref(),
            Some("Rage 0 of 150, 90 burning")
        );
        // No trait, or one not of the class: nothing.
        assert_eq!(trait_standing(&test_character()), None);
        let mut odd = with_trait(Trait::Powersurge, 7);
        odd.class = Class::Ranger;
        assert_eq!(trait_standing(&odd), None);
    }

    #[test]
    fn the_sheet_says_what_was_given() {
        // Nothing for a Barbarian or Ranger with no trait; the Mage always
        // has the passive.
        assert!(gifts(&Character::new("T", Class::Barbarian)).is_empty());
        assert!(gifts(&Character::new("T", Class::Ranger)).is_empty());
        let mage = gifts(&Character::new("T", Class::Mage));
        assert_eq!(mage.len(), 1);
        assert_eq!(mage[0].kind, "Passive");
        assert_eq!(mage[0].name, "Cracked the Books");
        // The trait first, with what it gives, costs and stands at.
        let surge = gifts(&with_trait(Trait::Powersurge, 7));
        assert_eq!(surge.len(), 2);
        assert_eq!(surge[0].kind, "Trait");
        assert_eq!(surge[0].gives, Trait::Powersurge.gives());
        assert_eq!(surge[0].costs, Trait::Powersurge.costs());
        assert_eq!(surge[0].standing.as_deref(), Some("Surges 7 of 20"));
        let hunter = gifts(&with_trait(Trait::BigGameHunter, 0));
        assert_eq!(hunter.len(), 1);
        assert!(hunter[0].costs.is_none() && hunter[0].standing.is_none());
        // What it costs is set apart in blood.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let placed = gifts_layout(&l, &surge);
        let cost = &placed.gifts[0].texts.last().expect("text");
        assert_eq!(cost.color, BLOOD_BRIGHT);
        assert!(cost.text.to_lowercase().contains("less maximum health"));
    }

    #[test]
    fn the_trait_and_passive_fit_under_the_perks() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            // Inside the plate, clear of its trim and corner rivets.
            let inside = l.perks.inset(4.0 * k);
            for ch in every_gift_case() {
                let given = gifts(&ch);
                let g = gifts_layout(&l, &given);
                let what = format!("{w}x{h} {:?} {:?}", ch.class, ch.run_trait);
                assert_eq!(g.gifts.len(), given.len(), "{what}");
                if given.is_empty() {
                    // Nothing given: the perks have the plate as before.
                    assert_eq!(g.perks, l.perks, "{what}");
                    assert!(g.rule.is_none());
                    continue;
                }
                let rule = g.rule.expect("a rule over them");
                assert!(inside.encloses(&rule), "{what}");
                assert_eq!(g.perks.bottom(), rule.y, "{what}");
                for (i, gift) in g.gifts.iter().enumerate() {
                    let b = gift.bounds;
                    assert!(inside.encloses(&b), "{what}: {b:?} out of the plate");
                    assert!(b.y > rule.bottom(), "{what}: on the rule");
                    assert!(b.encloses(&gift.marker), "{what}");
                    for (j, t) in gift.texts.iter().enumerate() {
                        assert!(b.encloses(&t.rect), "{what}: {:?} overflows", t.text);
                        assert!(!t.rect.overlaps(&gift.marker), "{what}");
                        // The real words all fit, none cut short.
                        assert!(!t.text.ends_with(".."), "{what}: {:?} cut", t.text);
                        assert_eq!(t.rect.w, t.lettering.width(&t.text), "{what}");
                        for u in &gift.texts[j + 1..] {
                            assert!(
                                !t.rect.overlaps(&u.rect),
                                "{what}: {:?} on {:?}",
                                t.text,
                                u.text
                            );
                        }
                    }
                    for other in &g.gifts[i + 1..] {
                        assert!(!b.overlaps(&other.bounds), "{what}");
                        assert!(other.bounds.y >= b.bottom() + 4.0 * k, "{what}: air");
                    }
                }
                // The perks keep two rows: a class's four perks still show,
                // clear of the rule.
                let row = PERK_ROW * k;
                let rows = ((g.perks.h - 8.0 * k) / row).floor();
                assert!(rows >= 2.0, "{what}: {rows} rows");
                let last_text = g.perks.y + 6.0 * k + row + 5.0 * k + l.body().height();
                assert!(last_text < rule.y, "{what}");
            }
        }
    }

    #[test]
    fn wrapping_breaks_at_spaces_and_cuts_the_last_line() {
        let lt = Lettering::plain(1);
        let room = lt.width("Each kill by magic");
        let lines = wrap_text(lt, "Each kill by magic adds 2 Wisdom and 1 more.", room, 2);
        assert_eq!(lines[0], "Each kill by magic");
        assert!(lines[1].ends_with("..") && lt.width(&lines[1]) <= room);
        assert_eq!(wrap_text(lt, "Short", room, 2), vec!["Short".to_string()]);
        assert!(wrap_text(lt, "", room, 2).is_empty());
        assert_eq!(
            wrap_text(lt, "one two", 1000.0, 1),
            vec!["one two".to_string()]
        );
        // The gaps between facts are kept, but never start or end a line.
        let facts = "Floor 3/5   40 coin   7 slain";
        assert_eq!(wrap_text(lt, facts, 1000.0, 2), vec![facts.to_string()]);
        let room = lt.width("Floor 3/5   40 coin  ");
        assert_eq!(
            wrap_text(lt, facts, room, 2),
            vec!["Floor 3/5   40 coin".to_string(), "7 slain".to_string()]
        );
    }

    #[test]
    fn drawing_with_a_trait_works_at_every_size() {
        for (w, h) in SIZES {
            for ch in every_gift_case() {
                let mut ui = Ui::new(w, h);
                InventoryScreen::new().draw(&mut ui, &ch, 1);
                assert!(ui.quad_count() > 500);
            }
            // The trait and passive add to the sheet; a character without
            // either draws as before.
            let count = |ch: &Character| {
                let mut ui = Ui::new(w, h);
                InventoryScreen::new().draw(&mut ui, ch, 1);
                ui.quad_count()
            };
            let mut plain = crate::items::sample_character(Class::Barbarian, 1);
            plain.run_trait = None;
            assert!(count(&with_trait(Trait::Bloodinfused, 90)) > count(&plain));
        }
    }

    /// The test character with `n` attribute points to spend.
    fn with_points(n: u32) -> Character {
        let mut ch = test_character();
        ch.points = n;
        ch
    }

    fn click_at(pos: Vec2) -> ScreenInput {
        press(|i| {
            i.cursor = Some(pos);
            i.left_click = true;
        })
    }

    #[test]
    fn clicking_a_plus_spends_a_point() {
        let mut ch = with_points(3);
        let mut s = InventoryScreen::new();
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let a = Attribute::Strength;
        let before = ch.attributes().get(a);
        let base = ch.base.get(a);
        s.update(&mut ch, &click_at(l.plus[a.index()].center()), 0.016);
        assert_eq!(ch.points, 2);
        assert_eq!(ch.base.get(a), base + 1);
        assert_eq!(ch.attributes().get(a), before + 1);
        let said = format!("Strength raised to {}", before + 1);
        assert_eq!(s.message(), Some(said.as_str()));
        assert_eq!(s.status_focus(), Focus::Attribute(a));
        // Every other attribute is as it was.
        for other in Attribute::ALL.into_iter().filter(|&o| o != a) {
            assert_eq!(ch.base.get(other), test_character().base.get(other));
        }

        // A click on the tile away from its "+" spends nothing.
        let tile = l.attributes[Attribute::Wisdom.index()];
        let body = Vec2::new(tile.x + 10.0, tile.bottom() - 10.0);
        let kept = ch.clone();
        s.update(&mut ch, &click_at(body), 0.016);
        assert_eq!(ch, kept);
        // Nor does a right click on the "+".
        let right = press(|i| {
            i.cursor = Some(l.plus[0].center());
            i.right_click = true;
        });
        s.update(&mut ch, &right, 0.016);
        assert_eq!(ch, kept);

        // The last two points, on different attributes; then the buttons do
        // nothing.
        s.update(&mut ch, &click_at(l.plus[1].center()), 0.016);
        s.update(&mut ch, &click_at(l.plus[5].center()), 0.016);
        assert_eq!(ch.points, 0);
        let spent = ch.clone();
        s.update(&mut ch, &click_at(l.plus[1].center()), 0.016);
        assert_eq!(ch, spent);
        assert_eq!(s.focus(), Focus::Cell(Place::Backpack(0)), "back to a cell");
    }

    #[test]
    fn the_plus_works_at_every_size() {
        for (w, h) in SIZES {
            let mut ch = with_points(1);
            let mut s = InventoryScreen::new();
            s.draw(&mut Ui::new(w, h), &ch, 1);
            let l = Layout::new(w, h);
            let vit = Attribute::Vitality.index();
            s.update(&mut ch, &click_at(l.plus[vit].center()), 0.016);
            assert_eq!(ch.points, 0, "{w}x{h}");
            assert_eq!(
                ch.base.get(Attribute::Vitality),
                test_character().base.get(Attribute::Vitality) + 1
            );
        }
    }

    #[test]
    fn nothing_is_spent_without_points() {
        let mut ch = test_character();
        assert_eq!(ch.points, 0);
        let mut s = InventoryScreen::new();
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let before = ch.clone();
        for b in l.plus {
            s.update(&mut ch, &click_at(b.center()), 0.016);
        }
        assert_eq!(ch, before);
        assert_eq!(s.message(), None);
        // The keyboard never lands on an attribute tile, whatever it
        // presses; the Armour tile it may, and Enter there spends nothing.
        s.selected = Place::Belt(0);
        for input in [
            press(|i| i.up = true),
            press(|i| i.activate = true),
            press(|i| i.up = true),
            press(|i| i.left = true),
            press(|i| i.right = true),
        ] {
            s.update(&mut ch, &input, 0.016);
            let focus = s.focus();
            assert!(!matches!(focus, Focus::Attribute(_)), "{focus:?}");
            if input.activate {
                assert_eq!((focus, s.message()), (Focus::Armour, None));
            }
        }
        assert_eq!(ch, before);
    }

    #[test]
    fn hovering_a_tile_describes_it() {
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let tile = l.attributes[Attribute::Vitality.index()];
        s.update(&mut ch, &press(|i| i.cursor = Some(tile.center())), 0.016);
        assert_eq!(s.status_focus(), Focus::Attribute(Attribute::Vitality));
        assert_eq!(s.focus(), Focus::Cell(Place::Backpack(0)), "hover only");
        assert_eq!(s.status_target(), Place::Backpack(0));
        let (title, detail, left) = attribute_status(&ch, Attribute::Vitality, true);
        assert_eq!(title, "Vitality");
        assert_eq!(detail, "Governs health and regeneration");
        assert_eq!(left, None);
        let (_, detail, _) = attribute_status(&ch, Attribute::Agility, true);
        assert_eq!(detail, "Governs pace and stamina");
        // Wisdom shortens a skill's cooldown, and says so.
        let (_, detail, _) = attribute_status(&ch, Attribute::Wisdom, true);
        assert_eq!(detail, "Governs spell power, cooldowns");

        // With points, how to spend them and how many are left.
        ch.points = 3;
        let (_, detail, left) = attribute_status(&ch, Attribute::Strength, true);
        assert_eq!(detail, "Governs damage   Raise it with Enter or +");
        assert_eq!(left.as_deref(), Some("3 points left"));
        // Each attribute's words, with how to raise it, in the status bar's
        // own lettering at every size, none dropped to the small.
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let room = l.status.w - 24.0 * l.k();
            for a in Attribute::ALL {
                let (_, detail, _) = attribute_status(&ch, a, true);
                assert_eq!(
                    status_detail_lettering(&l, &detail, room),
                    l.body(),
                    "{a:?}"
                );
            }
        }
        ch.points = 1;
        let (_, _, left) = attribute_status(&ch, Attribute::Strength, true);
        assert_eq!(left.as_deref(), Some("1 point left"));
        assert_eq!(points_to_spend(1), "1 point to spend");
        assert_eq!(points_to_spend(3), "3 points to spend");
    }

    /// Every cell and tile the selection reaches from the start, with the
    /// tiles in play.
    fn reachable_with_tiles() -> Vec<Focus> {
        let start = InventoryScreen::new().focus();
        let mut seen = vec![start];
        let mut queue = vec![start];
        while let Some(f) = queue.pop() {
            for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let n = navigate_focus(f, d, false, true);
                if !seen.contains(&n) {
                    seen.push(n);
                    queue.push(n);
                }
            }
        }
        seen
    }

    #[test]
    fn navigation_reaches_the_tiles_with_points() {
        let seen = reachable_with_tiles();
        for p in all_places() {
            assert!(seen.contains(&Focus::Cell(p)), "{p:?} unreachable");
        }
        for a in Attribute::ALL {
            assert!(seen.contains(&Focus::Attribute(a)), "{a:?} unreachable");
        }
        // The tiles sit in a row: left and right walk along it.
        let go = |f, d| navigate_focus(f, d, false, true);
        for pair in Attribute::ALL.windows(2) {
            let (a, b) = (Focus::Attribute(pair[0]), Focus::Attribute(pair[1]));
            assert_eq!(go(a, Dir::Right), b);
            assert_eq!(go(b, Dir::Left), a);
        }
        // Up from the belt reaches the Armour tile on the way, then them,
        // and down comes back the same way.
        let str_tile = Focus::Attribute(Attribute::Strength);
        let belt = Focus::Cell(Place::Belt(0));
        assert_eq!(go(belt, Dir::Up), Focus::Armour);
        assert_eq!(go(Focus::Armour, Dir::Up), str_tile);
        assert_eq!(go(str_tile, Dir::Down), Focus::Armour);
        assert!(matches!(
            go(Focus::Armour, Dir::Down),
            Focus::Cell(Place::Belt(_))
        ));
        // Without the attribute tiles, up from the Armour tile goes on to
        // the paper doll; and the cells alone go from the belt to a cell.
        let no_tiles = |f, d| navigate_focus(f, d, false, false);
        assert_eq!(no_tiles(belt, Dir::Up), Focus::Armour);
        assert!(matches!(
            no_tiles(Focus::Armour, Dir::Up),
            Focus::Cell(Place::Equipped(_))
        ));
        assert_ne!(navigate(Place::Belt(0), Dir::Up, false), Place::Belt(0));
    }

    #[test]
    fn keyboard_reaches_a_tile_and_spends() {
        let mut ch = with_points(3);
        let mut s = InventoryScreen::new();
        s.selected = Place::Belt(0);
        s.update(&mut ch, &press(|i| i.up = true), 0.016);
        assert_eq!(s.focus(), Focus::Armour, "on the way");
        s.update(&mut ch, &press(|i| i.up = true), 0.016);
        assert_eq!(s.focus(), Focus::Attribute(Attribute::Strength));
        assert_eq!(s.selected(), Place::Belt(0), "the cell it came from");
        assert_eq!(s.status_focus(), s.focus());
        s.update(&mut ch, &press(|i| i.right = true), 0.016);
        assert_eq!(s.focus(), Focus::Attribute(Attribute::Vitality));
        let vit = ch.base.get(Attribute::Vitality);
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(ch.base.get(Attribute::Vitality), vit + 1);
        assert_eq!(ch.points, 2);
        let said = format!(
            "Vitality raised to {}",
            ch.attributes().get(Attribute::Vitality)
        );
        assert_eq!(s.message(), Some(said.as_str()));
        // Still there, with points left: Enter again spends again.
        assert_eq!(s.focus(), Focus::Attribute(Attribute::Vitality));
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(ch.base.get(Attribute::Vitality), vit + 2);

        // Picking up and dropping on a tile leave the remembered cell alone.
        ch.inventory
            .move_item(Place::Backpack(4), Place::Belt(0))
            .unwrap();
        let before = ch.clone();
        for input in [press(|i| i.pick = true), press(|i| i.drop = true)] {
            let out = s.update(&mut ch, &input, 0.016);
            assert!(out.dropped.is_empty());
        }
        assert_eq!(ch, before);
        assert_eq!(s.held(), None);

        // Down goes back to the item cells, by the Armour tile.
        s.update(&mut ch, &press(|i| i.down = true), 0.016);
        assert_eq!(s.focus(), Focus::Armour);
        s.update(&mut ch, &press(|i| i.down = true), 0.016);
        assert!(matches!(s.focus(), Focus::Cell(_)));
    }

    #[test]
    fn focus_falls_back_when_points_run_out() {
        let mut ch = with_points(1);
        let mut s = InventoryScreen::new();
        s.selected = Place::Belt(2);
        for _ in 0..2 {
            s.update(&mut ch, &press(|i| i.up = true), 0.016);
        }
        let Focus::Attribute(a) = s.focus() else {
            panic!("up from the belt reaches a tile");
        };
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(ch.points, 0);
        assert_eq!(s.focus(), Focus::Cell(Place::Belt(2)));
        assert!(s.message().is_some_and(|m| m.starts_with(a.name())));
        // Enter now acts on the cell again, not the tile.
        let before = ch.base;
        s.update(&mut ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(ch.base, before);
        assert_eq!(s.message(), Some(InvError::Empty.message()));

        // Points gone some other way also send the selection back.
        let mut ch = with_points(2);
        let mut s = InventoryScreen::new();
        s.selected = Place::Belt(0);
        for _ in 0..2 {
            s.update(&mut ch, &press(|i| i.up = true), 0.016);
        }
        assert!(matches!(s.focus(), Focus::Attribute(_)));
        ch.points = 0;
        s.update(&mut ch, &ScreenInput::default(), 0.016);
        assert_eq!(s.focus(), Focus::Cell(Place::Belt(0)));
    }

    #[test]
    fn clicking_a_cell_takes_the_selection_off_a_tile() {
        let mut ch = with_points(2);
        let mut s = InventoryScreen::new();
        s.selected = Place::Belt(0);
        s.update(&mut ch, &press(|i| i.up = true), 0.016);
        let l = Layout::new(DESIGN_W, DESIGN_H);
        s.update(&mut ch, &click_at(l.pack[7].center()), 0.016);
        assert_eq!(s.focus(), Focus::Cell(Place::Backpack(7)));
    }

    #[test]
    fn plus_buttons_and_points_note_fit_their_places() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            for (i, (b, tile)) in l.plus.iter().zip(l.attributes).enumerate() {
                assert!(tile.encloses(b), "{w}x{h}: + {i} outside its tile");
                // Clear of the label and of a three-digit value.
                let cx = tile.center().x;
                let (lw, lh) = (l.body().width("WIS"), l.body().height());
                let label = Rect::new(cx - lw / 2.0, tile.y + 7.0 * k, lw, lh);
                let (vw, vh) = (l.big().width("999"), l.big().height());
                let value = Rect::new(cx - vw / 2.0, tile.y + 29.0 * k, vw, vh);
                assert!(tile.inset(4.0 * k).encloses(&value), "{w}x{h}: value");
                assert!(!b.overlaps(&label), "{w}x{h}: + {i} on the label");
                assert!(!b.overlaps(&value), "{w}x{h}: + {i} on the value");
                // And clear of the corner rivets.
                let rivet = Rect::new(tile.right() - 4.0 * k, tile.y + 2.0 * k, 2.0 * k, 2.0 * k);
                assert!(!b.overlaps(&rivet), "{w}x{h}: + {i} on a rivet");
            }
            assert!(l.panel.encloses(&l.points));
            for other in [l.close, l.portrait, l.perks, l.status, l.doll]
                .into_iter()
                .chain(l.attributes)
                .chain(l.info)
                .chain(l.cells().map(|(_, r)| r))
            {
                assert!(
                    !l.points.overlaps(&other),
                    "{w}x{h}: points note on {other:?}"
                );
            }
            for b in l.plus {
                for (p, r) in l.cells() {
                    assert!(!b.overlaps(&r), "{w}x{h}: + on {p:?}");
                }
            }
        }
    }

    #[test]
    fn the_sheet_shows_stamina_when_rested() {
        // Agility's say in it, class by class (spec 4.6).
        for (class, stamina) in [
            (Class::Barbarian, "78"),
            (Class::Ranger, "84"),
            (Class::Mage, "78"),
        ] {
            let ch = Character::new("", class);
            let (_, label, value) = &info_tiles(&ch)[3];
            assert_eq!(
                (*label, value.as_str()),
                ("Max stamina", stamina),
                "{class:?}"
            );
        }
        // A point spent there shows at once.
        let mut ch = Character::new("", Class::Ranger);
        ch.points = 1;
        assert!(ch.spend_point(Attribute::Agility));
        assert_eq!(info_tiles(&ch)[3].2, "85");
        assert_eq!(max_stamina_text(&ch), "85");
    }

    #[test]
    fn info_tiles_hold_their_words_and_values() {
        let ch = test_character();
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            for (i, ((_, label, _), r)) in info_tiles(&ch).into_iter().zip(l.info).enumerate() {
                let tx = r.x + 54.0 * k;
                let max_w = r.right() - tx - 10.0 * k;
                assert!(l.label().width(label) <= max_w, "{label} at {w}x{h}");
                // The widest values each tile should show whole.
                let widest = match i {
                    0 => "99999 / 99999",
                    1 | 2 => "999 / 999",
                    6 => "9999999",
                    _ => "999-999",
                };
                assert_eq!(info_value(l.body(), widest, max_w), widest, "{w}x{h}");
            }
            // Health past a thousand drops the spaces rather than its end.
            let health = l.info[1];
            let max_w = health.right() - health.x - 64.0 * k;
            assert_eq!(info_value(l.body(), "1040 / 1040", max_w), "1040/1040");
        }
        // Health, mana and stamina share a row; experience has one alone.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        assert_eq!(l.info[0].w, l.d(0.0, 0.0, INFO_W, 0.0).w);
        assert!(l.info[1].y == l.info[2].y && l.info[2].y == l.info[3].y);
        assert!(l.info[1].y > l.info[0].bottom() && l.info[4].y > l.info[3].bottom());
        assert!(l.info[6].bottom() < l.perks.y);
    }

    /// The Armour tile's points as drawn on the tile `r` in `l`.
    fn armour_value(l: &Layout, r: Rect, armour: u32) -> String {
        let max_w = r.right() - r.x - (INFO_TEXT_X + INFO_TEXT_PAD) * l.k();
        info_value(l.body(), &armour.to_string(), max_w)
    }

    #[test]
    fn the_armour_tile_gives_the_share_of_an_ordinary_blow_it_turns() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let r = l.info[ARMOUR_TILE];
        assert_eq!(info_tiles(&test_character())[ARMOUR_TILE].1, "Armour");
        // The blow is a bare-handed skeleton's on the floor faced, and
        // as many points as it weighs turn half of it.
        let blow = ordinary_blow(1);
        assert_eq!(blow, EnemyKind::Skeleton.base().damage);
        let half = (combat::ARMOUR_WEIGHT * blow).round() as u32;
        let note = armour_tile_note(&l, r, &half.to_string(), half, 1).expect("room for it");
        assert_eq!(note.text, "turns 50%");
        // The share is the fight's own, for every kit and floor.
        for depth in [1, 2, 5, 6, 13, 40] {
            let blow = combat::enemy_stats(EnemyKind::Skeleton, false, depth).damage;
            assert_eq!(ordinary_blow(depth), blow);
            for armour in [0, 1, 6, 25, 64, 150, 400, 999, 1234, 9999] {
                let want = (combat::turned(armour as f32, blow) * 100.0).round() as u32;
                assert_eq!(turned_percent(armour, blow), want);
                let value = armour_value(&l, r, armour);
                let note = armour_tile_note(&l, r, &value, armour, depth).expect("a note");
                let shown = note.text.trim_start_matches("turns ");
                assert_eq!(shown, format!("{want}%"), "{armour} at depth {depth}");
            }
        }
        // Without armour nothing is turned; past the cap no more is.
        let value = armour_value(&l, r, 0);
        assert_eq!(
            armour_tile_note(&l, r, &value, 0, 1).unwrap().text,
            "turns 0%"
        );
        let value = armour_value(&l, r, 999);
        assert_eq!(
            armour_tile_note(&l, r, &value, 999, 1).unwrap().text,
            "turns 75%"
        );
        // The same points turn less of the heavier blows deeper down.
        assert!(turned_percent(40, ordinary_blow(10)) < turned_percent(40, ordinary_blow(1)));
    }

    #[test]
    fn the_armour_tile_s_share_fits_beside_its_points_at_every_size() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            let r = l.info[ARMOUR_TILE];
            let tx = r.x + INFO_TEXT_X * k;
            let room = Rect::new(tx, r.y, r.right() - INFO_TEXT_PAD * k - tx, r.h);
            let label = Rect::new(
                tx,
                r.y + 6.0 * k,
                l.label().width("Armour"),
                l.label().height(),
            );
            // Nothing, the cap reached, and four and five digits of armour.
            for armour in [0, 7, 99, 999, 1234, 99999] {
                let value = armour_value(&l, r, armour);
                assert_eq!(value, armour.to_string(), "{w}x{h}: the points whole");
                let (vw, vh) = (l.body().width(&value), l.body().height());
                let points = Rect::new(tx, r.y + INFO_VALUE_Y * k, vw, vh);
                let note = armour_tile_note(&l, r, &value, armour, 3)
                    .unwrap_or_else(|| panic!("{w}x{h}: no room for {armour}'s share"));
                let at = note.rect;
                assert!(room.encloses(&at), "{w}x{h}: {armour}'s share off the tile");
                assert!(
                    !at.overlaps(&points),
                    "{w}x{h}: {armour}'s share on its points"
                );
                assert!(
                    !at.overlaps(&label),
                    "{w}x{h}: {armour}'s share on the label"
                );
                assert!(
                    at.x >= points.right() + 6.0 * k,
                    "{w}x{h}: {armour} crowded"
                );
                // Level with the points' foot, so they read as one line.
                assert_eq!(at.bottom(), points.bottom(), "{w}x{h}");
                // Up to three digits the word is said too.
                if armour < 1000 {
                    assert!(note.text.starts_with("turns "), "{w}x{h}: {}", note.text);
                }
            }
        }
    }

    #[test]
    fn the_armour_tile_is_pointed_at_and_explained_in_the_status_bar() {
        // Hovering it describes it, and leaves the selection where it was.
        let mut ch = test_character();
        let mut s = InventoryScreen::new();
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let tile = l.info[ARMOUR_TILE];
        assert_eq!(hit_focus(&l, tile.center()), Some(Focus::Armour));
        s.update(&mut ch, &press(|i| i.cursor = Some(tile.center())), 0.016);
        assert_eq!(s.status_focus(), Focus::Armour);
        assert_eq!(s.focus(), Focus::Cell(Place::Backpack(0)), "hover only");
        assert_eq!(l.focus_rect(Focus::Armour), Some(tile));
        // The keyboard reaches it with no points to spend, and stays.
        assert!(reachable_with_tiles().contains(&Focus::Armour));
        s.selected = Place::Belt(0);
        s.update(&mut ch, &press(|i| i.up = true), 0.016);
        assert_eq!(s.focus(), Focus::Armour);
        s.update(&mut ch, &ScreenInput::default(), 0.016);
        assert_eq!(s.focus(), Focus::Armour, "no points needed");

        // A chest of 6 on the first floor: the shares of a ghoul's blow (16),
        // a skeleton's (21) and a brute's (44), and the cap.
        assert_eq!(ch.inventory.armour(), 6);
        let (title, color, detail, tag) = armour_status(6, 1);
        assert_eq!((title.as_str(), color), ("Armour", GOLD));
        assert_eq!(
            detail,
            "Turns 12% of a ghoul's blow, 10% of a skeleton's and 5% of a brute's"
        );
        assert_eq!(tag, vec![("75% at most".to_string(), DIM_TEXT)]);
        // Each share is the fight's own; on a boss floor the heaviest blow
        // is the boss's of that layer.
        for (depth, heavy, name) in [
            (2, EnemyKind::Brute, "a brute"),
            (5, EnemyKind::Lord, "a lord"),
            (7, EnemyKind::TombGuardian, "a guardian"),
            (10, EnemyKind::BoneAbbot, "an abbot"),
            (12, EnemyKind::Broodmother, "a broodmother"),
            (15, EnemyKind::CaveTroll, "a troll"),
        ] {
            let (_, _, detail, _) = armour_status(150, depth);
            let share = |kind| {
                let blow = combat::enemy_stats(kind, false, depth).damage;
                turned_percent(150, blow)
            };
            let want = format!(
                "Turns {}% of a ghoul's blow, {}% of a skeleton's and {}% of {name}'s",
                share(EnemyKind::Ghoul),
                share(EnemyKind::Skeleton),
                share(heavy)
            );
            assert_eq!(detail, want, "depth {depth}");
        }
        // With none worn, what armour would do.
        let (_, _, detail, _) = armour_status(0, 1);
        assert!(detail.starts_with("Armour worn turns a share"), "{detail}");

        // Every line fits the bar whole, at every size, for floors deep down
        // and kits past the cap.
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let room = l.status.w - 24.0 * l.k();
            for (armour, depth) in [(0, 1), (6, 1), (9999, 5), (40, 999)] {
                let (title, _, detail, tag) = armour_status(armour, depth);
                let lt = status_detail_lettering(&l, &detail, room);
                assert_eq!(lt.fit(&detail, room), detail, "{w}x{h}");
                let (lt, gap) = status_tag_lettering(&l, &tag, room);
                let tag = runs_width(lt, gap, &tag);
                assert!(l.body().width(&title) + tag + 20.0 * l.k() <= room);
            }
        }
        // And the screen draws with it in the bar.
        let mut ui = Ui::new(DESIGN_W, DESIGN_H);
        s.draw(&mut ui, &ch, 3);
        assert!(ui.quad_count() > 500);
    }

    #[test]
    fn gear_in_the_pack_says_what_its_armour_would_turn() {
        // The Tester wears a chest of 6; a skeleton's blow on the first
        // floor is 21, so 6 points turn 10% of it.
        let mut ch = test_character();
        let armour_run = |ch: &Character, place| {
            standing(ch, place)
                .into_iter()
                .find(|(t, _)| t.to_lowercase().contains("turns"))
        };
        // The helm (3) and the shield (4) add theirs.
        assert_eq!(
            armour_run(&ch, Place::Backpack(2)),
            Some(("Turns 10% to 14%".to_string(), GOOD))
        );
        assert_eq!(
            armour_run(&ch, Place::Backpack(1)),
            Some(("Turns 10% to 15%".to_string(), GOOD))
        );
        // Under the attribute changes, which come first.
        let helm = Place::Backpack(2);
        let changes = [("+1 VIT", GOOD), ("Turns 10% to 14%", GOOD)];
        let said = standing(&ch, helm);
        assert!(says_in_order(&ch, helm, &changes), "{said:?}");
        // A sword, a ring and a potion say nothing of armour, there or
        // anywhere on their cards.
        for place in [0, 3, 4].map(Place::Backpack) {
            assert_eq!(armour_run(&ch, place), None, "{place:?}");
            let words = card_words(&ch, place).join(" ").to_lowercase();
            assert!(!words.contains("armour"), "{words}");
            assert!(!words.contains("turns"), "{words}");
        }
        // What is worn says only that.
        let chest = Place::Equipped(Slot::Chest);
        assert_eq!(standing(&ch, chest), [("Equipped".to_string(), GOLD)]);

        // A two-hander would take the shield off: the share falls.
        ch.inventory.equip(Place::Backpack(1)).unwrap();
        let greataxe = ItemKind::Weapon {
            kind: WeaponKind::Greataxe,
            min_damage: 5,
            max_damage: 11,
        };
        let axe = ch.inventory.add(item(30, "Axe", greataxe, [0; 6])).unwrap();
        assert_eq!(
            armour_run(&ch, axe),
            Some(("Turns 15% to 10%".to_string(), BAD))
        );
        // A chest as stout as the one worn leaves the share as it is, and
        // says so; the worn one's bonus it would give up is still told.
        let same = ItemKind::Armour {
            slot: Slot::Chest,
            armour: 6,
        };
        let other = ch.inventory.add(item(31, "Chest", same, [0; 6])).unwrap();
        let changes = [("-2 VIT", BAD), ("Still turns 15%", DIM_TEXT)];
        let said = standing(&ch, other);
        assert!(says_in_order(&ch, other, &changes), "{said:?}");
    }

    #[test]
    fn the_sheet_faces_the_floor_the_player_is_on_or_the_portal_leads_to() {
        use crate::{run::Run, world::World};
        let mut world = World::new(Run::at_depth(7, 3));
        assert_eq!(world.facing_depth(), 3);
        world.enter_town(6);
        assert_eq!(world.facing_depth(), 6);
    }

    /// The Tester a while after a rest of `kind`, `ran` seconds of its
    /// buff gone.
    fn rested(mut ch: Character, kind: Kind, ran: f32) -> Character {
        ch.rests.take(kind, 1);
        ch.rests.tick(ran);
        ch
    }

    #[test]
    fn an_attribute_s_figures_add_up_with_and_without_a_rest() {
        let plain = test_character();
        let gear = |ch: &Character, a| makeup(ch, a).base + makeup(ch, a).bonus;
        for a in Attribute::ALL {
            let m = makeup(&plain, a);
            assert_eq!(m.rest, 0, "{a:?}");
            assert_eq!(m.base + m.bonus, plain.attributes().get(a), "{a:?}");
            assert!(makeup_runs(&plain, a).len() <= 2);
        }
        for kind in Kind::ALL {
            let ch = rested(test_character(), kind, 10.0);
            for a in Attribute::ALL {
                let m = makeup(&ch, a);
                let total = ch.attributes().get(a);
                assert_eq!(m.base + m.bonus + m.rest, total, "{kind:?} {a:?}");
                assert!(m.rest > 0, "{kind:?} {a:?}");
                // The base and the gear's share are as they were.
                assert_eq!(gear(&ch, a), gear(&plain, a));
                assert_eq!(m.base, ch.base.get(a));
                // And what is written comes to the total.
                let runs = makeup_runs(&ch, a);
                let sum: i32 = runs.iter().map(|(t, _)| t.parse::<i32>().unwrap()).sum();
                assert_eq!(sum, total, "{runs:?}");
                let last = runs.last().unwrap();
                assert_eq!(last.1, hud::rest_color(kind));
            }
        }
        // Worn off, the sheet is as it was.
        let after = rested(test_character(), Kind::Short, 400.0);
        for a in Attribute::ALL {
            assert_eq!(makeup_runs(&after, a), makeup_runs(&plain, a));
        }
        // The rest's colour is its own: not the gear's green nor a loss's
        // red, nor the bone of a total nothing raises.
        for kind in Kind::ALL {
            for other in [GOOD, BAD, BONE, DIM_TEXT] {
                assert_ne!(hud::rest_color(kind), other);
            }
        }
        // Three figures fit their tile, big ones closed up.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        for texts in [
            ["14", "+3", "+2"],
            ["250", "+120", "+74"],
            ["999", "+999", "+400"],
        ] {
            let runs = texts.map(|t| (t.to_string(), GOOD));
            let w = l.attributes[0].w;
            let gap = makeup_gap(&l, &runs, w);
            assert!(runs_width(l.small(), gap, &runs) <= w - 4.0, "{texts:?}");
        }
        assert_eq!(
            makeup_gap(&l, &makeup_runs(&plain, Attribute::Vitality), 90.0),
            6.0
        );
    }

    #[test]
    fn the_sheet_names_the_buff_its_share_and_its_time() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        assert_eq!(rested_line(&l, &test_character()), None);
        let words = |ch: &Character| rested_line(&l, ch).map(|line| line.map(|(p, _)| p.text));
        let ch = rested(test_character(), Kind::Long, 108.0);
        let said = words(&ch).expect("a line");
        assert_eq!(said, ["Well Rested", "+20% attributes", "8:12 left"]);
        let ch = rested(test_character(), Kind::Short, 28.0);
        let said = words(&ch).expect("a line");
        assert_eq!(said, ["Rested", "+10% attributes", "4:32 left"]);
        assert_eq!(words(&rested(ch, Kind::Short, 300.0)), None, "worn off");

        // It has its own place at every size, between the header's rule and
        // the tiles, clear of the lozenge in the middle of the rule.
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            let ch = rested(test_character(), Kind::Long, 0.0);
            let line = rested_line(&l, &ch).expect("a line");
            let lozenge = l.d(381.0 - 6.0, 114.0, 12.0, 8.0);
            for (i, (p, _)) in line.iter().enumerate() {
                let r = p.rect;
                assert!(r.x >= l.p(146.0, 0.0).x && r.right() <= l.p(616.0, 0.0).x);
                assert!(r.y >= lozenge.bottom(), "{w}x{h}: {}", p.text);
                assert!(r.right() < lozenge.x || r.x > lozenge.right(), "{}", p.text);
                assert!(!r.overlaps(&l.portrait.inset(-3.0 * k)));
                for tile in l.attributes {
                    assert!(!r.overlaps(&tile), "{w}x{h}: {} on a tile", p.text);
                }
                if let Some((next, _)) = line.get(i + 1) {
                    assert!(r.right() + 6.0 * k < next.rect.x, "{w}x{h}");
                }
            }
            // And the screen draws more with it.
            let count = |ch: &Character| {
                let mut ui = Ui::new(w, h);
                InventoryScreen::new().draw(&mut ui, ch, 1);
                ui.quad_count()
            };
            assert!(count(&ch) > count(&test_character()), "{w}x{h}");
        }
    }

    #[test]
    fn the_status_bar_says_what_a_rest_adds_to_an_attribute() {
        let a = Attribute::Vitality;
        let mut s = InventoryScreen::new();
        s.set_focus(Focus::Attribute(a));
        let tags = |ch: &Character| s.status_text(ch, 1).expect("a tile").3;
        assert!(tags(&test_character()).is_empty());
        let mut ch = rested(test_character(), Kind::Long, 5.0);
        let more = makeup(&ch, a).rest;
        let tag = (format!("Well Rested +{more}"), hud::rest_color(Kind::Long));
        assert_eq!(tags(&ch), [tag.clone()]);
        // With points to spend, before how many are left; and it all fits.
        ch.points = 99;
        let both = tags(&ch);
        assert_eq!(both, [tag, ("99 points left".to_string(), SELECT)]);
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let room = l.status.w - 24.0 * l.k();
            let (lt, gap) = status_tag_lettering(&l, &both, room);
            let used = l.body().width("Intelligence") + runs_width(lt, gap, &both);
            assert!(used + 20.0 * l.k() <= room, "{w}x{h}");
        }
        // A point spent says the total the tile shows.
        let was = ch.attributes().get(a);
        s.spend(&mut ch, a, &mut ScreenOutcome::default());
        let now = ch.attributes().get(a);
        assert!(now > was);
        let said = format!("Vitality raised to {now}");
        assert_eq!(s.message(), Some(said.as_str()));
    }

    #[test]
    fn points_text_fits() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        // The note in the header, and the level line beside it.
        let note_w = l.label().width(&points_to_spend(99));
        assert!(note_w <= l.points.w);
        let level_room = l.points.right() - note_w - 146.0 - 12.0;
        assert!(l.body().width("Level 99 Barbarian") <= level_room);
        // The name sits clear above the level line.
        assert!(NAME_Y + l.title().height() + 6.0 <= 68.0);
        // The status bar keeps the description at full size.
        let ch = with_points(99);
        for a in Attribute::ALL {
            let (title, detail, left) = attribute_status(&ch, a, true);
            let room = l.status.w - 24.0;
            assert_eq!(status_detail_lettering(&l, &detail, room), l.body());
            let tag = vec![(left.unwrap_or_default(), SELECT)];
            let (lt, gap) = status_tag_lettering(&l, &tag, room);
            assert_eq!(lt, l.body(), "{tag:?}");
            let tag = runs_width(lt, gap, &tag);
            assert!(l.body().width(&title) + tag + 20.0 <= room);
        }
        // The hints fit the bar at every size.
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            for hints in [MOUSE_HINTS, KEY_HINTS] {
                assert!(l.label().width(hints) <= l.status.w - 24.0 * l.k());
            }
        }
        assert!(MOUSE_HINTS.contains("Shift + right click drop"));
        assert!(KEY_HINTS.contains("X drop"));
        assert_eq!(crate::character_ui::TOGGLE_KEY, KeyCode::KeyC);
        assert!(KEY_HINTS.contains("C character"));
    }

    #[test]
    fn drawing_with_points_works_at_every_size() {
        for (w, h) in SIZES {
            let without = {
                // On an empty cell, which has no card to draw.
                let mut s = InventoryScreen::new();
                s.selected = Place::Belt(0);
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, &test_character(), 1);
                ui.quad_count()
            };
            let mut ch = with_points(3);
            let mut s = InventoryScreen::new();
            s.selected = Place::Belt(0);
            for _ in 0..2 {
                s.update(&mut ch, &press(|i| i.up = true), 0.016);
            }
            s.update(&mut ch, &press(|i| i.activate = true), 0.016);
            let mut ui = Ui::new(w, h);
            s.draw(&mut ui, &ch, 1);
            assert!(ui.quad_count() > without, "{w}x{h}: the buttons show");
            // Held items float by a tile too.
            s.held = Some(Place::Backpack(0));
            s.update(&mut ch, &press(|i| i.cursor = None), 0.016);
            let mut ui = Ui::new(w, h);
            s.draw(&mut ui, &ch, 1);
            assert!(ui.quad_count() > 500);
        }
    }

    /// `item` with `enchants` on it, at their powers.
    pub(crate) fn enchanted(mut item: Item, enchants: &[(Enchant, u32)]) -> Item {
        item.enchants = enchants
            .iter()
            .map(|&(kind, power)| Enchantment { kind, power })
            .collect();
        item
    }

    /// The three enchants that say the most at the most one piece carries:
    /// the widest a card is asked to hold.
    fn longest_three() -> Vec<(Enchant, u32)> {
        let mut all: Vec<_> = Enchant::ALL.into_iter().map(|e| (e, e.range().1)).collect();
        all.sort_by_key(|&(e, p)| std::cmp::Reverse(e.describe(p).len()));
        all.truncate(3);
        all
    }

    /// A legendary greataxe with a name too long for one line and the
    /// three wordiest enchants.
    pub(crate) fn legendary_with_three(id: u32) -> Item {
        let kind = ItemKind::Weapon {
            kind: WeaponKind::Greataxe,
            min_damage: 120,
            max_damage: 240,
        };
        let name = "Giant-slaying Greataxe of the Iron Hand and the Long Night";
        let mut axe = item(id, name, kind, [12, 0, 7, 0, 4, 0]);
        axe.rarity = Rarity::Legendary;
        axe.modifiers = [Modifier::MagicOnHit, Modifier::MeleeDamage]
            .map(|kind| Modification { kind, power: 12 })
            .to_vec();
        enchanted(axe, &longest_three())
    }

    /// An amulet carrying every enchant there is, each at its cap (the
    /// kinds with none at a deep floor's worth): everything worn at once.
    fn amulet_of_everything(id: u32) -> Item {
        let all: Vec<_> = Enchant::ALL
            .into_iter()
            .map(|e| (e, e.cap().min(e.range().1 * 40)))
            .collect();
        let mut amulet = item(id, "Amulet of Everything", ItemKind::Amulet, [0; 6]);
        amulet.rarity = Rarity::Legendary;
        enchanted(amulet, &all)
    }

    /// `ch` wearing `item` in its slot, whatever was there put aside.
    fn wearing(mut ch: Character, item: Item) -> Character {
        let slot = item.slots()[0];
        let _ = ch.inventory.take(Place::Equipped(slot));
        if ch.inventory.free_backpack_cells() == 0 {
            let _ = ch.inventory.take(Place::Backpack(0));
        }
        let at = ch.inventory.add(item).expect("room in the pack");
        ch.inventory.equip(at).expect("it equips");
        ch
    }

    #[test]
    fn the_enchant_colours_are_their_own() {
        // Not a rarity's, not a bonus's or a cost's, not the headings'
        // brass: enchanted reads as enchanted.
        let mut others: Vec<Color> = Rarity::ALL.into_iter().map(rarity_color).collect();
        others.extend([GOOD, BAD, BLOOD, BLOOD_BRIGHT, GOLD, SELECT, BONE, DIM_TEXT]);
        for c in [ENCHANT, ENCHANT_TEXT, ENCHANT_LIT] {
            for o in &others {
                let apart = (c.r - o.r).abs() + (c.g - o.g).abs() + (c.b - o.b).abs();
                assert!(apart > 0.12, "{c:?} is too near {o:?}");
            }
        }
        // Verdigris: green and blue over red.
        assert!(ENCHANT.g > ENCHANT.r && ENCHANT.b > ENCHANT.r);
    }

    /// The texts of `card` of `color`, run together.
    fn said(card: &ItemCard, color: Color) -> String {
        let texts: Vec<&str> = card
            .texts
            .iter()
            .filter(|t| t.color == color)
            .map(|t| t.text.as_str())
            .collect();
        texts.join(" ")
    }

    #[test]
    fn the_card_says_all_there_is_to_know_of_an_item() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let cell = l.pack[0];
        let axe = legendary_with_three(2);
        let standing = [vec![("If worn".to_string(), GOLD)]];
        let card = item_card(&l, &axe, false, &standing, cell, l.panel);
        let texts: Vec<&str> = card.texts.iter().map(|t| t.text.as_str()).collect();
        let all = texts.join(" ");
        // The name in its rarity's colour, then what it is and its facts.
        assert_eq!(card.texts[0].color, rarity_color(Rarity::Legendary));
        assert!(axe.name.starts_with(texts[0]));
        assert!(all.contains(&item_facts::kind_line(&axe)), "{all}");
        for fact in item_facts::facts(&axe) {
            assert!(all.contains(&fact.text), "{:?} in {all}", fact.text);
        }
        // Each enchant, its name and what it does, between the two rules;
        // how it stands to what is worn under the second.
        let [first, second] = card.rules[..] else {
            panic!("two rules: {:?}", card.rules);
        };
        for t in &card.texts {
            let enchant = t.color == ENCHANT || t.color == ENCHANT_TEXT;
            let between = t.rect.y > first.y && t.rect.bottom() <= second.y;
            assert_eq!(enchant, between, "{:?}", t.text);
            assert_eq!(t.rect.y > second.y, t.text == "If worn");
        }
        let names: Vec<&str> = axe.enchants.iter().map(|e| e.kind.name()).collect();
        assert_eq!(said(&card, ENCHANT), names.join(" "));
        let does: Vec<String> = axe
            .enchants
            .iter()
            .map(|e| e.kind.describe(e.power))
            .collect();
        assert_eq!(said(&card, ENCHANT_TEXT), does.join(" "));
        // With neither, no rule stands over nothing.
        let ring = item(1, "Ring", ItemKind::Ring, [1, 0, 0, 0, 0, 0]);
        assert!(
            item_card(&l, &ring, false, &[], cell, l.panel)
                .rules
                .is_empty()
        );
    }

    #[test]
    fn every_item_has_a_card_and_a_bare_slot_says_what_goes_there() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let mut ch = test_character();
        for (place, item) in ch.inventory.items() {
            let card = cell_card(&l, &ch, place, 1).expect("a card");
            assert_eq!(card.texts[0].text, item.name);
        }
        assert!(cell_card(&l, &ch, Place::Backpack(20), 1).is_none());
        assert!(cell_card(&l, &ch, Place::Belt(0), 1).is_none());
        let words = |ch: &Character, slot| card_words(ch, Place::Equipped(slot));
        assert_eq!(words(&ch, Slot::RingLeft), [Slot::RingLeft.name(), "Empty"]);
        ch.inventory.equip(Place::Backpack(5)).expect("the bow");
        assert_eq!(
            words(&ch, Slot::OffHand),
            [Slot::OffHand.name(), "Both hands hold the Bow"]
        );
    }

    #[test]
    fn the_card_ends_with_what_wearing_the_item_would_change() {
        let mut ch = test_character();
        let texts = |ch: &Character, place| -> Vec<String> {
            standing(ch, place).into_iter().map(|(t, _)| t).collect()
        };
        assert_eq!(
            texts(&ch, Place::Backpack(2)),
            ["If worn", "+1 VIT", "Turns 10% to 14%"]
        );
        assert_eq!(texts(&ch, Place::Equipped(Slot::Chest)), ["Equipped"]);
        // A potion is never worn, and an empty cell holds nothing.
        assert!(texts(&ch, Place::Backpack(4)).is_empty());
        assert!(texts(&ch, Place::Backpack(20)).is_empty());
        let twin = item(40, "Quiver", ItemKind::Trinket, [0; 6]);
        let twin = ch.inventory.add(twin).expect("room");
        assert_eq!(texts(&ch, twin), ["If worn", "No change"]);

        // The damage it gives is what the sheet shows once it is worn, a
        // full pack or not.
        while ch.inventory.free_backpack_cells() > 0 {
            let ring = item(50, "Ring", ItemKind::Ring, [0; 6]);
            ch.inventory.add(ring).expect("room");
        }
        let (lo, hi) = crate::derived::damage_range(&ch);
        let tried = tried_on(&ch, Place::Backpack(0)).expect("a sword");
        let (said, color) = damage_change(&ch, &tried).expect("a change");
        assert_eq!(color, GOOD);
        assert_eq!(texts(&ch, Place::Backpack(0))[1], said);
        ch.inventory.equip(Place::Backpack(0)).expect("the sword");
        let (a, b) = crate::derived::damage_range(&ch);
        assert_eq!(said, format!("Damage {lo}-{hi} to {a}-{b}"));
    }

    #[test]
    fn a_weapon_past_all_sense_can_be_weighed_and_worn() {
        let mut ch = Character::new("Test", Class::Barbarian);
        let kind = ItemKind::Weapon {
            kind: WeaponKind::Sword,
            min_damage: u32::MAX,
            max_damage: u32::MAX,
        };
        let at = ch.inventory.add(item(1, "Sword", kind, [0; 6])).unwrap();
        let tried = tried_on(&ch, at).expect("a sword");
        assert_eq!(damage_change(&ch, &tried).expect("a change").1, GOOD);
        assert_eq!(damage_change(&tried, &ch).expect("a change").1, BAD);
        assert!(crate::derived::base_weapon(&tried).damage > 4.0e9);
    }

    #[test]
    fn the_status_bar_leaves_the_item_to_its_card() {
        let ch = test_character();
        let mut s = InventoryScreen::new();
        for place in all_places() {
            s.set_focus(Focus::Cell(place));
            assert_eq!(s.status_text(&ch, 1), None, "{place:?}");
        }
        s.set_focus(Focus::Armour);
        assert!(s.status_text(&ch, 1).is_some());
    }

    #[test]
    fn the_keys_leave_items_alone_while_the_mouse_is_on_a_tile() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let vitality = l.attributes[Attribute::Vitality.index()].center();
        for tile in [vitality, l.info[ARMOUR_TILE].center()] {
            let mut ch = with_points(2);
            let mut s = InventoryScreen::new();
            let sword = Place::Backpack(0);
            let at = |place| press(|i| i.cursor = Some(l.cell(place).unwrap().center()));
            // The mouse crosses the sword on its way to the tile.
            s.update(&mut ch, &at(sword), 0.016);
            let on_tile = press(|i| i.cursor = Some(tile));
            s.update(&mut ch, &on_tile, 0.016);
            let before = ch.clone();
            let keys: [fn(&mut ScreenInput); 3] =
                [|i| i.activate = true, |i| i.pick = true, |i| i.drop = true];
            for key in keys {
                let mut input = on_tile;
                key(&mut input);
                let out = s.update(&mut ch, &input, 0.016);
                assert_eq!((&ch, s.held()), (&before, None));
                assert!(out.dropped.is_empty() && out.drink.is_none());
            }
            // What is held still drops there.
            s.held = Some(sword);
            let mut drop = on_tile;
            drop.drop = true;
            assert_eq!(s.update(&mut ch, &drop, 0.016).dropped.len(), 1);
        }
        // Enter is promised only where it works.
        let ch = with_points(2);
        let a = Attribute::Vitality;
        assert!(attribute_status(&ch, a, true).1.ends_with("Enter or +"));
        assert!(
            attribute_status(&ch, a, false)
                .1
                .ends_with("Raise it with +")
        );
    }

    #[test]
    fn a_weapon_ironfist_refuses_is_not_promised() {
        let mut ch = with_trait(Trait::Ironfist, 0);
        let axe = ItemKind::Weapon {
            kind: WeaponKind::Axe,
            min_damage: 50,
            max_damage: 90,
        };
        let axe = item(60, "Axe", axe, [5, 0, 0, 0, 0, 0]);
        let why = traits::refuses(&ch, &axe).expect("refused");
        let at = ch.inventory.add(axe).expect("room");
        assert_eq!(worn_standing(&ch, at, 1), [[(why, BAD)]]);
    }

    #[test]
    fn well_disciplined_puts_on_no_plate_or_mail_whichever_way_it_is_tried() {
        let piece = |id, name: &str| {
            let kind = ItemKind::Armour {
                slot: Slot::Chest,
                armour: 20,
            };
            item(id, name, kind, [0; 6])
        };
        let mut plain = Character::new("T", Class::Apprentice);
        plain.run_trait = Some(Trait::WellDisciplined);
        let cases = [
            ("Rusted Cuirass", Some("Well Disciplined wears no plate")),
            ("Rusted Hauberk", Some("Well Disciplined wears no mail")),
            ("Rusted Jerkin", None),
            ("Rusted Robe", None),
        ];
        for (name, why) in cases {
            let mut ch = plain.clone();
            let at = ch.inventory.add(piece(70, name)).expect("room");
            assert_eq!(traits::refuses(&ch, &piece(70, name)).as_deref(), why);
            // Straight on, by the key.
            let mut s = InventoryScreen::new();
            s.selected = at;
            s.update(&mut ch, &press(|i| i.activate = true), 0.016);
            let on = |ch: &Character| {
                let worn = ch.inventory.equipped(Slot::Chest);
                worn.is_some_and(|it| it.name == name)
            };
            assert_eq!(on(&ch), why.is_none(), "{name}");
            // Carried over to its place.
            let mut ch = plain.clone();
            let at = ch.inventory.add(piece(70, name)).expect("room");
            let mut s = InventoryScreen::new();
            s.held = Some(at);
            s.pick(
                &mut ch,
                Place::Equipped(Slot::Chest),
                &mut ScreenOutcome::default(),
            );
            assert_eq!(on(&ch), why.is_none(), "{name}");
            // What is worn put down on it, which would change the two over.
            let mut ch = plain.clone();
            let worn = ch.inventory.add(piece(71, "Worn Jerkin")).expect("room");
            ch.inventory.equip(worn).expect("on");
            let at = ch.inventory.add(piece(70, name)).expect("room");
            let mut s = InventoryScreen::new();
            s.held = Some(Place::Equipped(Slot::Chest));
            s.pick(&mut ch, at, &mut ScreenOutcome::default());
            assert_eq!(on(&ch), why.is_none(), "{name}");
            if let Some(why) = why {
                assert_eq!(s.message(), Some(why));
            }
        }
        // A shield is carried, whatever it is made of.
        let shield = ItemKind::OffHand {
            kind: OffHandKind::Shield,
            armour: 9,
        };
        let shield = item(72, "Rusted Tower Shield", shield, [0; 6]);
        assert_eq!(traits::refuses(&plain, &shield), None);
        // Nobody else is kept from any of it.
        plain.run_trait = None;
        assert_eq!(traits::refuses(&plain, &piece(70, "Rusted Cuirass")), None);
    }

    #[test]
    fn the_card_names_what_would_come_off_and_its_enchants() {
        let mut ch = test_character();
        let ring = |id, name: &str, enchants: &[(Enchant, u32)]| {
            enchanted(item(id, name, ItemKind::Ring, [0; 6]), enchants)
        };
        for (id, name) in [(61, "Left"), (62, "Right")] {
            let worn = ring(id, name, &[(Enchant::Mending, 20)]);
            let at = ch.inventory.add(worn).expect("room");
            ch.inventory.equip(at).expect("on");
        }
        let texts = |ch: &Character, it: Item| -> Vec<(String, Color)> {
            let mut ch = ch.clone();
            let at = ch.inventory.add(it).expect("room");
            worn_standing(&ch, at, 1).into_iter().flatten().collect()
        };
        // Both hands full: the left one comes off, and its Mending with it.
        let plain = texts(&ch, ring(63, "Plain", &[]));
        assert_eq!(
            plain,
            [
                ("If worn, in place of".to_string(), GOLD),
                ("Left".to_string(), rarity_color(Rarity::Rare)),
                ("-20% Mending".to_string(), BAD),
            ]
        );
        // As much of the same enchant is no change; more, and another, is.
        let same = texts(&ch, ring(64, "Same", &[(Enchant::Mending, 20)]));
        assert_eq!(same[2].0, "No change");
        let more = [(Enchant::Mending, 25), (Enchant::Gilded, 7)];
        let more: Vec<_> = texts(&ch, ring(65, "More", &more)).split_off(2);
        assert_eq!(
            more,
            [
                ("+5% Mending".to_string(), GOOD),
                ("+7% Gilded".to_string(), GOOD)
            ]
        );
    }

    #[test]
    fn the_card_says_what_wearing_it_would_change_of_the_modifiers() {
        let ring = |id, modifiers: &[(Modifier, u32)]| {
            let mut ring = item(id, "Ring", ItemKind::Ring, [0; 6]);
            let modifiers = modifiers.iter();
            ring.modifiers = modifiers
                .map(|&(kind, power)| Modification { kind, power })
                .collect();
            ring
        };
        let mut ch = test_character();
        let cap = Modifier::RangedDamage.def().cap;
        let worn = [(Modifier::RangedDamage, cap - 1), (Modifier::Poison, 4)];
        for (id, modifiers) in [(61, &worn[..]), (62, &[(Modifier::Cooldown, 3)][..])] {
            let at = ch.inventory.add(ring(id, modifiers)).expect("room");
            ch.inventory.equip(at).expect("on");
        }
        let changes = |ch: &Character, it: Item| {
            let mut ch = ch.clone();
            let at = ch.inventory.add(it).expect("room");
            worn_standing(&ch, at, 1).pop().expect("a line")
        };
        let run = |text: &str, color| (text.to_string(), color);
        // The first ring comes off, and what it had with it.
        let new = [(Modifier::RangedDamage, cap), (Modifier::Cooldown, 1)];
        assert_eq!(
            changes(&ch, ring(63, &new)),
            [
                run("+1% Ranged damage", GOOD),
                run("-1% Skill cooldown", GOOD),
                run("-4% Poison damage", BAD),
            ]
        );
        // More than the cap counts for nothing.
        let _ = ch.inventory.take(Place::Equipped(Slot::RingRight));
        assert_eq!(
            changes(&ch, ring(64, &[(Modifier::RangedDamage, 9)])),
            [run("+1% Ranged damage", GOOD)]
        );
        // A longer wait is a loss.
        assert_eq!(
            power_change("Skill cooldown", Unit::Percent, 5, 2, '-'),
            Some(run("+3% Skill cooldown", BAD))
        );
    }

    #[test]
    fn no_name_the_smith_gives_is_cut_on_the_card() {
        use crate::{items::ItemIds, rng::Rng};
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let room = (CARD_W - 2.0 * CARD_PAD) * l.k();
        let mut longest = 0;
        for class in Class::ALL {
            for seed in 0..40 {
                for depth in [1, 7, 30] {
                    let kit = crate::loot::enchanted_kit(class, depth, seed, &mut ItemIds::new());
                    let mut rng = Rng::for_floor(seed, depth, 77);
                    let mut ids = ItemIds::new();
                    let boss = crate::loot::Source::Enemy {
                        kind: crate::combat::EnemyKind::Lord,
                        elite: false,
                    };
                    let drops = crate::loot::roll(boss, depth, class, &mut rng, &mut ids);
                    for item in kit.iter().chain(&drops) {
                        let lines = wrap_text(l.body(), &item.name, room, CARD_NAME_LINES);
                        assert_eq!(lines.join(" "), item.name, "cut: {lines:?}");
                        longest = longest.max(item.name.len());
                    }
                }
            }
        }
        // The long ones were among them.
        assert!(longest >= crate::loot::NAME_MAX - 3, "{longest}");
    }

    #[test]
    fn every_enchant_says_what_it_does_on_one_line_of_the_card() {
        // The card is as wide as the longest description, whatever the
        // power: at its cap, and for those with none far down.
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let room = (CARD_W - 2.0 * CARD_PAD) * l.k();
        for e in Enchant::ALL {
            let power = e.cap().min(999);
            let does = e.describe(power);
            assert!(l.small().width(&does) <= room, "{e:?}: {does}");
            assert!(l.body().width(e.name()) <= room, "{e:?}");
        }
    }

    #[test]
    fn the_card_stays_on_screen_beside_every_cell_at_every_size() {
        // The fullest there is: every kind of change it could make, too.
        let axe = legendary_with_three(1);
        let standing = [
            vec![("If worn".to_string(), GOLD)],
            vec![("Damage 120-240 to 120-240".to_string(), BAD)],
            Attribute::ALL
                .map(|a| (format!("-12 {}", a.short()), BAD))
                .to_vec(),
            vec![
                ("Turns 75% to 75%".to_string(), GOOD),
                ("Brighter light".to_string(), GOOD),
            ],
        ];
        let long = "Blighted Idol of Lost Souls and Bones";
        let lost = Enchant::ALL.map(|e| (format!("-15% {}", e.name()), BAD));
        let mut standing = standing.to_vec();
        standing.insert(1, vec![(long.to_string(), BONE)]);
        standing.insert(1, vec![(long.to_string(), BONE)]);
        standing.push(
            Modifier::ALL[..4]
                .iter()
                .map(|m| (format!("-15% {}", m.def().name), BAD))
                .collect(),
        );
        standing.push(lost[..6].to_vec());
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            let bounds = card_bounds(&l);
            let inside = l.panel.inset(4.0 * k);
            for (place, cell) in l.cells() {
                let card = item_card(&l, &axe, false, &standing, cell, bounds);
                let what = format!("{w}x{h} {place:?}");
                let r = card.rect;
                let shadow = Rect::new(r.x + 4.0 * k, r.y + 5.0 * k, r.w, r.h);
                assert!(
                    inside.encloses(&r) && inside.encloses(&shadow),
                    "{what}: {r:?}"
                );
                assert!(!r.overlaps(&cell), "{what}: the card hides its cell");
                assert!(!shadow.overlaps(&l.status), "{what}: hides the messages");
                assert!(r.y <= cell.y + 1.0 || r.bottom() >= bounds.bottom() - 11.0 * k);
                let room = r.inset(CARD_PAD * k);
                assert!(card.rules.iter().all(|r| room.encloses(r)), "{what}");
                for (i, t) in card.texts.iter().enumerate() {
                    assert!(room.encloses(&t.rect), "{what}: {:?} overflows", t.text);
                    assert_eq!(t.rect.w, t.lettering.width(&t.text), "{what}");
                    for rule in &card.rules {
                        assert!(!t.rect.overlaps(rule), "{what}: {:?}", t.text);
                    }
                    // Only the item's name may run too long and be cut.
                    if t.color != rarity_color(axe.rarity) {
                        assert!(!t.text.ends_with(".."), "{what}: {:?} cut", t.text);
                    }
                    for u in &card.texts[i + 1..] {
                        assert!(
                            !t.rect.overlaps(&u.rect),
                            "{what}: {:?} on {:?}",
                            t.text,
                            u.text
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_card_follows_the_mouse_or_the_selection_and_not_a_held_item() {
        let mut ch = test_character();
        ch.inventory.add(legendary_with_three(20)).expect("room");
        let axe = (0..BACKPACK_SIZE)
            .map(Place::Backpack)
            .find(|&p| name_at(&ch, p).is_some_and(|n| n.starts_with("Giant")))
            .expect("the axe in the pack");
        let count = |s: &InventoryScreen, ch: &Character| {
            let mut ui = Ui::new(1280, 720);
            s.draw(&mut ui, ch, 1);
            ui.quad_count()
        };
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(BACKPACK_SIZE - 1);
        let quiet = count(&s, &ch);
        s.selected = axe;
        let selected = count(&s, &ch);
        assert!(selected > quiet + 10, "the card shows for the selection");
        // The mouse over it shows it too, wherever the selection is.
        let mut s = InventoryScreen::new();
        s.selected = Place::Backpack(BACKPACK_SIZE - 1);
        let at = Layout::new(1280, 720).cell(axe).unwrap().center();
        s.update(&mut ch, &press(|i| i.cursor = Some(at)), 0.016);
        assert_eq!(s.status_focus(), Focus::Cell(axe));
        assert!(count(&s, &ch) > quiet + 10);
        // Moving something, no card gets in the way.
        let mut s = InventoryScreen::new();
        s.selected = axe;
        s.held = Some(Place::Backpack(0));
        assert_eq!(s.tooltip_place(), None);
        let held = count(&s, &ch);
        s.selected = Place::Backpack(BACKPACK_SIZE - 1);
        assert_eq!(count(&s, &ch), held, "nothing more over the axe");
    }

    #[test]
    fn an_enchanted_items_cell_carries_a_glint() {
        let l = Layout::new(DESIGN_W, DESIGN_H);
        let mut ch = test_character();
        let plain_ring = Place::Backpack(3);
        ch.inventory
            .add(enchanted(
                item(30, "Ring", ItemKind::Ring, [0, 0, 0, 1, 0, 0]),
                &[(Enchant::Gilded, 20)],
            ))
            .expect("room");
        let gilded = Place::Backpack(6);
        assert_eq!(name_at(&ch, gilded), Some("Ring"));
        let quads = |place: Place, ghost: bool| {
            let mut ui = Ui::new(1280, 720);
            draw_cell(&mut ui, &l, &ch, place, l.cell(place).unwrap(), ghost);
            ui.quad_count()
        };
        // A few quads more than the same ring without, and none while it is
        // held and shown as a ghost.
        let more = quads(gilded, false) - quads(plain_ring, false);
        assert!((1..=6).contains(&more), "{more}");
        assert_eq!(quads(gilded, true), quads(plain_ring, true));
        // Small, in the corner, inside the rarity border at every size.
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            for (_, cell) in l.cells() {
                let mark = enchant_mark_rect(cell, k);
                assert!(cell.inset(2.0 * k).encloses(&mark));
                assert!(mark.w * mark.h < cell.w * cell.h / 20.0, "subtle");
                assert!(mark.center().x < cell.center().x && mark.center().y < cell.center().y);
            }
        }
    }

    #[test]
    fn the_sheet_lists_what_is_worn_strongest_first() {
        let amulet = enchanted(
            item(40, "Amulet", ItemKind::Amulet, [0; 6]),
            &[(Enchant::Gilded, 20), (Enchant::Scholar, 10)],
        );
        let gloves = enchanted(
            item(
                41,
                "Gloves",
                ItemKind::Armour {
                    slot: Slot::Hands,
                    armour: 2,
                },
                [0; 6],
            ),
            &[(Enchant::Ironhand, 6), (Enchant::Thorns, 40)],
        );
        let mut ch = wearing(wearing(test_character(), amulet), gloves);
        // In the pack, it counts for nothing.
        ch.inventory
            .add(enchanted(
                item(42, "Ring", ItemKind::Ring, [0; 6]),
                &[(Enchant::Mending, 30)],
            ))
            .expect("room");
        let worn = enchants::worn(&ch.inventory);
        let order: Vec<_> = strongest_first(&worn).iter().map(|e| e.kind).collect();
        // Ironhand at the most one piece carries leads; then Gilded (20 of
        // 25), Scholar (10 of 15), Thorns (40 of 80).
        assert_eq!(
            order,
            [
                Enchant::Ironhand,
                Enchant::Gilded,
                Enchant::Scholar,
                Enchant::Thorns
            ]
        );

        let l = Layout::new(DESIGN_W, DESIGN_H);
        let g = gifts_layout_with(&l, &gifts(&ch), &worn, PERK_ROWS_KEPT);
        let block = g.enchants.expect("the enchants worn");
        assert_eq!((block.shown, block.worn), (4, 4));
        let words: Vec<(&str, Color)> = block
            .texts
            .iter()
            .map(|t| (t.text.as_str(), t.color))
            .collect();
        assert_eq!(
            words,
            [
                ("Enchants", DIM_TEXT),
                ("Ironhand", ENCHANT),
                ("+6", ENCHANT_TEXT),
                ("Gilded", ENCHANT),
                ("20%", ENCHANT_TEXT),
                ("Scholar", ENCHANT),
                ("10%", ENCHANT_TEXT),
                ("Thorns", ENCHANT),
                ("40%", ENCHANT_TEXT),
            ]
        );
        // A rule over them even with no trait or passive to share it.
        assert!(gifts(&ch).is_empty());
        let rule = g.rule.expect("a rule");
        assert!(block.bounds.y > rule.bottom());
        // Nothing worn, nothing said, and the perks keep the plate.
        let bare = gifts_layout_with(&l, &[], &Worn::NONE, PERK_ROWS_KEPT);
        assert!(bare.enchants.is_none() && bare.rule.is_none());
        assert_eq!(bare.perks, l.perks);
    }

    /// `ch` with their class's whole list of perks and skills, standing as
    /// `state` has each (by its index) stand.
    fn with_perks(mut ch: Character, state: impl Fn(usize) -> PerkState) -> Character {
        ch.perks = training::catalogue(ch.class)
            .iter()
            .enumerate()
            .map(|(i, d)| crate::items::Perk {
                name: d.name.to_string(),
                state: state(i),
            })
            .collect();
        ch
    }

    #[test]
    fn every_class_s_perks_and_skills_show_under_all_the_sheet_holds() {
        // The six everyone learns, and the picks after them out of reach.
        const PICK: PerkState = PerkState::Locked(training::PICK_LEVELS[0]);
        let mixes: [fn(usize) -> PerkState; 4] = [
            |i| if i < 6 { PerkState::Trained } else { PICK },
            |i| if i < 6 { PerkState::Trainable } else { PICK },
            |i| PerkState::Locked(10 + i as u32),
            |i| match i % 3 {
                _ if i >= 6 => PICK,
                0 => PerkState::Trained,
                1 => PerkState::Trainable,
                _ => PerkState::Locked(9),
            },
        ];
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            let inside = l.perks.inset(4.0 * k);
            let mut forms = std::collections::HashSet::new();
            for base in every_gift_case() {
                for ch in [base.clone(), wearing(base, amulet_of_everything(90))] {
                    for mix in mixes {
                        let ch = with_perks(ch.clone(), mix);
                        let what = format!("{w}x{h} {:?} {:?}", ch.class, ch.run_trait);
                        let g = gifts_over(&l, &ch);
                        let list = perk_list(&l, &ch);
                        forms.insert(PERK_FORMS.iter().position(|f| *f == list.form));
                        // All of them, none left over.
                        assert_eq!(list.rows.len(), 6, "{what}");
                        assert!(list.more.is_none(), "{what}");
                        let floor = g.rule.map_or(inside.bottom(), |r| r.y);
                        let label = l.label();
                        for (n, row) in list.rows.iter().enumerate() {
                            let perk = &ch.perks[row.index];
                            let def = training::def_of(&ch, row.index).expect("known");
                            let t = perk_texts(&l, list.form, row, perk, def.skill);
                            let mut pieces = vec![(row.mark.inset(-k), "sigil")];
                            pieces.push((t.name, "name"));
                            if let Some((r, _, _)) = &t.note {
                                pieces.push((*r, "note"));
                            }
                            if let Some(([tag, key], key_name)) = t.marks {
                                let pad = 2.0 * 3.0 * k;
                                assert_eq!(tag.w, label.width(SKILL_TAG) + pad, "{what}");
                                assert_eq!(key.w, label.width(key_name) + pad, "{what}");
                                pieces.push((tag, "tag"));
                                pieces.push((key, "key"));
                            }
                            // A skill learned says so and its key; a perk or
                            // a skill yet to learn says where it stands.
                            let learned = perk.state == PerkState::Trained;
                            assert_eq!(t.marks.is_some(), learned && def.skill.is_some());
                            if let (Some(skill), Some((_, key))) = (def.skill, t.marks) {
                                assert_eq!(key, KEY_NAMES[skill.def().slot]);
                            }
                            assert_eq!(t.note.is_some(), !learned, "{what}");
                            // A name with nothing beside it but its key is
                            // whole.
                            if learned {
                                assert_eq!(t.text, perk.name, "{what}");
                            }
                            for (i, (p, name)) in pieces.iter().enumerate() {
                                let say = format!("{what}: {} {name}", perk.name);
                                assert!(inside.encloses(p), "{say}: off the plate");
                                assert!(p.bottom() <= floor, "{say}: on the rule");
                                assert!(row.rect.encloses(p), "{say}: out of its row");
                                for (q, other) in &pieces[i + 1..] {
                                    assert!(!p.overlaps(q), "{say} on {other}");
                                }
                            }
                            assert!(row.rect.bottom() <= floor, "{what}");
                            for other in &list.rows[n + 1..] {
                                assert!(!row.rect.overlaps(&other.rect), "{what}");
                            }
                        }
                    }
                }
            }
            // The roomiest when the plate is the perks' own, and the
            // tightest when the trait, passive and enchants crowd them.
            assert!(
                forms.contains(&Some(0)) && forms.contains(&Some(2)),
                "{w}x{h}"
            );
        }
    }

    #[test]
    fn the_picks_show_once_they_are_made_or_open() {
        let of = |level: u32, side: usize| {
            let mut ch = Character::new("Test", Class::Monk);
            ch.level = level;
            training::learn_all(&mut ch, side);
            ch
        };
        let names = |ch: &Character| -> Vec<String> {
            let on = perks_on_show(ch);
            on.iter().map(|&i| ch.perks[i].name.clone()).collect()
        };
        // Out of reach they are a word in the heading, and no row.
        let ch = of(9, 0);
        assert_eq!(perks_on_show(&ch), [0, 1, 2, 3, 4, 5]);
        assert_eq!(perks_note(&ch).as_deref(), Some("Next pick at level 11"));
        // Open, both do, and count once; and only the first that is.
        let mut ch = of(9, 0);
        ch.level = 14;
        training::refresh(&mut ch);
        assert_eq!(names(&ch)[6..], ["Returning Tide", "Rooted"]);
        assert_eq!(perks_note(&ch).as_deref(), Some("2 ready to train in town"));
        // Made, the one learned stands alone, and is itself for the mouse.
        for side in 0..2 {
            let ch = of(20, side);
            let on = perks_on_show(&ch);
            assert_eq!(on.len(), 10);
            assert!(on.iter().all(|&i| ch.perks[i].state == PerkState::Trained));
            assert_eq!(perks_note(&ch), None);
            for (w, h) in SIZES {
                let l = Layout::new(w, h);
                let mut s = InventoryScreen::new();
                s.draw(&mut Ui::new(w, h), &ch, 1);
                let list = perk_list(&l, &ch);
                assert!(list.more.is_none(), "{w}x{h}");
                for row in &list.rows {
                    let mut ch = ch.clone();
                    let at = Some(row.rect.center());
                    s.update(&mut ch, &press(|p| p.cursor = at), 0.016);
                    assert_eq!(s.hovered_perk(), Some(row.index), "{w}x{h}");
                }
            }
        }
        // Crowded out by all the sheet can hold, it is the first learned
        // that are left out, and counted.
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            for base in every_gift_case() {
                let mut ch = wearing(base, amulet_of_everything(90));
                ch.level = 20;
                training::learn_all(&mut ch, 1);
                let list = perk_list(&l, &ch);
                let floor = gifts_over(&l, &ch).perks.bottom();
                assert!(list.rows.iter().all(|r| r.rect.bottom() <= floor));
                let last = list.rows.last().map(|r| r.index);
                assert_eq!(last, perks_on_show(&ch).last().copied());
                let more = list.more.map_or(0, |(n, _)| n);
                assert_eq!(list.rows.len() + more, 10);
                assert!(list.rows.len() >= 5, "{w}x{h} {:?}", ch.class);
            }
        }
    }

    #[test]
    fn hovering_a_perk_describes_it() {
        for (w, h) in [(1280, 720), (2560, 1440)] {
            let base = crate::items::sample_character(Class::Ranger, 1);
            let mut ch = with_perks(base, |i| {
                if i < 2 {
                    PerkState::Trained
                } else {
                    PerkState::Locked(9)
                }
            });
            let defs = training::catalogue(ch.class);
            let skill = defs
                .iter()
                .position(|d| d.skill.is_some())
                .expect("a skill");
            assert!(skill < 2, "the first skill is learned");
            let mut s = InventoryScreen::new();
            s.draw(&mut Ui::new(w, h), &ch, 1);
            let l = Layout::new(w, h);
            let list = perk_list(&l, &ch);
            let at = |i: usize| list.rows.iter().find(|r| r.index == i).expect("shown").rect;
            for i in 0..list.rows.len() {
                s.update(&mut ch, &press(|p| p.cursor = Some(at(i).center())), 0.016);
                assert_eq!(s.hovered_perk(), Some(i), "{w}x{h}");
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, &ch, 1);
                assert!(ui.quad_count() > 500);
            }
            // A skill: its key, then where it stands; what it does, then
            // what it costs, waits and needs.
            let def = defs[skill];
            let sk = def.skill.expect("a skill");
            let (title, color, detail, tags) = perk_status(&ch, skill);
            assert_eq!((title.as_str(), color), (def.name, BONE));
            let key = KEY_NAMES[sk.def().slot];
            assert_eq!(tags[0], (format!("Skill, key {key}"), GOLD));
            assert_eq!(tags[1].0, "Learned");
            assert!(detail.starts_with(def.description), "{detail}");
            let facts = skill_facts(sk, skill_wait(sk, &ch), false).join(", ");
            assert!(detail.ends_with(&facts), "{detail}");
            // A perk: what it does and where it stands.
            let (_, _, detail, tags) = perk_status(&ch, 0);
            assert_eq!(detail, defs[0].description);
            assert_eq!(tags, vec![("Learned".to_string(), DIM_TEXT)]);
            let (_, color, _, tags) = perk_status(&ch, 5);
            assert_eq!((color, tags[0].0.as_str()), (FAINT, "Locked until level 9"));
            // Off the list, or a key pressed, and the status bar is the
            // selection's again.
            let cell = l.cell(Place::Backpack(3)).expect("a cell").center();
            s.update(&mut ch, &press(|p| p.cursor = Some(at(1).center())), 0.016);
            s.update(&mut ch, &press(|p| p.cursor = Some(cell)), 0.016);
            assert_eq!(s.hovered_perk(), None);
            s.update(&mut ch, &press(|p| p.cursor = Some(at(1).center())), 0.016);
            s.update(&mut ch, &press(|p| p.down = true), 0.016);
            assert_eq!(s.hovered_perk(), None);
        }
    }

    #[test]
    fn every_enchant_worn_at_once_still_fits_the_sheet() {
        for (w, h) in SIZES {
            let l = Layout::new(w, h);
            let k = l.k();
            let inside = l.perks.inset(4.0 * k);
            for ch in every_gift_case() {
                let ch = wearing(ch, amulet_of_everything(90));
                let worn = enchants::worn(&ch.inventory);
                assert_eq!(worn.iter().count(), Enchant::ALL.len());
                let g = gifts_layout_with(&l, &gifts(&ch), &worn, PERK_ROWS_KEPT);
                let what = format!("{w}x{h} {:?} {:?}", ch.class, ch.run_trait);
                let block = g.enchants.as_ref().expect("the enchants worn");
                let b = block.bounds;
                assert!(inside.encloses(&b), "{what}: {b:?} out of the plate");
                assert!(b.encloses(&block.marker), "{what}");
                let rule = g.rule.expect("a rule");
                assert!(b.y > rule.bottom(), "{what}: on the rule");
                for gift in &g.gifts {
                    assert!(b.y >= gift.bounds.bottom() + 4.0 * k, "{what}: air");
                }
                // The strongest few, and how many more.
                assert!(block.shown >= 3 && block.shown < block.worn, "{what}");
                let more = format!("+{} more", block.worn - block.shown);
                assert!(block.texts.iter().any(|t| t.text == more), "{what}");
                let lines: std::collections::BTreeSet<i64> =
                    block.texts.iter().map(|t| t.rect.y as i64).collect();
                assert!(lines.len() <= ENCHANT_MAX_LINES, "{what}");
                for (j, t) in block.texts.iter().enumerate() {
                    assert!(b.encloses(&t.rect), "{what}: {:?} overflows", t.text);
                    assert!(!t.rect.overlaps(&block.marker), "{what}");
                    assert!(!t.text.ends_with(".."), "{what}: {:?} cut", t.text);
                    for u in &block.texts[j + 1..] {
                        assert!(
                            !t.rect.overlaps(&u.rect),
                            "{what}: {:?} on {:?}",
                            t.text,
                            u.text
                        );
                    }
                }
                // Each total right after its name, on its line.
                for pair in block.texts[1..].chunks(2) {
                    if let [name, value] = pair
                        && name.color == ENCHANT
                    {
                        assert_eq!(value.color, ENCHANT_TEXT, "{what}");
                        assert_eq!(name.rect.y, value.rect.y, "{what}");
                        assert!(value.rect.x > name.rect.right(), "{what}");
                    }
                }
                // The perks still keep two rows, clear of the rule.
                let row = PERK_ROW * k;
                let rows = ((g.perks.h - 8.0 * k) / row).floor();
                assert!(rows >= 2.0, "{what}: {rows} rows");
                let last_text = g.perks.y + 6.0 * k + row + 5.0 * k + l.body().height();
                assert!(last_text < rule.y, "{what}");
            }
        }
    }

    #[test]
    fn drawing_with_enchants_works_at_every_size() {
        for class in Class::ALL {
            let ch = wearing(
                crate::items::sample_character(class, 1),
                amulet_of_everything(90),
            );
            let mut ch = ch;
            ch.inventory.add(legendary_with_three(91)).ok();
            for (w, h) in SIZES {
                let count = |ch: &Character, selected: Place| {
                    let mut ui = Ui::new(w, h);
                    let mut s = InventoryScreen::new();
                    s.selected = selected;
                    s.draw(&mut ui, ch, 1);
                    ui.quad_count()
                };
                let neck = Place::Equipped(Slot::Neck);
                let mut bare = ch.clone();
                let _ = bare.inventory.take(neck);
                assert!(count(&ch, neck) > count(&bare, neck), "{w}x{h}: {class:?}");
            }
        }
    }

    /// Renders the enchants where they show to PNGs under the target
    /// directory, to look at: the inventory with an enchanted axe's card up
    /// and everything worn listed on the sheet, the merchant's with an
    /// enchanted piece selected, and the HUD with every tally worn.
    /// `cargo test -p game enchants_screenshot -- --ignored`.
    #[test]
    #[ignore = "needs a GPU; writes PNGs to look at"]
    fn enchants_screenshot() {
        use engine::{Camera, FrameParams, Gpu, Lighting, Renderer, glam::Vec3, offscreen};
        let gpu = match Gpu::new(Gpu::new_instance(), None) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("no GPU adapter, skipping: {e:#}");
                return;
            }
        };
        let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
        let frame = FrameParams {
            camera: Camera::default(),
            lighting: Lighting {
                light_pos: Vec3::ZERO,
                light_radius: 1.0,
                light_color: Vec3::ZERO,
                ambient: Vec3::ZERO,
                fog_color: Vec3::new(0.01, 0.008, 0.007),
                fog_start: 1.0,
                fog_end: 2.0,
                actors: engine::ActorFill::NONE,
                sky: None,
            },
        };
        let dir = std::env::var_os("CARGO_TARGET_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")
            });
        std::fs::create_dir_all(&dir).expect("target dir");
        let (w, h) = (1280, 720);
        let mut shoot = |name: &str, ui: &Ui| {
            let image = offscreen::render_to_image_with_ui(&gpu, &mut renderer, w, h, &frame, ui)
                .expect("render");
            let path = dir.join(format!("{name}.png"));
            image.save_png(&path).expect("save");
            println!("wrote {name}.png");
        };

        // A Mage with a trait and the passive, so the sheet is at its
        // fullest, wearing everything, with the axe in the pack selected.
        let mut ch = crate::items::sample_character(Class::Mage, 1);
        ch.run_trait = Some(Trait::Powersurge);
        let mut ch = wearing(ch, amulet_of_everything(90));
        if ch.inventory.free_backpack_cells() == 0 {
            let _ = ch.inventory.take(Place::Backpack(0));
        }
        let at = ch.inventory.add(legendary_with_three(91)).expect("room");
        let mut s = InventoryScreen::new();
        s.selected = at;
        let mut ui = Ui::new(w, h);
        fake_scene(&mut ui);
        s.draw(&mut ui, &ch, 1);
        shoot("enchants_inventory", &ui);

        // The merchant's, an enchanted ring among the goods selected.
        let ring = enchanted(
            item(
                92,
                "Gilded Ring of the Scholar",
                ItemKind::Ring,
                [0, 0, 0, 2, 1, 0],
            ),
            &[(Enchant::Gilded, 18), (Enchant::Scholar, 9)],
        );
        let mut stock = crate::shop::Stock::default();
        stock.items.push(legendary_with_three(93));
        stock.items.push(ring);
        let shop = crate::shop_ui::ShopScreen::new();
        let mut ui = Ui::new(w, h);
        fake_scene(&mut ui);
        shop.draw(&mut ui, &ch, &stock, 1);
        shoot("enchants_shop", &ui);

        // The HUD: Flurry three hits in, a riposte draining, standing still.
        let fighter = crate::combat::Fighter {
            health: 60.0,
            max_health: 100.0,
            flurry: 3,
            riposte: 1.2,
            still: 0.9,
            ..crate::combat::Fighter::default()
        };
        let mut ui = Ui::new(w, h);
        fake_scene(&mut ui);
        hud::draw_vitals(&mut ui, &fighter, hud::Alarms::default(), None);
        hud::draw_belt(&mut ui, &ch.inventory, 0.0);
        hud::draw_experience(&mut ui, &ch, &fighter, &crate::growth::XpFeed::default());
        if let Some(gauge) = traits::gauge(&ch) {
            hud::draw_trait(&mut ui, &gauge);
        }
        hud::draw_enchants(&mut ui, &ch, &fighter);
        shoot("enchants_hud", &ui);
    }

    /// Renders the screen to PNGs under the target directory, to look at:
    /// `cargo test -p game inventory_screenshot -- --ignored`.
    #[test]
    #[ignore = "needs a GPU; writes PNGs to look at"]
    fn inventory_screenshot() {
        use engine::{Camera, FrameParams, Gpu, Lighting, Renderer, glam::Vec3, offscreen};
        let gpu = match Gpu::new(Gpu::new_instance(), None) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("no GPU adapter, skipping: {e:#}");
                return;
            }
        };
        let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
        let frame = FrameParams {
            camera: Camera::default(),
            lighting: Lighting {
                light_pos: Vec3::ZERO,
                light_radius: 1.0,
                light_color: Vec3::ZERO,
                ambient: Vec3::ZERO,
                fog_color: Vec3::new(0.01, 0.008, 0.007),
                fog_start: 1.0,
                fog_end: 2.0,
                actors: engine::ActorFill::NONE,
                sky: None,
            },
        };
        let dir = std::env::var_os("CARGO_TARGET_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")
            });
        std::fs::create_dir_all(&dir).expect("target dir");

        let ranger = || crate::items::sample_character(Class::Ranger, 1);
        let mut shots: Vec<(String, u32, u32, Character, InventoryScreen)> = Vec::new();
        for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440)] {
            shots.push((
                format!("inventory_{w}"),
                w,
                h,
                ranger(),
                InventoryScreen::new(),
            ));
        }
        for (w, h) in [(1280, 720), (1920, 1080)] {
            let ch = ranger();
            let mut s = InventoryScreen::new();
            let held = (0..BACKPACK_SIZE)
                .map(Place::Backpack)
                .find(|&p| ch.inventory.get(p).is_some())
                .expect("something in the pack");
            s.held = Some(held);
            s.selected = Place::Backpack(23);
            shots.push((format!("inventory_{w}_held"), w, h, ch, s));
        }
        for class in [Class::Barbarian, Class::Mage] {
            let ch = crate::items::sample_character(class, 2);
            let mut s = InventoryScreen::new();
            s.selected = Place::Equipped(Slot::Chest);
            if class == Class::Mage {
                s.say(InvError::NotConsumable.message());
            }
            let name = format!("inventory_1280_{}", class.name().to_lowercase());
            shots.push((name, 1280, 720, ch, s));
        }
        // A cloak worn, its cell selected, and a quiver worn with a helm and
        // a bow.
        let mut s = InventoryScreen::new();
        s.selected = Place::Equipped(Slot::Back);
        let cloak = wearing_on_the_back(BackKind::Cloak);
        shots.push(("inventory_1280_cloak".into(), 1280, 720, cloak, s));
        let mut quiver = wearing_on_the_back(BackKind::Quiver);
        for at in [2, 5] {
            quiver.inventory.equip(Place::Backpack(at)).expect("equips");
        }
        let s = InventoryScreen::new();
        shots.push(("inventory_1280_quiver".into(), 1280, 720, quiver, s));
        // Points to spend: the keyboard on a tile just after spending one,
        // and the mouse resting on a "+".
        for (w, h) in [(1280, 720), (2560, 1440)] {
            let mut ch = ranger();
            ch.points = 4;
            let mut s = InventoryScreen::new();
            s.draw(&mut Ui::new(w, h), &ch, 1);
            s.selected = Place::Belt(0);
            s.update(&mut ch, &press(|i| i.up = true), 0.016);
            s.update(&mut ch, &press(|i| i.right = true), 0.016);
            s.update(&mut ch, &press(|i| i.activate = true), 0.016);
            shots.push((format!("inventory_{w}_points"), w, h, ch.clone(), s));
            let mut s = InventoryScreen::new();
            s.draw(&mut Ui::new(w, h), &ch, 1);
            let plus = Layout::new(w, h).plus[Attribute::Dexterity.index()];
            s.update(&mut ch, &press(|i| i.cursor = Some(plus.center())), 0.016);
            shots.push((format!("inventory_{w}_points_hover"), w, h, ch, s));
        }

        for (name, w, h, ch, screen) in shots {
            let mut ui = Ui::new(w, h);
            fake_scene(&mut ui);
            screen.draw(&mut ui, &ch, 1);
            let image = offscreen::render_to_image_with_ui(&gpu, &mut renderer, w, h, &frame, &ui)
                .expect("render");
            let path = dir.join(format!("{name}.png"));
            image.save_png(&path).expect("save");
            println!("wrote {name}.png ({} quads)", ui.quad_count());
        }
    }

    /// A stand-in for the 3D view behind the screen, a torchlit corridor in
    /// flat colour, so the dimming shows.
    fn fake_scene(ui: &mut Ui) {
        let (w, h) = (ui.width() as f32, ui.height() as f32);
        ui.fill_screen(Color::rgb8(46, 34, 26));
        ui.rect(0.0, h * 0.6, w, h * 0.4, Color::rgb8(30, 24, 20));
        ui.rect(
            w * 0.35,
            h * 0.2,
            w * 0.3,
            h * 0.45,
            Color::rgb8(12, 10, 10),
        );
        for i in 0..12 {
            let x = i as f32 * w / 12.0;
            ui.rect(x, 0.0, 2.0, h * 0.6, Color::rgb8(24, 18, 14));
        }
        ui.rect(
            w * 0.15,
            h * 0.3,
            w * 0.03,
            h * 0.08,
            Color::rgb8(240, 170, 70),
        );
    }
}
