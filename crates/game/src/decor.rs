//! What stands and gathers in the dungeon besides its enemies and chests:
//! barrels, crates and urns to smash open, old rotten furniture, and the
//! cobwebs, dust, rubble and bones of a place nobody keeps.

// Nothing places or breaks them yet.
#![allow(dead_code)]

use crate::models::Model;

/// A thing that stands on the floor and can be smashed. Solid until it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropKind {
    Barrel,
    Crate,
    Urn,
    Table,
    Chair,
    Shelf,
}

/// What a prop is made of: how it sounds and what it leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stuff {
    Wood,
    Clay,
}

impl PropKind {
    pub const ALL: [PropKind; 6] = [
        PropKind::Barrel,
        PropKind::Crate,
        PropKind::Urn,
        PropKind::Table,
        PropKind::Chair,
        PropKind::Shelf,
    ];

    /// Its model while it stands.
    pub fn model(self) -> Model {
        match self {
            PropKind::Barrel => Model::Barrel,
            PropKind::Crate => Model::Crate,
            PropKind::Urn => Model::Urn,
            PropKind::Table => Model::Table,
            PropKind::Chair => Model::Chair,
            PropKind::Shelf => Model::Shelf,
        }
    }

    pub fn stuff(self) -> Stuff {
        match self {
            PropKind::Urn => Stuff::Clay,
            _ => Stuff::Wood,
        }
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
        match self {
            PropKind::Barrel => 0.19,
            PropKind::Crate => 0.24,
            PropKind::Urn => 0.15,
            PropKind::Table => 0.3,
            PropKind::Chair => 0.15,
            PropKind::Shelf => 0.3,
        }
    }

    /// How many blows it takes to smash: a light swing or a shot is one, a
    /// finisher or a heavy two.
    pub fn blows(self) -> u8 {
        match self {
            PropKind::Table | PropKind::Shelf => 2,
            _ => 1,
        }
    }

    /// Whether something may be inside: the barrel, the crate and the urn.
    pub fn holds_loot(self) -> bool {
        matches!(self, PropKind::Barrel | PropKind::Crate | PropKind::Urn)
    }
}
