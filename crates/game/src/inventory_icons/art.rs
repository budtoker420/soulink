//! The marks drawn by hand, 24 x 24, a letter a pixel
//! ([`crate::pixel_art::ink`] says which colour a letter is), and two
//! small ones, 12 x 12, for a line of text. Each keeps a pixel clear of its
//! edges for the outline.

use super::{Art, Small};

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
