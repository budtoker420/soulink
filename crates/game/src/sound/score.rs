//! The score, conducted: which of its loops are heard, and how loud.
//!
//! Each loop is a layer: a quiet dungeon has one, and the others come in
//! over it as things get tense, which is worked out from who is hunting the
//! player. It rises quickly and lets go slowly, so a lull between two
//! enemies is not the end of the fight.
//!
//! Like the ambience, [`Score::tick`] plays nothing: it gives back the beds
//! to steer, so it can be tested without a device. It rolls no dice.

use engine::glam::Vec2;

use super::{
    LoopId,
    ambience::{self, BedOrder, SAY_AGAIN, STEER_EVERY, bed_tier, drone_rate},
};
use crate::{combat::Enemy, moves::smooth};

/// The first of the bed slots the score has: a pair for each of its layers,
/// after the ambience's.
const FIRST_SLOT: usize = ambience::SLOTS;
/// The layers that may be heard at once, the Town's and the quiet dungeon's
/// taking turns in one.
const LAYERS: usize = 4;
const _: () = assert!(FIRST_SLOT + 2 * LAYERS <= engine::audio::BEDS);

/// How far to each side a layer's pair lies, and how much goes to the room.
const SIDE: f32 = 0.5;
const REVERB: f32 = 0.15;
/// What a layer not heard is held at in the dungeon: 80 dB under its full
/// level. The mixer lets go of a bed at 0, and it would come back out of
/// time with the rest.
const HELD: f32 = 1e-4;

/// Seconds for one place's music to go, and then for the next's to come.
const PASS: f32 = 1.5;
/// Seconds tension takes from nothing to its height, easing in at the last;
/// how long it stays once what caused it is gone; and how long it then takes
/// to fall all the way.
const RISE: f32 = 1.5;
const HOLD: f32 = 2.0;
const FALL: f32 = 8.0;
/// The same for a boss's layer, which is slower to come and to go.
const BOSS_RISE: f32 = 3.0;
const BOSS_FALL: f32 = 10.0;
/// Seconds either takes to let go of the dead.
const LET_GO: f32 = 2.5;

/// Tiles within which a hunter counts in full, and past which it counts
/// for [`FAR_SHARE`] of that.
const NEAR: f32 = 4.0;
const FAR: f32 = 12.0;
const FAR_SHARE: f32 = 0.5;
/// The health under which being hunted is tenser, and by how much at the
/// last of it.
const LOW_HEALTH: f32 = 0.5;
const LOW_HEALTH_ADDS: f32 = 0.15;

/// Where the player is, as far as the score cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// On the screens before a run.
    Title,
    Town,
    Dungeon,
}

/// What the score is told each tick.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    pub place: Place,
    pub depth: u32,
    /// Where the player stands.
    pub pos: Vec2,
    /// Every creature on the floor.
    pub enemies: &'a [Enemy],
    /// The player's health, 0..1.
    pub health: f32,
}

/// What `enemy` adds to the danger from close by: 1 for one of the many, its
/// share of a pack for one that comes in packs.
fn weight(enemy: &Enemy) -> f32 {
    use crate::bestiary::Rank;
    let rank = match enemy.kind.def().rank {
        Rank::Ordinary => 1.0,
        Rank::SubBoss => 4.0,
        Rank::Boss => 6.0,
    };
    let elite = if enemy.elite { 2.0 } else { 1.0 };
    rank * elite * enemy.kind.kill_share(enemy.elite)
}

/// How tense `scene` is, 0..1: nothing while nobody is after the player, and
/// each that is adds less than the last.
pub fn tension(scene: &Scene) -> f32 {
    let danger: f32 = scene
        .enemies
        .iter()
        .filter(|e| e.is_after_the_player())
        .map(|e| {
            let off = ((e.pos.distance(scene.pos) - NEAR) / (FAR - NEAR)).clamp(0.0, 1.0);
            weight(e) * (1.0 - (1.0 - FAR_SHARE) * off)
        })
        .sum();
    if danger <= 0.0 {
        return 0.0;
    }
    let hurt = (1.0 - scene.health / LOW_HEALTH).clamp(0.0, 1.0);
    (1.0 - (-0.6 * danger).exp() + LOW_HEALTH_ADDS * hurt).min(1.0)
}

/// How much of each layer is heard, 0..1, at `tension` and with the boss's
/// so far in: rest, stalk, fight and boss.
fn shares(tension: f32, boss: f32) -> [f32; LAYERS] {
    let ramp = |from: f32, to: f32| smooth((tension - from) / (to - from));
    [
        1.0 - 0.75 * ramp(0.15, 0.7),
        ramp(0.0, 0.4) * (1.0 - 0.5 * ramp(0.5, 0.9)),
        ramp(0.25, 0.75),
        smooth(boss),
    ]
}

/// The state of the score from one tick to the next.
#[derive(Debug, Clone, Default)]
pub struct Score {
    /// The place whose music is up, how far up it is, 0..1, and how fast it
    /// turns.
    here: Option<Place>,
    swell: f32,
    rate: f32,
    /// The tension as it is heard, and seconds until it may fall.
    tension: f32,
    hold: f32,
    /// How far in the boss's layer is, 0..1.
    boss: f32,
    /// Seconds until the beds may be steered again, and until they are said
    /// again though nothing has moved.
    steer_in: f32,
    say_in: f32,
    said: Vec<BedOrder>,
}

impl Score {
    /// One tick of `dt` seconds: the beds to steer, at full music volume.
    /// Either none or all of them, so that they start together and keep
    /// time.
    pub fn tick(&mut self, scene: &Scene, dt: f32) -> Vec<BedOrder> {
        if self.here != Some(scene.place) {
            // The last place's music goes, as it was, before this one's.
            self.swell = (self.swell - dt / PASS).max(0.0);
            if self.swell == 0.0 {
                *self = Self {
                    here: Some(scene.place),
                    ..Self::default()
                };
            }
        }
        if self.here == Some(scene.place) {
            self.swell = (self.swell + dt / PASS).min(1.0);
            self.follow(scene, dt);
        }
        self.steer_in -= dt;
        self.say_in -= dt;
        if self.steer_in > 0.0 {
            return Vec::new();
        }
        self.steer_in = STEER_EVERY;
        let orders = self.orders();
        if orders == self.said && self.say_in > 0.0 {
            return Vec::new();
        }
        self.say_in = SAY_AGAIN;
        self.said.clone_from(&orders);
        orders
    }

    /// The beds as they were last steered.
    pub fn said(&self) -> &[BedOrder] {
        &self.said
    }

    /// Moves the tension and the boss's layer toward what `scene` asks.
    fn follow(&mut self, scene: &Scene, dt: f32) {
        let dungeon = scene.place == Place::Dungeon;
        // In tune with the drone, which only the dungeon has.
        self.rate = if dungeon {
            drone_rate(scene.depth)
        } else {
            1.0
        };
        let dead = scene.health <= 0.0;
        let hunted = dungeon && !dead;
        let want = if hunted { tension(scene) } else { 0.0 };
        if want >= self.tension {
            let speed = (3.0 * (want - self.tension)).clamp(0.1, 1.0 / RISE);
            self.tension = (self.tension + speed * dt).min(want);
            self.hold = HOLD;
        } else if self.hold > 0.0 && !dead {
            self.hold -= dt;
        } else {
            let fall = if dead { LET_GO } else { FALL };
            self.tension = (self.tension - dt / fall).max(want);
        }
        let boss = |e: &Enemy| e.kind.is_boss_tier() && e.is_after_the_player();
        self.boss = if hunted && scene.enemies.iter().any(boss) {
            (self.boss + dt / BOSS_RISE).min(1.0)
        } else {
            let fall = if dead { LET_GO } else { BOSS_FALL };
            (self.boss - dt / fall).max(0.0)
        };
    }

    /// Where every bed of the score should be now.
    fn orders(&self) -> Vec<BedOrder> {
        let rest = match self.here {
            Some(Place::Town) => LoopId::ScoreTown,
            _ => LoopId::ScoreRest,
        };
        let layers = [
            rest,
            LoopId::ScoreStalk,
            LoopId::ScoreFight,
            LoopId::ScoreBoss,
        ];
        let mut beds = Vec::with_capacity(2 * LAYERS);
        for (k, (id, share)) in layers
            .into_iter()
            .zip(shares(self.tension, self.boss))
            .enumerate()
        {
            // Only the dungeon has more than the one.
            let heard = k == 0 || self.here == Some(Place::Dungeon);
            for ear in 0..2 {
                let silent = ambience::silent(FIRST_SLOT + 2 * k + ear);
                beds.push(if heard {
                    BedOrder {
                        what: Some((id, ear)),
                        gain: 10f32.powf(bed_tier(id) / 20.0) * (self.swell * share).max(HELD),
                        pan: if ear == 0 { -SIDE } else { SIDE },
                        rate: self.rate,
                        reverb: REVERB,
                        ..silent
                    }
                } else {
                    silent
                });
            }
        }
        beds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bestiary::EnemyKind, combat::Mind};

    const DT: f32 = 1.0 / 60.0;

    /// `n` of `kind`, `off` tiles away, hunting the player.
    fn hunters(kind: EnemyKind, n: usize, off: f32) -> Vec<Enemy> {
        let mut enemy = Enemy::new(kind, false, 3, Vec2::new(off, 0.0));
        enemy.mind = Mind::Chasing;
        vec![enemy; n]
    }

    fn among(enemies: &[Enemy]) -> Scene<'_> {
        Scene {
            place: Place::Dungeon,
            depth: 3,
            pos: Vec2::ZERO,
            enemies,
            health: 1.0,
        }
    }

    /// Ticks `score` for `seconds`, holding every batch of orders to what is
    /// always so: all of them or none, each in a slot of its own, and no
    /// gain far from its last.
    fn play(score: &mut Score, scene: &Scene, seconds: f32) -> usize {
        let mut batches = 0;
        for _ in 0..(seconds / DT).round() as usize {
            let before = score.said.clone();
            let orders = score.tick(scene, DT);
            if orders.is_empty() {
                continue;
            }
            batches += 1;
            assert_eq!(orders, score.said());
            let slots: Vec<usize> = orders.iter().map(|o| o.slot).collect();
            let all: Vec<usize> = (ambience::SLOTS..ambience::SLOTS + 8).collect();
            assert_eq!(slots, all);
            assert!(slots.iter().all(|&s| s < engine::audio::BEDS));
            for (k, now) in orders.iter().enumerate() {
                assert_eq!((now.start, now.slot), (0.0, all[k]));
                if now.what.is_some() {
                    assert_eq!(now.rate, orders[0].rate);
                }
                let was = before.get(k).map_or(0.0, |b| b.gain);
                let full = now.what.map_or(1.0, |(id, _)| full(id));
                assert!((now.gain - was).abs() <= 0.1 * full, "{was} to {now:?}");
            }
        }
        batches
    }

    fn full(id: LoopId) -> f32 {
        10f32.powf(bed_tier(id) / 20.0)
    }

    /// The loops heard, by how much of their full level.
    fn heard(score: &Score) -> Vec<(LoopId, f32)> {
        (score.said().iter().step_by(2))
            .filter_map(|o| o.what.map(|(id, _)| (id, o.gain / full(id))))
            .filter(|&(_, share)| share > 2.0 * HELD)
            .collect()
    }

    #[test]
    fn a_quiet_dungeon_has_only_its_own_music() {
        let mut idle = hunters(EnemyKind::Skeleton, 3, 2.0);
        idle.iter_mut().for_each(|e| e.mind = Mind::Idle);
        let mut score = Score::default();
        // At the speed of a fight the beds would be steered 300 times.
        assert!(play(&mut score, &among(&idle), 10.0) < 60);
        assert_eq!(heard(&score), [(LoopId::ScoreRest, 1.0)]);
        for order in score.said() {
            assert!(order.gain > 0.0, "the mixer would let go of {order:?}");
            assert_eq!(order.rate, drone_rate(3));
        }
    }

    #[test]
    fn a_pack_is_tenser_than_a_rat_and_a_boss_than_a_pack() {
        let of = |enemies: &[Enemy]| tension(&among(enemies));
        let rising = [
            0.0,
            of(&hunters(EnemyKind::Rat, 1, 9.0)),
            of(&hunters(EnemyKind::Rat, 1, 1.0)),
            of(&hunters(EnemyKind::Skeleton, 1, 1.0)),
            of(&hunters(EnemyKind::Rat, 4, 1.0)),
            of(&hunters(EnemyKind::Skeleton, 3, 1.0)),
            of(&hunters(EnemyKind::Brute, 1, 1.0)),
            of(&hunters(EnemyKind::Lord, 1, 1.0)),
            1.0,
        ];
        assert!(rising.windows(2).all(|w| w[0] < w[1]), "{rising:?}");
        let rat = hunters(EnemyKind::Rat, 1, 1.0);
        let low = |enemies| Scene {
            health: 0.1,
            ..among(enemies)
        };
        assert!(tension(&low(&rat)) > of(&rat));
        assert_eq!(tension(&low(&[])), 0.0, "nothing is after them");
    }

    #[test]
    fn a_fight_comes_in_quickly_and_goes_slowly() {
        let pack = hunters(EnemyKind::Skeleton, 3, 2.0);
        let (fight, quiet) = (among(&pack), among(&[]));
        let mut score = Score::default();
        play(&mut score, &quiet, 5.0);
        play(&mut score, &fight, 2.5);
        let height = tension(&fight);
        assert_eq!(score.tension, height);
        let share = |score: &Score, id| {
            let all = heard(score);
            all.iter().find(|h| h.0 == id).map_or(0.0, |h| h.1)
        };
        assert!(share(&score, LoopId::ScoreFight) > 0.9);
        assert!(share(&score, LoopId::ScoreRest) < 0.5);
        assert_eq!(share(&score, LoopId::ScoreBoss), 0.0);
        // A lull does not drop it.
        play(&mut score, &quiet, HOLD - 0.1);
        assert_eq!(score.tension, height);
        play(&mut score, &quiet, 0.5 * FALL * height);
        assert!((0.4..0.6).contains(&(score.tension / height)));
        play(&mut score, &quiet, 0.5 * FALL * height + 1.0);
        assert_eq!(heard(&score), [(LoopId::ScoreRest, 1.0)]);
    }

    #[test]
    fn a_boss_has_a_layer_over_the_fight() {
        for kind in [EnemyKind::Brute, EnemyKind::Lord] {
            let boss = hunters(kind, 1, 2.0);
            let mut score = Score::default();
            play(&mut score, &among(&boss), 5.0);
            let all = heard(&score);
            assert_eq!(all.len(), 4, "{all:?}");
            assert_eq!(all[3], (LoopId::ScoreBoss, 1.0));
            assert!(all[2].1 > 0.99, "{all:?}");
            // And it lets go of the dead, all but the quiet.
            let dead = Scene {
                health: 0.0,
                ..among(&boss)
            };
            play(&mut score, &dead, LET_GO + 0.1);
            assert_eq!(heard(&score), [(LoopId::ScoreRest, 1.0)]);
        }
    }

    #[test]
    fn the_town_and_the_title_have_one_layer_each() {
        let boss = hunters(EnemyKind::Lord, 1, 2.0);
        for (place, id) in [
            (Place::Title, LoopId::ScoreRest),
            (Place::Town, LoopId::ScoreTown),
        ] {
            // Straight out of a fight, whoever is still standing there.
            let mut score = Score::default();
            play(&mut score, &among(&boss), 5.0);
            let scene = Scene {
                place,
                ..among(&boss)
            };
            play(&mut score, &scene, 2.0 * PASS + 0.1);
            assert_eq!(heard(&score), [(id, 1.0)]);
            let beds: Vec<_> = score.said().iter().filter(|o| o.what.is_some()).collect();
            assert!(beds.len() == 2 && beds.iter().all(|o| o.rate == 1.0));
        }
    }

    /// Through the real mixer: what is not heard keeps its place, so that
    /// the fight and the boss are in time whenever they come in.
    #[test]
    fn the_mixer_never_lets_go_of_a_layer_in_the_dungeon() {
        let mut score = Score::default();
        let mut mixer = engine::audio::Mixer::new(48_000);
        let clips = vec![engine::audio::Clip::new(vec![0.1; 4_800], 24_000); 2 * LAYERS];
        let mut buf = vec![0.0; 1_600];
        for _ in 0..600 {
            for o in score.tick(&among(&[]), DT) {
                let play = engine::audio::Play {
                    gain: o.gain,
                    ..Default::default()
                };
                mixer.bed(o.slot, Some(clips[o.slot - FIRST_SLOT].clone()), play);
            }
            mixer.render(&mut buf);
            assert_eq!(mixer.beds(), 2 * LAYERS);
        }
    }
}
