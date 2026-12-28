//! Pictures written out a letter a pixel ([`crate::pixel_art::ink`] says
//! which colour a letter is): the sight elixir small, 12 x 12, for a line of
//! text, and the two rests' marks for the HUD, 16 x 16.

use super::Small;

/// A mark for the HUD's own small wells.
pub(crate) type Mark = [&'static str; 16];

/// The short rest: a low fire on crossed logs, enough to sit by.
pub(crate) const LOW_FIRE: Mark = [
    "................",
    "........E.......",
    ".......EE.......",
    ".......EEE......",
    ".....E.EEE......",
    ".....EEEYEE.....",
    "....EEEYYEE.E...",
    "....EEYYYYEEE...",
    "....EEYHHYYEE...",
    "....eEYHHYYEe...",
    ".....eEYYYEe....",
    "..W...eeeee..W..",
    "..wWWW....WWWw..",
    ".....wWWWWw.....",
    "..wWWWw..wWWWw..",
    "..ww........ww..",
];

/// The long rest: the moon and a star or two, a night slept through.
pub(crate) const NIGHT: Mark = [
    "................",
    ".....BBBB.......",
    "...BBBBb........",
    "..BBBBb.....Y...",
    "..BBBb.....YHY..",
    ".BBBBb......Y...",
    ".BBBb...........",
    ".BBBb....H......",
    ".BBBb...........",
    ".BBBBb..........",
    ".BBBBBb......B..",
    "..BBBBBbbbbBBB..",
    "..bBBBBBBBBBBb..",
    "...bBBBBBBBBb...",
    ".....bbbbbb.....",
    "................",
];

/// The sight elixir, small enough to sit by its time.
pub(super) const VIAL_SMALL: Small = [
    "............",
    "....KWw.....",
    "...CCCCC....",
    "....ccc.....",
    "....ccc.....",
    "....HHH.....",
    "....VVv.....",
    "....BdB.....",
    "....VVv.....",
    "....VVv.....",
    "....vvv.....",
    "............",
];
