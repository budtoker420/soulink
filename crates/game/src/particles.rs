//! Particles: the small things that fly when something is struck, burnt,
//! cast or broken, and are gone again. Drops of blood, chips of bone and
//! stone, sparks, splinters, motes of light.
//!
//! What a kind of burst looks like is one [`EffectDef`] row
//! ([`Effect::def`]). To set one off, ask the pool for it with
//! [`Particles::burst`], from anywhere: whether the player could see it is
//! settled when the pool next runs ([`Particles::step`]), and one that is
//! far off or behind a wall costs nothing. What in the game asks for which
//! is in [`hooks`].
//!
//! They are for the eye alone. The pool rolls dice of its own, never the
//! game's, is in no save, and nothing in the fight reads it.
//!
//! Restraint is the rule (docs/ART.md 2.4): small, short-lived and few, but
//! for blood, which stays where it comes down ([`stains`]). No fleck is ever
//! drawn against the eye or larger in the view than
//! [`WIDEST`], and there are never more than [`MOST`]. The one thing let off
//! is what a pistol blows about ([`Look::Puff`]).

use std::f32::consts::{PI, TAU};

use engine::{
    Color, Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{ModelSet, linear},
    combat::line_of_sight,
    grid::TileGrid,
    models::{Blaze, Blot, Model},
    rng::Rng,
    rock::Rock,
};

mod hooks;
mod stains;

use stains::{Stains, wall_met};

/// The most there are at once. Past it, the oldest make way.
pub const MOST: usize = 512;
/// The most bursts taken in one tick; any more are let go.
const MOST_ASKED: usize = 64;
/// The strongest a burst may be: that many times its row's count.
const STRONGEST: f32 = 3.0;
/// How far from the eye, in tiles, anything is thrown up, moved or drawn.
/// The fog has all but swallowed what is further.
pub const FAR: f32 = 12.0;
/// Nothing nearer the eye than this is drawn, in tiles.
const NEAR: f32 = 0.3;
/// The most of the view a fleck may take up: its size over how far off it
/// is. A sixtieth of the picture's height, or so.
const WIDEST: f32 = 0.018;
/// How many times that long the streak of a burning grain may be: it is only
/// a line.
const DRAWN_OUT: f32 = 2.5;
/// How dark the paint of a lit fleck is against its row's colour, which is
/// what it is to be seen as: a fire close by makes that much of it again.
const PAINT: f32 = 0.55;
/// The same of what is wet, and shines.
const WET: f32 = 1.0;
/// How many times as wide a puff is at its last as at its first.
const SWELL: f32 = 5.0;
/// How wide the picture of one is as it is modelled ([`Blaze::Smoke`]).
const PUFF: f32 = 0.1;
/// The light of the powder on a puff as it is thrown, times its own colour,
/// and how many seconds it takes to sink to a third.
const FLASH_LIT: Vec3 = Vec3::new(14.0, 7.0, 2.4);
const FLASH_SINKS: f32 = 0.11;
/// Over how many tiles from [`NEAR`] a puff comes up to its whole light, so
/// that none winks out as the eye goes through it.
const PUFF_NEAR: f32 = 0.4;
/// How nearly along the look (as a cosine) powder smoke has to be for it to be let
/// go early, so that the cloud parts first in the middle of the view.
const PARTS: f32 = 0.93;
/// Ticks between looks at whether a fleck is behind a wall.
const LOOK_AGAIN: u8 = 20;
/// Walls stop a fleck and give this much of its speed back.
const WALL_BOUNCE: f32 = 0.2;
/// The share of its life over which a fleck dwindles to nothing.
const DWINDLE: f32 = 0.35;
/// How far over the floor the lowest fleck lying on it is, and how far over
/// that the highest: each a height of its own, so none flickers against the
/// floor or another.
const LIE: f32 = 0.004;
const LIE_SPREAD: f32 = 0.004;
/// Names the pool's own dice.
const SEED: u64 = 0x0070_6172_7469_636c;

/// How a fleck takes the light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    /// A solid thing, lit as whatever is round it.
    Lit,
    /// A point of light added to what is behind it, this bright.
    Glow(f32),
    /// A soft puff of smoke, this bright: added light too, [`SWELL`]ing and
    /// thinning out all its life. Lit by the powder's flash as it is thrown.
    Puff(f32),
}

/// What becomes of a fleck that reaches the floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Landing {
    /// It is gone.
    Gone,
    /// It lies there this many seconds, dwindling at the last, `wide` times
    /// as large as it flew: a drop spreads, a chip does not.
    Lies { seconds: f32, wide: f32 },
    /// It leaves a mark there about `wide` times as large as it flew, and on
    /// a wall it meets, until the player leaves the floor ([`stains`]).
    Stains { wide: f32 },
}

/// Everything that is one effect's own. Lengths are in tiles (a tile is
/// near two metres) and a range is from its least to its most.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectDef {
    /// How many flecks a burst of strength 1 throws.
    pub count: f32,
    /// How fast they set off, in tiles a second.
    pub speed: (f32, f32),
    /// How far off the burst's own direction they may set off, in radians:
    /// 0 is straight along it, a half turn is every way.
    pub spread: f32,
    /// How far from the burst's place they may start.
    pub from: f32,
    /// What pulls them down, in tiles a second each second. Less than
    /// nothing, and they rise. (A thing let fall is pulled by about 5.)
    pub gravity: f32,
    /// The share of their speed the air takes, a second.
    pub drag: f32,
    /// Seconds they last in the air.
    pub life: (f32, f32),
    /// How large they are across.
    pub size: (f32, f32),
    /// How many times as long as wide.
    pub long: f32,
    /// Seconds of flight each is drawn out into, for a streak; 0 for none.
    pub streak: f32,
    /// The share of their life over which they come up out of nothing: for
    /// light that gathers, 0 for what is struck off something.
    pub gathers: f32,
    /// The colours they are, one each at random, as sRGB.
    pub colours: [u32; 3],
    pub look: Look,
    pub landing: Landing,
}

/// A kind of burst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effect {
    /// Blood, off anything of flesh, and off the player.
    Blood,
    /// Chips of old bone, off a skeleton.
    Bone,
    /// The bloat's sickly ichor.
    Ichor,
    /// Cold light come loose, off what is held together by nothing else.
    Wisp,
    /// Chips of stone: off a wall an arrow strikes, and off what is made of
    /// it.
    Chip,
    /// Sparks off steel.
    Spark,
    /// Splinters off woodwork.
    Splinter,
    /// Clay off an urn.
    Shard,
    /// Dust kicked up off the floor.
    Dust,
    /// Grit let fall by stone that moves.
    Grit,
    /// What a magic bolt leaves behind it as it flies.
    Trail,
    /// A magic bolt landing.
    BoltBurst,
    /// A live scrap fallen from a torch.
    Ember,
    /// Dust hanging in a torch's light.
    Haze,
    /// A mote off fine loot on the floor, in the colour it is asked for in.
    Glint,
    /// Motes rising round a player who has gained a level.
    Lift,
    /// A mote off a portal.
    Rift,
    /// Motes off a potion drunk, in the colour it is asked for in.
    Draught,
    /// A worn enchant at its work on an enemy: a few motes off what it was
    /// done to, in the enchant's own light.
    Charm,
    /// What a worn enchant gives back: a few motes drawn in to the player,
    /// low, in the enchant's own light.
    Drawn,
    /// Poison at work on whoever has it: asked for now and then while it
    /// lasts.
    Poison,
    /// A corpse raised to fight for whoever called it: light up out of the
    /// floor it lay on.
    Raise,
    /// Scraps of smoke: off a smoke bomb, and where an enemy blinked.
    Gunsmoke,
    /// Live scraps thrown out of a gob of fire as it bursts.
    Cinder,
    /// Char off a floor that has been set alight, which lies there black
    /// about as long as the floor burns.
    Char,
    /// The dark a Rogue steps through: scraps of shadow left hanging where
    /// they were and where they are. And the soot an enemy that blinks leaves
    /// where it was.
    Shade,
    /// The force a Monk held, going out in a blow: dull copper scraps flung
    /// off whoever took it.
    Force,
    /// Poison taken all at once: a gout of it out of whoever had it in them.
    Gout,
    /// The cloud a pistol's black powder blows out along the shot.
    Powder,
    /// Grains of that powder still burning, thrown far down the hall.
    Grain,
    /// The dust a bullet knocks out of a wall.
    Pound,
}

impl Effect {
    /// Every effect, in declaration order.
    #[cfg(test)]
    pub const ALL: [Effect; 31] = [
        Effect::Blood,
        Effect::Bone,
        Effect::Ichor,
        Effect::Wisp,
        Effect::Chip,
        Effect::Spark,
        Effect::Splinter,
        Effect::Shard,
        Effect::Dust,
        Effect::Grit,
        Effect::Trail,
        Effect::BoltBurst,
        Effect::Ember,
        Effect::Haze,
        Effect::Glint,
        Effect::Lift,
        Effect::Rift,
        Effect::Draught,
        Effect::Charm,
        Effect::Drawn,
        Effect::Poison,
        Effect::Raise,
        Effect::Gunsmoke,
        Effect::Cinder,
        Effect::Char,
        Effect::Shade,
        Effect::Force,
        Effect::Gout,
        Effect::Powder,
        Effect::Grain,
        Effect::Pound,
    ];

    /// Its row. The colours are the art direction's (docs/ART.md 2.3) and
    /// what lies near them.
    pub const fn def(self) -> &'static EffectDef {
        match self {
            Effect::Blood => &EffectDef {
                count: 18.0,
                speed: (0.6, 3.0),
                spread: 0.75,
                from: 0.06,
                gravity: 5.5,
                drag: 0.5,
                life: (1.4, 1.5),
                size: (0.008, 0.028),
                long: 1.2,
                streak: 0.015,
                gathers: 0.0,
                colours: [0x7a1a14, 0x5c1510, 0x6c1812],
                look: Look::Lit,
                landing: Landing::Stains { wide: 6.5 },
            },
            Effect::Bone => &EffectDef {
                count: 5.0,
                speed: (0.5, 1.7),
                spread: 1.0,
                from: 0.05,
                gravity: 5.5,
                drag: 0.4,
                life: (0.7, 1.0),
                size: (0.010, 0.022),
                long: 2.0,
                streak: 0.0,
                gathers: 0.0,
                colours: [0xc2b592, 0x8a7448, 0x9c9272],
                look: Look::Lit,
                landing: Landing::Lies {
                    seconds: 4.0,
                    wide: 1.0,
                },
            },
            Effect::Ichor => &EffectDef {
                count: 9.0,
                speed: (0.4, 2.2),
                spread: 1.0,
                from: 0.06,
                gravity: 5.0,
                drag: 0.8,
                life: (1.4, 1.5),
                size: (0.012, 0.030),
                long: 1.3,
                streak: 0.015,
                gathers: 0.0,
                colours: [0x7c8030, 0x5c5a38, 0x8f8a3a],
                look: Look::Lit,
                landing: Landing::Stains { wide: 4.5 },
            },
            Effect::Wisp => &EffectDef {
                count: 7.0,
                speed: (0.3, 1.0),
                spread: 1.2,
                from: 0.1,
                gravity: -0.4,
                drag: 2.5,
                life: (0.5, 0.9),
                size: (0.010, 0.022),
                long: 1.0,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x6f9fd0, 0x4a6f9c, 0x5a86b4],
                look: Look::Glow(0.7),
                landing: Landing::Gone,
            },
            Effect::Chip => &EffectDef {
                count: 5.0,
                speed: (0.5, 1.8),
                spread: 1.0,
                from: 0.02,
                gravity: 5.5,
                drag: 0.4,
                life: (0.7, 1.0),
                size: (0.008, 0.020),
                long: 1.4,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x8b8a7e, 0x4c4f4a, 0x6a6960],
                look: Look::Lit,
                landing: Landing::Lies {
                    seconds: 3.0,
                    wide: 1.0,
                },
            },
            Effect::Spark => &EffectDef {
                count: 7.0,
                speed: (1.0, 2.8),
                spread: 1.1,
                from: 0.02,
                gravity: 5.0,
                drag: 1.0,
                life: (0.10, 0.28),
                size: (0.005, 0.009),
                long: 1.0,
                streak: 0.025,
                gathers: 0.0,
                colours: [0xffd98a, 0xe8862a, 0xf0a850],
                look: Look::Glow(1.6),
                landing: Landing::Gone,
            },
            Effect::Splinter => &EffectDef {
                count: 7.0,
                speed: (0.5, 1.9),
                spread: 1.1,
                from: 0.08,
                gravity: 5.5,
                drag: 0.6,
                life: (0.7, 1.0),
                size: (0.009, 0.018),
                long: 3.5,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x8a6a44, 0x5b4530, 0x3a2f24],
                look: Look::Lit,
                landing: Landing::Lies {
                    seconds: 4.0,
                    wide: 1.0,
                },
            },
            Effect::Shard => &EffectDef {
                count: 7.0,
                speed: (0.5, 1.7),
                spread: 1.1,
                from: 0.06,
                gravity: 5.5,
                drag: 0.4,
                life: (0.7, 1.0),
                size: (0.012, 0.026),
                long: 1.4,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x8a5a3c, 0x6e4630, 0x9c7050],
                look: Look::Lit,
                landing: Landing::Lies {
                    seconds: 4.0,
                    wide: 1.0,
                },
            },
            Effect::Dust => &EffectDef {
                count: 5.0,
                speed: (0.2, 0.8),
                spread: 1.2,
                from: 0.1,
                gravity: 0.3,
                drag: 3.0,
                life: (0.35, 0.7),
                size: (0.010, 0.024),
                long: 1.0,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x6a5d4a, 0x5b4f3e, 0x7a6c55],
                look: Look::Lit,
                landing: Landing::Gone,
            },
            Effect::Grit => &EffectDef {
                count: 6.0,
                speed: (0.05, 0.4),
                spread: 1.2,
                from: 0.16,
                gravity: 4.0,
                drag: 0.8,
                life: (0.9, 1.3),
                size: (0.008, 0.024),
                long: 1.2,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x8b8a7e, 0x4c4f4a, 0x6a5d4a],
                look: Look::Lit,
                landing: Landing::Lies {
                    seconds: 5.0,
                    wide: 1.0,
                },
            },
            Effect::Trail => &EffectDef {
                count: 1.0,
                speed: (0.0, 0.15),
                spread: PI,
                from: 0.04,
                gravity: 0.2,
                drag: 1.0,
                life: (0.18, 0.38),
                size: (0.010, 0.020),
                long: 1.0,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x6f9fd0, 0x4a6f9c, 0x8fb8e0],
                look: Look::Glow(1.0),
                landing: Landing::Gone,
            },
            Effect::BoltBurst => &EffectDef {
                count: 10.0,
                speed: (0.5, 1.8),
                spread: PI,
                from: 0.04,
                gravity: 0.6,
                drag: 3.0,
                life: (0.2, 0.45),
                size: (0.009, 0.020),
                long: 1.0,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x6f9fd0, 0x4a6f9c, 0x9cc0e4],
                look: Look::Glow(1.3),
                landing: Landing::Gone,
            },
            Effect::Ember => &EffectDef {
                count: 1.0,
                speed: (0.05, 0.25),
                spread: 1.4,
                from: 0.03,
                gravity: 1.2,
                drag: 0.8,
                life: (0.8, 1.3),
                size: (0.006, 0.010),
                long: 1.0,
                streak: 0.0,
                gathers: 0.0,
                colours: [0xe8862a, 0xf0a850, 0xc8641e],
                look: Look::Glow(1.5),
                landing: Landing::Gone,
            },
            Effect::Haze => &EffectDef {
                count: 1.0,
                speed: (0.01, 0.05),
                spread: PI,
                from: 0.1,
                gravity: 0.004,
                drag: 0.0,
                life: (4.0, 7.0),
                size: (0.005, 0.008),
                long: 1.0,
                streak: 0.0,
                gathers: 0.4,
                colours: [0xc2a878, 0x9c8658, 0xb09464],
                look: Look::Glow(0.22),
                landing: Landing::Gone,
            },
            Effect::Glint => &EffectDef {
                count: 1.0,
                speed: (0.04, 0.12),
                spread: 0.4,
                from: 0.12,
                gravity: -0.06,
                drag: 0.5,
                life: (0.8, 1.3),
                size: (0.005, 0.010),
                long: 1.0,
                streak: 0.0,
                gathers: 0.3,
                colours: [0xffffff, 0xd8d8d8, 0xb8b8b8],
                look: Look::Glow(0.8),
                landing: Landing::Gone,
            },
            Effect::Lift => &EffectDef {
                count: 24.0,
                speed: (0.25, 0.75),
                spread: 0.25,
                from: 0.6,
                gravity: -0.1,
                drag: 0.8,
                life: (0.8, 1.5),
                size: (0.006, 0.013),
                long: 1.0,
                streak: 0.0,
                gathers: 0.2,
                colours: [0xd8b060, 0xa8843c, 0xe8862a],
                look: Look::Glow(1.0),
                landing: Landing::Gone,
            },
            Effect::Rift => &EffectDef {
                count: 1.0,
                speed: (0.08, 0.3),
                spread: 0.7,
                from: 0.34,
                gravity: -0.1,
                drag: 0.5,
                life: (0.8, 1.5),
                size: (0.006, 0.013),
                long: 1.0,
                streak: 0.0,
                gathers: 0.25,
                colours: [0x5fd8c0, 0x3f9c8a, 0x4cb8a2],
                look: Look::Glow(0.9),
                landing: Landing::Gone,
            },
            Effect::Draught => &EffectDef {
                count: 9.0,
                speed: (0.15, 0.5),
                spread: 0.4,
                from: 0.28,
                gravity: -0.15,
                drag: 1.0,
                life: (0.5, 1.0),
                size: (0.006, 0.012),
                long: 1.0,
                streak: 0.0,
                gathers: 0.25,
                colours: [0xffffff, 0xd8d8d8, 0xb8b8b8],
                look: Look::Glow(0.8),
                landing: Landing::Gone,
            },
            Effect::Charm => &EffectDef {
                count: 4.0,
                speed: (0.25, 0.8),
                spread: 1.0,
                from: 0.06,
                gravity: -0.1,
                drag: 1.5,
                life: (0.3, 0.6),
                size: (0.006, 0.012),
                long: 1.0,
                streak: 0.0,
                gathers: 0.0,
                colours: [0xffffff, 0xd8d8d8, 0xb8b8b8],
                look: Look::Glow(1.0),
                landing: Landing::Gone,
            },
            Effect::Drawn => &EffectDef {
                count: 4.0,
                speed: (0.55, 0.9),
                spread: 0.18,
                from: 0.07,
                gravity: 0.0,
                drag: 0.4,
                life: (0.4, 0.65),
                size: (0.005, 0.010),
                long: 1.0,
                streak: 0.0,
                gathers: 0.2,
                colours: [0xffffff, 0xd8d8d8, 0xb8b8b8],
                look: Look::Glow(0.9),
                landing: Landing::Gone,
            },
            Effect::Poison => &EffectDef {
                count: 4.0,
                speed: (0.1, 0.35),
                spread: 0.8,
                from: 0.18,
                gravity: -0.15,
                drag: 1.0,
                life: (0.5, 0.9),
                size: (0.009, 0.018),
                long: 1.0,
                streak: 0.0,
                gathers: 0.2,
                colours: [0x7a9030, 0x5c6c24, 0x94a040],
                look: Look::Glow(0.6),
                landing: Landing::Gone,
            },
            Effect::Raise => &EffectDef {
                count: 22.0,
                speed: (0.3, 1.1),
                spread: 0.35,
                from: 0.3,
                gravity: -0.1,
                drag: 1.0,
                life: (0.6, 1.2),
                size: (0.008, 0.018),
                long: 1.0,
                streak: 0.0,
                gathers: 0.2,
                colours: [0x8ca684, 0x5c7458, 0xa8b890],
                look: Look::Glow(0.8),
                landing: Landing::Gone,
            },
            Effect::Gunsmoke => &EffectDef {
                count: 12.0,
                speed: (0.4, 1.7),
                spread: 0.3,
                from: 0.02,
                gravity: -0.25,
                drag: 3.5,
                life: (0.5, 1.1),
                size: (0.014, 0.030),
                long: 1.0,
                streak: 0.0,
                gathers: 0.1,
                colours: [0x8b8a7e, 0x6a6a62, 0x4c4f4a],
                look: Look::Lit,
                landing: Landing::Gone,
            },
            Effect::Cinder => &EffectDef {
                count: 2.0,
                speed: (0.5, 1.8),
                spread: 0.8,
                from: 0.05,
                gravity: 3.6,
                drag: 1.0,
                life: (0.35, 0.8),
                size: (0.006, 0.012),
                long: 1.0,
                streak: 0.02,
                gathers: 0.0,
                colours: [0xe8862a, 0xf0a850, 0xb95532],
                look: Look::Glow(1.5),
                landing: Landing::Gone,
            },
            Effect::Char => &EffectDef {
                count: 3.0,
                speed: (0.2, 0.9),
                spread: 1.0,
                from: 0.12,
                gravity: 5.0,
                drag: 1.0,
                life: (0.7, 1.0),
                size: (0.012, 0.028),
                long: 1.5,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x1c1916, 0x2a2420, 0x14130f],
                look: Look::Lit,
                landing: Landing::Lies {
                    seconds: 4.5,
                    wide: 2.0,
                },
            },
            Effect::Shade => &EffectDef {
                count: 12.0,
                speed: (0.1, 0.55),
                spread: 1.7,
                from: 0.2,
                gravity: -0.1,
                drag: 2.0,
                life: (0.35, 0.75),
                size: (0.016, 0.030),
                long: 1.2,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x1c1a1c, 0x2c282c, 0x121112],
                look: Look::Lit,
                landing: Landing::Gone,
            },
            Effect::Force => &EffectDef {
                count: 7.0,
                speed: (0.8, 2.2),
                spread: 1.2,
                from: 0.06,
                gravity: 0.5,
                drag: 3.0,
                life: (0.2, 0.45),
                size: (0.006, 0.012),
                long: 1.0,
                streak: 0.03,
                gathers: 0.0,
                colours: [0xc08058, 0x9c6444, 0xd89a70],
                look: Look::Glow(1.1),
                landing: Landing::Gone,
            },
            Effect::Gout => &EffectDef {
                count: 13.0,
                speed: (0.5, 1.9),
                spread: 0.95,
                from: 0.08,
                gravity: 2.5,
                drag: 0.8,
                life: (0.45, 0.9),
                size: (0.010, 0.022),
                long: 1.3,
                streak: 0.0,
                gathers: 0.0,
                colours: [0x7a9030, 0x5c6c24, 0x94a040],
                look: Look::Glow(0.9),
                landing: Landing::Gone,
            },
            Effect::Powder => &EffectDef {
                count: 22.0,
                speed: (0.4, 4.6),
                spread: 0.42,
                from: 0.04,
                gravity: -0.18,
                drag: 3.6,
                life: (1.4, 2.6),
                size: (0.08, 0.16),
                long: 1.0,
                streak: 0.0,
                gathers: 0.03,
                colours: [0xb8b4a6, 0xa09c90, 0x8b8a7e],
                look: Look::Puff(0.16),
                landing: Landing::Gone,
            },
            Effect::Grain => &EffectDef {
                count: 30.0,
                speed: (2.5, 9.0),
                spread: 0.2,
                from: 0.02,
                gravity: 3.2,
                drag: 1.2,
                life: (0.25, 0.8),
                size: (0.004, 0.008),
                long: 5.0,
                streak: 0.02,
                gathers: 0.0,
                colours: [0xffd98a, 0xe8862a, 0xf0a850],
                look: Look::Glow(1.8),
                landing: Landing::Gone,
            },
            Effect::Pound => &EffectDef {
                count: 8.0,
                speed: (0.3, 1.4),
                spread: 0.9,
                from: 0.03,
                gravity: 0.1,
                drag: 3.5,
                life: (0.6, 1.2),
                size: (0.06, 0.11),
                long: 1.0,
                streak: 0.0,
                gathers: 0.03,
                colours: [0x9a9078, 0x8b8a7e, 0x7a6c55],
                look: Look::Puff(0.2),
                landing: Landing::Gone,
            },
        }
    }
}

/// One fleck, in the air or lying on the floor.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Particle {
    effect: Effect,
    pos: Vec3,
    /// Where it was a tick ago, to be drawn between the two.
    prev: Vec3,
    vel: Vec3,
    /// Linear, its brightness in it.
    colour: Vec3,
    size: f32,
    /// How it is turned, in radians.
    roll: f32,
    /// Seconds since it was thrown, or since it came to lie.
    age: f32,
    life: f32,
    /// On the floor, and done moving.
    lying: bool,
    /// Whether the eye had a clear line to it when last it was looked for,
    /// and ticks until it next is.
    seen: bool,
    look_in: u8,
}

impl Particle {
    /// How much of its size or light it has: up from nothing as it gathers,
    /// if it does, and down to nothing at the last.
    fn share(&self) -> f32 {
        let x = (self.age / self.life).clamp(0.0, 1.0);
        let gathers = self.effect.def().gathers;
        let up = if self.lying || gathers <= 0.0 {
            1.0
        } else {
            (x / gathers).min(1.0)
        };
        up * ((1.0 - x) / DWINDLE).min(1.0)
    }

    /// A puff's width against what it was thrown at, quick to swell and then
    /// slower, and the light on it against its own colour. `middle` is how
    /// far in the middle of the view it is, 0 to 1.
    fn puff(&self, middle: f32) -> (f32, Vec3) {
        let left = (1.0 - self.age / self.life).clamp(0.0, 1.0);
        let wide = 1.0 + (SWELL - 1.0) * (1.0 - left * left);
        let thin = left * (1.0 - middle * (2.0 * (1.0 - left)).min(1.0));
        let flash = FLASH_LIT * (-self.age / FLASH_SINKS).exp();
        (wide, (Vec3::ONE + flash) * (self.share() * thin))
    }
}

/// A burst asked for and not yet thrown.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    effect: Effect,
    pos: Vec3,
    dir: Vec3,
    strength: f32,
    tint: Vec3,
    /// Seconds until it is thrown.
    wait: f32,
}

/// Every fleck there is on the floor the player is on.
#[derive(Debug, Clone, PartialEq)]
pub struct Particles {
    live: Vec<Particle>,
    /// What blood has left on the floor and the walls.
    stains: Stains,
    asked: Vec<Asked>,
    /// The next to make way while the pool is full: the first thrown, or
    /// near enough.
    next: usize,
    /// Its own dice, and nobody else's.
    rng: Rng,
    /// Nothing moved in the last tick: each is drawn where it is, not on
    /// its way there.
    still: bool,
    /// Where the secret doors are that a sight elixir has shown the player
    /// on this floor, to glimmer while it lasts (see [`hooks`]).
    shown: Vec<Vec2>,
}

impl Default for Particles {
    fn default() -> Self {
        Self {
            // All the memory it will ever have.
            live: Vec::with_capacity(MOST),
            stains: Stains::default(),
            asked: Vec::with_capacity(MOST_ASKED),
            next: 0,
            rng: Rng::for_floor(SEED, 0, SEED),
            still: true,
            shown: Vec::new(),
        }
    }
}

/// The tile a point stands over.
fn tile(p: Vec3) -> (i32, i32) {
    (p.x.floor() as i32, p.z.floor() as i32)
}

/// The ground under a point.
fn ground(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// A colour of the table's, in the light the scene works in.
fn colour(hex: u32) -> Vec3 {
    linear(Color::rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8))
}

impl Particles {
    /// Asks for `effect` at `pos`, thrown along `dir` (any length; straight
    /// up if it has none). `strength` is 1 for a burst as its row has it:
    /// it throws that many times as many, up to [`STRONGEST`], and the
    /// strong ones a little faster. Less than a whole fleck is a chance of
    /// one.
    pub fn burst(&mut self, effect: Effect, pos: Vec3, dir: Vec3, strength: f32) {
        self.burst_in(effect, pos, dir, strength, Vec3::ONE);
    }

    /// As [`Particles::burst`], in the colour `tint` (linear), for an effect
    /// that takes its colour from what set it off.
    pub fn burst_in(&mut self, effect: Effect, pos: Vec3, dir: Vec3, strength: f32, tint: Vec3) {
        self.burst_after(0.0, effect, pos, dir, strength, tint);
    }

    /// As [`Particles::burst_in`], thrown `wait` seconds from now, so that
    /// things that come of one blow are seen one after another. While it
    /// waits it is one of the [`MOST_ASKED`].
    pub fn burst_after(
        &mut self,
        wait: f32,
        effect: Effect,
        pos: Vec3,
        dir: Vec3,
        strength: f32,
        tint: Vec3,
    ) {
        let sound = pos.is_finite() && dir.is_finite() && tint.is_finite();
        // A strength that is no number is none.
        if !sound || strength.max(0.0) == 0.0 || self.asked.len() >= MOST_ASKED {
            return;
        }
        self.asked.push(Asked {
            effect,
            pos,
            dir: dir.try_normalize().unwrap_or(Vec3::Y),
            strength: strength.min(STRONGEST),
            tint,
            // A wait that is no number is none.
            wait: wait.max(0.0),
        });
    }

    /// Whether something that happens `rate` times a second, at no set
    /// moment, happens in a tick of `dt`.
    pub fn due(&mut self, rate: f32, dt: f32) -> bool {
        self.rng.chance(rate * dt)
    }

    /// A number from `lo` to `hi`, for where to put something.
    pub fn between(&mut self, lo: f32, hi: f32) -> f32 {
        self.rng.range(lo, hi)
    }

    /// Lets everything go: the player is on another floor.
    pub fn clear(&mut self) {
        self.live.clear();
        self.stains.clear();
        self.asked.clear();
        self.shown.clear();
    }

    /// The walls of the floor the player is on are bent as `rock` has it,
    /// or not at all: what is on them is laid anew.
    pub fn bend(&mut self, rock: Option<Rock>) {
        self.stains.bend(rock);
    }

    /// A pool of what `effect` throws spreads over the floor at `pos`,
    /// `across` tiles wide when it is done. Whether the player sees it or
    /// not: it is there when they come.
    fn pool(&mut self, grid: &impl TileGrid, effect: Effect, pos: Vec2, across: f32) {
        let hue = colour(*self.rng.pick(&effect.def().colours)) * WET;
        self.stains
            .pool(grid, &mut self.rng, (effect, hue), pos, across);
    }

    /// The world is standing still: everything is drawn where it is until
    /// the next [`Particles::step`].
    pub fn hold(&mut self) {
        self.still = true;
    }

    /// One tick: everything flies on, and what was asked for since the last
    /// and has waited its time is thrown, if it is near `eye` and in plain
    /// sight of it.
    pub fn step(&mut self, grid: &impl TileGrid, eye: Vec3, dt: f32) {
        self.still = false;
        self.stains.tick(grid, dt);
        let (stains, rng) = (&mut self.stains, &mut self.rng);
        self.live.retain_mut(|p| fly(p, grid, eye, dt, stains, rng));
        for i in 0..self.asked.len() {
            self.asked[i].wait -= dt;
            let ask = self.asked[i];
            if ask.wait > 0.0 {
                continue;
            }
            if ask.pos.distance(eye) <= FAR && line_of_sight(grid, ground(eye), ground(ask.pos)) {
                self.throw(grid, ask);
            }
        }
        self.asked.retain(|ask| ask.wait > 0.0);
    }

    /// Throws the flecks of one burst.
    fn throw(&mut self, grid: &impl TileGrid, ask: Asked) {
        let def = ask.effect.def();
        let count = (def.count * ask.strength + self.rng.unit()) as usize;
        let (side, over) = ask.dir.any_orthonormal_pair();
        let haste = 0.8 + 0.2 * ask.strength;
        let glow = match (def.look, def.landing) {
            (_, Landing::Stains { .. }) => WET,
            (Look::Lit, _) => PAINT,
            (Look::Glow(bright) | Look::Puff(bright), _) => bright,
        };
        for _ in 0..count {
            let rng = &mut self.rng;
            // Anywhere on the cap of a ball round the way it is thrown.
            let cos = rng.range(def.spread.cos(), 1.0);
            let sin = (1.0 - cos * cos).max(0.0).sqrt();
            let (s, c) = rng.range(0.0, TAU).sin_cos();
            let dir = ask.dir * cos + (side * c + over * s) * sin;
            let mut jitter = || rng.range(-def.from, def.from);
            let start = ask.pos + Vec3::new(jitter(), 0.6 * jitter(), jitter());
            // Never from inside a wall it happened beside.
            let (x, z) = tile(start);
            let start = if grid.blocks(x, z) { ask.pos } else { start };
            let pos = Vec3::new(start.x, start.y.max(0.01), start.z);
            let life = rng.range(def.life.0, def.life.1);
            let fleck = Particle {
                effect: ask.effect,
                pos,
                prev: pos,
                vel: dir * (rng.range(def.speed.0, def.speed.1) * haste),
                colour: colour(*rng.pick(&def.colours)) * ask.tint * glow,
                size: rng.range(def.size.0, def.size.1),
                roll: rng.range(0.0, TAU),
                age: 0.0,
                life,
                lying: false,
                seen: true,
                look_in: 1 + rng.below(usize::from(LOOK_AGAIN)) as u8,
            };
            if self.live.len() < MOST {
                self.live.push(fleck);
                self.next = 0;
            } else {
                // The list is in the order they were thrown.
                self.live[self.next] = fleck;
                self.next = (self.next + 1) % MOST;
            }
        }
    }

    /// Adds every fleck in sight of `eye`, looking along `forward`, to
    /// `scene`, `alpha` of the way through the last tick. `brightness` (0
    /// to 1) dims those that glow, for fades.
    pub fn draw(
        &self,
        scene: &mut Scene,
        models: &ModelSet,
        eye: Vec3,
        forward: Vec2,
        alpha: f32,
        brightness: f32,
    ) {
        self.stains.draw(scene, models, eye, forward);
        let mesh = models.id(Model::Fleck);
        let drop = models.id(Model::Stain(Blot::Drop));
        let alpha = if self.still { 1.0 } else { alpha };
        for p in self.live.iter().filter(|p| p.seen) {
            let at = p.prev.lerp(p.pos, alpha);
            let to_eye = eye - at;
            let off = to_eye.length();
            if !(NEAR..=FAR).contains(&off) || ground(to_eye).dot(forward) > 0.0 {
                continue;
            }
            let share = p.share();
            // Light can fade; a solid thing cannot, so it dwindles.
            match p.effect.def().look {
                Look::Lit if share > 0.0 => {
                    let mesh = match p.effect.def().landing {
                        Landing::Stains { .. } => drop,
                        _ => mesh,
                    };
                    scene.draw(mesh, pose(p, at, to_eye / off, off, share), p.colour);
                }
                Look::Lit => {}
                Look::Glow(_) => {
                    let tint = p.colour * (share * brightness);
                    scene.draw_fire(mesh, pose(p, at, to_eye / off, off, 1.0), tint);
                }
                Look::Puff(_) => {
                    let along = -ground(to_eye / off).dot(forward);
                    // Dust off a wall is behind whoever is before it.
                    let middle = match p.effect {
                        Effect::Powder => ((along - PARTS) / (1.0 - PARTS)).clamp(0.0, 1.0),
                        _ => 0.0,
                    };
                    let (wide, light) = p.puff(middle);
                    let near = ((off - NEAR) / PUFF_NEAR).min(1.0);
                    let tint = p.colour * light * (near * brightness);
                    let puff = models.id(Model::Fire(Blaze::Smoke));
                    scene.draw_fire(puff, pose(p, at, to_eye / off, off, wide / PUFF), tint);
                }
            }
        }
    }

    /// How many there are.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.live.len()
    }

    /// How many there are of `effect`, thrown or only asked for.
    #[cfg(test)]
    pub fn count(&self, effect: Effect) -> usize {
        let live = self.live.iter().filter(|p| p.effect == effect).count();
        live + self.asked.iter().filter(|a| a.effect == effect).count()
    }
}

/// Moves one fleck on by a tick. False once it is done with, one that left
/// its mark among them.
fn fly(
    p: &mut Particle,
    grid: &impl TileGrid,
    eye: Vec3,
    dt: f32,
    stains: &mut Stains,
    rng: &mut Rng,
) -> bool {
    p.age += dt;
    if p.age >= p.life {
        return false;
    }
    p.prev = p.pos;
    p.look_in -= 1;
    if p.look_in == 0 {
        p.look_in = LOOK_AGAIN;
        p.seen = p.pos.distance(eye) <= FAR && line_of_sight(grid, ground(eye), ground(p.pos));
        // What flies unseen is let go; what lies unseen may be come back to.
        if !p.seen && !p.lying {
            return false;
        }
    }
    if p.lying {
        return true;
    }
    let def = p.effect.def();
    p.vel.y -= def.gravity * dt;
    p.vel *= (1.0 - def.drag * dt).max(0.0);
    let next = p.pos + p.vel * dt;
    let (x, z) = tile(next);
    if grid.blocks(x, z) {
        if wall_met(grid, p.pos, next).is_some_and(|met| stains.splat(grid, rng, p, met)) {
            return false;
        }
        // Off the wall, and down it.
        p.vel.x *= -WALL_BOUNCE;
        p.vel.z *= -WALL_BOUNCE;
        p.pos.y = next.y;
    } else {
        p.pos = next;
    }
    if p.pos.y > 0.0 {
        return true;
    }
    match def.landing {
        Landing::Gone => false,
        Landing::Stains { .. } => {
            let at = Vec3::new(p.pos.x, 0.0, p.pos.z);
            stains.splat(grid, rng, p, (at, Vec3::Y));
            false
        }
        Landing::Lies { seconds, wide } => {
            p.pos.y = LIE + LIE_SPREAD * (p.roll / TAU);
            p.vel = Vec3::ZERO;
            p.size *= wide;
            p.lying = true;
            p.age = 0.0;
            // Not all gone at once.
            p.life = seconds * (0.75 + 0.5 * (p.roll / TAU));
            true
        }
    }
}

/// Where a fleck at `at` is drawn and how it is turned: flat on the floor if
/// it lies there, else facing the eye, which is `off` away along the unit
/// vector `to_eye`. `share` is how much of its size it has.
fn pose(p: &Particle, at: Vec3, to_eye: Vec3, off: f32, share: f32) -> Mat4 {
    let def = p.effect.def();
    let (s, c) = p.roll.sin_cos();
    let (face, up) = if p.lying {
        (Vec3::Y, Vec3::new(s, 0.0, c))
    } else {
        // Along its flight if it is a streak, else turned as it happens.
        let flight = (p.vel - to_eye * p.vel.dot(to_eye)).try_normalize();
        let up = flight.filter(|_| def.streak > 0.0).unwrap_or_else(|| {
            let (side, over) = to_eye.any_orthonormal_pair();
            side * c + over * s
        });
        (to_eye, up)
    };
    let left = face.cross(up);
    let tall = p.size * def.long + p.vel.length() * def.streak;
    // However near it comes, it hides next to nothing. (A puff is thin.)
    let most = match p.effect {
        Effect::Grain => WIDEST * DRAWN_OUT,
        _ => WIDEST,
    };
    let held = |long: f32| (most * off / long).min(1.0);
    let (wide, tall) = match (def.look, def.landing) {
        (Look::Puff(_), _) => (p.size, tall),
        // A drop near by is only drawn out less: thinner, it would be lost.
        (_, Landing::Stains { .. }) => (p.size * held(p.size), tall * held(tall)),
        _ => {
            let held = held(tall.max(p.size));
            (p.size * held, tall * held)
        }
    };
    Mat4::from_cols(
        (left * (wide * share)).extend(0.0),
        (up * (tall * share)).extend(0.0),
        left.cross(up).extend(0.0),
        at.extend(1.0),
    )
}

#[cfg(test)]
mod tests;
