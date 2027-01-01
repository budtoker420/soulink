//! The characters screen: the saved characters, listed by class, to carry
//! one on, start a new one or delete one (spec 4.7). It is the first thing
//! the game shows when there is a character saved.
//!
//! The game hands it each tick ([`SavesScreen::update`]) with the saves in
//! listing order ([`crate::save::in_order`]) until it answers with a
//! [`SavesChoice`].
//!
//! Under the game's name, the list: a heading for each class that has any
//! characters, and a row for each character with its class emblem, its
//! name, level and race, where it waits, the coin in its purse, the
//! enemies it has slain and how long ago it was played. A character whom
//! death is not the end of has [`NO_PERMADEATH`] in small letters after its
//! name, and one in a daily dungeon [`DAILY`]; the others, who are the rule,
//! have nothing. The list scrolls when
//! it does not fit, with the wheel or its buttons. Under it five plates:
//! New character, Daily dungeon, Leaderboard, Settings and Quit. The status bar says more
//! of what is selected or under the mouse, and asks before a character is
//! deleted.
//!
//! Up and Down run through the characters and then the plates, and round
//! again; Enter takes what is selected. Delete or X asks to delete the
//! character selected; Enter then deletes it, Escape or a move keeps it. A click on a
//! plate takes it; one on a character picks them, and a second takes them.
//! The selected character's row has a small delete mark at its end that asks
//! the same, and deletes on a second click, but not on one that comes so
//! soon that it is the first's double. Escape never leaves the screen.
//!
//! It comes up on the character last played ([`SavesScreen::opened`]).
//!
//! Drawn in the town screens' frame ([`TownFrame`]) over the town, darkened.
//! Input handling is pure ([`SavesScreen::update_input`] over a
//! [`SavesInput`]) so it is tested without a window.

use std::{cell::Cell, cmp::Reverse};

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2, ui::fitted};

use crate::{
    daily,
    hud::{self, Lettering},
    inventory_icons as icons,
    inventory_ui::{
        self as inv, BAD, BONE, BRONZE, BRONZE_DK, CELL_SHADE, DIM_TEXT, FAINT, GOLD, Rect,
        StatusText, leather_plate,
    },
    items::Class,
    save::{SaveId, Summary, Where},
    shop_ui::{
        ListLayout, Notice, TownFrame, draw_hover, draw_price, draw_selection, max_scroll,
        price_width, scroll_to_show, wheel_scroll,
    },
    trim,
};

/// What the player decided on the characters screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavesChoice {
    /// Carry on with this character.
    Continue(SaveId),
    /// Start a new character: on to the race screen.
    New,
    /// The same, for the daily dungeon.
    Daily,
    /// Delete this character for good. The player has already confirmed
    /// it. The screen stays up; the next tick's list is without it.
    Delete(SaveId),
    /// Look over the past runs: on to the leaderboard.
    Leaderboard,
    /// Change the settings.
    Settings,
    /// End the game.
    Quit,
}

/// What the selection, the mouse or the status bar can rest on: a saved
/// character by its index in the list, or one of the plates under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Save(usize),
    New,
    Daily,
    Leaderboard,
    Settings,
    Quit,
}

/// The plates under the list, from the left.
const PLATES: [Pick; 5] = [
    Pick::New,
    Pick::Daily,
    Pick::Leaderboard,
    Pick::Settings,
    Pick::Quit,
];

impl Pick {
    /// The same pick in a list of `n` saves: a save past the end becomes
    /// the last one, or New when there are none.
    fn clamp(self, n: usize) -> Pick {
        match self {
            Pick::Save(_) if n == 0 => Pick::New,
            Pick::Save(i) => Pick::Save(i.min(n - 1)),
            other => other,
        }
    }

    /// Its place in the run the keyboard goes through: the saves, then the
    /// plates.
    fn index(self, n: usize) -> usize {
        match self {
            Pick::Save(i) => i,
            Pick::New => n,
            Pick::Daily => n + 1,
            Pick::Leaderboard => n + 2,
            Pick::Settings => n + 3,
            Pick::Quit => n + 4,
        }
    }

    /// The pick at place `i` of that run.
    fn at(i: usize, n: usize) -> Pick {
        i.checked_sub(n)
            .map_or(Pick::Save(i), |plate| PLATES[plate])
    }
}

/// One line of the list: a class's heading, or that of the saves that
/// cannot be read (`None`), or a save by its index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Heading(Option<Class>),
    Save(usize),
}

/// The lines of the list for `saves` in listing order: a heading over each
/// run of saves of one class, then the saves.
pub fn lines(saves: &[Summary]) -> Vec<Line> {
    let mut out = Vec::with_capacity(saves.len() + Class::ALL.len());
    let mut last = None;
    for (i, s) in saves.iter().enumerate() {
        let class = s.unread.is_none().then_some(s.class);
        if last != Some(class) {
            out.push(Line::Heading(class));
            last = Some(class);
        }
        out.push(Line::Save(i));
    }
    out
}

/// The line save `i` is on.
fn line_of(lines: &[Line], i: usize) -> Option<usize> {
    lines.iter().position(|&l| l == Line::Save(i))
}

/// The first line on show, moved as little as it must to show save `i`,
/// and its class's heading too when it is the first of its class.
fn show_save(scroll: usize, lines: &[Line], i: usize, visible: usize) -> usize {
    let Some(at) = line_of(lines, i) else {
        return scroll;
    };
    let len = lines.len();
    let mut s = scroll;
    if at > 0 && matches!(lines[at - 1], Line::Heading(_)) {
        s = scroll_to_show(s, at - 1, visible, len);
    }
    scroll_to_show(s, at, visible, len)
}

/// The save played last of all that can be read: the greatest `saved_at`, the first in the
/// list among equals.
pub fn last_played(saves: &[Summary]) -> Option<usize> {
    saves
        .iter()
        .enumerate()
        .filter(|(_, s)| s.unread.is_none())
        .max_by_key(|&(i, s)| (s.saved_at, Reverse(i)))
        .map(|(i, _)| i)
}

/// How long ago something saved at `then` was played, at `now` (both in
/// seconds since the Unix epoch): "just now", "5 minutes ago", "3 hours
/// ago", "yesterday", "3 days ago", "6 weeks ago", "4 months ago", "2 years
/// ago". A time still to come counts as just now.
pub fn time_ago(now: u64, then: u64) -> String {
    const MINUTE: u64 = 60;
    const HOUR: u64 = 60 * MINUTE;
    const DAY: u64 = 24 * HOUR;
    const WEEK: u64 = 7 * DAY;
    const MONTH: u64 = 30 * DAY;
    const YEAR: u64 = 365 * DAY;
    let s = now.saturating_sub(then);
    let ago = |n: u64, unit: &str| {
        if n == 1 {
            format!("1 {unit} ago")
        } else {
            format!("{n} {unit}s ago")
        }
    };
    match s {
        _ if s < MINUTE => "just now".to_string(),
        _ if s < HOUR => ago(s / MINUTE, "minute"),
        _ if s < DAY => ago(s / HOUR, "hour"),
        _ if s < 2 * DAY => "yesterday".to_string(),
        _ if s < 2 * WEEK => ago(s / DAY, "day"),
        _ if s < 60 * DAY => ago(s / WEEK, "week"),
        _ if s < YEAR => ago(s / MONTH, "month"),
        _ => ago(s / YEAR, "year"),
    }
}

/// "Cannot be read: version is missing".
fn cannot_read(why: &str) -> String {
    format!("{UNREAD}: {why}")
}

/// "Level 6 Orc": all a row says, under its class's heading.
fn level_and_race(s: &Summary) -> String {
    format!("Level {} {}", s.level, s.race.name())
}

/// "Waits in Town, before layer 2" or "Waits on Layer 1  Floor 3/5".
fn waits(at: Where) -> String {
    match at {
        Where::Town { .. } | Where::Visit { .. } => format!("Waits in {}", at.label()),
        Where::Floor { .. } => format!("Waits on {}", at.label()),
    }
}

/// The question the status bar asks before `s` is deleted, with the name
/// cut down if it must be for the whole to fit `room` pixels in `lt`:
/// "Delete Brakka, level 6 Orc Barbarian?".
pub(crate) fn delete_question(s: &Summary, lt: Lettering, room: f32) -> String {
    let ask = |name: &str| match s.unread {
        Some(_) => format!("Delete {name}, which cannot be read?"),
        None => format!(
            "Delete {name}, level {} {}?",
            s.level,
            s.race.and_class(s.class)
        ),
    };
    let whole = ask(&s.name);
    if lt.width(&whole) <= room {
        return whole;
    }
    let name = lt.fit(&s.name, room - lt.width(&ask("")));
    lt.fit(&ask(&name), room)
}

/// How long after the screen asks, in seconds, a click on the mark deletes:
/// the second of a double click never does.
const DELETE_WAIT: f32 = 0.5;

/// The status bar's second line while it asks.
pub const CONFIRM_LINE: &str = "Enter deletes, Esc keeps, or click the X again";

/// What an empty list says, and the line under it.
pub const NO_CHARACTERS: &str = "No characters yet";
pub const NO_CHARACTERS_HINT: &str = "Begin one with New character";

/// What a row says after the name of a character whom death is not the end
/// of ([`Summary::permadeath`] is off).
pub const NO_PERMADEATH: &str = "No permadeath";
/// What it says there of one in a daily dungeon ([`Summary::daily`]).
pub const DAILY: &str = "Daily";

/// The heading over the saves that cannot be read, and what each says
/// before why.
pub const UNREAD: &str = "Cannot be read";

/// The key hints, and a shorter line for a small window.
pub const SAVES_HINTS: &str =
    "Up/Down choose   Enter select   Del/X delete   Click a character twice to play";
pub const SAVES_HINTS_SHORT: &str = "Up/Down choose   Enter select   X delete";

/// The plates' words.
const NEW_LABEL: &str = "New character";
const DAILY_LABEL: &str = "Daily dungeon";
const LEADERBOARD_LABEL: &str = "Leaderboard";
const SETTINGS_LABEL: &str = "Settings";
const QUIT_LABEL: &str = "Quit";

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The least the screen is laid out at, which its columns and its plates
/// take: in a smaller window it is all shrunk to fit.
pub(crate) const LEAST: (u32, u32) = (800, 400);
/// A row's height and the step from one to the next, at the design size.
const ROW: f32 = 40.0;
const PITCH: f32 = 44.0;
/// The class emblem at the start of a row: its grid unit and its offset.
const EMBLEM_U: f32 = 2.0;
const EMBLEM_AT: f32 = 4.0;
/// Where a row's name and the line under it start.
const TEXT_X: f32 = 52.0;
/// The air between what comes first on either of those lines and what
/// follows it.
const TEXT_GAP: f32 = 14.0;
/// The delete mark at the end of the selected row, and the room after it.
const MARK: f32 = 20.0;
const MARK_PAD: f32 = 10.0;
/// The columns at the right of a row, at the design size, from the right:
/// when it was played, the enemies slain and the purse.
const PLAYED_COL: f32 = 120.0;
const SLAIN_COL: f32 = 80.0;
const PURSE_COL: f32 = 120.0;
const COL_GAP: f32 = 16.0;
/// The plates under the list, where there is the room, and the air between
/// them and the list.
const ACTION_W: f32 = 220.0;
const ACTION_H: f32 = 40.0;
const ACTION_GAP: f32 = 16.0;
const ACTIONS_AIR: f32 = 12.0;
/// The least air round the words on one, both sides together.
const ACTION_PAD: f32 = 16.0;
/// The tops of the game's name and the line under it, at the design size.
const NAME_Y: f32 = 24.0;
const SUBTITLE_Y: f32 = 62.0;

/// Where everything on the characters screen goes, for one screen size.
#[derive(Debug, Clone, PartialEq)]
pub struct SavesLayout {
    pub frame: TownFrame,
    pub list: ListLayout,
    /// The New character, Daily dungeon, Leaderboard, Settings and Quit
    /// plates.
    pub new: Rect,
    pub daily: Rect,
    /// The words on that one, which a small window has not the room for all
    /// of.
    daily_label: &'static str,
    pub leaderboard: Rect,
    pub settings: Rect,
    pub quit: Rect,
}

/// Where the pieces of one row go, for drawing and for checking they fit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowLayout {
    pub emblem: Rect,
    /// Where the name and the line under it start, and how far they reach.
    pub text_x: f32,
    pub text_right: f32,
    /// The right ends of the purse, slain and played columns.
    pub purse_right: f32,
    pub slain_right: f32,
    pub played_right: f32,
    /// The delete mark, drawn on the selected row only.
    pub mark: Rect,
    /// The tops of the two lines.
    pub line1: f32,
    pub line2: f32,
}

/// What the mouse is over on the characters screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavesHit {
    ScrollUp,
    ScrollDown,
    /// The delete mark on save `i`'s row.
    Mark(usize),
    /// A save's row, or a plate.
    Pick(Pick),
}

impl SavesLayout {
    pub fn new(w: u32, h: u32) -> Self {
        let frame = TownFrame::new(w, h);
        let k = frame.k();
        let c = frame.content;
        let actions_y = c.bottom() - ACTION_H * k;
        let plate = Rect::new(c.x, c.y, c.w, actions_y - ACTIONS_AIR * k - c.y);
        let list = ListLayout::new(plate, ROW, PITCH, k);
        let gap = ACTION_GAP * k;
        let room = c.w - 4.0 * gap;
        let mut widths = [ACTION_W * k; 5];
        let mut daily_label = DAILY_LABEL;
        if widths.iter().sum::<f32>() > room {
            // Each as wide as its words, and the air left shared out evenly:
            // the first word of Daily dungeon only, if there is too little.
            let words = |daily| {
                [
                    NEW_LABEL,
                    daily,
                    LEADERBOARD_LABEL,
                    SETTINGS_LABEL,
                    QUIT_LABEL,
                ]
                .map(|label| frame.body().width(label))
            };
            let air = |words: [f32; 5]| ((room - words.iter().sum::<f32>()) / 5.0).floor();
            if air(words(daily_label)) < ACTION_PAD * k {
                daily_label = DAILY;
            }
            let words = words(daily_label);
            let air = air(words);
            widths = words.map(|w| w + air);
        }
        let whole = widths.iter().sum::<f32>() + 4.0 * gap;
        let mut x = (c.center().x - whole / 2.0).round();
        let [new, daily, leaderboard, settings, quit] = widths.map(|w| {
            let r = Rect::new(x, actions_y, w, ACTION_H * k);
            x += w + gap;
            r
        });
        Self {
            frame,
            list,
            new,
            daily,
            daily_label,
            leaderboard,
            settings,
            quit,
        }
    }

    /// The plate of `pick`, if it is one of them.
    pub fn action(&self, pick: Pick) -> Option<Rect> {
        match pick {
            Pick::New => Some(self.new),
            Pick::Daily => Some(self.daily),
            Pick::Leaderboard => Some(self.leaderboard),
            Pick::Settings => Some(self.settings),
            Pick::Quit => Some(self.quit),
            Pick::Save(_) => None,
        }
    }

    /// The pieces of the row in `r`.
    pub fn row(&self, r: Rect) -> RowLayout {
        let k = self.frame.k();
        let mark = Rect::new(
            r.right() - (MARK_PAD + MARK) * k,
            r.y + (ROW - MARK) / 2.0 * k,
            MARK * k,
            MARK * k,
        );
        let played_right = mark.x - 14.0 * k;
        let slain_right = played_right - (PLAYED_COL + COL_GAP) * k;
        let purse_right = slain_right - (SLAIN_COL + COL_GAP) * k;
        let emblem = icons::EMBLEM_GRID * EMBLEM_U * k;
        RowLayout {
            emblem: Rect::new(r.x + 8.0 * k, r.y + EMBLEM_AT * k, emblem, emblem),
            text_x: r.x + TEXT_X * k,
            text_right: purse_right - (PURSE_COL + COL_GAP) * k,
            purse_right,
            slain_right,
            played_right,
            mark,
            line1: r.y + 4.0 * k,
            line2: r.y + 26.0 * k,
        }
    }

    /// The top line of `s`'s row, whose pieces are `p`: its name, cut down
    /// if it must be, and what goes after it and where, if anything does:
    /// [`DAILY`], or [`NO_PERMADEATH`] if death is not the end of them. The
    /// name gives way, never the words after it.
    fn name_line(&self, p: &RowLayout, s: &Summary) -> (String, Option<(Rect, &'static str)>) {
        let (body, small) = (self.frame.body(), self.frame.small());
        let room = p.text_right - p.text_x;
        let words = match (s.daily, s.permadeath) {
            (Some(_), _) => DAILY,
            (None, false) => NO_PERMADEATH,
            (None, true) => return (body.fit(&s.name, room), None),
        };
        let gap = TEXT_GAP * self.frame.k();
        let w = small.width(words);
        let name = body.fit(&s.name, room - gap - w);
        // Both stand on one line: capitals stand on the seventh row of the
        // font's nine.
        let y = p.line1 + 7.0 * (body.scale - small.scale) as f32;
        let x = p.text_x + body.width(&name) + gap;
        (name, Some((Rect::new(x, y, w, small.height()), words)))
    }

    /// The row on show for save `i`, with the list scrolled by `scroll`.
    pub fn save_row(&self, lines: &[Line], scroll: usize, i: usize) -> Option<Rect> {
        line_of(lines, i).and_then(|at| self.list.row(scroll, at))
    }

    /// What is under `pos`, with the list of `lines` scrolled by `scroll`
    /// and `selected` picked (the delete mark is on its row only).
    pub fn hit(
        &self,
        pos: Vec2,
        scroll: usize,
        lines: &[Line],
        selected: Pick,
    ) -> Option<SavesHit> {
        if self.list.up.contains(pos) {
            return Some(SavesHit::ScrollUp);
        }
        if self.list.down.contains(pos) {
            return Some(SavesHit::ScrollDown);
        }
        if let Pick::Save(i) = selected
            && let Some(r) = self.save_row(lines, scroll, i)
            && self.row(r).mark.contains(pos)
        {
            return Some(SavesHit::Mark(i));
        }
        if let Some(at) = self.list.hit(pos, scroll, lines.len()) {
            return match lines[at] {
                Line::Save(i) => Some(SavesHit::Pick(Pick::Save(i))),
                Line::Heading(_) => None,
            };
        }
        PLATES
            .into_iter()
            .find(|&p| self.action(p).is_some_and(|r| r.contains(pos)))
            .map(SavesHit::Pick)
    }

    /// The game's name over everything: the arrival banner's lettering made
    /// bigger.
    fn name_lettering(&self) -> Lettering {
        let s = self.frame.scale;
        Lettering {
            scale: 3 * s,
            spacing: 4 * s,
        }
    }
}

// ---------------------------------------------------------------------------
// Input and state
// ---------------------------------------------------------------------------

/// One tick's input for the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SavesInput {
    pub up: bool,
    pub down: bool,
    /// Left and right move between the plates.
    pub left: bool,
    pub right: bool,
    /// Enter: take what is selected, or delete once asked.
    pub activate: bool,
    /// Delete or X: ask to delete the character selected.
    pub delete: bool,
    /// Escape: keep the character after all.
    pub back: bool,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    /// The left button went down this tick.
    pub click: bool,
    /// Notches the wheel was turned, above 0 towards the top of the list.
    pub wheel: f32,
}

impl SavesInput {
    /// The keys the screen reads: the arrows and W/S (A/D), Enter,
    /// NumpadEnter and E, Delete and X, Escape, the left mouse button and
    /// the wheel.
    pub fn from_input(input: &InputState) -> Self {
        let any = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            up: any(&[KeyCode::ArrowUp, KeyCode::KeyW]),
            down: any(&[KeyCode::ArrowDown, KeyCode::KeyS]),
            left: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
            right: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
            activate: any(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE]),
            delete: any(&[KeyCode::Delete, KeyCode::KeyX]),
            back: any(&[KeyCode::Escape]),
            cursor: input.cursor_pos(),
            click: input.mouse_pressed(MouseButton::Left),
            wheel: input.wheel(),
        }
    }
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct SavesScreen {
    selected: Pick,
    /// Whether the selection has been put on the save played last; until
    /// the screen has seen a save it rests on New.
    placed: bool,
    /// The save that was, if the game knows it: two saved in one second
    /// cannot be told apart by when.
    played: Option<SaveId>,
    /// The first line on show.
    scroll: usize,
    /// The part of a row the wheel has turned and the list not yet gone.
    wheel: f32,
    /// What is under the mouse, while the mouse is the latest thing used.
    hovered: Option<Pick>,
    /// The character the screen is asking to delete.
    confirm: Option<SaveId>,
    /// Seconds since it asked.
    asked: f32,
    cursor: Option<Vec2>,
    notice: Notice,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for SavesScreen {
    fn default() -> Self {
        Self {
            selected: Pick::New,
            placed: false,
            played: None,
            scroll: 0,
            wheel: 0.0,
            hovered: None,
            confirm: None,
            asked: 0.0,
            cursor: None,
            notice: Notice::default(),
            screen_size: Cell::new((inv::DESIGN_W, inv::DESIGN_H)),
        }
    }
}

impl SavesScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The screen is put up: the selection goes to `played`, whom the player
    /// has just been, or without them to the save played last.
    pub fn opened(&mut self, played: Option<SaveId>) {
        self.selected = Pick::New;
        self.placed = false;
        self.played = played;
        self.hovered = None;
        self.confirm = None;
    }

    /// What is selected.
    pub fn selected(&self) -> Pick {
        self.selected
    }

    /// The first line of the list on show.
    #[cfg(test)]
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    /// What is under the mouse, while the mouse is the latest thing used.
    pub fn hovered(&self) -> Option<Pick> {
        self.hovered
    }

    /// The character the screen is asking to delete, if it is asking.
    pub fn confirming(&self) -> Option<&SaveId> {
        self.confirm.as_ref()
    }

    /// The line [`Self::tell`] put up, while it shows.
    #[cfg(test)]
    pub fn message(&self) -> Option<&str> {
        self.notice.text()
    }

    /// Shows `text` to the player in the status bar for a few seconds: a
    /// save that could not be read, or a character just deleted.
    pub fn tell(&mut self, text: impl Into<String>) {
        self.notice.say(text);
    }

    /// The selection and the first line on show for `saves`, kept in range:
    /// on the save played last if the screen has not placed it yet.
    fn view(&self, saves: &[Summary], lines: &[Line], visible: usize) -> (Pick, usize) {
        let n = saves.len();
        let played = self.played.as_ref();
        let played = played.and_then(|id| saves.iter().position(|s| s.id == *id));
        let (pick, scroll) = match played.or_else(|| last_played(saves)) {
            Some(i) if !self.placed => (Pick::Save(i), show_save(0, lines, i, visible)),
            _ => (self.selected.clamp(n), self.scroll),
        };
        (pick, scroll.min(max_scroll(lines.len(), visible)))
    }

    /// One tick, with the saved characters in listing order. `Some` when
    /// the player has decided something.
    pub fn update(
        &mut self,
        saves: &[Summary],
        input: &InputState,
        dt: f32,
    ) -> Option<SavesChoice> {
        self.update_input(saves, &SavesInput::from_input(input), dt)
    }

    /// [`Self::update`] over the screen's own input.
    pub fn update_input(
        &mut self,
        saves: &[Summary],
        input: &SavesInput,
        dt: f32,
    ) -> Option<SavesChoice> {
        self.notice.tick(dt);
        if self.confirm.is_some() {
            self.asked += dt;
        }
        let n = saves.len();
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let layout = SavesLayout::new(w, h);
        let visible = layout.list.visible();
        let lines = lines(saves);

        // Keep everything in range of this tick's list, which may be
        // shorter than the last.
        (self.selected, self.scroll) = self.view(saves, &lines, visible);
        self.placed |= n > 0;
        self.hovered = self.hovered.filter(|&p| p.clamp(n) == p);
        let asked = |sel: Pick, id: &SaveId| matches!(sel, Pick::Save(i) if saves[i].id == *id);
        if self
            .confirm
            .as_ref()
            .is_some_and(|id| !asked(self.selected, id))
        {
            self.confirm = None;
        }

        if input.back {
            self.confirm = None;
        }

        // The keyboard: the saves, then the plates, and round again; left and
        // right between the plates. Any move calls off a question.
        if input.up || input.down || input.left || input.right {
            self.confirm = None;
            self.hovered = None;
            let len = n + PLATES.len();
            let mut at = self.selected.index(n);
            if input.up {
                at = (at + len - 1) % len;
            }
            if input.down {
                at = (at + 1) % len;
            }
            if input.left && at > n {
                at -= 1;
            }
            if input.right && at >= n {
                at = (at + 1).min(len - 1);
            }
            self.selected = Pick::at(at, n);
            if let Pick::Save(i) = self.selected {
                self.scroll = show_save(self.scroll, &lines, i, visible);
            }
        }

        // The mouse: moving it shows what it is over, as what comes to be
        // under it when the wheel turns the list does. A click takes a plate
        // and picks a save, which a second click takes. The mark asks, and a
        // second click on it deletes.
        let len = lines.len();
        let turned = wheel_scroll(&mut self.scroll, &mut self.wheel, input.wheel, visible, len);
        let under = input
            .cursor
            .and_then(|c| layout.hit(c / shrunk, self.scroll, &lines, self.selected));
        if turned || input.cursor != self.cursor {
            self.hovered = match under {
                Some(SavesHit::Pick(p)) => Some(p),
                Some(SavesHit::Mark(i)) => Some(Pick::Save(i)),
                _ => None,
            };
        }
        self.cursor = input.cursor;
        let page = visible.saturating_sub(1).max(1);
        if input.click {
            match under {
                Some(SavesHit::ScrollUp) => self.scroll = self.scroll.saturating_sub(page),
                Some(SavesHit::ScrollDown) => {
                    self.scroll = (self.scroll + page).min(max_scroll(lines.len(), visible));
                }
                Some(SavesHit::Mark(i)) => {
                    let id = &saves[i].id;
                    if self.confirm.as_ref() != Some(id) {
                        self.ask(id);
                    } else if self.asked >= DELETE_WAIT {
                        self.confirm = None;
                        return Some(SavesChoice::Delete(id.clone()));
                    }
                }
                Some(SavesHit::Pick(p)) => {
                    let was_asking = self.confirm.take().is_some();
                    let again = self.selected == p && !was_asking;
                    let plate = !matches!(p, Pick::Save(_));
                    self.selected = p;
                    self.hovered = Some(p);
                    if again || plate {
                        return self.take(saves);
                    }
                }
                None => {}
            }
        }

        if input.activate {
            if let Some(id) = self.confirm.take() {
                return Some(SavesChoice::Delete(id));
            }
            return self.take(saves);
        }
        if input.delete
            && let Pick::Save(i) = self.selected
        {
            self.ask(&saves[i].id);
        }
        None
    }

    /// Asks whether to delete the save selected, which is `id`.
    fn ask(&mut self, id: &SaveId) {
        self.confirm = Some(id.clone());
        self.asked = 0.0;
    }

    /// Enter or a click on what is selected.
    fn take(&self, saves: &[Summary]) -> Option<SavesChoice> {
        Some(match self.selected {
            Pick::Save(i) => SavesChoice::Continue(saves.get(i)?.id.clone()),
            Pick::New => SavesChoice::New,
            Pick::Daily => SavesChoice::Daily,
            Pick::Leaderboard => SavesChoice::Leaderboard,
            Pick::Settings => SavesChoice::Settings,
            Pick::Quit => SavesChoice::Quit,
        })
    }

    /// Draws the whole screen over whatever is already in `ui`. `now` is
    /// the time in seconds since the Unix epoch, for saying how long ago
    /// each character was played.
    pub fn draw(&self, ui: &mut Ui, saves: &[Summary], now: u64) {
        self.screen_size.set(ui.size());
        ui.at_least(LEAST, |ui| self.draw_whole(ui, saves, now));
    }

    /// [`SavesScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, saves: &[Summary], now: u64) {
        let l = SavesLayout::new(ui.width(), ui.height());
        let f = &l.frame;
        let k = f.k();
        f.draw_base(ui);

        // The game's name and what the screen is.
        let name = l.name_lettering();
        let head = f.p(f.size.x / 2.0, NAME_Y);
        let title = name.fit("Soulink", f.panel.w - 64.0 * k);
        name.draw_centered(ui, head.x, head.y, GOLD, &title);
        let sub = f.p(f.size.x / 2.0, SUBTITLE_Y);
        f.body().draw_centered(ui, sub.x, sub.y, BONE, "Characters");

        let lines = lines(saves);
        let visible = l.list.visible();
        let (selected, scroll) = self.view(saves, &lines, visible);
        let hovered = self.hovered.filter(|&p| p.clamp(saves.len()) == p);
        let asking = self
            .confirm
            .as_ref()
            .filter(|id| matches!(selected, Pick::Save(i) if saves[i].id == **id))
            .is_some();
        let plate = l.list.plate;
        l.list.draw_frame(ui, k, scroll, lines.len());
        if saves.is_empty() {
            let c = plate.center();
            let b = f.body();
            b.draw_centered(ui, c.x, c.y - b.height(), FAINT, NO_CHARACTERS);
            let lt = f.label();
            let hint = lt.fit(NO_CHARACTERS_HINT, plate.w - 16.0 * k);
            lt.draw_centered(ui, c.x, c.y + 8.0 * k, DIM_TEXT, &hint);
        }
        for (row_i, r) in l.list.rows.iter().enumerate() {
            let at = scroll + row_i;
            let Some(&line) = lines.get(at) else {
                break;
            };
            match line {
                Line::Heading(class) => draw_heading_row(&l, ui, *r, class),
                Line::Save(i) => {
                    let picked = selected == Pick::Save(i);
                    let mark = picked.then_some(asking);
                    draw_save_row(&l, ui, *r, &saves[i], now, picked, mark);
                    let next_is_save = matches!(lines.get(at + 1), Some(Line::Save(_)));
                    if next_is_save && row_i + 1 < visible {
                        let y = r.bottom() + (PITCH - ROW) / 2.0 * k;
                        ui.rect(r.x, y, r.w, k, CELL_SHADE);
                    }
                }
            }
        }

        // The plates under the list.
        let body = f.body();
        for (pick, r, label) in [
            (Pick::New, l.new, NEW_LABEL),
            (Pick::Daily, l.daily, l.daily_label),
            (Pick::Leaderboard, l.leaderboard, LEADERBOARD_LABEL),
            (Pick::Settings, l.settings, SETTINGS_LABEL),
            (Pick::Quit, l.quit, QUIT_LABEL),
        ] {
            leather_plate(ui, r, k);
            let color = match (selected == pick, pick) {
                (true, Pick::Quit) => hud::TEXT_BLOOD,
                (true, _) => BONE,
                _ => DIM_TEXT,
            };
            let ty = (r.y + (r.h - body.height()) / 2.0).round();
            let text = body.fit(label, r.w - ACTION_PAD * k);
            body.draw_centered(ui, r.center().x, ty, color, &text);
        }

        // The status bar: the question, else what is under the mouse or
        // selected.
        let room = f.status.w - 24.0 * k;
        let (text, message, note) = match selected {
            Pick::Save(i) if asking => {
                let q = delete_question(&saves[i], body, room);
                (
                    (q, BAD, String::new(), Vec::new()),
                    Some(CONFIRM_LINE),
                    None,
                )
            }
            _ => {
                let (text, note) = status(saves, hovered.unwrap_or(selected), now);
                (text, self.notice.text(), note)
            }
        };
        f.draw_status(ui, text, message, note);
        f.draw_hints(ui, SAVES_HINTS, SAVES_HINTS_SHORT);

        let rect_of = |p: Pick| match p {
            Pick::Save(i) => l.save_row(&lines, scroll, i),
            other => l.action(other),
        };
        if let Some(r) = rect_of(selected) {
            draw_selection(ui, r, k);
        }
        if let Some(r) = hovered.filter(|&h| h != selected).and_then(rect_of) {
            draw_hover(ui, r, k);
        }
    }
}

/// A class's heading in the list: its name, the columns' captions, and a
/// rule under them. The saves that cannot be read have no columns.
fn draw_heading_row(l: &SavesLayout, ui: &mut Ui, r: Rect, class: Option<Class>) {
    let f = &l.frame;
    let k = f.k();
    let p = l.row(r);
    let title = f.title();
    // Capitals stand on the seventh row of the font's nine.
    let base = r.bottom() - 8.0 * k;
    let ty = base - 7.0 * title.scale as f32;
    let (words, color) = class.map_or((UNREAD, FAINT), |c| (c.name(), GOLD));
    title.draw(ui, r.x + 8.0 * k, ty, color, words);
    let label = f.label();
    let ly = base - 7.0 * label.scale as f32;
    for (right, caption) in [
        (p.purse_right, "Purse"),
        (p.slain_right, "Slain"),
        (p.played_right, "Last played"),
    ]
    .into_iter()
    .filter(|_| class.is_some())
    {
        label.draw_right(ui, right, ly, FAINT, caption);
    }
    ui.rect(
        r.x + 4.0 * k,
        r.bottom() - 2.0 * k,
        r.w - 8.0 * k,
        k,
        BRONZE_DK,
    );
}

/// One saved character: the class emblem, the name and whether death is not
/// the end of it, the level and race and where it waits, then the purse,
/// the enemies slain and when it was played. One that cannot be read is
/// greyed, and has only its name and why. `mark` is the delete mark on the
/// selected row: lit while the screen asks.
fn draw_save_row(
    l: &SavesLayout,
    ui: &mut Ui,
    r: Rect,
    s: &Summary,
    now: u64,
    picked: bool,
    mark: Option<bool>,
) {
    let f = &l.frame;
    let k = f.k();
    let p = l.row(r);
    if let Some(lit) = mark {
        draw_mark(ui, p.mark, k, lit);
    }
    if let Some(why) = &s.unread {
        let (body, small) = (f.body(), f.small());
        let room = p.played_right - p.text_x;
        body.draw(ui, p.text_x, p.line1, FAINT, &body.fit(&s.name, room));
        let why = small.fit(&cannot_read(why), room);
        small.draw(ui, p.text_x, p.line2, DIM_TEXT, &why);
        return;
    }
    let tint = if picked {
        Color::WHITE
    } else {
        Color::rgb8(176, 170, 160)
    };
    icons::draw_emblem(ui, s.class, p.emblem.x, p.emblem.y, EMBLEM_U * k, tint);

    let (body, small, label) = (f.body(), f.small(), f.label());
    let room = p.text_right - p.text_x;
    let name_color = if picked { GOLD } else { BONE };
    let (name, note) = l.name_line(&p, s);
    body.draw(ui, p.text_x, p.line1, name_color, &name);
    if let Some((at, words)) = note {
        small.draw(ui, at.x, at.y, DIM_TEXT, words);
    }
    let first = small.fit(&level_and_race(s), room);
    small.draw(ui, p.text_x, p.line2, GOLD, &first);
    let x = p.text_x + small.width(&first) + TEXT_GAP * k;
    let rest = small.fit(&s.at.label(), p.text_right - x);
    if !rest.is_empty() {
        small.draw(ui, x, p.line2, DIM_TEXT, &rest);
    }

    let vy = (r.y + (r.h - body.height()) / 2.0).round();
    if price_width(body, k, s.currency) <= PURSE_COL * k {
        draw_price(ui, body, k, p.purse_right, vy, s.currency, GOLD);
    } else {
        let y = (r.y + (r.h - small.height()) / 2.0).round();
        draw_price(ui, small, k, p.purse_right, y, s.currency, GOLD);
    }
    let kills = body.fit(&s.kills.to_string(), SLAIN_COL * k);
    body.draw_right(ui, p.slain_right, vy, BONE, &kills);
    let ago = label.fit(&time_ago(now, s.saved_at), PLAYED_COL * k);
    let ly = (r.y + (r.h - label.height()) / 2.0).round();
    label.draw_right(ui, p.played_right, ly, DIM_TEXT, &ago);
}

/// The delete mark: a small X on leather, red while the screen asks.
fn draw_mark(ui: &mut Ui, m: Rect, k: f32, lit: bool) {
    let (edge, cross) = if lit { (BAD, BAD) } else { (BRONZE, DIM_TEXT) };
    trim::slot(ui, m, k, edge);
    // Two diagonals of little squares.
    let steps = 6;
    let s = 2.0 * k;
    let span = m.w - 10.0 * k;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32 * (span - s);
        let (x0, y0) = (m.x + 5.0 * k, m.y + 5.0 * k);
        ui.rect(x0 + t, y0 + t, s, s, cross);
        ui.rect(x0 + span - s - t, y0 + t, s, s, cross);
    }
}

/// What the status bar says about `pick`, and the note on the right of its
/// detail line.
fn status(saves: &[Summary], pick: Pick, now: u64) -> (StatusText, Option<(String, Color)>) {
    match pick {
        Pick::Save(i) if i < saves.len() => {
            let s = &saves[i];
            if let Some(why) = &s.unread {
                return ((s.name.clone(), FAINT, cannot_read(why), Vec::new()), None);
            }
            let detail = format!("{}   {} coin   {} slain", waits(s.at), s.currency, s.kills);
            let who = format!("Level {} {}", s.level, s.race.and_class(s.class));
            let mut tag = vec![(who, GOLD)];
            tag.extend(s.daily.map(|day| (daily::line(day), DIM_TEXT)));
            let note = (format!("Played {}", time_ago(now, s.saved_at)), DIM_TEXT);
            ((s.name.clone(), BONE, detail, tag), Some(note))
        }
        Pick::Daily => {
            let today = daily::date((now / (24 * 3600)) as u32);
            let detail = format!("{today}: one dungeon for everybody, and a new one every day");
            ((DAILY_LABEL.to_string(), GOLD, detail, Vec::new()), None)
        }
        Pick::Leaderboard => {
            let detail = "Past runs, best first".to_string();
            let title = LEADERBOARD_LABEL.to_string();
            ((title, GOLD, detail, Vec::new()), None)
        }
        Pick::Settings => {
            let detail = "Frame rate, screen, mouse, sound and updates".to_string();
            ((SETTINGS_LABEL.to_string(), GOLD, detail, Vec::new()), None)
        }
        Pick::Quit => {
            let detail = "Leave the game; every character stays saved".to_string();
            (
                (QUIT_LABEL.to_string(), hud::TEXT_BLOOD, detail, Vec::new()),
                None,
            )
        }
        _ => {
            let detail = "Choose a name, a race and a class, and begin a new run".to_string();
            ((NEW_LABEL.to_string(), GOLD, detail, Vec::new()), None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::races::Race;
    use crate::save::{SAMPLE_NOW, in_order, samples};

    const DT: f32 = 1.0 / 60.0;
    /// A name no row has room for.
    const LONG_NAME: &str = "Somebody with a name that goes on and on and on and on";
    const SIZES: [(u32, u32); 6] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1024, 768),
        (800, 600),
    ];
    /// Windows too small for the screen, which is shrunk to fit them.
    const SMALL: [(u32, u32); 5] = [(640, 480), (640, 400), (640, 320), (300, 900), (700, 300)];

    /// Every size the layout is held to: those tested, the least, and what
    /// it is laid out at for the small windows.
    fn laid_out() -> impl Iterator<Item = (u32, u32)> {
        let small = SMALL.map(|size| fitted(size, LEAST).0);
        SIZES.into_iter().chain([LEAST]).chain(small)
    }

    fn press(f: impl FnOnce(&mut SavesInput)) -> SavesInput {
        let mut i = SavesInput::default();
        f(&mut i);
        i
    }

    fn at(p: Vec2) -> SavesInput {
        press(|i| i.cursor = Some(p))
    }

    fn click(p: Vec2) -> SavesInput {
        press(|i| {
            i.cursor = Some(p);
            i.click = true;
        })
    }

    fn tick(s: &mut SavesScreen, saves: &[Summary], input: SavesInput) -> Option<SavesChoice> {
        s.update_input(saves, &input, DT)
    }

    /// `n` made-up characters of every class, in listing order.
    fn many(n: usize) -> Vec<Summary> {
        in_order(
            (0..n)
                .map(|i| Summary {
                    id: SaveId(format!("many-{i}")),
                    name: format!("Character {i}"),
                    race: Race::ALL[i % Race::ALL.len()],
                    class: Class::ALL[i % Class::ALL.len()],
                    level: 1 + i as u32,
                    at: Where::Floor {
                        depth: 1 + i as u32,
                    },
                    currency: 10 * i as u64,
                    kills: 3 * i as u32,
                    saved_at: SAMPLE_NOW - 3600 * (i as u64 + 1),
                    permadeath: true,
                    daily: None,
                    unread: None,
                })
                .collect(),
        )
    }

    /// A screen drawn once at `w` x `h`, so the mouse knows where things are.
    fn screen_at(w: u32, h: u32, saves: &[Summary]) -> SavesScreen {
        let s = SavesScreen::new();
        s.draw(&mut Ui::new(w, h), saves, SAMPLE_NOW);
        s
    }

    #[test]
    fn the_layout_fits_every_size() {
        let lines = lines(&samples());
        for (w, h) in laid_out() {
            let l = SavesLayout::new(w, h);
            let f = &l.frame;
            let k = f.k();
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&f.panel), "{w}x{h}");
            let hints = f.hints_rect(f.hints(SAVES_HINTS, SAVES_HINTS_SHORT));
            let parts = [
                ("list", l.list.plate),
                ("new", l.new),
                ("daily", l.daily),
                ("leaderboard", l.leaderboard),
                ("settings", l.settings),
                ("quit", l.quit),
                ("status", f.status),
                ("hints", hints),
            ];
            for (name, r) in parts {
                assert!(f.panel.encloses(&r), "{w}x{h}: {name} outside the panel");
            }
            for (i, (a, ra)) in parts.iter().enumerate() {
                for (b, rb) in &parts[i + 1..] {
                    assert!(!ra.overlaps(rb), "{w}x{h}: {a} on {b}");
                }
            }
            assert!(f.content.encloses(&l.new) && f.content.encloses(&l.quit));
            // A heading and a character under it, whatever the height.
            let rows = if h >= 600 { 6 } else { 2 };
            assert!(l.list.visible() >= rows, "{w}x{h}: {}", l.list.visible());
            for r in &l.list.rows {
                assert!(l.list.plate.encloses(r), "{w}x{h}");
                let p = l.row(*r);
                assert!(r.encloses(&p.emblem) && r.encloses(&p.mark), "{w}x{h}");
                assert!(p.emblem.right() < p.text_x);
                assert!(p.text_right + COL_GAP * k <= p.purse_right - PURSE_COL * k);
                assert!(p.purse_right + COL_GAP * k <= p.slain_right - SLAIN_COL * k);
                assert!(p.slain_right + COL_GAP * k <= p.played_right - PLAYED_COL * k);
                assert!(p.played_right < p.mark.x);
                assert!(p.text_right - p.text_x > 150.0 * k, "{w}x{h}");
            }
            // Everything is found where it is drawn.
            let first = Pick::Save(0);
            for (row, line) in l.list.rows.iter().zip(&lines) {
                let want = match *line {
                    Line::Save(i) => Some(SavesHit::Pick(Pick::Save(i))),
                    Line::Heading(_) => None,
                };
                let c = Vec2::new(row.x + 4.0, row.center().y);
                assert_eq!(l.hit(c, 0, &lines, first), want, "{w}x{h}");
            }
            let mark = l.row(l.save_row(&lines, 0, 0).unwrap()).mark.center();
            assert_eq!(l.hit(mark, 0, &lines, first), Some(SavesHit::Mark(0)));
            assert_eq!(
                l.hit(mark, 0, &lines, Pick::Save(1)),
                Some(SavesHit::Pick(Pick::Save(0))),
                "the mark is on the selected row only"
            );
            let new = l.new.center();
            assert_eq!(
                l.hit(new, 0, &lines, first),
                Some(SavesHit::Pick(Pick::New))
            );
            assert_eq!(
                l.hit(l.daily.center(), 0, &lines, first),
                Some(SavesHit::Pick(Pick::Daily))
            );
            assert_eq!(
                l.hit(l.leaderboard.center(), 0, &lines, first),
                Some(SavesHit::Pick(Pick::Leaderboard))
            );
            assert_eq!(
                l.hit(l.settings.center(), 0, &lines, first),
                Some(SavesHit::Pick(Pick::Settings))
            );
            let quit = l.quit.center();
            assert_eq!(
                l.hit(quit, 0, &lines, first),
                Some(SavesHit::Pick(Pick::Quit))
            );
            let up = l.list.up.center();
            assert_eq!(l.hit(up, 0, &lines, first), Some(SavesHit::ScrollUp));
            let down = l.list.down.center();
            assert_eq!(l.hit(down, 0, &lines, first), Some(SavesHit::ScrollDown));
            assert_eq!(l.hit(Vec2::new(1.0, 1.0), 0, &lines, first), None);
        }
    }

    #[test]
    fn the_lettering_fits() {
        for (w, h) in laid_out() {
            let l = SavesLayout::new(w, h);
            let f = &l.frame;
            let k = f.k();
            let (body, small, label) = (f.body(), f.small(), f.label());
            let p = l.row(l.list.rows[0]);
            // The columns hold their widest numbers and words.
            assert!(price_width(body, k, 9_999_999) <= PURSE_COL * k);
            assert!(body.width("99999") <= SLAIN_COL * k);
            for words in [
                "59 minutes ago",
                "23 hours ago",
                "13 days ago",
                "12 months ago",
            ] {
                assert!(label.width(words) <= PLAYED_COL * k, "{words}");
            }
            // The headings' captions over their columns, clear of the
            // class's name.
            for (right, col, caption) in [
                (p.purse_right, PURSE_COL, "Purse"),
                (p.slain_right, SLAIN_COL, "Slain"),
                (p.played_right, PLAYED_COL, "Last played"),
            ] {
                assert!(label.width(caption) <= col * k, "{caption}");
                for class in Class::ALL {
                    let name_end = p.text_x + f.title().width(class.name());
                    assert!(right - label.width(caption) > name_end, "{class:?}");
                }
            }
            // A name of fourteen letters at least, twenty at the design size
            // and up, and the line under it.
            let room = p.text_right - p.text_x;
            assert!(body.width("Fourteen chars") <= room, "{w}x{h}");
            if w >= 1280 {
                assert!(body.width("Twenty letters, near") <= room, "{w}x{h}");
                for race in Race::ALL {
                    let line = format!("Level 12 {}   Town, before layer 4", race.name());
                    assert!(small.width(&line) <= room, "{line}");
                }
            }
            // The two lines stay in the row, clear of each other.
            let r = l.list.rows[0];
            assert!(p.line1 + body.height() <= p.line2);
            assert!(p.line2 + small.height() <= r.bottom());
            // The heading, the plates and the hints.
            assert!(l.name_lettering().width("Soulink") <= f.panel.w - 64.0 * k);
            for (text, plate) in [
                (NEW_LABEL, l.new),
                (l.daily_label, l.daily),
                (LEADERBOARD_LABEL, l.leaderboard),
                (SETTINGS_LABEL, l.settings),
                (QUIT_LABEL, l.quit),
            ] {
                assert!(
                    body.width(text) <= plate.w - ACTION_PAD * k,
                    "{w}x{h}: {text}"
                );
                // Narrowed only where there is not the room.
                assert!(w < 1280 || plate.w == ACTION_W * k, "{w}x{h}: {text}");
            }
            assert!(w < 1024 || l.daily_label == DAILY_LABEL, "{w}x{h}");
            assert!(label.width(NO_CHARACTERS_HINT) <= l.list.plate.w - 16.0 * k);
            let hints = f.hints(SAVES_HINTS, SAVES_HINTS_SHORT);
            assert!(label.width(hints) <= f.status.w, "{w}x{h}");
            // The question fits the status bar, however long the name.
            let room = f.status.w - 24.0 * k;
            let elsewhere = crate::menu::played_elsewhere("Fourteen chars");
            assert!(body.width(&elsewhere) <= room, "{w}x{h}");
            let mut s = samples()[0].clone();
            assert_eq!(
                delete_question(&s, body, room),
                "Delete Brakka, level 6 Orc Barbarian?"
            );
            assert!(body.width(CONFIRM_LINE) <= room, "{w}x{h}");
            s.name = "A name far longer than anyone would ever give a character".into();
            let q = delete_question(&s, body, room);
            assert!(body.width(&q) <= room, "{w}x{h}");
            assert!(q.ends_with("level 6 Orc Barbarian?"), "{q}");
        }
        // In full at the design size.
        let f = SavesLayout::new(1280, 720).frame;
        assert_eq!(f.hints(SAVES_HINTS, SAVES_HINTS_SHORT), SAVES_HINTS);
    }

    #[test]
    fn a_row_says_when_death_is_not_the_end_of_a_character_and_keeps_it_in_its_place() {
        for (w, h) in laid_out() {
            let l = SavesLayout::new(w, h);
            let k = l.frame.k();
            let (body, small) = (l.frame.body(), l.frame.small());
            for name in ["Ulf", "Morwen", "Eight ch", "Twelve chars", LONG_NAME] {
                let mut s = samples()[0].clone();
                s.name = name.to_string();
                for &r in &l.list.rows {
                    let p = l.row(r);
                    let room = p.text_right - p.text_x;
                    // One whom death is the end of has the line to its name.
                    s.permadeath = true;
                    assert_eq!(l.name_line(&p, &s), (body.fit(name, room), None));
                    s.permadeath = false;
                    let (said, at) = l.name_line(&p, &s);
                    let (at, words) = at.expect("the words are there");
                    assert_eq!(words, NO_PERMADEATH);
                    assert_eq!((at.w, at.h), (small.width(NO_PERMADEATH), small.height()));
                    // In the row, after the name, short of the purse's
                    // column and over the line below.
                    assert!(r.encloses(&at), "{w}x{h}: {name}");
                    assert!(p.text_x + body.width(&said) + TEXT_GAP * k <= at.x);
                    assert!(at.right() <= p.text_right, "{w}x{h}: {name}");
                    assert!(at.y >= p.line1 && at.bottom() <= p.line2, "{w}x{h}");
                    // A name of eight letters is whole beside it (the game's
                    // own have six at most), and one of twelve at the design
                    // size and up.
                    if name.len() <= 8 || (w >= 1280 && name != LONG_NAME) {
                        assert_eq!(said, name, "{w}x{h}");
                    }
                }
            }
            // The words are all that sets one row apart from the other.
            let quads = |permadeath: bool| {
                let mut s = samples()[0].clone();
                s.permadeath = permadeath;
                let mut ui = Ui::new(w, h);
                draw_save_row(&l, &mut ui, l.list.rows[1], &s, SAMPLE_NOW, false, None);
                ui.quad_count()
            };
            let letters = NO_PERMADEATH.chars().filter(|c| *c != ' ').count();
            assert_eq!(quads(false), quads(true) + letters, "{w}x{h}");
        }
        // One in a daily dungeon says that in the same place.
        let l = SavesLayout::new(1280, 720);
        let p = l.row(l.list.rows[0]);
        let mut s = samples()[0].clone();
        s.daily = Some(20_819);
        let (_, note) = l.name_line(&p, &s);
        assert_eq!(note.expect("a word").1, DAILY);
        // The samples have some of each, so a picture of them shows both.
        assert!(samples().iter().any(|s| s.permadeath));
        assert!(samples().iter().any(|s| !s.permadeath));
        assert!(samples().iter().any(|s| s.daily.is_some()));
    }

    #[test]
    fn how_long_ago_reads_plainly() {
        let now = SAMPLE_NOW;
        let ago = |s: u64| time_ago(now, now - s);
        assert_eq!(ago(0), "just now");
        assert_eq!(ago(59), "just now");
        assert_eq!(time_ago(now, now + 500), "just now", "a time to come");
        assert_eq!(ago(60), "1 minute ago");
        assert_eq!(ago(5 * 60 + 30), "5 minutes ago");
        assert_eq!(ago(3600 - 1), "59 minutes ago");
        assert_eq!(ago(3600), "1 hour ago");
        assert_eq!(ago(3 * 3600), "3 hours ago");
        assert_eq!(ago(24 * 3600), "yesterday");
        assert_eq!(ago(47 * 3600), "yesterday");
        assert_eq!(ago(3 * 24 * 3600), "3 days ago");
        assert_eq!(ago(13 * 24 * 3600), "13 days ago");
        assert_eq!(ago(14 * 24 * 3600), "2 weeks ago");
        assert_eq!(ago(6 * 7 * 24 * 3600), "6 weeks ago");
        assert_eq!(ago(40 * 24 * 3600), "5 weeks ago");
        assert_eq!(ago(120 * 24 * 3600), "4 months ago");
        assert_eq!(ago(365 * 24 * 3600), "1 year ago");
        assert_eq!(ago(3 * 365 * 24 * 3600), "3 years ago");
        // The samples as their rows say them.
        let said: Vec<_> = samples()
            .iter()
            .map(|s| time_ago(SAMPLE_NOW, s.saved_at))
            .collect();
        assert_eq!(
            said,
            [
                "40 minutes ago",
                "3 days ago",
                "yesterday",
                "5 minutes ago",
                "5 weeks ago"
            ]
        );
    }

    #[test]
    fn the_selection_starts_on_the_last_played() {
        let saves = samples();
        // Ilvane, played five minutes ago, fourth in the list.
        assert_eq!(last_played(&saves), Some(3));
        let mut s = SavesScreen::new();
        assert_eq!(tick(&mut s, &saves, SavesInput::default()), None);
        assert_eq!(s.selected(), Pick::Save(3));
        let out = tick(&mut s, &saves, press(|i| i.activate = true));
        assert_eq!(out, Some(SavesChoice::Continue(saves[3].id.clone())));
        // Placed once: after that it stays where the player puts it.
        tick(&mut s, &saves, press(|i| i.up = true));
        tick(&mut s, &saves, SavesInput::default());
        assert_eq!(s.selected(), Pick::Save(2));

        // No saves: New, and Enter starts one.
        let mut s = SavesScreen::new();
        tick(&mut s, &[], SavesInput::default());
        assert_eq!(s.selected(), Pick::New);
        let out = tick(&mut s, &[], press(|i| i.activate = true));
        assert_eq!(out, Some(SavesChoice::New));
        // The first list with saves in it places it.
        tick(&mut s, &saves, SavesInput::default());
        assert_eq!(s.selected(), Pick::Save(3));

        // The last played of thirty is on show from the start.
        for (w, h) in SIZES {
            let mut saves = many(30);
            saves[25].saved_at = SAMPLE_NOW;
            let mut s = screen_at(w, h, &saves);
            tick(&mut s, &saves, SavesInput::default());
            assert_eq!(s.selected(), Pick::Save(25));
            let l = SavesLayout::new(w, h);
            assert!(l.save_row(&lines(&saves), s.scroll(), 25).is_some());
        }
    }

    #[test]
    fn the_keyboard_runs_through_the_saves_and_the_plates() {
        let saves = samples();
        let n = saves.len();
        let mut s = SavesScreen::new();
        tick(&mut s, &saves, SavesInput::default());
        for _ in 0..3 {
            tick(&mut s, &saves, press(|i| i.up = true));
        }
        assert_eq!(s.selected(), Pick::Save(0));
        let mut seen = vec![s.selected()];
        for _ in 0..n + PLATES.len() {
            tick(&mut s, &saves, press(|i| i.down = true));
            seen.push(s.selected());
        }
        let mut want: Vec<_> = (0..n).map(Pick::Save).collect();
        want.extend(PLATES);
        want.push(Pick::Save(0));
        assert_eq!(seen, want, "the saves, then the plates, and round again");
        tick(&mut s, &saves, press(|i| i.up = true));
        assert_eq!(s.selected(), Pick::Quit, "and the other way");
        // Left and right between the plates, as far as they go; W and S
        // move too.
        for want in [
            Pick::Settings,
            Pick::Leaderboard,
            Pick::Daily,
            Pick::New,
            Pick::New,
        ] {
            tick(&mut s, &saves, press(|i| i.left = true));
            assert_eq!(s.selected(), want);
        }
        for want in [
            Pick::Daily,
            Pick::Leaderboard,
            Pick::Settings,
            Pick::Quit,
            Pick::Quit,
        ] {
            tick(&mut s, &saves, press(|i| i.right = true));
            assert_eq!(s.selected(), want);
        }
        let mut input = InputState::default();
        input.key(KeyCode::KeyW, true);
        for want in [Pick::Settings, Pick::Leaderboard, Pick::Daily, Pick::New] {
            s.update(&saves, &input, DT);
            assert_eq!(s.selected(), want);
        }

        // Enter answers for each.
        let enter = press(|i| i.activate = true);
        assert_eq!(tick(&mut s, &saves, enter), Some(SavesChoice::New));
        tick(&mut s, &saves, press(|i| i.down = true));
        assert_eq!(tick(&mut s, &saves, enter), Some(SavesChoice::Daily));
        tick(&mut s, &saves, press(|i| i.down = true));
        assert_eq!(tick(&mut s, &saves, enter), Some(SavesChoice::Leaderboard));
        tick(&mut s, &saves, press(|i| i.down = true));
        assert_eq!(tick(&mut s, &saves, enter), Some(SavesChoice::Settings));
        tick(&mut s, &saves, press(|i| i.down = true));
        assert_eq!(tick(&mut s, &saves, enter), Some(SavesChoice::Quit));
        for _ in 0..4 {
            tick(&mut s, &saves, press(|i| i.up = true));
        }
        for i in (0..n).rev() {
            tick(&mut s, &saves, press(|i| i.up = true));
            let out = tick(&mut s, &saves, enter);
            assert_eq!(out, Some(SavesChoice::Continue(saves[i].id.clone())));
        }
        // Escape does nothing at all.
        let before = s.selected();
        assert_eq!(tick(&mut s, &saves, press(|i| i.back = true)), None);
        assert_eq!(s.selected(), before);
        let mut input = InputState::default();
        input.key(KeyCode::Escape, true);
        assert_eq!(s.update(&saves, &input, DT), None);
    }

    #[test]
    fn deleting_asks_first_and_can_be_called_off() {
        let saves = samples();
        let mut s = SavesScreen::new();
        tick(&mut s, &saves, SavesInput::default());
        let id = saves[3].id.clone();
        // Delete asks; Enter then deletes.
        assert_eq!(tick(&mut s, &saves, press(|i| i.delete = true)), None);
        assert_eq!(s.confirming(), Some(&id));
        let out = tick(&mut s, &saves, press(|i| i.activate = true));
        assert_eq!(out, Some(SavesChoice::Delete(id.clone())));
        assert_eq!(s.confirming(), None);
        // Escape keeps it, and Enter then carries on with it.
        tick(&mut s, &saves, press(|i| i.delete = true));
        tick(&mut s, &saves, press(|i| i.back = true));
        assert_eq!(s.confirming(), None);
        let out = tick(&mut s, &saves, press(|i| i.activate = true));
        assert_eq!(out, Some(SavesChoice::Continue(id.clone())));
        // Moving away calls it off too, X asks as Delete does.
        let mut input = InputState::default();
        input.key(KeyCode::KeyX, true);
        s.update(&saves, &input, DT);
        assert_eq!(s.confirming(), Some(&id));
        tick(&mut s, &saves, press(|i| i.down = true));
        assert_eq!(s.confirming(), None);
        let out = tick(&mut s, &saves, press(|i| i.activate = true));
        assert_eq!(out, Some(SavesChoice::Continue(saves[4].id.clone())));
        // Nothing to delete on the plates.
        tick(&mut s, &saves, press(|i| i.down = true));
        tick(&mut s, &saves, press(|i| i.delete = true));
        assert_eq!(s.confirming(), None);
        assert_eq!(
            tick(&mut s, &saves, press(|i| i.activate = true)),
            Some(SavesChoice::New)
        );
        // Asking draws at every size.
        for (w, h) in SIZES {
            let mut s = screen_at(w, h, &saves);
            tick(&mut s, &saves, press(|i| i.delete = true));
            let mut ui = Ui::new(w, h);
            s.draw(&mut ui, &saves, SAMPLE_NOW);
            assert!(ui.quad_count() > 500, "{w}x{h}");
        }
    }

    #[test]
    fn a_long_list_scrolls_to_keep_the_selection_on_show() {
        let saves = many(30);
        let all = lines(&saves);
        for (w, h) in SIZES {
            let mut s = screen_at(w, h, &saves);
            let l = SavesLayout::new(w, h);
            let visible = l.list.visible();
            tick(&mut s, &saves, SavesInput::default());
            while s.selected() != Pick::Save(0) {
                tick(&mut s, &saves, press(|i| i.up = true));
            }
            assert_eq!((s.selected(), s.scroll()), (Pick::Save(0), 0));
            let mut seen = vec![];
            for _ in 0..saves.len() + PLATES.len() - 1 {
                if let Pick::Save(i) = s.selected() {
                    seen.push(i);
                    let line = line_of(&all, i).unwrap();
                    assert!(line >= s.scroll() && line < s.scroll() + visible, "{w}x{h}");
                    // The first of a class shows its heading too.
                    if matches!(all[line - 1], Line::Heading(_)) {
                        assert!(line > s.scroll(), "{w}x{h}: heading of {i}");
                    }
                }
                tick(&mut s, &saves, press(|i| i.down = true));
            }
            assert_eq!(seen, (0..saves.len()).collect::<Vec<_>>());
            assert_eq!(s.selected(), Pick::Quit);
            assert_eq!(s.scroll(), all.len() - visible);
            // Round to the top, and back.
            tick(&mut s, &saves, press(|i| i.down = true));
            assert_eq!((s.selected(), s.scroll()), (Pick::Save(0), 0));
            tick(&mut s, &saves, press(|i| i.up = true));
            assert_eq!(s.selected(), Pick::Quit);
            for _ in 0..saves.len() + PLATES.len() - 1 {
                tick(&mut s, &saves, press(|i| i.up = true));
            }
            assert_eq!((s.selected(), s.scroll()), (Pick::Save(0), 0));
            // The buttons page it, leaving the choice alone.
            tick(&mut s, &saves, click(l.list.down.center()));
            assert_eq!(s.scroll(), visible - 1);
            for _ in 0..20 {
                tick(&mut s, &saves, click(l.list.down.center()));
            }
            assert_eq!(s.scroll(), all.len() - visible);
            tick(&mut s, &saves, click(l.list.up.center()));
            assert!(s.scroll() < all.len() - visible);
            assert_eq!(s.selected(), Pick::Save(0));
        }
    }

    #[test]
    fn the_wheel_turns_the_list_and_leaves_the_choice_alone() {
        let saves = many(30);
        let all = lines(&saves);
        for (w, h) in SIZES {
            let l = SavesLayout::new(w, h);
            let end = all.len() - l.list.visible();
            let mut s = screen_at(w, h, &saves);
            tick(&mut s, &saves, SavesInput::default());
            let (chosen, spot) = (s.selected(), l.list.rows[1].center());
            let turn = |notches: f32| SavesInput {
                wheel: notches,
                ..at(spot)
            };
            tick(&mut s, &saves, turn(100.0));
            assert_eq!(s.scroll(), 0, "{w}x{h}");
            tick(&mut s, &saves, turn(-1.0));
            assert_eq!(s.scroll(), 3.min(end), "{w}x{h}");
            // What came to be under the still mouse shows.
            let under = match all[s.scroll() + 1] {
                Line::Save(i) => Some(Pick::Save(i)),
                Line::Heading(_) => None,
            };
            assert_eq!(s.hovered(), under, "{w}x{h}");
            tick(&mut s, &saves, turn(-100.0));
            assert_eq!(s.scroll(), end, "{w}x{h}");
            assert_eq!(s.selected(), chosen, "{w}x{h}");
        }
    }

    #[test]
    fn it_comes_back_up_on_whoever_was_played() {
        let mut saves = many(30);
        let mut s = SavesScreen::new();
        tick(&mut s, &saves, SavesInput::default());
        // They rose in level, and the list is in another order.
        let me = saves[7].id.clone();
        saves.swap(7, 21);
        // Another was saved in the same second.
        saves[2].saved_at = SAMPLE_NOW;
        saves[21].saved_at = SAMPLE_NOW;
        s.opened(Some(me));
        // As drawn before the first tick, and after it.
        let all = lines(&saves);
        let visible = SavesLayout::new(1280, 720).list.visible();
        assert_eq!(s.view(&saves, &all, visible).0, Pick::Save(21));
        tick(&mut s, &saves, SavesInput::default());
        assert_eq!(s.selected(), Pick::Save(21));
        // Gone, or nobody: whoever was played last.
        for played in [Some(SaveId("gone".into())), None] {
            s.opened(played);
            tick(&mut s, &saves, SavesInput::default());
            assert_eq!(s.selected(), Pick::Save(2));
        }
        // With nobody left, New.
        s.opened(None);
        tick(&mut s, &[], SavesInput::default());
        assert_eq!(s.selected(), Pick::New);
    }

    #[test]
    fn the_list_shrinking_under_the_selection_is_safe() {
        for (w, h) in SIZES {
            let mut saves = many(30);
            let mut s = screen_at(w, h, &saves);
            tick(&mut s, &saves, SavesInput::default());
            // The last save, scrolled to the end; delete it.
            while s.selected() != Pick::Save(29) {
                tick(&mut s, &saves, press(|i| i.down = true));
            }
            tick(&mut s, &saves, press(|i| i.delete = true));
            let out = tick(&mut s, &saves, press(|i| i.activate = true));
            assert_eq!(out, Some(SavesChoice::Delete(saves[29].id.clone())));
            // The game takes it away, and much more besides.
            saves.truncate(29);
            tick(&mut s, &saves, SavesInput::default());
            assert_eq!(s.selected(), Pick::Save(28));
            saves.truncate(4);
            tick(&mut s, &saves, SavesInput::default());
            assert_eq!(s.selected(), Pick::Save(3));
            let visible = SavesLayout::new(w, h).list.visible();
            assert!(s.scroll() <= max_scroll(lines(&saves).len(), visible));
            s.draw(&mut Ui::new(w, h), &saves, SAMPLE_NOW);
            // A question about a save that is gone is dropped.
            tick(&mut s, &saves, press(|i| i.delete = true));
            assert!(s.confirming().is_some());
            saves.remove(3);
            tick(&mut s, &saves, SavesInput::default());
            assert_eq!(s.confirming(), None);
            let out = tick(&mut s, &saves, press(|i| i.activate = true));
            assert_eq!(out, Some(SavesChoice::Continue(saves[2].id.clone())));
            // Down to none: the selection rests on New, with the mouse
            // over where the rows were.
            let row = SavesLayout::new(w, h).list.rows[1].center();
            tick(&mut s, &saves, at(row));
            saves.clear();
            assert_eq!(tick(&mut s, &saves, at(row)), None);
            assert_eq!((s.selected(), s.scroll()), (Pick::New, 0));
            assert_eq!(s.hovered(), None, "what was under the mouse is gone");
            for input in [
                press(|i| i.left = true),
                press(|i| i.delete = true),
                click(row),
                click(row),
            ] {
                assert_eq!(tick(&mut s, &saves, input), None);
            }
            s.draw(&mut Ui::new(w, h), &saves, SAMPLE_NOW);
            let out = tick(&mut s, &saves, press(|i| i.activate = true));
            assert_eq!(out, Some(SavesChoice::New));
        }
    }

    #[test]
    fn the_mouse_shows_picks_and_takes() {
        let saves = samples();
        let all = lines(&saves);
        for (w, h) in SIZES {
            let l = SavesLayout::new(w, h);
            let mut s = screen_at(w, h, &saves);
            tick(&mut s, &saves, SavesInput::default());
            assert_eq!(s.scroll(), 0, "{w}x{h}: the samples fit");
            let row = |i: usize| l.save_row(&all, 0, i).unwrap();
            let brakka = Vec2::new(row(0).x + 30.0, row(0).center().y);
            // Over a row: shown, not chosen.
            tick(&mut s, &saves, at(brakka));
            assert_eq!(
                (s.hovered(), s.selected()),
                (Some(Pick::Save(0)), Pick::Save(3))
            );
            // A still mouse leaves the keyboard's choice alone.
            tick(
                &mut s,
                &saves,
                press(|i| {
                    i.cursor = Some(brakka);
                    i.up = true;
                }),
            );
            assert_eq!((s.hovered(), s.selected()), (None, Pick::Save(2)));
            tick(&mut s, &saves, at(brakka));
            assert_eq!(s.selected(), Pick::Save(2));
            // A click picks; a second takes.
            assert_eq!(tick(&mut s, &saves, click(brakka)), None);
            assert_eq!(s.selected(), Pick::Save(0));
            let out = tick(&mut s, &saves, click(brakka));
            assert_eq!(out, Some(SavesChoice::Continue(saves[0].id.clone())));
            // The mark asks; a second click on it deletes, but not as one
            // of a double click.
            let mark = l.row(row(0)).mark.center();
            assert_eq!(tick(&mut s, &saves, click(mark)), None);
            assert_eq!(s.confirming(), Some(&saves[0].id));
            for _ in 0..(DELETE_WAIT / DT) as u32 - 2 {
                assert_eq!(tick(&mut s, &saves, click(mark)), None);
            }
            assert_eq!(s.confirming(), Some(&saves[0].id), "still asked");
            tick(&mut s, &saves, at(mark));
            tick(&mut s, &saves, at(mark));
            let out = tick(&mut s, &saves, click(mark));
            assert_eq!(out, Some(SavesChoice::Delete(saves[0].id.clone())));
            // A click on the row while asking calls it off, and no more.
            tick(&mut s, &saves, click(mark));
            assert_eq!(tick(&mut s, &saves, click(brakka)), None);
            assert_eq!(s.confirming(), None);
            // Another row's mark is not there to click: it picks the row.
            let other = l.row(row(1)).mark.center();
            assert_eq!(tick(&mut s, &saves, click(other)), None);
            assert_eq!((s.selected(), s.confirming()), (Pick::Save(1), None));
            // The plates, and the headings and nothing at all.
            for (plate, pick, choice) in [
                (l.new, Pick::New, SavesChoice::New),
                (l.daily, Pick::Daily, SavesChoice::Daily),
                (l.leaderboard, Pick::Leaderboard, SavesChoice::Leaderboard),
                (l.settings, Pick::Settings, SavesChoice::Settings),
                (l.quit, Pick::Quit, SavesChoice::Quit),
            ] {
                // One click takes a plate.
                let out = tick(&mut s, &saves, click(plate.center()));
                assert_eq!((out, s.selected()), (Some(choice), pick));
            }
            let heading = l.list.rows[0].center();
            assert_eq!(tick(&mut s, &saves, click(heading)), None);
            assert_eq!(tick(&mut s, &saves, click(Vec2::new(2.0, 2.0))), None);
            assert_eq!(s.selected(), Pick::Quit);
            // Hovered and selected both draw.
            tick(&mut s, &saves, at(brakka));
            let mut ui = Ui::new(w, h);
            s.draw(&mut ui, &saves, SAMPLE_NOW);
            assert!(ui.quad_count() > 500, "{w}x{h}");
        }
    }

    #[test]
    fn in_a_small_window_it_is_shrunk_to_fit_and_the_mouse_still_finds_it() {
        // Left as it is wherever there is the room.
        for size in SIZES.into_iter().chain([(800, 500), LEAST]) {
            assert_eq!(fitted(size, LEAST), (size, 1.0));
        }
        let saves = samples();
        let all = lines(&saves);
        for size in SMALL {
            let ((w, h), k) = fitted(size, LEAST);
            let l = SavesLayout::new(w, h);
            let mut s = screen_at(size.0, size.1, &saves);
            let quads = |s: &SavesScreen, (w, h): (u32, u32)| {
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, &saves, SAMPLE_NOW);
                ui.quad_count()
            };
            // As much is drawn as where there is the room.
            let (whole, small) = (quads(&s, (w, h)), quads(&s, size));
            assert_eq!(small, whole, "{size:?}");
            // The arrows of the list scroll it, if there is more of it.
            let page = l.list.visible().saturating_sub(1).max(1);
            s.scroll = 0;
            s.placed = true;
            tick(&mut s, &saves, click(l.list.down.center() * k));
            let end = max_scroll(all.len(), l.list.visible());
            assert_eq!(s.scroll(), page.min(end), "{size:?}");
            tick(&mut s, &saves, click(l.list.up.center() * k));
            assert_eq!(s.scroll(), 0, "{size:?}");
            // A row is shown, picked, and asked of by its mark.
            let row = l.save_row(&all, 0, 0).unwrap();
            tick(&mut s, &saves, at(row.center() * k));
            assert_eq!(s.hovered(), Some(Pick::Save(0)), "{size:?}");
            tick(&mut s, &saves, click(row.center() * k));
            assert_eq!(s.selected(), Pick::Save(0), "{size:?}");
            tick(&mut s, &saves, click(l.row(row).mark.center() * k));
            assert_eq!(s.confirming(), Some(&saves[0].id), "{size:?}");
            for (plate, want) in [
                (l.new, SavesChoice::New),
                (l.daily, SavesChoice::Daily),
                (l.leaderboard, SavesChoice::Leaderboard),
                (l.settings, SavesChoice::Settings),
                (l.quit, SavesChoice::Quit),
            ] {
                let out = tick(&mut s, &saves, click(plate.center() * k));
                assert_eq!(out, Some(want), "{size:?}");
            }
        }
    }

    #[test]
    fn a_line_told_shows_and_then_goes() {
        let saves = samples();
        let mut s = SavesScreen::new();
        s.tell("Could not read Brakka's save");
        assert_eq!(s.message(), Some("Could not read Brakka's save"));
        tick(&mut s, &saves, SavesInput::default());
        assert_eq!(s.message(), Some("Could not read Brakka's save"));
        let mut ui = Ui::new(1280, 720);
        s.draw(&mut ui, &saves, SAMPLE_NOW);
        for _ in 0..(inv::MESSAGE_TIME / DT) as u32 + 2 {
            tick(&mut s, &saves, SavesInput::default());
        }
        assert_eq!(s.message(), None);
    }

    #[test]
    fn drawing_works_at_every_size() {
        let lists = [Vec::new(), samples(), many(30)];
        for (w, h) in SIZES {
            for saves in &lists {
                let s = SavesScreen::new();
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, saves, SAMPLE_NOW);
                assert!(ui.quad_count() > 300, "{w}x{h}");
                assert_eq!(s.screen_size.get(), (w, h));
                // Ticked, and on each pick.
                let mut s = s;
                tick(&mut s, saves, SavesInput::default());
                for _ in 0..saves.len() + PLATES.len() {
                    tick(&mut s, saves, press(|i| i.down = true));
                    let mut ui = Ui::new(w, h);
                    s.draw(&mut ui, saves, SAMPLE_NOW);
                    assert!(ui.quad_count() > 300, "{w}x{h}");
                }
            }
        }
        // A purse too big for its column, a name too long for its row and a
        // time long gone.
        let mut odd = samples();
        odd[0].currency = u64::MAX;
        odd[0].kills = u32::MAX;
        odd[0].name = LONG_NAME.into();
        odd[0].saved_at = 0;
        for (w, h) in SIZES {
            let mut ui = Ui::new(w, h);
            SavesScreen::new().draw(&mut ui, &odd, SAMPLE_NOW);
        }
    }

    #[test]
    fn the_status_bar_says_what_each_pick_is() {
        let saves = samples();
        let ((title, _, detail, tag), note) = status(&saves, Pick::Save(0), SAMPLE_NOW);
        assert_eq!(title, "Brakka");
        assert_eq!(tag[0].0, "Level 6 Orc Barbarian");
        assert_eq!(
            detail,
            "Waits in Town, before layer 2   1840 coin   97 slain"
        );
        assert_eq!(note.unwrap().0, "Played 40 minutes ago");
        let ((_, _, detail, _), _) = status(&saves, Pick::Save(3), SAMPLE_NOW);
        assert!(
            detail.starts_with("Waits on Layer 2  Floor 3/5"),
            "{detail}"
        );
        let ((_, _, _, tag), _) = status(&saves, Pick::Save(2), SAMPLE_NOW);
        assert_eq!(tag[1].0, "Daily dungeon, 14 January 2027");
        let ((title, _, detail, _), _) = status(&saves, Pick::Daily, SAMPLE_NOW);
        assert_eq!(title, DAILY_LABEL);
        assert!(detail.starts_with("15 January 2027: "), "{detail}");
        assert_eq!(status(&saves, Pick::New, SAMPLE_NOW).0.0, NEW_LABEL);
        let ((title, _, detail, _), _) = status(&saves, Pick::Leaderboard, SAMPLE_NOW);
        assert_eq!(
            (title.as_str(), detail.as_str()),
            (LEADERBOARD_LABEL, "Past runs, best first")
        );
        assert_eq!(
            status(&saves, Pick::Settings, SAMPLE_NOW).0.0,
            SETTINGS_LABEL
        );
        assert_eq!(status(&saves, Pick::Quit, SAMPLE_NOW).0.0, QUIT_LABEL);
        // Past the end of the list it falls back to New.
        assert_eq!(status(&[], Pick::Save(2), SAMPLE_NOW).0.0, NEW_LABEL);
        // The lines and their headings.
        assert_eq!(
            lines(&saves),
            [
                Line::Heading(Some(Class::Barbarian)),
                Line::Save(0),
                Line::Save(1),
                Line::Heading(Some(Class::Ranger)),
                Line::Save(2),
                Line::Heading(Some(Class::Mage)),
                Line::Save(3),
                Line::Save(4),
            ]
        );
        assert!(lines(&[]).is_empty());
    }

    #[test]
    fn a_save_that_cannot_be_read_is_listed_last_with_why_and_can_be_deleted() {
        let mut saves = samples();
        let n = saves.len();
        let lost = Summary::unread(SaveId("lost".into()), "Dag".into(), "too new".into());
        saves.insert(0, lost);
        let saves = in_order(saves);
        assert_eq!(saves[n].name, "Dag");
        let all = lines(&saves);
        assert_eq!(all[all.len() - 2..], [Line::Heading(None), Line::Save(n)]);
        // It is never the one picked to begin with, even with no other.
        assert_ne!(last_played(&saves), Some(n));
        assert_eq!(last_played(&saves[n..]), None);
        let ((title, _, detail, tag), note) = status(&saves, Pick::Save(n), SAMPLE_NOW);
        assert_eq!(
            (title.as_str(), detail.as_str()),
            ("Dag", "Cannot be read: too new")
        );
        assert!(tag.is_empty() && note.is_none());
        for (w, h) in SIZES {
            let mut s = screen_at(w, h, &saves);
            s.selected = Pick::Save(n);
            s.placed = true;
            assert_eq!(tick(&mut s, &saves, press(|i| i.delete = true)), None);
            s.draw(&mut Ui::new(w, h), &saves, SAMPLE_NOW);
            let f = SavesLayout::new(w, h).frame;
            let q = delete_question(&saves[n], f.body(), f.status.w);
            assert_eq!(q, "Delete Dag, which cannot be read?");
            let gone = tick(&mut s, &saves, press(|i| i.activate = true));
            assert_eq!(gone, Some(SavesChoice::Delete(SaveId("lost".into()))));
        }
    }
}
