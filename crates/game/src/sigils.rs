//! Sigils: the small pictures that stand for a perk, a trait or a passive,
//! and the game's own mark for its window (spec 4.8: no painted art).
//!
//! Each is a 16 x 16 picture written out row by row, a letter a pixel
//! ([`ink`] says which colour a letter is), so the picture can be seen in
//! the source. The caller picks the size of one pixel on screen; a whole
//! number keeps the edges crisp. Drawn as runs of flat rectangles, like
//! the item icons ([`crate::inventory_icons`]), whose [`Style`] they share.

use engine::{Color, Image, Ui};

use crate::{inventory_icons::Style, traits::Trait};

/// Pixels across (and down) a sigil.
pub const GRID: f32 = 16.0;
const SIZE: usize = 16;

/// A picture: sixteen rows of sixteen letters, top to bottom.
type Art = [&'static str; SIZE];

/// Something a sigil stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sigil {
    // The Barbarian's perks.
    ThickHide,
    HeavyHands,
    SecondWind,
    Bulwark,
    // The Ranger's.
    SteadyAim,
    FleetFoot,
    QuickDraw,
    LongWind,
    // The Mage's.
    DeepWell,
    QuickTongue,
    Wellspring,
    ArcaneMastery,
    // The traits.
    Bloodinfused,
    Alexithymia,
    BigGameHunter,
    Powersurge,
    Believer,
    // The Mage's passive.
    CrackedTheBooks,
}

impl Sigil {
    #[cfg(test)]
    pub const ALL: [Sigil; 18] = [
        Sigil::ThickHide,
        Sigil::HeavyHands,
        Sigil::SecondWind,
        Sigil::Bulwark,
        Sigil::SteadyAim,
        Sigil::FleetFoot,
        Sigil::QuickDraw,
        Sigil::LongWind,
        Sigil::DeepWell,
        Sigil::QuickTongue,
        Sigil::Wellspring,
        Sigil::ArcaneMastery,
        Sigil::Bloodinfused,
        Sigil::Alexithymia,
        Sigil::BigGameHunter,
        Sigil::Powersurge,
        Sigil::Believer,
        Sigil::CrackedTheBooks,
    ];

    /// The sigil of the perk or passive called `name`, if it has one.
    pub fn named(name: &str) -> Option<Sigil> {
        Some(match name {
            "Thick Hide" => Sigil::ThickHide,
            "Heavy Hands" => Sigil::HeavyHands,
            "Second Wind" => Sigil::SecondWind,
            "Bulwark" => Sigil::Bulwark,
            "Steady Aim" => Sigil::SteadyAim,
            "Fleet Foot" => Sigil::FleetFoot,
            "Quick Draw" => Sigil::QuickDraw,
            "Long Wind" => Sigil::LongWind,
            "Deep Well" => Sigil::DeepWell,
            "Quick Tongue" => Sigil::QuickTongue,
            "Wellspring" => Sigil::Wellspring,
            "Arcane Mastery" => Sigil::ArcaneMastery,
            "Cracked the Books" => Sigil::CrackedTheBooks,
            _ => return None,
        })
    }

    /// The sigil of a trait.
    pub fn of_trait(t: Trait) -> Sigil {
        match t {
            Trait::Bloodinfused => Sigil::Bloodinfused,
            Trait::Alexithymia => Sigil::Alexithymia,
            Trait::BigGameHunter => Sigil::BigGameHunter,
            Trait::Powersurge => Sigil::Powersurge,
            Trait::Believer => Sigil::Believer,
        }
    }

    fn art(self) -> &'static Art {
        match self {
            Sigil::ThickHide => &THICK_HIDE,
            Sigil::HeavyHands => &HEAVY_HANDS,
            Sigil::SecondWind => &SECOND_WIND,
            Sigil::Bulwark => &BULWARK,
            Sigil::SteadyAim => &STEADY_AIM,
            Sigil::FleetFoot => &FLEET_FOOT,
            Sigil::QuickDraw => &QUICK_DRAW,
            Sigil::LongWind => &LONG_WIND,
            Sigil::DeepWell => &DEEP_WELL,
            Sigil::QuickTongue => &QUICK_TONGUE,
            Sigil::Wellspring => &WELLSPRING,
            Sigil::ArcaneMastery => &ARCANE_MASTERY,
            Sigil::Bloodinfused => &BLOODINFUSED,
            Sigil::Alexithymia => &ALEXITHYMIA,
            Sigil::BigGameHunter => &BIG_GAME_HUNTER,
            Sigil::Powersurge => &POWERSURGE,
            Sigil::Believer => &BELIEVER,
            Sigil::CrackedTheBooks => &CRACKED_THE_BOOKS,
        }
    }
}

/// The letter for a hole: a dark pixel inside a shape (an eye socket, an
/// open mouth). A silhouette leaves it out, so the hole still shows.
const HOLE: u8 = b'd';

/// The colour a letter stands for, as 8-bit sRGB; none for `.`, which is
/// nothing at all. The palette is the item icons' (art direction 2.3,
/// 2.5): dull steel, worn wood and leather, tarnished brass, old bone,
/// blood, and the cold blue of magic. A capital is the lit colour and its
/// small letter the same in shade.
fn ink(letter: u8) -> Option<[u8; 3]> {
    Some(match letter {
        b'S' => [156, 156, 148], // steel
        b's' => [100, 100, 96],
        b'i' => [62, 60, 58],  // iron
        b'W' => [116, 84, 54], // wood
        b'w' => [78, 57, 38],
        b'K' => [142, 108, 70], // hide
        b'L' => [108, 78, 54],  // leather
        b'l' => [72, 52, 38],
        b'G' => [172, 140, 80], // brass
        b'g' => [116, 90, 50],
        b'B' => [198, 186, 152], // bone
        b'b' => [138, 124, 92],
        b'R' => [154, 32, 26], // blood
        b'r' => [102, 24, 18],
        b'P' => [190, 98, 82],  // blood, lit: a tongue, a sheen
        b'M' => [68, 108, 172], // magic
        b'm' => [44, 64, 108],
        b'F' => [152, 178, 206], // frost
        b'T' => [110, 106, 96],  // stone
        b't' => [70, 68, 62],
        b'E' => [214, 124, 44], // ember
        b'e' => [164, 76, 40],
        b'Y' => [240, 204, 130], // the heart of a flame
        b'H' => [212, 210, 196], // a sheen, never pure white
        HOLE => [20, 17, 14],
        _ => return None,
    })
}

/// The runs of one colour along each row of `art`: where a run starts,
/// how many pixels long it is, and its letter.
fn runs(art: &Art) -> impl Iterator<Item = (usize, usize, usize, u8)> + '_ {
    art.iter().enumerate().flat_map(|(y, row)| {
        let row = row.as_bytes();
        let mut x = 0;
        std::iter::from_fn(move || {
            while x < row.len() && ink(row[x]).is_none() {
                x += 1;
            }
            let start = x;
            let letter = *row.get(start)?;
            while x < row.len() && row[x] == letter {
                x += 1;
            }
            Some((start, y, x - start, letter))
        })
    })
}

/// Draws `sigil` with its top-left at (`x`, `y`), `u` screen pixels to
/// each of its own.
pub fn draw(ui: &mut Ui, sigil: Sigil, x: f32, y: f32, u: f32, style: Style) {
    for (gx, gy, len, letter) in runs(sigil.art()) {
        let color = match style {
            Style::Full => ink(letter).map(|[r, g, b]| Color::rgb8(r, g, b)),
            Style::Mono(_) if letter == HOLE => None,
            Style::Mono(c) => Some(c),
        };
        if let Some(color) = color {
            ui.rect(
                x + gx as f32 * u,
                y + gy as f32 * u,
                len as f32 * u,
                u,
                color,
            );
        }
    }
}

/// The game's mark, for its window's title bar and the taskbar: a torch
/// burning in the dark, in a brass frame. `scale` pixels to each of its
/// own, so 2 gives 32 x 32.
pub fn window_icon(scale: u32) -> Image {
    let scale = scale.max(1);
    let side = SIZE as u32 * scale;
    Image::from_fn(side, side, |x, y| {
        let row = TORCH[(y / scale) as usize].as_bytes();
        match ink(row[(x / scale) as usize]) {
            Some([r, g, b]) => [r, g, b, 255],
            None => [0, 0, 0, 0],
        }
    })
}

// The Barbarian's perks.

/// A hide stretched out to dry: harder to bring down.
const THICK_HIDE: Art = [
    "................",
    "..KK........KK..",
    ".KKKK..KK..KKKK.",
    ".LKKKKKKKKKKKKL.",
    "..LKKKKKKKKKKL..",
    "...KKKKKKKKKK...",
    "...KKKlKKKKKK...",
    "...KKKKKKKlKK...",
    "...KKKKKKKKKK...",
    "...KKlKKKKKKK...",
    "...KKKKKKKlKK...",
    "..LKKKKKKKKKKL..",
    ".LKKKKKKKKKKKKL.",
    ".KKKK.LKKL.KKKK.",
    "..KK...LL...KK..",
    "................",
];

/// A mailed fist.
const HEAVY_HANDS: Art = [
    "................",
    "....SSSSSSSSS...",
    "...SHsSHsSHsSS..",
    "..SSSsSSsSSsSS..",
    "..SSSsSSsSSsSS..",
    "..SSSsSSsSSsSS..",
    "..SSSSSSSSSSSS..",
    ".SSSssssssssSS..",
    ".SSSSSSSSSsSSS..",
    ".SSSSSSSSSsSSS..",
    "..SSSSSSSSsSS...",
    "...sSSSSSSSs....",
    "...lLLLLLLLl....",
    "...LLLLLLLLL....",
    "...lLLLLLLLl....",
    "................",
];

/// Gusts of wind, in the colour of the stamina they bring back.
const SECOND_WIND: Art = [
    "................",
    "......GGGG......",
    ".....G....G.....",
    "..........G.....",
    ".gGGGGGGGG......",
    "................",
    "...........GGG..",
    "..............G.",
    "gGGGGGGGGGGGGG..",
    "................",
    "..gGGGGGGG......",
    "..........G.....",
    ".......G..G.....",
    "........GG......",
    "................",
    "................",
];

/// A battlement: what a blow breaks on.
const BULWARK: Art = [
    "................",
    ".TT..TT..TT..TT.",
    ".TT..TT..TT..TT.",
    ".TTTTTTTTTTTTTT.",
    ".TTTtTTTTTtTTTT.",
    ".tttttttttttttt.",
    ".TtTTTTTtTTTTTt.",
    ".TtTTTTTtTTTTTt.",
    ".tttttttttttttt.",
    ".TTTTtTTTTTtTTT.",
    ".TTTTtTTTTTtTTT.",
    ".tttttttttttttt.",
    ".TtTTTTTtTTTTTt.",
    ".TtTTTTTtTTTTTt.",
    ".tttttttttttttt.",
    "................",
];

// The Ranger's perks.

/// A butt with an arrow in the gold.
const STEADY_AIM: Art = [
    "..............RR",
    ".....BBBBBB..RwR",
    "...BBBBBBBBBBwR.",
    "..BBBRRRRRRBwB..",
    "..BBRRRRRRRwBB..",
    ".BBRRRBBBBwRRBB.",
    ".BBRRBBBBwBRRBB.",
    ".BBRRBBGGBBRRBB.",
    ".BBRRBBGGBBRRBB.",
    ".BBRRBBBBBBRRBB.",
    ".BBRRRBBBBRRRBB.",
    "..BBRRRRRRRRBB..",
    "..BBBRRRRRRBBB..",
    "...BBBBBBBBBB...",
    ".....BBBBBB.....",
    "................",
];

/// A boot with a wing at its heel.
const FLEET_FOOT: Art = [
    "................",
    "................",
    "....LLLL....B...",
    "....LLLL...BB...",
    "....LLLL..BBB.B.",
    "....LLLL.BBbBBB.",
    "....LLLLBBbBBB..",
    "....LLLLLbBBB...",
    "....lGLLL.BB....",
    "...LLLLLLL......",
    ".LLLLLLLLLL.....",
    "LLLLLLLLLLL.....",
    "LLLLLLLLLLL.....",
    "lllllllllll.....",
    "................",
    "................",
];

/// An arrow already on its way.
const QUICK_DRAW: Art = [
    "................",
    "................",
    "................",
    "...bbbbbb.......",
    "................",
    "...........S....",
    ".RR........SS...",
    "RRWWWWWWWWWSSSS.",
    "RRWWWWWWWWWSSSS.",
    ".RR........SS...",
    "...........S....",
    "................",
    ".....bbbbbb.....",
    "................",
    "................",
    "................",
];

/// A horn: the breath to sound it long.
const LONG_WIND: Art = [
    "................",
    "................",
    "...........BBBB.",
    "..........BBddB.",
    "..........BBddB.",
    ".........GBBBB..",
    ".........GBBB...",
    "........bBBB....",
    ".......bBBB.....",
    ".....GbBBB......",
    "...bBGBBB.......",
    ".gGbBBB.........",
    ".gG.............",
    "................",
    "................",
    "................",
];

// The Mage's perks.

/// A well, its water the colour of mana.
const DEEP_WELL: Art = [
    "................",
    "..wwwwwwwwwwww..",
    "..wWWWWWWWWWWw..",
    "...W....l...W...",
    "...W....l...W...",
    "...W....l...W...",
    "...W...SSS..W...",
    "...W...SsS..W...",
    "..TTTTTTTTTTTT..",
    ".TTmMMFMMMMMmTT.",
    ".TTTTTTTTTTTTTT.",
    ".TtTTTTtTTTTtTT.",
    ".tttttttttttttt.",
    ".TTTTtTTTTtTTTT.",
    "..TTTTTTTTTTTT..",
    "................",
];

/// A mouth mid-word, and the word it has just let go.
const QUICK_TONGUE: Art = [
    "................",
    ".......FF.......",
    "..F...FHHF...F..",
    ".......FF.......",
    "................",
    "...rRRr..rRRr...",
    "..rRRRRRRRRRRr..",
    ".rRRddddddddRRr.",
    ".rRdBBdBBdBBdRr.",
    ".rRddddddddddRr.",
    ".rRRddPPPPddRRr.",
    "..rRRRPPPPRRRr..",
    "...rRRRRRRRRr...",
    ".....rrrrrr.....",
    "................",
    "................",
];

/// A spring rising out of its basin.
const WELLSPRING: Art = [
    "................",
    ".......FF.......",
    "......FMMF......",
    ".....MM..MM.....",
    "....MM.MM.MM....",
    "...MM..MM..MM...",
    "...M...MM...M...",
    "...F...MM...F...",
    ".......MM.......",
    ".TTTTTTMMTTTTTT.",
    ".TmMMMMMMMMMMmT.",
    ".TTmMMFMMMMMmTT.",
    "..TTTTTTTTTTTT..",
    "....tTTTTTTt....",
    "...tTTTTTTTTt...",
    "................",
];

/// A star of cold light.
const ARCANE_MASTERY: Art = [
    ".......FF.......",
    ".......FF.......",
    ".......MM.......",
    "..F....MM....F..",
    "...M..MFFM..M...",
    "....MMFFFFMM....",
    "....MFFHHFFM....",
    "FFMMFFHHHHFFMMFF",
    "FFMMFFHHHHFFMMFF",
    "....MFFHHFFM....",
    "....MMFFFFMM....",
    "...M..MFFM..M...",
    "..F....MM....F..",
    ".......MM.......",
    ".......FF.......",
    ".......FF.......",
];

// The traits.

/// A drop of blood with a fire lit in it: rage, stored.
const BLOODINFUSED: Art = [
    ".......RR.......",
    ".......RR.......",
    "......RRRR......",
    "......RRRR......",
    ".....RRRRRR.....",
    "....RRRRRRRR....",
    "...RRRRRRRRRR...",
    "...RPRRRRRRRR...",
    "..RRPPRRERRRRr..",
    "..RRPRREERRRRr..",
    "..RRRREYYERRrr..",
    "..RRRREYYERrrr..",
    "...RRRREERrrr...",
    "....RRRRrrrr....",
    "......rrrr......",
    "................",
];

/// A mask with nothing written on it.
const ALEXITHYMIA: Art = [
    "................",
    "....BBBBBBBB....",
    "...BBBBBBBBBB...",
    "..BBBBBBBBBBBB..",
    "..BBBBBBBBBBBB..",
    "..BddddBBddddB..",
    "..BBdddBBdddBB..",
    "..BBBBBBBBBBBB..",
    "..BBBBBbbBBBBB..",
    "..BBBBBbbBBBBB..",
    "..bBBBBBBBBBBb..",
    "...BBBBBBBBBB...",
    "...bBBddddBBb...",
    "....bBBBBBBb....",
    ".....bbbbbb.....",
    "................",
];

/// A stag's skull and antlers: a trophy.
const BIG_GAME_HUNTER: Art = [
    "................",
    "b..b........b..b",
    "b..b.b....b.b..b",
    "bb.b.b....b.b.bb",
    ".bbb.b....b.bbb.",
    "..bbbb....bbbb..",
    "...bbb....bbb...",
    "....BBBBBBBB....",
    "....BBBBBBBB....",
    "....BdBBBBdB....",
    "....BBBBBBBB....",
    ".....BBBBBB.....",
    ".....BBBBBB.....",
    "......BddB......",
    "......BBBB......",
    "................",
];

/// A stroke of lightning.
const POWERSURGE: Art = [
    ".........FFF....",
    "........FHF.....",
    ".......FHF......",
    "......FHF.......",
    ".....FHFM.......",
    "....FHFFFFFFM...",
    "...FFFFFFHFM....",
    "........FHFM....",
    ".......FHFM.....",
    "......FHFM......",
    ".....FHFM.......",
    "....FHFM........",
    "....FFM.........",
    "...FFM..........",
    "...FM...........",
    "................",
];

/// A candle kept burning.
const BELIEVER: Art = [
    "................",
    ".......E........",
    "..G...EYE...G...",
    "......EYE.......",
    "...G...E...G....",
    ".......i........",
    ".....BBBBb......",
    ".....BBBBb......",
    ".....BbBBb......",
    ".....BbBBb......",
    ".....BBBBb......",
    ".....BBBBb......",
    "...GGGGGGGGg....",
    "....gGGGGGg.....",
    "...GGGGGGGGg....",
    "................",
];

// The Mage's passive.

/// An open book, much read.
const CRACKED_THE_BOOKS: Art = [
    "................",
    "................",
    ".BBBBBB..BBBBBB.",
    "lBBBBBBBBBBBBBBl",
    "lBbbbbBwwBbbbbBl",
    "lBBBBBBwwBBBBBBl",
    "lBbbbbBwwBbbbBBl",
    "lBBBBBBwwBBBBBBl",
    "lBbbbBBwwBbbbbBl",
    "lBBBBBBwwBBBBBBl",
    "lBbbbbBwwBMMBBBl",
    "lBBBBBBwwBBBBBBl",
    "lLLLLLLllLLLLLLl",
    ".llllll..llllll.",
    "................",
    "................",
];

/// The game's mark: a torch burning in the dark, framed in brass.
const TORCH: Art = [
    "gGGGGGGGGGGGGGGg",
    "GddddddddddddddG",
    "GddddddEdddddddG",
    "GddddddEEddddddG",
    "GdddddEEYEdddddG",
    "GdddddEYYEdddddG",
    "GddddEEYYEEddddG",
    "GddddEYYYYEddddG",
    "GddddEEYYEEddddG",
    "GdddddEeeEdddddG",
    "GddddddWWddddddG",
    "GdddddsWWsdddddG",
    "GddddddWWddddddG",
    "GddddddwwddddddG",
    "GddddddddddddddG",
    "gGGGGGGGGGGGGGGg",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{items::Class, training, traits};

    #[test]
    fn every_picture_is_sixteen_square_in_known_letters() {
        let mut arts: Vec<&Art> = Sigil::ALL.iter().map(|s| s.art()).collect();
        arts.push(&TORCH);
        for art in arts {
            for row in art {
                assert_eq!(row.len(), SIZE, "{row:?}");
                for &letter in row.as_bytes() {
                    assert!(letter == b'.' || ink(letter).is_some(), "{row:?}");
                }
            }
        }
    }

    #[test]
    fn no_two_sigils_are_the_same_picture() {
        for (i, a) in Sigil::ALL.iter().enumerate() {
            for b in &Sigil::ALL[i + 1..] {
                assert_ne!(a.art(), b.art(), "{a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn every_perk_trait_and_passive_has_a_sigil_of_its_own() {
        let mut seen = Vec::new();
        for class in Class::ALL {
            for def in training::catalogue(class) {
                seen.push(Sigil::named(def.name).unwrap_or_else(|| panic!("{}", def.name)));
            }
            if let Some(passive) = traits::passive(class) {
                seen.push(Sigil::named(passive.name).expect(passive.name));
            }
        }
        seen.extend(Trait::ALL.map(Sigil::of_trait));
        assert_eq!(seen.len(), Sigil::ALL.len());
        for s in Sigil::ALL {
            assert_eq!(seen.iter().filter(|&&t| t == s).count(), 1, "{s:?}");
        }
        assert_eq!(Sigil::named("Something Else"), None);
    }

    #[test]
    fn a_sigil_is_drawn_inside_its_square_and_a_silhouette_keeps_its_holes() {
        for s in Sigil::ALL {
            let covered: usize = runs(s.art()).map(|(_, _, len, _)| len).sum();
            assert!(covered >= 24, "{s:?} is too faint to read");
            for (x, y, len, _) in runs(s.art()) {
                assert!(len >= 1 && x + len <= SIZE && y < SIZE, "{s:?}");
            }
            let quads = |style| {
                let mut ui = Ui::new(64, 64);
                draw(&mut ui, s, 0.0, 0.0, 2.0, style);
                ui.quad_count()
            };
            let holes = runs(s.art()).filter(|r| r.3 == HOLE).count();
            let full = quads(Style::Full);
            assert_eq!(full, runs(s.art()).count(), "{s:?}");
            assert_eq!(quads(Style::Mono(Color::WHITE)), full - holes, "{s:?}");
        }
    }

    #[test]
    fn the_window_icon_is_solid_and_scales_by_whole_pixels() {
        for scale in [1, 2, 4] {
            let icon = window_icon(scale);
            assert_eq!((icon.width, icon.height), (16 * scale, 16 * scale));
            assert!(icon.pixels.iter().all(|p| p[3] == 255));
            // Each of its own pixels is a block of one colour.
            for y in 0..icon.height {
                for x in 0..icon.width {
                    let block = icon.get(x - x % scale, y - y % scale);
                    assert_eq!(icon.get(x, y), block);
                }
            }
        }
        assert_eq!(window_icon(0), window_icon(1));
    }
}
