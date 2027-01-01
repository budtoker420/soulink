//! The dungeon's own noise: what is heard when nothing is happening.
//!
//! Three things make it up. The beds lie under everything and never stop:
//! the air of the place, a draught in the passages and a deep drone, each
//! a pair, one to each side, and the torches, each heard from where it
//! hangs. The places are fixed on a floor: water drips where it drips, and
//! the creatures that have not seen the player shift and breathe where
//! they stand, so both can be walked up to, or heard through a wall; and
//! whatever is on the move near the player is heard by its feet. And
//! far off, now and then, the dungeon makes a sound of its own from no
//! place the player will ever find.
//!
//! [Town] is not the dungeon and does not sound like it: there the beds
//! are open night air and crickets, the fires are heard as the torches
//! are, nothing drips or stirs unseen, and what comes from far off is a
//! bell, an owl or a shutter, the sounds of people living near. An open
//! portal, in either place, hums from where it stands.
//!
//! [`Ambience::tick`] decides all of it and plays none of it: it gives
//! back the beds to steer and the sounds to play, so it can be tested
//! without a device. Its dice are the sound's own and never the
//! simulation's.

use dungeon::Floor;
use engine::glam::Vec2;

use super::{Cue, Heard, Listener, LoopId, SoundId, place};
use crate::{
    combat::{Enemy, Mind},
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
/// arm's length stands clear of all three. In [Town] the open air lies a
/// little under the dungeon's and the crickets well under it; a portal
/// close by stands as clear as a torch.
pub fn bed_tier(id: LoopId) -> f32 {
    LEVEL
        + match id {
            LoopId::Air => -23.0,
            LoopId::Draught => -23.0,
            LoopId::Drone => -27.0,
            LoopId::Torch => -11.0,
            LoopId::Portal => -11.0,
            LoopId::TownAir => -24.0,
            LoopId::Crickets => -29.0,
            LoopId::ScoreRest => -19.0,
            LoopId::ScoreStalk => -19.0,
            LoopId::ScoreFight => -15.0,
            LoopId::ScoreBoss => -14.0,
            LoopId::ScoreTown => -19.0,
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

/// A wide bed: what, how far to each side, and how much goes to the room.
type Wide = Option<(LoopId, f32, f32)>;

/// The slots the beds lie in: a pair for each of the wide ones, then one
/// for each torch that can be heard at once, then one for each portal.
/// The dungeon's wide beds:
const WIDE: [Wide; 3] = [
    Some((LoopId::Air, 0.8, 0.0)),
    Some((LoopId::Draught, 0.55, 0.3)),
    Some((LoopId::Drone, 0.4, 0.0)),
];
/// [Town]'s, in the same slots: open air and crickets, and no drone.
const TOWN_WIDE: [Wide; 3] = [
    Some((LoopId::TownAir, 0.8, 0.0)),
    Some((LoopId::Crickets, 0.6, 0.25)),
    None,
];
/// Torches heard at once.
pub const TORCH_SLOTS: usize = 4;
const FIRST_TORCH_SLOT: usize = 2 * WIDE.len();
/// Portals heard at once.
pub const PORTAL_SLOTS: usize = 2;
const FIRST_PORTAL_SLOT: usize = FIRST_TORCH_SLOT + TORCH_SLOTS;
/// Slots the ambience uses in all.
pub const SLOTS: usize = FIRST_PORTAL_SLOT + PORTAL_SLOTS;
const _: () = assert!(SLOTS <= engine::audio::BEDS);

/// Tiles past which a torch is not heard.
pub const TORCH_EARSHOT: f32 = 10.0;
/// How much louder than a torch a burning floor is.
const FLOOR_FIRE: f32 = 1.8;
/// Tiles past which a portal is not heard. It is a great deal bigger than
/// a torch, and fades with distance more slowly (see [`portal_heard`]).
pub const PORTAL_EARSHOT: f32 = 14.0;
/// Tiles past which a drip is not heard.
pub const DRIP_EARSHOT: f32 = 13.0;
/// Tiles past which a creature standing idle is not heard.
pub const IDLE_EARSHOT: f32 = 11.0;
/// Tiles past which a creature's feet are not heard.
pub const STEP_EARSHOT: f32 = 10.0;
/// Creatures whose feet are heard at once, the nearest, and how many of
/// them may come down in one tick: a pack patters, and does not rattle.
const WALKERS: usize = 4;
const STEPS_AT_ONCE: usize = 2;
/// Tiles a second under which a creature is only shifting, or being
/// shouldered along by the rest of its pack, and not walking.
const SHUFFLING: f32 = 0.3;

/// Seconds between steering the torches, which move against the listener
/// with every step and turn of the head.
pub(super) const STEER_EVERY: f32 = 1.0 / 30.0;
/// Seconds between saying where the wide beds are, which hardly move: now
/// and then, in case an order was lost on the way.
pub(super) const SAY_AGAIN: f32 = 1.0;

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
        let mut places = Self {
            torches: Vec::new(),
            drips,
            key: seed ^ u64::from(floor.depth).wrapping_mul(0x9e37_79b9_7f4a_7c15),
        };
        places.burn(torches);
        places
    }

    /// Hears those of `torches` that burn, and no others.
    pub fn burn(&mut self, torches: &[Torch]) {
        let burning = torches.iter().filter(|t| !t.out);
        self.torches = burning.map(|t| t.mount() + t.facing() * 0.15).collect();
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
    pub town: bool,
    /// Where the open portals on this floor stand: each may be heard from
    /// where it is.
    pub portals: &'a [Vec2],
    /// Where the floor is on fire: heard as the torches are, from the same
    /// slots, so that a fire at the player's feet is heard over a torch
    /// across the room.
    pub fires: &'a [Vec2],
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

/// [Town]'s far-off sounds, and how often each comes against the others:
/// the sounds of people living near, none of them a threat.
const TOWN_FAR: [(SoundId, f32); 3] = [
    (SoundId::TownBell, 1.0),
    (SoundId::Owl, 2.0),
    (SoundId::Shutter, 2.0),
];

/// Seconds between one of [Town]'s far-off sounds and the next: fewer
/// than the dungeon's. A calm place is mostly quiet.
const TOWN_FAR_GAP: (f32, f32) = (10.0, 26.0);
/// Seconds between one idle creature making itself heard and the next.
const IDLE_GAP: (f32, f32) = (3.5, 8.0);

/// The state of the ambience from one tick to the next.
#[derive(Debug, Clone, Default)]
pub struct Ambience {
    /// The place it last heard (a floor's key, and whether it was [Town]),
    /// so a new one starts afresh.
    key: Option<(u64, bool)>,
    /// Where the torch, or the burning floor, that each torch slot holds is.
    /// Neither moves, but floors go out and others take their places in the
    /// list, so it is the place that is kept.
    torch_slots: [Option<Vec2>; TORCH_SLOTS],
    /// Which portal each portal slot holds.
    portal_slots: [Option<usize>; PORTAL_SLOTS],
    /// Seconds until the torches are steered again, and the wide beds
    /// said again.
    steer_in: f32,
    say_in: f32,
    /// Seconds until each drip's next drop.
    drip_in: Vec<f32>,
    far_in: f32,
    last_far: Option<usize>,
    idle_in: f32,
    /// The creatures heard walking, each by its [`Enemy::loot_seed`], and
    /// the tiles it has to go before its next foot comes down.
    walkers: Vec<(u64, f32)>,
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

/// How a portal at `at` is heard: about a tenth of its close level at 10
/// tiles (see [`carrying`]).
pub fn portal_heard(listener: Listener, at: Vec2, occluded: bool) -> Heard {
    carrying(listener, at, occluded, PORTAL_EARSHOT)
}

/// How something at `at` that has to carry is heard: as any sound there,
/// but falling off more slowly with distance, as a big thing does, and to
/// nothing by `earshot`.
fn carrying(listener: Listener, at: Vec2, occluded: bool, earshot: f32) -> Heard {
    let mut heard = place(listener, Some(at), occluded);
    let d = listener.pos.distance(at) / earshot;
    heard.gain = heard.gain.powf(0.8) * (1.0 - d.powi(4)).max(0.0);
    heard
}

/// The places among `spots` nearest `from` and within `earshot`, nearest
/// first: at most `most` of them.
fn nearest(from: Vec2, spots: &[Vec2], earshot: f32, most: usize) -> Vec<usize> {
    let mut near: Vec<(f32, usize)> = spots
        .iter()
        .enumerate()
        .map(|(i, t)| (t.distance(from), i))
        .filter(|&(d, _)| d < earshot)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(most);
    near.into_iter().map(|(_, i)| i).collect()
}

/// The torches nearest `from` and within earshot, nearest first: at most
/// [`TORCH_SLOTS`] of them.
pub fn nearest_torches(from: Vec2, torches: &[Vec2]) -> Vec<usize> {
    nearest(from, torches, TORCH_EARSHOT, TORCH_SLOTS)
}

/// Keeps each of `near` in the slot it already holds, so none jumps from
/// one place to another, gives the newcomers the free slots, and lets go
/// of the ones no longer near.
fn keep_slots<T: Copy + PartialEq>(slots: &mut [Option<T>], near: &[T]) {
    for slot in slots.iter_mut() {
        if slot.is_some_and(|held| !near.contains(&held)) {
            *slot = None;
        }
    }
    for &new in near {
        if !slots.contains(&Some(new))
            && let Some(free) = slots.iter_mut().find(|s| s.is_none())
        {
            *free = Some(new);
        }
    }
}

/// A slot told to fall silent.
pub(super) fn silent(slot: usize) -> BedOrder {
    BedOrder {
        slot,
        what: None,
        gain: 0.0,
        pan: 0.0,
        rate: 1.0,
        reverb: 0.0,
        cutoff: 20_000.0,
        start: 0.0,
    }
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
        let here = (places.key, around.town);
        if self.key != Some(here) {
            // A new place: its beds, torches, portals and drips are not the
            // last one's. The beds are said at once, so the last place's
            // fade out under them.
            self.key = Some(here);
            self.torch_slots = [None; TORCH_SLOTS];
            self.portal_slots = [None; PORTAL_SLOTS];
            self.last_far = None;
            self.drip_in = (0..places.drips.len())
                .map(|i| drip_gap(i, dice) * dice.range(0.1, 1.0))
                .collect();
            self.steer_in = 0.0;
            self.say_in = 0.0;
            self.far_in = if around.town {
                dice.range(5.0, 12.0)
            } else {
                dice.range(4.0, 10.0)
            };
            self.idle_in = dice.range(2.0, 5.0);
        }
        self.say_in -= dt;
        if self.say_in <= 0.0 {
            self.say_in = SAY_AGAIN;
            self.wide(around, dice, &mut orders.beds);
        }
        self.steer_in -= dt;
        if self.steer_in <= 0.0 {
            self.steer_in = STEER_EVERY;
            self.torches(around, dice, &occluded, &mut orders.beds);
            self.portals(around, dice, &occluded, &mut orders.beds);
        }
        // Nothing drips in [Town], and nothing stirs there unseen.
        if !around.town {
            self.drips(around, dt, dice, &occluded, &mut orders.spots);
            self.idle(around, dt, dice, &occluded, &mut orders.spots);
            self.steps(around, dt, &occluded, &mut orders.spots);
        }
        self.far(around, dt, dice, &mut orders.spots);
        orders
    }

    /// The wide beds: a pair of each, one to either side; in [Town] its
    /// own, and the slots it has no use for told to fall silent.
    fn wide(&self, around: &Around, dice: &mut Rng, beds: &mut Vec<BedOrder>) {
        let wide = if around.town { &TOWN_WIDE } else { &WIDE };
        for (k, entry) in wide.iter().enumerate() {
            let Some((id, side, reverb)) = *entry else {
                beds.push(silent(2 * k));
                beds.push(silent(2 * k + 1));
                continue;
            };
            let (swell, rate) = match id {
                LoopId::Drone => (drone_swell(around.depth), drone_rate(around.depth)),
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

    /// The torches and whatever floor is burning: the nearest few, each kept
    /// in the slot it has while it stays among them, so none jumps from one
    /// place to another.
    fn torches(
        &mut self,
        around: &Around,
        dice: &mut Rng,
        occluded: &impl Fn(Vec2) -> bool,
        beds: &mut Vec<BedOrder>,
    ) {
        let me = around.listener;
        let mut burning = around.places.torches.clone();
        burning.extend(around.fires);
        let near: Vec<Vec2> = nearest_torches(me.pos, &burning)
            .into_iter()
            .map(|i| burning[i])
            .collect();
        keep_slots(&mut self.torch_slots, &near);
        let full = 10f32.powf(bed_tier(LoopId::Torch) / 20.0);
        for (k, held) in self.torch_slots.iter().enumerate() {
            let silent = silent(FIRST_TORCH_SLOT + k);
            let Some(at) = *held else {
                beds.push(silent);
                continue;
            };
            let heard = torch_heard(me, at, occluded(at));
            let big = if around.fires.contains(&at) {
                FLOOR_FIRE
            } else {
                1.0
            };
            beds.push(BedOrder {
                what: Some((LoopId::Torch, k)),
                gain: full * big * heard.gain,
                pan: heard.pan,
                reverb: heard.reverb,
                cutoff: heard.cutoff,
                start: dice.unit(),
                ..silent
            });
        }
    }

    /// The open portals: the nearest few, each heard from where it stands
    /// and kept in its slot, as the torches are.
    fn portals(
        &mut self,
        around: &Around,
        dice: &mut Rng,
        occluded: &impl Fn(Vec2) -> bool,
        beds: &mut Vec<BedOrder>,
    ) {
        let me = around.listener;
        let near = nearest(me.pos, around.portals, PORTAL_EARSHOT, PORTAL_SLOTS);
        keep_slots(&mut self.portal_slots, &near);
        let full = 10f32.powf(bed_tier(LoopId::Portal) / 20.0);
        for (k, held) in self.portal_slots.iter().enumerate() {
            let silent = silent(FIRST_PORTAL_SLOT + k);
            let Some(at) = held.and_then(|i| around.portals.get(i).copied()) else {
                beds.push(silent);
                continue;
            };
            let heard = portal_heard(me, at, occluded(at));
            beds.push(BedOrder {
                what: Some((LoopId::Portal, k)),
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
        // A pack is heard as often as one creature, not as many.
        let weights: Vec<f32> = near
            .iter()
            .map(|&(e, d)| e.kind.kill_share(e.elite) / (1.0 + d))
            .collect();
        let (enemy, _) = near[dice.weighted(&weights).min(near.len() - 1)];
        let cue = enemy
            .kind
            .def()
            .voice
            .idle
            .cue()
            .at(enemy.pos)
            .gain(dice.range(0.6, 1.0));
        spots.push(Spot {
            cue,
            heard: place(me, Some(enemy.pos), occluded(enemy.pos)),
        });
    }

    /// The feet of the creatures walking nearest the listener, by how far
    /// each has come: what is behind the player or round a corner is heard
    /// coming. The faster it goes, the longer its strides.
    fn steps(
        &mut self,
        around: &Around,
        dt: f32,
        occluded: &impl Fn(Vec2) -> bool,
        spots: &mut Vec<Spot>,
    ) {
        let me = around.listener;
        let mut walking: Vec<(f32, &Enemy, f32)> = around
            .enemies
            .iter()
            // One thrown back by a blow is not on its feet.
            .filter(|e| e.is_alive() && e.knock_left <= 0.0)
            .map(|e| (e.pos.distance(me.pos), e, e.pos.distance(e.prev_pos)))
            .filter(|&(d, _, moved)| d < STEP_EARSHOT && moved > SHUFFLING * dt)
            .collect();
        walking.sort_by(|a, b| a.0.total_cmp(&b.0));
        walking.truncate(WALKERS);
        let before = std::mem::take(&mut self.walkers);
        let mut fallen = 0;
        for (_, e, moved) in walking {
            let voice = e.kind.def().voice;
            let mut left = before.iter().find(|w| w.0 == e.loot_seed).map_or_else(
                // Setting off: each its own part of a stride in, so that a
                // pack is never in step.
                || voice.stride * (0.3 + 0.6 * (e.loot_seed % 101) as f32 / 101.0),
                |w| w.1,
            );
            left -= moved;
            if left <= 0.0 {
                let pace = moved / dt.max(1e-3) / e.stats.speed.max(0.1);
                left = voice.stride * (0.6 + 0.4 * pace);
                if fallen < STEPS_AT_ONCE {
                    fallen += 1;
                    spots.push(Spot {
                        cue: voice.step.cue().at(e.pos),
                        heard: carrying(me, e.pos, occluded(e.pos), STEP_EARSHOT),
                    });
                }
            }
            self.walkers.push((e.loot_seed, left));
        }
    }

    /// The far-off sounds, the dungeon's or [Town]'s: from some way round
    /// the listener, at no place on the floor, dull and deep in the room.
    /// Never the same one twice running.
    fn far(&mut self, around: &Around, dt: f32, dice: &mut Rng, spots: &mut Vec<Spot>) {
        self.far_in -= dt;
        if self.far_in > 0.0 {
            return;
        }
        let (far, gap): (&[(SoundId, f32)], _) = if around.town {
            (&TOWN_FAR, TOWN_FAR_GAP)
        } else {
            (&FAR, FAR_GAP)
        };
        self.far_in = dice.range(gap.0, gap.1);
        let weights: Vec<f32> = far
            .iter()
            .enumerate()
            .map(|(i, &(_, w))| if self.last_far == Some(i) { 0.0 } else { w })
            .collect();
        let pick = dice.weighted(&weights).min(far.len() - 1);
        self.last_far = Some(pick);
        let id = far[pick].0;
        // Something small runs close by; a tower stands over the roofs;
        // the rest is a long way off.
        let (tiles, level) = match id {
            SoundId::Skitter => (dice.range(3.0, 6.0), dice.range(0.35, 0.7)),
            SoundId::TownBell => (dice.range(16.0, 22.0), dice.range(0.6, 1.0)),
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
    use crate::{combat::EnemyKind, run::Run};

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
            fires: &[],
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
        // With no torch or portal about, their slots are told to be quiet.
        let quiet = first.beds.iter().filter(|b| b.what.is_none()).count();
        assert_eq!(quiet, TORCH_SLOTS + PORTAL_SLOTS);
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
                fires: &[],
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
            fires: &[],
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
            fires: &[],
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
            fires: &[],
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
            fires: &[],
            ..around
        };
        let heard = run(&mut Ambience::default(), &around, 60.0, &mut dice);
        assert!(heard.spots.iter().all(|s| s.cue.id != SoundId::IdleGhoul));
    }

    /// The steps heard over `seconds` with `enemies` all walking at `speed`
    /// tiles a second without getting anywhere, and the most in one tick.
    fn walk(enemies: &[(EnemyKind, Vec2)], speed: f32, seconds: f32) -> (Vec<Spot>, usize) {
        let dt = 1.0 / 60.0;
        let mut enemies: Vec<Enemy> = enemies
            .iter()
            .map(|&(kind, pos)| Enemy::new(kind, false, 1, pos))
            .collect();
        for (i, e) in enemies.iter_mut().enumerate() {
            e.loot_seed = 31 * i as u64 + 1;
            e.mind = Mind::Chasing;
            e.prev_pos = e.pos + Vec2::new(speed * dt, 0.0);
        }
        let p = places(&[], &[]);
        let around = Around {
            listener: me(),
            depth: 1,
            places: &p,
            enemies: &enemies,
            town: false,
            portals: &[],
            fires: &[],
        };
        let mut dice = Rng::for_floor(4, 0, 2);
        let (mut state, mut all, mut most) = (Ambience::default(), Vec::new(), 0);
        for _ in 0..(seconds * 60.0) as usize {
            let untouched = dice.clone();
            let mut steps = Vec::new();
            state.steps(&around, dt, &|_| false, &mut steps);
            assert_eq!(dice, untouched);
            // And they are among what a tick of the whole asks for, but
            // never in the Town.
            let town = Around {
                town: true,
                ..around
            };
            let there = Ambience::default().tick(&town, dt, &mut dice, |_| false);
            assert!(there.spots.is_empty());
            most = most.max(steps.len());
            all.extend(steps);
        }
        (all, most)
    }

    #[test]
    fn creatures_are_heard_coming_by_their_feet() {
        let near = me().pos + Vec2::new(0.0, 3.0);
        let bone = |speed| walk(&[(EnemyKind::Skeleton, near)], speed, 10.0).0;
        // At its fighting pace, a little over two steps a second; running,
        // more of them, but not by as much as it is faster.
        let (steps, run) = (bone(1.5), bone(3.0));
        assert!((20..=28).contains(&steps.len()), "{}", steps.len());
        assert!(run.len() > steps.len() && run.len() < 2 * steps.len());
        assert!(steps.iter().all(|s| s.cue.id == SoundId::StepBone
            && s.cue.at == Some(near)
            && s.heard.gain > 0.2));
        // Not one that only shifts where it stands, or is far off.
        assert!(bone(0.1).is_empty());
        let far = me().pos + Vec2::new(0.0, STEP_EARSHOT + 0.1);
        assert!(walk(&[(EnemyKind::Skeleton, far)], 1.5, 10.0).0.is_empty());
        // A great pack patters and does not rattle: the nearest few of it.
        let pack: Vec<(EnemyKind, Vec2)> = (0..12)
            .map(|i| (EnemyKind::Rat, near + Vec2::new(0.2 * i as f32, 0.0)))
            .collect();
        let (steps, most) = walk(&pack, 2.4, 10.0);
        assert!(most <= STEPS_AT_ONCE, "{most}");
        assert!((60..=110).contains(&steps.len()), "{}", steps.len());
        // Dead or thrown back, nothing walks.
        let mut e = Enemy::new(EnemyKind::Ghoul, false, 1, near);
        e.prev_pos = near + Vec2::new(0.05, 0.0);
        e.mind = Mind::Chasing;
        for (knock_left, mind, walks) in [
            (0.0, Mind::Chasing, true),
            (0.1, Mind::Chasing, false),
            (0.0, Mind::Dying { t: 0.0 }, false),
        ] {
            (e.knock_left, e.mind) = (knock_left, mind);
            let p = places(&[], &[]);
            let around = Around {
                listener: me(),
                depth: 1,
                places: &p,
                enemies: std::slice::from_ref(&e),
                town: false,
                portals: &[],
                fires: &[],
            };
            let mut dice = Rng::for_floor(4, 0, 2);
            let heard = run_steps(&around, &mut dice);
            assert_eq!(heard, walks, "{knock_left} {:?}", e.mind);
        }
    }

    /// Whether three seconds of ticks let any foot fall.
    fn run_steps(around: &Around, dice: &mut Rng) -> bool {
        run(&mut Ambience::default(), around, 3.0, dice)
            .spots
            .iter()
            .any(|s| s.cue.id == SoundId::StepClaw)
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
            fires: &[],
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
            fires: &[],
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

    /// The beds a run of ticks asked for, and the sounds it played.
    fn heard_ids(orders: &Orders) -> (Vec<LoopId>, Vec<SoundId>) {
        let mut beds: Vec<LoopId> = orders
            .beds
            .iter()
            .filter_map(|b| b.what)
            .map(|w| w.0)
            .collect();
        beds.sort();
        beds.dedup();
        (beds, orders.spots.iter().map(|s| s.cue.id).collect())
    }

    #[test]
    fn the_town_sounds_nothing_like_the_dungeon_and_the_dungeon_nothing_like_the_town() {
        // The same place both ways: torches (the Town's fires), water and a
        // creature that has not seen the player.
        let p = places(&[Vec2::new(10.0, 8.0)], &[Vec2::new(10.0, 7.0)]);
        let ghoul = Enemy::new(EnemyKind::Ghoul, false, 1, Vec2::new(10.0, 6.0));
        let enemies = [ghoul];
        let dungeon = Around {
            listener: me(),
            depth: 9,
            places: &p,
            enemies: &enemies,
            town: false,
            portals: &[],
            fires: &[],
        };
        let town = Around {
            town: true,
            ..dungeon
        };
        let dungeon_only = [LoopId::Air, LoopId::Draught, LoopId::Drone];
        let town_only = [LoopId::TownAir, LoopId::Crickets];
        let dungeon_far = [
            SoundId::Settle,
            SoundId::Moan,
            SoundId::Chain,
            SoundId::Skitter,
            SoundId::Drip,
            SoundId::IdleGhoul,
        ];
        let mut dice = Rng::for_floor(7, 0, 2);
        let (beds, spots) = heard_ids(&run(&mut Ambience::default(), &town, 600.0, &mut dice));
        assert!(beds.iter().all(|b| !dungeon_only.contains(b)), "{beds:?}");
        assert!(town_only.iter().all(|b| beds.contains(b)), "{beds:?}");
        // The fires burn in the Town as the torches do below.
        assert!(beds.contains(&LoopId::Torch));
        assert!(spots.iter().all(|s| !dungeon_far.contains(s)), "{spots:?}");
        // Now and then something far off, every one of them, never twice
        // running; fewer than below.
        for (id, _) in TOWN_FAR {
            assert!(spots.contains(&id), "{id:?} never came");
        }
        assert!(spots.windows(2).all(|w| w[0] != w[1]), "{spots:?}");
        assert!((20..=55).contains(&spots.len()), "{}", spots.len());
        // And the dungeon has none of the Town's.
        let (beds, spots) = heard_ids(&run(&mut Ambience::default(), &dungeon, 600.0, &mut dice));
        assert!(beds.iter().all(|b| !town_only.contains(b)), "{beds:?}");
        assert!(dungeon_only.iter().all(|b| beds.contains(b)), "{beds:?}");
        let town_far: Vec<SoundId> = TOWN_FAR.iter().map(|f| f.0).collect();
        assert!(spots.iter().all(|s| !town_far.contains(s)), "{spots:?}");
        assert!(spots.contains(&SoundId::Drip) && spots.contains(&SoundId::IdleGhoul));
    }

    #[test]
    fn a_portal_is_heard_from_where_it_stands_and_not_when_there_is_none() {
        let p = places(&[], &[]);
        let portal = [Vec2::new(14.0, 10.0)];
        let around = Around {
            listener: me(),
            depth: 5,
            places: &p,
            enemies: &[],
            town: false,
            portals: &portal,
            fires: &[],
        };
        let hum = |o: &Orders| -> Vec<BedOrder> {
            o.beds
                .iter()
                .filter(|b| b.what.is_some_and(|w| w.0 == LoopId::Portal))
                .copied()
                .collect()
        };
        let mut dice = Rng::for_floor(8, 0, 2);
        let mut a = Ambience::default();
        let first = hum(&a.tick(&around, 1.0 / 60.0, &mut dice, |_| false));
        assert_eq!(first.len(), 1);
        let near = first[0];
        // To the east, so to the right, in a slot of its own.
        assert!(near.pan > 0.5 && near.gain > 0.0, "{near:?}");
        assert!((FIRST_PORTAL_SLOT..SLOTS).contains(&near.slot));
        // Walked off west it is quieter, darker and still in its slot; it
        // is still heard ten tiles off, and not past its earshot.
        let at = |x: f32| Around {
            listener: Listener {
                pos: Vec2::new(x, 10.0),
                yaw: 0.0,
            },
            ..around
        };
        let off = hum(&a.tick(&at(4.0), 1.0, &mut dice, |_| false));
        assert_eq!(off.len(), 1);
        assert_eq!(off[0].slot, near.slot);
        assert!(off[0].gain < near.gain * 0.5 && off[0].cutoff < near.cutoff);
        assert!(
            off[0].gain > 0.1 * near.gain,
            "{} {}",
            off[0].gain,
            near.gain
        );
        let gone = a.tick(&at(14.0 - PORTAL_EARSHOT - 0.5), 1.0, &mut dice, |_| false);
        assert!(hum(&gone).is_empty());
        assert!(
            gone.beds
                .iter()
                .any(|b| b.slot == near.slot && b.what.is_none())
        );
        // Through a wall it is quieter and duller.
        let open = hum(&a.tick(&around, 1.0, &mut dice, |_| false))[0];
        let walled = hum(&a.tick(&around, 1.0, &mut dice, |_| true))[0];
        assert!(walled.gain < open.gain * 0.6 && walled.cutoff < open.cutoff * 0.5);
        // With no portal open, no portal is heard, in the dungeon or the
        // Town; with one in the Town, it is.
        for town in [false, true] {
            let none = Around {
                portals: &[],
                fires: &[],
                town,
                ..around
            };
            let o = run(&mut Ambience::default(), &none, 3.0, &mut dice);
            assert!(hum(&o).is_empty(), "town {town}");
            let one = Around { town, ..around };
            let o = run(&mut Ambience::default(), &one, 1.0, &mut dice);
            assert!(!hum(&o).is_empty(), "town {town}");
        }
    }

    #[test]
    fn going_between_the_dungeon_and_the_town_swaps_every_bed_at_once() {
        let below = places(&[Vec2::new(10.0, 8.0)], &[Vec2::new(10.0, 7.0)]);
        let square = Places {
            torches: vec![Vec2::new(11.0, 10.0)],
            drips: Vec::new(),
            key: 99,
        };
        let portal = [Vec2::new(10.0, 12.0)];
        let dungeon = Around {
            listener: me(),
            depth: 5,
            places: &below,
            enemies: &[],
            town: false,
            portals: &portal,
            fires: &[],
        };
        let town = Around {
            places: &square,
            town: true,
            portals: &[],
            fires: &[],
            ..dungeon
        };
        let mut dice = Rng::for_floor(9, 0, 2);
        let mut a = Ambience::default();
        run(&mut a, &dungeon, 5.0, &mut dice);
        for (from, to) in [(dungeon, town), (town, dungeon)] {
            let first = a.tick(&to, 1.0 / 60.0, &mut dice, |_| false);
            // Every slot is told what to do at once: nothing of the last
            // place is left running.
            let mut slots: Vec<usize> = first.beds.iter().map(|b| b.slot).collect();
            slots.sort();
            slots.dedup();
            assert_eq!(slots, (0..SLOTS).collect::<Vec<_>>());
            let wide = if to.town { &TOWN_WIDE } else { &WIDE };
            for (k, entry) in wide.iter().enumerate() {
                for v in 0..2 {
                    let b = first.beds.iter().find(|b| b.slot == 2 * k + v).unwrap();
                    assert_eq!(b.what, entry.map(|e| (e.0, v)), "slot {}", 2 * k + v);
                }
            }
            // The torch it heard is let go, and the place's own taken up;
            // the portal it heard is gone, or the new one heard.
            let torch = first
                .beds
                .iter()
                .find(|b| b.what == Some((LoopId::Torch, 0)))
                .expect("a torch");
            assert!(torch.gain > 0.0);
            let humming = first
                .beds
                .iter()
                .any(|b| b.what.is_some_and(|w| w.0 == LoopId::Portal));
            assert_eq!(humming, !to.portals.is_empty(), "{:?}", from.town);
            run(&mut a, &to, 5.0, &mut dice);
        }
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

    #[test]
    fn a_burning_floor_is_heard_from_where_it_burns_until_it_is_out() {
        // Four torches across the room take every slot there is.
        let torches: Vec<Vec2> = (0..TORCH_SLOTS).map(|i| Vec2::new(7.0, i as f32)).collect();
        let p = places(&torches, &[]);
        let fire = Vec2::new(-1.5, 0.0);
        let mut state = Ambience::default();
        let mut dice = Rng::new(5);
        let mut heard = |fires: &[Vec2]| {
            let around = Around {
                listener: Listener {
                    pos: Vec2::ZERO,
                    yaw: 0.0,
                },
                depth: 1,
                places: &p,
                enemies: &[],
                town: false,
                portals: &[],
                fires,
            };
            let orders = state.tick(&around, 1.0, &mut dice, |_| false);
            let slots = FIRST_TORCH_SLOT..FIRST_TORCH_SLOT + TORCH_SLOTS;
            let beds: Vec<BedOrder> = orders
                .beds
                .into_iter()
                .filter(|b| slots.contains(&b.slot) && b.what.is_some())
                .collect();
            assert!(beds.len() <= TORCH_SLOTS);
            beds
        };
        let left = |beds: &[BedOrder]| beds.iter().filter(|b| b.pan < 0.0).count();
        let before = heard(&[]);
        assert_eq!((before.len(), left(&before)), (TORCH_SLOTS, 0));
        // The fire, on the other side, takes the furthest torch's place, and
        // is the loudest of them; the others stay where they are.
        let burning = heard(&[fire]);
        assert_eq!((burning.len(), left(&burning)), (TORCH_SLOTS, 1));
        let loudest = burning.iter().max_by(|a, b| a.gain.total_cmp(&b.gain));
        assert!(loudest.unwrap().pan < 0.0);
        let kept = before
            .iter()
            .filter(|b| burning.iter().any(|a| a.slot == b.slot && a.pan == b.pan));
        assert_eq!(kept.count(), TORCH_SLOTS - 1);
        // Another lit before it goes out does not move it.
        let two = heard(&[Vec2::new(-1.0, 30.0), fire]);
        assert_eq!(left(&two), 1);
        assert_eq!(left(&heard(&[])), 0);
    }
}
