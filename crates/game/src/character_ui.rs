//! The character's pages: three full-screen modals over the dimmed 3D view,
//! each on one thing, beside the inventory's in one strip of tabs
//! ([`crate::tabs`]). [`TOGGLE_KEY`] opens the one last looked at.
//!
//! Stats has every number, Perks what is learned and what can be, Bonuses
//! what adds to the numbers and from where ([`crate::sheet`]). All three are
//! made alike: a list on the left, and on the right all there is to say of
//! one entry of it. A click or the arrows choose that entry; the mouse only
//! has to rest on another to read it, and the choice is there again when it
//! goes.
//!
//! They are made of the inventory screen's pieces, in its colours and its
//! lettering, and are designed at the same size ([`Layout`]). What goes where
//! is worked out first ([`page`]) and drawn after, so that it is tested
//! without a window; so is the input ([`CharacterScreen::update`] over a
//! [`SheetInput`]).

use std::cell::Cell;

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2};

use crate::{
    hud::{self, Lettering},
    inventory_icons::{self as icons, Style},
    inventory_ui::{
        self, BAD, BLOOD_BRIGHT, BONE, BRONZE_DK, DESIGN_H, DESIGN_W, DIM, DIM_TEXT, ENCHANT,
        Entry, FAINT, GHOST, GOLD, GOOD, GiftText, LEATHER, Layout, ROW_MARK, Rect, SELECT, best,
        board_panel, capital, close_button, draw_glint, gift_entry, gifts, leather_plate, middle,
        mix, perk_entry, rarity_color, row_words, word, word_right, wrap_text,
    },
    items::{Character, Item, PerkState},
    pixel_art::{self, Inks},
    rest,
    sheet::{Bonus, Gift, Group, Line, Origin, Part, Reach, Sheet, Tone},
    shop_ui::{ListLayout, max_scroll, scroll_to_show, wheel_scroll},
    sigils,
    skills::KEY_NAMES,
    tabs::{self, Tab},
    trainer_ui::{draw_perk_mark, skill_facts, skill_wait},
    training, trim,
};

/// Opens and closes the pages. Escape closes them too.
pub const TOGGLE_KEY: KeyCode = KeyCode::KeyC;

/// What the keys and the mouse do, along the bottom.
const HINTS: &str = "Arrows or a click choose   Wheel scroll   Tab next page   \
                     I inventory   M map   C or Esc close";

/// One tick's input for the pages.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SheetInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// On to the next tab.
    pub tab: bool,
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
            tab: any(&[KeyCode::Tab]),
            close: any(&[TOGGLE_KEY, KeyCode::Escape]),
            inventory: any(&[inventory_ui::TOGGLE_KEY]),
            cursor: input.cursor_pos(),
            left_click: input.mouse_pressed(MouseButton::Left),
            wheel: input.wheel(),
        }
    }
}

/// What a tick of the pages produced for the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SheetOutcome {
    /// The player closed the screen.
    pub close: bool,
    /// The player asked for the inventory in its place.
    pub inventory: bool,
}

/// An entry of a page's list, by its index in what it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// Of [`Sheet::lines`].
    Line(usize),
    /// Of [`Character::perks`].
    Perk(usize),
    /// Of [`gifts`]: the trait and the passive.
    Gift(usize),
    /// Of [`Sheet::bonuses`].
    Bonus(usize),
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Air inside the list's plate, and inside the detail's, at the design size.
const LIST_PAD: f32 = 8.0;
const DETAIL_PAD: f32 = 16.0;
/// Air at either end of a row, at the design size.
const ROW_PAD: f32 = 8.0;
/// Between two things on one line, at the design size, at the least.
const GAP: f32 = 10.0;
/// Between the two columns of a list, at the design size.
const COLUMN_GAP: f32 = 16.0;
/// A group's heading and a row under it, at the design size.
const HEAD_H: f32 = 30.0;
const ROW_H: f32 = 34.0;
/// A bonus's row, and from one to the next, at the design size.
const BONUS_H: f32 = 38.0;
const BONUS_STEP: f32 = 40.0;
/// The mark beside the name in the detail, at the design size.
const BIG_MARK: f32 = 48.0;

/// Where a page's parts go, for one screen size.
#[derive(Debug, Clone, PartialEq)]
struct SheetLayout {
    /// The inventory screen's layout at the same size: its scale, its
    /// lettering, its panel and its close button.
    kit: Layout,
    /// The name, the level, the race and the class, level with the tabs.
    who: Rect,
    /// The plates of the list and of the detail.
    list: Rect,
    detail: Rect,
    status: Rect,
}

/// What a page lists, placed: its groups' headings, and every entry on show,
/// from the top of the first column to the foot of the last.
#[derive(Debug, Clone, Default, PartialEq)]
struct Listed {
    heads: Vec<(&'static str, Rect)>,
    rows: Vec<(Pick, Rect)>,
}

/// A group's heading and its entries.
type Heading = (&'static str, Vec<Pick>);

/// The groups of a page's list, by column: each one's heading and entries.
/// None of the bonuses, which are one long list.
fn columns(page: Tab, ch: &Character, sheet: &Sheet) -> [Vec<Heading>; 2] {
    let lines = |g: Group| -> Heading {
        let all = sheet.lines.iter().enumerate();
        let own = all.filter(|(_, l)| l.group == g);
        (g.name(), own.map(|(i, _)| Pick::Line(i)).collect())
    };
    // A skill is under its own heading however it stands.
    let is_skill = |i: usize| training::def_of(ch, i).is_some_and(|d| d.skill.is_some());
    let perks = |heading, of: fn(PerkState) -> bool| -> Heading {
        let own = (0..ch.perks.len()).filter(|&i| !is_skill(i) && of(ch.perks[i].state));
        (heading, own.map(Pick::Perk).collect())
    };
    let mut columns = match page {
        Tab::Stats => [
            vec![lines(Group::Attributes), lines(Group::Vitals)],
            vec![
                lines(Group::Offence),
                lines(Group::Defence),
                lines(Group::Fortune),
            ],
        ],
        Tab::Perks => {
            let skills = (0..ch.perks.len()).filter(|&i| is_skill(i));
            let given = (0..gifts(ch).len()).map(Pick::Gift);
            [
                vec![
                    ("Skills", skills.map(Pick::Perk).collect()),
                    perks("Learned", |s| s == PerkState::Trained),
                    ("Trait and passive", given.collect()),
                ],
                vec![
                    perks("Ready to train", |s| s == PerkState::Trainable),
                    perks("Later", |s| matches!(s, PerkState::Locked(_))),
                    perks("Closed", |s| s == PerkState::Closed),
                ],
            ]
        }
        Tab::Inventory | Tab::Bonuses => [vec![], vec![]],
    };
    for column in &mut columns {
        column.retain(|(_, picks)| !picks.is_empty());
    }
    columns
}

impl SheetLayout {
    fn new(w: u32, h: u32) -> Self {
        let kit = Layout::new(w, h);
        Self {
            who: kit.d(700.0, 22.0, 508.0, 28.0),
            list: kit.d(32.0, 62.0, 704.0, 586.0),
            detail: kit.d(748.0, 62.0, 500.0, 586.0),
            status: kit.d(32.0, 660.0, 1216.0, 28.0),
            kit,
        }
    }

    fn k(&self) -> f32 {
        self.kit.k()
    }

    /// The bonuses' one long list.
    fn bonuses(&self) -> ListLayout {
        ListLayout::new(self.list, BONUS_H, BONUS_STEP, self.k())
    }

    /// Where everything `page` lists goes, the bonuses scrolled by `scroll`.
    fn listed(&self, page: Tab, ch: &Character, sheet: &Sheet, scroll: usize) -> Listed {
        let mut out = Listed::default();
        if page == Tab::Bonuses {
            let list = self.bonuses();
            let shown = (scroll..sheet.bonuses.len()).zip(list.rows);
            out.rows = shown.map(|(i, r)| (Pick::Bonus(i), r)).collect();
            return out;
        }
        let k = self.k();
        let area = self.list.inset(LIST_PAD * k);
        let w = ((area.w - COLUMN_GAP * k) / 2.0).floor();
        for (c, groups) in columns(page, ch, sheet).into_iter().enumerate() {
            let x = area.x + c as f32 * (w + COLUMN_GAP * k);
            let mut y = area.y;
            for (heading, picks) in groups {
                out.heads.push((heading, Rect::new(x, y, w, HEAD_H * k)));
                y += HEAD_H * k;
                for pick in picks {
                    out.rows.push((pick, Rect::new(x, y, w, ROW_H * k)));
                    y += ROW_H * k;
                }
            }
        }
        out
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

/// What `go` leads to from `from`: up and down to the next entry of the
/// list, from the foot of one column to the top of the other, stopping at its
/// ends; left and right to what lies nearest level with it in the other
/// column.
fn moved(rows: &[(Pick, Rect)], from: Pick, go: Go) -> Pick {
    let Some(at) = rows.iter().position(|&(p, _)| p == from) else {
        return from;
    };
    let here = rows[at].1;
    let to = match go {
        Go::Up => at.saturating_sub(1),
        Go::Down => (at + 1).min(rows.len() - 1),
        Go::Left | Go::Right => {
            let off = |r: &Rect| (r.y - here.y).abs();
            let beside = rows.iter().enumerate().filter(|(_, (_, r))| match go {
                Go::Left => r.x < here.x,
                _ => r.x > here.x,
            });
            beside
                .min_by(|(_, (_, a)), (_, (_, b))| off(a).total_cmp(&off(b)))
                .map_or(at, |(i, _)| i)
        }
    };
    rows[to].0
}

// ---------------------------------------------------------------------------
// State and input
// ---------------------------------------------------------------------------

/// The pages' state between ticks.
#[derive(Debug, Clone)]
pub struct CharacterScreen {
    /// The page that is up, or was last. Never the inventory.
    page: Tab,
    /// What is chosen on each page, by its place in [`Tab::ALL`]; none until
    /// its first tick, which chooses the first entry.
    picks: [Option<Pick>; Tab::ALL.len()],
    /// The first bonus on show.
    scroll: usize,
    /// The part of a row the wheel has turned and the list not yet gone.
    wheel: f32,
    /// What is under the mouse, while the mouse is the latest thing used:
    /// the detail speaks of it instead of what is chosen.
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
            page: Tab::Stats,
            picks: [None; Tab::ALL.len()],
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

    /// The page that is up.
    pub fn page(&self) -> Tab {
        self.page
    }

    /// What is chosen on it.
    pub fn chosen(&self) -> Option<Pick> {
        self.picks[self.page as usize]
    }

    /// What the mouse is on, while it is the latest thing used.
    pub fn hovered(&self) -> Option<Pick> {
        self.hovered
    }

    /// The screen has just been put up: on the page and the entry it was left
    /// on, whatever the mouse is over.
    pub fn opened(&mut self) {
        self.hovered = None;
        self.mouse_used = false;
        self.cursor = None;
        self.wheel = 0.0;
    }

    /// Turns to `page`, one of the three.
    pub fn turn_to(&mut self, page: Tab) {
        if page != Tab::Inventory {
            self.page = page;
            self.hovered = None;
        }
    }

    /// One tick of the page over `ch` and `sheet`, their numbers as they
    /// stand.
    pub fn update(&mut self, ch: &Character, sheet: &Sheet, input: &SheetInput) -> SheetOutcome {
        if input.close || input.inventory {
            return SheetOutcome {
                close: input.close,
                inventory: input.inventory && !input.close,
            };
        }
        let ((w, h), at) = inventory_ui::laid_out(self.screen_size.get(), input.cursor);
        let l = SheetLayout::new(w, h);
        let click = at.filter(|_| input.left_click);
        if click.is_some_and(|c| l.kit.close.contains(c)) {
            return SheetOutcome {
                close: true,
                inventory: false,
            };
        }
        let turned_to = click
            .and_then(|c| Tab::at(&l.kit, c))
            .or(input.tab.then_some(self.page.next()));
        if turned_to == Some(Tab::Inventory) {
            return SheetOutcome {
                close: false,
                inventory: true,
            };
        }
        if let Some(page) = turned_to {
            self.turn_to(page);
        }

        let list = l.bonuses();
        let (len, visible) = (sheet.bonuses.len(), list.visible());
        self.scroll = self.scroll.min(max_scroll(len, visible));
        let mut pick = settled(self.chosen(), &everything(&l, self.page, ch, sheet));
        for (pressed, go) in [
            (input.up, Go::Up),
            (input.down, Go::Down),
            (input.left, Go::Left),
            (input.right, Go::Right),
        ] {
            if let Some(from) = pick.filter(|_| pressed) {
                let to = moved(&everything(&l, self.page, ch, sheet), from, go);
                pick = Some(to);
                if let Pick::Bonus(i) = to {
                    self.scroll = scroll_to_show(self.scroll, i, visible, len);
                }
                // The keyboard takes over from the mouse, wherever that is.
                self.mouse_used = false;
                self.hovered = None;
            }
        }

        // The wheel and the two buttons scroll the bonuses, whatever is
        // chosen of them.
        let on = |r: Rect| click.is_some_and(|c| r.contains(c));
        let notches = match self.page {
            Tab::Bonuses if on(list.up) => 1.0,
            Tab::Bonuses if on(list.down) => -1.0,
            Tab::Bonuses => input.wheel,
            _ => 0.0,
        };
        let turned = wheel_scroll(&mut self.scroll, &mut self.wheel, notches, visible, len);

        // The mouse: what it rests on is shown, and a click chooses it.
        let rows = l.listed(self.page, ch, sheet, self.scroll).rows;
        let under = at.and_then(|c| rows.iter().find(|(_, r)| r.contains(c)));
        let under = under.map(|&(p, _)| p);
        // (Coming from nowhere, as when the screen opens, is not moving.)
        let moved = input.cursor != self.cursor && self.cursor.is_some();
        self.mouse_used |= input.left_click || turned || moved;
        if self.mouse_used {
            self.hovered = under;
            if input.left_click && under.is_some() {
                pick = under;
            }
        }
        self.cursor = input.cursor;
        self.picks[self.page as usize] = pick;
        SheetOutcome::default()
    }

    /// Draws the whole page over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, ch: &Character, sheet: &Sheet) {
        self.screen_size.set(ui.size());
        ui.at_least((DESIGN_W, DESIGN_H), |ui| self.draw_whole(ui, ch, sheet));
    }

    /// [`CharacterScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, ch: &Character, sheet: &Sheet) {
        let l = SheetLayout::new(ui.width(), ui.height());
        // The sheet may not be the one of the last tick.
        let all = everything(&l, self.page, ch, sheet);
        let pick = settled(self.chosen(), &all);
        let on = self.hovered.filter(|h| all.iter().any(|(p, _)| p == h));
        let end = max_scroll(sheet.bonuses.len(), l.bonuses().visible());
        let scroll = self.scroll.min(end);
        let page = page(&l, self.page, ch, sheet, (pick, on), scroll);
        draw_page(ui, &l, self.page, ch, sheet, &page);
        let cursor = self.cursor.filter(|_| self.mouse_used);
        let (_, at) = inventory_ui::laid_out(self.screen_size.get(), cursor);
        tabs::draw(ui, &l.kit, self.page, at);
    }
}

/// Every entry of `page`, in the arrows' order, on show or not; the rows of
/// the bonuses, one under the other from the first, are only an order.
fn everything(l: &SheetLayout, page: Tab, ch: &Character, sheet: &Sheet) -> Vec<(Pick, Rect)> {
    if page == Tab::Bonuses {
        let all = 0..sheet.bonuses.len();
        return all.map(|i| (Pick::Bonus(i), l.list)).collect();
    }
    l.listed(page, ch, sheet, 0).rows
}

/// `pick` if it is one of `rows` still, else the first of them.
fn settled(pick: Option<Pick>, rows: &[(Pick, Rect)]) -> Option<Pick> {
    pick.filter(|p| rows.iter().any(|(q, _)| p == q))
        .or(rows.first().map(|&(p, _)| p))
}

// ---------------------------------------------------------------------------
// What goes where
// ---------------------------------------------------------------------------

/// The colour of what comes from `origin`.
fn origin_color(origin: Origin) -> Color {
    match origin {
        Origin::Rule => DIM_TEXT,
        Origin::Class | Origin::Level | Origin::Perk => BONE,
        Origin::Attribute(_) | Origin::Passive | Origin::Race | Origin::Trait => GOLD,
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

/// Everything on the page but what fills it: every word placed, and where
/// the marks and the rules go.
#[derive(Debug, Clone, PartialEq)]
struct Page {
    who: [GiftText; 2],
    /// The groups' headings, and the rule that runs on from each.
    heads: Vec<(GiftText, Rect)>,
    rows: Vec<Row>,
    /// What the list says when it is empty.
    empty: Option<GiftText>,
    /// How far the bonuses are scrolled.
    scroll: usize,
    detail: Detail,
    hints: GiftText,
}

/// One entry of the list.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    pick: Pick,
    rect: Rect,
    /// Where its mark goes; a number has none.
    mark: Option<Rect>,
    texts: Vec<GiftText>,
    chosen: bool,
    hovered: bool,
}

/// The right side: all there is to say of one entry.
#[derive(Debug, Clone, Default, PartialEq)]
struct Detail {
    /// What it is of, and where its mark goes.
    mark: Option<(Pick, Rect)>,
    texts: Vec<GiftText>,
    rules: Vec<Rect>,
    /// How many entries of its lists there was no room for.
    cut: usize,
}

/// Lays `tab`'s whole page out, with `pick` chosen, the mouse on `on`, and
/// the bonuses scrolled by `scroll`.
fn page(
    l: &SheetLayout,
    tab: Tab,
    ch: &Character,
    sheet: &Sheet,
    (pick, on): (Option<Pick>, Option<Pick>),
    scroll: usize,
) -> Page {
    let k = l.k();
    let (title, body, label) = (l.kit.title(), l.kit.body(), l.kit.label());
    let listed = l.listed(tab, ch, sheet, scroll);
    let given = gifts(ch);
    let rows = listed.rows.into_iter().map(|(p, r)| {
        let (mark, texts) = match p {
            Pick::Line(i) => (None, number_texts(l, &sheet.lines[i], r)),
            Pick::Perk(i) => two_lines(l, r, &perk_entry(ch, i)),
            Pick::Gift(i) => two_lines(l, r, &gift_entry(&given[i])),
            Pick::Bonus(i) => {
                let (mark, texts) = row_words(&l.kit, r, &bonus_entry(&sheet.bonuses[i]));
                (Some(mark), texts.to_vec())
            }
        };
        Row {
            pick: p,
            rect: r,
            mark,
            texts,
            chosen: pick == Some(p),
            hovered: on == Some(p),
        }
    });
    let rows: Vec<Row> = rows.collect();

    let heads = listed.heads.into_iter().map(|(name, r)| {
        let low = Rect::new(r.x, r.y + 4.0 * k, r.w, r.h - 4.0 * k);
        let text = word(body, GOLD, r.x + 2.0 * k, middle(body, low), name);
        let x = text.rect.right() + 8.0 * k;
        let y = low.center().y.floor();
        (text, Rect::new(x, y, r.right() - 2.0 * k - x, k))
    });

    let empty = rows.is_empty().then(|| {
        let none = format!("No {} yet", tab.name().to_lowercase());
        let x = (l.list.center().x - body.width(&none) / 2.0).floor();
        word(body, FAINT, x, middle(body, l.list), none)
    });

    // The name, and at the right the level, race and class: as big as
    // leaves the name whole, and whole itself whatever the name.
    let small = l.kit.small();
    let level = format!("Level {} {}", ch.level, ch.race.and_class(ch.class));
    let left = l.who.w - title.width(&ch.name) - 2.0 * GAP * k;
    let (lt, level) = best(&[body, label, small], &level, left.max(small.width(&level)));
    let level = word_right(lt, GOLD, l.who.right(), middle(lt, l.who), level);
    let room = level.rect.x - l.who.x - 2.0 * GAP * k;
    let y = middle(title, l.who);
    let name = word(title, BONE, l.who.x, y, title.fit(&ch.name, room));

    let detail = on.or(pick).map(|p| match p {
        Pick::Line(i) => line_detail(l, &sheet.lines[i]),
        Pick::Perk(i) => perk_detail(l, ch, sheet, i),
        Pick::Gift(i) => gift_detail(l, sheet, &given[i], p),
        Pick::Bonus(i) => bonus_detail(l, sheet, &sheet.bonuses[i], p),
    });
    let hints = label.fit(HINTS, l.status.w - 24.0 * k);
    let x = l.status.x + 12.0 * k;
    Page {
        who: [name, level],
        heads: heads.collect(),
        rows,
        empty,
        scroll,
        detail: detail.unwrap_or_default(),
        hints: word(label, DIM_TEXT, x, middle(label, l.status), hints),
    }
}

/// A number's row: its label, and at the right its value, with the note
/// after that if there is room for all of it. The detail has it anyway.
fn number_texts(l: &SheetLayout, line: &Line, r: Rect) -> Vec<GiftText> {
    let k = l.k();
    let (lt, small) = (l.kit.body(), l.kit.label());
    let (x, right) = (r.x + ROW_PAD * k, r.right() - ROW_PAD * k);
    let (room, gap) = (right - x, GAP * k);
    let (vlt, value) = best(&[lt, small], &line.value, room * 0.6);
    let value_w = vlt.width(&value);
    let label = lt.fit(&line.label, room - value_w - gap);
    let label_w = lt.width(&label);
    let spare = room - value_w - label_w - 2.0 * gap;
    let note = line.note.as_ref().filter(|n| small.width(n) <= spare);
    let mut value_right = right;
    let mut out = vec![word(lt, BONE, x, middle(lt, r), label)];
    if let Some(note) = note {
        let note = word_right(small, DIM_TEXT, right, middle(small, r), note.as_str());
        value_right = note.rect.x - gap;
        out.push(note);
    }
    let y = middle(vlt, r);
    out.push(word_right(vlt, value_color(line), value_right, y, value));
    out
}

/// A row in a narrow column: the mark, the name, and under it the note.
fn two_lines(l: &SheetLayout, r: Rect, entry: &Entry) -> (Option<Rect>, Vec<GiftText>) {
    let k = l.k();
    let (body, label) = (l.kit.body(), l.kit.label());
    let side = ROW_MARK * k;
    let mark = Rect::new(
        r.x + 4.0 * k,
        r.y + ((r.h - side) / 2.0).round(),
        side,
        side,
    );
    let x = mark.right() + 8.0 * k;
    let room = r.right() - 4.0 * k - x;
    let alone = entry.note.is_empty();
    let y = if alone {
        middle(body, r)
    } else {
        r.y + 3.0 * k
    };
    let mut out = vec![word(body, entry.color, x, y, body.fit(&entry.name, room))];
    if !alone {
        let (lt, note) = best(&[label, l.kit.small()], &entry.note, room);
        out.push(word(lt, entry.ink, x, r.y + 22.0 * k, note));
    }
    (Some(mark), out)
}

/// A bonus's row: its name, and where it comes from, or that it counts for
/// nothing now.
fn bonus_entry(bonus: &Bonus) -> Entry {
    let idle = bonus.idle.is_some();
    let color = origin_color(bonus.origin);
    Entry {
        sigil: bonus.sigil,
        state: PerkState::Trained,
        name: bonus.name.clone(),
        color: if idle { dimmed(color) } else { color },
        note: if idle {
            format!("{}, idle", bonus.from)
        } else {
            bonus.from.clone()
        },
        ink: if idle {
            mix(BAD, LEATHER, 0.25)
        } else {
            DIM_TEXT
        },
    }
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
/// How many what a perk does may run to, in the names' lettering.
const PROSE_LINES: usize = 7;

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

    /// The top of the detail of `pick`: its mark, and beside it its `name`
    /// and, small, what it is; then the rule under them.
    fn head(&mut self, pick: Pick, color: Color, name: &str, what: &str) {
        let k = self.l.k();
        let kit = &self.l.kit;
        let (big, body, small, label) = (kit.big(), kit.body(), kit.small(), kit.label());
        let area = self.area;
        let side = BIG_MARK * k;
        self.out.mark = Some((pick, Rect::new(area.x, area.y, side, side)));
        let x = area.x + side + 12.0 * k;
        if big.width(name) <= area.right() - x {
            self.out.texts.push(word(big, color, x, area.y, name));
            self.y = area.y + 31.0 * k;
        } else {
            self.paragraph(x, &[(body, 20.0), (small, 13.0)], 2, color, name);
            self.y += 2.0 * k;
        }
        let ways = [(body, 21.0), (label, 13.0), (small, 13.0)];
        self.paragraph(x, &ways, 2, DIM_TEXT, what);
        self.y = (self.y - 4.0 * k).max(area.y + side);
        self.rule(5.0, 9.0);
    }

    /// Why `bonus` counts for nothing now, if it does not.
    fn idle(&mut self, bonus: Option<&Bonus>) {
        if let Some(why) = bonus.and_then(|b| b.idle.as_ref()) {
            self.prose(BAD, &format!("Idle: {why}"));
        }
    }

    /// `text` in the names' own lettering, across the column.
    fn prose(&mut self, color: Color, text: &str) {
        let kit = &self.l.kit;
        let ways = [(kit.body(), 21.0), (kit.small(), 13.0)];
        self.paragraph(self.area.x, &ways, PROSE_LINES, color, text);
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
/// what any of it adds is too long to stand beside its name.
fn made_up_of(l: &SheetLayout, w: f32, set: Set, parts: &[Part]) -> Section {
    let lt = set.lettering(l);
    let fits = |p: &Part| {
        let amount = lt.width(&p.amount);
        amount <= w * 0.4 || lt.width(&p.name) + GAP * l.k() + amount <= w
    };
    let set = set.unless(parts.iter().all(fits));
    Section {
        heading: "Made up of",
        items: parts.iter().map(|p| part_block(l, w, set, p)).collect(),
    }
}

/// A part of a number: what it comes from, on a second line if it is long,
/// and what it adds at the right.
fn part_block(l: &SheetLayout, w: f32, set: Set, part: &Part) -> Block {
    let k = l.k();
    let lt = set.lettering(l);
    let gap = GAP * k;
    // An amount too long for the row leaves the name a part of it.
    let name_w = lt.width(&part.name).min(w * 0.4);
    let amount = lt.fit(&part.amount, w - gap - name_w);
    let room = w - gap - lt.width(&amount);
    let from = origin_color(part.origin);
    let mut block = words_block(l, room, set, from, &part.name, 2);
    let color = tone_color(part.tone, BONE);
    block.texts.push(word_right(lt, color, w, 0.0, amount));
    block.h = block.h.max(set.step() * k);
    block
}

/// What something works on, and what it does to it: at the right if there
/// is room beside it, else on the lines under it.
fn reach_block(l: &SheetLayout, w: f32, set: Set, reach: &Reach) -> Block {
    let k = l.k();
    let lt = set.lettering(l);
    let what = lt.fit(&reach.what, w);
    let beside = w - lt.width(&what) - 2.0 * GAP * k;
    let color = tone_color(reach.tone, DIM_TEXT);
    let mut texts = vec![word(lt, BONE, 0.0, 0.0, what)];
    let mut h = set.step() * k;
    if lt.width(&reach.effect) <= beside {
        texts.push(word_right(lt, color, w, 0.0, reach.effect.as_str()));
    } else {
        let x = 12.0 * k;
        for line in wrap_text(lt, &reach.effect, w - x, 3) {
            texts.push(word(lt, color, x, h, line));
            h += set.step() * k;
        }
        h += 2.0 * k;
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
    // Under them: which kind of number it is, and the value's note.
    let y = area.y + 31.0 * k;
    let group = word(body, DIM_TEXT, area.x, y, line.group.name());
    let room = area.w - group.rect.w - 2.0 * GAP * k;
    pen.out.texts.push(group);
    if let Some(note) = &line.note {
        let (lt, note) = best(&[body, label, small], note, room);
        let note = word_right(lt, DIM_TEXT, area.right(), y, note);
        pen.out.texts.push(note);
    }
    pen.y = area.y + 45.0 * k;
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

/// Perk `i` of `ch`'s: how it stands, what it does, for a skill what it takes
/// to use, for one of two what the other is, and what it works on.
fn perk_detail(l: &SheetLayout, ch: &Character, sheet: &Sheet, i: usize) -> Detail {
    let state = ch.perks[i].state;
    let entry = perk_entry(ch, i);
    let def = training::def_of(ch, i);
    let mut pen = Pen::new(l);
    let area = pen.area;
    let stands = match state {
        PerkState::Trained => "Learned",
        PerkState::Closed => "Closed: you chose the other",
        _ => &entry.note,
    };
    pen.head(Pick::Perk(i), entry.color, &entry.name, stands);
    // One that is learned is among the bonuses, with what it works on.
    let bonus = sheet.bonuses.iter();
    let bonus = bonus
        .filter(|_| state == PerkState::Trained)
        .find(|b| b.name == entry.name);
    pen.idle(bonus);
    if let Some(def) = def {
        pen.prose(BONE, def.description);
    }
    let mut takes = Vec::new();
    if let Some(skill) = def.and_then(|d| d.skill) {
        takes.push(format!("Key {}", KEY_NAMES[skill.def().slot]));
        takes.extend(skill_facts(skill, skill_wait(skill, ch), false));
    }
    let rival = training::rival(ch.class, i)
        .filter(|_| state != PerkState::Trained)
        .and_then(|r| training::def_of(ch, r));
    pen.sections(|first, second| {
        let words = |color, text: &str| words_block(l, area.w, first, color, text, PROSE_LINES);
        let rival = rival.map(|r| [words(GOLD, r.name), words(DIM_TEXT, r.description)]);
        vec![
            Section {
                heading: "To use it",
                items: takes.iter().map(|t| words(BONE, t)).collect(),
            },
            Section {
                heading: if state == PerkState::Closed {
                    "You chose"
                } else {
                    "Or the other, not both"
                },
                items: rival.into_iter().flatten().collect(),
            },
            reaches(l, area.w, second, bonus.map_or(&[], |b| &b.reaches)),
        ]
    });
    pen.out
}

/// The trait or the passive: what it stands at, what it gives and costs, and
/// what it works on.
fn gift_detail(l: &SheetLayout, sheet: &Sheet, gift: &inventory_ui::Gift, pick: Pick) -> Detail {
    let mut pen = Pen::new(l);
    let area = pen.area;
    pen.head(pick, GOLD, gift.name, gift.kind);
    let bonus = sheet.bonuses.iter().find(|b| b.name == gift.name);
    pen.idle(bonus);
    if let Some(standing) = &gift.standing {
        pen.prose(GOLD, standing);
    }
    pen.prose(BONE, gift.gives);
    if let Some(costs) = gift.costs {
        pen.prose(BLOOD_BRIGHT, costs);
    }
    pen.sections(|first, _| vec![reaches(l, area.w, first, bonus.map_or(&[], |b| &b.reaches))]);
    pen.out
}

/// All there is to say of a bonus: its mark, its name and where it comes
/// from, why it is idle if it is, what it gives, the numbers it feeds that
/// are not among what it works on, and what it works on.
fn bonus_detail(l: &SheetLayout, sheet: &Sheet, bonus: &Bonus, pick: Pick) -> Detail {
    let k = l.k();
    let mut pen = Pen::new(l);
    let area = pen.area;
    pen.head(pick, origin_color(bonus.origin), &bonus.name, &bonus.from);
    pen.idle(Some(bonus));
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

fn draw_page(ui: &mut Ui, l: &SheetLayout, tab: Tab, ch: &Character, sheet: &Sheet, page: &Page) {
    let k = l.k();
    ui.fade_to_black(DIM);
    board_panel(ui, l.kit.panel, k);
    draw_texts(ui, &page.who);
    if tab == Tab::Bonuses {
        l.bonuses()
            .draw_frame(ui, k, page.scroll, sheet.bonuses.len());
    } else {
        leather_plate(ui, l.list, k);
    }
    for plate in [l.detail, l.status] {
        leather_plate(ui, plate, k);
    }
    draw_texts(ui, page.empty.as_slice());
    draw_texts(ui, std::slice::from_ref(&page.hints));
    for (text, rule) in &page.heads {
        draw_texts(ui, std::slice::from_ref(text));
        fill(ui, *rule, BRONZE_DK);
    }
    for row in &page.rows {
        if row.chosen {
            fill(ui, row.rect, GOLD.with_alpha(0.07));
        }
        if let Some(r) = row.mark {
            draw_pick_mark(ui, k, r, ch, sheet, row.pick);
        }
        draw_texts(ui, &row.texts);
        if row.hovered && !row.chosen {
            let r = row.rect;
            ui.rect_outline(r.x, r.y, r.w, r.h, k, BONE);
        }
    }
    for &rule in &page.detail.rules {
        fill(ui, rule, BRONZE_DK);
    }
    if let Some((pick, r)) = page.detail.mark {
        draw_pick_mark(ui, k, r, ch, sheet, pick);
    }
    draw_texts(ui, &page.detail.texts);
    // Last of the list, so that no neighbour's words lie over it.
    if let Some(row) = page.rows.iter().find(|r| r.chosen) {
        trim::chosen(ui, row.rect, k, SELECT);
    }
    close_button(ui, l.kit.close, k);
}

/// The mark of `pick` in `r`.
fn draw_pick_mark(ui: &mut Ui, k: f32, r: Rect, ch: &Character, sheet: &Sheet, pick: Pick) {
    let entry = match pick {
        Pick::Line(_) => return,
        Pick::Bonus(i) => return draw_mark(ui, k, r, ch, &sheet.bonuses[i]),
        Pick::Perk(i) => perk_entry(ch, i),
        Pick::Gift(i) => gift_entry(&gifts(ch)[i]),
    };
    let u = r.w / sigils::GRID;
    draw_perk_mark(ui, entry.sigil, entry.state, r.x, r.y, u);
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
            Origin::Race,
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

    /// The pages this module draws.
    const PAGES: [Tab; 3] = [Tab::Stats, Tab::Perks, Tab::Bonuses];

    /// A character of `class` who has learned the `side` of every pick that
    /// `level` lets them.
    fn learned(class: Class, level: u32, side: usize) -> Character {
        let mut ch = sample_character(class, 3);
        ch.level = level;
        ch.run_trait = Trait::ALL.into_iter().find(|t| t.class() == class);
        training::learn_all(&mut ch, side);
        ch
    }

    /// Every way the perks page can be filled: nothing learned, some, all.
    fn students() -> Vec<Character> {
        let mut out = Vec::new();
        for class in Class::ALL {
            for level in [1, 8, 14, 20] {
                out.push(learned(class, level, (level % 2) as usize));
                let mut fresh = learned(class, level, 0);
                fresh.perks.clear();
                training::refresh(&mut fresh);
                out.push(fresh);
            }
        }
        out
    }

    /// One of the pages up over `ch` and `sheet`, a tick at a time.
    struct Hands<'a> {
        s: CharacterScreen,
        ch: &'a Character,
        sheet: &'a Sheet,
    }

    impl<'a> Hands<'a> {
        /// `page` after its first tick, with the mouse on nothing.
        fn on(page: Tab, ch: &'a Character, sheet: &'a Sheet) -> Self {
            let mut s = CharacterScreen::new();
            s.turn_to(page);
            let mut hands = Self { s, ch, sheet };
            hands.does(at(Vec2::new(2.0, 2.0)));
            hands
        }

        fn does(&mut self, input: SheetInput) -> SheetOutcome {
            self.s.update(self.ch, self.sheet, &input)
        }

        /// The middle of the row of `pick`, as the list now stands.
        fn over(&self, pick: Pick) -> Vec2 {
            let l = design();
            let rows = l
                .listed(self.s.page, self.ch, self.sheet, self.s.scroll)
                .rows;
            let row = rows.iter().find(|r| r.0 == pick);
            row.expect("on show").1.center()
        }

        fn clicks(&mut self, pos: Vec2) -> SheetOutcome {
            self.does(SheetInput {
                left_click: true,
                ..at(pos)
            })
        }

        /// What the detail speaks of.
        fn read(&self) -> Option<Pick> {
            self.s.hovered().or(self.s.chosen())
        }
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

    /// Checks that everything on `tab` with `pick` chosen lies where it
    /// should, at one size, and returns it.
    fn assert_page(
        l: &SheetLayout,
        tab: Tab,
        ch: &Character,
        sheet: &Sheet,
        pick: Option<Pick>,
    ) -> Page {
        let what = format!("{:?} {tab:?} {:?} {pick:?}", l.kit.screen, ch.class);
        let scroll = match pick {
            Some(Pick::Bonus(i)) => {
                scroll_to_show(0, i, l.bonuses().visible(), sheet.bonuses.len())
            }
            _ => 0,
        };
        let p = page(l, tab, ch, sheet, (pick, None), scroll);
        assert_placed(&p.who, l.who, &what);
        assert_placed(std::slice::from_ref(&p.hints), l.status, &what);
        assert_placed(&p.detail.texts, l.detail, &what);
        assert_placed(p.empty.as_slice(), l.list, &what);
        assert_eq!(p.empty.is_some(), p.rows.is_empty(), "{what}");
        for r in &p.detail.rules {
            assert!(l.detail.encloses(r), "{what}: {r:?}");
            for t in &p.detail.texts {
                assert!(!r.overlaps(&ink(t)), "{what}: ruled through {t:?}");
            }
        }
        if let Some((_, mark)) = p.detail.mark {
            assert!(l.detail.encloses(&mark), "{what}");
            for t in &p.detail.texts {
                assert!(!mark.overlaps(&t.rect), "{what}: {t:?} over the mark");
            }
        }
        let mut in_list: Vec<GiftText> = p.heads.iter().map(|h| h.0.clone()).collect();
        for (t, rule) in &p.heads {
            assert!(rule.w > 0.0 && l.list.encloses(rule), "{what}: {t:?}");
        }
        for (i, row) in p.rows.iter().enumerate() {
            assert!(l.list.encloses(&row.rect), "{what}: {row:?}");
            for other in &p.rows[i + 1..] {
                assert!(!row.rect.overlaps(&other.rect), "{what}: {row:?}");
            }
            assert_placed(&row.texts, row.rect, &what);
            if let Some(mark) = row.mark {
                assert!(row.rect.encloses(&mark), "{what}: {row:?}");
                assert!(row.texts.iter().all(|t| !t.rect.overlaps(&mark)));
            }
            assert!(row.texts.iter().all(|t| !t.text.is_empty()), "{row:?}");
            assert_eq!(row.chosen, Some(row.pick) == pick, "{what}");
        }
        in_list.extend(p.rows.iter().flat_map(|r| r.texts.clone()));
        assert_placed(&in_list, l.list, &what);
        if tab == Tab::Bonuses {
            let list = l.bonuses();
            for r in [list.up, list.down, list.track] {
                assert!(p.rows.iter().all(|row| !row.rect.overlaps(&r)), "{what}");
            }
        }
        p
    }

    /// Everything that can be chosen on `tab`.
    fn picks(tab: Tab, ch: &Character, sheet: &Sheet) -> Vec<Option<Pick>> {
        let all = everything(&design(), tab, ch, sheet).into_iter();
        all.map(|(p, _)| Some(p)).chain([None]).collect()
    }

    fn says(d: &Detail, text: &str) -> bool {
        d.texts.iter().any(|t| t.text == text)
    }

    /// [`bonus_detail`] of the first of `sheet`'s.
    fn first_bonus(l: &SheetLayout, sheet: &Sheet) -> Detail {
        bonus_detail(l, sheet, &sheet.bonuses[0], Pick::Bonus(0))
    }

    #[test]
    fn the_parts_fit_the_panel_and_keep_apart() {
        for (w, h) in SIZES {
            let l = SheetLayout::new(w, h);
            let parts = [l.kit.close, l.who, l.list, l.detail, l.status];
            let tabs = Tab::ALL.map(|t| t.rect(&l.kit));
            let parts: Vec<Rect> = parts.into_iter().chain(tabs).collect();
            for (i, a) in parts.iter().enumerate() {
                assert!(l.kit.panel.encloses(a), "{w}x{h}: {a:?}");
                for b in &parts[i + 1..] {
                    assert!(!a.overlaps(b), "{w}x{h}: {a:?} over {b:?}");
                }
            }
            let hints = l.kit.label().width(HINTS);
            assert!(hints <= l.status.w - 24.0 * l.k(), "{w}x{h}: cut");
        }
    }

    #[test]
    fn a_crowded_page_an_empty_one_and_those_between_stay_in_their_plates() {
        let ch = hero();
        for (w, h) in SIZES {
            let l = SheetLayout::new(w, h);
            for sheet in [crowded(), plain(0), plain(3), Sheet::default()] {
                for tab in PAGES {
                    for pick in picks(tab, &ch, &sheet) {
                        assert_page(&l, tab, &ch, &sheet, pick);
                    }
                    let mut s = CharacterScreen::new();
                    s.turn_to(tab);
                    let mut ui = Ui::new(w, h);
                    s.draw(&mut ui, &ch, &sheet);
                    assert!(!ui.is_empty());
                }
            }
        }
    }

    #[test]
    fn every_class_s_own_pages_show_as_they_should() {
        for ch in students() {
            let sheet = Sheet::of(&ch, 1);
            for tab in PAGES {
                for pick in picks(tab, &ch, &sheet) {
                    let p = assert_page(&design(), tab, &ch, &sheet, pick);
                    // A real one has the room to be told whole.
                    assert_eq!(p.detail.cut, 0, "{:?} {pick:?}", ch.class);
                    // (Where a bonus comes from may be cut in the list: an
                    // enchant can be on many pieces.)
                    let of_row = if tab == Tab::Bonuses { 1 } else { 2 };
                    let rows = p.rows.iter().flat_map(|r| r.texts.iter().take(of_row));
                    for t in p.detail.texts.iter().chain(rows) {
                        let cut = t.text.ends_with("..");
                        assert!(!cut, "{:?}: {} is cut", ch.class, t.text);
                    }
                }
                let mut hands = Hands::on(tab, &ch, &sheet);
                hands.does(down());
                hands.s.draw(&mut Ui::new(1920, 1080), &ch, &sheet);
            }
        }
    }

    #[test]
    fn a_page_has_every_number_and_every_perk_once() {
        for ch in students() {
            let sheet = Sheet::of(&ch, 1);
            let lines = picks(Tab::Stats, &ch, &sheet);
            assert_eq!(lines.len() - 1, sheet.lines.len());
            for i in 0..sheet.lines.len() {
                assert!(lines.contains(&Some(Pick::Line(i))), "number {i}");
            }
            let perks = picks(Tab::Perks, &ch, &sheet);
            assert_eq!(perks.len() - 1, ch.perks.len() + gifts(&ch).len());
            for i in 0..ch.perks.len() {
                assert!(perks.contains(&Some(Pick::Perk(i))), "perk {i}");
            }
        }
        // A newborn has none, and the page says so.
        let ch = Character::new("New", Class::Barbarian);
        let p = page(&design(), Tab::Perks, &ch, &plain(0), (None, None), 0);
        assert_eq!(p.empty.expect("a word").text, "No perks yet");
    }

    #[test]
    fn a_perk_is_under_where_it_stands() {
        let under = |ch: &Character, i: usize| {
            let groups = columns(Tab::Perks, ch, &plain(0));
            let groups = groups.into_iter().flatten();
            let own: Vec<_> = groups.filter(|(_, p)| p.contains(&Pick::Perk(i))).collect();
            own[0].0
        };
        let ch = learned(Class::Monk, 11, 0);
        let is_skill = |i: usize| training::def_of(&ch, i).unwrap().skill.is_some();
        for i in 0..ch.perks.len() {
            let want = match ch.perks[i].state {
                _ if is_skill(i) => "Skills",
                PerkState::Trained => "Learned",
                PerkState::Trainable => "Ready to train",
                PerkState::Locked(_) => "Later",
                PerkState::Closed => "Closed",
            };
            assert_eq!(under(&ch, i), want, "{}", ch.perks[i].name);
        }
        assert!(ch.perks.iter().any(|p| p.state == PerkState::Closed));
    }

    #[test]
    fn the_detail_of_a_perk_says_how_it_stands_and_what_the_other_is() {
        let l = design();
        let sheet = plain(0);
        let of = |ch: &Character, i: usize| perk_detail(&l, ch, &sheet, i);
        let words = |d: &Detail| -> String {
            let all: Vec<&str> = d.texts.iter().map(|t| t.text.as_str()).collect();
            all.join(" ")
        };
        let mut ch = learned(Class::Monk, 10, 0);
        // A skill: its key, and what it takes.
        let skill = |i: &usize| training::def_of(&ch, *i).unwrap().skill;
        let i = (0..ch.perks.len()).find(|i| skill(i).is_some()).unwrap();
        let d = of(&ch, i);
        let def = training::def_of(&ch, i).unwrap();
        assert!(says(&d, def.name) && says(&d, "Learned"));
        assert!(words(&d).contains(def.description));
        assert!(says(&d, "To use it") && says(&d, "Key Z"));
        for fact in skill_facts(
            skill(&i).unwrap(),
            skill_wait(skill(&i).unwrap(), &ch),
            false,
        ) {
            assert!(says(&d, &fact), "{fact}");
        }
        // One of two still to come, open, and closed by the other.
        let pick = (0..ch.perks.len())
            .find(|&i| training::rival(ch.class, i).is_some())
            .unwrap();
        let other = training::rival(ch.class, pick).unwrap();
        let rival = training::def_of(&ch, other).unwrap();
        let d = of(&ch, pick);
        assert!(says(&d, "At level 11") && says(&d, "Or the other, not both"));
        assert!(says(&d, rival.name) && words(&d).contains(rival.description));
        ch.level = 11;
        training::refresh(&mut ch);
        assert!(says(&of(&ch, pick), "Train in town, 4000 coin"));
        ch.perks[other].state = PerkState::Trained;
        training::refresh(&mut ch);
        let d = of(&ch, pick);
        assert!(says(&d, "You chose") && says(&d, rival.name));
        assert!(!says(&of(&ch, other), "You chose"), "it is this one");
    }

    #[test]
    fn a_trait_says_what_it_gives_costs_and_stands_at() {
        let ch = Character {
            run_trait: Some(Trait::Powersurge),
            ..sample_character(Class::Mage, 1)
        };
        let given = &gifts(&ch)[0];
        let d = gift_detail(&design(), &plain(0), given, Pick::Gift(0));
        assert!(says(&d, given.name) && says(&d, "Trait"));
        let (gold, blood) = (given.standing.as_ref().unwrap(), given.costs.unwrap());
        assert!(d.texts.iter().any(|t| &t.text == gold && t.color == GOLD));
        let red = d.texts.iter().filter(|t| t.color == BLOOD_BRIGHT);
        let red: Vec<&str> = red.map(|t| t.text.as_str()).collect();
        assert_eq!(red.join(" "), blood);
    }

    #[test]
    fn a_number_s_note_is_whole_or_not_there() {
        let l = design();
        let mut armour = line(Stat::Armour, Group::Defence, "Armour");
        let r = Rect::new(0.0, 0.0, 312.0, ROW_H);
        armour.note = Some("turns 31%".to_string());
        let texts = number_texts(&l, &armour, r);
        assert!(texts.iter().any(|t| t.text == "turns 31%"));
        armour.note = Some("turns 31% of an ordinary blow here".to_string());
        assert_eq!(number_texts(&l, &armour, r).len(), 2);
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
        let d = first_bonus(&l, &sheet);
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
        assert!(says(&first_bonus(&l, &sheet), "Damage"));
        sheet.lines.clear();
        assert!(!says(&first_bonus(&l, &sheet), "Feeds"));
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
            // A long name runs on to a second line. A long amount takes the
            // whole list with it, but not the other list.
            let mut named = damage.clone();
            named.parts.push(part(long, None));
            let d = line_detail(&l, &named);
            assert_eq!((of(&d, "Axe"), of(&d, "Mountain Bear")), (body, body));
            let mut amounts = damage.clone();
            amounts.parts[0].amount = "+20% to the staggered, at night, in the dark".to_string();
            let d = line_detail(&l, &amounts);
            for text in ["Axe", "Strength 18", "+2"] {
                assert_eq!(of(&d, text), small, "{text}");
            }
            assert_eq!(of(&d, "Cleave (Z)"), body);
            damage.reaches.push(reach(long, "14-22 a blow"));
            let d = line_detail(&l, &damage);
            assert_eq!((of(&d, "Cleave (Z)"), of(&d, long)), (small, small));
            assert_eq!(of(&d, "Axe"), body);
            // What a bonus gives, likewise.
            let mut sheet = plain(1);
            let mut gift = sheet.bonuses[0].gives[0].clone();
            assert_eq!(of(&first_bonus(&l, &sheet), &gift.text), body);
            gift.text = "20% more spell power for every enemy that stands within reach, and as \
                         much again for each of them that burns while they do"
                .to_string();
            sheet.bonuses[0].gives.push(gift);
            let d = first_bonus(&l, &sheet);
            assert_eq!(of(&d, "+3 Strength"), small);
        }
    }

    #[test]
    fn what_a_bonus_works_on_is_not_said_again_under_what_it_feeds() {
        let l = design();
        let mut sheet = plain(1);
        sheet.bonuses[0].stats = vec![Stat::Health, Stat::Damage, Stat::StaminaRegen];
        sheet.bonuses[0].reaches = vec![reach("Health", "230, 190 without")];
        let d = first_bonus(&l, &sheet);
        assert!(says(&d, "Feeds") && says(&d, "Damage, Stamina back"));
        for what in ["Damage", "Stamina back"] {
            sheet.bonuses[0].reaches.push(reach(what, "more"));
        }
        let d = first_bonus(&l, &sheet);
        assert!(!says(&d, "Feeds") && says(&d, "Works on"));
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
        let (ch, sheet) = (hero(), plain(20));
        let mut hands = Hands::on(Tab::Bonuses, &ch, &sheet);
        // 0.625 of the size it is laid out at, which is 1280 x 960.
        hands.s.screen_size.set((800, 600));
        let l = SheetLayout::new(1280, 960);
        let row = l.bonuses().rows[5];
        hands.clicks(row.center() * 0.625);
        assert_eq!(hands.s.chosen(), Some(Pick::Bonus(5)));
        assert!(hands.clicks(l.kit.close.center() * 0.625).close);
    }

    #[test]
    fn it_opens_where_it_was_left_wherever_the_mouse_rests() {
        let (ch, sheet) = (hero(), plain(20));
        let mut s = CharacterScreen::new();
        assert_eq!(s.page(), Tab::Stats);
        s.turn_to(Tab::Bonuses);
        let mut hands = Hands {
            s,
            ch: &ch,
            sheet: &sheet,
        };
        let rest = at(hands.over(Pick::Bonus(5)));
        for _ in 0..3 {
            hands.does(rest);
            assert_eq!(hands.read(), Some(Pick::Bonus(0)));
        }
        for _ in 0..16 {
            hands.does(down());
        }
        hands.does(press(|i| i.tab = true));
        hands.s.turn_to(Tab::Bonuses);
        let scroll = hands.s.scroll;
        assert!(scroll > 0);
        // Put up again, it is on the page and the row it was left on.
        hands.s.screen_size.set((2560, 1440));
        hands.s.opened();
        assert_eq!(hands.s.screen_size.get(), (2560, 1440));
        hands.does(rest);
        assert_eq!(hands.s.page(), Tab::Bonuses);
        assert_eq!(hands.read(), Some(Pick::Bonus(16)));
        assert_eq!(hands.s.scroll, scroll);
    }

    #[test]
    fn the_arrows_reach_everything_and_stop_at_the_ends() {
        let (ch, sheet) = (learned(Class::Monk, 14, 0), crowded());
        for tab in PAGES {
            let all = picks(tab, &ch, &sheet);
            let mut hands = Hands::on(tab, &ch, &sheet);
            for want in &all[..all.len() - 1] {
                assert_eq!(hands.s.chosen(), *want, "{tab:?}");
                hands.over(want.unwrap());
                hands.does(down());
            }
            assert_eq!(hands.s.chosen(), all[all.len() - 2], "stopped");
            for _ in &all {
                hands.does(up());
                hands.over(hands.s.chosen().unwrap());
            }
            assert_eq!(hands.s.chosen(), all[0]);
        }
    }

    #[test]
    fn left_and_right_keep_level() {
        let (ch, sheet) = (hero(), plain(3));
        let rows = everything(&design(), Tab::Stats, &ch, &sheet);
        let y = |p: Pick| rows.iter().find(|r| r.0 == p).unwrap().1.y;
        for &(from, r) in &rows {
            let (there, back) = if r.x < 300.0 {
                (Go::Right, Go::Left)
            } else {
                (Go::Left, Go::Right)
            };
            let to = moved(&rows, from, there);
            assert_ne!(to, from);
            // The right column ends above the left.
            let end = rows.last().unwrap().1.y;
            let off = (r.y.min(end) - y(to)).abs();
            assert!(off <= HEAD_H, "{from:?} to {to:?}: {off}");
            assert_eq!(moved(&rows, from, back), from, "no further");
        }
        // The bonuses are one column.
        let mut hands = Hands::on(Tab::Bonuses, &ch, &sheet);
        hands.does(right());
        assert_eq!(hands.s.chosen(), Some(Pick::Bonus(0)));
    }

    #[test]
    fn hovering_reads_and_only_a_click_chooses() {
        let (ch, sheet) = (hero(), plain(20));
        let mut hands = Hands::on(Tab::Stats, &ch, &sheet);
        let (first, second, far) = (Pick::Line(0), Pick::Line(1), Pick::Line(14));
        let over = hands.over(far);
        hands.does(at(over));
        assert_eq!((hands.s.chosen(), hands.read()), (Some(first), Some(far)));
        // Off every row, what is chosen is told again.
        hands.does(at(Vec2::new(900.0, 60.0)));
        assert_eq!(hands.read(), Some(first));
        // The arrows go on from it, and a resting mouse leaves them alone.
        let rest = at(over);
        hands.does(rest);
        hands.does(SheetInput { down: true, ..rest });
        for _ in 0..3 {
            hands.does(rest);
            assert_eq!(hands.read(), Some(second));
        }
        assert_eq!(hands.clicks(over), SheetOutcome::default());
        assert_eq!(hands.s.chosen(), Some(far));
        // A click beside the rows chooses nothing.
        hands.clicks(Vec2::new(900.0, 60.0));
        assert_eq!(hands.s.chosen(), Some(far));
    }

    #[test]
    fn the_wheel_and_the_buttons_scroll_the_bonuses_and_keep_the_choice() {
        let (ch, sheet) = (hero(), plain(40));
        let list = design().bonuses();
        let end = 40 - list.visible();
        let mut hands = Hands::on(Tab::Bonuses, &ch, &sheet);
        let spot = list.rows[2].center();
        let turn = |wheel: f32| SheetInput { wheel, ..at(spot) };
        hands.does(turn(-1.0));
        assert_eq!(hands.s.scroll, 3);
        assert_eq!(hands.read(), Some(Pick::Bonus(5)), "what came to it");
        // Parts of a notch add up.
        hands.does(turn(-0.25));
        assert_eq!(hands.s.scroll, 3);
        hands.does(turn(-0.25));
        assert_eq!(hands.s.scroll, 4);
        hands.does(turn(-100.0));
        assert_eq!(hands.s.scroll, end);
        hands.does(turn(100.0));
        assert_eq!(hands.s.scroll, 0);
        hands.clicks(list.down.center());
        assert_eq!(hands.s.scroll, 3);
        assert_eq!(hands.s.chosen(), Some(Pick::Bonus(0)), "all the while");
        // The arrows go on from the choice, and bring it back on show.
        hands.does(down());
        assert_eq!((hands.s.scroll, hands.read()), (1, Some(Pick::Bonus(1))));
        hands.clicks(list.up.center());
        assert_eq!(hands.s.scroll, 0);
        // Nothing else scrolls.
        hands.s.turn_to(Tab::Stats);
        hands.does(turn(-5.0));
        assert_eq!(hands.s.scroll, 0);
    }

    #[test]
    fn what_closes_and_what_turns_the_page() {
        let (ch, sheet) = (hero(), plain(5));
        let mut hands = Hands::on(Tab::Stats, &ch, &sheet);
        let stays = SheetOutcome::default();
        let closed = SheetOutcome {
            close: true,
            ..stays
        };
        let swapped = SheetOutcome {
            inventory: true,
            ..stays
        };
        let tab = press(|i| i.tab = true);
        assert_eq!(hands.does(SheetInput::default()), stays);
        assert_eq!(hands.does(press(|i| i.close = true)), closed);
        assert_eq!(hands.does(press(|i| i.inventory = true)), swapped);
        let both = press(|i| (i.close, i.inventory) = (true, true));
        assert_eq!(hands.does(both), closed);
        // Tab goes along the three, and from the last to the inventory.
        for page in [Tab::Perks, Tab::Bonuses] {
            assert_eq!(hands.does(tab), stays);
            assert_eq!(hands.s.page(), page);
        }
        assert_eq!(hands.does(tab), swapped);
        // The mouse, on the tabs and on the cross; only a click.
        let kit = design().kit;
        let over = |t: Tab| t.rect(&kit).center();
        assert_eq!(hands.does(at(over(Tab::Stats))), stays);
        assert_eq!(hands.s.page(), Tab::Bonuses);
        for page in PAGES {
            assert_eq!(hands.clicks(over(page)), stays);
            assert_eq!(hands.s.page(), page);
        }
        assert_eq!(hands.clicks(over(Tab::Inventory)), swapped);
        assert_eq!(hands.does(at(kit.close.center())), stays);
        assert_eq!(hands.clicks(kit.close.center()), closed);

        for (key, close, inventory, tab) in [
            (KeyCode::KeyC, true, false, false),
            (KeyCode::Escape, true, false, false),
            (KeyCode::KeyI, false, true, false),
            (KeyCode::Tab, false, false, true),
            (KeyCode::KeyX, false, false, false),
        ] {
            let mut input = InputState::default();
            input.key(key, true);
            let i = SheetInput::from_input(&input);
            let got = (i.close, i.inventory, i.tab);
            assert_eq!(got, (close, inventory, tab), "{key:?}");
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
    fn a_list_that_shrinks_under_the_choice_is_safe() {
        let (ch, full) = (hero(), plain(40));
        for tab in PAGES {
            for few in [plain(2), Sheet::default()] {
                let mut hands = Hands::on(tab, &ch, &full);
                for _ in 0..40 {
                    hands.does(down());
                }
                hands.does(at(hands.over(hands.s.chosen().unwrap())));
                hands.sheet = &few;
                // Drawn before the screen has had a tick to notice.
                hands.s.draw(&mut Ui::new(1280, 720), &ch, &few);
                let inputs = [SheetInput::default(), up(), at(Vec2::splat(300.0))];
                for input in [inputs, [down(), left(), right()]].concat() {
                    hands.does(SheetInput {
                        wheel: -3.0,
                        ..input
                    });
                    hands.s.draw(&mut Ui::new(1280, 720), &ch, &few);
                }
                let left = picks(tab, &ch, &few);
                assert!(left.contains(&hands.s.chosen()), "{tab:?}");
            }
        }
    }
}
