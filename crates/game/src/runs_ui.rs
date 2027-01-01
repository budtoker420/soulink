//! The leaderboard: the runs that death has ended, best first (spec 4.7).
//! It is reached from the characters screen and leads back there.
//!
//! Over the list, where the window has the room, the bests of them all
//! ([`bests`]): how many runs there have been, and the deepest, the richest,
//! the one that slew most and the longest, each with whose it was. A row for
//! each run has its place, its class emblem, its name, who that was and what
//! slew them, the floor it reached, what it was worth, the enemies slain and
//! the time played. The status bar says of the run selected, or under the
//! mouse, what its row has no room for: its trait and how long ago it ended.
//!
//! Up and Down run through the list, the wheel or its buttons scroll it, and
//! a click picks a run. Escape, Enter or the Back plate leaves.
//!
//! Runs of the daily dungeon ([`crate::daily`]) have a tab of their own, the
//! latest day first, and are not among the others: Left and Right or a click
//! turn to it and back. A row there says its date after the name if there is
//! the room, as the status bar always does, and its place is among the runs
//! of its day.
//!
//! Drawn in the town screens' frame ([`TownFrame`]) over the town, darkened.
//! Input handling is pure ([`RunsScreen::update_input`] over the characters
//! screen's own [`SavesInput`]) so it is tested without a window.

use std::cell::Cell;

use engine::{Color, InputState, Ui, glam::Vec2, ui::fitted};

use crate::{
    daily,
    hud::Lettering,
    inventory_icons as icons,
    inventory_ui::{
        self as inv, BONE, BRONZE, CELL_SHADE, DIM_TEXT, FAINT, GOLD, Rect, SHEEN, StatusText,
        leather_plate,
    },
    run::Run,
    save::{PastRun, Where},
    saves_ui::{SavesInput, time_ago},
    shop_ui::{
        ListLayout, TownFrame, draw_hover, draw_price, draw_selection, max_scroll, price_width,
        scroll_to_show, wheel_scroll,
    },
    trim,
};

/// What the player decided on the leaderboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunsChoice {
    /// Back to the characters screen.
    Back,
}

/// The screen's words.
const TITLE: &str = "Leaderboard";
const SUBTITLE: &str = "Past runs, best first";
const DAILY_SUBTITLE: &str = "Daily dungeons, latest day first";
const BACK_LABEL: &str = "Back";
const HINTS: &str = "Left/Right tab   Up/Down choose   Wheel scroll   Esc back";
/// What an empty list says, and the line under it.
const NO_RUNS: &str = "No runs have ended yet";
const NO_RUNS_HINT: &str = "Whoever dies for good is remembered here";
const NO_DAILY: &str = "No daily runs have ended yet";
const NO_DAILY_HINT: &str = "Begin today's with Daily dungeon on the characters screen";
/// The words on the tabs.
const TABS: [&str; 2] = ["Runs", "Daily"];

// ---------------------------------------------------------------------------
// What is said
// ---------------------------------------------------------------------------

/// `seconds` of play: "4h 12m", "52m" or "35s".
fn time_played(seconds: u64) -> String {
    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => format!("{seconds}s"),
        (0, m) => format!("{m}m"),
        (h, m) => format!("{h}h {m:02}m"),
    }
}

/// "Layer 2  Floor 3/5".
fn reached(run: &PastRun) -> String {
    Where::Floor { depth: run.depth }.label()
}

/// "Level 9 Orc Barbarian".
fn who(run: &PastRun) -> String {
    format!("Level {} {}", run.level, run.race.and_class(run.class))
}

/// "Slain by Elite Ghoul", or nothing where nobody knows.
fn slain_by(run: &PastRun) -> String {
    match run.slain_by.as_str() {
        "" => String::new(),
        by => format!("Slain by {by}"),
    }
}

/// The plates over the list: each a caption, a figure and whose it is. Of
/// runs that share a best it is the one ranked first.
fn bests(runs: &[PastRun]) -> [(&'static str, String, &str); BESTS] {
    let best = |of: fn(&PastRun) -> u64, said: fn(&PastRun) -> String| {
        let run = runs.iter().rev().max_by_key(|r| of(r));
        run.map_or_else(Default::default, |r| (said(r), r.name.as_str()))
    };
    let (deep, deepest) = best(
        |r| r.depth.into(),
        |r| {
            let at = Run::at_depth(0, r.depth);
            format!("Layer {} Floor {}", at.layer(), at.floor_in_layer())
        },
    );
    let (worth, richest) = best(|r| r.worth, |r| r.worth.to_string());
    let (kills, deadliest) = best(|r| r.kills.into(), |r| r.kills.to_string());
    let (time, longest) = best(|r| r.played, |r| time_played(r.played));
    [
        ("Runs", runs.len().to_string(), ""),
        ("Deepest", deep, deepest),
        ("Richest", worth, richest),
        ("Most slain", kills, deadliest),
        ("Longest", time, longest),
    ]
}

/// What the status bar says about `run`, and the note on the right of its
/// detail line.
fn status(run: &PastRun, now: u64) -> (StatusText, Option<(String, Color)>) {
    let mut detail = reached(run);
    let run_trait = run.run_trait.map(|t| t.def().name.to_string());
    for more in [Some(slain_by(run)), run_trait].into_iter().flatten() {
        if !more.is_empty() {
            detail.push_str("   ");
            detail.push_str(&more);
        }
    }
    let note = (format!("Ended {}", time_ago(now, run.ended_at)), DIM_TEXT);
    let mut tag = vec![(who(run), GOLD)];
    tag.extend(run.daily.map(|day| (daily::line(day), DIM_TEXT)));
    ((run.name.clone(), BONE, detail, tag), Some(note))
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The least the screen is laid out at, which its columns take: in a smaller
/// window it is all shrunk to fit.
pub(crate) const LEAST: (u32, u32) = (800, 400);
/// The bests over the list, at the design size: how many, their height, the
/// air between them and under them, and the least content they are shown in.
const BESTS: usize = 5;
const BEST_H: f32 = 48.0;
const BEST_GAP: f32 = 8.0;
const BEST_PAD: f32 = 8.0;
const BESTS_AIR: f32 = 8.0;
const BESTS_ROOM: Vec2 = Vec2::new(1200.0, 400.0);
/// The columns' captions over the list.
const CAPTIONS_H: f32 = 18.0;
/// A row's height and the step from one to the next.
const ROW: f32 = 40.0;
const PITCH: f32 = 44.0;
/// Where a row's place ends, and its class emblem and its words start.
const PLACE_RIGHT: f32 = 40.0;
const EMBLEM_X: f32 = 50.0;
const EMBLEM_U: f32 = 2.0;
const TEXT_X: f32 = 92.0;
/// The columns at the right of a row, from the right.
const TIME_COL: f32 = 60.0;
const SLAIN_COL: f32 = 60.0;
const WORTH_COL: f32 = 102.0;
const REACHED_COL: f32 = 150.0;
const COL_GAP: f32 = 12.0;
/// The Back plate under the list, and the air over it.
const BACK_W: f32 = 220.0;
const BACK_H: f32 = 40.0;
const BACK_AIR: f32 = 12.0;
/// The tabs at the top left, and the step from one to the next.
const TAB_Y: f32 = 22.0;
const TAB_W: f32 = 110.0;
const TAB_H: f32 = 28.0;
const TAB_PITCH: f32 = 118.0;
/// The air between a name and its date, and the least room for the name that
/// a date is written beside.
const DATE_GAP: f32 = 14.0;
const NAME_ROOM: f32 = 120.0;
/// The tops of the title and the line under it.
const TITLE_Y: f32 = 24.0;
const SUBTITLE_Y: f32 = 62.0;

/// Where everything on the leaderboard goes, for one screen size.
#[derive(Debug, Clone, PartialEq)]
struct RunsLayout {
    frame: TownFrame,
    /// As [`TABS`].
    tabs: [Rect; 2],
    /// Where there is the room for them.
    bests: Option<[Rect; BESTS]>,
    /// The top of the columns' captions.
    captions_y: f32,
    list: ListLayout,
    back: Rect,
}

/// Where the pieces of one row go.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RowLayout {
    place_right: f32,
    emblem: Rect,
    /// Where the words start, and how far they reach.
    text_x: f32,
    text_right: f32,
    /// The right ends of the columns.
    reached_right: f32,
    worth_right: f32,
    slain_right: f32,
    time_right: f32,
    /// The tops of the two lines of words.
    line1: f32,
    line2: f32,
}

impl RunsLayout {
    fn new(w: u32, h: u32) -> Self {
        let frame = TownFrame::new(w, h);
        let k = frame.k();
        let c = frame.content;
        let bests = (c.w >= BESTS_ROOM.x * k && c.h >= BESTS_ROOM.y * k).then(|| {
            let step = (c.w + BEST_GAP * k) / BESTS as f32;
            let wide = step - BEST_GAP * k;
            std::array::from_fn(|i| {
                let x = (c.x + i as f32 * step).round();
                Rect::new(x, c.y, wide.floor(), BEST_H * k)
            })
        });
        let captions_y = c.y + bests.map_or(0.0, |_| (BEST_H + BESTS_AIR) * k);
        let back_x = (c.center().x - BACK_W * k / 2.0).round();
        let back = Rect::new(back_x, c.bottom() - BACK_H * k, BACK_W * k, BACK_H * k);
        let top = captions_y + CAPTIONS_H * k;
        let plate = Rect::new(c.x, top, c.w, back.y - BACK_AIR * k - top);
        Self {
            tabs: std::array::from_fn(|i| {
                frame.d(32.0 + i as f32 * TAB_PITCH, TAB_Y, TAB_W, TAB_H)
            }),
            bests,
            captions_y,
            list: ListLayout::new(plate, ROW, PITCH, k),
            back,
            frame,
        }
    }

    /// What the row of `run` says of the day of its dungeon, if it is of one
    /// and there is the room, and what that leaves of `room` for its name.
    fn date(&self, run: &PastRun, room: f32) -> (Option<String>, f32) {
        let k = self.frame.k();
        let left = |date: &str| room - self.frame.small().width(date) - DATE_GAP * k;
        let date = run.daily.map(daily::date);
        let date = date.filter(|date| left(date) >= NAME_ROOM * k);
        let left = date.as_deref().map_or(room, left);
        (date, left)
    }

    /// The pieces of the row in `r`.
    fn row(&self, r: Rect) -> RowLayout {
        let k = self.frame.k();
        let time_right = r.right() - 10.0 * k;
        let slain_right = time_right - (TIME_COL + COL_GAP) * k;
        let worth_right = slain_right - (SLAIN_COL + COL_GAP) * k;
        let reached_right = worth_right - (WORTH_COL + COL_GAP) * k;
        let emblem = icons::EMBLEM_GRID * EMBLEM_U * k;
        RowLayout {
            place_right: r.x + PLACE_RIGHT * k,
            emblem: Rect::new(r.x + EMBLEM_X * k, r.y + 4.0 * k, emblem, emblem),
            text_x: r.x + TEXT_X * k,
            text_right: reached_right - (REACHED_COL + COL_GAP) * k,
            reached_right,
            worth_right,
            slain_right,
            time_right,
            line1: r.y + 4.0 * k,
            line2: r.y + 26.0 * k,
        }
    }
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct RunsScreen {
    /// Whether the daily dungeons' tab is the one up.
    daily: bool,
    selected: usize,
    /// The first run on show.
    scroll: usize,
    /// The part of a row the wheel has turned and the list not yet gone.
    wheel: f32,
    /// What is under the mouse, while the mouse is the latest thing used.
    hovered: Option<usize>,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for RunsScreen {
    fn default() -> Self {
        Self {
            daily: false,
            selected: 0,
            scroll: 0,
            wheel: 0.0,
            hovered: None,
            cursor: None,
            screen_size: Cell::new((inv::DESIGN_W, inv::DESIGN_H)),
        }
    }
}

impl RunsScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The screen is put up: on the runs but the daily ones, the selection
    /// on the best.
    pub fn opened(&mut self) {
        self.turn_to(false);
    }

    /// Turns to the tab of the daily runs, or to that of the others.
    pub fn turn_to(&mut self, daily: bool) {
        self.daily = daily;
        self.selected = 0;
        self.scroll = 0;
        self.hovered = None;
    }

    /// Whether the daily runs are on show.
    pub fn daily(&self) -> bool {
        self.daily
    }

    /// Those of `runs`, ranked, that are on the tab that is up.
    fn on_show<'a>(&self, runs: &'a [PastRun]) -> &'a [PastRun] {
        // Ranked, the daily ones come before all the others.
        let (daily, others) = runs.split_at(runs.partition_point(|r| r.daily.is_some()));
        if self.daily { daily } else { others }
    }

    /// The run selected, by its place in the list.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The run under the mouse, while the mouse is the latest thing used.
    pub fn hovered(&self) -> Option<usize> {
        self.hovered
    }

    /// One tick, with the past runs ranked ([`crate::save::ranked`]).
    /// `Some` when the player is done with them.
    pub fn update(&mut self, runs: &[PastRun], input: &InputState) -> Option<RunsChoice> {
        self.update_input(self.on_show(runs).len(), &SavesInput::from_input(input))
    }

    /// [`Self::update`] over the screen's own input, for `n` runs on the tab
    /// that is up.
    fn update_input(&mut self, n: usize, input: &SavesInput) -> Option<RunsChoice> {
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let l = RunsLayout::new(w, h);
        let visible = l.list.visible();
        let cursor = input.cursor.map(|c| c / shrunk);
        let clicked = cursor.filter(|_| input.click);
        let tab = clicked.and_then(|c| l.tabs.iter().position(|r| r.contains(c)));
        let to = match tab {
            Some(i) => i == 1,
            None => (self.daily || input.right) && !input.left,
        };
        if to != self.daily {
            self.turn_to(to);
            return None;
        }
        if input.up || input.down {
            self.hovered = None;
            let by = isize::from(input.down) - isize::from(input.up);
            let to = self.selected.saturating_add_signed(by);
            self.selected = to.min(n.saturating_sub(1));
            self.scroll = scroll_to_show(self.scroll, self.selected, visible, n);
        }
        // Moving the mouse shows what it is over, as what comes to be under
        // it when the wheel turns the list does.
        let turned = wheel_scroll(&mut self.scroll, &mut self.wheel, input.wheel, visible, n);
        let under = cursor.and_then(|c| l.list.hit(c, self.scroll, n));
        if turned || input.cursor != self.cursor {
            self.hovered = under;
        }
        self.cursor = input.cursor;
        if input.click
            && let Some(c) = cursor
        {
            let page = visible.saturating_sub(1).max(1);
            if l.back.contains(c) {
                return Some(RunsChoice::Back);
            } else if l.list.up.contains(c) {
                self.scroll = self.scroll.saturating_sub(page);
            } else if l.list.down.contains(c) {
                self.scroll = (self.scroll + page).min(max_scroll(n, visible));
            } else if let Some(i) = under {
                self.selected = i;
            }
        }
        (input.back || input.activate).then_some(RunsChoice::Back)
    }

    /// Draws the whole screen over whatever is already in `ui`. `now` is
    /// the time in seconds since the Unix epoch, for saying how long ago a
    /// run ended.
    pub fn draw(&self, ui: &mut Ui, runs: &[PastRun], now: u64) {
        self.screen_size.set(ui.size());
        ui.at_least(LEAST, |ui| self.draw_whole(ui, runs, now));
    }

    /// [`RunsScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, runs: &[PastRun], now: u64) {
        let runs = self.on_show(runs);
        let l = RunsLayout::new(ui.width(), ui.height());
        let f = &l.frame;
        let k = f.k();
        f.draw_base(ui);
        let title = Lettering {
            scale: 3 * f.scale,
            spacing: 4 * f.scale,
        };
        let head = f.p(f.size.x / 2.0, TITLE_Y);
        title.draw_centered(ui, head.x, head.y, GOLD, TITLE);
        let sub = f.p(f.size.x / 2.0, SUBTITLE_Y);
        let (body, label) = (f.body(), f.label());
        let (subtitle, none, hint) = if self.daily {
            (DAILY_SUBTITLE, NO_DAILY, NO_DAILY_HINT)
        } else {
            (SUBTITLE, NO_RUNS, NO_RUNS_HINT)
        };
        body.draw_centered(ui, sub.x, sub.y, BONE, subtitle);
        let shrunk = fitted(self.screen_size.get(), LEAST).1;
        for (i, (r, name)) in l.tabs.into_iter().zip(TABS).enumerate() {
            let up = self.daily == (i == 1);
            trim::button(ui, r, k, up);
            let y = (r.center().y - body.height() / 2.0).round();
            let color = if up { SHEEN } else { DIM_TEXT };
            body.draw_centered(ui, r.center().x, y, color, name);
            if !up && self.cursor.is_some_and(|c| r.contains(c / shrunk)) {
                draw_hover(ui, r, k);
            }
        }

        let visible = l.list.visible();
        let scroll = self.scroll.min(max_scroll(runs.len(), visible));
        if let Some(plates) = l.bests.filter(|_| !runs.is_empty()) {
            for (r, best) in plates.into_iter().zip(bests(runs)) {
                draw_best(f, ui, r, &best);
            }
        }
        l.list.draw_frame(ui, k, scroll, runs.len());
        if runs.is_empty() {
            let c = l.list.plate.center();
            body.draw_centered(ui, c.x, c.y - body.height(), FAINT, none);
            label.draw_centered(ui, c.x, c.y + 8.0 * k, DIM_TEXT, hint);
        } else {
            let p = l.row(l.list.rows[0]);
            for (right, caption) in captions(&p) {
                label.draw_right(ui, right, l.captions_y + 4.0 * k, FAINT, caption);
            }
        }
        for (i, run) in runs.iter().enumerate().skip(scroll).take(visible) {
            let r = l.list.rows[i - scroll];
            // Places are counted from the best of a day.
            let first = runs.partition_point(|r| r.daily > run.daily);
            draw_run(&l, ui, r, i - first, run, self.selected == i);
            if i + 1 < runs.len().min(scroll + visible) {
                let y = r.bottom() + (PITCH - ROW) / 2.0 * k;
                ui.rect(r.x, y, r.w, k, CELL_SHADE);
            }
        }

        leather_plate(ui, l.back, k);
        let y = (l.back.y + (l.back.h - body.height()) / 2.0).round();
        body.draw_centered(ui, l.back.center().x, y, BONE, BACK_LABEL);
        let said = runs.get(self.hovered.unwrap_or(self.selected));
        let (text, note) = said.map_or_else(
            || ((String::new(), DIM_TEXT, String::new(), Vec::new()), None),
            |run| status(run, now),
        );
        f.draw_status(ui, text, None, note);
        f.draw_hints(ui, HINTS, HINTS);

        let row_of = |i: usize| l.list.row(scroll, i).filter(|_| i < runs.len());
        if let Some(r) = row_of(self.selected) {
            draw_selection(ui, r, k);
        }
        let hovered = self.hovered.filter(|&i| i != self.selected);
        if let Some(r) = hovered.and_then(row_of) {
            draw_hover(ui, r, k);
        }
    }
}

/// The columns' captions, each with the right end it is drawn to.
fn captions(p: &RowLayout) -> [(f32, &'static str); 4] {
    [
        (p.reached_right, "Reached"),
        (p.worth_right, "Net worth"),
        (p.slain_right, "Slain"),
        (p.time_right, "Time"),
    ]
}

/// One of the bests on its plate in `r`: the caption, whose it is, and the
/// figure under them.
fn draw_best(f: &TownFrame, ui: &mut Ui, r: Rect, best: &(&str, String, &str)) {
    let k = f.k();
    let (caption, figure, whose) = best;
    let (body, label, small) = (f.body(), f.label(), f.small());
    leather_plate(ui, r, k);
    let (x, right) = (r.x + BEST_PAD * k, r.right() - BEST_PAD * k);
    let y = r.y + 7.0 * k;
    label.draw(ui, x, y, DIM_TEXT, caption);
    let room = right - x - label.width(caption) - 10.0 * k;
    small.draw_right(ui, right, y, FAINT, &small.fit(whose, room));
    let (lt, figure) = inv::best(&[body, label], figure, right - x);
    lt.draw(ui, x, r.y + 24.0 * k, GOLD, &figure);
}

/// One past run, the one at place `i` counted from 0.
fn draw_run(l: &RunsLayout, ui: &mut Ui, r: Rect, i: usize, run: &PastRun, picked: bool) {
    let f = &l.frame;
    let k = f.k();
    let p = l.row(r);
    let (body, small, label) = (f.body(), f.small(), f.label());
    let middle = |lt: Lettering| (r.y + (r.h - lt.height()) / 2.0).round();

    // The first three places in gold, silver and bronze.
    let metal = [GOLD, BONE, BRONZE].get(i).copied().unwrap_or(FAINT);
    let place = (i + 1).to_string();
    let lt = if body.width(&place) <= (PLACE_RIGHT - 4.0) * k {
        body
    } else {
        small
    };
    lt.draw_right(ui, p.place_right, middle(lt), metal, &place);
    icons::draw_emblem(ui, run.class, p.emblem.x, p.emblem.y, EMBLEM_U * k, {
        if picked {
            Color::WHITE
        } else {
            Color::rgb8(176, 170, 160)
        }
    });

    let room = p.text_right - p.text_x;
    let name_color = if picked { GOLD } else { BONE };
    let (date, name_room) = l.date(run, room);
    let name = body.fit(&run.name, name_room);
    body.draw(ui, p.text_x, p.line1, name_color, &name);
    if let Some(date) = date {
        // Both stand on one line: capitals stand on the seventh row of the
        // font's nine.
        let x = p.text_x + body.width(&name) + DATE_GAP * k;
        let y = p.line1 + 7.0 * (body.scale - small.scale) as f32;
        small.draw(ui, x, y, DIM_TEXT, &date);
    }
    let first = small.fit(&who(run), room);
    small.draw(ui, p.text_x, p.line2, GOLD, &first);
    let x = p.text_x + small.width(&first) + 14.0 * k;
    let rest = small.fit(&slain_by(run), p.text_right - x);
    small.draw(ui, x, p.line2, DIM_TEXT, &rest);

    let deep = label.fit(&reached(run), REACHED_COL * k);
    label.draw_right(ui, p.reached_right, middle(label), BONE, &deep);
    let lt = if price_width(body, k, run.worth) <= WORTH_COL * k {
        body
    } else {
        small
    };
    draw_price(ui, lt, k, p.worth_right, middle(lt), run.worth, GOLD);
    let kills = body.fit(&run.kills.to_string(), SLAIN_COL * k);
    body.draw_right(ui, p.slain_right, middle(body), BONE, &kills);
    let time = label.fit(&time_played(run.played), TIME_COL * k);
    label.draw_right(ui, p.time_right, middle(label), DIM_TEXT, &time);
}

/// Everything on the screen but its headings, for a screen of this size.
#[cfg(test)]
pub(crate) fn parts(w: u32, h: u32) -> Vec<Rect> {
    let l = RunsLayout::new(w, h);
    let (f, c) = (&l.frame, l.frame.content);
    let captions = Rect::new(c.x, l.captions_y, c.w, CAPTIONS_H * f.k());
    let mut parts = vec![
        l.list.plate,
        l.back,
        f.status,
        f.hints_rect(HINTS),
        captions,
    ];
    parts.extend(l.bests.into_iter().flatten());
    parts.extend(l.tabs);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::Class,
        races::Race,
        save::{daily_samples, past_samples},
    };

    /// The sizes the layout is held to, the least among them, and what it
    /// is laid out at for windows smaller than that.
    fn laid_out() -> impl Iterator<Item = (u32, u32)> {
        let big = [
            (1280, 720),
            (1920, 1080),
            (2560, 1440),
            (3840, 2160),
            (1024, 768),
            (800, 600),
            LEAST,
        ];
        let small = [(640, 480), (300, 900), (700, 300)].map(|size| fitted(size, LEAST).0);
        big.into_iter().chain(small)
    }

    fn press(f: impl FnOnce(&mut SavesInput)) -> SavesInput {
        let mut i = SavesInput::default();
        f(&mut i);
        i
    }

    #[test]
    fn everything_fits_and_nothing_overlaps_at_every_size() {
        for (w, h) in laid_out() {
            let l = RunsLayout::new(w, h);
            let f = &l.frame;
            let k = f.k();
            let parts = parts(w, h);
            for (i, a) in parts.iter().enumerate() {
                assert!(f.panel.encloses(a), "{w}x{h}: {a:?}");
                for b in &parts[i + 1..] {
                    assert!(!a.overlaps(b), "{w}x{h}: {a:?} on {b:?}");
                }
            }
            assert!(l.list.visible() >= if h >= 600 { 6 } else { 2 }, "{w}x{h}");
            let (body, small, label) = (f.body(), f.small(), f.label());
            for r in &l.list.rows {
                let p = l.row(*r);
                assert!(r.encloses(&p.emblem) && p.place_right < p.emblem.x);
                assert!(p.emblem.right() < p.text_x);
                assert!(p.line1 + body.height() <= p.line2);
                assert!(p.line2 + small.height() <= r.bottom());
                assert!(body.width("Twelve chars") <= p.text_right - p.text_x);
            }
            // The tabs are whole, and clear of the title between them.
            let title = Lettering {
                scale: 3 * f.scale,
                spacing: 4 * f.scale,
            };
            let left = f.p(f.size.x / 2.0, 0.0).x - title.width(TITLE) / 2.0;
            for (r, name) in l.tabs.into_iter().zip(TABS) {
                assert!(r.right() < left, "{w}x{h}: {name}");
                assert!(r.bottom() <= f.p(0.0, SUBTITLE_Y).y);
                assert!(body.width(name) <= r.w - 16.0 * k);
            }
            assert!(body.width(DAILY_SUBTITLE) <= l.list.plate.w, "{w}x{h}");
            assert!(body.width(NO_DAILY) <= l.list.plate.w, "{w}x{h}");
            assert!(label.width(NO_DAILY_HINT) <= l.list.plate.w, "{w}x{h}");
            // A date leaves room for the names the game gives, and gives way
            // itself where there is none.
            let p = l.row(l.list.rows[0]);
            let run = PastRun {
                daily: Some(20_726),
                ..past_samples()[0].clone()
            };
            let (date, room) = l.date(&run, p.text_right - p.text_x);
            assert_eq!(date.is_some(), w > 900, "{w}x{h}");
            assert!(date.is_none_or(|d| d == "30 September 2026"));
            assert!(body.width("Morwen") <= room, "{w}x{h}");
            // The columns hold their widest words, and the captions.
            assert!(label.width("Layer 99  Floor 5/5") <= REACHED_COL * k);
            assert!(price_width(body, k, 999_999) <= WORTH_COL * k);
            assert!(price_width(small, k, u64::from(u32::MAX)) <= WORTH_COL * k);
            assert!(body.width("9999") <= SLAIN_COL * k);
            assert!(label.width("99h 59m") <= TIME_COL * k);
            for ((_, caption), col) in
                captions(&p)
                    .into_iter()
                    .zip([REACHED_COL, WORTH_COL, SLAIN_COL, TIME_COL])
            {
                assert!(label.width(caption) <= col * k, "{caption}");
            }
            for r in l.bests.into_iter().flatten() {
                let room = r.w - 2.0 * BEST_PAD * k;
                assert!(body.width("Layer 9 Floor 5") <= room);
                assert!(label.width("Layer 9999 Floor 5") <= room);
            }
        }
        // The bests are there at the design size, and give way below it.
        assert!(RunsLayout::new(1280, 720).bests.is_some());
        assert!(RunsLayout::new(800, 400).bests.is_none());
        // So is all a row says, whoever they were.
        let l = RunsLayout::new(1280, 720);
        let p = l.row(l.list.rows[0]);
        for (race, class) in Race::ALL
            .into_iter()
            .flat_map(|r| Class::ALL.map(|c| (r, c)))
        {
            let line = format!("Level 12 {}", race.and_class(class));
            let by = "Slain by Lord of the Layer";
            let wide = l.frame.small().width(&line) + 14.0 + l.frame.small().width(by);
            assert!(wide <= p.text_right - p.text_x, "{line}: {wide}");
        }
    }

    #[test]
    fn time_played_reads_plainly() {
        let said = [0, 59, 60, 3_599, 3_600, 15_120].map(time_played);
        assert_eq!(said, ["0s", "59s", "1m", "59m", "1h 00m", "4h 12m"]);
    }

    #[test]
    fn the_bests_are_of_all_the_runs_and_the_first_of_equals() {
        let mut runs = past_samples();
        runs[2].kills = runs[0].kills;
        let said = bests(&runs).map(|(_, figure, whose)| format!("{figure} {whose}"));
        assert_eq!(
            said,
            [
                "6 ",
                "Layer 3 Floor 3 Ilvane",
                "48210 Ilvane",
                "412 Ilvane",
                "4h 12m Ilvane"
            ]
        );
        runs[4].worth = u64::MAX;
        assert_eq!(bests(&runs)[2].2, runs[4].name);
    }

    #[test]
    fn the_status_bar_says_the_rest_and_nothing_of_what_nobody_knows() {
        let mut run = past_samples().remove(0);
        let now = run.ended_at + 300;
        let ((_, _, detail, _), note) = status(&run, now);
        assert!(detail.starts_with("Layer 3  Floor 3/5   Slain by Bone Abbot   "));
        assert_eq!(note.unwrap().0, "Ended 5 minutes ago");
        run.slain_by.clear();
        run.run_trait = None;
        assert_eq!(status(&run, now).0.2, "Layer 3  Floor 3/5");
        // One of a daily dungeon says which.
        run.daily = Some(20_819);
        assert_eq!(status(&run, now).0.3[1].0, "Daily dungeon, 1 January 2027");
    }

    #[test]
    fn the_keys_the_wheel_and_the_mouse_go_through_the_list_and_back() {
        let mut s = RunsScreen::new();
        let n = 30;
        let l = RunsLayout::new(1280, 720);
        let visible = l.list.visible();
        s.update_input(n, &press(|i| i.up = true));
        assert_eq!(s.selected(), 0, "it stops at the ends");
        for _ in 0..40 {
            assert_eq!(s.update_input(n, &press(|i| i.down = true)), None);
        }
        assert_eq!((s.selected(), s.scroll), (n - 1, n - visible));
        s.update_input(n, &press(|i| i.wheel = 100.0));
        assert_eq!((s.selected(), s.scroll), (n - 1, 0));
        // The mouse lights a row, and picks it with a click.
        let at = |r: Rect, click| {
            press(|i| {
                i.cursor = Some(r.center());
                i.click = click;
            })
        };
        s.update_input(n, &at(l.list.rows[2], false));
        assert_eq!((s.selected(), s.hovered()), (n - 1, Some(2)));
        assert_eq!(s.update_input(n, &at(l.list.rows[2], true)), None);
        assert_eq!(s.selected(), 2);
        s.update_input(n, &at(l.list.down, true));
        assert_eq!(s.scroll, visible - 1);
        s.opened();
        assert_eq!((s.selected(), s.scroll, s.hovered()), (0, 0, None));
        // Every way back.
        for input in [
            at(l.back, true),
            press(|i| i.back = true),
            press(|i| i.activate = true),
        ] {
            assert_eq!(s.update_input(n, &input), Some(RunsChoice::Back));
        }
    }

    #[test]
    fn daily_runs_are_on_their_own_tab_and_the_others_on_theirs() {
        let all = [daily_samples(), past_samples()].concat();
        assert_eq!(crate::save::ranked(all.clone()), all);
        let mut s = RunsScreen::new();
        let others = s.on_show(&all);
        assert_eq!(others, past_samples());
        // The bests go by the tab's own.
        assert_eq!(bests(others)[0].1, "6");
        let l = RunsLayout::new(1280, 720);
        let on = |r: Rect| {
            press(|i| {
                i.cursor = Some(r.center());
                i.click = true;
            })
        };
        // By the keys, and by the mouse; the choice begins at the top.
        for (to, back) in [
            (press(|i| i.right = true), press(|i| i.left = true)),
            (on(l.tabs[1]), on(l.tabs[0])),
        ] {
            s.update_input(6, &press(|i| i.down = true));
            assert_eq!(s.update_input(6, &to), None);
            assert!(s.daily());
            assert_eq!(s.selected(), 0);
            assert_eq!(s.on_show(&all), daily_samples());
            s.update_input(5, &to);
            assert!(s.daily(), "the last there is");
            s.update_input(5, &back);
            assert!(!s.daily());
            s.update_input(6, &back);
            assert!(!s.daily(), "the first");
        }
        // It opens on the others, whatever was up before.
        s.turn_to(true);
        assert!(s.on_show(&past_samples()).is_empty());
        s.opened();
        assert!(!s.daily());
    }

    #[test]
    fn it_draws_at_every_size_with_runs_and_with_none() {
        let mut long = past_samples();
        long[0].name = "W".repeat(60);
        long[0].worth = u64::MAX;
        long[0].kills = u32::MAX;
        long[0].played = u64::MAX;
        let long = vec![long; 5].concat();
        let mut daily = long.clone();
        daily.iter_mut().for_each(|r| r.daily = Some(u32::MAX));
        for runs in [Vec::new(), past_samples(), long, daily_samples(), daily] {
            for (w, h) in laid_out().chain([(1, 1), (300, 200)]) {
                let mut s = RunsScreen::new();
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, &runs, 0);
                s.update_input(runs.len(), &press(|i| i.down = true));
                s.draw(&mut ui, &runs, 0);
                s.turn_to(true);
                s.draw(&mut ui, &runs, 0);
                assert!(ui.quad_count() > 0);
            }
        }
    }
}
