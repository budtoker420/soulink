//! Every sound in the game, each a recipe rendered from layers and kept
//! dark and dry: struck bone, wood and metal are banks of decaying modes;
//! strings are plucked; air, cloth and stone are pink and brown noise in
//! steep bands; the living have voices, a pulsed throat through formants.
//! Nothing hisses: every recipe is cut off steeply well below 8 kHz. Each
//! sound has several variants from different seeds; the dice also nudge
//! pitches, timings and balances, so no two variants are alike.

mod combat;
mod creatures;
mod magic;
mod materials;
mod props;
mod reward;
mod world;

use super::dsp::{Dice, finish};
use combat::*;
use creatures::*;
use magic::*;
use props::*;
use reward::*;
use world::*;

/// A sound the game can play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SoundId {
    /// The player's swing with a quick weapon.
    SwingLight,
    /// The player's swing with a mace or a great axe.
    SwingHeavy,
    /// A swing that met nothing: the follow-through.
    Miss,
    /// A blow landing on a skeleton.
    HitBone,
    /// A blow landing on a ghoul.
    HitFlesh,
    /// A blow landing on a brute's or a lord's armour.
    HitArmour,
    /// The low end under a heavy blow.
    Thump,
    BowDraw,
    BowRelease,
    /// An arrow striking a body (played with the body's own hit).
    ArrowImpact,
    /// An arrow striking stone and clattering down.
    ArrowWall,
    /// Gathering a spell.
    Cast,
    /// A bolt leaving the hand.
    BoltRelease,
    /// A bolt bursting where it lands.
    BoltBurst,
    /// A cast with no mana behind it.
    Fizzle,
    NoticeSkeleton,
    NoticeGhoul,
    NoticeBrute,
    NoticeLord,
    /// A skeleton drawing back to strike.
    TellSkeleton,
    /// A ghoul drawing back to strike.
    TellGhoul,
    /// A brute or a lord drawing back to strike.
    TellHeavy,
    DeathSkeleton,
    DeathGhoul,
    DeathBrute,
    DeathLord,
    PlayerHurt,
    PlayerDeath,
    /// Drinking a potion.
    Drink,
    ChestOpen,
    /// Taking an item from the floor.
    PickUp,
    Footstep,
    /// Going down the stairs.
    Stairs,
    /// A secret door grinding open.
    SecretDoor,
    /// Something that cannot be done: the way down sealed, the pack full.
    Deny,
    /// A blow taken on the player's raised weapon or shield.
    Block,
    /// A blow parried: a bright, sharp ring of steel turning steel.
    Parry,
    /// The player's guard beaten down.
    GuardBreak,
    /// Going up a level: a low bronze bell and a rising bloom over it.
    LevelUp,
    /// Old wood smashed: a barrel, a crate, a chair, a table, a bookshelf.
    WoodSmash,
    /// An urn shattering into shards.
    ClaySmash,
    /// A blow on old wood that holds.
    WoodKnock,
}

impl SoundId {
    pub const ALL: [SoundId; 42] = [
        SoundId::SwingLight,
        SoundId::SwingHeavy,
        SoundId::Miss,
        SoundId::HitBone,
        SoundId::HitFlesh,
        SoundId::HitArmour,
        SoundId::Thump,
        SoundId::BowDraw,
        SoundId::BowRelease,
        SoundId::ArrowImpact,
        SoundId::ArrowWall,
        SoundId::Cast,
        SoundId::BoltRelease,
        SoundId::BoltBurst,
        SoundId::Fizzle,
        SoundId::NoticeSkeleton,
        SoundId::NoticeGhoul,
        SoundId::NoticeBrute,
        SoundId::NoticeLord,
        SoundId::TellSkeleton,
        SoundId::TellGhoul,
        SoundId::TellHeavy,
        SoundId::DeathSkeleton,
        SoundId::DeathGhoul,
        SoundId::DeathBrute,
        SoundId::DeathLord,
        SoundId::PlayerHurt,
        SoundId::PlayerDeath,
        SoundId::Drink,
        SoundId::ChestOpen,
        SoundId::PickUp,
        SoundId::Footstep,
        SoundId::Stairs,
        SoundId::SecretDoor,
        SoundId::Deny,
        SoundId::Block,
        SoundId::Parry,
        SoundId::GuardBreak,
        SoundId::LevelUp,
        SoundId::WoodSmash,
        SoundId::ClaySmash,
        SoundId::WoodKnock,
    ];

    /// Its position in [`SoundId::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// A file-friendly name.
    pub fn name(self) -> &'static str {
        match self {
            SoundId::SwingLight => "swing_light",
            SoundId::SwingHeavy => "swing_heavy",
            SoundId::Miss => "miss",
            SoundId::HitBone => "hit_bone",
            SoundId::HitFlesh => "hit_flesh",
            SoundId::HitArmour => "hit_armour",
            SoundId::Thump => "thump",
            SoundId::BowDraw => "bow_draw",
            SoundId::BowRelease => "bow_release",
            SoundId::ArrowImpact => "arrow_impact",
            SoundId::ArrowWall => "arrow_wall",
            SoundId::Cast => "cast",
            SoundId::BoltRelease => "bolt_release",
            SoundId::BoltBurst => "bolt_burst",
            SoundId::Fizzle => "fizzle",
            SoundId::NoticeSkeleton => "notice_skeleton",
            SoundId::NoticeGhoul => "notice_ghoul",
            SoundId::NoticeBrute => "notice_brute",
            SoundId::NoticeLord => "notice_lord",
            SoundId::TellSkeleton => "tell_skeleton",
            SoundId::TellGhoul => "tell_ghoul",
            SoundId::TellHeavy => "tell_heavy",
            SoundId::DeathSkeleton => "death_skeleton",
            SoundId::DeathGhoul => "death_ghoul",
            SoundId::DeathBrute => "death_brute",
            SoundId::DeathLord => "death_lord",
            SoundId::PlayerHurt => "player_hurt",
            SoundId::PlayerDeath => "player_death",
            SoundId::Drink => "drink",
            SoundId::ChestOpen => "chest_open",
            SoundId::PickUp => "pick_up",
            SoundId::Footstep => "footstep",
            SoundId::Stairs => "stairs",
            SoundId::SecretDoor => "secret_door",
            SoundId::Deny => "deny",
            SoundId::Block => "block",
            SoundId::Parry => "parry",
            SoundId::GuardBreak => "guard_break",
            SoundId::LevelUp => "level_up",
            SoundId::WoodSmash => "wood_smash",
            SoundId::ClaySmash => "clay_smash",
            SoundId::WoodKnock => "wood_knock",
        }
    }

    /// How many variants are rendered.
    pub fn variants(self) -> usize {
        match self {
            // Heard over and over (a smash for five kinds of prop): more to
            // go round.
            SoundId::Footstep | SoundId::WoodSmash => 6,
            SoundId::NoticeLord | SoundId::DeathLord | SoundId::PlayerDeath => 4,
            _ => 5,
        }
    }

    /// The peak each variant is scaled to. The same for every sound: how
    /// loud each plays is set when it is played, by measuring its loudness
    /// (see `trim_for` and `tier` in the sound module), not here.
    fn level(self) -> f32 {
        0.9
    }

    /// The seed of one variant.
    fn seed(self, variant: usize) -> u64 {
        (self.index() as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (variant as u64 + 1)
    }

    /// Renders variant `variant`, finished and ready to play at
    /// [`super::dsp::RATE`].
    pub fn render(self, variant: usize) -> Vec<f32> {
        let d = &mut Dice::new(self.seed(variant));
        let raw = match self {
            SoundId::SwingLight => swing_light(d),
            SoundId::SwingHeavy => swing_heavy(d),
            SoundId::Miss => miss(d),
            SoundId::HitBone => hit_bone(d),
            SoundId::HitFlesh => hit_flesh(d),
            SoundId::HitArmour => hit_armour(d),
            SoundId::Thump => thump(d),
            SoundId::BowDraw => bow_draw(d),
            SoundId::BowRelease => bow_release(d),
            SoundId::ArrowImpact => arrow_impact(d),
            SoundId::ArrowWall => arrow_wall(d),
            SoundId::Cast => cast(d),
            SoundId::BoltRelease => bolt_release(d),
            SoundId::BoltBurst => bolt_burst(d),
            SoundId::Fizzle => fizzle(d),
            SoundId::NoticeSkeleton => notice_skeleton(d),
            SoundId::NoticeGhoul => notice_ghoul(d),
            SoundId::NoticeBrute => notice_brute(d),
            SoundId::NoticeLord => notice_lord(d),
            SoundId::TellSkeleton => tell_skeleton(d),
            SoundId::TellGhoul => tell_ghoul(d),
            SoundId::TellHeavy => tell_heavy(d),
            SoundId::DeathSkeleton => death_skeleton(d),
            SoundId::DeathGhoul => death_ghoul(d),
            SoundId::DeathBrute => death_brute(d),
            SoundId::DeathLord => death_lord(d),
            SoundId::PlayerHurt => player_hurt(d),
            SoundId::PlayerDeath => player_death(d),
            SoundId::Drink => drink(d),
            SoundId::ChestOpen => chest_open(d),
            SoundId::PickUp => pick_up(d),
            SoundId::Footstep => footstep(d),
            SoundId::Stairs => stairs(d),
            SoundId::SecretDoor => secret_door(d),
            SoundId::Deny => deny(d),
            SoundId::Block => block(d),
            SoundId::Parry => parry(d),
            SoundId::GuardBreak => guard_break(d),
            SoundId::LevelUp => level_up(d),
            SoundId::WoodSmash => wood_smash(d),
            SoundId::ClaySmash => clay_smash(d),
            SoundId::WoodKnock => wood_knock(d),
        };
        finish(raw, self.level())
    }
}

/// What the variants of a sound measure on average: the numbers the
/// recipes' own tests judge them by.
#[cfg(test)]
#[derive(Debug, Clone, Copy)]
struct Mean {
    /// Shares of the energy below 250 Hz, from 250 Hz to 2 kHz, and above.
    low: f32,
    mid: f32,
    high: f32,
    /// The spectrum's centre of mass, in Hz.
    centroid: f32,
    seconds: f32,
}

#[cfg(test)]
fn mean(id: SoundId) -> Mean {
    let all: Vec<super::analysis::Stats> = (0..id.variants())
        .map(|v| super::analysis::measure(&id.render(v)))
        .collect();
    let n = all.len() as f32;
    let avg = |f: fn(&super::analysis::Stats) -> f32| all.iter().map(f).sum::<f32>() / n;
    Mean {
        low: avg(|s| s.low),
        mid: avg(|s| s.mid),
        high: avg(|s| s.high),
        centroid: avg(|s| s.centroid),
        seconds: avg(|s| s.seconds),
    }
}
