//! The class screen: what to be, chosen at the start of a run once the race
//! is ([`crate::race_ui`], spec 4.6).
//!
//! The game puts it up over the town before a new character sets out, and
//! hands it each tick ([`ClassScreen::update`]) until it answers with a
//! [`ClassChoice`].
//!
//! Down the left every class there is, by emblem and name, the one picked
//! framed in brass. Beside them one page, all of it about that class: its
//! emblem, name and what it is known for, with its starting health and mana;
//! its six attributes as bars, the two it leans on picked out, all of it as
//! one of the race picked has it; what it sets out with, and the perks it can
//! learn first; its two skills, each with its key and what it does; its
//! traits side by side, no trait or one of its own, with what the one picked
//! gives and costs; and its passive if it has one, with the weapons to
//! specialise in beside it for a class that picks one
//! ([`traits::specialties`]). Every part has the same place on every class's
//! page, so that going through them compares them. Under it all the
//! permadeath switch, on until the player turns it off, with what it means
//! beside it, and Begin; and over it the way back, and the coin the last
//! character to die passed on, if any.
//!
//! Up and Down go from class to class, stopping at the ends; a number key
//! picks one directly; Left and Right step through its traits, stopping at
//! the ends; Space takes the next of the weapons it may specialise in, round
//! and round; P turns permadeath off and on, for whichever class sets out,
//! but for the daily dungeon, which has it on for good;
//! Escape goes back to the races. The mouse only lights what it passes over;
//! a click on a class, a trait, a weapon or the switch picks it. Nothing
//! starts but the Begin plate and Enter, as the class picked with its trait
//! and its weapon. Each class keeps its own while the screen is up.
//!
//! What must be read is in the body lettering, and only notes are in the
//! small. It is laid out at the design size alone, and in a smaller window
//! shrunk to fit.
//!
//! Drawn in the house style of the other screens: aged boards in an iron
//! frame, leather plates, a brass frame round the class picked. Input
//! handling is pure ([`ClassScreen::handle`] over a [`ClassInput`]) so it is
//! tested without a window.

use std::cell::Cell;

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2, ui::fitted};

use crate::{
    hud::{self, Lettering},
    inventory_icons::{self as icons, Icon, Style},
    inventory_ui::{
        self as inv, BLOOD, BLOOD_BRIGHT, BONE, BRONZE, BRONZE_DK, CELL_EDGE, DIM_TEXT, FAINT,
        GOLD, GOOD, Rect, SELECT, SHEEN, board_panel, leather_plate, rarity_color, wrap_text,
    },
    items::{
        Attribute, Attributes, Character, Class, Consumable, OffHandKind, Rarity, Slot, WeaponKind,
    },
    races::Race,
    shop_ui::{draw_hover, draw_selection},
    sigils,
    skills::{KEY_NAMES, SLOTS},
    trainer_ui::{skill_facts, skill_wait},
    training::{self, PerkDef},
    traits::{self, Trait},
    trim,
};

/// What the player decided on the class screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassChoice {
    /// Start a run as this class.
    Picked(Class),
    /// Go back to the race screen.
    Back,
}

/// What the screen is told of the run about to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClassInfo {
    /// Coin the last character to die passed on, which the new one starts
    /// with. 0 if none.
    pub carried: u64,
    /// The race picked for the new one, whose attributes count.
    pub race: Race,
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

/// What the class sets out with, `weapon` in hand, in words: "Axe, chest
/// piece, 2 health potions, torch".
pub fn kit_line(class: Class, weapon: WeaponKind) -> String {
    let (health, mana) = starting_potions(class);
    let mut line = format!("{}, chest piece, {health} health potions", weapon.name());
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
/// them: `weapon`, the chest piece, the potions, then the torch.
fn kit_icons(class: Class, weapon: WeaponKind) -> Vec<Icon> {
    let (health, mana) = starting_potions(class);
    let mut out = vec![Icon::Weapon(weapon), Icon::Armour(Slot::Chest)];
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

/// A fresh character of `class` and `race`: where the starting health and
/// mana come from.
fn fresh(class: Class, race: Race) -> Character {
    Character {
        race,
        ..Character::new("", class)
    }
}

/// The attributes one of `class` and `race` starts with.
fn starting_attributes(class: Class, race: Race) -> Attributes {
    class.base_attributes().plus(race.def().attributes)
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

/// The perks everyone of the class can learn, those before the picks.
fn early_perks(class: Class) -> impl Iterator<Item = &'static PerkDef> {
    training::catalogue(class)
        .iter()
        .filter(|d| d.skill.is_none() && d.level < training::PICK_LEVELS[0])
}

/// What teaches `class` the skill on key `slot`.
fn skill_def(class: Class, slot: usize) -> Option<&'static PerkDef> {
    training::catalogue(class)
        .iter()
        .find(|d| d.skill.is_some_and(|s| s.def().slot == slot))
}

/// The notes on the skill `def` teaches a new character `ch`: when it can be
/// learned, what it costs, how long it waits and what it needs in hand.
fn skill_note(def: &PerkDef, ch: &Character) -> String {
    let facts = def
        .skill
        .map(|s| skill_facts(s, skill_wait(s, ch), false))
        .unwrap_or_default();
    format!("Level {}{GAP_WORDS}{}", def.level, facts.join(GAP_WORDS))
}

/// The most of any one attribute that anyone starts with, of any class and
/// race: a full bar.
fn most_attribute() -> i32 {
    let of = |c: Class| Race::ALL.map(|r| starting_attributes(c, r).0);
    let all = Class::ALL.into_iter().flat_map(of).flatten();
    all.max().unwrap_or(1)
}

/// The words when the last character passed coin on.
pub fn carried_line(carried: u64) -> String {
    format!("{carried} coin passed on by the last character")
}

/// The key hints: the weapon's key only if the class picked has a weapon to
/// pick (`weapon`), and the switch's only if it is not the daily dungeon's.
pub fn hint_line(weapon: bool, daily: bool) -> String {
    let classes = format!("Up/Down or 1-{} class", CLASSES.min(PICK_KEYS.len()));
    let hints = [
        (true, "Esc back"),
        (true, classes.as_str()),
        (true, "Left/Right trait"),
        (weapon, "Space weapon"),
        (!daily, "P permadeath"),
        (true, "Enter begin"),
    ];
    let shown: Vec<&str> = hints.iter().filter(|h| h.0).map(|h| h.1).collect();
    shown.join(GAP_WORDS)
}

/// The words on the permadeath switch, by whether it is on.
const PERMADEATH: &str = "Permadeath";
const fn switch_word(on: bool) -> &'static str {
    if on { "On" } else { "Off" }
}

/// What the permadeath switch means as it stands, in two lines: `daily` for
/// the daily dungeon, which has it on for good.
pub const fn permadeath_lines(on: bool, daily: bool) -> [&'static str; 2] {
    if daily {
        [
            "Death is always the end in the daily dungeon.",
            "No coin is passed on, to you or from you.",
        ]
    } else if on {
        ["Death is the end.", "The character is gone for good."]
    } else {
        [
            "Death is not the end. You wake in town",
            "with what you carried, your coin lost.",
        ]
    }
}

/// The screen's heading.
pub const HEADING: &str = "Choose a class";
/// The words on the plate that starts and on the one that goes back.
const BEGIN: &str = "Begin";
const BACK: &str = "Back";
/// The headings of the page's parts.
const KIT_HEAD: &str = "Sets out with";
const LEARN_HEAD: &str = "Perks";
const SKILLS_HEAD: &str = "Skills";
const WEAPON_HEAD: &str = "Specialty";
const TRAIT_HEAD: &str = "Trait";
const PASSIVE_HEAD: &str = "Passive";
/// What follows the perks everyone of the class learns. The levels are
/// [`training::PICK_LEVELS`].
const PICK_NOTE: &str = "then one of two at 11, 14, 17 and 20";
/// The trait that is none, and what the page says of that pick.
const NO_TRAIT: &str = "No trait";
const NO_TRAIT_LINE: &str = "The class as it comes: nothing gained, nothing given up.";
/// Between two notes on one line.
pub(crate) const GAP_WORDS: &str = "   ";

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// How many classes there are to pick from.
const CLASSES: usize = Class::ALL.len();

/// The design is 1280 x 720, grown by a whole number on bigger screens. In
/// a smaller window it is all shrunk to fit.
pub(crate) const DESIGN_W: f32 = inv::DESIGN_W as f32;
const DESIGN_H: f32 = inv::DESIGN_H as f32;
pub(crate) const LEAST: (u32, u32) = (inv::DESIGN_W, inv::DESIGN_H);
/// The panel's margin from the design's edges, and the content's.
const MARGIN_X: f32 = 16.0;
const MARGIN_Y: f32 = 12.0;
pub(crate) const SIDE: f32 = 32.0;
/// The heading, the rule under it, and the Back plate at its left.
const HEADING_Y: f32 = 21.0;
const RULE_Y: f32 = 46.0;
const BACK_W: f32 = 88.0;
const BACK_H: f32 = 24.0;
const BACK_Y: f32 = 19.0;
/// Between the coin passed on and its words.
const COIN_AIR: f32 = 6.0;
/// The list of classes and the page beside it: their top and height, how
/// wide the list is and the room between them. The switch at the foot is as
/// wide as the list.
pub(crate) const CONTENT_Y: f32 = 56.0;
pub(crate) const CONTENT_H: f32 = 568.0;
const LIST_W: f32 = 230.0;
const PAGE_X: f32 = SIDE + LIST_W + 12.0;
const PAGE_W: f32 = DESIGN_W - SIDE - PAGE_X;
/// Between two classes on the list, the emblem's size in a row, and how far
/// in it and the name stand.
pub(crate) const ROW_GAP: f32 = 8.0;
pub(crate) const ROW_EMBLEM: f32 = 32.0;
const ROW_EMBLEM_X: f32 = 10.0;
const ROW_NAME_X: f32 = 50.0;
/// The page's words: their left and how wide they may run.
const TEXT_X: f32 = PAGE_X + 16.0;
const TEXT_W: f32 = PAGE_W - 32.0;
/// From one line of the body lettering to the next.
pub(crate) const PITCH: f32 = 20.0;
/// The tops of the page's parts: who it is, what it starts with, its skills,
/// its trait and its passive. The same for every class: each has the room
/// that the class with the most to say there needs.
pub(crate) const WHO_Y: f32 = 64.0;
const START_Y: f32 = 138.0;
const SKILLS_Y: f32 = 280.0;
const TRAIT_Y: f32 = 438.0;
const PASSIVE_Y: f32 = 546.0;
/// The thin rules between them.
const RULES: [f32; 4] = [130.0, 272.0, 430.0, 538.0];
/// Who it is: the emblem, and health and mana at the right.
pub(crate) const EMBLEM: f32 = 56.0;
const VITAL_W: f32 = 184.0;
const VITAL_H: f32 = 27.0;
/// The attributes: a line each, a bar between the word and the number.
const ATTRIBUTE_PITCH: f32 = 22.0;
const ATTRIBUTES_W: f32 = 300.0;
const BAR_X: f32 = 52.0;
const BAR_W: f32 = 200.0;
const BAR_H: f32 = 12.0;
/// The kit and the perks, right of them: the kit's cells, its words beside
/// those, and the perks two to a line.
const KIT_X: f32 = TEXT_X + ATTRIBUTES_W + 40.0;
const KIT_CELL: f32 = 28.0;
const KIT_GAP: f32 = 4.0;
const PERKS_Y: f32 = START_Y + 72.0;
const PERK_W: f32 = 296.0;
const PERK_NAME_X: f32 = 46.0;
/// Under a part's heading.
pub(crate) const HEAD_H: f32 = 15.0;
/// A skill: its place, its picture's well, and its words right of that; and
/// the box its key is in.
const SKILL_H: f32 = 70.0;
const SKILL_WELL: f32 = 50.0;
const SKILL_TEXT_X: f32 = TEXT_X + SKILL_WELL + 14.0;
const KEY_SIDE: f32 = 20.0;
/// The traits: a plate for each, after the heading, and inside it the room
/// at either end and the square that is filled on the one picked.
const TRAITS_X: f32 = TEXT_X + 60.0;
const TRAIT_H: f32 = 28.0;
const TRAIT_GAP: f32 = 8.0;
const TRAIT_PAD: f32 = 12.0;
const MARK: f32 = 10.0;
const MARK_AIR: f32 = 8.0;
/// The passive's name, after its heading.
const PASSIVE_NAME_X: f32 = TEXT_X + 72.0;
/// The weapons to specialise in, at the right of the passive.
const WEAPONS_MAX: usize = 6;
const WEAPON_CELL: f32 = 38.0;
const WEAPON_GAP: f32 = 4.0;
const WEAPONS_W: f32 = WEAPONS_MAX as f32 * (WEAPON_CELL + WEAPON_GAP) - WEAPON_GAP;
const WEAPONS_X: f32 = TEXT_X + TEXT_W - WEAPONS_W;
/// The foot: the permadeath switch and the Begin plate.
pub(crate) const FOOT_Y: f32 = 635.0;
pub(crate) const FOOT_H: f32 = 40.0;
const BEGIN_W: f32 = 220.0;
/// The hints up from the design's bottom, with room under them for word of
/// a newer release ([`crate::menu`]).
const HINTS_UP: f32 = 41.0;

/// Where everything on the class screen goes, for one screen size.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassLayout {
    /// Whole-number pixel scale of the design.
    pub scale: u32,
    /// Screen position of the design's top-left corner.
    pub origin: Vec2,
    pub panel: Rect,
    /// The Back plate.
    pub back: Rect,
    /// Every class on the list, in the order of [`Class::ALL`].
    pub classes: Vec<Rect>,
    /// The page on the class picked.
    pub page: Rect,
    /// The permadeath switch: the same plate whichever way it is set.
    pub permadeath: Rect,
    /// The plate that starts.
    pub begin: Rect,
}

/// What the mouse is over on the class screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassHit {
    /// A class on the list, by index into [`Class::ALL`].
    Class(usize),
    /// A trait of the class picked, by index into [`trait_choices`].
    Trait(usize),
    /// One of the weapons the class picked may specialise in.
    Weapon(usize),
    Permadeath,
    Begin,
    Back,
}

impl ClassLayout {
    /// For a `w` x `h` screen, no smaller than [`LEAST`].
    pub fn new(w: u32, h: u32) -> Self {
        let scale = hud::scale_for(w, h);
        let k = scale as f32;
        let origin = Vec2::new(
            ((w as f32 - DESIGN_W * k) / 2.0).floor(),
            ((h as f32 - DESIGN_H * k) / 2.0).floor(),
        );
        let mut l = Self {
            scale,
            origin,
            panel: Rect::ZERO,
            back: Rect::ZERO,
            classes: Vec::new(),
            page: Rect::ZERO,
            permadeath: Rect::ZERO,
            begin: Rect::ZERO,
        };
        let (dw, dh) = (DESIGN_W, DESIGN_H);
        l.panel = l.d(MARGIN_X, MARGIN_Y, dw - 2.0 * MARGIN_X, dh - 2.0 * MARGIN_Y);
        l.back = l.d(SIDE, BACK_Y, BACK_W, BACK_H);
        l.classes = l.list(CLASSES);
        l.page = l.d(PAGE_X, CONTENT_Y, PAGE_W, CONTENT_H);
        l.permadeath = l.d(SIDE, FOOT_Y, LIST_W, FOOT_H);
        l.begin = l.d(dw - SIDE - BEGIN_W, FOOT_Y, BEGIN_W, FOOT_H);
        l
    }

    /// The list for `len` classes, all of it in view.
    fn list(&self, len: usize) -> Vec<Rect> {
        let n = len as f32;
        let h = ((CONTENT_H - (n - 1.0) * ROW_GAP) / n).floor();
        (0..len)
            .map(|i| self.d(SIDE, CONTENT_Y + i as f32 * (h + ROW_GAP), LIST_W, h))
            .collect()
    }

    /// A rectangle given at the design size, on screen.
    pub fn d(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let k = self.k();
        let at = self.p(x, y);
        Rect::new(at.x, at.y, w * k, h * k)
    }

    /// A point given at the design size, on screen.
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        self.origin + Vec2::new(x, y) * self.k()
    }

    /// The pixel scale as a float.
    pub fn k(&self) -> f32 {
        self.scale as f32
    }

    /// The heading and the class's name: the HUD's arrival banner.
    pub(crate) fn title(&self) -> Lettering {
        Lettering::title(self.scale)
    }

    /// Whatever the player must read: twice the font.
    pub(crate) fn body(&self) -> Lettering {
        Lettering::plain(2 * self.scale)
    }

    /// Notes, part headings and hints: the HUD's labels.
    pub(crate) fn label(&self) -> Lettering {
        Lettering::label(self.scale)
    }

    /// Where the key hints line goes for `text`: centred along the bottom.
    pub fn hints_rect(&self, text: &str) -> Rect {
        let lt = self.label();
        let w = lt.width(text);
        let at = self.p(DESIGN_W / 2.0, DESIGN_H - HINTS_UP);
        Rect::new((at.x - w / 2.0).round(), at.y, w, lt.height())
    }

    /// Where a note goes at the right of the heading.
    pub(crate) fn note_rect(&self, text: &str) -> Rect {
        let lt = self.label();
        let (w, at) = (lt.width(text), self.p(DESIGN_W - SIDE, HEADING_Y + 5.0));
        Rect::new(at.x - w, at.y, w, lt.height())
    }

    /// Health and mana.
    fn vital(&self, n: usize) -> Rect {
        let x = TEXT_X + TEXT_W - VITAL_W;
        self.d(x, WHO_Y + n as f32 * (VITAL_H + 4.0), VITAL_W, VITAL_H)
    }

    /// The bar of the attribute at `n` ([`Attribute::index`]).
    fn bar(&self, n: usize) -> Rect {
        let y = START_Y + n as f32 * ATTRIBUTE_PITCH + 2.0;
        self.d(TEXT_X + BAR_X, y, BAR_W, BAR_H)
    }

    /// The `n`th of the kit's cells.
    fn kit_cell(&self, n: usize) -> Rect {
        let x = KIT_X + n as f32 * (KIT_CELL + KIT_GAP);
        self.d(x, START_Y + HEAD_H + 4.0, KIT_CELL, KIT_CELL)
    }

    /// The well with the picture of the skill on key `slot`.
    fn skill_well(&self, slot: usize) -> Rect {
        let y = SKILLS_Y + HEAD_H + slot as f32 * SKILL_H;
        self.d(TEXT_X, y, SKILL_WELL, SKILL_WELL)
    }

    /// The box with that skill's key, after its `name`.
    fn skill_key(&self, slot: usize, name: &str) -> Rect {
        let y = SKILLS_Y + HEAD_H + slot as f32 * SKILL_H - 3.0;
        let x = SKILL_TEXT_X + self.body().width(name) / self.k() + 10.0;
        self.d(x, y, KEY_SIDE, KEY_SIDE)
    }

    /// A plate for each of `class`'s [`trait_choices`], side by side.
    fn traits(&self, class: Class) -> Vec<Rect> {
        let mut x = TRAITS_X;
        let plate = |choice| {
            let words = self.body().width(choice_name(choice)) / self.k();
            let w = 2.0 * TRAIT_PAD + MARK + MARK_AIR + words;
            let r = self.d(x, TRAIT_Y, w, TRAIT_H);
            x += w + TRAIT_GAP;
            r
        };
        trait_choices(class).into_iter().map(plate).collect()
    }

    /// The `n`th of the weapons to specialise in.
    fn weapon_cell(&self, n: usize) -> Rect {
        let x = WEAPONS_X + n as f32 * (WEAPON_CELL + WEAPON_GAP);
        self.d(x, PASSIVE_Y + PITCH, WEAPON_CELL, WEAPON_CELL)
    }

    /// What is under `pos` with `class` picked and `pick` its trait (which
    /// weapons there are goes by it).
    fn hit(&self, pos: Vec2, class: Class, pick: Option<Trait>) -> Option<ClassHit> {
        let over = |r: &Rect| r.contains(pos);
        let weapons = traits::specialties(class, pick).len();
        if over(&self.back) {
            Some(ClassHit::Back)
        } else if over(&self.permadeath) {
            Some(ClassHit::Permadeath)
        } else if over(&self.begin) {
            Some(ClassHit::Begin)
        } else if let Some(i) = self.classes.iter().position(over) {
            Some(ClassHit::Class(i))
        } else if let Some(n) = self.traits(class).iter().position(over) {
            Some(ClassHit::Trait(n))
        } else {
            (0..weapons)
                .find(|&n| over(&self.weapon_cell(n)))
                .map(ClassHit::Weapon)
        }
    }

    /// Where what the mouse can be over is, with `class` picked.
    fn rect(&self, hit: ClassHit, class: Class) -> Rect {
        match hit {
            ClassHit::Class(i) => self.classes[i],
            ClassHit::Trait(n) => self.traits(class)[n],
            ClassHit::Weapon(n) => self.weapon_cell(n),
            ClassHit::Permadeath => self.permadeath,
            ClassHit::Begin => self.begin,
            ClassHit::Back => self.back,
        }
    }

    /// What this screen and the race screen before it have in common, drawn
    /// over whatever is there: the boards, the rule under the heading and
    /// the Back plate.
    pub(crate) fn draw_base(&self, ui: &mut Ui) {
        let k = self.k();
        ui.fade_to_black(inv::DIM);
        board_panel(ui, self.panel, k);
        let rule = self.d(SIDE, RULE_Y, DESIGN_W - 2.0 * SIDE, 2.0);
        ui.rect(rule.x, rule.y, rule.w, rule.h, BLOOD);
        leather_plate(ui, self.back, k);
    }

    /// The plate that leads on, with the mouse over it or not.
    pub(crate) fn draw_begin(&self, ui: &mut Ui, under: bool) {
        let r = self.begin;
        trim::button(ui, r, self.k(), true);
        if under {
            ui.rect(r.x, r.y, r.w, r.h, SELECT.with_alpha(0.2));
        }
    }

    /// The square at the left of `r` that says whether what stands there is
    /// `on`: filled if so, else its outline.
    fn draw_mark(&self, ui: &mut Ui, r: Rect, on: bool, color: Color) {
        let k = self.k();
        let m = MARK * k;
        let (x, y) = (r.x + TRAIT_PAD * k, (r.y + (r.h - m) / 2.0).round());
        if on {
            ui.rect(x, y, m, m, color);
        } else {
            ui.rect_outline(x, y, m, m, k, color);
        }
    }
}

/// A run of text placed on the screen: where, in what hand and colour.
#[derive(Debug, Clone)]
pub(crate) struct Piece {
    pub x: f32,
    pub y: f32,
    pub lt: Lettering,
    pub color: Color,
    pub text: String,
}

/// Draws `words`, those on the plate that leads on, `begin`, with a shadow.
pub(crate) fn draw_words(ui: &mut Ui, k: f32, words: &[Piece], begin: &str) {
    for p in words {
        if p.text == begin {
            p.lt.draw(ui, p.x + k, p.y + k, inv::SOOT, &p.text);
        }
        p.lt.draw(ui, p.x, p.y, p.color, &p.text);
    }
}

/// A screen's words as they are placed: all that it says, apart from the
/// boxes they stand in, so that tests can read the whole of it.
pub(crate) struct Words<'a> {
    pub l: &'a ClassLayout,
    pub out: Vec<Piece>,
}

impl Words<'_> {
    /// `text` with its top-left at (`x`, `y`) of the design.
    pub(crate) fn at(
        &mut self,
        x: f32,
        y: f32,
        lt: Lettering,
        color: Color,
        text: impl Into<String>,
    ) {
        let at = self.l.p(x, y);
        let text = text.into();
        self.out.push(Piece {
            x: at.x,
            y: at.y,
            lt,
            color,
            text,
        });
    }

    /// The same, ending at `right`.
    pub(crate) fn right(
        &mut self,
        right: f32,
        y: f32,
        lt: Lettering,
        color: Color,
        text: impl Into<String>,
    ) {
        let text = text.into();
        self.at(right - lt.width(&text) / self.l.k(), y, lt, color, text);
    }

    /// `text` in the middle of `r`, a rectangle on screen.
    pub(crate) fn centered(&mut self, r: Rect, lt: Lettering, color: Color, text: &str) {
        self.out.push(Piece {
            x: (r.center().x - lt.width(text) / 2.0).round(),
            y: (r.center().y - lt.height() / 2.0).round(),
            lt,
            color,
            text: text.to_string(),
        });
    }

    /// `text` in the body lettering broken into lines no wider than `w`, the
    /// first at (`x`, `y`) of the design. The top of the line after them.
    pub(crate) fn lines(&mut self, (x, y): (f32, f32), w: f32, color: Color, text: &str) -> f32 {
        let body = self.l.body();
        let lines = wrap_text(body, text, w * self.l.k(), usize::MAX);
        let mut y = y;
        for line in lines {
            self.at(x, y, body, color, line);
            y += PITCH;
        }
        y
    }

    /// The heading and the Back plate's word, lit if the mouse is on it.
    pub(crate) fn base(&mut self, heading: &str, back: bool) {
        let (l, title) = (self.l, self.l.title());
        let r = l.d(
            SIDE,
            HEADING_Y,
            DESIGN_W - 2.0 * SIDE,
            title.height() / l.k(),
        );
        self.centered(r, title, GOLD, heading);
        let color = if back { BONE } else { DIM_TEXT };
        self.centered(l.back, l.body(), color, BACK);
    }

    /// What the `n`th row `r` of the list at the left says: its `name`, and
    /// at the right the number key that picks it.
    pub(crate) fn row(&mut self, r: Rect, n: usize, name: &str, picked: bool, under: bool) {
        let (l, k) = (self.l, self.l.k());
        let (body, label) = (l.body(), l.label());
        let (color, number) = match (picked, under) {
            (true, _) => (BONE, DIM_TEXT),
            (_, true) => (BONE, FAINT),
            _ => (DIM_TEXT, FAINT),
        };
        let top = (r.y - l.origin.y) / k;
        let y = top + (r.h - body.height()) / 2.0 / k;
        self.at(SIDE + ROW_NAME_X, y.round(), body, color, name);
        let right = (r.right() - l.origin.x) / k - 7.0;
        self.right(right, top + 6.0, label, number, (n + 1).to_string());
    }
}

// ---------------------------------------------------------------------------
// Input and state
// ---------------------------------------------------------------------------

/// One tick's input for the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ClassInput {
    /// Up or W: the class above.
    pub up: bool,
    /// Down or S: the class below.
    pub down: bool,
    /// Left or A: the trait to the left, of the class picked.
    pub left: bool,
    /// Right or D: the trait to the right.
    pub right: bool,
    /// 1 to 9 (on the row or the keypad): that class, counted from 0.
    pub pick: Option<usize>,
    /// Space: the next weapon to specialise in, for the class picked.
    pub weapon: bool,
    /// P: permadeath off, or on again.
    pub permadeath: bool,
    /// Enter, keypad Enter or E: start as the class picked.
    pub activate: bool,
    /// Escape: back to the races.
    pub back: bool,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    /// The left button went down this tick.
    pub click: bool,
}

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
pub(crate) const UP_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
pub(crate) const DOWN_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
pub(crate) const ACTIVATE_KEYS: [KeyCode; 3] =
    [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE];
const WEAPON_KEYS: [KeyCode; 1] = [KeyCode::Space];
const PERMADEATH_KEYS: [KeyCode; 1] = [KeyCode::KeyP];
/// The keys that pick each of the first nine classes, on the row and on the
/// keypad.
pub(crate) const PICK_KEYS: [[KeyCode; 2]; 9] = [
    [KeyCode::Digit1, KeyCode::Numpad1],
    [KeyCode::Digit2, KeyCode::Numpad2],
    [KeyCode::Digit3, KeyCode::Numpad3],
    [KeyCode::Digit4, KeyCode::Numpad4],
    [KeyCode::Digit5, KeyCode::Numpad5],
    [KeyCode::Digit6, KeyCode::Numpad6],
    [KeyCode::Digit7, KeyCode::Numpad7],
    [KeyCode::Digit8, KeyCode::Numpad8],
    [KeyCode::Digit9, KeyCode::Numpad9],
];

impl ClassInput {
    pub fn from_input(input: &InputState) -> Self {
        let pressed = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            up: pressed(&UP_KEYS),
            down: pressed(&DOWN_KEYS),
            left: pressed(&LEFT_KEYS),
            right: pressed(&RIGHT_KEYS),
            pick: PICK_KEYS.iter().position(|keys| pressed(keys)),
            weapon: pressed(&WEAPON_KEYS),
            permadeath: pressed(&PERMADEATH_KEYS),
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
    /// Each class's trait picked, by index into [`trait_choices`]: 0,
    /// no trait, until the player picks one.
    picks: [usize; CLASSES],
    /// The weapon the player picked for each class to specialise in, if
    /// they have: kept while another trait rules it out, and back when it
    /// no longer does ([`ClassScreen::specialty`]).
    weapons: [Option<WeaponKind>; CLASSES],
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for mouse hit tests in `update`.
    screen_size: Cell<(u32, u32)>,
    /// Whether death is to be the end of the character about to be made
    /// ([`Character::permadeath`]): on until the player turns it off, and
    /// as they left it for whoever they make next.
    permadeath: bool,
    /// The day whose daily dungeon the character is made for, if they are:
    /// permadeath is on for that one, whatever the player has chosen.
    pub daily: Option<u32>,
}

impl Default for ClassScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl ClassScreen {
    /// The screen with the first class picked, and no trait for any.
    pub fn new() -> Self {
        Self {
            selected: Class::ALL[0],
            picks: [0; CLASSES],
            weapons: [None; CLASSES],
            cursor: None,
            screen_size: Cell::new(LEAST),
            permadeath: true,
            daily: None,
        }
    }

    /// Whether death is to be the end of the character about to be made.
    pub fn permadeath(&self) -> bool {
        self.permadeath || self.daily.is_some()
    }

    /// Sets whether death is to be the end of the character about to be
    /// made, whatever its class.
    pub fn set_permadeath(&mut self, on: bool) {
        self.permadeath = on;
    }

    /// The class picked: the one Enter would start as.
    pub fn selected(&self) -> Class {
        self.selected
    }

    /// The trait picked for `class`, if any: what a run begun as that class
    /// sets out with.
    pub fn run_trait(&self, class: Class) -> Option<Trait> {
        let n = self.picks[index_of(class)];
        trait_choices(class).get(n).copied().flatten()
    }

    /// The weapon picked for `class` to specialise in, if it is a class
    /// that does: the player's pick if its trait allows it, else the first
    /// there is.
    pub fn specialty(&self, class: Class) -> Option<WeaponKind> {
        let offered = traits::specialties(class, self.run_trait(class));
        self.weapons[index_of(class)]
            .filter(|w| offered.contains(w))
            .or(offered.first().copied())
    }

    /// The weapon `class` sets out with: its specialty, or its own.
    fn weapon(&self, class: Class) -> WeaponKind {
        self.specialty(class)
            .unwrap_or_else(|| WeaponKind::starting(class))
    }

    /// Picks `class`, as when the screen comes up after a character of
    /// that class.
    pub fn select(&mut self, class: Class) {
        self.selected = class;
    }

    /// Picks `choice` for `class`, as when the screen comes up after a
    /// character who had it. A trait of another class is not taken: the
    /// class keeps what it had.
    pub fn select_trait(&mut self, class: Class, choice: Option<Trait>) {
        if let Some(n) = trait_choices(class).iter().position(|&c| c == choice) {
            self.picks[index_of(class)] = n;
        }
    }

    /// Picks `weapon` for `class` to specialise in. One its trait does not
    /// allow, or a class that has no specialty, is not taken: the class keeps
    /// what it had.
    pub fn select_specialty(&mut self, class: Class, weapon: WeaponKind) {
        if traits::specialties(class, self.run_trait(class)).contains(&weapon) {
            self.weapons[index_of(class)] = Some(weapon);
        }
    }

    /// Takes the next weapon the class picked may specialise in, the first
    /// after the last.
    fn next_specialty(&mut self) {
        let class = self.selected;
        let offered = traits::specialties(class, self.run_trait(class));
        let at = offered
            .iter()
            .position(|&w| Some(w) == self.specialty(class));
        if let Some(at) = at {
            self.select_specialty(class, offered[(at + 1) % offered.len()]);
        }
    }

    /// What the mouse was over at the last tick, and where everything is on
    /// the screen as last drawn.
    fn under(&self) -> (ClassLayout, Option<ClassHit>) {
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let l = ClassLayout::new(w, h);
        let class = self.selected;
        let hit = self
            .cursor
            .and_then(|c| l.hit(c / shrunk, class, self.run_trait(class)))
            .filter(|&hit| hit != ClassHit::Permadeath || self.daily.is_none());
        (l, hit)
    }

    /// One tick. `Some` once the player has decided.
    pub fn update(&mut self, input: &InputState) -> Option<ClassChoice> {
        self.handle(&ClassInput::from_input(input))
    }

    /// [`Self::update`] for input already read.
    pub fn handle(&mut self, input: &ClassInput) -> Option<ClassChoice> {
        if input.back {
            return Some(ClassChoice::Back);
        }
        // The mouse picks only with a click: passing over a thing lights it.
        self.cursor = input.cursor;
        if input.click {
            let class = self.selected;
            match self.under().1 {
                Some(ClassHit::Back) => return Some(ClassChoice::Back),
                Some(ClassHit::Begin) => return Some(ClassChoice::Picked(class)),
                Some(ClassHit::Class(i)) => self.selected = Class::ALL[i],
                Some(ClassHit::Trait(n)) => self.picks[index_of(class)] = n,
                Some(ClassHit::Weapon(n)) => {
                    let offered = traits::specialties(class, self.run_trait(class));
                    self.select_specialty(class, offered[n]);
                }
                Some(ClassHit::Permadeath) => self.permadeath = !self.permadeath,
                None => {}
            }
        }

        // The keyboard.
        let step = |at: usize, back: bool, on: bool, len: usize| {
            let by = isize::from(on) - isize::from(back);
            at.saturating_add_signed(by).min(len - 1)
        };
        let to = step(index_of(self.selected), input.up, input.down, CLASSES);
        let to = input.pick.filter(|&n| n < CLASSES).unwrap_or(to);
        self.selected = Class::ALL[to];
        let traits = trait_choices(self.selected).len();
        self.picks[to] = step(self.picks[to], input.left, input.right, traits);
        if input.weapon {
            self.next_specialty();
        }
        if input.permadeath && self.daily.is_none() {
            self.permadeath = !self.permadeath;
        }
        if input.activate {
            return Some(ClassChoice::Picked(self.selected));
        }
        None
    }

    /// All the words on the screen laid out as `l`, with the mouse over
    /// `under`.
    fn words(&self, l: &ClassLayout, info: &ClassInfo, under: Option<ClassHit>) -> Vec<Piece> {
        let (title, body, label) = (l.title(), l.body(), l.label());
        let k = l.k();
        let class = self.selected;
        let ch = fresh(class, info.race);
        let mut t = Words { l, out: Vec::new() };
        let lit = |hit| if under == Some(hit) { BONE } else { DIM_TEXT };

        // Over it all.
        t.base(HEADING, under == Some(ClassHit::Back));
        if info.carried > 0 {
            let y = HEADING_Y + 5.0;
            t.right(DESIGN_W - SIDE, y, label, GOLD, carried_line(info.carried));
        }

        // The list.
        for (i, (r, c)) in l.classes.iter().zip(Class::ALL).enumerate() {
            t.row(
                *r,
                i,
                c.name(),
                c == class,
                under == Some(ClassHit::Class(i)),
            );
        }

        // Who it is.
        let x = TEXT_X + EMBLEM + 16.0;
        t.at(x, WHO_Y + 6.0, title, BONE, class.name());
        t.at(x, WHO_Y + 34.0, body, DIM_TEXT, identity(class));
        let vitals = [
            ("Health", ch.max_health(), hud::TEXT_BLOOD),
            ("Mana", ch.max_mana(), hud::MANA.lit),
        ];
        for (n, (word, value, color)) in vitals.into_iter().enumerate() {
            let y = WHO_Y + n as f32 * (VITAL_H + 4.0) + 5.0;
            let right = TEXT_X + TEXT_W;
            t.at(right - VITAL_W + 8.0, y, body, DIM_TEXT, word);
            t.right(right - 8.0, y, body, color, value.to_string());
        }

        // What it starts with: the attributes, the two it leans on in brass.
        let attributes = starting_attributes(class, info.race);
        for a in Attribute::ALL {
            let y = START_Y + a.index() as f32 * ATTRIBUTE_PITCH;
            let lead = class.primary_attributes().contains(&a);
            let (word, value) = if lead {
                (GOLD, BONE)
            } else {
                (DIM_TEXT, DIM_TEXT)
            };
            t.at(TEXT_X, y, body, word, a.short());
            let points = attributes.get(a).to_string();
            t.right(TEXT_X + ATTRIBUTES_W, y, body, value, points);
        }
        // The kit, and the perks to come.
        let weapon = self.weapon(class);
        t.at(KIT_X, START_Y, label, GOLD, KIT_HEAD);
        let icons = kit_icons(class, weapon).len() as f32;
        let x = KIT_X + icons * (KIT_CELL + KIT_GAP) + 8.0;
        let line = kit_line(class, weapon);
        t.lines((x, START_Y + HEAD_H), TEXT_X + TEXT_W - x, BONE, &line);
        t.at(KIT_X, PERKS_Y, label, GOLD, LEARN_HEAD);
        t.right(TEXT_X + TEXT_W, PERKS_Y, label, DIM_TEXT, PICK_NOTE);
        for (n, def) in early_perks(class).enumerate() {
            let x = KIT_X + (n % 2) as f32 * PERK_W;
            let y = PERKS_Y + HEAD_H + (n / 2) as f32 * ATTRIBUTE_PITCH;
            t.at(x, y + 5.0, label, DIM_TEXT, format!("Lv {}", def.level));
            t.at(x + PERK_NAME_X, y, body, BONE, def.name);
        }

        // Its skills: the name and its key, the notes on it at the right, and
        // what it does.
        t.at(TEXT_X, SKILLS_Y, label, GOLD, SKILLS_HEAD);
        for (slot, key) in KEY_NAMES.into_iter().enumerate() {
            let Some(def) = skill_def(class, slot) else {
                continue;
            };
            let y = SKILLS_Y + HEAD_H + slot as f32 * SKILL_H;
            let right = TEXT_X + TEXT_W;
            t.at(SKILL_TEXT_X, y, body, GOLD, def.name);
            t.centered(l.skill_key(slot, def.name), body, BONE, key);
            t.right(right, y + 5.0, label, DIM_TEXT, skill_note(def, &ch));
            let at = (SKILL_TEXT_X, y + PITCH);
            t.lines(at, right - SKILL_TEXT_X, BONE, def.description);
        }

        // Its traits, and what the one picked gives and costs.
        let pick = self.run_trait(class);
        t.at(TEXT_X, TRAIT_Y + 10.0, label, GOLD, TRAIT_HEAD);
        for (n, (r, choice)) in l.traits(class).iter().zip(trait_choices(class)).enumerate() {
            let color = if choice == pick {
                BONE
            } else {
                lit(ClassHit::Trait(n))
            };
            let x = (r.x - l.origin.x) / k + TRAIT_PAD + MARK + MARK_AIR;
            t.at(x, TRAIT_Y + 6.0, body, color, choice_name(choice));
        }
        let color = if pick.is_some() { GOOD } else { DIM_TEXT };
        let at = (TEXT_X, TRAIT_Y + TRAIT_H + 8.0);
        let y = t.lines(at, TEXT_W, color, choice_gives(pick));
        let costs = pick.and_then(Trait::costs).unwrap_or_default();
        t.lines((TEXT_X, y), TEXT_W, BLOOD_BRIGHT, costs);

        // Its passive, and the weapon to specialise in beside it.
        let specialty = self.specialty(class);
        if let Some(p) = traits::passive(class) {
            t.at(TEXT_X, PASSIVE_Y + 5.0, label, GOLD, PASSIVE_HEAD);
            t.at(PASSIVE_NAME_X, PASSIVE_Y, body, GOLD, p.name);
            let room = if specialty.is_some() {
                WEAPONS_W + 20.0
            } else {
                0.0
            };
            let at = (TEXT_X, PASSIVE_Y + PITCH);
            t.lines(at, TEXT_W - room, BONE, p.description);
        }
        if let Some(weapon) = specialty {
            t.at(WEAPONS_X, PASSIVE_Y + 5.0, label, GOLD, WEAPON_HEAD);
            let x = WEAPONS_X + label.width(WEAPON_HEAD) / k + 12.0;
            t.at(x, PASSIVE_Y, body, BONE, weapon.name());
        }

        // The foot. What the switch means stands out when it is off, which
        // is not how a run usually goes.
        let y = FOOT_Y + (FOOT_H - 18.0) / 2.0;
        let on = self.permadeath();
        t.at(
            SIDE + TRAIT_PAD + MARK + MARK_AIR,
            y,
            body,
            BONE,
            PERMADEATH,
        );
        let color = if on { BLOOD_BRIGHT } else { GOOD };
        t.right(SIDE + LIST_W - TRAIT_PAD, y, body, color, switch_word(on));
        let color = if on { DIM_TEXT } else { BONE };
        for (n, line) in permadeath_lines(on, self.daily.is_some())
            .into_iter()
            .enumerate()
        {
            t.at(TEXT_X, FOOT_Y + 1.0 + n as f32 * PITCH, body, color, line);
        }
        t.centered(l.begin, body, SHEEN, BEGIN);
        let hints = hint_line(specialty.is_some(), self.daily.is_some());
        t.centered(l.hints_rect(&hints), label, DIM_TEXT, &hints);
        t.out
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, info: &ClassInfo) {
        self.screen_size.set(ui.size());
        ui.at_least(LEAST, |ui| self.draw_whole(ui, info));
    }

    /// [`ClassScreen::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, info: &ClassInfo) {
        let (l, under) = self.under();
        let k = l.k();
        let class = self.selected;
        l.draw_base(ui);
        if info.carried > 0 {
            let words = l.label().width(&carried_line(info.carried));
            let at = l.p(DESIGN_W - SIDE, HEADING_Y + 4.0);
            let x = at.x - words - (COIN_AIR + icons::GRID) * k;
            icons::draw(ui, Icon::Coins, x, at.y, k, GOLD, Style::Full);
        }

        for (i, &r) in l.classes.iter().enumerate() {
            let of = Class::ALL[i];
            draw_row(ui, k, r, of == class, |ui, at, tint| {
                let u = ROW_EMBLEM / icons::EMBLEM_GRID * k;
                icons::draw_emblem(ui, of, at.x, at.y, u, tint);
            });
        }
        leather_plate(ui, l.page, k);
        let parts = if traits::passive(class).is_some() {
            4
        } else {
            3
        };
        for &y in &RULES[..parts] {
            let r = l.d(TEXT_X, y, TEXT_W, 1.0);
            ui.rect(r.x, r.y, r.w, r.h, BRONZE_DK);
        }
        self.draw_page(ui, &l, info.race);

        // The foot.
        let r = l.permadeath;
        leather_plate(ui, r, k);
        let on = self.permadeath();
        let color = if on { BLOOD_BRIGHT } else { GOOD };
        l.draw_mark(ui, r, on, color);
        if !on {
            ui.rect_outline(r.x, r.y, r.w, r.h, k, color);
        }
        l.draw_begin(ui, under == Some(ClassHit::Begin));

        draw_words(ui, k, &self.words(&l, info, under), BEGIN);
        // What a click would pick.
        if let Some(hit) = under {
            draw_hover(ui, l.rect(hit, class), k);
        }
    }

    /// The page's pictures, bars and boxes, under its words.
    fn draw_page(&self, ui: &mut Ui, l: &ClassLayout, race: Race) {
        let k = l.k();
        let class = self.selected;
        let emblem = l.d(TEXT_X, WHO_Y, EMBLEM, EMBLEM);
        inv::portrait(ui, emblem, k, |ui| {
            let u = 3.0 * k;
            let at = emblem.center() - Vec2::splat(icons::EMBLEM_GRID * u / 2.0);
            icons::draw_emblem(ui, class, at.x, at.y, u, Color::WHITE);
        });
        for n in 0..2 {
            trim::slot(ui, l.vital(n), k, CELL_EDGE);
        }
        for a in Attribute::ALL {
            let r = l.bar(a.index());
            let lead = class.primary_attributes().contains(&a);
            let (edge, fill) = if lead {
                (BRONZE, GOLD)
            } else {
                (CELL_EDGE, BRONZE)
            };
            trim::slot(ui, r, k, edge);
            let inside = r.inset(2.0 * k);
            let points = starting_attributes(class, race).get(a);
            let part = points as f32 / most_attribute() as f32;
            ui.rect(
                inside.x,
                inside.y,
                (inside.w * part).round(),
                inside.h,
                fill,
            );
        }
        let weapon = self.weapon(class);
        for (n, icon) in kit_icons(class, weapon).into_iter().enumerate() {
            draw_icon(ui, l.kit_cell(n), icon, 2.0 * k, k, CELL_EDGE);
        }
        for slot in 0..SLOTS {
            let Some(def) = skill_def(class, slot) else {
                continue;
            };
            let r = l.skill_well(slot);
            trim::slot(ui, r, k, BRONZE);
            sigils::draw(ui, def.sigil, r.x + k, r.y + k, 3.0 * k, Style::Full);
            trim::slot(ui, l.skill_key(slot, def.name), k, BRONZE);
        }
        let pick = self.run_trait(class);
        for (r, choice) in l.traits(class).into_iter().zip(trait_choices(class)) {
            let chosen = choice == pick;
            trim::slot(ui, r, k, if chosen { GOLD } else { CELL_EDGE });
            if chosen {
                let wash = r.inset(k);
                ui.rect(wash.x, wash.y, wash.w, wash.h, SELECT.with_alpha(0.12));
            }
            l.draw_mark(ui, r, chosen, if chosen { GOLD } else { FAINT });
        }
        let offered = traits::specialties(class, pick);
        for (n, &kind) in offered.iter().enumerate() {
            let r = l.weapon_cell(n);
            let chosen = kind == weapon;
            let edge = if chosen { GOLD } else { CELL_EDGE };
            draw_icon(ui, r, Icon::Weapon(kind), 3.0 * k, k, edge);
            let wash = r.inset(k);
            let tint = if chosen {
                SELECT.with_alpha(0.16)
            } else {
                hud::GROOVE.with_alpha(0.25)
            };
            ui.rect(wash.x, wash.y, wash.w, wash.h, tint);
        }
    }
}

/// `icon` in the middle of the cell `r` framed in `edge`, `u` screen pixels
/// to each of its own.
fn draw_icon(ui: &mut Ui, r: Rect, icon: Icon, u: f32, k: f32, edge: Color) {
    trim::slot(ui, r, k, edge);
    let at = r.center() - Vec2::splat(icons::GRID * u / 2.0);
    let accent = rarity_color(Rarity::Common);
    icons::draw(ui, icon, at.x, at.y, u, accent, Style::Full);
}

/// A row on the list at the left, framed in brass when it is the one
/// `picked`. `picture` draws what stands for it, [`ROW_EMBLEM`] across, with
/// its top-left where it is told and in the tint it is told; its name is
/// among the screen's words.
pub(crate) fn draw_row(
    ui: &mut Ui,
    k: f32,
    r: Rect,
    picked: bool,
    picture: impl FnOnce(&mut Ui, Vec2, Color),
) {
    leather_plate(ui, r, k);
    if picked {
        let wash = r.inset(2.0 * k);
        ui.rect(wash.x, wash.y, wash.w, wash.h, SELECT.with_alpha(0.12));
    }
    let y = (r.y + (r.h - ROW_EMBLEM * k) / 2.0).round();
    let tint = if picked { 1.0 } else { 0.75 };
    let at = Vec2::new(r.x + ROW_EMBLEM_X * k, y);
    picture(ui, at, Color::rgb(tint, tint, tint));
    if picked {
        draw_selection(ui, r, k);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        items::{ItemIds, ItemKind, Place},
        loot,
    };

    /// The window sizes with the room for it.
    pub(crate) const SIZES: [(u32, u32); 6] = [
        (1280, 720),
        (1366, 768),
        (1920, 1080),
        (2560, 1080),
        (2560, 1440),
        (3840, 2160),
    ];

    /// Windows too small for the screen, which is shrunk to fit them.
    pub(crate) const SMALL: [(u32, u32); 9] = [
        (1024, 768),
        (1024, 576),
        (960, 720),
        (800, 600),
        (800, 480),
        (640, 480),
        (640, 400),
        (300, 900),
        (900, 300),
    ];

    /// Every size the layout is held to: those with the room, and what it is
    /// laid out at for the small windows.
    pub(crate) fn laid_out() -> impl Iterator<Item = (u32, u32)> {
        let small = SMALL.map(|size| fitted(size, LEAST).0);
        SIZES.into_iter().chain(small)
    }

    const INFO: ClassInfo = ClassInfo {
        carried: 0,
        race: Race::Human,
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
        s.draw(&mut Ui::new(w, h), &INFO);
        s
    }

    fn quads(s: &ClassScreen, (w, h): (u32, u32)) -> usize {
        let mut ui = Ui::new(w, h);
        s.draw(&mut ui, &INFO);
        ui.quad_count()
    }

    /// A screen for every class with each of its traits, and with each weapon
    /// it may specialise in with that.
    fn every_page() -> Vec<ClassScreen> {
        let mut out = Vec::new();
        for class in Class::ALL {
            for pick in trait_choices(class) {
                let mut s = ClassScreen::new();
                s.select(class);
                s.select_trait(class, pick);
                let offered = traits::specialties(class, pick);
                for &weapon in offered {
                    s.select_specialty(class, weapon);
                    out.push(s.clone());
                }
                if offered.is_empty() {
                    out.push(s);
                }
            }
        }
        out
    }

    /// The rectangle a piece of text covers.
    pub(crate) fn covers(p: &Piece) -> Rect {
        Rect::new(p.x, p.y, p.lt.width(&p.text), p.lt.height())
    }

    /// The words of a piece list, run together as they were written.
    pub(crate) fn said<'a>(pieces: impl IntoIterator<Item = &'a Piece>) -> String {
        let words: Vec<&str> = pieces.into_iter().map(|p| p.text.as_str()).collect();
        words.join(" ")
    }

    /// The boxes on the page of `s` that hold no words.
    fn pictures(l: &ClassLayout, s: &ClassScreen) -> Vec<Rect> {
        let class = s.selected();
        let mut out = vec![l.d(TEXT_X, WHO_Y, EMBLEM, EMBLEM)];
        out.extend((0..6).map(|n| l.bar(n)));
        out.extend((0..kit_icons(class, s.weapon(class)).len()).map(|n| l.kit_cell(n)));
        out.extend((0..SLOTS).map(|slot| l.skill_well(slot)));
        let weapons = traits::specialties(class, s.run_trait(class)).len();
        out.extend((0..weapons).map(|n| l.weapon_cell(n)));
        out
    }

    /// Those that do.
    fn boxes(l: &ClassLayout, s: &ClassScreen) -> Vec<Rect> {
        let class = s.selected();
        let mut out = vec![l.vital(0), l.vital(1)];
        for slot in 0..SLOTS {
            out.push(l.skill_key(slot, skill_def(class, slot).unwrap().name));
        }
        out.extend(l.traits(class));
        out
    }

    #[test]
    fn the_layout_fits_every_screen() {
        for (w, h) in laid_out() {
            let l = ClassLayout::new(w, h);
            let k = l.k();
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&l.panel), "{w}x{h}");
            // Every class, in order, all of them in view beside the page.
            assert_eq!(l.classes.len(), CLASSES);
            assert!(l.classes.is_sorted_by(|a, b| a.bottom() < b.y));
            let mut parts = vec![l.back, l.page, l.permadeath, l.begin];
            parts.push(l.hints_rect(&hint_line(true, false)));
            parts.extend(&l.classes);
            for (i, part) in parts.iter().enumerate() {
                // With the frame round it that the mouse gives it.
                assert!(l.panel.inset(5.0 * k).encloses(&part.inset(-2.0 * k)));
                for other in &parts[i + 1..] {
                    assert!(!part.inset(-2.0 * k).overlaps(&other.inset(-2.0 * k)));
                }
            }
            assert!(l.back.bottom() < l.p(0.0, RULE_Y).y);
            for s in every_page() {
                let mut inside = pictures(&l, &s);
                inside.extend(boxes(&l, &s));
                for (i, r) in inside.iter().enumerate() {
                    assert!(l.page.inset(8.0 * k).encloses(r), "{r:?} at {w}x{h}");
                    assert!(inside[i + 1..].iter().all(|o| !r.overlaps(o)), "{r:?}");
                    for y in RULES {
                        let y = l.p(0.0, y).y;
                        assert!(r.bottom() < y || r.y > y, "{r:?} at {w}x{h}");
                    }
                }
            }
        }
        // Grown by a whole number, and centred.
        assert_eq!(ClassLayout::new(2560, 1440).scale, 2);
        assert_eq!(ClassLayout::new(3840, 2160).scale, 3);
        assert_eq!(ClassLayout::new(1920, 1080).origin, Vec2::new(320.0, 180.0));
    }

    #[test]
    fn every_word_is_whole_and_clear_of_the_rest_for_every_class_and_trait() {
        for (w, h) in laid_out() {
            let l = ClassLayout::new(w, h);
            let k = l.k();
            for (n, mut s) in every_page().into_iter().enumerate() {
                let class = s.selected();
                let pick = s.run_trait(class);
                let race = Race::ALL[n % Race::ALL.len()];
                let what = format!("{race:?} {class:?} {pick:?} at {w}x{h}");
                for (picked, daily) in [(true, None), (false, None), (false, Some(0))] {
                    s.set_permadeath(picked);
                    s.daily = daily;
                    let on = s.permadeath();
                    let info = ClassInfo {
                        carried: 9_999_999,
                        race,
                    };
                    let words = s.words(&l, &info, None);
                    let covered: Vec<Rect> = words.iter().map(covers).collect();
                    let shown = pictures(&l, &s);
                    for (i, r) in covered.iter().enumerate() {
                        let text = &words[i].text;
                        assert!(!text.contains(".."), "{text:?}, {what}");
                        assert!(l.panel.inset(5.0 * k).encloses(r), "{text:?}, {what}");
                        for (j, o) in covered.iter().enumerate().skip(i + 1) {
                            let other = &words[j].text;
                            assert!(!r.overlaps(o), "{text:?} on {other:?}, {what}");
                        }
                        assert!(shown.iter().all(|o| !r.overlaps(o)), "{text:?}, {what}");
                        for y in RULES {
                            let rule = l.d(TEXT_X, y, TEXT_W, 1.0);
                            assert!(!r.overlaps(&rule), "{text:?}, {what}");
                        }
                        // Words that touch a box are inside it, with a
                        // little room at either end.
                        let mut held = boxes(&l, &s);
                        held.extend([l.back, l.page, l.permadeath, l.begin]);
                        held.extend(&l.classes);
                        for b in held {
                            let within = b.x + 4.0 * k <= r.x
                                && r.right() <= b.right() - 4.0 * k
                                && b.y <= r.y
                                && r.bottom() <= b.bottom();
                            assert!(!r.overlaps(&b) || within, "{text:?}, {what}");
                        }
                    }

                    // All there is to say of it is said.
                    let all = said(&words);
                    let ch = fresh(class, race);
                    let mut want = vec![
                        HEADING.to_string(),
                        BACK.to_string(),
                        BEGIN.to_string(),
                        carried_line(9_999_999),
                        identity(class).to_string(),
                        kit_line(class, s.weapon(class)),
                        PICK_NOTE.to_string(),
                        format!("Health {} Mana {}", ch.max_health(), ch.max_mana()),
                        choice_gives(pick).to_string(),
                        permadeath_lines(on, daily.is_some()).join(" "),
                        format!("{PERMADEATH} {}", switch_word(on)),
                    ];
                    want.extend(Class::ALL.map(|c| c.name().to_string()));
                    let base = starting_attributes(class, race);
                    want.extend(Attribute::ALL.map(|a| format!("{} {}", a.short(), base.get(a))));
                    for def in early_perks(class) {
                        want.push(format!("Lv {} {}", def.level, def.name));
                    }
                    for (slot, key) in KEY_NAMES.into_iter().enumerate() {
                        let def = skill_def(class, slot).expect("a skill on each key");
                        let note = skill_note(def, &ch);
                        want.push(format!("{} {key} {note} {}", def.name, def.description));
                    }
                    want.extend(
                        trait_choices(class)
                            .into_iter()
                            .map(choice_name)
                            .map(String::from),
                    );
                    want.extend(pick.and_then(Trait::costs).map(String::from));
                    if let Some(p) = traits::passive(class) {
                        want.push(format!("{PASSIVE_HEAD} {} {}", p.name, p.description));
                    }
                    if let Some(weapon) = s.specialty(class) {
                        want.push(format!("{WEAPON_HEAD} {}", weapon.name()));
                    }
                    for text in want {
                        assert!(all.contains(&text), "{text:?} in {all:?}");
                    }
                    // What the trait costs is in blood red, what it gives in
                    // green.
                    let in_color = |color| said(words.iter().filter(|p| p.color == color));
                    let cost = pick.and_then(Trait::costs).unwrap_or_default();
                    assert!(in_color(BLOOD_BRIGHT).contains(cost));
                    if pick.is_some() {
                        assert!(in_color(GOOD).contains(choice_gives(pick)));
                    }
                }
            }
        }
    }

    #[test]
    fn what_must_be_read_is_in_the_body_lettering() {
        let l = ClassLayout::new(1280, 720);
        for s in every_page() {
            let class = s.selected();
            let words = s.words(&l, &INFO, None);
            let body = said(words.iter().filter(|p| p.lt == l.body()));
            let mut read = vec![identity(class), choice_gives(s.run_trait(class))];
            read.extend(
                (0..SLOTS)
                    .filter_map(|n| skill_def(class, n))
                    .map(|d| d.description),
            );
            read.extend(early_perks(class).map(|d| d.name));
            read.extend(traits::passive(class).map(|p| p.description));
            for text in read {
                assert!(body.contains(text), "{text:?}");
            }
        }
    }

    #[test]
    fn a_page_shows_its_class_s_passive_and_no_other() {
        let l = ClassLayout::new(1280, 720);
        let mut with = Vec::new();
        for class in Class::ALL {
            let mut s = ClassScreen::new();
            s.select(class);
            let words = s.words(&l, &INFO, None);
            let says = |text: &str| words.iter().any(|p| p.text == text);
            let own = traits::passive(class).map(|p| p.name);
            for other in Class::ALL.into_iter().filter_map(traits::passive) {
                assert_eq!(says(other.name), own == Some(other.name), "{class:?}");
            }
            assert_eq!(says(PASSIVE_HEAD), own.is_some(), "{class:?}");
            with.extend(own.map(|name| (class, name)));
        }
        assert_eq!(
            with,
            [
                (Class::Mage, "Cracked the Books"),
                (Class::Apprentice, "Weapon Specialization"),
                (Class::Necromancer, "Putrid Magic"),
                (Class::Swashbuckler, "Seadog"),
                (Class::Rogue, "Poisoned Weapon"),
            ]
        );
    }

    #[test]
    fn the_page_has_room_for_what_every_class_has() {
        for class in Class::ALL {
            assert_eq!(early_perks(class).count(), 4, "{class:?}");
            assert!(kit_icons(class, WeaponKind::starting(class)).len() <= KIT_MAX);
            for pick in trait_choices(class) {
                assert!(traits::specialties(class, pick).len() <= WEAPONS_MAX);
            }
            for level in training::PICK_LEVELS {
                assert!(training::catalogue(class).iter().any(|d| d.level == level));
                assert!(PICK_NOTE.contains(&level.to_string()));
            }
        }
    }

    #[test]
    fn the_attributes_count_the_race_in_and_every_bar_holds_them() {
        let l = ClassLayout::new(1280, 720);
        let mut s = ClassScreen::new();
        let mut most = 0;
        for class in Class::ALL {
            s.select(class);
            for race in Race::ALL {
                let words = s.words(&l, &ClassInfo { carried: 0, race }, None);
                let all = said(&words);
                for a in Attribute::ALL {
                    let points = class.base_attributes().get(a) + race.def().attributes.get(a);
                    let line = format!("{} {points}", a.short());
                    assert!(all.contains(&line), "{race:?} {class:?}: {line}");
                    assert!(
                        (1..=most_attribute()).contains(&points),
                        "{race:?} {class:?}"
                    );
                    most = most.max(points);
                }
                let ch = fresh(class, race);
                assert_eq!(ch.race, race);
                let vitals = format!("Health {} Mana {}", ch.max_health(), ch.max_mana());
                assert!(all.contains(&vitals), "{race:?} {class:?}: {vitals}");
            }
        }
        assert_eq!(most, most_attribute(), "someone fills the bar");
    }

    #[test]
    fn the_list_has_room_for_eleven_classes() {
        for (w, h) in SIZES {
            let l = ClassLayout::new(w, h);
            for n in [1, 4, CLASSES, 11] {
                let rows = l.list(n);
                assert_eq!(rows.len(), n);
                assert!(rows.is_sorted_by(|a, b| a.bottom() < b.y));
                for r in rows {
                    assert!(r.h >= (ROW_EMBLEM + 8.0) * l.k());
                    assert!(r.bottom() <= l.page.bottom(), "{n} at {w}x{h}");
                }
            }
        }
    }

    #[test]
    fn the_hints_tell_the_keys_there_are() {
        assert_eq!(
            hint_line(true, false),
            "Esc back   Up/Down or 1-8 class   Left/Right trait   Space weapon   \
             P permadeath   Enter begin"
        );
        assert_eq!(
            hint_line(false, false),
            "Esc back   Up/Down or 1-8 class   Left/Right trait   P permadeath   Enter begin"
        );
    }

    #[test]
    fn the_mouse_passing_over_lights_a_thing_and_changes_nothing() {
        for size in SIZES.into_iter().chain(SMALL) {
            let ((w, h), k) = fitted(size, LEAST);
            let l = ClassLayout::new(w, h);
            let mut s = drawn_at(size.0, size.1);
            s.select(Class::Apprentice);
            let before = format!("{:?} {:?} {:?}", s.selected, s.picks, s.weapons);
            s.handle(&at(Vec2::ZERO));
            let unlit = quads(&s, size);
            let hits = [ClassHit::Back, ClassHit::Permadeath, ClassHit::Begin]
                .into_iter()
                .chain((0..CLASSES).map(ClassHit::Class))
                .chain((0..3).map(ClassHit::Trait))
                .chain((0..6).map(ClassHit::Weapon));
            for hit in hits {
                let p = l.rect(hit, Class::Apprentice).center() * k;
                assert_eq!(s.handle(&at(p)), None);
                assert_eq!(s.under().1, Some(hit), "{size:?}");
                assert!(quads(&s, size) > unlit, "{hit:?} lit at {size:?}");
                let after = format!("{:?} {:?} {:?}", s.selected, s.picks, s.weapons);
                assert_eq!(before, after, "{hit:?} at {size:?}");
                assert!(s.permadeath());
            }
        }
        // The words on the plates that lead somewhere light up as well.
        let l = ClassLayout::new(1280, 720);
        let s = ClassScreen::new();
        let back = |under| {
            let words = s.words(&l, &INFO, under);
            words.iter().find(|p| p.text == BACK).unwrap().color
        };
        assert_ne!(back(None), back(Some(ClassHit::Back)));
    }

    #[test]
    fn a_click_picks_and_only_begin_starts() {
        for size in SIZES.into_iter().chain(SMALL) {
            let ((w, h), k) = fitted(size, LEAST);
            let l = ClassLayout::new(w, h);
            let mut s = drawn_at(size.0, size.1);
            for (i, &class) in Class::ALL.iter().enumerate() {
                // However often it is clicked.
                for _ in 0..3 {
                    let row = l.classes[i].center() * k;
                    assert_eq!(s.handle(&click(row)), None);
                    assert_eq!(s.selected(), class, "{size:?}");
                }
                for (n, pick) in trait_choices(class).into_iter().enumerate() {
                    for _ in 0..3 {
                        let plate = l.traits(class)[n].center() * k;
                        assert_eq!(s.handle(&click(plate)), None);
                        assert_eq!(s.run_trait(class), pick, "{size:?}");
                    }
                    for (n, &kind) in traits::specialties(class, pick).iter().enumerate() {
                        let cell = l.weapon_cell(n).center() * k;
                        assert_eq!(s.handle(&click(cell)), None);
                        assert_eq!(s.specialty(class), Some(kind), "{size:?}");
                    }
                }
                // Nor does the page itself, or nothing at all.
                for p in [l.p(TEXT_X + 200.0, WHO_Y + 30.0), Vec2::ONE] {
                    let before = s.run_trait(class);
                    assert_eq!(s.handle(&click(p * k)), None);
                    assert_eq!((s.selected(), s.run_trait(class)), (class, before));
                }
                let out = s.handle(&click(l.begin.center() * k));
                assert_eq!(out, Some(ClassChoice::Picked(class)), "{size:?}");
                assert_eq!(s.run_trait(class), *trait_choices(class).last().unwrap());
            }
        }
    }

    #[test]
    fn a_click_on_the_permadeath_switch_flips_it_and_nothing_else() {
        for size in SIZES.into_iter().chain(SMALL) {
            let ((w, h), k) = fitted(size, LEAST);
            let mut s = drawn_at(size.0, size.1);
            s.select(Class::Ranger);
            s.select_trait(Class::Ranger, Some(Trait::BigGameHunter));
            let switch = ClassLayout::new(w, h).permadeath.center() * k;
            for want in [false, true, false] {
                assert_eq!(s.handle(&click(switch)), None);
                assert_eq!(s.permadeath(), want, "{size:?}");
                assert_eq!(s.selected(), Class::Ranger);
                assert_eq!(s.run_trait(Class::Ranger), Some(Trait::BigGameHunter));
            }
        }
    }

    #[test]
    fn the_daily_dungeon_has_permadeath_on_for_good_and_leaves_the_switch_as_it_was() {
        let switch = ClassLayout::new(1280, 720).permadeath.center();
        for left in [true, false] {
            let mut s = drawn_at(1280, 720);
            s.set_permadeath(left);
            s.daily = Some(20_819);
            for input in [click(switch), keys(|i| i.permadeath = true)] {
                assert_eq!(s.handle(&input), None);
                assert!(s.permadeath());
            }
            s.handle(&at(switch));
            assert_eq!(s.under().1, None, "nothing there is lit");
            s.daily = None;
            assert_eq!(s.permadeath(), left);
        }
        assert!(!hint_line(true, true).contains("permadeath"));
    }

    #[test]
    fn the_permadeath_switch_looks_different_on_and_off() {
        let l = ClassLayout::new(1280, 720);
        let color = |on: bool, text: &str| {
            let mut s = ClassScreen::new();
            s.set_permadeath(on);
            let words = s.words(&l, &INFO, None);
            words.iter().find(|p| p.text == text).unwrap().color
        };
        assert_ne!(color(true, "On"), color(false, "Off"));
        let meaning = |on| color(on, permadeath_lines(on, false)[0]);
        assert_ne!(meaning(true), meaning(false));
    }

    #[test]
    fn p_turns_permadeath_off_and_on_again_and_changes_nothing_else() {
        let mut s = ClassScreen::new();
        assert!(s.permadeath(), "on until it is turned off");
        s.select(Class::Apprentice);
        s.select_trait(Class::Apprentice, Some(Trait::SpellSpecialization));
        s.select_specialty(Class::Apprentice, WeaponKind::Wand);
        let flip = keys(|i| i.permadeath = true);
        for want in [false, true, false] {
            assert_eq!(s.handle(&flip), None);
            assert_eq!(s.permadeath(), want);
            assert_eq!(s.selected(), Class::Apprentice);
            assert_eq!(
                s.run_trait(Class::Apprentice),
                Some(Trait::SpellSpecialization)
            );
            assert_eq!(s.specialty(Class::Apprentice), Some(WeaponKind::Wand));
        }
        // It is one switch for them all, and stays as it was left from class
        // to class and when one sets out.
        for n in 0..CLASSES {
            s.handle(&keys(|i| i.pick = Some(n)));
            s.handle(&keys(|i| i.right = true));
            assert!(!s.permadeath());
        }
        let out = s.handle(&keys(|i| i.activate = true));
        assert_eq!(out, Some(ClassChoice::Picked(Class::Rogue)));
        assert!(!s.permadeath());
        // Set from outside.
        s.set_permadeath(true);
        assert!(s.permadeath());
        s.set_permadeath(false);
        assert!(!s.permadeath());

        // The key itself, once for each time it goes down.
        let mut s = ClassScreen::new();
        let mut input = InputState::default();
        for want in [false, true] {
            input.key(KeyCode::KeyP, true);
            assert_eq!(s.update(&input), None);
            assert_eq!(s.permadeath(), want);
            input.end_tick();
            assert_eq!(s.update(&input), None);
            assert_eq!(s.permadeath(), want, "held, it stays");
            input.key(KeyCode::KeyP, false);
            input.end_tick();
        }
    }

    #[test]
    fn the_apprentice_picks_the_weapon_it_specialises_in() {
        let class = Class::Apprentice;
        let space = keys(|i| i.weapon = true);
        let mut s = ClassScreen::new();
        for c in Class::ALL {
            let none = traits::specialties(c, None).is_empty();
            assert_eq!(s.specialty(c).is_none(), none, "{c:?}");
        }
        assert_eq!(s.specialty(class), Some(WeaponKind::Sword), "the first");
        // The key does nothing for a class with none to pick.
        s.handle(&space);
        assert_eq!(s.specialty(Class::Barbarian), None);
        assert_eq!(s.specialty(class), Some(WeaponKind::Sword));
        // With it picked it goes through them all and round again.
        s.select(class);
        for &want in &traits::specialties(class, None)[1..] {
            assert_eq!(s.handle(&space), None);
            assert_eq!(s.specialty(class), Some(want));
        }
        s.handle(&space);
        assert_eq!(s.specialty(class), Some(WeaponKind::Sword));

        // What the page says and shows it sets out with follows.
        s.select_specialty(class, WeaponKind::Mace);
        let weapon = s.weapon(class);
        assert_eq!(
            kit_line(class, weapon),
            "Mace, chest piece, 2 health potions, torch"
        );
        assert_eq!(kit_icons(class, weapon)[0], Icon::Weapon(WeaponKind::Mace));

        // A trait that rules the pick out falls to its own first; without
        // the trait the pick is back.
        s.select_trait(class, Some(Trait::SpellSpecialization));
        assert_eq!(s.specialty(class), Some(WeaponKind::Staff));
        s.select_specialty(class, WeaponKind::Axe);
        assert_eq!(s.specialty(class), Some(WeaponKind::Staff), "not offered");
        s.select_trait(class, None);
        assert_eq!(s.specialty(class), Some(WeaponKind::Mace));
        // One both allow is kept from one to the other.
        s.select_specialty(class, WeaponKind::Wand);
        s.select_trait(class, Some(Trait::SpellSpecialization));
        assert_eq!(s.specialty(class), Some(WeaponKind::Wand));
        s.handle(&space);
        assert_eq!(s.specialty(class), Some(WeaponKind::Staff));
        s.handle(&space);
        assert_eq!(s.specialty(class), Some(WeaponKind::Wand));

        // With fewer to pick from, where the rest were is only the page.
        for (w, h) in SIZES {
            let mut s = drawn_at(w, h);
            s.select(class);
            s.select_trait(class, Some(Trait::SpellSpecialization));
            let gone = ClassLayout::new(w, h).weapon_cell(4).center();
            assert_eq!(s.handle(&click(gone)), None);
            assert_eq!(s.specialty(class), Some(WeaponKind::Staff));
        }
    }

    #[test]
    fn the_page_says_what_each_class_is() {
        assert_eq!(identity(Class::Barbarian), "Heavy hitter but slow.");
        assert_eq!(identity(Class::Ranger), "Excels with bows.");
        assert_eq!(
            identity(Class::Mage),
            "A master of magic but physically incapable."
        );
        assert_eq!(
            kit_line(Class::Barbarian, WeaponKind::starting(Class::Barbarian)),
            "Axe, chest piece, 2 health potions, torch"
        );
        assert_eq!(
            kit_line(Class::Ranger, WeaponKind::starting(Class::Ranger)),
            "Bow, chest piece, 2 health potions, torch"
        );
        assert_eq!(
            kit_line(Class::Mage, WeaponKind::starting(Class::Mage)),
            "Wand, chest piece, 2 health potions, mana potion, torch"
        );
        assert_eq!(
            carried_line(120),
            "120 coin passed on by the last character"
        );
        let whirl = skill_def(Class::Barbarian, 0).unwrap();
        let note = skill_note(whirl, &fresh(Class::Barbarian, Race::Human));
        assert!(
            note.starts_with("Level 3   ") && note.contains("cooldown"),
            "{note}"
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
                let belt: Vec<_> = inv
                    .items()
                    .filter_map(|(at, it)| matches!(at, Place::Belt(_)).then_some(it))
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
                assert_eq!(ch.max_health(), fresh(class, ch.race).max_health());
                assert_eq!(ch.max_mana(), fresh(class, ch.race).max_mana());
            }
        }
    }

    #[test]
    fn the_keyboard_moves_stops_at_the_ends_and_starts() {
        let mut s = ClassScreen::new();
        assert_eq!(s.selected(), Class::Barbarian);
        assert_eq!(s.handle(&keys(|i| i.up = true)), None);
        assert_eq!(s.selected(), Class::Barbarian, "stops at the top");
        s.handle(&keys(|i| i.down = true));
        assert_eq!(s.selected(), Class::Ranger);
        // Through every class there is, in order, and no further.
        for class in &Class::ALL[2..] {
            s.handle(&keys(|i| i.down = true));
            assert_eq!(s.selected(), *class);
        }
        s.handle(&keys(|i| i.down = true));
        assert_eq!(s.selected(), Class::Rogue, "stops at the bottom");
        for class in Class::ALL[1..CLASSES - 1].iter().rev() {
            s.handle(&keys(|i| i.up = true));
            assert_eq!(s.selected(), *class);
        }
        // The number keys pick directly; one past the classes does nothing.
        for (n, class) in Class::ALL
            .into_iter()
            .enumerate()
            .chain([(1, Class::Ranger)])
        {
            assert_eq!(s.handle(&keys(|i| i.pick = Some(n))), None);
            assert_eq!(s.selected(), class);
        }
        s.handle(&keys(|i| i.pick = Some(CLASSES)));
        assert_eq!(s.selected(), Class::Ranger);
        // Enter starts as the class picked.
        let out = s.handle(&keys(|i| i.activate = true));
        assert_eq!(out, Some(ClassChoice::Picked(Class::Ranger)));
        // Nothing pressed, nothing happens.
        assert_eq!(s.handle(&ClassInput::default()), None);
    }

    #[test]
    fn escape_goes_back() {
        let mut s = ClassScreen::new();
        let esc = keys(|i| i.back = true);
        assert_eq!(s.handle(&esc), Some(ClassChoice::Back));
        // The Back plate likewise.
        for (w, h) in SIZES {
            let mut s = drawn_at(w, h);
            let back = ClassLayout::new(w, h).back.center();
            assert_eq!(s.handle(&click(back)), Some(ClassChoice::Back));
        }
    }

    #[test]
    fn select_sets_what_enter_starts_as() {
        for class in Class::ALL {
            let mut s = ClassScreen::new();
            s.select(class);
            assert_eq!(s.selected(), class);
            let out = s.handle(&keys(|i| i.activate = true));
            assert_eq!(out, Some(ClassChoice::Picked(class)));
        }
    }

    #[test]
    fn update_reads_the_engines_input() {
        let mut s = ClassScreen::new();
        let mut input = InputState::default();
        let mut press = |s: &mut ClassScreen, key: KeyCode| {
            input.key(key, true);
            let out = s.update(&input);
            input.end_tick();
            input.key(key, false);
            input.end_tick();
            out
        };
        for (key, want) in [
            (KeyCode::KeyS, Class::Ranger),
            (KeyCode::ArrowDown, Class::Mage),
            (KeyCode::KeyW, Class::Ranger),
            (KeyCode::ArrowUp, Class::Barbarian),
            (KeyCode::Numpad3, Class::Mage),
            (KeyCode::Digit5, Class::Apprentice),
        ] {
            assert_eq!(press(&mut s, key), None);
            assert_eq!(s.selected(), want, "{key:?}");
        }
        assert_eq!(press(&mut s, KeyCode::Space), None);
        assert_eq!(s.specialty(Class::Apprentice), Some(WeaponKind::Axe));
        press(&mut s, KeyCode::Digit1);
        for (key, want) in [
            (KeyCode::ArrowRight, Some(Trait::Bloodinfused)),
            (KeyCode::KeyD, Some(Trait::Alexithymia)),
            (KeyCode::KeyA, Some(Trait::Bloodinfused)),
            (KeyCode::ArrowLeft, None),
        ] {
            assert_eq!(press(&mut s, key), None);
            assert_eq!(s.run_trait(Class::Barbarian), want, "{key:?}");
        }
        let begun = Some(ClassChoice::Picked(Class::Barbarian));
        for key in [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE] {
            assert_eq!(press(&mut s, key), begun, "{key:?}");
        }
        let back = Some(ClassChoice::Back);
        assert_eq!(press(&mut s, KeyCode::Escape), back);
    }

    #[test]
    fn drawing_works_at_every_size() {
        for size in SIZES.into_iter().chain(SMALL) {
            for mut s in every_page() {
                for (carried, race) in [(0, Race::Human), (u64::MAX, Race::Orc)] {
                    let info = ClassInfo { carried, race };
                    let mut ui = Ui::new(size.0, size.1);
                    s.draw(&mut ui, &info);
                    assert!(ui.quad_count() > 500, "{size:?}");
                    assert_eq!(s.screen_size.get(), size);
                }
                // As much is drawn in a small window as where there is the
                // room, whichever way the switch is.
                s.set_permadeath(false);
                assert_eq!(quads(&s, size), quads(&s, fitted(size, LEAST).0));
            }
        }
    }

    #[test]
    fn the_traits_offered_are_none_then_the_class_s_own() {
        for class in Class::ALL {
            let choices = trait_choices(class);
            assert_eq!(choices[0], None);
            let own: Vec<Trait> = choices[1..].iter().map(|c| c.unwrap()).collect();
            assert_eq!(own, Trait::of(class).collect::<Vec<_>>());
        }
        assert_eq!(choice_name(None), NO_TRAIT);
        assert_eq!(choice_name(Some(Trait::Believer)), "Believer");
        assert_eq!(choice_gives(None), NO_TRAIT_LINE);
        assert_eq!(
            choice_gives(Some(Trait::Powersurge)),
            Trait::Powersurge.gives()
        );
    }

    #[test]
    fn left_and_right_step_the_trait_of_the_class_picked() {
        let (left, right) = (keys(|i| i.left = true), keys(|i| i.right = true));
        let mut s = ClassScreen::new();
        for class in Class::ALL {
            assert_eq!(s.run_trait(class), None, "none to begin with");
        }
        assert_eq!(s.handle(&left), None);
        assert_eq!(s.run_trait(Class::Barbarian), None, "stops at the left");
        assert_eq!(s.handle(&right), None);
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Bloodinfused));
        s.handle(&right);
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Alexithymia));
        s.handle(&right);
        assert_eq!(
            s.run_trait(Class::Barbarian),
            Some(Trait::Alexithymia),
            "stops at the right"
        );
        s.handle(&left);
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Bloodinfused));
        assert_eq!(s.selected(), Class::Barbarian, "the class stays");

        // Each class keeps its own.
        s.handle(&keys(|i| i.down = true));
        assert_eq!(s.run_trait(Class::Ranger), None);
        s.handle(&right);
        s.handle(&right);
        assert_eq!(s.run_trait(Class::Ranger), Some(Trait::BigGameHunter));
        s.handle(&keys(|i| i.pick = Some(2)));
        s.handle(&right);
        s.handle(&right);
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
        assert_eq!(s.run_trait(Class::Barbarian), Some(Trait::Bloodinfused));
        assert_eq!(s.run_trait(Class::Ranger), Some(Trait::BigGameHunter));
        // Both at once go nowhere.
        s.handle(&keys(|i| {
            i.left = true;
            i.right = true;
        }));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
        // Enter starts as the class picked; its trait is the run's.
        let out = s.handle(&keys(|i| i.activate = true));
        assert_eq!(out, Some(ClassChoice::Picked(Class::Mage)));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
        // Moving to a class and stepping in one tick steps the new one's.
        s.handle(&keys(|i| {
            i.up = true;
            i.left = true;
        }));
        assert_eq!(s.selected(), Class::Ranger);
        assert_eq!(s.run_trait(Class::Ranger), None);
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer));
    }

    #[test]
    fn select_trait_sets_a_class_s_own_and_no_other() {
        let mut s = ClassScreen::new();
        s.select_trait(Class::Mage, Some(Trait::Powersurge));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
        assert_eq!(s.selected(), Class::Barbarian, "the class picked stays");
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
        s.handle(&keys(|i| i.right = true));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Believer), "the last");
        s.handle(&keys(|i| i.left = true));
        assert_eq!(s.run_trait(Class::Mage), Some(Trait::Powersurge));
    }
}
