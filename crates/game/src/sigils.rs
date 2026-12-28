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
    // The skills of the classes that came later: the Monk's two, the
    // Apprentice's, the Necromancer's, the Swashbuckler's, the Rogue's.
    PalmStrike,
    IronBody,
    MasterStroke,
    SecondNature,
    DeathMark,
    Unbind,
    Lunge,
    EnGarde,
    Shadowstep,
    CoupDeGrace,
    // The perks picked one of two, a class at a time.
    Earthshaker,
    Butcher,
    Drumbeat,
    BloodPrice,
    LastStand,
    Executioner,
    Avalanche,
    RedMist,
    BarbedArrows,
    CarryThrough,
    PinningShot,
    Quarry,
    FullQuiver,
    ThroughAndThrough,
    Stillness,
    Skirmisher,
    Shatter,
    GlassSkin,
    Echo,
    Overchannel,
    Afterimage,
    DeepFreeze,
    Spellstorm,
    StillWaters,
    ReturningTide,
    Rooted,
    HundredHands,
    PressurePoint,
    FallingStones,
    EmptyVessel,
    PerfectMoment,
    Mountain,
    MeasuredBlow,
    OpeningMove,
    MuscleMemory,
    Unbroken,
    EchoingStroke,
    WideLesson,
    FlowState,
    Perfected,
    Legion,
    Champion,
    BloodTithe,
    GraveRot,
    Scapegoat,
    NoRest,
    SecondBurial,
    Procession,
    Duellist,
    Brawler,
    DirtyFighting,
    Flourish,
    QuickReply,
    BladeDance,
    Showstopper,
    ThousandCuts,
    Festering,
    TwistTheKnife,
    Vanish,
    Opportunist,
    ChainOfShadows,
    PlagueBearer,
    Assassin,
    LongGoodbye,
    // The races ([`crate::races::Race`]).
    Human,
    Elf,
    Skeleton,
    Gnome,
    Goblin,
    Orc,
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
        Sigil::PalmStrike,
        Sigil::IronBody,
        Sigil::MasterStroke,
        Sigil::SecondNature,
        Sigil::DeathMark,
        Sigil::Unbind,
        Sigil::Lunge,
        Sigil::EnGarde,
        Sigil::Shadowstep,
        Sigil::CoupDeGrace,
        Sigil::Earthshaker,
        Sigil::Butcher,
        Sigil::Drumbeat,
        Sigil::BloodPrice,
        Sigil::LastStand,
        Sigil::Executioner,
        Sigil::Avalanche,
        Sigil::RedMist,
        Sigil::BarbedArrows,
        Sigil::CarryThrough,
        Sigil::PinningShot,
        Sigil::Quarry,
        Sigil::FullQuiver,
        Sigil::ThroughAndThrough,
        Sigil::Stillness,
        Sigil::Skirmisher,
        Sigil::Shatter,
        Sigil::GlassSkin,
        Sigil::Echo,
        Sigil::Overchannel,
        Sigil::Afterimage,
        Sigil::DeepFreeze,
        Sigil::Spellstorm,
        Sigil::StillWaters,
        Sigil::ReturningTide,
        Sigil::Rooted,
        Sigil::HundredHands,
        Sigil::PressurePoint,
        Sigil::FallingStones,
        Sigil::EmptyVessel,
        Sigil::PerfectMoment,
        Sigil::Mountain,
        Sigil::MeasuredBlow,
        Sigil::OpeningMove,
        Sigil::MuscleMemory,
        Sigil::Unbroken,
        Sigil::EchoingStroke,
        Sigil::WideLesson,
        Sigil::FlowState,
        Sigil::Perfected,
        Sigil::Legion,
        Sigil::Champion,
        Sigil::BloodTithe,
        Sigil::GraveRot,
        Sigil::Scapegoat,
        Sigil::NoRest,
        Sigil::SecondBurial,
        Sigil::Procession,
        Sigil::Duellist,
        Sigil::Brawler,
        Sigil::DirtyFighting,
        Sigil::Flourish,
        Sigil::QuickReply,
        Sigil::BladeDance,
        Sigil::Showstopper,
        Sigil::ThousandCuts,
        Sigil::Festering,
        Sigil::TwistTheKnife,
        Sigil::Vanish,
        Sigil::Opportunist,
        Sigil::ChainOfShadows,
        Sigil::PlagueBearer,
        Sigil::Assassin,
        Sigil::LongGoodbye,
        Sigil::Human,
        Sigil::Elf,
        Sigil::Skeleton,
        Sigil::Gnome,
        Sigil::Goblin,
        Sigil::Orc,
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
            Sigil::PalmStrike => &PALM_STRIKE,
            Sigil::IronBody => &IRON_BODY,
            Sigil::MasterStroke => &MASTER_STROKE,
            Sigil::SecondNature => &SECOND_NATURE,
            Sigil::DeathMark => &DEATH_MARK,
            Sigil::Unbind => &UNBIND,
            Sigil::Lunge => &LUNGE,
            Sigil::EnGarde => &EN_GARDE,
            Sigil::Shadowstep => &SHADOWSTEP,
            Sigil::CoupDeGrace => &COUP_DE_GRACE,
            Sigil::Earthshaker => &EARTHSHAKER,
            Sigil::Butcher => &BUTCHER,
            Sigil::Drumbeat => &DRUMBEAT,
            Sigil::BloodPrice => &BLOOD_PRICE,
            Sigil::LastStand => &LAST_STAND,
            Sigil::Executioner => &EXECUTIONER,
            Sigil::Avalanche => &AVALANCHE,
            Sigil::RedMist => &RED_MIST,
            Sigil::BarbedArrows => &BARBED_ARROWS,
            Sigil::CarryThrough => &CARRY_THROUGH,
            Sigil::PinningShot => &PINNING_SHOT,
            Sigil::Quarry => &QUARRY,
            Sigil::FullQuiver => &FULL_QUIVER,
            Sigil::ThroughAndThrough => &THROUGH_AND_THROUGH,
            Sigil::Stillness => &STILLNESS,
            Sigil::Skirmisher => &SKIRMISHER,
            Sigil::Shatter => &SHATTER,
            Sigil::GlassSkin => &GLASS_SKIN,
            Sigil::Echo => &ECHO,
            Sigil::Overchannel => &OVERCHANNEL,
            Sigil::Afterimage => &AFTERIMAGE,
            Sigil::DeepFreeze => &DEEP_FREEZE,
            Sigil::Spellstorm => &SPELLSTORM,
            Sigil::StillWaters => &STILL_WATERS,
            Sigil::ReturningTide => &RETURNING_TIDE,
            Sigil::Rooted => &ROOTED,
            Sigil::HundredHands => &HUNDRED_HANDS,
            Sigil::PressurePoint => &PRESSURE_POINT,
            Sigil::FallingStones => &FALLING_STONES,
            Sigil::EmptyVessel => &EMPTY_VESSEL,
            Sigil::PerfectMoment => &PERFECT_MOMENT,
            Sigil::Mountain => &MOUNTAIN,
            Sigil::MeasuredBlow => &MEASURED_BLOW,
            Sigil::OpeningMove => &OPENING_MOVE,
            Sigil::MuscleMemory => &MUSCLE_MEMORY,
            Sigil::Unbroken => &UNBROKEN,
            Sigil::EchoingStroke => &ECHOING_STROKE,
            Sigil::WideLesson => &WIDE_LESSON,
            Sigil::FlowState => &FLOW_STATE,
            Sigil::Perfected => &PERFECTED,
            Sigil::Legion => &LEGION,
            Sigil::Champion => &CHAMPION,
            Sigil::BloodTithe => &BLOOD_TITHE,
            Sigil::GraveRot => &GRAVE_ROT,
            Sigil::Scapegoat => &SCAPEGOAT,
            Sigil::NoRest => &NO_REST,
            Sigil::SecondBurial => &SECOND_BURIAL,
            Sigil::Procession => &PROCESSION,
            Sigil::Duellist => &DUELLIST,
            Sigil::Brawler => &BRAWLER,
            Sigil::DirtyFighting => &DIRTY_FIGHTING,
            Sigil::Flourish => &FLOURISH,
            Sigil::QuickReply => &QUICK_REPLY,
            Sigil::BladeDance => &BLADE_DANCE,
            Sigil::Showstopper => &SHOWSTOPPER,
            Sigil::ThousandCuts => &THOUSAND_CUTS,
            Sigil::Festering => &FESTERING,
            Sigil::TwistTheKnife => &TWIST_THE_KNIFE,
            Sigil::Vanish => &VANISH,
            Sigil::Opportunist => &OPPORTUNIST,
            Sigil::ChainOfShadows => &CHAIN_OF_SHADOWS,
            Sigil::PlagueBearer => &PLAGUE_BEARER,
            Sigil::Assassin => &ASSASSIN,
            Sigil::LongGoodbye => &LONG_GOODBYE,
            Sigil::Human => &HUMAN,
            Sigil::Elf => &ELF,
            Sigil::Skeleton => &SKELETON,
            Sigil::Gnome => &GNOME,
            Sigil::Goblin => &GOBLIN,
            Sigil::Orc => &ORC,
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

    /// The light its passive shows itself in as it works: the most vivid
    /// colour there is much of in the picture, so that the motes over a
    /// fight and the sigil lit below it are known for one another. As bright
    /// as an enchant's.
    pub(crate) fn light(self) -> u32 {
        let letters = || self.art().iter().flat_map(|row| row.bytes());
        let vivid = |letter: u8| {
            let [low, high] = ink(letter).map_or([0, 0], |c| {
                [
                    c.into_iter().min().unwrap_or(0),
                    c.into_iter().max().unwrap_or(0),
                ]
            });
            u32::from(high - low).pow(2) * letters().filter(|&l| l == letter).count() as u32
        };
        let best = letters().max_by_key(|&l| vivid(l)).and_then(ink);
        let c = best.unwrap_or([u8::MAX; 3]).map(u32::from);
        let most = c.into_iter().max().unwrap_or(0).max(1);
        c.into_iter()
            .fold(0, |all, v| (all << 8) | (v * LIT / most))
    }
}

/// The strongest part of the colour in [`Sigil::light`].
const LIT: u32 = 216;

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

// The Apprentice's perks.

/// A sack of straw on a post, a ring painted on it to be hit.
const HARD_KNOCKS: Art = [
    "......bbbb......",
    ".....bBbbbb.....",
    ".....bbbbbb.....",
    ".....bbbbbb.....",
    "......llll......",
    "WWWWbbbbbbbbWWWW",
    "wwwwbbRRRRbbwwww",
    "....bRRbbRRb....",
    "....bRbRRbRb....",
    "....bRbRRbRb....",
    "....bRRbbRRb....",
    "....lbRRRRbl....",
    ".....llllll.....",
    "......WWw.......",
    "......WWw.......",
    "...wWWWWWWWWw...",
];

/// A slate, and a tally kept on it: the same stroke, over and over.
const BY_ROTE: Art = [
    "................",
    ".WWWWWWWWWWWWWW.",
    ".WiiiiiiiiiiiiW.",
    ".WiBiiBiiBiiBiW.",
    ".WiBiiBiiBiiBiW.",
    ".WiBiiBiiBiiRRW.",
    ".WiBiiBiiRRRRRW.",
    ".WiBiiRRRRRiBiW.",
    ".WiRRRRRiBiiBiW.",
    ".WRRRiBiiBiiBiW.",
    ".WiBiiBiiBiiBiW.",
    ".WiBiiBiiBiiBiW.",
    ".WiiiiiiiiiiiiW.",
    ".WWWWWWWWWWWWWW.",
    ".wwwwwwwwwwwwww.",
    "................",
];

/// A lamp still burning under the moon.
const LONG_HOURS: Art = [
    "................",
    "..BBB...........",
    ".BBB............",
    ".BB..........E..",
    ".BBB........EYE.",
    "..BBBB......EYE.",
    "...BB........E..",
    ".....gGg.....i..",
    "......G....GGG..",
    ".GG.GGYYGGGGGG..",
    "G..GGYGGGGGGg...",
    "G..GGGGGGGGg....",
    ".GG.GGGGGGg.....",
    "......GGg.......",
    "....gGGGGGg.....",
    "................",
];

/// An anvil, and the last stroke falling bright on it.
const MASTERPIECE: Art = [
    "................",
    ".......Y........",
    "..E....Y....E...",
    "...Y..YYY..Y....",
    "....Y.YHY.Y.....",
    "......YHY.......",
    "..SSSHHHHHSSSS..",
    "SSSSSSSSSSSSSS..",
    ".sSSSSSSSSSSs...",
    "...ssSSSSSs.....",
    ".....SSSSS......",
    ".....sSSSs......",
    "....SSSSSSS.....",
    "...SSSSSSSSS....",
    "...sssssssss....",
    "................",
];

// The Apprentice's passive, then its traits.

/// A sword with a serpent wound up it: one weapon, held close.
const WEAPON_SPECIALIZATION: Art = [
    ".......H........",
    "......SHs..VVV..",
    "......SHs.VVdVV.",
    "......SHs.VVVVVR",
    "......SHsvVV....",
    "......SVVVv.....",
    "....VVVVvs......",
    "...VVvSHs.......",
    "...vVVVVs.......",
    ".....vVVVVV.....",
    "......SHsvVV....",
    "......SVVVVv....",
    ".G..vVVVvs..G...",
    ".GGGGGGGGGGGG...",
    "......lLl.......",
    "......GGG.......",
];

/// A plain leather jerkin, laced to the neck.
const WELL_DISCIPLINED: Art = [
    "................",
    "...LL......LL...",
    "..LKLLl..lLLKL..",
    ".LKLLLLllLLLLKL.",
    ".LLLLLLBBLLLLLL.",
    ".LLLLLLllLLLLLL.",
    "..lLLLLBBLLLLl..",
    "...LLLLllLLLL...",
    "...LLLLBBLLLL...",
    "...LLLLllLLLL...",
    "...gggGYYGggg...",
    "...LLLLllLLLL...",
    "..LLLLLllLLLLL..",
    "..LLLLl..lLLLL..",
    "..llll....llll..",
    "................",
];

/// The head of a staff, a cold light held in its fork.
const SPELL_SPECIALIZATION: Art = [
    ".......F........",
    "....wW....Ww....",
    "...wW..MM..Ww...",
    "...W..MFFM..W...",
    "...W.MFHHFM.W...",
    "...W.MFHFFM.W...",
    "...Ww.MFFM.wW...",
    "....WwwMMwwW....",
    ".....WWWWWW.....",
    ".F.....WW.......",
    ".......WW....F..",
    "......GGGG......",
    "...F...WW.......",
    ".......WW..F....",
    ".......WW.......",
    ".......ww.......",
];

// The Necromancer's perks.

/// A headstone under hoarfrost.
const GRAVE_COLD: Art = [
    "................",
    ".....HHFHHH.....",
    "....FHTTTTHF....",
    "...FTTTddTTTF...",
    "...HTTTddTTTT...",
    "...TTddddddTT...",
    "...TTddddddTT...",
    "...TTTTddTTTT...",
    "...TTTTddTTTt...",
    "...TTTTddTTTt...",
    "...FTTTddTTtF...",
    "...FFTTTTTtFF...",
    "..FHFFTFFtFHFF..",
    ".FHHHFFHFFHHHFF.",
    "................",
    "................",
];

/// A hand bell, rung for the dead.
const LAST_RITES: Art = [
    "................",
    ".......WW.......",
    ".......WW.......",
    ".......WW.......",
    "......GGGG......",
    "..B..GGYGGg..B..",
    ".B...GYGGGg...B.",
    "B.B..GYGGGg..B.B",
    "B.B.GGYGGGGg.B.B",
    "B.B.GGYGGGGg.B.B",
    ".B..GGGGGGGg..B.",
    "..BGGGGGGGGGgB..",
    "...gggggggggg...",
    "......iSSi......",
    ".......ii.......",
    "................",
];

/// A well seen from its lip: a black drop, and a glint far down.
const BLACK_WELL: Art = [
    "................",
    ".....TTtTTT.....",
    "...TTtTTTtTTT...",
    "..TtTddddddTtT..",
    "..TTddddddddTT..",
    ".TtddddddddddtT.",
    ".TTdddddMddddTT.",
    ".tTdddMFFMdddTt.",
    ".TTddddMMddddTT.",
    ".TtddddddddddtT.",
    "..TTddddddddTT..",
    "..TtTddddddTtT..",
    "...TTtTTTtTTT...",
    ".....TTtTTT.....",
    "................",
    "................",
];

/// A skull, and the forked tongue it still speaks with.
const BLACK_TONGUE: Art = [
    "................",
    "....BBBBBBBB....",
    "...BBBBBBBBBB...",
    "...BBBBBBBBBB...",
    "...BdddBBdddB...",
    "...BdddBBdddB...",
    "...BBddBBddBB...",
    "...bBBBddBBBb...",
    "....BBBBBBBB....",
    "....BbBddBbB....",
    "......MMMM......",
    "......mMMm......",
    ".......MM.......",
    "......MMMM......",
    ".....MM..MM.....",
    "....FM....MF....",
];

// The Necromancer's passive, then its trait.

/// An hourglass with a cold fire about its waist: a while longer, for the
/// dead.
const PUTRID_MAGIC: Art = [
    "..WWWWWWWWWWWW..",
    "...C........C...",
    "...CKKKKKKKKC...",
    "....CKKKKKKC....",
    ".M...CKKKKC...M.",
    ".MM...CKKC...MM.",
    ".MFM..MCCM..MFM.",
    "..MFMMFHHFMMFM..",
    "..MFFFFHHFFFFM..",
    "...MFMCKKCMFM...",
    "....MCMFFMCM....",
    "....C..KK..C....",
    "...C...KK...C...",
    "...CKKKKKKKKC...",
    "...CKKKKKKKKC...",
    "..WWWWWWWWWWWW..",
];

/// A skull that wears a crown.
const GRAVELORD: Art = [
    "..G...G..G...G..",
    "..G...G..G...G..",
    "..GG.GG..GG.GG..",
    "..GYGGGYYGGGYG..",
    "..GGGGRRRRGGGG..",
    "..gggggggggggg..",
    "...BBBBBBBBBB...",
    "...BdddBBdddB...",
    "...BdNdBBdNdB...",
    "...BdddBBdddB...",
    "...bBBBddBBBb...",
    "....BBBddBBB....",
    "....BBBBBBBB....",
    "....BdBdBdBd....",
    "....bBbBbBbB....",
    "................",
];

// The Swashbuckler's perks.

/// A sea boot, planted while the water moves under it.
const SEA_LEGS: Art = [
    "................",
    "...KKKKKKK......",
    "...KKKKKKK......",
    "...lLLLLLl......",
    "....LLLLL.......",
    "....LLLLL.......",
    "....LLLLL.......",
    "....LLLLLL......",
    "....LLLLLLLL....",
    "....LLLLLLLLLL..",
    "....llllllllll..",
    ".FF....FF....FF.",
    "FMMF..FMMF..FMMF",
    "MMMMMMMMMMMMMMMM",
    "mmMMMmmmMMMmmmMM",
    "................",
];

/// Two blades crossed.
const CUT_AND_THRUST: Art = [
    "SS............SS",
    "SHS..........SHS",
    ".SHS........SHS.",
    "..SHS......SHS..",
    "...SHS....SHS...",
    "....SHS..SHS....",
    ".....SHSSHS.....",
    "......SHHs......",
    "......SHHs......",
    ".G...SHssHS...G.",
    ".GG.SHS..SHS.GG.",
    "..GGHS....SHGG..",
    "...GG......GG...",
    "..LLGG....GGLL..",
    ".LL..........LL.",
    "GG............GG",
];

/// A square sail with the wind in it.
const FULL_SAILS: Art = [
    "......WRRRR.....",
    "......WRRR......",
    "..WWWWWWWWWWWW..",
    "...BBBBBBBBBBb..",
    "...BBBBBBBBBBBb.",
    "....BBBBBBBBBBBb",
    "....BBBBBBBBBBBb",
    "....BBBBBBBBBBBb",
    "....BBBBBBBBBBBb",
    "...BBBBBBBBBBBb.",
    "...bbbbbbbbbbb..",
    "..WWWWWWWWWWWW..",
    "......WW........",
    ".wWWWWWWWWWWWWw.",
    "..wWWWWWWWWWWw..",
    "...wwwwwwwwww...",
];

/// A blade held up, and another turned aside on it.
const TURNED_BLADE: Art = [
    "......S.........",
    ".....SHs......S.",
    ".....SHs.....SHs",
    ".....SHs....SHs.",
    ".....SHs...SHs..",
    ".....SHs..SHs...",
    "..Y..SHsYSHs....",
    "...Y.SHYYYs.....",
    "....YYYHYYY.....",
    ".....SYYY.......",
    "...Y.SHY.Y......",
    ".....SHs..Y.....",
    ".GGGGGGGGGGG....",
    ".G...lLl...G....",
    ".....lLl........",
    ".....GGG........",
];

// The Swashbuckler's passive, then its traits.

/// A cutlass and the arcs of its swing, one after another.
const SEADOG: Art = [
    "................",
    "....HHH........S",
    ".......HH...SSSS",
    "..HHH...H.SSSSH.",
    ".....H..H.SSSSH.",
    "......H.H.SSSHS.",
    "......H.H.SSSHs.",
    ".....H..HSSSHS..",
    "...HH..HSSSHSs..",
    "......HSSSHSs...",
    ".....SSSSHSs....",
    ".G.SSSSHHSs.....",
    "GGGSHHHSSs......",
    ".lGGssss........",
    ".LlG............",
    "LL..............",
];

/// A captain's hat, his colours on the front of it.
const CAPTAIN: Art = [
    "................",
    "................",
    ".....GGGGGG.....",
    "G...GiiiiiiG...G",
    "GG.GiiBBBBiiG.GG",
    "GiGGiBdBBdBiGGiG",
    "GiiiiiBBBBiiiiiG",
    "GiiiiiBddBiiiiiG",
    "GiiiBiiiiiiBiiiG",
    "GiiiiBBiiBBiiiiG",
    "GiiiiiiBBiiiiiiG",
    "GiiiiBBiiBBiiiiG",
    ".GiiBiiiiiiBiiG.",
    "..GGGGGGGGGGGG..",
    "................",
    "................",
];

/// A flintlock, and its bell mouth turned on you.
const PARRRLEY: Art = [
    "...........SSSS.",
    "..........SSdddS",
    ".........SHddddS",
    "........SSHddddS",
    ".......SSHSdddS.",
    "......SSHSSSSS..",
    "..ii..SHSSs.....",
    "...ii.HSSs......",
    "....SSHSs.......",
    "...SSHSsG.......",
    "..WWSSsGGG......",
    ".WWWWWG..G......",
    ".WWWWw.GGG......",
    "WWWWw...........",
    "WWWw............",
    ".ww.............",
];

// The Rogue's perks.

/// A cat's print: here, and not heard.
const SOFT_SOLES: Art = [
    "................",
    "....KK....KK....",
    "...KKKK..KKKK...",
    "...KKKK..KKKK...",
    ".KKLKKK..KKKLKK.",
    "KKKK.KL..LK.KKKK",
    "KKKK........KKKK",
    "LKKK..KKKK..KKKL",
    ".LK..KKKKKK..KL.",
    "....KKKKKKKK....",
    "...KKKKKKKKKK...",
    "...KKKKKKKKKK...",
    "...KKKKLLKKKK...",
    "...LKKL..LKKL...",
    "....LL....LL....",
    "................",
];

/// Two knives, one turned each way.
const KNIFE_WORK: Art = [
    "................",
    "...S......LL....",
    "..SHs.....LL....",
    "..SHs.....LL....",
    "..SHs.....LL....",
    "..SHs....GGGG...",
    "..SHs....G..G...",
    "..SHs.....SHs...",
    "..SHs.....SHs...",
    ".G..G.....SHs...",
    ".GGGG.....SHs...",
    "..LL......SHs...",
    "..LL......SHs...",
    "..LL......SHs...",
    "..LL.......S....",
    "................",
];

/// A chest full of air.
const CATCH_BREATH: Art = [
    "................",
    ".......BB.......",
    ".......bb.......",
    ".......BB.......",
    "...PP..bb..PP...",
    "..PPPP.BB.PPPP..",
    ".PPPPPBBBBPPPPP.",
    ".PPPRBB..BBRPPP.",
    "PPPPRRP..PRRPPPP",
    "PPPPPRP..PRPPPPP",
    "PPRPPPP..PPPPRPP",
    "PPPRPPP..PPPRPPP",
    "PPPPPPR..RPPPPPP",
    "RPPPPR....RPPPPR",
    ".RRRR......RRRR.",
    "................",
];

/// A pot on the boil, and nothing you would drink.
const STRONG_BREW: Art = [
    "................",
    ".....V....VV....",
    "..VV....V.VV.V..",
    "..VV.VV.........",
    ".....VV..V..V...",
    "..VVVVVVVVVVVV..",
    ".SVVvVVVVvVVVVS.",
    ".SSSSSSSSSSSSSS.",
    "..ssssssssssss..",
    ".sSSssssssssssi.",
    ".sSsssssssssssi.",
    ".sssssssssssiii.",
    "..sssssssssiii..",
    "...iiiiiiiiii...",
    "..EYE.EYYE.EYE..",
    "...E...EE...E...",
];

// The Rogue's passive, then its traits.

/// A dagger dipped, and dripping.
const POISONED_WEAPON: Art = [
    ".......GG.......",
    ".......LL.......",
    ".......ll.......",
    ".......LL.......",
    "...GGGGGGGGGG...",
    "...g..SHHs..g...",
    "......SHHs......",
    "......SHHs......",
    "......SVHV......",
    "......VVVV......",
    "......VVVv......",
    "......vVVv......",
    ".......VV.......",
    "..V....vv...V...",
    "................",
    ".......VV.......",
];

/// A merchant's scales, a stone in one pan and a flask in the other.
const BARTER: Art = [
    "................",
    ".......GG.......",
    "..GGGGGYYGGGGG..",
    "..G....GG....G..",
    ".g.g...GG...gBg.",
    ".g.g...GG...gBg.",
    "gMFMg..GG..gRRRg",
    "gFMMg..GG..gRPRg",
    "GGGGG..GG..GGGGG",
    ".ggg...GG...ggg.",
    ".......GG.......",
    ".......GG.......",
    ".....GGGGGG.....",
    "....gggggggg....",
    "................",
    "................",
];

/// A hood, and nothing under it but the eyes.
const THIEF: Art = [
    "................",
    "......KKKK......",
    "....KKKKKKKK....",
    "...KKKLLLLKKK...",
    "...KKLddddLKK...",
    "..KKLddddddLKK..",
    "..KKLddddddLKK..",
    "..KKdYYddYYdKK..",
    "..KKdYYddYYdKK..",
    "..KKLddddddLKK..",
    "..KKLRRRRRRLKK..",
    "..KKRRRRRRRRKK..",
    ".KKKLrRRRRrLKKK.",
    ".KKKKLrrrrLKKKK.",
    "KKKKKKLLLLKKKKKK",
    "................",
];

// The skills of the classes that came later.

/// An arm in its sleeve and the heel of the open hand driven straight out,
/// what it struck flying apart before it.
const PALM_STRIKE: Art = [
    "................",
    "......KK....H...",
    "......KKK..H....",
    "......KKK.......",
    "......KLK..HH...",
    "......KLKK......",
    "..RRLKKKKK.GHHH.",
    ".RRrLKKKKK.GHHH.",
    ".RRrLKKKKK.GHHH.",
    ".RrrLKKKKK......",
    "..rrLKKKK..HH...",
    ".....KKKK.......",
    ".....KKK...H....",
    "......K.....H...",
    "................",
    "................",
];

/// One sitting cross-legged, made of iron, with what it has taken glowing in
/// its chest.
const IRON_BODY: Art = [
    "................",
    "......SSSS......",
    "......SHSS......",
    "......SSSS......",
    ".......ss.......",
    "....SSSSSSSS....",
    "...SSHSSSSSSs...",
    "...SSSSEESSSs...",
    "...SSsEYYEsSs...",
    "...SS.sEEs.Ss...",
    "...Ss.ssss.Ss...",
    "...sSSssssSSs...",
    "..iiSSSSSSSSii..",
    ".iiisssssssssii.",
    "..iiiiiiiiiiii..",
    "................",
];

/// One stroke, brought down out of a sweep of light on a mark drawn for
/// it.
const MASTER_STROKE: Art = [
    "................",
    "............HH..",
    "...........HSS..",
    "..Y.......HSSs..",
    "...Y.....HSSs...",
    "........HSSs....",
    "YY.....HSSs.....",
    "......HSSs......",
    "...G.HSSs.......",
    "...GGSSs........",
    "....GGs....RRR..",
    "...LLGG...R...R.",
    "..LL..GG..R.R.R.",
    ".GG.......R...R.",
    ".GG........RRR..",
    "................",
];

/// The one blade, and the round that never stops, coming back on itself.
const SECOND_NATURE: Art = [
    "................",
    ".....GGGGGG.....",
    "...GG......GG...",
    "..G....HS....G..",
    "..G....HS....G..",
    ".G.....HS.....G.",
    ".G.....HS.....G.",
    ".G.....HS.....G.",
    ".G.....HS.....G.",
    ".G...GGGGGG...G.",
    "..G....LL.......",
    "..G....LL..G.G.G",
    "...GG..GG...GGG.",
    ".....GG......G..",
    "................",
    "................",
];

/// A skull with a brand burning on its brow: the one chosen to get up.
const DEATH_MARK: Art = [
    "................",
    "....bBBBBBBb....",
    "...BBBBVVBBBB...",
    "..BBBBVNNVBBBB..",
    "..BBBVNVVNVBBB..",
    "..BBBBVNNVBBBB..",
    "..BBBBBVVBBBBB..",
    "..BdddBBBBdddB..",
    "..BdVdBBBBdVdB..",
    "..BdddBddBdddB..",
    "..bBBBBddBBBBb..",
    "...bBBBBBBBBb...",
    "....BdBdBdBd....",
    "....BdBdBdBd....",
    "....bBbBbBbb....",
    "................",
];

/// A hand of bone flying apart, and the green that held it together
/// going out of it every way.
const UNBIND: Art = [
    "V......V......V.",
    ".v.....v.....v..",
    "..V..B.V.B..V...",
    "...v.B...B.v....",
    ".....b...b......",
    "..B..B.N.B..B...",
    "..B....N....B...",
    "..b.NNVNVNN.b...",
    "VV....NVN....VVV",
    "..b.NNVNVNN.b...",
    "...B...N...B....",
    "...b.B.N.B.b....",
    ".....B...B......",
    "..v..b...b..v...",
    ".V.....v.....V..",
    "V......V......V.",
];

const LUNGE: Art = [
    "................",
    "................",
    ".TTTT...........",
    "......GG........",
    ".......GG.......",
    "TTTTT..gG.......",
    ".......gG.......",
    ".LLLLLYGGSSSSS..",
    ".llllLYGGHHHHHHH",
    ".......gGsssss..",
    ".......gG.......",
    "TTTTT..gG.......",
    ".......GG.......",
    "......GG........",
    ".TTTT...........",
    "................",
];

const EN_GARDE: Art = [
    ".......SH.......",
    "......SSHs......",
    "......SSHs....ii",
    "......SSHs...iTi",
    "......SSHs..iTi.",
    "...Y..SSHs.iTi..",
    "....Y.SSHYiTi...",
    "......SYYYYi....",
    "...YY.YYHYE.YY..",
    "......SYYYE.....",
    "....Y.SSHE.Y....",
    "...Y..SSHs..Y...",
    "....GGGGGGGG....",
    "....g..LL..g....",
    ".......ll.......",
    ".......GG.......",
];

/// Someone standing, and someone hooded at their back with a blade out.
const SHADOWSTEP: Art = [
    "................",
    "..bb............",
    "..BB.......tt...",
    "..BB......tiit..",
    ".BBBB....tiVVt..",
    "BBBBBB...tiiiit.",
    "B.BB.B.HSSGiiit.",
    "B.BB.B....iiiii.",
    "..BB......iiiii.",
    ".BBBB.....iiiii.",
    ".B..B.....iiiii.",
    ".B..B....t.iii.t",
    ".B..B.....t.i...",
    "BB..BB...t..t.t.",
    "..........t...t.",
    "................",
];

/// A blade driven in to the hilt, and the venom bursting out round it.
const COUP_DE_GRACE: Art = [
    ".............GG.",
    "............gLG.",
    "........G..gLg..",
    "........GGgLg...",
    ".........GGg....",
    "........HSGG....",
    "...V...HSs.GG...",
    "......HSs.......",
    ".V..vHSs..v.....",
    "...VvSs.V.......",
    "..VVVsVVv..V....",
    ".vVRRVVV........",
    "V.VRrRVVv.V.....",
    "..vVVVvV........",
    "...v.V..v.......",
    "....V...........",
];

// The Barbarian's picks.

/// A maul brought down, and the ground split every way from under it.
const EARTHSHAKER: Art = [
    "................",
    "......WW........",
    "......WW........",
    "......WW........",
    "......ww........",
    "...SSSSSSSSSS...",
    "...SHSSSSSSSs...",
    "...SSSSSSSSss...",
    "...SSSSSSSSss...",
    "...ssssssssss...",
    ".H....YYYY....H.",
    "TTTTdTTddTTdTTTT",
    "TTTddTTdTTTddTTT",
    "ttddtttddttttddt",
    "tddttttdtttttttd",
    "................",
];

/// A cleaver, wet along its edge.
const BUTCHER: Art = [
    "................",
    "..SSSSSSSSSs....",
    "..SsSSSSSSSs....",
    "..SSSSSSSSSs....",
    "..HSSSSSSSSs....",
    "..HSSSSSSSSs....",
    "..HSSSSSSSSs....",
    "..RRHSRRSSSs....",
    "..RRRRRRRSSs....",
    "...R..RR..GG....",
    "...R...R..LL....",
    "......R...LL....",
    "...R......LL....",
    "..........LL....",
    "..........ll....",
    "................",
];

/// A war drum and the two sticks that beat it.
const DRUMBEAT: Art = [
    ".W............W.",
    ".BW..........WB.",
    "...W........W...",
    "....W......W....",
    ".....B....B.....",
    "...KKKKKKKKKK...",
    "..KKBBBBBBBBKK..",
    "..RKKKKKKKKKKR..",
    "..RGRRRGGRRRGR..",
    "..RRGRGRRGRGRR..",
    "..RRRGRRRRGRRR..",
    "..RRGRGRRGRGRR..",
    "..rGrrrGGrrrGr..",
    "...KKKKKKKKKK...",
    "....llllllll....",
    "................",
];

/// A coin, paid in blood.
const BLOOD_PRICE: Art = [
    "................",
    ".......R........",
    "......RRR.......",
    "......RRR.......",
    ".....RPRRR......",
    ".....RPRRr......",
    "......RRr.......",
    "................",
    "....GGGGGGGG....",
    "..GGYYYYYYYGGG..",
    ".GGYGGRRRRGGYGg.",
    ".GYGGRRRRRRGGYg.",
    ".GGYGGRRRRGGYGg.",
    ".gGGYYYYYYYGGgg.",
    "..ggggggggggg...",
    "................",
];

/// A standard in rags, still up on its heap of stones.
const LAST_STAND: Art = [
    ".......G........",
    ".......W........",
    ".......WRRRR....",
    ".......WRRRRRRR.",
    ".......WRRRRRRR.",
    ".......WRRGGRRR.",
    ".......WRRGGRR..",
    ".......WRRRRR.R.",
    ".......WRRR.R...",
    ".......WR.R.....",
    ".......W........",
    "......TWTT......",
    "....TTTWTTTT....",
    "...TTtTTTTtTT...",
    ".TTTTTTtTTTTTTT.",
    "................",
];

/// A headsman's axe, let fall in the block.
const EXECUTIONER: Art = [
    "............ww..",
    "...........WWw..",
    "..SSS.....WWw...",
    ".SSSSSS..WWw....",
    "HSSSSSSSWWw.....",
    "HSSSSSSWWS......",
    "HSSSSSWWSS......",
    ".HSSSWWSSS......",
    "..HHSSSSSSs.....",
    "WWWHHSSSSSsWWWW.",
    "WKWWWHHHSSWWWKW.",
    ".WWWWWRRHWWWWW..",
    ".wWWWWRRWWWWWw..",
    ".wWwWWRWWWWwWw..",
    ".wWWWWWWWWWWWw..",
    "................",
];

/// Boulders coming down a slope, one over another.
const AVALANCHE: Art = [
    "TT..............",
    "TTTT....TTT.....",
    "tTTTT..TTTTT....",
    "ttTTTT.TTtTT....",
    "tttTTT.tTTTt....",
    "tttt....ttt.....",
    "ttttt......TTTT.",
    "ttttt.TT..TTTTTT",
    "tttttTTTT.TTTtTT",
    "tttttTTTT.TTTTTT",
    "ttttttTT..tTTTTt",
    "ttttttt....tttt.",
    "tttttttttTT.....",
    "tttttttttTTTTT..",
    "tttttttttttttttt",
    "................",
];

/// A red mist, and two eyes alight in it.
const RED_MIST: Art = [
    "................",
    "......RRRR......",
    "...RRRRRRRRR....",
    "..RRRRRRRRRRRR..",
    ".RRRRRRRRRRRRRR.",
    ".RRYYRRRRRRYYRR.",
    "RRRRYYRRRRYYRRRR",
    "rRRRREYRRYERRRRr",
    ".rRRRRRRRRRRRRr.",
    "rr..rRRRRRRr..rr",
    "..rrr......rrr..",
    "rrr..rrrrrr..rr.",
    "...rr.....rr....",
    ".rr..rrrr...rrr.",
    ".....r....rr....",
    "................",
];

// The Ranger's picks.

/// An arrowhead, barbed all the way back, and what it brings out with it.
const BARBED_ARROWS: Art = [
    "...........SSSS.",
    ".........SSSSSH.",
    ".......SSSSSHHS.",
    ".....SSSSSHHSSS.",
    ".......SSHHSSSS.",
    "......SHHSSSSS..",
    ".....SWWSSSSSS..",
    "....S.WW.S.SS...",
    ".....WW..S.SS...",
    "....WW...S..S...",
    "...WW.......S...",
    "..WW....R...R...",
    ".WW.........R...",
    "WW......R..RRR..",
    "w.......R..RRR..",
    "............R...",
];

/// A skull, and the arrow that has done with it and is on its way.
const CARRY_THROUGH: Art = [
    "................",
    "..BBBBBB........",
    ".BBBBBBBB.......",
    ".BBBBBBBBB......",
    ".BdddBBdddB.....",
    ".BdddBBdddB.S...",
    ".BBBBddBBBB.SS..",
    "WWWBBddBBWWWWSSH",
    "wwwBBBBBBwwwwSSH",
    ".bBBBBBBBb..SS..",
    "..BdBdBdB...S...",
    "..BdBdBdB.......",
    "..bBbBbBb.......",
    "................",
    "................",
    "................",
];

/// An arrow driven down through a boot into the ice.
const PINNING_SHOT: Art = [
    ".......R.R......",
    ".......RWR......",
    ".......RWR......",
    "........W.......",
    "...LLLLLWL......",
    "...LKLLLWL......",
    "...LLLLLWL......",
    "...LLLLLWLL.....",
    "...LLLLLWLLLLL..",
    "...LLLLLWLLLLLL.",
    "...lllllWllllll.",
    ".F......S.....F.",
    "FHFFFFFFSFFFFHFF",
    "MFHFFMFFFFFMFFFM",
    "mMMFFMMMFFMMFMMm",
    "..mm..mm..mm....",
];

/// A wolf's head with a green brand on its brow.
const QUARRY: Art = [
    ".ii..........ii.",
    ".iTi........iTi.",
    ".iTTi......iTTi.",
    ".iTTTiiiiiiTTTi.",
    ".iTTTTTVVTTTTTi.",
    ".TTTTTVNNVTTTTT.",
    ".TTTTTVNNVTTTTT.",
    "TTYYTTTVVTTTYYTT",
    "TTdYYTTTTTTYYdTT",
    ".TTTTTTttTTTTTT.",
    "..tTTTttttTTTt..",
    "...tTTiiiiTTt...",
    "....tTiiiiTt....",
    "....tBtiitBt....",
    "......tttt......",
    "................",
];

/// A quiver, and the five arrows that fill it.
const FULL_QUIVER: Art = [
    ".R..R..R..R..R..",
    ".RW.RW.RW.RW.RW.",
    ".RW.RW.RW.RW.RW.",
    ".RW.RW.RW.RW.RW.",
    "..W..W.W.W..W...",
    "...W.W.W.W.W....",
    "...GGGGGGGGG....",
    "...LLLLLLLLl....",
    "...LKLLLLLLl....",
    "...LKLLLLLLl....",
    "...GGGGGGGGg....",
    "....KLLLLLl.....",
    "....KLLLLLl.....",
    "....LLLLLLl.....",
    "....GGGGGGg.....",
    "................",
];

/// One arrow through three, and hotter for each.
const THROUGH_AND_THROUGH: Art = [
    "................",
    "................",
    "...bb..ee..EE...",
    "...bb..ee..EE...",
    "..bbb.eee.EEE...",
    "..bbb.eee.EEE.S.",
    "RR.bb..ee..EE.SS",
    "RRWWWWWWWWWWWWSH",
    "RRWWWWWWWWWWWWSH",
    "RR.bb..ee..EE.SS",
    "..bbb.eee.EEE.S.",
    "..bbb.eee.EEE...",
    "...bb..ee..EE...",
    "...bb..ee..EE...",
    "................",
    "................",
];

/// A bow held at full draw, and not a tremor in it.
const STILLNESS: Art = [
    "........WW......",
    "......BW.WW.....",
    ".....B....WW....",
    "....B......WW...",
    "...B........W...",
    "..B.........WW..",
    ".B...........W..",
    "RRWWWWWWWWWWWWSH",
    "RRWWWWWWWWWWWWSH",
    ".B...........W..",
    "..B.........WW..",
    "...B........W...",
    "....B......WW...",
    ".....B....WW....",
    "......BW.WW.....",
    "........WW......",
];

/// An arrow gone wide, and the one sent back for it.
const SKIRMISHER: Art = [
    "................",
    "..............R.",
    "...S.........RR.",
    "..SS........RR..",
    ".HSrrrrrrrrrrR..",
    "..SS........RR..",
    "...S.........RR.",
    "..............R.",
    "................",
    ".R.........S....",
    ".RR........SS...",
    "..RR.......SSS..",
    "..RWWWWWWWWSSSH.",
    "..RR.......SSS..",
    ".RR........SS...",
    ".R.........S....",
];

// The Mage's picks.

/// A crystal of ice flying apart.
const SHATTER: Art = [
    "F......F......F.",
    ".F....FF..F..F..",
    ".....FHF.FF.....",
    "....FHHF.FFM....",
    "...FHHF.FFFFM...",
    "...FHHF.FFFMM...",
    "F..FHFF..FFMM..F",
    "FF.FHF..FFFMM.FF",
    "...FHFF.FFFMM...",
    "...FFHF..FFMM...",
    "...FFFM.FFMMM...",
    "....FFM.FFMM....",
    ".....FF..MM.....",
    "..F...F.FM...F..",
    ".F......F.....F.",
    "................",
];

/// Someone all of glass, cracked, with mana where the blood would be.
const GLASS_SKIN: Art = [
    "......CCCC......",
    ".....CHccCC.....",
    ".....CHccCC.....",
    "......CccC......",
    ".......CC.......",
    "....CCCCCCCC....",
    "...CHcccccccC...",
    "...CHccMMcccC...",
    "...CcCcMMcCcC...",
    "...CcCMMMMCcC...",
    "...CcCdMMMCcC...",
    "...CcCMdMMCcC...",
    "...HcCMMdMCcC...",
    ".....CMdMMC.....",
    ".....CMMCMC.....",
    ".....CC..CC.....",
];

/// A bolt of cold light, and the same bolt again behind it.
const ECHO: Art = [
    "................",
    "................",
    "..........FFF...",
    "........FFFFFF..",
    "...mmm.FFFHHFFF.",
    ".mmmmm.FFHHHHFF.",
    ".mm...MFFHHHHFFF",
    "mm...MMFFHHHHFFF",
    "mm...MMFFFHHFFF.",
    "mm...MM.FFFFFFF.",
    "mm....MM.FFFFF..",
    ".mm....MMMMMM...",
    ".mmmmm..........",
    "...mmmmm........",
    "................",
    "................",
];

/// A heart, and the lightning wrung out of it.
const OVERCHANNEL: Art = [
    "................",
    "..RRRR....RRRR..",
    ".RRRRRR..RRRRRR.",
    "RRPPRRRFFFRRRRRR",
    "RRPRRRFHFRRRRRRR",
    "RRRRRFHFRRRRRRRr",
    "RRRRFHFFFFRRRRRr",
    ".RRRRRRFHFRRRRr.",
    "..RRRRFHFRRRRr..",
    "...RRFHFRRRRr...",
    "....RFFRRRRr....",
    "....FF.RRRr.....",
    "....F...Rr......",
    "...FF...........",
    "...F............",
    "................",
];

/// The dim shape of someone gone, and a ring of cold light opening from it.
const AFTERIMAGE: Art = [
    ".....FFFFFF.....",
    "...FFM....MFF...",
    "..FM...mm...MF..",
    ".FM...mmmm...MF.",
    ".F....mmmm....F.",
    "FM.....mm.....MF",
    "F....mmmmmm....F",
    "F...mmmmmmmm...F",
    "F...m.mmmm.m...F",
    "F...m.mmmm.m...F",
    "FM....mmmm....MF",
    ".F....m..m....F.",
    ".FM...m..m...MF.",
    "..FM..m..m..MF..",
    "...FFM....MFF...",
    ".....FFFFFF.....",
];

/// A flake of snow, every arm of it.
const DEEP_FREEZE: Art = [
    ".......FF.......",
    ".....F.FF.F.....",
    "..F...FFFF...F..",
    "..FF...FF...FF..",
    ".FFFF..FF..FFFF.",
    "...FFM.FF.MFF...",
    "....MFFHHFFM....",
    "FFFFFFHHHHFFFFFF",
    "FFFFFFHHHHFFFFFF",
    "....MFFHHFFM....",
    "...FFM.FF.MFF...",
    ".FFFF..FF..FFFF.",
    "..FF...FF...FF..",
    "..F...FFFF...F..",
    ".....F.FF.F.....",
    ".......FF.......",
];

/// A black cloud, and three bolts out of it at once.
const SPELLSTORM: Art = [
    "................",
    ".....iiiii......",
    "...iisssssi.ii..",
    "..issSSssssisii.",
    ".issSSssssssssi.",
    ".issssssssssssii",
    "iisssssssssssssi",
    ".iiiiiiiiiiiiii.",
    "...FF..FF...FF..",
    "...F...F....F...",
    "..FF..FF...FF...",
    ".FFFF.FFFF.FFFF.",
    "...FF...FF...FF.",
    "..FF...FF...FF..",
    "..F....F....F...",
    ".F....F....F....",
];

/// A pool without a breath on it, and one drop to send the ring wide.
const STILL_WATERS: Art = [
    ".......F........",
    ".......F........",
    "......FHF.......",
    "......FMF.......",
    ".......F........",
    "................",
    ".....MMMMMM.....",
    "..MMMmmmmmmMMM..",
    ".MmmmFFFFFFmmmM.",
    "MmmFFmmmmmmFFmmM",
    "MmFmmmFHHFmmmFmM",
    "MmmFFmmmmmmFFmmM",
    ".MmmmFFFFFFmmmM.",
    "..MMMmmmmmmMMM..",
    ".....MMMMMM.....",
    "................",
];

// The Monk's picks.

/// A wave rearing back the way it came, with an arrow in its curl.
const RETURNING_TIDE: Art = [
    "................",
    "......FHHHF.....",
    "....FHFMMMFH....",
    "...FFMMMMMMFF...",
    "..FMMM....MMF...",
    "..FMM.......F...",
    ".FMM..S.....F...",
    ".FMM.SS.....R.R.",
    ".MMMSHWWWWWWWR..",
    ".MMM.SS.....R.R.",
    "MMMMM.S.........",
    "MMMMMM..........",
    "MmMMMMMM....FFF.",
    "mmmMMMMMMMMMMMMF",
    "mmmmmmMMMMmmmMMM",
    "................",
];

/// A tree, and as much of it under the ground as over.
const ROOTED: Art = [
    ".....VVVVVV.....",
    "...VVVVvVVVVV...",
    "..VVVVVVVVvVVV..",
    "..VvVVVVVVVVVV..",
    "...VVVvVVVvVV...",
    ".....VWVVWV.....",
    ".......WW.......",
    ".......WW.......",
    "gGGGGGGWWGGGGGGg",
    "......WWWW......",
    "....WWWWwWWW....",
    "..WWW.WWW..WWw..",
    ".WW..WW.WW...WW.",
    ".W..WW...WW...W.",
    "W..W..W...WW..W.",
    "...W..W....W....",
];

/// Someone sitting still, with more arms than anyone should have.
const HUNDRED_HANDS: Art = [
    "................",
    "KK....KKK....KK.",
    "KK...KKKKK...KK.",
    ".KK..KKKKK..KK..",
    "..KK..KKK..KK...",
    "KK.KK.LKL.KK.KK.",
    "KKKKKKRRRKKKKKK.",
    "....KKRRRKK.....",
    "...KKRRRRRKK....",
    "KKKK.RRRRR.KKKK.",
    "KK...RRRRR...KK.",
    ".....GGGGG......",
    "....RRRRRRR.....",
    "..RRRRRRRRRRR...",
    "..rrrrrrrrrrr...",
    "................",
];

/// One finger, and the one place it needs to touch.
const PRESSURE_POINT: Art = [
    "................",
    ".............v..",
    "...........v..V.",
    "............VV..",
    "RR.........VNNV.",
    "RRKKKKKKKKKVNNV.",
    "RRKKKKKKKKK.VV..",
    "RRKKKKLLL.....V.",
    "RRKKKKKK...v....",
    "RRKKLLLL.....v..",
    "RRKKKKKK........",
    "RRKKLLL.........",
    "rrKKKKK.........",
    "rrLLLL..........",
    "................",
    "................",
];

/// Stones coming down, and the ground broken up where they strike.
const FALLING_STONES: Art = [
    ".t...t...t......",
    ".t...t...t..t...",
    ".........t..t...",
    "..TTT.......t...",
    ".TTTTT..........",
    ".TTtTT...TTTT...",
    ".tTTTt..TTTTTT..",
    "..ttt...TTtTTT..",
    "........tTTTTt..",
    ".Y.......tttt..Y",
    "..E..T......T.E.",
    ".T.E..E.YY.E.E..",
    "TTTtTTddYYddTTTT",
    "ttttttTdddtttTtt",
    "tttdttttdtttdttt",
    "................",
];

/// A jar tipped out, and what was in it still warm.
const EMPTY_VESSEL: Art = [
    "................",
    ".....LLLLL......",
    "...LLKKLLLLL.GG.",
    "..LLKLLLLLLLLGG.",
    ".LLKLLLLLLLLLGPR",
    ".LLKLLLLLLLLLGRR",
    ".LLLLLLLLLLLLGRR",
    "..lLLLLLLLLLlGRR",
    "...llLLLLLll.GRR",
    ".....lllll...RPR",
    "............RRRR",
    "............RPRR",
    "...........RRRR.",
    "......RRRRRRPRRR",
    "....rRRPPRRRRRRR",
    "................",
];

/// A dial, its one shadow on the one hour.
const PERFECT_MOMENT: Art = [
    ".......YY.......",
    ".....GGYYGG.....",
    "...GGBBYYBBGG...",
    "..GBBBBEEBBBBG..",
    "..GBBBBiiBBBBG..",
    ".GBBBBBiiBBBBBG.",
    ".GBBBBBiiBBBBBG.",
    ".GbbBBBGGBBBbbG.",
    ".GbbBBBGGBBBbbG.",
    ".GBBBBBBBBBBBBG.",
    ".GBBBBBBBBBBBBG.",
    "..GBBBBBBBBBBG..",
    "..GBBBBbbBBBBG..",
    "...GGBBbbBBGG...",
    ".....GGGGGG.....",
    "................",
];

/// A crag of iron, hot at its heart, and a blade broken on it.
const MOUNTAIN: Art = [
    ".......SS.......",
    "......SHSs......",
    ".....SSHSss.....",
    ".....SHSSss.....",
    "....SSHSSsss....",
    "....SSSEEsss....",
    "...SSSEYYEsss...",
    "...SSSEYYEssi...",
    "..SSSSSEEsssii..",
    "..SSSSSssssiii..",
    ".SSSSsssssssiii.",
    ".SSssssssssiiii.",
    "SSsssssssiiiiiii",
    ".............H..",
    ".GLG.SHHS..HS...",
    "................",
];

// The Apprentice's picks.

/// A pair of dividers, stepped out to the inch.
const MEASURED_BLOW: Art = [
    ".......GG.......",
    "......GYYG......",
    "......GYYG......",
    ".......GG.......",
    "......GggG......",
    "......G..G......",
    ".....SG..GS.....",
    ".....SS..SS.....",
    "....SS....SS....",
    "....SGGGGGGS....",
    "...SS......SS...",
    "...SS......SS...",
    "..SS........SS..",
    "..S....RR....S..",
    ".R.R.R.RR.R.R.R.",
    "................",
];

/// A pawn, sent out two squares.
const OPENING_MOVE: Art = [
    "......BBBB......",
    ".....BBBBBB.....",
    ".....BBBBBb.....",
    "......BBBb......",
    ".....bbbbbb.....",
    "......BBBb......",
    "......BBBb......",
    ".....BBBBBb.....",
    "....BBBBBBBb....",
    "...BBBBBBBBBb...",
    "...bbbbbbbbbb...",
    "WWWWiiiiWWWWiiii",
    "WWWWiiiiWWWWiiii",
    "iiiiWWWWiiiiWWWW",
    "iiiiWWWWiiiiWWWW",
    "................",
];

/// An arm that has done it a thousand times.
const MUSCLE_MEMORY: Art = [
    "................",
    "..KKKKKK........",
    ".KKLKLKKK.......",
    ".KKLKLKKK.......",
    ".KKKKKKLL.......",
    "..KKKKKL........",
    "..KKKKK..KKK....",
    "..KKKKK.KKKKKK..",
    "..KKKKKKKBBKKKRR",
    ".KKKKKKKBKKKKKRR",
    ".KKKKKKKKKKKKKRR",
    ".KKKKKKKKKKKKKRR",
    "..KKKLKKKKKKKLRR",
    "...LLLLKKKKLLLRR",
    ".......LLLL...rr",
    "................",
];

/// A shield with not a scratch on it.
const UNBROKEN: Art = [
    "................",
    "..GGGGGGGGGGGG..",
    "..GSSSSSSSSSSG..",
    "..GSHHSSSSSSsG..",
    "..GSHSSSGGSSsG..",
    "..GSHSSSGGSSsG..",
    "..GSSSGGGGGGsG..",
    "..GSSSGGGGGGsG..",
    "..GSSSSSGGSSsG..",
    "...GSSSSGGSsG...",
    "...GSSSSGGSsG...",
    "....GSSSSSsG....",
    ".....GSSSsG.....",
    "......GSsG......",
    ".......GG.......",
    "................",
];

/// A stroke of light, and after it the ghost of the same.
const ECHOING_STROKE: Art = [
    "............HHH.",
    "..........HHHH..",
    "........HHHH....",
    "......YHHH...bbb",
    ".....YHH...bbb..",
    "....YHH..bbb....",
    "...YHH..bb......",
    "..YHH..bb.....ll",
    "..YH..bb....lll.",
    ".YHH.bb...lll...",
    ".YH..b...ll.....",
    ".YH.bb..ll......",
    ".Y..b..ll.......",
    ".Y..b..l........",
    "....b..l........",
    "................",
];

/// One blade set down, and the blow of it going out all round.
const WIDE_LESSON: Art = [
    ".......GG.......",
    ".......LL.......",
    ".....GGGGGG.....",
    ".......SH.......",
    ".......SH.......",
    ".......SH.......",
    ".......SH.......",
    "..EE...SH...EE..",
    ".E.....SH.....E.",
    "E...YYYSHYYY...E",
    "E..Y...YY...Y..E",
    "E..Y........Y..E",
    ".E..YYYYYYYY..E.",
    "..EE........EE..",
    "....EEEEEEEE....",
    "................",
];

/// A ribbon with neither end nor beginning.
const FLOW_STATE: Art = [
    "................",
    "................",
    "................",
    "..MMMM....MMMM..",
    ".MFFFMM..MFFFFM.",
    "MFM..MFMMFM..MFM",
    "FM....MFFM....MF",
    "FM.....FF.....MF",
    "FM....MFFM....MF",
    "MFM..MFMMFM..MFM",
    ".MFFFFM..MMFFFM.",
    "..MMMM....MMMM..",
    "................",
    "................",
    "................",
    "................",
];

/// The guild's seal on it, and the brand it leaves.
const PERFECTED: Art = [
    "....GGGGGGGG....",
    "...GYYYYYYYYG...",
    "..GYggggggggYG..",
    ".GYggg.NN.gggYG.",
    ".GYgg..NN..ggYG.",
    ".GYgNNNNNNNNgYG.",
    ".GYgg.NNNN.ggYG.",
    ".GYgg.NNNN.ggYG.",
    ".GYggNN..NNggYG.",
    "..GYggggggggYG..",
    "...GYYYYYYYYG...",
    "....GGGGGGGG....",
    "...RRRR..RRRR...",
    "...RRRR..RRRR...",
    "..RRRR....RRRR..",
    "..R..R....R..R..",
];

// The Necromancer's picks.

/// Three skulls, where another would have two.
const LEGION: Art = [
    "......BBBB......",
    ".....BBBBBB.....",
    ".....NNBBNN.....",
    ".....ddBBdd.....",
    ".....BBddBB.....",
    "......BdBB......",
    "......BdBB......",
    "..BBBB....BBBB..",
    ".BBBBBB..BBBBBB.",
    ".NNBBNN..NNBBNN.",
    ".ddBBdd..ddBBdd.",
    ".BBddBB..BBddBB.",
    "..BdBB....BBdB..",
    "..BdBB....BBdB..",
    "................",
    "................",
];

/// One dead warrior in a great horned helm.
const CHAMPION: Art = [
    "B..............B",
    "BB............BB",
    ".BB..SSSSSS..BB.",
    ".bBBSSHSSSSSBBb.",
    "..bBSHSSSSSsBb..",
    "...SSHSSSSSss...",
    "...SSSSSSSSss...",
    "...GGGGGGGGGG...",
    "...SddddddddS...",
    "...SdNNddNNdS...",
    "...SSddSSddSs...",
    "...SSSdSSdSSs...",
    "...SSBdBBdBss...",
    "....SBdBBdBs....",
    ".....bBbbBb.....",
    "................",
];

/// A cup held out, and the drops that fill it.
const BLOOD_TITHE: Art = [
    ".......R........",
    ".......R........",
    "......RRR.......",
    "......RPR...R...",
    "...R...R....R...",
    "................",
    "..GGGGGGGGGGGG..",
    "..GRRRPRRRRRRg..",
    "..GGRRRRRRRRgg..",
    "...GGYGGGGGgg...",
    "....GGGGGGgg....",
    "......GGGg......",
    ".......Gg.......",
    ".......Gg.......",
    ".....GGGGgg.....",
    "................",
];

/// Old bones crossed, and the green that eats them.
const GRAVE_ROT: Art = [
    ".BB..........BB.",
    "BBBB........BBBB",
    "BBBBB......BBBBB",
    ".BBBBb....bBBBB.",
    "...bBVv..vVBb...",
    "....bBVVVVBb....",
    ".....VVBBVV.....",
    "......VBBV......",
    ".....BVVVVB.....",
    "....BBbVVbBB....",
    ".BBBBb.VV.bVBBB.",
    "BBBBV..v...VBBBB",
    "BBBVV..V...VBBBB",
    ".BB.V......v.BB.",
    "....V..v...V....",
    "................",
];

/// A goat, and it does not know yet.
const SCAPEGOAT: Art = [
    ".bb..........bb.",
    "bbBb........bBbb",
    "bB.Bb......bB.Bb",
    "bB..Bb....bB..Bb",
    "bB...BBBBBB...Bb",
    ".bB..BBBBBB..Bb.",
    "..bKKBBBBBBKKb..",
    ".KKKKBBBBBBKKKK.",
    "..KKBYdBBdYBKK..",
    "....BBBBBBBB....",
    ".....BBBBBB.....",
    ".....BBBBBB.....",
    "......BPPB......",
    "......BddB......",
    ".......bb.......",
    ".......b........",
];

/// A hand of bone, up out of its grave.
const NO_REST: Art = [
    "......B.B.......",
    "....B.B.B.B.....",
    "....B.B.B.B.....",
    "....b.b.b.b.....",
    "....B.B.B.B..B..",
    "....B.B.B.B.B...",
    "....bBBBBBbbB...",
    ".....BBBBBBB....",
    "......BBBB......",
    ".......BB.......",
    ".......BB.......",
    "....t..Bb..t....",
    "...tlltBBtllt...",
    ".tlLLllbbllLLlt.",
    "llLLllLLLLllLLll",
    "................",
];

/// A coffin with its lid pushed aside, and a light on in it.
const SECOND_BURIAL: Art = [
    "................",
    ".....WWWWWW.....",
    "....WKKKKKKwN...",
    "...WKKKGGKKKwNN.",
    "...WKKKGGKKKwNNn",
    "..WKKGGGGGGKKwNN",
    "..WKKGGGGGGKKwNN",
    "...WKKKGGKKKwNNn",
    "...WKKKGGKKKwNN.",
    "...WKKKGGKKKwNn.",
    "....WKKGGKKwNN..",
    "....WKKKKKKwNn..",
    "....WKKKKKKwN...",
    ".....WKKKKwNn...",
    ".....wwwwwwn....",
    "................",
];

/// Hooded dead in file, a light carried before them.
const PROCESSION: Art = [
    "................",
    ".............E..",
    "............EYE.",
    ".KK...KK...KKW..",
    "KKKK.KKKK.KKKW..",
    "KBBK.KBBK.KBBW..",
    "KddK.KddK.KddW..",
    "KBBK.KBBK.KBBW..",
    "LLLL.LLLL.LLLK..",
    "LLLL.LLLL.LLLW..",
    "LLLL.LLLL.LLLW..",
    "LLLL.LLLL.LLLW..",
    "LLLL.LLLL.LLLW..",
    "lLLl.lLLl.lLLW..",
    ".ll...ll...llW..",
    "tttttttttttttttt",
];

// The Swashbuckler's picks.

/// Two at the ends of their blades, and nobody else.
const DUELLIST: Art = [
    "................",
    "..BB........bb..",
    "..BB........bb..",
    "...R........i...",
    "..RRR.S..S.iii..",
    ".RRRRKSHHSbiiii.",
    ".RRR...SS...iii.",
    ".RRR..S..S..iii.",
    "..RR........ii..",
    "..LLL......iii..",
    ".LL.LL....ii.ii.",
    ".L...L....i...i.",
    "LL...LL..ii...ii",
    "................",
    "TTTTTTTTTTTTTTTT",
    "................",
];

/// A bottle, held by the wrong end.
const BRAWLER: Art = [
    ".............KK.",
    "............KKKK",
    "...........CKKKK",
    "..........CcKKK.",
    ".........CcCK...",
    "...C....CcCc....",
    "..CC..CCcCCc....",
    ".C.CCCHcccCc....",
    ".CCHHccccCcc....",
    "..CHccccCcc.....",
    "CCCccccCcc......",
    ".CcccCccc.......",
    "...CcCcc........",
    ".C..C.c...H.....",
    "........C.......",
    "....H...........",
];

/// A handful of grit, on its way to somebody's eye.
const DIRTY_FIGHTING: Art = [
    "..........BBBB..",
    ".........BBiiBB.",
    "........BBBiiBBB",
    ".......G.BBiiBB.",
    ".....B..G.BBBB..",
    "....G.B..G......",
    "...K.G..B.......",
    ".K.KK.B..G......",
    ".KK.KK.G........",
    ".KKKKKK.........",
    "KKKKKKK.........",
    "KKKKKK..........",
    ".KKKK...........",
    "RRLL............",
    "RRR.............",
    "rR..............",
];

/// A hat swept off, and the plume on it.
const FLOURISH: Art = [
    "................",
    "RRRR............",
    "RPRRRR..........",
    ".RPPRRRR........",
    "..RRPPRRR.......",
    "....RRPRRR......",
    ".....RPRRLLLL...",
    "......RPRLLLLL..",
    "......RRLLLLLL..",
    ".......GGGGGGG..",
    "......LLLLLLLL..",
    ".KKLLLLLLLLLLLK.",
    "KLLLLLLLLLLLLLLK",
    ".lllllllllllll..",
    "...lllllllll....",
    "................",
];

/// The answer, and it is a sharp one.
const QUICK_REPLY: Art = [
    "................",
    "..BBBBBBBBBBBB..",
    ".BBBBBBBBBBBBBB.",
    "BBBBGBBBBBBBBBBB",
    "BBBBGBBBBBBBBBBB",
    "BLLLGSSSSSSSSBBB",
    "BLLLGsssssssssSB",
    "BBBBGBBBBBBBBBBB",
    "BBBBGBBBBBBBBBBB",
    ".BBBBBBBBBBBBBB.",
    "..BBBBBBBBBBBB..",
    "...BBB..........",
    "..BBB...........",
    "..BB............",
    ".B..............",
    "................",
];

/// Four blades wheeling round one still point.
const BLADE_DANCE: Art = [
    "....HSS.........",
    "......HSS.......",
    ".......HSS.....H",
    ".......HSS....HS",
    ".......HSS...HSS",
    "......HSS...HSS.",
    "HHHH..GGLL.HSS..",
    "SSSSSSGYYGHSS...",
    ".SSSSSGYYGSSHHHH",
    "...SSHLLGGSSSSSS",
    "..SSH...SSHSSSS.",
    ".SSH...SSH......",
    "SSH...SSH.......",
    "SH....SSH.......",
    "H.....SSH.......",
    ".......SSH......",
];

/// The curtain up, and one star between.
const SHOWSTOPPER: Art = [
    "GGGGGGGGGGGGGGGG",
    "RRRRRRRRRRRRRRRR",
    "RrRRrRRrRRrRRrRR",
    "RRrRR.rRr.RRrRRR",
    "RRrRr......rRrRR",
    "RrRR...YY...RRrR",
    "RrRr...YY...rRrR",
    "RrR..YYYYYY..RrR",
    "RGG...YYYY...GGR",
    "GRr...YYYY...rRG",
    "RrR..YY..YY..RrR",
    "RrRr........rRrR",
    "RrRr........rRrR",
    "RrRRr......rRRrR",
    "WWWWWWWWWWWWWWWW",
    "wwwwwwwwwwwwwwww",
];

/// Cut after cut after cut.
const THOUSAND_CUTS: Art = [
    "..R....R....R...",
    ".RR...RR...RR..R",
    ".R....R....R..RR",
    "R....R....R...R.",
    "....R....R...R..",
    "...RR...RR..RR..",
    "..RR...RR..RR..R",
    "..R....R...R..RR",
    ".R....R...R...R.",
    "R....R...R...R..",
    "....RR..RR..RR..",
    "...RR..RR..RR...",
    "...R...R...R...R",
    "..R...R...R...RR",
    ".R...R...R...RR.",
    "R...R...R....R..",
];

// The Rogue's picks.

/// A wound that has gone bad.
const FESTERING: Art = [
    "................",
    "......KKKK......",
    "...KKKKrrKKKK...",
    "..KKKrRRRRrKKK..",
    "..KKrRVVVRRrKK..",
    ".KKrRVVVVVRrKKK.",
    ".KKrRVNVVVVRrKK.",
    ".KKrVVVVVNVRrKK.",
    ".KKrRVVNVVVRrKK.",
    ".KKKrRVVVVRrKKK.",
    "..KKrRRVVVRrKK..",
    "..KKKrRRVRrKKK..",
    "...KKKKrVrKKK...",
    ".....KKKVKK.....",
    "........V.......",
    "........v.......",
];

/// A knife in, and turned.
const TWIST_THE_KNIFE: Art = [
    ".......GG.......",
    ".......LL.......",
    "..VVV..LL.......",
    ".VV....LL..VV...",
    "VV...GGGGGG.VV..",
    "V......SH....VV.",
    "V......SH.....V.",
    "V......SH.....V.",
    "VV.....SH.....V.",
    ".VV....SH....VV.",
    "..VVV..SH..VVV..",
    "....VVVSHVVV..V.",
    ".......SH...V.V.",
    ".......SR....VV.",
    ".......RR..VVVV.",
    ".......R........",
];

/// Someone in a cloak, already half smoke.
const VANISH: Art = [
    "......iiii......",
    ".....iiiiii.....",
    "....iiiddiii....",
    "....iiddddii....",
    "....iiddddii....",
    "...iiiiddiiii...",
    "..iiiiiiiiiiii..",
    "..iiisiiiisiii..",
    "..iisiisiiiis.i.",
    "...s.ii.iis.i...",
    ".s..s..i.s..s.s.",
    "..ss.s..s.s..s..",
    ".s..ss.s...ss..s",
    "s.ss..s.ss..s.s.",
    "..s.s...s.s..s..",
    ".....s.s....s...",
];

/// An eye that has seen its moment, a blade for its pupil.
const OPPORTUNIST: Art = [
    "................",
    "................",
    ".....GGGGGG.....",
    "...GGBBSSBBGG...",
    "..GBBBGSHGBBBG..",
    ".GBBBGGSHGGBBBG.",
    "GBBBGGYSHYGGBBBG",
    "GBBBGGYSHYGGBBBG",
    "GBBBGGYSHYGGBBBG",
    ".GBBBGGSHGGBBBG.",
    "..GBBBGSHGBBBG..",
    "...GGBBSHBBGG...",
    ".....GGGGGG.....",
    ".......LL.......",
    ".......LL.......",
    "................",
];

/// A dark chain running from one knife to the next.
const CHAIN_OF_SHADOWS: Art = [
    "S...............",
    "HS..............",
    ".HSG............",
    "..GGiii.........",
    "..GiisSi........",
    "...iS..Si.......",
    "...is..siss.....",
    "...iS..Ssi.s....",
    "....issisi.is...",
    ".....iisi..is...",
    "......s....is...",
    "......ss..isi...",
    ".......siisiiG..",
    "........sssiGG..",
    "............GGS.",
    "..............HS",
];

/// The long beak of a plague mask.
const PLAGUE_BEARER: Art = [
    "....llllll......",
    "..llllllllll....",
    "llllllllllllll..",
    "...LLLLLLLL.....",
    "..LLLKKKKKLL....",
    "..LLKCCCKKKL....",
    "..LLKCVCKKKKL...",
    "..LLKCCCKKKKKL..",
    "..LLLKKKKKKKKKL.",
    "..lLLLKKLKKKKKKK",
    "...lLLLLLLLLKKKK",
    "....lLLLLl..LLKK",
    "....llllll....LK",
    "...llllllll.....",
    "..llllllllll....",
    "................",
];

/// A heart, and the thin blade that knew where it was.
const ASSASSIN: Art = [
    ".............LL.",
    "............LLl.",
    ".........G.LLl..",
    "..RRRR...GGLl...",
    ".RRRRRR.RRGG....",
    "RRPPRRRRRHSGG...",
    "RRPRRRRRHSRR....",
    "RRRRRRRHSRRRr...",
    "RRRRRRHSRRRRr...",
    ".RRRRHSRRRRr....",
    "..RRHSRRRRr.....",
    "...HSRRRRr......",
    "..HSRRRRr.......",
    ".HS..RRr........",
    "HS....r.........",
    "S...............",
];

/// A tall bottle of it, and all eight drops to come.
const LONG_GOODBYE: Art = [
    "................",
    "..WW............",
    "..WW......V...V.",
    ".CCCC....VVV.VVV",
    "..CC......v...v.",
    "..CC............",
    ".CCCC.....V...V.",
    "CHccCC...VVV.VVV",
    "CHVVVC....v...v.",
    "CHVVvC..........",
    "CBBBBC....V...V.",
    "CBddBC...VVV.VVV",
    "CBBBBC....v...v.",
    "CVVVvC....V...V.",
    "CCCCCC...VVV.VVV",
    "..........v...v.",
];

// The races, each a head facing out of the picture.

/// A Human: a face in a blue hood, and nothing odd about it.
const HUMAN: Art = [
    ".......MM.......",
    ".....MMMMMM.....",
    "....MMMMMMMm....",
    "...MMmmmmmmMm...",
    "..MMmllllllmMm..",
    "..MMlllKKlllMm..",
    "..MMlKKKKKKlMm..",
    "..MmKddKKddKmm..",
    "..MmKKKKKKKKmm..",
    "..MmKKKLLKKKmm..",
    "..MmKKKLLKKKmm..",
    "..MMmKKKKKKmMm..",
    "...MmKllllKmm...",
    "...MMmKKKKmMm...",
    "..MMMMmLLmMMmm..",
    "..MMMMMmmMMMmm..",
];

/// An Elf: long ears and pale hair.
const ELF: Art = [
    "................",
    ".....YYYYYY.....",
    "....YYYYYYYY....",
    "BB..YYYBBYYY..BB",
    "BBB.YYBBBBYY.BBB",
    ".BBBYBBBBBBYBBB.",
    ".bBBYBBBBBBYBBb.",
    "..bBBVdBBdVBBb..",
    "...bBBBBBBBBb...",
    "...YBBBbbBBBY...",
    "...YYBBbbBBYY...",
    "...YYBBBBBBYY...",
    "...YYYBPPBYYY...",
    "...YY.BBBB.YY...",
    "...YY..bb..YY...",
    "...Y........Y...",
];

/// A Skeleton: the skull, and a cold light in it.
const SKELETON: Art = [
    "................",
    "....BBBBBBBB....",
    "...BHHBBBBBBB...",
    "..BHBBBBBBBBBb..",
    "..BBBBBBBBBBBb..",
    "..BdddBBBBdddb..",
    "..BdNdBBBBdNdb..",
    "..BdddBddBdddb..",
    "..bBBBBddBBBBb..",
    "...bBBBBBBBBb...",
    "....BBBBBBBB....",
    "....BdBdBdBd....",
    "....bdbdbdbd....",
    "....BBBBBBBB....",
    ".....bbbbbb.....",
    "................",
];

/// A Gnome: a red hat, and a beard to the chest.
const GNOME: Art = [
    "......RRRRR.....",
    ".....RRRRRRRR...",
    "....RRRRRr.RRR..",
    "....RRRRRRr..R..",
    "...RRRRRRRr.....",
    "...RRRRRRRRr....",
    ".GGGGGGGGGGGGGG.",
    "..LKKKKKKKKKKL..",
    "..LKddKKKKddKL..",
    "..HKKKKPPKKKKH..",
    "..HHHHHPPHHHHH..",
    "..HHHHHHHHHHHH..",
    "..HHHHHllHHHHH..",
    "...HHHHHHHHHH...",
    "....HHHHHHHH....",
    "......HHHH......",
];

/// A Goblin: green, all ears and grin.
const GOBLIN: Art = [
    "................",
    ".....VVVVVV.....",
    "....VVVVVVVV....",
    "VV..VVVVVVVV..VV",
    "VVVVVVVVVVVVVVVV",
    "vVvvVYYVVYYVvvVv",
    ".vVvVYdVVdYVvVv.",
    "..vVVVVvvVVVVv..",
    "...vVVVvvVVVv...",
    "....VVVvvVVV....",
    "...VdVVVVVVdV...",
    "...VddddddddV...",
    "....VdBddBdV....",
    "....vVddddVv....",
    ".....vVVVVv.....",
    ".......vv.......",
];

/// An Orc: a heavy jaw, and the tusks up out of it.
const ORC: Art = [
    "......iiii......",
    ".......ii.......",
    "....vvvvvvvv....",
    "...vVVvvvvvvv...",
    "v..vvvvvvvvvv..v",
    "vv.vddvvvvddv.vv",
    ".vvvvddvvddvvvv.",
    "..vvvEEvvEEvvv..",
    "..vvvvvvvvvvvv..",
    ".vHvvvdvvdvvvHv.",
    ".vHvvvvvvvvvvHv.",
    ".vHHvvvvvvvvHHv.",
    ".vHHddddddddHHv.",
    ".vvvvvvvvvvvvvv.",
    "..vvvvvvvvvvvv..",
    "....vvvvvvvv....",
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
    fn a_passive_works_in_a_colour_of_its_picture() {
        for sigil in Sigil::ALL {
            let c = [16, 8, 0].map(|by| ((sigil.light() >> by) & 0xff) as i32);
            assert_eq!(c.into_iter().max(), Some(LIT as i32), "{sigil:?}");
        }
        // Blood is red, frost blue and poison green.
        let of = |sigil: Sigil| [16, 8, 0].map(|by| (sigil.light() >> by) & 0xff);
        let [r, g, b] = of(Sigil::BloodPrice);
        assert!(r > 2 * g && r > 2 * b);
        let [r, g, b] = of(Sigil::DeepFreeze);
        assert!(b > g && g > r);
        let [r, g, b] = of(Sigil::TwistTheKnife);
        assert!(g > r && g > b);
    }

    #[test]
    fn every_perk_trait_and_passive_has_a_sigil_of_its_own() {
        let mut seen = Vec::new();
        for class in Class::ALL {
            seen.extend(training::catalogue(class).iter().map(|d| d.sigil));
            seen.extend(traits::passive(class).map(|p| p.sigil));
        }
        seen.extend(Trait::ALL.map(|t| t.def().sigil));
        seen.extend(crate::races::Race::ALL.map(|r| r.def().sigil));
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
