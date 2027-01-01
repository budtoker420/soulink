//! The heads-up display: slim health, stamina and mana bars in a dark worked-metal
//! frame at the bottom left with the held weapon beside them, the belt's
//! six potion wells at the bottom centre and the trained skills' wells
//! beside them, the floor's depth in the top
//! right, the arrival banner and prompts, the character's experience and
//! level, the gauge of a trait that keeps a count over the level and over
//! that the enchants worn that keep one too, their
//! purse under the minimap, the two rests and the buff they leave in the
//! bottom right corner, and a matching bar for the enemy
//! in the player's sights at the top centre (art direction 2.6).
//!
//! Everything is built from the UI layer's flat rectangles and bitmap text.
//! The sizes are designed at 1280 x 720 and grow by a whole number on bigger
//! screens, like the inventory screen; on one under [`LEAST`] it is all
//! shrunk to fit.

use engine::{
    Color, Ui,
    glam::Vec2,
    ui::{GLYPH_HEIGHT, text_size, text_size_spaced},
};

use crate::{
    combat::{
        self, Enemy, Fighter, IRON_TIME, PENT_TIME, SECOND_NATURE_TIME, Swing, UNSEEN_TIME,
        rules::{EDGE_CAP, WARD_CAP},
    },
    enchants::{self, Enchant, Worn},
    etching::{self, Mark},
    grid::TileGrid,
    growth::{LEVEL_UP_TIME, XpFeed},
    inventory_icons::{self as icons, Style},
    inventory_ui::{Rect, item_color},
    items::{BELT_SIZE, Character, Consumable, Inventory, Item, Place, Slot},
    potions, rest,
    sigils::{self, Sigil},
    skills::{KEY_NAMES, Refusal, SLOTS, Skill},
    textures::panels,
    trim,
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

/// Pale old bone, near the palette's ash: quiet, and apart from the blood,
/// ochre and blue of the vitals above it.
pub const EXPERIENCE: BarColors = BarColors {
    fill: Color::rgb8(146, 140, 116),
    lit: Color::rgb8(190, 182, 150),
    shade: Color::rgb8(98, 94, 76),
    track: Color::rgb8(22, 21, 18),
};

// The trait gauges' colours, one to a trait that keeps a count, each apart
// from the vitals' blood, ochre and blue and the experience's bone.

/// Rage stored (Bloodinfused): a dark, clotted crimson, deeper and cooler
/// than the health bar's blood beside it.
pub const RAGE: BarColors = BarColors {
    fill: Color::rgb8(104, 20, 32),
    lit: Color::rgb8(140, 40, 52),
    shade: Color::rgb8(66, 12, 20),
    track: Color::rgb8(24, 12, 14),
};

/// Rage loosed and burning: the palette's Molten, redder and duller than
/// ember, the store catching fire.
pub const FRENZY: BarColors = BarColors {
    fill: Color::rgb8(185, 85, 50),
    lit: Color::rgb8(222, 128, 74),
    shade: Color::rgb8(128, 52, 28),
    track: Color::rgb8(30, 16, 11),
};

/// Kills stacked (Alexithymia): worn steel, cold and grey, the feeling gone
/// out of it.
pub const KILLS: BarColors = BarColors {
    fill: Color::rgb8(104, 110, 110),
    lit: Color::rgb8(142, 148, 146),
    shade: Color::rgb8(66, 70, 70),
    track: Color::rgb8(18, 19, 19),
};

/// Surges taken (Powersurge): a dusky violet near the palette's moon ring,
/// magic, and apart from the mana bar's blue.
pub const SURGE: BarColors = BarColors {
    fill: Color::rgb8(108, 88, 148),
    lit: Color::rgb8(146, 126, 184),
    shade: Color::rgb8(68, 54, 98),
    track: Color::rgb8(19, 16, 26),
};

/// Ironfist's floors: the dull bronze of a knuckle band.
pub const FLOORS: BarColors = BarColors {
    fill: Color::rgb8(140, 104, 62),
    lit: Color::rgb8(182, 142, 92),
    shade: Color::rgb8(92, 66, 38),
    track: Color::rgb8(24, 19, 14),
};

/// A flintlock's reload: powder and brass smoke, a pale straw grey.
pub const SHOT: BarColors = BarColors {
    fill: Color::rgb8(128, 122, 96),
    lit: Color::rgb8(176, 168, 132),
    shade: Color::rgb8(80, 76, 58),
    track: Color::rgb8(22, 21, 17),
};

impl BarColors {
    /// The same colours with the fill and its edges faded by `alpha` over
    /// the track: a bar at rest.
    pub fn faded(self, alpha: f32) -> Self {
        Self {
            fill: self.fill.with_alpha(alpha),
            lit: self.lit.with_alpha(alpha),
            shade: self.shade.with_alpha(alpha),
            track: self.track,
        }
    }
}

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

/// The least screen the HUD is laid out on: on a smaller one its parts would
/// run into each other.
pub const LEAST: (u32, u32) = (760, 520);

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
    stud_faded(ui, cx, cy, k, 1.0);
}

/// [`stud`], faded by `alpha`.
fn stud_faded(ui: &mut Ui, cx: f32, cy: f32, k: f32, alpha: f32) {
    let (x, y) = ((cx - k).round(), (cy - k).round());
    ui.rect(x, y, 2.0 * k, 2.0 * k, STUD.with_alpha(alpha));
    ui.rect(x, y, k, k, STUD_LIT.with_alpha(alpha));
    ui.rect(x + k, y + 2.0 * k, k, k, IRON_SHADE.with_alpha(alpha));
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
    if r.h >= 4.0 * k {
        trim::whole(ui, panels::BAR, Rect::new(r.x, r.y, w, r.h), c.lit);
    } else {
        ui.rect(r.x, r.y, w, r.h, c.fill);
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

/// Extra space between letters of numbers and running text, in font
/// pixels: the HUD's own numbers, one apart.
pub(crate) const PLAIN_SPACING: u32 = 1;

/// One of the HUD's ways of lettering text: a whole-number size and the
/// extra pixels between letters. It always writes in capitals, as the HUD
/// does, so the full screens drawn over the game (the inventory, the pause
/// screen) read as the same hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Lettering {
    pub scale: u32,
    pub spacing: u32,
}

impl Lettering {
    /// The HUD's small, widely spaced labels, at pixel scale `k`.
    pub(crate) const fn label(k: u32) -> Self {
        Self {
            scale: k,
            spacing: LABEL_SPACING * k,
        }
    }

    /// Numbers and running text at `size` times the font, spaced as the
    /// HUD's numbers are: [`PLAIN_SPACING`] font pixels apart.
    pub(crate) const fn plain(size: u32) -> Self {
        Self {
            scale: size,
            spacing: PLAIN_SPACING * size,
        }
    }

    /// The arrival banner's lettering, at pixel scale `k`: twice the
    /// labels' size and widely spaced, for titles and headings.
    pub(crate) const fn title(k: u32) -> Self {
        Self {
            scale: TITLE_SCALE * k,
            spacing: TITLE_SPACING * k,
        }
    }

    /// Width in pixels of `text` in this lettering, as drawn (capitals).
    pub(crate) fn width(self, text: &str) -> f32 {
        text_size_spaced(self.scale, self.spacing, &text.to_uppercase()).0 as f32
    }

    /// Height in pixels of one line.
    pub(crate) fn height(self) -> f32 {
        (GLYPH_HEIGHT * self.scale.max(1)) as f32
    }

    /// `text` cut down with ".." so it is at most `max_w` pixels wide.
    pub(crate) fn fit(self, text: &str, max_w: f32) -> String {
        if self.width(text) <= max_w {
            return text.to_string();
        }
        // No letter is less than a pixel wide, and a damaged save can have
        // megabytes of them.
        let mut s: String = text.chars().take(max_w as usize).collect();
        while s.pop().is_some() {
            let candidate = format!("{}..", s.trim_end());
            if self.width(&candidate) <= max_w {
                return candidate;
            }
        }
        String::new()
    }

    /// `text` in capitals with its top-left corner at (`x`, `y`).
    pub(crate) fn draw(self, ui: &mut Ui, x: f32, y: f32, color: Color, text: &str) {
        let text = text.to_uppercase();
        ui.text_spaced(x, y, self.scale, self.spacing, color, &text);
    }

    /// As [`Lettering::draw`], centred on `cx`.
    pub(crate) fn draw_centered(self, ui: &mut Ui, cx: f32, y: f32, color: Color, text: &str) {
        let text = text.to_uppercase();
        ui.text_centered_spaced(cx, y, self.scale, self.spacing, color, &text);
    }

    /// As [`Lettering::draw`], ending at `right`.
    pub(crate) fn draw_right(self, ui: &mut Ui, right: f32, y: f32, color: Color, text: &str) {
        let text = text.to_uppercase();
        ui.text_right_spaced(right, y, self.scale, self.spacing, color, &text);
    }
}

/// Width of the health, stamina and mana bars, at the design size.
const VITALS_BAR_W: f32 = 200.0;
/// Heights of the health, stamina and mana bars, at the design size.
const VITALS_BAR_H: [f32; 3] = [8.0, 4.0, 4.0];
/// Height of the experience bar, the last and slimmest in the vitals'
/// frame, at the design size.
const XP_BAR_H: f32 = 2.0;
/// From the top of one small line of the HUD's lettering to the next, when
/// they stack over the level, at the design size.
const HUD_LINE: f32 = GLYPH_HEIGHT as f32 + 4.0;

/// Where the vitals go on a `w` x `h` screen.
pub(crate) struct VitalsLayout {
    /// The weapon well's frame.
    well: Rect,
    /// The bars' frame, without its end caps.
    bars: Rect,
    /// The top of the numbers above the bars.
    numbers_y: f32,
    /// The experience bar's track, along the bottom of the bars' frame.
    xp: Rect,
}

impl VitalsLayout {
    pub(crate) fn new(w: u32, h: u32) -> Self {
        let k = scale_for(w, h) as f32;
        let bottom = h as f32 - MARGIN * k;
        let size = 34.0 * k;
        let well = Rect::new(MARGIN * k, bottom - size, size, size);
        let bars: f32 = VITALS_BAR_H.iter().sum::<f32>() + XP_BAR_H;
        let frame_h = (bars + BETWEEN * VITALS_BAR_H.len() as f32 + 2.0 * BORDER) * k;
        let bars = Rect::new(
            well.right() + 8.0 * k,
            bottom - frame_h - 4.0 * k,
            (VITALS_BAR_W + 2.0 * BORDER) * k,
            frame_h,
        );
        let numbers_y = bars.y - (GLYPH_HEIGHT as f32 + 5.0) * k;
        let xp = Rect::new(
            bars.x + BORDER * k,
            bars.bottom() - (BORDER + XP_BAR_H) * k,
            VITALS_BAR_W * k,
            XP_BAR_H * k,
        );
        Self {
            well,
            bars,
            numbers_y,
            xp,
        }
    }

    /// What the vitals draw on, piece by piece: the well, the bars with
    /// their end caps, and the numbers.
    #[cfg(test)]
    pub(crate) fn parts(&self, k: f32) -> [Rect; 3] {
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
        [self.well, caps, numbers]
    }

    /// Everything the vitals draw on: the well, the bars with their end
    /// caps, and the numbers.
    #[cfg(test)]
    pub(crate) fn bounds(&self, k: f32) -> Rect {
        let [well, caps, numbers] = self.parts(k);
        union(union(well, caps), numbers)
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

/// Everything in the vitals' frame, top to bottom: health, stamina, mana,
/// and the experience bar's empty track ([`draw_experience`] fills it).
fn vitals_frame_bars(fighter: &Fighter, alarms: Alarms) -> [Bar; 4] {
    let [health, stamina, mana] = vitals_bars(fighter, alarms);
    let xp = Bar {
        height: XP_BAR_H,
        fill: 0.0,
        colors: EXPERIENCE,
        alarm: false,
    };
    [health, stamina, mana, xp]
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
            let rc = item_color(item);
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
    let bars = vitals_frame_bars(fighter, alarms);
    let (bx, by) = (layout.bars.x, layout.bars.y);
    let (outer, tracks) = framed_bars(ui, bx, by, VITALS_BAR_W, &bars, k);
    // A Ward lies over the end of the health it guards.
    if let Some([from, to]) = ward_span(fighter)
        && let Some(r) = tracks.first()
    {
        let (x, end) = (r.x + (from * r.w).round(), r.x + (to * r.w).round());
        ui.rect(x, r.y, end - x, r.h, WARDED.fill.with_alpha(0.75));
        ui.rect(x, r.y, end - x, k, WARDED.lit);
    }

    // The numbers, small and quiet, just above the frame.
    let ty = layout.numbers_y;
    let hp = format!("{}/{}", whole(fighter.health), whole(fighter.max_health));
    ui.text_spaced(outer.x + 2.0 * k, ty, s, s, TEXT_DIM, &hp);
    if fighter.max_mana > 0.0 {
        let mp = format!("{}/{}", whole(fighter.mana), whole(fighter.max_mana));
        ui.text_right_spaced(outer.right() - 2.0 * k, ty, s, s, TEXT_MANA, &mp);
    }
}

/// Where on the health bar `fighter`'s Ward lies, as shares of it: on from
/// where the health ends, and back over it where the bar is too short.
fn ward_span(fighter: &Fighter) -> Option<[f32; 2]> {
    let ward = share(fighter.knack.ward, fighter.max_health);
    let to = (share(fighter.health, fighter.max_health) + ward).min(1.0);
    (ward > 0.0).then_some([to - ward, to])
}

/// Seconds the experience just gained takes to fade out, at the end of its
/// time on show.
const GAIN_FADE: f32 = 0.8;
/// Seconds the level-up moment takes to fade in, and to fade out at the end.
const LEVEL_UP_IN: f32 = 0.25;
const LEVEL_UP_OUT: f32 = 1.2;
/// How far under the top of the arrival banner the level-up moment goes,
/// at the design size: clear of the banner and the kind of floor under it.
const LEVEL_UP_BELOW_BANNER: f32 = 60.0;

/// Where the experience goes on a `w` x `h` screen: the bar along the
/// bottom of the vitals' frame, the level over the weapon well, the points
/// waiting and the experience just gained beside the frame (above the level
/// instead when the belt leaves no room there, and above the trait's gauge
/// too when there is one), and the moment of a new level under where the
/// arrival banner goes.
pub(crate) struct ExperienceLayout {
    /// The bar's track: the last one in the vitals' frame.
    pub bar: Rect,
    /// The top-left of the level.
    level: (f32, f32),
    /// Where the lines beside the frame start, and how far they may reach:
    /// short of the belt by a little air.
    side_x: f32,
    side_end: f32,
    /// The tops of the lines beside the frame: the points waiting, level
    /// with the frame's top, and the experience just gained, level with its
    /// bottom and so with the bar.
    side_points_y: f32,
    side_gain_y: f32,
    /// The tops of the same lines when there is no room beside the frame:
    /// stacked above the level.
    above_points_y: f32,
    above_gain_y: f32,
    /// The top of the level-up moment's lettering.
    pub moment_y: f32,
    scale: u32,
}

impl ExperienceLayout {
    /// The layout for a character whose trait shows no gauge.
    #[cfg(test)]
    pub(crate) fn new(w: u32, h: u32) -> Self {
        Self::with_gauge(w, h, false)
    }

    /// The layout with or without the trait's `gauge` over the level
    /// ([`TraitLayout`]): the lines stacked above the level, when they go
    /// there, go above the gauge instead.
    #[cfg(test)]
    pub(crate) fn with_gauge(w: u32, h: u32, gauge: bool) -> Self {
        Self::with_over(w, h, gauge as usize)
    }

    /// The layout with `over` lines of the HUD's own stacked over the level
    /// (the trait's gauge, then the enchants' tallies, [`TallyLayout`]):
    /// the lines stacked above the level, when they go there, go above
    /// those.
    pub(crate) fn with_over(w: u32, h: u32, over: usize) -> Self {
        let scale = scale_for(w, h);
        let k = scale as f32;
        let v = VitalsLayout::new(w, h);
        let belt = BeltLayout::new(w, h);
        // Past the frame's end cap, and short of the belt's.
        let side_x = v.bars.right() + (2.0 + 8.0) * k;
        let side_end = belt.frame.x - (2.0 + 8.0) * k;
        let line = HUD_LINE * k;
        let above = v.numbers_y - over as f32 * line;
        Self {
            bar: v.xp,
            level: (v.well.x, v.numbers_y),
            side_x,
            side_end,
            side_points_y: v.bars.y,
            side_gain_y: v.bars.bottom() - GLYPH_HEIGHT as f32 * k,
            above_points_y: above - line,
            above_gain_y: above - 2.0 * line,
            moment_y: (h as f32 * 0.2).round() + LEVEL_UP_BELOW_BANNER * k,
            scale,
        }
    }

    /// Where `text` goes at `y`, drawn small with `spacing` between letters:
    /// beside the frame if it fits there, else at `above_y` over the level.
    fn line(&self, text: &str, spacing: u32, side_y: f32, above_y: f32) -> Rect {
        let (tw, th) = text_size_spaced(self.scale, spacing, text);
        let (tw, th) = (tw as f32, th as f32);
        if self.side_x + tw <= self.side_end {
            Rect::new(self.side_x, side_y, tw, th)
        } else {
            Rect::new(self.level.0, above_y, tw, th)
        }
    }

    /// Where the level, as [`level_text`] gives it, is drawn.
    pub(crate) fn level_rect(&self, text: &str) -> Rect {
        let (tw, th) = text_size_spaced(self.scale, self.scale, text);
        Rect::new(self.level.0, self.level.1, tw as f32, th as f32)
    }

    /// Where the points waiting, as [`points_text`] gives them, are drawn.
    pub(crate) fn points_rect(&self, text: &str) -> Rect {
        let spacing = LABEL_SPACING * self.scale;
        self.line(text, spacing, self.side_points_y, self.above_points_y)
    }

    /// Where the experience just gained, as [`gain_text`] gives it, is
    /// drawn.
    pub(crate) fn gain_rect(&self, text: &str) -> Rect {
        self.line(text, self.scale, self.side_gain_y, self.above_gain_y)
    }
}

/// How full the experience bar is: `xp` of `need`, 0 to 1, and empty when
/// nothing is needed.
pub(crate) fn xp_fill(xp: u64, need: u64) -> f32 {
    if need == 0 {
        0.0
    } else {
        (xp as f64 / need as f64).clamp(0.0, 1.0) as f32
    }
}

/// The level as the HUD shows it, e.g. "LV 3".
pub(crate) fn level_text(level: u32) -> String {
    format!("LV {level}")
}

/// Experience just gained as the HUD shows it, e.g. "+12 XP".
pub(crate) fn gain_text(gained: u64) -> String {
    format!("+{gained} XP")
}

/// The standing reminder of points waiting to be spent, with the key that
/// opens the inventory, where they are spent, e.g. "I  SPEND 3 POINTS".
pub(crate) fn points_text(points: u32) -> String {
    let key = format!("{:?}", crate::inventory_ui::TOGGLE_KEY);
    let key = key.strip_prefix("Key").unwrap_or(&key);
    let s = if points == 1 { "" } else { "S" };
    format!("{key}  SPEND {points} POINT{s}")
}

/// The level-up moment's lettering, e.g. "LEVEL 3".
pub(crate) fn moment_text(level: u32) -> String {
    format!("LEVEL {level}")
}

/// How visible the experience just gained is, 0 to 1: full while it is up,
/// fading over its last [`GAIN_FADE`] seconds.
pub(crate) fn gain_alpha(feed: &XpFeed) -> f32 {
    if feed.gained == 0 || !(feed.gained_left > 0.0) {
        return 0.0;
    }
    (feed.gained_left / GAIN_FADE).min(1.0)
}

/// How visible the level-up moment is with `left` seconds of it to go,
/// 0 to 1: fading in, held, then fading out.
pub(crate) fn level_up_alpha(left: f32) -> f32 {
    if !(left > 0.0) {
        return 0.0;
    }
    let since = LEVEL_UP_TIME - left.min(LEVEL_UP_TIME);
    (since / LEVEL_UP_IN)
        .min(left / LEVEL_UP_OUT)
        .clamp(0.0, 1.0)
}

/// The character's experience on the HUD: the slim bar along the bottom of
/// the vitals' frame (after [`draw_vitals`], which lays its track), the
/// level over the weapon well, the points waiting to be spent, and from
/// `feed` the experience just gained and the moment of a new level.
pub fn draw_experience(ui: &mut Ui, character: &Character, fighter: &Fighter, feed: &XpFeed) {
    let s = scale(ui);
    let (w, h) = (ui.width(), ui.height());
    let gauge = crate::traits::gauge(character).is_some();
    let shown = tallies(&enchants::worn(&character.inventory), fighter).len();
    let l = ExperienceLayout::with_over(w, h, gauge as usize + shown);

    let bar = l.bar;
    let need = character.xp_for_next_level();
    let filled = (bar.w * xp_fill(character.xp, need)).round();
    if filled > 0.0 {
        ui.rect(bar.x, bar.y, filled, bar.h, EXPERIENCE.fill);
    }

    // Just gained: the newest stretch of the bar lit, and the amount by the
    // bar's end.
    let gain = gain_alpha(feed);
    if gain > 0.0 {
        let fresh = (bar.w * xp_fill(feed.gained, need)).round().min(filled);
        if fresh > 0.0 {
            let lit = EXPERIENCE.lit.with_alpha(gain);
            ui.rect(bar.x + filled - fresh, bar.y, fresh, bar.h, lit);
        }
        let text = gain_text(feed.gained);
        let r = l.gain_rect(&text);
        ui.text_spaced(r.x, r.y, s, s, EXPERIENCE.lit.with_alpha(gain), &text);
    }

    let level = level_text(character.level);
    let r = l.level_rect(&level);
    ui.text_spaced(r.x, r.y, s, s, TEXT_DIM, &level);

    if character.points > 0 {
        let text = points_text(character.points);
        let r = l.points_rect(&text);
        ui.text_spaced(r.x, r.y, s, LABEL_SPACING * s, TEXT_ELITE, &text);
    }

    let moment = level_up_alpha(feed.level_up_left);
    // In old brass, like the points it brings: a reward, not a place.
    if moment > 0.0 {
        let cx = (w as f32 / 2.0).round();
        let text = moment_text(character.level);
        ruled_title(ui, cx, l.moment_y, &text, TEXT_ELITE, moment);
    }
}

/// Air between the minimap's frame and the purse under it, at the design
/// size.
const PURSE_BELOW_MINIMAP: f32 = 8.0;
/// The coin just gained, in old brass as the points waiting; the coin just
/// spent, quieter.
const COIN_GAINED: Color = TEXT_ELITE;
const COIN_SPENT: Color = TEXT_DIM;

/// Where the purse goes: under the map at the top right, the minimap or the
/// side map, and right-aligned with it, a small heap of coins before the
/// amount, and under them the coin just gained or spent.
pub(crate) struct PurseLayout {
    /// The right end of the lines.
    right: f32,
    /// The tops of the amount and of the coin just gained or spent.
    amount_y: f32,
    feed_y: f32,
    scale: u32,
}

impl PurseLayout {
    /// The layout under the minimap of a `w` x `h` screen.
    #[cfg(test)]
    pub(crate) fn new(w: u32, h: u32) -> Self {
        let minimap = crate::map_ui::MinimapLayout::new(w, h).frame;
        Self::under(minimap, scale_for(w, h))
    }

    /// The layout under a map that is at `map`.
    pub(crate) fn under(map: Rect, scale: u32) -> Self {
        let k = scale as f32;
        // Below the minimap's soft shadow, by a little air.
        let amount_y = map.bottom() + k + PURSE_BELOW_MINIMAP * k;
        Self {
            right: map.right(),
            amount_y,
            feed_y: amount_y + (GLYPH_HEIGHT as f32 + 5.0) * k,
            scale,
        }
    }

    /// A line of `text` in the HUD's numbers, ending at the right edge.
    fn line(&self, text: &str, y: f32) -> Rect {
        let (tw, th) = text_size_spaced(self.scale, self.scale, text);
        Rect::new(self.right - tw as f32, y, tw as f32, th as f32)
    }

    /// Where the amount, as [`purse_text`] gives it, is drawn.
    pub(crate) fn amount_rect(&self, text: &str) -> Rect {
        self.line(text, self.amount_y)
    }

    /// Where the heap of coins before the amount is drawn: an item icon a
    /// pixel to the grid unit, its middle level with the amount's.
    pub(crate) fn icon_rect(&self, text: &str) -> Rect {
        let k = self.scale as f32;
        let size = icons::GRID * k;
        let amount = self.amount_rect(text);
        let y = (amount.center().y - size / 2.0).round();
        Rect::new(amount.x - 3.0 * k - size, y, size, size)
    }

    /// Where the coin just gained or spent, as [`coin_change_text`] gives
    /// it, is drawn.
    pub(crate) fn feed_rect(&self, text: &str) -> Rect {
        self.line(text, self.feed_y)
    }
}

/// The coin held as the HUD shows it, e.g. "37".
pub(crate) fn purse_text(currency: u64) -> String {
    currency.to_string()
}

/// Coin just gained or spent as the HUD shows it, e.g. "+12" or "-40".
pub(crate) fn coin_change_text(change: i64) -> String {
    format!("{change:+}")
}

/// How visible the coin just gained or spent is, 0 to 1: full while it is
/// up, fading over its last moments as the experience just gained does.
pub(crate) fn coin_change_alpha(feed: &crate::purse::CoinFeed) -> f32 {
    if feed.change == 0 || !(feed.left > 0.0) {
        return 0.0;
    }
    (feed.left / GAIN_FADE).min(1.0)
}

/// Width of the trait gauge's bar, at the design size: a third of the
/// vitals' bars, so it reads as a note on them and not another of them.
const GAUGE_BAR_W: f32 = 64.0;
/// Height of the gauge's bar, at the design size: slim, and centred on the
/// capitals beside it (font rows 0 to 6).
const GAUGE_BAR_H: f32 = 3.0;
/// How far under the top of the gauge's line its bar starts, at the design
/// size.
const GAUGE_BAR_DROP: f32 = 2.0;
/// Air between the gauge's pieces (label, bar, count, key), at the design
/// size.
const GAUGE_GAP: f32 = 6.0;
/// The count the gauge keeps room for before the key, so the key stays put
/// as the count grows: rage tops out at three figures.
const GAUGE_ROOM: &str = "000";
/// Room round the key's letter inside its box, at the design size.
const GAUGE_KEY_PAD: f32 = 2.0;
/// How strong a gauge's fill is while its trait is at rest (rage stored and
/// not yet loosed): it brightens to full once at work.
const GAUGE_REST: f32 = 0.7;
/// The key hint: old brass, as the points waiting, in a faint box.
const GAUGE_KEY: Color = TEXT_ELITE;
const GAUGE_KEY_BOX: Color = Color::rgba8(110, 92, 58, 150);

/// Where the trait's gauge goes on a `w` x `h` screen: one small line just
/// over the level, at the left edge of the weapon well, so it reads as part
/// of the character's state with the vitals: the label, a slim bar, the
/// count, and the key that looses it when it is ready.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TraitLayout {
    pub label: Rect,
    /// The bar's track; its groove is a unit wider all round.
    pub bar: Rect,
    pub value: Rect,
    /// The key's box, the letter inside it.
    pub key: Rect,
}

impl TraitLayout {
    /// The layout for a gauge lettered `label` with the count `value`.
    pub(crate) fn new(w: u32, h: u32, label: &str, value: &str) -> Self {
        let s = scale_for(w, h);
        let k = s as f32;
        let v = VitalsLayout::new(w, h);
        let (x, y) = (v.well.x, v.numbers_y - HUD_LINE * k);
        let glyph_h = GLYPH_HEIGHT as f32 * k;
        let label = Rect::new(x, y, label_w(label, s), glyph_h);
        let bar = Rect::new(
            label.right() + GAUGE_GAP * k,
            y + GAUGE_BAR_DROP * k,
            GAUGE_BAR_W * k,
            GAUGE_BAR_H * k,
        );
        let number_w = |t: &str| text_size_spaced(s, s, t).0 as f32;
        // Past the bar's groove.
        let value_x = bar.right() + k + GAUGE_GAP * k;
        let room = number_w(value).max(number_w(GAUGE_ROOM));
        let value = Rect::new(value_x, y, number_w(value), glyph_h);
        let pad = GAUGE_KEY_PAD * k;
        let key_w = number_w(&trait_key_text()) + 2.0 * pad;
        let key = Rect::new(
            value_x + room + GAUGE_GAP * k,
            y - pad,
            key_w,
            glyph_h + 2.0 * pad,
        );
        Self {
            label,
            bar,
            value,
            key,
        }
    }

    /// Everything the gauge may draw on: the label, the bar in its groove,
    /// the count and the key.
    #[cfg(test)]
    pub(crate) fn bounds(&self, k: f32) -> Rect {
        let groove = self.bar.inset(-k);
        union(union(self.label, groove), union(self.value, self.key))
    }
}

/// The key that looses the trait, as the HUD letters it: "R".
pub(crate) fn trait_key_text() -> String {
    let key = format!("{:?}", crate::world::TRAIT_KEY);
    key.strip_prefix("Key").unwrap_or(&key).to_string()
}

/// The colours of a trait's gauge: rage in the blood reds, hotter while it
/// burns; kills in worn steel; surges in a dusky violet; floors in dull
/// bronze; a flintlock's reload in powder's straw grey. A gauge this does not know takes the experience's bone.
pub(crate) fn gauge_colors(gauge: &crate::traits::Gauge) -> BarColors {
    match gauge.label {
        "RAGE" if gauge.lit => FRENZY,
        "RAGE" => RAGE,
        "KILLS" => KILLS,
        "SURGE" => SURGE,
        "IRON" => FLOORS,
        "SHOT" => SHOT,
        _ => EXPERIENCE,
    }
}

/// The run's trait on the HUD, for a trait that keeps a count (spec 4.6):
/// what is counted, how full it is, and whether it is at work (drawn
/// brighter) or ready to be loosed with [`crate::world::TRAIT_KEY`] (the key
/// shown beside it).
pub fn draw_trait(ui: &mut Ui, gauge: &crate::traits::Gauge) {
    let s = scale(ui);
    let k = s as f32;
    let label = gauge.label.to_uppercase();
    let value = gauge.value.to_string();
    let l = TraitLayout::new(ui.width(), ui.height(), &label, &value);
    let colors = gauge_colors(gauge);
    let (label_color, value_color, colors) = if gauge.lit {
        (TEXT, colors.lit, colors)
    } else {
        (TEXT_DIM, TEXT_DIM, colors.faded(GAUGE_REST))
    };
    ui.text_spaced(
        l.label.x,
        l.label.y,
        s,
        LABEL_SPACING * s,
        label_color,
        &label,
    );
    groove(ui, l.bar, k, GROOVE);
    bar_fill(ui, l.bar, gauge.fill, colors, k);
    ui.text_spaced(l.value.x, l.value.y, s, s, value_color, &value);
    if gauge.ready {
        let b = l.key;
        ui.rect(b.x, b.y, b.w, b.h, WELL.with_alpha(0.6));
        ui.rect_outline(b.x, b.y, b.w, b.h, k, GAUGE_KEY_BOX);
        let pad = GAUGE_KEY_PAD * k;
        ui.text(b.x + pad, b.y + pad, s, GAUGE_KEY, &trait_key_text());
    }
}

/// An enchant whose state the HUD shows while it is worn: one that counts
/// hits, waits on a parry, or charges while the player stands still. And what
/// the passives' rules leave on the player ([`combat::rules::Knack`]), each
/// shown while it is in force.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tally {
    /// Hits in a row, as pips.
    Flurry,
    /// The blow a parry has earned, as a bar draining while it waits.
    Riposte,
    /// Standing still, as a bar filling.
    Steady,
    /// Edge, as a bar as full as the next blow is hard.
    Edge,
    /// Being Quickened, as a bar draining.
    Quick,
    /// A Ward, as a bar as full as what it still soaks.
    Ward,
}

impl Tally {
    /// Every one, in the order they stack upwards from the level.
    pub(crate) const ALL: [Tally; 6] = [
        Tally::Flurry,
        Tally::Riposte,
        Tally::Steady,
        Tally::Edge,
        Tally::Quick,
        Tally::Ward,
    ];

    /// The enchant it is of; none for what a passive leaves.
    pub(crate) fn enchant(self) -> Option<Enchant> {
        match self {
            Self::Flurry => Some(Enchant::Flurry),
            Self::Riposte => Some(Enchant::Riposte),
            Self::Steady => Some(Enchant::Steady),
            Self::Edge | Self::Quick | Self::Ward => None,
        }
    }

    /// The colours of its fill.
    fn colors(self) -> BarColors {
        match self {
            Self::Flurry | Self::Riposte | Self::Steady => ENCHANTED,
            Self::Edge | Self::Quick => LASTING,
            Self::Ward => WARDED,
        }
    }

    /// Its label, as the HUD letters it.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Flurry => "FLURRY",
            Self::Riposte => "RIPOSTE",
            Self::Steady => "STEADY",
            Self::Edge => "EDGE",
            Self::Quick => "QUICK",
            Self::Ward => "WARD",
        }
    }
}

/// The tallies shown for `fighter` in `worn`, in the order they stack.
pub(crate) fn tallies(worn: &Worn, fighter: &Fighter) -> Vec<Tally> {
    Tally::ALL
        .into_iter()
        .filter(|t| match t.enchant() {
            Some(enchant) => worn.power(enchant) > 0,
            None => tally_state(*t, fighter).lit,
        })
        .collect()
}

/// What a tally shows now: how full its pips or bar are (0 to 1), how many
/// pips are lit (Flurry's hits), and whether it is at work (drawn brighter):
/// a hit counted, a riposte waiting, the full charge of standing still, what
/// a passive left in force.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TallyState {
    pub fill: f32,
    pub pips: u8,
    pub lit: bool,
}

/// What `tally` shows for `fighter`.
pub(crate) fn tally_state(tally: Tally, fighter: &Fighter) -> TallyState {
    match tally {
        Tally::Flurry => {
            let pips = fighter.flurry.min(enchants::FLURRY_MAX);
            TallyState {
                fill: pips as f32 / enchants::FLURRY_MAX as f32,
                pips,
                lit: pips > 0,
            }
        }
        Tally::Riposte => TallyState {
            fill: share(fighter.riposte, enchants::RIPOSTE_WINDOW),
            pips: 0,
            lit: fighter.riposte > 0.0,
        },
        Tally::Steady => TallyState {
            fill: share(fighter.still, enchants::STEADY_TIME),
            pips: 0,
            lit: fighter.still >= enchants::STEADY_TIME,
        },
        Tally::Edge => passing(share(fighter.knack.edge, EDGE_CAP)),
        Tally::Quick => passing(share(fighter.knack.quick_left, QUICK_FULL)),
        Tally::Ward => passing(share(fighter.knack.ward, WARD_CAP * fighter.max_health)),
    }
}

/// Seconds of being Quickened that fill its bar: the longest a passive gives.
const QUICK_FULL: f32 = 3.0;

/// The state of something that is in force for as long as there is any of it.
fn passing(fill: f32) -> TallyState {
    TallyState {
        fill,
        pips: 0,
        lit: fill > 0.0,
    }
}

/// [`ratio`], with nothing for a count that is not a number.
fn share(value: f32, max: f32) -> f32 {
    let r = ratio(value, max);
    if r.is_nan() { 0.0 } else { r }
}

/// Width of a tally's bar, and of Flurry's row of pips, at the design size:
/// one pip a hit, with a unit of iron between.
const PIP_W: f32 = 5.0;
const PIP_GAP: f32 = 2.0;
const TALLY_BAR_W: f32 =
    enchants::FLURRY_MAX as f32 * PIP_W + (enchants::FLURRY_MAX as f32 - 1.0) * PIP_GAP;
/// How strong a tally's fill is while it is not at work, as the trait's
/// gauge at rest.
const TALLY_REST: f32 = GAUGE_REST;

/// A tally's fill: the verdigris of the enchants on the screens, darkened
/// for the HUD's slim bars as the vitals' colours are.
pub const ENCHANTED: BarColors = BarColors {
    fill: Color::rgb8(70, 140, 124),
    lit: crate::inventory_ui::ENCHANT,
    shade: Color::rgb8(42, 92, 80),
    track: Color::rgb8(14, 22, 20),
};

/// A Ward, over the health bar and in its tally: cold steel, paler and
/// greyer than mana.
pub const WARDED: BarColors = BarColors {
    fill: Color::rgb8(138, 156, 168),
    lit: Color::rgb8(186, 200, 206),
    shade: Color::rgb8(84, 98, 108),
    track: Color::rgb8(18, 21, 24),
};

/// Where the `i`th tally up from the level goes on a `w` x `h` screen, with
/// or without the trait's `gauge` under it: one small line each, stacked
/// over the trait's gauge (over the level when there is none), from the
/// weapon well's left edge, so they read as the character's state with the
/// vitals and the gauge. The bars line up whatever the label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TallyLayout {
    pub label: Rect,
    /// The bar's track, or the row the pips fill; its groove is a unit
    /// wider all round.
    pub bar: Rect,
}

impl TallyLayout {
    pub(crate) fn new(w: u32, h: u32, gauge: bool, i: usize, tally: Tally) -> Self {
        let s = scale_for(w, h);
        let k = s as f32;
        let v = VitalsLayout::new(w, h);
        let up = 1 + gauge as usize + i;
        let (x, y) = (v.well.x, v.numbers_y - up as f32 * HUD_LINE * k);
        let glyph_h = GLYPH_HEIGHT as f32 * k;
        let label = Rect::new(x, y, label_w(tally.label(), s), glyph_h);
        let widest = Tally::ALL
            .into_iter()
            .map(|t| label_w(t.label(), s))
            .fold(0.0, f32::max);
        let bar = Rect::new(
            x + widest + GAUGE_GAP * k,
            y + GAUGE_BAR_DROP * k,
            TALLY_BAR_W * k,
            GAUGE_BAR_H * k,
        );
        Self { label, bar }
    }

    /// Everything the tally may draw on: the label and the bar in its
    /// groove.
    #[cfg(test)]
    pub(crate) fn bounds(&self, k: f32) -> Rect {
        union(self.label, self.bar.inset(-k))
    }
}

/// The enchants worn that keep a count or a charge (see [`Tally`]), stacked
/// over the trait's gauge: from `fighter`, Flurry's hits in a row as pips,
/// the riposte a parry has earned draining away, and the charge of standing
/// still. Each shows only while `character` wears it, and is brighter at
/// work. Over them, while they last, the Edge, the speed and the Ward the
/// passives have given.
pub fn draw_enchants(ui: &mut Ui, character: &Character, fighter: &Fighter) {
    let shown = tallies(&enchants::worn(&character.inventory), fighter);
    if shown.is_empty() {
        return;
    }
    let s = scale(ui);
    let k = s as f32;
    let gauge = crate::traits::gauge(character).is_some();
    for (i, &tally) in shown.iter().enumerate() {
        let l = TallyLayout::new(ui.width(), ui.height(), gauge, i, tally);
        let state = tally_state(tally, fighter);
        let (label_color, colors) = if state.lit {
            (TEXT, tally.colors())
        } else {
            (TEXT_DIM, tally.colors().faded(TALLY_REST))
        };
        let label = l.label;
        let spacing = LABEL_SPACING * s;
        ui.text_spaced(label.x, label.y, s, spacing, label_color, tally.label());
        groove(ui, l.bar, k, GROOVE);
        match tally {
            Tally::Flurry => {
                // A pip a hit: the track between them left as iron.
                ui.rect(l.bar.x, l.bar.y, l.bar.w, l.bar.h, IRON_SHADE);
                for p in 0..enchants::FLURRY_MAX {
                    let x = l.bar.x + p as f32 * (PIP_W + PIP_GAP) * k;
                    let pip = Rect::new(x, l.bar.y, PIP_W * k, l.bar.h);
                    let c = if p < state.pips {
                        colors.lit
                    } else {
                        colors.track
                    };
                    ui.rect(pip.x, pip.y, pip.w, pip.h, c);
                }
            }
            _ => bar_fill(ui, l.bar, state.fill, colors, k),
        }
    }
}

/// How many passives' sigils are lit at once.
const PERK_LIGHTS: usize = 4;
/// Seconds one stays lit, and how many of them it takes to go out.
const PERK_LIGHT_TIME: f32 = 1.4;
const PERK_LIGHT_FADE: f32 = 0.6;

/// The trained passives that have just done their work, for the HUD: each
/// one's sigil, and the seconds it stays lit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerkLights(Vec<(Sigil, f32)>);

impl PerkLights {
    /// Lights `sigil`: where it is if it is lit already, else after the
    /// others, or with no room left in place of the one nearest going out.
    pub fn light(&mut self, sigil: Sigil) {
        let lights = &mut self.0;
        let at = lights.iter().position(|l| l.0 == sigil).or_else(|| {
            let oldest = (0..lights.len()).min_by(|&a, &b| lights[a].1.total_cmp(&lights[b].1));
            oldest.filter(|_| lights.len() >= PERK_LIGHTS)
        });
        match at {
            Some(i) => lights[i] = (sigil, PERK_LIGHT_TIME),
            None => lights.push((sigil, PERK_LIGHT_TIME)),
        }
    }

    /// Runs the lights down by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        for light in &mut self.0 {
            light.1 -= dt;
        }
        self.0.retain(|l| l.1 > 0.0);
    }
}

/// Where the lit sigils of the passives go on a `w` x `h` screen: in a row
/// past the skill wells, level with them and as large; or half that and two
/// by two, where so many would not clear the rests' wells.
fn perk_light_rects(w: u32, h: u32) -> [Rect; PERK_LIGHTS] {
    let k = scale_for(w, h) as f32;
    let wells = SkillsLayout::new(w, h, SLOTS);
    let last = wells.frames[SLOTS - 1];
    let x = last.right() + 2.0 * SKILL_GAP * k;
    let laid = |side: f32, across: usize| {
        let step = (side + SKILL_GAP) * k;
        let down = PERK_LIGHTS.div_ceil(across) as f32;
        let y = last.y + ((last.h - down * step + SKILL_GAP * k) / 2.0).round();
        std::array::from_fn(|i| {
            let (col, row) = ((i % across) as f32, (i / across) as f32);
            Rect::new(x + col * step, y + row * step, side * k, side * k)
        })
    };
    let whole: [Rect; PERK_LIGHTS] = laid(SKILL_WELL, PERK_LIGHTS);
    let end = RestLayout::new(w, h).frames[0].x - SKILL_GAP * k;
    if whole[PERK_LIGHTS - 1].right() <= end {
        whole
    } else {
        laid(SKILL_WELL / 2.0, 2)
    }
}

/// The passives that have just done their work: the sigil of each, lit for a
/// moment beside the skills, in brass light on a dark ground.
pub fn draw_perk_lights(ui: &mut Ui, lights: &PerkLights) {
    let k = scale(ui) as f32;
    let rects = perk_light_rects(ui.width(), ui.height());
    for (&(sigil, left), r) in lights.0.iter().zip(rects) {
        let a = (left / PERK_LIGHT_FADE).clamp(0.0, 1.0);
        ui.rect(r.x, r.y, r.w, r.h, WELL.with_alpha(0.8 * a));
        let mark = Mark::Sigil(sigil);
        let tint = Color::WHITE.with_alpha(a);
        etching::draw(ui, mark, r.x, r.y, r.w, tint, Style::Full);
        let rim = r.inset(-k);
        ui.rect_outline(rim.x, rim.y, rim.w, rim.h, k, SKILL_LIT.with_alpha(a));
    }
}

/// The character's purse on the HUD: the coin they hold, and from `feed`
/// what was just gained or spent, under the map that is at `map`.
pub fn draw_purse(ui: &mut Ui, currency: u64, feed: &crate::purse::CoinFeed, map: Rect) {
    let s = scale(ui);
    let k = s as f32;
    let l = PurseLayout::under(map, s);
    let text = purse_text(currency);
    let r = l.amount_rect(&text);
    ui.text_spaced(r.x, r.y, s, s, TEXT_DIM, &text);
    let icon = l.icon_rect(&text);
    let accent = TEXT_ELITE;
    icons::draw(
        ui,
        icons::Icon::Coins,
        icon.x,
        icon.y,
        k,
        accent,
        Style::Full,
    );

    let alpha = coin_change_alpha(feed);
    if alpha > 0.0 {
        let text = coin_change_text(feed.change);
        let color = if feed.change > 0 {
            COIN_GAINED
        } else {
            COIN_SPENT
        };
        let r = l.feed_rect(&text);
        ui.text_spaced(r.x, r.y, s, s, color.with_alpha(alpha), &text);
    }
}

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
/// The hits left of the venom's coat and of the oil's: its yellower green,
/// and old blood.
const TEXT_COATS: [Color; 2] = [Color::rgb8(176, 172, 92), Color::rgb8(190, 98, 82)];
/// From the sight elixir's mark up to the venom's and down to the oil's, at
/// the design size.
const COAT_STEP: f32 = icons::GRID + 1.0;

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
    /// The marks of what is on the weapon, over and under the elixir's: the
    /// venom's coat and the oil.
    pub coats: [Rect; 2],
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
            coats: [-1.0, 1.0].map(|row| Rect {
                y: mark.y + row * COAT_STEP * k,
                ..mark
            }),
        }
    }

    /// Everything the strip may draw on: the frame and its end caps, the key
    /// numbers and the marks beside it.
    #[cfg(test)]
    pub fn bounds(&self, k: f32) -> Rect {
        let caps = self.frame.inset(-2.0 * k);
        let keys = Rect::new(
            self.frame.x,
            self.keys_y,
            self.frame.w,
            GLYPH_HEIGHT as f32 * k,
        );
        let marks = union(self.coats[0], self.coats[1]);
        union(union(caps, keys), marks)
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
            let rc = item_color(item);
            icons::draw(ui, icons::item_icon(item), x, y, u, rc, Style::Full);
        }
        // How many, over the picture's lower corner, where there is a stack.
        let count = inventory.count(Place::Belt(i));
        if count > 1 {
            let (x, y) = (
                well.right() - 5.0 * k,
                well.bottom() - (GLYPH_HEIGHT as f32 + 1.0) * k,
            );
            ui.text_centered(x + k, y + k, s, Color::BLACK, &count.to_string());
            ui.text_centered(x, y, s, TEXT, &count.to_string());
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

/// What is on the weapon in hand, beside the belt as the sight elixir's mark
/// is: for a Venom Vial's coat and for Barbed Oil, while either lasts, its
/// picture and how many hits are left of it.
pub fn draw_coats(ui: &mut Ui, coated: u8, oiled: u8) {
    let s = scale(ui);
    let k = s as f32;
    let marks = BeltLayout::new(ui.width(), ui.height()).coats;
    let coats = [
        (Consumable::VenomVial, coated),
        (Consumable::BarbedOil, oiled),
    ];
    for (((what, left), m), color) in coats.into_iter().zip(marks).zip(TEXT_COATS) {
        if left > 0 {
            icons::draw(
                ui,
                icons::Icon::Potion(what),
                m.x,
                m.y,
                k,
                color,
                Style::Full,
            );
            let ty = (m.center().y - GLYPH_HEIGHT as f32 * k / 2.0).round();
            let tx = m.x + icons::GRID * k + 3.0 * k;
            ui.text(tx, ty, s, color, &left.to_string());
        }
    }
}

/// The inside of a rest's well, at the design size: its mark
/// ([`icons::art`]) a pixel to each of its own, with one to spare round it.
/// Half a skill well's, for something that is not the fight's.
const REST_WELL: f32 = REST_ART + 2.0;
/// Pixels across (and down) a rest's mark.
const REST_ART: f32 = 16.0;
/// Air between the buff's mark and the key letters under it, at the design
/// size.
const BUFF_OVER_KEYS: f32 = 6.0;
/// The box round the buff's picture, at the design size: the picture, one
/// to spare and a line.
const BUFF_BOX: f32 = REST_ART + 4.0;
/// Air between that box and the words beside it, at the design size.
const BUFF_GAP: f32 = 4.0;
/// From the top of the buff's name to the top of its time, at the design
/// size.
const BUFF_LINE: f32 = 11.0;
/// The top of the name over the bar a held rest key fills, up from the
/// bottom of the screen at the design size: just under the prompt.
const HOLD_UP: f32 = 112.0;
/// The top of the eye's box, up from the bottom of the screen at the design
/// size.
const EYE_UP: f32 = 87.0;
/// Air from the foot of that name to the bar's frame, at the design size.
const HOLD_GAP: f32 = 3.0;
/// The width and height of that bar, at the design size.
const HOLD_BAR_W: f32 = 120.0;
const HOLD_BAR_H: f32 = 4.0;
/// The dark shape a rest's mark is once the rest is spent.
const REST_SPENT: Color = Color::rgb8(46, 42, 36);

/// A rest key held down: firelight, redder than the stamina's ochre and
/// quieter than rage let loose.
pub const HOLDING: BarColors = BarColors {
    fill: Color::rgb8(172, 116, 60),
    lit: Color::rgb8(212, 156, 92),
    shade: Color::rgb8(112, 72, 34),
    track: Color::rgb8(26, 19, 13),
};

/// The colour of a rest's buff, here and on the character sheet: Rested in
/// the dull amber of a low fire, Well Rested in brass that catches the
/// light.
pub(crate) const fn rest_color(kind: rest::Kind) -> Color {
    match kind {
        rest::Kind::Short => Color::rgb8(186, 142, 92),
        rest::Kind::Long => SKILL_LIT,
    }
}

/// Time left of a rest's buff as the player is shown it, in minutes and
/// seconds: "4:32". The last sliver of a second is a whole one.
pub(crate) fn rest_time(left: f32) -> String {
    let left = left.max(0.0).ceil() as u32;
    format!("{}:{:02}", left / 60, left % 60)
}

/// What the player reads with their eyes shut.
fn resting_text(kind: rest::Kind) -> &'static str {
    match kind {
        rest::Kind::Short => "RESTING",
        rest::Kind::Long => "SLEEPING",
    }
}

/// How a rest's well looks now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RestLook {
    /// Still to be had here.
    Ready,
    /// Its key is held down: lit.
    Held,
    /// Taken already on this floor or in this layer, or not to be had where
    /// the player stands ([Town]): a dark shape of itself.
    Spent,
}

/// How the well of `kind` of rest looks in `view`.
pub(crate) fn rest_look(view: &rest::RestView, kind: rest::Kind) -> RestLook {
    if view.hold.is_some_and(|(held, _)| held == kind) {
        RestLook::Held
    } else if view.ready[kind.index()] {
        RestLook::Ready
    } else {
        RestLook::Spent
    }
}

/// Where resting goes on a `w` x `h` screen: the two rests in small wells
/// in the bottom right corner, their feet level with the vitals' and the
/// skills', the buff that counts over them; a held key's bar in the middle
/// between the prompt and the belt; and the word for a rest under way in
/// the middle of the dark.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RestLayout {
    /// Each rest's iron frame, [`rest::Kind::index`] first.
    pub frames: [Rect; 2],
    /// The box of the mark of the bargains in force, left of those and
    /// level with their feet.
    pub bargain: Rect,
    /// The eye that says how well seen the player is, in the middle between
    /// the belt and the held key's bar.
    pub eye: Rect,
    /// The top of the buff's box, and the right end of its words.
    buff_y: f32,
    right: f32,
    /// The held key's bar, without its frame.
    pub hold: Rect,
    screen: (f32, f32),
    scale: u32,
}

impl RestLayout {
    pub(crate) fn new(w: u32, h: u32) -> Self {
        let scale = scale_for(w, h);
        let k = scale as f32;
        let (sw, sh) = (w as f32, h as f32);
        let side = (REST_WELL + 2.0 * SKILL_RIM) * k;
        let right = sw - MARGIN * k;
        let y = sh - MARGIN * k - side;
        let step = side + SKILL_GAP * k;
        let frames = [step, 0.0].map(|back| Rect::new(right - side - back, y, side, side));
        let keys_y = y - (SKILL_KEY_ABOVE + GLYPH_HEIGHT as f32) * k;
        let bar_y = sh - (HOLD_UP - GLYPH_HEIGHT as f32 - HOLD_GAP - BORDER) * k;
        let mark = BUFF_BOX * k;
        let bargain = Rect::new(
            frames[0].x - (SKILL_GAP + 2.0) * k - mark,
            y + side - mark,
            mark,
            mark,
        );
        Self {
            frames,
            bargain,
            eye: Rect::new(((sw - mark) / 2.0).round(), sh - EYE_UP * k, mark, mark),
            buff_y: keys_y - (BUFF_OVER_KEYS + BUFF_BOX) * k,
            right,
            hold: Rect::new(
                ((sw - HOLD_BAR_W * k) / 2.0).round(),
                bar_y,
                HOLD_BAR_W * k,
                HOLD_BAR_H * k,
            ),
            screen: (sw, sh),
            scale,
        }
    }

    /// Where the letter of `kind`'s key goes: centred over its well, as a
    /// skill's is.
    pub(crate) fn key_rect(&self, kind: rest::Kind) -> Rect {
        self.over(self.frames[kind.index()], kind.def().key_name)
    }

    /// Where a letter or a figure goes that stands over `frame`.
    fn over(&self, frame: Rect, text: &str) -> Rect {
        let k = self.scale as f32;
        let (tw, th) = text_size(self.scale, text);
        let cx = (frame.x + frame.w / 2.0).round();
        let y = frame.y - (SKILL_KEY_ABOVE + GLYPH_HEIGHT as f32) * k;
        Rect::new(cx - (tw as f32 / 2.0).round(), y, tw as f32, th as f32)
    }

    /// Where `kind`'s buff goes with `time` left, as [`rest_time`] gives
    /// it: the box round its picture, its name, and the time under that.
    pub(crate) fn buff_rects(&self, kind: rest::Kind, time: &str) -> [Rect; 3] {
        let k = self.scale as f32;
        let (label, plain) = (Lettering::label(self.scale), Lettering::plain(self.scale));
        let (nw, tw) = (label.width(kind.def().buff), plain.width(time));
        let y = self.buff_y;
        let side = BUFF_BOX * k;
        let x = self.right - nw.max(tw) - BUFF_GAP * k - side;
        [
            Rect::new(x, y, side, side),
            Rect::new(self.right - nw, y, nw, label.height()),
            Rect::new(self.right - tw, y + BUFF_LINE * k, tw, plain.height()),
        ]
    }

    /// Where the name of a rest whose key is held goes, over the bar.
    pub(crate) fn hold_name_rect(&self, kind: rest::Kind) -> Rect {
        let lt = Lettering::label(self.scale);
        let tw = lt.width(kind.def().name);
        let y = self.screen.1 - HOLD_UP * self.scale as f32;
        let x = (self.screen.0 / 2.0).round() - (tw / 2.0).round();
        Rect::new(x, y, tw, lt.height())
    }

    /// Where the word for a rest of `kind` under way goes.
    pub(crate) fn resting_rect(&self, kind: rest::Kind) -> Rect {
        let lt = Lettering::title(self.scale);
        let (tw, th) = (lt.width(resting_text(kind)), lt.height());
        let (sw, sh) = self.screen;
        let x = (sw / 2.0).round() - (tw / 2.0).round();
        Rect::new(x, ((sh - th) / 2.0).round(), tw, th)
    }

    /// Everything resting may draw on, piece by piece: the wells with their
    /// soft shadows and keys, the buff at its widest, the held key's name
    /// and framed bar with its end caps, and the word for a rest under way.
    #[cfg(test)]
    pub(crate) fn parts(&self) -> [(&'static str, Rect); 6] {
        use rest::Kind;
        let k = self.scale as f32;
        let widest = |rects: Vec<Rect>| rects.into_iter().reduce(union).unwrap_or(Rect::ZERO);
        let wells =
            Kind::ALL.map(|kind| union(self.frames[kind.index()].inset(-k), self.key_rect(kind)));
        let buffs = Kind::ALL.map(|kind| self.buff_rects(kind, "10:00"));
        let mut hold = Kind::ALL.map(|kind| self.hold_name_rect(kind)).to_vec();
        hold.push(self.hold.inset(-(BORDER + 3.0) * k));
        let words = Kind::ALL.map(|kind| self.resting_rect(kind));
        [
            ("rests' wells", widest(wells.to_vec())),
            ("buff", widest(buffs.concat())),
            ("held key", widest(hold)),
            ("resting", widest(words.to_vec())),
            (
                "bargains",
                union(self.bargain, self.over(self.bargain, "7")),
            ),
            ("eye", self.eye),
        ]
    }
}

/// Resting, on the HUD (spec 4.2a). Always, in the bottom right corner, a
/// small well for each rest with its key over it: its picture while it is
/// still to be had here, a dark shape of it once it is spent, and in
/// [Town], where there is none. Over them, while a buff counts, its
/// picture, name and time left, Well Rested the brighter of the two. While
/// a rest key is held, the rest's name over a bar filling to where it
/// begins, and its well lit. During a rest, a word in the middle of the
/// dark that comes and goes with the eyes.
///
/// Beside the wells, while any bargain struck at an altar lasts, the mark of
/// one, and how many there are over it if it is not the only one.
pub fn draw_rest(ui: &mut Ui, view: &rest::RestView) {
    let s = scale(ui);
    let k = s as f32;
    let l = RestLayout::new(ui.width(), ui.height());
    for kind in rest::Kind::ALL {
        let frame = l.frames[kind.index()];
        let look = rest_look(view, kind);
        metal_frame(ui, frame, k);
        let well = frame.inset(SKILL_RIM * k);
        let edge = if look == RestLook::Held {
            SKILL_LIT
        } else {
            GROOVE
        };
        groove(ui, well, k, edge);
        ui.rect(well.x, well.y, well.w, well.h, WELL);
        let (style, key) = match look {
            RestLook::Held => (Style::Full, TEXT),
            RestLook::Ready => (Style::Full, TEXT_DIM),
            RestLook::Spent => (Style::Mono(REST_SPENT), KEY_EMPTY),
        };
        let (mark, size) = (Mark::Rest(kind), REST_ART * k);
        etching::draw(ui, mark, well.x + k, well.y + k, size, Color::WHITE, style);
        let r = l.key_rect(kind);
        ui.text(r.x, r.y, s, key, kind.def().key_name);
    }

    if view.bargains > 0 {
        let r = l.bargain;
        ui.rect(r.x, r.y, r.w, r.h, WELL.with_alpha(0.7));
        ui.rect_outline(r.x, r.y, r.w, r.h, k, RULE);
        let art = r.inset(2.0 * k);
        let mark = Mark::Sigil(sigils::Sigil::Bargain);
        etching::draw(ui, mark, art.x, art.y, art.w, Color::WHITE, Style::Full);
        if view.bargains > 1 {
            let count = view.bargains.to_string();
            let at = l.over(r, &count);
            ui.text(at.x, at.y, s, TEXT, &count);
        }
    }

    if let Some((kind, left)) = view.buff
        && left > 0.0
    {
        let time = rest_time(left);
        let [icon, name, clock] = l.buff_rects(kind, &time);
        let color = rest_color(kind);
        let (edge, time_color) = match kind {
            rest::Kind::Short => (RULE, TEXT_DIM),
            rest::Kind::Long => (color, TEXT),
        };
        ui.rect(icon.x, icon.y, icon.w, icon.h, WELL.with_alpha(0.7));
        ui.rect_outline(icon.x, icon.y, icon.w, icon.h, k, edge);
        let art = icon.inset(2.0 * k);
        let mark = Mark::Rest(kind);
        etching::draw(ui, mark, art.x, art.y, art.w, Color::WHITE, Style::Full);
        Lettering::label(s).draw(ui, name.x, name.y, color, kind.def().buff);
        Lettering::plain(s).draw(ui, clock.x, clock.y, time_color, &time);
    }

    if let Some((kind, fill)) = view.hold {
        let r = l.hold_name_rect(kind);
        let lt = Lettering::label(s);
        let shadow = Color::rgb8(12, 11, 9).with_alpha(0.7);
        lt.draw(ui, r.x + k, r.y + k, shadow, kind.def().name);
        lt.draw(ui, r.x, r.y, TEXT, kind.def().name);
        let bar = Bar {
            height: HOLD_BAR_H,
            fill,
            colors: HOLDING,
            alarm: false,
        };
        let (x, y) = (l.hold.x - BORDER * k, l.hold.y - BORDER * k);
        framed_bars(ui, x, y, HOLD_BAR_W, &[bar], k);
    }

    if let Some((kind, through)) = view.resting {
        let shut = rest::settled(kind, through * kind.def().takes);
        if shut > 0.0 {
            let r = l.resting_rect(kind);
            let color = TEXT_DIM.with_alpha(shut);
            Lettering::title(s).draw(ui, r.x, r.y, color, resting_text(kind));
        }
    }
}

/// The eye, a letter to a pixel: wide open in the light, half shut in a dim
/// place, and shut in the dark. `#` is its lids, `o` its iris.
const EYES: [[&str; 7]; 3] = [
    [
        "...##########...",
        ".##...oooo...##.",
        "#....oooooo....#",
        "#....oooooo....#",
        ".##...oooo...##.",
        "...##########...",
        "................",
    ],
    [
        "................",
        "...##########...",
        "###..oooooo..###",
        ".##...oooo...##.",
        "...##########...",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "##............##",
        ".###........###.",
        "...##########...",
        "..#...#..#...#..",
        "................",
    ],
];

/// How well seen the player is: an eye in a box over the belt, open as far
/// as there is light on them, `lit` from 0 to 1. It is dull while nobody
/// is after them, and its iris is blood once somebody is (`hunted`).
pub fn draw_eye(ui: &mut Ui, lit: f32, hunted: bool) {
    let k = scale(ui) as f32;
    let r = RestLayout::new(ui.width(), ui.height()).eye;
    let edge = if hunted { HUNTED } else { RULE };
    ui.rect(r.x, r.y, r.w, r.h, WELL.with_alpha(0.7));
    ui.rect_outline(r.x, r.y, r.w, r.h, k, edge);
    let eye = match lit {
        lit if lit >= 0.75 => &EYES[0],
        lit if lit >= 0.25 => &EYES[1],
        _ => &EYES[2],
    };
    let (lids, iris) = if hunted {
        (TEXT, HUNTED)
    } else {
        (TEXT_DIM, SKILL_LIT)
    };
    let (x, y) = (r.x + 2.0 * k, r.y + 7.0 * k);
    for (row, line) in eye.iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            let color = match c {
                '#' => lids,
                'o' => iris,
                _ => continue,
            };
            ui.rect(x + col as f32 * k, y + row as f32 * k, k, k, color);
        }
    }
}

/// The eye's iris and the edge of its box while somebody is after the player.
const HUNTED: Color = Color::rgb8(196, 62, 46);

/// A skill well's inside, at the design size: a sigil at two pixels to
/// each of its own, filling it.
const SKILL_WELL: f32 = sigils::GRID * 2.0;
/// The iron round a skill well, at the design size: the frame and the
/// groove inside it.
const SKILL_RIM: f32 = BORDER + 1.0;
/// Air between two skill wells' frames, at the design size.
const SKILL_GAP: f32 = 4.0;
/// Air between the room the belt keeps for the sight elixir's mark and
/// the first skill well, at the design size.
const SKILL_AFTER_BELT: f32 = 10.0;
/// How many of the font's rows a capital or a figure fills, from the top:
/// none of them reaches into the rows kept for descenders.
const CAP_ROWS: f32 = 7.0;
/// Air between a skill key's letter and the top of its well's frame, at
/// the design size: as the belt's numbers stand over its end caps.
const SKILL_KEY_ABOVE: f32 = 3.0;
/// The size of a cooldown's seconds, in HUD scale units: twice the labels',
/// to be read at a glance mid-fight.
const SKILL_SECONDS_SCALE: u32 = 2;
/// How much of a skill's picture is shaded over while it cannot be used:
/// all of it, this strongly, while it is refused for want of stamina, mana
/// or the right thing in hand, or while it cools down...
const SKILL_DIM: f32 = 0.62;
/// ...and while it cools down, the part not yet filled back up as well,
/// this strongly over that.
const SKILL_DRAIN: f32 = 0.55;
/// The light round a skill's well while it is under way: brass caught in
/// the light, as a trait's gauge brightens while it burns.
const SKILL_LIT: Color = Color::rgb8(222, 178, 98);

/// The bar of the time that what a skill left running has still to go, along
/// the foot of its well: how high it is and the dark edge round it, at the
/// design size, under a cooldown's seconds.
const EFFECT_BAR: f32 = 3.0;
const EFFECT_EDGE: f32 = 1.0;
/// How high the bar of what is held is, over that one, at the design size.
const EFFECT_HELD: f32 = 2.0;
/// Air between the letter of a skill's key and the time left over it, at the
/// design size. The word for it stands over the time as a rest's buff has
/// its two lines ([`BUFF_LINE`]).
const EFFECT_OVER_KEY: f32 = 3.0;

/// The time a skill's effect has left: the brass its well is lit in.
pub const LASTING: BarColors = BarColors {
    fill: Color::rgb8(186, 146, 78),
    lit: Color::rgb8(222, 178, 98),
    shade: Color::rgb8(116, 88, 44),
    track: Color::rgb8(26, 22, 14),
};
/// Force a Monk's Iron Body holds: dull copper, as it is seen to go out in
/// (see [`crate::particles::Effect::Force`]).
pub const HELD_FORCE: BarColors = BarColors {
    fill: Color::rgb8(178, 104, 66),
    lit: Color::rgb8(216, 142, 100),
    shade: Color::rgb8(106, 58, 36),
    track: Color::rgb8(27, 18, 13),
};

/// Where the skill wells go on a `w` x `h` screen with `shown` skills
/// trained: bottom centre, right of the belt past the room it keeps for the
/// sight elixir's mark, a small iron-framed well each in slot order, their
/// bottoms level with the vitals' well and the belt's end caps.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SkillsLayout {
    /// Each shown skill's iron frame, the first trained slot's first.
    pub frames: Vec<Rect>,
    scale: u32,
}

impl SkillsLayout {
    pub(crate) fn new(w: u32, h: u32, shown: usize) -> Self {
        let scale = scale_for(w, h);
        let k = scale as f32;
        let belt = BeltLayout::new(w, h);
        let side = (SKILL_WELL + 2.0 * SKILL_RIM) * k;
        let x = belt.mark.right() + SKILL_AFTER_BELT * k;
        let y = h as f32 - MARGIN * k - side;
        let frames = (0..shown.min(SLOTS))
            .map(|i| Rect::new(x + i as f32 * (side + SKILL_GAP * k), y, side, side))
            .collect();
        Self { frames, scale }
    }

    /// The dark inside of the well framed by `frame`, where the sigil goes.
    pub(crate) fn well(&self, frame: Rect) -> Rect {
        frame.inset(SKILL_RIM * self.scale as f32)
    }

    /// Where the key's letter goes over the well framed by `frame`: centred
    /// above it, outside the frame, in the belt's lettering for its numbers
    /// (a whole glyph tall, as [`Ui::text_centered`] draws it).
    pub(crate) fn key_rect(&self, frame: Rect, key: &str) -> Rect {
        let s = self.scale;
        let k = s as f32;
        let (tw, th) = text_size(s, key);
        let (tw, th) = (tw as f32, th as f32);
        let cx = (frame.x + frame.w / 2.0).round();
        let y = frame.y - (SKILL_KEY_ABOVE + GLYPH_HEIGHT as f32) * k;
        Rect::new(cx - (tw / 2.0).round(), y, tw, th)
    }

    /// Where a cooldown's seconds, as [`cooldown_text`] gives them, are
    /// drawn: in the middle of the well.
    pub(crate) fn seconds_rect(&self, frame: Rect, text: &str) -> Rect {
        let s = self.scale * SKILL_SECONDS_SCALE;
        let well = self.well(frame);
        let tw = text_size(s, text).0 as f32;
        let th = CAP_ROWS * s as f32;
        Rect::new(
            (well.center().x - tw / 2.0).round(),
            (well.center().y - th / 2.0).round(),
            tw,
            th,
        )
    }

    /// Where what a skill left running is shown for the well framed by
    /// `frame`: its word and under that the time left, centred over the
    /// key's letter, which an open full map may cover for as long as it is
    /// up; and at the foot of the well, where nothing does, the bar of what
    /// is held and under it the bar of the time.
    pub(crate) fn effect_rects(&self, frame: Rect, word: &str, time: &str) -> [Rect; 4] {
        let s = self.scale;
        let k = s as f32;
        let lt = Lettering::plain(s);
        let cx = (frame.x + frame.w / 2.0).round();
        let line = |text: &str, y: f32| {
            let tw = lt.width(text);
            Rect::new(cx - (tw / 2.0).round(), y, tw, lt.height())
        };
        let key_y = frame.y - (SKILL_KEY_ABOVE + GLYPH_HEIGHT as f32) * k;
        let time_y = key_y - EFFECT_OVER_KEY * k - lt.height();
        let well = self.well(frame);
        let edge = EFFECT_EDGE * k;
        let bar = |foot: f32, high: f32| {
            let high = high * k;
            Rect::new(well.x + edge, foot - high, well.w - 2.0 * edge, high)
        };
        let left = bar(well.bottom() - edge, EFFECT_BAR);
        let held = bar(left.y - edge, EFFECT_HELD);
        [
            line(word, time_y - BUFF_LINE * k),
            line(time, time_y),
            held,
            left,
        ]
    }

    /// Everything the wells may draw on: their frames, the frames' soft
    /// shadows and the keys' letters over them, at their widest. Nothing
    /// when no skill is shown.
    #[cfg(test)]
    pub(crate) fn bounds(&self, k: f32) -> Option<Rect> {
        self.frames
            .iter()
            .flat_map(|&f| {
                let keys = KEY_NAMES.map(|key| self.key_rect(f, key));
                [f.inset(-k), keys.into_iter().reduce(union).unwrap_or(f)]
            })
            .reduce(union)
    }
}

/// A cooldown's seconds left as the HUD shows them: whole seconds, rounded
/// up, so the last sliver is 1, and nothing over 99.
pub(crate) fn cooldown_text(left: f32) -> String {
    let left = if left > 0.0 { left.min(99.0) } else { 0.0 };
    format!("{}", left.ceil() as u32)
}

/// How a skill's well looks now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SkillLook {
    /// Ready: the key would start it.
    Ready,
    /// Under way: lit.
    Acting,
    /// Cooling down: dimmed, filling back up from the bottom as `progress`
    /// goes from 0 to 1, with `left` seconds to go.
    Cooling { progress: f32, left: f32 },
    /// Refused for another reason (stamina, mana, the wrong thing in
    /// hand): dimmed.
    Unavailable,
}

/// How `fighter`'s skill in `slot` looks now. A skill under way is lit
/// even though its cooldown began as it started.
pub(crate) fn skill_look(fighter: &Fighter, slot: usize) -> SkillLook {
    let skill = fighter.skills.get(slot).copied().flatten();
    if skill.is_some() && fighter.acting == skill {
        return SkillLook::Acting;
    }
    match fighter.skill_refusal(slot) {
        None => SkillLook::Ready,
        Some(Refusal::Cooldown) => {
            let progress = fighter.cooldown_progress(slot);
            SkillLook::Cooling {
                progress: if progress.is_nan() {
                    0.0
                } else {
                    progress.clamp(0.0, 1.0)
                },
                left: fighter.cooldowns.get(slot).copied().unwrap_or(0.0),
            }
        }
        Some(Refusal::Stamina | Refusal::Mana | Refusal::Weapon | Refusal::Target) => {
            SkillLook::Unavailable
        }
    }
}

/// What a skill has left running, as its well shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SkillEffect {
    /// What the player has of it, in a word.
    pub word: &'static str,
    /// Seconds of it left.
    pub left: f32,
    /// How much of its whole time that is, 0 to 1.
    pub share: f32,
    /// Iron Body's: how much force is held against the most there can be, 0
    /// to 1; `None` for none.
    pub held: Option<f32>,
    /// The bar is force's: Iron Body is over, and the time is how long what
    /// it held is still held for.
    pub spent: bool,
}

/// What `skill` has left running for `fighter`, if anything: Iron Body's few
/// breaths ("IRON") and then, while it lasts, the force they left ("FORCE");
/// Second Nature's while ("FREE"); a Shadowstep's moment ("UNSEEN"); and En
/// Garde's blade up ("GUARD").
pub(crate) fn skill_effect(fighter: &Fighter, skill: Skill) -> Option<SkillEffect> {
    let running = |word, left: f32, whole: f32| {
        // Less than nothing left, or a time that is no number, is none.
        (left > 0.0).then(|| SkillEffect {
            word,
            left,
            share: share(left, whole),
            held: None,
            spent: false,
        })
    };
    match skill {
        Skill::IronBody => {
            let held = (fighter.pent > 0.0).then(|| share(fighter.pent, fighter.pent_most()));
            running("IRON", fighter.iron, IRON_TIME)
                .or_else(|| {
                    held?;
                    running("FORCE", fighter.pent_left, PENT_TIME)
                        .map(|e| SkillEffect { spent: true, ..e })
                })
                .map(|e| SkillEffect { held, ..e })
        }
        Skill::SecondNature => running("FREE", fighter.nature, SECOND_NATURE_TIME),
        Skill::Shadowstep => running("UNSEEN", fighter.unseen, UNSEEN_TIME),
        Skill::EnGarde if fighter.is_on_guard() => {
            let whole = fighter.swing_times().0;
            let Swing::WindingUp { t } = fighter.swing else {
                return None;
            };
            running("GUARD", whole - t, whole)
        }
        _ => None,
    }
}

/// Draws `effect` on the well of `l` framed by `frame`: its word and the
/// time left over the key, as a rest's buff has them, and a bar along the
/// foot of the well that runs out with it; and while force is held, a second
/// bar over that one, as full as the force is of the most that can be. Once
/// only the force is left, all of it is in the force's copper.
fn draw_skill_effect(ui: &mut Ui, l: &SkillsLayout, frame: Rect, effect: &SkillEffect) {
    let s = l.scale;
    let k = s as f32;
    let time = rest_time(effect.left);
    let [word, clock, held, left] = l.effect_rects(frame, effect.word, &time);
    let colors = if effect.spent { HELD_FORCE } else { LASTING };
    let lt = Lettering::plain(s);
    let shadow = Color::rgb8(12, 11, 9).with_alpha(0.8);
    for (r, color, text) in [(word, colors.lit, effect.word), (clock, TEXT, &time)] {
        lt.draw(ui, r.x + k, r.y + k, shadow, text);
        lt.draw(ui, r.x, r.y, color, text);
    }
    let edge = -EFFECT_EDGE * k;
    let mut bar = |r: Rect, fill: f32, colors: BarColors| {
        let out = r.inset(edge);
        ui.rect(out.x, out.y, out.w, out.h, GROOVE);
        bar_fill(ui, r, fill, colors, k);
    };
    bar(left, effect.share, colors);
    if let Some(force) = effect.held {
        bar(held, force, HELD_FORCE);
    }
}

/// The trained skills of `fighter`, in slot order: each slot that has one.
fn shown_skills(fighter: &Fighter) -> Vec<(usize, Skill)> {
    fighter
        .skills
        .iter()
        .enumerate()
        .filter_map(|(slot, s)| s.map(|s| (slot, s)))
        .collect()
}

/// The skills on their keys, right of the belt: a small iron-framed well
/// each with the skill's sigil, and its key's letter over it as the belt
/// numbers its cells, dimmed while the skill cannot be had. Cooling
/// down, the picture is dimmed and shaded over from the top, the shade
/// draining away as it comes back, with the seconds left over it; refused
/// for want of stamina, mana or the right thing in hand, it is dimmed; under
/// way, its well is lit. While what a skill left behind it is running (see
/// [`skill_effect`]) the edge of its well stays lit, a bar at its foot runs
/// out, and the word for it and the time left are over the key. A slot with nothing trained is not drawn, so a
/// character with no skills draws nothing here.
pub fn draw_skills(ui: &mut Ui, fighter: &Fighter) {
    let shown = shown_skills(fighter);
    if shown.is_empty() {
        return;
    }
    let s = scale(ui);
    let k = s as f32;
    let l = SkillsLayout::new(ui.width(), ui.height(), shown.len());
    for (&(slot, skill), &frame) in shown.iter().zip(&l.frames) {
        let look = skill_look(fighter, slot);
        let effect = skill_effect(fighter, skill);
        metal_frame(ui, frame, k);
        let well = l.well(frame);
        let edge = if look == SkillLook::Acting || effect.is_some() {
            SKILL_LIT
        } else {
            GROOVE
        };
        groove(ui, well, k, edge);
        ui.rect(well.x, well.y, well.w, well.h, WELL);
        sigils::draw(
            ui,
            skill.def().sigil,
            well.x,
            well.y,
            well.w / sigils::GRID,
            Style::Full,
        );
        match look {
            SkillLook::Ready => {}
            SkillLook::Acting => {
                // Lit: a ring of light just inside the groove as well.
                ui.rect_outline(well.x, well.y, well.w, well.h, k, SKILL_LIT.with_alpha(0.5));
            }
            SkillLook::Unavailable => {
                ui.rect(well.x, well.y, well.w, well.h, WELL.with_alpha(SKILL_DIM));
            }
            SkillLook::Cooling { progress, left } => {
                ui.rect(well.x, well.y, well.w, well.h, WELL.with_alpha(SKILL_DIM));
                // What is still to come back, shaded from the top down; its
                // edge a hairline, so the level reads at a glance.
                let shade = (well.h * (1.0 - progress)).round();
                if shade > 0.0 {
                    let dark = WELL.with_alpha(SKILL_DRAIN);
                    ui.rect(well.x, well.y, well.w, shade, dark);
                    let edge_y = (well.y + shade - k).max(well.y);
                    ui.rect(well.x, edge_y, well.w, k, RULE.with_alpha(0.6));
                }
                let text = cooldown_text(left);
                let r = l.seconds_rect(frame, &text);
                let size = s * SKILL_SECONDS_SCALE;
                let shadow = Color::rgb8(12, 11, 9).with_alpha(0.8);
                ui.text(r.x + k, r.y + k, size, shadow, &text);
                ui.text(r.x, r.y, size, TEXT, &text);
            }
        }
        // The key above the well, as the belt numbers its cells: plain while
        // the skill can be had, barely there while it cannot.
        let key = KEY_NAMES.get(slot).copied().unwrap_or("");
        let key_color = match look {
            SkillLook::Ready | SkillLook::Acting => TEXT_DIM,
            SkillLook::Cooling { .. } | SkillLook::Unavailable => KEY_EMPTY,
        };
        let r = l.key_rect(frame, key);
        let cx = (frame.x + frame.w / 2.0).round();
        ui.text_centered(cx, r.y, s, key_color, key);
        if let Some(effect) = &effect {
            draw_skill_effect(ui, &l, frame, effect);
        }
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
/// it if it is not an ordinary one: a warning, in blood, unless the place
/// is `safe`. `alpha` fades it.
pub fn draw_banner(ui: &mut Ui, label: &str, kind: Option<&str>, safe: bool, alpha: f32) {
    let s = scale(ui);
    let k = s as f32;
    let (w, h) = (ui.width() as f32, ui.height() as f32);
    let cx = (w / 2.0).round();
    let y = (h * 0.2).round();
    ruled_title(ui, cx, y, &label.to_uppercase(), TEXT, alpha);
    if let Some(kind) = kind {
        let ky = y + 32.0 * k;
        let text = kind.to_uppercase();
        let color = if safe { TEXT_DIM } else { TEXT_BLOOD };
        ui.text_centered_spaced(cx, ky, s, 3 * s, color.with_alpha(alpha), &text);
    }
}

/// Letter size and spacing of the banner's lettering, in HUD scale units.
const TITLE_SCALE: u32 = 2;
const TITLE_SPACING: u32 = 5;
/// The gap between a title and its rules, and the rules' length, at the
/// design size.
const TITLE_GAP: f32 = 16.0;
const TITLE_RULE: f32 = 64.0;

/// `text` in the banner's lettering, centred on `cx` with its top at `y`,
/// with a hairline rule and a stud either side. `alpha` fades all of it.
fn ruled_title(ui: &mut Ui, cx: f32, y: f32, text: &str, color: Color, alpha: f32) {
    let s = scale(ui);
    let k = s as f32;
    let spacing = TITLE_SPACING * s;
    let size = TITLE_SCALE * s;
    ui.text_centered_spaced(cx, y, size, spacing, color.with_alpha(alpha), text);
    let half = text_size_spaced(size, spacing, text).0 as f32 / 2.0;
    let (gap, len) = (TITLE_GAP * k, TITLE_RULE * k);
    let ry = y + (GLYPH_HEIGHT as f32 - 1.0) * k;
    let rule = RULE.with_alpha(alpha * 0.8);
    ui.rect(cx - half - gap - len, ry, len, k, rule);
    ui.rect(cx + half + gap, ry, len, k, rule);
    stud_faded(ui, cx - half - gap - len - 3.0 * k, ry + k / 2.0, k, alpha);
    stud_faded(ui, cx + half + gap + len + 3.0 * k, ry + k / 2.0, k, alpha);
}

/// Everything [`ruled_title`] draws for `text` at `y` on a `w` x `h`
/// screen: the lettering, and the rules and studs either side.
#[cfg(test)]
pub(crate) fn ruled_title_rect(w: u32, h: u32, y: f32, text: &str) -> Rect {
    let s = scale_for(w, h);
    let k = s as f32;
    let cx = (w as f32 / 2.0).round();
    let (tw, th) = text_size_spaced(TITLE_SCALE * s, TITLE_SPACING * s, text);
    let reach = tw as f32 / 2.0 + (TITLE_GAP + TITLE_RULE + 3.0 + 1.0) * k;
    Rect::new(cx - reach, y, 2.0 * reach, th as f32)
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

/// A line telling the player what just happened, its top at `y`: above where
/// the prompt goes (see [`notice_rect`]), or wherever the full map has room
/// for it. `alpha` fades it.
pub fn draw_notice(ui: &mut Ui, text: &str, y: f32, alpha: f32) {
    let s = scale(ui);
    let k = s as f32;
    let w = ui.width() as f32;
    let spacing = 2 * s;
    let shadow = Color::rgb8(12, 11, 9).with_alpha(0.7 * alpha);
    ui.text_centered_spaced(w / 2.0 + k, y + k, s, spacing, shadow, text);
    ui.text_centered_spaced(w / 2.0, y, s, spacing, TEXT.with_alpha(alpha), text);
}

/// The name of an enemy as the HUD shows it.
pub fn enemy_name(enemy: &Enemy) -> String {
    let name = enemy.name();
    if enemy.elite {
        format!("Elite {name}")
    } else {
        name.to_string()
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
    for e in enemies.iter().filter(|e| e.is_alive() && !e.disguised()) {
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
/// screen that scale it up, one smaller than the design and the least.
#[cfg(test)]
pub(crate) const HUD_SIZES: [(u32, u32); 6] = [
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
    (800, 600),
    LEAST,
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
    let k = scale_for(w, h) as f32;
    let y = (h as f32 * 0.2).round();
    let title = ruled_title_rect(w, h, y, &label.to_uppercase());
    let bottom = y + (32.0 + GLYPH_HEIGHT as f32) * k;
    Rect::new(title.x, y, title.w, bottom - y)
}

/// What the HUD draws down the right of the screen and in the row at its
/// foot, with the side map up at `map`: all that map has to clear.
#[cfg(test)]
pub(crate) fn beside_the_side_map(w: u32, h: u32, map: Rect) -> Vec<(&'static str, Rect)> {
    let k = scale_for(w, h) as f32;
    let purse = PurseLayout::under(map, scale_for(w, h));
    let amount = purse_text(9_999_999);
    let mut out = vec![
        ("purse", purse.amount_rect(&amount)),
        ("purse's coins", purse.icon_rect(&amount)),
        (
            "coin gained",
            purse.feed_rect(&coin_change_text(-9_999_999)),
        ),
        ("level-up", level_up_bounds(w, h, 999)),
    ];
    let skills = SkillsLayout::new(w, h, SLOTS);
    out.extend(skills.bounds(k).map(|r| ("skill wells", r)));
    for &frame in &skills.frames {
        let effects = skills.effect_rects(frame, "GATHERED", "10:00");
        out.extend(effects.map(|r| ("skill's effect", r)));
    }
    out.extend(perk_light_rects(w, h).map(|r| ("lit sigils", r)));
    out.extend(RestLayout::new(w, h).parts());
    // The purse goes under the map: it has to clear what is below it.
    let buff = RestLayout::new(w, h).parts()[1].1;
    assert!(purse.feed_rect("-1").bottom() < buff.y, "{w}x{h}");
    out
}

/// Everything the level-up moment may draw on at `level`.
#[cfg(test)]
pub(crate) fn level_up_bounds(w: u32, h: u32, level: u32) -> Rect {
    let y = ExperienceLayout::new(w, h).moment_y;
    ruled_title_rect(w, h, y, &moment_text(level))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::EnemyKind;
    use crate::{
        grid::AsciiGrid,
        items::WeaponKind,
        rest::{Kind, RestView},
    };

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
        assert_eq!(ui.quad_count(), 2, "the track and the fill");
    }

    #[test]
    fn hud_scale_is_whole_and_at_least_one() {
        assert_eq!(scale(&Ui::new(1280, 720)), 1);
        assert_eq!(scale(&Ui::new(800, 600)), 1);
        assert_eq!(scale(&Ui::new(2560, 1440)), 2);
        assert_eq!(scale(&Ui::new(3840, 2160)), 3);
    }

    /// A damaged save can hold one word of megabytes, and is listed.
    #[test]
    fn text_of_any_length_is_cut_to_the_same_and_at_once() {
        let lt = Lettering::label(1);
        let cut = lt.fit(&"w".repeat(300), 200.0);
        assert!(cut.len() > 10 && cut.ends_with("..") && lt.width(&cut) <= 200.0);
        assert_eq!(lt.fit(&"w".repeat(5_000_000), 200.0), cut);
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
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    /// An inventory with potions, an elixir and a waystone in turn in the
    /// belt cells `cells`.
    fn belt_of(cells: &[usize]) -> Inventory {
        let mut inv = Inventory::new();
        for (n, &i) in cells.iter().enumerate() {
            let what = match n % 4 {
                0 => Consumable::HealthPotion(40),
                1 => Consumable::ManaPotion(30),
                2 => Consumable::SightElixir,
                _ => Consumable::Waystone,
            };
            let at = inv.add(potion(n as u32 + 1, what)).unwrap();
            inv.move_item(at, Place::Belt(i)).unwrap();
        }
        inv
    }

    #[test]
    fn the_belt_says_how_many_are_in_a_stack() {
        let quads = |n: u32| {
            let mut inv = Inventory::new();
            for id in 1..=n {
                assert!(inv.restore(Place::Belt(2), potion(id, Consumable::SightElixir)));
            }
            let mut ui = Ui::new(1280, 720);
            draw_belt(&mut ui, &inv, 0.0);
            ui.quad_count()
        };
        assert!(quads(2) > quads(1) && quads(3) > quads(1));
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
    fn what_is_on_the_weapon_shows_beside_the_belt_while_it_lasts() {
        for (w, h) in HUD_SIZES {
            let count = |coated: u8, oiled: u8| {
                let mut ui = Ui::new(w, h);
                draw_coats(&mut ui, coated, oiled);
                ui.quad_count()
            };
            assert_eq!(count(0, 0), 0);
            let (venom, oil) = (count(12, 0), count(0, 12));
            assert!(venom > 0 && oil > 0);
            assert_eq!(count(12, 12), venom + oil);
            // Neither on the other, nor on the sight elixir's between them.
            let l = BeltLayout::new(w, h);
            let [venom, oil] = l.coats;
            assert!(venom.bottom() <= l.mark.y && l.mark.bottom() <= oil.y);
        }
    }

    #[test]
    fn the_vitals_layout_matches_what_is_drawn() {
        // The bars' frame is where framed_bars puts it.
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let layout = VitalsLayout::new(w, h);
            let mut ui = Ui::new(w, h);
            let bars = vitals_frame_bars(&Fighter::default(), Alarms::default());
            let (outer, tracks) = framed_bars(
                &mut ui,
                layout.bars.x,
                layout.bars.y,
                VITALS_BAR_W,
                &bars,
                k,
            );
            assert_eq!(outer, layout.bars, "{w}x{h}");
            // The experience bar is the last track, the slimmest, under mana.
            assert_eq!(tracks.len(), 4);
            assert_eq!(tracks[3], layout.xp, "{w}x{h}");
            assert!(tracks[2].bottom() < layout.xp.y);
            assert!(layout.xp.h < tracks[2].h);
            assert_eq!(bars[3].colors, EXPERIENCE);
            // Its bottom where it always was, a little above the well's.
            assert_eq!(layout.bars.bottom() + 4.0 * k, layout.well.bottom());
        }
    }

    /// A character at `level` with `xp` towards the next and `points` to
    /// spend.
    fn hero(level: u32, xp: u64, points: u32) -> Character {
        let mut c = Character::new("Hero", crate::items::Class::Barbarian);
        (c.level, c.xp, c.points) = (level, xp, points);
        c
    }

    /// Every piece the experience may draw, at its widest: the level, the
    /// points waiting, a big gain, and the level-up moment.
    fn experience_pieces(w: u32, h: u32) -> [(&'static str, Rect); 4] {
        experience_pieces_with(w, h, false)
    }

    /// [`experience_pieces`] with or without the trait's gauge over the
    /// level.
    fn experience_pieces_with(w: u32, h: u32, gauge: bool) -> [(&'static str, Rect); 4] {
        let l = ExperienceLayout::with_gauge(w, h, gauge);
        [
            ("level", l.level_rect(&level_text(999))),
            ("points", l.points_rect(&points_text(99))),
            ("gain", l.gain_rect(&gain_text(99_999))),
            ("level-up", level_up_bounds(w, h, 999)),
        ]
    }

    #[test]
    fn the_experience_clears_the_rest_of_the_hud() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)] {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let vitals = VitalsLayout::new(w, h);
            let [well, caps, numbers] = vitals.parts(k);
            let belt = BeltLayout::new(w, h);
            let others = [
                ("weapon well", well),
                ("vitals' bars", caps),
                ("vitals' numbers", numbers),
                ("belt", belt.bounds(k)),
                ("floor label", floor_label_rect(w, h, label)),
                ("minimap", crate::map_ui::MinimapLayout::new(w, h).bounds()),
                ("enemy bar", enemy_bar_bounds(w, h)),
                ("banner", banner_bounds(w, h, long)),
                ("prompt", prompt_rect(w, h, long)),
                ("notice", notice_rect(w, h, long)),
            ];
            let pieces = experience_pieces(w, h);
            for (name, r) in pieces {
                assert!(screen.encloses(&r), "{w}x{h}: the {name} is off screen");
                for (other, o) in others {
                    assert!(
                        !r.inset(-2.0 * k).overlaps(&o),
                        "{w}x{h}: the {name} crowds the {other}: {r:?} {o:?}"
                    );
                }
            }
            for (i, (a, ra)) in pieces.iter().enumerate() {
                for (b, rb) in &pieces[i + 1..] {
                    assert!(!ra.overlaps(rb), "{w}x{h}: the {a} on the {b}");
                }
            }
            // The points and the gain have room beside the vitals' frame
            // and sit there, by the bar.
            let l = ExperienceLayout::new(w, h);
            for (name, r) in [&pieces[1], &pieces[2]] {
                assert!(r.x > caps.right() && r.y >= caps.y, "{w}x{h}: {name}");
            }
            assert!(pieces[2].1.y > pieces[1].1.bottom());
            let bar_mid = l.bar.center().y;
            assert!(pieces[2].1.y <= bar_mid && bar_mid <= pieces[2].1.bottom());
            // The bar lies in the vitals' frame; the moment stays clear of
            // the middle of the screen, where the fight is.
            assert!(vitals.bars.encloses(&l.bar));
            let moment = pieces[3].1;
            assert!(moment.bottom() < h as f32 * 0.4, "{w}x{h}: {moment:?}");
            // An open full map never hides the bar, the level or the lines.
            for floor in [(64, 64), (512, 512), (12, 12)] {
                let panel = crate::map_ui::FullMapLayout::new(w, h, floor.0, floor.1).panel;
                for (name, r) in &pieces[..3] {
                    assert!(!r.overlaps(&panel), "{w}x{h}: the map hides the {name}");
                }
                assert!(!l.bar.overlaps(&panel));
            }
        }
    }

    #[test]
    fn on_a_small_screen_the_lines_go_above_the_level() {
        // 800 x 600 leaves no room between the vitals and the belt.
        let (w, h) = (800, 600);
        let k = scale_for(w, h) as f32;
        let l = ExperienceLayout::new(w, h);
        let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
        let vitals = VitalsLayout::new(w, h);
        let belt = BeltLayout::new(w, h).bounds(k);
        let [_, level, points, gain] = [
            l.bar,
            l.level_rect(&level_text(999)),
            l.points_rect(&points_text(99)),
            l.gain_rect(&gain_text(99_999)),
        ];
        assert!(points.bottom() <= level.y && gain.bottom() <= points.y);
        for r in [level, points, gain] {
            assert!(screen.encloses(&r) && !r.overlaps(&belt));
            for part in vitals.parts(k) {
                assert!(!r.overlaps(&part), "{r:?} {part:?}");
            }
        }
    }

    #[test]
    fn the_bar_fills_with_the_level_and_never_breaks() {
        assert_eq!(xp_fill(0, 100), 0.0);
        assert_eq!(xp_fill(50, 100), 0.5);
        assert_eq!(xp_fill(99, 100), 0.99);
        assert_eq!(xp_fill(250, 100), 1.0);
        assert_eq!(xp_fill(10, 0), 0.0, "nothing needed: empty, no division");
        assert_eq!(xp_fill(u64::MAX, 0), 0.0);
        assert_eq!(xp_fill(u64::MAX, 1), 1.0);
        assert_eq!(xp_fill(u64::MAX / 2, u64::MAX), 0.5);
        // Drawn, an empty bar is nothing over the track; a full one fills
        // the whole track and no more.
        let fill_of = |c: &Character| {
            let mut ui = Ui::new(1280, 720);
            draw_experience(&mut ui, c, &Fighter::default(), &XpFeed::default());
            ui.quad_count()
        };
        let need = hero(3, 0, 0).xp_for_next_level();
        assert_eq!(fill_of(&hero(3, need / 2, 0)), fill_of(&hero(3, 0, 0)) + 1);
        assert_eq!(
            fill_of(&hero(3, need * 9, 0)),
            fill_of(&hero(3, need / 2, 0))
        );
    }

    #[test]
    fn the_words_the_experience_shows() {
        assert_eq!(level_text(3), "LV 3");
        assert_eq!(gain_text(12), "+12 XP");
        assert_eq!(moment_text(3), "LEVEL 3");
        assert_eq!(points_text(3), "I  SPEND 3 POINTS");
        assert_eq!(points_text(1), "I  SPEND 1 POINT");
    }

    #[test]
    fn the_gain_and_the_level_up_fade_in_and_out() {
        use crate::growth::GAIN_TIME;
        let feed = |gained, gained_left| XpFeed {
            gained,
            gained_left,
            level_up_left: 0.0,
        };
        assert_eq!(gain_alpha(&feed(12, GAIN_TIME)), 1.0);
        assert_eq!(gain_alpha(&feed(12, GAIN_FADE)), 1.0);
        assert!((gain_alpha(&feed(12, GAIN_FADE / 2.0)) - 0.5).abs() < 1e-6);
        for left in [0.0, -1.0, f32::NAN, f32::NEG_INFINITY] {
            assert_eq!(gain_alpha(&feed(12, left)), 0.0, "{left}");
        }
        assert_eq!(gain_alpha(&feed(0, GAIN_TIME)), 0.0, "nothing to show");
        assert_eq!(gain_alpha(&feed(12, f32::INFINITY)), 1.0);
        // The moment comes in quickly, holds, and goes slowly.
        assert_eq!(level_up_alpha(LEVEL_UP_TIME), 0.0);
        assert!(level_up_alpha(LEVEL_UP_TIME - 0.1) > 0.2);
        assert_eq!(level_up_alpha(LEVEL_UP_TIME / 2.0), 1.0);
        assert!(level_up_alpha(0.3) > 0.0 && level_up_alpha(0.3) < 0.5);
        for left in [0.0, -1.0, f32::NAN, f32::INFINITY, 1e9] {
            let a = level_up_alpha(left);
            assert!((0.0..=1.0).contains(&a), "{left}: {a}");
        }
        let mut last = 0.0;
        let mut left = LEVEL_UP_TIME;
        while left > LEVEL_UP_TIME - LEVEL_UP_IN {
            left -= 0.01;
            let a = level_up_alpha(left);
            assert!(a >= last, "fading in at {left}");
            last = a;
        }
    }

    #[test]
    fn the_experience_draws_in_every_state() {
        let feeds = [
            XpFeed::default(),
            XpFeed {
                gained: 12,
                gained_left: 2.0,
                level_up_left: 0.0,
            },
            XpFeed {
                gained: 450,
                gained_left: 2.5,
                level_up_left: 3.0,
            },
            XpFeed {
                gained: u64::MAX,
                gained_left: f32::NAN,
                level_up_left: f32::INFINITY,
            },
            XpFeed {
                gained: 0,
                gained_left: -3.0,
                level_up_left: -1.0,
            },
        ];
        let heroes = [
            hero(1, 0, 0),
            hero(2, 140, 3),
            hero(999, u64::MAX, u32::MAX),
            hero(0, 7, 1),
            hero(u32::MAX, u64::MAX, 0),
        ];
        for (w, h) in HUD_SIZES {
            for c in &heroes {
                for feed in &feeds {
                    let mut ui = Ui::new(w, h);
                    draw_experience(&mut ui, c, &Fighter::default(), feed);
                    assert!(!ui.is_empty(), "the level always shows");
                }
            }
        }
        // Each piece shows only when it has something to say.
        let count = |c: &Character, feed: &XpFeed| {
            let mut ui = Ui::new(1280, 720);
            draw_experience(&mut ui, c, &Fighter::default(), feed);
            ui.quad_count()
        };
        let quiet = count(&hero(2, 140, 0), &XpFeed::default());
        let waiting = count(&hero(2, 140, 3), &XpFeed::default());
        let gained = count(&hero(2, 140, 0), &feeds[1]);
        let level_up = XpFeed {
            level_up_left: 2.0,
            ..XpFeed::default()
        };
        let moment = count(&hero(2, 140, 0), &level_up);
        assert!(quiet < waiting && quiet < gained && quiet < moment);
        // Faded all the way out, the moment draws nothing.
        let gone = XpFeed {
            level_up_left: 0.0,
            ..level_up
        };
        assert_eq!(count(&hero(2, 140, 0), &gone), quiet);
    }

    /// Every piece the purse may draw, at its widest: the amount, its coins
    /// and a big change.
    fn purse_pieces(w: u32, h: u32) -> [(&'static str, Rect); 3] {
        let l = PurseLayout::new(w, h);
        let amount = purse_text(9_999_999);
        [
            ("amount", l.amount_rect(&amount)),
            ("coins", l.icon_rect(&amount)),
            ("change", l.feed_rect(&coin_change_text(-9_999_999))),
        ]
    }

    #[test]
    fn the_purse_clears_the_rest_of_the_hud() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let vitals = VitalsLayout::new(w, h);
            let [well, caps, numbers] = vitals.parts(k);
            let mut others = vec![
                ("weapon well", well),
                ("vitals' bars", caps),
                ("vitals' numbers", numbers),
                ("belt", BeltLayout::new(w, h).bounds(k)),
                ("floor label", floor_label_rect(w, h, label)),
                ("minimap", crate::map_ui::MinimapLayout::new(w, h).bounds()),
                ("enemy bar", enemy_bar_bounds(w, h)),
                ("banner", banner_bounds(w, h, label)),
                ("prompt", prompt_rect(w, h, long)),
                ("notice", notice_rect(w, h, long)),
            ];
            others.extend(experience_pieces(w, h));
            // A banner as long as the notice fits only from 1280 x 720 up.
            if w >= 1280 {
                others.push(("long banner", banner_bounds(w, h, long)));
            }
            // An open full map never hides the purse.
            for floor in [(64, 64), (512, 512), (12, 12)] {
                let map = crate::map_ui::FullMapLayout::new(w, h, floor.0, floor.1);
                others.push(("full map", map.panel));
            }
            let pieces = purse_pieces(w, h);
            for (name, r) in pieces {
                assert!(screen.encloses(&r), "{w}x{h}: the {name} is off screen");
                for (other, o) in &others {
                    assert!(
                        !r.inset(-2.0 * k).overlaps(o),
                        "{w}x{h}: the purse's {name} crowds the {other}: {r:?} {o:?}"
                    );
                }
            }
            for (i, (a, ra)) in pieces.iter().enumerate() {
                for (b, rb) in &pieces[i + 1..] {
                    assert!(!ra.overlaps(rb), "{w}x{h}: the {a} on the {b}");
                }
            }
            // Small, top right, right-aligned with the minimap over it.
            let minimap = crate::map_ui::MinimapLayout::new(w, h).frame;
            let [(_, amount), (_, coins), (_, change)] = pieces;
            assert_eq!(amount.right(), minimap.right());
            assert_eq!(change.right(), minimap.right());
            assert!(amount.y > minimap.bottom() && change.y > amount.bottom());
            assert!(coins.right() < amount.x);
            assert!(amount.h < h as f32 * 0.03, "{w}x{h}");
            assert!(change.bottom() < h as f32 * 0.4, "{w}x{h}");
        }
    }

    #[test]
    fn the_words_the_purse_shows() {
        assert_eq!(purse_text(37), "37");
        assert_eq!(purse_text(0), "0");
        assert_eq!(coin_change_text(12), "+12");
        assert_eq!(coin_change_text(-40), "-40");
    }

    #[test]
    fn the_coin_change_fades_as_the_experience_does() {
        use crate::purse::{CoinFeed, GAIN_TIME};
        let feed = |change, left| CoinFeed { change, left };
        assert_eq!(coin_change_alpha(&feed(12, GAIN_TIME)), 1.0);
        assert_eq!(coin_change_alpha(&feed(-40, GAIN_FADE)), 1.0);
        assert!((coin_change_alpha(&feed(12, GAIN_FADE / 2.0)) - 0.5).abs() < 1e-6);
        for left in [0.0, -1.0, f32::NAN, f32::NEG_INFINITY] {
            assert_eq!(coin_change_alpha(&feed(12, left)), 0.0, "{left}");
        }
        assert_eq!(
            coin_change_alpha(&feed(0, GAIN_TIME)),
            0.0,
            "nothing to show"
        );
        // A feed noted and run down goes off the HUD.
        let mut f = CoinFeed::default();
        f.note(12);
        f.note(-40);
        assert_eq!(f.change, -28);
        assert_eq!(coin_change_alpha(&f), 1.0);
        f.tick(GAIN_TIME + 0.1);
        assert_eq!(coin_change_alpha(&f), 0.0);
    }

    #[test]
    fn the_purse_draws_in_every_state() {
        use crate::purse::CoinFeed;
        let feeds = [
            CoinFeed::default(),
            CoinFeed {
                change: 12,
                left: 2.0,
            },
            CoinFeed {
                change: -40,
                left: 0.3,
            },
            CoinFeed {
                change: i64::MIN,
                left: f32::NAN,
            },
            CoinFeed {
                change: i64::MAX,
                left: f32::INFINITY,
            },
        ];
        for (w, h) in HUD_SIZES {
            for currency in [0, 37, 9_999_999, u64::MAX] {
                for feed in &feeds {
                    let mut ui = Ui::new(w, h);
                    draw_purse(&mut ui, currency, feed, Rect::ZERO);
                    assert!(!ui.is_empty(), "the purse always shows");
                }
            }
        }
        // The change shows only while it is up, gained or spent.
        let count = |feed: &CoinFeed| {
            let mut ui = Ui::new(1280, 720);
            draw_purse(&mut ui, 37, feed, Rect::ZERO);
            ui.quad_count()
        };
        let quiet = count(&feeds[0]);
        assert!(count(&feeds[1]) > quiet && count(&feeds[2]) > quiet);
        assert_eq!(count(&feeds[3]), quiet);
    }

    /// A character of the class whose trait `t` is, with it for the run and
    /// `count` stored, stacked or taken.
    fn with_trait(t: crate::traits::Trait, count: u32) -> Character {
        let mut c = Character::new("Hero", t.class());
        c.run_trait = Some(t);
        let state = &mut c.trait_state;
        (state.rage, state.stacks, state.surges, state.floors) =
            (count as f32, count, count, count);
        c
    }

    /// The labels the traits' gauges have, from the traits themselves.
    fn gauge_labels() -> Vec<&'static str> {
        crate::traits::Trait::ALL
            .into_iter()
            .filter_map(|t| crate::traits::gauge(&with_trait(t, 1)))
            .map(|g| g.label)
            .collect()
    }

    #[test]
    fn the_trait_gauge_clears_the_rest_of_the_hud() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        let labels = gauge_labels();
        assert_eq!(labels.len(), 5, "rage, kills, surges, floors and shot");
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let vitals = VitalsLayout::new(w, h);
            let [well, caps, numbers] = vitals.parts(k);
            let mut others = vec![
                ("weapon well", well),
                ("vitals' bars", caps),
                ("vitals' numbers", numbers),
                ("experience bar", vitals.xp),
                ("belt", BeltLayout::new(w, h).bounds(k)),
                ("floor label", floor_label_rect(w, h, label)),
                ("minimap", crate::map_ui::MinimapLayout::new(w, h).bounds()),
                ("enemy bar", enemy_bar_bounds(w, h)),
                ("banner", banner_bounds(w, h, label)),
                ("prompt", prompt_rect(w, h, long)),
                ("notice", notice_rect(w, h, long)),
            ];
            others.extend(experience_pieces_with(w, h, true));
            others.extend(purse_pieces(w, h));
            // An open full map never hides it, as it never hides the level.
            if w >= 1280 {
                for floor in [(64, 64), (512, 512), (12, 12)] {
                    let map = crate::map_ui::FullMapLayout::new(w, h, floor.0, floor.1);
                    others.push(("full map", map.panel));
                }
            }
            let level = ExperienceLayout::with_gauge(w, h, true).level_rect(&level_text(999));
            for name in &labels {
                // The widest count a trait keeps is rage's 150.
                for value in ["0", "60", "150"] {
                    let l = TraitLayout::new(w, h, name, value);
                    let bounds = l.bounds(k);
                    assert!(screen.encloses(&bounds), "{w}x{h}: {name} off screen");
                    for (other, o) in &others {
                        assert!(
                            !bounds.inset(-2.0 * k).overlaps(o),
                            "{w}x{h}: the {name} gauge crowds the {other}: {bounds:?} {o:?}"
                        );
                    }
                    // Label, bar, count and key in a row, apart.
                    assert!(l.label.right() < l.bar.x - k, "{w}x{h}");
                    assert!(l.bar.right() + k < l.value.x, "{w}x{h}");
                    assert!(l.value.right() < l.key.x, "{w}x{h}");
                    // Just over the level, from the weapon well's left edge:
                    // part of the character's state with the vitals.
                    assert_eq!(l.label.x, well.x);
                    assert!(bounds.bottom() < level.y, "{w}x{h}");
                    assert!(level.y - bounds.bottom() < 8.0 * k, "{w}x{h}: near it");
                    // Small: never wider than the vitals' bars.
                    assert!(bounds.w < caps.w, "{w}x{h}");
                }
                // The key stays put as the count grows.
                let key = |v| TraitLayout::new(w, h, name, v).key;
                assert_eq!(key("0"), key("150"));
            }
        }
    }

    #[test]
    fn with_a_gauge_on_a_small_screen_the_lines_go_above_it() {
        let (w, h) = (800, 600);
        let gauge = TraitLayout::new(w, h, "SURGE", "150").bounds(1.0);
        let l = ExperienceLayout::with_gauge(w, h, true);
        let points = l.points_rect(&points_text(99));
        let gain = l.gain_rect(&gain_text(99_999));
        assert!(points.bottom() < gauge.y && gain.bottom() < points.y);
        // Without one, they sit where they always did.
        let plain = ExperienceLayout::new(w, h).points_rect(&points_text(99));
        assert_eq!(plain.bottom() + 4.0, l.level_rect("LV 1").y);
    }

    #[test]
    fn each_gauge_has_colours_of_its_own() {
        use crate::traits::{Trait, gauge};
        let colors = |c: &Character| gauge_colors(&gauge(c).expect("a gauge"));
        let mut burning = with_trait(Trait::Bloodinfused, 90);
        crate::traits::loose(&mut burning);
        let all = [
            colors(&with_trait(Trait::Bloodinfused, 90)),
            colors(&burning),
            colors(&with_trait(Trait::Alexithymia, 7)),
            colors(&with_trait(Trait::Powersurge, 7)),
            colors(&with_trait(Trait::Ironfist, 7)),
            colors(&with_trait(Trait::Parrrley, 0)),
        ];
        assert_eq!(all[0], RAGE);
        assert_eq!(all[4], FLOORS);
        assert_eq!(all[1], FRENZY, "loosed rage burns hotter");
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a, b);
            }
            for other in [HEALTH, STAMINA, MANA, EXPERIENCE] {
                assert_ne!(*a, other);
            }
        }
        // Rage is in the blood reds: red well over green and blue.
        for c in [RAGE.fill, FRENZY.fill] {
            assert!(c.r > 2.0 * c.g && c.r > 1.5 * c.b, "{c:?}");
        }
        // At rest a gauge's fill fades; its track does not.
        let rest = RAGE.faded(GAUGE_REST);
        assert_eq!(rest.track, RAGE.track);
        assert!(rest.fill.a < RAGE.fill.a);
    }

    #[test]
    fn the_trait_gauge_draws_in_every_state() {
        use crate::traits::Gauge;
        assert_eq!(trait_key_text(), "R");
        let gauge = |fill, value, lit, ready| Gauge {
            label: "RAGE",
            fill,
            value,
            lit,
            ready,
        };
        for (w, h) in HUD_SIZES {
            for label in gauge_labels() {
                for fill in [0.0, 0.5, 1.0, 2.0, -1.0, f32::NAN] {
                    for value in [0, 150, u32::MAX] {
                        for (lit, ready) in [(false, false), (true, false), (false, true)] {
                            let mut ui = Ui::new(w, h);
                            let g = Gauge {
                                label,
                                ..gauge(fill, value, lit, ready)
                            };
                            draw_trait(&mut ui, &g);
                            assert!(!ui.is_empty());
                        }
                    }
                }
            }
        }
        let count = |g: &Gauge| {
            let mut ui = Ui::new(1280, 720);
            draw_trait(&mut ui, g);
            ui.quad_count()
        };
        // The key shows only when the trait is ready to be loosed; at work
        // the gauge is brighter, not bigger.
        let rest = count(&gauge(0.6, 90, false, false));
        assert!(count(&gauge(0.6, 90, false, true)) > rest);
        assert_eq!(count(&gauge(0.6, 90, true, false)), rest);
        // An empty gauge is a bare track.
        assert!(count(&gauge(0.0, 0, false, false)) < rest);
    }

    /// A character of `class` wearing an amulet that carries `kinds`.
    fn wearing_enchants(class: crate::items::Class, kinds: &[Enchant]) -> Character {
        let mut c = Character::new("Hero", class);
        let amulet = Item {
            id: crate::items::ItemId(1),
            name: "Amulet".to_string(),
            rarity: crate::items::Rarity::Legendary,
            kind: crate::items::ItemKind::Amulet,
            bonuses: crate::items::Attributes::ZERO,
            item_level: 1,
            enchants: kinds
                .iter()
                .map(|&kind| enchants::Enchantment {
                    kind,
                    power: kind.range().1,
                })
                .collect(),
            modifiers: Vec::new(),
        };
        let at = c.inventory.add(amulet).expect("room");
        c.inventory.equip(at).expect("it equips");
        c
    }

    #[test]
    fn the_enchant_tallies_clear_the_rest_of_the_hud() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let vitals = VitalsLayout::new(w, h);
            let [well, caps, numbers] = vitals.parts(k);
            for gauge in [false, true] {
                let mut others = vec![
                    ("weapon well", well),
                    ("vitals' bars", caps),
                    ("vitals' numbers", numbers),
                    ("experience bar", vitals.xp),
                    ("belt", BeltLayout::new(w, h).bounds(k)),
                    ("floor label", floor_label_rect(w, h, label)),
                    ("minimap", crate::map_ui::MinimapLayout::new(w, h).bounds()),
                    ("enemy bar", enemy_bar_bounds(w, h)),
                    ("banner", banner_bounds(w, h, label)),
                    ("prompt", prompt_rect(w, h, long)),
                    ("notice", notice_rect(w, h, long)),
                ];
                // The lines over the level go over the tallies too.
                let l = ExperienceLayout::with_over(w, h, gauge as usize + Tally::ALL.len());
                others.extend([
                    ("level", l.level_rect(&level_text(999))),
                    ("points", l.points_rect(&points_text(99))),
                    ("gain", l.gain_rect(&gain_text(99_999))),
                    ("level-up", level_up_bounds(w, h, 999)),
                ]);
                others.extend(purse_pieces(w, h));
                if gauge {
                    for name in gauge_labels() {
                        let g = TraitLayout::new(w, h, name, "150").bounds(k);
                        others.push(("trait gauge", g));
                    }
                }
                // An open full map never hides them, as it never hides the
                // gauge.
                if w >= 1280 {
                    for floor in [(64, 64), (512, 512), (12, 12)] {
                        let map = crate::map_ui::FullMapLayout::new(w, h, floor.0, floor.1);
                        others.push(("full map", map.panel));
                    }
                }
                let all: Vec<TallyLayout> = Tally::ALL
                    .into_iter()
                    .enumerate()
                    .map(|(i, t)| TallyLayout::new(w, h, gauge, i, t))
                    .collect();
                for (i, (t, l)) in Tally::ALL.into_iter().zip(&all).enumerate() {
                    let b = l.bounds(k);
                    let what = format!("{w}x{h} gauge {gauge}: {t:?}");
                    assert!(screen.encloses(&b), "{what} off screen");
                    for (other, o) in &others {
                        assert!(
                            !b.inset(-2.0 * k).overlaps(o),
                            "{what} crowds the {other}: {b:?} {o:?}"
                        );
                    }
                    for u in &all[i + 1..] {
                        assert!(!b.overlaps(&u.bounds(k)), "{what}");
                    }
                    // A column from the weapon well's edge, the bars lined
                    // up, small beside the vitals.
                    assert_eq!(l.label.x, well.x);
                    assert_eq!(l.bar.x, all[0].bar.x);
                    assert!(l.label.right() < l.bar.x - k, "{what}");
                    assert!(b.w < caps.w * 0.6, "{what}");
                }
                // Stacked upwards from the level, the first just over it or
                // over the gauge.
                for pair in all.windows(2) {
                    assert!(pair[1].bounds(k).bottom() < pair[0].bounds(k).y);
                }
                let level = l.level_rect(&level_text(999));
                assert!(all[0].bounds(k).bottom() < level.y);
            }
        }
    }

    #[test]
    fn with_tallies_on_a_small_screen_the_lines_go_above_them() {
        let (w, h) = (800, 600);
        let last = Tally::ALL.len() - 1;
        let top = TallyLayout::new(w, h, true, last, Tally::Ward).bounds(1.0);
        let l = ExperienceLayout::with_over(w, h, 1 + Tally::ALL.len());
        let points = l.points_rect(&points_text(99));
        let gain = l.gain_rect(&gain_text(99_999));
        assert!(points.bottom() < top.y && gain.bottom() < points.y);
        // As they go above the gauge alone.
        assert_eq!(
            ExperienceLayout::with_over(w, h, 1).points_rect("X").y,
            ExperienceLayout::with_gauge(w, h, true).points_rect("X").y
        );
    }

    #[test]
    fn the_tallies_say_what_the_fight_counts() {
        let fighter = |flurry: u8, riposte: f32, still: f32| Fighter {
            flurry,
            riposte,
            still,
            ..Fighter::default()
        };
        let state = |t, f: &Fighter| tally_state(t, f);
        // Flurry: a pip a hit, to its most.
        let f = fighter(3, 0.0, 0.0);
        assert_eq!(state(Tally::Flurry, &f).pips, 3);
        assert!(state(Tally::Flurry, &f).lit);
        assert_eq!(
            state(Tally::Flurry, &fighter(200, 0.0, 0.0)).pips,
            enchants::FLURRY_MAX
        );
        assert!(!state(Tally::Flurry, &fighter(0, 0.0, 0.0)).lit);
        // Riposte: lit while a parry waits to be answered, draining.
        let half = state(
            Tally::Riposte,
            &fighter(0, enchants::RIPOSTE_WINDOW / 2.0, 0.0),
        );
        assert!(half.lit && (half.fill - 0.5).abs() < 1e-6);
        for gone in [0.0, -1.0, f32::NAN] {
            let s = state(Tally::Riposte, &fighter(0, gone, 0.0));
            assert!(!s.lit && s.fill == 0.0, "{gone}");
        }
        // Steady: filling while still, lit once full.
        let s = state(Tally::Steady, &fighter(0, 0.0, enchants::STEADY_TIME / 2.0));
        assert!(!s.lit && (s.fill - 0.5).abs() < 1e-6);
        let s = state(Tally::Steady, &fighter(0, 0.0, enchants::STEADY_TIME * 3.0));
        assert!(s.lit && s.fill == 1.0);
    }

    #[test]
    fn the_tallies_show_only_while_worn_and_draw_in_every_state() {
        use crate::items::Class;
        let rest = Fighter::default();
        assert!(tallies(&Worn::NONE, &rest).is_empty());
        let bare = Character::new("Hero", Class::Ranger);
        let ranger = wearing_enchants(Class::Ranger, &[Enchant::Steady, Enchant::Flurry]);
        assert_eq!(
            tallies(&enchants::worn(&ranger.inventory), &rest),
            [Tally::Flurry, Tally::Steady]
        );
        // Not every enchant keeps a count.
        let other = wearing_enchants(Class::Mage, &[Enchant::Vigil, Enchant::Leeching]);
        assert!(tallies(&enchants::worn(&other.inventory), &rest).is_empty());
        let every: Vec<Enchant> = Tally::ALL.into_iter().filter_map(Tally::enchant).collect();
        let all = wearing_enchants(Class::Barbarian, &every);
        let count = |c: &Character, f: &Fighter, (w, h): (u32, u32)| {
            let mut ui = Ui::new(w, h);
            draw_enchants(&mut ui, c, f);
            ui.quad_count()
        };
        let states = [
            Fighter::default(),
            Fighter {
                flurry: 5,
                riposte: 1.0,
                still: 9.0,
                ..Fighter::default()
            },
            Fighter {
                flurry: u8::MAX,
                riposte: f32::NAN,
                still: f32::INFINITY,
                ..Fighter::default()
            },
        ];
        for size in HUD_SIZES {
            for f in &states {
                assert_eq!(count(&bare, f, size), 0, "nothing worn, nothing shown");
                assert_eq!(count(&other, f, size), 0);
                let some = count(&ranger, f, size);
                let every = count(&all, f, size);
                assert!(0 < some && some < every, "{size:?}");
            }
        }
        // At work a tally is brighter, not bigger: Flurry's pips are drawn
        // either way, Riposte's and Steady's bars gain a fill.
        let rest = count(&all, &states[0], (1280, 720));
        assert!(count(&all, &states[1], (1280, 720)) > rest);
    }

    /// A fighter with half its health and `edge`, `quick_left` and `ward` of
    /// what the passives' rules give.
    fn keen(edge: f32, quick_left: f32, ward: f32) -> Fighter {
        let mut f = Fighter {
            health: 50.0,
            max_health: 100.0,
            ..Fighter::default()
        };
        (f.knack.edge, f.knack.quick_left, f.knack.ward) = (edge, quick_left, ward);
        f
    }

    #[test]
    fn what_the_passives_give_is_tallied_while_it_is_in_force() {
        let shown = |f: &Fighter| tallies(&Worn::NONE, f);
        assert!(shown(&keen(0.0, 0.0, 0.0)).is_empty());
        assert_eq!(shown(&keen(0.25, 0.0, 0.0)), [Tally::Edge]);
        let f = keen(EDGE_CAP, QUICK_FULL / 2.0, 5.0);
        assert_eq!(shown(&f), [Tally::Edge, Tally::Quick, Tally::Ward]);
        let fill = |t| tally_state(t, &f).fill;
        assert_eq!((fill(Tally::Edge), fill(Tally::Quick)), (1.0, 0.5));
        assert!((fill(Tally::Ward) - 0.25).abs() < 1e-6);
        // The longest any passive quickens for fills the bar, and no more.
        for class in crate::items::Class::ALL {
            for rule in crate::training::catalogue(class)
                .iter()
                .flat_map(|d| d.rules)
            {
                if let combat::rules::Rule::On(on) = rule
                    && let combat::rules::Does::Quicken(_, seconds) = on.does
                {
                    assert!(seconds <= QUICK_FULL);
                }
            }
        }
        for (w, h) in HUD_SIZES {
            let count = |f: &Fighter| {
                let mut ui = Ui::new(w, h);
                let ch = Character::new("Hero", crate::items::Class::Monk);
                draw_enchants(&mut ui, &ch, f);
                ui.quad_count()
            };
            assert_eq!(count(&keen(0.0, 0.0, 0.0)), 0);
            assert!(count(&keen(0.1, 0.0, 0.0)) < count(&f));
        }
    }

    #[test]
    fn a_ward_lies_past_the_health_it_guards_and_never_off_the_bar() {
        assert_eq!(ward_span(&keen(0.0, 0.0, 0.0)), None);
        let [from, to] = ward_span(&keen(0.0, 0.0, 20.0)).unwrap();
        assert!((from - 0.5).abs() < 1e-6 && (to - 0.7).abs() < 1e-6);
        let mut whole = keen(0.0, 0.0, 20.0);
        whole.health = 100.0;
        let [from, to] = ward_span(&whole).unwrap();
        assert!((from - 0.8).abs() < 1e-6 && to == 1.0);
        let drawn = |f: &Fighter| {
            let mut ui = Ui::new(1280, 720);
            draw_vitals(&mut ui, f, Alarms::default(), None);
            ui.quad_count()
        };
        assert_eq!(drawn(&keen(0.0, 0.0, 9.0)), drawn(&keen(0.0, 0.0, 0.0)) + 2);
    }

    #[test]
    fn a_passive_s_sigil_lights_and_goes_out() {
        let mut lights = PerkLights::default();
        let lit = |l: &PerkLights| l.0.iter().map(|l| l.0).collect::<Vec<_>>();
        for sigil in [Sigil::Bulwark, Sigil::Butcher, Sigil::ThickHide] {
            lights.light(sigil);
            lights.tick(0.1);
        }
        // One that fires again relights where it is.
        lights.light(Sigil::Bulwark);
        assert_eq!(
            lit(&lights),
            [Sigil::Bulwark, Sigil::Butcher, Sigil::ThickHide]
        );
        assert_eq!(lights.0[0].1, PERK_LIGHT_TIME);
        // Four at most: a fifth takes the place of the oldest.
        lights.light(Sigil::Drumbeat);
        lights.light(Sigil::RedMist);
        assert_eq!(
            lit(&lights),
            [
                Sigil::Bulwark,
                Sigil::RedMist,
                Sigil::ThickHide,
                Sigil::Drumbeat
            ]
        );
        for size in HUD_SIZES {
            let mut ui = Ui::new(size.0, size.1);
            draw_perk_lights(&mut ui, &lights);
            assert!(!ui.is_empty());
        }
        lights.tick(PERK_LIGHT_TIME);
        assert_eq!(lights, PerkLights::default());
    }

    #[test]
    fn the_lit_sigils_stand_clear_beside_the_skills() {
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let rects = perk_light_rects(w, h);
            let skills = SkillsLayout::new(w, h, SLOTS).bounds(k).expect("shown");
            for (i, r) in rects.iter().enumerate() {
                let r = r.inset(-k);
                assert!(screen.encloses(&r), "{w}x{h}: {i} off screen");
                assert!(!r.overlaps(&skills), "{w}x{h}: {i} on the skills");
                for (what, other) in RestLayout::new(w, h).parts() {
                    assert!(!r.overlaps(&other), "{w}x{h}: {i} on the {what}");
                }
                for next in &rects[i + 1..] {
                    assert!(!r.overlaps(&next.inset(-k)), "{w}x{h}");
                }
            }
        }
        // As large as the skills' own at the design size.
        assert_eq!(perk_light_rects(1280, 720)[0].w, SKILL_WELL);
    }

    /// A fighter with `skills` on its keys, as if trained, and a sword in
    /// hand.
    fn skilled(skills: [Option<Skill>; SLOTS]) -> Fighter {
        let mut f = Fighter::default();
        f.learn(skills);
        f
    }

    /// Every way of having skills on the keys: none, either one alone, and
    /// both.
    fn skill_sets() -> [[Option<Skill>; SLOTS]; 4] {
        [
            [None, None],
            [Some(Skill::Whirl), None],
            [None, Some(Skill::WarCry)],
            [Some(Skill::Whirl), Some(Skill::WarCry)],
        ]
    }

    #[test]
    fn the_skill_wells_clear_the_rest_of_the_hud_at_every_size() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let vitals = VitalsLayout::new(w, h);
            let [well, caps, numbers] = vitals.parts(k);
            let belt = BeltLayout::new(w, h).bounds(k);
            let mut others = vec![
                ("weapon well", well),
                ("vitals' bars", caps),
                ("vitals' numbers", numbers),
                ("experience bar", vitals.xp),
                ("belt", belt),
                ("floor label", floor_label_rect(w, h, label)),
                ("minimap", crate::map_ui::MinimapLayout::new(w, h).bounds()),
                ("enemy bar", enemy_bar_bounds(w, h)),
                ("banner", banner_bounds(w, h, label)),
                ("prompt", prompt_rect(w, h, long)),
                ("notice", notice_rect(w, h, long)),
            ];
            // The lines over the level, wherever the gauge and the tallies
            // under them send them.
            for over in 0..=1 + Tally::ALL.len() {
                let l = ExperienceLayout::with_over(w, h, over);
                others.extend([
                    ("level", l.level_rect(&level_text(999))),
                    ("points", l.points_rect(&points_text(99))),
                    ("gain", l.gain_rect(&gain_text(99_999))),
                ]);
            }
            others.push(("level-up", level_up_bounds(w, h, 999)));
            others.extend(purse_pieces(w, h));
            for name in gauge_labels() {
                others.push(("trait gauge", TraitLayout::new(w, h, name, "150").bounds(k)));
            }
            for gauge in [false, true] {
                for (i, t) in Tally::ALL.into_iter().enumerate() {
                    others.push(("tally", TallyLayout::new(w, h, gauge, i, t).bounds(k)));
                }
            }
            // An open full map never hides them, as it never hides the
            // level or the gauge.
            if w >= 1280 {
                for floor in [(64, 64), (512, 512), (12, 12)] {
                    let map = crate::map_ui::FullMapLayout::new(w, h, floor.0, floor.1);
                    others.push(("full map", map.panel));
                }
            }
            // Nothing new for a character with no skills.
            let none = SkillsLayout::new(w, h, 0);
            assert!(none.frames.is_empty() && none.bounds(k).is_none());
            for shown in 1..=SLOTS {
                let l = SkillsLayout::new(w, h, shown);
                let what = format!("{w}x{h} with {shown}");
                // What a skill left running, at its widest, on any of them.
                // An open full map may cover its words, and nothing else
                // does; its bars are inside the well, which nothing covers.
                let rests = RestLayout::new(w, h).parts();
                let others = others.iter().filter(|(other, _)| *other != "full map");
                let others: Vec<_> = others.chain(&rests[..2]).collect();
                for &frame in &l.frames {
                    for word in EFFECT_WORDS {
                        let [name, time, held, left] = l.effect_rects(frame, word, "0:08");
                        let words = union(name, time).inset(-k);
                        assert!(screen.encloses(&words), "{what}: {word}");
                        for (other, o) in &others {
                            assert!(!words.overlaps(o), "{what}: {word} on the {other}");
                        }
                        let key = l.key_rect(frame, KEY_NAMES[0]);
                        assert!(name.bottom() < time.y && time.bottom() < key.y);
                        assert!(name.w < frame.w + SKILL_GAP * k, "{what}: {word}");
                        assert!((words.center().x - frame.center().x).abs() <= 1.5);
                        // At the foot of the well, one over the other, under
                        // a cooldown's seconds.
                        let bars = union(held, left).inset(-k);
                        assert!(l.well(frame).encloses(&bars), "{what}: {bars:?}");
                        assert!(held.bottom() < left.y, "{what}");
                        let seconds = l.seconds_rect(frame, &cooldown_text(99.0));
                        assert!(seconds.bottom() <= bars.y, "{what}: {seconds:?} {bars:?}");
                    }
                }
                assert_eq!(l.frames.len(), shown);
                let bounds = l.bounds(k).expect("something shown");
                assert!(screen.encloses(&bounds), "{what}: off screen {bounds:?}");
                for (other, o) in &others {
                    assert!(
                        !bounds.inset(-2.0 * k).overlaps(o),
                        "{what}: the skill wells crowd the {other}: {bounds:?} {o:?}"
                    );
                }
                for (i, &frame) in l.frames.iter().enumerate() {
                    let inside = l.well(frame);
                    assert!(frame.encloses(&inside), "{what}");
                    // The sigil fills the well at a whole number of pixels
                    // to each of its own.
                    assert_eq!(inside.w, inside.h);
                    let u = inside.w / sigils::GRID;
                    assert!(u >= 2.0 && u.fract() == 0.0, "{what}: {u}");
                    // The widest seconds fit in the well; the key's letter
                    // stands over it, centred and clear of the frame and
                    // its shadow, level with the next well's, as the
                    // belt's numbers stand over its cells.
                    let seconds = l.seconds_rect(frame, &cooldown_text(99.0));
                    assert!(inside.encloses(&seconds), "{what}");
                    for key in KEY_NAMES {
                        let r = l.key_rect(frame, key);
                        assert!(bounds.encloses(&r), "{what}: {key}");
                        assert!(r.bottom() < frame.y - k, "{what}: {key} {r:?}");
                        assert!(frame.y - r.bottom() < 6.0 * k, "{what}: {key} near it");
                        assert!(frame.x < r.x && r.right() < frame.right(), "{what}");
                        let mid = r.center().x - frame.center().x;
                        assert!(mid.abs() <= 1.0, "{what}: {key} {mid}");
                        if let Some(next) = l.frames.get(i + 1) {
                            assert_eq!(r.y, l.key_rect(*next, key).y);
                        }
                    }
                    // A little iron between one well and the next.
                    if let Some(next) = l.frames.get(i + 1) {
                        assert!(frame.right() + k < next.x, "{what}");
                        assert_eq!(frame.y, next.y);
                    }
                    // Level at the bottom with the vitals' well, by the belt.
                    assert_eq!(frame.bottom(), well.bottom(), "{what}");
                }
                assert!(bounds.x > belt.right(), "{what}: right of the belt");
                // Low on the screen, and small: they never hide the fight.
                assert!(bounds.y > h as f32 * 0.8, "{what}");
                assert!(bounds.w < w as f32 * 0.15, "{what}");
                // A second skill adds a well and moves none.
                assert_eq!(l.frames[0], SkillsLayout::new(w, h, 1).frames[0]);
            }
        }
    }

    #[test]
    fn a_skill_well_looks_as_the_skill_stands() {
        // Ready: a sword in hand and the wind for it.
        let mut f = skilled([Some(Skill::Whirl), Some(Skill::WarCry)]);
        assert_eq!(skill_look(&f, 0), SkillLook::Ready);
        assert_eq!(skill_look(&f, 1), SkillLook::Ready);
        // Cooling down, half way back.
        (f.cooldowns[0], f.cooldown_lengths[0]) = (4.0, 8.0);
        assert_eq!(
            skill_look(&f, 0),
            SkillLook::Cooling {
                progress: 0.5,
                left: 4.0
            }
        );
        assert_eq!(skill_look(&f, 1), SkillLook::Ready, "each key its own");
        // Under way: lit, though its cooldown began as it started.
        f.acting = Some(Skill::Whirl);
        assert_eq!(skill_look(&f, 0), SkillLook::Acting);
        assert_eq!(skill_look(&f, 1), SkillLook::Ready);
        // Too winded: dimmed, whichever costs stamina.
        let mut f = skilled([Some(Skill::Whirl), Some(Skill::WarCry)]);
        f.stamina = 0.0;
        assert_eq!(skill_look(&f, 0), SkillLook::Unavailable);
        assert_eq!(skill_look(&f, 1), SkillLook::Unavailable);
        // Not the mana, or not the right thing in hand.
        let mut mage = skilled([Some(Skill::Nova), Some(Skill::Blink)]);
        assert_eq!(skill_look(&mage, 0), SkillLook::Unavailable, "a sword");
        mage.weapon = combat::Weapon::of(WeaponKind::Staff, 5.0);
        mage.mana = 100.0;
        assert_eq!(skill_look(&mage, 0), SkillLook::Ready);
        mage.mana = 0.0;
        assert_eq!(skill_look(&mage, 0), SkillLook::Unavailable);
        assert_eq!(skill_look(&mage, 1), SkillLook::Unavailable);
        // A broken clock reads as just used, never as nonsense.
        let mut f = skilled([Some(Skill::Whirl), None]);
        (f.cooldowns[0], f.cooldown_lengths[0]) = (5.0, f32::NAN);
        match skill_look(&f, 0) {
            SkillLook::Cooling { progress, .. } => assert!((0.0..=1.0).contains(&progress)),
            other => panic!("{other:?}"),
        }
        assert_eq!(cooldown_text(4.0), "4");
        assert_eq!(cooldown_text(3.2), "4");
        assert_eq!(cooldown_text(0.01), "1");
        for gone in [0.0, -1.0, f32::NAN, f32::NEG_INFINITY] {
            assert_eq!(cooldown_text(gone), "0", "{gone}");
        }
        assert_eq!(cooldown_text(1e9), "99");
        assert_eq!(cooldown_text(f32::INFINITY), "99");
    }

    /// Every word [`skill_effect`] may put over a well.
    const EFFECT_WORDS: [&str; 5] = ["IRON", "FORCE", "FREE", "UNSEEN", "GUARD"];

    #[test]
    fn what_a_skill_left_running_is_told_over_its_well_until_it_is_done() {
        // Nobody has anything running who has done nothing.
        for skill in Skill::ALL {
            assert_eq!(skill_effect(&Fighter::default(), skill), None, "{skill:?}");
        }
        let told = |f: &Fighter, skill| {
            let e = skill_effect(f, skill).expect("something running");
            assert!(EFFECT_WORDS.contains(&e.word), "{}", e.word);
            (e.word, e.left, e.share)
        };
        let mut f = skilled([Some(Skill::PalmStrike), Some(Skill::IronBody)]);
        // Iron Body: its breaths, the force under them, and then the force.
        f.iron = IRON_TIME / 2.0;
        assert_eq!(told(&f, Skill::IronBody), ("IRON", IRON_TIME / 2.0, 0.5));
        assert_eq!(skill_effect(&f, Skill::IronBody).unwrap().held, None);
        (f.pent, f.pent_left) = (f.pent_most() / 4.0, PENT_TIME);
        let up = skill_effect(&f, Skill::IronBody).unwrap();
        assert!(up.word == "IRON" && !up.spent);
        assert!((up.held.unwrap() - 0.25).abs() < 1e-3);
        f.iron = 0.0;
        assert_eq!(told(&f, Skill::IronBody), ("FORCE", PENT_TIME, 1.0));
        let over = skill_effect(&f, Skill::IronBody).unwrap();
        assert!(over.spent && over.held == up.held);
        assert_eq!(skill_effect(&f, Skill::PalmStrike), None, "each its own");
        // Gone out in a blow.
        (f.pent, f.pent_left) = (0.0, 0.0);
        assert_eq!(skill_effect(&f, Skill::IronBody), None);

        f.nature = SECOND_NATURE_TIME;
        let free = told(&f, Skill::SecondNature);
        assert_eq!(free, ("FREE", SECOND_NATURE_TIME, 1.0));
        f.unseen = UNSEEN_TIME / 2.0;
        let unseen = told(&f, Skill::Shadowstep);
        assert_eq!(unseen, ("UNSEEN", UNSEEN_TIME / 2.0, 0.5));
        // En Garde while the blade is up, and not in its recovery.
        f.acting = Some(Skill::EnGarde);
        let whole = f.swing_times().0;
        f.swing = Swing::WindingUp { t: whole / 4.0 };
        let (word, left, share) = told(&f, Skill::EnGarde);
        assert!(word == "GUARD" && (left - 0.75 * whole).abs() < 1e-4);
        assert!((share - 0.75).abs() < 1e-4);
        f.swing = Swing::Recovering { t: 0.0 };
        assert_eq!(skill_effect(&f, Skill::EnGarde), None);
        // A clock that is no number says nothing.
        f.nature = f32::NAN;
        assert_eq!(skill_effect(&f, Skill::SecondNature), None);
    }

    #[test]
    fn an_effect_is_drawn_over_its_well_whatever_state_that_is_in() {
        let count = |f: &Fighter, (w, h): (u32, u32)| {
            let mut ui = Ui::new(w, h);
            draw_skills(&mut ui, f);
            ui.quad_count()
        };
        for size in HUD_SIZES {
            for cooling in [0.0, 12.0] {
                let mut f = skilled([None, Some(Skill::IronBody)]);
                (f.cooldowns[1], f.cooldown_lengths[1]) = (cooling, 20.0);
                let look = skill_look(&f, 1);
                let plain = count(&f, size);
                f.iron = IRON_TIME;
                let up = count(&f, size);
                (f.pent, f.pent_left) = (f.pent_most(), PENT_TIME);
                let holding = count(&f, size);
                assert!(plain < up && up < holding, "{plain} {up} {holding}");
                // The well tells of the key as it did.
                assert_eq!(skill_look(&f, 1), look);
                (f.iron, f.pent, f.pent_left) = (0.0, 0.0, 0.0);
                assert_eq!(count(&f, size), plain);
            }
        }
        // The force is not to be taken for time.
        assert_ne!(LASTING.fill, HELD_FORCE.fill);
    }

    #[test]
    fn the_skill_wells_show_only_what_is_trained_and_draw_in_every_state() {
        // A character with no skills draws nothing new: the HUD of a level
        // 1 character is as it was.
        let fresh = Character::new("Hero", crate::items::Class::Barbarian);
        assert_eq!(crate::training::skills(&fresh), [None; SLOTS]);
        let count = |f: &Fighter, (w, h): (u32, u32)| {
            let mut ui = Ui::new(w, h);
            draw_skills(&mut ui, f);
            ui.quad_count()
        };
        for size in HUD_SIZES {
            assert_eq!(count(&Fighter::default(), size), 0, "{size:?}");
            let [none, z, x, both] = skill_sets().map(|s| count(&skilled(s), size));
            assert_eq!(none, 0);
            assert!(0 < z && z < both && 0 < x && x < both, "{size:?}");
            // Every state draws, odd numbers and all.
            for set in skill_sets() {
                for (left, length, acting, stamina) in [
                    (0.0, 0.0, false, 100.0),
                    (4.0, 8.0, false, 100.0),
                    (4.0, 8.0, true, 100.0),
                    (0.0, 0.0, false, 0.0),
                    (f32::NAN, f32::INFINITY, false, f32::NAN),
                    (f32::INFINITY, 0.0, true, -1.0),
                ] {
                    let mut f = skilled(set);
                    f.cooldowns = [left; SLOTS];
                    f.cooldown_lengths = [length; SLOTS];
                    f.stamina = stamina;
                    f.acting = if acting { set[0].or(set[1]) } else { None };
                    let n = count(&f, size);
                    assert_eq!(n == 0, set == [None, None], "{set:?} {size:?}");
                }
            }
        }
        // Each state over the plain picture: dimmed when it cannot be used,
        // and more when cooling down (the shade, its edge, the seconds); lit
        // while under way.
        let size = (1280, 720);
        let ready = count(&skilled([Some(Skill::Whirl), None]), size);
        let mut f = skilled([Some(Skill::Whirl), None]);
        f.stamina = 0.0;
        let winded = count(&f, size);
        let mut f = skilled([Some(Skill::Whirl), None]);
        (f.cooldowns[0], f.cooldown_lengths[0]) = (4.0, 8.0);
        let cooling = count(&f, size);
        f.acting = Some(Skill::Whirl);
        let acting = count(&f, size);
        assert!(
            ready < winded && winded < cooling,
            "{ready} {winded} {cooling}"
        );
        assert!(ready < acting, "{ready} {acting}");
        // The shade drains: nearly back, it is gone but the dimming stays.
        let mut f = skilled([Some(Skill::Whirl), None]);
        (f.cooldowns[0], f.cooldown_lengths[0]) = (1e-4, 8.0);
        let nearly = count(&f, size);
        assert!(winded < nearly && nearly < cooling, "{nearly}");
    }

    /// Nothing of resting to show but two rests still to be had.
    fn both_ready() -> RestView {
        RestView {
            ready: [true; 2],
            ..RestView::default()
        }
    }

    /// How many quads resting draws for `view`.
    fn rest_quads(view: &RestView, (w, h): (u32, u32)) -> usize {
        let mut ui = Ui::new(w, h);
        draw_rest(&mut ui, view);
        ui.quad_count()
    }

    #[test]
    fn the_eye_is_open_as_far_as_there_is_light_and_bloods_once_hunted() {
        let drawn = |lit, hunted| {
            let mut ui = Ui::new(1280, 720);
            draw_eye(&mut ui, lit, hunted);
            ui.quad_count()
        };
        let [shut, half, open] = [0.0, 0.5, 1.0].map(|lit| drawn(lit, false));
        assert!(shut < half && half < open, "{shut} {half} {open}");
        assert_eq!(drawn(1.0, true), open);
        for row in EYES.concat() {
            assert_eq!(row.len(), REST_ART as usize);
        }
    }

    #[test]
    fn resting_clears_the_rest_of_the_hud_at_every_size() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let vitals = VitalsLayout::new(w, h);
            let [well, caps, numbers] = vitals.parts(k);
            let mut others = vec![
                ("weapon well", well),
                ("vitals' bars", caps),
                ("vitals' numbers", numbers),
                ("belt", BeltLayout::new(w, h).bounds(k)),
                ("floor label", floor_label_rect(w, h, label)),
                ("minimap", crate::map_ui::MinimapLayout::new(w, h).bounds()),
                ("enemy bar", enemy_bar_bounds(w, h)),
                ("banner", banner_bounds(w, h, label)),
                ("level-up", level_up_bounds(w, h, 999)),
                ("prompt", prompt_rect(w, h, long)),
                ("notice", notice_rect(w, h, long)),
            ];
            let skills = SkillsLayout::new(w, h, SLOTS).bounds(k);
            others.push(("skill wells", skills.expect("every slot shown")));
            for over in 0..=1 + Tally::ALL.len() {
                let l = ExperienceLayout::with_over(w, h, over);
                others.extend([
                    ("level", l.level_rect(&level_text(999))),
                    ("points", l.points_rect(&points_text(99))),
                    ("gain", l.gain_rect(&gain_text(99_999))),
                ]);
            }
            others.extend(purse_pieces(w, h));
            for name in gauge_labels() {
                others.push(("trait gauge", TraitLayout::new(w, h, name, "150").bounds(k)));
            }
            for gauge in [false, true] {
                for (i, t) in Tally::ALL.into_iter().enumerate() {
                    others.push(("tally", TallyLayout::new(w, h, gauge, i, t).bounds(k)));
                }
            }
            let l = RestLayout::new(w, h);
            let parts = l.parts();
            for (name, r) in parts {
                assert!(screen.encloses(&r), "{w}x{h}: the {name} is off screen");
                for (other, o) in &others {
                    assert!(
                        !r.inset(-2.0 * k).overlaps(o),
                        "{w}x{h}: the {name} crowds the {other}: {r:?} {o:?}"
                    );
                }
            }
            for (i, (a, ra)) in parts.iter().enumerate() {
                for (b, rb) in &parts[i + 1..] {
                    assert!(!ra.overlaps(rb), "{w}x{h}: the {a} on the {b}");
                }
            }
            // An open full map hides neither the wells nor the buff.
            if w >= 1280 {
                for floor in [(64, 64), (512, 512), (12, 12)] {
                    let map = crate::map_ui::FullMapLayout::new(w, h, floor.0, floor.1);
                    for (name, r) in &parts[..2] {
                        assert!(!r.overlaps(&map.panel), "{w}x{h}: the map hides the {name}");
                    }
                }
            }
            // The wells stand level with the vitals' and the skills', small
            // and in the corner; the held key's bar is in the middle, low.
            let [short, long] = l.frames;
            assert!(short.right() + k < long.x && short.y == long.y);
            assert_eq!(long.bottom(), well.bottom(), "{w}x{h}");
            assert_eq!(long.right(), w as f32 - MARGIN * k);
            assert!(short.w < well.w, "{w}x{h}: quieter than the vitals");
            assert!((l.hold.center().x - w as f32 / 2.0).abs() <= 1.0);
            assert!(l.hold.y > h as f32 * 0.8, "{w}x{h}");
        }
    }

    #[test]
    fn the_buff_shows_only_while_it_counts_and_says_the_time_left() {
        let with = |buff| RestView {
            buff,
            ..both_ready()
        };
        for size in HUD_SIZES {
            let plain = rest_quads(&both_ready(), size);
            assert!(plain > 0, "the wells always show");
            assert_eq!(rest_quads(&with(Some((Kind::Long, 0.0))), size), plain);
            for kind in Kind::ALL {
                assert!(rest_quads(&with(Some((kind, 12.0))), size) > plain);
            }
        }
        assert_eq!(rest_time(rest::SHORT.lasts), "5:00");
        assert_eq!(rest_time(rest::LONG.lasts), "10:00");
        assert_eq!(rest_time(271.2), "4:32");
        assert_eq!(rest_time(60.0), "1:00");
        assert_eq!(rest_time(8.0), "0:08");
        assert_eq!(rest_time(0.01), "0:01");
        for gone in [0.0, -3.0, f32::NAN] {
            assert_eq!(rest_time(gone), "0:00", "{gone}");
        }
        // Told apart at a glance: another colour, Well Rested the brighter.
        let light = |c: Color| c.r + c.g + c.b;
        assert!(light(rest_color(Kind::Long)) > light(rest_color(Kind::Short)));
        // Its words end where the wells do, whatever they say.
        let l = RestLayout::new(1280, 720);
        for kind in Kind::ALL {
            let [icon, name, time] = l.buff_rects(kind, "0:08");
            assert_eq!(name.right(), l.frames[1].right());
            assert_eq!(time.right(), l.frames[1].right());
            assert!(icon.right() < name.x && icon.right() < time.x);
            assert!(!name.overlaps(&time));
        }
    }

    #[test]
    fn bargains_show_while_they_last_and_are_counted_past_the_first() {
        let with = |bargains| RestView {
            bargains,
            ..both_ready()
        };
        for size in HUD_SIZES {
            let none = rest_quads(&with(0), size);
            let one = rest_quads(&with(1), size);
            assert!(none < one);
            assert_eq!(rest_quads(&with(2), size), one + 1, "and its figure");
        }
    }

    #[test]
    fn a_rest_spent_looks_unlike_one_still_to_be_had() {
        let mut view = both_ready();
        assert_eq!(Kind::ALL.map(|k| rest_look(&view, k)), [RestLook::Ready; 2]);
        view.ready = [false, true];
        assert_eq!(rest_look(&view, Kind::Short), RestLook::Spent);
        assert_eq!(rest_look(&view, Kind::Long), RestLook::Ready);
        view.hold = Some((Kind::Long, 0.5));
        assert_eq!(rest_look(&view, Kind::Long), RestLook::Held);
        assert_eq!(rest_look(&view, Kind::Short), RestLook::Spent);
        // The dark shape is of the picture in the well, not one that shows.
        assert!(REST_SPENT.r < KEY_EMPTY.r && REST_SPENT.r > WELL.r);
        // In Town there is neither, and the wells stay where they are.
        for size in HUD_SIZES {
            assert!(rest_quads(&RestView::default(), size) > 0);
        }
    }

    #[test]
    fn a_held_key_fills_its_bar() {
        let held = |fill| RestView {
            hold: Some((Kind::Short, fill)),
            ..both_ready()
        };
        let size = (1280, 720);
        let idle = rest_quads(&both_ready(), size);
        let begun = rest_quads(&held(0.0), size);
        let half = rest_quads(&held(0.5), size);
        assert!(idle < begun, "the name and the empty bar");
        assert_eq!(half, begun + 1, "and what has filled of it");
        assert_eq!(rest_quads(&held(1.0), size), half);
        assert_eq!(rest_quads(&held(f32::NAN), size), begun);
        // The bar is drawn where the layout says.
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let l = RestLayout::new(w, h);
            let bar = Bar {
                height: HOLD_BAR_H,
                fill: 0.5,
                colors: HOLDING,
                alarm: false,
            };
            let (x, y) = (l.hold.x - BORDER * k, l.hold.y - BORDER * k);
            let (_, tracks) = framed_bars(&mut Ui::new(w, h), x, y, HOLD_BAR_W, &[bar], k);
            assert_eq!(tracks, [l.hold]);
            for kind in Kind::ALL {
                let name = l.hold_name_rect(kind);
                assert!(name.bottom() < l.hold.y - BORDER * k, "{w}x{h}: {kind:?}");
            }
        }
        for other in [HEALTH, STAMINA, MANA, EXPERIENCE, FRENZY, ENCHANTED] {
            assert_ne!(HOLDING, other);
        }
    }

    #[test]
    fn the_word_for_a_rest_comes_and_goes_with_the_eyes() {
        let resting = |kind, through| RestView {
            resting: Some((kind, through)),
            ..both_ready()
        };
        for size in HUD_SIZES {
            let awake = rest_quads(&both_ready(), size);
            for kind in Kind::ALL {
                let word = resting_text(kind).len();
                assert_eq!(rest_quads(&resting(kind, 0.0), size), awake);
                assert_eq!(rest_quads(&resting(kind, 0.5), size), awake + word);
                assert_eq!(rest_quads(&resting(kind, 1.0), size), awake);
            }
        }
    }

    #[test]
    fn the_stamina_bar_shows_stamina_and_flashes_when_winded() {
        let fighter = Fighter {
            stamina: crate::combat::MAX_STAMINA / 4.0,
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
