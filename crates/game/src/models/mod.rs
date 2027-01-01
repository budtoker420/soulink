//! Meshes for the things that move or stand in the dungeon, built in code.
//!
//! Model space: the origin is on the ground between the feet, +Y is up, and
//! the model faces -Z (the same way a player with yaw 0 faces: north). One
//! unit is one tile; the ceiling is 1.5 up and the player's eyes are at 0.82.
//! A creature's right hand is on +X.
//!
//! Everything is built from a small kit of solids ([`Art`]): tapered boxes,
//! low-poly lathes (cylinders, cones, balls), two-sided bands and drapes.
//! Face normals are computed from the geometry, so they always agree with
//! the winding, and UVs are projected at a fixed texel density so the
//! chunky texture pixels are the same size all over a model.

use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
    sync::OnceLock,
};

use engine::{
    MeshData, Vertex,
    glam::{Affine3A, Mat3, Quat, Vec2, Vec3},
};

use crate::{
    bestiary::EnemyKind,
    forms::Form,
    gear::{Base, Piece},
    items::Rarity,
    textures::{Rect, layer},
    trophies::Trophy,
    valuables::Valuable,
    weapons::WeaponKind,
};

mod armoury;
mod arsenal;
mod blaze;
mod bloat;
mod bone_abbot;
mod broodmother;
mod brute;
mod cave_troll;
mod cinder_drake;
mod clutter;
mod doors;
mod finery;
mod fixtures;
mod flasks;
mod flintlock;
mod furniture;
mod gaoler;
mod ghoul;
mod grub;
mod imp;
mod kit;
mod lights;
mod loot;
mod lord;
mod mimic;
mod mourner;
mod portal;
mod props;
mod rat;
mod regalia;
mod satchel;
mod skeleton;
mod slag_golem;
mod smuggler;
mod spider;
mod square;
#[cfg(test)]
mod tests;
mod tomb_guardian;
mod townsfolk;
mod traps;
mod treasure;
mod wardrobe;
mod weapons;
mod wight;
mod windows;

pub use self::blaze::{Blaze, TONGUE_HEIGHT};
pub use self::cinder_drake::{DRAKE_MOUTH, Wyvern};
pub use self::doors::{LEAF_WIDTH, LEVER_PIVOT};
pub use self::fixtures::BRAZIER_FIRE;
pub use self::flintlock::FLINTLOCK_MUZZLE;
pub use self::gaoler::{CHAIN_RUN, GAOLER_HIP, HOOK_EYE, gaoler_grip};
pub use self::imp::IMP_PALM;
pub use self::lights::HAND_TORCH_FLAME_BASE;
pub use self::loot::{Blot, RUNS_FROM};
#[cfg(test)]
pub(crate) use self::mimic::inside as mimic_inside;
pub use self::mimic::{GAPING, RAISED};
pub use self::portal::PORTAL_CENTRE;
#[cfg(test)]
pub use self::portal::VEIL_RADIUS;
pub use self::props::{CHEST_HINGE, SCONCE_FLAME_BASE};
pub use self::regalia::Lit;
pub use self::slag_golem::RAKE_PALM;
pub use self::square::LANTERN_FLAME;
pub use self::townsfolk::{TOWNSFOLK, build_townsfolk, townsfolk};
pub use self::traps::SPIKES_HIGH;
pub use self::treasure::ALTAR_FIRE;
#[cfg(test)]
pub use self::wight::{SHIELD_AT, SHIELD_HALF};
use self::{
    armoury::*, blaze::blaze, bloat::*, bone_abbot::*, broodmother::*, brute::*, cave_troll::*,
    cinder_drake::*, clutter::*, finery::*, fixtures::*, flasks::*, flintlock::flintlock,
    furniture::*, gaoler::*, ghoul::*, grub::*, imp::*, kit::*, lights::*, loot::*, lord::*,
    mimic::*, mourner::*, portal::*, props::*, rat::*, satchel::*, skeleton::*, slag_golem::*,
    spider::*, square::*, tomb_guardian::*, townsfolk::*, treasure::*, weapons::*, wight::*,
    windows::*,
};

/// Everything that has a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Model {
    /// The common enemy: a walking skeleton.
    Skeleton,
    /// A rat the size of a dog.
    Rat,
    /// A faster, hunched enemy.
    Ghoul,
    /// A corpse swollen with gas.
    Bloat,
    /// A sub-boss: big and heavy.
    Brute,
    /// A layer's boss.
    Lord,
    /// The Crypt's sub-boss.
    TombGuardian,
    /// The Crypt's boss.
    BoneAbbot,
    /// The Caves' sub-boss.
    Broodmother,
    /// The Caves' boss.
    CaveTroll,
    /// A cave spider the size of a dog.
    Spider,
    /// A treasure chest without its lid: a hollow banded box, dark inside.
    Chest,
    /// The chest's lid, in the chest's own model space: drawn where it is
    /// built, it shuts the chest; turned about [`CHEST_HINGE`] it opens.
    ChestLid,
    /// The player's sword, as held in first person.
    Sword,
    /// A one-handed bearded hatchet.
    Axe,
    /// A one-handed flanged mace.
    Mace,
    /// A two-handed, double-bitted greataxe.
    Greataxe,
    /// A strung longbow.
    Bow,
    /// A mage's staff with a glowing crystal in a claw of roots.
    Staff,
    /// A short bone wand tipped with a glowing crystal.
    Wand,
    /// An arrow in flight.
    Arrow,
    /// A magic bolt in flight, drawn glowing.
    Bolt,
    /// A wall torch without its flame: an iron bracket holding a wooden
    /// stick, hung on the wall plane z = 0 and reaching out along -Z.
    Sconce,
    /// One of the pictures of light a flame is put together from
    /// ([`crate::fire`]), on a flat card, added to what is behind it.
    Fire(Blaze),
    /// A torch to carry in the off hand, unlit, held like a weapon: its
    /// grip on the origin and its head up +Y. Its fire
    /// ([`crate::fire::Flame`]) burns at [`HAND_TORCH_FLAME_BASE`]. Lies on the floor as
    /// itself, as weapons do.
    HandTorch,
    /// Loot on the floor: an iron nasal helm, for head pieces.
    Helm,
    /// Loot on the floor: a breastplate with pauldrons lying on its back,
    /// for chest and shoulder pieces.
    Cuirass,
    /// Loot on the floor: a pair of plated gauntlets, for hand pieces.
    Gauntlets,
    /// Loot on the floor: a buckled belt, for waist pieces.
    Belt,
    /// Loot on the floor: a pair of greaved boots, for leg and foot pieces.
    Boots,
    /// Loot on the floor: a heater shield lying face up.
    Shield,
    /// Loot on the floor: a quiver of arrows lying on its side.
    Quiver,
    /// Loot on the floor: a cloak dropped in a folded heap, its hood at
    /// one end and a brass clasp at the neck.
    Cloak,
    /// Loot on the floor: a skull on a small plinth, a mage's focus.
    Focus,
    /// The focus skull's eyes, drawn glowing in the item's rarity colour,
    /// in the focus's own model space.
    FocusEyes,
    /// Loot on the floor: a pendant on a chain. Its gem is [`Model::Gem`].
    Amulet,
    /// Loot on the floor: a ring with a raised setting for [`Model::Gem`].
    Ring,
    /// Loot on the floor: a carved rune stone set with [`Model::Gem`].
    Trinket,
    /// A cut gem, drawn glowing in the item's rarity colour on jewellery;
    /// its point is at the origin.
    Gem,
    /// Loot on the floor: a round flask of red healing draught.
    HealthPotion,
    /// Loot on the floor: a round flask of blue mana draught.
    ManaPotion,
    /// Loot on the floor: a tall labelled vial of green sight elixir.
    SightElixir,
    /// Loot on the floor: a waystone, a small rough standing stone on a
    /// slab with a rune cut in both faces. Its rune's light is
    /// [`Model::WaystoneRune`].
    Waystone,
    /// Loot on the floor: a hand lantern standing upright, unlit, a ring
    /// on top to hang it at the belt by.
    Lantern,
    /// The light in a waystone's rune, in the waystone's own model space,
    /// drawn glowing in a portal's sea-green whatever the stone's rarity.
    WaystoneRune,
    /// The glint over an item on the floor, drawn glowing in its rarity
    /// colour: a thin four-pointed star centred on the origin, fading
    /// towards its points.
    Glint,
    /// A fleck of anything ([`crate::particles`]): a flat square one unit
    /// across about the origin, in the plane z = 0 and facing -Z, all tint.
    Fleck,
    /// A drop, what it leaves where it lands, or a body where it falls
    /// ([`crate::particles`]): a flat shape as large and turned as
    /// [`Model::Fleck`], all tint.
    Stain(Blot),
    /// A banded wooden barrel standing on end. Breaks (see
    /// [`crate::decor`]); stands on y = 0 about the origin, like every
    /// piece of furniture here.
    Barrel,
    /// A nailed wooden crate.
    Crate,
    /// A tall clay urn.
    Urn,
    /// An old, rotten table.
    Table,
    /// An old, rotten chair, its back to +Z.
    Chair,
    /// An old bookshelf, half its shelves fallen in: its back on the wall
    /// plane z = 0, standing out along -Z.
    Shelf,
    /// What is left of smashed woodwork: a low heap of broken boards and a
    /// hoop, lying about the origin.
    Planks,
    /// What is left of a smashed urn: a scatter of clay shards.
    Shards,
    /// A cobweb across the top corner of a room: the walls are the planes
    /// z = 0 and x = 0, the room is the quarter where x > 0 and z < 0, and
    /// the ceiling is at y = 1.5.
    CobwebCorner,
    /// A cobweb hanging where a wall meets the ceiling: the wall is the
    /// plane z = 0, the room is at z < 0, the ceiling at y = 1.5.
    CobwebSpan,
    /// A heap of fallen stones and grit on the floor, about the origin.
    Rubble,
    /// Old bones in a heap on the floor, a skull among them.
    Bones,
    /// A drift of dust and dirt against the foot of a wall: the wall is the
    /// plane z = 0, the drift thins out along -Z.
    Dust,
    /// One of the townsfolk: a stooped old pedlar under a hood and a great
    /// pack. Whole here; drawn as body and turning head (see
    /// [`build_townsfolk`]).
    Merchant,
    /// One of the townsfolk: a broad old weapon-master, arms folded.
    Trainer,
    /// A portal's ring of standing stone on its plinth, facing -Z (and
    /// +Z: it is the same from behind). Its light is [`Model::PortalVeil`].
    Portal,
    /// The sheet of light inside a portal, drawn glowing: a disc about
    /// [`PORTAL_CENTRE`] in the plane z = 0.
    PortalVeil,
    /// The merchant's stall: a counter of goods under an awning, its
    /// front to -Z.
    Stall,
    /// The trainer's practice dummy.
    Dummy,
    /// An iron fire bowl on three legs, without its fire.
    Brazier,
    /// The bed of coals in a brazier's bowl, drawn glowing, in the
    /// brazier's own model space.
    Embers,
    /// The town's well: a round stone kerb, a windlass and bucket between
    /// two posts, under a little shingled roof.
    Well,
    /// A lantern hung from a bracket on a post, without its light.
    LanternPost,
    /// A lantern's panes of horn, drawn glowing, in the post's own model
    /// space; its light is at [`LANTERN_FLAME`].
    LanternGlass,
    /// A two-wheeled handcart tipped forward on its shafts, its length
    /// along Z, the shafts to the front.
    Cart,
    /// A merchant's heap of casks, crates and sacks.
    Stack,
    /// A plank bench on trestles, its length across X.
    Bench,
    /// The glazing of a lit window in a house front, drawn glowing: a pane
    /// one unit wide and one high, standing on y = 0 about the Y axis in
    /// the plane z = 0 and facing -Z, to be scaled to the window's size.
    WindowPane,
    /// An iron-bound strongbox somebody hid: small, squat and dark, its
    /// lid shut and padlocked. Smashed open like a barrel, it leaves
    /// [`Model::Planks`]; stands on y = 0 about the origin.
    Coffer,
    /// A gilt casket for a saint's bones, a little house of tarnished
    /// brass on a stone plinth. Smashed, it leaves [`Model::Shards`].
    Reliquary,
    /// One of the townsfolk: a slight, upright old jeweller in a long
    /// robe, holding a stone up to the light. Whole here; drawn as body
    /// and turning head (see [`build_townsfolk`]).
    Jeweller,
    /// The jeweller's counter: trays of rings and stones, a casket and a
    /// balance on a table under a dark cloth, its front to -Z.
    Showcase,
    /// A monk's quarterstaff: a long plain haft shod in iron at both ends.
    Quarterstaff,
    /// A two-handed war spear, held like the greataxe.
    Spear,
    /// A two-handed warhammer, held like the greataxe.
    Warhammer,
    /// The Swashbuckler's flintlock pistol, as it fires: its grip on the
    /// origin, shooting along -Z.
    Flintlock,
    /// A spanned crossbow, held like the bow: its fore-grip on the origin,
    /// shooting along -Z, its prod across X.
    Crossbow,
    Dagger,
    SmokeBomb,
    VenomVial,
    FightersTonic,
    FrostFlask,
    BarbedOil,
    BlackCandle,
    FloorChart,
    /// One of the townsfolk, for a Thief: a lean figure in an ash-grey
    /// cloak and hood, holding it open on the wares inside. Whole here;
    /// drawn as body and turning head (see [`build_townsfolk`]).
    Smuggler,
    /// A dead man-at-arms behind a tall shield.
    Wight,
    /// A small horned thing of the Burning Deep, its hide cooled slag.
    Imp,
    /// The turnkey of the Cellars: a hooded man with a cleaver.
    Gaoler,
    /// The hook he throws, hung by its eye.
    GaolerHook,
    /// One run of the chain it is thrown on, up +Y from the origin.
    GaolerChain,
    /// A broken piece of the Caves' floor with the earth under it, its top
    /// level with y = 0: what a grub heaves up (see [`crate::burrow`]).
    FloorPiece,
    /// A lever's iron plate, bolted to a wall: built against the plane
    /// z = 0 and standing out along -Z, its middle at the origin and the
    /// pivot of its arm at [`LEVER_PIVOT`].
    Lever,
    /// The arm of a lever, up +Y from its pivot at the origin, to be
    /// swung about X as it is pulled.
    LeverArm,
    /// The leaf of a lever's gate, shut: iron-bound timber
    /// [`LEAF_WIDTH`] wide, standing on y = 0 with its front on the plane
    /// z = 0 (but for its iron) and its back behind it, its hinge edge at
    /// x = 0.
    GateLeaf,
    /// The leaf of a door barred on one side, shut, built as
    /// [`Model::GateLeaf`] is: the bar and its brackets are on its -Z face.
    BarredLeaf,
    /// A dart trap's pressure plate: a stone slab lying on y = 0 about
    /// the origin, standing a finger proud of the floor.
    PressurePlate,
    /// The slit a dart trap looses from: a dark mouth in an iron plate
    /// against the plane z = 0, facing -Z, its middle at the origin.
    DartSlit,
    /// A dart in flight, along -Z as an arrow is.
    Dart,
    /// A weapon in one of its named forms, as one of that rarity is made
    /// (`docs/ART.md`, 2.5): held as its kind's plain model is and lying on
    /// the floor as itself (see [`arsenal`]).
    Arm(Form, Rarity),
    /// A piece of gear made as one of its bases, lying on the floor and
    /// pictured in the inventory: armour from [`wardrobe`], the rest from
    /// [`regalia`]. Armour and shields are made by their rarity as weapons
    /// are ([`Base::graded`]); the rest are one thing whatever their
    /// rarity, and always [`Rarity::Common`] here. Name one with
    /// [`Model::gear`], which sees to that.
    Gear(Base, Rarity),
    /// The gems and inlay of a weapon of the two best rarities, in the
    /// weapon's own model space, drawn glowing in its rarity's colour.
    /// Whatever its builder made of [`LIT`], which may be nothing.
    ArmGlow(Form, Rarity),
    /// The same for armour and shields.
    GearGlow(Base, Rarity),
    /// A valuable, which is only for selling (see [`regalia`]).
    Prize(Valuable),
    /// A part taken from a boss (see [`regalia`]).
    Trophy(Trophy),
    /// What glows on a piece of [`regalia`], in that piece's own model
    /// space, drawn in the item's rarity colour.
    Glow(Lit),
    /// A chest with teeth in it.
    Mimic,
    /// A dead woman in a mourning veil.
    Mourner,
    /// A thing that eats its way through rock.
    Grub,
    /// The Burning Deep's sub-boss: a furnace that walks.
    SlagGolem,
    /// The Burning Deep's boss: a wyvern.
    CinderDrake,
    /// A worn stone altar with a shallow bowl in its top, stained, without
    /// its fire: its back to +Z. Its coals are [`Model::Embers`], let down
    /// to [`ALTAR_FIRE`].
    Altar,
    /// A spike trap's plate, as [`Model::PressurePlate`] is but for its holes.
    SpikePlate,
    /// The spikes that come up through it, all the way up: standing on y = 0
    /// about the origin, to be let down through the floor.
    Spikes,
    /// A flame trap's plate, as [`Model::PressurePlate`] is but burnt.
    FlamePlate,
    /// The nozzle its fire comes out of, set in the wall as
    /// [`Model::DartSlit`] is, its mouth about the origin.
    FlameNozzle,
    /// A gas trap's plate, as [`Model::PressurePlate`] is but for its grate.
    GasVent,
    /// [`Model::Sconce`] with its torch put out.
    SconceOut,
}

/// How a thing is shown: what glows on it and how it is turned to have its
/// picture taken for the inventory.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The part drawn glowing in the item's rarity colour, if it has one,
    /// and where it sits in the model's own space.
    pub accent: Option<(Model, Vec3)>,
    pub view: IconView,
}

/// Where the inventory's picture of a thing is taken from, in degrees.
/// With all three 0 it is seen level from its front (from -Z, +Y up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconView {
    /// How far the thing is turned about its own upright.
    pub yaw: f32,
    /// How far over it the eye stands: 90 looks straight down, with -Z at
    /// the bottom of the picture.
    pub pitch: f32,
    /// How far the picture is then turned, clockwise.
    pub roll: f32,
    /// How high up the thing the picture starts, in its own space. What is
    /// below is left out, and what crosses this height fades away: a long
    /// pole is a hairline if it is all to be seen, so it is its head and
    /// the haft below it that are shown.
    pub from: f32,
}

impl IconView {
    pub const fn new(yaw: f32, pitch: f32, roll: f32) -> Self {
        Self {
            yaw,
            pitch,
            roll,
            from: f32::MIN,
        }
    }

    /// The same, but of no more than what stands above the height `from`.
    pub const fn above(self, from: f32) -> Self {
        Self { from, ..self }
    }

    /// A weapon held by its grip, its flat to the side: seen on the flat,
    /// on the slant, its head to the upper right.
    pub const SLANT: Self = Self::new(90.0, 0.0, 45.0);
    /// A thing that stands: from a little over it and to one side.
    pub const STOOD: Self = Self::new(24.0, 20.0, 0.0);
    /// A thing that lies on its back, its foot to -Z: from well over it.
    pub const LAID: Self = Self::new(0.0, 68.0, 0.0);
}

impl Look {
    pub const fn plain(view: IconView) -> Self {
        Self { accent: None, view }
    }

    pub const fn lit(accent: Model, at: Vec3, view: IconView) -> Self {
        Self {
            accent: Some((accent, at)),
            view,
        }
    }
}

impl Model {
    /// Every model there is: [`Model::ALL`], then the cards of fire, the stains, every
    /// weapon's form and every base of gear as each rarity is made, every
    /// valuable and trophy, and what glows on any of those. In a fixed order, so a place in it names a
    /// model for the life of the program.
    pub fn every() -> &'static [Model] {
        static EVERY: OnceLock<Vec<Model>> = OnceLock::new();
        EVERY.get_or_init(|| {
            let mut all = Model::ALL.to_vec();
            all.extend(Blaze::ALL.iter().map(|&b| Model::Fire(b)));
            all.extend(Blot::ALL.map(Model::Stain));
            for &f in Form::ALL {
                all.extend(Rarity::ALL.map(|r| Model::Arm(f, r)));
            }
            for &b in Base::ALL {
                let made = Rarity::ALL
                    .into_iter()
                    .filter(|&r| Model::gear(b, r).rarity() == r);
                all.extend(made.map(|r| Model::Gear(b, r)));
            }
            all.extend(Valuable::ALL.map(Model::Prize));
            all.extend(Trophy::ALL.map(Model::Trophy));
            all.extend(Lit::all().map(Model::Glow));
            for r in Model::INLAID {
                all.extend(Form::ALL.iter().map(|&f| Model::ArmGlow(f, r)));
                let graded = Base::ALL.iter().filter(|b| b.graded());
                all.extend(graded.map(|&b| Model::GearGlow(b, r)));
            }
            all
        })
    }

    /// The rarities whose weapons, armour and shields may carry something
    /// that glows: a gem, and on the best an inlay.
    pub const INLAID: [Rarity; 2] = [Rarity::Epic, Rarity::Legendary];

    /// The piece of gear `base` as one of `rarity` is made: its own model
    /// for armour and shields, and the one model there is of anything else.
    pub fn gear(base: Base, rarity: Rarity) -> Model {
        Model::Gear(
            base,
            if base.graded() {
                rarity
            } else {
                Rarity::Common
            },
        )
    }

    /// The rarity it is made as, for what is made by its rarity; common
    /// for everything else.
    pub fn rarity(self) -> Rarity {
        match self {
            Model::Arm(_, r) | Model::Gear(_, r) | Model::ArmGlow(_, r) | Model::GearGlow(_, r) => {
                r
            }
            _ => Rarity::Common,
        }
    }

    /// Its place in [`Model::every`].
    pub fn index(self) -> usize {
        static PLACES: OnceLock<HashMap<Model, usize>> = OnceLock::new();
        *PLACES
            .get_or_init(|| Model::every().iter().copied().zip(0..).collect())
            .get(&self)
            .expect("every model is listed in Model::every")
    }

    /// Whether it lies on the floor resting on y = 0 about the origin, as
    /// loot that is not a weapon does.
    pub fn is_ground_item(self) -> bool {
        matches!(self, Model::Gear(..) | Model::Prize(_) | Model::Trophy(_))
            || Model::GROUND_ITEMS.contains(&self)
    }

    /// How the inventory pictures it.
    pub fn view(self) -> IconView {
        match self {
            Model::Arm(form, _) | Model::ArmGlow(form, _) => arsenal::look(form).view,
            Model::Gear(base, _) | Model::GearGlow(base, _) => gear_look(base).view,
            Model::Prize(what) => Lit::Prize(what).look().view,
            Model::Trophy(what) => Lit::Trophy(what).look().view,
            m if WeaponKind::of_model(m).is_some() || m == Model::HandTorch => IconView::SLANT,
            Model::Lantern
            | Model::HealthPotion
            | Model::ManaPotion
            | Model::SightElixir
            | Model::Waystone
            | Model::SmokeBomb
            | Model::VenomVial
            | Model::FightersTonic
            | Model::FrostFlask
            | Model::Focus => IconView::STOOD,
            // From higher, to see into the tin and the dish.
            Model::BarbedOil | Model::BlackCandle => IconView::new(24.0, 32.0, 0.0),
            Model::FloorChart => IconView::new(-26.0, 62.0, 0.0),
            _ => IconView::LAID,
        }
    }

    pub const ALL: [Model; 117] = [
        Model::Skeleton,
        Model::Rat,
        Model::Ghoul,
        Model::Bloat,
        Model::Brute,
        Model::Lord,
        Model::TombGuardian,
        Model::BoneAbbot,
        Model::Broodmother,
        Model::CaveTroll,
        Model::Spider,
        Model::Chest,
        Model::ChestLid,
        Model::Sword,
        Model::Axe,
        Model::Mace,
        Model::Greataxe,
        Model::Bow,
        Model::Staff,
        Model::Wand,
        Model::Arrow,
        Model::Bolt,
        Model::Sconce,
        Model::HandTorch,
        Model::Helm,
        Model::Cuirass,
        Model::Gauntlets,
        Model::Belt,
        Model::Boots,
        Model::Shield,
        Model::Quiver,
        Model::Cloak,
        Model::Focus,
        Model::FocusEyes,
        Model::Amulet,
        Model::Ring,
        Model::Trinket,
        Model::Gem,
        Model::HealthPotion,
        Model::ManaPotion,
        Model::SightElixir,
        Model::Waystone,
        Model::Lantern,
        Model::WaystoneRune,
        Model::Glint,
        Model::Fleck,
        Model::Barrel,
        Model::Crate,
        Model::Urn,
        Model::Table,
        Model::Chair,
        Model::Shelf,
        Model::Planks,
        Model::Shards,
        Model::CobwebCorner,
        Model::CobwebSpan,
        Model::Rubble,
        Model::Bones,
        Model::Dust,
        Model::Merchant,
        Model::Trainer,
        Model::Portal,
        Model::PortalVeil,
        Model::Stall,
        Model::Dummy,
        Model::Brazier,
        Model::Embers,
        Model::Well,
        Model::LanternPost,
        Model::LanternGlass,
        Model::Cart,
        Model::Stack,
        Model::Bench,
        Model::WindowPane,
        Model::Coffer,
        Model::Reliquary,
        Model::Jeweller,
        Model::Showcase,
        Model::Quarterstaff,
        Model::Spear,
        Model::Warhammer,
        Model::Flintlock,
        Model::Crossbow,
        Model::Dagger,
        Model::SmokeBomb,
        Model::VenomVial,
        Model::FightersTonic,
        Model::FrostFlask,
        Model::BarbedOil,
        Model::BlackCandle,
        Model::FloorChart,
        Model::Smuggler,
        Model::Wight,
        Model::Imp,
        Model::Gaoler,
        Model::GaolerHook,
        Model::GaolerChain,
        Model::FloorPiece,
        Model::Lever,
        Model::LeverArm,
        Model::GateLeaf,
        Model::BarredLeaf,
        Model::PressurePlate,
        Model::DartSlit,
        Model::Dart,
        Model::Mimic,
        Model::Mourner,
        Model::Grub,
        Model::SlagGolem,
        Model::CinderDrake,
        Model::Altar,
        Model::SpikePlate,
        Model::Spikes,
        Model::FlamePlate,
        Model::FlameNozzle,
        Model::GasVent,
        Model::SconceOut,
    ];

    /// Things that lie on the floor as loot, each built resting on y = 0
    /// around the origin. (Weapons lie on the floor as their held models.)
    pub const GROUND_ITEMS: [Model; 24] = [
        Model::Helm,
        Model::Cuirass,
        Model::Gauntlets,
        Model::Belt,
        Model::Boots,
        Model::Shield,
        Model::Quiver,
        Model::Cloak,
        Model::Focus,
        Model::Amulet,
        Model::Ring,
        Model::Trinket,
        Model::HealthPotion,
        Model::ManaPotion,
        Model::SightElixir,
        Model::Waystone,
        Model::Lantern,
        Model::SmokeBomb,
        Model::VenomVial,
        Model::FightersTonic,
        Model::FrostFlask,
        Model::BarbedOil,
        Model::BlackCandle,
        Model::FloorChart,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Model::Skeleton => "skeleton",
            Model::Rat => "rat",
            Model::Ghoul => "ghoul",
            Model::Bloat => "bloat",
            Model::Brute => "brute",
            Model::Lord => "lord",
            Model::TombGuardian => "tomb-guardian",
            Model::BoneAbbot => "bone-abbot",
            Model::Broodmother => "broodmother",
            Model::CaveTroll => "cave-troll",
            Model::Spider => "spider",
            Model::Chest => "chest",
            Model::ChestLid => "chest-lid",
            Model::Sword => "sword",
            Model::Axe => "axe",
            Model::Mace => "mace",
            Model::Greataxe => "greataxe",
            Model::Bow => "bow",
            Model::Staff => "staff",
            Model::Wand => "wand",
            Model::Arrow => "arrow",
            Model::Bolt => "bolt",
            Model::Sconce => "sconce",
            Model::Fire(card) => card.name(),
            Model::HandTorch => "hand-torch",
            Model::Helm => "helm",
            Model::Cuirass => "cuirass",
            Model::Gauntlets => "gauntlets",
            Model::Belt => "belt",
            Model::Boots => "boots",
            Model::Shield => "shield",
            Model::Quiver => "quiver",
            Model::Cloak => "cloak",
            Model::Focus => "focus",
            Model::FocusEyes => "focus-eyes",
            Model::Amulet => "amulet",
            Model::Ring => "ring",
            Model::Trinket => "trinket",
            Model::Gem => "gem",
            Model::HealthPotion => "health-potion",
            Model::ManaPotion => "mana-potion",
            Model::SightElixir => "sight-elixir",
            Model::Waystone => "waystone",
            Model::Lantern => "lantern",
            Model::WaystoneRune => "waystone-rune",
            Model::Glint => "glint",
            Model::Fleck => "fleck",
            Model::Stain(blot) => blot.name(),
            Model::Barrel => "barrel",
            Model::Crate => "crate",
            Model::Urn => "urn",
            Model::Table => "table",
            Model::Chair => "chair",
            Model::Shelf => "shelf",
            Model::Planks => "planks",
            Model::Shards => "shards",
            Model::CobwebCorner => "cobweb-corner",
            Model::CobwebSpan => "cobweb-span",
            Model::Rubble => "rubble",
            Model::Bones => "bones",
            Model::Dust => "dust",
            Model::Merchant => "merchant",
            Model::Trainer => "trainer",
            Model::Portal => "portal",
            Model::PortalVeil => "portal-veil",
            Model::Stall => "stall",
            Model::Dummy => "dummy",
            Model::Brazier => "brazier",
            Model::Embers => "embers",
            Model::Well => "well",
            Model::LanternPost => "lantern-post",
            Model::LanternGlass => "lantern-glass",
            Model::Cart => "cart",
            Model::Stack => "stack",
            Model::Bench => "bench",
            Model::WindowPane => "window-pane",
            Model::Coffer => "coffer",
            Model::Reliquary => "reliquary",
            Model::Jeweller => "jeweller",
            Model::Showcase => "showcase",
            Model::Quarterstaff => "quarterstaff",
            Model::Spear => "spear",
            Model::Warhammer => "warhammer",
            Model::Flintlock => "flintlock",
            Model::Crossbow => "crossbow",
            Model::Dagger => "dagger",
            Model::SmokeBomb => "smoke-bomb",
            Model::VenomVial => "venom-vial",
            Model::FightersTonic => "fighters-tonic",
            Model::FrostFlask => "frost-flask",
            Model::BarbedOil => "barbed-oil",
            Model::BlackCandle => "black-candle",
            Model::FloorChart => "floor-chart",
            Model::Smuggler => "smuggler",
            Model::Wight => "wight",
            Model::Imp => "imp",
            Model::Gaoler => "gaoler",
            Model::GaolerHook => "gaoler-hook",
            Model::GaolerChain => "gaoler-chain",
            Model::FloorPiece => "floor-piece",
            Model::Lever => "lever",
            Model::LeverArm => "lever-arm",
            Model::GateLeaf => "gate-leaf",
            Model::BarredLeaf => "barred-leaf",
            Model::PressurePlate => "pressure-plate",
            Model::DartSlit => "dart-slit",
            Model::Dart => "dart",
            Model::Mimic => "mimic",
            Model::Mourner => "mourner",
            Model::Grub => "grub",
            Model::SlagGolem => "slag-golem",
            Model::CinderDrake => "cinder-drake",
            Model::Altar => "altar",
            Model::SpikePlate => "spike-plate",
            Model::Spikes => "spikes",
            Model::FlamePlate => "flame-plate",
            Model::FlameNozzle => "flame-nozzle",
            Model::GasVent => "gas-vent",
            Model::SconceOut => "sconce-out",
            Model::Arm(..)
            | Model::Gear(..)
            | Model::ArmGlow(..)
            | Model::GearGlow(..)
            | Model::Prize(_)
            | Model::Trophy(_)
            | Model::Glow(_) => made_name(self),
        }
    }

    /// Seen up close in the player's hands, flying past or at the player's
    /// feet: built with finer texture pixels. Furniture and clutter are
    /// seen across a room, like the chest.
    fn close_up(self) -> bool {
        rig(self).is_none()
            && !matches!(
                self,
                Model::Chest
                    | Model::ChestLid
                    | Model::Barrel
                    | Model::Crate
                    | Model::Urn
                    | Model::Table
                    | Model::Chair
                    | Model::Shelf
                    | Model::Planks
                    | Model::Shards
                    | Model::CobwebCorner
                    | Model::CobwebSpan
                    | Model::Rubble
                    | Model::Bones
                    | Model::Dust
                    | Model::Merchant
                    | Model::Trainer
                    | Model::Portal
                    | Model::PortalVeil
                    | Model::Stall
                    | Model::Dummy
                    | Model::Brazier
                    | Model::Embers
                    | Model::Well
                    | Model::LanternPost
                    | Model::LanternGlass
                    | Model::Cart
                    | Model::Stack
                    | Model::Bench
                    | Model::WindowPane
                    | Model::Coffer
                    | Model::Reliquary
                    | Model::Jeweller
                    | Model::Showcase
                    | Model::Smuggler
                    | Model::Lever
                    | Model::LeverArm
                    | Model::GateLeaf
                    | Model::BarredLeaf
                    | Model::PressurePlate
                    | Model::DartSlit
                    | Model::FloorPiece
                    | Model::Altar
                    | Model::SpikePlate
                    | Model::Spikes
                    | Model::FlamePlate
                    | Model::FlameNozzle
                    | Model::GasVent
            )
    }

    /// Whether this accent (see [`Model::accent`]) glows in a colour of its
    /// own, built into it, rather than in the item's rarity colour.
    pub fn accent_is_its_own(self) -> bool {
        self == Model::WaystoneRune
    }

    pub fn from_name(name: &str) -> Option<Model> {
        Model::every().iter().copied().find(|m| m.name() == name)
    }

    /// The part drawn glowing on this model, if it has one, and where it
    /// sits in this model's space: in the item's rarity colour, except a
    /// waystone's rune, which is a portal's sea-green
    /// ([`Model::accent_is_its_own`]).
    pub fn accent(self) -> Option<(Model, Vec3)> {
        match self {
            Model::Focus => Some((Model::FocusEyes, Vec3::ZERO)),
            Model::Amulet => Some((Model::Gem, AMULET_GEM)),
            Model::Ring => Some((Model::Gem, RING_GEM)),
            Model::Trinket => Some((Model::Gem, TRINKET_GEM)),
            Model::Waystone => Some((Model::WaystoneRune, Vec3::ZERO)),
            Model::Arm(form, r) => glow_of(Model::ArmGlow(form, r)),
            Model::Gear(base, r) if base.graded() => glow_of(Model::GearGlow(base, r)),
            Model::Gear(base, _) => gear_look(base).accent,
            Model::Prize(what) => Lit::Prize(what).look().accent,
            Model::Trophy(what) => Lit::Trophy(what).look().accent,
            _ => None,
        }
    }
}

/// `glow` as an accent, if it is one of the models there are and there is
/// anything of it: a thing's builder decides what glows on it, if anything,
/// so each is built once to see.
fn glow_of(glow: Model) -> Option<(Model, Vec3)> {
    static THERE: OnceLock<Vec<bool>> = OnceLock::new();
    if !Model::INLAID.contains(&glow.rarity()) {
        return None;
    }
    let there = THERE.get_or_init(|| {
        Model::every()
            .iter()
            .map(|&m| {
                // Nothing has no size: its box is inside out.
                let (lo, hi) = bounds(m);
                matches!(m, Model::ArmGlow(..) | Model::GearGlow(..)) && lo.x <= hi.x
            })
            .collect()
    });
    there[glow.index()].then_some((glow, Vec3::ZERO))
}

/// How a piece of gear is shown.
fn gear_look(base: Base) -> Look {
    match base.def().piece {
        Piece::Armour(_) => wardrobe::look(base),
        _ => regalia::look(base),
    }
}

/// The name `--model` knows a form, a base, a valuable, a trophy or a glow
/// by: "arm-falchion", "gear-tower-shield", "prize-goblet",
/// "trophy-horn", "glow-gear-orb". A thing made by its rarity is the common
/// one by that name and the others with theirs after it,
/// "arm-falchion-epic", and its gems and inlay are "glow-arm-falchion-epic".
/// Made once and kept, as the others' are constants.
fn made_name(model: Model) -> &'static str {
    static NAMES: OnceLock<HashMap<Model, String>> = OnceLock::new();
    let word = |name: &str| name.to_ascii_lowercase().replace(' ', "-");
    let names = NAMES.get_or_init(|| {
        let made = |m: Model| match m {
            Model::Arm(f, _) | Model::ArmGlow(f, _) => Some(format!("arm-{}", word(f.name()))),
            Model::Gear(b, _) | Model::GearGlow(b, _) => Some(format!("gear-{}", word(b.name()))),
            _ => None,
        };
        let mut names: HashMap<Model, String> = Model::every()
            .iter()
            .filter_map(|&m| {
                let glow = matches!(m, Model::ArmGlow(..) | Model::GearGlow(..));
                let of = match m.rarity() {
                    Rarity::Common => String::new(),
                    r => format!("-{}", word(r.def().name)),
                };
                Some((
                    m,
                    format!("{}{}{of}", if glow { "glow-" } else { "" }, made(m)?),
                ))
            })
            .collect();
        names.extend(Valuable::ALL.map(|v| (Model::Prize(v), format!("prize-{}", word(v.name())))));
        names.extend(Trophy::ALL.map(|t| (Model::Trophy(t), format!("trophy-{}", word(t.name())))));
        // A glow is named for the thing it is on, whose name is made by now.
        let glows: Vec<(Model, String)> = Lit::all()
            .map(|l| (Model::Glow(l), format!("glow-{}", names[&l.model()])))
            .collect();
        names.extend(glows);
        names
    });
    names.get(&model).map_or("", String::as_str)
}

/// The smallest box holding every vertex of `model`, as (min, max). Built
/// once for every model and kept. A model with nothing in it (what glows
/// on a weapon that carries no stone) has a box inside out.
pub fn bounds(model: Model) -> (Vec3, Vec3) {
    static BOUNDS: OnceLock<Vec<(Vec3, Vec3)>> = OnceLock::new();
    let all = BOUNDS.get_or_init(|| {
        build_every(|_, mesh| {
            mesh.vertices.iter().fold(
                (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
                |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
            )
        })
    });
    all[model.index()]
}

/// Builds every model there is ([`Model::every`]) and gives back what
/// `keep` makes of each, in their order. There are well over a thousand,
/// each built on its own, so they are shared out among the cores: every
/// worker takes the next one not yet begun.
pub fn build_every<T: Send>(keep: impl Fn(Model, MeshData) -> T + Sync) -> Vec<T> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let every = Model::every();
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut built: Vec<(usize, T)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..workers.min(every.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    while let Some((i, &model)) = {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        every.get(i).map(|m| (i, m))
                    } {
                        done.push((i, keep(model, build(model))));
                    }
                    done
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|hand| hand.join().expect("every model builds"))
            .collect()
    });
    built.sort_by_key(|&(i, _)| i);
    built.into_iter().map(|(_, kept)| kept).collect()
}

/// Adds an axis-aligned box spanning `min`..`max`, every face textured with
/// `layer` and multiplied by `tint`.
pub fn push_box(mesh: &mut MeshData, min: Vec3, max: Vec3, tint: Vec3, layer: u32) {
    let (a, b) = (min, max);
    let uvs = [
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
    ];
    // Each face: four corners counter-clockwise seen from outside, and its normal.
    let faces = [
        // +Z
        (
            [
                Vec3::new(a.x, a.y, b.z),
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(b.x, b.y, b.z),
                Vec3::new(a.x, b.y, b.z),
            ],
            Vec3::Z,
        ),
        // -Z
        (
            [
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(a.x, b.y, a.z),
                Vec3::new(b.x, b.y, a.z),
            ],
            Vec3::NEG_Z,
        ),
        // +X
        (
            [
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(b.x, b.y, a.z),
                Vec3::new(b.x, b.y, b.z),
            ],
            Vec3::X,
        ),
        // -X
        (
            [
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(a.x, a.y, b.z),
                Vec3::new(a.x, b.y, b.z),
                Vec3::new(a.x, b.y, a.z),
            ],
            Vec3::NEG_X,
        ),
        // +Y
        (
            [
                Vec3::new(a.x, b.y, b.z),
                Vec3::new(b.x, b.y, b.z),
                Vec3::new(b.x, b.y, a.z),
                Vec3::new(a.x, b.y, a.z),
            ],
            Vec3::Y,
        ),
        // -Y
        (
            [
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(a.x, a.y, b.z),
            ],
            Vec3::NEG_Y,
        ),
    ];
    for (corners, normal) in faces {
        mesh.push_quad(corners, uvs, normal, tint, layer);
    }
}

/// Builds the mesh for `model`.
pub fn build(model: Model) -> MeshData {
    let mut art = Art::new(if model.close_up() {
        SWORD_DENSITY
    } else {
        DENSITY
    });
    art.rarity = model.rarity();
    match model {
        Model::Skeleton => skeleton(&mut art),
        Model::Rat => rat(&mut art),
        Model::Ghoul => ghoul(&mut art),
        Model::Bloat => bloat(&mut art),
        Model::Brute => brute(&mut art),
        Model::Lord => lord(&mut art),
        Model::TombGuardian => tomb_guardian(&mut art),
        Model::BoneAbbot => bone_abbot(&mut art),
        Model::Broodmother => broodmother(&mut art),
        Model::CaveTroll => cave_troll(&mut art),
        Model::Spider => spider(&mut art),
        Model::Chest => chest(&mut art),
        Model::ChestLid => chest_lid(&mut art),
        Model::Sword => sword(&mut art, SWORD_STEEL, SWORD_GUARD, SWORD_GRIP, true),
        Model::Axe => axe(&mut art),
        Model::Mace => mace(&mut art),
        Model::Greataxe => greataxe(&mut art),
        Model::Bow => bow(&mut art),
        Model::Staff => staff(&mut art),
        Model::Wand => wand(&mut art),
        Model::Arrow => arrow(&mut art),
        Model::Bolt => bolt(&mut art),
        Model::Sconce => sconce(&mut art, false),
        Model::Fire(card) => blaze(&mut art, card),
        Model::HandTorch => hand_torch(&mut art),
        Model::Helm => helm(&mut art),
        Model::Cuirass => cuirass(&mut art),
        Model::Gauntlets => gauntlets(&mut art),
        Model::Belt => belt(&mut art),
        Model::Boots => boots(&mut art),
        Model::Shield => shield(&mut art),
        Model::Quiver => quiver(&mut art),
        Model::Cloak => cloak(&mut art),
        Model::Focus => focus(&mut art),
        Model::FocusEyes => focus_eyes(&mut art),
        Model::Amulet => amulet(&mut art),
        Model::Ring => ring(&mut art),
        Model::Trinket => trinket(&mut art),
        Model::Gem => gem(&mut art),
        Model::HealthPotion => flask(&mut art, HEALTH_DRAUGHT),
        Model::ManaPotion => flask(&mut art, MANA_DRAUGHT),
        Model::SightElixir => vial(&mut art),
        Model::Waystone => waystone(&mut art),
        Model::Lantern => hand_lantern(&mut art),
        Model::WaystoneRune => waystone_rune(&mut art),
        Model::Glint => glint(&mut art),
        Model::Fleck => fleck(&mut art),
        Model::Stain(blot) => stain(&mut art, blot),
        Model::Barrel => barrel(&mut art),
        Model::Crate => crate_box(&mut art),
        Model::Urn => urn(&mut art),
        Model::Table => table(&mut art),
        Model::Chair => chair(&mut art),
        Model::Shelf => shelf(&mut art),
        Model::Planks => planks(&mut art),
        Model::Shards => shards(&mut art),
        Model::CobwebCorner => cobweb_corner(&mut art),
        Model::CobwebSpan => cobweb_span(&mut art),
        Model::Rubble => rubble(&mut art),
        Model::Bones => bones(&mut art),
        Model::Dust => dust(&mut art),
        Model::Merchant => merchant(&mut art),
        Model::Trainer => trainer(&mut art),
        Model::Portal => portal(&mut art),
        Model::PortalVeil => portal_veil(&mut art),
        Model::Stall => stall(&mut art),
        Model::Dummy => dummy(&mut art),
        Model::Brazier => brazier(&mut art),
        Model::Embers => embers(&mut art),
        Model::Well => well(&mut art),
        Model::LanternPost => lantern_post(&mut art),
        Model::LanternGlass => lantern_glass(&mut art),
        Model::Cart => cart(&mut art),
        Model::Stack => stack(&mut art),
        Model::Bench => bench(&mut art),
        Model::WindowPane => window_pane(&mut art),
        Model::Coffer => coffer(&mut art),
        Model::Reliquary => reliquary(&mut art),
        Model::Jeweller => jeweller(&mut art),
        Model::Showcase => showcase(&mut art),
        Model::Quarterstaff => quarterstaff(&mut art),
        Model::Spear => spear(&mut art),
        Model::Warhammer => warhammer(&mut art),
        Model::Flintlock => flintlock(&mut art),
        Model::Crossbow => crossbow(&mut art),
        Model::Dagger => arsenal::daggers::dagger(&mut art),
        Model::SmokeBomb => smoke_bomb(&mut art),
        Model::VenomVial => venom_vial(&mut art),
        Model::FightersTonic => fighters_tonic(&mut art),
        Model::FrostFlask => frost_flask(&mut art),
        Model::BarbedOil => barbed_oil(&mut art),
        Model::BlackCandle => black_candle(&mut art),
        Model::FloorChart => floor_chart(&mut art),
        Model::Smuggler => smuggler::smuggler(&mut art),
        Model::Wight => wight(&mut art),
        Model::Imp => imp(&mut art),
        Model::Gaoler => gaoler(&mut art),
        Model::GaolerHook => gaoler_hook(&mut art),
        Model::GaolerChain => gaoler_chain(&mut art),
        Model::FloorPiece => floor_piece(&mut art),
        Model::Lever => doors::lever(&mut art),
        Model::LeverArm => doors::lever_arm(&mut art),
        Model::GateLeaf => doors::gate_leaf(&mut art),
        Model::BarredLeaf => doors::barred_leaf(&mut art),
        Model::PressurePlate => traps::pressure_plate(&mut art),
        Model::DartSlit => traps::dart_slit(&mut art),
        Model::Dart => traps::dart(&mut art),
        Model::Mimic => mimic(&mut art),
        Model::Mourner => mourner(&mut art),
        Model::Grub => grub(&mut art),
        Model::SlagGolem => slag_golem(&mut art),
        Model::CinderDrake => cinder_drake(&mut art),
        Model::Altar => altar(&mut art),
        Model::SpikePlate => traps::spike_plate(&mut art),
        Model::Spikes => traps::spikes(&mut art),
        Model::FlamePlate => traps::flame_plate(&mut art),
        Model::FlameNozzle => traps::flame_nozzle(&mut art),
        Model::GasVent => traps::gas_vent(&mut art),
        Model::SconceOut => sconce(&mut art, true),
        Model::Arm(form, _) | Model::ArmGlow(form, _) => arsenal::build(form, &mut art),
        Model::Gear(base, _) | Model::GearGlow(base, _) => match base.def().piece {
            Piece::Armour(_) => wardrobe::build(base, &mut art),
            _ => regalia::build(base, &mut art),
        },
        Model::Prize(what) => Lit::Prize(what).build(&mut art),
        Model::Trophy(what) => Lit::Trophy(what).build(&mut art),
        Model::Glow(lit) => lit.build_glow(&mut art),
    }
    match model {
        Model::Arm(..) => art.wrought(false),
        Model::Gear(base, _) if base.graded() => art.wrought(false),
        Model::ArmGlow(..) | Model::GearGlow(..) => art.wrought(true),
        _ => art.mesh,
    }
}

/// The mesh for an elite of `model`'s kind, if its elites wear more than
/// the ordinary model: the same body plus gear that marks the rank in
/// silhouette (a helm, a pauldron, horns) and in one accent colour.
pub fn build_elite(model: Model) -> Option<MeshData> {
    let gear = rig(model)?.elite_gear?;
    let mut art = Art::new(DENSITY);
    art.mesh = build(model);
    gear(&mut art);
    Some(art.mesh)
}

/// The parts a creature's mesh is cut into, so that it can be posed: each
/// is rigid and turns about a joint.
pub mod part {
    /// Everything that does not move by itself: chest, hips, skirts.
    pub const TORSO: usize = 0;
    pub const HEAD: usize = 1;
    /// The right side of the body. Arms and legs are numbered by side.
    pub const RIGHT: usize = 0;
    pub const LEFT: usize = 1;

    /// The upper arm on `side`.
    pub const fn arm(side: usize) -> usize {
        2 + 2 * side
    }

    /// The forearm on `side`, with its hand and whatever the hand holds.
    pub const fn forearm(side: usize) -> usize {
        3 + 2 * side
    }

    pub const fn thigh(side: usize) -> usize {
        6 + 2 * side
    }

    /// The shin on `side`, with its foot.
    pub const fn shin(side: usize) -> usize {
        7 + 2 * side
    }

    /// The upper part of a middle leg on `side`, which only a creature with
    /// eight of them has (see [`Joints::middle`](super::Joints::middle), and
    /// for what a mimic has instead): `pair` 0 is the one behind its front
    /// legs, 1 the one after that. The lower part, with its foot, is the next
    /// after it.
    pub const fn middle(pair: usize, side: usize) -> usize {
        10 + 4 * pair + 2 * side
    }

    /// The `i`th of what a creature has hinged on it besides (see
    /// [`Joints::hinges`](super::Joints::hinges)), in the places a spider's
    /// middle legs take: nothing has both.
    pub const fn hinged(i: usize) -> usize {
        10 + i
    }

    /// A sheet of skin in the wing on `side`, for a wyvern, which has wings
    /// where the rest have arms (see [`Joints::wyvern`](super::Joints::wyvern)):
    /// `n` counts from the leading finger back to the one under the arm.
    /// They have the places of the spider's middle legs, as nothing has both.
    pub const fn web(n: usize, side: usize) -> usize {
        10 + 2 * n + side
    }

    /// The first of the two lengths of a wyvern's neck.
    pub const NECK: usize = 18;
    /// A wyvern's lower jaw.
    pub const JAW: usize = 20;
    /// The first of the three lengths of a wyvern's tail.
    pub const TAIL: usize = 21;

    pub const COUNT: usize = 24;
}

/// Where a creature's joints are in the pose it is modelled in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Joints {
    /// Where the head turns on the neck.
    pub neck: Vec3,
    /// Where the body bends over the hips.
    pub waist: Vec3,
    /// Shoulder, elbow and wrist of the right arm, then of the left.
    pub arms: [[Vec3; 3]; 2],
    /// Hip, knee and ankle of the right leg, then of the left. `None` for
    /// a creature whose legs never show.
    pub legs: Option<[[Vec3; 3]; 2]>,
}

impl Joints {
    /// Hip, knee and ankle of the two pairs of legs a spider has between
    /// its front ones (which are its arms) and its hind ones (its legs),
    /// the right of each pair and then the left; or what a mimic has in
    /// their place, its tongue and what pushes out between its boards:
    /// `None` for everything else. Kept beside the joints and not in them,
    /// as only the two kinds have any.
    pub fn middle(&self) -> Option<&'static [[[Vec3; 3]; 2]; 2]> {
        match *self {
            SPIDER => Some(&MIDDLE),
            MIMIC => Some(&MIMIC_INSIDE),
            _ => None,
        }
    }

    /// What else of it moves by itself, in the order of
    /// [`part::hinged`] and of the angles a pose gives them: empty for
    /// everything that is a trunk, a head and limbs.
    pub fn hinges(&self) -> &'static [Hinge] {
        if *self == MOURNER {
            &MOURNER_HINGES
        } else if *self == GRUB {
            &GRUB_HINGES
        } else {
            &[]
        }
    }

    /// The joints only a wyvern has: its long neck, its jaw, its tail and
    /// the fingers of its wings. Kept beside the rest as the spider's are.
    pub fn wyvern(&self) -> Option<&'static Wyvern> {
        (*self == CINDER_DRAKE).then_some(&WYVERN)
    }
}

/// A part of a creature hinged on another: a jaw, a skirt, a length of a
/// worm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hinge {
    /// The part it hangs from, listed before it if that is hinged too.
    /// `None` hangs it from the whole body, whatever the trunk does.
    pub on: Option<usize>,
    /// Where it turns.
    pub at: Vec3,
}

/// A creature as it is modelled, so that it can be posed: which model it
/// is, where its joints are in the pose it is modelled in, what builds its
/// body and what its elites wear over that, if they wear anything. Every
/// kind of enemy names one (see [`crate::bestiary::EnemyDef::rig`]).
#[derive(Debug, Clone, Copy)]
pub struct Rig {
    pub model: Model,
    pub joints: Joints,
    body: fn(&mut Art),
    /// Gear that marks the rank in silhouette (a helm, a pauldron, horns)
    /// and in one accent colour.
    elite_gear: Option<fn(&mut Art)>,
}

pub const SKELETON_RIG: Rig = Rig {
    model: Model::Skeleton,
    joints: SKELETON,
    body: skeleton,
    elite_gear: Some(skeleton_elite_gear),
};

pub const RAT_RIG: Rig = Rig {
    model: Model::Rat,
    joints: RAT,
    body: rat,
    elite_gear: Some(rat_elite_gear),
};

pub const GHOUL_RIG: Rig = Rig {
    model: Model::Ghoul,
    joints: GHOUL,
    body: ghoul,
    elite_gear: Some(ghoul_elite_gear),
};

pub const BLOAT_RIG: Rig = Rig {
    model: Model::Bloat,
    joints: BLOAT,
    body: bloat,
    elite_gear: Some(bloat_elite_gear),
};

pub const BRUTE_RIG: Rig = Rig {
    model: Model::Brute,
    joints: BRUTE,
    body: brute,
    elite_gear: None,
};

pub const LORD_RIG: Rig = Rig {
    model: Model::Lord,
    joints: LORD,
    body: lord,
    elite_gear: None,
};

pub const TOMB_GUARDIAN_RIG: Rig = Rig {
    model: Model::TombGuardian,
    joints: TOMB_GUARDIAN,
    body: tomb_guardian,
    elite_gear: None,
};

pub const BONE_ABBOT_RIG: Rig = Rig {
    model: Model::BoneAbbot,
    joints: BONE_ABBOT,
    body: bone_abbot,
    elite_gear: None,
};

pub const BROODMOTHER_RIG: Rig = Rig {
    model: Model::Broodmother,
    joints: BROODMOTHER,
    body: broodmother,
    elite_gear: None,
};

pub const CAVE_TROLL_RIG: Rig = Rig {
    model: Model::CaveTroll,
    joints: CAVE_TROLL,
    body: cave_troll,
    elite_gear: None,
};

pub const WIGHT_RIG: Rig = Rig {
    model: Model::Wight,
    joints: WIGHT,
    body: wight,
    elite_gear: Some(wight_elite_gear),
};

pub const SPIDER_RIG: Rig = Rig {
    model: Model::Spider,
    joints: SPIDER,
    body: spider,
    elite_gear: Some(spider_elite_gear),
};

pub const IMP_RIG: Rig = Rig {
    model: Model::Imp,
    joints: IMP,
    body: imp,
    elite_gear: Some(imp_elite_gear),
};

pub const GAOLER_RIG: Rig = Rig {
    model: Model::Gaoler,
    joints: GAOLER,
    body: gaoler,
    elite_gear: Some(gaoler_elite_gear),
};

pub const MIMIC_RIG: Rig = Rig {
    model: Model::Mimic,
    joints: MIMIC,
    body: mimic,
    elite_gear: Some(mimic_elite_gear),
};

pub const MOURNER_RIG: Rig = Rig {
    model: Model::Mourner,
    joints: MOURNER,
    body: mourner,
    elite_gear: Some(mourner_elite_gear),
};

pub const GRUB_RIG: Rig = Rig {
    model: Model::Grub,
    joints: GRUB,
    body: grub,
    elite_gear: Some(grub_elite_gear),
};

pub const SLAG_GOLEM_RIG: Rig = Rig {
    model: Model::SlagGolem,
    joints: SLAG_GOLEM,
    body: slag_golem,
    elite_gear: None,
};

pub const CINDER_DRAKE_RIG: Rig = Rig {
    model: Model::CinderDrake,
    joints: CINDER_DRAKE,
    body: cinder_drake,
    elite_gear: None,
};

impl Rig {
    /// Whether its elites wear more than the ordinary model.
    pub fn has_elite_gear(&self) -> bool {
        self.elite_gear.is_some()
    }

    /// Its mesh cut into its [`part`]s, each still where [`build`] puts it,
    /// to be turned about its joint. With `elite`, the parts wear the
    /// elite's gear where the kind has any. A part the creature lacks is
    /// empty.
    pub fn parts(&self, elite: bool) -> [MeshData; part::COUNT] {
        let mut art = Art::new(DENSITY);
        (self.body)(&mut art);
        if let Some(gear) = self.elite_gear.filter(|_| elite) {
            gear(&mut art);
        }
        art.split()
    }

    /// What glows on its body by its own light, whether it is an elite or
    /// not: cut into its [`part`]s as the body is, to be drawn unlit over it
    /// ([`engine::Scene::draw_glow`]) by the same transforms. `None` for a
    /// kind with no light in it.
    pub fn glow_parts(&self) -> Option<[MeshData; part::COUNT]> {
        let glow = match self.model {
            Model::Imp => imp_glow,
            Model::SlagGolem => slag_golem_glow,
            Model::CinderDrake => cinder_drake_glow,
            Model::Bloat => bloat_glow,
            _ => return None,
        };
        let mut art = Art::new(DENSITY);
        glow(&mut art);
        Some(art.split())
    }
}

/// The rig of `model`, if it is the body of a kind of enemy.
fn rig(model: Model) -> Option<&'static Rig> {
    EnemyKind::ALL
        .into_iter()
        .map(|kind| kind.def().rig)
        .find(|rig| rig.model == model)
}

/// The joints of `model`, if it is a creature that can be posed.
pub fn joints(model: Model) -> Option<Joints> {
    rig(model).map(|rig| rig.joints)
}

/// A creature's mesh cut into its [`part`]s, each still where [`build`]
/// puts it, to be turned about its joint (see [`joints`]). With `elite`,
/// the parts wear the elite's gear where the kind has any. `None` for
/// anything that is not a creature. A part the creature lacks is empty.
pub fn build_parts(model: Model, elite: bool) -> Option<[MeshData; part::COUNT]> {
    rig(model).map(|rig| rig.parts(elite))
}

/// What glows on `model` by its own light, cut as [`build_parts`] cuts its
/// body, if it is a creature with any light in it (see
/// [`Rig::glow_parts`]).
pub fn build_glow(model: Model) -> Option<[MeshData; part::COUNT]> {
    rig(model)?.glow_parts()
}
