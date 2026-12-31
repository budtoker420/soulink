//! Procedural textures, generated at startup.
//!
//! They are painted rather than pixelled (see `docs/ART.md`): shapes built
//! from multi-octave noise, with the shading painted in (dark recessed
//! joints, lighter worn edges, grime and damp, slow drifts of hue between
//! the palette anchors). The renderer samples them with bilinear filtering
//! and blended mips. Every layer is deterministic.
//!
//! There are three kinds of layer, each with its own files:
//! - [`world`] and [`strata`]: the dungeon's surfaces. Walls and
//!   floors repeat once per tile, so these tile seamlessly in both
//!   directions.
//! - [`materials`]: finishes shared by models, which project them at a
//!   fixed texel density, so these tile too.
//! - skins ([`skeleton`], [`mod@rat`], [`ghoul`], [`bloat`], [`imp`], [`brute`], [`lord`]) and [`gear`]:
//!   one picture per creature (and one for props, weapons and loot), cut
//!   into patches that the model lays over its parts. These need not tile.
//!
//! Generators work in texture units, not pixels: a texture is [`S`] (128)
//! units across however many pixels it has, so a generator reads the same
//! at any [`SIZE`]. Use [`paint`], which hands over each pixel's position
//! in units.

use std::{
    f32::consts::TAU,
    sync::atomic::{AtomicUsize, Ordering},
};

use engine::Image;

pub mod arsenal;
pub mod bloat;
pub mod bone_abbot;
pub mod broodmother;
pub mod brute;
pub mod cave_troll;
pub mod cinder_drake;
pub mod clutter;
pub mod fire;
pub mod gaoler;
pub mod gear;
pub mod ghoul;
pub mod grub;
pub mod imp;
pub mod lord;
pub mod makes;
mod materials;
pub mod mimic;
pub mod mourner;
pub mod panels;
pub mod props;
pub mod rat;
pub mod regalia;
mod roots;
pub mod skeleton;
pub mod slag_golem;
pub mod spider;
mod strata;
pub mod tomb_guardian;
pub mod town;
pub mod townscape;
pub mod wardrobe;
pub mod wight;
mod world;

pub use self::{
    arsenal::arsenal,
    bloat::bloat_skin,
    bone_abbot::bone_abbot_skin,
    broodmother::broodmother_skin,
    brute::brute_skin,
    cave_troll::cave_troll_skin,
    cinder_drake::cinder_drake_skin,
    clutter::clutter,
    fire::fire,
    gaoler::gaoler_skin,
    gear::gear,
    ghoul::ghoul_skin,
    grub::grub_skin,
    imp::imp_skin,
    lord::lord_skin,
    materials::{bone, cloth, flesh, iron, leather, plain, steel, wood},
    mimic::mimic_skin,
    mourner::mourner_skin,
    props::props,
    rat::rat_skin,
    regalia::regalia,
    roots::roots,
    skeleton::skeleton_skin,
    slag_golem::slag_golem_skin,
    spider::spider_skin,
    strata::{
        boards, boards_2, boards_3, cave_ceiling, cave_floor, cave_floor_2, cave_floor_3,
        cave_wall, cave_wall_2, cave_wall_3, crypt_ceiling, crypt_floor, crypt_floor_2,
        crypt_floor_3, crypt_wall, crypt_wall_2, crypt_wall_3, deep_ceiling, deep_floor,
        deep_floor_2, deep_floor_3, deep_wall, deep_wall_2, deep_wall_3,
    },
    tomb_guardian::tomb_guardian_skin,
    town::town,
    townscape::{crown, earth, gate, plaster, shingles, thatch, window_pane},
    wardrobe::wardrobe,
    wight::wight_skin,
    world::{
        ceiling, cobbles, cobbles_2, cobbles_3, cobbles_mossy, cobbles_mossy_2, cobbles_mossy_3,
        cobbles_overgrown, cobbles_overgrown_2, cobbles_overgrown_3, flagstone_floor,
        flagstone_floor_2, flagstone_floor_3, house_stone, rampart_stone, stairs_down, stone_wall,
        stone_wall_2, stone_wall_3, timber_beam, wooden_door,
    },
};

/// Texture size in pixels (square). One world texture spans one tile.
pub const SIZE: u32 = 256;

/// How many texture units a texture is across, whatever its [`SIZE`]: all
/// the texture maths (noise periods, joint widths, block layouts) is in
/// these units, and wraps every `S` of them.
const S: f32 = 128.0;

/// Texture units per pixel.
const UNIT: f32 = S / SIZE as f32;

/// A rectangle of a patched layer (a skin, or the gear sheet), in texture
/// units with (0, 0) the picture's top left corner: where the painter put
/// the picture of one part, and so where the model finds it. Each skin
/// keeps its rectangles as constants beside its painter, and the model uses
/// the same constants, so the two cannot drift apart.
///
/// Leave a gutter of a couple of units between patches, painted like their
/// edges: smoothing and mip levels blend a little across the border.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

// Until the first skin is painted, nothing uses these.
#[allow(dead_code)]
impl Rect {
    /// The rectangle from (`x0`, `y0`), its top left, to (`x1`, `y1`).
    pub const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect { x0, y0, x1, y1 }
    }

    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }

    /// Where the point (`x`, `y`) in texture units falls in the rectangle,
    /// as fractions (0, 0) top left to (1, 1) bottom right; `None` outside
    /// it. For painters: `if let Some((s, t)) = CHEST.inside(x, y) { .. }`.
    pub fn inside(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let s = (x - self.x0) / self.width();
        let t = (y - self.y0) / self.height();
        ((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t)).then_some((s, t))
    }

    /// Texture coordinates (0..1 across the whole texture) of the point
    /// the fractions (`s`, `t`) across and down the rectangle, clamped to
    /// it and kept half a pixel inside so a neighbouring patch never shows.
    pub fn uv(&self, s: f32, t: f32) -> [f32; 2] {
        let inset = 0.5 * UNIT;
        [
            lerp(self.x0 + inset, self.x1 - inset, s.clamp(0.0, 1.0)) / S,
            lerp(self.y0 + inset, self.y1 - inset, t.clamp(0.0, 1.0)) / S,
        ]
    }
}

/// A texture painted by `colour`, which is given each pixel's position in
/// texture units (0..[`S`] both ways, x right and y down) and returns its
/// sRGB colour.
fn paint(colour: impl Fn(f32, f32) -> [f32; 3]) -> Image {
    Image::from_fn(SIZE, SIZE, |px, py| {
        pixel(colour(px as f32 * UNIT, py as f32 * UNIT))
    })
}

/// Texture array layers, in the order [`all`] returns them.
pub mod layer {
    pub const WALL: u32 = 0;
    pub const FLOOR: u32 = 1;
    pub const CEILING: u32 = 2;
    pub const DOOR: u32 = 3;
    pub const STAIRS: u32 = 4;
    /// Old tan bone with stains, pores and hairline cracks: skeletons,
    /// skulls, teeth.
    pub const BONE: u32 = 5;
    /// Pale mottled skin with veins, near grey so a tint sets the colour.
    // The creatures wear skins now; the finish stays for whatever needs it.
    #[allow(dead_code)]
    pub const FLESH: u32 = 6;
    /// Dark hammered iron with rust: armour, bands, spikes.
    pub const IRON: u32 = 7;
    /// Coarse woven cloth with folds and wear, near grey for tinting.
    pub const CLOTH: u32 = 8;
    /// Horizontal weathered planks: chests, clubs, hafts.
    pub const WOOD: u32 = 9;
    /// Grey steel with a soft brushed sheen: blades, crowns (tinted gold),
    /// locks.
    pub const STEEL: u32 = 10;
    /// Dark worn leather: grips, straps, boots.
    pub const LEATHER: u32 = 11;
    /// Near-white and almost flat: eyes, mouths, anything that is all tint.
    pub const PLAIN: u32 = 12;
    /// The skeleton's skin: one picture cut into patches for its parts.
    #[allow(dead_code)]
    pub const SKIN_SKELETON: u32 = 13;
    /// The ghoul's skin.
    #[allow(dead_code)]
    pub const SKIN_GHOUL: u32 = 14;
    /// The brute's skin.
    #[allow(dead_code)]
    pub const SKIN_BRUTE: u32 = 15;
    /// The lord's skin.
    #[allow(dead_code)]
    pub const SKIN_LORD: u32 = 16;
    /// Painted detail for props, weapons and loot, cut into patches.
    #[allow(dead_code)]
    pub const GEAR: u32 = 17;
    /// The wall's courses laid with other stones: fits beside [`WALL`] and
    /// the other variant either way.
    pub const WALL_2: u32 = 18;
    pub const WALL_3: u32 = 19;
    /// The floor's rows laid with other slabs: fits beside [`FLOOR`] and the
    /// other variant on every side.
    pub const FLOOR_2: u32 = 20;
    pub const FLOOR_3: u32 = 21;
    /// Rough-hewn timber with the grain running down the picture: door
    /// frames' posts and lintels.
    pub const BEAM: u32 = 22;
    /// Painted detail for the woodwork that stands about the dungeon
    /// (barrel, crate, table, chair, bookshelf), cut into patches.
    #[allow(dead_code)]
    pub const PROPS: u32 = 23;
    /// Painted detail for what gathers in the dungeon (cobwebs, dust,
    /// rubble, the urn), cut into patches. The one layer that is not
    /// opaque everywhere: where its alpha is low, nothing is drawn.
    #[allow(dead_code)]
    pub const CLUTTER: u32 = 24;
    /// Painted detail for the Town's own things (the townsfolk's faces
    /// and clothes, the stall's awning, the dummy's sacking, the portal's
    /// runes and light), cut into patches.
    pub const TOWN: u32 = 25;
    /// The square's cobbles: small rounded setts in rough rows. The
    /// variants fit beside each other on every side.
    pub const COBBLES: u32 = 26;
    pub const COBBLES_2: u32 = 27;
    pub const COBBLES_3: u32 = 28;
    /// Packed earth: the lane.
    pub const EARTH: u32 = 29;
    /// Limewashed daub between a house's timbers, near bone for tinting.
    pub const PLASTER: u32 = 30;
    /// The houses' rubble walls, in lime mortar.
    pub const HOUSE_STONE: u32 = 31;
    /// The town's wall: dressed blocks in even courses.
    pub const RAMPART: u32 = 32;
    /// Wooden shingles, the slope running down the picture.
    pub const SHINGLES: u32 = 33;
    /// Old thatch, combed down the picture.
    pub const THATCH: u32 = 34;
    /// One leaf of the great gate, face on (see
    /// [`super::townscape::GATE_ASPECT`]).
    pub const GATE: u32 = 35;
    /// A window's leaded panes, face on.
    pub const WINDOW: u32 = 36;
    /// A far tree, face on: a ragged crown on a short trunk, cut out
    /// against the sky. Its alpha matters, as [`CLUTTER`]'s does.
    pub const CROWN: u32 = 37;
    /// The cobbles where few feet go, moss in some of their joints, laid
    /// stone for stone as [`COBBLES`] and its variants.
    pub const COBBLES_MOSSY: u32 = 38;
    pub const COBBLES_MOSSY_2: u32 = 39;
    pub const COBBLES_MOSSY_3: u32 = 40;
    /// The cobbles where nobody walks, their joints packed with moss and
    /// weed, laid stone for stone as [`COBBLES`] and its variants.
    pub const COBBLES_OVERGROWN: u32 = 41;
    pub const COBBLES_OVERGROWN_2: u32 = 42;
    pub const COBBLES_OVERGROWN_3: u32 = 43;
    /// The Crypt's walls: big pale dressed blocks under a carved band. The
    /// variants fit beside each other either way, as the wall's do.
    pub const CRYPT_WALL: u32 = 44;
    pub const CRYPT_WALL_2: u32 = 45;
    pub const CRYPT_WALL_3: u32 = 46;
    /// The Crypt's floor: dark crazy paving inlaid with pale bands. The
    /// variants fit on every side, as the floor's do.
    pub const CRYPT_FLOOR: u32 = 47;
    pub const CRYPT_FLOOR_2: u32 = 48;
    pub const CRYPT_FLOOR_3: u32 = 49;
    /// Plain large slabs overhead.
    pub const CRYPT_CEILING: u32 = 50;
    /// The Caves' walls: living rock in broken layers, mossy low down.
    pub const CAVE_WALL: u32 = 51;
    pub const CAVE_WALL_2: u32 = 52;
    pub const CAVE_WALL_3: u32 = 53;
    /// The Caves' floor: gravel and trodden earth.
    pub const CAVE_FLOOR: u32 = 54;
    pub const CAVE_FLOOR_2: u32 = 55;
    pub const CAVE_FLOOR_3: u32 = 56;
    /// Rough rock overhead.
    pub const CAVE_CEILING: u32 = 57;
    /// The Burning Deep's walls: black blocks split by heat.
    pub const DEEP_WALL: u32 = 58;
    pub const DEEP_WALL_2: u32 = 59;
    pub const DEEP_WALL_3: u32 = 60;
    /// The Burning Deep's floor: basalt slabs, a few cracks dull red.
    pub const DEEP_FLOOR: u32 = 61;
    pub const DEEP_FLOOR_2: u32 = 62;
    pub const DEEP_FLOOR_3: u32 = 63;
    /// Sooted rock overhead.
    pub const DEEP_CEILING: u32 = 64;
    /// The bloat's skin.
    pub const SKIN_BLOAT: u32 = 65;
    /// The rat's skin.
    pub const SKIN_RAT: u32 = 66;
    /// The tomb guardian's skin.
    pub const SKIN_TOMB_GUARDIAN: u32 = 67;
    /// The bone abbot's skin.
    pub const SKIN_BONE_ABBOT: u32 = 68;
    /// The broodmother's skin.
    pub const SKIN_BROODMOTHER: u32 = 69;
    /// The cave troll's skin.
    pub const SKIN_CAVE_TROLL: u32 = 70;
    /// Fire: pictures of light on black, cut into patches, added to what
    /// is behind them rather than drawn over it (see [`super::fire`]).
    pub const FIRE: u32 = 71;
    /// The floor of a room people lived in: wide boards, worn pale along the
    /// grain, running down the picture. The variants fit on every side.
    pub const BOARDS: u32 = 72;
    pub const BOARDS_2: u32 = 73;
    pub const BOARDS_3: u32 = 74;
    /// A clump of dead roots hanging from a cave's roof, cut out. Its alpha
    /// matters, as [`CLUTTER`]'s does.
    pub const ROOTS: u32 = 75;
    /// Painted detail for the weapons' named forms, cut into patches.
    pub const ARSENAL: u32 = 76;
    /// Painted detail for armour and clothes, cut into patches.
    pub const WARDROBE: u32 = 77;
    /// Painted detail for shields, foci, cloaks, jewellery, prizes and
    /// trophies, cut into patches.
    pub const REGALIA: u32 = 78;
    /// The wight's skin.
    pub const SKIN_WIGHT: u32 = 79;
    /// The spider's skin.
    pub const SKIN_SPIDER: u32 = 80;
    /// The imp's skin.
    pub const SKIN_IMP: u32 = 81;
    /// The gaoler's skin, and his hook's and chain's.
    pub const SKIN_GAOLER: u32 = 82;
    /// The mimic's skin.
    pub const SKIN_MIMIC: u32 = 83;
    /// The mourner's skin.
    pub const SKIN_MOURNER: u32 = 84;
    /// The grub's skin.
    pub const SKIN_GRUB: u32 = 85;
    /// The slag golem's skin.
    pub const SKIN_SLAG_GOLEM: u32 = 86;
    /// The cinder drake's skin.
    pub const SKIN_CINDER_DRAKE: u32 = 87;
    /// How many layers are painted one way only: the first of the makes
    /// ([`MADE`]) follows them.
    pub const ONCE: u32 = 88;
    /// The finishes and sheets that weapons and armour are made of, each of
    /// which is painted once more for every rarity, so that a better thing
    /// is of better stuff and better kept (see [`super::makes`]). Their
    /// makes follow the other layers in this order, a rarity after a
    /// rarity.
    pub const MADE: [u32; 10] = [
        STEEL, IRON, WOOD, LEATHER, CLOTH, BONE, GEAR, ARSENAL, WARDROBE, REGALIA,
    ];
    /// How many rarities there are to make a thing in.
    pub const MAKES: u32 = crate::items::Rarity::ALL.len() as u32;
    /// How many layers there are.
    pub const COUNT: u32 = ONCE + MADE.len() as u32 * MAKES;

    /// The layer a thing of `rarity` wears where a model names `layer`:
    /// that rarity's make of it, or `layer` itself if it is not one of
    /// [`MADE`] (or is a make already).
    pub const fn made(layer: u32, rarity: crate::items::Rarity) -> u32 {
        let mut i = 0;
        while i < MADE.len() {
            if MADE[i] == layer {
                return ONCE + i as u32 * MAKES + rarity as u32;
            }
            i += 1;
        }
        layer
    }

    /// Whether `layer` is a rarity's make of one of [`MADE`]: the layers
    /// whose alpha says how much each texel shines (see [`super::makes`]).
    pub const fn is_made(layer: u32) -> bool {
        layer >= ONCE && layer < COUNT
    }

    /// The wall variants, for picking one per face.
    pub const WALLS: [u32; 3] = [WALL, WALL_2, WALL_3];
    /// The floor variants, for picking one per tile.
    pub const FLOORS: [u32; 3] = [FLOOR, FLOOR_2, FLOOR_3];
    /// The Crypt's wall variants, for picking one per face.
    pub const CRYPT_WALLS: [u32; 3] = [CRYPT_WALL, CRYPT_WALL_2, CRYPT_WALL_3];
    /// The Crypt's floor variants, for picking one per tile.
    pub const CRYPT_FLOORS: [u32; 3] = [CRYPT_FLOOR, CRYPT_FLOOR_2, CRYPT_FLOOR_3];
    /// The Caves' wall variants, for picking one per face.
    pub const CAVE_WALLS: [u32; 3] = [CAVE_WALL, CAVE_WALL_2, CAVE_WALL_3];
    /// The Caves' floor variants, for picking one per tile.
    pub const CAVE_FLOORS: [u32; 3] = [CAVE_FLOOR, CAVE_FLOOR_2, CAVE_FLOOR_3];
    /// The Burning Deep's wall variants, for picking one per face.
    pub const DEEP_WALLS: [u32; 3] = [DEEP_WALL, DEEP_WALL_2, DEEP_WALL_3];
    /// The Burning Deep's floor variants, for picking one per tile.
    pub const DEEP_FLOORS: [u32; 3] = [DEEP_FLOOR, DEEP_FLOOR_2, DEEP_FLOOR_3];
    /// The board variants, for picking one per tile.
    pub const BOARD_SET: [u32; 3] = [BOARDS, BOARDS_2, BOARDS_3];
    /// The cobble variants, for picking one per tile.
    pub const COBBLE_SET: [u32; 3] = [COBBLES, COBBLES_2, COBBLES_3];
    /// The cobble variants by how overgrown: bare, mossy, overgrown. A
    /// variant's three are the same stones, so they may change from one to
    /// the next anywhere on a tile.
    pub const COBBLE_TIERS: [[u32; 3]; 3] = [
        COBBLE_SET,
        [COBBLES_MOSSY, COBBLES_MOSSY_2, COBBLES_MOSSY_3],
        [COBBLES_OVERGROWN, COBBLES_OVERGROWN_2, COBBLES_OVERGROWN_3],
    ];

    /// Each layer's name, for `--textures`.
    pub const NAMES: [&str; COUNT as usize] = {
        let mut names = [""; COUNT as usize];
        let mut i = 0;
        while i < names.len() {
            names[i] = super::LAYERS[i].name;
            i += 1;
        }
        names
    };
}

/// One texture layer: its number, which models and meshes name it by (a
/// constant in [`layer`]), its name for `--textures`, what paints it, and
/// whether it is one picture cut into patches rather than a finish that
/// repeats, and so need not tile.
#[derive(Debug, Clone, Copy)]
pub struct Layer {
    pub index: u32,
    pub name: &'static str,
    pub paint: fn() -> Image,
    // Only the tests ask: a finish must tile, a patched layer need not.
    #[allow(dead_code)]
    pub patched: bool,
}

impl Layer {
    const fn tiled(index: u32, name: &'static str, paint: fn() -> Image) -> Layer {
        Layer {
            index,
            name,
            paint,
            patched: false,
        }
    }

    const fn patched(index: u32, name: &'static str, paint: fn() -> Image) -> Layer {
        Layer {
            index,
            name,
            paint,
            patched: true,
        }
    }
}

/// Every layer that is painted one way only, in the order of their
/// numbers. A new layer is a constant in [`layer`], one more in
/// [`layer::ONCE`], and a row here.
const PAINTED_ONCE: [Layer; layer::ONCE as usize] = [
    Layer::tiled(layer::WALL, "wall", stone_wall),
    Layer::tiled(layer::FLOOR, "floor", flagstone_floor),
    Layer::tiled(layer::CEILING, "ceiling", ceiling),
    Layer::tiled(layer::DOOR, "door", wooden_door),
    Layer::patched(layer::STAIRS, "stairs", stairs_down),
    Layer::tiled(layer::BONE, "bone", bone),
    Layer::tiled(layer::FLESH, "flesh", flesh),
    Layer::tiled(layer::IRON, "iron", iron),
    Layer::tiled(layer::CLOTH, "cloth", cloth),
    Layer::tiled(layer::WOOD, "wood", wood),
    Layer::tiled(layer::STEEL, "steel", steel),
    Layer::tiled(layer::LEATHER, "leather", leather),
    Layer::tiled(layer::PLAIN, "plain", plain),
    Layer::patched(layer::SKIN_SKELETON, "skin-skeleton", skeleton_skin),
    Layer::patched(layer::SKIN_GHOUL, "skin-ghoul", ghoul_skin),
    Layer::patched(layer::SKIN_BRUTE, "skin-brute", brute_skin),
    Layer::patched(layer::SKIN_LORD, "skin-lord", lord_skin),
    Layer::patched(layer::GEAR, "gear", gear),
    Layer::tiled(layer::WALL_2, "wall-2", stone_wall_2),
    Layer::tiled(layer::WALL_3, "wall-3", stone_wall_3),
    Layer::tiled(layer::FLOOR_2, "floor-2", flagstone_floor_2),
    Layer::tiled(layer::FLOOR_3, "floor-3", flagstone_floor_3),
    Layer::tiled(layer::BEAM, "beam", timber_beam),
    Layer::patched(layer::PROPS, "props", props),
    Layer::patched(layer::CLUTTER, "clutter", clutter),
    Layer::patched(layer::TOWN, "town", town),
    Layer::tiled(layer::COBBLES, "cobbles", cobbles),
    Layer::tiled(layer::COBBLES_2, "cobbles-2", cobbles_2),
    Layer::tiled(layer::COBBLES_3, "cobbles-3", cobbles_3),
    Layer::tiled(layer::EARTH, "earth", earth),
    Layer::tiled(layer::PLASTER, "plaster", plaster),
    Layer::tiled(layer::HOUSE_STONE, "house-stone", house_stone),
    Layer::tiled(layer::RAMPART, "rampart", rampart_stone),
    Layer::tiled(layer::SHINGLES, "shingles", shingles),
    Layer::tiled(layer::THATCH, "thatch", thatch),
    Layer::patched(layer::GATE, "gate", gate),
    Layer::patched(layer::WINDOW, "window", window_pane),
    Layer::patched(layer::CROWN, "crown", crown),
    Layer::tiled(layer::COBBLES_MOSSY, "cobbles-mossy", cobbles_mossy),
    Layer::tiled(layer::COBBLES_MOSSY_2, "cobbles-mossy-2", cobbles_mossy_2),
    Layer::tiled(layer::COBBLES_MOSSY_3, "cobbles-mossy-3", cobbles_mossy_3),
    Layer::tiled(
        layer::COBBLES_OVERGROWN,
        "cobbles-overgrown",
        cobbles_overgrown,
    ),
    Layer::tiled(
        layer::COBBLES_OVERGROWN_2,
        "cobbles-overgrown-2",
        cobbles_overgrown_2,
    ),
    Layer::tiled(
        layer::COBBLES_OVERGROWN_3,
        "cobbles-overgrown-3",
        cobbles_overgrown_3,
    ),
    Layer::tiled(layer::CRYPT_WALL, "crypt-wall", crypt_wall),
    Layer::tiled(layer::CRYPT_WALL_2, "crypt-wall-2", crypt_wall_2),
    Layer::tiled(layer::CRYPT_WALL_3, "crypt-wall-3", crypt_wall_3),
    Layer::tiled(layer::CRYPT_FLOOR, "crypt-floor", crypt_floor),
    Layer::tiled(layer::CRYPT_FLOOR_2, "crypt-floor-2", crypt_floor_2),
    Layer::tiled(layer::CRYPT_FLOOR_3, "crypt-floor-3", crypt_floor_3),
    Layer::tiled(layer::CRYPT_CEILING, "crypt-ceiling", crypt_ceiling),
    Layer::tiled(layer::CAVE_WALL, "cave-wall", cave_wall),
    Layer::tiled(layer::CAVE_WALL_2, "cave-wall-2", cave_wall_2),
    Layer::tiled(layer::CAVE_WALL_3, "cave-wall-3", cave_wall_3),
    Layer::tiled(layer::CAVE_FLOOR, "cave-floor", cave_floor),
    Layer::tiled(layer::CAVE_FLOOR_2, "cave-floor-2", cave_floor_2),
    Layer::tiled(layer::CAVE_FLOOR_3, "cave-floor-3", cave_floor_3),
    Layer::tiled(layer::CAVE_CEILING, "cave-ceiling", cave_ceiling),
    Layer::tiled(layer::DEEP_WALL, "deep-wall", deep_wall),
    Layer::tiled(layer::DEEP_WALL_2, "deep-wall-2", deep_wall_2),
    Layer::tiled(layer::DEEP_WALL_3, "deep-wall-3", deep_wall_3),
    Layer::tiled(layer::DEEP_FLOOR, "deep-floor", deep_floor),
    Layer::tiled(layer::DEEP_FLOOR_2, "deep-floor-2", deep_floor_2),
    Layer::tiled(layer::DEEP_FLOOR_3, "deep-floor-3", deep_floor_3),
    Layer::tiled(layer::DEEP_CEILING, "deep-ceiling", deep_ceiling),
    Layer::patched(layer::SKIN_BLOAT, "skin-bloat", bloat_skin),
    Layer::patched(layer::SKIN_RAT, "skin-rat", rat_skin),
    Layer::patched(
        layer::SKIN_TOMB_GUARDIAN,
        "skin-tomb-guardian",
        tomb_guardian_skin,
    ),
    Layer::patched(layer::SKIN_BONE_ABBOT, "skin-bone-abbot", bone_abbot_skin),
    Layer::patched(
        layer::SKIN_BROODMOTHER,
        "skin-broodmother",
        broodmother_skin,
    ),
    Layer::patched(layer::SKIN_CAVE_TROLL, "skin-cave-troll", cave_troll_skin),
    Layer::patched(layer::FIRE, "fire", fire),
    Layer::tiled(layer::BOARDS, "boards", boards),
    Layer::tiled(layer::BOARDS_2, "boards-2", boards_2),
    Layer::tiled(layer::BOARDS_3, "boards-3", boards_3),
    Layer::patched(layer::ROOTS, "roots", roots),
    Layer::patched(layer::ARSENAL, "arsenal", arsenal),
    Layer::patched(layer::WARDROBE, "wardrobe", wardrobe),
    Layer::patched(layer::REGALIA, "regalia", regalia),
    Layer::patched(layer::SKIN_WIGHT, "skin-wight", wight_skin),
    Layer::patched(layer::SKIN_SPIDER, "skin-spider", spider_skin),
    Layer::patched(layer::SKIN_IMP, "skin-imp", imp_skin),
    Layer::patched(layer::SKIN_GAOLER, "skin-gaoler", gaoler_skin),
    Layer::patched(layer::SKIN_MIMIC, "skin-mimic", mimic_skin),
    Layer::patched(layer::SKIN_MOURNER, "skin-mourner", mourner_skin),
    Layer::patched(layer::SKIN_GRUB, "skin-grub", grub_skin),
    Layer::patched(layer::SKIN_SLAG_GOLEM, "skin-slag-golem", slag_golem_skin),
    Layer::patched(
        layer::SKIN_CINDER_DRAKE,
        "skin-cinder-drake",
        cinder_drake_skin,
    ),
];

/// Every layer, in the order of their numbers: those painted once, and
/// then every rarity's make of each of [`layer::MADE`].
pub const LAYERS: [Layer; layer::COUNT as usize] = {
    let mut layers = [PAINTED_ONCE[0]; layer::COUNT as usize];
    let mut i = 0;
    while i < PAINTED_ONCE.len() {
        layers[i] = PAINTED_ONCE[i];
        i += 1;
    }
    let mut k = 0;
    while k < layer::MADE.len() {
        let of = PAINTED_ONCE[layer::MADE[k] as usize];
        let (names, paints) = makes::MAKES[k];
        let mut r = 0;
        while r < layer::MAKES as usize {
            layers[i] = Layer {
                index: i as u32,
                name: names[r],
                paint: paints[r],
                patched: of.patched,
            };
            i += 1;
            r += 1;
        }
        k += 1;
    }
    layers
};

/// Every texture layer, indexed by the constants in [`layer`].
pub fn all() -> Vec<Image> {
    debug_assert!(
        LAYERS
            .iter()
            .enumerate()
            .all(|(i, layer)| layer.index as usize == i),
        "every layer sits at its own number"
    );
    // Each is painted on its own, so they are shared out among the cores:
    // every worker takes the next one not yet begun.
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut painted: Vec<(usize, Image)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..workers.min(LAYERS.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    while let Some((i, layer)) = {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        LAYERS.get(i).map(|layer| (i, layer))
                    } {
                        done.push((i, (layer.paint)()));
                    }
                    done
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|hand| hand.join().expect("every layer paints"))
            .collect()
    });
    painted.sort_by_key(|&(i, _)| i);
    painted.into_iter().map(|(_, image)| image).collect()
}

/// Every painted layer and, after them, the inventory's pictures of things
/// ([`crate::icon_sheet`]), what the menus are made of ([`panels`]), the
/// paper doll ([`crate::doll`]) and the marks ([`crate::etching`]): what the
/// renderer is given.
pub fn all_with_pictures() -> Vec<Image> {
    let ahead = AHEAD.lock().ok().and_then(|mut ahead| ahead.take());
    if let Some(painting) = ahead {
        return painting.join().expect("every layer paints");
    }
    paint_with_pictures()
}

/// What [`begin`] has set going, until [`all_with_pictures`] takes it.
static AHEAD: std::sync::Mutex<Option<std::thread::JoinHandle<Vec<Image>>>> =
    std::sync::Mutex::new(None);

/// Sets everything [`all_with_pictures`] gives painting now, on the side,
/// so that it is done or nearly by the time it is asked for: a window and
/// a graphics card take a second to open, and this is the longest thing a
/// start has to do. The next call of [`all_with_pictures`] takes what this
/// began, and waits for it if it must. Harmless to call twice, and
/// nothing is lost if nobody ever asks.
pub fn begin() {
    if let Ok(mut ahead) = AHEAD.lock()
        && ahead.is_none()
    {
        *ahead = Some(std::thread::spawn(paint_with_pictures));
    }
}

/// [`all_with_pictures`], painted now.
fn paint_with_pictures() -> Vec<Image> {
    let mut layers = all();
    let pictures = crate::icon_sheet::layers(&layers);
    layers.extend(pictures);
    layers.extend(panels::layers());
    layers.extend(crate::doll::layers());
    layers.extend(crate::etching::layers());
    layers
}

/// Every layer in one picture, `columns` across in layer order with a thin
/// gap between them, for looking them all over at once.
pub fn sheet(columns: u32) -> Image {
    const GAP: u32 = 4;
    let layers = all();
    let rows = (layers.len() as u32).div_ceil(columns);
    let cell = SIZE + GAP;
    Image::from_fn(columns * cell - GAP, rows * cell - GAP, |x, y| {
        let index = (y / cell * columns + x / cell) as usize;
        match layers.get(index) {
            Some(layer) if x % cell < SIZE && y % cell < SIZE => layer.get(x % cell, y % cell),
            _ => [255, 0, 255, 255],
        }
    })
}

/// One layer repeated `repeats` times each way, pixel for pixel: how it
/// looks as it tiles.
pub fn tiled(layer: u32, repeats: u32) -> Image {
    let image = &all()[layer as usize];
    Image::from_fn(SIZE * repeats, SIZE * repeats, |x, y| {
        image.get(x % SIZE, y % SIZE)
    })
}

/// Palette anchors from the art direction, as 0..1 sRGB.
mod pal {
    pub const SOOT: [f32; 3] = [0.078, 0.075, 0.059];
    pub const UMBER: [f32; 3] = [0.227, 0.184, 0.141];
    pub const BARK: [f32; 3] = [0.357, 0.271, 0.188];
    pub const OCHRE: [f32; 3] = [0.541, 0.455, 0.282];
    pub const OLIVE: [f32; 3] = [0.361, 0.353, 0.220];
    pub const MOSS: [f32; 3] = [0.247, 0.290, 0.173];
    pub const SLATE: [f32; 3] = [0.298, 0.310, 0.290];
    pub const ASH: [f32; 3] = [0.545, 0.541, 0.494];
    pub const BONE: [f32; 3] = [0.761, 0.710, 0.573];
}

use pal::{ASH, BARK, BONE, MOSS, OCHRE, OLIVE, SLATE, SOOT, UMBER};

// ---------------------------------------------------------------------------
// Noise and colour helpers.

/// Integer hash: cheap, deterministic, good enough for texture noise.
fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h =
        x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// Random value in 0..1 for an integer cell.
fn rand(x: u32, y: u32, seed: u32) -> f32 {
    (hash(x, y, seed) & 0xffff) as f32 / 65535.0
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hermite ease from 0 at `e0` to 1 at `e1`, clamped.
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Quintic fade: smooth value noise without creases along the lattice.
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Smooth value noise in 0..1 at pixel position (`x`, `y`), with `fx` by
/// `fy` lattice cells across the texture, so it tiles every [`SIZE`] pixels
/// in both directions. Unequal counts stretch it: few cells along one axis
/// and many along the other give streaks, grain or folds.
fn noise2(x: f32, y: f32, fx: u32, fy: u32, seed: u32) -> f32 {
    let gx = x * fx as f32 / S;
    let gy = y * fy as f32 / S;
    let (x0, y0) = (gx.floor(), gy.floor());
    let (tx, ty) = (fade(gx - x0), fade(gy - y0));
    let xi = (x0 as i32).rem_euclid(fx as i32) as u32;
    let yi = (y0 as i32).rem_euclid(fy as i32) as u32;
    let (x1, y1) = ((xi + 1) % fx, (yi + 1) % fy);
    let top = lerp(rand(xi, yi, seed), rand(x1, yi, seed), tx);
    let bottom = lerp(rand(xi, y1, seed), rand(x1, y1, seed), tx);
    lerp(top, bottom, ty)
}

/// [`noise2`] with square cells.
fn noise(x: f32, y: f32, f: u32, seed: u32) -> f32 {
    noise2(x, y, f, f, seed)
}

/// Fractal noise in 0..1 (mean 0.5): `octaves` layers of [`noise2`], each
/// with twice the cells and half the weight of the last. Each octave is
/// shifted so their lattices do not line up.
fn fbm2(x: f32, y: f32, fx: u32, fy: u32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        let s = hash(seed, o, 0x5eed);
        let (ox, oy) = (rand(o, 1, s) * S, rand(o, 2, s) * S);
        sum += amp * noise2(x + ox, y + oy, fx << o, fy << o, s);
        total += amp;
        amp *= 0.5;
    }
    sum / total
}

/// [`fbm2`] with square cells.
fn fbm(x: f32, y: f32, f: u32, octaves: u32, seed: u32) -> f32 {
    fbm2(x, y, f, f, octaves, seed)
}

/// (`x`, `y`) pushed about by up to `amp` / 2 pixels of slow noise, so
/// shapes thresholded out of value noise come out organic rather than
/// squarish.
fn warp(x: f32, y: f32, amp: f32, seed: u32) -> (f32, f32) {
    (
        x + amp * (fbm(x, y, 4, 2, seed) - 0.5),
        y + amp * (fbm(x, y, 4, 2, seed.wrapping_add(1)) - 0.5),
    )
}

/// Linear blend of two colours.
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A colour scaled by `k`.
fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// An sRGB colour as an opaque pixel, clamped.
fn pixel(c: [f32; 3]) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [q(c[0]), q(c[1]), q(c[2]), 255]
}

/// Signed offset from `from` to `to` the short way round the tiling period.
fn wrap_delta(to: f32, from: f32) -> f32 {
    (to - from + S * 0.5).rem_euclid(S) - S * 0.5
}

// ---------------------------------------------------------------------------
// Block layouts.

/// One course of blocks: a horizontal band cut into blocks of varied width.
struct Course {
    top: f32,
    height: f32,
    /// How far the course is slid sideways, so joints stagger.
    shift: f32,
    /// Where each block starts, from 0 up, before the shift.
    cuts: Vec<f32>,
}

/// Courses of blocks that tile in both directions: rows of differing height,
/// each cut into a few blocks of differing width and slid so that vertical
/// joints do not line up with the course above.
struct Courses {
    rows: Vec<Course>,
}

/// Where a point falls in a [`Courses`] layout.
struct Cell {
    /// Stable per-block number for per-block variation.
    id: u32,
    /// Distances to the block's left, right, top and bottom edges.
    dl: f32,
    dr: f32,
    dt: f32,
    db: f32,
    /// The block's width.
    w: f32,
}

impl Cell {
    /// Distance in from the block's edge, with its corners rounded off by
    /// `r` pixels like a worn, hand-cut stone.
    fn inner(&self, r: f32) -> f32 {
        let dx = self.dl.min(self.dr);
        let dy = self.dt.min(self.db);
        if dx < r && dy < r {
            r - (r - dx).hypot(r - dy)
        } else {
            dx.min(dy)
        }
    }
}

impl Courses {
    /// `rows` courses whose heights vary by up to `row_jitter` (as a
    /// fraction), each with `blocks.0..=blocks.1` blocks whose widths vary
    /// by up to `block_jitter`.
    fn new(rows: u32, row_jitter: f32, blocks: (u32, u32), block_jitter: f32, seed: u32) -> Self {
        let weights: Vec<f32> = (0..rows)
            .map(|r| 1.0 + row_jitter * (2.0 * rand(r, 0, seed) - 1.0))
            .collect();
        let total: f32 = weights.iter().sum();
        let mut out: Vec<Course> = Vec::new();
        let mut top = 0.0;
        for (r, weight) in (0..rows).zip(weights) {
            let height = weight / total * S;
            let n = blocks.0 + hash(r, 1, seed) % (blocks.1 - blocks.0 + 1);
            let widths: Vec<f32> = (0..n)
                .map(|b| 1.0 + block_jitter * (2.0 * rand(r, b + 2, seed) - 1.0))
                .collect();
            let sum: f32 = widths.iter().sum();
            let mut cuts = Vec::with_capacity(n as usize);
            let mut at = 0.0;
            for w in widths {
                cuts.push(at);
                at += w / sum * S;
            }
            // Try a few slides and keep the one whose joints sit furthest
            // from those of the neighbouring courses (above, and for the last
            // course the first one too, which it meets across the wrap).
            let neighbours: Vec<&Course> = out
                .last()
                .into_iter()
                .chain(if r + 1 == rows && r > 1 {
                    out.first()
                } else {
                    None
                })
                .collect();
            let clearance = |shift: f32| {
                let mut best = S;
                for n in &neighbours {
                    for &a in &cuts {
                        for &b in &n.cuts {
                            best = best.min(wrap_delta(a + shift, b + n.shift).abs());
                        }
                    }
                }
                best
            };
            let shift = (0..8)
                .map(|c| rand(r, 100 + c, seed) * S)
                .max_by(|a, b| clearance(*a).total_cmp(&clearance(*b)))
                .unwrap_or(0.0);
            out.push(Course {
                top,
                height,
                shift,
                cuts,
            });
            top += height;
        }
        Self { rows: out }
    }

    /// The block under pixel position (`x`, `y`), wrapping both ways.
    fn locate(&self, x: f32, y: f32) -> Cell {
        let y = y.rem_euclid(S);
        let r = self.rows.iter().rposition(|c| c.top <= y).unwrap_or(0);
        let row = &self.rows[r];
        let ly = y - row.top;
        let lx = (x - row.shift).rem_euclid(S);
        let b = row.cuts.iter().rposition(|&c| c <= lx).unwrap_or(0);
        let start = row.cuts[b];
        let end = row.cuts.get(b + 1).copied().unwrap_or(S);
        Cell {
            id: hash(r as u32, b as u32, 0xb10c),
            dl: lx - start,
            dr: end - lx,
            dt: ly,
            db: (row.height - ly).max(0.0),
            w: end - start,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mean_luma(img: &Image) -> f32 {
        let sum: f32 = img
            .pixels
            .iter()
            .map(|p| 0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2]))
            .sum();
        sum / img.pixels.len() as f32
    }

    /// Every layer's number with the generator that sits at it.
    fn generators() -> Vec<(u32, fn() -> Image)> {
        LAYERS.iter().map(|l| (l.index, l.paint)).collect()
    }

    #[test]
    fn every_layer_sits_at_its_own_number() {
        for (i, layer) in LAYERS.iter().enumerate() {
            assert_eq!(layer.index as usize, i, "{}", layer.name);
        }
    }

    #[test]
    fn all_layers_same_size_and_in_layer_order() {
        let layers = all();
        let gens = generators();
        assert_eq!(layers.len(), layer::COUNT as usize);
        assert_eq!(gens.len(), layer::COUNT as usize);
        assert!(layers.iter().all(|l| l.width == SIZE && l.height == SIZE));
        assert!(
            layers
                .iter()
                .all(|l| l.pixels.len() == (SIZE * SIZE) as usize)
        );
        for (i, (index, generate)) in gens.into_iter().enumerate() {
            // The constants count up from 0 with no gaps, and each layer is
            // the image its constant names.
            assert_eq!(index, i as u32);
            assert_eq!(layers[index as usize], generate());
        }
        // The original five layers never move.
        assert_eq!(
            [
                layer::WALL,
                layer::FLOOR,
                layer::CEILING,
                layer::DOOR,
                layer::STAIRS
            ],
            [0, 1, 2, 3, 4]
        );
    }

    #[test]
    fn a_rect_maps_its_fractions_to_texture_coordinates_inside_itself() {
        let r = Rect::new(32.0, 16.0, 96.0, 48.0);
        assert_eq!((r.width(), r.height()), (64.0, 32.0));
        assert_eq!(r.inside(64.0, 32.0), Some((0.5, 0.5)));
        assert_eq!(r.inside(31.0, 32.0), None);
        assert_eq!(r.inside(64.0, 49.0), None);
        // The middle is the middle; corners stay half a pixel inside; and
        // fractions outside 0..1 clamp to the edge.
        let [u, v] = r.uv(0.5, 0.5);
        assert!((u - 0.5).abs() < 1e-6 && (v - 0.25).abs() < 1e-6);
        let half = 0.5 / SIZE as f32;
        let [u0, v0] = r.uv(0.0, 0.0);
        assert!((u0 - (0.25 + half)).abs() < 1e-6 && (v0 - (0.125 + half)).abs() < 1e-6);
        assert_eq!(r.uv(-3.0, 7.0), r.uv(0.0, 1.0));
    }

    #[test]
    fn paint_hands_over_positions_in_units() {
        // The last pixel is one pixel short of a full texture, in units.
        let img = paint(|x, y| [x / S, y / S, 0.0]);
        assert_eq!((img.width, img.height), (SIZE, SIZE));
        assert_eq!(img.get(0, 0), [0, 0, 0, 255]);
        let last = ((S - UNIT) / S * 255.0).round() as u8;
        assert_eq!(img.get(SIZE - 1, 0), [last, 0, 0, 255]);
    }

    #[test]
    fn the_sheet_and_the_tiling_show_the_layers_pixel_for_pixel() {
        let layers = all();
        let sheet = sheet(6);
        assert_eq!(sheet.width, 6 * SIZE + 5 * 4);
        let rows = layer::COUNT.div_ceil(6);
        assert_eq!(sheet.height, rows * SIZE + (rows - 1) * 4);
        // Layer 7 sits second in the second row.
        assert_eq!(
            sheet.get(SIZE + 4 + 10, SIZE + 4 + 20),
            layers[7].get(10, 20)
        );
        let tiled = tiled(layer::WALL, 2);
        assert_eq!((tiled.width, tiled.height), (2 * SIZE, 2 * SIZE));
        assert_eq!(tiled.get(SIZE + 3, SIZE + 9), layers[0].get(3, 9));
        // Every layer has a name, and no two share one.
        for (i, a) in layer::NAMES.iter().enumerate() {
            assert!(!a.is_empty());
            assert!(layer::NAMES[..i].iter().all(|b| a != b));
        }
    }

    #[test]
    fn deterministic() {
        assert_eq!(all(), all());
    }

    #[test]
    fn model_materials_are_distinguishable() {
        // Bone is the brightest material, steel is bright, iron is dark.
        let bone = mean_luma(&bone());
        let iron = mean_luma(&iron());
        let steel = mean_luma(&steel());
        assert!(bone > iron + 40.0, "bone {bone} vs iron {iron}");
        assert!(steel > iron + 30.0, "steel {steel} vs iron {iron}");
        // Every layer has some texture to it: not one flat colour.
        for img in all() {
            let first = img.pixels[0];
            assert!(img.pixels.iter().any(|p| *p != first));
        }
    }

    #[test]
    fn surfaces_are_distinguishable_by_brightness() {
        let wall = mean_luma(&stone_wall());
        let ceiling = mean_luma(&ceiling());
        assert!(ceiling < wall, "ceiling should be darker than walls");
        let floor = mean_luma(&flagstone_floor());
        let stairs = mean_luma(&stairs_down());
        assert!(
            (floor - stairs).abs() > 5.0,
            "stairs must not look like floor"
        );
    }

    /// Mean colour difference between two pixels, per channel.
    fn diff(a: [u8; 4], b: [u8; 4]) -> f32 {
        (0..3)
            .map(|c| (f32::from(a[c]) - f32::from(b[c])).abs())
            .sum::<f32>()
            / 3.0
    }

    #[test]
    fn noise_and_layouts_repeat_every_texture() {
        // The building blocks are exactly periodic in SIZE both ways.
        let courses = Courses::new(4, 0.4, (2, 3), 0.45, 1);
        for i in 0..200u32 {
            let x = rand(i, 0, 900) * S;
            let y = rand(i, 1, 900) * S;
            for (dx, dy) in [(S, 0.0), (0.0, S), (-S, S)] {
                let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
                assert!(close(
                    noise2(x, y, 5, 3, 7),
                    noise2(x + dx, y + dy, 5, 3, 7)
                ));
                assert!(close(fbm(x, y, 4, 4, 8), fbm(x + dx, y + dy, 4, 4, 8)));
                let (a, b) = (courses.locate(x, y), courses.locate(x + dx, y + dy));
                assert_eq!(a.id, b.id);
                assert!(close(a.inner(5.0), b.inner(5.0)));
            }
        }
    }

    #[test]
    fn tiling_layers_wrap_without_seams() {
        // Walls and floors repeat every tile and models project every
        // material at a fixed density, so each layer's wrap-around (last
        // column against first, last row against first) must look like any
        // other step between neighbouring columns or rows inside it: about
        // as harsh as the harshest of them at most (a joint or plank edge
        // can legitimately fall on the wrap), and on layers without joints,
        // an ordinary step. Patched layers (the stairs, skins, gear) need not
        // tile.
        let jointed = [
            layer::WALL,
            layer::WALL_2,
            layer::WALL_3,
            layer::FLOOR,
            layer::FLOOR_2,
            layer::FLOOR_3,
            layer::DOOR,
            layer::WOOD,
            layer::COBBLES,
            layer::COBBLES_2,
            layer::COBBLES_3,
            layer::COBBLES_MOSSY,
            layer::COBBLES_MOSSY_2,
            layer::COBBLES_MOSSY_3,
            layer::COBBLES_OVERGROWN,
            layer::COBBLES_OVERGROWN_2,
            layer::COBBLES_OVERGROWN_3,
            layer::HOUSE_STONE,
            layer::RAMPART,
            layer::SHINGLES,
            layer::CRYPT_WALL,
            layer::CRYPT_WALL_2,
            layer::CRYPT_WALL_3,
            layer::CRYPT_FLOOR,
            layer::CRYPT_FLOOR_2,
            layer::CRYPT_FLOOR_3,
            layer::CRYPT_CEILING,
            layer::DEEP_WALL,
            layer::DEEP_WALL_2,
            layer::DEEP_WALL_3,
            layer::DEEP_FLOOR,
            layer::DEEP_FLOOR_2,
            layer::DEEP_FLOOR_3,
            layer::DEEP_CEILING,
            layer::BOARDS,
            layer::BOARDS_2,
            layer::BOARDS_3,
        ];
        let n = SIZE;
        // Mean difference between column (or row) `a` and `b`.
        let step = |img: &Image, a: u32, b: u32, columns: bool| {
            (0..n)
                .map(|i| {
                    if columns {
                        diff(img.get(a, i), img.get(b, i))
                    } else {
                        diff(img.get(i, a), img.get(i, b))
                    }
                })
                .sum::<f32>()
                / n as f32
        };
        for (index, generate) in generators() {
            if LAYERS[index as usize].patched {
                continue;
            }
            let img = generate();
            for columns in [true, false] {
                let inside: Vec<f32> = (0..n - 1).map(|a| step(&img, a, a + 1, columns)).collect();
                let harshest = inside.iter().copied().fold(0.0, f32::max);
                let mean = inside.iter().sum::<f32>() / inside.len() as f32;
                let seam = step(&img, n - 1, 0, columns);
                assert!(
                    seam <= 1.3 * harshest + 1.0,
                    "layer {index}: seam {seam} harsher than anything inside ({harshest})"
                );
                assert!(
                    jointed.contains(&index) || seam <= 1.6 * mean + 1.0,
                    "layer {index}: seam {seam} vs a typical step of {mean}"
                );
            }
        }
    }
}
