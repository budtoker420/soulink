//! The merchant's screen in [Town] (spec 4.1b): the merchant's goods beside
//! the player's own, to buy and to sell. The rules are [`crate::shop`].
//!
//! Left, under two tabs: the merchant's goods, or what the player has sold
//! this visit, to be bought back ([`Shelf`]). A row each (the item's icon in
//! its rarity's colour, its name, what it is and its price, in red when the
//! purse cannot meet it), scrolling when there are more than fit. Right: the player's
//! pack and belt, and, when there is room, what they wear. In the header:
//! the purse. Along the bottom, as on the inventory screen: a status bar
//! naming what is selected or under the mouse and its price, then the key
//! hints. All else there is to know of it is on the inventory's card, beside
//! it.
//!
//! The arrows move within a side and cross to the other at its edge; Space
//! crosses too, and Tab goes to the other tab. Enter buys the selected goods
//! or sells the selected thing of the player's. The wheel scrolls the goods. A click picks something; a second click on it, or a
//! right click, buys or sells it. What is worn is not sold here.
//!
//! The frame both town screens share ([`TownFrame`]: the panel, the header
//! with its purse, the status bar, the key hints, the scrolling lists and
//! the status messages) is here too; [`crate::trainer_ui`] uses it.

use std::{borrow::Cow, cell::Cell};

use engine::{Color, Ui, glam::Vec2, ui::fitted};

use crate::{
    barter::{self, Payment},
    black_market,
    hud::{self, Lettering},
    inventory_icons::{self as icons, Icon, Style},
    inventory_ui::{
        self as inv, BAD, BONE, BRONZE, BRONZE_DK, CELL, CELL_SHADE, DIM_TEXT, Dir, FAINT, GAP,
        GOLD, MESSAGE_TIME, Rect, SELECT, SHEEN, ScreenInput, StatusText,
    },
    items::{BACKPACK_SIZE, BELT_SIZE, Character, Class, Item, Place, Slot},
    shop::{self, Keeper, Stock, TradeError},
    sound::{Cue, Handling, handle_cue, refused_cue},
    traits, trim,
};

// ---------------------------------------------------------------------------
// The frame the town's screens share
// ---------------------------------------------------------------------------

/// The size the town's screens are designed at, as the inventory screen.
const DESIGN_W: f32 = inv::DESIGN_W as f32;
const DESIGN_H: f32 = inv::DESIGN_H as f32;
/// The header's divider and the top of each screen's own content, at the
/// design size.
const HEADER_RULE_Y: f32 = 92.0;
const CONTENT_Y: f32 = 104.0;
/// The purse's plate in the header.
const PURSE_W: f32 = 240.0;
const PURSE_H: f32 = 44.0;
/// Up from the bottom of the design: the divider over the hints, the hints
/// and the status bar, as on the inventory screen.
const BOTTOM_RULE_UP: f32 = 116.0;
const HINTS_UP: f32 = 104.0;
const STATUS_UP: f32 = 84.0;
const STATUS_H: f32 = 52.0;
/// Air between the content and the divider under it.
const CONTENT_AIR: f32 = 6.0;
/// Room over a plate for its heading.
pub(crate) const HEAD_H: f32 = 26.0;
/// Padding inside a plate round its cells or rows.
const PAD: f32 = 8.0;

/// What the header's portrait shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Portrait {
    /// A heap of coins: the merchant.
    Coins,
    /// The character's class emblem: the trainer.
    Class(Class),
}

/// The frame of a town screen, for one screen size: the board panel, the
/// header with its portrait, title and purse, the close button, the status
/// bar and the key hints, and between them the room for the screen's own
/// content.
///
/// Designed at 1280 x 720 and scaled by a whole number on bigger screens,
/// like the inventory screen. A window smaller than the design gets a panel
/// shrunk to fit it, and the content laid out in what is left.
#[derive(Debug, Clone, PartialEq)]
pub struct TownFrame {
    pub screen: (u32, u32),
    /// Whole-number pixel scale of the design.
    pub scale: u32,
    /// Screen position of the design's top-left corner.
    pub origin: Vec2,
    /// The design's width and height in design pixels: 1280 x 720, or less
    /// on a smaller window.
    pub size: Vec2,
    pub panel: Rect,
    pub close: Rect,
    pub portrait: Rect,
    pub purse: Rect,
    /// Where the screen's own content goes: under the header, over the
    /// divider above the hints.
    pub content: Rect,
    pub status: Rect,
    /// The inventory screen's layout at the same size: its lettering and
    /// cells.
    pub(crate) kit: inv::Layout,
}

impl TownFrame {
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
        let mut f = Self {
            screen: (w, h),
            scale,
            origin,
            size,
            panel: Rect::ZERO,
            close: Rect::ZERO,
            portrait: Rect::ZERO,
            purse: Rect::ZERO,
            content: Rect::ZERO,
            status: Rect::ZERO,
            kit: inv::Layout::new(w, h),
        };
        let (dw, dh) = (size.x, size.y);
        f.panel = f.d(16.0, 12.0, dw - 32.0, dh - 24.0);
        f.close = f.d(dw - 60.0, 22.0, 28.0, 28.0);
        f.portrait = f.d(32.0, 24.0, 56.0, 56.0);
        f.purse = f.d(dw - 76.0 - PURSE_W, 28.0, PURSE_W, PURSE_H);
        let bottom = dh - BOTTOM_RULE_UP - CONTENT_AIR;
        f.content = f.d(32.0, CONTENT_Y, dw - 64.0, bottom - CONTENT_Y);
        f.status = f.d(32.0, dh - STATUS_UP, dw - 64.0, STATUS_H);
        f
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

    pub(crate) fn title(&self) -> Lettering {
        self.kit.title()
    }

    pub(crate) fn body(&self) -> Lettering {
        self.kit.body()
    }

    pub(crate) fn label(&self) -> Lettering {
        self.kit.label()
    }

    pub(crate) fn small(&self) -> Lettering {
        self.kit.small()
    }

    /// Where the key hints line goes for `text`: right-aligned along the
    /// bottom, over the status bar.
    pub fn hints_rect(&self, text: &str) -> Rect {
        let lt = self.label();
        let w = lt.width(text);
        let at = self.p(self.size.x - 32.0, self.size.y - HINTS_UP);
        Rect::new(at.x - w, at.y, w, lt.height())
    }

    /// The divider over the hints.
    fn bottom_rule(&self) -> Rect {
        self.d(32.0, self.size.y - BOTTOM_RULE_UP, self.size.x - 64.0, 1.0)
    }

    /// `full` if it fits along the bottom, else `short`.
    pub(crate) fn hints<'a>(&self, full: &'a str, short: &'a str) -> &'a str {
        if self.label().width(full) <= self.status.w {
            full
        } else {
            short
        }
    }

    /// The dimmed view, the board panel and its dividers.
    pub(crate) fn draw_base(&self, ui: &mut Ui) {
        let k = self.k();
        ui.fade_to_black(inv::DIM);
        inv::board_panel(ui, self.panel, k);
        let rule = self.d(32.0, HEADER_RULE_Y, self.size.x - 64.0, 1.0);
        ui.rect(rule.x, rule.y, rule.w, rule.h, BRONZE_DK);
        let rule = self.bottom_rule();
        ui.rect(rule.x, rule.y, rule.w, rule.h, BRONZE_DK);
    }

    /// The header: the portrait, the title and the line under it, the purse
    /// and the close button.
    pub(crate) fn draw_header(
        &self,
        ui: &mut Ui,
        portrait: Portrait,
        title: &str,
        subtitle: &str,
        currency: u64,
    ) {
        let k = self.k();
        let r = self.portrait;
        inv::portrait(ui, r, k, |ui| match portrait {
            Portrait::Coins => {
                let u = 4.0 * k;
                let at = r.center() - Vec2::splat(icons::GRID * u / 2.0);
                icons::draw(ui, Icon::Coins, at.x, at.y, u, GOLD, Style::Full);
            }
            Portrait::Class(class) => {
                let u = 3.0 * k;
                let at = r.center() - Vec2::splat(icons::EMBLEM_GRID * u / 2.0);
                icons::draw_emblem(ui, class, at.x, at.y, u, Color::WHITE);
            }
        });

        let x = r.right() + 16.0 * k;
        let room = self.purse.x - 16.0 * k - x;
        let t = self.title();
        t.draw(ui, x, r.y + 6.0 * k, BONE, &t.fit(title, room));
        let (b, subtitle) = inv::best(&[self.body(), self.label()], subtitle, room);
        b.draw(ui, x, r.y + 34.0 * k, GOLD, &subtitle);

        draw_purse_plate(self, ui, currency);
        inv::close_button(ui, self.close, k);
    }

    /// A section heading over a plate starting at `x`, with a note
    /// right-aligned at `right`.
    pub(crate) fn draw_heading(
        &self,
        ui: &mut Ui,
        x: f32,
        right: f32,
        y: f32,
        text: &str,
        note: Option<(&str, Color)>,
    ) {
        let k = self.k();
        let t = self.title();
        let note_w = note.map_or(0.0, |(n, _)| self.label().width(n) + 16.0 * k);
        t.draw(ui, x, y, GOLD, &t.fit(text, right - x - note_w));
        if let Some((note, color)) = note {
            let room = (right - x) * 0.6;
            let note = self.label().fit(note, room);
            self.label()
                .draw_right(ui, right, y + 5.0 * k, color, &note);
        }
    }

    /// The status bar with its two lines.
    pub(crate) fn draw_status(
        &self,
        ui: &mut Ui,
        text: StatusText,
        message: Option<&str>,
        note: Option<(String, Color)>,
    ) {
        inv::leather_plate(ui, self.status, self.k());
        inv::status_lines(ui, &self.kit, self.status, text, message, note);
    }

    /// The key hints along the bottom: `full`, or `short` if it does not fit.
    pub(crate) fn draw_hints(&self, ui: &mut Ui, full: &str, short: &str) {
        let text = self.hints(full, short);
        let r = self.hints_rect(text);
        self.label().draw(ui, r.x, r.y, DIM_TEXT, text);
    }
}

/// The purse in the header: what the character holds, by a heap of coins.
fn draw_purse_plate(f: &TownFrame, ui: &mut Ui, currency: u64) {
    let k = f.k();
    let r = f.purse;
    inv::leather_plate(ui, r, k);
    let label = f.label();
    let cy = r.center().y;
    label.draw(
        ui,
        r.x + 12.0 * k,
        cy - label.height() / 2.0,
        DIM_TEXT,
        "Purse",
    );
    let (lt, text) = purse_text(f, currency);
    let right = r.right() - 12.0 * k;
    lt.draw_right(ui, right, (cy - lt.height() / 2.0).round(), GOLD, &text);
    let u = 2.0 * k;
    let icon = icons::GRID * u;
    let x = right - lt.width(&text) - 6.0 * k - icon;
    icons::draw(
        ui,
        Icon::Coins,
        x,
        (cy - icon / 2.0).round(),
        u,
        GOLD,
        Style::Full,
    );
}

/// The room in the purse's plate for the amount.
fn purse_room(f: &TownFrame) -> f32 {
    let k = f.k();
    let label = f.label().width("Purse");
    f.purse.w - (12.0 + 16.0 + 6.0 + 12.0) * k - label - icons::GRID * 2.0 * k
}

/// The purse's amount and its lettering: the names' size if it fits, else
/// small, else cut down.
fn purse_text(f: &TownFrame, currency: u64) -> (Lettering, String) {
    let text = currency.to_string();
    let room = purse_room(f);
    if f.body().width(&text) <= room {
        (f.body(), text)
    } else {
        let lt = f.small();
        let fit = lt.fit(&text, room);
        (lt, fit)
    }
}

/// A list of rows on a plate, scrolling when it has more than fit: where
/// the rows on show go, and the two buttons and the slim track that page it.
#[derive(Debug, Clone, PartialEq)]
pub struct ListLayout {
    pub plate: Rect,
    /// The rows on show, top to bottom.
    pub rows: Vec<Rect>,
    pub up: Rect,
    pub down: Rect,
    /// Between the buttons: where the rows on show lie in the whole list.
    pub track: Rect,
}

impl ListLayout {
    /// Rows `row_h` tall every `pitch` (design pixels) on `plate`, at pixel
    /// scale `k`.
    pub fn new(plate: Rect, row_h: f32, pitch: f32, k: f32) -> Self {
        let pad = 6.0 * k;
        let button = 18.0 * k;
        let bx = plate.right() - pad - button;
        let up = Rect::new(bx, plate.y + pad, button, button);
        let down = Rect::new(bx, plate.bottom() - pad - button, button, button);
        let track_y = up.bottom() + 4.0 * k;
        let track = Rect::new(
            bx + 7.0 * k,
            track_y,
            4.0 * k,
            (down.y - 4.0 * k - track_y).max(0.0),
        );
        let x = plate.x + pad;
        let row_w = bx - 6.0 * k - x;
        let (row_h, pitch) = (row_h * k, pitch * k);
        let n = ((plate.h - 2.0 * pad + pitch - row_h) / pitch)
            .floor()
            .max(1.0) as usize;
        let rows = (0..n)
            .map(|i| Rect::new(x, plate.y + pad + i as f32 * pitch, row_w, row_h))
            .collect();
        Self {
            plate,
            rows,
            up,
            down,
            track,
        }
    }

    /// How many rows are on show at once.
    pub fn visible(&self) -> usize {
        self.rows.len()
    }

    /// The row on show for entry `index` of the list, scrolled by `scroll`.
    pub fn row(&self, scroll: usize, index: usize) -> Option<Rect> {
        index
            .checked_sub(scroll)
            .and_then(|i| self.rows.get(i))
            .copied()
    }

    /// The entry of a list `len` long under `pos`, scrolled by `scroll`.
    pub fn hit(&self, pos: Vec2, scroll: usize, len: usize) -> Option<usize> {
        self.rows
            .iter()
            .position(|r| r.contains(pos))
            .map(|i| scroll + i)
            .filter(|&i| i < len)
    }

    /// The plate, the buttons (lit when there is more that way) and the
    /// track with where the rows on show lie.
    pub(crate) fn draw_frame(&self, ui: &mut Ui, k: f32, scroll: usize, len: usize) {
        inv::leather_plate(ui, self.plate, k);
        let more_up = scroll > 0;
        let more_down = scroll + self.visible() < len;
        scroll_button(ui, self.up, k, true, more_up);
        scroll_button(ui, self.down, k, false, more_down);
        let t = self.track;
        ui.rect(t.x, t.y, t.w, t.h, CELL_SHADE);
        if len > self.visible() && t.h > 0.0 {
            let start = scroll as f32 / len as f32;
            let size = self.visible() as f32 / len as f32;
            let y = (t.y + t.h * start).round();
            let h = (t.h * size).round().max(4.0 * k).min(t.bottom() - y);
            ui.rect(t.x, y, t.w, h, BRONZE);
        }
    }
}

/// A small raised button with an arrow up or down on it, bright when it
/// would do something.
fn scroll_button(ui: &mut Ui, b: Rect, k: f32, up: bool, live: bool) {
    let sign = if live { SHEEN } else { inv::SOOT };
    trim::button(ui, b, k, live);
    // A small triangle from four steps.
    let c = b.center();
    for i in 0..4 {
        let w = (2 + 2 * i) as f32 * k;
        let dy = if up { i as f32 } else { 3.0 - i as f32 } * k;
        ui.rect(c.x - w / 2.0, c.y - 2.0 * k + dy, w, k, sign);
    }
}

/// The first entry on show in a list `len` long with `visible` rows, moved
/// as little as it must to show `selected`.
pub fn scroll_to_show(scroll: usize, selected: usize, visible: usize, len: usize) -> usize {
    let visible = visible.max(1);
    let mut s = scroll;
    if selected < s {
        s = selected;
    } else if selected >= s + visible {
        s = selected + 1 - visible;
    }
    s.min(max_scroll(len, visible))
}

/// The furthest a list `len` long with `visible` rows can scroll.
pub fn max_scroll(len: usize, visible: usize) -> usize {
    len.saturating_sub(visible.max(1))
}

/// How many rows of a list a notch of the mouse wheel goes.
const WHEEL_ROWS: f32 = 3.0;

/// Scrolls a list `len` long with `visible` rows by `notches` of the wheel;
/// whether it moved. `part` keeps the part of a row turned and not yet gone.
pub(crate) fn wheel_scroll(
    scroll: &mut usize,
    part: &mut f32,
    notches: f32,
    visible: usize,
    len: usize,
) -> bool {
    if notches == 0.0 {
        return false;
    }
    *part -= notches * WHEEL_ROWS;
    let rows = part.trunc();
    *part -= rows;
    let end = max_scroll(len, visible) as f32;
    let to = *scroll as f32 + rows;
    if to < 0.0 || to > end {
        // Turned past an end, none of it is kept for the way back.
        *part = 0.0;
    }
    let to = to.clamp(0.0, end) as usize;
    std::mem::replace(scroll, to) != to
}

/// A line in the status bar for a while, as the inventory screen's.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Notice {
    text: Option<String>,
    left: f32,
}

impl Notice {
    pub(crate) fn say(&mut self, text: impl Into<String>) {
        self.text = Some(text.into());
        self.left = MESSAGE_TIME;
    }

    pub(crate) fn tick(&mut self, dt: f32) {
        if self.text.is_some() {
            self.left -= dt;
            if !(self.left > 0.0) {
                self.text = None;
            }
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }
}

/// The selection's frame: a brass frame just outside `r` with corner
/// ticks, as on the inventory screen.
pub(crate) fn draw_selection(ui: &mut Ui, r: Rect, k: f32) {
    trim::chosen(ui, r.inset(-3.0 * k), k, SELECT);
}

/// The mouse's frame: a thin bone one.
pub(crate) fn draw_hover(ui: &mut Ui, r: Rect, k: f32) {
    let o = r.inset(-2.0 * k);
    ui.rect_outline(o.x, o.y, o.w, o.h, k, BONE);
}

/// How wide a price is drawn: the coin and the amount in `lt`.
pub(crate) fn price_width(lt: Lettering, k: f32, price: u64) -> f32 {
    icons::GRID * k + 4.0 * k + lt.width(&price.to_string())
}

/// A price ending at `right` with its top at `y`: a small coin and the
/// amount in `lt`. Gold coin when `color` is gold, else in `color`.
pub(crate) fn draw_price(
    ui: &mut Ui,
    lt: Lettering,
    k: f32,
    right: f32,
    y: f32,
    price: u64,
    color: Color,
) {
    let text = price.to_string();
    lt.draw_right(ui, right, y, color, &text);
    let icon = icons::GRID * k;
    let x = right - lt.width(&text) - 4.0 * k - icon;
    let iy = (y + (lt.height() - icon) / 2.0).round();
    let style = if color == GOLD {
        Style::Full
    } else {
        Style::Mono(color)
    };
    icons::draw(ui, Icon::Coins, x, iy, k, color, style);
}

/// The status bar's note on what something costs when the purse holds
/// `held`: in gold if it is enough, else in red with how much is missing.
pub(crate) fn cost_note(what: &str, price: u64, held: u64) -> (String, Color) {
    if held >= price {
        (format!("{what} {price}"), GOLD)
    } else {
        (format!("{what} {price}, {} short", price - held), BAD)
    }
}

// ---------------------------------------------------------------------------
// The merchant's screen: layout
// ---------------------------------------------------------------------------

/// A goods row's height and the step from one to the next, at the design
/// size.
const GOODS_ROW: f32 = 48.0;
const GOODS_PITCH: f32 = 52.0;
/// The goods list never gets narrower than this, at the design size: the
/// pack takes more columns (and fewer rows) on a short window only while
/// the list keeps this much.
const MIN_LIST_W: f32 = 220.0;
/// The widest one of the tabs over the list gets.
const TAB_W: f32 = 180.0;
/// The gap between the two sides, with the divider in its middle.
const SIDE_GAP: f32 = 32.0;
/// Most pack cells in a row, as on the inventory screen; and fewest, so the
/// belt fits in one row under them.
const PACK_COLS: usize = 10;
const MIN_PACK_COLS: usize = BELT_SIZE;
/// What is worn, in the order it is shown: weapons, armour head to foot
/// (what hangs on the back after the shoulders it hangs from, and a lantern
/// after the belt it hangs at), jewellery.
pub const WORN: [Slot; 15] = [
    Slot::MainHand,
    Slot::OffHand,
    Slot::Head,
    Slot::Shoulders,
    Slot::Back,
    Slot::Chest,
    Slot::Hands,
    Slot::Waist,
    Slot::Lantern,
    Slot::Legs,
    Slot::Feet,
    Slot::Neck,
    Slot::RingLeft,
    Slot::RingRight,
    Slot::Trinket,
];
/// Worn cells in a row: two rows hold all fifteen.
const WORN_COLS: usize = 8;

/// The least sizes the screen is laid out at, with the pack in three rows, in
/// four and in five: the lower the window, the wider it has to be.
const LEAST: [(u32, u32); 3] = [(906, 542), (790, 600), (674, 658)];

/// The one of [`LEAST`] that has a window of `size` shrunk the least, which
/// is not at all wherever one of them fits.
fn least(size: (u32, u32)) -> (u32, u32) {
    let shrunk = |least| fitted(size, least).1;
    let better = |a, b| if shrunk(b) > shrunk(a) { b } else { a };
    LEAST.into_iter().fold(LEAST[0], better)
}

/// Where everything on the merchant's screen goes, for one screen size.
#[derive(Debug, Clone, PartialEq)]
pub struct ShopLayout {
    pub frame: TownFrame,
    /// The tabs over the list, in [`Shelf::ALL`] order.
    pub tabs: [Rect; Shelf::ALL.len()],
    /// The rows of the tab that is open.
    pub list: ListLayout,
    /// Pack cells in a row: 10 at the design size, more on a short window.
    pub pack_cols: usize,
    pub pack_plate: Rect,
    pub pack: [Rect; BACKPACK_SIZE],
    pub belt_plate: Rect,
    pub belt: [Rect; BELT_SIZE],
    /// What is worn, in [`WORN`] order, when there is room to show it.
    pub worn_plate: Option<Rect>,
    pub worn: Option<[Rect; WORN.len()]>,
    /// The line between the two sides.
    pub divider: Rect,
}

/// What the mouse is over on the merchant's screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopHit {
    Close,
    ScrollUp,
    ScrollDown,
    Tab(Shelf),
    /// A row of the list, by index into what its tab holds.
    Row(usize),
    /// One of the player's cells.
    Own(Place),
}

impl ShopLayout {
    pub fn new(w: u32, h: u32) -> Self {
        let frame = TownFrame::new(w, h);
        let k = frame.k();
        let c = frame.content;
        let step = (CELL + GAP) * k;
        let grid_w = |cols: usize| cols as f32 * step - GAP * k + 2.0 * PAD * k;
        let grid_h = |rows: usize| rows as f32 * step - GAP * k + 2.0 * PAD * k;
        let (head, section) = (HEAD_H * k, 12.0 * k);
        let belt_h = section + head + grid_h(1);
        let fits =
            |cols: usize| c.y + head + grid_h(BACKPACK_SIZE.div_ceil(cols)) + belt_h <= c.bottom();
        let gap = SIDE_GAP * k;
        let half = (c.w - gap) / 2.0;
        let mut cols = (((half - 2.0 * PAD * k + GAP * k) / step).floor() as usize)
            .clamp(MIN_PACK_COLS, PACK_COLS);
        while cols < PACK_COLS && !fits(cols) && c.w - gap - grid_w(cols + 1) >= MIN_LIST_W * k {
            cols += 1;
        }
        let right_w = grid_w(cols);
        let left_w = c.w - gap - right_w;
        let rx = c.right() - right_w;

        let pack_plate = Rect::new(
            rx,
            c.y + head,
            right_w,
            grid_h(BACKPACK_SIZE.div_ceil(cols)),
        );
        let cell = |plate: Rect, i: usize, per_row: usize| {
            Rect::new(
                plate.x + PAD * k + (i % per_row) as f32 * step,
                plate.y + PAD * k + (i / per_row) as f32 * step,
                CELL * k,
                CELL * k,
            )
        };
        let pack = std::array::from_fn(|i| cell(pack_plate, i, cols));
        let belt_plate = Rect::new(
            rx,
            pack_plate.bottom() + section + head,
            grid_w(BELT_SIZE),
            grid_h(1),
        );
        let belt = std::array::from_fn(|i| cell(belt_plate, i, BELT_SIZE));
        let worn_plate = Rect::new(
            rx,
            belt_plate.bottom() + section + head,
            grid_w(WORN_COLS),
            grid_h(WORN.len().div_ceil(WORN_COLS)),
        );
        let room = cols >= WORN_COLS && worn_plate.bottom() <= c.bottom();
        let worn_plate = room.then_some(worn_plate);
        let worn = worn_plate.map(|p| std::array::from_fn(|i| cell(p, i, WORN_COLS)));

        let list_plate = Rect::new(c.x, c.y + head, left_w, c.bottom() - c.y - head);
        let list = ListLayout::new(list_plate, GOODS_ROW, GOODS_PITCH, k);
        let tab_w = (left_w / 2.0).min(TAB_W * k).floor();
        let tabs = std::array::from_fn(|i| {
            Rect::new(c.x + i as f32 * tab_w, c.y, tab_w - 2.0 * k, head - 2.0 * k)
        });
        let divider = Rect::new((c.x + left_w + gap / 2.0).round(), c.y, k, c.h);
        Self {
            frame,
            tabs,
            list,
            pack_cols: cols,
            pack_plate,
            pack,
            belt_plate,
            belt,
            worn_plate,
            worn,
            divider,
        }
    }

    /// The cell of one of the player's places, if it is on the screen.
    pub fn cell(&self, place: Place) -> Option<Rect> {
        match place {
            Place::Backpack(i) => self.pack.get(i).copied(),
            Place::Belt(i) => self.belt.get(i).copied(),
            Place::Equipped(slot) => {
                let i = WORN.iter().position(|&s| s == slot)?;
                self.worn.map(|w| w[i])
            }
        }
    }

    /// Every one of the player's cells on the screen with its place: pack,
    /// belt, then what is worn.
    pub fn cells(&self) -> impl Iterator<Item = (Place, Rect)> + '_ {
        let pack = (0..BACKPACK_SIZE).map(|i| (Place::Backpack(i), self.pack[i]));
        let belt = (0..BELT_SIZE).map(|i| (Place::Belt(i), self.belt[i]));
        let worn = self
            .worn
            .into_iter()
            .flat_map(|w| WORN.into_iter().map(Place::Equipped).zip(w));
        pack.chain(belt).chain(worn)
    }

    /// What is under `pos`, with the open tab's list scrolled by `scroll`
    /// and `len` long.
    pub fn hit(&self, pos: Vec2, scroll: usize, len: usize) -> Option<ShopHit> {
        if self.frame.close.contains(pos) {
            return Some(ShopHit::Close);
        }
        if let Some(i) = self.tabs.iter().position(|r| r.contains(pos)) {
            return Some(ShopHit::Tab(Shelf::ALL[i]));
        }
        if self.list.up.contains(pos) {
            return Some(ShopHit::ScrollUp);
        }
        if self.list.down.contains(pos) {
            return Some(ShopHit::ScrollDown);
        }
        if let Some(i) = self.list.hit(pos, scroll, len) {
            return Some(ShopHit::Row(i));
        }
        self.cells()
            .find(|(_, r)| r.contains(pos))
            .map(|(p, _)| ShopHit::Own(p))
    }
}

/// The player's cell the selection moves to from `from` in `dir`: the
/// nearest cell centre that way, favouring ones in line, as on the
/// inventory screen. None if there is nothing that way.
fn step_own(layout: &ShopLayout, from: Place, dir: Dir) -> Option<Place> {
    let start = layout.cell(from)?;
    let c = start.center();
    let d = dir.vec();
    let mut best: Option<(f32, Place)> = None;
    for (place, rect) in layout.cells() {
        if place == from {
            continue;
        }
        let v = rect.center() - c;
        let along = v.dot(d);
        let across = (v - d * along).length();
        if along <= 1.0 || across > along * 2.75 {
            continue;
        }
        let score = along + across * 2.0;
        if best.is_none_or(|(s, _)| score < s) {
            best = Some((score, place));
        }
    }
    best.map(|(_, p)| p)
}

// ---------------------------------------------------------------------------
// The merchant's screen: state and input
// ---------------------------------------------------------------------------

/// What a tick of the screen produced for the game.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShopOutcome {
    /// The player closed the screen.
    pub close: bool,
    /// Coin the player spent on goods this tick.
    pub spent: u64,
    /// What the treasure they handed over for goods this tick is worth
    /// ([`crate::barter`]).
    pub bartered: u64,
    /// Coin the player was paid for goods this tick.
    pub earned: u64,
    /// What was done sounds like this, if the screen can say: see
    /// [`crate::touch`].
    pub heard: Option<Cue>,
}

/// What the keeper's side of the counter shows: one of its two tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shelf {
    /// Their own goods.
    ForSale,
    /// What the player has sold them this visit, the latest first.
    Buyback,
}

impl Shelf {
    /// Both, as the tabs stand from the left.
    pub const ALL: [Shelf; 2] = [Shelf::ForSale, Shelf::Buyback];

    /// What its tab says, before how many it holds.
    fn name(self) -> &'static str {
        match self {
            Shelf::ForSale => "For sale",
            Shelf::Buyback => "Buyback",
        }
    }

    fn items(self, stock: &Stock) -> &[Item] {
        match self {
            Shelf::ForSale => &stock.items,
            Shelf::Buyback => &stock.sold,
        }
    }

    /// Its row `i`.
    fn focus(self, i: usize) -> ShopFocus {
        match self {
            Shelf::ForSale => ShopFocus::Goods(i),
            Shelf::Buyback => ShopFocus::Sold(i),
        }
    }
}

/// The two sides of the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The keeper's: the open tab.
    Goods,
    /// The player's pack, belt and what they wear.
    Own,
}

/// What the selection, the mouse or the status bar is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopFocus {
    /// The merchant's goods, by index into the stock.
    Goods(usize),
    /// What the merchant was sold, by index into [`Stock::sold`].
    Sold(usize),
    /// One of the player's cells.
    Own(Place),
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct ShopScreen {
    /// Who is across the counter: whose prices and words these are.
    keeper: Keeper,
    side: Side,
    shelf: Shelf,
    /// The selected row of the open tab, and the selected cell of the
    /// player's: each side keeps its own, so crossing back finds it again.
    goods: usize,
    own: Place,
    /// The first of the open tab's rows on show.
    scroll: usize,
    /// The part of a row the wheel has turned and the list not yet gone.
    wheel: f32,
    notice: Notice,
    /// What is under the mouse, while the mouse is the latest thing used.
    hovered: Option<ShopFocus>,
    /// What the last click picked, for a second one to trade. Never what the
    /// keyboard or the screen itself chose: a first click must not spend.
    clicked: Option<ShopFocus>,
    /// The mouse, not the keyboard, is the latest thing used. Where it
    /// happens to be when the screen opens is not a use of it, unless that
    /// is on something.
    mouse_used: bool,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for ShopScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl ShopScreen {
    /// The merchant's screen.
    pub fn new() -> Self {
        Self::of(Keeper::Merchant)
    }

    /// The screen for trading with `keeper`.
    pub fn of(keeper: Keeper) -> Self {
        Self {
            keeper,
            side: Side::Goods,
            shelf: Shelf::ForSale,
            goods: 0,
            own: Place::Backpack(0),
            scroll: 0,
            wheel: 0.0,
            notice: Notice::default(),
            hovered: None,
            clicked: None,
            mouse_used: false,
            cursor: None,
            screen_size: Cell::new((inv::DESIGN_W, inv::DESIGN_H)),
        }
    }

    /// Call as the screen opens: it is kept while closed, and must not
    /// remember where the mouse was. It opens on what is for sale.
    pub fn opened(&mut self) {
        self.open_tab(Shelf::ForSale);
        self.cursor = None;
        self.keyboard_used();
    }

    /// Opens a tab, at its top. Does nothing if it is open already.
    fn open_tab(&mut self, shelf: Shelf) {
        if self.shelf != shelf {
            self.shelf = shelf;
            (self.goods, self.scroll, self.wheel) = (0, 0, 0.0);
            self.hovered = None;
            self.clicked = None;
        }
    }

    /// The keyboard takes over from the mouse, wherever that rests.
    fn keyboard_used(&mut self) {
        self.mouse_used = false;
        self.hovered = None;
        self.clicked = None;
    }

    #[cfg(test)]
    pub fn side(&self) -> Side {
        self.side
    }

    /// The keyboard selection.
    pub fn focus(&self) -> ShopFocus {
        match self.side {
            Side::Goods => self.shelf.focus(self.goods),
            Side::Own => ShopFocus::Own(self.own),
        }
    }

    /// What the status bar describes: what is under the mouse, else the
    /// selection.
    pub fn status_focus(&self) -> ShopFocus {
        self.hovered.unwrap_or(self.focus())
    }

    /// What the item card is about: what is under the mouse, or the
    /// selection if the keyboard was used last. None with the mouse off
    /// everything, so the card is not left lying over the pack.
    pub fn card_focus(&self) -> Option<ShopFocus> {
        if self.mouse_used {
            self.hovered
        } else {
            Some(self.focus())
        }
    }

    /// The first of the open tab's rows on show.
    #[cfg(test)]
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    #[cfg(test)]
    pub fn message(&self) -> Option<&str> {
        self.notice.text()
    }

    fn select(&mut self, focus: ShopFocus) {
        match focus {
            ShopFocus::Goods(i) => {
                self.open_tab(Shelf::ForSale);
                self.side = Side::Goods;
                self.goods = i;
            }
            ShopFocus::Sold(i) => {
                self.open_tab(Shelf::Buyback);
                self.side = Side::Goods;
                self.goods = i;
            }
            ShopFocus::Own(p) => {
                self.side = Side::Own;
                self.own = p;
            }
        }
    }

    /// Keeps the selection on something there is, and the goods selected
    /// on show.
    fn settle(&mut self, layout: &ShopLayout, len: usize, keep_in_view: bool) {
        self.goods = self.goods.min(len.saturating_sub(1));
        if layout.cell(self.own).is_none() {
            self.own = Place::Backpack(0);
        }
        let visible = layout.list.visible();
        self.scroll = if keep_in_view {
            scroll_to_show(self.scroll, self.goods, visible, len)
        } else {
            self.scroll.min(max_scroll(len, visible))
        };
        if let Some(ShopFocus::Goods(i) | ShopFocus::Sold(i)) = self.hovered
            && i >= len
        {
            self.hovered = None;
        }
    }

    /// Moves the keyboard selection one step `dir`.
    fn step(&mut self, layout: &ShopLayout, len: usize, dir: Dir) {
        match (self.side, dir) {
            (Side::Goods, Dir::Up) => self.goods = self.goods.saturating_sub(1),
            (Side::Goods, Dir::Down) => {
                self.goods = (self.goods + 1).min(len.saturating_sub(1));
            }
            (Side::Goods, Dir::Right) => self.side = Side::Own,
            (Side::Goods, Dir::Left) => {}
            (Side::Own, dir) => match step_own(layout, self.own, dir) {
                Some(p) => self.own = p,
                None if dir == Dir::Left => self.side = Side::Goods,
                None => {}
            },
        }
    }

    /// One tick. Buys and sells through [`crate::shop`], which changes
    /// `ch`'s inventory and currency and the merchant's `stock`.
    pub fn update(
        &mut self,
        ch: &mut Character,
        stock: &mut Stock,
        input: &ScreenInput,
        dt: f32,
    ) -> ShopOutcome {
        let mut out = ShopOutcome::default();
        self.notice.tick(dt);
        if input.close {
            out.close = true;
            return out;
        }
        let size = self.screen_size.get();
        let ((w, h), shrunk) = fitted(size, least(size));
        let layout = ShopLayout::new(w, h);
        let mut moved = false;
        if input.tab {
            self.open_tab(match self.shelf {
                Shelf::ForSale => Shelf::Buyback,
                Shelf::Buyback => Shelf::ForSale,
            });
            self.side = Side::Goods;
            moved = true;
        }
        let len = self.shelf.items(stock).len();
        self.settle(&layout, len, false);

        for (pressed, dir) in [
            (input.up, Dir::Up),
            (input.down, Dir::Down),
            (input.left, Dir::Left),
            (input.right, Dir::Right),
        ] {
            if pressed {
                self.step(&layout, len, dir);
                moved = true;
            }
        }
        if input.pick {
            self.side = match self.side {
                Side::Goods => Side::Own,
                Side::Own => Side::Goods,
            };
            moved = true;
        }
        if moved {
            self.keyboard_used();
            self.settle(&layout, len, true);
        }

        // The mouse: hovering picks the status bar's subject; a click picks,
        // a second click or a right click trades.
        let visible = layout.list.visible();
        let turned = wheel_scroll(&mut self.scroll, &mut self.wheel, input.wheel, visible, len);
        let mouse = input.cursor.map(|c| c / shrunk);
        let under = mouse.and_then(|c| layout.hit(c, self.scroll, len));
        let shelf = self.shelf;
        let focus_of = |hit: Option<ShopHit>| match hit {
            Some(ShopHit::Row(i)) => Some(shelf.focus(i)),
            Some(ShopHit::Own(p)) => Some(ShopFocus::Own(p)),
            _ => None,
        };
        if input.cursor != self.cursor || turned {
            self.hovered = focus_of(under);
            self.mouse_used |= self.hovered.is_some() || self.cursor.is_some();
        }
        self.mouse_used |= input.left_click || input.right_click;
        self.cursor = input.cursor;
        let page = visible.saturating_sub(1).max(1);
        match under {
            Some(ShopHit::Close) if input.left_click => {
                out.close = true;
                return out;
            }
            Some(ShopHit::Tab(shelf)) if input.left_click => {
                self.open_tab(shelf);
                self.side = Side::Goods;
            }
            Some(ShopHit::ScrollUp) if input.left_click => {
                self.scroll = self.scroll.saturating_sub(page);
            }
            Some(ShopHit::ScrollDown) if input.left_click => {
                self.scroll = (self.scroll + page).min(max_scroll(len, visible));
            }
            Some(hit) if input.left_click || input.right_click => {
                if let Some(focus) = focus_of(Some(hit)) {
                    let again = self.clicked == Some(focus);
                    self.select(focus);
                    self.hovered = Some(focus);
                    self.clicked = Some(focus);
                    if input.right_click || again {
                        self.trade(ch, stock, &mut out);
                        // The next goods may have moved up under the mouse.
                        self.clicked = None;
                    }
                }
            }
            _ => {}
        }

        if input.activate {
            self.keyboard_used();
            self.trade(ch, stock, &mut out);
        }
        self.settle(&layout, self.shelf.items(stock).len(), false);
        out
    }

    /// Buys the selected goods, buys back the selected thing sold, or sells
    /// the selected thing of the player's, and says how it went.
    fn trade(&mut self, ch: &mut Character, stock: &mut Stock, out: &mut ShopOutcome) {
        match self.focus() {
            ShopFocus::Goods(i) => {
                let goods = stock.items.get(i);
                let price = goods.map_or(0, |it| self.keeper.asks(ch, stock, it));
                let payment = Payment::of(ch, price).unwrap_or_default();
                let words = payment.words(ch);
                match self.keeper.buy(ch, stock, i) {
                    Ok(place) => {
                        out.spent += payment.coin;
                        out.bartered += payment.treasure;
                        let bought = ch.inventory.get(place);
                        out.heard = bought.map(|it| handle_cue(it, Handling::Traded));
                        let name = bought.map_or("it", |it| it.name.as_str());
                        let paid = words.unwrap_or_else(|| payment.coin.to_string());
                        self.notice.say(format!("Bought {name} for {paid}"));
                    }
                    Err(TradeError::CannotAfford) if traits::barters(ch) => {
                        self.refuse(out, barter::SHORT);
                    }
                    Err(e) => self.refuse(out, e.message()),
                }
            }
            ShopFocus::Sold(i) => {
                let had = ch.currency;
                match self.keeper.buy_back(ch, stock, i) {
                    Ok(place) => {
                        let paid = had - ch.currency;
                        out.spent += paid;
                        let back = ch.inventory.get(place);
                        out.heard = back.map(|it| handle_cue(it, Handling::Traded));
                        let name = back.map_or("it", |it| it.name.as_str());
                        self.notice.say(format!("Bought back {name} for {paid}"));
                    }
                    Err(e) => self.refuse(out, e.message()),
                }
            }
            ShopFocus::Own(Place::Equipped(slot)) => match ch.inventory.equipped(slot) {
                Some(_) => self.refuse(out, WORN_NOT_SOLD),
                None => self.refuse(out, TradeError::Nothing.message()),
            },
            ShopFocus::Own(place) => {
                let sold = ch.inventory.get(place);
                let name = sold.map(|it| it.name.clone());
                let handled = sold.map(|it| handle_cue(it, Handling::Traded));
                match self.keeper.sell(ch, stock, place) {
                    Ok(paid) => {
                        out.earned += paid;
                        out.heard = handled;
                        let name = name.unwrap_or_default();
                        self.notice.say(format!("Sold {name} for {paid}"));
                    }
                    Err(e) => self.refuse(out, e.message()),
                }
            }
        }
    }

    /// Says why something will not be done.
    fn refuse(&mut self, out: &mut ShopOutcome, why: &str) {
        self.notice.say(why);
        out.heard = Some(refused_cue());
    }

    // -----------------------------------------------------------------------
    // Drawing
    // -----------------------------------------------------------------------

    /// Draws the whole screen over whatever is already in `ui`, for a
    /// character facing the floor at `depth`: what armour on offer would
    /// turn is measured against the blows struck there.
    pub fn draw(&self, ui: &mut Ui, ch: &Character, stock: &Stock, depth: u32) {
        self.screen_size.set(ui.size());
        ui.at_least(least(ui.size()), |ui| self.draw_whole(ui, ch, stock, depth));
    }

    /// [`ShopScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, ch: &Character, stock: &Stock, depth: u32) {
        let l = ShopLayout::new(ui.width(), ui.height());
        let f = &l.frame;
        let k = f.k();
        f.draw_base(ui);
        ui.rect(
            l.divider.x,
            l.divider.y,
            l.divider.w,
            l.divider.h,
            BRONZE_DK,
        );
        f.draw_header(
            ui,
            Portrait::Coins,
            self.keeper.def().name,
            self.keeper.def().trade,
            ch.currency,
        );

        // The open tab.
        let items = self.shelf.items(stock);
        let len = items.len();
        // The list may have scrolled further than a redrawn, longer list
        // shows; keep to what there is.
        let scroll = self.scroll.min(max_scroll(len, l.list.visible()));
        for (shelf, r) in Shelf::ALL.into_iter().zip(l.tabs) {
            draw_tab(f, ui, r, shelf, stock, shelf == self.shelf);
        }
        let lp = l.list.plate;
        l.list.draw_frame(ui, k, scroll, len);
        if len == 0 {
            let c = lp.center();
            let b = f.body();
            let none = match self.shelf {
                Shelf::ForSale => "Sold out",
                Shelf::Buyback => "Nothing to buy back",
            };
            b.draw_centered(ui, c.x, c.y - b.height() / 2.0, FAINT, none);
        }
        for (i, row) in l.list.rows.iter().enumerate() {
            let index = scroll + i;
            let Some(item) = items.get(index) else {
                break;
            };
            let (price, means) = asked(self.keeper, ch, stock, self.shelf, item);
            let says = if stock.is_unknown(item) {
                black_market::sort_of(item)
            } else {
                item.summary()
            };
            draw_goods_row(f, ui, *row, &stock.shown(item), &says, price, means);
            let next = index + 1 < len && i + 1 < l.list.visible();
            if next {
                let y = row.bottom() + (GOODS_PITCH - GOODS_ROW) / 2.0 * k;
                ui.rect(row.x, y, row.w, k, CELL_SHADE);
            }
        }

        // The player's side.
        let pp = l.pack_plate;
        let free = ch.inventory.free_backpack_cells();
        let note = format!("{free} of {BACKPACK_SIZE} free");
        let color = if free == 0 { BAD } else { DIM_TEXT };
        let y = pp.y - HEAD_H * k;
        f.draw_heading(ui, pp.x, pp.right(), y, "Your pack", Some((&note, color)));
        inv::leather_plate(ui, pp, k);
        let bp = l.belt_plate;
        f.draw_heading(ui, bp.x, pp.right(), bp.y - HEAD_H * k, "Belt", None);
        inv::leather_plate(ui, bp, k);
        if let Some(wp) = l.worn_plate {
            let y = wp.y - HEAD_H * k;
            let note = Some(("Not for sale", FAINT));
            f.draw_heading(ui, wp.x, wp.right(), y, "Worn", note);
            inv::leather_plate(ui, wp, k);
        }
        for (place, rect) in l.cells() {
            inv::draw_cell(ui, &f.kit, ch, place, rect, false);
        }

        let target = self.status_focus();
        // The treasure that would be handed over for the goods looked at.
        for place in handed_over(self.keeper, ch, stock, target) {
            if let Some(r) = l.cell(place) {
                let o = r.inset(-k);
                ui.rect_outline(o.x, o.y, o.w, o.h, 2.0 * k, GOLD);
            }
        }

        // The status bar, the hints, and the selection and mouse frames.
        let text = status_for(self.keeper, ch, stock, target);
        f.draw_status(ui, text, self.notice.text(), None);
        f.draw_hints(ui, SHOP_HINTS, SHOP_HINTS_SHORT);
        let rect_of = |focus: ShopFocus| match focus {
            ShopFocus::Goods(i) | ShopFocus::Sold(i) if i < len => l.list.row(scroll, i),
            ShopFocus::Goods(_) | ShopFocus::Sold(_) => None,
            ShopFocus::Own(p) => l.cell(p),
        };
        if let Some(r) = rect_of(self.focus()) {
            draw_selection(ui, r, k);
        }
        if let Some(h) = self.hovered.filter(|&h| h != self.focus())
            && let Some(r) = rect_of(h)
        {
            draw_hover(ui, r, k);
        }

        // The item under the mouse or the selection, goods or the player's
        // own, shows its card beside it, as in the inventory.
        if let Some(focus) = self.card_focus()
            && let Some(r) = rect_of(focus)
            && let Some(card) = card_for(f, ch, stock, focus, depth, r)
        {
            inv::draw_item_card(ui, &card, k);
        }
    }
}

/// What the status bar says when worn gear is to be sold.
pub const WORN_NOT_SOLD: &str = "Take it off to sell it";

/// The key hints, and a shorter line for a small window.
pub const SHOP_HINTS: &str = "I/Esc close   Arrows move   Space other side   Tab buyback   Enter buy/sell   Click twice or right click buy/sell";
pub const SHOP_HINTS_SHORT: &str =
    "Esc close   Arrows move   Space other side   Tab buyback   Enter buy/sell";

/// What is asked for `item`, on `shelf`, and what `ch` has to meet it with:
/// treasure counts for goods, and only coin buys a thing back.
fn asked(keeper: Keeper, ch: &Character, stock: &Stock, shelf: Shelf, item: &Item) -> (u64, u64) {
    match shelf {
        Shelf::ForSale => (keeper.asks(ch, stock, item), barter::means(ch)),
        Shelf::Buyback => (keeper.sell_price(item).unwrap_or(0), ch.currency),
    }
}

/// A tab over the list: its name and how many it holds, bright when it is
/// `open`.
fn draw_tab(f: &TownFrame, ui: &mut Ui, r: Rect, shelf: Shelf, stock: &Stock, open: bool) {
    let k = f.k();
    trim::button(ui, r, k, open);
    let text = format!("{} {}", shelf.name(), shelf.items(stock).len());
    // Both in the same lettering, whatever each holds.
    let longest = format!("{} 99", Shelf::ForSale.name());
    let lt = if f.body().width(&longest) <= r.w - 8.0 * k {
        f.body()
    } else {
        f.label()
    };
    let color = if open { SHEEN } else { DIM_TEXT };
    let c = r.center();
    lt.draw_centered(ui, c.x, (c.y - lt.height() / 2.0).round(), color, &text);
}

/// One of the merchant's goods: its well and icon, its name in its
/// rarity's colour, what it `says` it is, and its price, red when the purse
/// falls short, with by how much.
fn draw_goods_row(
    f: &TownFrame,
    ui: &mut Ui,
    r: Rect,
    item: &Item,
    says: &str,
    price: u64,
    held: u64,
) {
    let k = f.k();
    let well = Rect::new(r.x, r.y, r.h, r.h);
    inv::draw_item_well(ui, &f.kit, well, item);
    if !item.enchants.is_empty() {
        inv::draw_enchant_mark(ui, well, k);
    }

    let short = held < price;
    let (body, small) = (f.body(), f.small());
    let right = r.right() - 8.0 * k;
    let color = if short { BAD } else { GOLD };
    let line1 = r.y + 4.0 * k;
    let line2 = r.y + 28.0 * k;
    draw_price(ui, body, k, right, line1, price, color);
    let mut block = price_width(body, k, price);
    if short {
        let need = format!("{} short", price - held);
        small.draw_right(ui, right, line2, BAD, &need);
        block = block.max(small.width(&need));
    }
    let x = well.right() + 12.0 * k;
    let room = right - block - 16.0 * k - x;
    body.draw(
        ui,
        x,
        line1,
        inv::item_color(item),
        &body.fit(&item.name, room),
    );
    let summary = small.fit(says, room);
    small.draw(ui, x, line2, DIM_TEXT, &summary);
}

/// The card for `focus`, shown at `at`, for a character facing the floor at
/// `depth`: all there is to know of the item, as the inventory's card says
/// it, and for gear what wearing it would change. None where there is
/// nothing.
fn card_for(
    f: &TownFrame,
    ch: &Character,
    stock: &Stock,
    focus: ShopFocus,
    depth: u32,
    at: Rect,
) -> Option<inv::ItemCard> {
    // Clear of the status bar and its messages.
    let p = f.panel;
    let bounds = Rect::new(p.x, p.y, p.w, f.status.y - p.y);
    match focus {
        ShopFocus::Goods(i) => {
            let item = stock.items.get(i)?;
            if stock.is_unknown(item) {
                return Some(inv::unknown_card(&f.kit, item, at, bounds));
            }
            Some(goods_card(f, ch, item, depth, at, bounds))
        }
        ShopFocus::Sold(i) => {
            let item = stock.sold.get(i)?;
            Some(goods_card(f, ch, item, depth, at, bounds))
        }
        ShopFocus::Own(place) => inv::place_card(&f.kit, ch, place, depth, at, bounds),
    }
}

/// The card of a known `item` on the keeper's side of the counter.
fn goods_card(
    f: &TownFrame,
    ch: &Character,
    item: &Item,
    depth: u32,
    at: Rect,
    bounds: Rect,
) -> inv::ItemCard {
    let standing = goods_standing(ch, item, depth);
    let thief = traits::shunned(ch);
    inv::item_card(&f.kit, item, thief, &standing, at, bounds)
}

/// What the status bar says about `focus`, dealing with the merchant.
#[cfg(test)]
fn status(ch: &Character, stock: &Stock, focus: ShopFocus) -> StatusText {
    status_for(Keeper::Merchant, ch, stock, focus)
}

/// What the status bar says about `focus`, dealing with `keeper`: the item's
/// name and, on the right, the price to pay or to be paid, or their word for
/// what they will not take. What the item is, its card says. Under the name,
/// for one who pays in treasure, what they would hand over for it.
fn status_for(keeper: Keeper, ch: &Character, stock: &Stock, focus: ShopFocus) -> StatusText {
    let (item, price) = match focus {
        ShopFocus::Goods(i) => match stock.items.get(i) {
            Some(item) => {
                let price = keeper.asks(ch, stock, item);
                (
                    stock.shown(item),
                    cost_note("Price", price, barter::means(ch)),
                )
            }
            None => {
                let name = keeper.def().name.to_string();
                let left = "Nothing left for sale".to_string();
                return (name, DIM_TEXT, left, Vec::new());
            }
        },
        ShopFocus::Sold(i) => match stock.sold.get(i) {
            Some(item) => {
                let (price, held) = asked(keeper, ch, stock, Shelf::Buyback, item);
                (Cow::Borrowed(item), cost_note("Buy back for", price, held))
            }
            None => {
                let name = keeper.def().name.to_string();
                let left = "What you sell can be bought back until you leave town".to_string();
                return (name, DIM_TEXT, left, Vec::new());
            }
        },
        ShopFocus::Own(place) => match ch.inventory.get(place) {
            Some(item) => match place {
                Place::Equipped(_) => {
                    let worn = (WORN_NOT_SOLD.to_string(), DIM_TEXT);
                    (Cow::Borrowed(item), worn)
                }
                _ => {
                    let note = sale_note(keeper, item, traits::shunned(ch));
                    (Cow::Borrowed(item), note)
                }
            },
            None => {
                let name = match place {
                    Place::Equipped(slot) => slot.name(),
                    Place::Backpack(_) => "Pack",
                    Place::Belt(_) => "Belt",
                };
                let empty = "Empty".to_string();
                return (name.to_string(), DIM_TEXT, empty, Vec::new());
            }
        },
    };
    let color = inv::item_color(&item);
    let detail = barter_note(keeper, ch, stock, &item, focus);
    (item.name.clone(), color, detail, vec![price])
}

/// What the status bar says under the name of `item` to one who pays in
/// treasure: what they would hand over for it, or what a treasure of theirs
/// counts for. Nothing to anyone else.
fn barter_note(
    keeper: Keeper,
    ch: &Character,
    stock: &Stock,
    item: &Item,
    focus: ShopFocus,
) -> String {
    if !traits::barters(ch) {
        return String::new();
    }
    match focus {
        ShopFocus::Goods(_) => match Payment::of(ch, keeper.asks(ch, stock, item)) {
            Some(payment) => payment
                .words(ch)
                .map_or_else(String::new, |words| format!("You hand over {words}")),
            None => format!("Your treasure and coin come to {}", barter::means(ch)),
        },
        ShopFocus::Own(_) if item.is_valuable() => {
            format!("Pays for {} of anyone's goods", shop::value(item))
        }
        ShopFocus::Own(_) | ShopFocus::Sold(_) => String::new(),
    }
}

/// Where the treasure lies that `ch` would hand over for the goods at
/// `focus`: none for what they cannot pay for, or for coin alone.
fn handed_over(keeper: Keeper, ch: &Character, stock: &Stock, focus: ShopFocus) -> Vec<Place> {
    let ShopFocus::Goods(i) = focus else {
        return Vec::new();
    };
    stock
        .items
        .get(i)
        .and_then(|item| Payment::of(ch, keeper.asks(ch, stock, item)))
        .map_or_else(Vec::new, |payment| payment.pieces)
}

/// What the status bar says `keeper` would pay for `item`, or that they will
/// not take it; and where it would fetch more, if another keeper pays more
/// for it, so nobody sells a gold brooch to the merchant unawares. A Thief
/// (`thief`) is told only of those who would trade with them.
pub(crate) fn sale_note(keeper: Keeper, item: &Item, thief: bool) -> (String, Color) {
    let Some(paid) = keeper.sell_price(item) else {
        return (keeper.def().refusal.to_string(), DIM_TEXT);
    };
    let (best, most) = Keeper::best_for_whom(item, thief);
    if best != keeper && most > paid {
        let who = best.def().name.to_ascii_lowercase();
        (format!("Sells for {paid}  (the {who} pays {most})"), GOLD)
    } else {
        (format!("Sells for {paid}"), GOLD)
    }
}

/// How `item`, one of a keeper's goods, stands to what the character wears,
/// facing the floor at `depth`, as its card ends ([`inv::worn_standing`]).
fn goods_standing(ch: &Character, item: &Item, depth: u32) -> Vec<Vec<(String, Color)>> {
    // As if it were in the pack: make room for it if there is none.
    let mut trial = ch.clone();
    if trial.inventory.free_backpack_cells() == 0 {
        trial.inventory.clear(Place::Backpack(0));
    }
    match trial.inventory.add(item.clone()) {
        Ok(place) => inv::worn_standing(&trial, place, depth),
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{Attributes, ItemId, ItemIds, ItemKind, Rarity, WeaponKind},
        loot::Smith,
        relics::Relic,
        rng::Rng,
    };

    /// The sizes the town's screens are checked at: the design, a common
    /// bigger screen, two that scale it up, and two small windows.
    pub(crate) const SIZES: [(u32, u32); 6] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1024, 768),
        (800, 600),
    ];

    /// The least sizes the merchant's screen is laid out at, a wide window
    /// that needs no shrinking, and some that are smaller.
    const SMALL: [(u32, u32); 8] = [
        LEAST[0],
        LEAST[1],
        LEAST[2],
        (1024, 576),
        (800, 500),
        (640, 400),
        (300, 900),
        (300, 200),
    ];

    /// The size the merchant's screen is laid out at in a window of `size`,
    /// and what it is shrunk by.
    fn laid_out(size: (u32, u32)) -> ((u32, u32), f32) {
        fitted(size, least(size))
    }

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

    /// A merchant's goods made by hand: gear of every rarity, a two-hander,
    /// a ring and potions, `n` in all.
    fn stock_of(n: usize, class: Class) -> Stock {
        let mut rng = Rng::for_floor(7, 3, 0xBEEF);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, class, 3);
        let items = (0..n)
            .map(|i| match i % 6 {
                0 => smith.health_potion(),
                1 => smith.weapon(WeaponKind::Greataxe, Rarity::Rare),
                2 => smith.armour(Slot::Head, Rarity::Uncommon),
                3 => smith.jewel(ItemKind::Ring, Rarity::Epic),
                4 => smith.mana_potion(),
                _ => smith.gear(Rarity::ALL[i % 5]),
            })
            .collect();
        Stock::of(items)
    }

    /// A Ranger with a few things in the pack and on the belt, wearing a
    /// helm, with `coin` to spend.
    fn shopper(coin: u64) -> Character {
        let mut ch = Character::new("Tester", Class::Ranger);
        let mut rng = Rng::for_floor(11, 2, 0xF00D);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Ranger, 2);
        for item in [
            smith.weapon(WeaponKind::Sword, Rarity::Uncommon),
            smith.armour(Slot::Chest, Rarity::Common),
            smith.jewel(ItemKind::Ring, Rarity::Rare),
            smith.armour(Slot::Head, Rarity::Common),
            smith.health_potion(),
        ] {
            ch.inventory.add(item).expect("room");
        }
        ch.inventory.equip(Place::Backpack(3)).expect("helm on");
        ch.inventory
            .move_item(Place::Backpack(4), Place::Belt(1))
            .expect("potion on the belt");
        ch.currency = coin;
        ch
    }

    #[test]
    fn an_unidentified_piece_shows_its_sort_and_its_price_and_nothing_else() {
        let mut ch = Character::new("Tester", Class::Rogue);
        ch.run_trait = Some(traits::Trait::Thief);
        ch.currency = 5_000;
        let keeper = Keeper::Smuggler;
        let mut stock = keeper.for_visit(3, 2, Class::Rogue, &mut ItemIds::new());
        let at = stock
            .items
            .iter()
            .position(|i| stock.is_unknown(i) && i.rarity > Rarity::Common)
            .unwrap();
        let item = stock.items[at].clone();
        let (name, color, detail, tag) = status_for(keeper, &ch, &stock, ShopFocus::Goods(at));
        assert_eq!(name, black_market::masked(&item).name);
        assert_ne!(name, item.name);
        assert_eq!(color, inv::rarity_color(Rarity::Common));
        assert_eq!(detail, "");
        let price = black_market::unknown_price(&item);
        assert_eq!(tag, [(format!("Price {price}"), GOLD)]);
        // The card is the same whatever the piece turns out to be.
        let mut plain = stock.clone();
        plain.items[at] = black_market::masked(&item);
        for (w, h) in SIZES {
            let f = TownFrame::new(w, h);
            let cell = Rect::new(f.panel.x + 40.0, f.panel.y + 120.0, 40.0, 40.0);
            let mut quads = [&stock, &plain].map(|stock| {
                let focus = ShopFocus::Goods(at);
                let card = card_for(&f, &ch, stock, focus, 6, cell).unwrap();
                let mut ui = Ui::new(w, h);
                inv::draw_item_card(&mut ui, &card, f.k());
                ui.quad_count()
            });
            assert_eq!(quads[0], quads[1], "{w}x{h}");
            quads.sort_unstable();
            assert!(quads[0] > 0);
            assert!(drawn(&ShopScreen::of(keeper), &ch, &stock, w, h) > 300);
        }
        // Bought, it says what it is.
        let mut screen = ShopScreen::of(keeper);
        screen.select(ShopFocus::Goods(at));
        let out = screen.update(&mut ch, &mut stock, &press(|i| i.activate = true), 0.1);
        assert_eq!(out.spent, price);
        let said = screen.message().unwrap();
        assert!(said.contains(&item.name), "{said}");
        // What a Thief carries sells to nobody but the trader, and its card
        // names no one else.
        let place = Place::Backpack(0);
        let (_, _, _, tag) = status_for(keeper, &ch, &stock, ShopFocus::Own(place));
        assert!(tag[0].0.starts_with("Sells for ") && !tag[0].0.contains("pays"));
        let facts = crate::item_facts::facts_for(&item, true);
        let sells = &facts.last().unwrap().text;
        assert!(sells.ends_with("coin to the black market"), "{sells}");
    }

    #[test]
    fn what_treasure_will_be_handed_over_is_said_before_it_is() {
        use crate::items::Valuable;
        let mut ch = Character::new("Tester", Class::Rogue);
        ch.run_trait = Some(traits::Trait::Barter);
        let mut rng = Rng::new(4);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Rogue, 1);
        let potion = smith.health_potion();
        let price = shop::buy_price(&potion);
        for what in [Valuable::Circlet, Valuable::Comb, Valuable::Brooch] {
            ch.inventory
                .add(smith.valuable_of(what, Rarity::Common))
                .unwrap();
        }
        let dagger = smith.weapon(WeaponKind::Dagger, Rarity::Rare);
        let mut stock = Stock::of(vec![potion, dagger]);
        // Nothing is said of treasure to one who pays in coin.
        ch.run_trait = None;
        assert_eq!(status(&ch, &stock, ShopFocus::Goods(0)).2, "");
        assert!(handed_over(Keeper::Merchant, &ch, &stock, ShopFocus::Goods(0)).is_empty());
        ch.run_trait = Some(traits::Trait::Barter);

        let payment = Payment::of(&ch, price).unwrap();
        assert!(!payment.pieces.is_empty());
        let (_, _, said, tag) = status(&ch, &stock, ShopFocus::Goods(0));
        assert_eq!(
            said,
            format!("You hand over {}", payment.words(&ch).unwrap())
        );
        assert_eq!(tag, [(format!("Price {price}"), GOLD)]);
        // The very pieces it marks in the pack are the ones that go.
        let marked = handed_over(Keeper::Merchant, &ch, &stock, ShopFocus::Goods(0));
        assert_eq!(marked, payment.pieces);
        // A treasure of theirs says what it counts for, the dagger how far
        // short they are.
        let (_, _, said, _) = status(&ch, &stock, ShopFocus::Own(Place::Backpack(0)));
        assert!(said.starts_with("Pays for "), "{said}");
        let (_, _, said, tag) = status(&ch, &stock, ShopFocus::Goods(1));
        assert!(said.ends_with(&barter::means(&ch).to_string()), "{said}");
        assert!(tag[0].0.ends_with("short") && tag[0].1 == BAD);
        for (w, h) in SIZES {
            assert!(drawn(&ShopScreen::new(), &ch, &stock, w, h) > 300);
            // What it says fits the bar at every size.
            let f = TownFrame::new(w, h);
            let line = "You hand over 12 treasures worth 1284 and 326 coin, 12 over";
            let room = f.status.w - 24.0 * f.k();
            let lt = inv::status_detail_lettering(&f.kit, line, room);
            assert!(lt.width(line) <= room, "{w}x{h}");
        }

        let mut screen = ShopScreen::new();
        let enter = press(|i| i.activate = true);
        let out = screen.update(&mut ch, &mut stock, &enter, 0.1);
        assert_eq!((out.spent, out.bartered), (0, payment.treasure));
        let said = screen.message().unwrap().to_string();
        assert!(said.contains("worth"), "{said}");
        // And one that is out of reach says what is missing is not coin
        // alone.
        let out = screen.update(&mut ch, &mut stock, &enter, 0.1);
        assert_eq!(out.bartered, 0);
        assert_eq!(screen.message(), Some(barter::SHORT));
    }

    fn drawn(s: &ShopScreen, ch: &Character, stock: &Stock, w: u32, h: u32) -> usize {
        let mut ui = Ui::new(w, h);
        s.draw(&mut ui, ch, stock, 1);
        ui.quad_count()
    }

    #[test]
    fn the_layout_fits_every_size() {
        for size in SIZES.into_iter().chain(SMALL) {
            let ((w, h), _) = laid_out(size);
            let l = ShopLayout::new(w, h);
            let f = &l.frame;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&f.panel), "{w}x{h}: panel {:?}", f.panel);
            let hints = f.hints_rect(f.hints(SHOP_HINTS, SHOP_HINTS_SHORT));
            let mut parts: Vec<(String, Rect)> = vec![
                ("close".into(), f.close),
                ("portrait".into(), f.portrait),
                ("purse".into(), f.purse),
                ("status".into(), f.status),
                ("hints".into(), hints),
                ("list".into(), l.list.plate),
                ("pack".into(), l.pack_plate),
                ("belt".into(), l.belt_plate),
                ("for sale".into(), l.tabs[0]),
                ("buyback".into(), l.tabs[1]),
            ];
            if let Some(wp) = l.worn_plate {
                parts.push(("worn".into(), wp));
            }
            for (name, r) in &parts {
                assert!(f.panel.encloses(r), "{w}x{h}: {name} outside the panel");
            }
            for (i, (a, ra)) in parts.iter().enumerate() {
                for (b, rb) in &parts[i + 1..] {
                    assert!(!ra.overlaps(rb), "{w}x{h}: {a} on {b}");
                }
            }
            // The list and the plates keep to the content, clear of the
            // divider between the sides.
            for (name, r) in &parts[5..] {
                assert!(f.content.encloses(r), "{w}x{h}: {name} past the content");
                assert!(!r.overlaps(&l.divider), "{w}x{h}: {name} on the divider");
            }
            // Rows and cells lie on their plates and clear of each other.
            for r in &l.list.rows {
                assert!(l.list.plate.encloses(r), "{w}x{h}: a row off its plate");
                assert!(!r.overlaps(&l.list.up) && !r.overlaps(&l.list.down));
            }
            for pair in l.list.rows.windows(2) {
                assert!(pair[0].bottom() < pair[1].y, "{w}x{h}: rows touch");
            }
            for b in [l.list.up, l.list.down, l.list.track] {
                assert!(l.list.plate.encloses(&b), "{w}x{h}: {b:?}");
            }
            let cells: Vec<_> = l.cells().collect();
            for (i, (pa, a)) in cells.iter().enumerate() {
                let plate = match pa {
                    Place::Backpack(_) => l.pack_plate,
                    Place::Belt(_) => l.belt_plate,
                    Place::Equipped(_) => l.worn_plate.expect("worn shown"),
                };
                assert!(plate.encloses(a), "{w}x{h}: {pa:?} off its plate");
                for (pb, b) in &cells[i + 1..] {
                    assert!(!a.overlaps(b), "{w}x{h}: {pa:?} on {pb:?}");
                }
            }
            let rows = if h < 600 { 5 } else { 6 };
            assert!(l.list.visible() >= rows, "{w}x{h}: under {rows} rows");
            assert!(l.list.plate.w >= MIN_LIST_W * f.k() - 0.5, "{w}x{h}");
        }
        // At the design size: the pack as on the inventory screen, eight
        // goods on show, and what is worn.
        let l = ShopLayout::new(1280, 720);
        assert_eq!(l.pack_cols, PACK_COLS);
        assert_eq!(l.list.visible(), 8);
        assert!(l.worn.is_some());
        assert_eq!(ShopLayout::new(2560, 1440).frame.scale, 2);
        assert_eq!(
            ShopLayout::new(2560, 1440).list.visible(),
            l.list.visible(),
            "the same design, twice the size"
        );
    }

    #[test]
    fn it_is_shrunk_only_where_it_does_not_fit() {
        for size in SIZES.into_iter().chain(LEAST).chain([(1024, 576)]) {
            assert_eq!(laid_out(size), (size, 1.0));
        }
        let fits = |w, h| {
            let l = ShopLayout::new(w, h);
            l.list.plate.w >= MIN_LIST_W && l.frame.content.encloses(&l.belt_plate)
        };
        for (w, h) in LEAST {
            assert!(fits(w, h), "{w}x{h}");
            assert!(!fits(w - 1, h), "{w}x{h} could be narrower");
            assert!(!fits(w, h - 1), "{w}x{h} could be lower");
        }
    }

    #[test]
    fn a_card_fits_over_the_status_bar_in_a_small_window() {
        let ch = shopper(0);
        let kit = crate::loot::enchanted_kit(Class::Ranger, 30, 5, &mut ItemIds::new());
        let stock = Stock::of(kit);
        for size in SMALL {
            let ((w, h), _) = laid_out(size);
            let l = ShopLayout::new(w, h);
            for i in 0..stock.items.len() {
                let row = l.list.rows[i % l.list.visible()];
                let card = card_for(&l.frame, &ch, &stock, ShopFocus::Goods(i), 30, row).unwrap();
                assert!(l.frame.panel.encloses(&card.rect), "{size:?}: {i}");
                assert!(!card.rect.overlaps(&l.frame.status), "{size:?}: {i}");
            }
        }
    }

    #[test]
    fn a_relic_bought_back_shows_its_card_whole_in_any_window() {
        let ch = shopper(0);
        let (mut rng, mut ids) = (Rng::new(9), ItemIds::starting_at(500));
        let mut stock = Stock::default();
        for relic in Relic::ALL {
            let item = crate::loot::relic(relic, Class::Ranger, 30, &mut rng, &mut ids);
            stock.sold.push(item);
        }
        for size in SMALL.into_iter().chain(SIZES) {
            let ((w, h), _) = laid_out(size);
            let l = ShopLayout::new(w, h);
            for (i, relic) in Relic::ALL.into_iter().enumerate() {
                let row = l.list.rows[i % l.list.visible()];
                let card = card_for(&l.frame, &ch, &stock, ShopFocus::Sold(i), 30, row).unwrap();
                assert!(l.frame.panel.encloses(&card.rect), "{size:?}: {relic:?}");
                assert!(!card.rect.overlaps(&l.frame.status), "{size:?}: {relic:?}");
                let texts: Vec<&str> = card.texts.iter().map(|t| t.text.as_str()).collect();
                let said = texts.join(" ");
                assert!(said.contains(relic.def().rule) && said.contains(relic.def().catch));
                let (name, color, ..) = status(&ch, &stock, ShopFocus::Sold(i));
                assert_eq!((name.as_str(), color), (relic.def().name, inv::RELIC));
            }
        }
    }

    #[test]
    fn hits_find_every_row_and_cell() {
        for (w, h) in SIZES {
            let l = ShopLayout::new(w, h);
            let len = l.list.visible() + 5;
            for scroll in [0, 3] {
                for (i, r) in l.list.rows.iter().enumerate() {
                    let hit = l.hit(r.center(), scroll, len);
                    assert_eq!(hit, Some(ShopHit::Row(scroll + i)), "{w}x{h}");
                }
            }
            // Rows past the end of the list are not there.
            assert_eq!(l.hit(l.list.rows[1].center(), 0, 1), None);
            for (p, r) in l.cells() {
                assert_eq!(l.hit(r.center(), 0, len), Some(ShopHit::Own(p)));
                assert_eq!(l.cell(p), Some(r));
            }
            for (shelf, r) in Shelf::ALL.into_iter().zip(l.tabs) {
                assert_eq!(l.hit(r.center(), 0, len), Some(ShopHit::Tab(shelf)));
            }
            assert_eq!(l.hit(l.list.up.center(), 0, len), Some(ShopHit::ScrollUp));
            assert_eq!(
                l.hit(l.list.down.center(), 0, len),
                Some(ShopHit::ScrollDown)
            );
            assert_eq!(l.hit(l.frame.close.center(), 0, len), Some(ShopHit::Close));
            assert_eq!(l.hit(l.frame.status.center(), 0, len), None);
            assert_eq!(l.hit(Vec2::new(1.0, 1.0), 0, len), None);
        }
    }

    /// Everything the keyboard reaches from a new screen at `w` x `h` with a
    /// list `len` long, by pressing arrows and Space.
    fn reachable(w: u32, h: u32, len: usize) -> (Vec<ShopFocus>, ShopLayout) {
        let mut ch = shopper(0);
        let mut stock = stock_of(len, Class::Ranger);
        let start = ShopScreen::new();
        start.draw(&mut Ui::new(w, h), &ch, &stock, 1);
        let mut seen = vec![start.focus()];
        let mut queue = vec![start];
        let keys: [fn(&mut ScreenInput); 5] = [
            |i| i.up = true,
            |i| i.down = true,
            |i| i.left = true,
            |i| i.right = true,
            |i| i.pick = true,
        ];
        while let Some(s) = queue.pop() {
            for key in keys {
                let mut n = s.clone();
                n.update(&mut ch, &mut stock, &press(key), 0.016);
                if !seen.contains(&n.focus()) {
                    seen.push(n.focus());
                    queue.push(n);
                }
            }
        }
        (seen, ShopLayout::new(w, h))
    }

    #[test]
    fn the_keyboard_reaches_everything() {
        for (w, h) in SIZES {
            let len = 14;
            let (seen, l) = reachable(w, h, len);
            for i in 0..len {
                assert!(seen.contains(&ShopFocus::Goods(i)), "{w}x{h}: goods {i}");
            }
            for (p, _) in l.cells() {
                assert!(seen.contains(&ShopFocus::Own(p)), "{w}x{h}: {p:?}");
            }
            let own = seen
                .iter()
                .filter(|f| matches!(f, ShopFocus::Own(_)))
                .count();
            assert_eq!(own, l.cells().count(), "{w}x{h}: nothing else");
        }
    }

    #[test]
    fn the_arrows_walk_the_list_and_cross_the_counter() {
        let mut ch = shopper(0);
        let mut stock = stock_of(20, Class::Ranger);
        let mut s = ShopScreen::new();
        let visible = ShopLayout::new(1280, 720).list.visible();
        let down = press(|i| i.down = true);
        for _ in 0..visible + 2 {
            s.update(&mut ch, &mut stock, &down, 0.016);
        }
        assert_eq!(s.focus(), ShopFocus::Goods(visible + 2));
        assert_eq!(s.scroll(), 3, "scrolled just enough to show it");
        // Off the end of the list it stays.
        for _ in 0..30 {
            s.update(&mut ch, &mut stock, &down, 0.016);
        }
        assert_eq!(s.focus(), ShopFocus::Goods(19));
        assert_eq!(s.scroll(), 20 - visible);
        // Right crosses to the pack, Left from its first column comes back
        // to the same goods.
        s.update(&mut ch, &mut stock, &press(|i| i.right = true), 0.016);
        assert_eq!(s.focus(), ShopFocus::Own(Place::Backpack(0)));
        s.update(&mut ch, &mut stock, &press(|i| i.right = true), 0.016);
        assert_eq!(s.focus(), ShopFocus::Own(Place::Backpack(1)));
        s.update(&mut ch, &mut stock, &press(|i| i.down = true), 0.016);
        assert_eq!(s.focus(), ShopFocus::Own(Place::Backpack(11)));
        for _ in 0..2 {
            s.update(&mut ch, &mut stock, &press(|i| i.left = true), 0.016);
        }
        assert_eq!(s.focus(), ShopFocus::Goods(19));
        // Space crosses too, back to the cell left.
        s.update(&mut ch, &mut stock, &press(|i| i.pick = true), 0.016);
        assert_eq!(s.focus(), ShopFocus::Own(Place::Backpack(10)));
        s.update(&mut ch, &mut stock, &press(|i| i.pick = true), 0.016);
        assert_eq!(s.side(), Side::Goods);
    }

    /// Buys the goods at `index` with Enter, and checks it did just what
    /// `shop::buy` does.
    fn buy_and_check(s: &mut ShopScreen, ch: &mut Character, stock: &mut Stock, index: usize) {
        let (mut want_ch, mut want_stock) = (ch.clone(), stock.clone());
        let want = shop::buy(&mut want_ch, &mut want_stock, index);
        let price = stock.items.get(index).map_or(0, shop::buy_price);
        s.select(ShopFocus::Goods(index));
        let out = s.update(ch, stock, &press(|i| i.activate = true), 0.016);
        assert_eq!(*ch, want_ch);
        assert_eq!(*stock, want_stock);
        match want {
            Ok(_) => {
                assert_eq!(out.spent, price);
                assert!(s.message().is_some_and(|m| m.starts_with("Bought")));
                assert!(s.message().is_some_and(|m| m.ends_with(&price.to_string())));
            }
            Err(e) => {
                assert_eq!(out.spent, 0);
                assert_eq!(s.message(), Some(e.message()));
            }
        }
        assert_eq!(out.earned, 0);
        assert!(!out.close);
    }

    #[test]
    fn buying_moves_coin_and_goods_as_the_shop_says() {
        let stock0 = stock_of(8, Class::Ranger);
        let total: u64 = stock0.items.iter().map(shop::buy_price).sum();
        let mut ch = shopper(total);
        let mut stock = stock0.clone();
        let mut s = ShopScreen::new();
        // Buy everything, from the top, then the purse is empty.
        let before = ch.inventory.items().count();
        while !stock.items.is_empty() {
            buy_and_check(&mut s, &mut ch, &mut stock, 0);
        }
        assert_eq!(ch.currency, 0);
        assert_eq!(ch.inventory.items().count(), before + stock0.items.len());
        // An empty stock: nothing to buy, and it says so.
        buy_and_check(&mut s, &mut ch, &mut stock, 0);
        assert_eq!(s.message(), Some(TradeError::Nothing.message()));
    }

    #[test]
    fn a_failed_purchase_changes_nothing() {
        // One coin short.
        let mut stock = stock_of(3, Class::Ranger);
        let price = shop::buy_price(&stock.items[1]);
        let mut ch = shopper(price - 1);
        let mut s = ShopScreen::new();
        buy_and_check(&mut s, &mut ch, &mut stock, 1);
        assert_eq!(s.message(), Some(TradeError::CannotAfford.message()));
        assert_eq!(ch.currency, price - 1);
        // A full pack, for gear.
        let mut ch = shopper(1_000_000);
        let filler = stock_of(2 * BACKPACK_SIZE, Class::Ranger);
        for item in filler.items {
            let _ = ch.inventory.add(item);
        }
        assert_eq!(ch.inventory.free_backpack_cells(), 0);
        buy_and_check(&mut s, &mut ch, &mut stock, 1);
        assert_eq!(s.message(), Some(TradeError::PackFull.message()));
    }

    #[test]
    fn selling_pays_as_the_shop_says() {
        let mut ch = shopper(5);
        let mut stock = stock_of(2, Class::Ranger);
        let mut s = ShopScreen::new();
        for place in [Place::Backpack(0), Place::Belt(1), Place::Backpack(2)] {
            let item = ch.inventory.get(place).expect("something there").clone();
            let (mut want_ch, mut want_stock) = (ch.clone(), stock.clone());
            let paid = shop::sell(&mut want_ch, &mut want_stock, place).expect("sells");
            assert_eq!(paid, shop::sell_price(&item));
            s.select(ShopFocus::Own(place));
            let out = s.update(&mut ch, &mut stock, &press(|i| i.activate = true), 0.016);
            assert_eq!(ch, want_ch);
            assert_eq!(stock, want_stock);
            assert_eq!(out.earned, paid);
            assert_eq!(out.spent, 0);
            let said = format!("Sold {} for {paid}", item.name);
            assert_eq!(s.message(), Some(said.as_str()));
        }
        // An empty cell sells nothing; nor does what is worn.
        for place in [Place::Backpack(0), Place::Equipped(Slot::Head)] {
            let (before_ch, before_stock) = (ch.clone(), stock.clone());
            s.select(ShopFocus::Own(place));
            let out = s.update(&mut ch, &mut stock, &press(|i| i.activate = true), 0.016);
            assert_eq!((ch.clone(), stock.clone()), (before_ch, before_stock));
            let refused = ShopOutcome {
                heard: Some(refused_cue()),
                ..ShopOutcome::default()
            };
            assert_eq!(out, refused);
        }
        assert_eq!(s.message(), Some(WORN_NOT_SOLD));
        s.select(ShopFocus::Own(Place::Equipped(Slot::Feet)));
        s.update(&mut ch, &mut stock, &press(|i| i.activate = true), 0.016);
        assert_eq!(s.message(), Some(TradeError::Nothing.message()));
    }

    #[test]
    fn what_is_sold_can_be_bought_back() {
        let mut ch = shopper(0);
        let mut stock = stock_of(3, Class::Ranger);
        let goods = stock.items.clone();
        let mut s = ShopScreen::new();
        let enter = press(|i| i.activate = true);
        s.select(ShopFocus::Own(Place::Backpack(0)));
        let sword = ch.inventory.get(Place::Backpack(0)).cloned().unwrap();
        let paid = s.update(&mut ch, &mut stock, &enter, 0.016).earned;
        assert_eq!(stock.sold, [sword.clone()]);
        // Tab goes over to it; its price is what was paid.
        s.update(&mut ch, &mut stock, &press(|i| i.tab = true), 0.016);
        assert_eq!(s.focus(), ShopFocus::Sold(0));
        let (name, _, _, tag) = status(&ch, &stock, s.focus());
        assert_eq!(name, sword.name);
        assert_eq!(tag, [(format!("Buy back for {paid}"), GOLD)]);
        // A coin short of it nothing happens...
        ch.currency = paid - 1;
        assert_eq!(status(&ch, &stock, s.focus()).3[0].1, BAD);
        s.update(&mut ch, &mut stock, &enter, 0.016);
        assert_eq!(s.message(), Some(TradeError::CannotAfford.message()));
        assert_eq!(stock.sold.len(), 1);
        // ...until the purse holds it.
        ch.currency = paid;
        let out = s.update(&mut ch, &mut stock, &enter, 0.016);
        assert_eq!((out.spent, ch.currency), (paid, 0));
        assert!(s.message().unwrap().starts_with("Bought back "));
        assert!(stock.sold.is_empty());
        assert_eq!(stock.items, goods);
        assert!(ch.inventory.items().any(|(_, it)| it.id == sword.id));
        // Nothing left there; Tab goes back to what is for sale.
        s.update(&mut ch, &mut stock, &enter, 0.016);
        assert_eq!(s.message(), Some(TradeError::Nothing.message()));
        s.update(&mut ch, &mut stock, &press(|i| i.tab = true), 0.016);
        assert_eq!(s.focus(), ShopFocus::Goods(0));
    }

    #[test]
    fn the_tabs_open_by_the_mouse_and_a_click_on_one_never_counts_on_the_other() {
        for (w, h) in SIZES.into_iter().chain(SMALL) {
            let mut ch = shopper(100_000);
            let mut stock = stock_of(12, Class::Ranger);
            stock.sold = stock_of(4, Class::Mage).items;
            let mut s = ShopScreen::new();
            drawn(&s, &ch, &stock, w, h);
            let (laid, k) = laid_out((w, h));
            let l = ShopLayout::new(laid.0, laid.1);
            let on = |r: Rect| r.center() * k;
            let row = on(l.list.rows[1]);
            let mut clicked = |s: &mut ShopScreen, at: Vec2| {
                s.update(&mut ch, &mut stock, &click(at, true), 0.016).spent
            };
            assert_eq!(clicked(&mut s, row), 0);
            assert_eq!(clicked(&mut s, on(l.tabs[1])), 0);
            assert_eq!(s.focus(), ShopFocus::Sold(0), "{w}x{h}");
            assert_eq!(clicked(&mut s, row), 0, "{w}x{h}: the first click here");
            assert_eq!(s.focus(), ShopFocus::Sold(1));
            assert!(clicked(&mut s, row) > 0, "{w}x{h}");
            assert_eq!(clicked(&mut s, on(l.tabs[0])), 0);
            assert_eq!(s.focus(), ShopFocus::Goods(0));
            assert_eq!((stock.items.len(), stock.sold.len()), (12, 3));
            // It opens on what is for sale, whatever was open last.
            s.update(&mut ch, &mut stock, &press(|i| i.tab = true), 0.016);
            assert_eq!(s.focus(), ShopFocus::Sold(0));
            s.opened();
            assert_eq!(s.focus(), ShopFocus::Goods(0));
        }
    }

    #[test]
    fn the_wheel_scrolls_the_open_tab_under_the_mouse() {
        let l = ShopLayout::new(1280, 720);
        let mut ch = shopper(0);
        let mut stock = stock_of(20, Class::Ranger);
        let mut s = ShopScreen::new();
        let row = l.list.rows[1].center();
        let mut turn = |s: &mut ShopScreen, notches: f32| {
            let input = press(|i| {
                i.cursor = Some(row);
                i.wheel = notches;
            });
            s.update(&mut ch, &mut stock, &input, 0.016);
        };
        turn(&mut s, 0.0);
        assert_eq!(s.status_focus(), ShopFocus::Goods(1));
        turn(&mut s, -1.0);
        assert_eq!(s.scroll(), 3);
        assert_eq!(
            s.status_focus(),
            ShopFocus::Goods(4),
            "what is under it now"
        );
        assert_eq!(s.focus(), ShopFocus::Goods(0), "the selection stays");
        turn(&mut s, -100.0);
        assert_eq!(s.scroll(), 20 - l.list.visible());
        turn(&mut s, 100.0);
        assert_eq!(s.scroll(), 0);
    }

    #[test]
    fn treasure_is_not_counted_towards_buying_back() {
        use crate::items::Valuable;
        let mut ch = Character::new("Tester", Class::Rogue);
        ch.run_trait = Some(traits::Trait::Barter);
        let mut rng = Rng::new(4);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Rogue, 9);
        ch.inventory
            .add(smith.valuable_of(Valuable::Circlet, Rarity::Epic))
            .unwrap();
        let stock = Stock {
            sold: vec![smith.weapon(WeaponKind::Dagger, Rarity::Rare)],
            ..Stock::default()
        };
        let sold = ShopFocus::Sold(0);
        let (_, _, said, tag) = status(&ch, &stock, sold);
        assert_eq!(said, "");
        assert!(tag[0].0.ends_with("short") && tag[0].1 == BAD);
        assert!(handed_over(Keeper::Merchant, &ch, &stock, sold).is_empty());
    }

    #[test]
    fn the_mouse_picks_then_trades() {
        let sizes = [(1280, 720), (2560, 1440), (800, 600)];
        for (w, h) in sizes.into_iter().chain(SMALL) {
            let total: u64 = stock_of(12, Class::Ranger)
                .items
                .iter()
                .map(shop::buy_price)
                .sum();
            let mut ch = shopper(total);
            let mut stock = stock_of(12, Class::Ranger);
            let mut s = ShopScreen::new();
            // All that is drawn where there is the room for it is drawn.
            let (laid, k) = laid_out((w, h));
            let whole = drawn(&s, &ch, &stock, laid.0, laid.1);
            assert_eq!(drawn(&s, &ch, &stock, w, h), whole, "{w}x{h}");
            let l = ShopLayout::new(laid.0, laid.1);
            let on = |r: Rect| r.center() * k;
            // Hovering describes without choosing.
            let row2 = on(l.list.rows[2]);
            s.update(
                &mut ch,
                &mut stock,
                &press(|i| i.cursor = Some(row2)),
                0.016,
            );
            assert_eq!(s.status_focus(), ShopFocus::Goods(2));
            assert_eq!(s.focus(), ShopFocus::Goods(0));
            // A click chooses, a second click buys.
            let price = shop::buy_price(&stock.items[2]);
            let out = s.update(&mut ch, &mut stock, &click(row2, true), 0.016);
            assert_eq!((s.focus(), out.spent), (ShopFocus::Goods(2), 0));
            let out = s.update(&mut ch, &mut stock, &click(row2, true), 0.016);
            assert_eq!(out.spent, price, "{w}x{h}");
            assert_eq!(stock.items.len(), 11);
            // What moved up under the mouse takes two clicks of its own.
            let out = s.update(&mut ch, &mut stock, &click(row2, true), 0.016);
            assert_eq!(out.spent, 0, "{w}x{h}");
            // A right click buys at once.
            let row0 = on(l.list.rows[0]);
            let price = shop::buy_price(&stock.items[0]);
            let out = s.update(&mut ch, &mut stock, &click(row0, false), 0.016);
            assert_eq!(out.spent, price);
            // And sells from the pack at once.
            let cell = on(l.cell(Place::Backpack(2)).unwrap());
            let ring = ch.inventory.get(Place::Backpack(2)).cloned().unwrap();
            let out = s.update(&mut ch, &mut stock, &click(cell, false), 0.016);
            assert_eq!(out.earned, shop::sell_price(&ring));
            assert_eq!(s.focus(), ShopFocus::Own(Place::Backpack(2)));
            // The buttons page the list without moving the selection.
            let down = on(l.list.down);
            s.update(&mut ch, &mut stock, &click(down, true), 0.016);
            assert!(s.scroll() > 0, "{w}x{h}");
            assert_eq!(s.focus(), ShopFocus::Own(Place::Backpack(2)));
            let up = on(l.list.up);
            s.update(&mut ch, &mut stock, &click(up, true), 0.016);
            assert_eq!(s.scroll(), 0);
            // The close button closes.
            let close = on(l.frame.close);
            assert!(
                s.update(&mut ch, &mut stock, &click(close, true), 0.016)
                    .close
            );
        }
    }

    #[test]
    fn close_keys_and_messages() {
        let mut ch = shopper(0);
        let mut stock = stock_of(3, Class::Ranger);
        let mut s = ShopScreen::new();
        let out = s.update(&mut ch, &mut stock, &press(|i| i.close = true), 0.016);
        assert_eq!(
            out,
            ShopOutcome {
                close: true,
                ..ShopOutcome::default()
            }
        );
        // A refusal shows for a while, then goes.
        s.update(&mut ch, &mut stock, &press(|i| i.activate = true), 0.016);
        assert!(s.message().is_some());
        s.update(&mut ch, &mut stock, &ScreenInput::default(), 1.0);
        assert!(s.message().is_some());
        s.update(&mut ch, &mut stock, &ScreenInput::default(), 1.1);
        assert!(s.message().is_none());
    }

    #[test]
    fn the_merchants_real_goods_can_be_bought() {
        for class in Class::ALL {
            for layer in [1, 2, 5] {
                let mut ids = ItemIds::new();
                let mut stock = Stock::for_visit(99, layer, class, &mut ids);
                let total: u64 = stock.items.iter().map(shop::buy_price).sum();
                let mut ch = Character::new("Tester", class);
                ch.currency = total;
                let mut s = ShopScreen::new();
                for (w, h) in SIZES {
                    assert!(drawn(&s, &ch, &stock, w, h) > 300, "{class:?} {w}x{h}");
                }
                let mut spent = 0;
                while !stock.items.is_empty() {
                    let mut want = ch.clone();
                    let mut left = stock.clone();
                    if shop::buy(&mut want, &mut left, 0).is_err() {
                        break;
                    }
                    s.select(ShopFocus::Goods(0));
                    spent += s
                        .update(&mut ch, &mut stock, &press(|i| i.activate = true), 0.016)
                        .spent;
                    assert_eq!(ch, want);
                }
                assert_eq!(ch.currency, total - spent);
            }
        }
    }

    #[test]
    fn the_status_bar_names_prices_and_compares() {
        let mut ch = shopper(10);
        let stock = stock_of(4, Class::Ranger);
        // Goods: the asking price, red and short when the purse is light.
        let helm = &stock.items[2];
        let (title, color, detail, tag) = status(&ch, &stock, ShopFocus::Goods(2));
        assert_eq!(title, helm.name);
        assert_eq!(color, inv::rarity_color(helm.rarity));
        assert_eq!(detail, "", "what it is, its card says");
        let price = shop::buy_price(helm);
        let (note, note_color) = &tag[0];
        assert!(note.contains(&price.to_string()) && note.contains("short"));
        assert_eq!(*note_color, BAD);
        ch.currency = price;
        let (.., tag) = status(&ch, &stock, ShopFocus::Goods(2));
        assert_eq!(tag, [(format!("Price {price}"), GOLD)]);
        // The player's own: what the merchant pays.
        let ring = ch.inventory.get(Place::Backpack(2)).unwrap().clone();
        let (title, .., tag) = status(&ch, &stock, ShopFocus::Own(Place::Backpack(2)));
        assert_eq!(title, ring.name);
        // And since the jeweller pays more for a ring, it says so.
        let paid = shop::sell_price(&ring);
        let more = Keeper::Jeweller.sell_price(&ring).unwrap();
        assert!(more > paid);
        let line = format!("Sells for {paid}  (the jeweller pays {more})");
        assert_eq!(tag, [(line, GOLD)]);
        // The jeweller's own screen names its own price, and turns away
        // what is not jewellery.
        let at = ShopFocus::Own(Place::Backpack(2));
        let (.., tag) = status_for(Keeper::Jeweller, &ch, &stock, at);
        assert_eq!(tag, [(format!("Sells for {more}"), GOLD)]);
        // Worn: not for sale. Empty: nothing.
        let (.., tag) = status(&ch, &stock, ShopFocus::Own(Place::Equipped(Slot::Head)));
        assert_eq!(tag[0].0, WORN_NOT_SOLD);
        let (_, _, detail, tag) = status(&ch, &stock, ShopFocus::Own(Place::Backpack(20)));
        assert_eq!((detail.as_str(), tag.len()), ("Empty", 0));
    }

    /// What the card of the merchant's `item` says wearing it would change.
    fn changes(ch: &Character, item: &Item, depth: u32) -> Vec<String> {
        let lines = goods_standing(ch, item, depth);
        lines.into_iter().flatten().map(|(t, _)| t).collect()
    }

    #[test]
    fn goods_compare_with_what_is_worn_as_they_would_from_the_pack() {
        let ch = shopper(10);
        let stock = stock_of(12, Class::Ranger);
        let mut full = ch.clone();
        for item in stock_of(2 * BACKPACK_SIZE, Class::Ranger).items {
            let _ = full.inventory.add(item);
        }
        assert_eq!(full.inventory.free_backpack_cells(), 0);
        for item in &stock.items {
            let said = changes(&ch, item, 1);
            // Nothing to compare in a potion; all else says something.
            assert_eq!(said.is_empty(), item.slots().is_empty(), "{}", item.name);
            assert_eq!(said, changes(&full, item, 1), "a full pack or not");
            let mut bought = ch.clone();
            let at = bought.inventory.add(item.clone()).expect("room");
            let own = inv::worn_standing(&bought, at, 1);
            assert_eq!(goods_standing(&ch, item, 1), own, "{}", item.name);
        }
    }

    #[test]
    fn everything_shows_its_card_and_none_with_the_mouse_off_it() {
        let (w, h) = (1280, 720);
        let l = ShopLayout::new(w, h);
        for keeper in [Keeper::Merchant, Keeper::Jeweller] {
            let mut ch = shopper(0);
            let mut stock = stock_of(6, Class::Ranger);
            let mut s = ShopScreen::of(keeper);
            let mut tick = |s: &mut ShopScreen, input: ScreenInput| {
                s.update(&mut ch, &mut stock, &input, 0.016);
            };
            let at = |pos: Vec2| press(|i| i.cursor = Some(pos));
            let off = Vec2::new(1.0, 1.0);
            assert_eq!(l.hit(off, 0, 6), None);
            // Just opened, the mouse wherever it was: the selection's.
            tick(&mut s, at(off));
            assert_eq!(s.card_focus(), Some(ShopFocus::Goods(0)));
            // Under the mouse, goods and own, and gone when it leaves.
            tick(&mut s, at(l.list.rows[2].center()));
            assert_eq!(s.card_focus(), Some(ShopFocus::Goods(2)));
            let own = Place::Backpack(2);
            tick(&mut s, at(l.cell(own).unwrap().center()));
            assert_eq!(s.card_focus(), Some(ShopFocus::Own(own)));
            tick(&mut s, at(off));
            assert_eq!(s.card_focus(), None);
            // The keys bring back the selection's.
            let mut down = at(off);
            down.down = true;
            tick(&mut s, down);
            assert_eq!(s.card_focus(), Some(ShopFocus::Goods(1)));
            // Opened again, the mouse is forgotten.
            tick(&mut s, at(l.list.rows[3].center()));
            s.opened();
            assert_eq!(s.card_focus(), Some(ShopFocus::Goods(1)));

            // Every one of the goods has a card, a plain potion too.
            for (i, item) in stock.items.iter().enumerate() {
                let r = l.list.rows[i];
                let card = card_for(&l.frame, &ch, &stock, ShopFocus::Goods(i), 1, r);
                let name = &card.expect("a card").texts[0].text;
                assert!(item.name.starts_with(name.as_str()));
            }
            let empty = ShopFocus::Own(Place::Backpack(20));
            let r = l.cell(Place::Backpack(20)).unwrap();
            assert!(card_for(&l.frame, &ch, &stock, empty, 1, r).is_none());
        }
    }

    #[test]
    fn what_is_worn_shows_every_slot_once_the_lantern_after_the_belt() {
        for slot in Slot::ALL {
            assert_eq!(WORN.iter().filter(|&&s| s == slot).count(), 1, "{slot:?}");
        }
        let at = |slot| WORN.iter().position(|&s| s == slot).unwrap();
        assert_eq!(at(Slot::Lantern), at(Slot::Waist) + 1);
        // Two rows, shown wherever there is room as before.
        assert_eq!(WORN.len().div_ceil(WORN_COLS), 2);
        for (w, h) in SIZES {
            let l = ShopLayout::new(w, h);
            let shown = l.cell(Place::Equipped(Slot::Lantern));
            assert_eq!(shown.is_some(), l.worn.is_some(), "{w}x{h}");
            assert_eq!(l.worn.is_some(), w >= 1280, "{w}x{h}");
        }
    }

    #[test]
    fn a_first_click_only_selects_whatever_was_selected_before() {
        let l = ShopLayout::new(1280, 720);
        let mut ch = shopper(10_000);
        let mut stock = stock_of(6, Class::Ranger);
        let mut s = ShopScreen::new();
        let row0 = l.list.rows[0].center();
        // The first of the goods is selected as the screen opens.
        let mut spent = |s: &mut ShopScreen, input: ScreenInput| {
            s.update(&mut ch, &mut stock, &input, 0.016).spent
        };
        assert_eq!(spent(&mut s, click(row0, true)), 0);
        // Nor does a click from the visit before count.
        s.opened();
        assert_eq!(spent(&mut s, click(row0, true)), 0);
        // Nor one before the keys were used.
        spent(&mut s, press(|i| i.down = true));
        spent(&mut s, press(|i| i.up = true));
        assert_eq!(spent(&mut s, click(row0, true)), 0);
        assert!(spent(&mut s, click(row0, true)) > 0);
    }

    #[test]
    fn a_torch_and_a_lantern_are_sold_and_bought_like_anything_else() {
        let mut ch = shopper(0);
        let mut ids = ItemIds::new();
        let stock = Stock::of(vec![
            crate::loot::torch(ids.next()),
            crate::loot::lantern(ids.next()),
        ]);
        for (w, h) in SIZES {
            assert!(
                drawn(&ShopScreen::new(), &ch, &stock, w, h) > 300,
                "{w}x{h}"
            );
        }
        // On the stall: what it is, its price, and the light it would give.
        for (i, item) in stock.items.iter().enumerate() {
            let (title, .., tag) = status(&ch, &stock, ShopFocus::Goods(i));
            assert_eq!(title, item.name);
            assert!(changes(&ch, item, 1).contains(&"Lights the dark".to_string()));
            let price = shop::buy_price(item);
            assert!(price > 0 && tag[0].0.contains(&price.to_string()));
        }
        // In the pack, what the merchant pays; worn, the lantern is shown
        // with the rest and not for sale.
        for item in stock.items.clone() {
            ch.inventory.add(item).unwrap();
        }
        let lantern = (0..BACKPACK_SIZE)
            .map(Place::Backpack)
            .find(|&p| ch.inventory.get(p).is_some_and(|i| i.name == "Lantern"))
            .unwrap();
        let paid = shop::sell_price(ch.inventory.get(lantern).unwrap());
        let (.., tag) = status(&ch, &stock, ShopFocus::Own(lantern));
        assert_eq!(tag, [(format!("Sells for {paid}"), GOLD)]);
        assert_eq!(ch.inventory.equip(lantern), Ok(Slot::Lantern));
        let worn = Place::Equipped(Slot::Lantern);
        let (.., tag) = status(&ch, &stock, ShopFocus::Own(worn));
        assert_eq!(tag[0].0, WORN_NOT_SOLD);
        for (w, h) in SIZES {
            assert!(
                drawn(&ShopScreen::new(), &ch, &stock, w, h) > 300,
                "{w}x{h}"
            );
        }
    }

    #[test]
    fn the_merchant_says_what_a_piece_s_armour_would_turn_on_the_floor_ahead() {
        let ch = shopper(0);
        let stock = stock_of(4, Class::Ranger);
        // The helm on offer in place of the one worn, measured against the
        // ordinary blow of the floor the portal leads to.
        let helm = &stock.items[2];
        let worn = ch.inventory.armour();
        let offered = worn - ch.inventory.equipped(Slot::Head).unwrap().armour() + helm.armour();
        for depth in [1, 6, 11] {
            let said_all = changes(&ch, helm, depth);
            let blow = inv::ordinary_blow(depth);
            let (from, to) = (
                inv::turned_percent(worn, blow),
                inv::turned_percent(offered, blow),
            );
            let said = if from == to {
                format!("Still turns {to}%")
            } else {
                format!("Turns {from}% to {to}%")
            };
            assert!(said_all.contains(&said), "{depth}: {said_all:?}");
        }
        // A ring carries no armour and changes none worn: nothing to say.
        let said = changes(&ch, &stock.items[3], 1);
        let turns = |t: &String| t.to_lowercase().contains("turns");
        assert!(!said.iter().any(turns), "{said:?}");
    }

    #[test]
    fn text_fits_its_plates() {
        for (w, h) in SIZES {
            let l = ShopLayout::new(w, h);
            let f = &l.frame;
            // The hints along the bottom.
            let hints = f.hints(SHOP_HINTS, SHOP_HINTS_SHORT);
            for shelf in Shelf::ALL {
                let text = format!("{} 99", shelf.name());
                assert!(f.label().width(&text) <= l.tabs[0].w - 8.0 * f.k());
            }
            assert!(f.label().width(hints) <= f.status.w, "{w}x{h}");
            assert!(f.panel.encloses(&f.hints_rect(hints)));
            // A purse of a billion fits at the names' size.
            let (lt, text) = purse_text(f, 999_999_999);
            assert_eq!((lt, text.as_str()), (f.body(), "999999999"), "{w}x{h}");
            // Any purse at all fits somehow.
            let (lt, text) = purse_text(f, u64::MAX);
            assert!(lt.width(&text) <= purse_room(f));
            // The title and the line under it, by the purse.
            let room = f.purse.x - f.portrait.right() - 32.0 * f.k();
            assert!(f.title().width("Merchant") <= room, "{w}x{h}");
            let who = format!("Level 99 {}", crate::races::longest_who());
            let (lt, text) = inv::best(&[f.body(), f.label()], &who, room);
            assert_eq!(text, who, "{w}x{h}");
            assert!(w < 1024 || lt == f.body(), "{w}x{h}");
        }
        // At the design size a goods row shows a long name in full beside a
        // big price it cannot meet.
        let f = TownFrame::new(1280, 720);
        let l = ShopLayout::new(1280, 720);
        let row = l.list.rows[0];
        let k = f.k();
        let block = price_width(f.body(), k, 99_999).max(f.small().width("99999 short"));
        let room = row.right() - 8.0 * k - block - 16.0 * k - (row.x + row.h + 12.0 * k);
        assert!(f.body().width("Blighted Idol of Lost Souls") <= room);
    }

    #[test]
    fn it_draws_in_every_state() {
        let long = Item {
            id: ItemId(900),
            name: "Blighted Idol of Lost Souls and Bones".to_string(),
            rarity: Rarity::Legendary,
            kind: ItemKind::Trinket,
            bonuses: Attributes([9, -9, 9, 9, 9, 9]),
            item_level: 40,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        for (w, h) in SIZES {
            let mut ch = shopper(37);
            let mut stock = stock_of(15, Class::Ranger);
            stock.items.push(long.clone());
            stock.sold.push(long.clone());
            let mut s = ShopScreen::new();
            let empty = drawn(&s, &ch, &Stock::default(), w, h);
            assert!(empty > 300, "{w}x{h}");
            assert!(drawn(&s, &ch, &stock, w, h) > empty);
            s.open_tab(Shelf::Buyback);
            assert!(drawn(&s, &ch, &stock, w, h) > drawn(&s, &ch, &Stock::default(), w, h));
            s.open_tab(Shelf::ForSale);
            // Scrolled to the end, on the player's side with a message, and
            // the mouse on something else.
            for _ in 0..20 {
                s.update(&mut ch, &mut stock, &press(|i| i.down = true), 0.016);
            }
            s.update(&mut ch, &mut stock, &press(|i| i.activate = true), 0.016);
            let l = ShopLayout::new(w, h);
            let cell = l.belt[1].center();
            s.update(
                &mut ch,
                &mut stock,
                &press(|i| i.cursor = Some(cell)),
                0.016,
            );
            assert!(drawn(&s, &ch, &stock, w, h) > empty);
            s.update(&mut ch, &mut stock, &press(|i| i.pick = true), 0.016);
            assert!(drawn(&s, &ch, &stock, w, h) > empty);
            // A purse too big for anything.
            ch.currency = u64::MAX;
            assert!(drawn(&s, &ch, &stock, w, h) > empty);
        }
    }

    /// `item` with the first `n` enchants that fit it, each at the most one
    /// piece carries.
    fn with_enchants(mut item: Item, n: usize) -> Item {
        item.enchants = crate::enchants::pool(&item.kind)
            .into_iter()
            .take(n)
            .map(|kind| crate::enchants::Enchantment {
                kind,
                power: kind.range().1,
            })
            .collect();
        item
    }

    #[test]
    fn every_piece_shows_its_card_inside_the_screen_and_an_enchanted_one_its_glint() {
        for (w, h) in SIZES {
            let l = ShopLayout::new(w, h);
            let f = &l.frame;
            let k = f.k();
            let inside = f.panel.inset(4.0 * k);
            let plain_stock = stock_of(12, Class::Ranger);
            let stock = Stock::of(
                plain_stock
                    .items
                    .iter()
                    .map(|i| with_enchants(i.clone(), 3))
                    .collect(),
            );
            let mut ch = shopper(100_000);
            let mut rng = Rng::for_floor(3, 1, 0xCAFE);
            let mut ids = ItemIds::new();
            let mut smith = Smith::new(&mut rng, &mut ids, Class::Ranger, 2);
            for _ in 0..4 {
                let ring = smith.jewel(ItemKind::Ring, Rarity::Legendary);
                ch.inventory.add(with_enchants(ring, 3)).expect("room");
            }
            let at = (0..BACKPACK_SIZE)
                .map(Place::Backpack)
                .find(|&p| ch.inventory.get(p).is_some_and(|i| !i.enchants.is_empty()))
                .expect("a ring");
            ch.inventory.equip(at).expect("a ring on");

            // Beside every row of goods and every cell of the player's that
            // holds something, on the screen and off what it names.
            let rows = l.list.rows.iter().enumerate();
            let mut places: Vec<(Rect, ShopFocus)> =
                rows.map(|(i, r)| (*r, ShopFocus::Goods(i))).collect();
            places.extend(l.cells().map(|(p, r)| (r, ShopFocus::Own(p))));
            let mut cards = 0;
            for (r, focus) in places {
                let Some(card) = card_for(f, &ch, &stock, focus, 1, r) else {
                    continue;
                };
                cards += 1;
                let c = card.rect;
                let shadow = Rect::new(c.x + 4.0 * k, c.y + 5.0 * k, c.w, c.h);
                assert!(
                    inside.encloses(&c) && inside.encloses(&shadow),
                    "{w}x{h}: {c:?}"
                );
                assert!(!c.overlaps(&r), "{w}x{h}: the card hides what it names");
                assert!(!shadow.overlaps(&f.status), "{w}x{h}: hides the price");
                for t in &card.texts {
                    assert!(c.encloses(&t.rect), "{w}x{h}: {:?} overflows", t.text);
                }
            }
            assert!(cards >= 6, "{w}x{h}: {cards}");

            // Drawn: the glints in the list, and the card for the selection.
            let mut s = ShopScreen::new();
            s.goods = 1;
            let plain = drawn(&s, &ch, &plain_stock, w, h);
            assert!(drawn(&s, &ch, &stock, w, h) > plain + 20, "{w}x{h}");
        }
    }

    #[test]
    fn scrolling_shows_the_selection() {
        assert_eq!(scroll_to_show(0, 0, 5, 20), 0);
        assert_eq!(scroll_to_show(0, 4, 5, 20), 0);
        assert_eq!(scroll_to_show(0, 5, 5, 20), 1);
        assert_eq!(scroll_to_show(10, 3, 5, 20), 3);
        assert_eq!(scroll_to_show(18, 19, 5, 20), 15, "never past the end");
        assert_eq!(scroll_to_show(4, 0, 5, 3), 0, "all of it fits");
        assert_eq!(scroll_to_show(0, 0, 0, 0), 0);
        assert_eq!(max_scroll(20, 5), 15);
        assert_eq!(max_scroll(3, 5), 0);
        let l = ListLayout::new(Rect::new(0.0, 0.0, 300.0, 200.0), 40.0, 44.0, 1.0);
        assert_eq!(l.visible(), 4);
        assert_eq!(l.row(2, 3), Some(l.rows[1]));
        assert_eq!(l.row(2, 1), None);
        assert_eq!(l.row(2, 6), None);
    }
}
