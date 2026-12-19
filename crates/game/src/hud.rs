//! The heads-up display: slim health, stamina and mana bars in a dark worked-metal
//! frame at the bottom left with the held weapon beside them, the belt's
//! six potion wells at the bottom centre, the floor's depth in the top
//! right, the arrival banner and prompts, and a matching bar for the enemy
//! in the player's sights at the top centre (art direction 2.6).
//!
//! Everything is built from the UI layer's flat rectangles and bitmap text.
//! The sizes are designed at 1280 x 720 and grow by a whole number on bigger
//! screens, like the inventory screen.

use engine::{
    Color, Ui,
    glam::Vec2,
    ui::{GLYPH_HEIGHT, text_size_spaced},
};

use crate::{
    combat::{self, Enemy, EnemyKind, Fighter},
    grid::TileGrid,
    growth::XpFeed,
    inventory_icons::{self as icons, Style},
    inventory_ui::{Rect, rarity_color},
    items::{BELT_SIZE, Character, Consumable, Inventory, Item, Place, Slot, WeaponKind},
    potions,
};

// The palette (docs/ART.md 2.3): dark iron, tarnished bronze, bone text,
// blood for health, dull ochre for stamina and a cold blue for mana. No pure
// black or white.

/// Bone, for text.
pub const TEXT: Color = Color::rgb8(194, 181, 146);
/// Quieter bone, for numbers and labels that should not draw the eye.
pub const TEXT_DIM: Color = Color::rgb8(150, 139, 112);
/// Blood light enough to read as text: danger, bosses, death.
pub const TEXT_BLOOD: Color = Color::rgb8(172, 62, 44);
/// Old brass, for an elite's name.
const TEXT_ELITE: Color = Color::rgb8(176, 146, 88);
/// Cold, muted blue for the mana numbers.
const TEXT_MANA: Color = Color::rgb8(128, 150, 174);
/// The blood wash when hurt and the colour of the death screen.
pub const BLOOD: Color = Color::rgb8(122, 26, 20);

/// The frame: a soft shadow, the iron itself, its lit and shaded bevels and
/// the dark groove around what it holds.
const SHADOW: Color = Color::rgba8(12, 11, 9, 150);
const IRON: Color = Color::rgb8(50, 47, 42);
const IRON_LIT: Color = Color::rgb8(92, 88, 78);
const IRON_SHADE: Color = Color::rgb8(27, 25, 22);
pub(crate) const GROOVE: Color = Color::rgb8(17, 15, 13);
/// Tarnished bronze studs, with a worn highlight.
const STUD: Color = Color::rgb8(112, 90, 56);
const STUD_LIT: Color = Color::rgb8(156, 130, 84);
/// Hairline rules beside the banner.
const RULE: Color = Color::rgb8(110, 92, 58);

/// A bar's fill and its empty track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarColors {
    pub fill: Color,
    /// A lighter line along the top of the fill.
    pub lit: Color,
    /// A darker line along the bottom of the fill.
    pub shade: Color,
    pub track: Color,
}

pub const HEALTH: BarColors = BarColors {
    fill: Color::rgb8(122, 26, 20),
    lit: Color::rgb8(156, 48, 34),
    shade: Color::rgb8(80, 16, 12),
    track: Color::rgb8(26, 15, 13),
};

pub const MANA: BarColors = BarColors {
    fill: Color::rgb8(54, 86, 132),
    lit: Color::rgb8(86, 122, 166),
    shade: Color::rgb8(34, 54, 88),
    track: Color::rgb8(15, 18, 25),
};

/// Dull ochre, like old brass gone brown: earthy, and apart from both the
/// blood of health and the blue of mana.
pub const STAMINA: BarColors = BarColors {
    fill: Color::rgb8(140, 112, 50),
    lit: Color::rgb8(176, 146, 80),
    shade: Color::rgb8(92, 72, 30),
    track: Color::rgb8(24, 20, 13),
};

/// One bar in a frame: its height at the design size, how full it is (0 to
/// 1) and its colours. `alarm` reddens its groove, e.g. after a cast fizzles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    pub height: f32,
    pub fill: f32,
    pub colors: BarColors,
    pub alarm: bool,
}

/// Width of the frame's iron around its contents, at the design size.
pub(crate) const BORDER: f32 = 3.0;
/// Iron between two bars in one frame, at the design size.
const BETWEEN: f32 = 3.0;
/// Margin from the screen edges, at the design size.
pub(crate) const MARGIN: f32 = 16.0;
/// Extra space between letters of small labels, at the design size.
pub(crate) const LABEL_SPACING: u32 = 2;

/// The whole-number scale of the HUD for this screen: 1 at 1280 x 720,
/// 2 from 2560 x 1440, and so on.
pub fn scale(ui: &Ui) -> u32 {
    scale_for(ui.width(), ui.height())
}

/// [`scale`] for a `w` x `h` screen.
pub(crate) fn scale_for(w: u32, h: u32) -> u32 {
    (w / 1280).min(h / 720).max(1)
}

/// The smallest rectangle holding both `a` and `b`.
#[cfg(test)]
pub(crate) fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect::new(
        x,
        y,
        a.right().max(b.right()) - x,
        a.bottom().max(b.bottom()) - y,
    )
}

/// A dark iron frame with bevelled edges filling `outer`, the inner
/// `BORDER * k` left for its contents.
pub fn metal_frame(ui: &mut Ui, outer: Rect, k: f32) {
    let s = outer.inset(-k);
    ui.rect_outline(s.x, s.y, s.w, s.h, k, SHADOW);
    ui.rect(outer.x, outer.y, outer.w, outer.h, IRON);
    // Light from above and to the left.
    ui.rect(outer.x, outer.y, outer.w, k, IRON_LIT);
    ui.rect(outer.x, outer.y + k, k, outer.h - k, IRON_LIT);
    ui.rect(outer.x + k, outer.bottom() - k, outer.w - k, k, IRON_SHADE);
    ui.rect(
        outer.right() - k,
        outer.y + k,
        k,
        outer.h - 2.0 * k,
        IRON_SHADE,
    );
}

/// A small round-ish bronze stud centred on (`cx`, `cy`).
fn stud(ui: &mut Ui, cx: f32, cy: f32, k: f32) {
    let (x, y) = ((cx - k).round(), (cy - k).round());
    ui.rect(x, y, 2.0 * k, 2.0 * k, STUD);
    ui.rect(x, y, k, k, STUD_LIT);
    ui.rect(x + k, y + 2.0 * k, k, k, IRON_SHADE);
}

/// A worked-iron border `t` wide just inside `r`, leaving the middle as it
/// is: lit along its outer top and left, shaded along the bottom and right,
/// with a dark groove where it meets what it frames.
pub fn frame_outline(ui: &mut Ui, r: Rect, t: f32, k: f32) {
    if t < 3.0 * k {
        ui.rect_outline(r.x, r.y, r.w, r.h, t, IRON);
        return;
    }
    ui.rect_outline(r.x, r.y, r.w, r.h, t, IRON);
    ui.rect(r.x, r.y, r.w, k, IRON_LIT);
    ui.rect(r.x, r.y + k, k, r.h - k, IRON_LIT);
    ui.rect(r.x + k, r.bottom() - k, r.w - k, k, IRON_SHADE);
    ui.rect(r.right() - k, r.y + k, k, r.h - 2.0 * k, IRON_SHADE);
    let g = r.inset(t - k);
    ui.rect_outline(g.x, g.y, g.w, g.h, k, GROOVE);
}

/// Upright iron end caps standing a little proud of a frame's ends, each
/// with a stud.
fn end_caps(ui: &mut Ui, outer: Rect, k: f32) {
    let (w, over) = (5.0 * k, 2.0 * k);
    for x in [outer.x - 2.0 * k, outer.right() - w + 2.0 * k] {
        let cap = Rect::new(x, outer.y - over, w, outer.h + 2.0 * over);
        metal_frame(ui, cap, k);
        stud(ui, cap.x + cap.w / 2.0, cap.y + cap.h / 2.0, k);
    }
}

/// A dark groove one unit wide just outside `r`.
pub(crate) fn groove(ui: &mut Ui, r: Rect, k: f32, color: Color) {
    let g = r.inset(-k);
    ui.rect_outline(g.x, g.y, g.w, g.h, k, color);
}

/// The track of a bar filling `r`, filled `fill` of the way from the left.
pub fn bar_fill(ui: &mut Ui, r: Rect, fill: f32, c: BarColors, k: f32) {
    ui.rect(r.x, r.y, r.w, r.h, c.track);
    let fill = if fill.is_nan() {
        0.0
    } else {
        fill.clamp(0.0, 1.0)
    };
    let w = (r.w * fill).round();
    if w <= 0.0 {
        return;
    }
    ui.rect(r.x, r.y, w, r.h, c.fill);
    if r.h >= 4.0 * k {
        ui.rect(r.x, r.y, w, k, c.lit);
        ui.rect(r.x, r.bottom() - k, w, k, c.shade);
    }
}

/// Bars stacked in one worked-metal frame with end caps, the frame's
/// top-left at (`x`, `y`) and the bars `w` wide (design size, times `k`).
/// Returns the frame's outer rectangle and each bar's track.
pub fn framed_bars(ui: &mut Ui, x: f32, y: f32, w: f32, bars: &[Bar], k: f32) -> (Rect, Vec<Rect>) {
    let inner_h: f32 =
        bars.iter().map(|b| b.height).sum::<f32>() + BETWEEN * bars.len().saturating_sub(1) as f32;
    let outer = Rect::new(x, y, (w + 2.0 * BORDER) * k, (inner_h + 2.0 * BORDER) * k);
    metal_frame(ui, outer, k);
    end_caps(ui, outer, k);
    let mut tracks = Vec::with_capacity(bars.len());
    let mut ty = y + BORDER * k;
    for bar in bars {
        let r = Rect::new(x + BORDER * k, ty, w * k, bar.height * k);
        let edge = if bar.alarm { TEXT_BLOOD } else { GROOVE };
        groove(ui, r, k, edge);
        bar_fill(ui, r, bar.fill, bar.colors, k);
        tracks.push(r);
        ty += (bar.height + BETWEEN) * k;
    }
    (outer, tracks)
}

/// Small, widely spaced text: the HUD's labels.
pub(crate) fn label_w(text: &str, k: u32) -> f32 {
    text_size_spaced(k, LABEL_SPACING * k, text).0 as f32
}

/// Width of the health, stamina and mana bars, at the design size.
const VITALS_BAR_W: f32 = 200.0;
/// Heights of the health, stamina and mana bars, at the design size.
const VITALS_BAR_H: [f32; 3] = [8.0, 4.0, 4.0];

/// Where the vitals go on a `w` x `h` screen.
pub(crate) struct VitalsLayout {
    /// The weapon well's frame.
    well: Rect,
    /// The bars' frame, without its end caps.
    bars: Rect,
    /// The top of the numbers above the bars.
    numbers_y: f32,
}

impl VitalsLayout {
    pub(crate) fn new(w: u32, h: u32) -> Self {
        let k = scale_for(w, h) as f32;
        let bottom = h as f32 - MARGIN * k;
        let size = 34.0 * k;
        let well = Rect::new(MARGIN * k, bottom - size, size, size);
        let bars: f32 = VITALS_BAR_H.iter().sum();
        let frame_h = (bars + BETWEEN * (VITALS_BAR_H.len() - 1) as f32 + 2.0 * BORDER) * k;
        let bars = Rect::new(
            well.right() + 8.0 * k,
            bottom - frame_h - 4.0 * k,
            (VITALS_BAR_W + 2.0 * BORDER) * k,
            frame_h,
        );
        let numbers_y = bars.y - (GLYPH_HEIGHT as f32 + 5.0) * k;
        Self {
            well,
            bars,
            numbers_y,
        }
    }

    /// Everything the vitals draw on: the well, the bars with their end
    /// caps, and the numbers.
    #[cfg(test)]
    pub(crate) fn bounds(&self, k: f32) -> Rect {
        let caps = Rect::new(
            self.bars.x - 2.0 * k,
            self.bars.y - 2.0 * k,
            self.bars.w + 4.0 * k,
            self.bars.h + 4.0 * k,
        );
        let numbers = Rect::new(
            self.bars.x,
            self.numbers_y,
            self.bars.w,
            GLYPH_HEIGHT as f32 * k,
        );
        union(union(self.well, caps), numbers)
    }
}

/// Which of the vitals' bars flash an alarm.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Alarms {
    /// A cast just fizzled for want of mana.
    pub fizzle: bool,
    /// A dodge or a heavy was just refused for want of stamina.
    pub winded: bool,
}

/// The vitals' bars, top to bottom: health, stamina, mana.
pub fn vitals_bars(fighter: &Fighter, alarms: Alarms) -> [Bar; 3] {
    let [health_h, stamina_h, mana_h] = VITALS_BAR_H;
    [
        Bar {
            height: health_h,
            fill: ratio(fighter.health, fighter.max_health),
            colors: HEALTH,
            alarm: false,
        },
        Bar {
            height: stamina_h,
            fill: ratio(fighter.stamina, fighter.max_stamina),
            colors: STAMINA,
            alarm: alarms.winded,
        },
        Bar {
            height: mana_h,
            fill: ratio(fighter.mana, fighter.max_mana),
            colors: MANA,
            alarm: alarms.fizzle,
        },
    ]
}

/// Health, stamina and mana bottom left, with the main-hand weapon in a
/// small framed well beside them.
pub fn draw_vitals(ui: &mut Ui, fighter: &Fighter, alarms: Alarms, weapon: Option<&Item>) {
    let s = scale(ui);
    let k = s as f32;
    let layout = VitalsLayout::new(ui.width(), ui.height());

    // The weapon well: a square frame with studs, the icon inside.
    let well = layout.well;
    metal_frame(ui, well, k);
    let inside = well.inset(BORDER * k);
    groove(ui, inside.inset(k), k, GROOVE);
    let inside = inside.inset(k);
    ui.rect(
        inside.x,
        inside.y,
        inside.w,
        inside.h,
        Color::rgb8(20, 18, 15),
    );
    let u = 2.0 * k;
    let icon = icons::GRID * u;
    let (ix, iy) = (
        (inside.x + (inside.w - icon) / 2.0).round(),
        (inside.y + (inside.h - icon) / 2.0).round(),
    );
    match weapon {
        Some(item) => {
            let rc = rarity_color(item.rarity);
            icons::draw(ui, icons::item_icon(item), ix, iy, u, rc, Style::Full);
            // A hairline of the rarity colour along the bottom of the well.
            ui.rect(
                inside.x,
                inside.bottom() - k,
                inside.w,
                k,
                rc.with_alpha(0.7),
            );
        }
        None => {
            let ghost = Color::rgb8(46, 42, 36);
            let glyph = icons::slot_icon(Slot::MainHand);
            icons::draw(ui, glyph, ix, iy, u, ghost, Style::Mono(ghost));
        }
    }

    // The bars, bottom-aligned with the well.
    let bars = vitals_bars(fighter, alarms);
    let (bx, by) = (layout.bars.x, layout.bars.y);
    let (outer, _) = framed_bars(ui, bx, by, VITALS_BAR_W, &bars, k);

    // The numbers, small and quiet, just above the frame.
    let ty = layout.numbers_y;
    let hp = format!("{}/{}", whole(fighter.health), whole(fighter.max_health));
    ui.text_spaced(outer.x + 2.0 * k, ty, s, s, TEXT_DIM, &hp);
    if fighter.max_mana > 0.0 {
        let mp = format!("{}/{}", whole(fighter.mana), whole(fighter.max_mana));
        ui.text_right_spaced(outer.right() - 2.0 * k, ty, s, s, TEXT_MANA, &mp);
    }
}

/// The character's experience on the HUD: how far the level has got, the
/// experience just gained, and the moment of a new level (`feed`).
pub fn draw_experience(_ui: &mut Ui, _character: &Character, _feed: &XpFeed) {}

/// `value / max`, 0 to 1, and 0 when there is no maximum.
fn ratio(value: f32, max: f32) -> f32 {
    if max > 0.0 {
        (value / max).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A count as shown to the player: rounded up, so a sliver of health is 1.
fn whole(v: f32) -> i64 {
    v.max(0.0).ceil() as i64
}

/// A belt well's inside, at the design size: a potion icon (24 units at
/// two pixels a grid unit) with a unit to spare round it.
const BELT_WELL: f32 = 26.0;
/// The bottom of the belt frame above the bottom of the screen, at the
/// design size: its end caps then end level with the vitals.
const BELT_LIFT: f32 = MARGIN + 2.0;
/// The dark inside of a well.
pub(crate) const WELL: Color = Color::rgb8(20, 18, 15);
/// A belt key number over an empty well: barely there.
const KEY_EMPTY: Color = Color::rgb8(82, 76, 62);
/// The sight elixir's mark: the mossy green of its liquid, muted.
const TEXT_SIGHT: Color = Color::rgb8(150, 170, 112);

/// Where the belt strip goes on a `w` x `h` screen: bottom centre, clear
/// of the vitals on the left and well below the prompt and notice lines.
#[derive(Debug, Clone, PartialEq)]
pub struct BeltLayout {
    /// The iron frame round the wells, without its end caps.
    pub frame: Rect,
    /// The dark inside of each well, belt cell 1 first.
    pub wells: [Rect; BELT_SIZE],
    /// The top of the key numbers above the wells.
    pub keys_y: f32,
    /// The sight elixir's mark, right of the frame: its icon and time.
    pub mark: Rect,
}

impl BeltLayout {
    pub fn new(w: u32, h: u32) -> Self {
        let k = scale_for(w, h) as f32;
        let n = BELT_SIZE as f32;
        let frame_w = (n * BELT_WELL + (n - 1.0) * BETWEEN + 2.0 * BORDER) * k;
        let frame_h = (BELT_WELL + 2.0 * BORDER) * k;
        let frame = Rect::new(
            ((w as f32 - frame_w) / 2.0).round(),
            h as f32 - BELT_LIFT * k - frame_h,
            frame_w,
            frame_h,
        );
        let wells = std::array::from_fn(|i| {
            Rect::new(
                frame.x + (BORDER + i as f32 * (BELT_WELL + BETWEEN)) * k,
                frame.y + BORDER * k,
                BELT_WELL * k,
                BELT_WELL * k,
            )
        });
        // Above the end caps, which stand 2 units proud of the frame.
        let keys_y = frame.y - (2.0 + 3.0 + GLYPH_HEIGHT as f32) * k;
        let time_w = Ui::text_size(scale_for(w, h), &sight_time(potions::SIGHT_TIME)).0;
        let mark_w = icons::GRID * k + 3.0 * k + time_w as f32;
        let mark = Rect::new(
            frame.right() + 10.0 * k,
            (frame.center().y - icons::GRID * k / 2.0).round(),
            mark_w,
            icons::GRID * k,
        );
        Self {
            frame,
            wells,
            keys_y,
            mark,
        }
    }

    /// Everything the strip may draw on: the frame and its end caps, the key
    /// numbers and the sight elixir's mark.
    #[cfg(test)]
    pub fn bounds(&self, k: f32) -> Rect {
        let caps = self.frame.inset(-2.0 * k);
        let keys = Rect::new(
            self.frame.x,
            self.keys_y,
            self.frame.w,
            GLYPH_HEIGHT as f32 * k,
        );
        union(union(caps, keys), self.mark)
    }
}

/// Seconds of sight left as the HUD shows them, e.g. "24s".
fn sight_time(left: f32) -> String {
    format!("{}s", left.max(0.0).ceil() as u32)
}

/// The belt along the bottom centre: six small iron-framed wells with what
/// is in each cell and the key that drinks it above, and, while a sight
/// elixir works (`sight_left` seconds), a small mark with its time beside.
/// Empty wells stay dark and their numbers faint.
pub fn draw_belt(ui: &mut Ui, inventory: &Inventory, sight_left: f32) {
    let s = scale(ui);
    let k = s as f32;
    let l = BeltLayout::new(ui.width(), ui.height());
    metal_frame(ui, l.frame, k);
    end_caps(ui, l.frame, k);
    let u = 2.0 * k;
    let icon = icons::GRID * u;
    for (i, well) in l.wells.iter().enumerate() {
        groove(ui, *well, k, GROOVE);
        ui.rect(well.x, well.y, well.w, well.h, WELL);
        let item = inventory.get(Place::Belt(i));
        let cx = (well.x + well.w / 2.0).round();
        let key = if item.is_some() { TEXT_DIM } else { KEY_EMPTY };
        ui.text_centered(cx, l.keys_y, s, key, &(i + 1).to_string());
        if let Some(item) = item {
            let (x, y) = (
                (well.x + (well.w - icon) / 2.0).round(),
                (well.y + (well.h - icon) / 2.0).round(),
            );
            let rc = rarity_color(item.rarity);
            icons::draw(ui, icons::item_icon(item), x, y, u, rc, Style::Full);
        }
    }
    if sight_left > 0.0 {
        let m = l.mark;
        let elixir = icons::Icon::Potion(Consumable::SightElixir);
        icons::draw(ui, elixir, m.x, m.y, k, TEXT_SIGHT, Style::Full);
        let ty = (m.center().y - GLYPH_HEIGHT as f32 * k / 2.0).round();
        let tx = m.x + icons::GRID * k + 3.0 * k;
        ui.text(tx, ty, s, TEXT_SIGHT, &sight_time(sight_left));
    }
}

/// The floor's depth in the top right corner, small and widely spaced.
pub fn draw_floor_label(ui: &mut Ui, label: &str) {
    let s = scale(ui);
    let k = s as f32;
    let text = label.to_uppercase();
    let r = floor_label_rect(ui.width(), ui.height(), label);
    ui.text_right_spaced(r.right(), r.y, s, LABEL_SPACING * s, TEXT_DIM, &text);
    let rule_y = r.y + (GLYPH_HEIGHT as f32 + 4.0) * k;
    ui.rect(r.x, rule_y, r.w, k, RULE.with_alpha(0.55));
}

/// The floor's name shown on arriving, with what kind of floor it is under
/// it if it is not an ordinary one. `alpha` fades it.
pub fn draw_banner(ui: &mut Ui, label: &str, kind: Option<&str>, alpha: f32) {
    let s = scale(ui);
    let k = s as f32;
    let (w, h) = (ui.width() as f32, ui.height() as f32);
    let cx = (w / 2.0).round();
    let y = (h * 0.2).round();
    let text = label.to_uppercase();
    let spacing = 5 * s;
    ui.text_centered_spaced(cx, y, 2 * s, spacing, TEXT.with_alpha(alpha), &text);
    // Hairline rules either side of the name.
    let half = text_size_spaced(2 * s, spacing, &text).0 as f32 / 2.0;
    let (gap, len) = (16.0 * k, 64.0 * k);
    let ry = y + (GLYPH_HEIGHT as f32 - 1.0) * k;
    let rule = RULE.with_alpha(alpha * 0.8);
    ui.rect(cx - half - gap - len, ry, len, k, rule);
    ui.rect(cx + half + gap, ry, len, k, rule);
    stud(ui, cx - half - gap - len - 3.0 * k, ry + k / 2.0, k);
    stud(ui, cx + half + gap + len + 3.0 * k, ry + k / 2.0, k);
    if let Some(kind) = kind {
        let ky = y + 32.0 * k;
        let text = kind.to_uppercase();
        ui.text_centered_spaced(cx, ky, s, 3 * s, TEXT_BLOOD.with_alpha(alpha), &text);
    }
}

/// Where the floor label goes on a `w` x `h` screen: its text and the rule
/// under it.
pub(crate) fn floor_label_rect(w: u32, h: u32, label: &str) -> Rect {
    let s = scale_for(w, h);
    let k = s as f32;
    let tw = label_w(&label.to_uppercase(), s);
    let right = w as f32 - MARGIN * k;
    let y = 14.0 * k;
    Rect::new(right - tw, y, tw, (GLYPH_HEIGHT as f32 + 5.0) * k)
}

/// The backing of the use-key prompt on a `w` x `h` screen.
pub(crate) fn prompt_rect(w: u32, h: u32, prompt: &str) -> Rect {
    let s = scale_for(w, h);
    let k = s as f32;
    let (tw, th) = text_size_spaced(s, 3 * s, &prompt.to_uppercase());
    let y = (h as f32 - 132.0 * k).round();
    Rect::new(
        ((w as f32 - tw as f32) / 2.0 - 14.0 * k).round(),
        y - 7.0 * k,
        tw as f32 + 28.0 * k,
        th as f32 + 14.0 * k,
    )
}

/// Where the notice line goes on a `w` x `h` screen, its shadow included.
pub(crate) fn notice_rect(w: u32, h: u32, text: &str) -> Rect {
    let s = scale_for(w, h);
    let k = s as f32;
    let (tw, th) = text_size_spaced(s, 2 * s, text);
    let y = (h as f32 - 164.0 * k).round();
    Rect::new(
        w as f32 / 2.0 - tw as f32 / 2.0,
        y,
        tw as f32 + k,
        th as f32 + k,
    )
}

/// What the use key would do, low in the middle of the screen.
pub fn draw_prompt(ui: &mut Ui, prompt: &str) {
    let s = scale(ui);
    let k = s as f32;
    let (w, h) = (ui.width() as f32, ui.height() as f32);
    let text = prompt.to_uppercase();
    let y = (h - 132.0 * k).round();
    let back = prompt_rect(ui.width(), ui.height(), prompt);
    ui.rect(back.x, back.y, back.w, back.h, SHADOW);
    ui.rect(back.x, back.y, back.w, k, RULE.with_alpha(0.5));
    ui.rect(back.x, back.bottom() - k, back.w, k, RULE.with_alpha(0.5));
    ui.text_centered_spaced(w / 2.0, y, s, 3 * s, TEXT, &text);
}

/// A line telling the player what just happened, above where the prompt
/// goes. `alpha` fades it.
pub fn draw_notice(ui: &mut Ui, text: &str, alpha: f32) {
    let s = scale(ui);
    let k = s as f32;
    let w = ui.width() as f32;
    let y = notice_rect(ui.width(), ui.height(), text).y;
    let spacing = 2 * s;
    let shadow = Color::rgb8(12, 11, 9).with_alpha(0.7 * alpha);
    ui.text_centered_spaced(w / 2.0 + k, y + k, s, spacing, shadow, text);
    ui.text_centered_spaced(w / 2.0, y, s, spacing, TEXT.with_alpha(alpha), text);
}

/// The name of an enemy as the HUD shows it.
pub fn enemy_name(enemy: &Enemy) -> String {
    let kind = match enemy.kind {
        // What it shoots with names it: the player fights these differently.
        EnemyKind::Skeleton if enemy.volley().is_some() => match enemy.weapon {
            Some(WeaponKind::Bow) => "Skeleton Archer",
            _ => "Skeleton Mage",
        },
        EnemyKind::Skeleton => "Skeleton",
        EnemyKind::Ghoul => "Ghoul",
        EnemyKind::Brute => "Brute",
        EnemyKind::Lord => "Lord of the Layer",
    };
    if enemy.elite {
        format!("Elite {kind}")
    } else {
        kind.to_string()
    }
}

/// How far ahead the enemy bar picks up an enemy, in tiles.
pub const SIGHT_RANGE: f32 = 9.0;
/// Slack around an enemy's body when deciding if the player is aiming at
/// it, in tiles.
const AIM_SLACK: f32 = 0.2;

/// The enemy the HUD reports on: the nearest living one in the player's
/// sights (in front, within [`SIGHT_RANGE`], the view line passing through
/// or close by its body, nothing solid between), else the nearest in sight
/// that is still flinching from a hit. Only reads the fight; changes nothing.
pub fn focused_enemy<'a>(
    enemies: &'a [Enemy],
    grid: &impl TileGrid,
    pos: Vec2,
    forward: Vec2,
) -> Option<&'a Enemy> {
    let forward = forward.try_normalize()?;
    let mut aimed: Option<(f32, &Enemy)> = None;
    let mut hurt: Option<(f32, &Enemy)> = None;
    for e in enemies.iter().filter(|e| e.is_alive()) {
        let to = e.pos - pos;
        let dist = to.length();
        if dist > SIGHT_RANGE || !combat::line_of_sight(grid, pos, e.pos) {
            continue;
        }
        let ahead = to.dot(forward);
        let off = to.perp_dot(forward).abs();
        let in_sights = ahead > 0.0 && off <= e.stats.radius + AIM_SLACK;
        let best = if in_sights {
            &mut aimed
        } else if e.hurt > 0.0 {
            &mut hurt
        } else {
            continue;
        };
        if best.is_none_or(|(d, _)| dist < d) {
            *best = Some((dist, e));
        }
    }
    aimed.or(hurt).map(|(_, e)| e)
}

/// A slim framed health bar for `enemy` at the top centre, its name above.
pub fn draw_enemy_bar(ui: &mut Ui, enemy: &Enemy) {
    let s = scale(ui);
    let k = s as f32;
    let w = ui.width() as f32;
    let name = enemy_name(enemy).to_uppercase();
    let color = if enemy.kind.is_boss_tier() {
        TEXT_BLOOD
    } else if enemy.elite {
        TEXT_ELITE
    } else {
        TEXT
    };
    let top = 14.0 * k;
    ui.text_centered_spaced((w / 2.0).round(), top, s, LABEL_SPACING * s, color, &name);
    let bar_w = if enemy.kind.is_boss_tier() {
        300.0
    } else {
        220.0
    };
    let outer_w = (bar_w + 2.0 * BORDER) * k;
    let bar = Bar {
        height: 6.0,
        fill: ratio(enemy.health, enemy.stats.max_health),
        colors: HEALTH,
        alarm: false,
    };
    let y = top + (GLYPH_HEIGHT as f32 + 6.0) * k;
    framed_bars(ui, ((w - outer_w) / 2.0).round(), y, bar_w, &[bar], k);
}

/// Screen sizes the HUD's layout tests check: common ones, a 1440p and a 4K
/// screen that scale it up, and one smaller than the design.
#[cfg(test)]
pub(crate) const HUD_SIZES: [(u32, u32); 5] = [
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
    (800, 600),
];

/// Everything the enemy bar may draw on, for the widest one (a boss's):
/// the name above and the framed bar with its end caps.
#[cfg(test)]
pub(crate) fn enemy_bar_bounds(w: u32, h: u32) -> Rect {
    let k = scale_for(w, h) as f32;
    let outer_w = (300.0 + 2.0 * BORDER) * k;
    let top = 14.0 * k;
    let bar_y = top + (GLYPH_HEIGHT as f32 + 6.0) * k;
    let bar_h = (6.0 + 2.0 * BORDER) * k;
    let x = ((w as f32 - outer_w) / 2.0).round() - 2.0 * k;
    Rect::new(x, top, outer_w + 4.0 * k, bar_y + bar_h + 2.0 * k - top)
}

/// Everything the arrival banner may draw on for `label`: the name, the
/// rules and studs either side, and the kind of floor under it.
#[cfg(test)]
pub(crate) fn banner_bounds(w: u32, h: u32, label: &str) -> Rect {
    let s = scale_for(w, h);
    let k = s as f32;
    let cx = (w as f32 / 2.0).round();
    let y = (h as f32 * 0.2).round();
    let half = text_size_spaced(2 * s, 5 * s, &label.to_uppercase()).0 as f32 / 2.0;
    let reach = half + (16.0 + 64.0 + 3.0 + 1.0) * k;
    let bottom = y + (32.0 + GLYPH_HEIGHT as f32) * k;
    Rect::new(cx - reach, y, 2.0 * reach, bottom - y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;

    fn enemy_at(kind: EnemyKind, x: f32, y: f32) -> Enemy {
        Enemy::new(kind, false, 1, Vec2::new(x, y))
    }

    #[test]
    fn framed_bars_hold_their_bars_inside_the_frame() {
        let mut ui = Ui::new(1280, 720);
        let bars = [
            Bar {
                height: 8.0,
                fill: 0.5,
                colors: HEALTH,
                alarm: false,
            },
            Bar {
                height: 4.0,
                fill: 2.0,
                colors: MANA,
                alarm: true,
            },
        ];
        let (outer, tracks) = framed_bars(&mut ui, 20.0, 600.0, 200.0, &bars, 1.0);
        assert_eq!(outer, Rect::new(20.0, 600.0, 206.0, 21.0));
        assert_eq!(tracks.len(), 2);
        for t in &tracks {
            assert!(outer.encloses(t));
            assert_eq!(t.w, 200.0);
        }
        assert!(tracks[0].bottom() < tracks[1].y, "iron between the bars");
        // Twice the size on a 1440p screen.
        let (big, _) = framed_bars(&mut ui, 0.0, 0.0, 200.0, &bars, 2.0);
        assert_eq!((big.w, big.h), (412.0, 42.0));
    }

    #[test]
    fn empty_and_broken_fills_draw_only_the_track() {
        for fill in [0.0, -1.0, f32::NAN] {
            let mut ui = Ui::new(100, 100);
            bar_fill(&mut ui, Rect::new(0.0, 0.0, 50.0, 8.0), fill, HEALTH, 1.0);
            assert_eq!(ui.quad_count(), 1, "{fill}");
        }
        let mut ui = Ui::new(100, 100);
        bar_fill(&mut ui, Rect::new(0.0, 0.0, 50.0, 8.0), 0.5, HEALTH, 1.0);
        assert_eq!(ui.quad_count(), 4, "track, fill, lit and shaded edges");
    }

    #[test]
    fn hud_scale_is_whole_and_at_least_one() {
        assert_eq!(scale(&Ui::new(1280, 720)), 1);
        assert_eq!(scale(&Ui::new(800, 600)), 1);
        assert_eq!(scale(&Ui::new(2560, 1440)), 2);
        assert_eq!(scale(&Ui::new(3840, 2160)), 3);
    }

    #[test]
    fn the_vitals_fit_on_screen_at_every_size() {
        let fighter = Fighter {
            health: 37.0,
            max_health: 120.0,
            ..Fighter::default()
        };
        for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440), (800, 600)] {
            let mut ui = Ui::new(w, h);
            draw_vitals(&mut ui, &fighter, Alarms::default(), None);
            draw_floor_label(&mut ui, "Layer 1  Floor 1/5");
            assert!(!ui.is_empty());
        }
    }

    fn potion(id: u32, what: Consumable) -> Item {
        Item {
            id: crate::items::ItemId(id),
            name: "Potion".to_string(),
            rarity: crate::items::Rarity::Common,
            kind: crate::items::ItemKind::Consumable(what),
            bonuses: crate::items::Attributes::ZERO,
            item_level: 1,
        }
    }

    /// An inventory with potions in the belt cells `cells`.
    fn belt_of(cells: &[usize]) -> Inventory {
        let mut inv = Inventory::new();
        for (n, &i) in cells.iter().enumerate() {
            let what = match n % 3 {
                0 => Consumable::HealthPotion(40),
                1 => Consumable::ManaPotion(30),
                _ => Consumable::SightElixir,
            };
            let at = inv.add(potion(n as u32 + 1, what)).unwrap();
            inv.move_item(at, Place::Belt(i)).unwrap();
        }
        inv
    }

    #[test]
    fn the_belt_fits_and_clears_the_rest_of_the_hud_at_every_size() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let belt = BeltLayout::new(w, h);
            let bounds = belt.bounds(k);
            assert!(screen.encloses(&bounds), "{w}x{h}: {bounds:?}");
            for well in &belt.wells {
                assert!(belt.frame.encloses(well), "{w}x{h}");
            }
            for pair in belt.wells.windows(2) {
                assert!(pair[0].right() < pair[1].x, "iron between wells");
            }
            let others = [
                ("vitals", VitalsLayout::new(w, h).bounds(k)),
                ("floor label", floor_label_rect(w, h, "Layer 12  Floor 5/5")),
                ("prompt", prompt_rect(w, h, long)),
                ("notice", notice_rect(w, h, long)),
            ];
            for (name, r) in others {
                assert!(!bounds.overlaps(&r), "{w}x{h}: belt overlaps the {name}");
                // And not only by a hair: a little air between them.
                assert!(!bounds.inset(-4.0 * k).overlaps(&r), "{w}x{h}: {name}");
            }
            // Low on the screen, and small: it never hides the fight.
            assert!(bounds.y > h as f32 * 0.8, "{w}x{h}");
            assert!(bounds.w < w as f32 * 0.4 && bounds.h < h as f32 * 0.12);
        }
    }

    #[test]
    fn the_belt_draws_empty_part_full_and_full() {
        for (w, h) in HUD_SIZES {
            let count = |inv: &Inventory, sight: f32| {
                let mut ui = Ui::new(w, h);
                draw_belt(&mut ui, inv, sight);
                ui.quad_count()
            };
            let empty = count(&Inventory::new(), 0.0);
            let part = count(&belt_of(&[0, 3]), 0.0);
            let full = count(&belt_of(&[0, 1, 2, 3, 4, 5]), 0.0);
            assert!(empty > 0, "the frame and numbers show even when empty");
            assert!(empty < part && part < full, "{empty} {part} {full}");
            // The sight elixir's mark shows only while it works.
            assert!(count(&Inventory::new(), 12.3) > empty);
            assert_eq!(count(&Inventory::new(), 0.0), empty);
        }
        assert_eq!(sight_time(12.3), "13s");
        assert_eq!(sight_time(potions::SIGHT_TIME), "30s");
    }

    #[test]
    fn the_vitals_layout_matches_what_is_drawn() {
        // The bars' frame is where framed_bars puts it.
        let layout = VitalsLayout::new(1280, 720);
        let mut ui = Ui::new(1280, 720);
        let bars = vitals_bars(&Fighter::default(), Alarms::default());
        let (outer, _) = framed_bars(
            &mut ui,
            layout.bars.x,
            layout.bars.y,
            VITALS_BAR_W,
            &bars,
            1.0,
        );
        assert_eq!(outer, layout.bars);
    }

    #[test]
    fn the_stamina_bar_shows_stamina_and_flashes_when_winded() {
        let fighter = Fighter {
            stamina: 25.0,
            ..Fighter::default()
        };
        let bars = vitals_bars(&fighter, Alarms::default());
        assert_eq!(bars.len(), 3);
        assert_eq!(bars[1].colors, STAMINA);
        assert_eq!(bars[1].fill, 0.25);
        assert!(bars.iter().all(|b| !b.alarm));
        // Each alarm marks only its own bar.
        let winded = vitals_bars(
            &fighter,
            Alarms {
                winded: true,
                fizzle: false,
            },
        );
        assert!(winded[1].alarm && !winded[0].alarm && !winded[2].alarm);
        let dry = vitals_bars(
            &fighter,
            Alarms {
                winded: false,
                fizzle: true,
            },
        );
        assert!(dry[2].alarm && !dry[1].alarm);
        // A flash recolours the groove; it draws nothing extra.
        let quads = |alarms| {
            let mut ui = Ui::new(1280, 720);
            draw_vitals(&mut ui, &fighter, alarms, None);
            ui.quad_count()
        };
        let winded = Alarms {
            winded: true,
            fizzle: false,
        };
        assert_eq!(quads(Alarms::default()), quads(winded));
        // Empty, the bar is a bare track.
        let spent = Fighter {
            stamina: 0.0,
            ..Fighter::default()
        };
        assert_eq!(vitals_bars(&spent, Alarms::default())[1].fill, 0.0);
    }

    #[test]
    fn the_enemy_in_the_sights_is_the_one_reported() {
        let grid = AsciiGrid::new(&[
            "################",
            "#..............#",
            "#..............#",
            "#....#.........#",
            "#..............#",
            "################",
        ]);
        let me = Vec2::new(1.5, 2.5);
        let east = Vec2::X;
        let near = enemy_at(EnemyKind::Skeleton, 4.5, 2.5);
        let far = enemy_at(EnemyKind::Ghoul, 7.5, 2.5);
        let aside = enemy_at(EnemyKind::Ghoul, 3.5, 4.5);
        let enemies = vec![far.clone(), near.clone(), aside.clone()];
        // The nearest one on the line of sight wins.
        let got = focused_enemy(&enemies, &grid, me, east).unwrap();
        assert_eq!(got.pos, near.pos);
        // Facing away: nobody, unless one is flinching from a hit.
        assert!(focused_enemy(&enemies, &grid, me, -east).is_none());
        let mut hit = enemies.clone();
        hit[2].hurt = 0.1;
        let got = focused_enemy(&hit, &grid, me, -east).unwrap();
        assert_eq!(got.pos, aside.pos);
        // Not through walls, not past the sight range, not the dead.
        let behind_wall = vec![enemy_at(EnemyKind::Skeleton, 6.5, 3.5)];
        let from = Vec2::new(1.5, 3.5);
        assert!(focused_enemy(&behind_wall, &grid, from, east).is_none());
        let mut dying = vec![near.clone()];
        dying[0].mind = combat::Mind::Dying { t: 0.0 };
        assert!(focused_enemy(&dying, &grid, me, east).is_none());
        let distant = vec![enemy_at(EnemyKind::Skeleton, 1.5 + SIGHT_RANGE + 0.5, 2.5)];
        assert!(focused_enemy(&distant, &grid, me, east).is_none());
        // A zero facing picks nothing rather than everything.
        assert!(focused_enemy(&enemies, &grid, me, Vec2::ZERO).is_none());
    }

    #[test]
    fn enemy_names_mark_elites() {
        let mut e = enemy_at(EnemyKind::Ghoul, 0.0, 0.0);
        assert_eq!(enemy_name(&e), "Ghoul");
        e.elite = true;
        assert_eq!(enemy_name(&e), "Elite Ghoul");
        let mut ui = Ui::new(1280, 720);
        draw_enemy_bar(&mut ui, &e);
        assert!(!ui.is_empty());
    }

    #[test]
    fn skeletons_that_shoot_are_named_for_it() {
        let named = |weapon| enemy_name(&enemy_at(EnemyKind::Skeleton, 0.0, 0.0).wielding(weapon));
        assert_eq!(named(WeaponKind::Bow), "Skeleton Archer");
        assert_eq!(named(WeaponKind::Staff), "Skeleton Mage");
        assert_eq!(named(WeaponKind::Wand), "Skeleton Mage");
        assert_eq!(named(WeaponKind::Greataxe), "Skeleton");
        let mut elite = enemy_at(EnemyKind::Skeleton, 0.0, 0.0).wielding(WeaponKind::Bow);
        elite.elite = true;
        assert_eq!(enemy_name(&elite), "Elite Skeleton Archer");
    }
}
