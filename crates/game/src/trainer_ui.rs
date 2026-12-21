//! The trainer's screen in [Town] (spec 4.1b): what the character's class
//! can learn, what each costs and which the character is ready for. The
//! rules are [`crate::training`].
//!
//! One row for each entry of the class's catalogue, in its order: its
//! sigil in a well (a dim silhouette while it is locked), the name in the
//! colours the inventory's perk list gives the three states (learned,
//! ready to train, locked), what it does, whether it is learned, ready or
//! locked, the level it needs and its price, red when the
//! purse cannot meet it. The purse is in the header; the status bar along
//! the bottom says all of it about the entry selected or under the mouse.
//!
//! Up and Down choose; Enter trains. A click picks an entry; a second click
//! on it, or a right click, trains it. The list scrolls when there are more
//! entries than fit. Drawn in the merchant's frame ([`TownFrame`]).

use std::cell::Cell;

use engine::{Color, Ui, glam::Vec2};

use crate::{
    inventory_icons::Style,
    inventory_ui::{
        BAD, BLOOD_BRIGHT, BONE, BRONZE, CELL_BG, CELL_EDGE, CELL_SHADE, DIM_TEXT, FAINT, GOLD,
        Rect, ScreenInput, StatusText,
    },
    items::{Character, PerkState},
    shop_ui::{
        HEAD_H, ListLayout, Notice, Portrait, TownFrame, cost_note, draw_hover, draw_price,
        draw_selection, max_scroll, scroll_to_show,
    },
    sigils::{self, Sigil},
    training::{self, PerkDef, TrainError},
};

/// A row's height and the step from one to the next, at the design size:
/// ten fit at the design size.
const ROW: f32 = 40.0;
const PITCH: f32 = 44.0;
/// The columns at the right of a row, at the design size, from the right:
/// the price, the level it needs, and the state.
const PRICE_COL: f32 = 96.0;
const LEVEL_COL: f32 = 72.0;
const STATE_COL: f32 = 120.0;
const COL_GAP: f32 = 16.0;
/// A row's well, at the design size: the sigil at twice its own pixels,
/// a pixel of frame round it and a pixel of air inside that.
const WELL: f32 = 2.0 * sigils::GRID + 4.0;
/// Screen pixels to each of a sigil's own in the well, at the design size.
const SIGIL_U: f32 = 2.0;

/// Where everything on the trainer's screen goes, for one screen size.
#[derive(Debug, Clone, PartialEq)]
pub struct TrainerLayout {
    pub frame: TownFrame,
    pub list: ListLayout,
}

/// What the mouse is over on the trainer's screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainerHit {
    Close,
    ScrollUp,
    ScrollDown,
    /// An entry of the catalogue, by index.
    Entry(usize),
}

/// Where the pieces of one row go, for drawing and for checking they fit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowLayout {
    /// The well the entry's sigil sits in.
    pub well: Rect,
    /// Where the name and the line under it start, and how far they reach.
    pub text_x: f32,
    pub text_right: f32,
    /// The right ends of the state, level and price columns.
    pub state_right: f32,
    pub level_right: f32,
    pub price_right: f32,
    /// The tops of the two lines.
    pub line1: f32,
    pub line2: f32,
}

impl TrainerLayout {
    pub fn new(w: u32, h: u32) -> Self {
        let frame = TownFrame::new(w, h);
        let k = frame.k();
        let c = frame.content;
        let plate = Rect::new(c.x, c.y + HEAD_H * k, c.w, c.h - HEAD_H * k);
        let list = ListLayout::new(plate, ROW, PITCH, k);
        Self { frame, list }
    }

    /// What is under `pos`, with the list scrolled by `scroll` and `len`
    /// long.
    pub fn hit(&self, pos: Vec2, scroll: usize, len: usize) -> Option<TrainerHit> {
        if self.frame.close.contains(pos) {
            Some(TrainerHit::Close)
        } else if self.list.up.contains(pos) {
            Some(TrainerHit::ScrollUp)
        } else if self.list.down.contains(pos) {
            Some(TrainerHit::ScrollDown)
        } else {
            self.list.hit(pos, scroll, len).map(TrainerHit::Entry)
        }
    }

    /// The pieces of the row in `r`.
    pub fn row(&self, r: Rect) -> RowLayout {
        let k = self.frame.k();
        let price_right = r.right() - 8.0 * k;
        let level_right = price_right - (PRICE_COL + COL_GAP) * k;
        let state_right = level_right - (LEVEL_COL + COL_GAP) * k;
        let well = Rect::new(
            r.x + 4.0 * k,
            r.y + (ROW - WELL) / 2.0 * k,
            WELL * k,
            WELL * k,
        );
        let text_x = well.right() + 10.0 * k;
        RowLayout {
            well,
            text_x,
            text_right: state_right - (STATE_COL + COL_GAP) * k,
            state_right,
            level_right,
            price_right,
            line1: r.y + 3.0 * k,
            line2: r.y + 25.0 * k,
        }
    }
}

/// What a tick of the screen produced for the game.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TrainerOutcome {
    /// The player closed the screen.
    pub close: bool,
    /// Coin the player paid the trainer this tick; above 0 exactly when
    /// something was learned.
    pub spent: u64,
    /// Whether something was learned this tick.
    pub trained: bool,
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct TrainerScreen {
    /// The entry selected, by index into the catalogue.
    selected: usize,
    /// The first entry on show.
    scroll: usize,
    notice: Notice,
    /// The entry under the mouse, while the mouse is the latest thing used.
    hovered: Option<usize>,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for TrainerScreen {
    fn default() -> Self {
        Self::new()
    }
}

/// The key hints, and a shorter line for a small window.
pub const TRAINER_HINTS: &str =
    "I/Esc close   Arrows choose   Enter train   Click twice or right click train";
pub const TRAINER_HINTS_SHORT: &str = "Esc close   Arrows choose   Enter train";

/// Where entry `i` of the catalogue stands for `ch`: from their perks, kept
/// in line by [`training::refresh`], or from their level if not.
pub fn entry_state(ch: &Character, i: usize, def: &PerkDef) -> PerkState {
    ch.perks.get(i).map_or(
        if ch.level >= def.level {
            PerkState::Trainable
        } else {
            PerkState::Locked(def.level)
        },
        |p| p.state,
    )
}

impl TrainerScreen {
    pub fn new() -> Self {
        Self {
            selected: 0,
            scroll: 0,
            notice: Notice::default(),
            hovered: None,
            cursor: None,
            screen_size: Cell::new((crate::inventory_ui::DESIGN_W, crate::inventory_ui::DESIGN_H)),
        }
    }

    /// The entry selected, by index into the catalogue.
    #[cfg(test)]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The entry the status bar describes: the one under the mouse, else
    /// the one selected.
    pub fn status_target(&self) -> usize {
        self.hovered.unwrap_or(self.selected)
    }

    /// The first entry on show.
    #[cfg(test)]
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    #[cfg(test)]
    pub fn message(&self) -> Option<&str> {
        self.notice.text()
    }

    fn layout(&self) -> TrainerLayout {
        let (w, h) = self.screen_size.get();
        TrainerLayout::new(w, h)
    }

    /// One tick. Trains through [`crate::training::train`], which changes
    /// `ch`'s perks and currency.
    pub fn update(&mut self, ch: &mut Character, input: &ScreenInput, dt: f32) -> TrainerOutcome {
        training::refresh(ch);
        let len = training::catalogue(ch.class).len();
        self.update_len(ch, len, input, dt)
    }

    /// [`Self::update`] for a list `len` long.
    fn update_len(
        &mut self,
        ch: &mut Character,
        len: usize,
        input: &ScreenInput,
        dt: f32,
    ) -> TrainerOutcome {
        let mut out = TrainerOutcome::default();
        self.notice.tick(dt);
        if input.close {
            out.close = true;
            return out;
        }
        let layout = self.layout();
        let visible = layout.list.visible();
        self.selected = self.selected.min(len.saturating_sub(1));
        self.scroll = self.scroll.min(max_scroll(len, visible));
        if self.hovered.is_some_and(|h| h >= len) {
            self.hovered = None;
        }

        if input.up || input.down {
            if input.up {
                self.selected = self.selected.saturating_sub(1);
            }
            if input.down {
                self.selected = (self.selected + 1).min(len.saturating_sub(1));
            }
            self.hovered = None;
            self.scroll = scroll_to_show(self.scroll, self.selected, visible, len);
        }

        // The mouse: hovering picks the status bar's subject; a click picks,
        // a second click or a right click trains.
        let under = input.cursor.and_then(|c| layout.hit(c, self.scroll, len));
        let entry = |hit: Option<TrainerHit>| match hit {
            Some(TrainerHit::Entry(i)) => Some(i),
            _ => None,
        };
        if input.cursor != self.cursor {
            self.hovered = entry(under);
        }
        self.cursor = input.cursor;
        let page = visible.saturating_sub(1).max(1);
        match under {
            Some(TrainerHit::Close) if input.left_click => {
                out.close = true;
                return out;
            }
            Some(TrainerHit::ScrollUp) if input.left_click => {
                self.scroll = self.scroll.saturating_sub(page);
            }
            Some(TrainerHit::ScrollDown) if input.left_click => {
                self.scroll = (self.scroll + page).min(max_scroll(len, visible));
            }
            Some(TrainerHit::Entry(i)) if input.left_click || input.right_click => {
                let again = self.selected == i;
                self.selected = i;
                self.hovered = Some(i);
                if input.right_click || again {
                    self.train(ch, len, &mut out);
                }
            }
            _ => {}
        }

        if input.activate {
            self.train(ch, len, &mut out);
        }
        out
    }

    /// Trains the selected entry and says how it went.
    fn train(&mut self, ch: &mut Character, len: usize, out: &mut TrainerOutcome) {
        let i = self.selected;
        if i >= len {
            self.notice.say(TrainError::Nothing.message());
            return;
        }
        let before = ch.currency;
        match training::train(ch, i) {
            Ok(()) => {
                let paid = before.saturating_sub(ch.currency);
                out.spent += paid;
                out.trained = true;
                let name = training::catalogue(ch.class)
                    .get(i)
                    .map_or("it", |d| d.name);
                self.notice.say(format!("Learned {name} for {paid}"));
            }
            Err(e) => self.notice.say(e.message()),
        }
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, ch: &Character) {
        self.draw_defs(ui, ch, training::catalogue(ch.class));
    }

    /// [`Self::draw`] for the catalogue `defs`.
    fn draw_defs(&self, ui: &mut Ui, ch: &Character, defs: &[PerkDef]) {
        self.screen_size.set(ui.size());
        let l = TrainerLayout::new(ui.width(), ui.height());
        let f = &l.frame;
        let k = f.k();
        f.draw_base(ui);
        let subtitle = format!("Level {} {}", ch.level, ch.class.name());
        let portrait = Portrait::Class(ch.class);
        f.draw_header(ui, portrait, "Trainer", &subtitle, ch.currency);

        let len = defs.len();
        let scroll = self.scroll.min(max_scroll(len, l.list.visible()));
        let plate = l.list.plate;
        let (note, color) = list_note(ch, defs);
        let y = plate.y - HEAD_H * k;
        let heading = format!("{} training", ch.class.name());
        f.draw_heading(
            ui,
            plate.x,
            plate.right(),
            y,
            &heading,
            Some((&note, color)),
        );
        l.list.draw_frame(ui, k, scroll, len);
        if len == 0 {
            let c = plate.center();
            let b = f.body();
            b.draw_centered(ui, c.x, c.y - b.height() / 2.0, FAINT, NOTHING_TO_TEACH);
        }
        for (row_i, r) in l.list.rows.iter().enumerate() {
            let i = scroll + row_i;
            let Some(def) = defs.get(i) else {
                break;
            };
            draw_row(&l, ui, *r, def, entry_state(ch, i, def), ch.currency);
            if i + 1 < len && row_i + 1 < l.list.visible() {
                let y = r.bottom() + (PITCH - ROW) / 2.0 * k;
                ui.rect(r.x, y, r.w, k, CELL_SHADE);
            }
        }

        let target = self.status_target();
        let (text, note) = status(ch, defs, target);
        f.draw_status(ui, text, self.notice.text(), note);
        f.draw_hints(ui, TRAINER_HINTS, TRAINER_HINTS_SHORT);
        let rect_of = |i: usize| (i < len).then(|| l.list.row(scroll, i)).flatten();
        if let Some(r) = rect_of(self.selected) {
            draw_selection(ui, r, k);
        }
        if let Some(r) = self
            .hovered
            .filter(|&h| h != self.selected)
            .and_then(rect_of)
        {
            draw_hover(ui, r, k);
        }
    }
}

/// What an empty list says.
pub const NOTHING_TO_TEACH: &str = "Nothing to teach";

/// The note over the list: how many are ready, else when the next comes,
/// else that all is learned.
fn list_note(ch: &Character, defs: &[PerkDef]) -> (String, Color) {
    let states: Vec<_> = (0..defs.len())
        .map(|i| entry_state(ch, i, &defs[i]))
        .collect();
    let ready = states
        .iter()
        .filter(|&&s| s == PerkState::Trainable)
        .count();
    let next = states
        .iter()
        .filter_map(|s| match s {
            PerkState::Locked(level) => Some(*level),
            _ => None,
        })
        .min();
    match (ready, next) {
        (0, _) if defs.is_empty() => (String::new(), DIM_TEXT),
        (0, Some(level)) => (format!("Next at level {level}"), DIM_TEXT),
        (0, None) => ("All learned".to_string(), DIM_TEXT),
        (n, _) => (format!("{n} ready to train"), GOLD),
    }
}

/// The colours of an entry in each state: its well's frame, then, as the
/// inventory's perk list has them, its name and the line under it.
fn state_colors(state: PerkState) -> (Color, Color, Color) {
    match state {
        PerkState::Trained => (BRONZE, BONE, DIM_TEXT),
        PerkState::Trainable => (GOLD, GOLD, DIM_TEXT),
        PerkState::Locked(_) => (CELL_EDGE, FAINT, FAINT),
    }
}

/// How a perk's sigil is drawn in each state, here and on the character
/// sheet: in its own colours once it can be had, a dim silhouette until
/// the level it needs is reached.
pub(crate) fn sigil_style(state: PerkState) -> Style {
    match state {
        PerkState::Trained | PerkState::Trainable => Style::Full,
        PerkState::Locked(_) => Style::Mono(FAINT),
    }
}

/// A perk's mark with its top-left at (`x`, `y`), `u` screen pixels to
/// each of a sigil's own: its `sigil`, or for a perk the catalogue does not
/// know a plain square the size of half of one, filled once learned.
pub(crate) fn draw_perk_mark(
    ui: &mut Ui,
    sigil: Option<Sigil>,
    state: PerkState,
    x: f32,
    y: f32,
    u: f32,
) {
    if let Some(sigil) = sigil {
        sigils::draw(ui, sigil, x, y, u, sigil_style(state));
        return;
    }
    let (side, off) = (sigils::GRID / 2.0 * u, sigils::GRID / 4.0 * u);
    let (x, y) = (x + off, y + off);
    match state {
        PerkState::Trained => ui.rect(x, y, side, side, BLOOD_BRIGHT),
        PerkState::Trainable => ui.rect_outline(x, y, side, side, u, GOLD),
        PerkState::Locked(_) => ui.rect_outline(x, y, side, side, u, FAINT),
    }
}

/// The state as a row's column says it, and its colour.
fn state_word(state: PerkState) -> (&'static str, Color) {
    match state {
        PerkState::Trained => ("Learned", DIM_TEXT),
        PerkState::Trainable => ("Ready to train", GOLD),
        PerkState::Locked(_) => ("Locked", FAINT),
    }
}

/// One entry: its sigil in a well framed in its state's colour, the name
/// and what it does, the state, the level it needs and the price.
fn draw_row(l: &TrainerLayout, ui: &mut Ui, r: Rect, def: &PerkDef, state: PerkState, held: u64) {
    let f = &l.frame;
    let k = f.k();
    let p = l.row(r);
    let (edge, name_color, line_color) = state_colors(state);
    let w = p.well;
    ui.rect(w.x, w.y, w.w, w.h, CELL_BG);
    ui.rect(w.x, w.y, w.w, 2.0 * k, CELL_SHADE);
    ui.rect(w.x, w.y, 2.0 * k, w.h, CELL_SHADE);
    let pad = (WELL - SIGIL_U * sigils::GRID) / 2.0 * k;
    draw_perk_mark(
        ui,
        Some(def.sigil),
        state,
        w.x + pad,
        w.y + pad,
        SIGIL_U * k,
    );
    ui.rect_outline(w.x, w.y, w.w, w.h, k, edge);
    let (body, small, label) = (f.body(), f.small(), f.label());
    let room = p.text_right - p.text_x;
    body.draw(ui, p.text_x, p.line1, name_color, &body.fit(def.name, room));
    let line = small.fit(def.description, room);
    small.draw(ui, p.text_x, p.line2 + 2.0 * k, line_color, &line);

    let (word, word_color) = state_word(state);
    let word = label.fit(word, STATE_COL * k);
    let mid = p.line1 + (body.height() - label.height()) / 2.0;
    label.draw_right(ui, p.state_right, mid, word_color, &word);
    let level_color = match state {
        PerkState::Locked(_) => FAINT,
        _ => DIM_TEXT,
    };
    let level = body.fit(&format!("Lv {}", def.level), LEVEL_COL * k);
    body.draw_right(ui, p.level_right, p.line1, level_color, &level);
    let price_color = match state {
        PerkState::Trainable if held < def.price => BAD,
        PerkState::Trainable => GOLD,
        _ => FAINT,
    };
    draw_price(ui, body, k, p.price_right, p.line1, def.price, price_color);
    if state == PerkState::Trainable && held < def.price {
        let short = format!("{} short", def.price - held);
        small.draw_right(ui, p.price_right, p.line2 + 2.0 * k, BAD, &short);
    }
}

/// What the status bar says about entry `i` of `defs`, and the note on the
/// right of its detail line: what it costs.
fn status(ch: &Character, defs: &[PerkDef], i: usize) -> (StatusText, Option<(String, Color)>) {
    let Some(def) = defs.get(i) else {
        let detail = format!("{NOTHING_TO_TEACH} a {}", ch.class.name());
        return (("Trainer".to_string(), DIM_TEXT, detail, Vec::new()), None);
    };
    let state = entry_state(ch, i, def);
    let (_, name_color, _) = state_colors(state);
    let (tag, note) = match state {
        PerkState::Trained => (("Learned".to_string(), DIM_TEXT), None),
        PerkState::Trainable => (
            ("Ready to train".to_string(), GOLD),
            Some(cost_note("Costs", def.price, ch.currency)),
        ),
        PerkState::Locked(level) => (
            (format!("Locked until level {level}"), FAINT),
            Some((format!("Costs {}", def.price), DIM_TEXT)),
        ),
    };
    let text = (
        def.name.to_string(),
        name_color,
        def.description.to_string(),
        vec![tag],
    );
    (text, note)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{items::Class, shop_ui::price_width};

    const SIZES: [(u32, u32); 6] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1024, 768),
        (800, 600),
    ];

    fn press(f: impl FnOnce(&mut ScreenInput)) -> ScreenInput {
        let mut i = ScreenInput::default();
        f(&mut i);
        i
    }

    fn click(pos: Vec2, left: bool) -> ScreenInput {
        press(|i| {
            i.cursor = Some(pos);
            i.left_click = left;
            i.right_click = !left;
        })
    }

    /// A catalogue longer than any screen shows at once.
    fn long_catalogue() -> Vec<PerkDef> {
        const NAMES: [&str; 14] = [
            "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
            "Eleven", "Twelve", "Thirteen", "Fourteen",
        ];
        NAMES
            .iter()
            .enumerate()
            .map(|(i, &name)| PerkDef {
                key: "test",
                name,
                description: "A line long enough to need cutting down on a narrow window, \
                              and then some more",
                sigil: Sigil::ThickHide,
                level: 1 + i as u32,
                price: 100 * (i as u64 + 1),
                effects: &[],
                skill: None,
            })
            .collect()
    }

    /// Trains entry `i` with Enter and checks the screen did just what
    /// `training::train` does.
    fn train_and_check(s: &mut TrainerScreen, ch: &mut Character, i: usize) -> TrainerOutcome {
        let mut want = ch.clone();
        training::refresh(&mut want);
        let result = training::train(&mut want, i);
        s.selected = i;
        let out = s.update(ch, &press(|i| i.activate = true), 0.016);
        assert_eq!(*ch, want);
        match result {
            Ok(()) => {
                let def = training::catalogue(ch.class)[i];
                assert_eq!(
                    out,
                    TrainerOutcome {
                        close: false,
                        spent: def.price,
                        trained: true,
                    }
                );
                let said = format!("Learned {} for {}", def.name, def.price);
                assert_eq!(s.message(), Some(said.as_str()));
            }
            Err(e) => {
                assert_eq!(out, TrainerOutcome::default());
                assert_eq!(s.message(), Some(e.message().as_str()));
            }
        }
        out
    }

    #[test]
    fn the_layout_fits_every_size() {
        for (w, h) in SIZES {
            let l = TrainerLayout::new(w, h);
            let f = &l.frame;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&f.panel), "{w}x{h}");
            let hints = f.hints_rect(f.hints(TRAINER_HINTS, TRAINER_HINTS_SHORT));
            let parts = [
                ("close", f.close),
                ("portrait", f.portrait),
                ("purse", f.purse),
                ("status", f.status),
                ("hints", hints),
                ("list", l.list.plate),
            ];
            for (name, r) in parts {
                assert!(f.panel.encloses(&r), "{w}x{h}: {name} outside the panel");
            }
            for (i, (a, ra)) in parts.iter().enumerate() {
                for (b, rb) in &parts[i + 1..] {
                    assert!(!ra.overlaps(rb), "{w}x{h}: {a} on {b}");
                }
            }
            assert!(f.content.encloses(&l.list.plate));
            for r in &l.list.rows {
                assert!(l.list.plate.encloses(r), "{w}x{h}");
            }
            assert!(l.list.visible() >= 7, "{w}x{h}: {}", l.list.visible());
        }
        // Ten at the design size and scaled up from it.
        for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)] {
            assert_eq!(TrainerLayout::new(w, h).list.visible(), 10, "{w}x{h}");
        }
    }

    #[test]
    fn text_fits_its_row() {
        for (w, h) in SIZES {
            let l = TrainerLayout::new(w, h);
            let f = &l.frame;
            let k = f.k();
            let p = l.row(l.list.rows[0]);
            // The columns hold their widest words and numbers.
            assert!(f.label().width("Ready to train") <= STATE_COL * k);
            assert!(f.body().width("Lv 99") <= LEVEL_COL * k);
            assert!(price_width(f.body(), k, 99_999) <= PRICE_COL * k);
            assert!(f.small().width("99999 short") <= PRICE_COL * k);
            // A name of twenty letters, at the least, beside them.
            let room = p.text_right - p.text_x;
            assert!(f.body().width("Twenty letters, near") <= room, "{w}x{h}");
            // The well sits in the row, clear of the words, and holds a
            // sigil at a whole number of pixels with its frame round it.
            assert!(l.list.rows[0].encloses(&p.well), "{w}x{h}");
            assert!(p.text_x >= p.well.right() + 8.0 * k);
            let pad = (p.well.w - SIGIL_U * sigils::GRID * k) / 2.0;
            assert!(pad >= 2.0 * k && pad.fract() == 0.0, "{w}x{h}");
            assert_eq!((SIGIL_U * k).fract(), 0.0);
            // The hints along the bottom.
            let hints = f.hints(TRAINER_HINTS, TRAINER_HINTS_SHORT);
            assert!(f.label().width(hints) <= f.status.w, "{w}x{h}");
            // The two lines of a row stay in it.
            let r = l.list.rows[0];
            assert!(p.line2 + 2.0 * k + f.small().height() <= r.bottom());
            assert!(p.line1 + f.body().height() <= p.line2 + 2.0 * k);
        }
        // In full at the design size.
        let f = TrainerLayout::new(1280, 720).frame;
        assert_eq!(f.hints(TRAINER_HINTS, TRAINER_HINTS_SHORT), TRAINER_HINTS);
    }

    #[test]
    fn every_class_trains_everything_it_is_ready_for() {
        for class in Class::ALL {
            let defs = training::catalogue(class);
            assert!(!defs.is_empty(), "{class:?}");
            for (i, def) in defs.iter().enumerate() {
                // Ready, with the price exactly.
                let mut ch = Character::new("Tester", class);
                ch.level = def.level;
                ch.currency = def.price;
                let mut s = TrainerScreen::new();
                for _ in 0..i {
                    s.update(&mut ch, &press(|i| i.down = true), 0.016);
                }
                assert_eq!(s.selected(), i);
                let out = train_and_check(&mut s, &mut ch, i);
                assert!(out.trained, "{class:?} {}", def.name);
                assert_eq!(ch.currency, 0);
                assert_eq!(ch.perks[i].state, PerkState::Trained);
                // Again: already learned, and nothing changes.
                train_and_check(&mut s, &mut ch, i);
                assert_eq!(s.message(), Some(TrainError::Trained.message().as_str()));
            }
        }
    }

    #[test]
    fn refusals_change_nothing() {
        for class in Class::ALL {
            for (i, def) in training::catalogue(class).iter().enumerate() {
                // A level short.
                if def.level > 1 {
                    let mut ch = Character::new("Tester", class);
                    ch.level = def.level - 1;
                    ch.currency = def.price;
                    let mut s = TrainerScreen::new();
                    train_and_check(&mut s, &mut ch, i);
                    let said = TrainError::Locked(def.level).message();
                    assert_eq!(s.message(), Some(said.as_str()));
                }
                // A coin short.
                if def.price > 0 {
                    let mut ch = Character::new("Tester", class);
                    ch.level = def.level;
                    ch.currency = def.price - 1;
                    let mut s = TrainerScreen::new();
                    train_and_check(&mut s, &mut ch, i);
                    let said = TrainError::CannotAfford.message();
                    assert_eq!(s.message(), Some(said.as_str()));
                }
            }
        }
    }

    #[test]
    fn update_brings_the_perks_in_line() {
        let mut ch = Character::new("Tester", Class::Mage);
        assert!(ch.perks.is_empty());
        let mut s = TrainerScreen::new();
        s.update(&mut ch, &ScreenInput::default(), 0.016);
        assert_eq!(ch.perks.len(), training::catalogue(Class::Mage).len());
    }

    #[test]
    fn the_arrows_choose_and_scroll() {
        let mut ch = Character::new("Tester", Class::Barbarian);
        let mut s = TrainerScreen::new();
        let len = training::catalogue(ch.class).len();
        for _ in 0..len + 3 {
            s.update(&mut ch, &press(|i| i.down = true), 0.016);
        }
        assert_eq!(s.selected(), len - 1);
        for _ in 0..len + 3 {
            s.update(&mut ch, &press(|i| i.up = true), 0.016);
        }
        assert_eq!(s.selected(), 0);
        // Left, right and Space do nothing here.
        for input in [
            press(|i| i.left = true),
            press(|i| i.right = true),
            press(|i| i.pick = true),
        ] {
            s.update(&mut ch, &input, 0.016);
            assert_eq!(s.selected(), 0);
        }

        // A long list scrolls to keep the selection on show, at every size.
        let defs = long_catalogue();
        for (w, h) in SIZES {
            let mut s = TrainerScreen::new();
            s.draw_defs(&mut Ui::new(w, h), &ch, &defs);
            let visible = TrainerLayout::new(w, h).list.visible();
            let mut seen = vec![];
            for _ in 0..defs.len() + 2 {
                seen.push(s.selected());
                s.update_len(&mut ch, defs.len(), &press(|i| i.down = true), 0.016);
                assert!(s.selected() >= s.scroll() && s.selected() < s.scroll() + visible);
            }
            for i in 0..defs.len() {
                assert!(seen.contains(&i), "{w}x{h}: {i}");
            }
            assert_eq!(s.scroll(), defs.len() - visible);
            // The buttons page it.
            let l = TrainerLayout::new(w, h);
            s.update_len(&mut ch, defs.len(), &click(l.list.up.center(), true), 0.016);
            assert!(s.scroll() < defs.len() - visible);
            s.update_len(&mut ch, defs.len(), &click(l.list.up.center(), true), 0.016);
            s.update_len(&mut ch, defs.len(), &click(l.list.up.center(), true), 0.016);
            assert_eq!(s.scroll(), 0);
            s.update_len(
                &mut ch,
                defs.len(),
                &click(l.list.down.center(), true),
                0.016,
            );
            assert!(s.scroll() > 0);
            assert_eq!(s.selected(), defs.len() - 1, "paging leaves the choice");
        }
    }

    #[test]
    fn the_mouse_picks_then_trains() {
        for (w, h) in [(1280, 720), (2560, 1440), (800, 600)] {
            let class = Class::Ranger;
            let defs = training::catalogue(class);
            let mut ch = Character::new("Tester", class);
            ch.level = defs.iter().map(|d| d.level).max().unwrap();
            ch.currency = defs.iter().map(|d| d.price).sum();
            let mut s = TrainerScreen::new();
            s.draw(&mut Ui::new(w, h), &ch);
            let l = TrainerLayout::new(w, h);
            let last = defs.len().min(l.list.visible()) - 1;
            let row = l.list.rows[last].center();
            // Hovering describes, without choosing.
            s.update(&mut ch, &press(|i| i.cursor = Some(row)), 0.016);
            assert_eq!((s.status_target(), s.selected()), (last, 0));
            // A click chooses; a second trains.
            let out = s.update(&mut ch, &click(row, true), 0.016);
            assert_eq!((s.selected(), out.trained), (last, false));
            let out = s.update(&mut ch, &click(row, true), 0.016);
            assert!(out.trained && out.spent == defs[last].price, "{w}x{h}");
            // A right click trains at once.
            let row = l.list.rows[0].center();
            let out = s.update(&mut ch, &click(row, false), 0.016);
            assert_eq!(out.spent, defs[0].price);
            assert_eq!(ch.perks[0].state, PerkState::Trained);
            // The close button and the keys close.
            let close = l.frame.close.center();
            assert!(s.update(&mut ch, &click(close, true), 0.016).close);
            assert!(s.update(&mut ch, &press(|i| i.close = true), 0.016).close);
        }
    }

    #[test]
    fn an_empty_catalogue_draws_and_refuses() {
        let mut ch = Character::new("Tester", Class::Mage);
        ch.currency = 1000;
        for (w, h) in SIZES {
            let mut ui = Ui::new(w, h);
            let s = TrainerScreen::new();
            s.draw_defs(&mut ui, &ch, &[]);
            assert!(ui.quad_count() > 300, "{w}x{h}");
        }
        let ((title, _, detail, tag), note) = status(&ch, &[], 0);
        assert_eq!(title, "Trainer");
        assert!(detail.starts_with(NOTHING_TO_TEACH));
        assert!(tag.is_empty() && note.is_none());
        assert_eq!(list_note(&ch, &[]).0, "");
        let mut s = TrainerScreen::new();
        let before = ch.clone();
        let out = s.update_len(&mut ch, 0, &press(|i| i.activate = true), 0.016);
        assert_eq!(out, TrainerOutcome::default());
        assert_eq!(ch, before);
        assert_eq!(s.message(), Some(TrainError::Nothing.message().as_str()));
    }

    #[test]
    fn the_status_bar_and_notes_say_where_each_entry_stands() {
        let defs = long_catalogue();
        let mut ch = Character::new("Tester", Class::Barbarian);
        ch.level = 5;
        ch.currency = 250;
        // Entry 0 learned, 1 to 4 ready, the rest locked.
        ch.perks = defs
            .iter()
            .enumerate()
            .map(|(i, d)| crate::items::Perk {
                name: d.name.to_string(),
                state: match i {
                    0 => PerkState::Trained,
                    _ if d.level <= ch.level => PerkState::Trainable,
                    _ => PerkState::Locked(d.level),
                },
            })
            .collect();
        let (note, color) = list_note(&ch, &defs);
        assert_eq!((note.as_str(), color), ("4 ready to train", GOLD));
        let ((_, _, detail, tag), note) = status(&ch, &defs, 0);
        assert_eq!(detail, defs[0].description);
        assert_eq!(tag[0].0, "Learned");
        assert_eq!(note, None);
        // Ready and affordable, ready and not, locked.
        let (_, note) = status(&ch, &defs, 1);
        assert_eq!(note, Some(("Costs 200".to_string(), GOLD)));
        let (_, note) = status(&ch, &defs, 3);
        assert_eq!(note, Some(("Costs 400, 150 short".to_string(), BAD)));
        let ((_, color, _, tag), _) = status(&ch, &defs, 9);
        assert_eq!(tag[0].0, "Locked until level 10");
        assert_eq!(color, FAINT);
        // All learned, or none ready yet.
        for p in &mut ch.perks {
            p.state = PerkState::Trained;
        }
        assert_eq!(list_note(&ch, &defs).0, "All learned");
        for (p, d) in ch.perks.iter_mut().zip(&defs) {
            p.state = PerkState::Locked(d.level);
        }
        assert_eq!(list_note(&ch, &defs).0, "Next at level 1");
        // Without perks, the level decides.
        ch.perks.clear();
        assert_eq!(entry_state(&ch, 4, &defs[4]), PerkState::Trainable);
        assert_eq!(entry_state(&ch, 5, &defs[5]), PerkState::Locked(6));
        // Drawn in every state at every size, scrolled and with a message.
        for (w, h) in SIZES {
            let mut s = TrainerScreen::new();
            s.draw_defs(&mut Ui::new(w, h), &ch, &defs);
            for _ in 0..12 {
                s.update_len(&mut ch, defs.len(), &press(|i| i.down = true), 0.016);
            }
            s.notice.say("Not enough coin");
            let mut ui = Ui::new(w, h);
            s.draw_defs(&mut ui, &ch, &defs);
            assert!(ui.quad_count() > 500, "{w}x{h}");
        }
    }

    #[test]
    fn every_class_draws() {
        for class in Class::ALL {
            let mut ch = Character::new("Tester", class);
            ch.level = 3;
            ch.currency = 120;
            training::refresh(&mut ch);
            for (w, h) in SIZES {
                let mut ui = Ui::new(w, h);
                TrainerScreen::new().draw(&mut ui, &ch);
                assert!(ui.quad_count() > 300, "{class:?} {w}x{h}");
            }
        }
    }
}
