//! The strata: what each layer of the dungeon was cut from and built for.
//!
//! A layer of five floors lies in one [`Stratum`], and the strata follow
//! each other down, over and over, for as long as anyone goes on. Each is
//! one row ([`Stratum::def`]) that says what its walls, floors and
//! ceilings are made of, what hangs in its air, how its torches burn, what
//! its rooms were and what gathers in them. Nothing here changes the shape
//! of a floor: the generator lays every stratum out alike.
//!
//! A floor is not all one stone. A room may be finished otherwise than the
//! passages round it by what it was ([`Theme`]), and in a layer's last
//! floors the ruined rooms have broken through into the stratum below.

use engine::glam::Vec3;

use crate::{
    decor::{Gathers, Theme},
    textures::layer,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stratum {
    /// Rough brown masonry under heavy beams: somebody's cellars, once.
    Cellars,
    /// Pale dressed stone, laid to last, for the dead.
    Crypt,
    /// Living rock, damp and mossy, that nobody built.
    Caves,
    /// Black stone split by the heat under it.
    BurningDeep,
}

/// What a tile's surroundings are made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    /// Texture layers that fit beside each other on every side.
    pub walls: [u32; 3],
    pub floors: [u32; 3],
    pub ceiling: u32,
    /// What all of it is multiplied by.
    pub tint: Vec3,
    /// What its floor is multiplied by besides.
    pub floor_tint: Vec3,
    /// Whether timber beams cross the ceiling.
    pub beams: bool,
    /// Whether it is living rock, whose walls and roof are bent out of the
    /// square ([`crate::rock`]).
    pub rough: bool,
}

/// All there is to say of one stratum.
#[derive(Debug, Clone, Copy)]
pub struct StratumDef {
    /// As the banner names it to whoever arrives.
    pub name: &'static str,
    /// Its passages, and every room that has no finish of its own.
    pub stone: Finish,
    /// The faint light everything gets, linear RGB.
    pub ambient: Vec3,
    /// What distance fades into, and where it begins and ends.
    pub fog_color: Vec3,
    pub fog_start: f32,
    pub fog_end: f32,
    /// The colour its wall torches throw, linear RGB.
    pub torch_light: Vec3,
    /// What has become of the boards of the rooms people lived in: what
    /// they are multiplied by.
    pub boards: Vec3,
    /// How often a room was a store, quarters, a crypt or a ruin.
    pub rooms: [f32; 4],
    /// What the litter of its rooms and passages is multiplied by.
    pub litter: Gathers,
    /// How often a trap here is each [`crate::traps::TrapKind`]: darts,
    /// spikes, a flame jet or a gas vent.
    pub traps: [f32; 4],
}

const CELLAR_STONE: Finish = Finish {
    walls: layer::WALLS,
    floors: layer::FLOORS,
    ceiling: layer::CEILING,
    tint: Vec3::ONE,
    floor_tint: Vec3::ONE,
    beams: true,
    rough: false,
};
const CRYPT_STONE: Finish = Finish {
    walls: layer::CRYPT_WALLS,
    floors: layer::CRYPT_FLOORS,
    ceiling: layer::CRYPT_CEILING,
    tint: Vec3::ONE,
    floor_tint: Vec3::ONE,
    beams: false,
    rough: false,
};
const CAVE_ROCK: Finish = Finish {
    walls: layer::CAVE_WALLS,
    floors: layer::CAVE_FLOORS,
    ceiling: layer::CAVE_CEILING,
    // Its painted rock is the darkest stone there is, and its torches the
    // fewest: lifted, so that what light there is shows it.
    tint: Vec3::splat(1.5),
    floor_tint: Vec3::splat(1.35),
    beams: false,
    rough: true,
};
const DEEP_STONE: Finish = Finish {
    walls: layer::DEEP_WALLS,
    floors: layer::DEEP_FLOORS,
    ceiling: layer::DEEP_CEILING,
    tint: Vec3::ONE,
    floor_tint: Vec3::ONE,
    beams: false,
    rough: false,
};

const CELLARS: StratumDef = StratumDef {
    name: "The Cellars",
    stone: CELLAR_STONE,
    ambient: crate::world::AMBIENT,
    fog_color: crate::world::FOG_COLOR,
    fog_start: crate::world::FOG_START,
    fog_end: crate::world::FOG_END,
    torch_light: crate::torches::TORCH_LIGHT,
    boards: Vec3::ONE,
    rooms: [30.0, 26.0, 20.0, 24.0],
    litter: Gathers {
        corner_web: 1.0,
        span_web: 1.0,
        dust: 1.0,
        rubble: 1.0,
        bones: 1.0,
    },
    traps: [50.0, 38.0, 6.0, 6.0],
};

/// Still, dry and old: the palest fire, webs in every corner and the dead
/// lying about.
const CRYPT: StratumDef = StratumDef {
    name: "The Crypt",
    stone: CRYPT_STONE,
    ambient: Vec3::new(0.0152, 0.0149, 0.0140),
    fog_color: Vec3::new(0.0040, 0.0040, 0.0038),
    fog_start: 1.0,
    fog_end: 14.0,
    torch_light: Vec3::new(1.0, 0.72, 0.45),
    // Dried out and grey with dust.
    boards: Vec3::new(0.80, 0.88, 0.98),
    rooms: [18.0, 16.0, 46.0, 20.0],
    litter: Gathers {
        corner_web: 1.2,
        span_web: 1.3,
        dust: 1.4,
        rubble: 0.7,
        bones: 2.5,
    },
    traps: [40.0, 40.0, 0.0, 20.0],
};

/// Damp and close: a green cast to the dark, which comes nearer.
const CAVES: StratumDef = StratumDef {
    name: "The Caves",
    stone: CAVE_ROCK,
    ambient: Vec3::new(0.0149, 0.0152, 0.0118),
    fog_color: Vec3::new(0.0034, 0.0042, 0.0030),
    fog_start: 0.5,
    fog_end: 12.0,
    torch_light: Vec3::new(1.0, 0.68, 0.32),
    // Damp, going green.
    boards: Vec3::new(0.66, 0.80, 0.62),
    rooms: [28.0, 18.0, 12.0, 42.0],
    litter: Gathers {
        corner_web: 0.6,
        span_web: 0.6,
        dust: 0.4,
        rubble: 3.0,
        bones: 1.2,
    },
    traps: [15.0, 45.0, 0.0, 40.0],
};

/// The one light here that is not fire is the heat in the ground
/// (docs/ART.md 2.4), and it owns the place: the dark itself is red.
const BURNING_DEEP: StratumDef = StratumDef {
    name: "The Burning Deep",
    stone: DEEP_STONE,
    ambient: Vec3::new(0.0230, 0.0130, 0.0094),
    fog_color: Vec3::new(0.0092, 0.0032, 0.0018),
    fog_start: 1.0,
    fog_end: 13.0,
    torch_light: Vec3::new(1.0, 0.56, 0.26),
    // Charred.
    boards: Vec3::new(0.40, 0.42, 0.46),
    rooms: [24.0, 14.0, 26.0, 36.0],
    litter: Gathers {
        corner_web: 0.15,
        span_web: 0.1,
        dust: 1.2,
        rubble: 2.2,
        bones: 2.0,
    },
    traps: [8.0, 10.0, 60.0, 40.0],
};

/// From this floor of a layer down, its ruined rooms have broken through
/// into the stratum below.
const BREAKS_THROUGH: u32 = 3;

impl Stratum {
    /// Every stratum, in the order they are declared, which is the order
    /// they lie in.
    pub const ALL: [Stratum; 4] = [
        Stratum::Cellars,
        Stratum::Crypt,
        Stratum::Caves,
        Stratum::BurningDeep,
    ];

    /// The stratum's row.
    pub const fn def(self) -> &'static StratumDef {
        match self {
            Stratum::Cellars => &CELLARS,
            Stratum::Crypt => &CRYPT,
            Stratum::Caves => &CAVES,
            Stratum::BurningDeep => &BURNING_DEEP,
        }
    }

    /// The stratum the floor at `depth` lies in.
    pub fn at(depth: u32) -> Stratum {
        let layer = dungeon::layer_number(depth) as usize - 1;
        Stratum::ALL[layer % Stratum::ALL.len()]
    }

    /// The one under it, which under the last is the first again.
    pub fn below(self) -> Stratum {
        Stratum::ALL[(self as usize + 1) % Stratum::ALL.len()]
    }
}

/// What a tile on the floor at `depth` is finished in: one of a room that
/// was `room`, or of a passage.
pub fn finish(depth: u32, room: Option<Theme>) -> Finish {
    let stratum = Stratum::at(depth);
    let stone = stratum.def().stone;
    let breaks = dungeon::layer_position(depth) >= BREAKS_THROUGH;
    match room {
        // The dead are laid in dressed stone wherever they lie.
        Some(Theme::Crypt) => Finish {
            tint: stone.tint,
            ..CRYPT_STONE
        },
        // Boards where people lived, as the place has left them.
        Some(Theme::Quarters) => Finish {
            floors: layer::BOARD_SET,
            floor_tint: stratum.def().boards,
            ..stone
        },
        Some(Theme::Ruin) if breaks => stratum.below().def().stone,
        // The paving has gone and the earth shows.
        Some(Theme::Ruin) => Finish {
            floors: layer::CAVE_FLOORS,
            ..stone
        },
        Some(Theme::Store | Theme::Hoard | Theme::Arena) | None => stone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stratum_is_listed_once_in_the_order_it_is_declared() {
        let count = |s: Stratum| match s {
            Stratum::Cellars | Stratum::Crypt | Stratum::Caves | Stratum::BurningDeep => 4,
        };
        assert_eq!(Stratum::ALL.len(), count(Stratum::ALL[0]));
        for (i, s) in Stratum::ALL.into_iter().enumerate() {
            assert_eq!(s as usize, i);
        }
    }

    #[test]
    fn a_layer_lies_in_one_stratum_and_the_next_in_the_next() {
        for depth in 1..=5 {
            assert_eq!(Stratum::at(depth), Stratum::Cellars);
            assert_eq!(Stratum::at(depth + 5), Stratum::Crypt);
            assert_eq!(Stratum::at(depth + 10), Stratum::Caves);
            assert_eq!(Stratum::at(depth + 15), Stratum::BurningDeep);
            assert_eq!(Stratum::at(depth + 20), Stratum::Cellars);
        }
        for depth in 1..60 {
            assert_eq!(Stratum::at(depth + 5), Stratum::at(depth).below());
        }
    }

    #[test]
    fn no_two_strata_share_a_name_a_stone_or_an_air() {
        for a in Stratum::ALL {
            for b in Stratum::ALL.into_iter().filter(|&b| b != a) {
                let (x, y) = (a.def(), b.def());
                assert_ne!(x.name, y.name);
                assert_ne!(x.ambient, y.ambient);
                assert_ne!(x.torch_light, y.torch_light);
                for l in x.stone.walls {
                    assert!(!y.stone.walls.contains(&l), "{a:?} {b:?}");
                }
                for l in x.stone.floors {
                    assert!(!y.stone.floors.contains(&l), "{a:?} {b:?}");
                }
                assert_ne!(x.stone.ceiling, y.stone.ceiling);
            }
        }
    }

    #[test]
    fn every_stratum_is_dark_and_warm_and_lit_by_fire() {
        let luminance = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
        for s in Stratum::ALL {
            let d = s.def();
            // The ceilings the Cellars are held to in `world`.
            assert!(luminance(d.ambient) <= 0.015, "{s:?}");
            assert!(luminance(d.fog_color) <= 0.005, "{s:?}");
            assert!(luminance(d.fog_color) < 0.5 * luminance(d.ambient), "{s:?}");
            // Never blue, never black.
            for c in [d.ambient, d.fog_color, d.torch_light] {
                assert!(c.min_element() > 0.0 && c.z < c.x && c.z < c.y, "{s:?}");
            }
            assert!(d.torch_light.x > d.torch_light.y, "{s:?}");
            // What is drawn is cut off where the Cellars' fog ends.
            assert!(d.fog_end <= crate::world::FOG_END && d.fog_end - d.fog_start > 10.0);
            assert!(d.rooms.iter().all(|&w| w > 0.0), "{s:?}");
        }
    }

    #[test]
    fn rooms_differ_from_the_passages_and_ruins_break_through_deeper_in() {
        for depth in 1..=20 {
            let s = Stratum::at(depth);
            let passage = finish(depth, None);
            assert_eq!(passage, s.def().stone);
            assert_eq!(finish(depth, Some(Theme::Hoard)), passage);
            assert_eq!(finish(depth, Some(Theme::Quarters)).walls, passage.walls);
            assert_ne!(finish(depth, Some(Theme::Quarters)).floors, passage.floors);
            let ruin = finish(depth, Some(Theme::Ruin));
            if dungeon::layer_position(depth) >= BREAKS_THROUGH {
                assert_eq!(ruin, s.below().def().stone);
            } else {
                assert_eq!(ruin.walls, passage.walls);
            }
        }
    }
}
