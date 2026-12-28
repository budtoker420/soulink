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
//! An active skill's row reads as one: a "Skill" tag and the key it goes on
//! beside its name, and what it costs to use, how long it waits between
//! uses (as this character's Wisdom has it) and what it needs in hand,
//! beside the name where there is room and else on the line under it.
//!
//! Up and Down choose; Enter trains. A click picks an entry; a second click
//! on it, or a right click, trains it. The list scrolls when there are more
//! entries than fit, with the wheel or its buttons. Drawn in the merchant's
//! frame ([`TownFrame`]).
//!
//! The two of a pick ([`training::rival`]) stand together with an "or"
//! between them. Learning one closes the other for good, so that asks first
//! and is done when it is asked for again; moving off it calls it off.

use std::cell::Cell;

use engine::{Color, Ui, glam::Vec2, ui::fitted};

use crate::{
    derived,
    hud::Lettering,
    inventory_icons::Style,
    inventory_ui::{
        BAD, BLOOD_BRIGHT, BONE, BRONZE, CELL_EDGE, CELL_SHADE, DIM_TEXT, FAINT, GOLD, Rect,
        ScreenInput, StatusText,
    },
    items::{Character, PerkState},
    shop_ui::{
        HEAD_H, ListLayout, Notice, Portrait, TownFrame, cost_note, draw_hover, draw_price,
        draw_selection, max_scroll, scroll_to_show, wheel_scroll,
    },
    sigils::{self, Sigil},
    skills::{Cost, KEY_NAMES, Needs, Skill},
    sound::{Cue, refused_cue},
    training::{self, PerkDef, TrainError},
    trim,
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
/// The least the screen is laid out at: no part of a skill's row is lost
/// for the columns beside it, and two rows show at once.
const LEAST: (u32, u32) = (640, 348);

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

/// The word on the tag that marks a skill's row, here and on the other
/// screens that list what a class learns.
pub(crate) const SKILL_TAG: &str = "Skill";
/// Air inside a tag or a key's box, either side and over and under the
/// letters, at the design size: the trainer's rows and the character sheet.
const BOX_PAD_X: f32 = 3.0;
const BOX_PAD_Y: f32 = 2.0;
/// Between a skill's name and its tag, and between the tag and its key.
pub(crate) const TAG_GAP: f32 = 8.0;
pub(crate) const KEY_GAP: f32 = 4.0;
/// Between one of a skill's facts and the next, and between them and what
/// else shares their line.
const FACT_GAP: f32 = 12.0;
const LINE_GAP: f32 = 16.0;

/// How long `ch` waits between uses of `skill`, in seconds: its own
/// cooldown as their Wisdom has it ([`derived::cooldown`]).
pub(crate) fn skill_wait(skill: Skill, ch: &Character) -> f32 {
    skill.def().cooldown * derived::cooldown(ch)
}

/// Seconds as the screens say them, to the nearest half: "8", "7.5".
pub(crate) fn seconds_text(seconds: f32) -> String {
    let halves = (seconds.max(0.0) * 2.0).round() as u32;
    if halves % 2 == 0 {
        (halves / 2).to_string()
    } else {
        format!("{}.5", halves / 2)
    }
}

/// What a skill takes as it starts, in words: "30 stamina", "20 mana".
pub(crate) fn cost_text(cost: Cost) -> String {
    let whole = |v: f32| v.max(0.0).round() as u32;
    match cost {
        Cost::Stamina(v) => format!("{} stamina", whole(v)),
        Cost::Mana(v) => format!("{} mana", whole(v)),
    }
}

/// What a player wants to know of `skill` before paying for it, waiting
/// `wait` seconds between uses: what it costs, how long it waits ("8 s
/// cooldown", or with `short` "8 s") and, unless anything will do, what
/// has to be in hand ("needs a bow").
pub(crate) fn skill_facts(skill: Skill, wait: f32, short: bool) -> Vec<String> {
    let def = skill.def();
    let seconds = seconds_text(wait);
    let mut facts = vec![
        cost_text(def.cost),
        if short {
            format!("{seconds} s")
        } else {
            format!("{seconds} s cooldown")
        },
    ];
    if def.needs != Needs::Nothing {
        facts.push(format!("needs {}", def.needs.words()));
    }
    facts
}

/// The box round a tag or a key, `text` in `lt` with its top-left at
/// (`x`, `y`), at pixel scale `k`, with `pad_y` design pixels over and
/// under the letters.
pub(crate) fn boxed_rect(lt: Lettering, text: &str, x: f32, y: f32, k: f32, pad_y: f32) -> Rect {
    Rect::new(
        x,
        y,
        lt.width(text) + 2.0 * BOX_PAD_X * k,
        lt.height() + 2.0 * pad_y * k,
    )
}

/// `text` in `lt` and `ink` in the box `r` ([`boxed_rect`]), on a cell's
/// dark ground, framed in `edge`.
pub(crate) fn draw_boxed(
    ui: &mut Ui,
    lt: Lettering,
    r: Rect,
    text: &str,
    k: f32,
    (edge, ink): (Color, Color),
) {
    trim::slot(ui, r, k, edge);
    let y = (r.y + (r.h - lt.height()) / 2.0).round();
    lt.draw(ui, r.x + BOX_PAD_X * k, y, ink, text);
}

/// One piece of a skill's row, placed: where it goes, what it says, in what
/// lettering and colour, and whether it sits in a box (the tag, the key).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Placed {
    pub rect: Rect,
    pub text: String,
    pub lettering: Lettering,
    pub color: Color,
    /// The box's frame, for the tag and the key.
    pub edge: Option<Color>,
    pub what: Part,
}

/// What a piece of a skill's row is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Name,
    Tag,
    Key,
    Fact,
    Description,
}

/// The pieces of a skill's row laid out in `p`, for `def`, which teaches
/// `skill`, waiting `wait` seconds between uses, in `state`: on the first
/// line its name, the "Skill" tag and its key, and what it costs, waits and
/// needs at the right if they fit there; on the second what it does, or, if
/// they did not fit over it, those first and what it does in what is left.
pub(crate) fn skill_row(
    l: &TrainerLayout,
    p: &RowLayout,
    def: &PerkDef,
    skill: Skill,
    wait: f32,
    state: PerkState,
) -> Vec<Placed> {
    let f = &l.frame;
    let k = f.k();
    let (body, small, label) = (f.body(), f.small(), f.label());
    let (edge, name_color, line_color) = state_colors(state);
    let locked = matches!(state, PerkState::Locked(_));
    let (tag_ink, key_ink, fact_ink) = if locked {
        (FAINT, FAINT, FAINT)
    } else {
        (GOLD, BONE, BONE)
    };
    let key = KEY_NAMES[skill.def().slot];
    let mut out = Vec::new();

    // The name, as long as the tag and the key leave it room for.
    let tag_w = boxed_rect(label, SKILL_TAG, 0.0, 0.0, k, BOX_PAD_Y).w;
    let key_w = boxed_rect(label, key, 0.0, 0.0, k, BOX_PAD_Y).w;
    let marks_w = (TAG_GAP + KEY_GAP) * k + tag_w + key_w;
    let room = p.text_right - p.text_x;
    let name = body.fit(def.name, (room - marks_w).max(0.0));
    let name_w = body.width(&name);
    out.push(Placed {
        rect: Rect::new(p.text_x, p.line1, name_w, body.height()),
        text: name,
        lettering: body,
        color: name_color,
        edge: None,
        what: Part::Name,
    });
    let box_h = label.height() + 2.0 * BOX_PAD_Y * k;
    let box_y = (p.line1 + (body.height() - box_h) / 2.0).round();
    let tag = boxed_rect(
        label,
        SKILL_TAG,
        p.text_x + name_w + TAG_GAP * k,
        box_y,
        k,
        BOX_PAD_Y,
    );
    let key_box = boxed_rect(label, key, tag.right() + KEY_GAP * k, box_y, k, BOX_PAD_Y);
    out.push(Placed {
        rect: tag,
        text: SKILL_TAG.to_string(),
        lettering: label,
        color: tag_ink,
        edge: Some(edge),
        what: Part::Tag,
    });
    out.push(Placed {
        rect: key_box,
        text: key.to_string(),
        lettering: label,
        color: key_ink,
        edge: Some(edge),
        what: Part::Key,
    });

    // What it costs, waits and needs: a run of facts.
    let run_w = |facts: &[String]| {
        facts.iter().map(|t| small.width(t)).sum::<f32>()
            + FACT_GAP * k * facts.len().saturating_sub(1) as f32
    };
    let full = skill_facts(skill, wait, false);
    let full_w = run_w(&full);
    let beside = key_box.right() + LINE_GAP * k + full_w <= p.text_right;
    let under = p.line2 + 2.0 * k;
    let (facts, mut x, y) = if beside {
        let y = (p.line1 + (body.height() - small.height()) / 2.0).round();
        (full, key_box.right() + LINE_GAP * k, y)
    } else if full_w <= room {
        (full, p.text_x, under)
    } else {
        (skill_facts(skill, wait, true), p.text_x, under)
    };
    for fact in facts {
        let text = small.fit(&fact, (p.text_right - x).max(0.0));
        let w = small.width(&text);
        out.push(Placed {
            rect: Rect::new(x, y, w, small.height()),
            text,
            lettering: small,
            color: fact_ink,
            edge: None,
            what: Part::Fact,
        });
        x += w + FACT_GAP * k;
    }

    // What it does, on the second line, after the facts if they are there.
    let desc_x = if beside {
        p.text_x
    } else {
        x - FACT_GAP * k + LINE_GAP * k
    };
    let desc_room = p.text_right - desc_x;
    // Only if a few words of it fit: the status bar says it all.
    if desc_room >= small.width("A few words..") {
        let text = small.fit(def.description, desc_room);
        out.push(Placed {
            rect: Rect::new(desc_x, under, small.width(&text), small.height()),
            text,
            lettering: small,
            color: line_color,
            edge: None,
            what: Part::Description,
        });
    }
    out
}

/// A dot in the gap between each two of a skill's facts on a line, so
/// "20 mana" and "10 s cooldown" read apart, in `color`.
pub(crate) fn draw_fact_dots(ui: &mut Ui, pieces: &[Placed], k: f32, color: Color) {
    let facts: Vec<&Placed> = pieces.iter().filter(|q| q.what == Part::Fact).collect();
    for pair in facts.windows(2) {
        let (a, b) = (pair[0].rect, pair[1].rect);
        if a.y != b.y {
            continue;
        }
        let side = 2.0 * k;
        let x = ((a.right() + b.x - side) / 2.0).round();
        let y = (a.y + (a.h - side) / 2.0 - k).round();
        ui.rect(x, y, side, side, color);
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
    /// What was done sounds like this, if the screen can say: see
    /// [`crate::touch`].
    pub heard: Option<Cue>,
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct TrainerScreen {
    /// The entry selected, by index into the catalogue.
    selected: usize,
    /// The first entry on show.
    scroll: usize,
    /// The part of a row the wheel has turned and the list not yet gone.
    wheel: f32,
    notice: Notice,
    /// The entry under the mouse, while the mouse is the latest thing used.
    hovered: Option<usize>,
    /// The entry the last click picked, for a second one to train: never the
    /// one the keyboard or the screen itself chose.
    clicked: Option<usize>,
    /// The entry of a pick the screen is asking about: asked for again it is
    /// learned, for good.
    asking: Option<usize>,
    /// Seconds since it was asked.
    asked: f32,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for TrainerScreen {
    fn default() -> Self {
        Self::new()
    }
}

/// Seconds the question of a pick has to stand before it can be answered.
const TIME_TO_READ: f32 = 0.4;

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
            wheel: 0.0,
            notice: Notice::default(),
            hovered: None,
            clicked: None,
            asking: None,
            asked: 0.0,
            cursor: None,
            screen_size: Cell::new((crate::inventory_ui::DESIGN_W, crate::inventory_ui::DESIGN_H)),
        }
    }

    /// Call as the screen opens: it is kept while closed, and must not
    /// remember where the mouse was or what it had picked.
    pub fn opened(&mut self) {
        self.cursor = None;
        self.hovered = None;
        self.clicked = None;
        self.asking = None;
    }

    /// The entry selected, by index into the catalogue.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The entry under the mouse, while the mouse is the latest thing used.
    pub fn hovered(&self) -> Option<usize> {
        self.hovered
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
        self.asked += dt;
        if input.close {
            out.close = true;
            return out;
        }
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let layout = TrainerLayout::new(w, h);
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
            self.clicked = None;
            self.asking = None;
            self.scroll = scroll_to_show(self.scroll, self.selected, visible, len);
        }

        // The mouse: hovering picks the status bar's subject; a click picks,
        // a second click or a right click trains.
        let turned = wheel_scroll(&mut self.scroll, &mut self.wheel, input.wheel, visible, len);
        let mouse = input.cursor.map(|c| c / shrunk);
        let under = mouse.and_then(|c| layout.hit(c, self.scroll, len));
        let entry = |hit: Option<TrainerHit>| match hit {
            Some(TrainerHit::Entry(i)) => Some(i),
            _ => None,
        };
        if input.cursor != self.cursor || turned {
            let over = entry(under);
            if over != self.hovered && over != self.asking {
                self.asking = None;
            }
            self.hovered = over;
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
                let again = self.clicked == Some(i);
                self.clicked = Some(i);
                self.selected = i;
                self.asking = self.asking.filter(|&a| a == i);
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

    /// Trains the selected entry and says how it went. One of a pick that
    /// could be learned is only asked about the first time.
    fn train(&mut self, ch: &mut Character, len: usize, out: &mut TrainerOutcome) {
        let i = self.selected;
        if i >= len {
            self.notice.say(TrainError::Nothing.message());
            out.heard = Some(refused_cue());
            return;
        }
        let before = ch.currency;
        // The end of a double click is no answer to what it has just asked.
        if self.asking == Some(i) && self.asked < TIME_TO_READ {
            return;
        }
        let asked = self.asking.take() == Some(i);
        if !asked
            && let Some(def) = training::catalogue(ch.class).get(i)
            && training::rival(ch.class, i).is_some()
            && entry_state(ch, i, def) == PerkState::Trainable
            && before >= training::price(ch, def)
        {
            self.asking = Some(i);
            self.asked = 0.0;
            return;
        }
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
            Err(e) => {
                self.notice.say(e.message());
                out.heard = Some(refused_cue());
            }
        }
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, ch: &Character) {
        self.draw_defs(ui, ch, training::catalogue(ch.class));
    }

    /// [`Self::draw`] for the catalogue `defs`.
    fn draw_defs(&self, ui: &mut Ui, ch: &Character, defs: &[PerkDef]) {
        self.screen_size.set(ui.size());
        ui.at_least(LEAST, |ui| self.draw_whole(ui, ch, defs));
    }

    /// [`Self::draw_defs`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, ch: &Character, defs: &[PerkDef]) {
        let l = TrainerLayout::new(ui.width(), ui.height());
        let f = &l.frame;
        let k = f.k();
        f.draw_base(ui);
        let subtitle = format!("Level {} {}", ch.level, ch.race.and_class(ch.class));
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
            let state = entry_state(ch, i, def);
            let word = if state == PerkState::Trainable && is_picked(defs, i) {
                ("Pick one", GOLD)
            } else {
                state_word(state)
            };
            draw_row(&l, ui, *r, def, (state, word), ch);
            if i + 1 < len && row_i + 1 < l.list.visible() {
                let y = r.bottom() + (PITCH - ROW) / 2.0 * k;
                if is_second(defs, i + 1) {
                    let at = or_rect(&l, *r);
                    f.label().draw(ui, at.x, at.y, DIM_TEXT, OR);
                } else {
                    ui.rect(r.x, y, r.w, k, CELL_SHADE);
                }
            }
        }

        // The status bar: the question, else what is under the mouse or
        // selected.
        let asked = self.asking.and_then(|i| pick_question(ch, defs, i));
        let (text, message, note) = match &asked {
            Some((question, closes)) => (
                (question.clone(), BAD, String::new(), Vec::new()),
                Some(closes.as_str()),
                None,
            ),
            None => {
                let (text, note) = status(ch, defs, self.status_target());
                (text, self.notice.text(), note)
            }
        };
        f.draw_status(ui, text, message, note);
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

/// What stands between the two of a pick.
const OR: &str = "or";

/// Where [`OR`] goes for a pick whose first row is `r`: in the level's
/// column, between the one level and the other, which are the same.
fn or_rect(l: &TrainerLayout, r: Rect) -> Rect {
    let (k, lt) = (l.frame.k(), l.frame.label());
    let w = lt.width(OR);
    let mid = r.bottom() + (PITCH - ROW) / 2.0 * k;
    let y = (mid - lt.height() / 2.0).floor();
    Rect::new(l.row(r).level_right - w, y, w, lt.height())
}

/// Whether entry `i` of `defs` is the second of a pick: the one before it
/// needs the same level.
fn is_second(defs: &[PerkDef], i: usize) -> bool {
    i > 0 && i < defs.len() && defs[i - 1].level == defs[i].level
}

/// Whether entry `i` of `defs` is either of a pick.
fn is_picked(defs: &[PerkDef], i: usize) -> bool {
    is_second(defs, i) || is_second(defs, i + 1)
}

/// What is asked before entry `i` of `defs`, one of a pick, is learned: the
/// question, and what comes of it.
fn pick_question(ch: &Character, defs: &[PerkDef], i: usize) -> Option<(String, String)> {
    let other = training::rival(ch.class, i)?;
    Some((
        format!("Learn {} for good?", defs.get(i)?.name),
        format!("Closes {}. Enter or click again", defs.get(other)?.name),
    ))
}

/// What an empty list says.
pub const NOTHING_TO_TEACH: &str = "Nothing to teach";

/// The note over the list: how many are ready, a pick counted once, else
/// when the next comes, else that all is learned.
fn list_note(ch: &Character, defs: &[PerkDef]) -> (String, Color) {
    let states: Vec<_> = (0..defs.len())
        .map(|i| entry_state(ch, i, &defs[i]))
        .collect();
    let ready = (0..defs.len())
        .filter(|&i| states[i] == PerkState::Trainable && !is_second(defs, i))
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
        PerkState::Locked(_) | PerkState::Closed => (CELL_EDGE, FAINT, FAINT),
    }
}

/// How a perk's sigil is drawn in each state, here and on the character
/// sheet: in its own colours once it can be had, a dim silhouette until
/// the level it needs is reached.
pub(crate) fn sigil_style(state: PerkState) -> Style {
    match state {
        PerkState::Trained | PerkState::Trainable => Style::Full,
        PerkState::Locked(_) | PerkState::Closed => Style::Mono(FAINT),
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
        PerkState::Locked(_) | PerkState::Closed => ui.rect_outline(x, y, side, side, u, FAINT),
    }
}

/// The state as a row's column says it, and its colour.
fn state_word(state: PerkState) -> (&'static str, Color) {
    match state {
        PerkState::Trained => ("Learned", DIM_TEXT),
        PerkState::Trainable => ("Ready to train", GOLD),
        PerkState::Locked(_) => ("Locked", FAINT),
        PerkState::Closed => ("Closed", FAINT),
    }
}

/// One entry: its sigil in a well framed in its state's colour, the name
/// and what it does (for a skill, [`skill_row`]'s pieces), the state in a
/// word, the level it needs and the price, for `ch`.
fn draw_row(
    l: &TrainerLayout,
    ui: &mut Ui,
    r: Rect,
    def: &PerkDef,
    (state, (word, word_color)): (PerkState, (&str, Color)),
    ch: &Character,
) {
    let f = &l.frame;
    let k = f.k();
    let p = l.row(r);
    let (held, price) = (ch.currency, training::price(ch, def));
    let (edge, name_color, line_color) = state_colors(state);
    let w = p.well;
    trim::well(ui, w, k);
    let pad = (WELL - SIGIL_U * sigils::GRID) / 2.0 * k;
    draw_perk_mark(
        ui,
        Some(def.sigil),
        state,
        w.x + pad,
        w.y + pad,
        SIGIL_U * k,
    );
    trim::rim(ui, w, k, edge);
    let (body, small, label) = (f.body(), f.small(), f.label());
    if let Some(skill) = def.skill {
        let pieces = skill_row(l, &p, def, skill, skill_wait(skill, ch), state);
        draw_fact_dots(ui, &pieces, k, edge);
        for piece in pieces {
            let lt = piece.lettering;
            match piece.edge {
                Some(edge) => {
                    let colors = (edge, piece.color);
                    draw_boxed(ui, lt, piece.rect, &piece.text, k, colors);
                }
                None => lt.draw(ui, piece.rect.x, piece.rect.y, piece.color, &piece.text),
            }
        }
    } else {
        let room = p.text_right - p.text_x;
        body.draw(ui, p.text_x, p.line1, name_color, &body.fit(def.name, room));
        let line = small.fit(def.description, room);
        small.draw(ui, p.text_x, p.line2 + 2.0 * k, line_color, &line);
    }

    let word = label.fit(word, STATE_COL * k);
    let mid = p.line1 + (body.height() - label.height()) / 2.0;
    label.draw_right(ui, p.state_right, mid, word_color, &word);
    let level_color = match state {
        PerkState::Locked(_) | PerkState::Closed => FAINT,
        _ => DIM_TEXT,
    };
    let level = body.fit(&format!("Lv {}", def.level), LEVEL_COL * k);
    body.draw_right(ui, p.level_right, p.line1, level_color, &level);
    let price_color = match state {
        PerkState::Trainable if held < price => BAD,
        PerkState::Trainable => GOLD,
        _ => FAINT,
    };
    draw_price(ui, body, k, p.price_right, p.line1, price, price_color);
    if state == PerkState::Trainable && held < price {
        let short = format!("{} short", price - held);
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
            Some(cost_note("Costs", training::price(ch, def), ch.currency)),
        ),
        PerkState::Locked(level) => (
            (format!("Locked until level {level}"), FAINT),
            Some((format!("Costs {}", training::price(ch, def)), DIM_TEXT)),
        ),
        PerkState::Closed => (("You chose the other".to_string(), FAINT), None),
    };
    // A skill says so, and its key, by the state; and after what it does,
    // what it costs, waits and needs.
    let (detail, tags) = match def.skill {
        Some(skill) => {
            let facts = skill_facts(skill, skill_wait(skill, ch), false).join(", ");
            let detail = format!("{}   {facts}", def.description);
            (detail, vec![(key_tag(skill), GOLD), tag])
        }
        None => (def.description.to_string(), vec![tag]),
    };
    let text = (def.name.to_string(), name_color, detail, tags);
    (text, note)
}

/// What the status bars say of a skill's key: "Skill, key Z".
pub(crate) fn key_tag(skill: Skill) -> String {
    format!("{SKILL_TAG}, key {}", KEY_NAMES[skill.def().slot])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{inventory_ui as inv, items::Class, shop_ui::price_width};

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
                rules: &[],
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
        if result.is_ok() && training::rival(ch.class, i).is_some() {
            // One of a pick is asked about first, and nothing is done yet.
            let before = ch.clone();
            let asked = s.update(ch, &press(|i| i.activate = true), 0.016);
            assert_eq!(asked, TrainerOutcome::default());
            training::refresh(ch);
            assert_eq!(ch.currency, before.currency);
            assert_eq!(s.asking, Some(i));
        }
        let out = s.update(ch, &press(|i| i.activate = true), TIME_TO_READ);
        assert_eq!(*ch, want);
        match result {
            Ok(()) => {
                let def = training::catalogue(ch.class)[i];
                assert_eq!(
                    out,
                    TrainerOutcome {
                        close: false,
                        spent: training::price(ch, &def),
                        trained: true,
                        heard: None,
                    }
                );
                let said = format!("Learned {} for {}", def.name, training::price(ch, &def));
                assert_eq!(s.message(), Some(said.as_str()));
            }
            Err(e) => {
                let refused = TrainerOutcome {
                    heard: Some(refused_cue()),
                    ..TrainerOutcome::default()
                };
                assert_eq!(out, refused);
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
    fn at_its_least_size_nothing_lies_on_anything() {
        for size in [LEAST, (640, 400), (1024, 576), (1280, 720)] {
            assert_eq!(fitted(size, LEAST), (size, 1.0));
        }
        let l = TrainerLayout::new(LEAST.0, LEAST.1);
        let f = &l.frame;
        assert_eq!(l.list.visible(), 2);
        assert!(f.portrait.right() < f.purse.x && f.purse.right() < f.close.x);
        assert!(f.panel.encloses(&f.hints_rect(TRAINER_HINTS_SHORT)));
        assert!(l.list.up.bottom() < l.list.down.y);
        for r in &l.list.rows {
            assert!(l.list.plate.encloses(r));
        }
        let p = l.row(l.list.rows[0]);
        let (lo, hi) = derived::COOLDOWN_RANGE;
        for def in Class::ALL.into_iter().flat_map(training::catalogue) {
            let Some(skill) = def.skill else { continue };
            for wait in [lo, 1.0, hi].map(|t| skill.def().cooldown * t) {
                let parts = skill_row(&l, &p, def, skill, wait, PerkState::Trainable);
                for (i, a) in parts.iter().enumerate() {
                    assert!(!a.text.is_empty(), "{}: {a:?}", def.name);
                    assert!(a.rect.x >= p.text_x, "{}: {a:?}", def.name);
                    assert!(a.rect.right() <= p.text_right, "{}: {a:?}", def.name);
                    for b in &parts[i + 1..] {
                        assert!(!a.rect.overlaps(&b.rect), "{}: {a:?} {b:?}", def.name);
                    }
                }
            }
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
    fn a_skill_s_row_says_what_it_needs_before_paying() {
        let (lo, hi) = derived::COOLDOWN_RANGE;
        for (w, h) in SIZES {
            let l = TrainerLayout::new(w, h);
            let k = l.frame.k();
            let r = l.list.rows[0];
            let p = l.row(r);
            let full_size = l.frame.size == Vec2::new(1280.0, 720.0);
            let mut skills = 0;
            for class in Class::ALL {
                for def in training::catalogue(class) {
                    let Some(skill) = def.skill else {
                        continue;
                    };
                    skills += 1;
                    let own = skill.def();
                    for wait in [own.cooldown * lo, own.cooldown, own.cooldown * hi, 7.5] {
                        let states = [
                            PerkState::Trained,
                            PerkState::Trainable,
                            PerkState::Locked(def.level),
                        ];
                        for state in states {
                            let parts = skill_row(&l, &p, def, skill, wait, state);
                            let what = format!("{} at {w}x{h}, {wait} s", def.name);
                            let of = |part: Part| -> Vec<&Placed> {
                                parts.iter().filter(|q| q.what == part).collect()
                            };
                            // Its name, the tag and its key, whole, once each.
                            let one = |part: Part| {
                                let found = of(part);
                                assert_eq!(found.len(), 1, "{what}: {part:?}");
                                found[0].text.clone()
                            };
                            assert_eq!(one(Part::Name), def.name, "{what}");
                            assert_eq!(one(Part::Tag), SKILL_TAG, "{what}");
                            assert_eq!(one(Part::Key), KEY_NAMES[own.slot], "{what}");
                            // What it costs, waits and needs, whole: in
                            // full, or at the least the short way.
                            let facts: Vec<String> =
                                of(Part::Fact).iter().map(|q| q.text.clone()).collect();
                            let full = skill_facts(skill, wait, false);
                            let short = skill_facts(skill, wait, true);
                            assert!(facts == full || facts == short, "{what}: {facts:?}");
                            assert_eq!(facts[0], cost_text(own.cost));
                            assert!(facts[1].starts_with(&format!("{} s", seconds_text(wait))));
                            let needs = format!("needs {}", own.needs.words());
                            let said = facts.contains(&needs);
                            assert_eq!(said, own.needs != Needs::Nothing, "{what}");
                            // Each piece in the row's room for words, whole
                            // in its rect, clear of the others.
                            for (n, q) in parts.iter().enumerate() {
                                let b = q.rect;
                                assert!(b.x >= p.text_x && b.right() <= p.text_right, "{what}");
                                assert!(b.y >= r.y && b.bottom() <= r.bottom(), "{what}");
                                let ink = q.lettering.width(&q.text);
                                match q.edge {
                                    Some(_) => {
                                        assert_eq!(b.w, ink + 2.0 * BOX_PAD_X * k);
                                        assert!(b.h >= q.lettering.height() + 2.0 * k);
                                    }
                                    None => assert_eq!(b.w, ink, "{what}"),
                                }
                                if q.what != Part::Description {
                                    assert!(!q.text.ends_with(".."), "{what}: {:?}", q.text);
                                }
                                for o in &parts[n + 1..] {
                                    let (a, c) = (&q.text, &o.text);
                                    assert!(!b.overlaps(&o.rect), "{what}: {a:?} on {c:?}");
                                }
                            }
                            // At the design size and up, all of it in full:
                            // the facts by the name, what it does under it.
                            if full_size {
                                assert_eq!(facts, full, "{what}");
                                assert!(of(Part::Fact).iter().all(|q| q.rect.y < p.line2));
                                assert_eq!(one(Part::Description), def.description);
                            }
                        }
                    }
                }
            }
            assert_eq!(skills, crate::skills::Skill::ALL.len());
        }
    }

    #[test]
    fn a_skill_s_facts_are_its_own_and_the_character_s() {
        assert_eq!(
            skill_facts(Skill::Whirl, 8.0, false),
            ["30 stamina", "8 s cooldown", "needs a melee weapon"]
        );
        assert_eq!(
            skill_facts(Skill::Whirl, 8.0, true),
            ["30 stamina", "8 s", "needs a melee weapon"]
        );
        // Nothing said of what is in hand when anything will do.
        assert_eq!(
            skill_facts(Skill::WarCry, 20.0, false),
            ["20 stamina", "20 s cooldown"]
        );
        assert_eq!(skill_facts(Skill::Volley, 8.0, false)[2], "needs a bow");
        assert_eq!(
            skill_facts(Skill::Nova, 10.0, false),
            ["20 mana", "10 s cooldown", "needs a staff or a wand"]
        );
        assert_eq!(
            skill_facts(Skill::Blink, 6.0, false),
            ["14 mana", "6 s cooldown"]
        );
        for (seconds, said) in [
            (8.0, "8"),
            (7.5, "7.5"),
            (7.7, "7.5"),
            (7.8, "8"),
            (4.8, "5"),
            (12.5, "12.5"),
            (25.0, "25"),
            (0.0, "0"),
        ] {
            assert_eq!(seconds_text(seconds), said, "{seconds}");
        }

        // The wait is this character's: Wisdom shortens it.
        let mut ch = Character::new("Tester", Class::Mage);
        let nova = Skill::Nova.def().cooldown;
        assert_eq!(skill_wait(Skill::Nova, &ch), nova * derived::cooldown(&ch));
        let before = skill_wait(Skill::Nova, &ch);
        let wis = crate::items::Attribute::Wisdom;
        ch.base.set(wis, ch.base.get(wis) + 20);
        assert!(skill_wait(Skill::Nova, &ch) < before);

        // The status bar says it is a skill, its key, and all of it.
        let defs = training::catalogue(Class::Mage);
        for (i, def) in defs.iter().enumerate() {
            let ((title, _, detail, tags), _) = status(&ch, defs, i);
            assert_eq!(title, def.name);
            assert!(detail.starts_with(def.description));
            match def.skill {
                Some(skill) => {
                    let key = KEY_NAMES[skill.def().slot];
                    assert_eq!(tags[0].0, format!("Skill, key {key}"));
                    let facts = skill_facts(skill, skill_wait(skill, &ch), false);
                    assert!(detail.ends_with(&facts.join(", ")), "{detail}");
                    assert_eq!(tags.len(), 2);
                }
                None => assert_eq!((detail.as_str(), tags.len()), (def.description, 1)),
            }
        }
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
                ch.currency = training::price(&ch, def);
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
    fn one_of_a_pick_is_asked_about_and_moving_off_it_forgets() {
        let class = Class::Mage;
        let defs = training::catalogue(class);
        let first = defs.iter().position(|d| d.level == 11).unwrap();
        let ready = || {
            let mut ch = Character::new("Tester", class);
            (ch.level, ch.currency) = (11, 100_000);
            let mut s = TrainerScreen::new();
            s.selected = first;
            s.update(&mut ch, &press(|i| i.activate = true), 0.016);
            assert_eq!(s.asking, Some(first));
            assert_eq!(ch.perks[first].state, PerkState::Trainable);
            (ch, s)
        };
        let row = |s: &TrainerScreen, i| {
            let l = TrainerLayout::new(1280, 720);
            l.list.row(s.scroll, i).unwrap().center()
        };
        // The keys, the mouse, another click and coming back all forget it.
        let (mut ch, mut s) = ready();
        s.update(&mut ch, &press(|i| i.down = true), 0.016);
        s.update(&mut ch, &press(|i| i.up = true), 0.016);
        assert_eq!((s.asking, s.selected()), (None, first));
        let (mut ch, mut s) = ready();
        let away = row(&s, first - 1);
        s.update(&mut ch, &press(|i| i.cursor = Some(away)), 0.016);
        assert_eq!(s.asking, None);
        let (mut ch, mut s) = ready();
        let on = row(&s, first);
        s.update(&mut ch, &press(|i| i.cursor = Some(on)), 0.016);
        assert_eq!(s.asking, Some(first));
        s.update(&mut ch, &press(|i| i.cursor = Some(Vec2::ONE)), 0.016);
        assert_eq!(s.asking, None);
        let (mut ch, mut s) = ready();
        s.opened();
        assert!(
            !s.update(&mut ch, &press(|i| i.activate = true), 0.016)
                .trained
        );
        // Asked for again at once, as by a double click, nothing is learned
        // and the question stands.
        let (mut ch, mut s) = ready();
        for button in [
            press(|i| i.activate = true),
            press(|i| i.right_click = true),
        ] {
            let input = ScreenInput {
                cursor: Some(row(&s, first)),
                ..button
            };
            assert!(!s.update(&mut ch, &input, 0.1).trained);
            assert_eq!(s.asking, Some(first));
        }
        // Asked for again it is learned, and the other closed for good.
        let (mut ch, mut s) = ready();
        let out = s.update(&mut ch, &press(|i| i.activate = true), TIME_TO_READ);
        assert!(out.trained);
        assert_eq!(ch.perks[first].state, PerkState::Trained);
        assert_eq!(ch.perks[first + 1].state, PerkState::Closed);
        s.selected = first + 1;
        assert!(
            !s.update(&mut ch, &press(|i| i.activate = true), 0.016)
                .trained
        );
        assert_eq!(s.asking, None);
        // A perk everyone learns is not asked about.
        assert!(pick_question(&ch, defs, 0).is_none());
    }

    #[test]
    fn a_pick_s_rows_are_a_pair_and_what_is_asked_of_them_fits() {
        for class in Class::ALL {
            let defs = training::catalogue(class);
            let ch = Character::new("Tester", class);
            for i in 0..defs.len() {
                let rival = training::rival(class, i);
                assert_eq!(is_picked(defs, i), rival.is_some(), "{class:?} {i}");
                assert_eq!(is_second(defs, i), rival.is_some_and(|r| r < i));
            }
            for (w, h) in SIZES {
                let l = TrainerLayout::new(w, h);
                let f = &l.frame;
                let room = f.status.w - 24.0 * f.k();
                for i in 0..defs.len() {
                    let Some((question, closes)) = pick_question(&ch, defs, i) else {
                        continue;
                    };
                    assert!(f.body().width(&question) <= room, "{w}x{h}: {question}");
                    assert!(f.body().width(&closes) <= room, "{w}x{h}: {closes}");
                }
                assert!(f.label().width("Pick one") <= STATE_COL * f.k());
                // The "or" lies between the words of the one row and the
                // other's, in the column of their levels.
                let (a, b) = (l.list.rows[0], l.list.rows[1]);
                let or = or_rect(&l, a);
                let level = |r: Rect| l.row(r).line1;
                assert!(or.y >= level(a) + f.body().height(), "{w}x{h}");
                assert!(or.bottom() <= level(b), "{w}x{h}");
                assert!(or.x > a.x && or.right() < a.right(), "{w}x{h}");
            }
        }
    }

    #[test]
    fn the_status_bar_has_the_whole_of_what_every_entry_does() {
        for (w, h) in SIZES {
            let f = TrainerLayout::new(w, h).frame;
            let room = f.status.w - 24.0 * f.k();
            for class in Class::ALL {
                let defs = training::catalogue(class);
                let mut ch = Character::new("Tester", class);
                // Out of reach, ready with too little to pay, and learned:
                // each has another note beside it.
                for level in [1, 20] {
                    ch.level = level;
                    training::refresh(&mut ch);
                    for i in 0..defs.len() {
                        let ((_, _, detail, _), note) = status(&ch, defs, i);
                        let note = note.map(|(note, _)| note);
                        let (_, lt, lines) =
                            inv::status_detail(&f.kit, room, &detail, note.as_deref());
                        let whole: Vec<&str> = detail.split_whitespace().collect();
                        let said = lines.join(" ");
                        let said: Vec<&str> = said.split_whitespace().collect();
                        assert_eq!(said, whole, "{class:?} {} at {w}x{h}", defs[i].name);
                        // Under the title and inside of the plate.
                        let two = lt.height() + 11.0 * f.k();
                        let top = f.status.y + 27.0 * f.k();
                        assert!(lines.len() < 2 || top + two <= f.status.bottom());
                    }
                }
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
                    ch.currency = training::price(&ch, def);
                    let mut s = TrainerScreen::new();
                    train_and_check(&mut s, &mut ch, i);
                    let said = TrainError::Locked(def.level).message();
                    assert_eq!(s.message(), Some(said.as_str()));
                }
                // A coin short.
                if def.price > 0 {
                    let mut ch = Character::new("Tester", class);
                    ch.level = def.level;
                    ch.currency = training::price(&ch, def) - 1;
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
    fn the_wheel_scrolls_the_list_under_the_mouse() {
        let l = TrainerLayout::new(1280, 720);
        let len = long_catalogue().len();
        let mut ch = Character::new("Tester", Class::Mage);
        let mut s = TrainerScreen::new();
        let row = l.list.rows[1].center();
        let mut turn = |s: &mut TrainerScreen, notches: f32| {
            let input = press(|i| {
                i.cursor = Some(row);
                i.wheel = notches;
            });
            s.update_len(&mut ch, len, &input, 0.016);
        };
        turn(&mut s, 0.0);
        s.asking = Some(1);
        turn(&mut s, -1.0);
        assert_eq!((s.scroll(), s.selected()), (3, 0), "the selection stays");
        assert_eq!(s.status_target(), 4, "what is under it now");
        assert_eq!(s.asking, None, "turned off what was asked about");
        turn(&mut s, -100.0);
        assert_eq!(s.scroll(), len - l.list.visible());
        turn(&mut s, 100.0);
        assert_eq!(s.scroll(), 0);
    }

    #[test]
    fn the_mouse_picks_then_trains() {
        let small = [LEAST, (640, 200), (300, 900)];
        let sizes = [(1280, 720), (2560, 1440), (800, 600)];
        for (w, h) in sizes.into_iter().chain(small) {
            let class = Class::Ranger;
            let defs = training::catalogue(class);
            let mut ch = Character::new("Tester", class);
            ch.level = defs.iter().map(|d| d.level).max().unwrap();
            ch.currency = defs.iter().map(|d| training::price(&ch, d)).sum();
            let mut s = TrainerScreen::new();
            // All that is drawn where there is the room for it is drawn.
            let drawn = |(w, h)| {
                let mut ui = Ui::new(w, h);
                s.draw(&mut ui, &ch);
                ui.quad_count()
            };
            let (laid, k) = fitted((w, h), LEAST);
            assert_eq!(drawn(laid), drawn((w, h)), "{w}x{h}");
            let l = TrainerLayout::new(laid.0, laid.1);
            let on = |r: Rect| r.center() * k;
            let last = defs.len().min(l.list.visible()) - 1;
            let row = on(l.list.rows[last]);
            // Hovering describes, without choosing.
            s.update(&mut ch, &press(|i| i.cursor = Some(row)), 0.016);
            assert_eq!((s.status_target(), s.selected()), (last, 0));
            // A click chooses; a second trains.
            let out = s.update(&mut ch, &click(row, true), 0.016);
            assert_eq!((s.selected(), out.trained), (last, false));
            // (Of a pick, a second asks and a third does.)
            if is_picked(defs, last) {
                let out = s.update(&mut ch, &click(row, true), 0.016);
                assert_eq!((s.asking, out.trained), (Some(last), false), "{w}x{h}");
            }
            let out = s.update(&mut ch, &click(row, true), TIME_TO_READ);
            assert!(
                out.trained && out.spent == training::price(&ch, &defs[last]),
                "{w}x{h}"
            );
            // A right click trains at once.
            let row = on(l.list.rows[0]);
            let out = s.update(&mut ch, &click(row, false), 0.016);
            assert_eq!(out.spent, training::price(&ch, &defs[0]));
            assert_eq!(ch.perks[0].state, PerkState::Trained);
            // The buttons page the list, where there is more of it.
            s.update(&mut ch, &click(on(l.list.down), true), 0.016);
            assert_eq!(s.scroll() > 0, l.list.visible() < defs.len(), "{w}x{h}");
            s.update(&mut ch, &click(on(l.list.up), true), 0.016);
            assert_eq!(s.scroll(), 0, "{w}x{h}");
            // The close button and the keys close.
            let close = on(l.frame.close);
            assert!(s.update(&mut ch, &click(close, true), 0.016).close);
            assert!(s.update(&mut ch, &press(|i| i.close = true), 0.016).close);
        }
    }

    #[test]
    fn a_first_click_only_selects_whatever_was_selected_before() {
        let mut ch = Character::new("Tester", Class::Ranger);
        let def = &training::catalogue(ch.class)[0];
        (ch.level, ch.currency) = (def.level, def.price);
        let mut s = TrainerScreen::new();
        let row = TrainerLayout::new(1280, 720).list.rows[0].center();
        // The first entry is selected as the screen opens.
        assert!(!s.update(&mut ch, &click(row, true), 0.016).trained);
        // Nor does a click from the visit before count.
        s.opened();
        assert!(!s.update(&mut ch, &click(row, true), 0.016).trained);
        assert!(s.update(&mut ch, &click(row, true), 0.016).trained);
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
        assert!(!out.trained && out.spent == 0 && out.heard == Some(refused_cue()));
        assert_eq!(ch, before);
        assert_eq!(s.message(), Some(TrainError::Nothing.message().as_str()));
    }

    #[test]
    fn the_status_bar_and_notes_say_where_each_entry_stands() {
        let defs = long_catalogue();
        let mut ch = Character::new("Tester", Class::Barbarian);
        // One the trainer asks the whole price of.
        ch.race = crate::races::Race::Orc;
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
