//! The map: a small minimap on the HUD, top right under the floor label, and
//! on [`MAP_KEY`] first the side map, the whole floor laid see-through over
//! the right of the view in the minimap's place, then the full map over the
//! middle of the screen. All are drawn north up and show only what the
//! player has explored ([`Explored`]): an unseen tile draws nothing, so what
//! is behind shows through. That is the fog of war.
//!
//! A seen tile reads as open floor, wall, door or the stairs down; chests on
//! seen tiles show too, a shut one bright and an opened one dim, and so do
//! levers, bright until they are pulled. An unfound
//! secret door draws exactly as a wall, so the map never gives one away. The
//! player is always marked, with the way they face. Enemies, loot on the
//! floor and the entrance never show.
//!
//! Built from the UI layer's flat rectangles like the rest of the HUD, with a
//! run of same-coloured tiles along a row drawn as one rectangle.

use dungeon::Tile;
use engine::{Color, KeyCode, Ui, glam::Vec2, ui::GLYPH_HEIGHT};

use crate::{
    altars::Altar,
    combat::{self, Chest},
    explored::Explored,
    grid::TileGrid,
    hud::{self, BORDER, GROOVE, LABEL_SPACING, MARGIN, WELL},
    inventory_ui::Rect,
};

/// Steps through the maps: the side map, the full map, neither. Escape
/// closes either.
pub const MAP_KEY: KeyCode = KeyCode::KeyM;

/// Which map is up, besides the minimap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MapUp {
    /// Neither: the minimap alone.
    #[default]
    Off,
    /// The side map, in the minimap's place.
    Side,
    /// The full map, over the middle of the screen.
    Full,
}

impl MapUp {
    /// What [`MAP_KEY`] turns it to.
    pub fn next(self) -> Self {
        match self {
            MapUp::Off => MapUp::Side,
            MapUp::Side => MapUp::Full,
            MapUp::Full => MapUp::Off,
        }
    }
}

// The palette (docs/ART.md 2.3): muted earth and stone for the floor and its
// walls, tarnished bronze for doors, the warm glow of the way down, old gold
// for a chest still shut and bone for the player. No pure black or white.

/// Open ground: worn, warm stone.
const FLOOR: Color = Color::rgb8(98, 88, 66);
/// Wall: dark slate, a little lighter than the unseen dark around it.
const WALL: Color = Color::rgb8(50, 52, 50);
/// A door: tarnished bronze.
const DOOR: Color = Color::rgb8(140, 106, 58);
/// A gate or a barred door still shut: rust, redder and darker than a door
/// that is open.
const SHUT: Color = Color::rgb8(132, 64, 42);
/// The stairs down: a muted ember, the one warm colour on the map.
const STAIRS: Color = Color::rgb8(190, 108, 46);
/// A chest still shut: old gold, the brightest thing in a room.
const CHEST: Color = Color::rgb8(204, 168, 92);
/// A chest already opened: dull, dark bronze, spent.
const CHEST_OPENED: Color = Color::rgb8(84, 62, 34);
/// An altar: the purple of old blood, like nothing else on the map. One
/// that is spent: the same gone cold.
const ALTAR: Color = Color::rgb8(164, 92, 142);
const ALTAR_SPENT: Color = Color::rgb8(90, 56, 82);
/// A lever: worn iron. One already pulled: iron gone dull.
const LEVER: Color = Color::rgb8(150, 150, 142);
const LEVER_PULLED: Color = Color::rgb8(70, 74, 72);
/// The player's mark: bright bone on a dark rim.
/// A portal: the one cold colour on the map, as it is in the world.
const PORTAL: Color = Color::rgb8(134, 168, 204);
/// One of the townsfolk: old cloth, plainly not a chest's brass.
const PERSON: Color = Color::rgb8(132, 150, 98);
const PLAYER: Color = Color::rgb8(218, 205, 168);
const PLAYER_RIM: Color = Color::rgb8(22, 20, 17);
/// The plate of a trap the player knows of: dried blood.
const TRAP: Color = Color::rgb8(168, 58, 44);
/// The full map's backing: the dark of the HUD's wells, letting a little of
/// the dungeon through.
const BACKING: Color = Color::rgba8(16, 15, 13, 214);

/// How solid the side map's floors and walls are over the view, 0 to 1: this
/// is what makes it see-through.
const SIDE_ALPHA: f32 = 0.4;
/// The same of what is marked on them (doors, stairs, chests and the rest),
/// to be found at a glance. The player's mark is solid.
const SIDE_MARK_ALPHA: f32 = 0.85;
/// The side map's floors and walls: further apart than the other maps', which
/// have a dark backing of their own, as one of the two must stand off whatever
/// is behind them, an unlit hall or a wall by a torch.
const SIDE_FLOOR: Color = Color::rgb8(140, 128, 100);
const SIDE_WALL: Color = Color::rgb8(24, 23, 21);

/// What the map draws on one seen tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Floor,
    Wall,
    Door,
    Stairs,
    /// A gate or a barred door still shut.
    Shut,
}

impl Mark {
    /// How `tile` shows on the map. An unfound secret door is a wall: the
    /// map never gives one away.
    pub fn of(tile: Tile) -> Self {
        match tile {
            Tile::Floor => Mark::Floor,
            Tile::Wall | Tile::SecretDoor => Mark::Wall,
            Tile::Door => Mark::Door,
            Tile::StairsDown => Mark::Stairs,
            Tile::Gate | Tile::Barred => Mark::Shut,
        }
    }

    /// Its colour on the map.
    pub fn color(self) -> Color {
        match self {
            Mark::Floor => FLOOR,
            Mark::Wall => WALL,
            Mark::Door => DOOR,
            Mark::Stairs => STAIRS,
            Mark::Shut => SHUT,
        }
    }

    /// Its colour on the side map, with the view behind showing through.
    fn side_color(self) -> Color {
        match self {
            Mark::Floor => SIDE_FLOOR.with_alpha(SIDE_ALPHA),
            Mark::Wall => SIDE_WALL.with_alpha(SIDE_ALPHA),
            _ => self.color().with_alpha(SIDE_MARK_ALPHA),
        }
    }
}

/// A lever as the map marks it: the tile it is pulled from, the step from
/// that to its wall, and whether it has been.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeverMark {
    pub at: (u32, u32),
    pub face: (i32, i32),
    pub pulled: bool,
}

/// Everything a map shows: the floor, what has been seen of it, where the
/// player stands and faces (in tiles, x east and y south, as the floor's
/// grid), and the floor's chests and altars.
pub struct MapView<'a, G: TileGrid> {
    pub grid: &'a G,
    pub explored: &'a Explored,
    pub pos: Vec2,
    pub forward: Vec2,
    pub chests: &'a [Chest],
    pub altars: &'a [Altar],
    /// Where something only passes for a chest, and is marked as a shut one.
    pub mimics: Vec<(i32, i32)>,
    /// Where an open portal stands on this floor, if one does.
    pub portal: Option<Vec2>,
    /// The floor's levers.
    pub levers: Vec<LeverMark>,
    /// The townsfolk, in [Town]; nobody on a floor of the dungeon.
    pub people: &'a [crate::town::Npc],
    /// The floor's traps, known and unknown: only those the player knows
    /// of are marked.
    pub traps: &'a [crate::traps::Trap],
}

/// Outer size of the minimap's frame, at the design size.
pub const MINIMAP_SIZE: f32 = 100.0;
/// Pixels a tile takes on the minimap, at the design size.
const MINIMAP_TILE: f32 = 4.0;
/// The top of the minimap's frame, at the design size: under the floor
/// label and its rule.
const MINIMAP_TOP: f32 = 36.0;

/// Where the minimap goes on a `w` x `h` screen: top right, under the
/// floor label.
#[derive(Debug, Clone, PartialEq)]
pub struct MinimapLayout {
    /// The iron frame.
    pub frame: Rect,
    /// The dark well inside it that the tiles are drawn in.
    pub view: Rect,
    /// Pixels a tile takes.
    pub tile: f32,
    /// The size of the player's mark (see [`player_mark`]).
    pub mark: f32,
}

impl MinimapLayout {
    pub fn new(w: u32, h: u32) -> Self {
        let k = hud::scale_for(w, h) as f32;
        let size = MINIMAP_SIZE * k;
        let frame = Rect::new(w as f32 - MARGIN * k - size, MINIMAP_TOP * k, size, size);
        Self {
            frame,
            view: frame.inset((BORDER + 1.0) * k),
            tile: MINIMAP_TILE * k,
            mark: k,
        }
    }

    /// Everything the minimap draws on: the frame and its soft shadow.
    #[cfg(test)]
    pub fn bounds(&self) -> Rect {
        let k = self.mark;
        self.frame.inset(-k)
    }
}

/// The full map's panel stays below this, at the design size: clear of the
/// enemy bar at the top centre.
const FULL_TOP: f32 = 52.0;
/// The full map's panel stays above this far from the bottom of the screen,
/// at the design size: clear of the vitals and the belt.
const FULL_BOTTOM: f32 = 72.0;
/// Space kept either side of the full map's panel, at the design size: the
/// minimap's width and a little air.
const FULL_SIDE: f32 = MARGIN + MINIMAP_SIZE + 12.0;
/// Space between the panel's border and the map, at the design size.
const FULL_PAD: f32 = 8.0;
/// Most pixels a tile may take on the full map, at the design size, so a
/// small floor does not turn into a few huge blocks.
const FULL_MAX_TILE: f32 = 12.0;
/// The line under the map saying how to close it.
const FULL_HINT: &str = "M  CLOSE";
/// Height kept under the map for that line, at the design size.
const FULL_HINT_H: f32 = GLYPH_HEIGHT as f32 + 4.0;
/// Around a notice over the map, to the edge of the plate it is read on.
const NOTICE_PAD: f32 = 6.0;

/// Most of the screen's width the side map takes: clear of the middle, where
/// the fight is, and of the enemy bar.
const SIDE_SHARE: f32 = 0.25;
/// The side map stays above this far from the bottom of the screen, at the
/// design size: clear of the notice line, with room under it for the purse.
const SIDE_BOTTOM: f32 = 200.0;
/// Fewest pixels a tile takes on the side map, at the design size: a floor
/// too big for that shows a window of it.
const SIDE_MIN_TILE: f32 = 3.0;

/// The tile, and the columns and rows of it, that a floor of `floor` tiles
/// takes in `room` pixels: the largest whole tile that fits it all, kept
/// within `least` and `most`.
fn fit(room: (u32, u32), floor: (u32, u32), least: f32, most: f32) -> (f32, u32, u32) {
    let tile = (room.0 / floor.0)
        .min(room.1 / floor.1)
        .clamp(least as u32, most as u32);
    let shown = |n: u32, room: u32| n.min((room / tile).max(1));
    (tile as f32, shown(floor.0, room.0), shown(floor.1, room.1))
}

/// Where the full map goes on a `w` x `h` screen for a `floor_w` x
/// `floor_h` floor: a panel in the middle, clear of the HUD round it, with
/// the floor fitted in at the largest whole number of pixels a tile that
/// fits. A floor too big for that even at one pixel a tile shows a window
/// of it instead, which [`FullMapLayout::window`] places round the player.
#[derive(Debug, Clone, PartialEq)]
pub struct FullMapLayout {
    /// The translucent panel and its trim.
    pub panel: Rect,
    /// Where the tiles go: exactly `cols` x `rows` tiles.
    pub view: Rect,
    /// Pixels a tile takes.
    pub tile: f32,
    /// How many tiles across and down the view holds: the whole floor when
    /// it fits.
    pub cols: u32,
    pub rows: u32,
    /// The top of the line under the map.
    pub hint_y: f32,
    /// The size of the player's mark (see [`player_mark`]).
    pub mark: f32,
    floor: (u32, u32),
}

impl FullMapLayout {
    pub fn new(w: u32, h: u32, floor_w: u32, floor_h: u32) -> Self {
        let s = hud::scale_for(w, h);
        let k = s as f32;
        let (fw, fh) = (floor_w.max(1), floor_h.max(1));
        let edge = BORDER + FULL_PAD;
        let room_w = (w as f32 - 2.0 * (FULL_SIDE + edge) * k).max(1.0) as u32;
        let room_h =
            (h as f32 - (FULL_TOP + FULL_BOTTOM + 2.0 * edge + FULL_HINT_H) * k).max(1.0) as u32;
        let (tile, cols, rows) = fit((room_w, room_h), (fw, fh), 1.0, FULL_MAX_TILE * k);
        let (view_w, view_h) = (cols as f32 * tile, rows as f32 * tile);
        let hint_w = hud::label_w(FULL_HINT, s);
        let panel_w = view_w.max(hint_w) + 2.0 * edge * k;
        let panel_h = view_h + (2.0 * edge + FULL_HINT_H) * k;
        let top = FULL_TOP * k;
        let free_h = h as f32 - (FULL_TOP + FULL_BOTTOM) * k;
        let panel = Rect::new(
            ((w as f32 - panel_w) / 2.0).round(),
            (top + ((free_h - panel_h) / 2.0).max(0.0)).round(),
            panel_w,
            panel_h,
        );
        let view = Rect::new(
            (panel.x + (panel.w - view_w) / 2.0).round(),
            panel.y + edge * k,
            view_w,
            view_h,
        );
        Self {
            panel,
            view,
            tile,
            cols,
            rows,
            hint_y: view.bottom() + 6.0 * k,
            mark: k.max((tile / 4.0).round()),
            floor: (floor_w, floor_h),
        }
    }

    /// Where a notice goes while the map is up, its shadow included: over the
    /// foot of the tiles. Where it goes otherwise, the line under the map may
    /// be.
    fn notice(&self, w: u32, h: u32, text: &str) -> Rect {
        let k = hud::scale_for(w, h) as f32;
        let r = hud::notice_rect(w, h, text);
        Rect::new(r.x, self.view.bottom() - NOTICE_PAD * k - r.h, r.w, r.h)
    }

    /// The side map's instead: at the right edge under the floor label, where
    /// the minimap goes otherwise, with no panel round it and no line under
    /// it.
    pub fn side(w: u32, h: u32, floor_w: u32, floor_h: u32) -> Self {
        let k = hud::scale_for(w, h) as f32;
        let floor = (floor_w.max(1), floor_h.max(1));
        let room_w = (w as f32 * SIDE_SHARE).max(1.0) as u32;
        let room_h = (h as f32 - (MINIMAP_TOP + SIDE_BOTTOM) * k).max(1.0) as u32;
        let most = FULL_MAX_TILE * k;
        let (tile, cols, rows) = fit((room_w, room_h), floor, SIDE_MIN_TILE * k, most);
        let view_w = cols as f32 * tile;
        let right = w as f32 - MARGIN * k;
        let view = Rect::new(right - view_w, MINIMAP_TOP * k, view_w, rows as f32 * tile);
        Self {
            panel: view,
            view,
            tile,
            cols,
            rows,
            hint_y: view.bottom(),
            // Bigger for its tiles than the full map's, with no frame to
            // lead the eye to it.
            mark: (2.0 * k).max((tile / 4.0).round()),
            floor: (floor_w, floor_h),
        }
    }

    /// Whether the whole floor fits in the view.
    #[cfg(test)]
    pub fn fits(&self) -> bool {
        self.cols >= self.floor.0 && self.rows >= self.floor.1
    }

    /// The first tile across and down the view shows, for a player at
    /// `pos`: the floor's corner when it all fits, otherwise a window
    /// centred on the player and kept on the floor.
    pub fn window(&self, pos: Vec2) -> (i32, i32) {
        let axis = |p: f32, n: u32, shown: u32| {
            if shown >= n {
                0
            } else {
                let p = if p.is_finite() { p.floor() as i32 } else { 0 };
                (p - shown as i32 / 2).clamp(0, (n - shown) as i32)
            }
        };
        (
            axis(pos.x, self.floor.0, self.cols),
            axis(pos.y, self.floor.1, self.rows),
        )
    }

    /// Where on screen the floor's (0, 0) corner lands, for a player at
    /// `pos`.
    pub fn origin(&self, pos: Vec2) -> Vec2 {
        let (x0, y0) = self.window(pos);
        Vec2::new(
            self.view.x - x0 as f32 * self.tile,
            self.view.y - y0 as f32 * self.tile,
        )
    }
}

/// `r` cut down to what lies inside `clip`, if anything does.
fn clip(r: Rect, clip: Rect) -> Option<Rect> {
    let (x0, y0) = (r.x.max(clip.x), r.y.max(clip.y));
    let (x1, y1) = (r.right().min(clip.right()), r.bottom().min(clip.bottom()));
    (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// Draws the seen tiles of `view`'s floor that fall inside `area`, the
/// floor's (0, 0) corner at `origin` and each tile `tile` pixels square, in
/// the colours `color` gives. Each run of the same mark along a row is one
/// rectangle, and no two lie over one another.
fn draw_tiles<G: TileGrid>(
    ui: &mut Ui,
    view: &MapView<G>,
    area: Rect,
    origin: Vec2,
    tile: f32,
    color: fn(Mark) -> Color,
) {
    let (fw, fh) = view.grid.size();
    let range = |lo: f32, hi: f32, o: f32, n: u32| {
        let a = ((lo - o) / tile).floor().max(0.0) as i32;
        let b = ((hi - o) / tile).ceil().min(n as f32) as i32;
        a..b
    };
    let xs = range(area.x, area.right(), origin.x, fw);
    for y in range(area.y, area.bottom(), origin.y, fh) {
        let mut run: Option<(i32, Mark)> = None;
        for x in xs.start..=xs.end {
            let here =
                (x < xs.end && view.explored.is_seen(x, y)).then(|| Mark::of(view.grid.tile(x, y)));
            if run.map(|(_, m)| m) == here {
                continue;
            }
            if let Some((start, mark)) = run.take() {
                let r = Rect::new(
                    origin.x + start as f32 * tile,
                    origin.y + y as f32 * tile,
                    (x - start) as f32 * tile,
                    tile,
                );
                if let Some(r) = clip(r, area) {
                    ui.rect(r.x, r.y, r.w, r.h, color(mark));
                }
            }
            run = here.map(|m| (x, m));
        }
    }
}

/// Draws the chests standing on seen tiles inside `area`, as solid as `alpha`.
fn draw_chests<G: TileGrid>(
    ui: &mut Ui,
    view: &MapView<G>,
    area: Rect,
    origin: Vec2,
    tile: f32,
    alpha: f32,
) {
    let size = (tile * 0.75).round().max(2.0);
    let inset = ((tile - size) / 2.0).round();
    let chests = view.chests.iter().map(|c| (c.tile, c.is_open()));
    let mimics = view.mimics.iter().map(|&tile| (tile, false));
    for ((x, y), open) in chests.chain(mimics) {
        if !view.explored.is_seen(x, y) {
            continue;
        }
        let r = Rect::new(
            origin.x + x as f32 * tile + inset,
            origin.y + y as f32 * tile + inset,
            size,
            size,
        );
        let color = if open { CHEST_OPENED } else { CHEST };
        if let Some(r) = clip(r, area) {
            ui.rect(r.x, r.y, r.w, r.h, color.with_alpha(alpha));
        }
    }
}

/// Draws the altars, the levers, the traps the player knows of, the portal
/// and the townsfolk on seen tiles inside `area`: an altar as its slab on its
/// foot seen from the front, a lever a dot against its wall,
/// each trap's plate a small cross where its slab lies, so that the side it
/// leaves clear shows, the portal a ring the size of a tile, each of the
/// townsfolk a dot. All are as solid as `alpha`.
fn draw_marks<G: TileGrid>(
    ui: &mut Ui,
    view: &MapView<G>,
    area: Rect,
    origin: Vec2,
    tile: f32,
    alpha: f32,
) {
    let seen = |p: Vec2| {
        p.is_finite()
            && view
                .explored
                .is_seen(p.x.floor() as i32, p.y.floor() as i32)
    };
    let square = |p: Vec2, size: f32| {
        let at = (origin + p * tile - Vec2::splat(size / 2.0)).round();
        Rect::new(at.x, at.y, size, size)
    };
    for altar in view.altars.iter().filter(|a| seen(a.pos)) {
        // Square on its tile, not where it stands against its wall.
        let (x, y) = combat::tile_of(altar.pos);
        let r = square(
            Vec2::new(x as f32, y as f32) + 0.5,
            (tile * 0.9).round().max(3.0),
        );
        let (slab, foot) = ((r.h * 0.4).round(), (r.w * 0.5).round());
        let aside = ((r.w - foot) / 2.0).round();
        let color = if altar.spent { ALTAR_SPENT } else { ALTAR };
        for part in [
            Rect::new(r.x, r.y, r.w, slab),
            Rect::new(r.x + aside, r.y + slab, foot, r.h - slab),
        ] {
            if let Some(r) = clip(part, area).filter(|r| r.w > 0.0 && r.h > 0.0) {
                ui.rect(r.x, r.y, r.w, r.h, color.with_alpha(alpha));
            }
        }
    }
    for lever in &view.levers {
        let middle = Vec2::new(lever.at.0 as f32 + 0.5, lever.at.1 as f32 + 0.5);
        if !seen(middle) {
            continue;
        }
        let to_wall = Vec2::new(lever.face.0 as f32, lever.face.1 as f32);
        let r = square(middle + 0.25 * to_wall, (tile * 0.5).round().max(2.0));
        let color = if lever.pulled { LEVER_PULLED } else { LEVER };
        if let Some(r) = clip(r, area) {
            ui.rect(r.x, r.y, r.w, r.h, color.with_alpha(alpha));
        }
    }
    let known = view.traps.iter().filter(|t| t.known);
    for slab in known.map(|t| t.slab()).filter(|&p| seen(p)) {
        let (long, thick) = ((tile * 0.7).round().max(5.0), (tile / 4.0).round().max(1.0));
        let middle = square(slab, long);
        let (dx, dy) = (
            ((long - thick) / 2.0).round(),
            ((long - thick) / 2.0).round(),
        );
        // One bar across and two halves of the other, so that no part of it
        // is laid on twice.
        let bars = [
            Rect::new(middle.x, middle.y + dy, long, thick),
            Rect::new(middle.x + dx, middle.y, thick, dy),
            Rect::new(
                middle.x + dx,
                middle.y + dy + thick,
                thick,
                long - dy - thick,
            ),
        ];
        for bar in bars {
            if let Some(r) = clip(bar, area).filter(|r| r.w > 0.0 && r.h > 0.0) {
                ui.rect(r.x, r.y, r.w, r.h, TRAP.with_alpha(alpha));
            }
        }
    }
    for person in view.people.iter().filter(|n| seen(n.pos)) {
        let r = square(person.pos, (tile * 0.6).round().max(2.0));
        if let Some(r) = clip(r, area) {
            ui.rect(r.x, r.y, r.w, r.h, PERSON.with_alpha(alpha));
        }
    }
    if let Some(portal) = view.portal.filter(|&p| seen(p)) {
        let outer = square(portal, tile.round().max(3.0));
        let t = (tile / 4.0).round().max(1.0);
        // Four sides, each clipped on its own, so a ring at the edge of the
        // minimap is cut and not dropped.
        let sides = [
            Rect::new(outer.x, outer.y, outer.w, t),
            Rect::new(outer.x, outer.bottom() - t, outer.w, t),
            Rect::new(outer.x, outer.y + t, t, outer.h - 2.0 * t),
            Rect::new(outer.right() - t, outer.y + t, t, outer.h - 2.0 * t),
        ];
        for side in sides {
            if let Some(r) = clip(side, area).filter(|r| r.w > 0.0 && r.h > 0.0) {
                ui.rect(r.x, r.y, r.w, r.h, PORTAL.with_alpha(alpha));
            }
        }
    }
}

/// How far the player's mark reaches from its centre, for a mark of size
/// `u`.
pub fn mark_reach(u: f32) -> f32 {
    5.0 * u
}

/// The player's mark centred on `centre`, of size `u`, in drawing order:
/// a dark rim and a bright dot four `u` across, then a smaller rimmed nub
/// on the side the player faces (to the nearest eighth of a turn; none if
/// `forward` is zero). Returns each rectangle with its colour.
pub fn player_mark(centre: Vec2, forward: Vec2, u: f32) -> Vec<(Rect, Color)> {
    let c = centre.round();
    let square = |at: Vec2, side: f32| Rect::new(at.x - side / 2.0, at.y - side / 2.0, side, side);
    let mut out = vec![(square(c, 6.0 * u), PLAYER_RIM)];
    let f = forward.try_normalize().unwrap_or(Vec2::ZERO);
    let step = |v: f32| {
        if v > 0.38 {
            1.0
        } else if v < -0.38 {
            -1.0
        } else {
            0.0
        }
    };
    let dir = Vec2::new(step(f.x), step(f.y));
    let nub = c + dir * 3.0 * u;
    if dir != Vec2::ZERO {
        out.push((square(nub, 4.0 * u), PLAYER_RIM));
    }
    out.push((square(c, 4.0 * u), PLAYER));
    if dir != Vec2::ZERO {
        out.push((square(nub, 2.0 * u), PLAYER));
    }
    out
}

/// Draws the player's mark at `centre`, moved in if need be so it stays
/// wholly inside `area`.
fn draw_player(ui: &mut Ui, area: Rect, centre: Vec2, forward: Vec2, u: f32) {
    for (r, color) in player_mark(keep_inside(centre, area, u), forward, u) {
        ui.rect(r.x, r.y, r.w, r.h, color);
    }
}

/// `centre` moved, if need be, so a mark of size `u` there stays inside
/// `area`.
pub fn keep_inside(centre: Vec2, area: Rect, u: f32) -> Vec2 {
    let reach = mark_reach(u);
    let centre = if centre.is_finite() {
        centre
    } else {
        area.center()
    };
    let axis = |v: f32, lo: f32, hi: f32| {
        if lo + reach > hi - reach {
            (lo + hi) / 2.0
        } else {
            v.clamp(lo + reach, hi - reach)
        }
    };
    Vec2::new(
        axis(centre.x, area.x, area.right()),
        axis(centre.y, area.y, area.bottom()),
    )
}

/// The minimap, top right under the floor label: a window of the floor
/// centred on the player in a small worked-iron frame.
pub fn draw_minimap<G: TileGrid>(ui: &mut Ui, view: &MapView<G>) {
    let l = MinimapLayout::new(ui.width(), ui.height());
    let k = l.mark;
    hud::metal_frame(ui, l.frame, k);
    hud::groove(ui, l.view, k, GROOVE);
    let v = l.view;
    ui.rect(v.x, v.y, v.w, v.h, WELL);
    let pos = if view.pos.is_finite() {
        view.pos
    } else {
        Vec2::ZERO
    };
    let centre = v.center().round();
    let origin = (centre - pos * l.tile).round();
    draw_tiles(ui, view, v, origin, l.tile, Mark::color);
    draw_chests(ui, view, v, origin, l.tile, 1.0);
    draw_marks(ui, view, v, origin, l.tile, 1.0);
    draw_player(ui, v, centre, view.forward, l.mark);
}

/// The side map, down the right of the view with no frame or backing: the
/// whole floor as far as it has been seen, see-through, so that what comes
/// from that side shows.
pub fn draw_side_map<G: TileGrid>(ui: &mut Ui, view: &MapView<G>) {
    let (fw, fh) = view.grid.size();
    let l = FullMapLayout::side(ui.width(), ui.height(), fw, fh);
    let pos = if view.pos.is_finite() {
        view.pos
    } else {
        Vec2::ZERO
    };
    let origin = l.origin(pos);
    draw_tiles(ui, view, l.view, origin, l.tile, Mark::side_color);
    draw_chests(ui, view, l.view, origin, l.tile, SIDE_MARK_ALPHA);
    draw_marks(ui, view, l.view, origin, l.tile, SIDE_MARK_ALPHA);
    draw_player(ui, l.view, origin + pos * l.tile, view.forward, l.mark);
}

/// The full map over the middle of the screen: the whole floor as far as
/// it has been seen, on a translucent dark panel with a worked-iron trim.
pub fn draw_full_map<G: TileGrid>(ui: &mut Ui, view: &MapView<G>) {
    let s = hud::scale(ui);
    let k = s as f32;
    let (fw, fh) = view.grid.size();
    let l = FullMapLayout::new(ui.width(), ui.height(), fw, fh);
    let p = l.panel;
    let inside = p.inset(BORDER * k);
    ui.rect(inside.x, inside.y, inside.w, inside.h, BACKING);
    hud::frame_outline(ui, p, BORDER * k, k);
    let pos = if view.pos.is_finite() {
        view.pos
    } else {
        Vec2::ZERO
    };
    let origin = l.origin(pos);
    draw_tiles(ui, view, l.view, origin, l.tile, Mark::color);
    draw_chests(ui, view, l.view, origin, l.tile, 1.0);
    draw_marks(ui, view, l.view, origin, l.tile, 1.0);
    draw_player(ui, l.view, origin + pos * l.tile, view.forward, l.mark);
    let cx = (p.x + p.w / 2.0).round();
    let spacing = LABEL_SPACING * s;
    ui.text_centered_spaced(cx, l.hint_y, s, spacing, hud::TEXT_DIM, FULL_HINT);
}

/// A notice over the full map of a `floor` of this size, on a plate of its
/// own: the map's rooms are nearly as pale as the lettering. `alpha` fades it.
pub fn draw_full_notice(ui: &mut Ui, floor: (u32, u32), text: &str, alpha: f32) {
    let (w, h) = ui.size();
    let k = hud::scale(ui) as f32;
    let r = FullMapLayout::new(w, h, floor.0, floor.1).notice(w, h, text);
    let plate = r.inset(-NOTICE_PAD * k);
    let dark = BACKING.with_alpha(BACKING.a * alpha);
    ui.rect(plate.x, plate.y, plate.w, plate.h, dark);
    hud::draw_notice(ui, text, r.y, alpha);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        grid::AsciiGrid,
        hud::{
            BeltLayout, HUD_SIZES, VitalsLayout, banner_bounds, enemy_bar_bounds, floor_label_rect,
            label_w, notice_rect, prompt_rect, scale_for,
        },
        run::Run,
        world::{Phase, World},
    };
    use engine::InputState;

    fn draw_any<G: TileGrid>(ui: &mut Ui, view: &MapView<G>, map: MapUp) {
        match map {
            MapUp::Off => draw_minimap(ui, view),
            MapUp::Side => draw_side_map(ui, view),
            MapUp::Full => draw_full_map(ui, view),
        }
    }

    const MAPS: [MapUp; 3] = [MapUp::Off, MapUp::Side, MapUp::Full];

    /// A small floor with a room, a corridor, a door, a secret door into a
    /// side room and the stairs.
    const ROOMS: [&str; 9] = [
        "##############",
        "#.....#......#",
        "#.....+......#",
        "#.....#......#",
        "#######S######",
        "#.....#.....>#",
        "#............#",
        "#.....#......#",
        "##############",
    ];

    fn view<'a, G: TileGrid>(
        grid: &'a G,
        explored: &'a Explored,
        pos: Vec2,
        chests: &'a [Chest],
    ) -> MapView<'a, G> {
        MapView {
            grid,
            explored,
            pos,
            forward: Vec2::new(0.0, -1.0),
            chests,
            altars: &[],
            mimics: Vec::new(),
            portal: None,
            levers: Vec::new(),
            people: &[],
            traps: &[],
        }
    }

    #[test]
    fn a_portal_and_the_townsfolk_show_on_seen_tiles_only() {
        let grid = AsciiGrid::new(&ROOMS);
        let me = Vec2::new(2.5, 2.5);
        let people = [crate::town::Npc {
            role: crate::town::Role::Merchant,
            pos: Vec2::new(4.5, 2.5),
            yaw: 0.0,
        }];
        let count = |explored: &Explored, portal, people| {
            let mut ui = Ui::new(1280, 720);
            let v = MapView {
                portal,
                people,
                ..view(&grid, explored, me, &[])
            };
            draw_full_map(&mut ui, &v);
            let mut mini = Ui::new(1280, 720);
            draw_minimap(&mut mini, &v);
            (ui.quad_count(), mini.quad_count())
        };
        let mut seen = Explored::for_grid(&grid);
        seen.reveal_from(&grid, me, 20.0);
        let portal = Some(Vec2::new(3.5, 3.5));
        let bare = count(&seen, None, &[]);
        // A ring of four sides for the portal, a dot for each person, on
        // the full map and the minimap alike.
        assert_eq!(count(&seen, portal, &[]), (bare.0 + 4, bare.1 + 4));
        assert_eq!(count(&seen, None, &people), (bare.0 + 1, bare.1 + 1));
        assert_eq!(count(&seen, portal, &people), (bare.0 + 5, bare.1 + 5));
        // Unseen, neither is drawn.
        let unseen = Explored::for_grid(&grid);
        let dark = count(&unseen, None, &[]);
        assert_eq!(count(&unseen, portal, &people), dark);
        // A portal nowhere sensible is no portal.
        let lost = Some(Vec2::new(f32::NAN, 1.0));
        assert_eq!(count(&seen, lost, &[]), bare);
    }

    #[test]
    fn levers_show_on_seen_tiles_only_and_pulled_ones_dim() {
        let grid = AsciiGrid::new(&ROOMS);
        let me = Vec2::new(3.5, 2.5);
        let drawn = |explored: &Explored, pulled: Option<bool>| {
            let mut ui = Ui::new(1280, 720);
            let lever = |pulled| LeverMark {
                at: (2, 1),
                face: (0, -1),
                pulled,
            };
            let v = MapView {
                levers: pulled.map(lever).into_iter().collect(),
                ..view(&grid, explored, me, &[])
            };
            draw_full_map(&mut ui, &v);
            (ui.quad_count(), format!("{ui:?}"))
        };
        let dark = Explored::for_grid(&grid);
        assert_eq!(drawn(&dark, Some(false)), drawn(&dark, None));
        let mut seen = dark;
        seen.mark(2, 1);
        assert_eq!(drawn(&seen, Some(false)).0, drawn(&seen, None).0 + 1);
        assert_eq!(drawn(&seen, Some(true)).0, drawn(&seen, None).0 + 1);
        let inked = |pulled, c: Color| {
            let ink = format!("{:?}", [c.r, c.g, c.b, c.a]);
            drawn(&seen, Some(pulled)).1.contains(&ink)
        };
        assert!(inked(false, LEVER) && !inked(false, LEVER_PULLED));
        assert!(inked(true, LEVER_PULLED) && !inked(true, LEVER));
    }

    #[test]
    fn an_altar_shows_on_every_map_once_seen_and_dims_when_spent() {
        let grid = AsciiGrid::new(&ROOMS);
        let me = Vec2::new(3.5, 2.5);
        let altar = |spent| Altar {
            pos: Vec2::new(2.5, 1.2),
            yaw: std::f32::consts::PI,
            seed: 1,
            spent,
        };
        let drawn = |explored: &Explored, altars: &[Altar], map: MapUp| {
            let mut ui = Ui::new(1280, 720);
            let v = MapView {
                altars,
                ..view(&grid, explored, me, &[])
            };
            draw_any(&mut ui, &v, map);
            (ui.quad_count(), format!("{ui:?}"))
        };
        let dark = Explored::for_grid(&grid);
        let mut seen = dark.clone();
        seen.mark(2, 1);
        for map in MAPS {
            let none = drawn(&dark, &[], map);
            assert_eq!(drawn(&dark, &[altar(false)], map), none);
            let without = drawn(&seen, &[], map).0;
            let alpha = if map == MapUp::Side {
                SIDE_MARK_ALPHA
            } else {
                1.0
            };
            for (spent, own, other) in [(false, ALTAR, ALTAR_SPENT), (true, ALTAR_SPENT, ALTAR)] {
                // A slab on a foot.
                let (quads, ink) = drawn(&seen, &[altar(spent)], map);
                assert_eq!(quads, without + 2, "{map:?}");
                let inked = |c: Color| ink.contains(&format!("{:?}", [c.r, c.g, c.b, alpha]));
                assert!(inked(own) && !inked(other), "{map:?} spent: {spent}");
            }
        }
    }

    fn minimap_quads<G: TileGrid>(v: &MapView<G>, (w, h): (u32, u32)) -> usize {
        let mut ui = Ui::new(w, h);
        draw_minimap(&mut ui, v);
        ui.quad_count()
    }

    fn full_quads<G: TileGrid>(v: &MapView<G>, (w, h): (u32, u32)) -> usize {
        let mut ui = Ui::new(w, h);
        draw_full_map(&mut ui, v);
        ui.quad_count()
    }

    /// Both views' quads, for one screen.
    fn quads<G: TileGrid>(v: &MapView<G>) -> (usize, usize) {
        (minimap_quads(v, (1280, 720)), full_quads(v, (1280, 720)))
    }

    #[test]
    fn with_nothing_seen_only_the_frame_and_the_player_are_drawn() {
        let grid = AsciiGrid::new(&ROOMS);
        let explored = Explored::for_grid(&grid);
        let me = Vec2::new(3.5, 2.5);
        let v = view(&grid, &explored, me, &[]);
        let player = player_mark(me, v.forward, 1.0).len();
        assert_eq!(player, 4, "rim, dot, and the nub with its rim");

        // The minimap: iron frame (shadow outline, iron, two lit and two
        // shaded bevels), groove, well, then the player.
        let mut frame = Ui::new(1280, 720);
        let l = MinimapLayout::new(1280, 720);
        hud::metal_frame(&mut frame, l.frame, 1.0);
        hud::groove(&mut frame, l.view, 1.0, GROOVE);
        let frame = frame.quad_count() + 1;
        assert_eq!(minimap_quads(&v, (1280, 720)), frame + player);

        // The full map: the backing, the trim, the player and the hint.
        let mut bare = Ui::new(1280, 720);
        let fl = FullMapLayout::new(1280, 720, 14, 9);
        bare.rect(0.0, 0.0, 1.0, 1.0, BACKING);
        hud::frame_outline(&mut bare, fl.panel, BORDER, 1.0);
        bare.text(0.0, 0.0, 1, hud::TEXT_DIM, FULL_HINT);
        assert_eq!(full_quads(&v, (1280, 720)), bare.quad_count() + player);
    }

    #[test]
    fn the_quad_count_rises_as_tiles_are_marked() {
        let grid = AsciiGrid::new(&ROOMS);
        let mut explored = Explored::for_grid(&grid);
        let me = Vec2::new(3.5, 2.5);
        let mut last = quads(&view(&grid, &explored, me, &[]));
        // Marking a tile at a time across the top room's rows: each new
        // stretch of a different mark adds a rectangle, more of the same
        // only widens one.
        for (x, y) in [(0, 1), (1, 1), (6, 2), (7, 2), (12, 5)] {
            explored.mark(x, y);
            let now = quads(&view(&grid, &explored, me, &[]));
            assert!(now.0 >= last.0 && now.1 >= last.1, "{now:?} < {last:?}");
            last = now;
        }
        let before = quads(&view(&grid, &explored, me, &[]));
        explored.reveal_all();
        let all = quads(&view(&grid, &explored, me, &[]));
        assert!(all.0 > before.0 && all.1 > before.1, "{all:?} {before:?}");
        // A seen tile beside one of the same mark adds nothing.
        let mut one = Explored::for_grid(&grid);
        one.mark(1, 1);
        let single = quads(&view(&grid, &one, me, &[]));
        one.mark(2, 1);
        assert_eq!(quads(&view(&grid, &one, me, &[])), single);
        // Unseen floor next to seen floor adds nothing either: only (1, 1)
        // and (2, 1) are drawn, one rectangle, one more than nothing.
        let none = quads(&view(&grid, &Explored::for_grid(&grid), me, &[]));
        assert_eq!(single, (none.0 + 1, none.1 + 1));
    }

    #[test]
    fn unseen_tiles_draw_nothing_whatever_they_are() {
        // Two floors that differ only where nothing has been seen draw the
        // same, rectangle for rectangle.
        let a = AsciiGrid::new(&ROOMS);
        let mut other = ROOMS;
        other[5] = "#.....#.+...>#";
        other[6] = "#....##.....##";
        let b = AsciiGrid::new(&other);
        let mut explored = Explored::for_grid(&a);
        for x in 0..14 {
            for y in 0..4 {
                explored.mark(x, y);
            }
        }
        let me = Vec2::new(3.5, 2.5);
        let chests = [Chest::new((9, 6), 1)];
        for size in HUD_SIZES {
            let draw = |grid: &AsciiGrid, map: MapUp| {
                let mut ui = Ui::new(size.0, size.1);
                draw_any(&mut ui, &view(grid, &explored, me, &chests), map);
                ui
            };
            for map in MAPS {
                let (ua, ub) = (draw(&a, map), draw(&b, map));
                assert_eq!(ua.quad_count(), ub.quad_count());
                assert_eq!(format!("{ua:?}"), format!("{ub:?}"), "{size:?}");
            }
        }
    }

    #[test]
    fn a_secret_door_draws_exactly_as_a_wall_until_found() {
        let secret = AsciiGrid::new(&ROOMS);
        let mut walled = ROOMS;
        walled[4] = "##############";
        let wall = AsciiGrid::new(&walled);
        let mut found = ROOMS;
        found[4] = "#######+######";
        let door = AsciiGrid::new(&found);
        let mut explored = Explored::for_grid(&secret);
        explored.reveal_all();
        let me = Vec2::new(7.5, 3.5);
        for size in HUD_SIZES {
            let draw = |grid: &AsciiGrid, map: MapUp| {
                let mut ui = Ui::new(size.0, size.1);
                draw_any(&mut ui, &view(grid, &explored, me, &[]), map);
                format!("{ui:?}")
            };
            for map in MAPS {
                assert_eq!(draw(&secret, map), draw(&wall, map), "{size:?}");
                assert_ne!(draw(&door, map), draw(&wall, map), "{size:?}");
            }
        }
        assert_eq!(Mark::of(Tile::SecretDoor), Mark::of(Tile::Wall));
        assert_eq!(Mark::of(Tile::Door).color(), DOOR);
    }

    #[test]
    fn floor_walls_doors_and_stairs_are_told_apart() {
        let marks = [
            Mark::Floor,
            Mark::Wall,
            Mark::Door,
            Mark::Stairs,
            Mark::Shut,
        ];
        let colors: Vec<Color> = marks.iter().map(|m| m.color()).collect();
        let things = vec![
            CHEST,
            CHEST_OPENED,
            ALTAR,
            ALTAR_SPENT,
            LEVER,
            LEVER_PULLED,
            PLAYER,
        ];
        let all = [colors.clone(), things].concat();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                let d = (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs();
                assert!(d > 0.15, "{a:?} and {b:?} are too alike");
            }
        }
        // No pure black or white anywhere on the map, and every mark stands
        // off the dark it is drawn on.
        let luma = |c: Color| 0.3 * c.r + 0.59 * c.g + 0.11 * c.b;
        for c in all.iter().chain([&PLAYER_RIM, &BACKING]) {
            let (lo, hi) = (c.r.min(c.g).min(c.b), c.r.max(c.g).max(c.b));
            assert!(lo > 0.0 && hi < 1.0, "{c:?}");
        }
        for c in &all {
            assert!(luma(*c) > luma(WELL) + 0.08, "{c:?}");
        }
        // Floor reads lighter than wall, and the player is the brightest.
        assert!(luma(FLOOR) > luma(WALL) + 0.1);
        for c in &all[..all.len() - 1] {
            assert!(luma(PLAYER) > luma(*c));
        }
    }

    #[test]
    fn chests_show_only_on_seen_tiles_and_opened_ones_dim() {
        let grid = AsciiGrid::new(&ROOMS);
        let mut explored = Explored::for_grid(&grid);
        let me = Vec2::new(3.5, 2.5);
        let shut = [Chest::new((2, 2), 1)];
        let mut opened = shut.clone();
        opened[0].opened = Some(1.0);
        let base = quads(&view(&grid, &explored, me, &[]));
        // Unseen: nothing.
        assert_eq!(quads(&view(&grid, &explored, me, &shut)), base);
        explored.mark(2, 2);
        let seen = quads(&view(&grid, &explored, me, &[]));
        let with = quads(&view(&grid, &explored, me, &shut));
        assert_eq!(with, (seen.0 + 1, seen.1 + 1));
        // Shut and opened draw in their own colours, inside their tile.
        let colours = |chests: &[Chest]| {
            let mut ui = Ui::new(1280, 720);
            draw_full_map(&mut ui, &view(&grid, &explored, me, chests));
            format!("{ui:?}")
        };
        let gold = format!("{:?}", [CHEST.r, CHEST.g, CHEST.b, CHEST.a]);
        let dim = format!(
            "{:?}",
            [
                CHEST_OPENED.r,
                CHEST_OPENED.g,
                CHEST_OPENED.b,
                CHEST_OPENED.a
            ]
        );
        assert!(colours(&shut).contains(&gold) && !colours(&shut).contains(&dim));
        assert!(colours(&opened).contains(&dim) && !colours(&opened).contains(&gold));
    }

    #[test]
    fn the_minimap_fits_and_clears_the_rest_of_the_hud_at_every_size() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        for (w, h) in HUD_SIZES {
            let k = scale_for(w, h) as f32;
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            let l = MinimapLayout::new(w, h);
            let bounds = l.bounds();
            assert!(screen.encloses(&bounds), "{w}x{h}: {bounds:?}");
            assert!(l.frame.encloses(&l.view));
            // About a hundred design pixels square, growing with the HUD.
            assert_eq!((l.frame.w, l.frame.h), (100.0 * k, 100.0 * k));
            assert!(l.view.w / l.tile >= 19.0, "a useful stretch of floor");
            // Top right, under the floor label, right edges lined up.
            let label_r = floor_label_rect(w, h, label);
            assert_eq!(l.frame.right(), label_r.right());
            assert!(l.frame.y > label_r.bottom());
            let belt = BeltLayout::new(w, h);
            let others = [
                ("floor label", label_r),
                ("enemy bar", enemy_bar_bounds(w, h)),
                ("banner", banner_bounds(w, h, label)),
                ("vitals", VitalsLayout::new(w, h).bounds(k)),
                ("belt", belt.bounds(k)),
                ("prompt", prompt_rect(w, h, long)),
                ("notice", notice_rect(w, h, long)),
            ];
            for (name, r) in others {
                assert!(screen.encloses(&r), "{w}x{h}: the {name} is off screen");
                assert!(
                    !bounds.inset(-4.0 * k).overlaps(&r),
                    "{w}x{h}: the minimap crowds the {name}"
                );
            }
            // Small: it never hides the fight.
            assert!(bounds.w < w as f32 * 0.15 && bounds.h < h as f32 * 0.2);
        }
    }

    #[test]
    fn the_full_map_fits_and_clears_the_hud_at_every_size() {
        for (w, h) in HUD_SIZES {
            for (fw, fh) in [(64, 64), (12, 12), (100, 40), (512, 512), (0, 0)] {
                let k = scale_for(w, h) as f32;
                let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
                let l = FullMapLayout::new(w, h, fw, fh);
                let at = format!("{w}x{h}, {fw}x{fh}");
                assert!(screen.encloses(&l.panel), "{at}: {:?}", l.panel);
                assert!(l.panel.inset(BORDER * k).encloses(&l.view), "{at}");
                let hint_w = label_w(FULL_HINT, k as u32);
                let hint = Rect::new(
                    (l.panel.center().x - hint_w / 2.0).round(),
                    l.hint_y,
                    hint_w,
                    GLYPH_HEIGHT as f32 * k,
                );
                assert!(l.panel.inset(BORDER * k).encloses(&hint), "{at}");
                assert!(!hint.overlaps(&l.view));
                assert_eq!(
                    (l.view.w, l.view.h),
                    (l.cols as f32 * l.tile, l.rows as f32 * l.tile)
                );
                assert_eq!(l.tile, l.tile.round());
                assert!(l.tile >= 1.0 && l.cols >= 1 && l.rows >= 1);
                let others = [
                    ("minimap", MinimapLayout::new(w, h).bounds()),
                    ("enemy bar", enemy_bar_bounds(w, h)),
                    ("vitals", VitalsLayout::new(w, h).bounds(k)),
                    ("belt", BeltLayout::new(w, h).bounds(k)),
                    ("floor label", floor_label_rect(w, h, "Layer 12  Floor 5/5")),
                ];
                for (name, r) in others {
                    assert!(
                        !l.panel.overlaps(&r),
                        "{at}: the full map covers the {name}"
                    );
                }
                // Over the middle of the screen.
                let c = l.panel.center();
                assert!((c.x - w as f32 / 2.0).abs() <= 1.0, "{at}");
                assert!(
                    l.panel.contains(Vec2::new(w as f32, h as f32) / 2.0),
                    "{at}"
                );
            }
        }
    }

    #[test]
    fn the_side_map_clears_the_hud_and_the_middle_of_the_view() {
        let long = "Taken: Greater Health Potion of the Deep Halls, and more";
        let label = "Layer 12  Floor 5/5";
        for (w, h) in HUD_SIZES {
            for (fw, fh) in [(64, 64), (12, 12), (100, 40), (40, 100), (512, 512), (0, 0)] {
                let k = scale_for(w, h) as f32;
                let l = FullMapLayout::side(w, h, fw, fh);
                let at = format!("{w}x{h}, {fw}x{fh}: {:?}", l.view);
                let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
                assert!(screen.encloses(&l.view), "{at}");
                assert_eq!(
                    (l.tile, l.view.x),
                    (l.tile.round(), l.view.x.round()),
                    "{at}"
                );
                // In the minimap's place, and never over the middle.
                let minimap = MinimapLayout::new(w, h).frame;
                assert_eq!((l.view.right(), l.view.y), (minimap.right(), minimap.y));
                assert!(l.view.x >= w as f32 * 0.7, "{at}");
                let mut others = vec![
                    ("floor label", floor_label_rect(w, h, label)),
                    ("enemy bar", enemy_bar_bounds(w, h)),
                    ("vitals", VitalsLayout::new(w, h).bounds(k)),
                    ("belt", BeltLayout::new(w, h).bounds(k)),
                    ("prompt", prompt_rect(w, h, long)),
                    ("notice", notice_rect(w, h, long)),
                ];
                others.extend(hud::beside_the_side_map(w, h, l.view));
                // On a small screen only the banner's rules run under it.
                if w >= 1280 {
                    others.push(("banner", banner_bounds(w, h, label)));
                }
                for (name, r) in others {
                    assert!(!l.view.overlaps(&r), "{at} covers the {name}: {r:?}");
                }
            }
        }
        // The whole of a dungeon's floor fits from the design size up.
        for size in [(1280, 720), (1920, 1080), (2560, 1440)] {
            assert!(FullMapLayout::side(size.0, size.1, 64, 64).fits());
        }
    }

    #[test]
    fn the_side_map_is_see_through_and_its_marks_less_so() {
        let grid = AsciiGrid::new(&ROOMS);
        let mut explored = Explored::for_grid(&grid);
        explored.reveal_all();
        let me = Vec2::new(3.5, 2.5);
        let chests = [Chest::new((2, 2), 1)];
        let mut ui = Ui::new(1280, 720);
        draw_side_map(&mut ui, &view(&grid, &explored, me, &chests));
        let drawn = format!("{ui:?}");
        let inked = |c: Color| drawn.contains(&format!("{:?}", [c.r, c.g, c.b, c.a]));
        for c in [SIDE_FLOOR, SIDE_WALL] {
            assert!(inked(c.with_alpha(SIDE_ALPHA)) && !inked(c), "{c:?}");
        }
        for c in [STAIRS, DOOR, CHEST] {
            assert!(inked(c.with_alpha(SIDE_MARK_ALPHA)) && !inked(c), "{c:?}");
        }
        assert!(inked(PLAYER), "the player's mark is solid");
        // Neither unseen nor solid, and nothing at all behind the unseen.
        const { assert!(SIDE_ALPHA > 0.2 && SIDE_ALPHA < SIDE_MARK_ALPHA && SIDE_MARK_ALPHA < 1.0) };
        let dark = Explored::for_grid(&grid);
        let mut ui = Ui::new(1280, 720);
        draw_side_map(&mut ui, &view(&grid, &dark, me, &chests));
        assert_eq!(ui.quad_count(), 4, "the player's mark alone");
    }

    #[test]
    fn the_full_map_takes_the_largest_whole_tile_that_fits() {
        // 64 x 64 at the design size: eight pixels a tile, the whole floor.
        let l = FullMapLayout::new(1280, 720, 64, 64);
        assert_eq!((l.tile, l.cols, l.rows), (8.0, 64, 64));
        assert!(l.fits());
        let frame_h = l.panel.h - l.view.h;
        let free_h = 720.0 - FULL_TOP - FULL_BOTTOM;
        assert!(
            64.0 * (l.tile + 1.0) + frame_h > free_h,
            "a pixel more would not fit"
        );
        // Bigger screens give bigger tiles.
        assert!(FullMapLayout::new(2560, 1440, 64, 64).tile > l.tile);
        // A small floor is capped, not blown up.
        assert_eq!(FullMapLayout::new(1280, 720, 12, 12).tile, FULL_MAX_TILE);
    }

    #[test]
    fn a_floor_too_big_to_fit_shows_a_window_round_the_player() {
        // At 1280 x 720 the largest floor just fits at a pixel a tile; at
        // 800 x 600 it is too tall.
        assert!(FullMapLayout::new(1280, 720, 512, 512).fits());
        let l = FullMapLayout::new(800, 600, 512, 512);
        assert_eq!(l.tile, 1.0);
        assert!(!l.fits());
        assert_eq!(l.cols, 512, "it still fits across");
        assert!(l.rows < 512);
        // Centred on the player in the middle...
        assert_eq!(
            l.window(Vec2::new(256.5, 256.5)),
            (0, 256 - l.rows as i32 / 2)
        );
        // ...and kept on the floor at its edges.
        assert_eq!(l.window(Vec2::new(0.5, 0.5)), (0, 0));
        assert_eq!(l.window(Vec2::new(511.5, 511.5)), (0, 512 - l.rows as i32));
        assert_eq!(l.window(Vec2::new(f32::NAN, f32::INFINITY)), (0, 0));
        // The player's tile is always in the window.
        for y in [0.5, 100.2, 300.7, 511.9] {
            let (_, y0) = l.window(Vec2::new(10.0, y));
            assert!((y0..y0 + l.rows as i32).contains(&(y as i32)), "{y}");
        }
        // A floor that fits always starts at its corner.
        assert_eq!(
            FullMapLayout::new(1280, 720, 64, 64).window(Vec2::new(60.0, 60.0)),
            (0, 0)
        );
    }

    /// A `w` x `h` floor of open rooms in a grid, every tile seen.
    struct Big {
        w: u32,
        h: u32,
    }

    impl TileGrid for Big {
        fn size(&self) -> (u32, u32) {
            (self.w, self.h)
        }

        fn tile(&self, x: i32, y: i32) -> Tile {
            if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
                Tile::Wall
            } else if x % 9 == 0 || y % 7 == 0 {
                if (x + y) % 5 == 0 {
                    Tile::Door
                } else {
                    Tile::Wall
                }
            } else {
                Tile::Floor
            }
        }
    }

    #[test]
    fn a_floor_of_the_largest_size_does_not_break_the_full_map() {
        let n = dungeon::MAX_FLOOR_SIZE;
        let grid = Big { w: n, h: n };
        let mut explored = Explored::for_grid(&grid);
        explored.reveal_all();
        for size in HUD_SIZES {
            for pos in [
                Vec2::new(0.5, 0.5),
                Vec2::new(n as f32 / 2.0, n as f32 / 3.0),
                Vec2::new(n as f32 - 0.5, n as f32 - 0.5),
            ] {
                let mut ui = Ui::new(size.0, size.1);
                draw_full_map(&mut ui, &view(&grid, &explored, pos, &[]));
                let l = FullMapLayout::new(size.0, size.1, n, n);
                // Only what the view holds is drawn.
                let tiles = l.rows as usize * l.cols as usize;
                assert!(ui.quad_count() < tiles / 3, "{size:?}");
                assert!(screen_holds(&l.panel, size));
                let at = keep_inside(l.origin(pos) + pos * l.tile, l.view, l.mark);
                for (r, _) in player_mark(at, Vec2::X, l.mark) {
                    assert!(l.view.encloses(&r), "{size:?} {pos}");
                }
            }
        }
    }

    fn screen_holds(r: &Rect, (w, h): (u32, u32)) -> bool {
        Rect::new(0.0, 0.0, w as f32, h as f32).encloses(r)
    }

    #[test]
    fn the_player_s_mark_stays_inside_the_frame_at_edges_and_corners() {
        let grid = AsciiGrid::new(&ROOMS);
        let mut explored = Explored::for_grid(&grid);
        explored.reveal_all();
        let (fw, fh) = (14.0, 9.0);
        let spots = [
            Vec2::new(0.0, 0.0),
            Vec2::new(0.5, 4.5),
            Vec2::new(fw, fh),
            Vec2::new(fw - 0.1, 0.1),
            Vec2::new(0.1, fh - 0.1),
            Vec2::new(7.0, 0.0),
            Vec2::new(-3.0, 40.0),
        ];
        for (w, h) in HUD_SIZES {
            let mini = MinimapLayout::new(w, h);
            for &pos in &spots {
                for yaw in 0..8 {
                    let a = yaw as f32 * std::f32::consts::FRAC_PI_4;
                    let forward = Vec2::new(a.sin(), -a.cos());
                    let full = FullMapLayout::new(w, h, 14, 9);
                    let at = keep_inside(full.origin(pos) + pos * full.tile, full.view, full.mark);
                    for (r, _) in player_mark(at, forward, full.mark) {
                        assert!(full.view.encloses(&r), "full {pos} {r:?}");
                    }
                    let at = keep_inside(mini.view.center().round(), mini.view, mini.mark);
                    assert_eq!(
                        at,
                        mini.view.center().round(),
                        "the minimap centres on the player"
                    );
                    for (r, _) in player_mark(at, forward, mini.mark) {
                        assert!(mini.view.encloses(&r), "mini {pos} {r:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_player_is_marked_with_the_way_they_face() {
        let c = Vec2::new(100.0, 100.0);
        let nub = |f: Vec2| {
            let m = player_mark(c, f, 1.0);
            m.last().map(|(r, _)| r.center() - c).unwrap()
        };
        assert_eq!(
            nub(Vec2::new(0.0, -1.0)),
            Vec2::new(0.0, -3.0),
            "north is up"
        );
        assert_eq!(nub(Vec2::new(1.0, 0.0)), Vec2::new(3.0, 0.0));
        assert_eq!(nub(Vec2::new(0.0, 1.0)), Vec2::new(0.0, 3.0));
        assert_eq!(nub(Vec2::new(-1.0, 0.0)), Vec2::new(-3.0, 0.0));
        assert_eq!(nub(Vec2::new(0.7, 0.7)), Vec2::new(3.0, 3.0));
        // Nearly north is north.
        assert_eq!(nub(Vec2::new(0.2, -0.98)), Vec2::new(0.0, -3.0));
        // No facing: just the dot.
        assert_eq!(player_mark(c, Vec2::ZERO, 1.0).len(), 2);
        // The bright parts are drawn over the rim.
        let m = player_mark(c, Vec2::X, 2.0);
        assert_eq!(m.iter().filter(|(_, c)| *c == PLAYER).count(), 2);
        assert_eq!(m[0].1, PLAYER_RIM);
        for (r, _) in &m {
            assert_eq!((r.x, r.y), (r.x.round(), r.y.round()), "on whole pixels");
        }
    }

    #[test]
    fn the_quad_budget_for_a_fully_explored_floor() {
        let mut worst = (0, 0);
        for seed in 1..=20 {
            let run = Run::at_depth(seed, 1 + seed as u32 % 5);
            let floor = run.generate_floor();
            assert_eq!(floor.size(), (64, 64));
            let mut explored = Explored::for_grid(&floor);
            explored.reveal_all();
            let chests = World::new(run).combat.chests;
            for tile in [floor.entrance, floor.stairs] {
                let me = Vec2::new(tile.0 as f32 + 0.5, tile.1 as f32 + 0.5);
                let (mini, full) = quads(&view(&floor, &explored, me, &chests));
                worst = (worst.0.max(mini), worst.1.max(full));
            }
        }
        // One rectangle a run of tiles along a row, not one a tile: about
        // 150 for the minimap and 750 for the full map, against the 4096
        // tiles of the floor. The UI pass has no cap; its buffers grow.
        assert!(worst.0 <= 200, "minimap: {} quads", worst.0);
        assert!(worst.1 <= 1000, "full map: {} quads", worst.1);
    }

    // ----- the map key, in play ------------------------------------------

    const DT: f32 = 1.0 / 60.0;

    /// Runs `ticks` ticks with `keys` held, a key newly pressed only on the
    /// first tick.
    fn run_ticks(world: &mut World, keys: &[KeyCode], ticks: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..ticks {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    fn calm(seed: u64) -> World {
        let mut world = World::new(Run::new(seed));
        world.combat.enemies.clear();
        world
    }

    #[test]
    fn the_map_key_steps_through_the_maps_and_escape_closes_either() {
        let mut world = calm(3);
        assert_eq!(world.map_up, MapUp::Off);
        // Held down, it takes one step: only a fresh press takes another.
        for up in [MapUp::Side, MapUp::Full, MapUp::Off, MapUp::Side] {
            run_ticks(&mut world, &[MAP_KEY], 30);
            assert_eq!(world.map_up, up);
        }
        for up in [MapUp::Side, MapUp::Full] {
            world.map_up = up;
            run_ticks(&mut world, &[KeyCode::Escape], 1);
            assert!(world.map_up == MapUp::Off && !world.pause.open, "{up:?}");
        }
        // Escape with no map up does nothing to it.
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert_eq!(world.map_up, MapUp::Off);
    }

    #[test]
    fn the_side_map_stays_up_from_floor_to_floor() {
        let mut world = calm(3);
        run_ticks(&mut world, &[MAP_KEY], 1);
        let (x, y) = world.floor.stairs;
        world.player.pos = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        run_ticks(&mut world, &[crate::world::USE_KEY], 1);
        run_ticks(&mut world, &[], 60);
        assert_eq!(world.run.depth, 2);
        assert_eq!(world.map_up, MapUp::Side);
        world.enter_town(3);
        run_ticks(&mut world, &[], 5);
        assert_eq!(world.map_up, MapUp::Side);
        assert!(world.map_showing());
    }

    #[test]
    fn a_rest_closes_the_side_map_and_the_dead_have_none() {
        let mut world = calm(3);
        world.map_up = MapUp::Side;
        assert!(world.begin_rest(crate::rest::Kind::Short));
        assert_eq!(world.map_up, MapUp::Off);
        let mut world = calm(3);
        world.character.permadeath = false;
        world.map_up = MapUp::Side;
        world.die();
        assert!(!world.map_showing());
        world.wake_in_town();
        assert_eq!(world.map_up, MapUp::Off, "nor when they wake");
    }

    #[test]
    fn play_goes_on_under_the_map() {
        for seed in [1, 2, 3] {
            let mut open = calm(seed);
            let mut shut = calm(seed);
            run_ticks(&mut open, &[MAP_KEY], 1);
            run_ticks(&mut shut, &[], 1);
            assert_eq!(open.map_up, MapUp::Side);
            let start = open.player.pos;
            for keys in [[KeyCode::KeyW], [KeyCode::KeyS], [KeyCode::KeyA]] {
                run_ticks(&mut open, &keys, 30);
                run_ticks(&mut shut, &keys, 30);
            }
            assert_ne!(
                open.player.pos, start,
                "seed {seed}: the player did not move"
            );
            assert_eq!(open.player.pos, shut.player.pos, "the map changed play");
            assert_eq!(open.on_floor_for, shut.on_floor_for);
            assert_eq!(open.map_up, MapUp::Side);
            open.open_full_map();
            run_ticks(&mut open, &[KeyCode::KeyD], 30);
            run_ticks(&mut shut, &[KeyCode::KeyD], 30);
            assert_eq!(open.player.pos, shut.player.pos, "the map changed play");
            assert_eq!(open.map_up, MapUp::Full);
        }
    }

    #[test]
    fn the_map_stays_shut_for_the_dead() {
        let mut world = calm(2);
        world.phase = Phase::Dead { t: 0.0 };
        run_ticks(&mut world, &[MAP_KEY], 1);
        assert_eq!(world.map_up, MapUp::Off, "opened for the dead");
    }

    #[test]
    fn a_screen_shuts_the_full_map_and_the_side_map_waits_under_it() {
        use crate::{character_ui, inventory_ui};
        let up = |w: &World| w.inventory_open || w.character_open;
        let count = |world: &World| {
            let mut ui = Ui::new(1280, 720);
            world.draw_ui(&mut ui);
            ui.quad_count()
        };
        for key in [inventory_ui::TOGGLE_KEY, character_ui::TOGGLE_KEY] {
            for (map, after) in [(MapUp::Full, MapUp::Off), (MapUp::Side, MapUp::Side)] {
                let mut world = calm(2);
                world.explore_everything();
                world.map_up = map;
                run_ticks(&mut world, &[key], 1);
                assert!(up(&world) && world.map_up == after, "{map:?}");
                // Nothing of the side map shows under the screen.
                let with = count(&world);
                let was = std::mem::take(&mut world.map_up);
                assert_eq!(count(&world), with, "{map:?}");
                world.map_up = was;
                run_ticks(&mut world, &[KeyCode::Escape], 1);
                assert!(!up(&world) && world.map_up == after, "{map:?}");
            }
        }
        // The full map can be put up from either, in its place.
        let mut world = calm(2);
        world.character_open = true;
        world.open_full_map();
        assert!(!up(&world) && world.map_up == MapUp::Full);
    }

    #[test]
    fn escape_closes_the_map_before_it_pauses() {
        let mut world = calm(2);
        world.map_up = MapUp::Full;
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(
            world.map_up == MapUp::Off && !world.pause.open,
            "Escape closes the map first"
        );
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(world.pause.open);
        // The dead cannot shut the map, so Escape pauses for them.
        let mut world = calm(2);
        run_ticks(&mut world, &[MAP_KEY], 1);
        world.phase = Phase::Dead { t: 0.0 };
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(world.map_up == MapUp::Side && world.pause.open);
    }

    #[test]
    fn the_banner_gives_way_to_the_full_map() {
        let mut world = calm(4);
        assert_eq!(world.banner_alpha(), 1.0);
        world.map_up = MapUp::Full;
        let mut with_banner_due = Ui::new(1280, 720);
        world.draw_ui(&mut with_banner_due);
        world.on_floor_for = crate::world::BANNER_TIME;
        assert_eq!(world.banner_alpha(), 0.0);
        let mut without = Ui::new(1280, 720);
        world.draw_ui(&mut without);
        assert_eq!(with_banner_due.quad_count(), without.quad_count());
        // The side map leaves room for it.
        world.map_up = MapUp::Side;
        without.reset(1280, 720);
        world.draw_ui(&mut without);
        world.on_floor_for = 0.0;
        with_banner_due.reset(1280, 720);
        world.draw_ui(&mut with_banner_due);
        assert!(with_banner_due.quad_count() > without.quad_count());
    }

    #[test]
    fn under_the_full_map_alone_the_use_key_does_nothing_and_says_so() {
        use crate::world::Used;
        let mut world = calm(4);
        world.on_floor_for = crate::world::BANNER_TIME;
        let (x, y) = world.floor.stairs;
        world.player.pos = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        for up in MAPS {
            world.map_up = up;
            let mut quads = |phase| {
                world.phase = phase;
                let mut ui = Ui::new(1280, 720);
                world.draw_ui(&mut ui);
                (world.prompt().is_some(), ui.quad_count())
            };
            let (due, with) = quads(Phase::Playing);
            // The same view with no prompt due: there is none while arriving.
            let (arriving, without) = quads(Phase::Arriving { t: 0.0 });
            let works = up != MapUp::Full;
            assert!(due == works && !arriving, "{up:?}");
            assert_eq!(with > without, works, "{up:?}");
            world.phase = Phase::Playing;
            let used = world.use_key();
            assert_eq!(used == Used::Stairs, works, "{up:?}: {used:?}");
            assert_eq!(world.phase == Phase::Playing, !works, "{up:?}");
        }
    }

    #[test]
    fn what_just_happened_is_told_over_the_full_map() {
        let mut world = calm(4);
        world.explore_everything();
        world.map_up = MapUp::Full;
        let drawn = |world: &World| {
            let mut ui = Ui::new(1280, 720);
            world.draw_ui(&mut ui);
            (ui.quad_count(), format!("{ui:?}"))
        };
        let (count, before) = drawn(&world);
        world.notify("The pack is full");
        let (with, after) = drawn(&world);
        assert!(with > count);
        // All there was is drawn first and as it was, the map with it, and
        // the line over that.
        let same = before
            .bytes()
            .zip(after.bytes())
            .take_while(|(a, b)| a == b);
        let corners = before[..same.count()].matches("UiVertex {").count();
        assert!(corners >= 4 * count, "{corners} of {}", 4 * count);
        // Clear of the line under the map, at every size.
        for (w, h) in HUD_SIZES {
            for floor in [(40, 40), (64, 64), (100, 40)] {
                let l = FullMapLayout::new(w, h, floor.0, floor.1);
                let k = scale_for(w, h) as f32;
                let plate = l.notice(w, h, "The pack is full").inset(-NOTICE_PAD * k);
                assert!(plate.bottom() < l.hint_y, "{w}x{h} {floor:?}: {plate:?}");
                assert!(plate.y > l.view.y, "{w}x{h} {floor:?}: {plate:?}");
            }
        }
    }

    #[test]
    fn the_hud_draws_the_minimap_and_the_full_map_when_open() {
        let mut world = calm(4);
        world.explore_everything();
        let count = |world: &World| {
            let mut ui = Ui::new(1280, 720);
            world.draw_ui(&mut ui);
            ui.quad_count()
        };
        let shut = count(&world);
        for up in [MapUp::Side, MapUp::Full] {
            world.map_up = up;
            assert!(count(&world) > shut, "{up:?}");
        }
        // The minimap is part of the HUD: drawing it alone costs less than
        // the whole HUD.
        let mut ui = Ui::new(1280, 720);
        let v = MapView {
            grid: &world.floor,
            explored: &world.explored,
            pos: world.player.pos,
            forward: world.player.forward(),
            chests: &world.combat.chests,
            altars: &[],
            mimics: Vec::new(),
            portal: None,
            levers: Vec::new(),
            people: &[],
            traps: &[],
        };
        draw_minimap(&mut ui, &v);
        assert!(ui.quad_count() < shut);
    }
}
