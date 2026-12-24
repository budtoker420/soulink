//! The marks drawn by hand, 24 x 24, a letter a pixel
//! ([`crate::pixel_art::ink`] says which colour a letter is), and two
//! small ones, 12 x 12, for a line of text. Each keeps a pixel clear of its
//! edges for the outline. The two rests' marks for the HUD, 16 x 16, are
//! here as well.

use super::{Art, Small};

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

/// Experience: a four-pointed star.
pub(super) const STAR: Art = [
    "........................",
    "........................",
    "...........oo...........",
    "..........oYgo..........",
    "..........oYgo..........",
    "..........oYgo..........",
    ".......o.oYGGgo.o.......",
    "......ogooYGGgoogo......",
    ".......oYYGGGGYgo.......",
    "......ooYGGGGGGgoo......",
    "...oooYYGGYYYYGGYgooo...",
    "..oYYYGGGGYHYYGGGGYYgo..",
    "..ogggGGGGYYYYGGGGgggo..",
    "...oooggGGYYYYGGggooo...",
    "......ooYGGGGGGgoo......",
    ".......oggGGGGggo.......",
    "......ogooYGGgoogo......",
    ".......o.ogGGgo.o.......",
    "..........oYgo..........",
    "..........oYgo..........",
    "..........oggo..........",
    "...........oo...........",
    "........................",
    "........................",
];

/// Health: a heart.
pub(super) const HEART: Art = [
    "........................",
    "........................",
    "......ooo......ooo......",
    "....ooRRroo..ooRRroo....",
    "...oRRRRRRrooRRRRRRro...",
    "..oRRRPPRRRRRRRRRRRRro..",
    "..oRRPPRRRRRRRRRRRRRro..",
    ".oRRRPRRRRRRRRRRRRRRRro.",
    ".orRRRRRRRRRRRRRRRRRRro.",
    "..oRRRRRRRRRRRRRRRRRro..",
    "..oRRRRRRRRRRRRRRRRRro..",
    "..orRRRRRRRRRRRRRRRrro..",
    "...orRRRRRRRRRRRRRrro...",
    "....orRRRRRRRRRRRrro....",
    ".....orRRRRRRRRRrro.....",
    "......orRRRRRRRrro......",
    ".......oRRRRRRrro.......",
    ".......orRRRRrrro.......",
    "........orRRrrro........",
    ".........orrrro.........",
    "..........orro..........",
    "...........oo...........",
    "........................",
    "........................",
];

/// Mana: a drop.
pub(super) const DROP: Art = [
    "........................",
    "...........oo...........",
    "..........oMmo..........",
    "..........oMmo..........",
    ".........oMMMmo.........",
    ".........oMMMmo.........",
    "........oMMMMMmo........",
    "........oMMMMMmo........",
    ".......oMMMMMMMmo.......",
    "......oMMMMMMMMMmo......",
    "......oMMMMMMMMMmo......",
    ".....oMMMMMMMMMMMmo.....",
    ".....oMMMFMMMMMMMmo.....",
    "....oMMMFFMMMMMMMMmo....",
    "....oMMMFMMMMMMMMMmo....",
    "....oMMMFMMMMMMMMmmo....",
    "....omMMMMMMMMMMmmmo....",
    ".....oMMMMMMMMMmmmo.....",
    ".....omMMMMMMMmmmmo.....",
    "......omMMMMMmmmmo......",
    ".......ommMMmmmmo.......",
    "........oommmmoo........",
    "..........oooo..........",
    "........................",
];

/// Coin: a heap of it.
pub(super) const COINS: Art = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "....ooooooooo...........",
    "..ooGGGGGGGGGoo.........",
    ".oGGYYYYYYYGGGGo........",
    ".oGGGYYYYYYGGGGo........",
    ".ogGGGGGGGGGGGgo........",
    ".oggggGGGGGggggo.o......",
    ".oGgggggggggggGooYooo...",
    ".ogGGGgggggGGGYYYYgggo..",
    ".ogggGGGGGGGgYYGGGGGggo.",
    ".oGggggggggggYGGGGGGGgo.",
    ".ogGGgggggggGYGGgggGGgo.",
    ".oggGGGGGGGGYYGGgggGGggo",
    ".oGgggggggggggGGgggGGgo.",
    ".oGGggggggggggGGGGGGGgo.",
    ".ogGGGGGGGGGGggGGGGGggo.",
    ".ogggggGGGgggggggggggo..",
    "..ogggggggggggooogooo...",
    "...oooogggoooo...o......",
    ".......ooo..............",
];

/// Coin, small enough to sit in a line of text.
pub(super) const COINS_SMALL: Small = [
    "............",
    "............",
    "...GGGG.....",
    "..GYYYGg....",
    "..gGGGgg....",
    "..GYYYGgGG..",
    "..gGGGgGYYG.",
    "..GYYYGGYGG.",
    "..gGGGgGGGg.",
    "..GYYYGgGgg.",
    "..gGGGgggg..",
    "...gggg.....",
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
