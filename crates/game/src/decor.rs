//! What stands and gathers in the dungeon besides its enemies and chests:
//! barrels, crates and urns to smash open, old rotten furniture, and the
//! cobwebs, dust, rubble and bones of a place nobody keeps.
//!
//! There are two sorts of thing here:
//! - a [`Prop`] stands on the floor, is solid, and can be smashed. The fight
//!   owns them ([`crate::combat::Combat::props`]) and they are drawn each
//!   frame, like chests;
//! - [`Litter`] never changes and is in nobody's way, so it is baked into
//!   the floor's own mesh ([`bake`]) and lit as the walls are.
//!
//! Where everything goes is worked out from a floor as generated and the
//! run's seed ([`place`]), so the same floor is always furnished the same
//! way, and the floor itself is left untouched. The rules it keeps:
//! - each room has a character of its own (a store of barrels and crates,
//!   somebody's quarters with a table and shelves, a crypt of urns and
//!   bones, or a ruin of rubble and dust), so rooms do not all look alike;
//! - props stand only in rooms, never in corridors, on the entrance or the
//!   stairs, where an enemy or a chest starts, beside a chest, or right in
//!   front of a doorway; and never where one would cut any walkable tile off from the
//!   rest, counting chests and every other prop as solid;
//! - nothing hangs or leans where a torch does;
//! - a secret door counts as plain wall throughout, so the furnishing says
//!   nothing about where one is. (Whatever ends up in front of one can be
//!   smashed.)
//!
//! Last of all, some floors have an altar ([`Altar`]), solid for good. It is
//! no [`Prop`]: nothing smashes it, and the fight keeps it by itself
//! ([`crate::combat::Combat::altars`]).

use std::collections::{HashMap, HashSet};

use dungeon::{Floor, FloorKind, Room, SpawnKind, Tile};
use engine::{
    MeshData, Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{self, ModelSet},
    altars::Altar,
    fire::{Flame, Seen},
    loot::{Source, Trove},
    models::{self, Model},
    rng::Rng,
    strata::Stratum,
    torches::Torch,
    world::FOG_END,
};

/// A thing that stands on the floor and can be smashed. Solid until it is.
///
/// Every kind and what sets it apart is one [`PropDef`] row
/// ([`PropKind::def`]). To add a kind: its variant here and in
/// [`PropKind::ALL`], its row, a model, and where it stands
/// ([`Placer::furnish`], or [`Placer::troves`] for one that holds
/// treasure).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropKind {
    Barrel,
    Crate,
    Urn,
    Table,
    Chair,
    Shelf,
    /// An iron-bound strongbox somebody hid: a trove (see
    /// [`crate::loot::Trove`]).
    Coffer,
    /// A gilt casket on a plinth, laid up in a crypt: a trove, and the
    /// richer of the two.
    Reliquary,
}

/// What a prop is made of: how it sounds and what it leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stuff {
    Wood,
    Clay,
}

/// Everything that is one kind of prop's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    /// What it is called.
    pub name: &'static str,
    /// Its model while it stands.
    pub model: Model,
    /// What it is made of: how it sounds and what it leaves.
    pub stuff: Stuff,
    /// Collision radius in tiles.
    pub radius: f32,
    /// How many blows it takes to smash: a light swing or a shot is one, a
    /// finisher or a heavy two.
    pub blows: u8,
    /// What its loot is rolled as, if anything may be inside.
    pub holds: Option<Source>,
    /// How it sounds struck, against its stuff's own sound: how fast the
    /// sound is played (lower is deeper and hollower) and how loud.
    pub voice: (f32, f32),
    /// The character [`map_text`] draws for it.
    pub glyph: char,
}

impl PropKind {
    /// Every kind, in declaration order.
    #[cfg(test)]
    pub const ALL: [PropKind; 8] = [
        PropKind::Barrel,
        PropKind::Crate,
        PropKind::Urn,
        PropKind::Table,
        PropKind::Chair,
        PropKind::Shelf,
        PropKind::Coffer,
        PropKind::Reliquary,
    ];

    /// Its row. Wood tells its kinds apart by pitch and weight: a barrel
    /// lower and hollower, a chair lighter, a table or a bookshelf heavier
    /// still. A coffer is small, thick and banded with iron, so it takes
    /// two blows and sounds dull; a reliquary's thin gilt work rings high.
    pub const fn def(self) -> &'static PropDef {
        match self {
            PropKind::Barrel => &PropDef {
                name: "Barrel",
                model: Model::Barrel,
                stuff: Stuff::Wood,
                radius: 0.19,
                blows: 1,
                holds: Some(Source::Breakable),
                voice: (0.85, 1.0),
                glyph: 'o',
            },
            PropKind::Crate => &PropDef {
                name: "Crate",
                model: Model::Crate,
                stuff: Stuff::Wood,
                radius: 0.24,
                blows: 1,
                holds: Some(Source::Breakable),
                voice: (1.0, 0.95),
                glyph: 'x',
            },
            PropKind::Urn => &PropDef {
                name: "Urn",
                model: Model::Urn,
                stuff: Stuff::Clay,
                radius: 0.15,
                blows: 1,
                holds: Some(Source::Breakable),
                voice: (1.0, 1.0),
                glyph: 'u',
            },
            PropKind::Table => &PropDef {
                name: "Table",
                model: Model::Table,
                stuff: Stuff::Wood,
                radius: 0.3,
                blows: 2,
                holds: None,
                voice: (0.82, 1.1),
                glyph: 'T',
            },
            PropKind::Chair => &PropDef {
                name: "Chair",
                model: Model::Chair,
                stuff: Stuff::Wood,
                radius: 0.15,
                blows: 1,
                holds: None,
                voice: (1.15, 0.75),
                glyph: 'h',
            },
            PropKind::Shelf => &PropDef {
                name: "Bookshelf",
                model: Model::Shelf,
                stuff: Stuff::Wood,
                radius: 0.3,
                blows: 2,
                holds: None,
                voice: (0.78, 1.15),
                glyph: 'H',
            },
            PropKind::Coffer => &PropDef {
                name: "Coffer",
                model: Model::Coffer,
                stuff: Stuff::Wood,
                radius: 0.2,
                blows: 2,
                holds: Some(Source::Trove(Trove::Coffer)),
                voice: (0.7, 1.1),
                glyph: '$',
            },
            PropKind::Reliquary => &PropDef {
                name: "Reliquary",
                model: Model::Reliquary,
                stuff: Stuff::Clay,
                radius: 0.17,
                blows: 1,
                holds: Some(Source::Trove(Trove::Reliquary)),
                voice: (1.18, 1.0),
                glyph: '%',
            },
        }
    }

    /// Its model while it stands.
    pub fn model(self) -> Model {
        self.def().model
    }

    pub fn stuff(self) -> Stuff {
        self.def().stuff
    }

    /// What lies where it stood once it is smashed.
    pub fn debris(self) -> Model {
        match self.stuff() {
            Stuff::Wood => Model::Planks,
            Stuff::Clay => Model::Shards,
        }
    }

    /// Collision radius in tiles.
    pub fn radius(self) -> f32 {
        self.def().radius
    }

    /// How many blows it takes to smash: a light swing or a shot is one, a
    /// finisher or a heavy two.
    pub fn blows(self) -> u8 {
        self.def().blows
    }

    /// What its loot is rolled as, if anything may be inside: a barrel's,
    /// a crate's and an urn's as a breakable's, a coffer's and a
    /// reliquary's as their trove's.
    pub fn holds(self) -> Option<Source> {
        self.def().holds
    }

    /// Whether something may be inside.
    pub fn holds_loot(self) -> bool {
        self.holds().is_some()
    }

    /// Whether it is one of the many a floor is furnished with that
    /// mostly hold nothing: the barrel, the crate and the urn.
    #[cfg(test)]
    pub fn is_breakable(self) -> bool {
        self.holds() == Some(Source::Breakable)
    }

    /// The character [`map_text`] draws for it.
    pub fn to_char(self) -> char {
        self.def().glyph
    }
}

/// How far in front of its wall a bookshelf's middle is: its body is this
/// far either side, its back on the wall.
const SHELF_OUT: f32 = 0.11;

/// A prop on a floor: standing, or smashed and lying where it stood.
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    pub kind: PropKind,
    /// The middle of its body on the ground: where it is solid.
    pub pos: Vec2,
    /// The tile that middle is in. Enemies walk round it while the prop
    /// stands.
    pub tile: (i32, i32),
    /// The way it faces, as for enemies: 0 is north, positive turns east.
    pub yaw: f32,
    /// How bright it is, a little under 1, so a row of barrels is not all
    /// one colour.
    pub shade: f32,
    /// Blows it can still take; 0 once it is smashed.
    pub blows_left: u8,
    /// Fixed when the floor is furnished: what it holds is rolled from
    /// this, whatever order props are smashed in.
    pub loot_seed: u64,
}

impl Prop {
    /// A whole prop of `kind` with the middle of its body at `pos`, facing
    /// north.
    pub fn new(kind: PropKind, pos: Vec2) -> Self {
        Self {
            kind,
            pos,
            tile: (pos.x.floor() as i32, pos.y.floor() as i32),
            yaw: 0.0,
            shade: 1.0,
            blows_left: kind.blows(),
            loot_seed: 0,
        }
    }

    /// Whether it still stands, and so is still solid.
    pub fn stands(&self) -> bool {
        self.blows_left > 0
    }

    pub fn radius(&self) -> f32 {
        self.kind.radius()
    }

    /// Lands `blows` on it. Returns whether that smashed it; a prop already
    /// smashed takes nothing and returns false.
    pub fn strike(&mut self, blows: u8) -> bool {
        if !self.stands() {
            return false;
        }
        self.blows_left = self.blows_left.saturating_sub(blows.max(1));
        !self.stands()
    }

    /// Where its model goes: standing on its middle, or for the bookshelf
    /// with its back on the wall behind it. Smashed, its debris lies on the
    /// same spot.
    pub fn transform(&self) -> Mat4 {
        let (s, c) = self.yaw.sin_cos();
        let facing = Vec2::new(s, -c);
        let origin = match (self.kind, self.stands()) {
            (PropKind::Shelf, true) => self.pos - facing * SHELF_OUT,
            _ => self.pos,
        };
        actors::standing(origin, self.yaw)
    }

    /// The model to draw for it now.
    pub fn model(&self) -> Model {
        if self.stands() {
            self.kind.model()
        } else {
            self.kind.debris()
        }
    }
}

/// A piece of clutter that never changes: a cobweb, a drift of dust, a heap
/// of rubble or bones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Litter {
    pub model: Model,
    /// Where its model's origin goes on the ground. For a cobweb or a drift
    /// that is the foot of its wall (or of its corner); for a heap, its
    /// middle.
    pub pos: Vec2,
    pub yaw: f32,
    /// Its size against the model's own, for heaps; 1 for anything fitted
    /// to a wall.
    pub scale: f32,
    /// How bright it is, a little under 1.
    pub shade: f32,
}

/// What lies on the floor lies this far above it, so nothing flat on it
/// flickers. The webs hang clear of their walls by themselves.
const LITTER_LIFT: f32 = 0.003;

impl Litter {
    pub fn transform(&self) -> Mat4 {
        let lift = match self.model {
            Model::CobwebCorner | Model::CobwebSpan => 0.0,
            _ => LITTER_LIFT,
        };
        Mat4::from_translation(Vec3::Y * lift)
            * actors::standing(self.pos, self.yaw)
            * Mat4::from_scale(Vec3::splat(self.scale))
    }

    /// The north-west corner of the tile it lies on or hangs over: for what
    /// is fitted to a wall, the one on the room's side of it.
    fn over(&self) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        let (out, along) = (Vec2::new(s, -c), Vec2::new(c, s));
        let inwards = match self.model {
            Model::CobwebCorner => out + along,
            Model::CobwebSpan | Model::Dust => out,
            _ => Vec2::ZERO,
        };
        (self.pos + inwards * 0.25).floor()
    }
}

/// Everything [`place`] puts on one floor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Decor {
    pub props: Vec<Prop>,
    pub litter: Vec<Litter>,
    /// The floor's altar, if it has one.
    pub altars: Vec<Altar>,
}

/// Names this purpose's random streams.
const SALT: u64 = 0x0000_6465_636f_7200;
const LOOT_SALT: u64 = 0x0000_6465_636f_724c;
/// The troves' own streams: where they stand and what they hold. Apart
/// from the rest, so a floor is furnished as it was before there were any.
const TROVE_SALT: u64 = 0x0000_7472_6f76_6500;
const TROVE_LOOT_SALT: u64 = 0x0000_7472_6f76_654c;
/// The altars' own stream, for the same reason.
const ALTAR_SALT: u64 = 0x0000_616c_7461_7200;

/// The first floor an altar may stand on, and the share of the floors from
/// there down, but for the bosses', that have one.
const ALTARS_FROM: u32 = 2;
const ALTAR_CHANCE: f32 = 0.45;
/// How far an altar's middle is from the wall behind it: its step's half
/// depth and a finger.
const ALTAR_OUT: f32 = 0.2;

/// The four ways from a tile to a tile beside it.
const STEPS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// The eight tiles round a tile, in order round it.
const RING: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// What a room was, which decides what is left in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Barrels and crates stacked along the walls.
    Store,
    /// A table and chairs, shelves on the walls.
    Quarters,
    /// Urns along the walls, bones on the floor.
    Crypt,
    /// Little left but rubble and dust.
    Ruin,
    /// A secret room: a few things nobody has touched in an age.
    Hoard,
    /// The boss's arena: its middle kept clear to fight in.
    Arena,
}

/// How much of each kind of litter a place gathers: the chance of a web in
/// each top corner, of a web and of a drift on each tile of wall, and of a
/// heap of rubble and of bones on each tile of floor.
#[derive(Debug, Clone, Copy)]
pub struct Gathers {
    pub corner_web: f32,
    pub span_web: f32,
    pub dust: f32,
    pub rubble: f32,
    pub bones: f32,
}

impl Gathers {
    /// Each kind of litter by its share in `by`: a stratum's own.
    fn times(self, by: Gathers) -> Gathers {
        Gathers {
            corner_web: self.corner_web * by.corner_web,
            span_web: self.span_web * by.span_web,
            dust: self.dust * by.dust,
            rubble: self.rubble * by.rubble,
            bones: self.bones * by.bones,
        }
    }
}

/// What a corridor gathers.
const CORRIDOR: Gathers = Gathers {
    corner_web: 0.45,
    span_web: 0.11,
    dust: 0.12,
    rubble: 0.05,
    bones: 0.015,
};

impl Theme {
    /// The trove a room of this kind may hold, and the chance it does. A
    /// floor's rooms come to about two troves between them (see
    /// `a_floor_holds_a_trove_or_two`).
    fn trove(self) -> (PropKind, f32) {
        match self {
            Theme::Store => (PropKind::Coffer, 0.06),
            Theme::Quarters => (PropKind::Coffer, 0.08),
            Theme::Crypt => (PropKind::Reliquary, 0.085),
            Theme::Ruin => (PropKind::Coffer, 0.03),
            // Whoever sealed the room left their strongbox in it.
            Theme::Hoard => (PropKind::Coffer, 0.15),
            // What the lord was buried with.
            Theme::Arena => (PropKind::Reliquary, 0.4),
        }
    }

    fn gathers(self) -> Gathers {
        // An ordinary room, then what its character adds.
        let base = Gathers {
            corner_web: 0.6,
            span_web: 0.07,
            dust: 0.11,
            rubble: 0.02,
            bones: 0.012,
        };
        match self {
            Theme::Store => Gathers { dust: 0.14, ..base },
            Theme::Quarters => base,
            Theme::Crypt => Gathers {
                span_web: 0.1,
                bones: 0.06,
                ..base
            },
            Theme::Ruin => Gathers {
                span_web: 0.1,
                dust: 0.17,
                rubble: 0.07,
                ..base
            },
            Theme::Hoard => Gathers {
                corner_web: 0.9,
                span_web: 0.14,
                dust: 0.16,
                ..base
            },
            Theme::Arena => Gathers {
                rubble: 0.03,
                bones: 0.04,
                ..base
            },
        }
    }
}

/// Furnishes `floor`, which must be as generated (before any secret door is
/// found), for the run with `seed`: the props that stand on it and the
/// litter that gathers in it. `torches` are the floor's wall torches, which
/// nothing may hang or lean over. The same floor, torches and seed always
/// give the same furnishing, in the same order.
pub fn place(floor: &Floor, torches: &[Torch], seed: u64) -> Decor {
    let mut p = Placer::new(floor, torches, seed);
    let themes = p.themes();
    for (i, &theme) in themes.iter().enumerate() {
        p.furnish(&floor.rooms[i], theme);
    }
    p.troves(&themes);
    p.gather(&themes);
    let altar = p.altar(seed);
    if let Some(altar) = &altar {
        clear_litter(&mut p.litter, altar.pos);
    }
    Decor {
        props: p.props,
        litter: p.litter,
        altars: altar.into_iter().collect(),
    }
}

/// Takes away whatever `litter` lies or hangs on the tile `pos` is on.
pub fn clear_litter(litter: &mut Vec<Litter>, pos: Vec2) {
    litter.retain(|l| l.over() != pos.floor());
}

/// What each room of `floor` was, in the order of its rooms, for the run
/// with `seed`: what [`place`] furnishes them as.
pub fn themes(floor: &Floor, seed: u64) -> Vec<Theme> {
    Placer::new(floor, &[], seed).themes()
}

struct Placer<'a> {
    f: &'a Floor,
    rng: Rng,
    loot: Rng,
    /// The troves' streams (see [`TROVE_SALT`]): where they stand, taken
    /// when they are stood, and what they hold.
    troves: Option<Rng>,
    trove_loot: Rng,
    /// Tiles nothing more may stand on: where an enemy or a chest starts,
    /// the tiles beside a chest, the entrance, a trap's plate, and every
    /// tile a prop has taken.
    taken: Vec<bool>,
    /// Tiles something solid stands on: chests and props.
    solid: Vec<bool>,
    /// Wall faces with a torch on them, a lever, a trap's slit or the like: the open
    /// tile and the step to its wall.
    torches: HashSet<((i32, i32), (i32, i32))>,
    props: Vec<Prop>,
    litter: Vec<Litter>,
}

impl<'a> Placer<'a> {
    fn new(f: &'a Floor, torches: &[Torch], seed: u64) -> Self {
        let n = f.tiles().len();
        let mut p = Self {
            f,
            rng: Rng::for_floor(seed, f.depth, SALT),
            loot: Rng::for_floor(seed, f.depth, LOOT_SALT),
            troves: Some(Rng::for_floor(seed, f.depth, TROVE_SALT)),
            trove_loot: Rng::for_floor(seed, f.depth, TROVE_LOOT_SALT),
            taken: vec![false; n],
            solid: vec![false; n],
            torches: torches
                .iter()
                .map(|t| (t.tile, t.wall))
                .chain(crate::grid::TileGrid::fittings(f).iter().map(|f| f.face))
                .map(|((x, y), wall)| ((x as i32, y as i32), wall))
                .collect(),
            props: Vec::new(),
            litter: Vec::new(),
        };
        let entrance = p.idx(f.entrance.0 as i32, f.entrance.1 as i32);
        p.taken[entrance] = true;
        // Nor where a lever is pulled from.
        for gate in &f.gates {
            let i = p.idx(gate.lever.at.0 as i32, gate.lever.at.1 as i32);
            p.taken[i] = true;
        }
        for s in &f.spawns {
            let (x, y) = (s.x as i32, s.y as i32);
            let i = p.idx(x, y);
            p.taken[i] = true;
            if s.kind == SpawnKind::Chest {
                p.solid[i] = true;
                // Room to stand at it and for what it spills.
                for (dx, dy) in STEPS {
                    if p.in_grid(x + dx, y + dy) {
                        let beside = p.idx(x + dx, y + dy);
                        p.taken[beside] = true;
                    }
                }
            }
        }
        // A plate is kept clear, to be seen and to be stepped on.
        for trap in &f.traps {
            let i = p.idx(trap.plate.0 as i32, trap.plate.1 as i32);
            p.taken[i] = true;
        }
        // And where the rest of a pack starts, which no spawn says.
        for (x, y) in crate::combat::Combat::starts(f, seed) {
            let i = p.idx(x, y);
            p.taken[i] = true;
        }
        p
    }

    /// The index of a tile inside the grid.
    fn idx(&self, x: i32, y: i32) -> usize {
        (y as u32 * self.f.width + x as u32) as usize
    }

    fn in_grid(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.f.width && (y as u32) < self.f.height
    }

    /// Whether `(x, y)` is wall to stand or hang something against. A
    /// secret door is, like any other stretch of wall.
    fn is_wall(&self, x: i32, y: i32) -> bool {
        matches!(self.f.tile(x, y), Tile::Wall | Tile::SecretDoor)
    }

    /// The steps from `(x, y)` to the walls beside it.
    fn walls(&self, x: i32, y: i32) -> Vec<(i32, i32)> {
        STEPS
            .into_iter()
            .filter(|&(dx, dy)| self.is_wall(x + dx, y + dy))
            .collect()
    }

    /// Whether a doorway opens onto `(x, y)`. A hidden door is one, on
    /// both its sides: it may be in the wall of a room anyone walks into,
    /// and what stood before it there would stand in the way once it was
    /// found. A tile of floor left bare by a wall gives nothing away.
    fn beside_door(&self, x: i32, y: i32) -> bool {
        STEPS
            .iter()
            .any(|&(dx, dy)| self.f.tile(x + dx, y + dy).is_doorway())
    }

    /// Whether a prop may stand on `(x, y)`: plain floor that nothing has
    /// taken, not in front of a doorway, and not somewhere that would cut
    /// one walkable tile off from another.
    fn open(&self, x: i32, y: i32) -> bool {
        self.in_grid(x, y)
            && self.f.tile(x, y) == Tile::Floor
            && !self.taken[self.idx(x, y)]
            && !self.beside_door(x, y)
            && self.keeps_ways_open(x, y)
    }

    /// Whether something solid on `(x, y)` leaves every walkable tile
    /// round it still joined to the others: the open tiles round it are one
    /// unbroken run, so they still reach each other the long way.
    fn keeps_ways_open(&self, x: i32, y: i32) -> bool {
        let open = RING.map(|(dx, dy)| {
            let (nx, ny) = (x + dx, y + dy);
            let tile = self.f.tile(nx, ny);
            self.in_grid(nx, ny)
                && (tile.is_walkable() || tile.is_shut_door())
                && !self.solid[self.idx(nx, ny)]
        });
        (0..8).filter(|&i| open[i] && !open[(i + 7) % 8]).count() <= 1
    }

    /// Stands a prop of `kind` at `pos`, turned to `yaw`, taking its tile.
    fn stand(&mut self, kind: PropKind, pos: Vec2, yaw: f32) {
        let mut prop = Prop::new(kind, pos);
        prop.yaw = yaw;
        prop.shade = self.rng.range(0.78, 1.0);
        prop.loot_seed = self.loot.next_u64();
        let i = self.idx(prop.tile.0, prop.tile.1);
        self.taken[i] = true;
        self.solid[i] = true;
        self.props.push(prop);
    }

    fn any_yaw(&mut self) -> f32 {
        self.rng.range(0.0, std::f32::consts::TAU)
    }

    /// What every room was: the first thing rolled.
    fn themes(&mut self) -> Vec<Theme> {
        (0..self.f.rooms.len()).map(|i| self.theme(i)).collect()
    }

    /// What room `index` was.
    fn theme(&mut self, index: usize) -> Theme {
        let room = &self.f.rooms[index];
        // Rolled for every room, so one room's lot never shifts another's.
        let roll = self.rng.weighted(&Stratum::at(self.f.depth).def().rooms);
        if Some(index) == self.f.boss_room {
            Theme::Arena
        } else if room.secret {
            Theme::Hoard
        } else {
            [Theme::Store, Theme::Quarters, Theme::Crypt, Theme::Ruin][roll]
        }
    }

    /// Stands in `room` the props its `theme` calls for.
    fn furnish(&mut self, room: &Room, theme: Theme) {
        let area = room.w * room.h;
        const STORES: [(PropKind, f32); 3] = [
            (PropKind::Barrel, 55.0),
            (PropKind::Crate, 35.0),
            (PropKind::Urn, 10.0),
        ];
        const URNS: [(PropKind, f32); 1] = [(PropKind::Urn, 1.0)];
        match theme {
            Theme::Store => {
                let heaps = 1 + u32::from(area >= 60);
                for _ in 0..heaps {
                    let n = self.rng.int(2, 3) + u32::from(area >= 40);
                    self.heap(room, &STORES, n);
                }
                if self.rng.chance(0.3) {
                    self.shelf(room);
                }
            }
            Theme::Quarters => {
                let tables = 1 + u32::from(area >= 48);
                for _ in 0..tables {
                    self.table(room);
                }
                let shelves = self.rng.int(1, 2) + u32::from(area >= 40);
                for _ in 0..shelves {
                    self.shelf(room);
                }
                if self.rng.chance(0.5) {
                    let n = self.rng.int(1, 2);
                    self.heap(room, &STORES, n);
                }
            }
            Theme::Crypt => {
                let rows = 1 + u32::from(area >= 60);
                for _ in 0..rows {
                    let n = self.rng.int(1, 3);
                    self.heap(room, &URNS, n);
                }
                if self.rng.chance(0.25) {
                    self.heap(room, &STORES, 1);
                }
            }
            Theme::Ruin => {
                if self.rng.chance(0.5) {
                    self.heap(room, &STORES, 1);
                }
                if self.rng.chance(0.35) {
                    self.heap(room, &[(PropKind::Chair, 1.0)], 1);
                }
            }
            Theme::Hoard => {
                let n = self.rng.int(1, 2);
                self.heap(room, &STORES, n);
            }
            Theme::Arena => {
                let heaps = self.rng.int(2, 3);
                for _ in 0..heaps {
                    let n = self.rng.int(1, 3);
                    self.heap(room, &URNS, n);
                }
            }
        }
    }

    /// Stands the troves: a coffer or a reliquary here and there, each
    /// against a wall with its back to it, in a corner where there is one.
    /// What a room was says which and how likely: a coffer is hidden where
    /// people lived and kept things, a reliquary laid up among the dead.
    /// After the rest of the furnishing and from streams of their own, so
    /// nothing else on the floor stands differently for them.
    fn troves(&mut self, themes: &[Theme]) {
        let mut rng = self.troves.take().expect("the troves are stood once");
        std::mem::swap(&mut self.rng, &mut rng);
        std::mem::swap(&mut self.loot, &mut self.trove_loot);
        for (i, &theme) in themes.iter().enumerate() {
            let (kind, chance) = theme.trove();
            // Rolled for every room, so one room's lot never shifts
            // another's.
            let stands = self.rng.chance(chance);
            let corner = self.rng.chance(0.75);
            let pick = self.rng.unit();
            let out = self.rng.range(0.03, 0.07);
            if stands {
                self.trove(&self.f.rooms[i].clone(), kind, corner, pick, out);
            }
        }
        std::mem::swap(&mut self.rng, &mut rng);
        std::mem::swap(&mut self.loot, &mut self.trove_loot);
    }

    /// One trove of `kind` against a wall of `room`: in a corner if
    /// `corner` and there is one, the `pick`th of the spots to be had, its
    /// back `out` from the wall.
    fn trove(&mut self, room: &Room, kind: PropKind, corner: bool, pick: f32, out: f32) {
        let spots = self.wall_spots(room);
        let corners: Vec<(i32, i32)> = spots
            .iter()
            .copied()
            .filter(|&(x, y)| self.walls(x, y).len() >= 2)
            .collect();
        let from = if corner && !corners.is_empty() {
            &corners
        } else {
            &spots
        };
        if from.is_empty() {
            return;
        }
        let (x, y) = from[((pick * from.len() as f32) as usize).min(from.len() - 1)];
        // Its back to the first wall it stands by, clear of a torch if
        // there is a wall without one.
        let walls = self.walls(x, y);
        let wall = walls
            .iter()
            .copied()
            .find(|&w| !self.torches.contains(&((x, y), w)))
            .unwrap_or(walls[0]);
        let to_wall = Vec2::new(wall.0 as f32, wall.1 as f32);
        let facing = -to_wall;
        let pos = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) + to_wall * (0.5 - kind.radius() - out);
        self.stand(kind, pos, facing.x.atan2(-facing.y));
    }

    /// The floor's altar, if it is to have one: its back to a bare stretch
    /// of wall and open floor before it, in a room anyone can walk into,
    /// with neither the way in nor the way down nor a sub-boss in it.
    fn altar(&self, seed: u64) -> Option<Altar> {
        let f = self.f;
        if f.depth < ALTARS_FROM || f.kind == FloorKind::Boss {
            return None;
        }
        let mut rng = Rng::for_floor(seed, f.depth, ALTAR_SALT);
        if !rng.chance(ALTAR_CHANCE) {
            return None;
        }
        let kept: Vec<Option<usize>> = [f.entrance, f.stairs]
            .map(|(x, y)| f.room_index_at(x, y))
            .into_iter()
            .chain([f.sub_boss_room])
            .chain(f.gates.iter().map(|g| g.vault))
            .collect();
        // It would stop the darts that fly from a slit to its plate.
        let in_a_lane = |(x, y): (i32, i32)| {
            let between = |a: u32, b: u32, n: i32| (a.min(b)..=a.max(b)).contains(&(n as u32));
            (f.traps.iter())
                .any(|t| between(t.slit.0, t.plate.0, x) && between(t.slit.1, t.plate.1, y))
        };
        let spots: Vec<((i32, i32), (i32, i32))> = (f.rooms.iter().enumerate())
            .filter(|(i, room)| !room.secret && !kept.contains(&Some(*i)))
            .flat_map(|(_, room)| self.wall_spots(room))
            .filter(|&tile| !in_a_lane(tile))
            .filter_map(|(x, y)| {
                let &[wall] = self.walls(x, y).as_slice() else {
                    return None;
                };
                let before = (x - wall.0, y - wall.1);
                let clear = !self.torches.contains(&((x, y), wall))
                    && f.tile(before.0, before.1) == Tile::Floor
                    && !self.solid[self.idx(before.0, before.1)];
                clear.then_some(((x, y), wall))
            })
            .collect();
        if spots.is_empty() {
            return None;
        }
        let &((x, y), wall) = rng.pick(&spots);
        let to_wall = Vec2::new(wall.0 as f32, wall.1 as f32);
        Some(Altar {
            pos: Vec2::new(x as f32 + 0.5, y as f32 + 0.5) + to_wall * (0.5 - ALTAR_OUT),
            yaw: (-to_wall.x).atan2(to_wall.y),
            seed: rng.next_u64(),
            spent: false,
        })
    }

    /// The tiles of `room` against a wall where a prop may stand.
    fn wall_spots(&self, room: &Room) -> Vec<(i32, i32)> {
        tiles_of(room)
            .filter(|&(x, y)| self.open(x, y) && !self.walls(x, y).is_empty())
            .collect()
    }

    /// Up to `count` props of `kinds` (each with its weight) huddled
    /// together against a wall of `room`: the first in a corner if there
    /// is one to be had, the rest on the tiles beside those already there.
    /// Small ones sometimes share a tile.
    fn heap(&mut self, room: &Room, kinds: &[(PropKind, f32)], count: u32) {
        let spots = self.wall_spots(room);
        if spots.is_empty() {
            return;
        }
        let corners: Vec<(i32, i32)> = spots
            .iter()
            .copied()
            .filter(|&(x, y)| self.walls(x, y).len() >= 2)
            .collect();
        let mut next = if !corners.is_empty() && self.rng.chance(0.7) {
            *self.rng.pick(&corners)
        } else {
            *self.rng.pick(&spots)
        };
        let weights: Vec<f32> = kinds.iter().map(|k| k.1).collect();
        let mut heap: Vec<(i32, i32)> = Vec::new();
        let mut left = count;
        while left > 0 {
            let (x, y) = next;
            let walls = self.walls(x, y);
            let kind = kinds[self.rng.weighted(&weights)].0;
            let centre = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let snug = |rng: &mut Rng, r: f32| 0.5 - r - rng.range(0.02, 0.07);
            // Two small ones side by side along a single wall.
            let pair = left >= 2
                && walls.len() == 1
                && kind.radius() <= 0.2
                && kind.holds_loot()
                && self.rng.chance(0.45);
            if pair {
                let wall = Vec2::new(walls[0].0 as f32, walls[0].1 as f32);
                let along = wall.perp();
                let other = kinds[self.rng.weighted(&weights)].0;
                let other = if other.radius() <= 0.2 { other } else { kind };
                for (k, side) in [(kind, -1.0), (other, 1.0)] {
                    let r = k.radius();
                    let out = snug(&mut self.rng, r);
                    let aside = side * (r + self.rng.range(0.03, 0.07));
                    let yaw = self.any_yaw();
                    self.stand(k, centre + wall * out + along * aside, yaw);
                }
                left -= 2;
            } else {
                let r = kind.radius();
                let mut pos = centre;
                for w in &walls {
                    let out = snug(&mut self.rng, r);
                    pos += Vec2::new(w.0 as f32, w.1 as f32) * out;
                }
                if walls.len() == 1 {
                    let along = Vec2::new(walls[0].0 as f32, walls[0].1 as f32).perp();
                    pos += along * self.rng.range(-0.5, 0.5) * (0.45 - r);
                }
                let yaw = self.any_yaw();
                self.stand(kind, pos, yaw);
                left -= 1;
            }
            heap.push((x, y));
            // On to a tile beside the heap, still against a wall.
            let mut beside: Vec<(i32, i32)> = heap
                .iter()
                .flat_map(|&(hx, hy)| STEPS.map(|(dx, dy)| (hx + dx, hy + dy)))
                .filter(|&(nx, ny)| {
                    room.contains(nx as u32, ny as u32)
                        && self.open(nx, ny)
                        && !self.walls(nx, ny).is_empty()
                })
                .collect();
            beside.sort_unstable();
            beside.dedup();
            if beside.is_empty() {
                return;
            }
            next = *self.rng.pick(&beside);
        }
    }

    /// A bookshelf against a wall of `room`, clear of any torch.
    fn shelf(&mut self, room: &Room) {
        let mut faces: Vec<((i32, i32), (i32, i32))> = Vec::new();
        for (x, y) in tiles_of(room) {
            if !self.open(x, y) {
                continue;
            }
            for wall in self.walls(x, y) {
                if !self.torches.contains(&((x, y), wall)) {
                    faces.push(((x, y), wall));
                }
            }
        }
        if faces.is_empty() {
            return;
        }
        let ((x, y), wall) = *self.rng.pick(&faces);
        let facing = Vec2::new(-wall.0 as f32, -wall.1 as f32);
        let foot = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - facing * 0.5;
        let yaw = facing.x.atan2(-facing.y);
        self.stand(PropKind::Shelf, foot + facing * SHELF_OUT, yaw);
    }

    /// A table out in the open floor of `room`, with a chair or two drawn
    /// up to it.
    fn table(&mut self, room: &Room) {
        let spots: Vec<(i32, i32)> = tiles_of(room)
            .filter(|&(x, y)| self.open(x, y) && self.walls(x, y).is_empty())
            .collect();
        if spots.is_empty() {
            return;
        }
        let (x, y) = *self.rng.pick(&spots);
        let centre = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        // Square to the room, give or take, its long side east-west or
        // north-south.
        let turns = self.rng.below(4);
        let yaw = turns as f32 * std::f32::consts::FRAC_PI_2 + self.rng.range(-0.12, 0.12);
        self.stand(PropKind::Table, centre, yaw);
        // Chairs go at its long sides.
        let sides = if turns.is_multiple_of(2) {
            [(0, -1), (0, 1)]
        } else {
            [(1, 0), (-1, 0)]
        };
        for (dx, dy) in sides {
            if !self.rng.chance(0.65) || !self.open(x + dx, y + dy) {
                continue;
            }
            let d = Vec2::new(dx as f32, dy as f32);
            let pos = centre + d * (0.58 + self.rng.range(0.0, 0.08));
            // Facing the table, pushed askew.
            let yaw = (-d.x).atan2(d.y) + self.rng.range(-0.6, 0.6);
            self.stand(PropKind::Chair, pos, yaw);
        }
    }

    /// Scatters the litter over every open tile: webs in the top corners
    /// and under the ceiling, drifts at the foot of the walls, heaps on the
    /// floor. `themes` says what each room was.
    fn gather(&mut self, themes: &[Theme]) {
        let f = self.f;
        let stratum = Stratum::at(f.depth).def();
        for y in 0..f.height as i32 {
            for x in 0..f.width as i32 {
                let plate = f.traps.iter().any(|t| t.plate == (x as u32, y as u32));
                if f.tile(x, y) != Tile::Floor || plate {
                    continue;
                }
                let odds = f
                    .room_index_at(x as u32, y as u32)
                    .map_or(CORRIDOR, |i| themes[i].gathers())
                    .times(stratum.litter);
                let centre = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let walls = self.walls(x, y);
                let lit = |p: &Self, wall: (i32, i32)| p.torches.contains(&((x, y), wall));

                // A web in each top corner: where one wall meets the next
                // one round.
                let mut webbed = false;
                for &a in &walls {
                    let b = (-a.1, a.0);
                    if !walls.contains(&b) {
                        continue;
                    }
                    let web = self.rng.chance(odds.corner_web);
                    if web && !lit(self, a) && !lit(self, b) {
                        let corner = centre
                            + (Vec2::new(a.0 as f32, a.1 as f32)
                                + Vec2::new(b.0 as f32, b.1 as f32))
                                * 0.5;
                        let shade = self.rng.range(0.7, 1.0);
                        self.litter.push(Litter {
                            model: Model::CobwebCorner,
                            pos: corner,
                            yaw: against(a),
                            scale: 1.0,
                            shade,
                        });
                        webbed = true;
                    }
                }
                for &a in &walls {
                    let foot = centre + Vec2::new(a.0 as f32, a.1 as f32) * 0.5;
                    let web = self.rng.chance(odds.span_web);
                    if web && !webbed && !lit(self, a) {
                        let shade = self.rng.range(0.7, 1.0);
                        self.litter.push(Litter {
                            model: Model::CobwebSpan,
                            pos: foot,
                            yaw: against(a),
                            scale: 1.0,
                            shade,
                        });
                    }
                    if self.rng.chance(odds.dust) {
                        let shade = self.rng.range(0.75, 1.0);
                        self.litter.push(Litter {
                            model: Model::Dust,
                            pos: foot,
                            yaw: against(a),
                            scale: 1.0,
                            shade,
                        });
                    }
                }

                // A heap on the floor, more often by a wall, and never
                // under something that stands there or in a doorway.
                let by_wall = if walls.is_empty() { 1.0 } else { 2.5 };
                let rubble = self.rng.chance(odds.rubble * by_wall);
                let bones = self.rng.chance(odds.bones * by_wall);
                let clear = !self.taken[self.idx(x, y)]
                    && !self.beside_door(x, y)
                    && (x as u32, y as u32) != f.stairs;
                if clear && (rubble || bones) {
                    let mut pos = centre
                        + Vec2::new(self.rng.range(-0.15, 0.15), self.rng.range(-0.15, 0.15));
                    for w in &walls {
                        pos += Vec2::new(w.0 as f32, w.1 as f32) * 0.08;
                    }
                    let (yaw, scale) = (self.any_yaw(), self.rng.range(0.8, 1.2));
                    let shade = self.rng.range(0.75, 1.0);
                    self.litter.push(Litter {
                        model: if rubble { Model::Rubble } else { Model::Bones },
                        pos,
                        yaw,
                        scale,
                        shade,
                    });
                }
            }
        }
    }
}

/// The yaw that turns a model built against the wall plane z = 0 (its room
/// at z < 0) to stand against the wall one `wall` step away. For
/// [`Model::CobwebCorner`] its other wall, the plane x = 0, then lands on
/// the wall a quarter turn round: the step `(-wall.1, wall.0)`.
fn against(wall: (i32, i32)) -> f32 {
    (-wall.0 as f32).atan2(wall.1 as f32)
}

fn tiles_of(room: &Room) -> impl Iterator<Item = (i32, i32)> + use<> {
    let r = *room;
    (r.y..r.y + r.h).flat_map(move |y| (r.x..r.x + r.w).map(move |x| (x as i32, y as i32)))
}

/// Adds every piece of `litter` to `mesh`, the floor's own, each model
/// where its [`Litter::transform`] puts it.
pub fn bake(mesh: &mut MeshData, litter: &[Litter]) {
    let mut built: HashMap<Model, MeshData> = HashMap::new();
    for piece in litter {
        let model = built
            .entry(piece.model)
            .or_insert_with(|| models::build(piece.model));
        let at = piece.transform();
        let turn = Mat4::from_rotation_y(-piece.yaw);
        let base = mesh.vertices.len() as u32;
        mesh.vertices.extend(model.vertices.iter().map(|v| {
            let mut v = *v;
            v.position = at.transform_point3(Vec3::from(v.position)).to_array();
            v.normal = turn.transform_vector3(Vec3::from(v.normal)).to_array();
            v.tint = (Vec3::from(v.tint) * piece.shade).to_array();
            v
        }));
        mesh.indices.extend(model.indices.iter().map(|i| base + i));
    }
}

/// Props further than this from the camera are not drawn: the fog has
/// swallowed them.
const DRAW_DISTANCE: f32 = FOG_END + 1.0;

/// Adds the props near `camera` (a point on the ground) to `scene`: each
/// one standing, or its debris where it was smashed.
pub fn draw(scene: &mut Scene, models: &ModelSet, props: &[Prop], camera: Vec2) {
    for prop in props {
        if prop.pos.distance(camera) > DRAW_DISTANCE {
            continue;
        }
        scene.draw(
            models.id(prop.model()),
            prop.transform(),
            Vec3::splat(prop.shade),
        );
    }
}

/// An altar's light: a low fire's, redder and weaker than a torch's, a pool
/// some two tiles across. Linear RGB, how strong, where it fades to
/// nothing, and how far out from its wall and how high it sits.
const ALTAR_LIGHT: Vec3 = Vec3::new(1.0, 0.46, 0.2);
const ALTAR_INTENSITY: f32 = 2.6;
const ALTAR_LIT: f32 = 4.4;
const ALTAR_LIGHT_OUT: f32 = 0.12;
const ALTAR_LIGHT_HEIGHT: f32 = 0.78;
/// How bright its coals glow, how big they lie in its bowl against a
/// brazier's, and its fire against a torch's.
const ALTAR_GLOW: Vec3 = Vec3::new(1.1, 0.85, 0.75);
const ALTAR_COALS: f32 = 0.62;
const ALTAR_FLAME: f32 = 0.65;

/// Adds the altars near `eye` to `scene`: burning low, or cold and dark once
/// spent. `brightness` (0 to 1) scales their light, for fades.
pub fn draw_altars(
    scene: &mut Scene,
    models: &ModelSet,
    altars: &[Altar],
    eye: Vec3,
    time: f32,
    brightness: f32,
) {
    for altar in altars {
        if altar.pos.distance(Vec2::new(eye.x, eye.z)) > DRAW_DISTANCE {
            continue;
        }
        let at = actors::standing(altar.pos, altar.yaw);
        scene.draw(models.id(Model::Altar), at, Vec3::ONE);
        if altar.spent {
            continue;
        }
        let flicker = crate::town_art::brazier_flicker(altar.pos, time) * brightness;
        let fire = at.transform_point3(models::ALTAR_FIRE);
        // The brazier's coals, let down into the bowl.
        let coals = at
            * Mat4::from_translation(models::ALTAR_FIRE)
            * Mat4::from_scale(Vec3::splat(ALTAR_COALS))
            * Mat4::from_translation(-models::BRAZIER_FIRE);
        scene.draw_glow(models.id(Model::Embers), coals, ALTAR_GLOW * flicker);
        let flame = Flame {
            foot: fire,
            up: Vec3::Y,
            size: ALTAR_FLAME,
            phase: altar.pos.x + altar.pos.y,
        };
        flame.draw(scene, models, Seen::From(eye), time, flicker);
        let facing = at.transform_vector3(Vec3::NEG_Z);
        scene.wall_light(
            Vec3::new(fire.x, ALTAR_LIGHT_HEIGHT, fire.z) + facing * ALTAR_LIGHT_OUT,
            ALTAR_LIGHT * ALTAR_INTENSITY * flicker,
            ALTAR_LIT,
            facing,
        );
    }
}

/// `floor` as text with what stands on it drawn over its tiles, for
/// `--map`: spawns as [`Floor::to_ascii_with_spawns`] draws them, then `o`
/// barrel, `x` crate, `u` urn, `T` table, `h` chair, `H` bookshelf, `$`
/// coffer, `%` reliquary, `A` altar.
pub fn map_text(floor: &Floor, props: &[Prop], altars: &[Altar]) -> String {
    let mut grid: Vec<Vec<char>> = floor
        .to_ascii_with_spawns()
        .lines()
        .map(|l| l.chars().collect())
        .collect();
    let props = props.iter().map(|p| (p.tile, p.kind.to_char()));
    let altars = altars.iter().map(|a| (crate::combat::tile_of(a.pos), 'A'));
    for ((x, y), glyph) in props.chain(altars) {
        if let Some(c) = usize::try_from(y)
            .ok()
            .and_then(|y| grid.get_mut(y))
            .and_then(|row| usize::try_from(x).ok().and_then(|x| row.get_mut(x)))
        {
            *c = glyph;
        }
    }
    let mut out = String::new();
    for row in grid {
        out.extend(row);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use dungeon::GenParams;

    use super::*;
    use crate::{collision, torches};

    /// A floor of the run with `seed` at `depth`, its torches and its
    /// furnishing.
    fn furnished(seed: u64, depth: u32) -> (Floor, Vec<Torch>, Decor) {
        let floor = dungeon::generate(
            seed,
            &GenParams {
                depth,
                ..GenParams::default()
            },
        );
        let torches = torches::place(&floor, seed);
        let decor = place(&floor, &torches, seed);
        (floor, torches, decor)
    }

    /// Every floor the tests look over: a spread of seeds, on an ordinary
    /// floor, a sub-boss floor and a boss floor.
    fn floors() -> impl Iterator<Item = (Floor, Vec<Torch>, Decor)> {
        (1..=12u64).flat_map(|seed| [1, 2, 5].map(|depth| furnished(seed, depth)))
    }

    /// How many tiles can be walked to from the entrance (through secret
    /// doors, gates and barred doors too), with `blocked` tiles shut.
    fn reachable(floor: &Floor, blocked: &HashSet<(i32, i32)>) -> usize {
        let start = (floor.entrance.0 as i32, floor.entrance.1 as i32);
        let mut seen = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in STEPS {
                let n = (x + dx, y + dy);
                let tile = floor.tile(n.0, n.1);
                let passable = tile.is_walkable() || tile.is_doorway();
                if passable && !blocked.contains(&n) && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        seen.len()
    }

    fn chest_tiles(floor: &Floor) -> HashSet<(i32, i32)> {
        floor
            .spawns_of(SpawnKind::Chest)
            .map(|s| (s.x as i32, s.y as i32))
            .collect()
    }

    #[test]
    fn nothing_is_furnished_where_a_pack_starts() {
        let mut packed = 0;
        for seed in 0..40 {
            let floor = dungeon::generate(seed, &dungeon::GenParams::default());
            let decor = place(&floor, &crate::torches::place(&floor, seed), seed);
            let mut combat = crate::combat::Combat::new();
            combat.populate(&floor, seed);
            for e in &combat.enemies {
                packed += u32::from(e.kind.def().pack.is_some());
                for prop in &decor.props {
                    let clear = e.stats.radius + prop.radius();
                    assert!(
                        prop.pos.distance(e.pos) >= clear,
                        "seed {seed}: {:?}",
                        e.kind
                    );
                }
            }
        }
        assert!(packed > 50, "{packed}");
    }

    #[test]
    fn a_floor_is_furnished_the_same_way_every_time() {
        let (_, _, a) = furnished(7, 3);
        let (_, _, b) = furnished(7, 3);
        assert_eq!(a, b);
        let (_, _, other) = furnished(8, 3);
        assert_ne!(a.props, other.props);
        // Every prop has its own loot roll waiting.
        let seeds: HashSet<u64> = a.props.iter().map(|p| p.loot_seed).collect();
        assert_eq!(seeds.len(), a.props.len());
    }

    #[test]
    fn props_stand_in_rooms_clear_of_everything_that_was_there_first() {
        for (floor, _, decor) in floors() {
            let at = format!("seed-floor depth {}", floor.depth);
            let chests = chest_tiles(&floor);
            for prop in &decor.props {
                let (x, y) = prop.tile;
                assert!(prop.stands() && prop.blows_left == prop.kind.blows());
                assert!((0.75..=1.0).contains(&prop.shade));
                assert_eq!(floor.tile(x, y), Tile::Floor, "{at}: {prop:?}");
                assert!(
                    floor.room_at(x as u32, y as u32).is_some(),
                    "{at}: {prop:?} stands in a corridor"
                );
                assert_ne!((x as u32, y as u32), floor.entrance, "{at}");
                assert!(
                    floor.spawn_at(x as u32, y as u32).is_none(),
                    "{at}: {prop:?} stands where something starts"
                );
                for (dx, dy) in STEPS {
                    let n = (x + dx, y + dy);
                    assert_ne!(floor.tile(n.0, n.1), Tile::Door, "{at}: {prop:?} at a door");
                    assert!(!chests.contains(&n), "{at}: {prop:?} crowds a chest");
                }
                // Its body is on its own tile's side of every wall: the
                // bookshelf with its back to one, the rest clear of them.
                if prop.kind == PropKind::Shelf {
                    let origin = prop.transform().transform_point3(Vec3::ZERO);
                    let on_x = (origin.x - origin.x.round()).abs() < 1e-4;
                    let on_z = (origin.z - origin.z.round()).abs() < 1e-4;
                    assert!(on_x || on_z, "{at}: a shelf away from its wall");
                } else {
                    assert!(
                        !collision::overlaps_wall(&floor, prop.pos, prop.radius()),
                        "{at}: {prop:?} is in a wall"
                    );
                }
            }
            // No two stand in each other.
            for (i, a) in decor.props.iter().enumerate() {
                for b in &decor.props[i + 1..] {
                    assert!(
                        a.pos.distance(b.pos) >= a.radius() + b.radius() - 1e-3,
                        "{at}: {a:?} and {b:?} overlap"
                    );
                }
            }
        }
    }

    #[test]
    fn props_cut_no_walkable_tile_off() {
        for (floor, _, decor) in floors() {
            let chests = chest_tiles(&floor);
            let before = reachable(&floor, &chests);
            let mut shut = chests.clone();
            shut.extend(decor.props.iter().map(|p| p.tile));
            let taken = shut.len() - chests.len();
            assert_eq!(
                reachable(&floor, &shut),
                before - taken,
                "depth {}: a prop shuts something in",
                floor.depth
            );
        }
    }

    /// Every altar on a spread of floors, and its floor.
    fn altars() -> impl Iterator<Item = (Floor, Altar)> {
        (1..=40u64)
            .flat_map(|seed| [2, 3, 6, 8, 11, 13, 17].map(|depth| furnished(seed, depth)))
            .filter_map(|(floor, _, decor)| Some((floor, *decor.altars.first()?)))
    }

    #[test]
    fn some_floors_have_one_altar_and_none_before_the_second_or_with_a_boss() {
        let (mut stood, mut floors) = (0, 0);
        for seed in 0..60u64 {
            for depth in 1..=20 {
                let (floor, _, decor) = furnished(seed, depth);
                if depth == 1 || floor.kind == FloorKind::Boss {
                    assert!(decor.altars.is_empty(), "seed {seed} depth {depth}");
                    continue;
                }
                assert!(decor.altars.len() <= 1);
                floors += 1;
                stood += decor.altars.len();
            }
        }
        let share = stood as f32 / floors as f32;
        println!("{stood} of {floors} floors have an altar: {share:.3}");
        assert!((0.41..=0.49).contains(&share), "{share}");
    }

    #[test]
    fn an_altar_leaves_everything_else_on_its_floor_as_it_was() {
        let mut stood = 0;
        for seed in 1..=60u64 {
            for depth in [1, 2, 3, 5, 7, 8, 12, 16] {
                let (floor, torches, with) = furnished(seed, depth);
                // As `place` furnishes, stopping short of the altar.
                let mut p = Placer::new(&floor, &torches, seed);
                let themes = p.themes();
                for (i, &theme) in themes.iter().enumerate() {
                    p.furnish(&floor.rooms[i], theme);
                }
                p.troves(&themes);
                p.gather(&themes);
                assert_eq!(with.props, p.props, "seed {seed} depth {depth}");
                // But for what lay where it stands.
                if let Some(altar) = with.altars.first() {
                    stood += 1;
                    p.litter.retain(|l| l.over() != altar.pos.floor());
                }
                assert_eq!(with.litter, p.litter, "seed {seed} depth {depth}");
            }
        }
        assert!(stood > 100, "{stood}");
    }

    #[test]
    fn an_altar_stands_where_anyone_can_walk_up_to_it_and_in_nobodys_way() {
        let mut stood = 0;
        for seed in 1..=60u64 {
            for depth in [2, 3, 4, 6, 8, 11, 13, 17] {
                let (floor, torches, decor) = furnished(seed, depth);
                let Some(altar) = decor.altars.first() else {
                    continue;
                };
                stood += 1;
                let at = format!("seed {seed} depth {depth}: {altar:?}");
                let (x, y) = crate::combat::tile_of(altar.pos);
                assert_eq!(floor.tile(x, y), Tile::Floor, "{at}");
                let room = floor.room_index_at(x as u32, y as u32);
                assert!(room.is_some_and(|i| !floor.rooms[i].secret), "{at}");
                for (x, y) in [floor.entrance, floor.stairs] {
                    assert_ne!(room, floor.room_index_at(x, y), "{at}");
                }
                assert_ne!(room, floor.sub_boss_room, "{at}");
                assert!(floor.gates.iter().all(|g| g.vault != room), "{at}");
                // Its back to a wall with nothing on it, open floor before it.
                let (s, c) = altar.yaw.sin_cos();
                let facing = (s.round() as i32, -c.round() as i32);
                let wall = (-facing.0, -facing.1);
                let behind = floor.tile(x + wall.0, y + wall.1);
                assert!(matches!(behind, Tile::Wall), "{at}");
                let front = (x + facing.0, y + facing.1);
                assert_eq!(floor.tile(front.0, front.1), Tile::Floor, "{at}");
                let me = (x as u32, y as u32);
                assert!(torches.iter().all(|t| (t.tile, t.wall) != (me, wall)));
                // Clear of all there is to use, and of whatever starts there.
                let chests = chest_tiles(&floor);
                for (dx, dy) in STEPS {
                    let n = (x + dx, y + dy);
                    assert!(!floor.tile(n.0, n.1).is_doorway(), "{at}");
                    assert!(!chests.contains(&n), "{at}");
                }
                assert!(floor.gates.iter().all(|g| g.lever.at != me), "{at}");
                assert!(floor.barred.iter().all(|b| b.from != me), "{at}");
                assert!(floor.traps.iter().all(|t| t.plate != me), "{at}");
                let starts = crate::combat::Combat::starts(&floor, seed);
                assert!(!starts.contains(&(x, y)), "{at}");
                assert!(decor.props.iter().all(|p| p.tile != (x, y)), "{at}");
                assert!(decor.litter.iter().all(|l| l.over() != altar.pos.floor()));
                // Nor between a trap's slit and its plate.
                for t in &floor.traps {
                    let mut lane = (t.slit.0 as i32, t.slit.1 as i32);
                    while lane != (t.plate.0 as i32, t.plate.1 as i32) {
                        lane = (lane.0 + t.dir.0, lane.1 + t.dir.1);
                        assert_ne!(lane, (x, y), "{at}");
                    }
                }
                // And it cuts nothing off, with all else that is solid.
                let mut shut = chests;
                shut.extend(decor.props.iter().map(|p| p.tile));
                let before = reachable(&floor, &shut);
                shut.insert((x, y));
                assert_eq!(reachable(&floor, &shut), before - 1, "{at}");
            }
        }
        assert!(stood > 100, "{stood}");
    }

    #[test]
    fn nothing_hangs_or_leans_over_a_torch() {
        for (floor, torches, decor) in floors() {
            let at = format!("depth {}", floor.depth);
            for torch in &torches {
                let mount = torch.mount();
                for piece in &decor.litter {
                    let d = piece.pos.distance(mount);
                    match piece.model {
                        Model::CobwebSpan => assert!(d > 0.1, "{at}: a web over a torch"),
                        // A corner web is half a tile along from the middle
                        // of each of its two walls.
                        Model::CobwebCorner => {
                            let own_tile = (piece.pos - mount).abs().max_element() < 0.51;
                            assert!(!(own_tile && d < 0.51), "{at}: a web over a torch");
                        }
                        _ => {}
                    }
                }
                for prop in decor.props.iter().filter(|p| p.kind == PropKind::Shelf) {
                    let origin = prop.transform().transform_point3(Vec3::ZERO);
                    let foot = Vec2::new(origin.x, origin.z);
                    assert!(foot.distance(mount) > 0.1, "{at}: a shelf under a torch");
                }
            }
        }
    }

    #[test]
    fn litter_lies_on_open_floor_and_webs_hang_on_walls() {
        for (floor, _, decor) in floors() {
            let at = format!("depth {}", floor.depth);
            for piece in &decor.litter {
                assert!((0.65..=1.0).contains(&piece.shade));
                let p = piece.pos;
                match piece.model {
                    Model::Rubble | Model::Bones => {
                        let tile = (p.x.floor() as i32, p.y.floor() as i32);
                        assert_eq!(floor.tile(tile.0, tile.1), Tile::Floor, "{at}");
                        assert!(
                            !collision::overlaps_wall(&floor, p, 0.2),
                            "{at}: a heap in a wall at {p}"
                        );
                        assert!((0.8..=1.2).contains(&piece.scale));
                    }
                    Model::CobwebCorner | Model::CobwebSpan | Model::Dust => {
                        assert_eq!(piece.scale, 1.0);
                        // The model's room side (its -Z) is open floor and
                        // its wall side is wall.
                        let (s, c) = piece.yaw.sin_cos();
                        let room = Vec2::new(s, -c);
                        let inside = p
                            + room * 0.25
                            + if piece.model == Model::CobwebCorner {
                                // Its other wall is on its left; the room
                                // is to the right.
                                Vec2::new(c, s) * 0.25
                            } else {
                                Vec2::ZERO
                            };
                        let outside = p - room * 0.25
                            + if piece.model == Model::CobwebCorner {
                                Vec2::new(c, s) * 0.25
                            } else {
                                Vec2::ZERO
                            };
                        let tile = |v: Vec2| floor.tile(v.x.floor() as i32, v.y.floor() as i32);
                        assert_eq!(tile(inside), Tile::Floor, "{at}: {piece:?}");
                        assert!(
                            matches!(tile(outside), Tile::Wall | Tile::SecretDoor),
                            "{at}: {piece:?} hangs on no wall"
                        );
                    }
                    other => panic!("{at}: {other:?} is not litter"),
                }
            }
        }
    }

    #[test]
    fn a_corner_web_has_a_wall_on_both_its_sides() {
        for (floor, _, decor) in floors() {
            for piece in decor
                .litter
                .iter()
                .filter(|l| l.model == Model::CobwebCorner)
            {
                let (s, c) = piece.yaw.sin_cos();
                // Model +Z (its first wall) and model -X (its second), in
                // the world.
                let first = Vec2::new(-s, c);
                let second = Vec2::new(-c, -s);
                let room = piece.pos - (first + second) * 0.25;
                for wall in [first, second] {
                    let p = room + wall * 0.5;
                    assert!(
                        matches!(
                            floor.tile(p.x.floor() as i32, p.y.floor() as i32),
                            Tile::Wall | Tile::SecretDoor
                        ),
                        "depth {}: {piece:?} misses a wall",
                        floor.depth
                    );
                }
            }
        }
    }

    #[test]
    fn floors_are_furnished_richly_but_not_choked() {
        let mut containers = Vec::new();
        let mut kinds: HashSet<PropKind> = HashSet::new();
        let mut models: HashSet<Model> = HashSet::new();
        for (floor, _, decor) in floors() {
            let holds = decor.props.iter().filter(|p| p.kind.is_breakable()).count();
            containers.push(holds);
            kinds.extend(decor.props.iter().map(|p| p.kind));
            models.extend(decor.litter.iter().map(|l| l.model));
            // Most rooms have something in them or on their walls.
            let furnished = floor
                .rooms
                .iter()
                .filter(|room| {
                    let inside = |p: Vec2| {
                        let (x, y) = ((p.x - 0.01).floor(), (p.y - 0.01).floor());
                        room.contains(x.max(0.0) as u32, y.max(0.0) as u32)
                            || room.contains(p.x as u32, p.y as u32)
                    };
                    decor.props.iter().any(|p| inside(p.pos))
                        || decor.litter.iter().any(|l| inside(l.pos))
                })
                .count();
            assert!(
                furnished * 10 >= floor.rooms.len() * 9,
                "depth {}: only {furnished} of {} rooms have anything in them",
                floor.depth,
                floor.rooms.len()
            );
            // Corridors gather their share.
            let in_corridors = decor
                .litter
                .iter()
                .filter(|l| {
                    let (s, c) = l.yaw.sin_cos();
                    let p = l.pos + Vec2::new(s, -c) * 0.25;
                    floor.room_at(p.x as u32, p.y as u32).is_none()
                })
                .count();
            assert!(in_corridors >= 10, "depth {}: bare corridors", floor.depth);
            assert!(decor.litter.len() >= 80 && decor.litter.len() <= 700);
        }
        let mean = containers.iter().sum::<usize>() as f32 / containers.len() as f32;
        // What `loot` sizes a breakable's odds by.
        assert!((40.0..=60.0).contains(&mean), "{mean} containers a floor");
        assert!(containers.iter().all(|&n| (20..=90).contains(&n)));
        assert_eq!(kinds.len(), PropKind::ALL.len(), "{kinds:?}");
        assert_eq!(models.len(), 5, "{models:?}");
    }

    #[test]
    fn a_floor_holds_a_trove_or_two() {
        let (mut coffers, mut reliquaries, mut seen) = (0usize, 0usize, 0usize);
        for (floor, _, decor) in floors() {
            let count = |kind| decor.props.iter().filter(|p| p.kind == kind).count();
            coffers += count(PropKind::Coffer);
            reliquaries += count(PropKind::Reliquary);
            seen += 1;
            for p in &decor.props {
                let Some(Source::Trove(_)) = p.kind.holds() else {
                    continue;
                };
                // Against a wall, its back to it, in a room.
                let (x, y) = p.tile;
                assert!(floor.room_at(x as u32, y as u32).is_some());
                let (s, c) = p.yaw.sin_cos();
                let behind = p.pos - Vec2::new(s, -c) * 0.5;
                assert!(
                    matches!(
                        floor.tile(behind.x.floor() as i32, behind.y.floor() as i32),
                        Tile::Wall | Tile::SecretDoor
                    ),
                    "depth {}: a {:?} at {:?} stands out in the room",
                    floor.depth,
                    p.kind,
                    p.pos
                );
                // Each has a seed of its own to roll what it holds from.
                assert!(
                    decor
                        .props
                        .iter()
                        .filter(|q| q.loot_seed == p.loot_seed)
                        .count()
                        == 1
                );
            }
        }
        let per = |n: usize| n as f32 / seen as f32;
        // Few enough to be a find, enough that most floors have one.
        assert!(
            (0.8..=2.0).contains(&per(coffers)),
            "{} coffers",
            per(coffers)
        );
        assert!(
            (0.2..=0.8).contains(&per(reliquaries)),
            "{} reliquaries",
            per(reliquaries)
        );
    }

    #[test]
    fn a_secret_door_keeps_the_way_through_it_clear() {
        // On both sides: in the room or passage it is found from, and
        // behind it.
        let (mut doors, mut in_rooms) = (0, 0);
        for (floor, _, decor) in floors() {
            for (x, y) in floor.secret_doors() {
                doors += 1;
                for (dx, dy) in STEPS {
                    let n = (x as i32 + dx, y as i32 + dy);
                    if floor.tile(n.0, n.1).is_walkable() {
                        in_rooms += u32::from(floor.room_at(n.0 as u32, n.1 as u32).is_some());
                        assert!(decor.props.iter().all(|p| p.tile != n));
                    }
                }
            }
        }
        assert!(doors > 40 && in_rooms > 10, "{doors} {in_rooms}");
    }

    #[test]
    fn a_prop_takes_its_blows_then_lies_smashed() {
        for kind in PropKind::ALL {
            let mut prop = Prop::new(kind, Vec2::new(3.5, 2.5));
            assert_eq!(prop.tile, (3, 2));
            assert_eq!(prop.model(), kind.model());
            // All but the last blow leave it standing.
            for _ in 1..kind.blows() {
                assert!(!prop.strike(1));
                assert!(prop.stands());
            }
            assert!(prop.strike(1));
            assert!(!prop.stands());
            assert_eq!(prop.model(), kind.debris());
            // There is nothing left to break.
            assert!(!prop.strike(1));
            // A heavy blow does for anything at once.
            let mut prop = Prop::new(kind, Vec2::ZERO);
            assert!(prop.strike(2));
            assert_eq!(
                kind.debris(),
                match kind.stuff() {
                    Stuff::Wood => Model::Planks,
                    Stuff::Clay => Model::Shards,
                }
            );
        }
        assert!(PropKind::Barrel.holds_loot() && !PropKind::Table.holds_loot());
    }

    #[test]
    fn a_shelf_stands_with_its_back_on_its_wall_and_its_debris_where_it_stood() {
        // Against the north wall of tile (4, 2), facing south into the room.
        let facing = Vec2::Y;
        let foot = Vec2::new(4.5, 2.0);
        let mut shelf = Prop::new(PropKind::Shelf, foot + facing * SHELF_OUT);
        shelf.yaw = facing.x.atan2(-facing.y);
        assert_eq!(shelf.tile, (4, 2));
        let at = shelf.transform();
        // The model's wall plane (z = 0) is on the wall; its front (-Z)
        // looks into the room.
        let back = at.transform_point3(Vec3::ZERO);
        assert!((Vec2::new(back.x, back.z) - foot).length() < 1e-5);
        let front = at.transform_point3(Vec3::new(0.0, 0.0, -0.2));
        assert!((front.z - 2.2).abs() < 1e-5 && (front.x - 4.5).abs() < 1e-5);
        shelf.strike(2);
        let heap = shelf.transform().transform_point3(Vec3::ZERO);
        assert!((Vec2::new(heap.x, heap.z) - shelf.pos).length() < 1e-5);
    }

    #[test]
    fn litter_is_baked_into_the_mesh_where_it_lies() {
        let (floor, _, decor) = furnished(3, 1);
        let mut mesh = MeshData::default();
        bake(&mut mesh, &decor.litter);
        let expected: usize = decor
            .litter
            .iter()
            .map(|l| models::build(l.model).vertices.len())
            .sum();
        assert_eq!(mesh.vertices.len(), expected);
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(mesh.indices.iter().all(|&i| (i as usize) < expected));
        for v in &mesh.vertices {
            let p = Vec3::from(v.position);
            assert!(p.is_finite());
            assert!(p.y >= 0.0 && p.y <= crate::floor_mesh::WALL_HEIGHT + 1e-3);
            assert!(p.x >= 0.0 && p.x <= floor.width as f32);
            assert!(p.z >= 0.0 && p.z <= floor.height as f32);
            assert!((Vec3::from(v.normal).length() - 1.0).abs() < 1e-3);
        }
        // One piece on its own: turned and set down where it says.
        let piece = Litter {
            model: Model::Dust,
            pos: Vec2::new(6.5, 3.0),
            yaw: against((0, -1)),
            scale: 1.0,
            shade: 0.5,
        };
        let mut one = MeshData::default();
        bake(&mut one, &[piece]);
        let own = models::build(Model::Dust);
        // Built against z = 0 with the room at -Z; hung on a north wall,
        // the room is to the south (+Z in the world).
        for (v, m) in one.vertices.iter().zip(&own.vertices) {
            assert!(v.position[2] >= 3.0 - 1e-4, "{:?}", v.position);
            assert!((v.tint[0] - m.tint[0] * 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn the_map_text_shows_what_stands_where() {
        let (floor, _, decor) = furnished(1, 1);
        let text = map_text(&floor, &decor.props, &[]);
        let rows: Vec<&str> = text.lines().collect();
        assert_eq!(rows.len(), floor.height as usize);
        for prop in &decor.props {
            let c = rows[prop.tile.1 as usize]
                .chars()
                .nth(prop.tile.0 as usize)
                .expect("inside the floor");
            // Two that share a tile show as the later one.
            assert!(PropKind::ALL.iter().any(|k| k.to_char() == c), "{c:?}");
        }
        assert_eq!(map_text(&floor, &[], &[]), floor.to_ascii_with_spawns());
        let (floor, altar) = altars().next().expect("some floor has an altar");
        let (x, y) = crate::combat::tile_of(altar.pos);
        let text = map_text(&floor, &[], &[altar]);
        let row = text.lines().nth(y as usize).unwrap();
        assert_eq!(row.chars().nth(x as usize), Some('A'));
        assert_eq!(text.matches('A').count(), 1);
    }
}
