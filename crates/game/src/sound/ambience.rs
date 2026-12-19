//! The dungeon's own noise: what is heard when nothing is happening.
//!
//! Three things make it up. The beds lie under everything and never stop:
//! the air of the place, a draught in the passages and a deep drone, each
//! a pair, one to each side, and the torches, each heard from where it
//! hangs. The places are fixed on a floor: water drips where it drips, and
//! the creatures that have not seen the player shift and breathe where
//! they stand, so both can be walked up to, or heard through a wall. And
//! far off, now and then, the dungeon makes a sound of its own from no
//! place the player will ever find.
//!
//! [`Ambience::tick`] decides all of it and plays none of it: it gives
//! back the beds to steer and the sounds to play, so it can be tested
//! without a device. Its dice are the sound's own and never the
//! simulation's.

use dungeon::Floor;
use engine::glam::Vec2;

use super::{Cue, Heard, Listener, LoopId, SoundId, place};
use crate::{
    combat::{Enemy, EnemyKind, Mind},
    rng::Rng,
    torches::Torch,
};

/// How far the whole of the ambience stands from the middle of the mix, in
/// dB: the one number to turn it all up or down by.
pub const LEVEL: f32 = 0.0;

/// Where a bed sits: dB above or below the middle tier (see
/// [`super::tier`]) as it is steered at full, each side of a pair. The air
/// is the floor under everything; the draught's gusts rise a little over
/// it; the drone starts under both and grows with the depth; a torch at
/// arm's length stands clear of all three.
pub fn bed_tier(id: LoopId) -> f32 {
    LEVEL
        + match id {
            LoopId::Air => -23.0,
            LoopId::Draught => -23.0,
            LoopId::Drone => -27.0,
            LoopId::Torch => -11.0,
        }
}

/// How much louder the drone has grown by `depth`, in dB: most of a
/// decibel a floor, and no more after the eleventh.
pub fn drone_swell(depth: u32) -> f32 {
    0.8 * depth.saturating_sub(1).min(10) as f32
}

/// How fast the drone turns at `depth`: lower as the floors go down.
pub fn drone_rate(depth: u32) -> f32 {
    1.0 - 0.012 * depth.saturating_sub(1).min(10) as f32
}

/// The slots the beds lie in: a pair for each of the wide ones, then one
/// for each torch that can be heard at once.
const WIDE: [(LoopId, f32, f32); 3] = [
    // What, how far to each side, and how much goes to the room.
    (LoopId::Air, 0.8, 0.0),
    (LoopId::Draught, 0.55, 0.3),
    (LoopId::Drone, 0.4, 0.0),
];
/// Torches heard at once.
pub const TORCH_SLOTS: usize = 4;
const FIRST_TORCH_SLOT: usize = 2 * WIDE.len();
/// Slots the ambience uses in all.
pub const SLOTS: usize = FIRST_TORCH_SLOT + TORCH_SLOTS;
const _: () = assert!(SLOTS <= engine::audio::BEDS);

/// Tiles past which a torch is not heard.
pub const TORCH_EARSHOT: f32 = 10.0;
/// Tiles past which a drip is not heard.
pub const DRIP_EARSHOT: f32 = 13.0;
/// Tiles past which a creature standing idle is not heard.
pub const IDLE_EARSHOT: f32 = 11.0;

/// Seconds between steering the torches, which move against the listener
/// with every step and turn of the head.
const STEER_EVERY: f32 = 1.0 / 30.0;
/// Seconds between saying where the wide beds are, which hardly move: now
/// and then, in case an order was lost on the way.
const SAY_AGAIN: f32 = 1.0;

/// A bed to steer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BedOrder {
    pub slot: usize,
    /// Which bed and which of its variants; `None` to let the slot fade.
    pub what: Option<(LoopId, usize)>,
    /// Its gain, before the bank's trim.
    pub gain: f32,
    pub pan: f32,
    pub rate: f32,
    pub reverb: f32,
    pub cutoff: f32,
    /// Where in itself it starts if the slot is empty, 0..1.
    pub start: f32,
}

/// A sound to play once, and how it is heard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub cue: Cue,
    pub heard: Heard,
}

/// What one tick of the ambience asks for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Orders {
    pub beds: Vec<BedOrder>,
    pub spots: Vec<Spot>,
}

/// The places on a floor that make a sound of their own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Places {
    /// Where each torch burns.
    pub torches: Vec<Vec2>,
    /// Where water drips.
    pub drips: Vec<Vec2>,
    /// Tells one floor from the next.
    pub key: u64,
}

/// Tiles between one drip and the next, at least.
const DRIP_SPACING: f32 = 7.0;

impl Places {
    /// The places on `floor` of the run seeded `seed`, lit by `torches`.
    /// The same floor always drips in the same places; choosing them takes
    /// nothing from the dice the floor was made with.
    pub fn of(floor: &Floor, torches: &[Torch], seed: u64) -> Self {
        let mut rng = Rng::for_floor(seed, floor.depth, 0xD21B);
        // About one for every three rooms, found by trying tiles at
        // random: rooms and passages get them by their size.
        let want = (floor.rooms.len() / 3).max(3);
        let mut drips: Vec<Vec2> = Vec::new();
        for _ in 0..want * 40 {
            if drips.len() >= want {
                break;
            }
            let (x, y) = (
                rng.below(floor.width as usize) as i32,
                rng.below(floor.height as usize) as i32,
            );
            if !floor.tile(x, y).is_walkable() {
                continue;
            }
            let at = Vec2::new(
                x as f32 + rng.range(0.2, 0.8),
                y as f32 + rng.range(0.2, 0.8),
            );
            if drips.iter().all(|d| d.distance(at) >= DRIP_SPACING) {
                drips.push(at);
            }
        }
        Self {
            torches: torches
                .iter()
                .map(|t| t.mount() + t.facing() * 0.15)
                .collect(),
            drips,
            key: seed ^ u64::from(floor.depth).wrapping_mul(0x9e37_79b9_7f4a_7c15),
        }
    }
}

/// What the ambience is told each tick.
#[derive(Debug, Clone, Copy)]
pub struct Around<'a> {
    pub listener: Listener,
    pub depth: u32,
    pub places: &'a Places,
    /// Every creature on the floor; the ones that have not seen the player
    /// are the ones heard.
    pub enemies: &'a [Enemy],
    /// Whether this is [Town] and not a floor of the dungeon: a safe place,
    /// which should not sound like the dungeon.
    #[allow(dead_code)]
    pub town: bool,
    /// Where the open portals on this floor stand: each may be heard from
    /// where it is.
    #[allow(dead_code)]
    pub portals: &'a [Vec2],
}

/// The far-off sounds, and how often each comes against the others.
const FAR: [(SoundId, f32); 4] = [
    (SoundId::Settle, 3.0),
    (SoundId::Moan, 2.0),
    (SoundId::Chain, 2.0),
    (SoundId::Skitter, 2.0),
];

/// Seconds between one far-off sound and the next.
const FAR_GAP: (f32, f32) = (8.0, 22.0);
/// Seconds between one idle creature making itself heard and the next.
const IDLE_GAP: (f32, f32) = (3.5, 8.0);

/// The state of the ambience from one tick to the next.
#[derive(Debug, Clone, Default)]
pub struct Ambience {
    /// The floor it last heard, so a new one starts afresh.
    key: Option<u64>,
    /// Which torch each torch slot holds.
    torch_slots: [Option<usize>; TORCH_SLOTS],
    /// Seconds until the torches are steered again, and the wide beds
    /// said again.
    steer_in: f32,
    say_in: f32,
    /// Seconds until each drip's next drop.
    drip_in: Vec<f32>,
    far_in: f32,
    last_far: Option<usize>,
    idle_in: f32,
}

/// Seconds between the drops of drip `i`: each keeps a pace of its own,
/// some quick, some slow, none quite even.
fn drip_gap(i: usize, dice: &mut Rng) -> f32 {
    let pace = [1.1, 2.6, 1.7, 4.2, 0.8, 3.3][i % 6];
    pace * dice.range(0.75, 1.35)
}

/// How a torch at `at` is heard: as any sound there, falling to nothing
/// by [`TORCH_EARSHOT`].
fn torch_heard(listener: Listener, at: Vec2, occluded: bool) -> Heard {
    let mut heard = place(listener, Some(at), occluded);
    let d = listener.pos.distance(at) / TORCH_EARSHOT;
    heard.gain *= (1.0 - d * d).max(0.0);
    heard
}

/// The torches nearest `from` and within earshot, nearest first: at most
/// [`TORCH_SLOTS`] of them.
pub fn nearest_torches(from: Vec2, torches: &[Vec2]) -> Vec<usize> {
    let mut near: Vec<(f32, usize)> = torches
        .iter()
        .enumerate()
        .map(|(i, t)| (t.distance(from), i))
        .filter(|&(d, _)| d < TORCH_EARSHOT)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(TORCH_SLOTS);
    near.into_iter().map(|(_, i)| i).collect()
}

impl Ambience {
    /// One tick of `dt` seconds: what to steer and what to play, heard
    /// from `around.listener`. `occluded(p)` says whether a wall stands
    /// between the listener and `p`.
    pub fn tick(
        &mut self,
        around: &Around,
        dt: f32,
        dice: &mut Rng,
        occluded: impl Fn(Vec2) -> bool,
    ) -> Orders {
        let mut orders = Orders::default();
        let places = around.places;
        if self.key != Some(places.key) {
            // A new floor: its torches and drips are not the last one's.
            self.key = Some(places.key);
            self.torch_slots = [None; TORCH_SLOTS];
            self.drip_in = (0..places.drips.len())
                .map(|i| drip_gap(i, dice) * dice.range(0.1, 1.0))
                .collect();
            self.steer_in = 0.0;
            self.say_in = 0.0;
            self.far_in = dice.range(4.0, 10.0);
            self.idle_in = dice.range(2.0, 5.0);
        }
        self.say_in -= dt;
        if self.say_in <= 0.0 {
            self.say_in = SAY_AGAIN;
            self.wide(around.depth, dice, &mut orders.beds);
        }
        self.steer_in -= dt;
        if self.steer_in <= 0.0 {
            self.steer_in = STEER_EVERY;
            self.torches(around, dice, &occluded, &mut orders.beds);
        }
        self.drips(around, dt, dice, &occluded, &mut orders.spots);
        self.idle(around, dt, dice, &occluded, &mut orders.spots);
        self.far(around, dt, dice, &mut orders.spots);
        orders
    }

    /// The wide beds: a pair of each, one to either side.
    fn wide(&self, depth: u32, dice: &mut Rng, beds: &mut Vec<BedOrder>) {
        for (k, &(id, side, reverb)) in WIDE.iter().enumerate() {
            let (swell, rate) = match id {
                LoopId::Drone => (drone_swell(depth), drone_rate(depth)),
                _ => (0.0, 1.0),
            };
            let gain = 10f32.powf((bed_tier(id) + swell) / 20.0);
            for v in 0..2 {
                beds.push(BedOrder {
                    slot: 2 * k + v,
                    what: Some((id, v)),
                    gain,
                    pan: if v == 0 { -side } else { side },
                    rate,
                    reverb,
                    cutoff: 20_000.0,
                    start: dice.unit(),
                });
            }
        }
    }

    /// The torches: the nearest few, each kept in the slot it has while it
    /// stays among them, so none jumps from one place to another.
    fn torches(
        &mut self,
        around: &Around,
        dice: &mut Rng,
        occluded: &impl Fn(Vec2) -> bool,
        beds: &mut Vec<BedOrder>,
    ) {
        let me = around.listener;
        let near = nearest_torches(me.pos, &around.places.torches);
        for slot in &mut self.torch_slots {
            if slot.is_some_and(|i| !near.contains(&i)) {
                *slot = None;
            }
        }
        for &i in &near {
            if !self.torch_slots.contains(&Some(i))
                && let Some(free) = self.torch_slots.iter_mut().find(|s| s.is_none())
            {
                *free = Some(i);
            }
        }
        let full = 10f32.powf(bed_tier(LoopId::Torch) / 20.0);
        for (k, held) in self.torch_slots.iter().enumerate() {
            let slot = FIRST_TORCH_SLOT + k;
            let silent = BedOrder {
                slot,
                what: None,
                gain: 0.0,
                pan: 0.0,
                rate: 1.0,
                reverb: 0.0,
                cutoff: 20_000.0,
                start: 0.0,
            };
            let Some(at) = held.and_then(|i| around.places.torches.get(i).copied()) else {
                beds.push(silent);
                continue;
            };
            let heard = torch_heard(me, at, occluded(at));
            beds.push(BedOrder {
                what: Some((LoopId::Torch, k)),
                gain: full * heard.gain,
                pan: heard.pan,
                reverb: heard.reverb,
                cutoff: heard.cutoff,
                start: dice.unit(),
                ..silent
            });
        }
    }

    /// Water dripping where it drips: each place at its own pace, heard
    /// from where it is.
    fn drips(
        &mut self,
        around: &Around,
        dt: f32,
        dice: &mut Rng,
        occluded: &impl Fn(Vec2) -> bool,
        spots: &mut Vec<Spot>,
    ) {
        let me = around.listener;
        for (i, &at) in around.places.drips.iter().enumerate() {
            let Some(left) = self.drip_in.get_mut(i) else {
                break;
            };
            *left -= dt;
            if *left > 0.0 {
                continue;
            }
            *left = drip_gap(i, dice);
            if me.pos.distance(at) >= DRIP_EARSHOT {
                continue;
            }
            let cue = Cue::new(SoundId::Drip).at(at).gain(dice.range(0.55, 1.0));
            spots.push(Spot {
                cue,
                heard: place(me, Some(at), occluded(at)),
            });
        }
    }

    /// The creatures that have not seen the player: now and then one of
    /// those in earshot shifts or breathes, the nearer ones more often.
    fn idle(
        &mut self,
        around: &Around,
        dt: f32,
        dice: &mut Rng,
        occluded: &impl Fn(Vec2) -> bool,
        spots: &mut Vec<Spot>,
    ) {
        self.idle_in -= dt;
        if self.idle_in > 0.0 {
            return;
        }
        let me = around.listener;
        let near: Vec<(&Enemy, f32)> = around
            .enemies
            .iter()
            .filter(|e| e.mind == Mind::Idle && e.health > 0.0)
            .map(|e| (e, e.pos.distance(me.pos)))
            .filter(|&(_, d)| d < IDLE_EARSHOT)
            .collect();
        if near.is_empty() {
            // Nobody about: listen again soon.
            self.idle_in = dice.range(1.0, 2.0);
            return;
        }
        self.idle_in = dice.range(IDLE_GAP.0, IDLE_GAP.1);
        let weights: Vec<f32> = near.iter().map(|&(_, d)| 1.0 / (1.0 + d)).collect();
        let (enemy, _) = near[dice.weighted(&weights).min(near.len() - 1)];
        let cue = match enemy.kind {
            EnemyKind::Skeleton => Cue::new(SoundId::IdleSkeleton),
            EnemyKind::Ghoul => Cue::new(SoundId::IdleGhoul),
            EnemyKind::Brute => Cue::new(SoundId::IdleBrute),
            EnemyKind::Lord => Cue::new(SoundId::IdleBrute).rate(0.9),
        }
        .at(enemy.pos)
        .gain(dice.range(0.6, 1.0));
        spots.push(Spot {
            cue,
            heard: place(me, Some(enemy.pos), occluded(enemy.pos)),
        });
    }

    /// The dungeon's far-off sounds: from some way round the listener, at
    /// no place on the floor, dull and deep in the room. Never the same
    /// one twice running.
    fn far(&mut self, around: &Around, dt: f32, dice: &mut Rng, spots: &mut Vec<Spot>) {
        self.far_in -= dt;
        if self.far_in > 0.0 {
            return;
        }
        self.far_in = dice.range(FAR_GAP.0, FAR_GAP.1);
        let weights: Vec<f32> = FAR
            .iter()
            .enumerate()
            .map(|(i, &(_, w))| if self.last_far == Some(i) { 0.0 } else { w })
            .collect();
        let pick = dice.weighted(&weights).min(FAR.len() - 1);
        self.last_far = Some(pick);
        let id = FAR[pick].0;
        // Something small runs close by; the rest is a long way off.
        let (tiles, level) = match id {
            SoundId::Skitter => (dice.range(3.0, 6.0), dice.range(0.35, 0.7)),
            _ => (dice.range(9.0, 15.0), dice.range(0.5, 1.0)),
        };
        let bearing = dice.range(0.0, std::f32::consts::TAU);
        let me = around.listener;
        let at = me.pos + tiles * Vec2::new(bearing.cos(), bearing.sin());
        // Heard as from there for side, dullness and room, but at a level
        // of its own: the distance is in the sound already.
        let heard = Heard {
            gain: 1.0,
            ..place(me, Some(at), false)
        };
        spots.push(Spot {
            cue: Cue::new(id).at(at).gain(level),
            heard,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Run;

    fn me() -> Listener {
        Listener {
            pos: Vec2::new(10.0, 10.0),
            yaw: 0.0,
        }
    }

    fn places(torches: &[Vec2], drips: &[Vec2]) -> Places {
        Places {
            torches: torches.to_vec(),
            drips: drips.to_vec(),
            key: 1,
        }
    }

    /// Runs `seconds` of ticks at 60 a second and gathers what they ask.
    fn run(a: &mut Ambience, around: &Around, seconds: f32, dice: &mut Rng) -> Orders {
        let mut all = Orders::default();
        for _ in 0..(seconds * 60.0) as usize {
            let o = a.tick(around, 1.0 / 60.0, dice, |_| false);
            all.beds.extend(o.beds);
            all.spots.extend(o.spots);
        }
        all
    }

    #[test]
    fn the_wide_beds_start_at_once_and_lie_to_both_sides() {
        let p = places(&[], &[]);
        let around = Around {
            listener: me(),
            depth: 1,
            places: &p,
            enemies: &[],
            town: false,
            portals: &[],
        };
        let mut dice = Rng::for_floor(1, 0, 2);
        let first = Ambience::default().tick(&around, 1.0 / 60.0, &mut dice, |_| false);
        for id in [LoopId::Air, LoopId::Draught, LoopId::Drone] {
            let pair: Vec<&BedOrder> = first
                .beds
                .iter()
                .filter(|b| b.what.is_some_and(|w| w.0 == id))
                .collect();
            assert_eq!(pair.len(), 2, "{id:?}");
            assert!(pair[0].pan < -0.3 && pair[1].pan > 0.3, "{id:?}");
            assert_ne!(pair[0].what, pair[1].what);
            assert_ne!(pair[0].slot, pair[1].slot);
            assert!(pair[0].gain > 0.0 && pair[0].gain < 0.2, "{id:?}");
        }
        // With no torch about, the torch slots are told to be quiet.
        let quiet = first.beds.iter().filter(|b| b.what.is_none()).count();
        assert_eq!(quiet, TORCH_SLOTS);
        assert!(first.beds.iter().all(|b| b.slot < SLOTS));
    }

    #[test]
    fn the_drone_grows_and_sinks_with_the_depth() {
        assert_eq!(drone_swell(1), 0.0);
        assert!(drone_swell(6) > 3.0 && drone_swell(40) == drone_swell(11));
        assert_eq!(drone_rate(1), 1.0);
        assert!(drone_rate(11) < 0.9 && drone_rate(11) >= 0.85);
        let p = places(&[], &[]);
        let drone = |depth| {
            let around = Around {
                listener: me(),
                depth,
                places: &p,
                enemies: &[],
                town: false,
                portals: &[],
            };
            let mut dice = Rng::for_floor(1, 0, 2);
            let o = Ambience::default().tick(&around, 0.0, &mut dice, |_| false);
            *o.beds
                .iter()
                .find(|b| b.what == Some((LoopId::Drone, 0)))
                .expect("a drone")
        };
        assert!(drone(8).gain > drone(1).gain * 1.5);
        assert!(drone(8).rate < drone(1).rate);
    }

    #[test]
    fn a_torch_is_heard_from_where_it_hangs_and_keeps_its_slot() {
        let torches = [
            Vec2::new(10.0, 8.0),
            Vec2::new(14.0, 10.0),
            Vec2::new(10.0, 40.0),
        ];
        let p = places(&torches, &[]);
        let around = Around {
            listener: me(),
            depth: 1,
            places: &p,
            enemies: &[],
            town: false,
            portals: &[],
        };
        let mut dice = Rng::for_floor(1, 0, 2);
        let mut a = Ambience::default();
        let first = a.tick(&around, 1.0 / 60.0, &mut dice, |_| false);
        let lit: Vec<&BedOrder> = first
            .beds
            .iter()
            .filter(|b| b.what.is_some_and(|w| w.0 == LoopId::Torch))
            .collect();
        // Two in earshot, the third far out of it.
        assert_eq!(lit.len(), 2);
        // The one ahead is nearer, so louder, and in the middle; the one
        // to the east is to the right.
        let (ahead, east) = (lit[0], lit[1]);
        assert!(ahead.gain > east.gain && east.gain > 0.0);
        assert!(ahead.pan.abs() < 0.05 && east.pan > 0.5);
        assert_ne!(ahead.what, east.what);
        // Turned round and walked off east, each is still in its slot.
        let moved = Around {
            listener: Listener {
                pos: Vec2::new(15.0, 10.0),
                yaw: 3.0,
            },
            ..around
        };
        let later = a.tick(&moved, 1.0, &mut dice, |_| false);
        let slot_of = |o: &Orders, what| o.beds.iter().find(|b| b.what == what).map(|b| b.slot);
        assert_eq!(slot_of(&later, ahead.what), Some(ahead.slot));
        assert_eq!(slot_of(&later, east.what), Some(east.slot));
        // Through a wall it is quieter and duller.
        let open = a.tick(&moved, 1.0, &mut dice, |_| false);
        let walled = a.tick(&moved, 1.0, &mut dice, |_| true);
        let east_of = |o: &Orders| *o.beds.iter().find(|b| b.what == east.what).expect("east");
        assert!(east_of(&walled).gain < east_of(&open).gain * 0.6);
        assert!(east_of(&walled).cutoff < east_of(&open).cutoff * 0.5);
    }

    #[test]
    fn only_the_nearest_torches_are_heard_and_none_past_earshot() {
        let torches: Vec<Vec2> = (0..8).map(|i| Vec2::new(10.0 + i as f32, 10.0)).collect();
        let near = nearest_torches(Vec2::new(10.0, 10.0), &torches);
        assert_eq!(near, vec![0, 1, 2, 3]);
        assert!(nearest_torches(Vec2::new(10.0, 30.0), &torches).is_empty());
        let edge = torch_heard(
            me(),
            me().pos + Vec2::new(0.0, -TORCH_EARSHOT + 0.01),
            false,
        );
        assert!(edge.gain < 1e-3, "{}", edge.gain);
    }

    #[test]
    fn water_drips_where_it_drips_at_its_own_pace() {
        let drips = [Vec2::new(10.0, 7.0), Vec2::new(10.0, 60.0)];
        let p = places(&[], &drips);
        let around = Around {
            listener: me(),
            depth: 1,
            places: &p,
            enemies: &[],
            town: false,
            portals: &[],
        };
        let mut dice = Rng::for_floor(3, 0, 2);
        let heard = run(&mut Ambience::default(), &around, 30.0, &mut dice);
        let drops: Vec<&Spot> = heard
            .spots
            .iter()
            .filter(|s| s.cue.id == SoundId::Drip)
            .collect();
        // The near one drips every second or so; the far one is never heard.
        assert!((12..=45).contains(&drops.len()), "{}", drops.len());
        assert!(drops.iter().all(|s| s.cue.at == Some(drips[0])));
        assert!(
            drops
                .iter()
                .all(|s| s.heard.gain > 0.1 && s.heard.gain < 1.0)
        );
    }

    #[test]
    fn idle_creatures_are_heard_and_roused_ones_are_not() {
        let mut ghoul = Enemy::new(EnemyKind::Ghoul, false, 1, Vec2::new(10.0, 6.0));
        let far = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::new(10.0, 60.0));
        let p = places(&[], &[]);
        let mut dice = Rng::for_floor(4, 0, 2);
        let enemies = [ghoul.clone(), far.clone()];
        let around = Around {
            listener: me(),
            depth: 1,
            places: &p,
            enemies: &enemies,
            town: false,
            portals: &[],
        };
        let heard = run(&mut Ambience::default(), &around, 60.0, &mut dice);
        let idle: Vec<&Spot> = heard
            .spots
            .iter()
            .filter(|s| s.cue.id == SoundId::IdleGhoul)
            .collect();
        assert!((6..=20).contains(&idle.len()), "{}", idle.len());
        assert!(idle.iter().all(|s| s.cue.at == Some(ghoul.pos)));
        // The skeleton is out of earshot.
        assert!(
            heard
                .spots
                .iter()
                .all(|s| s.cue.id != SoundId::IdleSkeleton)
        );
        // Dead, it makes no sound.
        ghoul.health = 0.0;
        let enemies = [ghoul, far];
        let around = Around {
            enemies: &enemies,
            town: false,
            portals: &[],
            ..around
        };
        let heard = run(&mut Ambience::default(), &around, 60.0, &mut dice);
        assert!(heard.spots.iter().all(|s| s.cue.id != SoundId::IdleGhoul));
    }

    #[test]
    fn far_off_sounds_come_now_and_then_and_never_twice_running() {
        let p = places(&[], &[]);
        let around = Around {
            listener: me(),
            depth: 1,
            places: &p,
            enemies: &[],
            town: false,
            portals: &[],
        };
        let mut dice = Rng::for_floor(5, 0, 2);
        let heard = run(&mut Ambience::default(), &around, 600.0, &mut dice);
        let far: Vec<SoundId> = heard.spots.iter().map(|s| s.cue.id).collect();
        // One every quarter of a minute or so.
        assert!((25..=70).contains(&far.len()), "{}", far.len());
        assert!(far.windows(2).all(|w| w[0] != w[1]), "{far:?}");
        for (id, _) in FAR {
            assert!(far.contains(&id), "{id:?} never came");
        }
        // Deep in the room, wherever they come from.
        assert!(heard.spots.iter().all(|s| s.heard.reverb > 0.3));
        let sides = heard.spots.iter().filter(|s| s.heard.pan > 0.2).count();
        assert!(sides > 3 && sides < far.len() - 3);
    }

    #[test]
    fn a_new_floor_starts_afresh() {
        let one = places(&[Vec2::new(10.0, 8.0)], &[Vec2::new(10.0, 7.0)]);
        let two = Places {
            torches: Vec::new(),
            drips: vec![Vec2::new(11.0, 10.0); 3],
            key: 2,
        };
        let mut dice = Rng::for_floor(6, 0, 2);
        let mut a = Ambience::default();
        let around = Around {
            listener: me(),
            depth: 1,
            places: &one,
            enemies: &[],
            town: false,
            portals: &[],
        };
        run(&mut a, &around, 5.0, &mut dice);
        let below = Around {
            depth: 2,
            places: &two,
            ..around
        };
        let first = a.tick(&below, 1.0 / 60.0, &mut dice, |_| false);
        // The torch it was hearing is let go, and the beds are said again.
        assert!(
            first
                .beds
                .iter()
                .filter(|b| b.slot >= FIRST_TORCH_SLOT)
                .all(|b| b.what.is_none())
        );
        assert!(first.beds.iter().any(|b| b.what == Some((LoopId::Air, 0))));
        let heard = run(&mut a, &below, 20.0, &mut dice);
        assert!(heard.spots.iter().any(|s| s.cue.id == SoundId::Drip));
    }

    #[test]
    fn a_floor_drips_in_the_same_places_every_time() {
        let run = Run::at_depth(0xD0_0D, 2);
        let floor = run.generate_floor();
        let torches = crate::torches::place(&floor, run.seed);
        let a = Places::of(&floor, &torches, run.seed);
        assert_eq!(a, Places::of(&floor, &torches, run.seed));
        assert_eq!(a.torches.len(), torches.len());
        assert!(a.drips.len() >= 3, "{}", a.drips.len());
        for (i, d) in a.drips.iter().enumerate() {
            assert!(floor.tile(d.x as i32, d.y as i32).is_walkable(), "{d}");
            for e in &a.drips[i + 1..] {
                assert!(d.distance(*e) >= DRIP_SPACING, "{d} {e}");
            }
        }
        // Another floor drips elsewhere.
        let next = Run::at_depth(0xD0_0D, 3);
        let other = next.generate_floor();
        let b = Places::of(&other, &crate::torches::place(&other, next.seed), next.seed);
        assert_ne!(a.drips, b.drips);
        assert_ne!(a.key, b.key);
    }
}
