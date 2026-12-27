//! The character screen: a full-screen modal over the dimmed 3D view, opened
//! with [`TOGGLE_KEY`]. It says what the character's numbers are, what each
//! is made up of, what bonuses the character has and from where, and what
//! each works on in the kit as it stands ([`crate::sheet`]).
//!
//! Three columns under a short header. On the left every number, under its
//! group's heading; in the middle every bonus, with a mark for where it
//! comes from, in a list that scrolls; on the right all there is to say of
//! the one that is chosen. One thing is chosen at a time, in either list,
//! and what goes with it in the other is lit: the bonuses that feed a
//! number, the numbers a bonus feeds.
//!
//! It is made of the inventory screen's pieces, in its colours and its
//! lettering, and is designed at the same size ([`Layout`]). What goes where
//! is worked out first ([`page`]) and drawn after, so that it is tested
//! without a window; so is the input ([`CharacterScreen::update`] over a
//! [`SheetInput`]).

use std::cell::Cell;

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2};

use crate::{
    hud::{self, Lettering},
    inventory_icons::{self as icons, Style},
    inventory_ui::{
        self, BAD, BONE, BRONZE, BRONZE_DK, CELL_SHADE, DESIGN_H, DESIGN_W, DIM, DIM_TEXT, ENCHANT,
        FAINT, GHOST, GOLD, GOOD, GiftText, LEATHER, Layout, Rect, SELECT, board_panel,
        close_button, draw_glint, leather_plate, mix, portrait, rarity_color, wrap_text,
    },
    items::{Character, Item},
    pixel_art::{self, Inks},
    rest,
    sheet::{Bonus, Gift, Group, Line, Origin, Part, Reach, Sheet, Tone},
    shop_ui::{max_scroll, scroll_to_show},
    sigils, trim,
};

/// Opens and closes the screen. Escape closes it too.
pub const TOGGLE_KEY: KeyCode = KeyCode::KeyC;

/// How many rows of the bonuses a notch of the mouse wheel goes.
const WHEEL_ROWS: f32 = 3.0;

/// What the keys and the mouse do, along the bottom.
const HINTS: &str = "Arrows or mouse look through   Left/right change list   \
                     Wheel scroll bonuses   I inventory   C or Esc close";

/// One tick's input for the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SheetInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// [`TOGGLE_KEY`] or Escape.
    pub close: bool,
    /// The inventory's key: the game puts that screen up in this one's
    /// place.
    pub inventory: bool,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    pub left_click: bool,
    /// Notches the mouse wheel was turned, above 0 towards the top of the
    /// list.
    pub wheel: f32,
}

impl SheetInput {
    pub fn from_input(input: &InputState) -> Self {
        let any = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            up: any(&[KeyCode::ArrowUp, KeyCode::KeyW]),
            down: any(&[KeyCode::ArrowDown, KeyCode::KeyS]),
            left: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
            right: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
            close: any(&[TOGGLE_KEY, KeyCode::Escape]),
            inventory: any(&[inventory_ui::TOGGLE_KEY]),
            cursor: input.cursor_pos(),
            left_click: input.mouse_pressed(MouseButton::Left),
            wheel: input.wheel(),
        }
    }
}

/// What a tick of the screen produced for the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SheetOutcome {
    /// The player closed the screen.
    pub close: bool,
    /// The player asked for the inventory in its place.
    pub inventory: bool,
}

/// What is chosen: an entry of one of the sheet's two lists, by index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Line(usize),
    Bonus(usize),
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The columns at the design size: where each starts and how wide it is.
const NUMBERS_X: f32 = 32.0;
const NUMBERS_W: f32 = 330.0;
const BONUSES_X: f32 = 374.0;
const BONUSES_W: f32 = 380.0;
const DETAIL_X: f32 = 766.0;
const DETAIL_W: f32 = 482.0;
/// The top of the columns' headings, and their plates, at the design size.
const HEADS_Y: f32 = 96.0;
const PLATES_Y: f32 = 120.0;
const PLATES_H: f32 = 528.0;
/// Air inside a list's plate, and inside the detail's, at the design size.
const LIST_PAD: f32 = 8.0;
const DETAIL_PAD: f32 = 14.0;
/// Air at either end of a row, at the design size.
const ROW_PAD: f32 = 8.0;
/// Between two things on one line, at the design size, at the least.
const GAP: f32 = 10.0;

/// A number's row at the design size, at its most and at its least, and the
/// room a group's heading takes over its first.
const NUMBER_MAX: f32 = 24.0;
const NUMBER_MIN: f32 = 18.0;
const GROUP_H: f32 = 22.0;
/// The same in the small lettering, for more numbers than there are.
const NUMBER_MIN_TIGHT: f32 = 10.0;
const GROUP_H_TIGHT: f32 = 14.0;

/// A bonus's row at the design size, and the mark at its left end.
const BONUS_H: f32 = 34.0;
const MARK: f32 = 28.0;
/// The mark beside a bonus's name in the detail, at the design size.
const BIG_MARK: f32 = 40.0;
/// What the scroll mark takes of the bonuses' plate, and how thick it is,
/// at the design size.
const SCROLL_ROOM: f32 = 10.0;
const SCROLL_W: f32 = 3.0;
/// The tick a lit bonus has on the scroll track, at the design size: it
/// stands out to the left of it, or it would be lost on the scroll mark.
const TICK_OUT: f32 = 4.0;
const TICK_H: f32 = 3.0;

/// Where the screen's parts go, for one screen size.
#[derive(Debug, Clone, PartialEq)]
struct SheetLayout {
    /// The inventory screen's layout at the same size: its scale, its
    /// lettering, its panel and its close button.
    kit: Layout,
    portrait: Rect,
    /// The header's words: who the character is at the left, and the trait
    /// and a rest's buff at the right.
    who: Rect,
    gifts: Rect,
    /// The plates of the three columns.
    numbers: Rect,
    bonuses: Rect,
    detail: Rect,
    status: Rect,
}

/// Where the numbers go in their plate.
#[derive(Debug, Clone, PartialEq)]
struct Numbers {
    /// The groups that have a number, with the top of each heading.
    heads: Vec<(Group, f32)>,
    /// Every number's index in the sheet and its row, from the top down.
    rows: Vec<(usize, Rect)>,
    /// What the rows are lettered in.
    lettering: Lettering,
}

impl SheetLayout {
    fn new(w: u32, h: u32) -> Self {
        let kit = Layout::new(w, h);
        let column = |x: f32, w: f32| kit.d(x, PLATES_Y, w, PLATES_H);
        Self {
            portrait: kit.d(32.0, 26.0, 56.0, 56.0),
            who: kit.d(104.0, 28.0, 520.0, 54.0),
            gifts: kit.d(640.0, 28.0, 556.0, 54.0),
            numbers: column(NUMBERS_X, NUMBERS_W),
            bonuses: column(BONUSES_X, BONUSES_W),
            detail: column(DETAIL_X, DETAIL_W),
            status: kit.d(32.0, 660.0, 1216.0, 28.0),
            kit,
        }
    }

    fn k(&self) -> f32 {
        self.kit.k()
    }

    /// Where each of `sheet`'s numbers goes: group by group, the rows as
    /// tall as leaves room for them all.
    fn numbers(&self, sheet: &Sheet) -> Numbers {
        let k = self.k();
        let area = self.numbers.inset(LIST_PAD * k);
        let groups: Vec<Group> = Group::ALL
            .into_iter()
            .filter(|&g| sheet.group(g).next().is_some())
            .collect();
        let pitch = |head: f32| {
            let room = area.h / k - head * groups.len() as f32;
            (room / sheet.lines.len().max(1) as f32).floor()
        };
        let (head, row, lettering) = if pitch(GROUP_H) >= NUMBER_MIN {
            let row = pitch(GROUP_H).min(NUMBER_MAX);
            (GROUP_H, row, self.kit.body())
        } else {
            let row = pitch(GROUP_H_TIGHT).max(NUMBER_MIN_TIGHT).min(NUMBER_MIN);
            (GROUP_H_TIGHT, row, self.kit.small())
        };
        let mut out = Numbers {
            heads: Vec::new(),
            rows: Vec::new(),
            lettering,
        };
        let mut y = area.y;
        for g in groups {
            let lines = sheet.lines.iter().enumerate();
            let mut headed = false;
            for (i, _) in lines.filter(|(_, l)| l.group == g) {
                let top = if headed { y } else { y + head * k };
                let r = Rect::new(area.x, top, area.w, row * k);
                if !area.encloses(&r) {
                    return out;
                }
                if !headed {
                    out.heads.push((g, y));
                    headed = true;
                }
                out.rows.push((i, r));
                y = r.bottom();
            }
        }
        out
    }

    /// How many bonuses show at once.
    fn visible(&self) -> usize {
        let room = self.bonuses.h / self.k() - 2.0 * LIST_PAD;
        (room / BONUS_H).floor().max(1.0) as usize
    }

    /// The row of bonus `i` of `len`, with the list scrolled by `scroll`,
    /// if it is on show.
    fn bonus_row(&self, i: usize, scroll: usize, len: usize) -> Option<Rect> {
        let at = i.checked_sub(scroll).filter(|&at| at < self.visible())?;
        let k = self.k();
        let area = self.bonuses.inset(LIST_PAD * k);
        let y = area.y + at as f32 * BONUS_H * k;
        let r = Rect::new(area.x, y, area.w - SCROLL_ROOM * k, BONUS_H * k);
        (i < len).then_some(r)
    }

    /// The scroll mark's track, down the right of the bonuses.
    fn track(&self) -> Rect {
        let k = self.k();
        let area = self.bonuses.inset(LIST_PAD * k);
        let w = SCROLL_W * k;
        Rect::new(area.right() - w, area.y, w, area.h)
    }

    /// The entry under `pos`, with the bonuses scrolled by `scroll`.
    fn hit(&self, sheet: &Sheet, scroll: usize, pos: Vec2) -> Option<Pick> {
        let line = self
            .numbers(sheet)
            .rows
            .into_iter()
            .find(|(_, r)| r.contains(pos))
            .map(|(i, _)| Pick::Line(i));
        line.or_else(|| {
            let len = sheet.bonuses.len();
            (scroll..len)
                .take(self.visible())
                .find(|&i| {
                    self.bonus_row(i, scroll, len)
                        .is_some_and(|r| r.contains(pos))
                })
                .map(Pick::Bonus)
        })
    }
}

/// Where the arrows take the choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Go {
    Up,
    Down,
    Left,
    Right,
}

/// What `go` leads to from `from`: up and down to the next in the same
/// list, stopping at its ends; left and right to what lies nearest level
/// with it in the other, among what is on show there.
fn moved(l: &SheetLayout, sheet: &Sheet, scroll: usize, from: Pick, go: Go) -> Pick {
    let rows = l.numbers(sheet).rows;
    let len = sheet.bonuses.len();
    let nearest = |to: Vec<(Pick, Rect)>, level: f32| {
        let off = |r: &Rect| (r.center().y - level).abs();
        to.into_iter()
            .min_by(|(_, a), (_, b)| off(a).total_cmp(&off(b)))
            .map_or(from, |(p, _)| p)
    };
    match (from, go) {
        (Pick::Line(i), Go::Up | Go::Down) => {
            let Some(at) = rows.iter().position(|&(j, _)| j == i) else {
                return rows.last().map_or(from, |&(j, _)| Pick::Line(j));
            };
            let to = if go == Go::Up {
                at.saturating_sub(1)
            } else {
                (at + 1).min(rows.len() - 1)
            };
            Pick::Line(rows[to].0)
        }
        (Pick::Bonus(i), Go::Up) => Pick::Bonus(i.saturating_sub(1)),
        (Pick::Bonus(i), Go::Down) => Pick::Bonus((i + 1).min(len.saturating_sub(1))),
        (Pick::Line(i), Go::Right) => {
            let Some((_, r)) = rows.into_iter().find(|&(j, _)| j == i) else {
                return from;
            };
            let shown = (0..len)
                .filter_map(|b| Some((Pick::Bonus(b), l.bonus_row(b, scroll, len)?)))
                .collect();
            nearest(shown, r.center().y)
        }
        (Pick::Bonus(i), Go::Left) => {
            let Some(r) = l.bonus_row(i, scroll, len) else {
                return from;
            };
            let lines = rows.into_iter().map(|(j, r)| (Pick::Line(j), r)).collect();
            nearest(lines, r.center().y)
        }
        (Pick::Line(_), Go::Left) | (Pick::Bonus(_), Go::Right) => from,
    }
}

/// `pick` if `sheet` still has it, else what is nearest to it: the last of
/// its list, or the first of the other if its own is empty. With nothing
/// chosen, the first number. None only of an empty sheet.
fn settled(pick: Option<Pick>, sheet: &Sheet) -> Option<Pick> {
    let first_line = || {
        Group::ALL
            .into_iter()
            .find_map(|g| sheet.lines.iter().position(|l| l.group == g))
            .map(Pick::Line)
    };
    let last = |len: usize| len.checked_sub(1);
    let first_bonus = (!sheet.bonuses.is_empty()).then_some(Pick::Bonus(0));
    match pick {
        None => first_line().or(first_bonus),
        Some(Pick::Line(i)) => last(sheet.lines.len())
            .map(|end| Pick::Line(i.min(end)))
            .or(first_bonus),
        Some(Pick::Bonus(i)) => last(sheet.bonuses.len())
            .map(|end| Pick::Bonus(i.min(end)))
            .or_else(first_line),
    }
}

/// The numbers to light, by index, with `pick` chosen: those a bonus feeds.
fn lit_lines(sheet: &Sheet, pick: Option<Pick>) -> Vec<usize> {
    let Some(Pick::Bonus(b)) = pick else {
        return Vec::new();
    };
    let feeds = sheet.bonuses.get(b).map_or(&[][..], |b| &b.stats);
    let lines = sheet.lines.iter().enumerate();
    lines
        .filter(|(_, l)| feeds.contains(&l.stat))
        .map(|(i, _)| i)
        .collect()
}

/// The bonuses to light, by index and in order, with `pick` chosen: those
/// that are a part of a number.
fn lit_bonuses(sheet: &Sheet, pick: Option<Pick>) -> Vec<usize> {
    let Some(Pick::Line(i)) = pick else {
        return Vec::new();
    };
    let parts = sheet.lines.get(i).map_or(&[][..], |l| &l.parts);
    let mut out: Vec<usize> = parts
        .iter()
        .filter_map(|p| p.bonus)
        .filter(|&b| b < sheet.bonuses.len())
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

// ---------------------------------------------------------------------------
// State and input
// ---------------------------------------------------------------------------

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct CharacterScreen {
    /// What is chosen; none until the first tick, which chooses the first
    /// number.
    pick: Option<Pick>,
    /// The first bonus on show.
    scroll: usize,
    /// The part of a row the wheel has turned and the list not yet gone.
    wheel: f32,
    /// What is under the mouse, while the mouse is the latest thing used.
    hovered: Option<Pick>,
    /// The mouse, not the keyboard, is the latest thing used. Where it
    /// happens to be when the screen opens is not a use of it.
    mouse_used: bool,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for CharacterScreen {
    fn default() -> Self {
        Self {
            pick: None,
            scroll: 0,
            wheel: 0.0,
            hovered: None,
            mouse_used: false,
            cursor: None,
            screen_size: Cell::new((DESIGN_W, DESIGN_H)),
        }
    }
}

impl CharacterScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// What is chosen, by the keys or the mouse.
    pub fn chosen(&self) -> Option<Pick> {
        self.pick
    }

    /// The screen has just been put up: it starts as it would the first
    /// time, whatever the mouse was on when it was last closed.
    pub fn opened(&mut self) {
        *self = Self {
            screen_size: Cell::new(self.screen_size.get()),
            ..Self::default()
        };
    }

    /// One tick of the screen over `sheet`, the character's as they stand.
    pub fn update(&mut self, sheet: &Sheet, input: &SheetInput, dt: f32) -> SheetOutcome {
        // Nothing on the screen moves by itself.
        let _ = dt;
        if input.close || input.inventory {
            return SheetOutcome {
                close: input.close,
                inventory: input.inventory && !input.close,
            };
        }
        let ((w, h), at) = inventory_ui::laid_out(self.screen_size.get(), input.cursor);
        let l = SheetLayout::new(w, h);
        let (len, visible) = (sheet.bonuses.len(), l.visible());
        self.pick = settled(self.pick, sheet);
        self.show_pick(visible, len);

        for (pressed, go) in [
            (input.up, Go::Up),
            (input.down, Go::Down),
            (input.left, Go::Left),
            (input.right, Go::Right),
        ] {
            if let Some(from) = self.pick.filter(|_| pressed) {
                let to = moved(&l, sheet, self.scroll, from, go);
                self.choose(sheet, visible, to);
                // The keyboard takes over from the mouse, wherever that is.
                self.mouse_used = false;
                self.hovered = None;
            }
        }

        // The wheel turns the bonuses under the mouse, and what comes to
        // lie there is chosen; a bonus chosen elsewhere stays on show.
        let turned = self.turn(input.wheel, visible, len);
        if turned && let Some(Pick::Bonus(i)) = self.pick {
            let end = (self.scroll + visible).min(len) - 1;
            self.pick = Some(Pick::Bonus(i.clamp(self.scroll, end)));
        }

        // The mouse: moving it onto a row chooses that row. At rest it
        // leaves the choice to the arrows.
        let under = at.and_then(|c| l.hit(sheet, self.scroll, c));
        // (Coming from nowhere, as when the screen opens, is not moving.)
        let moved = input.cursor != self.cursor && self.cursor.is_some();
        let slid = self.mouse_used && under != self.hovered;
        if input.left_click || turned || moved || slid {
            self.mouse_used = true;
            self.hovered = under;
            if let Some(to) = under {
                self.choose(sheet, visible, to);
            }
        }
        self.cursor = input.cursor;
        let on_close = at.is_some_and(|c| l.kit.close.contains(c));
        SheetOutcome {
            close: input.left_click && on_close,
            inventory: false,
        }
    }

    /// Chooses `to`. Choosing a bonus brings it on show; choosing another
    /// number brings on show the first bonus that feeds it, unless one of
    /// those is there already.
    fn choose(&mut self, sheet: &Sheet, visible: usize, to: Pick) {
        if self.pick == Some(to) {
            return;
        }
        self.pick = Some(to);
        let len = sheet.bonuses.len();
        self.show_pick(visible, len);
        let lit = lit_bonuses(sheet, self.pick);
        let shown = |b: &usize| (self.scroll..self.scroll + visible).contains(b);
        if let Some(&first) = lit.first().filter(|_| !lit.iter().any(shown)) {
            self.scroll = scroll_to_show(self.scroll, first, visible, len);
        }
    }

    /// Keeps the list within its ends, and the bonus chosen on show.
    fn show_pick(&mut self, visible: usize, len: usize) {
        self.scroll = shown_from(self.scroll, self.pick, visible, len);
    }

    /// Scrolls the bonuses by `notches` of the wheel; whether they moved.
    fn turn(&mut self, notches: f32, visible: usize, len: usize) -> bool {
        if notches == 0.0 {
            return false;
        }
        self.wheel -= notches * WHEEL_ROWS;
        let rows = self.wheel.trunc();
        self.wheel -= rows;
        let end = max_scroll(len, visible);
        let to = self.scroll as f32 + rows;
        if to < 0.0 || to > end as f32 {
            // Turned past an end, none of it is kept for the way back.
            self.wheel = 0.0;
        }
        let to = to.clamp(0.0, end as f32) as usize;
        std::mem::replace(&mut self.scroll, to) != to
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, ch: &Character, sheet: &Sheet) {
        self.screen_size.set(ui.size());
        ui.at_least((DESIGN_W, DESIGN_H), |ui| self.draw_whole(ui, ch, sheet));
    }

    /// [`CharacterScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, ch: &Character, sheet: &Sheet) {
        let l = SheetLayout::new(ui.width(), ui.height());
        // The sheet may not be the one of the last tick.
        let pick = settled(self.pick, sheet);
        let scroll = shown_from(self.scroll, pick, l.visible(), sheet.bonuses.len());
        draw_page(ui, &l, ch, sheet, &page(&l, ch, sheet, pick, scroll));
    }
}

/// The first bonus on show in a list `len` long with `visible` rows, moved
/// from `scroll` as little as keeps it within its ends and `pick` in it.
fn shown_from(scroll: usize, pick: Option<Pick>, visible: usize, len: usize) -> usize {
    match pick {
        Some(Pick::Bonus(i)) => scroll_to_show(scroll, i, visible, len),
        _ => scroll.min(max_scroll(len, visible)),
    }
}

// ---------------------------------------------------------------------------
// What goes where
// ---------------------------------------------------------------------------

/// The colour of what comes from `origin`.
fn origin_color(origin: Origin) -> Color {
    match origin {
        Origin::Rule => DIM_TEXT,
        Origin::Class | Origin::Level | Origin::Perk => BONE,
        Origin::Attribute(_) | Origin::Passive | Origin::Trait => GOLD,
        Origin::Gear(rarity) => rarity_color(rarity),
        // As an item's card writes one.
        Origin::Modifier => GOOD,
        Origin::Enchant => ENCHANT,
        Origin::Rest(kind) => hud::rest_color(kind),
    }
}

/// The colour of a figure, `plain` if it is neither for the better nor for
/// the worse.
fn tone_color(tone: Tone, plain: Color) -> Color {
    match tone {
        Tone::Plain => plain,
        Tone::Good => GOOD,
        Tone::Bad => BAD,
    }
}

/// The colour a number is told in: a rest's own while one has raised it.
fn value_color(line: &Line) -> Color {
    match line.rested {
        Some(kind) => hud::rest_color(kind),
        None => tone_color(line.tone, BONE),
    }
}

/// `color` sunk into the leather, for what does not count.
fn dimmed(color: Color) -> Color {
    mix(color, LEATHER, 0.5)
}

/// `text` with its top-left at (`x`, `y`).
fn word(lettering: Lettering, color: Color, x: f32, y: f32, text: impl Into<String>) -> GiftText {
    let text = text.into();
    GiftText {
        rect: Rect::new(x, y, lettering.width(&text), lettering.height()),
        text,
        lettering,
        color,
    }
}

/// As [`word`], ending at `right`.
fn word_right(
    lettering: Lettering,
    color: Color,
    right: f32,
    y: f32,
    text: impl Into<String>,
) -> GiftText {
    let mut w = word(lettering, color, right, y, text);
    w.rect.x -= w.rect.w;
    w
}

/// Height of a capital in `lt`: the rows of the font under it are for
/// tails, which capitals have none of.
fn capital(lt: Lettering) -> f32 {
    lt.height() * 7.0 / 9.0
}

/// The top of a line in `lt` whose capitals stand in the middle of `r`.
fn middle(lt: Lettering, r: Rect) -> f32 {
    (r.y + (r.h - capital(lt)) / 2.0).floor()
}

/// The first of `lts` that `text` fits `room` in, else the last with the
/// text cut to fit.
fn best(lts: &[Lettering], text: &str, room: f32) -> (Lettering, String) {
    let fits = lts.iter().find(|lt| lt.width(text) <= room);
    let lt = *fits.unwrap_or(&lts[lts.len() - 1]);
    (lt, lt.fit(text, room))
}

/// Everything on the screen but what fills it: every word placed, and where
/// the marks and the rules go.
#[derive(Debug, Clone, PartialEq)]
struct Page {
    header: Vec<GiftText>,
    /// The headings of the columns, over their plates.
    titles: Vec<GiftText>,
    /// The groups' headings in the numbers' plate, and the rule that runs
    /// on from each.
    heads: Vec<(GiftText, Rect)>,
    numbers: Vec<Row>,
    bonuses: Vec<Row>,
    /// What the numbers' and the bonuses' plates say when they are empty.
    empty: Vec<GiftText>,
    /// The part of the scroll track on show, and the bonuses lit, down the
    /// track, if there is more than shows.
    scroll: Option<(Rect, Vec<Rect>)>,
    detail: Detail,
    hints: GiftText,
}

/// One entry of a list.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    /// Its index in the sheet.
    index: usize,
    rect: Rect,
    /// Where a bonus's mark goes.
    mark: Option<Rect>,
    texts: Vec<GiftText>,
    chosen: bool,
    /// Whether it goes with what is chosen in the other list.
    lit: bool,
}

/// The right column: all there is to say of what is chosen.
#[derive(Debug, Clone, Default, PartialEq)]
struct Detail {
    mark: Option<Rect>,
    texts: Vec<GiftText>,
    rules: Vec<Rect>,
    /// How many entries of its lists there was no room for.
    cut: usize,
}

/// Lays the whole screen out, with `pick` chosen and the bonuses scrolled
/// by `scroll`.
fn page(l: &SheetLayout, ch: &Character, sheet: &Sheet, pick: Option<Pick>, scroll: usize) -> Page {
    let k = l.k();
    let kit = &l.kit;
    let len = sheet.bonuses.len();
    let numbers = l.numbers(sheet);
    let lit = lit_lines(sheet, pick);
    let number_rows = numbers.rows.iter().map(|&(i, r)| Row {
        index: i,
        rect: r,
        mark: None,
        texts: number_texts(l, &sheet.lines[i], r, numbers.lettering),
        chosen: pick == Some(Pick::Line(i)),
        lit: lit.contains(&i),
    });
    let lit = lit_bonuses(sheet, pick);
    let bonus_rows = sheet.bonuses.iter().enumerate().filter_map(|(i, b)| {
        let r = l.bonus_row(i, scroll, len)?;
        let mark = Rect::new(r.x + 4.0 * k, r.y + 3.0 * k, MARK * k, MARK * k);
        Some(Row {
            index: i,
            rect: r,
            mark: Some(mark),
            texts: bonus_texts(l, b, r, mark),
            chosen: pick == Some(Pick::Bonus(i)),
            lit: lit.contains(&i),
        })
    });

    let label = kit.label();
    let inner = l.numbers.inset(LIST_PAD * k);
    let heads = numbers.heads.iter().map(|&(g, y)| {
        let text = word(label, GOLD, inner.x + 2.0 * k, y + 8.0 * k, g.name());
        // In the small lettering there is less over it.
        let text = if numbers.lettering == kit.body() {
            text
        } else {
            word(label, GOLD, text.rect.x, y + 4.0 * k, g.name())
        };
        let x = text.rect.right() + 8.0 * k;
        let rule = Rect::new(
            x,
            text.rect.y + 3.0 * k,
            inner.right() - 2.0 * k - x,
            1.0 * k,
        );
        (text, rule)
    });

    let quiet = |plate: Rect, text: &str| {
        let lt = kit.body();
        let text = lt.fit(text, plate.w - 2.0 * DETAIL_PAD * k);
        let x = (plate.center().x - lt.width(&text) / 2.0).floor();
        word(lt, FAINT, x, middle(lt, plate), text)
    };
    let mut empty = Vec::new();
    if sheet.lines.is_empty() {
        empty.push(quiet(l.numbers, "No numbers"));
    }
    if sheet.bonuses.is_empty() {
        empty.push(quiet(l.bonuses, "No bonuses yet"));
    }

    let title = kit.title();
    let y = kit.p(0.0, HEADS_Y).y;
    let mut titles = vec![
        word(title, GOLD, l.numbers.x, y, "Numbers"),
        word(title, GOLD, l.bonuses.x, y, "Bonuses"),
        word(title, GOLD, l.detail.x, y, "In detail"),
    ];
    if len > 0 {
        let idle = sheet.bonuses.iter().filter(|b| b.idle.is_some()).count();
        let count = match idle {
            0 => format!("{len} in all"),
            _ => format!("{len} in all, {idle} idle"),
        };
        titles.push(word_right(
            label,
            DIM_TEXT,
            l.bonuses.right() - 8.0 * k,
            y + 5.0 * k,
            count,
        ));
    }

    let detail = match pick {
        Some(Pick::Line(i)) => sheet.lines.get(i).map(|line| line_detail(l, line)),
        Some(Pick::Bonus(i)) => sheet.bonuses.get(i).map(|b| bonus_detail(l, sheet, b)),
        None => None,
    };
    let hints = label.fit(HINTS, l.status.w - 24.0 * k);
    Page {
        header: header_texts(l, ch),
        titles,
        heads: heads.collect(),
        numbers: number_rows.collect(),
        bonuses: bonus_rows.collect(),
        empty,
        scroll: scroll_mark(l, scroll, len, &lit),
        detail: detail.unwrap_or_default(),
        hints: word(
            label,
            DIM_TEXT,
            l.status.x + 12.0 * k,
            middle(label, l.status),
            hints,
        ),
    }
}

/// The name, the level and class; and at the right the run's trait and the
/// rest's buff that counts, if there are any.
fn header_texts(l: &SheetLayout, ch: &Character) -> Vec<GiftText> {
    let k = l.k();
    let (title, body, label) = (l.kit.title(), l.kit.body(), l.kit.label());
    let (who, gifts) = (l.who, l.gifts);
    let (y1, y2) = (who.y + 4.0 * k, who.y + 32.0 * k);
    let level = format!("Level {} {}", ch.level, ch.class.name());
    let mut out = vec![
        word(title, BONE, who.x, y1, title.fit(&ch.name, who.w)),
        word(body, GOLD, who.x, y2, body.fit(&level, who.w)),
    ];
    if let Some(t) = ch.run_trait {
        let text = body.fit(&format!("Trait: {}", t.name()), gifts.w);
        out.push(word_right(body, DIM_TEXT, gifts.right(), y1, text));
    }
    if let Some((kind, left)) = ch.rests.buff() {
        // From the right: how long it lasts, its share, its name.
        let def = kind.def();
        let y = y2 + 5.0 * k;
        let mut right = gifts.right();
        for (text, color) in [
            (format!("{} left", hud::rest_time(left)), BONE),
            (format!("+{}% attributes", def.percent), DIM_TEXT),
            (def.buff.to_string(), hud::rest_color(kind)),
        ] {
            let text = word_right(label, color, right, y, text);
            right = text.rect.x - 12.0 * k;
            out.push(text);
        }
    }
    out
}

/// A number's row: its label, and at the right its value, with the note
/// after that if there is room for all of it. The detail has it anyway.
fn number_texts(l: &SheetLayout, line: &Line, r: Rect, lt: Lettering) -> Vec<GiftText> {
    let k = l.k();
    let small = l.kit.small();
    let (x, right) = (r.x + ROW_PAD * k, r.right() - ROW_PAD * k);
    let (room, gap) = (right - x, GAP * k);
    let (vlt, value) = best(&[lt, small], &line.value, room * 0.6);
    let value_w = vlt.width(&value);
    let label = lt.fit(&line.label, room - value_w - gap);
    let label_w = lt.width(&label);
    let spare = room - value_w - label_w - 2.0 * gap;
    let note = line.note.as_ref().filter(|n| small.width(n) <= spare);
    let mut value_right = right;
    let mut out = vec![word(lt, GOLD, x, middle(lt, r), label)];
    if let Some(note) = note {
        let note = word_right(small, DIM_TEXT, right, middle(small, r), note.as_str());
        value_right = note.rect.x - gap;
        out.push(note);
    }
    let y = middle(vlt, r);
    out.push(word_right(vlt, value_color(line), value_right, y, value));
    out
}

/// A bonus's row: its name, "Idle" at the right if it counts for nothing
/// now, and where it comes from under the name.
fn bonus_texts(l: &SheetLayout, bonus: &Bonus, r: Rect, mark: Rect) -> Vec<GiftText> {
    let k = l.k();
    let (body, small, label) = (l.kit.body(), l.kit.small(), l.kit.label());
    let idle = bonus.idle.is_some();
    let ink = |c: Color| if idle { dimmed(c) } else { c };
    let x = mark.right() + 8.0 * k;
    let right = r.right() - ROW_PAD * k;
    let mut out = Vec::new();
    let mut name_right = right;
    if idle {
        let tag = word_right(label, mix(BAD, LEATHER, 0.25), right, r.y + 7.0 * k, "Idle");
        name_right = tag.rect.x - GAP * k;
        out.push(tag);
    }
    let name = body.fit(&bonus.name, name_right - x);
    let color = ink(origin_color(bonus.origin));
    out.push(word(body, color, x, r.y + 3.0 * k, name));
    let from = small.fit(&bonus.from, right - x);
    out.push(word(small, ink(DIM_TEXT), x, r.y + 23.0 * k, from));
    out
}

/// The scroll mark for a list `len` long scrolled by `scroll`: the part of
/// the track on show, and a tick for each of the `lit` bonuses. None while
/// they all show.
fn scroll_mark(
    l: &SheetLayout,
    scroll: usize,
    len: usize,
    lit: &[usize],
) -> Option<(Rect, Vec<Rect>)> {
    let visible = l.visible();
    if len <= visible {
        return None;
    }
    let (t, k) = (l.track(), l.k());
    let down = |i: usize| t.y + (t.h * i as f32 / len as f32).round();
    let top = down(scroll);
    let h = down((scroll + visible).min(len)) - top;
    let ticks = lit.iter().map(|&i| {
        let mid = (down(i) + down(i + 1)) / 2.0;
        let h = TICK_H * k;
        let y = (mid - h / 2.0).round().clamp(t.y, t.bottom() - h);
        Rect::new(t.x - TICK_OUT * k, y, t.w + TICK_OUT * k, h)
    });
    Some((Rect::new(t.x, top, t.w, h), ticks.collect()))
}

// ---------------------------------------------------------------------------
// The detail
// ---------------------------------------------------------------------------

/// How a list in the detail is set: in the lines' own lettering, or packed
/// in the small one when the rest would not fit otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Set {
    Roomy,
    Tight,
}

/// How the first list and the one under it are set, in the order tried.
const SETS: [(Set, Set); 3] = [
    (Set::Roomy, Set::Roomy),
    (Set::Roomy, Set::Tight),
    (Set::Tight, Set::Tight),
];

impl Set {
    fn lettering(self, l: &SheetLayout) -> Lettering {
        match self {
            Set::Roomy => l.kit.body(),
            Set::Tight => l.kit.small(),
        }
    }

    /// This, or the small lettering unless `fits` says that every row of the
    /// list does as it is: a list is lettered in one way all down.
    fn unless(self, fits: bool) -> Self {
        if fits { self } else { Set::Tight }
    }

    /// From the top of one line to the next, at the design size.
    fn step(self) -> f32 {
        match self {
            Set::Roomy => 21.0,
            Set::Tight => 13.0,
        }
    }
}

/// One entry of a list in the detail: its words, placed from a top left of
/// (0, 0), and how tall it is.
#[derive(Debug, Clone, Default)]
struct Block {
    texts: Vec<GiftText>,
    h: f32,
}

/// A list in the detail, under its heading.
struct Section {
    heading: &'static str,
    items: Vec<Block>,
}

/// A section's heading at the design size: the air over it, and all of what
/// it takes, down to the first entry.
const SECTION_AIR: f32 = 10.0;
const SECTION_H: f32 = 36.0;
/// The line that says how many more there are, at the design size.
const MORE_H: f32 = 13.0;
/// How many lines one of a bonus's gifts may run to.
const GIFT_LINES: usize = 3;

impl Section {
    fn height(&self, k: f32) -> f32 {
        SECTION_H * k + self.items.iter().map(|b| b.h).sum::<f32>()
    }

    /// The least it can be cut down to: the heading, one entry, and how
    /// many more there are.
    fn least(&self, k: f32) -> f32 {
        let first = self.items.first().map_or(0.0, |b| b.h);
        self.height(k).min((SECTION_H + MORE_H) * k + first)
    }
}

/// The detail being written, from the top down.
struct Pen<'a> {
    l: &'a SheetLayout,
    area: Rect,
    y: f32,
    out: Detail,
}

impl<'a> Pen<'a> {
    fn new(l: &'a SheetLayout) -> Self {
        let area = l.detail.inset(DETAIL_PAD * l.k());
        Self {
            l,
            area,
            y: area.y,
            out: Detail::default(),
        }
    }

    /// `text` broken into lines at the pen, from `x` to the right edge, in
    /// the first of `ways` (a lettering and the step between its lines, at
    /// the design size) it takes no more than `most` lines in, else in the
    /// last and cut.
    fn paragraph(
        &mut self,
        x: f32,
        ways: &[(Lettering, f32)],
        most: usize,
        color: Color,
        text: &str,
    ) {
        let room = self.area.right() - x;
        let end = ways.len() - 1;
        for (i, &(lt, step)) in ways.iter().enumerate() {
            let whole = i < end;
            let lines = wrap_text(lt, text, room, if whole { most + 1 } else { most });
            if whole && lines.len() > most {
                continue;
            }
            for line in lines {
                self.out.texts.push(word(lt, color, x, self.y, line));
                self.y += step * self.l.k();
            }
            return;
        }
    }

    /// A thin line across, under what is written so far.
    fn rule(&mut self, over: f32, under: f32) {
        let k = self.l.k();
        self.y += over * k;
        let r = Rect::new(self.area.x, self.y, self.area.w, k);
        self.out.rules.push(r);
        self.y += (1.0 + under) * k;
    }

    /// The lists `of` gives for each of [`SETS`], in the first way that
    /// leaves room for all of them, down to the bottom of the column. If
    /// none does, the last, each list cut where its room ends with a line on
    /// how many more there are.
    fn sections(&mut self, of: impl Fn(Set, Set) -> Vec<Section>) {
        let k = self.l.k();
        let room = self.area.bottom() - self.y;
        let filled = |(a, b): (Set, Set)| {
            let mut s = of(a, b);
            s.retain(|s| !s.items.is_empty());
            s
        };
        let fits = |s: &Vec<Section>| s.iter().map(|s| s.height(k)).sum::<f32>() <= room;
        let last = SETS[SETS.len() - 1];
        let all = SETS.into_iter().map(filled).find(fits);
        let sections = all.unwrap_or_else(|| filled(last));
        for (i, s) in sections.iter().enumerate() {
            // What the lists under this one are kept: their share, or as
            // much of it as they need.
            let left = self.area.bottom() - self.y;
            let under = &sections[i + 1..];
            let share = left / (under.len() + 1) as f32;
            let kept: f32 = under
                .iter()
                .map(|s| s.height(k).min(share.max(s.least(k))))
                .sum();
            self.section(s, left - kept);
        }
    }

    /// `section` in `room` pixels from the pen down.
    fn section(&mut self, section: &Section, room: f32) {
        let k = self.l.k();
        let body = self.l.kit.body();
        let whole = section.height(k) <= room;
        let end = self.y + room;
        let more = if whole { 0.0 } else { MORE_H * k };
        if room < SECTION_H * k + more {
            self.out.cut += section.items.len();
            return;
        }
        let y = self.y + SECTION_AIR * k;
        let text = word(body, GOLD, self.area.x, y, section.heading);
        self.out.texts.push(text);
        let rule = Rect::new(self.area.x, y + 19.0 * k, self.area.w, k);
        self.out.rules.push(rule);
        self.y += SECTION_H * k;
        let mut placed = 0;
        for block in &section.items {
            if self.y + block.h + more > end {
                break;
            }
            for t in &block.texts {
                let mut t = t.clone();
                t.rect.x += self.area.x;
                t.rect.y += self.y;
                self.out.texts.push(t);
            }
            self.y += block.h;
            placed += 1;
        }
        let left = section.items.len() - placed;
        if left > 0 {
            let text = format!("and {left} more");
            let small = self.l.kit.small();
            self.out
                .texts
                .push(word(small, DIM_TEXT, self.area.x, self.y, text));
            self.y += MORE_H * k;
            self.out.cut += left;
        }
    }
}

/// What a number is made up of, as a section `w` wide: small all down if
/// any of it has to be.
fn made_up_of(l: &SheetLayout, w: f32, set: Set, parts: &[Part]) -> Section {
    let lt = set.lettering(l);
    let fits = |p: &Part| lt.width(&p.name) + GAP * l.k() + lt.width(&p.amount) <= w;
    let set = set.unless(parts.iter().all(fits));
    Section {
        heading: "Made up of",
        items: parts.iter().map(|p| part_block(l, w, set, p)).collect(),
    }
}

/// A part of a number: what it comes from, and what it adds at the right.
fn part_block(l: &SheetLayout, w: f32, set: Set, part: &Part) -> Block {
    let k = l.k();
    let lt = set.lettering(l);
    let gap = GAP * k;
    // An amount too long for the row leaves the name a part of it.
    let name_w = lt.width(&part.name).min(w * 0.4);
    let amount = lt.fit(&part.amount, w - gap - name_w);
    let name = lt.fit(&part.name, w - gap - lt.width(&amount));
    let color = tone_color(part.tone, BONE);
    Block {
        texts: vec![
            word(lt, origin_color(part.origin), 0.0, 0.0, name),
            word_right(lt, color, w, 0.0, amount),
        ],
        h: set.step() * k,
    }
}

/// What something works on, and what it does to it: at the right if there
/// is room beside it, else on the lines under it.
fn reach_block(l: &SheetLayout, w: f32, set: Set, reach: &Reach) -> Block {
    let k = l.k();
    let (lt, small) = (set.lettering(l), l.kit.small());
    let row = Rect::new(0.0, 0.0, w, capital(lt));
    let what = lt.fit(&reach.what, w);
    let beside = w - lt.width(&what) - 2.0 * GAP * k;
    let color = tone_color(reach.tone, DIM_TEXT);
    let mut texts = vec![word(lt, BONE, 0.0, 0.0, what)];
    let mut h = set.step() * k;
    if small.width(&reach.effect) <= beside {
        let y = middle(small, row);
        texts.push(word_right(small, color, w, y, reach.effect.as_str()));
    } else {
        let x = 12.0 * k;
        let step = Set::Tight.step() * k;
        let mut y = h;
        for line in wrap_text(small, &reach.effect, w - x, 3) {
            texts.push(word(small, color, x, y, line));
            y += step;
        }
        h = y + 2.0 * k;
    }
    Block { texts, h }
}

/// `text` broken into lines `w` wide, at most `most` of them.
fn words_block(l: &SheetLayout, w: f32, set: Set, color: Color, text: &str, most: usize) -> Block {
    let k = l.k();
    let lt = set.lettering(l);
    let step = set.step() * k;
    let lines = wrap_text(lt, text, w, most);
    let h = lines.len() as f32 * step;
    let place = |(i, line): (usize, String)| word(lt, color, 0.0, i as f32 * step, line);
    Block {
        texts: lines.into_iter().enumerate().map(place).collect(),
        h,
    }
}

/// What a number or a bonus works on, as a section `w` wide: small all down
/// if the name of any of it has to be.
fn reaches(l: &SheetLayout, w: f32, set: Set, reaches: &[Reach]) -> Section {
    let lt = set.lettering(l);
    let set = set.unless(reaches.iter().all(|r| lt.width(&r.what) <= w));
    Section {
        heading: "Works on",
        items: reaches.iter().map(|r| reach_block(l, w, set, r)).collect(),
    }
}

/// All there is to say of a number: its name and value, what it is, what it
/// is made up of and what it works on.
fn line_detail(l: &SheetLayout, line: &Line) -> Detail {
    let k = l.k();
    let (big, body, small, label) = (l.kit.big(), l.kit.body(), l.kit.small(), l.kit.label());
    let mut pen = Pen::new(l);
    let area = pen.area;
    let row = Rect::new(area.x, area.y, area.w, capital(big));
    let lts = [big, body, small];
    let (vlt, value) = best(&lts, &line.value, area.w * 0.6);
    let room = area.w - vlt.width(&value) - 2.0 * GAP * k;
    let (nlt, name) = best(&lts, &line.label, room);
    let y = middle(vlt, row);
    let value = word_right(vlt, value_color(line), area.right(), y, value);
    let name = word(nlt, GOLD, area.x, middle(nlt, row), name);
    pen.out.texts.extend([name, value]);
    // Under them, small: which kind of number it is, and the value's note.
    let y = area.y + 29.0 * k;
    let group = word(label, DIM_TEXT, area.x, y, line.group.name());
    let room = area.w - group.rect.w - 2.0 * GAP * k;
    pen.out.texts.push(group);
    if let Some(note) = &line.note {
        let (lt, note) = best(&[label, small], note, room);
        let note = word_right(lt, DIM_TEXT, area.right(), y, note);
        pen.out.texts.push(note);
    }
    pen.y = area.y + 38.0 * k;
    pen.rule(5.0, 9.0);
    pen.paragraph(area.x, &[(body, 21.0), (small, 13.0)], 3, BONE, &line.what);
    pen.sections(|first, second| {
        vec![
            made_up_of(l, area.w, first, &line.parts),
            reaches(l, area.w, second, &line.reaches),
        ]
    });
    pen.out
}

/// All there is to say of a bonus: its mark, its name and where it comes
/// from, why it is idle if it is, what it gives, the numbers it feeds that
/// are not among what it works on, and what it works on.
fn bonus_detail(l: &SheetLayout, sheet: &Sheet, bonus: &Bonus) -> Detail {
    let k = l.k();
    let (big, body, small, label) = (l.kit.big(), l.kit.body(), l.kit.small(), l.kit.label());
    let mut pen = Pen::new(l);
    let area = pen.area;
    let side = BIG_MARK * k;
    pen.out.mark = Some(Rect::new(area.x, area.y, side, side));
    let x = area.x + side + 12.0 * k;
    let room = area.right() - x;
    let color = origin_color(bonus.origin);
    if big.width(&bonus.name) <= room {
        pen.out
            .texts
            .push(word(big, color, x, area.y, &*bonus.name));
        pen.y = area.y + 28.0 * k;
    } else {
        pen.paragraph(x, &[(body, 20.0), (small, 13.0)], 2, color, &bonus.name);
        pen.y += 2.0 * k;
    }
    pen.paragraph(x, &[(label, 13.0), (small, 13.0)], 2, DIM_TEXT, &bonus.from);
    pen.y = pen.y.max(area.y + side) - 2.0 * k;
    pen.rule(5.0, 9.0);
    if let Some(why) = &bonus.idle {
        let why = format!("Idle: {why}");
        pen.paragraph(area.x, &[(body, 21.0), (small, 13.0)], 2, BAD, &why);
    }
    // The heading's own air is enough under the rule.
    pen.y -= if bonus.idle.is_none() { 6.0 * k } else { 0.0 };

    let labels: Vec<&str> = bonus
        .stats
        .iter()
        .filter_map(|&s| sheet.line(s))
        .map(|line| line.label.as_str())
        // Those it works on are named there, with what it does to them.
        .filter(|&label| bonus.reaches.iter().all(|r| r.what != label))
        .collect();
    let feeds = labels.join(", ");
    pen.sections(|first, second| {
        let lt = first.lettering(l);
        let whole = |g: &Gift| wrap_text(lt, &g.text, area.w, GIFT_LINES + 1).len() <= GIFT_LINES;
        let set = first.unless(bonus.gives.iter().all(whole));
        let gives = bonus.gives.iter().map(|g| {
            let color = tone_color(g.tone, BONE);
            let color = if g.live { color } else { dimmed(color) };
            words_block(l, area.w, set, color, &g.text, GIFT_LINES)
        });
        let feeds = (!feeds.is_empty()).then(|| words_block(l, area.w, first, BONE, &feeds, 4));
        vec![
            Section {
                heading: "Gives",
                items: gives.collect(),
            },
            Section {
                heading: "Feeds",
                items: feeds.into_iter().collect(),
            },
            reaches(l, area.w, second, &bonus.reaches),
        ]
    });
    pen.out
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

fn draw_texts(ui: &mut Ui, texts: &[GiftText]) {
    for t in texts {
        t.lettering.draw(ui, t.rect.x, t.rect.y, t.color, &t.text);
    }
}

fn fill(ui: &mut Ui, r: Rect, color: Color) {
    ui.rect(r.x, r.y, r.w, r.h, color);
}

fn draw_page(ui: &mut Ui, l: &SheetLayout, ch: &Character, sheet: &Sheet, page: &Page) {
    let k = l.k();
    ui.fade_to_black(DIM);
    board_panel(ui, l.kit.panel, k);
    portrait(ui, l.portrait, k, |ui| {
        let u = 3.0 * k;
        let at = l.portrait.center() - Vec2::splat(icons::EMBLEM_GRID * u / 2.0);
        icons::draw_emblem(ui, ch.class, at.x, at.y, u, Color::WHITE);
    });
    draw_texts(ui, &page.header);
    draw_texts(ui, &page.titles);
    for plate in [l.numbers, l.bonuses, l.detail, l.status] {
        leather_plate(ui, plate, k);
    }
    draw_texts(ui, &page.empty);
    draw_texts(ui, std::slice::from_ref(&page.hints));

    for (text, rule) in &page.heads {
        draw_texts(ui, std::slice::from_ref(text));
        fill(ui, *rule, BRONZE_DK);
    }
    for row in page.numbers.iter().chain(&page.bonuses) {
        draw_ground(ui, row, k);
    }
    for row in &page.numbers {
        draw_texts(ui, &row.texts);
    }
    for row in &page.bonuses {
        if let (Some(mark), Some(bonus)) = (row.mark, sheet.bonuses.get(row.index)) {
            draw_mark(ui, k, mark, ch, bonus);
        }
        draw_texts(ui, &row.texts);
    }
    if let Some((shown, ticks)) = &page.scroll {
        fill(ui, l.track(), CELL_SHADE);
        fill(ui, *shown, BRONZE);
        for &tick in ticks {
            fill(ui, tick, SELECT);
        }
    }

    for &rule in &page.detail.rules {
        fill(ui, rule, BRONZE_DK);
    }
    if let Some(mark) = page.detail.mark {
        let chosen = page.bonuses.iter().find(|r| r.chosen);
        if let Some(bonus) = chosen.and_then(|r| sheet.bonuses.get(r.index)) {
            draw_mark(ui, k, mark, ch, bonus);
        }
    }
    draw_texts(ui, &page.detail.texts);
    // Last of the lists, so that no neighbour's ground lies over it.
    let mut rows = page.numbers.iter().chain(&page.bonuses);
    if let Some(row) = rows.find(|r| r.chosen) {
        trim::chosen(ui, row.rect, k, SELECT);
    }
    close_button(ui, l.kit.close, k);
}

/// What lies under a row: a wash of brass and a lit edge at its left if it
/// goes with what is chosen, a fainter wash under what is itself chosen.
fn draw_ground(ui: &mut Ui, row: &Row, k: f32) {
    let r = row.rect;
    if row.lit {
        fill(ui, r, GOLD.with_alpha(0.08));
        fill(ui, Rect::new(r.x, r.y + k, 3.0 * k, r.h - 2.0 * k), GOLD);
    } else if row.chosen {
        fill(ui, r, GOLD.with_alpha(0.07));
    }
}

/// The piece `ch` wears that `bonus` is, if it is one.
fn worn_piece<'a>(ch: &'a Character, bonus: &Bonus) -> Option<&'a Item> {
    ch.inventory.equipped(bonus.slot?)
}

/// The mark of where `bonus` comes from, in `r`: its sigil; the picture of
/// the piece worn; an enchant's glint; a rest's own picture; or else a
/// lozenge in the colour of its origin. A dim shape of it if it is idle.
fn draw_mark(ui: &mut Ui, k: f32, r: Rect, ch: &Character, bonus: &Bonus) {
    let idle = bonus.idle.is_some();
    let style = if idle {
        Style::Mono(GHOST)
    } else {
        Style::Full
    };
    if let Some(sigil) = bonus.sigil {
        sigils::draw(ui, sigil, r.x, r.y, r.w / sigils::GRID, style);
        return;
    }
    if let Some(item) = worn_piece(ch, bonus) {
        let accent = rarity_color(item.rarity);
        let u = r.w / icons::GRID;
        icons::draw(ui, icons::item_icon(item), r.x, r.y, u, accent, style);
        return;
    }
    // Pictures of a few whole pixels each, in the middle of the mark.
    let whole = |grid: f32| ((r.w / (grid * k)).floor() * k).max(k);
    let at = |size: f32| (r.center() - Vec2::splat(size / 2.0)).floor();
    match bonus.origin {
        Origin::Enchant if !idle => {
            let px = whole(9.0);
            let at = at(5.0 * px);
            draw_glint(ui, at.x, at.y, px);
        }
        Origin::Rest(kind) => {
            let art = match kind {
                rest::Kind::Short => &icons::art::LOW_FIRE,
                rest::Kind::Long => &icons::art::NIGHT,
            };
            let px = whole(16.0);
            let at = at(16.0 * px);
            let inks = Inks {
                accent: Color::TRANSPARENT,
                liquid: Color::TRANSPARENT,
            };
            pixel_art::draw(ui, art, at.x, at.y, px, style, &inks);
        }
        origin => {
            let color = if idle { GHOST } else { origin_color(origin) };
            let px = whole(14.0);
            let at = at(6.0 * px);
            for (y, w) in [2.0, 4.0, 6.0, 6.0, 4.0, 2.0].into_iter().enumerate() {
                let x = at.x + (6.0 - w) / 2.0 * px;
                ui.rect(x, at.y + y as f32 * px, w * px, px, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{Attribute, Class, Rarity, sample_character},
        rest::Kind,
        sheet::Stat,
        sigils::Sigil,
        traits::Trait,
    };

    const SIZES: [(u32, u32); 4] = [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];

    /// Every number a sheet has a name for, under its group.
    const STATS: [(Stat, Group, &str); 20] = [
        (
            Stat::Attribute(Attribute::Strength),
            Group::Attributes,
            "Strength",
        ),
        (
            Stat::Attribute(Attribute::Vitality),
            Group::Attributes,
            "Vitality",
        ),
        (
            Stat::Attribute(Attribute::Agility),
            Group::Attributes,
            "Agility",
        ),
        (
            Stat::Attribute(Attribute::Dexterity),
            Group::Attributes,
            "Dexterity",
        ),
        (
            Stat::Attribute(Attribute::Intelligence),
            Group::Attributes,
            "Intelligence",
        ),
        (
            Stat::Attribute(Attribute::Wisdom),
            Group::Attributes,
            "Wisdom",
        ),
        (Stat::Health, Group::Vitals, "Health"),
        (Stat::Mana, Group::Vitals, "Mana"),
        (Stat::Stamina, Group::Vitals, "Stamina"),
        (Stat::HealthRegen, Group::Vitals, "Health back"),
        (Stat::ManaRegen, Group::Vitals, "Mana back"),
        (Stat::StaminaRegen, Group::Vitals, "Stamina back"),
        (Stat::Damage, Group::Offence, "Damage"),
        (Stat::Speed, Group::Offence, "Blow takes"),
        (Stat::Cooldown, Group::Offence, "Skills wait"),
        (Stat::Armour, Group::Defence, "Armour"),
        (Stat::Guard, Group::Defence, "Guard lets by"),
        (Stat::Pace, Group::Defence, "Pace"),
        (Stat::Learning, Group::Fortune, "Experience"),
        (Stat::Coin, Group::Fortune, "Coin"),
    ];

    fn line(stat: Stat, group: Group, label: &str) -> Line {
        Line {
            stat,
            group,
            label: label.to_string(),
            value: "18".to_string(),
            note: None,
            tone: Tone::Plain,
            rested: None,
            what: "What it is, in a line".to_string(),
            parts: Vec::new(),
            reaches: Vec::new(),
        }
    }

    fn bonus(origin: Origin, name: &str) -> Bonus {
        Bonus {
            origin,
            name: name.to_string(),
            sigil: None,
            slot: None,
            from: "Worn on the head".to_string(),
            gives: vec![Gift {
                text: "+3 Strength".to_string(),
                tone: Tone::Good,
                live: true,
            }],
            stats: Vec::new(),
            reaches: Vec::new(),
            idle: None,
        }
    }

    fn part(name: &str, bonus: Option<usize>) -> Part {
        Part {
            origin: Origin::Gear(Rarity::Rare),
            name: name.to_string(),
            amount: "+2".to_string(),
            tone: Tone::Good,
            bonus,
        }
    }

    fn reach(what: &str, effect: &str) -> Reach {
        Reach {
            what: what.to_string(),
            effect: effect.to_string(),
            tone: Tone::Good,
        }
    }

    /// Every number, and `n` bonuses, all plain.
    fn plain(n: usize) -> Sheet {
        Sheet {
            lines: STATS.map(|(s, g, label)| line(s, g, label)).to_vec(),
            bonuses: (0..n)
                .map(|i| bonus(Origin::Perk, &format!("Bonus {i}")))
                .collect(),
        }
    }

    /// More of everything than a character can have, in words longer than
    /// there is room for: a number with ten parts and eight things it works
    /// on, a bonus with six gifts and a reason to be idle, and forty-five
    /// bonuses of every origin.
    fn crowded() -> Sheet {
        let long = "Reinforced Pauldrons of the Unrelenting Mountain Bear";
        let origins = [
            Origin::Gear(Rarity::Common),
            Origin::Gear(Rarity::Legendary),
            Origin::Perk,
            Origin::Passive,
            Origin::Trait,
            Origin::Modifier,
            Origin::Enchant,
            Origin::Rest(Kind::Short),
            Origin::Rest(Kind::Long),
            Origin::Rule,
        ];
        let mut sheet = plain(0);
        sheet
            .lines
            .push(line(Stat::Coin, Group::Fortune, "Coin found again"));
        for (i, l) in sheet.lines.iter_mut().enumerate() {
            l.tone = [Tone::Plain, Tone::Good, Tone::Bad][i % 3];
            l.rested = (i % 4 == 0).then_some(Kind::Long);
            l.note = (i % 2 == 0).then(|| "turns 31% of an ordinary blow".to_string());
            if i % 5 == 1 {
                l.label = "The time it takes for stamina to come back".to_string();
            }
            if i % 3 == 1 {
                l.value = "1234-5678 a blow".to_string();
            }
        }
        let full = &mut sheet.lines[12];
        full.what = "What a blow of the weapon in hand deals before the armour of whoever it \
                     lands on turns any of it, and before a guard does"
            .to_string();
        full.parts = (0..10)
            .map(|i| Part {
                amount: if i == 3 {
                    "+16% of what is over it, at night"
                } else {
                    "+16%"
                }
                .to_string(),
                ..part(long, Some(i * 4))
            })
            .collect();
        full.reaches = (0..8)
            .map(|_| reach(long, "14-22 a blow and 31-40 a heavy one, 12-19 without it"))
            .collect();
        sheet.bonuses = (0..45)
            .map(|i| Bonus {
                sigil: (i % 3 == 0).then(|| Sigil::ALL[i % Sigil::ALL.len()]),
                from: "On Reinforced Pauldrons of the Unrelenting Mountain Bear, worn on the \
                       shoulders"
                    .to_string(),
                idle: (i % 4 == 1).then(|| "Needs a staff or a wand in hand".to_string()),
                ..bonus(
                    origins[i % origins.len()],
                    if i % 2 == 0 { long } else { "Leeching" },
                )
            })
            .collect();
        let full = &mut sheet.bonuses[1];
        full.name = long.to_string();
        full.idle = Some("Needs a staff or a wand in hand, and nothing in the other".to_string());
        full.gives = (0..6)
            .map(|i| Gift {
                text: "20% more spell power for every enemy that stands within reach".to_string(),
                tone: [Tone::Good, Tone::Bad, Tone::Plain][i % 3],
                live: i % 2 == 0,
            })
            .collect();
        full.stats = STATS.map(|(s, ..)| s).to_vec();
        full.reaches = sheet.lines[12].reaches.clone();
        sheet
    }

    fn hero() -> Character {
        let mut ch = sample_character(Class::Barbarian, 7);
        ch.run_trait = Some(Trait::ALL[0]);
        ch.rests.take(Kind::Long, 1);
        ch
    }

    fn press(f: impl FnOnce(&mut SheetInput)) -> SheetInput {
        let mut i = SheetInput::default();
        f(&mut i);
        i
    }

    fn up() -> SheetInput {
        press(|i| i.up = true)
    }

    fn down() -> SheetInput {
        press(|i| i.down = true)
    }

    fn left() -> SheetInput {
        press(|i| i.left = true)
    }

    fn right() -> SheetInput {
        press(|i| i.right = true)
    }

    fn at(pos: Vec2) -> SheetInput {
        press(|i| i.cursor = Some(pos))
    }

    /// The layout at the design size, which a screen not yet drawn goes by.
    fn design() -> SheetLayout {
        SheetLayout::new(DESIGN_W, DESIGN_H)
    }

    /// The middle of the row of number `i`.
    fn over_line(sheet: &Sheet, i: usize) -> Vec2 {
        let rows = design().numbers(sheet).rows;
        rows.iter().find(|r| r.0 == i).expect("a row").1.center()
    }

    /// The middle of the row of bonus `i`, with the list scrolled by
    /// `scroll`.
    fn over_bonus(sheet: &Sheet, i: usize, scroll: usize) -> Vec2 {
        let row = design().bonus_row(i, scroll, sheet.bonuses.len());
        row.expect("on show").center()
    }

    /// A screen that has had its first tick, with the mouse on nothing.
    fn open(sheet: &Sheet) -> CharacterScreen {
        let mut s = CharacterScreen::new();
        s.update(sheet, &at(Vec2::new(2.0, 2.0)), 0.016);
        s
    }

    /// What of `t` has ink in it: its capitals.
    fn ink(t: &GiftText) -> Rect {
        Rect {
            h: capital(t.lettering),
            ..t.rect
        }
    }

    /// Checks that every one of `texts` is as wide as it is said to be,
    /// lies in `within` and over none of the others.
    fn assert_placed(texts: &[GiftText], within: Rect, what: &str) {
        for (i, t) in texts.iter().enumerate() {
            assert_eq!(t.rect.w, t.lettering.width(&t.text), "{what}: {t:?}");
            assert!(within.encloses(&ink(t)), "{what}: {t:?} not in {within:?}");
            for o in &texts[i + 1..] {
                assert!(!ink(t).overlaps(&ink(o)), "{what}: {t:?} over {o:?}");
            }
        }
    }

    /// Checks that everything `sheet` puts on the screen with `pick` chosen
    /// lies where it should, at one size.
    fn assert_page(l: &SheetLayout, ch: &Character, sheet: &Sheet, pick: Option<Pick>) {
        let what = format!("{:?} {pick:?}", l.kit.screen);
        let scroll = shown_from(0, pick, l.visible(), sheet.bonuses.len());
        let p = page(l, ch, sheet, pick, scroll);
        for t in &p.header {
            let half = if l.who.encloses(&ink(t)) {
                l.who
            } else {
                l.gifts
            };
            assert!(half.encloses(&ink(t)), "{what}: {t:?}");
        }
        assert_placed(&p.header, l.kit.panel, &what);
        assert_placed(&p.titles, l.kit.panel, &what);
        assert_placed(std::slice::from_ref(&p.hints), l.status, &what);
        assert_placed(&p.detail.texts, l.detail, &what);
        for r in &p.detail.rules {
            assert!(l.detail.encloses(r), "{what}: {r:?}");
            for t in &p.detail.texts {
                assert!(!r.overlaps(&ink(t)), "{what}: ruled through {t:?}");
            }
        }
        if let Some(mark) = p.detail.mark {
            assert!(l.detail.encloses(&mark), "{what}");
            for t in &p.detail.texts {
                assert!(!mark.overlaps(&t.rect), "{what}: {t:?} over the mark");
            }
        }
        let mut in_numbers: Vec<GiftText> = p.heads.iter().map(|h| h.0.clone()).collect();
        for (t, rule) in &p.heads {
            assert!(rule.w > 0.0 && l.numbers.encloses(rule), "{what}: {t:?}");
        }
        for (rows, plate) in [(&p.numbers, l.numbers), (&p.bonuses, l.bonuses)] {
            for row in rows {
                assert!(plate.encloses(&row.rect), "{what}: {row:?}");
                assert_placed(&row.texts, row.rect, &what);
                if let Some(mark) = row.mark {
                    assert!(row.rect.encloses(&mark), "{what}: {row:?}");
                    assert!(row.texts.iter().all(|t| !t.rect.overlaps(&mark)));
                }
                assert!(!row.rect.overlaps(&l.track()), "{what}");
                assert!(row.texts.iter().all(|t| !t.text.is_empty()), "{row:?}");
            }
        }
        in_numbers.extend(p.numbers.iter().flat_map(|r| r.texts.clone()));
        assert_placed(&in_numbers, l.numbers, &what);
        for t in &p.empty {
            assert!(l.numbers.encloses(&t.rect) || l.bonuses.encloses(&t.rect));
        }
        if let Some((shown, ticks)) = &p.scroll {
            assert!(l.track().encloses(shown), "{what}: {shown:?}");
            for t in ticks {
                assert!(l.bonuses.encloses(t), "{what}: {t:?}");
                assert!(p.bonuses.iter().all(|r| !r.rect.overlaps(t)), "{what}");
            }
        }
    }

    /// Everything that can be chosen of `sheet`.
    fn picks(sheet: &Sheet) -> Vec<Option<Pick>> {
        let lines = (0..sheet.lines.len()).map(Pick::Line);
        let all = lines.chain((0..sheet.bonuses.len()).map(Pick::Bonus));
        all.map(Some).chain([None]).collect()
    }

    fn says(d: &Detail, text: &str) -> bool {
        d.texts.iter().any(|t| t.text == text)
    }

    #[test]
    fn the_parts_fit_the_panel_and_keep_apart() {
        for (w, h) in SIZES {
            let l = SheetLayout::new(w, h);
            let parts = [
                l.kit.close,
                l.portrait,
                l.who,
                l.gifts,
                l.numbers,
                l.bonuses,
                l.detail,
                l.status,
            ];
            for (i, a) in parts.iter().enumerate() {
                assert!(l.kit.panel.encloses(a), "{w}x{h}: {a:?}");
                for b in &parts[i + 1..] {
                    assert!(!a.overlaps(b), "{w}x{h}: {a:?} over {b:?}");
                }
            }
        }
    }

    #[test]
    fn a_crowded_sheet_an_empty_one_and_those_between_stay_in_their_plates() {
        let ch = hero();
        for (w, h) in SIZES {
            let l = SheetLayout::new(w, h);
            for sheet in [crowded(), plain(0), plain(3), Sheet::default()] {
                for pick in picks(&sheet) {
                    assert_page(&l, &ch, &sheet, pick);
                    let mut s = CharacterScreen::new();
                    s.pick = pick;
                    let mut ui = Ui::new(w, h);
                    s.draw(&mut ui, &ch, &sheet);
                    assert!(!ui.is_empty());
                }
            }
        }
    }

    #[test]
    fn every_class_s_own_sheet_shows_as_it_should() {
        for class in Class::ALL {
            for seed in 0..4 {
                let ch = sample_character(class, seed);
                let sheet = Sheet::of(&ch, 1);
                for pick in picks(&sheet) {
                    assert_page(&design(), &ch, &sheet, pick);
                }
                let mut ui = Ui::new(1920, 1080);
                let mut s = CharacterScreen::new();
                s.update(&sheet, &SheetInput::default(), 0.016);
                s.draw(&mut ui, &ch, &sheet);
            }
        }
    }

    #[test]
    fn every_number_has_a_row_in_the_names_own_lettering() {
        for (w, h) in SIZES {
            let l = SheetLayout::new(w, h);
            let sheet = crowded();
            let numbers = l.numbers(&sheet);
            assert_eq!(numbers.rows.len(), 21, "none left out");
            assert_eq!(numbers.lettering, l.kit.body());
            assert_eq!(numbers.heads.len(), Group::ALL.len());
            // Far more than there are still all have one, smaller.
            let mut many = sheet.clone();
            many.lines.extend(sheet.lines.clone());
            assert_eq!(l.numbers(&many).rows.len(), 42);
        }
    }

    #[test]
    fn a_number_s_note_is_whole_or_not_there() {
        let l = design();
        let mut armour = line(Stat::Armour, Group::Defence, "Armour");
        let r = Rect::new(0.0, 0.0, NUMBERS_W - 2.0 * LIST_PAD, 20.0);
        armour.note = Some("turns 31%".to_string());
        let texts = number_texts(&l, &armour, r, l.kit.body());
        assert!(texts.iter().any(|t| t.text == "turns 31%"));
        armour.note = Some("turns 31% of an ordinary blow here".to_string());
        assert_eq!(number_texts(&l, &armour, r, l.kit.body()).len(), 2);
        // The detail says it whichever it is.
        let d = line_detail(&l, &armour);
        assert!(says(&d, "turns 31% of an ordinary blow here"));
    }

    #[test]
    fn the_detail_of_a_number_says_all_of_it() {
        let l = design();
        let mut damage = line(Stat::Damage, Group::Offence, "Damage");
        damage.value = "9-15".to_string();
        damage.parts = vec![part("Notched Greataxe", Some(0)), part("Strength 18", None)];
        damage.reaches = vec![reach("Cleave (Z)", "14-22 a blow, 12-19 without")];
        let d = line_detail(&l, &damage);
        for text in [
            "Damage",
            "9-15",
            "Offence",
            "What it is, in a line",
            "Made up of",
            "Notched Greataxe",
            "+2",
            "Strength 18",
            "Works on",
            "Cleave (Z)",
            "14-22 a blow, 12-19 without",
        ] {
            assert!(says(&d, text), "{text}");
        }
        assert_eq!(d.cut, 0);
        // A list with nothing in it has no heading either.
        damage.parts.clear();
        damage.reaches.clear();
        let d = line_detail(&l, &damage);
        assert!(!says(&d, "Made up of") && !says(&d, "Works on"));
    }

    #[test]
    fn the_detail_of_a_bonus_says_all_of_it() {
        let l = design();
        let mut sheet = plain(1);
        let b = &mut sheet.bonuses[0];
        b.stats = vec![Stat::Health, Stat::Damage];
        b.reaches = vec![reach("Fire Bolt", "20-31 a bolt")];
        b.idle = Some("Needs a staff in hand".to_string());
        b.gives[0].live = false;
        let d = bonus_detail(&l, &sheet, &sheet.bonuses[0]);
        for text in [
            "Bonus 0",
            "Worn on the head",
            "Idle: Needs a staff in hand",
            "Gives",
            "+3 Strength",
            "Feeds",
            "Health, Damage",
            "Works on",
            "Fire Bolt",
            "20-31 a bolt",
        ] {
            assert!(says(&d, text), "{text}");
        }
        let gift = d.texts.iter().find(|t| t.text == "+3 Strength");
        assert_eq!(gift.expect("a gift").color, dimmed(GOOD), "not counting");
        // A number the sheet has no line for is passed over.
        sheet.lines.retain(|l| l.stat != Stat::Health);
        assert!(says(&bonus_detail(&l, &sheet, &sheet.bonuses[0]), "Damage"));
        sheet.lines.clear();
        assert!(!says(&bonus_detail(&l, &sheet, &sheet.bonuses[0]), "Feeds"));
    }

    #[test]
    fn a_list_in_the_detail_is_lettered_in_one_way() {
        let long = "Reinforced Pauldrons of the Mountain Bear";
        for (w, h) in SIZES {
            let l = SheetLayout::new(w, h);
            let (body, small) = (l.kit.body(), l.kit.small());
            let of = |d: &Detail, text: &str| {
                let t = d.texts.iter().find(|t| t.text == text);
                t.unwrap_or_else(|| panic!("{text} is not said")).lettering
            };
            let mut damage = line(Stat::Damage, Group::Offence, "Damage");
            damage.parts = vec![part("Axe", None), part("Strength 18", None)];
            damage.reaches = vec![reach("Cleave (Z)", "14-22 a blow"), reach("Axe (LMB)", "")];
            let d = line_detail(&l, &damage);
            assert_eq!((of(&d, "Axe"), of(&d, "Strength 18")), (body, body));
            // A long name, and a long amount, take the whole list with them,
            // but not the other list.
            let mut named = damage.clone();
            named.parts.push(part(long, None));
            let mut amounts = damage.clone();
            amounts.parts[0].amount = "+20% to the staggered, at night".to_string();
            for d in [line_detail(&l, &named), line_detail(&l, &amounts)] {
                for text in ["Axe", "Strength 18", "+2"] {
                    assert_eq!(of(&d, text), small, "{text}");
                }
                assert_eq!(of(&d, "Cleave (Z)"), body);
            }
            damage.reaches.push(reach(long, "14-22 a blow"));
            let d = line_detail(&l, &damage);
            assert_eq!((of(&d, "Cleave (Z)"), of(&d, long)), (small, small));
            assert_eq!(of(&d, "Axe"), body);
            // What a bonus gives, likewise.
            let mut sheet = plain(1);
            let mut gift = sheet.bonuses[0].gives[0].clone();
            assert_eq!(
                of(&bonus_detail(&l, &sheet, &sheet.bonuses[0]), &gift.text),
                body
            );
            gift.text = "20% more spell power for every enemy that stands within reach, and as \
                         much again for each of them that burns while they do"
                .to_string();
            sheet.bonuses[0].gives.push(gift);
            let d = bonus_detail(&l, &sheet, &sheet.bonuses[0]);
            assert_eq!(of(&d, "+3 Strength"), small);
        }
    }

    #[test]
    fn what_a_bonus_works_on_is_not_said_again_under_what_it_feeds() {
        let l = design();
        let mut sheet = plain(1);
        sheet.bonuses[0].stats = vec![Stat::Health, Stat::Damage, Stat::StaminaRegen];
        sheet.bonuses[0].reaches = vec![reach("Health", "230, 190 without")];
        let d = bonus_detail(&l, &sheet, &sheet.bonuses[0]);
        assert!(says(&d, "Feeds") && says(&d, "Damage, Stamina back"));
        for what in ["Damage", "Stamina back"] {
            sheet.bonuses[0].reaches.push(reach(what, "more"));
        }
        let d = bonus_detail(&l, &sheet, &sheet.bonuses[0]);
        assert!(!says(&d, "Feeds") && says(&d, "Works on"));
        // They are lit all the same.
        assert_eq!(lit_lines(&sheet, Some(Pick::Bonus(0))), [6, 11, 12]);
    }

    #[test]
    fn a_list_too_long_for_the_column_says_how_many_more_there_are() {
        let sheet = crowded();
        for (w, h) in SIZES {
            let l = SheetLayout::new(w, h);
            let mut long = sheet.lines[12].clone();
            long.parts = std::iter::repeat_n(long.parts[0].clone(), 40).collect();
            let d = line_detail(&l, &long);
            let more: Vec<usize> = d
                .texts
                .iter()
                .filter_map(|t| t.text.strip_prefix("and ")?.strip_suffix(" more"))
                .map(|n| n.parse().expect("a number"))
                .collect();
            assert!(!more.is_empty());
            assert_eq!(more.iter().sum::<usize>(), d.cut);
            // One long list leaves the next its share.
            let shown = d.texts.iter().filter(|t| t.color == BONE).count();
            assert!(says(&d, "Works on") && shown > 1, "{w}x{h}");
        }
    }

    #[test]
    fn in_a_small_window_the_mouse_is_on_what_is_drawn_under_it() {
        let sheet = plain(20);
        let mut s = open(&sheet);
        // 0.625 of the size it is laid out at, which is 1280 x 960.
        s.screen_size.set((800, 600));
        let l = SheetLayout::new(1280, 960);
        let row = l.bonus_row(5, 0, sheet.bonuses.len()).unwrap();
        s.update(&sheet, &at(row.center() * 0.625), 0.016);
        assert_eq!(s.pick, Some(Pick::Bonus(5)));
        let mut click = at(l.kit.close.center() * 0.625);
        click.left_click = true;
        assert!(s.update(&sheet, &click, 0.016).close);
    }

    #[test]
    fn it_opens_on_the_first_number_wherever_the_mouse_rests() {
        let sheet = plain(20);
        let mut s = CharacterScreen::new();
        let rest = at(over_bonus(&sheet, 5, 0));
        for _ in 0..3 {
            s.update(&sheet, &rest, 0.016);
            assert_eq!(s.pick, Some(Pick::Line(0)));
        }
        s.update(&sheet, &at(over_bonus(&sheet, 14, 0)), 0.016);
        s.update(&sheet, &down(), 0.016);
        assert_eq!(s.pick, Some(Pick::Bonus(15)));
        assert!(s.scroll > 0);
        // Put up again, it has forgotten all of that but the window's size.
        s.screen_size.set((2560, 1440));
        s.opened();
        assert_eq!((s.pick, s.scroll, s.mouse_used), (None, 0, false));
        assert_eq!(s.screen_size.get(), (2560, 1440));
        s.update(&sheet, &rest, 0.016);
        assert_eq!(s.pick, Some(Pick::Line(0)));
    }

    #[test]
    fn the_arrows_reach_every_number_and_every_bonus() {
        let sheet = crowded();
        let (len, visible) = (sheet.bonuses.len(), design().visible());
        assert!(len > visible, "it has to scroll");
        let mut s = open(&sheet);
        let mut seen = vec![s.pick];
        for _ in 0..30 {
            s.update(&sheet, &down(), 0.016);
            seen.push(s.pick);
        }
        for i in 0..sheet.lines.len() {
            assert!(seen.contains(&Some(Pick::Line(i))), "number {i}");
        }
        s.update(&sheet, &right(), 0.016);
        assert!(matches!(s.pick, Some(Pick::Bonus(_))), "{:?}", s.pick);
        let mut seen = Vec::new();
        for go in [up(), down()] {
            for _ in 0..len {
                s.update(&sheet, &go, 0.016);
                let Some(Pick::Bonus(i)) = s.pick else {
                    panic!("left the list: {:?}", s.pick);
                };
                assert!(design().bonus_row(i, s.scroll, len).is_some(), "{i} hid");
                seen.push(i);
            }
        }
        assert!((0..len).all(|i| seen.contains(&i)));
        assert_eq!((s.pick, s.scroll), (Some(Pick::Bonus(44)), len - visible));
        // Sideways off the end of either list goes nowhere.
        s.update(&sheet, &right(), 0.016);
        assert_eq!(s.pick, Some(Pick::Bonus(44)));
        s.update(&sheet, &left(), 0.016);
        let Some(Pick::Line(i)) = s.pick else {
            panic!("{:?}", s.pick);
        };
        s.update(&sheet, &left(), 0.016);
        assert_eq!(s.pick, Some(Pick::Line(i)));
    }

    #[test]
    fn left_and_right_keep_level() {
        let sheet = plain(30);
        let l = design();
        for i in 0..sheet.lines.len() {
            let to = moved(&l, &sheet, 7, Pick::Line(i), Go::Right);
            let Pick::Bonus(b) = to else {
                panic!("{to:?}");
            };
            let off = (over_line(&sheet, i).y - over_bonus(&sheet, b, 7).y).abs();
            // The last rows of the bonuses end a little over the plate's.
            assert!(off <= BONUS_H, "{i} to {b}: {off}");
            let back = moved(&l, &sheet, 7, to, Go::Left);
            let Pick::Line(j) = back else {
                panic!("{back:?}");
            };
            assert!(i.abs_diff(j) <= 1, "{i} to {b} and back to {j}");
        }
        // With no bonuses there is nowhere to go.
        let none = plain(0);
        let here = Pick::Line(3);
        assert_eq!(moved(&l, &none, 0, here, Go::Right), here);
    }

    #[test]
    fn hovering_chooses_and_a_resting_mouse_leaves_the_arrows_alone() {
        let sheet = plain(20);
        let mut s = open(&sheet);
        s.update(&sheet, &at(over_bonus(&sheet, 4, 0)), 0.016);
        assert_eq!(s.pick, Some(Pick::Bonus(4)));
        s.update(&sheet, &at(over_line(&sheet, 2)), 0.016);
        assert_eq!(s.pick, Some(Pick::Line(2)));
        let rest = at(over_line(&sheet, 2));
        s.update(&sheet, &SheetInput { down: true, ..rest }, 0.016);
        for _ in 0..3 {
            s.update(&sheet, &rest, 0.016);
            assert_eq!(s.pick, Some(Pick::Line(3)), "from where it was");
        }
        // Off every row the choice stays on the last.
        s.update(&sheet, &at(Vec2::new(900.0, 60.0)), 0.016);
        assert_eq!(s.pick, Some(Pick::Line(3)));
        s.update(&sheet, &SheetInput::default(), 0.016);
        assert_eq!(s.pick, Some(Pick::Line(3)), "out of the window");
        // A click with a resting mouse takes it back.
        s.update(&sheet, &rest, 0.016);
        let click = SheetInput {
            left_click: true,
            ..rest
        };
        let out = s.update(&sheet, &click, 0.016);
        assert_eq!(s.pick, Some(Pick::Line(2)));
        assert_eq!(out, SheetOutcome::default());
    }

    #[test]
    fn the_wheel_scrolls_the_bonuses_and_stops_at_the_ends() {
        let sheet = plain(40);
        let visible = design().visible();
        let mut s = open(&sheet);
        let spot = over_bonus(&sheet, 2, 0);
        s.update(&sheet, &at(spot), 0.016);
        let turn = |wheel: f32| SheetInput { wheel, ..at(spot) };
        s.update(&sheet, &turn(-1.0), 0.016);
        assert_eq!((s.scroll, s.pick), (3, Some(Pick::Bonus(5))));
        // Parts of a notch add up.
        s.update(&sheet, &turn(-0.25), 0.016);
        assert_eq!(s.scroll, 3);
        s.update(&sheet, &turn(-0.25), 0.016);
        assert_eq!(s.scroll, 4);
        s.update(&sheet, &turn(-100.0), 0.016);
        assert_eq!(s.scroll, 40 - visible);
        s.update(&sheet, &turn(100.0), 0.016);
        assert_eq!((s.scroll, s.pick), (0, Some(Pick::Bonus(2))));
        // Off the list, a bonus chosen stays on show and a number stays
        // chosen.
        let away = |wheel: f32| SheetInput {
            wheel,
            ..at(Vec2::new(900.0, 60.0))
        };
        s.update(&sheet, &away(-2.0), 0.016);
        assert_eq!((s.scroll, s.pick), (6, Some(Pick::Bonus(6))));
        s.update(&sheet, &left(), 0.016);
        let chosen = s.pick;
        assert!(matches!(chosen, Some(Pick::Line(_))));
        s.update(&sheet, &away(-1.0), 0.016);
        assert_eq!((s.scroll, s.pick), (9, chosen));
        // A list that all shows does not move.
        let few = plain(3);
        let mut s = open(&few);
        s.update(&few, &away(-5.0), 0.016);
        assert_eq!((s.scroll, s.pick), (0, Some(Pick::Line(0))));
    }

    #[test]
    fn what_closes_and_what_swaps_the_screen() {
        let sheet = plain(5);
        let mut s = open(&sheet);
        let mut tick = |i: SheetInput| s.update(&sheet, &i, 0.016);
        let closed = SheetOutcome {
            close: true,
            inventory: false,
        };
        assert_eq!(tick(SheetInput::default()), SheetOutcome::default());
        assert_eq!(tick(press(|i| i.close = true)), closed);
        let swapped = tick(press(|i| i.inventory = true));
        assert!(swapped.inventory && !swapped.close);
        let both = press(|i| (i.close, i.inventory) = (true, true));
        assert_eq!(tick(both), closed);
        let on_button = at(design().kit.close.center());
        assert_eq!(tick(on_button), SheetOutcome::default(), "only a click");
        let click = SheetInput {
            left_click: true,
            ..on_button
        };
        assert_eq!(tick(click), closed);

        for (key, close, inventory) in [
            (KeyCode::KeyC, true, false),
            (KeyCode::Escape, true, false),
            (KeyCode::KeyI, false, true),
            (KeyCode::KeyX, false, false),
        ] {
            let mut input = InputState::default();
            input.key(key, true);
            let i = SheetInput::from_input(&input);
            assert_eq!((i.close, i.inventory), (close, inventory), "{key:?}");
        }
    }

    #[test]
    fn from_input_reads_the_keys_the_mouse_and_the_wheel() {
        for (key, want) in [
            (KeyCode::ArrowUp, up()),
            (KeyCode::KeyW, up()),
            (KeyCode::ArrowDown, down()),
            (KeyCode::KeyS, down()),
            (KeyCode::ArrowLeft, left()),
            (KeyCode::KeyA, left()),
            (KeyCode::ArrowRight, right()),
            (KeyCode::KeyD, right()),
        ] {
            let mut input = InputState::default();
            input.key(key, true);
            assert_eq!(SheetInput::from_input(&input), want, "{key:?}");
        }
        let mut input = InputState::default();
        input.set_cursor_pos(Some(Vec2::new(3.0, 4.0)));
        input.mouse_button(MouseButton::Left, true);
        input.mouse_wheel(-2.0);
        let want = SheetInput {
            cursor: Some(Vec2::new(3.0, 4.0)),
            left_click: true,
            wheel: -2.0,
            ..SheetInput::default()
        };
        assert_eq!(SheetInput::from_input(&input), want);
    }

    #[test]
    fn a_sheet_that_shrinks_under_the_choice_is_safe() {
        let (full, ch) = (plain(40), hero());
        let mut bare = plain(2);
        bare.lines.truncate(1);
        let no_lines = Sheet {
            lines: Vec::new(),
            ..plain(2)
        };
        for (start, few, last, none) in [
            (
                Pick::Bonus(39),
                Pick::Bonus(1),
                Pick::Bonus(1),
                Pick::Line(0),
            ),
            (
                Pick::Line(19),
                Pick::Line(0),
                Pick::Bonus(0),
                Pick::Line(19),
            ),
        ] {
            for (sheet, want) in [
                (&bare, Some(few)),
                (&no_lines, Some(last)),
                (&plain(0), Some(none)),
                (&Sheet::default(), None),
            ] {
                let mut s = open(&full);
                s.choose(&full, design().visible(), start);
                // Drawn before the screen has had a tick to notice.
                s.draw(&mut Ui::new(1280, 720), &ch, sheet);
                for input in [SheetInput::default(), up(), at(Vec2::splat(300.0))] {
                    s.update(sheet, &input, 0.016);
                    s.draw(&mut Ui::new(1280, 720), &ch, sheet);
                    if input == SheetInput::default() {
                        assert_eq!(s.pick, want, "{start:?}");
                    }
                }
                for input in [down(), left(), right()] {
                    let input = SheetInput {
                        wheel: -3.0,
                        ..input
                    };
                    s.update(sheet, &input, 0.016);
                    s.draw(&mut Ui::new(1280, 720), &ch, sheet);
                }
            }
        }
    }

    #[test]
    fn what_goes_together_is_lit() {
        let mut sheet = plain(6);
        sheet.lines[6].parts = vec![
            part("Barbarian", None),
            part("Helm", Some(4)),
            part("Thick Hide", Some(1)),
            part("Thick Hide", Some(1)),
            part("Gone", Some(99)),
        ];
        sheet.bonuses[4].stats = vec![Stat::Health, Stat::Armour];
        let lit = |pick: Pick| {
            let p = page(&design(), &hero(), &sheet, Some(pick), 0);
            let of = |rows: &[Row]| -> Vec<usize> {
                rows.iter().filter(|r| r.lit).map(|r| r.index).collect()
            };
            let mut rows = p.numbers.iter().chain(&p.bonuses);
            let chosen = rows.clone().filter(|r| r.chosen).count();
            assert_eq!(chosen, 1);
            assert!(!rows.any(|r| r.chosen && r.lit));
            (of(&p.numbers), of(&p.bonuses))
        };
        assert_eq!(lit(Pick::Line(6)), (vec![], vec![1, 4]));
        assert_eq!(lit(Pick::Line(5)), (vec![], vec![]));
        assert_eq!(lit(Pick::Bonus(4)), (vec![6, 15], vec![]));
        assert_eq!(lit(Pick::Bonus(0)), (vec![], vec![]));
    }

    #[test]
    fn a_number_brings_what_feeds_it_on_show() {
        let mut sheet = plain(40);
        sheet.lines[1].parts = vec![part("Far down", Some(30)), part("Further", Some(38))];
        sheet.lines[2].parts = vec![part("Far down", Some(30)), part("The first", Some(0))];
        let mut s = open(&sheet);
        s.update(&sheet, &down(), 0.016);
        assert_eq!(s.pick, Some(Pick::Line(1)));
        assert!(design().bonus_row(30, s.scroll, 40).is_some());
        let scroll = s.scroll;
        // With one of them there already it stays put; and so it does for a
        // number nothing feeds.
        for _ in 0..2 {
            s.update(&sheet, &down(), 0.016);
            assert_eq!(s.scroll, scroll);
        }
        // Down the track there is a tick for each, on show or not.
        let p = page(&design(), &hero(), &sheet, Some(Pick::Line(1)), 0);
        assert_eq!(p.scroll.expect("more than shows").1.len(), 2);
    }
}
