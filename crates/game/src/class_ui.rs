//! The class screen: who to be, chosen at the start of a run (spec 4.6).
//!
//! The game puts it up over the town before a new character sets out, and
//! hands it each tick ([`ClassScreen::update`]) until it answers with a
//! [`ClassChoice`].
//!
//! Four cards side by side, one for each class: its emblem, name and what
//! it is known for, its six starting attributes with the two it leans on
//! picked out, its starting health and mana, what it sets out with, what
//! the trainer can teach it (its perks and, tagged so with their keys, its
//! skills, in the order the trainer lists them), and its trait: no trait or one of the class's
//! own, what the one picked gives and costs, and the class's passive if it
//! has one. Over them a heading, and, when the last character to die passed
//! coin on, a line saying so; along the bottom the key hints. A card too
//! short for all of it leaves out the words naming its kit (the icons say
//! it), then its emblem.
//!
//! On a narrow window the cards close up (see [`COMPACT`]).
//!
//! Left and Right move between the cards, stopping at the ends; 1 to 4
//! pick one directly; Up and Down step through the trait rows of the card
//! picked, stopping at the ends; Enter starts as the class picked, with the
//! trait picked on its card. Each card keeps its own trait while the screen
//! is up. Escape goes back, when there is somewhere to go back to. Moving
//! the mouse over a card picks it; a click on a trait row picks that trait;
//! a click elsewhere on a card picks it, and a second click on it, or a
//! click on the Begin plate at the bottom of the card picked, starts.
//!
//! Drawn in the house style of the other screens: aged boards in an iron
//! frame, leather plates, a brass frame round the card picked. Input
//! handling is pure ([`ClassScreen::handle`] over a [`ClassInput`]) so it is
//! tested without a window.

use std::cell::Cell;

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2};

use crate::{
    hud::{self, Lettering},
    inventory_icons::{self as icons, Icon, Style},
    inventory_ui::{
        self as inv, BLOOD, BLOOD_BRIGHT, BONE, BRONZE, BRONZE_DK, CELL_BG, CELL_EDGE, DIM_TEXT,
        FAINT, GOLD, Rect, SELECT, board_panel, corner_ticks, leather_plate, rarity_color,
    },
    items::{Attribute, Character, Class, Consumable, OffHandKind, Rarity, Slot, WeaponKind},
    shop_ui::draw_selection,
    skills::KEY_NAMES,
    trainer_ui::{KEY_GAP, SKILL_TAG, TAG_GAP, boxed_rect, draw_boxed},
    training::{self, PerkDef},
    traits::{self, Trait},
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

/// What the class sets out with, in words: "Axe, chest piece, 2 health
/// potions, torch".
pub fn kit_line(class: Class) -> String {
    let (health, mana) = starting_potions(class);
    let mut line = format!(
        "{}, chest piece, {health} health potions",
        WeaponKind::starting(class).name()
    );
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
/// them: the weapon, the chest piece, the potions, then the torch.
fn kit_icons(class: Class) -> Vec<Icon> {
    let (health, mana) = starting_potions(class);
    let mut out = vec![
        Icon::Weapon(WeaponKind::starting(class)),
        Icon::Armour(Slot::Chest),
    ];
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

/// The key hints, and a shorter line for a small window; without a way
/// back, the same without Escape.
pub const HINTS: &str =
    "Esc back   Left/Right class   Up/Down trait   1-4 pick   Enter begin   Click twice begin";
pub const HINTS_SHORT: &str = "Esc back   Left/Right class   Up/Down trait   Enter begin";
pub const HINTS_NO_BACK: &str =
    "Left/Right class   Up/Down trait   1-4 pick   Enter begin   Click twice begin";
pub const HINTS_NO_BACK_SHORT: &str = "Left/Right class   Up/Down trait   Enter begin";

/// The screen's heading.
pub const HEADING: &str = "Choose a class";
/// The words on the plate that starts and on the one that goes back.
const BEGIN: &str = "Begin";
const BACK: &str = "Back";
/// The headings of a card's last three parts.
const KIT_HEAD: &str = "Sets out with";
const LEARN_HEAD: &str = "Can learn";
const TRAIT_HEAD: &str = "Trait";
/// The trait row that picks none, and what the card says of that pick.
const NO_TRAIT: &str = "No trait";
const NO_TRAIT_LINE: &str = "The class as it comes: nothing gained, nothing given up.";
/// The word before the name of the class's passive.
const PASSIVE_HEAD: &str = "Passive";

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// How many cards there are: one for each class.
const CLASSES: usize = Class::ALL.len();

/// The design is 1280 x 720, grown by a whole number on bigger screens and
/// shrunk to fit a smaller window, as the town's screens are.
const DESIGN_W: f32 = inv::DESIGN_W as f32;
const DESIGN_H: f32 = inv::DESIGN_H as f32;
/// The panel's margin from the design's edges, and the content's.
const MARGIN_X: f32 = 16.0;
const MARGIN_Y: f32 = 12.0;
const SIDE: f32 = 32.0;
/// The heading, the line under it and the rule under both, at the design
/// size.
const HEADING_Y: f32 = 28.0;
const LINE_Y: f32 = 62.0;
const RULE_Y: f32 = 84.0;
/// The top of the cards, and their bottom up from the design's.
const CARDS_Y: f32 = 96.0;
const CARDS_UP: f32 = 52.0;
/// The hints up from the design's bottom.
const HINTS_UP: f32 = 38.0;
/// Between two cards.
const CARD_GAP: f32 = 16.0;
/// Inside a card, either side.
const PAD: f32 = 12.0;
/// The Back plate in the header's top-right corner.
const BACK_W: f32 = 88.0;
const BACK_H: f32 = 28.0;
const BACK_Y: f32 = 24.0;

/// A card's parts from the top, at the design size: the emblem, the name,
/// two lines of what it is known for, the attribute and vitals tiles, what
/// it sets out with (its icons, then the words naming them), what it can
/// learn, its trait and the Begin plate.
const EMBLEM: f32 = 56.0;
const NAME_H: f32 = 18.0;
const IDENTITY_H: f32 = 22.0;
const TILE_H: f32 = 22.0;
const TILE_GAP: f32 = 4.0;
const STATS_H: f32 = 3.0 * TILE_H + 2.0 * TILE_GAP;
const HEAD_H: f32 = 9.0;
const HEAD_AIR: f32 = 5.0;
const KIT_CELL: f32 = 28.0;
const KIT_GAP: f32 = 4.0;
const KIT_TEXT_H: f32 = 22.0;
const KIT_ICONS_H: f32 = HEAD_H + HEAD_AIR + KIT_CELL;
const KIT_WORDS_H: f32 = HEAD_AIR + KIT_TEXT_H;
/// What it can learn: a line for each entry of the trainer's list, perks
/// and skills in the order they come, packed close (the letters are
/// capitals, so the line under each is clear of them) to leave the trait
/// its room on a small window.
const LEARN_PITCH: f32 = 11.0;
const LEARN_LINES: usize = 6;
const LEARN_H: f32 = HEAD_H + HEAD_AIR + (LEARN_LINES as f32 - 1.0) * LEARN_PITCH + 9.0;
/// The tag and key on a skill's line stand this far over and under its
/// letters, at the design size: a pixel, so the boxes keep to the line.
const LEARN_BOX_PAD: f32 = 1.0;
/// The trait part: its heading, a row for each choice (no trait, and the
/// class's own, two at most), then the words on the pick and the passive.
const TRAIT_ROW: f32 = 13.0;
const TRAIT_ROWS: usize = 3;
/// The square at the left of a trait row, filled on the one picked, and
/// the room between it and the row's words.
const TRAIT_MARK: f32 = 5.0;
const MARK_AIR: f32 = 6.0;
/// Between the rows and the words on the pick.
const TRAIT_TEXT_AIR: f32 = 6.0;
/// From one line of the words on the pick to the next; and between them
/// and the passive, which keeps to the bottom of their room.
const TEXT_PITCH: f32 = 12.0;
const PASSIVE_GAP: f32 = 4.0;
/// Between the passive's heading and its name.
const PASSIVE_NAME_AIR: f32 = 8.0;
const TRAIT_FIXED_H: f32 = HEAD_H + HEAD_AIR + TRAIT_ROWS as f32 * TRAIT_ROW + TRAIT_TEXT_AIR;
const BEGIN_H: f32 = 28.0;
/// What every card has whatever its room: the name, what it is known for,
/// the tiles, the kit's icons, what it can learn, the trait part less its
/// words, and the Begin plate; seven parts. The emblem, an eighth, and the
/// words naming the kit come on top when there is room, and the words on
/// the trait as many lines as the longest needs.
const CORE_H: f32 = NAME_H + IDENTITY_H + STATS_H + KIT_ICONS_H + LEARN_H + TRAIT_FIXED_H + BEGIN_H;
const CORE_PARTS: f32 = 7.0;
/// The room between the parts: as much as the card has to spare, within
/// these bounds. What is left over goes to the trait's words, above the
/// Begin plate, which keeps to the card's bottom.
const MIN_AIR: f32 = 4.0;
const MAX_AIR: f32 = 28.0;
/// Lines of what a class is known for and of its kit, at most.
const IDENTITY_LINES: usize = 2;
const KIT_LINES: usize = 2;

/// The measures of a card that change with its width, at the design size:
/// the room either side of the cards and between them, inside a card, the
/// tiles' height, and the kit's cells and the room between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dims {
    pub side: f32,
    pub gap: f32,
    pub pad: f32,
    pub tile_h: f32,
    pub kit_cell: f32,
    pub kit_gap: f32,
    /// Whether the tiles' values are in the small lettering, and a skill's
    /// line carries its key without the "Skill" tag.
    pub compact: bool,
}

/// The cards in full, where they have the room.
const FULL: Dims = Dims {
    side: SIDE,
    gap: CARD_GAP,
    pad: PAD,
    tile_h: TILE_H,
    kit_cell: KIT_CELL,
    kit_gap: KIT_GAP,
    compact: false,
};

/// Cards narrower than this in full, at the design size (four on a window
/// narrower than about 1,100 pixels), close up to [`COMPACT`].
const COMPACT_BELOW: f32 = 260.0;

/// The cards closed up for a narrow window: less room round and inside
/// them, lower tiles with their values in the small lettering, the kit's
/// cells a little smaller and closer, and a skill marked by its key alone.
const COMPACT: Dims = Dims {
    side: 18.0,
    gap: 4.0,
    pad: 5.0,
    tile_h: 14.0,
    kit_cell: 26.0,
    kit_gap: 2.0,
    compact: true,
};

impl Dims {
    /// The attribute and vitals tiles: three rows.
    fn stats_h(self) -> f32 {
        3.0 * self.tile_h + 2.0 * TILE_GAP
    }

    /// The kit's heading and its icons.
    fn kit_icons_h(self) -> f32 {
        HEAD_H + HEAD_AIR + self.kit_cell
    }

    /// What every card has whatever its room (see [`CORE_H`]).
    fn core_h(self) -> f32 {
        CORE_H - STATS_H - KIT_ICONS_H + self.stats_h() + self.kit_icons_h()
    }
}

/// Where everything on the class screen goes, for one screen size.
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
    /// The cards, in the order of [`Class::ALL`].
    pub cards: [Rect; CLASSES],
    /// The cards' measures: in full, or closed up on a narrow window.
    pub dims: Dims,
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
    /// A card, by index into [`Class::ALL`], away from its Begin plate and
    /// its trait rows.
    Card(usize),
    /// A card's trait row: the card, and the row by index into
    /// [`trait_choices`].
    TraitRow(usize, usize),
    /// Where a card's Begin plate is (drawn on the card picked).
    Begin(usize),
    Back,
}

/// What a card leaves out when it is short of room: the words naming its
/// kit go first, then its emblem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Form {
    emblem: bool,
    kit_words: bool,
}

impl Form {
    /// From the fullest to the barest.
    const ALL: [Form; 3] = [
        Form {
            emblem: true,
            kit_words: true,
        },
        Form {
            emblem: true,
            kit_words: false,
        },
        Form {
            emblem: false,
            kit_words: false,
        },
    ];

    /// The parts' heights together, at the design size, with `text_h` for
    /// the words on the trait, on a card measured by `dims`.
    fn height(self, text_h: f32, dims: Dims) -> f32 {
        let mut h = dims.core_h() + text_h;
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
    fn for_card(card_h: f32, text_h: f32, dims: Dims) -> Form {
        Form::ALL
            .into_iter()
            .find(|f| f.height(text_h, dims) + f.gaps() * MIN_AIR <= card_h)
            .unwrap_or(Form::ALL[Form::ALL.len() - 1])
    }
}

impl ClassLayout {
    pub fn new(w: u32, h: u32) -> Self {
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
            cards: [Rect::ZERO; CLASSES],
            dims: FULL,
        };
        let (dw, dh) = (size.x, size.y);
        l.panel = l.d(MARGIN_X, MARGIN_Y, dw - 2.0 * MARGIN_X, dh - 2.0 * MARGIN_Y);
        l.back = l.d(dw - SIDE - BACK_W, BACK_Y, BACK_W, BACK_H);
        let n = CLASSES as f32;
        let width = |d: Dims| ((dw - 2.0 * d.side - (n - 1.0) * d.gap) / n).floor();
        if width(FULL) < COMPACT_BELOW {
            l.dims = COMPACT;
        }
        let gap = l.dims.gap;
        let card_w = width(l.dims);
        let total = n * card_w + (n - 1.0) * gap;
        let x0 = ((dw - total) / 2.0).floor();
        let card_h = dh - CARDS_UP - CARDS_Y;
        for (i, r) in l.cards.iter_mut().enumerate() {
            let x = x0 + i as f32 * (card_w + gap);
            *r = Rect::new(
                origin.x + x * k,
                origin.y + CARDS_Y * k,
                card_w * k,
                card_h * k,
            );
        }
        l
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

    /// The values on the tiles: twice the font, or on a card closed up,
    /// the small lettering.
    pub(crate) fn value(&self) -> Lettering {
        if self.dims.compact {
            self.small()
        } else {
            self.body()
        }
    }

    /// The room across the panel for a line of text.
    pub fn line_room(&self) -> f32 {
        (self.size.x - 2.0 * SIDE) * self.k()
    }

    /// `full` if it fits across the panel, else `short`.
    pub fn hints<'a>(&self, full: &'a str, short: &'a str) -> &'a str {
        if self.label().width(full) <= self.line_room() {
            full
        } else {
            short
        }
    }

    /// The key hints for a screen with or without a way back.
    pub fn hints_for(&self, can_go_back: bool) -> &'static str {
        if can_go_back {
            self.hints(HINTS, HINTS_SHORT)
        } else {
            self.hints(HINTS_NO_BACK, HINTS_NO_BACK_SHORT)
        }
    }

    /// Where the key hints line goes for `text`: centred along the bottom.
    pub fn hints_rect(&self, text: &str) -> Rect {
        let lt = self.label();
        let w = lt.width(text);
        let at = self.p(self.size.x / 2.0, self.size.y - HINTS_UP);
        Rect::new((at.x - w / 2.0).round(), at.y, w, lt.height())
    }

    /// The parts of card `i`.
    pub fn card(&self, i: usize) -> CardLayout {
        let k = self.k();
        let card = self.cards[i.min(CLASSES - 1)];
        let d = self.dims;
        let x = card.x + d.pad * k;
        let w = card.w - 2.0 * d.pad * k;
        let text_h = self.trait_text_height(w) / k;
        let form = Form::for_card(card.h / k, text_h, d);
        let spare = card.h / k - form.height(text_h, d);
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
                y + row * (d.tile_h + TILE_GAP) * k,
                third,
                d.tile_h * k,
            );
        }
        let vy = y + 2.0 * (d.tile_h + TILE_GAP) * k;
        let vitals = [
            Rect::new(x, vy, half, d.tile_h * k),
            Rect::new(x + half + TILE_GAP * k, vy, half, d.tile_h * k),
        ];
        y += d.stats_h() * k + air;
        let rule1 = y - (air / 2.0).round();

        let kit_head_y = y;
        let kit_y = y + (HEAD_H + HEAD_AIR) * k;
        y += d.kit_icons_h() * k;
        let kit_text_y = form.kit_words.then(|| {
            y += KIT_WORDS_H * k;
            kit_y + (d.kit_cell + HEAD_AIR) * k
        });
        y += air;
        let rule2 = y - (air / 2.0).round();

        let learn_head_y = y;
        let learn_y = y + (HEAD_H + HEAD_AIR) * k;
        y += LEARN_H * k + air;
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

    /// The room on screen the words on the trait need, on cards `w` wide:
    /// enough for the class whose pick and passive say the most.
    fn trait_text_height(&self, w: f32) -> f32 {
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
                self.text_height(pick + passive, passive > 0)
            })
            .fold(0.0, f32::max)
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
        Rect::new(
            c.x + n as f32 * (self.dims.kit_cell + self.dims.kit_gap) * k,
            c.kit_y,
            self.dims.kit_cell * k,
            self.dims.kit_cell * k,
        )
    }

    /// What is under `pos`. The Back plate only counts when there is a way
    /// back.
    pub fn hit(&self, pos: Vec2, can_go_back: bool) -> Option<ClassHit> {
        if can_go_back && self.back.contains(pos) {
            return Some(ClassHit::Back);
        }
        (0..CLASSES).find_map(|i| {
            if !self.cards[i].contains(pos) {
                return None;
            }
            let c = self.card(i);
            let choices = trait_choices(Class::ALL[i]).len();
            if c.begin.contains(pos) {
                Some(ClassHit::Begin(i))
            } else if let Some(n) = (0..choices).find(|&n| c.trait_rows[n].contains(pos)) {
                Some(ClassHit::TraitRow(i, n))
            } else {
                Some(ClassHit::Card(i))
            }
        })
    }
}

/// A run of text placed on a card: where, in what hand and colour.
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
    /// 1 to 4 (on the row or the keypad): that card, counted from 0.
    pub pick: Option<usize>,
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
/// The keys that pick each card, on the row and on the keypad.
const PICK_KEYS: [[KeyCode; 2]; CLASSES] = [
    [KeyCode::Digit1, KeyCode::Numpad1],
    [KeyCode::Digit2, KeyCode::Numpad2],
    [KeyCode::Digit3, KeyCode::Numpad3],
    [KeyCode::Digit4, KeyCode::Numpad4],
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
    /// The card the last click landed on, while nothing else has moved the
    /// choice since: a click on it again starts.
    clicked: Option<Class>,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for mouse hit tests in `update`.
    screen_size: Cell<(u32, u32)>,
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
            clicked: None,
            cursor: None,
            screen_size: Cell::new((inv::DESIGN_W, inv::DESIGN_H)),
        }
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
        let (w, h) = self.screen_size.get();
        let layout = ClassLayout::new(w, h);
        // What was picked before the mouse moved this tick: a Begin plate
        // only starts when it was already on show.
        let before = self.selected;

        // Moving the mouse over a card picks it; a still mouse leaves the
        // keyboard's choice alone.
        let under = input.cursor.and_then(|c| layout.hit(c, info.can_go_back));
        if input.cursor != self.cursor
            && let Some(ClassHit::Card(i) | ClassHit::Begin(i) | ClassHit::TraitRow(i, _)) = under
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
        if input.activate {
            return Some(ClassChoice::Picked(self.selected));
        }
        None
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, info: &ClassInfo) {
        self.screen_size.set(ui.size());
        let l = ClassLayout::new(ui.width(), ui.height());
        let k = l.k();
        ui.fade_to_black(inv::DIM);
        board_panel(ui, l.panel, k);

        // The heading, the line under it and a blood-red rule.
        let head = l.p(l.size.x / 2.0, HEADING_Y);
        let title = l.title();
        let room = l.line_room() - 2.0 * (BACK_W + 16.0) * k;
        title.draw_centered(ui, head.x, head.y, GOLD, &title.fit(HEADING, room));
        draw_line(ui, &l, info.carried);
        let rule = l.d(SIDE, RULE_Y, l.size.x - 2.0 * SIDE, 2.0);
        ui.rect(rule.x, rule.y, rule.w, rule.h, BLOOD);

        for (i, &class) in Class::ALL.iter().enumerate() {
            draw_card(
                ui,
                &l,
                i,
                class,
                class == self.selected,
                self.run_trait(class),
            );
        }

        if info.can_go_back {
            let b = l.back;
            leather_plate(ui, b, k);
            let body = l.body();
            let y = (b.y + (b.h - body.height()) / 2.0).round();
            body.draw_centered(ui, b.center().x, y, DIM_TEXT, BACK);
        }
        let hints = l.hints_for(info.can_go_back);
        let r = l.hints_rect(hints);
        l.label().draw(ui, r.x, r.y, DIM_TEXT, hints);
    }
}

/// The line under the heading: the coin passed on, by a heap of coins, or
/// that a new character sets out.
fn draw_line(ui: &mut Ui, l: &ClassLayout, carried: u64) {
    let k = l.k();
    let lt = l.label();
    let at = l.p(l.size.x / 2.0, LINE_Y);
    if carried == 0 {
        let text = lt.fit(FRESH_LINE, l.line_room());
        lt.draw_centered(ui, at.x, at.y, DIM_TEXT, &text);
        return;
    }
    let u = k;
    let icon = icons::GRID * u;
    let gap = 6.0 * k;
    let text = lt.fit(&carried_line(carried), l.line_room() - icon - gap);
    let w = icon + gap + lt.width(&text);
    let x = (at.x - w / 2.0).round();
    let iy = (at.y + (lt.height() - icon) / 2.0).round();
    icons::draw(ui, Icon::Coins, x, iy, u, GOLD, Style::Full);
    lt.draw(ui, x + icon + gap, at.y, GOLD, &text);
}

/// One class's card, with `pick` its trait; `picked` gets the brass frame
/// and the Begin plate.
fn draw_card(
    ui: &mut Ui,
    l: &ClassLayout,
    i: usize,
    class: Class,
    picked: bool,
    pick: Option<Trait>,
) {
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
    for (n, icon) in kit_icons(class).into_iter().enumerate() {
        let cell = l.kit_cell(&c, n);
        ui.rect(cell.x, cell.y, cell.w, cell.h, CELL_BG);
        ui.rect_outline(cell.x, cell.y, cell.w, cell.h, k, CELL_EDGE);
        let u = 2.0 * k;
        let s = icons::GRID * u;
        let (ix, iy) = (cell.x + (cell.w - s) / 2.0, cell.y + (cell.h - s) / 2.0);
        icons::draw(ui, icon, ix, iy, u, accent, Style::Full);
    }
    if let Some(text_y) = c.kit_text_y {
        let pitch = (small.height() + 4.0 * k).round();
        for (n, line) in wrap(small, &kit_line(class), c.w, KIT_LINES)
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
        leather_plate(ui, b, k);
        ui.rect_outline(b.x, b.y, b.w, b.h, k, BRONZE);
        let y = (b.y + (b.h - body.height()) / 2.0).round();
        body.draw_centered(ui, b.center().x, y, GOLD, BEGIN);
        draw_selection(ui, r, k);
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
        ui.rect(r.x, r.y, r.w, r.h, CELL_BG);
        let edge = if lit { BRONZE } else { BRONZE_DK };
        ui.rect_outline(r.x, r.y, r.w, r.h, k, edge);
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

/// One line of what a card's class can learn, placed: where its name goes
/// and what it says, and for a skill the boxes of its tag (but on a card
/// closed up) and key after it.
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
    let tagged = def.skill.is_some() && !l.dims.compact;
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
    ui.rect(t.x, t.y, t.w, t.h, CELL_BG);
    ui.rect_outline(t.x, t.y, t.w, t.h, k, edge);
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
    let band = r.h / 4.0;
    for i in 0..4 {
        let c = inv::mix(
            Color::rgb8(92, 24, 18),
            Color::rgb8(32, 12, 9),
            i as f32 / 3.0,
        );
        ui.rect(r.x, r.y + i as f32 * band, r.w, band, c);
    }
    let u = 3.0 * k;
    let s = icons::EMBLEM_GRID * u;
    let (x, y) = (r.x + (r.w - s) / 2.0, r.y + (r.h - s) / 2.0);
    icons::draw_emblem(ui, class, x, y, u, BONE, GOLD);
    hud::frame_outline(ui, r, 3.0 * k, k);
    let inner = r.inset(3.0 * k);
    ui.rect_outline(inner.x, inner.y, inner.w, inner.h, k, BRONZE_DK);
    corner_ticks(ui, r.inset(-3.0 * k), 8.0 * k, 2.0 * k, BRONZE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{ItemIds, ItemKind, Place},
        loot,
    };

    /// The window sizes the other screens' layouts are tested at, and two
    /// wide ones.
    const SIZES: [(u32, u32); 8] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1024, 768),
        (800, 600),
        (1366, 768),
        (2560, 1080),
    ];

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
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h);
            let k = l.k();
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&l.panel), "{w}x{h}");
            assert!(l.panel.encloses(&l.back), "{w}x{h}");
            let hints = l.hints_rect(l.hints_for(true));
            assert!(l.panel.encloses(&hints), "{w}x{h}: hints");
            for (i, card) in l.cards.iter().enumerate() {
                assert!(l.panel.encloses(card), "card {i} at {w}x{h}");
                assert!(!card.overlaps(&l.back) && !card.overlaps(&hints));
                assert!(card.y > l.p(0.0, RULE_Y).y, "under the heading's rule");
                for other in &l.cards[i + 1..] {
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
                let catalogue = training::catalogue(Class::ALL[i]);
                for (n, def) in catalogue.iter().enumerate() {
                    let line = learn_line(&l, &c, n, def);
                    for mark in line.tag.into_iter().chain(line.key) {
                        assert!(mark.y >= c.learn_head_y + l.label().height(), "{w}x{h}");
                        assert!(mark.bottom() < c.rules[3], "{w}x{h}");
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
                assert_eq!(l.hit(c.begin.center(), false), Some(ClassHit::Begin(i)));
                assert_eq!(l.hit(face(&l, i), false), Some(ClassHit::Card(i)));
                if let Some(emblem) = c.emblem {
                    assert_eq!(l.hit(emblem.center(), false), Some(ClassHit::Card(i)));
                }
                let choices = trait_choices(Class::ALL[i]).len();
                for (n, row) in c.trait_rows.iter().enumerate() {
                    let hit = l.hit(row.center(), false);
                    if n < choices {
                        assert_eq!(hit, Some(ClassHit::TraitRow(i, n)), "{w}x{h}");
                    } else {
                        assert_eq!(hit, Some(ClassHit::Card(i)), "an empty row");
                    }
                }
                assert_eq!(l.hit(c.trait_text.center(), false), Some(ClassHit::Card(i)));
            }
            assert_eq!(l.hit(l.back.center(), true), Some(ClassHit::Back));
            assert_eq!(l.hit(l.back.center(), false), None);
            assert_eq!(l.hit(Vec2::new(1.0, 1.0), true), None);
        }
        // Grown by a whole number, and centred.
        assert_eq!(ClassLayout::new(2560, 1440).scale, 2);
        assert_eq!(ClassLayout::new(3840, 2160).scale, 3);
        assert_eq!(ClassLayout::new(800, 600).size, Vec2::new(800.0, 600.0));
    }

    #[test]
    fn the_lettering_fits() {
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h);
            let k = l.k();
            let (label, body, small) = (l.label(), l.body(), l.small());
            assert!(l.title().width(HEADING) <= l.line_room() - 2.0 * (BACK_W + 16.0) * k);
            assert!(label.width(FRESH_LINE) <= l.line_room());
            let coin = icons::GRID * k + 6.0 * k;
            let carried = carried_line(9_999_999);
            assert!(label.width(&carried) + coin <= l.line_room(), "{w}x{h}");
            assert!(body.width(BACK) <= l.back.w - 8.0 * k);
            for can_go_back in [true, false] {
                let hints = l.hints_for(can_go_back);
                assert!(label.width(hints) <= l.line_room(), "{w}x{h}");
                assert_eq!(hints.contains("Esc"), can_go_back);
                // The trait keys are told at every size.
                assert!(hints.contains("Up/Down trait"), "{w}x{h}");
                assert!(hints.contains("Left/Right") && hints.contains("Enter"));
            }
            for (i, &class) in Class::ALL.iter().enumerate() {
                let c = l.card(i);
                assert!(l.title().width(class.name()) <= c.w, "{w}x{h}");
                assert!(body.width(BEGIN) <= c.begin.w - 16.0 * k);
                // What it is known for, and its kit where the card has room
                // for its words, in whole words.
                let kit = c.kit_text_y.map(|_| (kit_line(class), small, KIT_LINES));
                for (text, lt, max) in [(identity(class).to_string(), label, IDENTITY_LINES)]
                    .into_iter()
                    .chain(kit)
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
                for (n, def) in training::catalogue(class).iter().enumerate() {
                    let what = format!("{} at {w}x{h}", def.name);
                    assert!(col + small.width(def.name) <= c.w, "{what}");
                    let line = learn_line(&l, &c, n, def);
                    assert_eq!(line.text, def.name, "{what}");
                    assert_eq!(line.name.w, small.width(def.name));
                    assert!(line.name.x >= c.x + small.width(&level_text(99)));
                    assert_eq!(line.key.is_some(), def.skill.is_some(), "{what}");
                    // A card closed up marks a skill by its key alone.
                    let tagged = def.skill.is_some() && !l.dims.compact;
                    assert_eq!(line.tag.is_some(), tagged, "{what}");
                    if let (Some(skill), Some(key)) = (def.skill, line.key) {
                        let pad = 2.0 * 3.0 * k;
                        assert_eq!(key.w, label.width(KEY_NAMES[skill.def().slot]) + pad);
                        assert!(key.x > line.name.right(), "{what}");
                        assert!(key.right() <= c.x + c.w, "{what}");
                        assert!(key.y < line.y && key.bottom() <= line.y + LEARN_PITCH * k);
                    }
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
                assert!(training::catalogue(class).len() <= LEARN_LINES);
                assert!(kit_icons(class).len() <= KIT_MAX);
                // The trait rows' names, whole past their squares.
                assert!(trait_choices(class).len() <= TRAIT_ROWS);
                for (n, choice) in trait_choices(class).into_iter().enumerate() {
                    let r = c.trait_rows[n];
                    let room = r.right() - 4.0 * k - trait_row_text_x(&l, r);
                    assert!(small.width(choice_name(choice)) <= room, "{w}x{h}");
                }
                assert!(label.width(TRAIT_HEAD) <= c.w);
                // Every line fits in its part's height.
                assert!(l.value().height() <= l.dims.tile_h * k);
            }
        }
        // In full at the design size.
        let l = ClassLayout::new(1280, 720);
        assert_eq!(l.hints_for(true), HINTS);
        assert_eq!(l.hints_for(false), HINTS_NO_BACK);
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
            kit_line(Class::Barbarian),
            "Axe, chest piece, 2 health potions, torch"
        );
        assert_eq!(
            kit_line(Class::Ranger),
            "Bow, chest piece, 2 health potions, torch"
        );
        assert_eq!(
            kit_line(Class::Mage),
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
        for _ in 0..3 {
            s.handle(&keys(|i| i.right = true), &BACK_OK);
        }
        assert_eq!(s.selected(), Class::Monk, "stops at the right end");
        s.handle(&keys(|i| i.left = true), &BACK_OK);
        s.handle(&keys(|i| i.left = true), &BACK_OK);
        assert_eq!(s.selected(), Class::Ranger);
        // The number keys pick directly; one past the cards does nothing.
        for (n, class) in [
            (2, Class::Mage),
            (3, Class::Monk),
            (0, Class::Barbarian),
            (1, Class::Ranger),
        ] {
            assert_eq!(s.handle(&keys(|i| i.pick = Some(n)), &BACK_OK), None);
            assert_eq!(s.selected(), class);
        }
        s.handle(&keys(|i| i.pick = Some(4)), &BACK_OK);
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
            let back = ClassLayout::new(w, h).back.center();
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
            let l = ClassLayout::new(w, h);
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
            s.handle(&keys(|i| i.right = true), &BACK_OK);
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
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h);
            for (i, &class) in Class::ALL.iter().enumerate() {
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
    fn the_mage_s_card_shows_its_passive_and_the_others_none() {
        let l = ClassLayout::new(1280, 720);
        for (i, &class) in Class::ALL.iter().enumerate() {
            let pieces = trait_pieces(&l, &l.card(i), class, None);
            let named = pieces.iter().any(|p| p.text == "Cracked the Books");
            assert_eq!(named, class == Class::Mage, "{class:?}");
            assert_eq!(
                pieces.iter().any(|p| p.text == PASSIVE_HEAD),
                class == Class::Mage
            );
        }
    }

    #[test]
    fn a_card_too_short_cuts_the_words_but_keeps_to_its_room() {
        let l = ClassLayout::new(800, 600);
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
            let l = ClassLayout::new(w, h);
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
