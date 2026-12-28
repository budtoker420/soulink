//! The race screen: who to be, by name and by race, chosen at the start of
//! a run (spec 4.6). The class comes next ([`crate::class_ui`]), on a screen
//! made like this one.
//!
//! The game puts it up over the town before a new character sets out, and
//! hands it each tick ([`RaceScreen::update`]) until it answers with a
//! [`RaceChoice`].
//!
//! Down the left the character's name in a box to type in, a plate that
//! draws one at random, and every race there is, the one picked framed in
//! brass. Beside them one page, all of it about that race: its emblem, name
//! and what it is known for; its figure, the small ones drawn smaller; what
//! it adds to the class's attributes or takes off them; its gift and what
//! that gives; what it costs; and how the dungeon treats it. Every part has
//! the same place on every race's page. Under it Next, and over it the way
//! back.
//!
//! A name is at most [`NAME_MAX`] characters of those the font has. Until
//! the player types or draws one, the box shows one of the race's own
//! faintly, and that is the name taken; another race suggests another.
//!
//! The box takes letters only while it is being typed in: a click on it or
//! Tab begins that, and Enter, Tab, Escape or a click elsewhere ends it.
//! Until it ends no key does anything else, and the game keeps its own from
//! being heard ([`RaceScreen::typing`]). Otherwise Up and Down go from race
//! to race, stopping at the ends; a number key picks one directly; R draws a
//! name; Enter goes on and Escape back.
//!
//! Input handling is pure ([`RaceScreen::handle`] over a [`RaceInput`]) so
//! it is tested without a window.

use std::cell::Cell;

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2, ui::fitted};

use crate::{
    class_ui::{
        self, ACTIVATE_KEYS, CONTENT_H, CONTENT_Y, ClassLayout, DESIGN_W, DOWN_KEYS, EMBLEM,
        FOOT_H, FOOT_Y, GAP_WORDS, HEAD_H, LEAST, PICK_KEYS, PITCH, Piece, ROW_EMBLEM, ROW_GAP,
        SIDE, UP_KEYS, WHO_Y, Words,
    },
    doll,
    inventory_ui::{
        self as inv, BLOOD_BRIGHT, BONE, BRONZE_DK, CELL_EDGE, DIM_TEXT, FAINT, GOLD, GOOD, Rect,
        SELECT, SHEEN, leather_plate,
    },
    items::Attribute,
    pixel_art::Style,
    races::Race,
    rng::Rng,
    shop_ui::{draw_hover, draw_selection},
    sigils, trim,
};

/// What the player decided on the race screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaceChoice {
    /// On to the classes, with the race and the name as they stand.
    Next,
    /// Go back to the list of saved characters.
    Back,
}

/// The most characters a name may have.
pub const NAME_MAX: usize = 16;
/// Names the stream the suggested and the drawn names come from.
const NAME_SALT: u64 = 0x4E_A3E5;

/// Whether `c` may be in a name: what can be typed and the font can write.
fn is_letter(c: char) -> bool {
    matches!(c, ' '..='~')
}

/// Whether `name` is one a character may be given.
pub fn is_name(name: &str) -> bool {
    (1..=NAME_MAX).contains(&name.len()) && name.chars().all(is_letter) && name.trim() == name
}

/// What `points` more or fewer of an attribute reads as: "+2", "-1", "0".
fn shift(points: i32) -> String {
    match points {
        0 => "0".to_string(),
        n => format!("{n:+}"),
    }
}

const HEADING: &str = "Choose a name and a race";
/// The words on the plates.
const NEXT: &str = "Next";
const RANDOM: &str = "Random name";
/// The headings of the parts.
const NAME_HEAD: &str = "Name";
const ATTRIBUTES_HEAD: &str = "Attributes";
const ATTRIBUTES_NOTE: &str = "on top of the class's own";
const GIFT_HEAD: &str = "Gift";
const COST_HEAD: &str = "Cost";
const DUNGEON_HEAD: &str = "The dungeon";
/// What a race that costs nothing says of it.
const NO_COST: &str = "Nothing.";

/// The key hints, which are others while a name is being typed.
fn hint_line(typing: bool) -> String {
    let races = format!("Up/Down or 1-{RACES} race");
    let hints: &[&str] = if typing {
        &["Type a name", "Enter, Tab or Esc done"]
    } else {
        &[
            "Esc back",
            &races,
            "Tab type a name",
            "R random name",
            "Enter next",
        ]
    };
    hints.join(GAP_WORDS)
}

// ---------------------------------------------------------------------------
// Layout, at the design size of the class screen, which has the same frame
// ---------------------------------------------------------------------------

/// How many races there are to pick from.
const RACES: usize = Race::ALL.len();
/// The column at the left: the name's heading, its box and the plate that
/// draws one, then the races down to the foot.
const LIST_W: f32 = 256.0;
const NAME_Y: f32 = CONTENT_Y + HEAD_H;
const NAME_H: f32 = 36.0;
const NAME_PAD: f32 = 12.0;
const RANDOM_Y: f32 = NAME_Y + NAME_H + 6.0;
const RANDOM_H: f32 = 28.0;
const LIST_Y: f32 = RANDOM_Y + RANDOM_H + 10.0;
/// Where the next letter goes: after the name, and how wide the mark is.
const CARET: f32 = 2.0;
/// The page, and its words: their left and how wide they may run.
const PAGE_X: f32 = SIDE + LIST_W + 12.0;
const PAGE_W: f32 = DESIGN_W - SIDE - PAGE_X;
const TEXT_X: f32 = PAGE_X + 16.0;
const TEXT_W: f32 = PAGE_W - 32.0;
/// The rule under who it is.
const WHO_RULE: f32 = 130.0;
/// The figure's well, and how far over its foot the figure stands.
const WELL_Y: f32 = 142.0;
const WELL_W: f32 = 360.0;
const WELL_H: f32 = 470.0;
const GROUND: f32 = 10.0;
/// Right of it the column of what the race is and does, and the tops of its
/// parts: the same for every race, each with room for the one with the most
/// to say there.
const COLUMN_X: f32 = TEXT_X + WELL_W + 24.0;
const COLUMN_W: f32 = TEXT_X + TEXT_W - COLUMN_X;
const ATTRIBUTES_Y: f32 = 142.0;
const GIFT_Y: f32 = 236.0;
const COST_Y: f32 = 384.0;
const DUNGEON_Y: f32 = 468.0;
/// The thin rules between them.
const RULES: [f32; 3] = [224.0, 372.0, 456.0];
/// An attribute's cell, and between two.
const CELL_W: f32 = 82.0;
const CELL_H: f32 = 52.0;
const CELL_GAP: f32 = 8.0;
/// The gift's name, after its heading.
const GIFT_NAME_X: f32 = COLUMN_X + 48.0;

/// How big the race's figure is drawn, as a share of the well's width: the
/// small ones stand smaller beside the rest.
fn stature(race: Race) -> f32 {
    match race {
        Race::Gnome => 0.72,
        Race::Goblin => 0.78,
        _ => 1.0,
    }
}

/// Where everything on the race screen goes, for one screen size.
#[derive(Debug, Clone, PartialEq)]
struct RaceLayout {
    /// The class screen's: its frame, its Back plate, its lettering, and the
    /// plate that leads on, which is Next here. The page is this screen's.
    base: ClassLayout,
    name: Rect,
    random: Rect,
    /// Every race, in the order of [`Race::ALL`].
    races: [Rect; RACES],
    /// The well the figure stands in.
    well: Rect,
}

/// What the mouse is over on the race screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RaceHit {
    Name,
    Random,
    /// A race on the list, by index into [`Race::ALL`].
    Race(usize),
    Next,
    Back,
}

impl RaceLayout {
    /// For a `w` x `h` screen, no smaller than [`LEAST`].
    fn new(w: u32, h: u32) -> Self {
        let mut l = ClassLayout::new(w, h);
        l.page = l.d(PAGE_X, CONTENT_Y, PAGE_W, CONTENT_H);
        let n = RACES as f32;
        let row = ((FOOT_Y + FOOT_H - LIST_Y - (n - 1.0) * ROW_GAP) / n).floor();
        Self {
            name: l.d(SIDE, NAME_Y, LIST_W, NAME_H),
            random: l.d(SIDE, RANDOM_Y, LIST_W, RANDOM_H),
            races: std::array::from_fn(|i| {
                l.d(SIDE, LIST_Y + i as f32 * (row + ROW_GAP), LIST_W, row)
            }),
            well: l.d(TEXT_X, WELL_Y, WELL_W, WELL_H),
            base: l,
        }
    }

    /// The cell of the attribute at `n` ([`Attribute::index`]).
    fn cell(&self, n: usize) -> Rect {
        let x = COLUMN_X + n as f32 * (CELL_W + CELL_GAP);
        self.base.d(x, ATTRIBUTES_Y + HEAD_H + 3.0, CELL_W, CELL_H)
    }

    /// The square the figure of `race` is drawn in: on the ground, in the
    /// middle of the well.
    fn figure(&self, race: Race) -> Rect {
        let side = (self.well.w * stature(race)).round();
        let x = (self.well.center().x - side / 2.0).round();
        let y = self.well.bottom() - GROUND * self.base.k() - side;
        Rect::new(x, y, side, side)
    }

    /// The mark of where the next letter goes, after a name `wide` pixels
    /// wide.
    fn caret(&self, wide: f32) -> Rect {
        let (l, r) = (&self.base, self.name);
        let h = l.body().height() + 4.0 * l.k();
        let x = r.x + (NAME_PAD + CARET) * l.k() + wide;
        let y = (r.center().y - h / 2.0).round();
        Rect::new(x, y, CARET * l.k(), h)
    }

    fn hits(&self) -> impl Iterator<Item = (RaceHit, Rect)> {
        let plates = [
            (RaceHit::Name, self.name),
            (RaceHit::Random, self.random),
            (RaceHit::Next, self.base.begin),
            (RaceHit::Back, self.base.back),
        ];
        let races = self.races.into_iter().enumerate();
        plates
            .into_iter()
            .chain(races.map(|(i, r)| (RaceHit::Race(i), r)))
    }
}

// ---------------------------------------------------------------------------
// Input and state
// ---------------------------------------------------------------------------

/// One tick's input for the screen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RaceInput {
    /// Up or W: the race above.
    pub up: bool,
    /// Down or S: the race below.
    pub down: bool,
    /// 1 to 9 (on the row or the keypad): that race, counted from 0.
    pub pick: Option<usize>,
    /// R: a name drawn at random.
    pub random: bool,
    /// Enter, keypad Enter or E: on to the classes.
    pub activate: bool,
    /// Enter or keypad Enter: the name typed is done.
    pub enter: bool,
    /// Tab: into the box, or out of it.
    pub tab: bool,
    /// Escape: go back, or out of the box.
    pub back: bool,
    /// What was typed ([`InputState::typed`]).
    pub typed: String,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    /// The left button went down this tick.
    pub click: bool,
}

impl RaceInput {
    pub fn from_input(input: &InputState) -> Self {
        let pressed = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            up: pressed(&UP_KEYS),
            down: pressed(&DOWN_KEYS),
            pick: PICK_KEYS.iter().position(|keys| pressed(keys)),
            random: input.was_pressed(KeyCode::KeyR),
            activate: pressed(&ACTIVATE_KEYS),
            enter: pressed(&[KeyCode::Enter, KeyCode::NumpadEnter]),
            tab: input.was_pressed(KeyCode::Tab),
            back: input.was_pressed(KeyCode::Escape),
            typed: input.typed().to_string(),
            cursor: input.cursor_pos(),
            click: input.mouse_pressed(MouseButton::Left),
        }
    }
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct RaceScreen {
    selected: Race,
    /// The name typed or drawn; empty while there is none.
    name: String,
    /// Which of the race's names is suggested in its place, and what picks
    /// the next.
    suggested: usize,
    rng: Rng,
    /// Whether the keys go to the name.
    typing: bool,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for mouse hit tests in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for RaceScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl RaceScreen {
    /// The screen with the first race picked and no name given.
    pub fn new() -> Self {
        Self {
            selected: Race::ALL[0],
            name: String::new(),
            suggested: 0,
            rng: Rng::for_floor(0, 0, NAME_SALT),
            typing: false,
            cursor: None,
            screen_size: Cell::new(LEAST),
        }
    }

    /// The race picked.
    pub fn selected(&self) -> Race {
        self.selected
    }

    /// The name the character is to have: the player's, or else the one
    /// suggested.
    pub fn name(&self) -> &str {
        match self.name.trim_end() {
            "" => self.suggestion(),
            name => name,
        }
    }

    /// Which of its race's names is suggested, or was the last drawn: it
    /// changes with every draw.
    pub fn suggested(&self) -> usize {
        self.suggested
    }

    /// Whether the keys go to the name, and are no one else's to act on.
    pub fn typing(&self) -> bool {
        self.typing
    }

    /// Makes ready for another character: the race stays as it was picked,
    /// and the name is one of its own that `seed` decides.
    pub fn next_character(&mut self, seed: u64) {
        self.rng = Rng::for_floor(seed, 0, NAME_SALT);
        self.suggested = self.rng.below(self.selected.def().names.len());
        self.name.clear();
        self.typing = false;
    }

    /// Fills the screen in for one called `name` of `race`, as when it comes
    /// up after their death.
    pub fn fill(&mut self, name: &str, race: Race) {
        self.selected = race;
        self.name.clear();
        self.type_in(name);
        self.typing = false;
    }

    fn suggestion(&self) -> &'static str {
        self.selected.def().names[self.suggested]
    }

    /// Gives the character another of its race's names.
    fn draw_name(&mut self) {
        let len = self.selected.def().names.len();
        self.suggested = (self.suggested + 1 + self.rng.below(len - 1)) % len;
        self.name = self.suggestion().to_string();
    }

    /// Adds `text` to the name as it was typed, leaving out what no name
    /// may have.
    fn type_in(&mut self, text: &str) {
        for c in text.chars() {
            if c == '\u{8}' {
                self.name.pop();
            } else if is_letter(c)
                && self.name.len() < NAME_MAX
                && (c != ' ' || !self.name.is_empty())
            {
                self.name.push(c);
            }
        }
    }

    /// What the mouse was over at the last tick, and where everything is on
    /// the screen as last drawn.
    fn under(&self) -> (RaceLayout, Option<RaceHit>) {
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let l = RaceLayout::new(w, h);
        let hit = self.cursor.and_then(|c| {
            let mut hits = l.hits();
            hits.find(|(_, r)| r.contains(c / shrunk)).map(|(h, _)| h)
        });
        (l, hit)
    }

    /// One tick. `Some` once the player has decided.
    pub fn update(&mut self, input: &InputState) -> Option<RaceChoice> {
        self.handle(&RaceInput::from_input(input))
    }

    /// [`Self::update`] for input already read.
    pub fn handle(&mut self, input: &RaceInput) -> Option<RaceChoice> {
        // Every key of this tick is the name's if it was being typed when
        // the tick began, whatever is clicked in it.
        let typing = self.typing;
        if typing {
            self.type_in(&input.typed);
            self.typing = !(input.enter || input.tab || input.back);
        }
        // The mouse picks only with a click: passing over a thing lights it.
        self.cursor = input.cursor;
        if input.click {
            let hit = self.under().1;
            self.typing = hit == Some(RaceHit::Name);
            match hit {
                Some(RaceHit::Back) => return Some(RaceChoice::Back),
                Some(RaceHit::Next) => return Some(RaceChoice::Next),
                Some(RaceHit::Race(i)) => self.selected = Race::ALL[i],
                Some(RaceHit::Random) => self.draw_name(),
                Some(RaceHit::Name) | None => {}
            }
        }
        if typing {
            return None;
        }

        // The keyboard.
        if input.back {
            return Some(RaceChoice::Back);
        }
        let at = Race::ALL.iter().position(|&r| r == self.selected);
        let by = isize::from(input.down) - isize::from(input.up);
        let to = at.unwrap_or(0).saturating_add_signed(by).min(RACES - 1);
        self.selected = Race::ALL[input.pick.filter(|&n| n < RACES).unwrap_or(to)];
        if input.random {
            self.draw_name();
        }
        if input.tab {
            self.typing = true;
            return None;
        }
        input.activate.then_some(RaceChoice::Next)
    }

    /// All the words on the screen laid out as `l`, with the mouse over
    /// `under`.
    fn words(&self, l: &RaceLayout, under: Option<RaceHit>) -> Vec<Piece> {
        let base = &l.base;
        let (title, body, label) = (base.title(), base.body(), base.label());
        let k = base.k();
        let race = self.selected;
        let def = race.def();
        let mut t = Words {
            l: base,
            out: Vec::new(),
        };
        t.base(HEADING, under == Some(RaceHit::Back));

        // The name and the list.
        t.at(SIDE, CONTENT_Y, label, GOLD, NAME_HEAD);
        let (name, color) = match self.name.as_str() {
            "" => (self.suggestion(), FAINT),
            name => (name, BONE),
        };
        let y = NAME_Y + (NAME_H - body.height() / k) / 2.0;
        t.at(SIDE + NAME_PAD, y, body, color, name);
        let color = if under == Some(RaceHit::Random) {
            BONE
        } else {
            DIM_TEXT
        };
        t.centered(l.random, body, color, RANDOM);
        for (i, (r, of)) in l.races.into_iter().zip(Race::ALL).enumerate() {
            t.row(r, i, of.name(), of == race, under == Some(RaceHit::Race(i)));
        }

        // Who it is.
        let x = TEXT_X + EMBLEM + 16.0;
        t.at(x, WHO_Y + 6.0, title, BONE, def.name);
        t.at(x, WHO_Y + 34.0, body, DIM_TEXT, def.identity);

        // What it adds to the class's attributes and takes off them.
        let right = COLUMN_X + COLUMN_W;
        t.at(COLUMN_X, ATTRIBUTES_Y, label, GOLD, ATTRIBUTES_HEAD);
        t.right(right, ATTRIBUTES_Y, label, DIM_TEXT, ATTRIBUTES_NOTE);
        for a in Attribute::ALL {
            let points = def.attributes.get(a);
            let color = match points {
                1.. => GOOD,
                0 => FAINT,
                _ => BLOOD_BRIGHT,
            };
            let r = l.cell(a.index());
            let half = Rect::new(r.x, r.y + 2.0 * k, r.w, r.h / 2.0 - 2.0 * k);
            t.centered(half, body, DIM_TEXT, a.short());
            let half = Rect::new(r.x, r.y + r.h / 2.0, r.w, r.h / 2.0 - 2.0 * k);
            t.centered(half, body, color, &shift(points));
        }

        // Its gift, what it costs and how the dungeon treats it.
        t.at(COLUMN_X, GIFT_Y + 5.0, label, GOLD, GIFT_HEAD);
        t.at(GIFT_NAME_X, GIFT_Y, body, GOLD, def.gift);
        let below = |y: f32| (COLUMN_X, y);
        t.lines(below(GIFT_Y + PITCH + 4.0), COLUMN_W, GOOD, def.gives);
        t.at(COLUMN_X, COST_Y, label, GOLD, COST_HEAD);
        let (costs, color) = match def.costs {
            Some(costs) => (costs, BLOOD_BRIGHT),
            None => (NO_COST, DIM_TEXT),
        };
        t.lines(below(COST_Y + HEAD_H + 4.0), COLUMN_W, color, costs);
        t.at(COLUMN_X, DUNGEON_Y, label, GOLD, DUNGEON_HEAD);
        t.lines(below(DUNGEON_Y + HEAD_H + 4.0), COLUMN_W, BONE, def.dungeon);

        t.centered(base.begin, body, SHEEN, NEXT);
        let hints = hint_line(self.typing);
        t.centered(base.hints_rect(&hints), label, DIM_TEXT, &hints);
        t.out
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui) {
        self.screen_size.set(ui.size());
        ui.at_least(LEAST, |ui| self.draw_whole(ui));
    }

    /// [`RaceScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui) {
        let (l, under) = self.under();
        let base = &l.base;
        let k = base.k();
        let race = self.selected;
        base.draw_base(ui);

        let edge = if self.typing { SELECT } else { CELL_EDGE };
        trim::slot(ui, l.name, k, edge);
        if self.typing {
            let r = l.caret(base.body().width(&self.name));
            ui.rect(r.x, r.y, r.w, r.h, SELECT);
            draw_selection(ui, l.name, k);
        }
        leather_plate(ui, l.random, k);
        for (r, of) in l.races.into_iter().zip(Race::ALL) {
            class_ui::draw_row(ui, k, r, of == race, |ui, at, tint| {
                let u = ROW_EMBLEM / sigils::GRID * k;
                let style = if tint == Color::WHITE {
                    Style::Full
                } else {
                    Style::Mono(DIM_TEXT)
                };
                sigils::draw(ui, of.def().sigil, at.x, at.y, u, style);
            });
        }

        leather_plate(ui, base.page, k);
        let rules = RULES.map(|y| (COLUMN_X, y, COLUMN_W));
        for (x, y, w) in rules.into_iter().chain([(TEXT_X, WHO_RULE, TEXT_W)]) {
            let r = base.d(x, y, w, 1.0);
            ui.rect(r.x, r.y, r.w, r.h, BRONZE_DK);
        }
        let emblem = base.d(TEXT_X, WHO_Y, EMBLEM, EMBLEM);
        inv::portrait(ui, emblem, k, |ui| {
            let u = 3.0 * k;
            let at = emblem.center() - Vec2::splat(sigils::GRID * u / 2.0);
            sigils::draw(ui, race.def().sigil, at.x, at.y, u, Style::Full);
        });
        inv::portrait(ui, l.well, k, |ui| doll::draw(ui, race, l.figure(race)));
        for a in Attribute::ALL {
            trim::slot(ui, l.cell(a.index()), k, CELL_EDGE);
        }

        base.draw_begin(ui, under == Some(RaceHit::Next));
        class_ui::draw_words(ui, k, &self.words(&l, under), NEXT);
        // What a click would pick.
        if let Some((_, r)) = l.hits().find(|&(hit, _)| Some(hit) == under) {
            draw_hover(ui, r, k);
        }
    }
}

/// Every box of the screen laid out for `w` x `h`, for the test that the
/// version is clear of them all.
#[cfg(test)]
pub(crate) fn parts(w: u32, h: u32) -> Vec<Rect> {
    let l = RaceLayout::new(w, h);
    let hints = [false, true].map(|typing| l.base.hints_rect(&hint_line(typing)));
    let hits = l.hits().map(|(_, r)| r);
    hits.chain([l.base.page]).chain(hints).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::class_ui::tests::{SIZES, SMALL, covers, laid_out, said};

    fn keys(f: impl FnOnce(&mut RaceInput)) -> RaceInput {
        let mut i = RaceInput::default();
        f(&mut i);
        i
    }

    fn typed(text: &str) -> RaceInput {
        keys(|i| i.typed = text.to_string())
    }

    fn click(p: Vec2) -> RaceInput {
        keys(|i| {
            i.cursor = Some(p);
            i.click = true;
        })
    }

    /// A screen with the box being typed in.
    fn typing() -> RaceScreen {
        let mut s = RaceScreen::new();
        assert_eq!(s.handle(&keys(|i| i.tab = true)), None);
        assert!(s.typing());
        s
    }

    /// A screen for every race, unnamed and with the widest name there can
    /// be, typed in and not.
    fn every_page() -> Vec<RaceScreen> {
        let mut out = Vec::new();
        for race in Race::ALL {
            for name in ["", "WWWWWWWWWWWWWWWWWWWW"] {
                for typing in [false, true] {
                    let mut s = RaceScreen::new();
                    s.fill(name, race);
                    s.typing = typing;
                    out.push(s);
                }
            }
        }
        out
    }

    #[test]
    fn the_layout_fits_every_screen() {
        for (w, h) in laid_out() {
            let l = RaceLayout::new(w, h);
            let k = l.base.k();
            assert!(l.races.is_sorted_by(|a, b| a.bottom() < b.y));
            let parts = parts(w, h);
            // The two hint lines, last, are never up together.
            for (i, part) in parts.iter().enumerate() {
                let framed = part.inset(-2.0 * k);
                assert!(l.base.panel.inset(5.0 * k).encloses(&framed), "{w}x{h}");
                let others = &parts[(i + 1).min(parts.len() - 2)..];
                if i < parts.len() - 2 {
                    assert!(others.iter().all(|o| !framed.overlaps(o)), "{w}x{h}: {i}");
                }
            }
            let mut inside = vec![l.well, l.base.d(TEXT_X, WHO_Y, EMBLEM, EMBLEM)];
            inside.extend((0..6).map(|n| l.cell(n)));
            for (i, r) in inside.iter().enumerate() {
                assert!(l.base.page.inset(8.0 * k).encloses(r), "{w}x{h}");
                assert!(inside[i + 1..].iter().all(|o| !r.overlaps(o)), "{w}x{h}");
            }
            for race in Race::ALL {
                assert!(l.well.encloses(&l.figure(race)), "{race:?} {w}x{h}");
            }
            let tall = l.figure(Race::Human);
            for small in [Race::Gnome, Race::Goblin].map(|r| l.figure(r)) {
                assert!(small.h < 0.85 * tall.h);
                assert_eq!(small.bottom(), tall.bottom(), "on the same ground");
            }
        }
    }

    #[test]
    fn every_word_is_whole_and_clear_of_the_rest_for_every_race() {
        for (w, h) in laid_out() {
            let l = RaceLayout::new(w, h);
            let base = &l.base;
            let k = base.k();
            for s in every_page() {
                let race = s.selected();
                let def = race.def();
                let what = format!("{race:?} at {w}x{h}");
                let words = s.words(&l, None);
                let covered: Vec<Rect> = words.iter().map(covers).collect();
                let mut boxes: Vec<Rect> = l.hits().map(|(_, r)| r).collect();
                boxes.push(base.page);
                boxes.extend((0..6).map(|n| l.cell(n)));
                let pictures = [l.well, base.d(TEXT_X, WHO_Y, EMBLEM, EMBLEM)];
                for (i, r) in covered.iter().enumerate() {
                    let text = &words[i].text;
                    assert!(!text.contains(".."), "{text:?}, {what}");
                    assert!(base.panel.inset(5.0 * k).encloses(r), "{text:?}, {what}");
                    for (j, o) in covered.iter().enumerate().skip(i + 1) {
                        let other = &words[j].text;
                        assert!(!r.overlaps(o), "{text:?} on {other:?}, {what}");
                    }
                    assert!(pictures.iter().all(|o| !r.overlaps(o)), "{text:?}, {what}");
                    let rules = RULES.map(|y| base.d(COLUMN_X, y, COLUMN_W, 1.0));
                    assert!(rules.iter().all(|o| !r.overlaps(o)), "{text:?}, {what}");
                    // Words that touch a box are inside it, with a little
                    // room at either end.
                    for b in &boxes {
                        let within = b.x + 4.0 * k <= r.x
                            && r.right() <= b.right() - 4.0 * k
                            && b.y <= r.y
                            && r.bottom() <= b.bottom();
                        assert!(!r.overlaps(b) || within, "{text:?}, {what}");
                    }
                }
                // The mark after the longest name is in the box too.
                let caret = l.caret(base.body().width(&s.name));
                assert!(l.name.inset(2.0 * k).encloses(&caret), "{what}");

                // All there is to say of it is said, and what must be read
                // is in the body lettering.
                let read = said(words.iter().filter(|p| p.lt == base.body()));
                let mut want = vec![
                    s.name().to_string(),
                    def.identity.to_string(),
                    def.gift.to_string(),
                    def.gives.to_string(),
                    def.costs.unwrap_or(NO_COST).to_string(),
                    def.dungeon.to_string(),
                ];
                want.extend(Race::ALL.map(|r| r.name().to_string()));
                want.extend(Attribute::ALL.map(|a| {
                    let points = shift(def.attributes.get(a));
                    format!("{} {points}", a.short())
                }));
                for text in want {
                    assert!(read.contains(&text), "{text:?} in {read:?}");
                }
                let in_color = |color| said(words.iter().filter(|p| p.color == color));
                assert!(in_color(BLOOD_BRIGHT).contains(def.costs.unwrap_or_default()));
                assert!(in_color(GOOD).contains(def.gives), "{what}");
            }
        }
        assert_eq!([shift(2), shift(-1), shift(0)], ["+2", "-1", "0"]);
    }

    #[test]
    fn drawing_works_at_every_size() {
        for size in SIZES.into_iter().chain(SMALL) {
            for s in every_page() {
                let quads = |(w, h): (u32, u32)| {
                    let mut ui = Ui::new(w, h);
                    s.draw(&mut ui);
                    ui.quad_count()
                };
                assert!(quads(size) > 300, "{size:?}");
                assert_eq!(quads(size), quads(fitted(size, LEAST).0), "{size:?}");
            }
        }
    }

    #[test]
    fn the_box_takes_what_a_name_may_have_and_no_more_than_fits() {
        let mut s = typing();
        for (text, want) in [
            ("Gr", "Gr"),
            // What the font cannot write, and the marks of other keys.
            ("\u{fc}\u{4e16}\t\u{1b}\u{7f}\n", "Gr"),
            ("osh", "Grosh"),
            // Backspace held, past the start.
            ("\u{8}\u{8}", "Gro"),
            ("\u{8}\u{8}\u{8}\u{8}\u{8}", ""),
            // No name begins with a space.
            ("  Old", "Old"),
            (" #=~Yorick the Long", "Old #=~Yorick th"),
            ("x", "Old #=~Yorick th"),
            ("\u{8}\u{8}", "Old #=~Yorick "),
        ] {
            assert_eq!(s.handle(&typed(text)), None);
            assert_eq!(s.name, want, "after {text:?}");
        }
        assert_eq!(s.name(), "Old #=~Yorick", "trimmed as it is taken");
        assert!(is_name(s.name()));
        for bad in ["", " ", " a", "a ", "Zo\u{eb}", "a\nb", "Seventeen letters"] {
            assert!(!is_name(bad), "{bad:?}");
        }
        // Nothing is typed into a box that is not being typed in.
        s.handle(&keys(|i| i.enter = true));
        s.handle(&typed("zz"));
        assert_eq!(s.name(), "Old #=~Yorick");
        // A name out of an old save is cut to one that may be given.
        s.fill("Zo\u{eb} of the very long name", Race::Elf);
        assert_eq!((s.name(), s.selected()), ("Zo of the very l", Race::Elf));
    }

    #[test]
    fn while_a_name_is_typed_no_key_does_anything_else() {
        let every = keys(|i| {
            i.up = true;
            i.down = true;
            i.pick = Some(3);
            i.random = true;
            i.activate = true;
            i.typed = "r4e".to_string();
        });
        let mut s = typing();
        assert_eq!(s.handle(&every), None);
        assert_eq!((s.name(), s.selected()), ("r4e", Race::Human));
        assert!(s.typing());
        // Enter, Tab and Escape leave the box, and do no more than that.
        let ends: [fn(&mut RaceInput); 3] = [
            |i| {
                i.enter = true;
                i.activate = true;
            },
            |i| i.tab = true,
            |i| i.back = true,
        ];
        for end in ends {
            let mut s = typing();
            assert_eq!(s.handle(&keys(end)), None);
            assert!(!s.typing());
        }
        // And then the keys are the screen's again.
        s.handle(&keys(|i| i.enter = true));
        let next = keys(|i| i.activate = true);
        assert_eq!(s.handle(&next), Some(RaceChoice::Next));
        let back = keys(|i| i.back = true);
        assert_eq!(s.handle(&back), Some(RaceChoice::Back));
        assert_eq!(s.handle(&RaceInput::default()), None);
    }

    #[test]
    fn a_suggestion_follows_the_race_until_there_is_a_name() {
        for seed in 0..20 {
            let mut s = RaceScreen::new();
            s.next_character(seed);
            for (n, race) in Race::ALL.into_iter().enumerate() {
                s.handle(&keys(|i| i.pick = Some(n)));
                assert!(race.def().names.contains(&s.name()), "{race:?}");
                assert!(is_name(s.name()), "{}", s.name());
            }
            // Drawn, it is another each time, and stays with another race.
            for _ in 0..20 {
                let before = s.name().to_string();
                s.handle(&keys(|i| i.random = true));
                assert_ne!(s.name(), before);
                assert!(Race::Orc.def().names.contains(&s.name()));
            }
            let drawn = s.name().to_string();
            s.handle(&keys(|i| i.up = true));
            assert_eq!((s.name(), s.selected()), (drawn.as_str(), Race::Goblin));
            // Rubbed out, the race suggests again.
            s.handle(&keys(|i| i.tab = true));
            s.handle(&typed(&"\u{8}".repeat(NAME_MAX)));
            assert!(Race::Goblin.def().names.contains(&s.name()));
            s.handle(&typed("Zed"));
            s.handle(&keys(|i| i.enter = true));
            s.handle(&keys(|i| i.pick = Some(0)));
            assert_eq!((s.name(), s.selected()), ("Zed", Race::Human));
            // The next character is another, of the same race till told.
            s.next_character(seed + 1);
            assert!(Race::Human.def().names.contains(&s.name()));
        }
    }

    #[test]
    fn the_keyboard_goes_through_the_races_and_stops_at_the_ends() {
        let mut s = RaceScreen::new();
        s.handle(&keys(|i| i.up = true));
        assert_eq!(s.selected(), Race::Human);
        for race in Race::ALL.into_iter().skip(1).chain([Race::Orc]) {
            s.handle(&keys(|i| i.down = true));
            assert_eq!(s.selected(), race);
        }
        s.handle(&keys(|i| i.pick = Some(RACES)));
        assert_eq!(s.selected(), Race::Orc, "there is no seventh");

        // By the engine's input.
        let mut s = RaceScreen::new();
        let mut input = InputState::default();
        let mut press = |s: &mut RaceScreen, key: KeyCode, text: &str| {
            input.key(key, true);
            input.type_text(text);
            let out = s.update(&input);
            input.end_tick();
            // Held, it repeats letters and nothing else.
            input.key(key, true);
            input.type_text(text);
            let again = s.update(&input);
            input.key(key, false);
            input.end_tick();
            (out, again)
        };
        for (key, text, race) in [
            (KeyCode::KeyS, "s", Race::Elf),
            (KeyCode::ArrowDown, "", Race::Skeleton),
            (KeyCode::KeyW, "w", Race::Elf),
            (KeyCode::ArrowUp, "", Race::Human),
            (KeyCode::Digit6, "6", Race::Orc),
            (KeyCode::Numpad4, "4", Race::Gnome),
        ] {
            assert_eq!(press(&mut s, key, text), (None, None));
            assert_eq!(s.selected(), race, "{key:?}");
        }
        press(&mut s, KeyCode::Tab, "\t");
        press(&mut s, KeyCode::KeyE, "e");
        assert_eq!((s.name(), s.typing()), ("ee", true));
        press(&mut s, KeyCode::Backspace, "\u{8}");
        press(&mut s, KeyCode::Enter, "\r");
        assert!(!s.typing() && s.name.is_empty());
        for (key, want) in [
            (KeyCode::Enter, RaceChoice::Next),
            (KeyCode::NumpadEnter, RaceChoice::Next),
            (KeyCode::KeyE, RaceChoice::Next),
            (KeyCode::Escape, RaceChoice::Back),
        ] {
            assert_eq!(press(&mut s, key, ""), (Some(want), None), "{key:?}");
        }
    }

    #[test]
    fn a_click_picks_and_the_mouse_passing_over_only_lights() {
        for size in SIZES.into_iter().chain(SMALL) {
            let ((w, h), k) = fitted(size, LEAST);
            let l = RaceLayout::new(w, h);
            let mut s = RaceScreen::new();
            let draw = |s: &RaceScreen| {
                let mut ui = Ui::new(size.0, size.1);
                s.draw(&mut ui);
                ui.quad_count()
            };
            let unlit = draw(&s);
            for (hit, r) in l.hits() {
                let over = keys(|i| i.cursor = Some(r.center() * k));
                assert_eq!(s.handle(&over), None);
                assert_eq!(s.under().1, Some(hit), "{size:?}");
                assert!(draw(&s) > unlit, "{hit:?} at {size:?}");
                assert_eq!(s.selected(), Race::Human);
                assert!(!s.typing() && s.name.is_empty());
            }
            for (i, race) in Race::ALL.into_iter().enumerate() {
                assert_eq!(s.handle(&click(l.races[i].center() * k)), None);
                assert_eq!(s.selected(), race, "{size:?}");
            }
            // Into the box, and out of it by a click elsewhere.
            assert_eq!(s.handle(&click(l.name.center() * k)), None);
            assert!(s.typing());
            s.handle(&typed("Bo"));
            assert_eq!(s.handle(&click(l.well.center() * k)), None);
            assert_eq!((s.name(), s.typing()), ("Bo", false));
            s.handle(&click(l.name.center() * k));
            assert_eq!(s.handle(&click(l.random.center() * k)), None);
            assert!(!s.typing() && Race::Orc.def().names.contains(&s.name()));
            // Straight on from the box.
            s.handle(&click(l.name.center() * k));
            let next = s.handle(&click(l.base.begin.center() * k));
            assert_eq!((next, s.typing()), (Some(RaceChoice::Next), false));
            let back = s.handle(&click(l.base.back.center() * k));
            assert_eq!(back, Some(RaceChoice::Back));
        }
    }

    #[test]
    fn the_hints_tell_the_keys_there_are() {
        assert_eq!(
            hint_line(false),
            "Esc back   Up/Down or 1-6 race   Tab type a name   R random name   Enter next"
        );
        assert_eq!(hint_line(true), "Type a name   Enter, Tab or Esc done");
    }
}
