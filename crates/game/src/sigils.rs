//! Sigils: the small pictures that stand for a perk, a trait, a passive or a
//! race, the class emblems, and the game's own mark for its window (spec
//! 4.8: no painted art).
//!
//! Each is a list of pieces, carved and lit by [`crate::relief`]: a file to
//! a class, and one each for the races, the info tiles' signs and the
//! game's own mark.

use engine::{Color, Image, Ui};

use crate::{
    etching::{self, Mark},
    items::Class,
    pixel_art::Style,
    relief::{self, Piece},
};

#[rustfmt::skip]
pub(crate) mod apprentice;
#[rustfmt::skip]
pub(crate) mod barbarian;
#[rustfmt::skip]
mod bargains;
#[rustfmt::skip]
mod game;
#[rustfmt::skip]
pub(crate) mod mage;
#[rustfmt::skip]
pub(crate) mod monk;
#[rustfmt::skip]
pub(crate) mod necromancer;
#[rustfmt::skip]
pub(crate) mod races;
#[rustfmt::skip]
pub(crate) mod ranger;
#[rustfmt::skip]
pub(crate) mod rogue;
#[rustfmt::skip]
pub(crate) mod signs;
#[rustfmt::skip]
pub(crate) mod swashbuckler;

/// Units across (and down) a sigil, as a screen lays one out.
pub const GRID: f32 = 16.0;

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
    /// Whatever relic is worn ([`crate::relics::Relic`]).
    Relic,
    /// Whatever bargains were struck ([`crate::altars::Bargain`]).
    Bargain,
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
        Sigil::Relic,
        Sigil::Bargain,
    ];

    /// Its picture, as pieces to be carved ([`crate::relief`]).
    pub(crate) fn pieces(self) -> Vec<Piece> {
        match self {
            Sigil::ThickHide => barbarian::thick_hide(),
            Sigil::HeavyHands => barbarian::heavy_hands(),
            Sigil::SecondWind => barbarian::second_wind(),
            Sigil::Bulwark => barbarian::bulwark(),
            Sigil::SteadyAim => ranger::steady_aim(),
            Sigil::FleetFoot => ranger::fleet_foot(),
            Sigil::QuickDraw => ranger::quick_draw(),
            Sigil::LongWind => ranger::long_wind(),
            Sigil::DeepWell => mage::deep_well(),
            Sigil::QuickTongue => mage::quick_tongue(),
            Sigil::Wellspring => mage::wellspring(),
            Sigil::ArcaneMastery => mage::arcane_mastery(),
            Sigil::Bloodinfused => barbarian::bloodinfused(),
            Sigil::Alexithymia => barbarian::alexithymia(),
            Sigil::BigGameHunter => ranger::big_game_hunter(),
            Sigil::Powersurge => mage::powersurge(),
            Sigil::Believer => mage::believer(),
            Sigil::CrackedTheBooks => mage::cracked_the_books(),
            Sigil::Whirl => barbarian::whirl(),
            Sigil::WarCry => barbarian::war_cry(),
            Sigil::Volley => ranger::volley(),
            Sigil::PiercingShot => ranger::piercing_shot(),
            Sigil::Nova => mage::nova(),
            Sigil::Blink => mage::blink(),
            Sigil::StoneBody => monk::stone_body(),
            Sigil::OpenPalm => monk::open_palm(),
            Sigil::LightStep => monk::light_step(),
            Sigil::Unmoved => monk::unmoved(),
            Sigil::Ironfist => monk::ironfist(),
            Sigil::MastersDisciple => monk::masters_disciple(),
            Sigil::HardKnocks => apprentice::hard_knocks(),
            Sigil::ByRote => apprentice::by_rote(),
            Sigil::LongHours => apprentice::long_hours(),
            Sigil::Masterpiece => apprentice::masterpiece(),
            Sigil::WeaponSpecialization => apprentice::weapon_specialization(),
            Sigil::WellDisciplined => apprentice::well_disciplined(),
            Sigil::SpellSpecialization => apprentice::spell_specialization(),
            Sigil::GraveCold => necromancer::grave_cold(),
            Sigil::LastRites => necromancer::last_rites(),
            Sigil::BlackWell => necromancer::black_well(),
            Sigil::BlackTongue => necromancer::black_tongue(),
            Sigil::PutridMagic => necromancer::putrid_magic(),
            Sigil::Gravelord => necromancer::gravelord(),
            Sigil::SeaLegs => swashbuckler::sea_legs(),
            Sigil::CutAndThrust => swashbuckler::cut_and_thrust(),
            Sigil::FullSails => swashbuckler::full_sails(),
            Sigil::TurnedBlade => swashbuckler::turned_blade(),
            Sigil::Seadog => swashbuckler::seadog(),
            Sigil::Captain => swashbuckler::captain(),
            Sigil::Parrrley => swashbuckler::parrrley(),
            Sigil::SoftSoles => rogue::soft_soles(),
            Sigil::KnifeWork => rogue::knife_work(),
            Sigil::CatchBreath => rogue::catch_breath(),
            Sigil::StrongBrew => rogue::strong_brew(),
            Sigil::PoisonedWeapon => rogue::poisoned_weapon(),
            Sigil::Barter => rogue::barter(),
            Sigil::Thief => rogue::thief(),
            Sigil::PalmStrike => monk::palm_strike(),
            Sigil::IronBody => monk::iron_body(),
            Sigil::MasterStroke => apprentice::master_stroke(),
            Sigil::SecondNature => apprentice::second_nature(),
            Sigil::DeathMark => necromancer::death_mark(),
            Sigil::Unbind => necromancer::unbind(),
            Sigil::Lunge => swashbuckler::lunge(),
            Sigil::EnGarde => swashbuckler::en_garde(),
            Sigil::Shadowstep => rogue::shadowstep(),
            Sigil::CoupDeGrace => rogue::coup_de_grace(),
            Sigil::Earthshaker => barbarian::earthshaker(),
            Sigil::Butcher => barbarian::butcher(),
            Sigil::Drumbeat => barbarian::drumbeat(),
            Sigil::BloodPrice => barbarian::blood_price(),
            Sigil::LastStand => barbarian::last_stand(),
            Sigil::Executioner => barbarian::executioner(),
            Sigil::Avalanche => barbarian::avalanche(),
            Sigil::RedMist => barbarian::red_mist(),
            Sigil::BarbedArrows => ranger::barbed_arrows(),
            Sigil::CarryThrough => ranger::carry_through(),
            Sigil::PinningShot => ranger::pinning_shot(),
            Sigil::Quarry => ranger::quarry(),
            Sigil::FullQuiver => ranger::full_quiver(),
            Sigil::ThroughAndThrough => ranger::through_and_through(),
            Sigil::Stillness => ranger::stillness(),
            Sigil::Skirmisher => ranger::skirmisher(),
            Sigil::Shatter => mage::shatter(),
            Sigil::GlassSkin => mage::glass_skin(),
            Sigil::Echo => mage::echo(),
            Sigil::Overchannel => mage::overchannel(),
            Sigil::Afterimage => mage::afterimage(),
            Sigil::DeepFreeze => mage::deep_freeze(),
            Sigil::Spellstorm => mage::spellstorm(),
            Sigil::StillWaters => mage::still_waters(),
            Sigil::ReturningTide => monk::returning_tide(),
            Sigil::Rooted => monk::rooted(),
            Sigil::HundredHands => monk::hundred_hands(),
            Sigil::PressurePoint => monk::pressure_point(),
            Sigil::FallingStones => monk::falling_stones(),
            Sigil::EmptyVessel => monk::empty_vessel(),
            Sigil::PerfectMoment => monk::perfect_moment(),
            Sigil::Mountain => monk::mountain(),
            Sigil::MeasuredBlow => apprentice::measured_blow(),
            Sigil::OpeningMove => apprentice::opening_move(),
            Sigil::MuscleMemory => apprentice::muscle_memory(),
            Sigil::Unbroken => apprentice::unbroken(),
            Sigil::EchoingStroke => apprentice::echoing_stroke(),
            Sigil::WideLesson => apprentice::wide_lesson(),
            Sigil::FlowState => apprentice::flow_state(),
            Sigil::Perfected => apprentice::perfected(),
            Sigil::Legion => necromancer::legion(),
            Sigil::Champion => necromancer::champion(),
            Sigil::BloodTithe => necromancer::blood_tithe(),
            Sigil::GraveRot => necromancer::grave_rot(),
            Sigil::Scapegoat => necromancer::scapegoat(),
            Sigil::NoRest => necromancer::no_rest(),
            Sigil::SecondBurial => necromancer::second_burial(),
            Sigil::Procession => necromancer::procession(),
            Sigil::Duellist => swashbuckler::duellist(),
            Sigil::Brawler => swashbuckler::brawler(),
            Sigil::DirtyFighting => swashbuckler::dirty_fighting(),
            Sigil::Flourish => swashbuckler::flourish(),
            Sigil::QuickReply => swashbuckler::quick_reply(),
            Sigil::BladeDance => swashbuckler::blade_dance(),
            Sigil::Showstopper => swashbuckler::showstopper(),
            Sigil::ThousandCuts => swashbuckler::thousand_cuts(),
            Sigil::Festering => rogue::festering(),
            Sigil::TwistTheKnife => rogue::twist_the_knife(),
            Sigil::Vanish => rogue::vanish(),
            Sigil::Opportunist => rogue::opportunist(),
            Sigil::ChainOfShadows => rogue::chain_of_shadows(),
            Sigil::PlagueBearer => rogue::plague_bearer(),
            Sigil::Assassin => rogue::assassin(),
            Sigil::LongGoodbye => rogue::long_goodbye(),
            Sigil::Human => races::human(),
            Sigil::Elf => races::elf(),
            Sigil::Skeleton => races::skeleton(),
            Sigil::Gnome => races::gnome(),
            Sigil::Goblin => races::goblin(),
            Sigil::Orc => races::orc(),
            Sigil::Relic => bargains::relic(),
            Sigil::Bargain => bargains::bargain(),
        }
    }

    /// The light its passive shows itself in as it works: that of
    /// the light in the picture, or the most vivid thing in it, so that the motes over a
    /// fight and the sigil lit below it are known for one another. As bright
    /// as an enchant's.
    pub(crate) fn light(self) -> u32 {
        let vivid = |p: &Piece| {
            let c = p.colour();
            let (low, high) = (c.iter().min(), c.iter().max());
            (p.is_light(), high.zip(low).map(|(h, l)| h - l))
        };
        let best = self
            .pieces()
            .iter()
            .max_by_key(|p| vivid(p))
            .map(Piece::colour);
        let c = best.unwrap_or([u8::MAX; 3]).map(u32::from);
        let most = c.into_iter().max().unwrap_or(0).max(1);
        c.into_iter()
            .fold(0, |all, v| (all << 8) | (v * LIT / most))
    }
}

/// The emblem of `class`, as pieces to be carved.
pub(crate) fn emblem(class: Class) -> Vec<Piece> {
    match class {
        Class::Barbarian => barbarian::emblem(),
        Class::Ranger => ranger::emblem(),
        Class::Mage => mage::emblem(),
        Class::Monk => monk::emblem(),
        Class::Apprentice => apprentice::emblem(),
        Class::Necromancer => necromancer::emblem(),
        Class::Swashbuckler => swashbuckler::emblem(),
        Class::Rogue => rogue::emblem(),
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
/// burning in the dark, in a brass frame, `size` pixels square.
pub fn window_icon(size: u32) -> Image {
    relief::carve(&game::torch(), size, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        training,
        traits::{self, Trait},
    };
    use engine::Color;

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
        seen.extend([Sigil::Relic, Sigil::Bargain]);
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
    fn a_sigil_is_drawn_as_one_picture() {
        for &s in Sigil::ALL {
            for style in [Style::Full, Style::Mono(Color::WHITE)] {
                let mut ui = Ui::new(64, 64);
                draw(&mut ui, s, 0.0, 0.0, 2.0, style);
                assert_eq!(ui.quad_count(), 1, "{s:?}");
            }
        }
    }

    #[test]
    fn the_window_icon_is_solid_and_bright_in_the_middle() {
        let icon = window_icon(64);
        assert_eq!((icon.width, icon.height), (64, 64));
        for at in 6..58 {
            assert_eq!((icon.get(at, 2)[3], icon.get(2, at)[3]), (255, 255));
        }
        let (fire, stone) = (icon.get(32, 34), icon.get(13, 34));
        assert!(fire[0] > 200 && stone[0] < 100, "{fire:?} {stone:?}");
    }

    /// Writes the mark to `target/icon.png`, to make `icon/soulink.ico` of:
    /// `cargo test -p game the_icon_as_a_picture -- --ignored`.
    #[test]
    #[ignore = "writes a picture"]
    fn the_icon_as_a_picture() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/icon.png");
        window_icon(256).save_png(path.as_ref()).unwrap();
    }
}
