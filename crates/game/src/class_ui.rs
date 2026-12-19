//! The class screen: who to be, chosen at the start of a run (spec 4.6).
//!
//! The game puts it up over the town before a new character sets out, and
//! hands it each tick ([`ClassScreen::update`]) until it answers with a
//! [`ClassChoice`].
//!
//! Three cards side by side, one for each class: its emblem, name and what
//! it is known for, its six starting attributes with the two it leans on
//! picked out, its starting health and mana, what it sets out with and what
//! the trainer can teach it. Over them a heading, and, when the last
//! character to die passed coin on, a line saying so; along the bottom the
//! key hints.
//!
//! Left and Right move between the cards, stopping at the ends; 1, 2 and 3
//! pick one directly; Enter starts as the class picked. Escape goes back,
//! when there is somewhere to go back to. Moving the mouse over a card
//! picks it; a click picks it, and a second click on it, or a click on the
//! Begin plate at the bottom of the card picked, starts.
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
        self as inv, BLOOD, BONE, BRONZE, BRONZE_DK, CELL_BG, CELL_EDGE, DIM_TEXT, FAINT, GOLD,
        Rect, SELECT, board_panel, corner_ticks, leather_plate, rarity_color,
    },
    items::{Attribute, Character, Class, Consumable, Rarity, Slot, WeaponKind},
    shop_ui::draw_selection,
    training,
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
    match class {
        Class::Barbarian => "Heavy hitter but slow.",
        Class::Ranger => "Excels with bows.",
        Class::Mage => "A master of magic but physically incapable.",
    }
}

/// The weapon the class sets out with, as [`crate::loot::starting_character`]
/// gives it.
pub fn starting_weapon(class: Class) -> WeaponKind {
    match class {
        Class::Barbarian => WeaponKind::Axe,
        Class::Ranger => WeaponKind::Bow,
        Class::Mage => WeaponKind::Wand,
    }
}

/// How many health and mana potions the class sets out with on its belt.
pub fn starting_potions(class: Class) -> (usize, usize) {
    (2, usize::from(class == Class::Mage))
}

/// What the class sets out with, in words: "Axe, chest piece, 2 health
/// potions".
pub fn kit_line(class: Class) -> String {
    let (health, mana) = starting_potions(class);
    let mut line = format!(
        "{}, chest piece, {health} health potions",
        starting_weapon(class).name()
    );
    match mana {
        0 => {}
        1 => line.push_str(", mana potion"),
        n => line.push_str(&format!(", {n} mana potions")),
    }
    line
}

/// The icons of what the class sets out with, in the order the line names
/// them: the weapon, the chest piece, then the potions.
fn kit_icons(class: Class) -> Vec<Icon> {
    let (health, mana) = starting_potions(class);
    let mut out = vec![
        Icon::Weapon(starting_weapon(class)),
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
    out
}

/// The most icons any class's kit has: what the icon row is laid out for.
#[cfg(test)]
const KIT_MAX: usize = 5;

/// A fresh character of `class`: where the starting health and mana come
/// from.
fn fresh(class: Class) -> Character {
    Character::new("", class)
}

/// "Lv 2": the level a perk needs, as the cards list it.
fn level_text(level: u32) -> String {
    format!("Lv {level}")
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
    "Esc back   Left/Right choose   1/2/3 pick   Enter begin   Click twice begin";
pub const HINTS_SHORT: &str = "Esc back   Arrows choose   Enter begin";
pub const HINTS_NO_BACK: &str = "Left/Right choose   1/2/3 pick   Enter begin   Click twice begin";
pub const HINTS_NO_BACK_SHORT: &str = "Arrows choose   Enter begin";

/// The screen's heading.
pub const HEADING: &str = "Choose a class";
/// The words on the plate that starts and on the one that goes back.
const BEGIN: &str = "Begin";
const BACK: &str = "Back";
/// The headings of a card's last two parts.
const KIT_HEAD: &str = "Sets out with";
const LEARN_HEAD: &str = "Can learn";

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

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
/// it sets out with, what it can learn and the Begin plate.
const EMBLEM: f32 = 56.0;
const NAME_H: f32 = 18.0;
const IDENTITY_H: f32 = 22.0;
const TILE_H: f32 = 22.0;
const TILE_GAP: f32 = 4.0;
const STATS_H: f32 = 3.0 * TILE_H + 2.0 * TILE_GAP;
const HEAD_H: f32 = 9.0;
const HEAD_AIR: f32 = 6.0;
const KIT_CELL: f32 = 28.0;
const KIT_GAP: f32 = 4.0;
const KIT_TEXT_H: f32 = 22.0;
const KIT_H: f32 = HEAD_H + HEAD_AIR + KIT_CELL + HEAD_AIR + KIT_TEXT_H;
const LEARN_PITCH: f32 = 13.0;
const LEARN_LINES: usize = 4;
const LEARN_H: f32 = HEAD_H + HEAD_AIR + (LEARN_LINES as f32 - 1.0) * LEARN_PITCH + 9.0;
const BEGIN_H: f32 = 28.0;
/// The parts' heights together, and the room between them: as much as the
/// card has to spare, within these bounds. What is left over goes above
/// the Begin plate, which keeps to the card's bottom.
const PARTS_H: f32 = EMBLEM + NAME_H + IDENTITY_H + STATS_H + KIT_H + LEARN_H + BEGIN_H;
const PARTS: f32 = 7.0;
const MIN_AIR: f32 = 6.0;
const MAX_AIR: f32 = 28.0;
/// Lines of what a class is known for and of its kit, at most.
const IDENTITY_LINES: usize = 2;
const KIT_LINES: usize = 2;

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
    pub cards: [Rect; 3],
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
    pub emblem: Rect,
    /// The tops of the name and of the first line of what it is known for.
    pub name_y: f32,
    pub identity_y: f32,
    /// The attribute tiles, by [`Attribute::index`].
    pub stats: [Rect; 6],
    /// Health and mana.
    pub vitals: [Rect; 2],
    /// The top of "Sets out with", of its icons and of the line naming them.
    pub kit_head_y: f32,
    pub kit_y: f32,
    pub kit_text_y: f32,
    /// The top of "Can learn" and of its first line.
    pub learn_head_y: f32,
    pub learn_y: f32,
    /// The plate that starts, at the bottom.
    pub begin: Rect,
    /// The thin rules between the parts.
    pub rules: [f32; 3],
}

/// What the mouse is over on the class screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassHit {
    /// A card, by index into [`Class::ALL`], away from its Begin plate.
    Card(usize),
    /// Where a card's Begin plate is (drawn on the card picked).
    Begin(usize),
    Back,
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
            cards: [Rect::ZERO; 3],
        };
        let (dw, dh) = (size.x, size.y);
        l.panel = l.d(MARGIN_X, MARGIN_Y, dw - 2.0 * MARGIN_X, dh - 2.0 * MARGIN_Y);
        l.back = l.d(dw - SIDE - BACK_W, BACK_Y, BACK_W, BACK_H);
        let card_w = ((dw - 2.0 * SIDE - 2.0 * CARD_GAP) / 3.0).floor();
        let total = 3.0 * card_w + 2.0 * CARD_GAP;
        let x0 = ((dw - total) / 2.0).floor();
        let card_h = dh - CARDS_UP - CARDS_Y;
        for (i, r) in l.cards.iter_mut().enumerate() {
            let x = x0 + i as f32 * (card_w + CARD_GAP);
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
        let card = self.cards[i.min(2)];
        let x = card.x + PAD * k;
        let w = card.w - 2.0 * PAD * k;
        let spare = card.h / k - PARTS_H;
        let air = (spare / (PARTS + 1.0)).floor().clamp(MIN_AIR, MAX_AIR) * k;
        let mut y = card.y + air;

        let emblem = Rect::new(
            (card.center().x - EMBLEM * k / 2.0).round(),
            y,
            EMBLEM * k,
            EMBLEM * k,
        );
        y += EMBLEM * k + air;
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
                y + row * (TILE_H + TILE_GAP) * k,
                third,
                TILE_H * k,
            );
        }
        let vy = y + 2.0 * (TILE_H + TILE_GAP) * k;
        let vitals = [
            Rect::new(x, vy, half, TILE_H * k),
            Rect::new(x + half + TILE_GAP * k, vy, half, TILE_H * k),
        ];
        y += STATS_H * k + air;
        let rule1 = y - (air / 2.0).round();

        let kit_head_y = y;
        let kit_y = y + (HEAD_H + HEAD_AIR) * k;
        let kit_text_y = kit_y + (KIT_CELL + HEAD_AIR) * k;
        y += KIT_H * k + air;
        let rule2 = y - (air / 2.0).round();

        let learn_head_y = y;
        let learn_y = y + (HEAD_H + HEAD_AIR) * k;
        let begin = Rect::new(x, card.bottom() - air - BEGIN_H * k, w, BEGIN_H * k);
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
            begin,
            rules: [rule0, rule1, rule2],
        }
    }

    /// The `n`th of the kit's icon cells on card `c`.
    pub fn kit_cell(&self, c: &CardLayout, n: usize) -> Rect {
        let k = self.k();
        Rect::new(
            c.x + n as f32 * (KIT_CELL + KIT_GAP) * k,
            c.kit_y,
            KIT_CELL * k,
            KIT_CELL * k,
        )
    }

    /// What is under `pos`. The Back plate only counts when there is a way
    /// back.
    pub fn hit(&self, pos: Vec2, can_go_back: bool) -> Option<ClassHit> {
        if can_go_back && self.back.contains(pos) {
            return Some(ClassHit::Back);
        }
        (0..3).find_map(|i| {
            if !self.cards[i].contains(pos) {
                None
            } else if self.card(i).begin.contains(pos) {
                Some(ClassHit::Begin(i))
            } else {
                Some(ClassHit::Card(i))
            }
        })
    }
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
    /// 1, 2 or 3 (on the row or the keypad): that card, counted from 0.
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
const ACTIVATE_KEYS: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE];
/// The keys that pick each card, on the row and on the keypad.
const PICK_KEYS: [[KeyCode; 2]; 3] = [
    [KeyCode::Digit1, KeyCode::Numpad1],
    [KeyCode::Digit2, KeyCode::Numpad2],
    [KeyCode::Digit3, KeyCode::Numpad3],
];

impl ClassInput {
    pub fn from_input(input: &InputState) -> Self {
        let pressed = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            left: pressed(&LEFT_KEYS),
            right: pressed(&RIGHT_KEYS),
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
    /// The screen with the first class picked.
    pub fn new() -> Self {
        Self {
            selected: Class::ALL[0],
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
    /// as that class sets out with. (None until the cards offer them.)
    pub fn run_trait(&self, _class: Class) -> Option<crate::traits::Trait> {
        None
    }

    /// Picks `class`, as when the screen comes up after a character of
    /// that class.
    pub fn select(&mut self, class: Class) {
        self.selected = class;
        self.clicked = None;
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
            && let Some(ClassHit::Card(i) | ClassHit::Begin(i)) = under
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
            draw_card(ui, &l, i, class, class == self.selected);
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

/// One class's card; `picked` gets the brass frame and the Begin plate.
fn draw_card(ui: &mut Ui, l: &ClassLayout, i: usize, class: Class, picked: bool) {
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

    draw_emblem(ui, c.emblem, class, k);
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
    let pitch = (small.height() + 4.0 * k).round();
    for (n, line) in wrap(small, &kit_line(class), c.w, KIT_LINES)
        .iter()
        .enumerate()
    {
        let y = c.kit_text_y + n as f32 * pitch;
        small.draw(ui, c.x, y, BONE, line);
    }

    // What the trainer can teach it, and at what level.
    label.draw(ui, c.x, c.learn_head_y, GOLD, LEARN_HEAD);
    let col = learn_column(l);
    for (n, def) in training::catalogue(class)
        .iter()
        .take(LEARN_LINES)
        .enumerate()
    {
        let y = c.learn_y + n as f32 * LEARN_PITCH * k;
        small.draw(ui, c.x, y, DIM_TEXT, &level_text(def.level));
        let name = small.fit(def.name, c.w - col);
        small.draw(ui, c.x + col, y, BONE, &name);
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

/// How far the perks' names stand from the left of a card: past the
/// widest level.
fn learn_column(l: &ClassLayout) -> f32 {
    l.small().width(&level_text(99)) + 8.0 * l.k()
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
    let (label, body) = (l.label(), l.body());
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
                assert!(card.encloses(&c.emblem) && card.encloses(&c.begin));
                assert!(c.emblem.bottom() <= c.name_y);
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
                for n in 0..KIT_MAX {
                    let cell = l.kit_cell(&c, n);
                    assert!(cell.right() <= c.x + c.w, "kit cell {n} at {w}x{h}");
                    assert!(cell.y >= c.kit_head_y + l.label().height());
                    assert!(cell.bottom() <= c.kit_text_y);
                }
                let pitch = (l.small().height() + 4.0 * k).round();
                let kit_end = c.kit_text_y + pitch + l.small().height();
                assert!(kit_end <= c.rules[2], "{w}x{h}");
                assert!(c.rules[2] < c.learn_head_y);
                assert!(c.learn_head_y + l.label().height() <= c.learn_y);
                let learn_end =
                    c.learn_y + (LEARN_LINES - 1) as f32 * LEARN_PITCH * k + l.small().height();
                assert!(learn_end <= c.begin.y, "{w}x{h}");
                // Found where they are drawn.
                assert_eq!(l.hit(c.begin.center(), false), Some(ClassHit::Begin(i)));
                assert_eq!(l.hit(c.emblem.center(), false), Some(ClassHit::Card(i)));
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
            }
            for (i, &class) in Class::ALL.iter().enumerate() {
                let c = l.card(i);
                assert!(l.title().width(class.name()) <= c.w, "{w}x{h}");
                assert!(body.width(BEGIN) <= c.begin.w - 16.0 * k);
                // What it is known for, and its kit, in whole words.
                for (text, lt, max) in [
                    (identity(class), label, IDENTITY_LINES),
                    (&kit_line(class), small, KIT_LINES),
                ] {
                    let lines = wrap(lt, text, c.w, max);
                    assert_eq!(lines.join(" "), text, "{class:?} at {w}x{h}");
                    assert!(lines.iter().all(|s| lt.width(s) <= c.w));
                }
                // The tiles hold their words and values whole.
                let inner = 6.0 * k;
                let fits = |t: Rect, word: &str, value: &str| {
                    label.width(word) + body.width(value) + 3.0 * inner <= t.w
                };
                for a in Attribute::ALL {
                    let t = c.stats[a.index()];
                    assert!(fits(t, a.short(), "99"), "{a:?} at {w}x{h}");
                }
                let ch = fresh(class);
                assert!(fits(c.vitals[0], "Health", &ch.max_health().to_string()));
                assert!(fits(c.vitals[1], "Mana", &ch.max_mana().to_string()));
                assert!(fits(c.vitals[0], "Health", "999"), "{w}x{h}");
                // The perks, whole beside their levels.
                let col = learn_column(&l);
                for def in training::catalogue(class) {
                    assert!(
                        col + small.width(def.name) <= c.w,
                        "{} at {w}x{h}",
                        def.name
                    );
                }
                assert!(training::catalogue(class).len() <= LEARN_LINES);
                assert!(kit_icons(class).len() <= KIT_MAX);
                // Every line fits in its part's height.
                assert!(body.height() <= TILE_H * k);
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
            "Axe, chest piece, 2 health potions"
        );
        assert_eq!(
            kit_line(Class::Ranger),
            "Bow, chest piece, 2 health potions"
        );
        assert_eq!(
            kit_line(Class::Mage),
            "Wand, chest piece, 2 health potions, mana potion"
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
                    matches!(main.kind, ItemKind::Weapon { kind, .. } if kind == starting_weapon(class)),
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
        s.handle(&keys(|i| i.right = true), &BACK_OK);
        s.handle(&keys(|i| i.right = true), &BACK_OK);
        assert_eq!(s.selected(), Class::Mage, "stops at the right end");
        s.handle(&keys(|i| i.left = true), &BACK_OK);
        assert_eq!(s.selected(), Class::Ranger);
        // The number keys pick directly; one past the cards does nothing.
        for (n, class) in [(2, Class::Mage), (0, Class::Barbarian), (1, Class::Ranger)] {
            assert_eq!(s.handle(&keys(|i| i.pick = Some(n)), &BACK_OK), None);
            assert_eq!(s.selected(), class);
        }
        s.handle(&keys(|i| i.pick = Some(3)), &BACK_OK);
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
            let mage = l.card(2).emblem.center();
            let ranger = l.card(1).emblem.center();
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
                }
            }
        }
    }
}
