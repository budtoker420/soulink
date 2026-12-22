//! Sigils: the small pictures that stand for a perk, a trait or a passive,
//! and the game's own mark for its window (spec 4.8: no painted art).
//!
//! Each is a 16 x 16 picture written out row by row, a letter a pixel
//! ([`crate::pixel_art::ink`] says which colour a letter is), so the
//! picture can be seen in the source. On screen it is that picture
//! engraved ([`crate::etching`]): its stairs rounded off, and lit.

use engine::{Color, Image, Ui};

use crate::{
    etching::{self, Cells, Mark},
    pixel_art::{Style, ink},
};

/// Pixels across (and down) a sigil.
pub const GRID: f32 = 16.0;
const SIZE: usize = 16;

/// A picture: sixteen rows of sixteen letters, top to bottom.
type Art = [&'static str; SIZE];

/// Something a sigil stands for. Which perk, trait or passive has which
/// is said in its own row ([`crate::training::PerkDef::sigil`],
/// [`crate::traits::TraitDef::sigil`], [`crate::traits::Passive::sigil`]).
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
    // The active skills ([`crate::skills::Skill`]): the Barbarian's two,
    // the Ranger's, the Mage's.
    Whirl,
    WarCry,
    Volley,
    PiercingShot,
    Nova,
    Blink,
    // The Monk's perks, then its traits.
    StoneBody,
    OpenPalm,
    LightStep,
    Unmoved,
    Ironfist,
    MastersDisciple,
    // The Apprentice's perks, passive and traits.
    HardKnocks,
    ByRote,
    LongHours,
    Masterpiece,
    WeaponSpecialization,
    WellDisciplined,
    SpellSpecialization,
    // The Necromancer's perks, passive and traits.
    GraveCold,
    LastRites,
    BlackWell,
    BlackTongue,
    PutridMagic,
    Gravelord,
    // The Swashbuckler's perks, passive and traits.
    SeaLegs,
    CutAndThrust,
    FullSails,
    TurnedBlade,
    Seadog,
    Captain,
    Parrrley,
    // The Rogue's perks, passive and traits.
    SoftSoles,
    KnifeWork,
    CatchBreath,
    StrongBrew,
    PoisonedWeapon,
    Barter,
    Thief,
}

impl Sigil {
    pub const ALL: &[Sigil] = &[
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
        Sigil::Whirl,
        Sigil::WarCry,
        Sigil::Volley,
        Sigil::PiercingShot,
        Sigil::Nova,
        Sigil::Blink,
        Sigil::StoneBody,
        Sigil::OpenPalm,
        Sigil::LightStep,
        Sigil::Unmoved,
        Sigil::Ironfist,
        Sigil::MastersDisciple,
        Sigil::HardKnocks,
        Sigil::ByRote,
        Sigil::LongHours,
        Sigil::Masterpiece,
        Sigil::WeaponSpecialization,
        Sigil::WellDisciplined,
        Sigil::SpellSpecialization,
        Sigil::GraveCold,
        Sigil::LastRites,
        Sigil::BlackWell,
        Sigil::BlackTongue,
        Sigil::PutridMagic,
        Sigil::Gravelord,
        Sigil::SeaLegs,
        Sigil::CutAndThrust,
        Sigil::FullSails,
        Sigil::TurnedBlade,
        Sigil::Seadog,
        Sigil::Captain,
        Sigil::Parrrley,
        Sigil::SoftSoles,
        Sigil::KnifeWork,
        Sigil::CatchBreath,
        Sigil::StrongBrew,
        Sigil::PoisonedWeapon,
        Sigil::Barter,
        Sigil::Thief,
    ];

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
            Sigil::Whirl => &WHIRL,
            Sigil::WarCry => &WAR_CRY,
            Sigil::Volley => &VOLLEY,
            Sigil::PiercingShot => &PIERCING_SHOT,
            Sigil::Nova => &NOVA,
            Sigil::Blink => &BLINK,
            Sigil::StoneBody => &STONE_BODY,
            Sigil::OpenPalm => &OPEN_PALM,
            Sigil::LightStep => &LIGHT_STEP,
            Sigil::Unmoved => &UNMOVED,
            Sigil::Ironfist => &IRONFIST,
            Sigil::MastersDisciple => &MASTERS_DISCIPLE,
            Sigil::HardKnocks => &HARD_KNOCKS,
            Sigil::ByRote => &BY_ROTE,
            Sigil::LongHours => &LONG_HOURS,
            Sigil::Masterpiece => &MASTERPIECE,
            Sigil::WeaponSpecialization => &WEAPON_SPECIALIZATION,
            Sigil::WellDisciplined => &WELL_DISCIPLINED,
            Sigil::SpellSpecialization => &SPELL_SPECIALIZATION,
            Sigil::GraveCold => &GRAVE_COLD,
            Sigil::LastRites => &LAST_RITES,
            Sigil::BlackWell => &BLACK_WELL,
            Sigil::BlackTongue => &BLACK_TONGUE,
            Sigil::PutridMagic => &PUTRID_MAGIC,
            Sigil::Gravelord => &GRAVELORD,
            Sigil::SeaLegs => &SEA_LEGS,
            Sigil::CutAndThrust => &CUT_AND_THRUST,
            Sigil::FullSails => &FULL_SAILS,
            Sigil::TurnedBlade => &TURNED_BLADE,
            Sigil::Seadog => &SEADOG,
            Sigil::Captain => &CAPTAIN,
            Sigil::Parrrley => &PARRRLEY,
            Sigil::SoftSoles => &SOFT_SOLES,
            Sigil::KnifeWork => &KNIFE_WORK,
            Sigil::CatchBreath => &CATCH_BREATH,
            Sigil::StrongBrew => &STRONG_BREW,
            Sigil::PoisonedWeapon => &POISONED_WEAPON,
            Sigil::Barter => &BARTER,
            Sigil::Thief => &THIEF,
        }
    }
}

impl Sigil {
    /// Its picture as a grid of colours, for [`crate::etching`].
    pub(crate) fn cells(self) -> Cells {
        let rows = self.art().iter();
        Cells {
            across: SIZE,
            cells: rows.flat_map(|row| row.bytes().map(ink)).collect(),
        }
    }
}

/// Draws `sigil` with its top-left at (`x`, `y`), `u` screen pixels to
/// each of its own.
pub fn draw(ui: &mut Ui, sigil: Sigil, x: f32, y: f32, u: f32, style: Style) {
    etching::draw(ui, Mark::Sigil(sigil), x, y, u * GRID, Color::WHITE, style);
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

// The active skills.

/// A blade's path all the way round: the sword, and the bright arc of its
/// swing thinning away behind it.
const WHIRL: Art = [
    "................",
    "....sSSSSSSH....",
    "..sSSHHHHHHHH...",
    ".sSH.......HHS..",
    ".SH.........S...",
    "sS........H.....",
    "sS.......HS...i.",
    "S.......HS....i.",
    "S......HS.....i.",
    "s...G.HS......i.",
    "s....GS.......i.",
    ".s..L.G......i..",
    ".s.L........i...",
    "..G........i....",
    "...ssii.iii.....",
    "................",
];

/// A horned helm with its mouth wide open, and the bellow going out from
/// it either side.
const WAR_CRY: Art = [
    "................",
    "..B..........B..",
    "..BB........BB..",
    "...bBSSSSSSBb...",
    "....SSHSSSSS....",
    "....SSSSSSSS....",
    "..R.SddiiddS.R..",
    ".R..SSSiiSSS..R.",
    "R.r.KKKiiKKK.r.R",
    "R.r.KBBBBBBK.r.R",
    "R.r.KddddddK.r.R",
    ".R..KddPPddK..R.",
    "..R.LBBBBBBL.R..",
    "....LLKKKKLL....",
    ".....LLLLLL.....",
    "................",
];

/// Three arrows loosed together, fanned.
const VOLLEY: Art = [
    "......S.........",
    ".....SHS....SSH.",
    "......W.....SHH.",
    "......W....W.S..",
    ".....W....W.....",
    ".....W...W....S.",
    "....W...W.....SH",
    "....W..W....WWHH",
    "...W..W...WW..SH",
    "...W.W..WW....S.",
    ".R.WW.WW........",
    ".RRWWW..........",
    "..RRRR..........",
    ".R..R...........",
    "................",
    "................",
];

/// One arrow, clean through a cracked slab of stone and out the other
/// side.
const PIERCING_SHOT: Art = [
    "................",
    "......TTT.......",
    ".....TTTTt......",
    ".....TTdTt......",
    ".....TTTdt......",
    ".....TTTTt..t...",
    ".....TTTdt.t..S.",
    "RR...TTTTt....SS",
    "RRWWWWWWWWWWWWSH",
    ".RR..TTTTt....SS",
    ".....tdTTt.t..S.",
    ".....TTdTt..t...",
    ".....TTTTt......",
    ".....TTTTt......",
    "......ttt.......",
    "................",
];

/// A ring of magic burst outward from where it was loosed, throwing light
/// before it.
const NOVA: Art = [
    "................",
    "..M....FF....M..",
    "...m...MM...m...",
    "......MMMM......",
    "....MMFFFFMM....",
    "....MF....FM....",
    "...MF......FM...",
    "FM.MF..mm..FM.MF",
    "FM.MF..mm..FM.MF",
    "...MF......FM...",
    "....MF....FM....",
    "....MMFFFFMM....",
    "......MMMM......",
    "...m...MM...m...",
    "..M....FF....M..",
    "................",
];

/// A figure fading where it stood, and the same figure, bright, where it
/// has arrived.
const BLINK: Art = [
    "................",
    "................",
    "..Mm........FH..",
    "..m.........HF..",
    ".Mmmm......FFFF.",
    "m..m.m.mMF.FFFF.",
    "m.mm.m....F.FF.F",
    "..mm........FF..",
    "...m..mMF...FF..",
    ".m..m......F..F.",
    ".m.........F..F.",
    ".m..m.mMF..F..F.",
    "mm...m....FF..FF",
    "................",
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

// The Monk's perks.

/// A cairn of stones: harder to bring down.
const STONE_BODY: Art = [
    "................",
    "......TTTT......",
    ".....TTTTTT.....",
    ".....TtTTTT.....",
    "......tttt......",
    "....TTTTTTTT....",
    "...TTTTtTTTTT...",
    "...TTTTTTTTTT...",
    "....tttttttt....",
    "..TTTTTTTTTTTT..",
    ".TTTtTTTTTTTTTT.",
    ".TTTTTTTTTtTTTT.",
    ".TTTTTTTTTTTTTT.",
    "..tttttttttttt..",
    "................",
    "................",
];

/// An open hand, raised: the blow that needs no weapon.
const OPEN_PALM: Art = [
    "................",
    "....KK.KK.......",
    "....KK.KK.KK....",
    "..K.KK.KK.KK....",
    ".KK.KK.KK.KK....",
    ".KK.KK.KK.KK....",
    ".KK.KK.KK.KK..K.",
    ".KKKKKKKKKKK.KK.",
    ".KKKKKKKKKKKKKK.",
    ".KKKKKLKKKKKKK..",
    "..KKKKKLKKKKK...",
    "..KKKKKKKKKK....",
    "...KKKKKKKK.....",
    "....LLLLLLL.....",
    "....lLLLLLl.....",
    "................",
];

/// A bare footprint and the toes of the next, in a gust: lighter feet.
const LIGHT_STEP: Art = [
    "................",
    "..........K.KK..",
    ".........KKKKKK.",
    "..........KKKK..",
    ".........KKKKK..",
    ".........KKKKK..",
    "..........KKKK..",
    "..K.KK....KKK...",
    ".KKKKKK.........",
    "..KKKK.....gGG..",
    ".KKKKK..........",
    ".KKKKK...gGGGG..",
    "..KKKK..........",
    "..KKK.....gGG...",
    "................",
    "................",
];

/// A mountain under snow: a guard that does not give.
const UNMOVED: Art = [
    "................",
    "................",
    ".......HH.......",
    "......HHHH......",
    ".....HTHHTH.....",
    ".....TTTTTT.....",
    "....TTTtTTTT....",
    "...TTTtTTTTTT...",
    "...TTtTTTTtTT...",
    "..TTTTTTTTtTTT..",
    "..TTTTTTTTTTTTT.",
    ".TTTTTTTTTTTTTT.",
    ".tttttttttttttt.",
    "................",
    "................",
    "................",
];

// The Monk's traits.

/// A bare fist, its knuckles banded in iron.
const IRONFIST: Art = [
    "................",
    "....SSSSSSSS....",
    "...SHsSHsSHsS...",
    "...KKKKKKKKKK...",
    "..KKLKKLKKLKK...",
    "..KKKKKKKKKKKK..",
    "..KKKKKKKKKKKK..",
    ".KKKKKKKKKKKKK..",
    ".KKKKKKKKKKKK...",
    "..KKKKKKKKKK....",
    "...KKKKKKKK.....",
    "...iiiiiiii.....",
    "...iSSSSSSi.....",
    "...KKKKKKKK.....",
    "...KKKKKKKK.....",
    "................",
];

/// An empty begging bowl under a small flame: the soul within, and no
/// coin.
const MASTERS_DISCIPLE: Art = [
    "................",
    ".......N........",
    "......NnN.......",
    "......NNN.......",
    ".......n........",
    "................",
    "..WWWWWWWWWWWW..",
    "..wWWWWWWWWWWw..",
    "...wWWWWWWWWw...",
    "....wWWWWWWw....",
    ".....wwwwww.....",
    "......wWWw......",
    ".....wWWWWw.....",
    "................",
    "................",
    "................",
];

// The Apprentice's, the Necromancer's, the Swashbuckler's and the Rogue's.
// Placeholders, each its number in bars, until they are drawn.

const HARD_KNOCKS: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.s.s.s.SS...",
    "...s.s.s.s.SS...",
    "...s.s.s.s.SS...",
    "...s.s.s.s.SS...",
    "...s.s.s.s.SS...",
    "...s.s.s.s.SS...",
    "...s.s.s.s.SS...",
    "...s.s.s.s.SS...",
    "................",
    "................",
    "................",
    "................",
];

const BY_ROTE: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.s.s.SSs....",
    "...s.s.s.SSs....",
    "...s.s.s.SSs....",
    "...s.s.s.SSs....",
    "...s.s.s.SSs....",
    "...s.s.s.SSs....",
    "...s.s.s.SSs....",
    "...s.s.s.SSs....",
    "................",
    "................",
    "................",
    "................",
];

const LONG_HOURS: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.s.s.SSSS...",
    "...s.s.s.SSSS...",
    "...s.s.s.SSSS...",
    "...s.s.s.SSSS...",
    "...s.s.s.SSSS...",
    "...s.s.s.SSSS...",
    "...s.s.s.SSSS...",
    "...s.s.s.SSSS...",
    "................",
    "................",
    "................",
    "................",
];

const MASTERPIECE: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.s.SSs.s....",
    "...s.s.SSs.s....",
    "...s.s.SSs.s....",
    "...s.s.SSs.s....",
    "...s.s.SSs.s....",
    "...s.s.SSs.s....",
    "...s.s.SSs.s....",
    "...s.s.SSs.s....",
    "................",
    "................",
    "................",
    "................",
];

const WEAPON_SPECIALIZATION: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.s.SSs.SS...",
    "...s.s.SSs.SS...",
    "...s.s.SSs.SS...",
    "...s.s.SSs.SS...",
    "...s.s.SSs.SS...",
    "...s.s.SSs.SS...",
    "...s.s.SSs.SS...",
    "...s.s.SSs.SS...",
    "................",
    "................",
    "................",
    "................",
];

const WELL_DISCIPLINED: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.s.SSSSs....",
    "...s.s.SSSSs....",
    "...s.s.SSSSs....",
    "...s.s.SSSSs....",
    "...s.s.SSSSs....",
    "...s.s.SSSSs....",
    "...s.s.SSSSs....",
    "...s.s.SSSSs....",
    "................",
    "................",
    "................",
    "................",
];

const SPELL_SPECIALIZATION: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.s.SSSSSS...",
    "...s.s.SSSSSS...",
    "...s.s.SSSSSS...",
    "...s.s.SSSSSS...",
    "...s.s.SSSSSS...",
    "...s.s.SSSSSS...",
    "...s.s.SSSSSS...",
    "...s.s.SSSSSS...",
    "................",
    "................",
    "................",
    "................",
];

const GRAVE_COLD: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSs.s.s....",
    "...s.SSs.s.s....",
    "...s.SSs.s.s....",
    "...s.SSs.s.s....",
    "...s.SSs.s.s....",
    "...s.SSs.s.s....",
    "...s.SSs.s.s....",
    "...s.SSs.s.s....",
    "................",
    "................",
    "................",
    "................",
];

const LAST_RITES: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSs.s.SS...",
    "...s.SSs.s.SS...",
    "...s.SSs.s.SS...",
    "...s.SSs.s.SS...",
    "...s.SSs.s.SS...",
    "...s.SSs.s.SS...",
    "...s.SSs.s.SS...",
    "...s.SSs.s.SS...",
    "................",
    "................",
    "................",
    "................",
];

const BLACK_WELL: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSs.SSs....",
    "...s.SSs.SSs....",
    "...s.SSs.SSs....",
    "...s.SSs.SSs....",
    "...s.SSs.SSs....",
    "...s.SSs.SSs....",
    "...s.SSs.SSs....",
    "...s.SSs.SSs....",
    "................",
    "................",
    "................",
    "................",
];

const BLACK_TONGUE: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSs.SSSS...",
    "...s.SSs.SSSS...",
    "...s.SSs.SSSS...",
    "...s.SSs.SSSS...",
    "...s.SSs.SSSS...",
    "...s.SSs.SSSS...",
    "...s.SSs.SSSS...",
    "...s.SSs.SSSS...",
    "................",
    "................",
    "................",
    "................",
];

const PUTRID_MAGIC: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSSSs.s....",
    "...s.SSSSs.s....",
    "...s.SSSSs.s....",
    "...s.SSSSs.s....",
    "...s.SSSSs.s....",
    "...s.SSSSs.s....",
    "...s.SSSSs.s....",
    "...s.SSSSs.s....",
    "................",
    "................",
    "................",
    "................",
];

const GRAVELORD: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSSSs.SS...",
    "...s.SSSSs.SS...",
    "...s.SSSSs.SS...",
    "...s.SSSSs.SS...",
    "...s.SSSSs.SS...",
    "...s.SSSSs.SS...",
    "...s.SSSSs.SS...",
    "...s.SSSSs.SS...",
    "................",
    "................",
    "................",
    "................",
];

const SEA_LEGS: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSSSSSs....",
    "...s.SSSSSSs....",
    "...s.SSSSSSs....",
    "...s.SSSSSSs....",
    "...s.SSSSSSs....",
    "...s.SSSSSSs....",
    "...s.SSSSSSs....",
    "...s.SSSSSSs....",
    "................",
    "................",
    "................",
    "................",
];

const CUT_AND_THRUST: Art = [
    "................",
    "................",
    "................",
    "................",
    "...s.SSSSSSSS...",
    "...s.SSSSSSSS...",
    "...s.SSSSSSSS...",
    "...s.SSSSSSSS...",
    "...s.SSSSSSSS...",
    "...s.SSSSSSSS...",
    "...s.SSSSSSSS...",
    "...s.SSSSSSSS...",
    "................",
    "................",
    "................",
    "................",
];

const FULL_SAILS: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.s.s.s....",
    "...SSs.s.s.s....",
    "...SSs.s.s.s....",
    "...SSs.s.s.s....",
    "...SSs.s.s.s....",
    "...SSs.s.s.s....",
    "...SSs.s.s.s....",
    "...SSs.s.s.s....",
    "................",
    "................",
    "................",
    "................",
];

const TURNED_BLADE: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.s.s.SS...",
    "...SSs.s.s.SS...",
    "...SSs.s.s.SS...",
    "...SSs.s.s.SS...",
    "...SSs.s.s.SS...",
    "...SSs.s.s.SS...",
    "...SSs.s.s.SS...",
    "...SSs.s.s.SS...",
    "................",
    "................",
    "................",
    "................",
];

const SEADOG: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.s.SSs....",
    "...SSs.s.SSs....",
    "...SSs.s.SSs....",
    "...SSs.s.SSs....",
    "...SSs.s.SSs....",
    "...SSs.s.SSs....",
    "...SSs.s.SSs....",
    "...SSs.s.SSs....",
    "................",
    "................",
    "................",
    "................",
];

const CAPTAIN: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.s.SSSS...",
    "...SSs.s.SSSS...",
    "...SSs.s.SSSS...",
    "...SSs.s.SSSS...",
    "...SSs.s.SSSS...",
    "...SSs.s.SSSS...",
    "...SSs.s.SSSS...",
    "...SSs.s.SSSS...",
    "................",
    "................",
    "................",
    "................",
];

const PARRRLEY: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.SSs.s....",
    "...SSs.SSs.s....",
    "...SSs.SSs.s....",
    "...SSs.SSs.s....",
    "...SSs.SSs.s....",
    "...SSs.SSs.s....",
    "...SSs.SSs.s....",
    "...SSs.SSs.s....",
    "................",
    "................",
    "................",
    "................",
];

const SOFT_SOLES: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.SSs.SS...",
    "...SSs.SSs.SS...",
    "...SSs.SSs.SS...",
    "...SSs.SSs.SS...",
    "...SSs.SSs.SS...",
    "...SSs.SSs.SS...",
    "...SSs.SSs.SS...",
    "...SSs.SSs.SS...",
    "................",
    "................",
    "................",
    "................",
];

const KNIFE_WORK: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.SSSSs....",
    "...SSs.SSSSs....",
    "...SSs.SSSSs....",
    "...SSs.SSSSs....",
    "...SSs.SSSSs....",
    "...SSs.SSSSs....",
    "...SSs.SSSSs....",
    "...SSs.SSSSs....",
    "................",
    "................",
    "................",
    "................",
];

const CATCH_BREATH: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSs.SSSSSS...",
    "...SSs.SSSSSS...",
    "...SSs.SSSSSS...",
    "...SSs.SSSSSS...",
    "...SSs.SSSSSS...",
    "...SSs.SSSSSS...",
    "...SSs.SSSSSS...",
    "...SSs.SSSSSS...",
    "................",
    "................",
    "................",
    "................",
];

const STRONG_BREW: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSSSs.s.s....",
    "...SSSSs.s.s....",
    "...SSSSs.s.s....",
    "...SSSSs.s.s....",
    "...SSSSs.s.s....",
    "...SSSSs.s.s....",
    "...SSSSs.s.s....",
    "...SSSSs.s.s....",
    "................",
    "................",
    "................",
    "................",
];

const POISONED_WEAPON: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSSSs.s.SS...",
    "...SSSSs.s.SS...",
    "...SSSSs.s.SS...",
    "...SSSSs.s.SS...",
    "...SSSSs.s.SS...",
    "...SSSSs.s.SS...",
    "...SSSSs.s.SS...",
    "...SSSSs.s.SS...",
    "................",
    "................",
    "................",
    "................",
];

const BARTER: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSSSs.SSs....",
    "...SSSSs.SSs....",
    "...SSSSs.SSs....",
    "...SSSSs.SSs....",
    "...SSSSs.SSs....",
    "...SSSSs.SSs....",
    "...SSSSs.SSs....",
    "...SSSSs.SSs....",
    "................",
    "................",
    "................",
    "................",
];

const THIEF: Art = [
    "................",
    "................",
    "................",
    "................",
    "...SSSSs.SSSS...",
    "...SSSSs.SSSS...",
    "...SSSSs.SSSS...",
    "...SSSSs.SSSS...",
    "...SSSSs.SSSS...",
    "...SSSSs.SSSS...",
    "...SSSSs.SSSS...",
    "...SSSSs.SSSS...",
    "................",
    "................",
    "................",
    "................",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::Class,
        pixel_art::{blocks, is_letter},
        training,
        traits::{self, Trait},
    };
    use engine::Color;

    #[test]
    fn every_picture_is_sixteen_square_in_known_letters() {
        let mut arts: Vec<&Art> = Sigil::ALL.iter().map(|s| s.art()).collect();
        arts.push(&TORCH);
        for art in arts {
            for row in art {
                assert_eq!(row.len(), SIZE, "{row:?}");
                for &letter in row.as_bytes() {
                    assert!(letter == b'.' || is_letter(letter), "{row:?}");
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
            seen.extend(training::catalogue(class).iter().map(|d| d.sigil));
            seen.extend(traits::passive(class).map(|p| p.sigil));
        }
        seen.extend(Trait::ALL.map(|t| t.def().sigil));
        // A skill's row at the trainer shows the skill's own.
        for class in Class::ALL {
            for def in training::catalogue(class) {
                assert_eq!(
                    def.skill.map(|s| s.def().sigil).unwrap_or(def.sigil),
                    def.sigil
                );
            }
        }
        // Each stands for one thing, and none is drawn for nothing.
        assert_eq!(seen.len(), Sigil::ALL.len());
        for &s in Sigil::ALL {
            assert_eq!(seen.iter().filter(|&&t| t == s).count(), 1, "{s:?}");
        }
    }

    #[test]
    fn a_sigil_keeps_inside_its_square_and_is_drawn_as_one_picture() {
        for &s in Sigil::ALL {
            let all = blocks(s.art());
            let covered: usize = all.iter().map(|b| b.w * b.h).sum();
            assert!(covered >= 24, "{s:?} is too faint to read");
            for b in &all {
                assert!(b.x + b.w <= SIZE && b.y + b.h <= SIZE, "{s:?}");
            }
            let quads = |style| {
                let mut ui = Ui::new(64, 64);
                draw(&mut ui, s, 0.0, 0.0, 2.0, style);
                ui.quad_count()
            };
            assert_eq!(quads(Style::Full), 1, "{s:?}");
            assert_eq!(quads(Style::Mono(Color::WHITE)), 1, "{s:?}");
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
