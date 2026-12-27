//! The class screen: who to be, chosen at the start of a run (spec 4.6).
//!
//! The game puts it up over the town before a new character sets out, and
//! hands it each tick ([`ClassScreen::update`]) until it answers with a
//! [`ClassChoice`].
//!
//! As many cards side by side as fit, four at the design size, one for each
//! class: its emblem, name and what it is known for, its six starting
//! attributes with the two it leans on picked out, its starting health and
//! mana, what it sets out with, what the trainer can teach it (its perks
//! and, tagged so with their keys, its skills, in the order the trainer
//! lists them), the weapons to specialise in for a class that picks one
//! ([`traits::specialties`]), and its trait: no trait or one of the class's
//! own, what the one picked gives and costs, and the class's passive if it
//! has one. There are more classes than cards that fit, so the cards slide
//! along to keep the one picked in view, and a strip over them has every
//! class's emblem and name: the one picked is framed in brass, and a brass
//! line runs under those whose cards are in view. Over it all a heading,
//! and, when the last character to die passed coin on, a line saying so;
//! at its left the permadeath switch, on until the player turns it off,
//! with what it means beside it; along the bottom the key hints.
//!
//! A narrow window shows fewer cards, none narrower than [`CARD_MIN`], and
//! no names on the strip, and says less by the switch. A window too short for all a card has leaves out
//! the words naming its kit (the icons say it), then its emblem (the strip
//! has it), and then sets its tiles lower (see [`Form`]).
//!
//! Left and Right move from class to class, stopping at the ends; a number
//! key picks one directly; Up and Down step through the trait rows of the
//! card picked, stopping at the ends; Space takes the next of the weapons it
//! may specialise in, round and round; P turns permadeath off and on, for
//! whichever class sets out; Enter starts as the class picked, with the
//! trait and the weapon picked on its card. Each card keeps its own while
//! the screen is up. Escape goes back, when there is somewhere to go back
//! to. Moving the mouse over a card picks it; a click on a trait row or
//! a weapon picks that; a click on the permadeath switch flips it and
//! nothing else; a click on the strip picks that class and slides to
//! it; a click elsewhere on a card picks it, and a second click on it, or a
//! click on the Begin plate at the bottom of the card picked, starts.
//!
//! Drawn in the house style of the other screens: aged boards in an iron
//! frame, leather plates, a brass frame round the card picked. Input
//! handling is pure ([`ClassScreen::handle`] over a [`ClassInput`]) so it is
//! tested without a window.

use std::{cell::Cell, ops::Range};

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2, ui::fitted};

use crate::{
    hud::{self, Lettering},
    inventory_icons::{self as icons, Icon, Style},
    inventory_ui::{
        self as inv, BLOOD, BLOOD_BRIGHT, BONE, BRONZE, BRONZE_DK, CELL_EDGE, DIM_TEXT, FAINT,
        GOLD, GOOD, Rect, SELECT, board_panel, leather_plate, rarity_color,
    },
    items::{Attribute, Character, Class, Consumable, OffHandKind, Rarity, Slot, WeaponKind},
    shop_ui::{draw_hover, draw_selection, max_scroll, scroll_to_show},
    skills::KEY_NAMES,
    trainer_ui::{KEY_GAP, SKILL_TAG, TAG_GAP, boxed_rect, draw_boxed},
    training::{self, PerkDef},
    traits::{self, Trait},
    trim,
};

/// What the player decided on the class screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassChoice {
    /// Start a run as this class.
    Picked(Class),
    /// Go back to the list of saved characters.
    Back,
}

/// What the screen is told of the run about to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClassInfo {
    /// Coin the last character to die passed on, which the new one starts
    /// with. 0 if none.
    pub carried: u64,
    /// Whether there is anywhere to go back to. Without it the screen
    /// offers no way back and never answers [`ClassChoice::Back`].
    pub can_go_back: bool,
}

// ---------------------------------------------------------------------------
// What each class is
// ---------------------------------------------------------------------------

/// What the class is known for, in a line (spec 4.6).
pub fn identity(class: Class) -> &'static str {
    class.def().identity
}

/// How many health and mana potions the class sets out with on its belt.
pub fn starting_potions(class: Class) -> (usize, usize) {
    class.def().potions
}

/// What the class sets out with, `weapon` in hand, in words: "Axe, chest
/// piece, 2 health potions, torch".
pub fn kit_line(class: Class, weapon: WeaponKind) -> String {
    let (health, mana) = starting_potions(class);
    let mut line = format!("{}, chest piece, {health} health potions", weapon.name());
    match mana {
        0 => {}
        1 => line.push_str(", mana potion"),
        n => line.push_str(&format!(", {n} mana potions")),
    }
    // In the pack, for the off hand.
    line.push_str(", torch");
    line
}

/// The icons of what the class sets out with, in the order the line names
/// them: `weapon`, the chest piece, the potions, then the torch.
fn kit_icons(class: Class, weapon: WeaponKind) -> Vec<Icon> {
    let (health, mana) = starting_potions(class);
    let mut out = vec![Icon::Weapon(weapon), Icon::Armour(Slot::Chest)];
    out.extend(std::iter::repeat_n(
        Icon::Potion(Consumable::HealthPotion(0)),
        health,
    ));
    out.extend(std::iter::repeat_n(
        Icon::Potion(Consumable::ManaPotion(0)),
        mana,
    ));
    out.push(Icon::OffHand(OffHandKind::Torch));
    out
}

/// The most icons any class's kit has: what the icon row is laid out for.
#[cfg(test)]
const KIT_MAX: usize = 6;

/// A fresh character of `class`: where the starting health and mana come
/// from.
fn fresh(class: Class) -> Character {
    Character::new("", class)
}

/// "Lv 2": the level a perk needs, as the cards list it.
fn level_text(level: u32) -> String {
    format!("Lv {level}")
}

/// What a card's trait rows offer, in order: no trait, then the class's own.
pub fn trait_choices(class: Class) -> Vec<Option<Trait>> {
    std::iter::once(None)
        .chain(Trait::of(class).map(Some))
        .collect()
}

/// The words on a trait row.
pub fn choice_name(choice: Option<Trait>) -> &'static str {
    choice.map_or(NO_TRAIT, Trait::name)
}

/// What a trait row's pick gives, as the card says it: the trait's own
/// words, or for no trait, that nothing changes.
pub fn choice_gives(choice: Option<Trait>) -> &'static str {
    choice.map_or(NO_TRAIT_LINE, Trait::gives)
}

/// The line under the heading when the last character passed coin on.
pub fn carried_line(carried: u64) -> String {
    format!("{carried} coin passed on by the last character: the new one starts with it")
}

/// The line under the heading when nothing was passed on.
pub const FRESH_LINE: &str = "A new character sets out from the town";

/// The key hints, without the number keys and the mouse if `short`: a way
/// back only where there is one, and the weapon's key only if the class
/// picked has a weapon to pick (`weapon`).
pub fn hint_line(can_go_back: bool, weapon: bool, short: bool) -> String {
    let numbers = format!("1-{} pick", CLASSES.min(PICK_KEYS.len()));
    let hints = [
        (can_go_back, "Esc back"),
        (true, "Left/Right class"),
        (true, "Up/Down trait"),
        (weapon, "Space weapon"),
        (true, "P permadeath"),
        (!short, numbers.as_str()),
        (true, "Enter begin"),
        (!short, "Click twice begin"),
    ];
    let shown: Vec<&str> = hints.iter().filter(|h| h.0).map(|h| h.1).collect();
    shown.join("   ")
}

/// The words on the permadeath switch, by whether it is on.
const PERMADEATH: &str = "Permadeath";
const fn switch_word(on: bool) -> &'static str {
    if on { "On" } else { "Off" }
}

/// What the permadeath switch means as it stands, in two lines: in full,
/// and then in fewer words for a window without the room.
pub const fn permadeath_lines(on: bool) -> [[&'static str; 2]; 3] {
    if on {
        [
            ["Death is the end.", "The character is gone for good."],
            ["Death is the end.", "The character is gone."],
            ["Death is", "the end."],
        ]
    } else {
        [
            [
                "Death is not the end. You wake in town",
                "with what you carried, your coin lost.",
            ],
            ["You wake in town, your", "things kept, coin lost."],
            ["Wake in town", "but no coin."],
        ]
    }
}

/// The screen's heading.
pub const HEADING: &str = "Choose a class";
/// The words on the plate that starts and on the one that goes back.
const BEGIN: &str = "Begin";
const BACK: &str = "Back";
/// The headings of a card's last parts.
const KIT_HEAD: &str = "Sets out with";
const LEARN_HEAD: &str = "Can learn";
/// What follows the lines, those everyone of the class learns: said after
/// the heading, the first of these there is room for on the card. The levels
/// are [`training::PICK_LEVELS`].
const PICK_NOTES: [&str; 3] = [
    "then one of two at 11, 14, 17 and 20",
    "picks at 11, 14, 17, 20",
    "picks 11 14 17 20",
];
const WEAPON_HEAD: &str = "Specialty";
const TRAIT_HEAD: &str = "Trait";
/// The trait row that picks none, and what the card says of that pick.
const NO_TRAIT: &str = "No trait";
const NO_TRAIT_LINE: &str = "The class as it comes: nothing gained, nothing given up.";
/// The word before the name of the class's passive.
const PASSIVE_HEAD: &str = "Passive";

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// How many classes there are to pick from.
const CLASSES: usize = Class::ALL.len();

/// The design is 1280 x 720, grown by a whole number on bigger screens and
/// shrunk to fit a smaller window, as the town's screens are.
const DESIGN_W: f32 = inv::DESIGN_W as f32;
const DESIGN_H: f32 = inv::DESIGN_H as f32;
/// The least the screen is laid out at: with less, words are cut and parts
/// run into each other, so in a smaller window it is all shrunk to fit.
pub(crate) const LEAST: (u32, u32) = (800, 600);
/// The panel's margin from the design's edges, and the content's.
const MARGIN_X: f32 = 16.0;
const MARGIN_Y: f32 = 12.0;
const SIDE: f32 = 32.0;
/// The heading, the line under it and the rule under both, at the design
/// size.
const HEADING_Y: f32 = 22.0;
const LINE_Y: f32 = 46.0;
const RULE_Y: f32 = 60.0;
/// The strip of every class, and in it the room between two chips, inside
/// one either side, the emblem's size and the room between it and the name.
const STRIP_Y: f32 = 67.0;
const STRIP_H: f32 = 26.0;
const STRIP_GAP: f32 = 4.0;
const CHIP_PAD: f32 = 4.0;
const CHIP_EMBLEM: f32 = 20.0;
const CHIP_AIR: f32 = 4.0;
/// How wide a chip may be: with its name, and with its emblem alone.
const CHIP_MAX: f32 = 160.0;
const CHIP_BARE: f32 = 44.0;
/// From the strip down to the line under the classes in view, and how thick
/// it is.
const VIEW_AIR: f32 = 3.0;
const VIEW_H: f32 = 2.0;
/// The top of the cards, and their bottom up from the design's.
const CARDS_Y: f32 = 104.0;
const CARDS_UP: f32 = 42.0;
/// The most cards side by side, and the narrowest a card may be, which the
/// row of weapons takes: a window without the room shows fewer.
const CARDS_MAX: usize = 4;
pub const CARD_MIN: f32 = 227.0;
/// The hints up from the design's bottom, with room under them for word of
/// a newer release ([`crate::menu`]).
const HINTS_UP: f32 = 37.0;
/// Between two cards.
const CARD_GAP: f32 = 12.0;
/// Between the coin on the line under the heading and its words.
const COIN_AIR: f32 = 6.0;
/// Inside a card, either side.
const PAD: f32 = 10.0;
/// The Back plate in the header's top-right corner.
const BACK_W: f32 = 88.0;
const BACK_H: f32 = 26.0;
const BACK_Y: f32 = 19.0;
/// The permadeath switch in the header's top-left corner, level with the
/// heading and clear of the coin on the line under it: its top and height,
/// the room inside it at either end, and the room between its two words,
/// between it and the words on what it means, and between them and the
/// heading.
const SWITCH_Y: f32 = 19.0;
const SWITCH_H: f32 = 20.0;
const SWITCH_PAD: f32 = 10.0;
const SWITCH_AIR: f32 = 6.0;

/// A card's parts from the top, at the design size: the emblem, the name,
/// two lines of what it is known for, the attribute and vitals tiles, what
/// it sets out with (its icons, then the words naming them), what it can
/// learn, its trait and the Begin plate.
const EMBLEM: f32 = 56.0;
const NAME_H: f32 = 18.0;
const IDENTITY_H: f32 = 22.0;
const TILE_H: f32 = 22.0;
const TILE_GAP: f32 = 4.0;
const HEAD_H: f32 = 9.0;
const HEAD_AIR: f32 = 5.0;
const KIT_CELL: f32 = 28.0;
const KIT_GAP: f32 = 4.0;
const KIT_TEXT_H: f32 = 22.0;
const KIT_WORDS_H: f32 = HEAD_AIR + KIT_TEXT_H;
/// What it can learn: a line for each entry of the trainer's list before the
/// picks, perks and skills in the order they come, packed close (the letters are
/// capitals, so the line under each is clear of them) to leave the trait
/// its room on a small window.
const LEARN_PITCH: f32 = 11.0;
const LEARN_LINES: usize = 6;
/// The weapons a class may specialise in: a row of cells with its heading
/// before them, across the foot of what it can learn. Only the card of a
/// class with a weapon to pick has it, and its trait part starts that much
/// lower than its neighbours'.
const WEAPON_CELL: f32 = 20.0;
const WEAPON_GAP: f32 = 2.0;
const WEAPON_HEAD_AIR: f32 = 8.0;
/// Over the row of weapons, under the last thing it can learn.
const WEAPON_AIR: f32 = 3.0;
/// What the heading and all the lines need.
const LEARN_H: f32 = HEAD_H + HEAD_AIR + (LEARN_LINES as f32 - 1.0) * LEARN_PITCH + 9.0;

/// The tag and key on a skill's line stand this far over and under its
/// letters, at the design size: a pixel, so the boxes keep to the line.
const LEARN_BOX_PAD: f32 = 1.0;
/// The trait part: its heading, a row for each choice (no trait, and the
/// class's own, two at most), then the words on the pick and the passive.
const TRAIT_ROW: f32 = 12.0;
const TRAIT_ROWS: usize = 3;
/// The square at the left of a trait row, filled on the one picked, and
/// the room between it and the row's words.
const TRAIT_MARK: f32 = 5.0;
const MARK_AIR: f32 = 6.0;
/// Between the rows and the words on the pick.
const TRAIT_TEXT_AIR: f32 = 6.0;
/// From one line of the words on the pick to the next, as close as those of
/// what it can learn; and between them and the passive, which keeps to the
/// bottom of their room.
const TEXT_PITCH: f32 = 11.0;
const PASSIVE_GAP: f32 = 4.0;
/// Between the passive's heading and its name.
const PASSIVE_NAME_AIR: f32 = 8.0;
const TRAIT_FIXED_H: f32 = HEAD_H + HEAD_AIR + TRAIT_ROWS as f32 * TRAIT_ROW + TRAIT_TEXT_AIR;
const BEGIN_H: f32 = 28.0;
/// How many parts every card has whatever its room: the name, what it is
/// known for, the tiles, the kit's icons, what it can learn, the trait part
/// and the Begin plate. The emblem, an eighth, and the words naming the kit
/// come on top when there is room (see [`Form`]).
const CORE_PARTS: f32 = 7.0;
/// The room between the parts: as much as the card has to spare, within
/// these bounds. What is left over goes to the trait's words, above the
/// Begin plate, which keeps to the card's bottom.
const MIN_AIR: f32 = 4.0;
const MAX_AIR: f32 = 28.0;
/// Lines of what a class is known for and of its kit, at most.
const IDENTITY_LINES: usize = 2;
const KIT_LINES: usize = 2;

/// A tile's, a kit cell's and a weapon cell's height on a short window, the
/// tile's value in the small lettering.
const LOW_TILE_H: f32 = 14.0;
const LOW_KIT_CELL: f32 = 26.0;
const LOW_WEAPON_CELL: f32 = 14.0;

/// Where everything on the class screen goes, for one screen size and the
/// first class in view.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassLayout {
    /// Whole-number pixel scale of the design.
    pub scale: u32,
    /// Screen position of the design's top-left corner.
    pub origin: Vec2,
    /// The design's width and height in design pixels: 1280 x 720, or less
    /// on a smaller window.
    pub size: Vec2,
    pub panel: Rect,
    /// The Back plate, drawn and live only when there is a way back.
    pub back: Rect,
    /// The permadeath switch: the same plate whichever way it is set.
    pub permadeath: Rect,
    /// Every class on the strip, in the order of [`Class::ALL`], and
    /// whether there is room for their names.
    pub chips: Vec<Rect>,
    pub named: bool,
    /// The class of the first card in view, by index into [`Class::ALL`],
    /// and the cards in view from there on.
    pub first: usize,
    pub cards: Vec<Rect>,
    /// What the cards have room for: all the same, so they compare.
    form: Form,
}

/// Where the parts of one card go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardLayout {
    pub card: Rect,
    /// The left of the card's text, and how wide it may run.
    pub x: f32,
    pub w: f32,
    /// The top-left of the number key that picks it.
    pub tag: Vec2,
    /// The emblem, if the card has room for it.
    pub emblem: Option<Rect>,
    /// The tops of the name and of the first line of what it is known for.
    pub name_y: f32,
    pub identity_y: f32,
    /// The attribute tiles, by [`Attribute::index`].
    pub stats: [Rect; 6],
    /// Health and mana.
    pub vitals: [Rect; 2],
    /// The top of "Sets out with", of its icons and of the line naming
    /// them, if the card has room for it.
    pub kit_head_y: f32,
    pub kit_y: f32,
    pub kit_text_y: Option<f32>,
    /// The top of "Can learn" and of its first line.
    pub learn_head_y: f32,
    pub learn_y: f32,
    /// The top of the row of weapons to specialise in.
    pub weapons_y: f32,
    /// The top of "Trait", and a row for each choice, as
    /// [`trait_choices`] gives them (a class with fewer leaves the last
    /// empty).
    pub trait_head_y: f32,
    pub trait_rows: [Rect; TRAIT_ROWS],
    /// The room for what the pick gives and costs, from the top, and the
    /// class's passive, from the bottom.
    pub trait_text: Rect,
    /// The plate that starts, at the bottom.
    pub begin: Rect,
    /// The thin rules between the parts.
    pub rules: [f32; 4],
}

/// What the mouse is over on the class screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassHit {
    /// A class on the strip, by index into [`Class::ALL`].
    Chip(usize),
    /// A card, by index into [`Class::ALL`], away from its Begin plate,
    /// its trait rows and its weapons.
    Card(usize),
    /// One of the weapons a card's class may specialise in: the card, and
    /// where the weapon stands in the row.
    Weapon(usize, usize),
    /// A card's trait row: the card, and the row by index into
    /// [`trait_choices`].
    TraitRow(usize, usize),
    /// Where a card's Begin plate is (drawn on the card picked).
    Begin(usize),
    /// The permadeath switch.
    Permadeath,
    Back,
}

/// What the cards give up when they are short of room: the words naming
/// the kit go first, then the emblem, and then the tiles are set lower,
/// their values in the small lettering, and the cells of the kit and of the
/// weapons to specialise in are smaller too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Form {
    emblem: bool,
    kit_words: bool,
    low: bool,
}

impl Form {
    /// From the fullest to the barest.
    const ALL: [Form; 4] = {
        let full = Form {
            emblem: true,
            kit_words: true,
            low: false,
        };
        let no_words = Form {
            kit_words: false,
            ..full
        };
        let no_emblem = Form {
            emblem: false,
            ..no_words
        };
        let low = Form {
            low: true,
            ..no_emblem
        };
        [full, no_words, no_emblem, low]
    };

    /// An attribute's or a vital's tile.
    fn tile_h(self) -> f32 {
        if self.low { LOW_TILE_H } else { TILE_H }
    }

    /// One of the kit's cells.
    fn kit_cell(self) -> f32 {
        if self.low { LOW_KIT_CELL } else { KIT_CELL }
    }

    /// One of the weapons to specialise in.
    fn weapon_cell(self) -> f32 {
        if self.low {
            LOW_WEAPON_CELL
        } else {
            WEAPON_CELL
        }
    }

    /// What `class` can learn, with the row of weapons under it on the card
    /// of a class that has them.
    fn learn_h(self, class: Class) -> f32 {
        if traits::specialties(class, None).is_empty() {
            LEARN_H
        } else {
            LEARN_H + WEAPON_AIR + self.weapon_cell()
        }
    }

    /// The attribute and vitals tiles: three rows.
    fn stats_h(self) -> f32 {
        3.0 * self.tile_h() + 2.0 * TILE_GAP
    }

    /// The kit's heading and its icons.
    fn kit_icons_h(self) -> f32 {
        HEAD_H + HEAD_AIR + self.kit_cell()
    }

    /// The parts' heights together, at the design size, on the card that
    /// needs the most: `text_h` says how high the words on each class's
    /// trait stand.
    fn height(self, text_h: &[(Class, f32)]) -> f32 {
        let words = text_h
            .iter()
            .map(|&(class, text)| self.learn_h(class) + text)
            .fold(0.0, f32::max);
        let core = NAME_H + IDENTITY_H + TRAIT_FIXED_H + BEGIN_H;
        let mut h = core + self.stats_h() + self.kit_icons_h() + words;
        if self.emblem {
            h += EMBLEM;
        }
        if self.kit_words {
            h += KIT_WORDS_H;
        }
        h
    }

    /// How many gaps of air there are: one above each part, and one under
    /// the last.
    fn gaps(self) -> f32 {
        CORE_PARTS + f32::from(u8::from(self.emblem)) + 1.0
    }

    /// The fullest form that fits a card `card_h` high at the least air,
    /// or the barest if none does.
    fn for_card(card_h: f32, text_h: &[(Class, f32)]) -> Form {
        Form::ALL
            .into_iter()
            .find(|f| f.height(text_h) + f.gaps() * MIN_AIR <= card_h)
            .unwrap_or(Form::ALL[Form::ALL.len() - 1])
    }
}

/// How many of `len` cards go side by side across `room`, at the design
/// size: as many as have [`CARD_MIN`] each, [`CARDS_MAX`] at most.
fn cards_across(room: f32, len: usize) -> usize {
    let fit = ((room + CARD_GAP) / (CARD_MIN + CARD_GAP)).floor() as usize;
    fit.clamp(1, CARDS_MAX.min(len))
}

impl ClassLayout {
    /// For a `w` x `h` screen with the cards from class `first` on in view,
    /// or from as far along as they go.
    pub fn new(w: u32, h: u32, first: usize) -> Self {
        let scale = hud::scale_for(w, h);
        let k = scale as f32;
        let size = Vec2::new(
            (w as f32 / k).floor().min(DESIGN_W),
            (h as f32 / k).floor().min(DESIGN_H),
        );
        let origin = Vec2::new(
            ((w as f32 - size.x * k) / 2.0).floor(),
            ((h as f32 - size.y * k) / 2.0).floor(),
        );
        let mut l = Self {
            scale,
            origin,
            size,
            panel: Rect::ZERO,
            back: Rect::ZERO,
            permadeath: Rect::ZERO,
            chips: Vec::new(),
            named: false,
            first: 0,
            cards: Vec::new(),
            form: Form::ALL[0],
        };
        let (dw, dh) = (size.x, size.y);
        l.panel = l.d(MARGIN_X, MARGIN_Y, dw - 2.0 * MARGIN_X, dh - 2.0 * MARGIN_Y);
        l.back = l.d(dw - SIDE - BACK_W, BACK_Y, BACK_W, BACK_H);
        let words = l.label().width(PERMADEATH) + l.body().width(switch_word(false));
        let marks = 2.0 * SWITCH_PAD + TRAIT_MARK + MARK_AIR + SWITCH_AIR;
        l.permadeath = l.d(SIDE, SWITCH_Y, words / k + marks, SWITCH_H);
        (l.chips, l.named) = l.strip(CLASSES);

        let room = dw - 2.0 * SIDE;
        let shown = cards_across(room, CLASSES);
        l.first = first.min(max_scroll(CLASSES, shown));
        let n = shown as f32;
        let card_w = ((room - (n - 1.0) * CARD_GAP) / n).floor().max(0.0);
        let total = n * card_w + (n - 1.0) * CARD_GAP;
        let x0 = ((dw - total) / 2.0).floor();
        let card_h = (dh - CARDS_UP - CARDS_Y).max(0.0);
        l.cards = (0..shown)
            .map(|i| {
                let x = x0 + i as f32 * (card_w + CARD_GAP);
                l.d(x, CARDS_Y, card_w, card_h)
            })
            .collect();
        let text_h = l.trait_text_heights(l.cards[0].w - 2.0 * PAD * k);
        l.form = Form::for_card(card_h, &text_h);
        l
    }

    /// The strip for `len` classes: a chip each across the panel, and
    /// whether they have the room for the longest name.
    fn strip(&self, len: usize) -> (Vec<Rect>, bool) {
        let n = len as f32;
        let each = ((self.size.x - 2.0 * SIDE - (n - 1.0) * STRIP_GAP) / n).floor();
        let small = self.small();
        let longest = Class::ALL
            .into_iter()
            .map(|c| small.width(c.name()) / self.k())
            .fold(0.0, f32::max);
        let named = each >= 2.0 * CHIP_PAD + CHIP_EMBLEM + CHIP_AIR + longest;
        let w = each.min(if named { CHIP_MAX } else { CHIP_BARE });
        let x0 = ((self.size.x - n * w - (n - 1.0) * STRIP_GAP) / 2.0).floor();
        let chips = (0..len)
            .map(|i| self.d(x0 + i as f32 * (w + STRIP_GAP), STRIP_Y, w, STRIP_H))
            .collect();
        (chips, named)
    }

    /// The classes whose cards are in view, by index into [`Class::ALL`].
    pub fn in_view(&self) -> Range<usize> {
        self.first..self.first + self.cards.len()
    }

    /// The line on the strip under the classes in view.
    pub fn view_line(&self) -> Rect {
        let (a, b) = (
            self.chips[self.first],
            self.chips[self.first + self.cards.len() - 1],
        );
        let k = self.k();
        Rect::new(a.x, a.bottom() + VIEW_AIR * k, b.right() - a.x, VIEW_H * k)
    }

    /// A rectangle given at the design size, on screen.
    pub fn d(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let k = self.k();
        Rect::new(self.origin.x + x * k, self.origin.y + y * k, w * k, h * k)
    }

    /// A point given at the design size, on screen.
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        self.origin + Vec2::new(x, y) * self.k()
    }

    /// The pixel scale as a float.
    pub fn k(&self) -> f32 {
        self.scale as f32
    }

    /// The heading and each card's name: the HUD's arrival banner.
    pub(crate) fn title(&self) -> Lettering {
        Lettering::title(self.scale)
    }

    /// Values and the plates' words: twice the font.
    pub(crate) fn body(&self) -> Lettering {
        Lettering::plain(2 * self.scale)
    }

    /// Notes, part headings and hints: the HUD's labels.
    pub(crate) fn label(&self) -> Lettering {
        Lettering::label(self.scale)
    }

    /// Lines packed tight: the HUD's own numbers.
    pub(crate) fn small(&self) -> Lettering {
        Lettering::plain(self.scale)
    }

    /// The values on the tiles: twice the font, or on low tiles the small
    /// lettering.
    pub(crate) fn value(&self) -> Lettering {
        if self.form.low {
            self.small()
        } else {
            self.body()
        }
    }

    /// The room across the panel for a line of text.
    pub fn line_room(&self) -> f32 {
        (self.size.x - 2.0 * SIDE) * self.k()
    }

    /// Where the line under the heading goes, from the coin at its left to
    /// the end of its words, with `carried` coin passed on.
    fn line_rect(&self, carried: u64) -> Rect {
        let lt = self.label();
        let at = self.p(self.size.x / 2.0, LINE_Y);
        if carried == 0 {
            let w = lt.width(&lt.fit(FRESH_LINE, self.line_room()));
            return Rect::new(at.x - w / 2.0, at.y, w, lt.height());
        }
        let icon = icons::GRID * self.k();
        let room = self.line_room() - icon - COIN_AIR * self.k();
        let w = icon + COIN_AIR * self.k() + lt.width(&lt.fit(&carried_line(carried), room));
        let y = (at.y + (lt.height() - icon) / 2.0).round();
        Rect::new((at.x - w / 2.0).round(), y, w, icon)
    }

    /// The key hints for a screen with or without a way back and a weapon
    /// to pick: in full if they fit across the panel.
    pub fn hints_for(&self, can_go_back: bool, weapon: bool) -> String {
        let full = hint_line(can_go_back, weapon, false);
        if self.label().width(&full) <= self.line_room() {
            full
        } else {
            hint_line(can_go_back, weapon, true)
        }
    }

    /// Where the key hints line goes for `text`: centred along the bottom.
    pub fn hints_rect(&self, text: &str) -> Rect {
        let lt = self.label();
        let w = lt.width(text);
        let at = self.p(self.size.x / 2.0, self.size.y - HINTS_UP);
        Rect::new((at.x - w / 2.0).round(), at.y, w, lt.height())
    }

    /// The parts of the card of the class at `i` in [`Class::ALL`], one in
    /// view.
    pub fn card(&self, i: usize) -> CardLayout {
        debug_assert!(self.in_view().contains(&i), "card {i} is out of view");
        let k = self.k();
        let at = i.saturating_sub(self.first).min(self.cards.len() - 1);
        let card = self.cards[at];
        let form = self.form;
        let x = card.x + PAD * k;
        let w = card.w - 2.0 * PAD * k;
        let spare = card.h / k - form.height(&self.trait_text_heights(w));
        let air = (spare / form.gaps()).floor().clamp(MIN_AIR, MAX_AIR) * k;
        let mut y = card.y + air;

        let emblem = form.emblem.then(|| {
            let r = Rect::new(
                (card.center().x - EMBLEM * k / 2.0).round(),
                y,
                EMBLEM * k,
                EMBLEM * k,
            );
            y += EMBLEM * k + air;
            r
        });
        let name_y = y;
        y += NAME_H * k + air;
        let identity_y = y;
        y += IDENTITY_H * k + air;
        let rule0 = y - (air / 2.0).round();

        // Three attribute tiles a row, two rows, then health and mana.
        let third = ((w - 2.0 * TILE_GAP * k) / 3.0).floor();
        let half = ((w - TILE_GAP * k) / 2.0).floor();
        let mut stats = [Rect::ZERO; 6];
        for (j, r) in stats.iter_mut().enumerate() {
            let (col, row) = ((j % 3) as f32, (j / 3) as f32);
            *r = Rect::new(
                x + col * (third + TILE_GAP * k),
                y + row * (form.tile_h() + TILE_GAP) * k,
                third,
                form.tile_h() * k,
            );
        }
        let vy = y + 2.0 * (form.tile_h() + TILE_GAP) * k;
        let vitals = [
            Rect::new(x, vy, half, form.tile_h() * k),
            Rect::new(x + half + TILE_GAP * k, vy, half, form.tile_h() * k),
        ];
        y += form.stats_h() * k + air;
        let rule1 = y - (air / 2.0).round();

        let kit_head_y = y;
        let kit_y = y + (HEAD_H + HEAD_AIR) * k;
        y += form.kit_icons_h() * k;
        let kit_text_y = form.kit_words.then(|| {
            y += KIT_WORDS_H * k;
            kit_y + (form.kit_cell() + HEAD_AIR) * k
        });
        y += air;
        let rule2 = y - (air / 2.0).round();

        let learn_head_y = y;
        let learn_y = y + (HEAD_H + HEAD_AIR) * k;
        let weapons_y = y + (LEARN_H + WEAPON_AIR) * k;
        y += form.learn_h(Class::ALL[i]) * k + air;
        let rule3 = y - (air / 2.0).round();

        let trait_head_y = y;
        let rows_y = y + (HEAD_H + HEAD_AIR) * k;
        let trait_rows = std::array::from_fn(|n| {
            Rect::new(x, rows_y + n as f32 * TRAIT_ROW * k, w, TRAIT_ROW * k)
        });
        let text_y = rows_y + (TRAIT_ROWS as f32 * TRAIT_ROW + TRAIT_TEXT_AIR) * k;
        let begin = Rect::new(x, card.bottom() - air - BEGIN_H * k, w, BEGIN_H * k);
        let trait_text = Rect::new(x, text_y, w, (begin.y - air - text_y).max(0.0));
        CardLayout {
            card,
            x,
            w,
            tag: Vec2::new(card.x + 8.0 * k, card.y + 8.0 * k),
            emblem,
            name_y,
            identity_y,
            stats,
            vitals,
            kit_head_y,
            kit_y,
            kit_text_y,
            learn_head_y,
            learn_y,
            weapons_y,
            trait_head_y,
            trait_rows,
            trait_text,
            begin,
            rules: [rule0, rule1, rule2, rule3],
        }
    }

    /// From one line of the words on a trait to the next, on screen.
    fn text_pitch(&self) -> f32 {
        TEXT_PITCH * self.k()
    }

    /// The room at the design size that the words on each class's trait
    /// need, on cards `w` wide on screen: enough for the pick that says the
    /// most, and the passive.
    fn trait_text_heights(&self, w: f32) -> Vec<(Class, f32)> {
        let small = self.small();
        let lines = |text: &str| wrap(small, text, w, usize::MAX).len();
        Class::ALL
            .into_iter()
            .map(|class| {
                let pick = trait_choices(class)
                    .into_iter()
                    .map(|c| lines(choice_gives(c)) + c.and_then(Trait::costs).map_or(0, lines))
                    .max()
                    .unwrap_or(0);
                let passive = traits::passive(class).map_or(0, |p| 1 + lines(p.description));
                let h = self.text_height(pick + passive, passive > 0);
                (class, h / self.k())
            })
            .collect()
    }

    /// How high `lines` lines of the words on a trait stand on screen, with
    /// the gap before the passive if `passive`.
    fn text_height(&self, lines: usize, passive: bool) -> f32 {
        if lines == 0 {
            return 0.0;
        }
        let gap = if passive { PASSIVE_GAP * self.k() } else { 0.0 };
        (lines - 1) as f32 * self.text_pitch() + self.small().height() + gap
    }

    /// How many lines of the words on a trait fit `h` high, with the gap
    /// before the passive if `passive`.
    fn text_lines(&self, h: f32, passive: bool) -> usize {
        let gap = if passive { PASSIVE_GAP * self.k() } else { 0.0 };
        let h = h - gap - self.small().height();
        if h < 0.0 {
            0
        } else {
            (h / self.text_pitch()).floor() as usize + 1
        }
    }

    /// The `n`th of the kit's icon cells on card `c`.
    pub fn kit_cell(&self, c: &CardLayout, n: usize) -> Rect {
        let k = self.k();
        let cell = self.form.kit_cell();
        Rect::new(
            c.x + n as f32 * (cell + KIT_GAP) * k,
            c.kit_y,
            cell * k,
            cell * k,
        )
    }

    /// The `n`th of the weapons to specialise in on card `c`, in a row
    /// after their heading.
    pub fn weapon_cell(&self, c: &CardLayout, n: usize) -> Rect {
        let k = self.k();
        let cell = self.form.weapon_cell();
        let x = c.x + self.label().width(WEAPON_HEAD) + WEAPON_HEAD_AIR * k;
        Rect::new(
            x + n as f32 * (cell + WEAPON_GAP) * k,
            c.weapons_y,
            cell * k,
            cell * k,
        )
    }

    /// What is under `pos`, `pick` telling each class's trait (which
    /// weapons there are goes by it). The Back plate only counts when there
    /// is a way back.
    pub fn hit(
        &self,
        pos: Vec2,
        can_go_back: bool,
        pick: impl Fn(Class) -> Option<Trait>,
    ) -> Option<ClassHit> {
        if can_go_back && self.back.contains(pos) {
            return Some(ClassHit::Back);
        }
        if self.permadeath.contains(pos) {
            return Some(ClassHit::Permadeath);
        }
        if let Some(i) = self.chips.iter().position(|r| r.contains(pos)) {
            return Some(ClassHit::Chip(i));
        }
        let at = self.cards.iter().position(|r| r.contains(pos))?;
        let i = self.first + at;
        let class = Class::ALL[i];
        let c = self.card(i);
        let choices = trait_choices(class).len();
        let weapons = traits::specialties(class, pick(class)).len();
        Some(if c.begin.contains(pos) {
            ClassHit::Begin(i)
        } else if let Some(n) = (0..choices).find(|&n| c.trait_rows[n].contains(pos)) {
            ClassHit::TraitRow(i, n)
        } else if let Some(n) = (0..weapons).find(|&n| self.weapon_cell(&c, n).contains(pos)) {
            ClassHit::Weapon(i, n)
        } else {
            ClassHit::Card(i)
        })
    }
}

/// A run of text placed on the screen: where, in what hand and colour.
#[derive(Debug, Clone)]
struct Piece {
    x: f32,
    y: f32,
    lt: Lettering,
    color: Color,
    text: String,
}

/// `n` lines shared out among parts wanting `want` lines each, in order:
/// first a line to each that wants any, while they last, then the rest to
/// each in turn up to what it wants.
fn share(want: &[usize], n: usize) -> Vec<usize> {
    let mut got = vec![0; want.len()];
    let mut left = n;
    for (g, &w) in got.iter_mut().zip(want) {
        if w > 0 && left > 0 {
            *g = 1;
            left -= 1;
        }
    }
    for (g, &w) in got.iter_mut().zip(want) {
        let more = w.saturating_sub(*g).min(left);
        *g += more;
        left -= more;
    }
    got
}

/// The words of card `c`'s trait part under its rows, for `class` with
/// `pick` picked: what the pick gives, what it costs set apart in blood
/// red, and at the bottom the class's passive, its name by "Passive". Cut
/// down with ".." only when the card is too short for them all.
fn trait_pieces(l: &ClassLayout, c: &CardLayout, class: Class, pick: Option<Trait>) -> Vec<Piece> {
    let k = l.k();
    let (small, label) = (l.small(), l.label());
    let pitch = l.text_pitch();
    let lines = |text: &str| wrap(small, text, c.w, usize::MAX).len();
    let passive = traits::passive(class);
    let gives = choice_gives(pick);
    let gives_color = if pick.is_some() { BONE } else { DIM_TEXT };
    let costs = pick.and_then(Trait::costs);
    let want = [
        lines(gives),
        costs.map_or(0, lines),
        usize::from(passive.is_some()),
        passive.map_or(0, |p| lines(p.description)),
    ];
    let room = l.text_lines(c.trait_text.h, passive.is_some());
    let got = share(&want, room);

    let mut out = Vec::new();
    let mut y = c.trait_text.y;
    for (text, color, n) in [
        (gives, gives_color, got[0]),
        (costs.unwrap_or_default(), BLOOD_BRIGHT, got[1]),
    ] {
        if n == 0 {
            continue;
        }
        for line in wrap(small, text, c.w, n) {
            out.push(Piece {
                x: c.x,
                y,
                lt: small,
                color,
                text: line,
            });
            y += pitch;
        }
    }
    if let Some(p) = passive
        && got[2] > 0
    {
        let shown = got[2] + got[3];
        let mut y = c.trait_text.bottom() - (shown - 1) as f32 * pitch - small.height();
        let head = label.fit(PASSIVE_HEAD, c.w);
        let name_x = c.x + label.width(&head) + PASSIVE_NAME_AIR * k;
        let name = small.fit(p.name, (c.x + c.w - name_x).max(0.0));
        out.push(Piece {
            x: c.x,
            y,
            lt: label,
            color: GOLD,
            text: head,
        });
        if !name.is_empty() {
            out.push(Piece {
                x: name_x,
                y,
                lt: small,
                color: BONE,
                text: name,
            });
        }
        if got[3] > 0 {
            for line in wrap(small, p.description, c.w, got[3]) {
                y += pitch;
                out.push(Piece {
                    x: c.x,
                    y,
                    lt: small,
                    color: DIM_TEXT,
                    text: line,
                });
            }
        }
    }
    out
}

/// The words by the permadeath switch on what it means set as it is (`on`),
/// between it and the heading: as many of them as fit there. They stand out when it is off, which is not how a run usually goes.
fn permadeath_pieces(l: &ClassLayout, on: bool) -> Vec<Piece> {
    let small = l.small();
    let x = l.permadeath.right() + SWITCH_AIR * l.k();
    let heading = l.p(l.size.x / 2.0, 0.0).x - l.title().width(HEADING) / 2.0;
    let room = (heading - SWITCH_AIR * l.k() - x).max(0.0);
    let ways = permadeath_lines(on);
    let lines = ways
        .into_iter()
        .find(|lines| lines.iter().all(|line| small.width(line) <= room))
        .unwrap_or(ways[ways.len() - 1]);
    let high = (lines.len() - 1) as f32 * l.text_pitch() + small.height();
    let top = (l.permadeath.center().y - high / 2.0).round();
    lines
        .into_iter()
        .enumerate()
        .map(|(n, line)| Piece {
            x,
            y: top + n as f32 * l.text_pitch(),
            lt: small,
            color: if on { DIM_TEXT } else { BONE },
            text: small.fit(line, room),
        })
        .collect()
}

/// `text` broken at spaces into at most `max` lines no wider than `room`
/// in `lt`, the last cut down with ".." if what is left does not fit.
fn wrap(lt: Lettering, text: &str, room: f32, max: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(first) = words.next() {
        if lines.len() + 1 >= max {
            let rest: Vec<&str> = std::iter::once(first).chain(words).collect();
            lines.push(lt.fit(&rest.join(" "), room));
            break;
        }
        let mut line = first.to_string();
        while let Some(&next) = words.peek() {
            let longer = format!("{line} {next}");
            if lt.width(&longer) > room {
                break;
            }
            line = longer;
            words.next();
        }
        lines.push(lt.fit(&line, room));
    }
    lines
}

// ---------------------------------------------------------------------------
// Input and state
// ---------------------------------------------------------------------------

/// One tick's input for the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ClassInput {
    /// Left or A: the card to the left.
    pub left: bool,
    /// Right or D: the card to the right.
    pub right: bool,
    /// Up or W: the trait row above, on the card picked.
    pub up: bool,
    /// Down or S: the trait row below, on the card picked.
    pub down: bool,
    /// 1 to 9 (on the row or the keypad): that class, counted from 0.
    pub pick: Option<usize>,
    /// Space: the next weapon to specialise in, on the card picked.
    pub weapon: bool,
    /// P: permadeath off, or on again.
    pub permadeath: bool,
    /// Enter, keypad Enter or E: start as the card picked.
    pub activate: bool,
    /// Escape: go back.
    pub back: bool,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    /// The left button went down this tick.
    pub click: bool,
}

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const UP_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
const DOWN_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
const ACTIVATE_KEYS: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE];
const WEAPON_KEYS: [KeyCode; 1] = [KeyCode::Space];
const PERMADEATH_KEYS: [KeyCode; 1] = [KeyCode::KeyP];
/// The keys that pick each of the first nine classes, on the row and on the
/// keypad.
const PICK_KEYS: [[KeyCode; 2]; 9] = [
    [KeyCode::Digit1, KeyCode::Numpad1],
    [KeyCode::Digit2, KeyCode::Numpad2],
    [KeyCode::Digit3, KeyCode::Numpad3],
    [KeyCode::Digit4, KeyCode::Numpad4],
    [KeyCode::Digit5, KeyCode::Numpad5],
    [KeyCode::Digit6, KeyCode::Numpad6],
    [KeyCode::Digit7, KeyCode::Numpad7],
    [KeyCode::Digit8, KeyCode::Numpad8],
    [KeyCode::Digit9, KeyCode::Numpad9],
];

impl ClassInput {
    pub fn from_input(input: &InputState) -> Self {
        let pressed = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            left: pressed(&LEFT_KEYS),
            right: pressed(&RIGHT_KEYS),
            up: pressed(&UP_KEYS),
            down: pressed(&DOWN_KEYS),
            pick: PICK_KEYS.iter().position(|keys| pressed(keys)),
            weapon: pressed(&WEAPON_KEYS),
            permadeath: pressed(&PERMADEATH_KEYS),
            activate: pressed(&ACTIVATE_KEYS),
            back: input.was_pressed(KeyCode::Escape),
            cursor: input.cursor_pos(),
            click: input.mouse_pressed(MouseButton::Left),
        }
    }
}

/// Where `class` stands in [`Class::ALL`].
fn index_of(class: Class) -> usize {
    Class::ALL.iter().position(|&c| c == class).unwrap_or(0)
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct ClassScreen {
    selected: Class,
    /// Each card's trait row picked, by index into [`trait_choices`]: 0,
    /// no trait, until the player picks one.
    picks: [usize; CLASSES],
    /// The weapon the player picked for each class to specialise in, if
    /// they have: kept while another trait rules it out, and back when it
    /// no longer does ([`ClassScreen::specialty`]).
    weapons: [Option<WeaponKind>; CLASSES],
    /// The first class in view, as last laid out.
    first: Cell<usize>,
    /// The card the last click landed on, while nothing else has moved the
    /// choice since: a click on it again starts.
    clicked: Option<Class>,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for mouse hit tests in `update`.
    screen_size: Cell<(u32, u32)>,
    /// Whether death is to be the end of the character about to be made
    /// ([`Character::permadeath`]): on until the player turns it off, and
    /// as they left it for whoever they make next.
    permadeath: bool,
}

impl Default for ClassScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl ClassScreen {
    /// The screen with the first class picked, and no trait on any card.
    pub fn new() -> Self {
        Self {
            selected: Class::ALL[0],
            picks: [0; CLASSES],
            weapons: [None; CLASSES],
            first: Cell::new(0),
            clicked: None,
            cursor: None,
            screen_size: Cell::new((inv::DESIGN_W, inv::DESIGN_H)),
            permadeath: true,
        }
    }

    /// Whether death is to be the end of the character about to be made.
    pub fn permadeath(&self) -> bool {
        self.permadeath
    }

    /// Sets whether death is to be the end of the character about to be
    /// made, whatever its class.
    pub fn set_permadeath(&mut self, on: bool) {
        self.permadeath = on;
        self.clicked = None;
    }

    /// The class picked: the one Enter would start as.
    pub fn selected(&self) -> Class {
        self.selected
    }

    /// The trait picked for `class` on its card, if any: what a run begun
    /// as that class sets out with.
    pub fn run_trait(&self, class: Class) -> Option<Trait> {
        let n = self.picks[index_of(class)];
        trait_choices(class).get(n).copied().flatten()
    }

    /// The weapon picked for `class` to specialise in, if it is a class
    /// that does: the player's pick if its trait allows it, else the first
    /// there is.
    pub fn specialty(&self, class: Class) -> Option<WeaponKind> {
        let offered = traits::specialties(class, self.run_trait(class));
        self.weapons[index_of(class)]
            .filter(|w| offered.contains(w))
            .or(offered.first().copied())
    }

    /// The weapon `class` sets out with: its specialty, or its own.
    fn weapon(&self, class: Class) -> WeaponKind {
        self.specialty(class)
            .unwrap_or_else(|| WeaponKind::starting(class))
    }

    /// Where everything goes on a `w` x `h` screen, the cards slid along
    /// only as far as it takes to have the class picked among them.
    fn layout(&self, w: u32, h: u32) -> ClassLayout {
        let l = ClassLayout::new(w, h, self.first.get());
        let at = index_of(self.selected);
        let first = scroll_to_show(l.first, at, l.cards.len(), CLASSES);
        self.first.set(first);
        if first == l.first {
            l
        } else {
            ClassLayout::new(w, h, first)
        }
    }

    /// Picks `class`, as when the screen comes up after a character of
    /// that class.
    pub fn select(&mut self, class: Class) {
        self.selected = class;
        self.clicked = None;
    }

    /// Picks `choice` on `class`'s card, as when the screen comes up after
    /// a character who had it. A trait of another class is not taken: the
    /// card keeps what it had.
    pub fn select_trait(&mut self, class: Class, choice: Option<Trait>) {
        if let Some(n) = trait_choices(class).iter().position(|&c| c == choice) {
            self.picks[index_of(class)] = n;
            self.clicked = None;
        }
    }

    /// Picks `weapon` for `class` to specialise in. One its trait does not
    /// allow, or a class that has no specialty, is not taken: the card keeps
    /// what it had.
    pub fn select_specialty(&mut self, class: Class, weapon: WeaponKind) {
        if traits::specialties(class, self.run_trait(class)).contains(&weapon) {
            self.weapons[index_of(class)] = Some(weapon);
            self.clicked = None;
        }
    }

    /// Takes the next weapon the card picked may specialise in, the first
    /// after the last.
    fn next_specialty(&mut self) {
        let class = self.selected;
        let offered = traits::specialties(class, self.run_trait(class));
        let at = offered
            .iter()
            .position(|&w| Some(w) == self.specialty(class));
        if let Some(at) = at {
            self.select_specialty(class, offered[(at + 1) % offered.len()]);
        }
    }

    /// Steps the trait of the card picked by `by` rows, stopping at the
    /// ends. True if it moved.
    fn step_trait(&mut self, by: isize) -> bool {
        let at = index_of(self.selected);
        let last = trait_choices(self.selected).len() - 1;
        let to = self.picks[at].saturating_add_signed(by).min(last);
        let moved = to != self.picks[at];
        self.picks[at] = to;
        moved
    }

    /// Picks `class` by the keyboard or the mouse passing over it: a click
    /// on it afterwards only picks it.
    fn move_to(&mut self, class: Class) {
        if class != self.selected {
            self.selected = class;
            self.clicked = None;
        }
    }

    /// One tick. `Some` once the player has decided.
    pub fn update(
        &mut self,
        input: &InputState,
        info: &ClassInfo,
        _dt: f32,
    ) -> Option<ClassChoice> {
        self.handle(&ClassInput::from_input(input), info)
    }

    /// [`Self::update`] for input already read.
    pub fn handle(&mut self, input: &ClassInput, info: &ClassInfo) -> Option<ClassChoice> {
        if input.back && info.can_go_back {
            return Some(ClassChoice::Back);
        }
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let layout = self.layout(w, h);
        // What was picked before the mouse moved this tick: a Begin plate
        // only starts when it was already on show.
        let before = self.selected;

        // Moving the mouse over a card picks it; a still mouse leaves the
        // keyboard's choice alone.
        let under = input
            .cursor
            .and_then(|c| layout.hit(c / shrunk, info.can_go_back, |class| self.run_trait(class)));
        if input.cursor != self.cursor
            && let Some(
                ClassHit::Card(i)
                | ClassHit::Begin(i)
                | ClassHit::TraitRow(i, _)
                | ClassHit::Weapon(i, _),
            ) = under
        {
            self.move_to(Class::ALL[i]);
        }
        self.cursor = input.cursor;
        if input.click {
            match under {
                Some(ClassHit::Back) => return Some(ClassChoice::Back),
                Some(ClassHit::Begin(i)) if Class::ALL[i] == before => {
                    return Some(ClassChoice::Picked(before));
                }
                // A trait row picks its trait, and its card; it is neither
                // click of the two that start.
                Some(ClassHit::TraitRow(i, n)) => {
                    self.selected = Class::ALL[i];
                    self.picks[i] = n.min(trait_choices(self.selected).len() - 1);
                    self.clicked = None;
                }
                // Nor is a weapon, which it picks the same way.
                Some(ClassHit::Weapon(i, n)) => {
                    let class = Class::ALL[i];
                    self.selected = class;
                    let offered = traits::specialties(class, self.run_trait(class));
                    if let Some(&weapon) = offered.get(n) {
                        self.select_specialty(class, weapon);
                    }
                    self.clicked = None;
                }
                // Nor the permadeath switch, which picks no card.
                Some(ClassHit::Permadeath) => self.set_permadeath(!self.permadeath),
                // Nor a class on the strip: its card slides into view.
                Some(ClassHit::Chip(i)) => {
                    self.selected = Class::ALL[i];
                    self.clicked = None;
                }
                Some(ClassHit::Card(i) | ClassHit::Begin(i)) => {
                    let class = Class::ALL[i];
                    if self.clicked == Some(class) && self.selected == class {
                        return Some(ClassChoice::Picked(class));
                    }
                    self.selected = class;
                    self.clicked = Some(class);
                }
                None => {}
            }
        }

        // The keyboard.
        let at = index_of(self.selected);
        let mut to = at;
        if input.left {
            to = to.saturating_sub(1);
        }
        if input.right {
            to = (to + 1).min(Class::ALL.len() - 1);
        }
        if let Some(n) = input.pick.filter(|&n| n < Class::ALL.len()) {
            to = n;
        }
        if input.left || input.right || input.pick.is_some() {
            self.move_to(Class::ALL[to]);
            self.clicked = None;
        }
        // Up and Down step through the trait rows of the card picked.
        let by = isize::from(input.down) - isize::from(input.up);
        if by != 0 && self.step_trait(by) {
            self.clicked = None;
        }
        if input.weapon {
            self.next_specialty();
        }
        if input.permadeath {
            self.set_permadeath(!self.permadeath);
        }
        if input.activate {
            return Some(ClassChoice::Picked(self.selected));
        }
        None
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, info: &ClassInfo) {
        self.screen_size.set(ui.size());
        ui.at_least(LEAST, |ui| self.draw_whole(ui, info));
    }

    /// [`ClassScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, info: &ClassInfo) {
        let l = self.layout(ui.width(), ui.height());
        let k = l.k();
        ui.fade_to_black(inv::DIM);
        board_panel(ui, l.panel, k);

        // The heading, the line under it and a blood-red rule.
        let head = l.p(l.size.x / 2.0, HEADING_Y);
        let title = l.title();
        let room = l.line_room() - 2.0 * (BACK_W + 16.0) * k;
        title.draw_centered(ui, head.x, head.y, GOLD, &title.fit(HEADING, room));
        draw_line(ui, &l, info.carried);
        draw_permadeath(ui, &l, self.permadeath);
        let rule = l.d(SIDE, RULE_Y, l.size.x - 2.0 * SIDE, 2.0);
        ui.rect(rule.x, rule.y, rule.w, rule.h, BLOOD);

        draw_strip(ui, &l, index_of(self.selected));
        for i in l.in_view() {
            draw_card(ui, &l, i, self);
        }
        // What the mouse would pick, where nothing else shows it.
        let (_, shrunk) = fitted(self.screen_size.get(), LEAST);
        let under = self
            .cursor
            .and_then(|c| l.hit(c / shrunk, info.can_go_back, |class| self.run_trait(class)));
        match under {
            Some(ClassHit::Chip(i)) if Class::ALL[i] != self.selected => {
                draw_hover(ui, l.chips[i], k);
            }
            Some(ClassHit::Weapon(i, n)) => {
                draw_hover(ui, l.weapon_cell(&l.card(i), n), k);
            }
            Some(ClassHit::Permadeath) => draw_hover(ui, l.permadeath, k),
            _ => {}
        }

        if info.can_go_back {
            let b = l.back;
            leather_plate(ui, b, k);
            let body = l.body();
            let y = (b.y + (b.h - body.height()) / 2.0).round();
            body.draw_centered(ui, b.center().x, y, DIM_TEXT, BACK);
        }
        let hints = l.hints_for(info.can_go_back, self.specialty(self.selected).is_some());
        let r = l.hints_rect(&hints);
        l.label().draw(ui, r.x, r.y, DIM_TEXT, &hints);
    }
}

/// The line under the heading: the coin passed on, by a heap of coins, or
/// that a new character sets out.
fn draw_line(ui: &mut Ui, l: &ClassLayout, carried: u64) {
    let k = l.k();
    let lt = l.label();
    let r = l.line_rect(carried);
    if carried == 0 {
        let text = lt.fit(FRESH_LINE, l.line_room());
        lt.draw_centered(ui, r.center().x, r.y, DIM_TEXT, &text);
        return;
    }
    let past = (icons::GRID + COIN_AIR) * k;
    let text = lt.fit(&carried_line(carried), l.line_room() - past);
    icons::draw(ui, Icon::Coins, r.x, r.y, k, GOLD, Style::Full);
    lt.draw(ui, r.x + past, l.p(0.0, LINE_Y).y, GOLD, &text);
}

/// The permadeath switch and what it means as it is set: on, its square is
/// filled and its word blood red; off, the square is empty, and the word and
/// the plate's edge are green.
fn draw_permadeath(ui: &mut Ui, l: &ClassLayout, on: bool) {
    let k = l.k();
    let (label, body) = (l.label(), l.body());
    let r = l.permadeath;
    leather_plate(ui, r, k);
    let m = TRAIT_MARK * k;
    let (mx, my) = (r.x + SWITCH_PAD * k, (r.y + (r.h - m) / 2.0).round());
    let color = if on { BLOOD_BRIGHT } else { GOOD };
    if on {
        ui.rect(mx, my, m, m, color);
    } else {
        ui.rect_outline(r.x, r.y, r.w, r.h, k, color);
        ui.rect_outline(mx, my, m, m, k, color);
    }
    let ly = (r.y + (r.h - label.height()) / 2.0).round();
    label.draw(ui, mx + m + MARK_AIR * k, ly, BONE, PERMADEATH);
    let by = (r.y + (r.h - body.height()) / 2.0).round();
    body.draw_right(ui, r.right() - SWITCH_PAD * k, by, color, switch_word(on));
    for p in permadeath_pieces(l, on) {
        p.lt.draw(ui, p.x, p.y, p.color, &p.text);
    }
}

/// The strip: every class's emblem and, where there is room, its name, the
/// one at `picked` framed in brass, those whose cards are out of view
/// dimmer, and the line under those in view.
fn draw_strip(ui: &mut Ui, l: &ClassLayout, picked: usize) {
    let k = l.k();
    let small = l.small();
    for (i, &r) in l.chips.iter().enumerate() {
        let shown = l.in_view().contains(&i);
        let (edge, word, tint) = if i == picked {
            (GOLD, BONE, 1.0)
        } else if shown {
            (BRONZE, BONE, 0.85)
        } else {
            (BRONZE_DK, DIM_TEXT, 0.6)
        };
        trim::slot(ui, r, k, edge);
        if i == picked {
            let wash = r.inset(k);
            ui.rect(wash.x, wash.y, wash.w, wash.h, SELECT.with_alpha(0.12));
            ui.rect_outline(wash.x, wash.y, wash.w, wash.h, k, edge);
        }
        let size = CHIP_EMBLEM * k;
        let name = Class::ALL[i].name();
        let (x, w) = if l.named {
            (r.x + CHIP_PAD * k, size + CHIP_AIR * k + small.width(name))
        } else {
            (r.x + ((r.w - size) / 2.0).floor(), size)
        };
        // A chip wider than its name needs has it in the middle.
        let x = if l.named {
            x + ((r.w - 2.0 * CHIP_PAD * k - w) / 2.0).floor().max(0.0)
        } else {
            x
        };
        let y = r.y + ((r.h - size) / 2.0).floor();
        let u = size / icons::EMBLEM_GRID;
        icons::draw_emblem(ui, Class::ALL[i], x, y, u, Color::rgb(tint, tint, tint));
        if l.named {
            let ty = (r.y + (r.h - small.height()) / 2.0).round();
            small.draw(ui, x + size + CHIP_AIR * k, ty, word, name);
        }
    }
    let line = l.view_line();
    ui.rect(line.x, line.y, line.w, line.h, GOLD);
}

/// The card of the class at `i` in [`Class::ALL`], as `screen` has it; the
/// one picked gets the brass frame and the Begin plate.
fn draw_card(ui: &mut Ui, l: &ClassLayout, i: usize, screen: &ClassScreen) {
    let class = Class::ALL[i];
    let picked = class == screen.selected;
    let pick = screen.run_trait(class);
    let weapon = screen.weapon(class);
    let k = l.k();
    let c = l.card(i);
    let r = c.card;
    leather_plate(ui, r, k);
    if picked {
        let wash = r.inset(2.0 * k);
        ui.rect(wash.x, wash.y, wash.w, wash.h, SELECT.with_alpha(0.04));
    }
    let (label, body, small) = (l.label(), l.body(), l.small());
    let tag_color = if picked { GOLD } else { FAINT };
    label.draw(ui, c.tag.x, c.tag.y, tag_color, &(i + 1).to_string());

    if let Some(emblem) = c.emblem {
        draw_emblem(ui, emblem, class, k);
    }
    let cx = r.center().x;
    let title = l.title();
    let name_color = if picked { BONE } else { DIM_TEXT };
    let name = title.fit(class.name(), c.w);
    title.draw_centered(ui, cx, c.name_y, name_color, &name);
    let pitch = (label.height() + 4.0 * k).round();
    for (n, line) in wrap(label, identity(class), c.w, IDENTITY_LINES)
        .iter()
        .enumerate()
    {
        let y = c.identity_y + n as f32 * pitch;
        label.draw_centered(ui, cx, y, DIM_TEXT, line);
    }
    for y in c.rules {
        ui.rect(c.x, y, c.w, k, BRONZE_DK);
    }

    // The attributes, the two the class leans on in brass.
    let base = class.base_attributes();
    let primary = class.primary_attributes();
    for a in Attribute::ALL {
        let lead = primary.contains(&a);
        let (edge, word, value) = if lead {
            (GOLD, GOLD, BONE)
        } else {
            (CELL_EDGE, DIM_TEXT, DIM_TEXT)
        };
        let t = c.stats[a.index()];
        draw_tile(
            ui,
            l,
            t,
            edge,
            (a.short(), word),
            (base.get(a).to_string(), value),
        );
    }
    let ch = fresh(class);
    let vitals = [
        ("Health", ch.max_health(), hud::TEXT_BLOOD),
        ("Mana", ch.max_mana(), hud::MANA.lit),
    ];
    for (t, (word, value, color)) in c.vitals.into_iter().zip(vitals) {
        draw_tile(
            ui,
            l,
            t,
            CELL_EDGE,
            (word, DIM_TEXT),
            (value.to_string(), color),
        );
    }

    // What it sets out with: the icons, then the words.
    label.draw(ui, c.x, c.kit_head_y, GOLD, KIT_HEAD);
    let accent = rarity_color(Rarity::Common);
    for (n, icon) in kit_icons(class, weapon).into_iter().enumerate() {
        let cell = l.kit_cell(&c, n);
        trim::slot(ui, cell, k, CELL_EDGE);
        let u = 2.0 * k;
        let s = icons::GRID * u;
        let (ix, iy) = (cell.x + (cell.w - s) / 2.0, cell.y + (cell.h - s) / 2.0);
        icons::draw(ui, icon, ix, iy, u, accent, Style::Full);
    }
    if let Some(text_y) = c.kit_text_y {
        let pitch = (small.height() + 4.0 * k).round();
        for (n, line) in wrap(small, &kit_line(class, weapon), c.w, KIT_LINES)
            .iter()
            .enumerate()
        {
            let y = text_y + n as f32 * pitch;
            small.draw(ui, c.x, y, BONE, line);
        }
    }

    // What the trainer can teach it, and at what level; a skill marked so,
    // with its key, as the trainer's list has it.
    label.draw(ui, c.x, c.learn_head_y, GOLD, LEARN_HEAD);
    let (right, y) = (c.x + c.w, c.learn_head_y);
    small.draw_right(ui, right, y, DIM_TEXT, pick_note(l, c.w));
    for (n, def) in training::catalogue(class)
        .iter()
        .take(LEARN_LINES)
        .enumerate()
    {
        let line = learn_line(l, &c, n, def);
        small.draw(ui, c.x, line.y, DIM_TEXT, &level_text(def.level));
        small.draw(ui, line.name.x, line.y, BONE, &line.text);
        if let Some(tag) = line.tag {
            draw_boxed(ui, label, tag, SKILL_TAG, k, (BRONZE, GOLD));
        }
        if let (Some(skill), Some(key)) = (def.skill, line.key) {
            let key_name = KEY_NAMES[skill.def().slot];
            draw_boxed(ui, label, key, key_name, k, (BRONZE, BONE));
        }
    }

    // The weapons it may specialise in, the one picked lit.
    let offered = traits::specialties(class, pick);
    if !offered.is_empty() {
        let cell = l.form.weapon_cell();
        let hy = (c.weapons_y + (cell * k - label.height()) / 2.0).round();
        label.draw(ui, c.x, hy, GOLD, WEAPON_HEAD);
        for (n, &kind) in offered.iter().enumerate() {
            draw_weapon(ui, l, l.weapon_cell(&c, n), kind, kind == weapon, picked);
        }
        // And its name after them, where there is room.
        let end = l.weapon_cell(&c, offered.len() - 1).right() + WEAPON_HEAD_AIR * k;
        if end + small.width(weapon.name()) <= c.x + c.w {
            let y = (c.weapons_y + (cell * k - small.height()) / 2.0).round();
            small.draw(ui, end, y, BONE, weapon.name());
        }
    }

    // The trait: a row for each choice, the one picked marked and framed,
    // then what it gives and costs, and the class's passive.
    label.draw(ui, c.x, c.trait_head_y, GOLD, TRAIT_HEAD);
    for (n, choice) in trait_choices(class).into_iter().enumerate() {
        draw_trait_row(ui, l, c.trait_rows[n], choice, choice == pick, picked);
    }
    for p in trait_pieces(l, &c, class, pick) {
        p.lt.draw(ui, p.x, p.y, p.color, &p.text);
    }

    if picked {
        let b = c.begin;
        trim::button(ui, b, k, false);
        let y = (b.y + (b.h - body.height()) / 2.0).round();
        body.draw_centered(ui, b.center().x + k, y + k, inv::SOOT, BEGIN);
        body.draw_centered(ui, b.center().x, y, inv::SHEEN, BEGIN);
        draw_selection(ui, r, k);
    }
}

/// A weapon to specialise in, in its cell `r`: lit and framed in brass when
/// `chosen` (in bronze on a card that is not the one picked, `lit`), in
/// shade when not.
fn draw_weapon(ui: &mut Ui, l: &ClassLayout, r: Rect, kind: WeaponKind, chosen: bool, lit: bool) {
    let k = l.k();
    let edge = match (chosen, lit) {
        (true, true) => GOLD,
        (true, false) => BRONZE,
        (false, _) => CELL_EDGE,
    };
    trim::slot(ui, r, k, edge);
    let wash = r.inset(k);
    if chosen {
        ui.rect(wash.x, wash.y, wash.w, wash.h, SELECT.with_alpha(0.16));
    }
    // The picture fills the cell inside its frame: 18 pixels in a cell of
    // 20, or one to one in a low card's of 14.
    let u = wash.w / icons::GRID;
    let accent = rarity_color(Rarity::Common);
    icons::draw(
        ui,
        Icon::Weapon(kind),
        wash.x,
        wash.y,
        u,
        accent,
        Style::Full,
    );
    if !chosen {
        ui.rect(wash.x, wash.y, wash.w, wash.h, hud::GROOVE.with_alpha(0.25));
    }
}

/// One trait row in `r`: a square, filled when `chosen`, and the choice's
/// name. The row chosen sits in a well, framed in brass on the card picked
/// (`lit`) and in dark bronze on the others.
fn draw_trait_row(
    ui: &mut Ui,
    l: &ClassLayout,
    r: Rect,
    choice: Option<Trait>,
    chosen: bool,
    lit: bool,
) {
    let k = l.k();
    let small = l.small();
    if chosen {
        trim::slot(ui, r, k, if lit { BRONZE } else { BRONZE_DK });
    }
    let m = TRAIT_MARK * k;
    let (mx, my) = (r.x + 4.0 * k, (r.y + (r.h - m) / 2.0).round());
    if chosen {
        ui.rect(mx, my, m, m, if lit { GOLD } else { BRONZE });
    } else {
        ui.rect_outline(mx, my, m, m, k, FAINT);
    }
    let tx = mx + m + MARK_AIR * k;
    let ty = (r.y + (r.h - small.height()) / 2.0).round();
    let color = if chosen { BONE } else { DIM_TEXT };
    let name = small.fit(choice_name(choice), (r.right() - 4.0 * k - tx).max(0.0));
    small.draw(ui, tx, ty, color, &name);
}

/// Where the words on a trait row start, past its square.
#[cfg(test)]
fn trait_row_text_x(l: &ClassLayout, r: Rect) -> f32 {
    r.x + (4.0 + TRAIT_MARK + MARK_AIR) * l.k()
}

/// How far the perks' names stand from the left of a card: past the
/// widest level.
fn learn_column(l: &ClassLayout) -> f32 {
    l.small().width(&level_text(99)) + 8.0 * l.k()
}

/// Which of [`PICK_NOTES`] goes after the heading on a card `w` wide.
fn pick_note(l: &ClassLayout, w: f32) -> &'static str {
    let room = w - l.label().width(LEARN_HEAD) - 8.0 * l.k();
    let fits = |note: &&&str| l.small().width(note) <= room;
    PICK_NOTES.iter().find(fits).copied().unwrap_or("")
}

/// One line of what a card's class can learn, placed: where its name goes
/// and what it says, and for a skill the boxes of its tag and key after it.
#[derive(Debug, Clone, PartialEq)]
struct LearnLine {
    /// The line's top.
    y: f32,
    name: Rect,
    text: String,
    tag: Option<Rect>,
    key: Option<Rect>,
}

/// Line `n` of card `c`'s "Can learn", for `def`: its name past the level
/// column, cut down only if the card is too narrow for it and, for a
/// skill, its tag and key.
fn learn_line(l: &ClassLayout, c: &CardLayout, n: usize, def: &PerkDef) -> LearnLine {
    let k = l.k();
    let (small, label) = (l.small(), l.label());
    let y = c.learn_y + n as f32 * LEARN_PITCH * k;
    let x = c.x + learn_column(l);
    let right = c.x + c.w;
    let box_y = y + (small.height() - label.height()) / 2.0 - LEARN_BOX_PAD * k;
    let boxed = |text: &str, x: f32| boxed_rect(label, text, x, box_y, k, LEARN_BOX_PAD);
    let tagged = def.skill.is_some();
    let tag_w = if tagged {
        boxed(SKILL_TAG, 0.0).w + KEY_GAP * k
    } else {
        0.0
    };
    let marks_w = def.skill.map_or(0.0, |skill| {
        let key = KEY_NAMES[skill.def().slot];
        TAG_GAP * k + tag_w + boxed(key, 0.0).w
    });
    let text = small.fit(def.name, (right - x - marks_w).max(0.0));
    let name = Rect::new(x, y, small.width(&text), small.height());
    let tag = tagged.then(|| boxed(SKILL_TAG, name.right() + TAG_GAP * k));
    let key = def.skill.map(|skill| {
        let after = tag.map_or(name.right() + TAG_GAP * k, |t| t.right() + KEY_GAP * k);
        boxed(KEY_NAMES[skill.def().slot], after)
    });
    LearnLine {
        y,
        name,
        text,
        tag,
        key,
    }
}

/// A tile with `word` at its left and `value` at its right, in the colours
/// given, framed in `edge`.
fn draw_tile(
    ui: &mut Ui,
    l: &ClassLayout,
    t: Rect,
    edge: Color,
    (word, word_color): (&str, Color),
    (value, value_color): (String, Color),
) {
    let k = l.k();
    let (label, body) = (l.label(), l.value());
    trim::slot(ui, t, k, edge);
    let inner = 6.0 * k;
    let vy = (t.y + (t.h - body.height()) / 2.0).round();
    body.draw_right(ui, t.right() - inner, vy, value_color, &value);
    let room = t.w - 3.0 * inner - body.width(&value);
    let wy = (t.y + (t.h - label.height()) / 2.0).round();
    label.draw(ui, t.x + inner, wy, word_color, &label.fit(word, room));
}

/// The class emblem on a deep red field in an iron frame, as the trainer's
/// portrait.
fn draw_emblem(ui: &mut Ui, r: Rect, class: Class, k: f32) {
    inv::portrait(ui, r, k, |ui| {
        let u = 3.0 * k;
        let at = r.center() - Vec2::splat(icons::EMBLEM_GRID * u / 2.0);
        icons::draw_emblem(ui, class, at.x, at.y, u, Color::WHITE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{ItemIds, ItemKind, Place},
        loot,
    };

    /// The window sizes the other screens' layouts are tested at, two wide
    /// ones, one between four cards and three, and one a line of pixels short
    /// of four.
    const SIZES: [(u32, u32); 10] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1024, 768),
        (800, 600),
        (1366, 768),
        (2560, 1080),
        (960, 720),
        (1007, 720),
    ];

    /// Windows too small for the screen, which is shrunk to fit them.
    const SMALL: [(u32, u32); 7] = [
        (1024, 576),
        (800, 500),
        (800, 480),
        (640, 480),
        (640, 400),
        (300, 900),
        (900, 300),
    ];

    /// Every size the layout is held to: those tested, and what it is laid
    /// out at for the small windows.
    fn laid_out() -> impl Iterator<Item = (u32, u32)> {
        let small = SMALL.map(|size| fitted(size, LEAST).0);
        SIZES.into_iter().chain(small)
    }

    /// The screen at `w` x `h` slid to every place it can be, so that every
    /// class's card is in view in one or another.
    fn slides(w: u32, h: u32) -> Vec<ClassLayout> {
        let shown = ClassLayout::new(w, h, 0).cards.len();
        (0..=max_scroll(CLASSES, shown))
            .map(|first| ClassLayout::new(w, h, first))
            .collect()
    }

    /// The screen at `w` x `h` slid just far enough to show card `i`.
    fn showing(w: u32, h: u32, i: usize) -> ClassLayout {
        slides(w, h)
            .into_iter()
            .find(|l| l.in_view().contains(&i))
            .expect("every card can be slid to")
    }

    /// What is under `p` on `l`, with no trait picked on any card.
    fn under(l: &ClassLayout, p: Vec2, can_go_back: bool) -> Option<ClassHit> {
        l.hit(p, can_go_back, |_| None)
    }

    const BACK_OK: ClassInfo = ClassInfo {
        carried: 0,
        can_go_back: true,
    };
    const NO_BACK: ClassInfo = ClassInfo {
        carried: 0,
        can_go_back: false,
    };

    fn keys(f: impl FnOnce(&mut ClassInput)) -> ClassInput {
        let mut i = ClassInput::default();
        f(&mut i);
        i
    }

    fn at(p: Vec2) -> ClassInput {
        keys(|i| i.cursor = Some(p))
    }

    fn click(p: Vec2) -> ClassInput {
        keys(|i| {
            i.cursor = Some(p);
            i.click = true;
        })
    }

    /// A point on card `i` away from its rows and plates: its name.
    fn face(l: &ClassLayout, i: usize) -> Vec2 {
        let c = l.card(i);
        Vec2::new(c.card.center().x, c.name_y + 2.0)
    }

    /// The middle of card `i`'s trait row `n`.
    fn row(l: &ClassLayout, i: usize, n: usize) -> Vec2 {
        l.card(i).trait_rows[n].center()
    }

    /// A screen as last drawn at `w` x `h`.
    fn drawn_at(w: u32, h: u32) -> ClassScreen {
        let s = ClassScreen::new();
        s.draw(&mut Ui::new(w, h), &BACK_OK);
        s
    }

    #[test]
    fn the_layout_fits_every_screen() {
        for (l, (w, h)) in
            laid_out().flat_map(|(w, h)| slides(w, h).into_iter().map(move |l| (l, (w, h))))
        {
            let k = l.k();
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&l.panel), "{w}x{h}");
            assert!(l.panel.encloses(&l.back), "{w}x{h}");
            let hints = l.hints_rect(&l.hints_for(true, true));
            assert!(l.panel.encloses(&hints), "{w}x{h}: hints");
            // The strip has every class, in order, over the cards and under
            // the heading's rule, with the line under those in view.
            assert_eq!(l.chips.len(), CLASSES);
            let line = l.view_line();
            for (i, chip) in l.chips.iter().enumerate() {
                assert!(l.panel.encloses(chip), "chip {i} at {w}x{h}");
                assert!(chip.y > l.p(0.0, RULE_Y).y + k && chip.bottom() < line.y);
                assert!(!chip.overlaps(&l.back));
                for other in &l.chips[i + 1..] {
                    assert!(other.x > chip.right(), "{w}x{h}");
                }
                let mid = chip.center().x;
                let marked = line.x <= mid && mid <= line.right();
                assert_eq!(marked, l.in_view().contains(&i), "chip {i} at {w}x{h}");
                assert_eq!(under(&l, chip.center(), true), Some(ClassHit::Chip(i)));
            }
            for (at, card) in l.cards.iter().enumerate() {
                let i = l.first + at;
                assert!(line.bottom() < card.y, "{w}x{h}");
                assert!(card.w >= CARD_MIN * k, "{w}x{h}");
                assert!(l.panel.encloses(card), "card {i} at {w}x{h}");
                assert!(!card.overlaps(&l.back) && !card.overlaps(&hints));
                assert!(card.y > l.p(0.0, RULE_Y).y, "under the heading's rule");
                for other in &l.cards[at + 1..] {
                    assert!(!card.overlaps(other), "{w}x{h}");
                }
                // The parts stay on the card, in order, clear of each other.
                let c = l.card(i);
                assert!(card.encloses(&c.begin));
                // The full card at the design's height; a short one leaves
                // out the kit's words and then the emblem.
                if l.size.y >= DESIGN_H {
                    assert!(c.emblem.is_some() && c.kit_text_y.is_some(), "{w}x{h}");
                }
                if let Some(emblem) = c.emblem {
                    assert!(card.encloses(&emblem) && emblem.bottom() <= c.name_y);
                } else {
                    assert!(c.kit_text_y.is_none(), "the words go first");
                    assert!(c.name_y >= card.y, "{w}x{h}");
                }
                let tag = Rect::new(c.tag.x, c.tag.y, l.label().width("3"), l.label().height());
                let name_w = l.title().width(Class::ALL[i].name());
                let name = Rect::new(
                    card.center().x - name_w / 2.0,
                    c.name_y,
                    name_w,
                    l.title().height(),
                );
                assert!(!tag.overlaps(&name), "{w}x{h}");
                assert!(c.name_y + l.title().height() <= c.identity_y);
                let pitch = (l.label().height() + 4.0 * k).round();
                let identity_end = c.identity_y + pitch + l.label().height();
                assert!(identity_end <= c.rules[0], "{w}x{h}");
                let mut tiles: Vec<Rect> = c.stats.to_vec();
                tiles.extend(c.vitals);
                for (j, t) in tiles.iter().enumerate() {
                    assert!(t.x >= c.x && t.right() <= c.x + c.w, "{w}x{h}");
                    assert!(t.y > c.rules[0] && t.bottom() < c.rules[1]);
                    for u in &tiles[j + 1..] {
                        assert!(!t.overlaps(u), "{w}x{h}");
                    }
                }
                assert!(c.rules[1] < c.kit_head_y);
                let kit_bottom = c.kit_text_y.unwrap_or(c.rules[2]);
                for n in 0..KIT_MAX {
                    let cell = l.kit_cell(&c, n);
                    assert!(cell.right() <= c.x + c.w, "kit cell {n} at {w}x{h}");
                    assert!(cell.y >= c.kit_head_y + l.label().height());
                    assert!(cell.bottom() <= kit_bottom, "{w}x{h}");
                }
                if let Some(text_y) = c.kit_text_y {
                    let pitch = (l.small().height() + 4.0 * k).round();
                    let kit_end = text_y + pitch + l.small().height();
                    assert!(kit_end <= c.rules[2], "{w}x{h}");
                }
                assert!(c.rules[2] < c.learn_head_y);
                assert!(c.learn_head_y + l.label().height() <= c.learn_y);
                let learn_end =
                    c.learn_y + (LEARN_LINES - 1) as f32 * LEARN_PITCH * k + l.small().height();
                assert!(learn_end <= c.rules[3], "{w}x{h}");
                // A skill's boxes too, on any of the lines, clear of the
                // heading over them and the rule under them.
                let class = Class::ALL[i];
                let catalogue = &training::catalogue(class)[..LEARN_LINES];
                for (n, def) in catalogue.iter().enumerate() {
                    let line = learn_line(&l, &c, n, def);
                    for mark in line.tag.into_iter().chain(line.key) {
                        assert!(mark.y >= c.learn_head_y + l.label().height(), "{w}x{h}");
                        assert!(mark.bottom() < c.rules[3], "{w}x{h}");
                    }
                }
                // The weapons to specialise in, whatever the trait: in one
                // row after their heading, under all it can learn, clear of
                // each other, and found where they are drawn.
                for pick in trait_choices(class) {
                    let offered = traits::specialties(class, pick);
                    if offered.is_empty() {
                        continue;
                    }
                    let learned = catalogue
                        .iter()
                        .enumerate()
                        .map(|(n, def)| learn_line(&l, &c, n, def))
                        .map(|line| {
                            let marks = line.tag.into_iter().chain(line.key);
                            marks.fold(line.name.bottom(), |b, m| b.max(m.bottom()))
                        })
                        .fold(0.0, f32::max);
                    let cells: Vec<Rect> =
                        (0..offered.len()).map(|n| l.weapon_cell(&c, n)).collect();
                    for (n, cell) in cells.iter().enumerate() {
                        assert!(cell.x >= c.x + l.label().width(WEAPON_HEAD) + 4.0 * k);
                        assert!(cell.right() <= c.x + c.w, "weapon {n} at {w}x{h}");
                        assert!(cell.y > learned && cell.bottom() < c.rules[3], "{w}x{h}");
                        assert!(cells[n + 1..].iter().all(|o| o.x > cell.right()));
                        let hit = l.hit(cell.center(), false, |_| pick);
                        assert_eq!(hit, Some(ClassHit::Weapon(i, n)), "{w}x{h}");
                    }
                }
                // The trait: its heading, then its rows one under another,
                // then the room for its words, all above the Begin plate.
                assert!(c.rules[3] < c.trait_head_y);
                assert!(c.trait_head_y + l.label().height() <= c.trait_rows[0].y);
                for (n, row) in c.trait_rows.iter().enumerate() {
                    assert!(row.x >= c.x && row.right() <= c.x + c.w, "{w}x{h}");
                    assert!(row.h >= l.small().height(), "{w}x{h}");
                    for other in &c.trait_rows[n + 1..] {
                        assert!(!row.overlaps(other), "{w}x{h}");
                        assert!(other.y > row.y);
                    }
                }
                let rows_end = c.trait_rows[TRAIT_ROWS - 1].bottom();
                assert!(rows_end <= c.trait_text.y, "{w}x{h}");
                assert!(c.trait_text.bottom() <= c.begin.y, "{w}x{h}");
                assert!(card.encloses(&c.trait_text), "{w}x{h}");
                // Found where they are drawn.
                assert_eq!(under(&l, c.begin.center(), false), Some(ClassHit::Begin(i)));
                assert_eq!(under(&l, face(&l, i), false), Some(ClassHit::Card(i)));
                if let Some(emblem) = c.emblem {
                    assert_eq!(under(&l, emblem.center(), false), Some(ClassHit::Card(i)));
                }
                let choices = trait_choices(Class::ALL[i]).len();
                for (n, row) in c.trait_rows.iter().enumerate() {
                    let hit = under(&l, row.center(), false);
                    if n < choices {
                        assert_eq!(hit, Some(ClassHit::TraitRow(i, n)), "{w}x{h}");
                    } else {
                        assert_eq!(hit, Some(ClassHit::Card(i)), "an empty row");
                    }
                }
                assert_eq!(
                    under(&l, c.trait_text.center(), false),
                    Some(ClassHit::Card(i))
                );
            }
            assert_eq!(under(&l, l.back.center(), true), Some(ClassHit::Back));
            assert_eq!(under(&l, l.back.center(), false), None);
            assert_eq!(under(&l, Vec2::new(1.0, 1.0), true), None);
        }
        // Grown by a whole number, and centred.
        assert_eq!(ClassLayout::new(2560, 1440, 0).scale, 2);
        assert_eq!(ClassLayout::new(3840, 2160, 0).scale, 3);
        let small = ClassLayout::new(800, 600, 0);
        assert_eq!(small.size, Vec2::new(800.0, 600.0));
        // Four cards at the design size and on anything bigger, and enough
        // to compare on the smallest window.
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h, 0);
            assert!(l.cards.len() >= 3 && l.cards.len() <= CARDS_MAX);
            if l.size.x >= DESIGN_W {
                assert_eq!(l.cards.len(), CARDS_MAX, "{w}x{h}");
            }
            // It slides no further than the last class.
            let end = ClassLayout::new(w, h, 99);
            assert_eq!(end.in_view().end, CLASSES);
        }
    }

    #[test]
    fn the_lettering_fits() {
        for (l, (w, h)) in
            laid_out().flat_map(|(w, h)| slides(w, h).into_iter().map(move |l| (l, (w, h))))
        {
            let k = l.k();
            let (label, body, small) = (l.label(), l.body(), l.small());
            assert!(l.title().width(HEADING) <= l.line_room() - 2.0 * (BACK_W + 16.0) * k);
            assert!(label.width(FRESH_LINE) <= l.line_room());
            let coin = icons::GRID * k + 6.0 * k;
            let carried = carried_line(9_999_999);
            assert!(label.width(&carried) + coin <= l.line_room(), "{w}x{h}");
            assert!(body.width(BACK) <= l.back.w - 8.0 * k);
            for (can_go_back, weapon) in
                [(true, true), (true, false), (false, true), (false, false)]
            {
                let hints = l.hints_for(can_go_back, weapon);
                assert!(label.width(&hints) <= l.line_room(), "{w}x{h}");
                assert_eq!(hints.contains("Space weapon"), weapon);
                assert_eq!(hints.contains("Esc"), can_go_back);
                assert!(hints.contains("P permadeath"), "{w}x{h}");
                // The trait keys are told at every size.
                assert!(hints.contains("Up/Down trait"), "{w}x{h}");
                assert!(hints.contains("Left/Right") && hints.contains("Enter"));
            }
            // The names on the strip, whole beside their emblems, or none.
            for (class, chip) in Class::ALL.iter().zip(&l.chips) {
                assert!(chip.w >= (CHIP_EMBLEM + 2.0 * CHIP_PAD) * k);
                if l.named {
                    let room = chip.w - (2.0 * CHIP_PAD + CHIP_EMBLEM + CHIP_AIR) * k;
                    assert!(small.width(class.name()) <= room, "{class:?} at {w}x{h}");
                }
            }
            for i in l.in_view() {
                let class = Class::ALL[i];
                let c = l.card(i);
                assert!(l.title().width(class.name()) <= c.w, "{w}x{h}");
                assert!(body.width(BEGIN) <= c.begin.w - 16.0 * k);
                // What it is known for, and its kit where the card has room
                // for its words, in whole words.
                // Its kit with any weapon it may specialise in.
                let mut weapons = vec![WeaponKind::starting(class)];
                for pick in trait_choices(class) {
                    weapons.extend(traits::specialties(class, pick));
                }
                let kits = weapons
                    .into_iter()
                    .filter(|_| c.kit_text_y.is_some())
                    .map(|weapon| (kit_line(class, weapon), small, KIT_LINES));
                for (text, lt, max) in [(identity(class).to_string(), label, IDENTITY_LINES)]
                    .into_iter()
                    .chain(kits)
                {
                    let text = text.as_str();
                    let lines = wrap(lt, text, c.w, max);
                    assert_eq!(lines.join(" "), text, "{class:?} at {w}x{h}");
                    assert!(lines.iter().all(|s| lt.width(s) <= c.w));
                }
                // The tiles hold their words and values whole.
                let inner = 6.0 * k;
                let fits = |t: Rect, word: &str, value: &str| {
                    label.width(word) + l.value().width(value) + 3.0 * inner <= t.w
                };
                for a in Attribute::ALL {
                    let t = c.stats[a.index()];
                    assert!(fits(t, a.short(), "99"), "{a:?} at {w}x{h}");
                }
                let ch = fresh(class);
                assert!(fits(c.vitals[0], "Health", &ch.max_health().to_string()));
                assert!(fits(c.vitals[1], "Mana", &ch.max_mana().to_string()));
                assert!(fits(c.vitals[0], "Health", "999"), "{w}x{h}");
                // The perks and skills, whole beside their levels; a skill
                // with its tag and key after its name, all on the card.
                let col = learn_column(&l);
                let (all, picks) = training::catalogue(class).split_at(LEARN_LINES);
                for (n, def) in all.iter().enumerate() {
                    let what = format!("{} at {w}x{h}", def.name);
                    assert!(col + small.width(def.name) <= c.w, "{what}");
                    let line = learn_line(&l, &c, n, def);
                    assert_eq!(line.text, def.name, "{what}");
                    assert_eq!(line.name.w, small.width(def.name));
                    assert!(line.name.x >= c.x + small.width(&level_text(99)));
                    assert_eq!(line.key.is_some(), def.skill.is_some(), "{what}");
                    assert_eq!(line.tag.is_some(), def.skill.is_some(), "{what}");
                    if let (Some(skill), Some(tag), Some(key)) = (def.skill, line.tag, line.key) {
                        let pad = 2.0 * 3.0 * k;
                        assert_eq!(tag.w, label.width(SKILL_TAG) + pad);
                        assert_eq!(key.w, label.width(KEY_NAMES[skill.def().slot]) + pad);
                        assert!(tag.x > line.name.right() && key.x > tag.right(), "{what}");
                        assert!(key.right() <= c.x + c.w, "{what}");
                        // The boxes hold their letters and keep to the line.
                        assert!(tag.h >= label.height() + 2.0 * k);
                        assert!(tag.y < line.y && tag.bottom() <= line.y + LEARN_PITCH * k);
                    }
                }
                // The lines are all but the picks, and the heading says when
                // those come, whichever way it does.
                assert!(all.iter().all(|d| d.level < training::PICK_LEVELS[0]));
                let note = pick_note(&l, c.w);
                assert!(!note.is_empty(), "{w}x{h}");
                for level in training::PICK_LEVELS {
                    assert!(picks.iter().any(|d| d.level == level));
                    let said = PICK_NOTES.iter().all(|n| n.contains(&level.to_string()));
                    assert!(said, "{level}");
                }
                assert!(kit_icons(class, WeaponKind::starting(class)).len() <= KIT_MAX);
                // The trait rows' names, whole past their squares.
                assert!(trait_choices(class).len() <= TRAIT_ROWS);
                for (n, choice) in trait_choices(class).into_iter().enumerate() {
                    let r = c.trait_rows[n];
                    let room = r.right() - 4.0 * k - trait_row_text_x(&l, r);
                    assert!(small.width(choice_name(choice)) <= room, "{w}x{h}");
                }
                assert!(label.width(TRAIT_HEAD) <= c.w);
                // Every line fits in its part's height.
                assert!(l.value().height() <= l.form.tile_h() * k);
            }
        }
        // In full at the design size.
        let l = ClassLayout::new(1280, 720, 0);
        assert!(l.named);
        for can_go_back in [true, false] {
            for weapon in [true, false] {
                let full = hint_line(can_go_back, weapon, false);
                assert_eq!(l.hints_for(can_go_back, weapon), full);
            }
        }
        assert_eq!(
            hint_line(true, true, false),
            "Esc back   Left/Right class   Up/Down trait   Space weapon   \
             P permadeath   1-8 pick   Enter begin   Click twice begin"
        );
        assert_eq!(
            hint_line(true, true, true),
            "Esc back   Left/Right class   Up/Down trait   Space weapon   \
             P permadeath   Enter begin"
        );
    }

    #[test]
    fn the_permadeath_switch_and_its_words_keep_clear_of_everything_else() {
        for (l, (w, h)) in
            laid_out().flat_map(|(w, h)| slides(w, h).into_iter().map(move |l| (l, (w, h))))
        {
            let k = l.k();
            let r = l.permadeath;
            let title_w = l.title().width(HEADING);
            let heading = Rect::new(
                l.p(l.size.x / 2.0, 0.0).x - title_w / 2.0,
                l.p(0.0, HEADING_Y).y,
                title_w,
                l.title().height(),
            );
            let mut others = vec![heading, l.back, l.hints_rect(&l.hints_for(true, true))];
            others.extend([0, 120, 9_999_999].map(|carried| l.line_rect(carried)));
            others.extend(l.cards.iter().chain(&l.chips));
            // With the frame round it that the mouse gives it.
            let framed = r.inset(-2.0 * k);
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&framed) && l.panel.encloses(&framed));
            assert!(framed.bottom() < l.p(0.0, RULE_Y).y, "{w}x{h}");
            for o in &others {
                assert!(!framed.overlaps(o), "{o:?} at {w}x{h}");
            }
            assert_eq!(under(&l, r.center(), true), Some(ClassHit::Permadeath));
            assert_eq!(under(&l, r.center(), false), Some(ClassHit::Permadeath));
            for on in [true, false] {
                // Its own words fit on it.
                let words = l.label().width(PERMADEATH) + l.body().width(switch_word(on));
                let marks = 2.0 * SWITCH_PAD + TRAIT_MARK + MARK_AIR + SWITCH_AIR;
                assert!(words + marks * k <= r.w, "{w}x{h}");
                // Those on what it means are whole, in as many words as fit.
                let pieces = permadeath_pieces(&l, on);
                let said = said(&pieces);
                let ways = permadeath_lines(on).map(|lines| lines.join(" "));
                assert!(ways.contains(&said), "{said:?} at {w}x{h}");
                if l.size.x >= DESIGN_W {
                    assert_eq!(said, ways[0], "in full at {w}x{h}");
                }
                // Only the narrowest window has the fewest.
                assert_eq!(said == ways[2], w == LEAST.0, "{w}x{h}");
                for (n, p) in pieces.iter().enumerate() {
                    let c = covers(p);
                    assert!(l.panel.encloses(&c) && !c.overlaps(&framed), "{w}x{h}");
                    assert!(others.iter().all(|o| !c.overlaps(o)), "{w}x{h}");
                    assert!(pieces[n + 1..].iter().all(|q| !c.overlaps(&covers(q))));
                }
            }
        }
    }

    #[test]
    fn p_turns_permadeath_off_and_on_again_and_changes_nothing_else() {
        let mut s = ClassScreen::new();
        assert!(s.permadeath(), "on until it is turned off");
        s.select(Class::Apprentice);
        s.select_trait(Class::Apprentice, Some(Trait::SpellSpecialization));
        s.select_specialty(Class::Apprentice, WeaponKind::Wand);
        let flip = keys(|i| i.permadeath = true);
        for want in [false, true, false] {
            assert_eq!(s.handle(&flip, &BACK_OK), None);
            assert_eq!(s.permadeath(), want);
            assert_eq!(s.selected(), Class::Apprentice);
            assert_eq!(
                s.run_trait(Class::Apprentice),
                Some(Trait::SpellSpecialization)
            );
            assert_eq!(s.specialty(Class::Apprentice), Some(WeaponKind::Wand));
        }
        // It is one switch for them all, and stays as it was left from class
        // to class and when one sets out.
        for n in 0..CLASSES {
            s.handle(&keys(|i| i.pick = Some(n)), &BACK_OK);
            s.handle(&keys(|i| i.down = true), &BACK_OK);
            assert!(!s.permadeath());
        }
        let out = s.handle(&keys(|i| i.activate = true), &BACK_OK);
        assert_eq!(out, Some(ClassChoice::Picked(Class::Rogue)));
        assert!(!s.permadeath());
        // Set from outside.
        s.set_permadeath(true);
        assert!(s.permadeath());
        s.set_permadeath(false);
        assert!(!s.permadeath());

        // The key itself, once for each time it goes down.
        let mut s = ClassScreen::new();
        let mut input = InputState::default();
        for want in [false, true] {
            input.key(KeyCode::KeyP, true);
            assert_eq!(s.update(&input, &BACK_OK, 0.016), None);
            assert_eq!(s.permadeath(), want);
            input.end_tick();
            assert_eq!(s.update(&input, &BACK_OK, 0.016), None);
            assert_eq!(s.permadeath(), want, "held, it stays");
            input.key(KeyCode::KeyP, false);
            input.end_tick();
        }
    }

    #[test]
    fn a_click_on_the_permadeath_switch_flips_it_and_never_starts() {
        for (w, h) in SIZES {
            let mut s = drawn_at(w, h);
            s.select(Class::Ranger);
            s.select_trait(Class::Ranger, Some(Trait::BigGameHunter));
            let l = s.layout(w, h);
            let switch = l.permadeath.center();
            // Passing over it does nothing.
            assert_eq!(s.handle(&at(switch), &BACK_OK), None);
            assert!(s.permadeath());
            for want in [false, true, false] {
                assert_eq!(s.handle(&click(switch), &BACK_OK), None);
                assert_eq!(s.permadeath(), want, "{w}x{h}");
                assert_eq!(s.selected(), Class::Ranger);
                assert_eq!(s.run_trait(Class::Ranger), Some(Trait::BigGameHunter));
            }
            // Between the two clicks that start, it starts the pair over, by
            // the mouse and by the key.
            let card = click(face(&l, 1));
            assert_eq!(s.handle(&card, &BACK_OK), None);
            assert_eq!(s.handle(&click(switch), &BACK_OK), None);
            assert_eq!(s.handle(&card, &BACK_OK), None);
            assert_eq!(s.handle(&keys(|i| i.permadeath = true), &BACK_OK), None);
            assert_eq!(s.handle(&card, &BACK_OK), None);
            let out = s.handle(&card, &BACK_OK);
            assert_eq!(out, Some(ClassChoice::Picked(Class::Ranger)), "{w}x{h}");
            assert!(!s.permadeath(), "off, on, and off");
        }
    }

    #[test]
    fn the_permadeath_switch_looks_different_on_and_off() {
        for on in [true, false] {
            assert!(permadeath_lines(on).concat().concat().is_ascii());
        }
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h, 0);
            let colors = [true, false].map(|on| permadeath_pieces(&l, on)[0].color);
            assert_ne!(colors[0], colors[1]);
            // Drawn either way, with the mouse on it.
            for on in [true, false] {
                let mut s = drawn_at(w, h);
                s.set_permadeath(on);
                s.handle(&at(l.permadeath.center()), &BACK_OK);
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, &BACK_OK);
                assert!(ui.quad_count() > 500, "{w}x{h}");
            }
        }
    }

    #[test]
    fn the_strip_has_room_for_eleven_classes() {
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h, 0);
            let k = l.k();
            for n in [1, 4, CLASSES, 11] {
                let (chips, _) = l.strip(n);
                assert_eq!(chips.len(), n);
                for (i, c) in chips.iter().enumerate() {
                    assert!(l.panel.encloses(c), "{i} of {n} at {w}x{h}");
                    assert!(c.w >= CHIP_BARE * k && c.w <= CHIP_MAX * k, "{w}x{h}");
                    assert!(chips[i + 1..].iter().all(|o| o.x > c.right()));
                }
            }
        }
    }

    #[test]
    fn the_cards_slide_along_only_as_far_as_the_class_picked_needs() {
        let mut s = drawn_at(1280, 720);
        let view = |s: &ClassScreen| s.layout(1280, 720).in_view();
        let right = keys(|i| i.right = true);
        let left = keys(|i| i.left = true);
        assert_eq!(view(&s), 0..4);
        for _ in 0..3 {
            s.handle(&right, &BACK_OK);
        }
        assert_eq!(view(&s), 0..4, "the Monk is the last in view");
        s.handle(&right, &BACK_OK);
        assert_eq!(s.selected(), Class::Apprentice);
        assert_eq!(view(&s), 1..5);
        // Back over those in view it stays, and then slides back.
        for _ in 0..3 {
            s.handle(&left, &BACK_OK);
        }
        assert_eq!((s.selected(), view(&s)), (Class::Ranger, 1..5));
        s.handle(&left, &BACK_OK);
        assert_eq!((s.selected(), view(&s)), (Class::Barbarian, 0..4));
        // Picked outright, from the keyboard or from outside, it is in view.
        s.handle(&keys(|i| i.pick = Some(7)), &BACK_OK);
        assert_eq!((s.selected(), view(&s)), (Class::Rogue, 4..8));
        s.select(Class::Mage);
        assert_eq!(view(&s), 2..6);
        // And on whatever window it is drawn on next.
        for (w, h) in SIZES {
            for class in Class::ALL {
                s.select(class);
                s.draw(&mut Ui::new(w, h), &BACK_OK);
                assert!(s.layout(w, h).in_view().contains(&index_of(class)));
            }
        }
    }

    #[test]
    fn a_click_on_the_strip_picks_the_class_and_slides_to_it_but_never_starts() {
        for (w, h) in SIZES {
            let mut s = drawn_at(w, h);
            for i in [CLASSES - 1, 0, 5, 1] {
                let chip = s.layout(w, h).chips[i].center();
                // Passing over it picks nothing.
                let before = s.selected();
                assert_eq!(s.handle(&at(chip), &BACK_OK), None);
                assert_eq!(s.selected(), before, "{w}x{h}");
                for _ in 0..3 {
                    assert_eq!(s.handle(&click(chip), &BACK_OK), None);
                    assert_eq!(s.selected(), Class::ALL[i], "{w}x{h}");
                }
                let l = s.layout(w, h);
                assert!(l.in_view().contains(&i), "{w}x{h}");
                // Then its card takes two clicks, as any does.
                assert_eq!(s.handle(&click(face(&l, i)), &BACK_OK), None);
                let out = s.handle(&click(face(&l, i)), &BACK_OK);
                assert_eq!(out, Some(ClassChoice::Picked(Class::ALL[i])));
            }
        }
    }

    #[test]
    fn the_apprentice_picks_the_weapon_it_specialises_in() {
        let class = Class::Apprentice;
        let at_card = index_of(class);
        let space = keys(|i| i.weapon = true);
        let mut s = ClassScreen::new();
        for c in Class::ALL {
            let none = traits::specialties(c, None).is_empty();
            assert_eq!(s.specialty(c).is_none(), none, "{c:?}");
        }
        assert_eq!(s.specialty(class), Some(WeaponKind::Sword), "the first");
        // The key does nothing on the card of a class with none to pick.
        s.handle(&space, &BACK_OK);
        assert_eq!(s.specialty(Class::Barbarian), None);
        assert_eq!(s.specialty(class), Some(WeaponKind::Sword));
        // On its own card it goes through them all and round again.
        s.select(class);
        for &want in &traits::specialties(class, None)[1..] {
            assert_eq!(s.handle(&space, &BACK_OK), None);
            assert_eq!(s.specialty(class), Some(want));
        }
        s.handle(&space, &BACK_OK);
        assert_eq!(s.specialty(class), Some(WeaponKind::Sword));

        // What the card says and shows it sets out with follows.
        s.select_specialty(class, WeaponKind::Mace);
        let weapon = s.weapon(class);
        assert_eq!(
            kit_line(class, weapon),
            "Mace, chest piece, 2 health potions, torch"
        );
        assert_eq!(kit_icons(class, weapon)[0], Icon::Weapon(WeaponKind::Mace));

        // A trait that rules the pick out falls to its own first; without
        // the trait the pick is back.
        s.select_trait(class, Some(Trait::SpellSpecialization));
        assert_eq!(s.specialty(class), Some(WeaponKind::Staff));
        s.select_specialty(class, WeaponKind::Axe);
        assert_eq!(s.specialty(class), Some(WeaponKind::Staff), "not offered");
        s.select_trait(class, None);
        assert_eq!(s.specialty(class), Some(WeaponKind::Mace));
        // One both allow is kept from one to the other.
        s.select_specialty(class, WeaponKind::Wand);
        s.select_trait(class, Some(Trait::SpellSpecialization));
        assert_eq!(s.specialty(class), Some(WeaponKind::Wand));
        s.handle(&space, &BACK_OK);
        assert_eq!(s.specialty(class), Some(WeaponKind::Staff));
        s.handle(&space, &BACK_OK);
        assert_eq!(s.specialty(class), Some(WeaponKind::Wand));

        // And by the mouse, at every size: a click picks, never starts, and
        // is neither of the two that do.
        for (w, h) in SIZES {
            let mut s = drawn_at(w, h);
            let l = showing(w, h, at_card);
            s.first.set(l.first);
            s.selected = class;
            for (n, &want) in traits::specialties(class, None).iter().enumerate() {
                let cell = l.weapon_cell(&l.card(at_card), n).center();
                assert_eq!(s.handle(&click(cell), &BACK_OK), None);
                assert_eq!(s.specialty(class), Some(want), "{w}x{h}");
                assert_eq!(s.handle(&click(cell), &BACK_OK), None);
            }
            assert_eq!(s.handle(&click(face(&l, at_card)), &BACK_OK), None);
            // From another card it picks the card with it.
            s.select(Class::Monk);
            let cell = l.weapon_cell(&l.card(at_card), 1).center();
            assert_eq!(s.handle(&click(cell), &BACK_OK), None);
            assert_eq!(s.selected(), class, "{w}x{h}");
            assert_eq!(s.specialty(class), Some(WeaponKind::Axe));
            // A trait with fewer leaves the rest of the row only the card.
            s.select_trait(class, Some(Trait::SpellSpecialization));
            let gone = l.weapon_cell(&l.card(at_card), 4).center();
            assert_eq!(s.handle(&click(gone), &BACK_OK), None);
            assert_eq!(s.specialty(class), Some(WeaponKind::Staff));
        }
    }

    #[test]
    fn wrapping_breaks_at_spaces_and_cuts_the_last_line() {
        let lt = Lettering::plain(1);
        let room = lt.width("A master of magic");
        let lines = wrap(lt, "A master of magic but physically incapable.", room, 2);
        assert_eq!(lines[0], "A master of magic");
        assert!(lines[1].ends_with("..") && lt.width(&lines[1]) <= room);
        assert_eq!(wrap(lt, "Short", room, 2), vec!["Short".to_string()]);
        assert!(wrap(lt, "", room, 2).is_empty());
        assert_eq!(wrap(lt, "one two", 1000.0, 1), vec!["one two".to_string()]);
    }

    #[test]
    fn the_cards_say_what_each_class_is() {
        assert_eq!(identity(Class::Barbarian), "Heavy hitter but slow.");
        assert_eq!(identity(Class::Ranger), "Excels with bows.");
        assert_eq!(
            identity(Class::Mage),
            "A master of magic but physically incapable."
        );
        assert_eq!(
            kit_line(Class::Barbarian, WeaponKind::starting(Class::Barbarian)),
            "Axe, chest piece, 2 health potions, torch"
        );
        assert_eq!(
            kit_line(Class::Ranger, WeaponKind::starting(Class::Ranger)),
            "Bow, chest piece, 2 health potions, torch"
        );
        assert_eq!(
            kit_line(Class::Mage, WeaponKind::starting(Class::Mage)),
            "Wand, chest piece, 2 health potions, mana potion, torch"
        );
        assert_eq!(
            carried_line(120),
            "120 coin passed on by the last character: the new one starts with it"
        );
    }

    #[test]
    fn the_kit_is_what_a_new_character_sets_out_with() {
        for class in Class::ALL {
            for seed in 0..20 {
                let ch = loot::starting_character(class, seed, &mut ItemIds::new());
                let inv = &ch.inventory;
                let main = inv.equipped(Slot::MainHand).expect("a weapon");
                assert!(
                    matches!(main.kind, ItemKind::Weapon { kind, .. } if kind == WeaponKind::starting(class)),
                    "{class:?}"
                );
                assert!(inv.equipped(Slot::Chest).is_some());
                let belt: Vec<_> = (0..crate::items::BELT_SIZE)
                    .filter_map(|i| inv.get(Place::Belt(i)))
                    .collect();
                let count = |f: fn(&Consumable) -> bool| {
                    belt.iter()
                        .filter(|it| matches!(&it.kind, ItemKind::Consumable(c) if f(c)))
                        .count()
                };
                let health = count(|c| matches!(c, Consumable::HealthPotion(_)));
                let mana = count(|c| matches!(c, Consumable::ManaPotion(_)));
                assert_eq!((health, mana), starting_potions(class), "{class:?}");
                // A torch in the pack, not in hand.
                let torches = inv
                    .items()
                    .filter(|(_, it)| it.light() == Some(crate::items::LightSource::Torch))
                    .map(|(at, _)| at)
                    .collect::<Vec<_>>();
                assert!(matches!(torches[..], [Place::Backpack(_)]), "{class:?}");
                assert_eq!(inv.light(), None);
                // Health and mana as the cards give them.
                assert_eq!(ch.max_health(), fresh(class).max_health());
                assert_eq!(ch.max_mana(), fresh(class).max_mana());
            }
        }
    }

    #[test]
    fn the_keyboard_moves_stops_at_the_ends_and_starts() {
        let mut s = ClassScreen::new();
        assert_eq!(s.selected(), Class::Barbarian);
        assert_eq!(s.handle(&keys(|i| i.left = true), &BACK_OK), None);
        assert_eq!(s.selected(), Class::Barbarian, "stops at the left end");
        s.handle(&keys(|i| i.right = true), &BACK_OK);
        assert_eq!(s.selected(), Class::Ranger);
        // Through every class there is, in order, and no further.
        for class in &Class::ALL[2..] {
            s.handle(&keys(|i| i.right = true), &BACK_OK);
            assert_eq!(s.selected(), *class);
        }
        s.handle(&keys(|i| i.right = true), &BACK_OK);
        assert_eq!(s.selected(), Class::Rogue, "stops at the right end");
        for class in Class::ALL[1..CLASSES - 1].iter().rev() {
            s.handle(&keys(|i| i.left = true), &BACK_OK);
            assert_eq!(s.selected(), *class);
        }
        // The number keys pick directly; one past the cards does nothing.
        for (n, class) in Class::ALL
            .into_iter()
            .enumerate()
            .chain([(1, Class::Ranger)])
        {
            assert_eq!(s.handle(&keys(|i| i.pick = Some(n)), &BACK_OK), None);
            assert_eq!(s.selected(), class);
        }
        s.handle(&keys(|i| i.pick = Some(CLASSES)), &BACK_OK);
        assert_eq!(s.selected(), Class::Ranger);
        // Enter starts as the card picked.
        let out = s.handle(&keys(|i| i.activate = true), &NO_BACK);
        assert_eq!(out, Some(ClassChoice::Picked(Class::Ranger)));
        // Nothing pressed, nothing happens.
        assert_eq!(s.handle(&ClassInput::default(), &BACK_OK), None);
    }

    #[test]
    fn escape_goes_back_only_when_there_is_somewhere_to_go() {
        let mut s = ClassScreen::new();
        let esc = keys(|i| i.back = true);
        assert_eq!(s.handle(&esc, &BACK_OK), Some(ClassChoice::Back));
        assert_eq!(s.handle(&esc, &NO_BACK), None);
        // The Back plate likewise.
        for (w, h) in SIZES {
            let mut s = drawn_at(w, h);
            let back = ClassLayout::new(w, h, 0).back.center();
            assert_eq!(s.handle(&click(back), &BACK_OK), Some(ClassChoice::Back));
            assert_eq!(s.handle(&click(back), &NO_BACK), None);
        }
    }

    #[test]
    fn select_sets_what_enter_starts_as() {
        for class in Class::ALL {
            let mut s = ClassScreen::new();
            s.select(class);
            assert_eq!(s.selected(), class);
            let out = s.handle(&keys(|i| i.activate = true), &BACK_OK);
            assert_eq!(out, Some(ClassChoice::Picked(class)));
        }
    }

    #[test]
    fn the_mouse_picks_and_a_second_click_starts() {
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h, 0);
            let mut s = drawn_at(w, h);
            let mage = face(&l, 2);
            let ranger = face(&l, 1);
            // Moving over a card picks it.
            assert_eq!(s.handle(&at(mage), &BACK_OK), None);
            assert_eq!(s.selected(), Class::Mage, "{w}x{h}");
            // The keyboard can move off it while the mouse stays still.
            s.handle(
                &keys(|i| {
                    i.cursor = Some(mage);
                    i.left = true;
                }),
                &BACK_OK,
            );
            assert_eq!(s.selected(), Class::Ranger);
            s.handle(&at(mage), &BACK_OK);
            assert_eq!(s.selected(), Class::Ranger, "a still mouse picks nothing");
            // A click picks; a second click on it starts.
            assert_eq!(s.handle(&click(mage), &BACK_OK), None);
            assert_eq!(s.selected(), Class::Mage);
            let out = s.handle(&click(mage), &BACK_OK);
            assert_eq!(out, Some(ClassChoice::Picked(Class::Mage)), "{w}x{h}");
            // A click elsewhere in between starts it over.
            assert_eq!(s.handle(&click(ranger), &BACK_OK), None);
            assert_eq!(s.handle(&click(mage), &BACK_OK), None);
            s.handle(&keys(|i| i.left = true), &BACK_OK);
            assert_eq!(s.handle(&click(mage), &BACK_OK), None, "the keyboard moved");
            assert_eq!(
                s.handle(&click(mage), &BACK_OK),
                Some(ClassChoice::Picked(Class::Mage))
            );
            // The Begin plate of the card picked starts at once.
            let mut s = drawn_at(w, h);
            s.select(Class::Ranger);
            let begin = l.card(1).begin.center();
            let out = s.handle(&click(begin), &BACK_OK);
            assert_eq!(out, Some(ClassChoice::Picked(Class::Ranger)));
            // Where it would be on another card, the click only picks.
            let other = l.card(0).begin.center();
            assert_eq!(s.handle(&click(other), &BACK_OK), None);
            assert_eq!(s.selected(), Class::Barbarian);
            // A click on nothing does nothing.
            assert_eq!(s.handle(&click(Vec2::new(1.0, 1.0)), &BACK_OK), None);
            assert_eq!(s.selected(), Class::Barbarian);
        }
    }

    #[test]
    fn update_reads_the_engines_input() {
        let mut s = ClassScreen::new();
        let mut input = InputState::default();
        input.key(KeyCode::KeyD, true);
        assert_eq!(s.update(&input, &BACK_OK, 0.016), None);
        assert_eq!(s.selected(), Class::Ranger);
        input.end_tick();
        input.key(KeyCode::KeyD, false);
        input.key(KeyCode::Numpad3, true);
        s.update(&input, &BACK_OK, 0.016);
        assert_eq!(s.selected(), Class::Mage);
        // Any class by its number, and the weapon by Space.
        input.end_tick();
        input.key(KeyCode::Digit5, true);
        s.update(&input, &BACK_OK, 0.016);
        assert_eq!(s.selected(), Class::Apprentice);
        input.end_tick();
        input.key(KeyCode::Space, true);
        s.update(&input, &BACK_OK, 0.016);
        assert_eq!(s.specialty(Class::Apprentice), Some(WeaponKind::Axe));
        input.end_tick();
        input.key(KeyCode::Digit5, false);
        input.key(KeyCode::Digit3, true);
        s.update(&input, &BACK_OK, 0.016);
        assert_eq!(s.selected(), Class::Mage);
        input.end_tick();
        input.key(KeyCode::NumpadEnter, true);
        let out = s.update(&input, &BACK_OK, 0.016);
        assert_eq!(out, Some(ClassChoice::Picked(Class::Mage)));
        input.end_tick();
        input.key(KeyCode::Escape, true);
        assert_eq!(s.update(&input, &BACK_OK, 0.016), Some(ClassChoice::Back));
        assert_eq!(s.update(&input, &NO_BACK, 0.016), None);
    }

    #[test]
    fn drawing_works_at_every_size() {
        for (w, h) in SIZES {
            for class in Class::ALL {
                for info in [
                    BACK_OK,
                    NO_BACK,
                    ClassInfo {
                        carried: u64::MAX,
                        can_go_back: true,
                    },
                ] {
                    let mut s = ClassScreen::new();
                    s.select(class);
                    let mut ui = Ui::new(w, h);
                    s.draw(&mut ui, &info);
                    assert!(ui.quad_count() > 500, "{w}x{h}");
                    assert_eq!(s.screen_size.get(), (w, h));
                    // And with each of the class's traits picked.
                    for t in Trait::of(class) {
                        s.select_trait(class, Some(t));
                        let mut ui = Ui::new(w, h);
                        s.draw(&mut ui, &info);
                        assert!(ui.quad_count() > 500, "{w}x{h}");
                    }
                }
            }
        }
    }

    #[test]
    fn in_a_small_window_it_is_shrunk_to_fit_and_the_mouse_still_finds_it() {
        // Left as it is wherever there is the room.
        for size in SIZES {
            assert_eq!(fitted(size, LEAST), (size, 1.0));
        }
        for size in SMALL {
            let ((w, h), k) = fitted(size, LEAST);
            let quads = |s: &ClassScreen, (w, h): (u32, u32)| {
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, &BACK_OK);
                ui.quad_count()
            };
            for (i, &class) in Class::ALL.iter().enumerate() {
                let mut s = ClassScreen::new();
                // As much is drawn as where there is the room.
                let whole = quads(&s, (w, h));
                assert_eq!(quads(&s, size), whole, "{size:?}");
                let l = s.layout(w, h);
                assert_eq!(s.handle(&click(l.chips[i].center() * k), &BACK_OK), None);
                assert_eq!(s.selected(), class, "{size:?}");
                let l = s.layout(w, h);
                for (n, pick) in trait_choices(class).into_iter().enumerate() {
                    assert_eq!(s.handle(&click(row(&l, i, n) * k), &BACK_OK), None);
                    assert_eq!(s.run_trait(class), pick, "{size:?}");
                    for (n, &kind) in traits::specialties(class, pick).iter().enumerate() {
                        let cell = l.weapon_cell(&l.card(i), n).center() * k;
                        s.handle(&at(Vec2::ZERO), &BACK_OK);
                        let unlit = quads(&s, size);
                        s.handle(&at(cell), &BACK_OK);
                        assert!(quads(&s, size) > unlit, "{kind:?} lit at {size:?}");
                        assert_eq!(s.handle(&click(cell), &BACK_OK), None);
                        assert_eq!(s.specialty(class), Some(kind), "{size:?}");
                    }
                }
                s.handle(&click(l.permadeath.center() * k), &BACK_OK);
                assert!(!s.permadeath(), "{size:?}");
                let back = s.handle(&click(l.back.center() * k), &BACK_OK);
                assert_eq!(back, Some(ClassChoice::Back), "{size:?}");
                // Over another card, to pick it, and back to begin.
                for j in l.in_view() {
                    s.handle(&at(face(&l, j) * k), &BACK_OK);
                    assert_eq!(s.selected(), Class::ALL[j], "{size:?}");
                }
                s.handle(&at(face(&l, i) * k), &BACK_OK);
                let begin = click(l.card(i).begin.center() * k);
                let out = s.handle(&begin, &BACK_OK);
                assert_eq!(out, Some(ClassChoice::Picked(class)), "{size:?}");
            }
        }
    }

    /// The rectangle a piece of text covers.
    fn covers(p: &Piece) -> Rect {
        Rect::new(p.x, p.y, p.lt.width(&p.text), p.lt.height())
    }

    /// The words of a piece list, run together as they were written.
    fn said(pieces: &[Piece]) -> String {
        pieces
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn the_trait_rows_offer_none_then_the_class_s_own() {
        for class in Class::ALL {
            let choices = trait_choices(class);
            assert_eq!(choices[0], None);
            let own: Vec<Trait> = choices[1..].iter().map(|c| c.unwrap()).collect();
            assert_eq!(own, Trait::of(class).collect::<Vec<_>>());
            assert!(choices.len() <= TRAIT_ROWS);
        }
        assert_eq!(choice_name(None), NO_TRAIT);
        assert_eq!(choice_name(Some(Trait::Believer)), "Believer");
        assert_eq!(choice_gives(None), NO_TRAIT_LINE);
        assert_eq!(
            choice_gives(Some(Trait::Powersurge)),
            Trait::Powersurge.gives()
        );
        for text in [NO_TRAIT, NO_TRAIT_LINE, TRAIT_HEAD, PASSIVE_HEAD] {
            assert!(text.is_ascii() && !text.is_empty());
        }
    }

    #[test]
    fn the_words_on_a_trait_are_whole_and_keep_to_their_room() {
        for (w, h) in laid_out() {
            for (i, &class) in Class::ALL.iter().enumerate() {
                let l = showing(w, h, i);
                let c = l.card(i);
                for choice in trait_choices(class) {
                    let pieces = trait_pieces(&l, &c, class, choice);
                    // All of it: what it gives, what it costs, and the
                    // passive by its heading.
                    let mut want = vec![choice_gives(choice).to_string()];
                    want.extend(choice.and_then(Trait::costs).map(str::to_string));
                    if let Some(p) = traits::passive(class) {
                        want.push(format!("{PASSIVE_HEAD} {} {}", p.name, p.description));
                    }
                    assert_eq!(said(&pieces), want.join(" "), "{class:?} at {w}x{h}");
                    // What it costs, and only that, in blood red.
                    let red: Vec<Piece> = pieces
                        .iter()
                        .filter(|p| p.color == BLOOD_BRIGHT)
                        .cloned()
                        .collect();
                    assert_eq!(said(&red), choice.and_then(Trait::costs).unwrap_or(""));
                    // In their room, clear of each other.
                    for (n, p) in pieces.iter().enumerate() {
                        let r = covers(p);
                        assert!(c.trait_text.encloses(&r), "{:?} at {w}x{h}", p.text);
                        for q in &pieces[n + 1..] {
                            assert!(!r.overlaps(&covers(q)), "{w}x{h}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_card_shows_its_class_s_passive_and_no_other() {
        let mut with = Vec::new();
        for (i, &class) in Class::ALL.iter().enumerate() {
            let l = showing(1280, 720, i);
            let pieces = trait_pieces(&l, &l.card(i), class, None);
            let says = |text: &str| pieces.iter().any(|p| p.text == text);
            let own = traits::passive(class).map(|p| p.name);
            for other in Class::ALL.into_iter().filter_map(traits::passive) {
                assert_eq!(says(other.name), own == Some(other.name), "{class:?}");
            }
            assert_eq!(says(PASSIVE_HEAD), own.is_some(), "{class:?}");
            with.extend(own.map(|name| (class, name)));
        }
        assert_eq!(
            with,
            [
                (Class::Mage, "Cracked the Books"),
                (Class::Apprentice, "Weapon Specialization"),
                (Class::Necromancer, "Putrid Magic"),
                (Class::Swashbuckler, "Seadog"),
                (Class::Rogue, "Poisoned Weapon"),
            ]
        );
    }

    #[test]
    fn a_card_too_short_cuts_the_words_but_keeps_to_its_room() {
        let l = ClassLayout::new(800, 600, 0);
        let mut c = l.card(2);
        let full = c.trait_text.h;
        let pitch = l.text_pitch();
        let mut h = full;
        while h >= 0.0 {
            c.trait_text.h = h;
            let pieces = trait_pieces(&l, &c, Class::Mage, Some(Trait::Powersurge));
            for p in &pieces {
                assert!(c.trait_text.encloses(&covers(p)), "{h}: {:?}", p.text);
                assert!(p.lt.width(&p.text) <= c.w);
            }
            let lines: std::collections::BTreeSet<_> = pieces.iter().map(|p| p.y as i32).collect();
            assert!(lines.len() <= l.text_lines(h, true), "{h}");
            // With four lines, each part has one: the cost is never lost
            // to the rest.
            if l.text_lines(h, true) >= 4 {
                assert!(pieces.iter().any(|p| p.color == BLOOD_BRIGHT), "{h}");
                assert!(pieces.iter().any(|p| p.text == PASSIVE_HEAD), "{h}");
            }
            h -= pitch / 2.0;
        }
    }

    #[test]
    fn lines_are_shared_a_line_each_then_in_order() {
        assert_eq!(share(&[3, 2, 1, 3], 20), vec![3, 2, 1, 3]);
        assert_eq!(share(&[3, 2, 1, 3], 6), vec![3, 1, 1, 1]);
        assert_eq!(share(&[3, 2, 1, 3], 7), vec![3, 2, 1, 1]);
        assert_eq!(share(&[3, 0, 1, 3], 2), vec![1, 0, 1, 0]);
        assert_eq!(share(&[3, 2, 1, 3], 0), vec![0, 0, 0, 0]);
        assert_eq!(share(&[], 4), Vec::<usize>::new());
    }

    #[test]
    fn up_and_down_step_the_trait_of_the_card_picked() {
        let (up, down) = (keys(|i| i.up = true), keys(|i| i.down = true));
        let mut s = ClassScreen::new();
        for class in Class::ALL {
            assert_eq!(s.run_trait(class), None, "none to begin with");
        }
        assert_eq!(s.handle(&up, &BACK_OK), None);
        assert_eq!(s.run_trait(Class::Barbarian), None, "stops at the top");
        assert_eq!(s.handle(&down, &BACK_OK), None);
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Bloodinfused));
        s.handle(&down, &BACK_OK);
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Alexithymia));
        s.handle(&down, &BACK_OK);
        assert_eq!(
            s.run_trait(Class::Barbarian),
            Some(Trait::Alexithymia),
            "stops at the bottom"
        );
        s.handle(&up, &BACK_OK);
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Bloodinfused));
        assert_eq!(s.selected(), Class::Barbarian, "the card stays");

        // Each card keeps its own.
        s.handle(&keys(|i| i.right = true), &BACK_OK);
        assert_eq!(s.run_trait(Class::Ranger), None);
        s.handle(&down, &BACK_OK);
        s.handle(&down, &BACK_OK);
        assert_eq!(s.run_trait(Class::Ranger), Some(Trait::BigGameHunter));
        s.handle(&keys(|i| i.pick = Some(2)), &BACK_OK);
        s.handle(&down, &BACK_OK);
        s.handle(&down, &BACK_OK);
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Bloodinfused));
        assert_eq!(s.run_trait(Class::Ranger), Some(Trait::BigGameHunter));
        // Both at once go nowhere.
        s.handle(
            &keys(|i| {
                i.up = true;
                i.down = true;
            }),
            &BACK_OK,
        );
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
        // Enter starts as the class picked; its trait is the run's.
        let out = s.handle(&keys(|i| i.activate = true), &BACK_OK);
        assert_eq!(out, Some(ClassChoice::Picked(Class::Mage)));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
        // Moving to a card and stepping in one tick steps the new card's.
        s.handle(
            &keys(|i| {
                i.left = true;
                i.up = true;
            }),
            &BACK_OK,
        );
        assert_eq!(s.selected(), Class::Ranger);
        assert_eq!(s.run_trait(Class::Ranger), None);
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
    }

    #[test]
    fn select_trait_sets_a_class_s_own_and_no_other() {
        let mut s = ClassScreen::new();
        s.select_trait(Class::Mage, Some(Trait::Powersurge));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
        assert_eq!(s.selected(), Class::Barbarian, "the card picked stays");
        // Another class's trait is not taken.
        s.select_trait(Class::Mage, Some(Trait::Bloodinfused));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
        s.select_trait(Class::Ranger, Some(Trait::Believer));
        assert_eq!(s.run_trait(Class::Ranger), None);
        s.select_trait(Class::Mage, None);
        assert_eq!(s.run_trait(Class::Mage), None);
        // As after a death: the class and its trait, ready for Enter.
        s.select(Class::Mage);
        s.select_trait(Class::Mage, Some(Trait::Believer));
        s.handle(&keys(|i| i.down = true), &BACK_OK);
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer), "the last");
        s.handle(&keys(|i| i.up = true), &BACK_OK);
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
    }

    #[test]
    fn a_click_on_a_trait_row_picks_it_and_never_starts() {
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h, 0);
            let mut s = drawn_at(w, h);
            // A row on another card picks the card and the trait.
            assert_eq!(s.handle(&click(row(&l, 2, 2)), &BACK_OK), None);
            assert_eq!(s.selected(), Class::Mage, "{w}x{h}");
            assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
            // Clicked again and again, it never starts.
            for _ in 0..3 {
                assert_eq!(s.handle(&click(row(&l, 2, 2)), &BACK_OK), None);
            }
            assert_eq!(s.handle(&click(row(&l, 2, 1)), &BACK_OK), None);
            assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
            // Nor is it the first of the two clicks that start.
            assert_eq!(s.handle(&click(face(&l, 2)), &BACK_OK), None);
            let out = s.handle(&click(face(&l, 2)), &BACK_OK);
            assert_eq!(out, Some(ClassChoice::Picked(Class::Mage)), "{w}x{h}");
            assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
            // Between the two, a row click starts the pair over.
            let mut s = drawn_at(w, h);
            s.select(Class::Mage);
            assert_eq!(s.handle(&click(face(&l, 2)), &BACK_OK), None);
            assert_eq!(s.handle(&click(row(&l, 2, 0)), &BACK_OK), None);
            assert_eq!(s.run_trait(Class::Mage), None);
            assert_eq!(s.handle(&click(face(&l, 2)), &BACK_OK), None);
            // The Begin plate starts with the trait clicked.
            assert_eq!(s.handle(&click(row(&l, 2, 1)), &BACK_OK), None);
            let out = s.handle(&click(l.card(2).begin.center()), &BACK_OK);
            assert_eq!(out, Some(ClassChoice::Picked(Class::Mage)));
            assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
            // The Ranger's empty last row is only the card.
            let mut s = drawn_at(w, h);
            assert_eq!(s.handle(&click(row(&l, 1, 2)), &BACK_OK), None);
            assert_eq!(s.selected(), Class::Ranger);
            assert_eq!(s.run_trait(Class::Ranger), None);
            // Passing over a row of another card picks the card alone.
            s.handle(&at(row(&l, 0, 1)), &BACK_OK);
            assert_eq!(s.selected(), Class::Barbarian, "{w}x{h}");
            assert_eq!(s.run_trait(Class::Barbarian), None);
            // The keys still step it afterwards, and Enter starts.
            s.handle(&keys(|i| i.down = true), &BACK_OK);
            assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Bloodinfused));
            let out = s.handle(&keys(|i| i.activate = true), &BACK_OK);
            assert_eq!(out, Some(ClassChoice::Picked(Class::Barbarian)));
        }
    }

    #[test]
    fn update_reads_the_trait_keys() {
        let mut s = ClassScreen::new();
        let mut input = InputState::default();
        for (key, want) in [
            (KeyCode::ArrowDown, Some(Trait::Bloodinfused)),
            (KeyCode::KeyS, Some(Trait::Alexithymia)),
            (KeyCode::KeyW, Some(Trait::Bloodinfused)),
            (KeyCode::ArrowUp, None),
        ] {
            input.key(key, true);
            assert_eq!(s.update(&input, &BACK_OK, 0.016), None);
            assert_eq!(s.run_trait(Class::Barbarian), want, "{key:?}");
            input.end_tick();
            input.key(key, false);
        }
    }
}
