//! [Town] (spec 4.1b): the safe hub between layers. Who stands in it and
//! what stands in it; the place itself is laid out by hand.

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use engine::glam::Vec2;

/// Someone in [Town] the player can deal with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Buys and sells consumables, weapons and armour.
    Merchant,
    /// Teaches the class's perks and skills, for coin.
    Trainer,
}

impl Role {
    pub const ALL: [Role; 2] = [Role::Merchant, Role::Trainer];

    pub fn name(self) -> &'static str {
        match self {
            Role::Merchant => "Merchant",
            Role::Trainer => "Trainer",
        }
    }
}

/// One of the townsfolk, standing where they always stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Npc {
    pub role: Role,
    /// Ground position in tile units.
    pub pos: Vec2,
    /// Radians; 0 faces north, positive turns right (as the player's yaw).
    pub yaw: f32,
}

/// How close to the centre of one of the townsfolk the player's own centre
/// may come: they are solid, and this is their radius.
pub const NPC_RADIUS: f32 = 0.3;

/// A thing that stands in [Town] and is not the dungeon's: solid, never
/// smashed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FixtureKind {
    /// The merchant's stall: a counter of goods under an awning. About one
    /// tile wide; its front faces the way its yaw points.
    Stall,
    /// The trainer's practice post: a battered wooden dummy on a stake.
    Dummy,
    /// An iron fire bowl on a stand, burning: it lights the place round it.
    Brazier,
}

impl FixtureKind {
    pub const ALL: [FixtureKind; 3] =
        [FixtureKind::Stall, FixtureKind::Dummy, FixtureKind::Brazier];

    /// The radius of the circle that keeps the player out of it.
    pub fn radius(self) -> f32 {
        match self {
            FixtureKind::Stall => 0.45,
            FixtureKind::Dummy => 0.22,
            FixtureKind::Brazier => 0.25,
        }
    }
}

/// A fixture standing where it always stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fixture {
    pub kind: FixtureKind,
    /// Ground position in tile units.
    pub pos: Vec2,
    /// Radians; 0 faces north, positive turns right.
    pub yaw: f32,
}

/// A portal between the dungeon and [Town] (spec 4.1a): a standing ring of
/// light the player steps up to and uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portal {
    /// Ground position in tile units.
    pub pos: Vec2,
    /// Radians; the way its face looks.
    pub yaw: f32,
    /// Seconds since it opened: it tears open over [`PORTAL_OPEN_TIME`].
    pub age: f32,
}

/// Seconds a portal takes to open fully.
pub const PORTAL_OPEN_TIME: f32 = 1.2;

impl Portal {
    /// How far open it is, 0 to 1.
    pub fn open(&self) -> f32 {
        (self.age / PORTAL_OPEN_TIME).clamp(0.0, 1.0)
    }
}
