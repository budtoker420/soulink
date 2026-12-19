//! Character growth (spec 4.6): what earns experience and how much of it,
//! and what the HUD is told about experience just gained. Pure game logic.
//!
//! The levels themselves, and the attribute points they bring, are the
//! character's: [`crate::items::Character::gain_xp`] and
//! [`crate::items::Character::spend_point`].

use crate::combat::EnemyKind;

/// Something the player did that earns experience.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    /// Slew an enemy.
    Slew { kind: EnemyKind, elite: bool },
    /// Opened a chest.
    OpenedChest,
    /// Found the hidden door of a secret room.
    FoundSecretRoom,
}

/// Experience for an ordinary skeleton on the first floor: "some".
pub const SKELETON_XP: u64 = 12;
/// A ghoul falls faster than a skeleton and is worth a little less.
pub const GHOUL_XP: u64 = 10;
/// An elite is worth this many of the ordinary enemy it is a tougher kind of.
pub const ELITE_XP: u64 = 3;
/// A sub-boss: "a lot".
pub const SUB_BOSS_XP: u64 = 150;
/// A layer's boss: "a substantial amount".
pub const BOSS_XP: u64 = 450;
/// Opening a chest: "a little".
pub const CHEST_XP: u64 = 5;
/// Finding a secret room: a little, but more than a chest in plain sight.
pub const SECRET_ROOM_XP: u64 = 15;
/// How much more everything is worth for each floor further down, as a
/// share of its worth on the first floor. Deeper floors are harder and
/// levels cost more, so their rewards grow too.
pub const DEPTH_XP: f32 = 0.2;

impl Deed {
    /// What the deed is worth on the first floor.
    pub fn base_xp(self) -> u64 {
        match self {
            Deed::Slew { kind, elite } => {
                let base = match kind {
                    EnemyKind::Skeleton => SKELETON_XP,
                    EnemyKind::Ghoul => GHOUL_XP,
                    EnemyKind::Brute => SUB_BOSS_XP,
                    EnemyKind::Lord => BOSS_XP,
                };
                if elite { base * ELITE_XP } else { base }
            }
            Deed::OpenedChest => CHEST_XP,
            Deed::FoundSecretRoom => SECRET_ROOM_XP,
        }
    }

    /// What the deed is worth at `depth` (1 is the first floor), rounded to
    /// a whole point and never nothing.
    pub fn xp(self, depth: u32) -> u64 {
        let deeper = 1.0 + DEPTH_XP * depth.saturating_sub(1) as f32;
        ((self.base_xp() as f32 * deeper).round() as u64).max(1)
    }
}

/// Seconds the HUD keeps showing experience just gained.
pub const GAIN_TIME: f32 = 2.5;
/// Seconds the HUD makes something of a new level.
pub const LEVEL_UP_TIME: f32 = 4.0;

/// Experience gained in the last few moments, for the HUD: a running total
/// that stays up while more keeps coming, and the moment of a level-up.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct XpFeed {
    /// Experience gained since the total last went off the HUD.
    pub gained: u64,
    /// Seconds the total has left on show; 0 when there is none to show.
    pub gained_left: f32,
    /// Seconds left of the level-up's moment; 0 when there is none.
    pub level_up_left: f32,
}

impl XpFeed {
    /// Notes `amount` experience gained, and whether it brought `levels`
    /// new levels.
    pub fn gain(&mut self, amount: u64, levels: u32) {
        if amount > 0 {
            self.gained = self.gained.saturating_add(amount);
            self.gained_left = GAIN_TIME;
        }
        if levels > 0 {
            self.level_up_left = LEVEL_UP_TIME;
        }
    }

    /// Runs the timers down by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.gained_left = (self.gained_left - dt).max(0.0);
        if self.gained_left <= 0.0 {
            self.gained = 0;
        }
        self.level_up_left = (self.level_up_left - dt).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [EnemyKind; 4] = [
        EnemyKind::Skeleton,
        EnemyKind::Ghoul,
        EnemyKind::Brute,
        EnemyKind::Lord,
    ];

    fn slew(kind: EnemyKind) -> Deed {
        Deed::Slew { kind, elite: false }
    }

    #[test]
    fn bigger_deeds_are_worth_more() {
        // A little for chests and secrets, some for ordinary enemies, a lot
        // for a sub-boss, a substantial amount for a boss.
        let chest = Deed::OpenedChest.xp(1);
        let secret = Deed::FoundSecretRoom.xp(1);
        let ghoul = slew(EnemyKind::Ghoul).xp(1);
        let skeleton = slew(EnemyKind::Skeleton).xp(1);
        let sub_boss = slew(EnemyKind::Brute).xp(1);
        let boss = slew(EnemyKind::Lord).xp(1);
        assert!(chest > 0 && chest < ghoul);
        assert!(chest < secret && secret < 2 * skeleton);
        assert!(ghoul <= skeleton);
        assert!(sub_boss >= 10 * skeleton, "a sub-boss is worth a roomful");
        assert!(boss >= 2 * sub_boss, "a boss is worth sub-bosses");
    }

    #[test]
    fn elites_are_worth_more_than_what_they_are_made_from() {
        for kind in [EnemyKind::Skeleton, EnemyKind::Ghoul] {
            let elite = Deed::Slew { kind, elite: true };
            for depth in [1, 3, 9] {
                assert_eq!(elite.base_xp(), ELITE_XP * slew(kind).base_xp());
                assert!(elite.xp(depth) > 2 * slew(kind).xp(depth));
                // But a sub-boss is still the bigger prize.
                assert!(elite.xp(depth) < slew(EnemyKind::Brute).xp(depth));
            }
        }
    }

    #[test]
    fn everything_is_worth_more_further_down() {
        let mut deeds: Vec<Deed> = KINDS.into_iter().map(slew).collect();
        deeds.extend([Deed::OpenedChest, Deed::FoundSecretRoom]);
        for deed in deeds {
            assert_eq!(deed.xp(1), deed.base_xp());
            assert_eq!(deed.xp(0), deed.xp(1), "depth 0 counts as the first");
            let mut last = 0;
            for depth in 1..40 {
                let xp = deed.xp(depth);
                assert!(xp >= last && xp > 0, "{deed:?} at {depth}");
                last = xp;
            }
            assert!(deed.xp(6) > deed.xp(1), "{deed:?}");
            // Doubled by the sixth floor: 1 + 5 x 0.2.
            assert_eq!(deed.xp(6), 2 * deed.base_xp());
        }
        assert_eq!(slew(EnemyKind::Lord).xp(u32::MAX), {
            let deeper = 1.0 + DEPTH_XP * (u32::MAX - 1) as f32;
            (BOSS_XP as f32 * deeper).round() as u64
        });
    }

    #[test]
    fn the_feed_sums_gains_and_lets_them_go() {
        let mut feed = XpFeed::default();
        feed.tick(1.0);
        assert_eq!(feed, XpFeed::default());

        feed.gain(12, 0);
        assert_eq!((feed.gained, feed.gained_left), (12, GAIN_TIME));
        assert_eq!(feed.level_up_left, 0.0);
        // More while it is still up adds on and starts the time again.
        feed.tick(1.0);
        feed.gain(30, 0);
        assert_eq!((feed.gained, feed.gained_left), (42, GAIN_TIME));
        // Left alone it goes, and the next gain starts from nothing.
        feed.tick(GAIN_TIME);
        assert_eq!((feed.gained, feed.gained_left), (0, 0.0));
        feed.gain(5, 0);
        assert_eq!(feed.gained, 5);
        // Nothing gained shows nothing.
        let before = feed;
        feed.gain(0, 0);
        assert_eq!(feed, before);
    }

    #[test]
    fn the_feed_marks_a_level_up_for_longer_than_the_gain() {
        let mut feed = XpFeed::default();
        feed.gain(100, 1);
        assert_eq!(feed.level_up_left, LEVEL_UP_TIME);
        assert!(LEVEL_UP_TIME > GAIN_TIME);
        feed.tick(GAIN_TIME);
        assert_eq!(feed.gained, 0);
        assert!(feed.level_up_left > 0.0);
        feed.tick(LEVEL_UP_TIME);
        assert_eq!(feed, XpFeed::default());
    }
}
