//! What is built into a finished layout besides what stands on it: shorter
//! ways round, each shut by a door that opens from its far side or by a
//! lever's gate; vaults, shut the same way; the levers; and dart traps. See
//! [`crate::Gate`], [`crate::Barred`] and [`crate::DartTrap`] for the rules
//! every floor keeps.
//!
//! Nothing here closes a way that was open: a shorter way round is dug new
//! through the rock, and a vault is a room nothing passes through. So every
//! floor can be walked from end to end with every door here still shut.

use std::collections::VecDeque;

use crate::generator::Rng;
use crate::{Barred, DartTrap, Floor, Gate, Lever, SAFE_DISTANCE, Tile};

const NONE: u32 = u32::MAX;
/// Up, right, down, left. `(d + 2) % 4` is the opposite of `d`.
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The most rock a shorter way round is dug through, in tiles, its door
/// included.
pub const LINK_MAX_DIG: u32 = 12;
/// A shorter way round takes at least this many steps off the walk it
/// takes to see the whole floor and leave by the stairs, against the floor
/// as it was when the way was dug.
pub const LINK_MIN_SAVING: u32 = 20;
/// One shorter way round is looked for to every this many ordinary rooms.
const ROOMS_PER_LINK: u32 = 5;
/// A gate's lever on a shorter way round is at most this many steps from
/// the gate's far side.
pub const LINK_LEVER_REACH: u32 = 6;
/// A vault's lever is at least this many steps from the vault's gate...
pub const VAULT_LEVER_NEAR: u32 = 4;
/// ...and at most this many.
pub const VAULT_LEVER_FAR: u32 = 16;
/// This many in a hundred of the shorter ways round are shut by a lever's
/// gate; the rest by a door barred on its far side.
const LINK_GATE_PERCENT: u32 = 40;
/// A floor has at most this many vaults down to [`VAULTS_DEEPER_FROM`]...
const VAULTS_SHALLOW: u32 = 1;
/// ...and this many from there down.
const VAULTS_DEEP: u32 = 2;
const VAULTS_DEEPER_FROM: u32 = 5;
/// Each vault a floor could have, it has this many times in a hundred.
const VAULT_PERCENT: u32 = 60;
/// The plate of a dart trap is at least this many tiles from its slit...
pub const TRAP_NEAR: u32 = 2;
/// ...and at most this many.
pub const TRAP_FAR: u32 = 6;
/// One dart trap to every this many ordinary rooms...
const ROOMS_PER_TRAP: u32 = 6;
/// ...and one more for every this many floors down...
const DEPTH_PER_TRAP: u32 = 3;
/// ...but never more than this on a floor, nor than [`TRAPS_FIRST_FLOOR`]
/// on the first.
const TRAPS_MOST: u32 = 8;
const TRAPS_FIRST_FLOOR: u32 = 2;
/// No two plates are fewer than this many tiles apart, along either axis.
pub const TRAP_SPACING: u32 = 4;
/// How many places distances are measured from to judge what a way round
/// would save, on a floor too big for [`Tour`].
const LANDMARKS: usize = 8;
/// A way round is only thought of at all if its ends are this many steps
/// farther apart on foot than through it.
pub const LINK_APART: u32 = 10;
/// How many of the likeliest ways round are tried each time one is dug.
const LINKS_TRIED: u32 = 48;
/// The most steps kept between places and tiles to judge ways round by
/// walking the floor: beyond it they are judged by distance alone.
const SURVEY_MOST: usize = 4_000_000;

/// The walk it takes to see a whole floor and then leave it, as a player
/// set on seeing all of it makes it: from the entrance to the nearest place
/// not yet been to, again and again, and at the end to the stairs. The
/// places are the middles of the rooms, a vault's only once its lever has
/// been gone to, and for each shorter way round its far end, where it is
/// opened from: only from then on can it be walked.
struct Tour {
    /// The first this many places are rooms to see, the entrance's first.
    errands: usize,
    /// Which place the stairs are.
    stairs: usize,
    /// The vaults: the place each one's lever is pulled from, and the
    /// place that is its room, which cannot be gone to until then.
    vaults: Vec<(usize, usize)>,
}

impl Tour {
    /// The steps the walk takes over `n` places, `table` giving the steps
    /// between each two with every door shut. `dug` are the ways round
    /// there already are (the places their far and near ends are, and the
    /// steps through), and `more` one that might be dug: the steps from
    /// every place to its far end and to its near end, and the steps
    /// through.
    fn walk(
        &self,
        table: &[u32],
        n: usize,
        dug: &[(usize, usize, u32)],
        more: Option<(&[Vec<u32>; 2], u32)>,
    ) -> u32 {
        // The table again with room for the two ends of `more`.
        let m = n + 2 * usize::from(more.is_some());
        let mut steps = vec![NONE / 4; m * m];
        for i in 0..n {
            steps[i * m..i * m + n].copy_from_slice(&table[i * n..i * n + n]);
        }
        let mut ways: Vec<(usize, usize, u32)> = dug.to_vec();
        if let Some((ends, through)) = more {
            for (k, end) in ends.iter().enumerate() {
                for i in 0..n {
                    steps[(n + k) * m + i] = end[i];
                    steps[i * m + n + k] = end[i];
                }
                steps[(n + k) * m + n + k] = 0;
            }
            ways.push((n, n + 1, through));
        }
        let mut todo: Vec<usize> = (1..self.errands)
            .filter(|room| !self.vaults.iter().any(|(_, vault)| vault == room))
            .chain(self.vaults.iter().map(|&(lever, _)| lever))
            .chain(ways.iter().map(|&(far, _, _)| far))
            .collect();
        let (mut at, mut total) = (0, 0);
        while !todo.is_empty() {
            let next = (0..todo.len())
                .min_by_key(|&i| (steps[at * m + todo[i]], i))
                .unwrap_or(0);
            let to = todo.remove(next);
            total += steps[at * m + to];
            at = to;
            // A lever pulled: its vault is somewhere to go.
            todo.extend(
                self.vaults
                    .iter()
                    .filter(|&&(lever, _)| lever == to)
                    .map(|&(_, vault)| vault),
            );
            // Come to the far end of a way round: it is open from now on.
            if let Some(&(far, near, through)) = ways.iter().find(|&&(far, _, _)| far == to) {
                for i in 0..m {
                    for j in 0..m {
                        let by = (steps[i * m + far] + through + steps[near * m + j])
                            .min(steps[i * m + near] + through + steps[far * m + j]);
                        if by < steps[i * m + j] {
                            steps[i * m + j] = by;
                        }
                    }
                }
            }
        }
        total + steps[at * m + self.stairs]
    }
}

/// A way that could be dug: the rock tiles in a straight line between two
/// tiles of open ground, `a` and `b`, in order from `a`.
struct Dig {
    a: u32,
    b: u32,
    tiles: Vec<u32>,
    /// The heading from `a` to `b`.
    dir: usize,
}

/// Lays the works on `floor`, whose layout, entrance and stairs are set
/// and which has no spawns yet: [`Works::links`] and [`Works::vaults`]
/// before the spawns are placed, [`Works::traps`] after.
pub(crate) struct Works<'a> {
    f: &'a mut Floor,
    rng: Rng,
    /// Open ground behind a secret door, per tile.
    hidden: Vec<bool>,
    /// Per tile, the index of the room whose floor it is, or `NONE`.
    room_of: Vec<u32>,
    /// Per tile, whether it is in the wall ring of some room.
    ring: Vec<bool>,
    entrance_room: usize,
}

impl<'a> Works<'a> {
    pub(crate) fn new(f: &'a mut Floor, rng: Rng, entrance_room: usize) -> Self {
        let n = f.tiles.len();
        let w = f.width;
        let mut room_of = vec![NONE; n];
        let mut ring = vec![false; n];
        for (i, r) in f.rooms.iter().enumerate() {
            for y in r.y - 1..=r.y + r.h {
                for x in r.x - 1..=r.x + r.w {
                    let t = (y * w + x) as usize;
                    if r.contains(x, y) {
                        room_of[t] = i as u32;
                    } else {
                        ring[t] = true;
                    }
                }
            }
        }
        let hidden = f.hidden();
        Self {
            f,
            rng,
            hidden,
            room_of,
            ring,
            entrance_room,
        }
    }

    fn idx(&self, (x, y): (u32, u32)) -> u32 {
        y * self.f.width + x
    }

    fn xy(&self, t: u32) -> (u32, u32) {
        (t % self.f.width, t / self.f.width)
    }

    fn step(&self, t: u32, dir: usize) -> Option<u32> {
        let (x, y) = self.xy(t);
        let (nx, ny) = (x as i32 + DIRS[dir].0, y as i32 + DIRS[dir].1);
        if nx < 0 || ny < 0 || nx >= self.f.width as i32 || ny >= self.f.height as i32 {
            None
        } else {
            Some(ny as u32 * self.f.width + nx as u32)
        }
    }

    fn tile(&self, t: u32) -> Tile {
        self.f.tiles[t as usize]
    }

    /// Ground anyone can walk to as the floor stands, every door shut.
    fn open_ground(&self, t: u32) -> bool {
        self.tile(t).is_walkable() && !self.hidden[t as usize]
    }

    /// Whether the tiles either side of `t`, across heading `dir`, are
    /// both solid rock.
    fn walled_across(&self, t: u32, dir: usize) -> bool {
        [(dir + 1) % 4, (dir + 3) % 4].iter().all(|&side| {
            self.step(t, side)
                .is_some_and(|n| self.tile(n) == Tile::Wall)
        })
    }

    /// Whether a doorway of any kind is next to `t`.
    fn beside_a_doorway(&self, t: u32) -> bool {
        (0..4).any(|d| self.step(t, d).is_some_and(|n| self.tile(n).is_doorway()))
    }

    /// Steps from `start` to every tile over `pass`; `NONE` where there is
    /// no way.
    fn distances(&self, start: u32, pass: &[bool]) -> Vec<u32> {
        let mut dist = vec![NONE; pass.len()];
        if !pass[start as usize] {
            return dist;
        }
        dist[start as usize] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(t) = queue.pop_front() {
            for d in 0..4 {
                if let Some(n) = self.step(t, d)
                    && pass[n as usize]
                    && dist[n as usize] == NONE
                {
                    dist[n as usize] = dist[t as usize] + 1;
                    queue.push_back(n);
                }
            }
        }
        dist
    }

    /// Open ground as the floor stands, per tile.
    fn ground(&self) -> Vec<bool> {
        (0..self.f.tiles.len() as u32)
            .map(|t| self.open_ground(t))
            .collect()
    }

    /// Whether something already claims tile `t` for someone to stand on:
    /// a lever is pulled from it, or a barred door opened.
    fn stood_on(&self, t: u32) -> bool {
        let at = self.xy(t);
        self.f.gates.iter().any(|g| g.lever.at == at) || self.f.barred.iter().any(|b| b.from == at)
    }

    // ---- shorter ways round -------------------------------------------------

    /// Whether `dig` can still be dug: its ends plain open floor in no
    /// boss's room and no vault, and each tile between solid rock with rock
    /// either side of it, in no room's wall ring but where it goes straight
    /// into that room, and neither the wall a lever is on nor next to it.
    fn can_dig(&self, dig: &Dig) -> bool {
        let end = |t: u32| {
            let room = self.room_of[t as usize];
            self.tile(t) == Tile::Floor
                && self.open_ground(t)
                && self.xy(t) != self.f.entrance
                && !self.stood_on(t)
                && self.f.boss_room.map(|r| r as u32) != Some(room)
                && !self
                    .f
                    .gates
                    .iter()
                    .any(|g| g.vault.map(|v| v as u32) == Some(room))
        };
        if !end(dig.a) || !end(dig.b) {
            return false;
        }
        let last = dig.tiles.len() - 1;
        dig.tiles.iter().enumerate().all(|(i, &t)| {
            let (x, y) = self.xy(t);
            let inside = x >= 1 && y >= 1 && x < self.f.width - 1 && y < self.f.height - 1;
            // In a ring only as the way into the room at that end.
            let into_room = (i == 0 && self.room_of[dig.a as usize] != NONE)
                || (i == last && self.room_of[dig.b as usize] != NONE);
            // Not through the wall a lever is on, nor right beside it.
            let by_a_lever = self.f.gates.iter().any(|g| {
                let wall = (
                    (g.lever.at.0 as i32 + g.lever.face.0) as u32,
                    (g.lever.at.1 as i32 + g.lever.face.1) as u32,
                );
                wall.0.abs_diff(x) + wall.1.abs_diff(y) <= 1
            });
            inside
                && self.tile(t) == Tile::Wall
                && self.walled_across(t, dig.dir)
                && (!self.ring[t as usize] || into_room)
                && !by_a_lever
        })
    }

    /// Every way that could be dug, in row-major order of its first end.
    fn digs(&self) -> Vec<Dig> {
        let mut out = Vec::new();
        for a in 0..self.f.tiles.len() as u32 {
            if self.tile(a) != Tile::Floor || !self.open_ground(a) {
                continue;
            }
            // East and south only: every line is found once, from one end.
            for dir in [1, 2] {
                let mut tiles = Vec::new();
                let mut t = a;
                let b = loop {
                    let Some(n) = self.step(t, dir) else {
                        break None;
                    };
                    if self.tile(n) != Tile::Wall {
                        break Some(n);
                    }
                    if tiles.len() as u32 == LINK_MAX_DIG {
                        break None;
                    }
                    tiles.push(n);
                    t = n;
                };
                let Some(b) = b.filter(|_| !tiles.is_empty()) else {
                    continue;
                };
                let dig = Dig { a, b, tiles, dir };
                if self.can_dig(&dig) {
                    out.push(dig);
                }
            }
        }
        out
    }

    /// Distances over `pass` from a handful of places spread as far from
    /// one another as the floor allows, the entrance first.
    fn landmarks(&self, pass: &[bool]) -> Vec<Vec<u32>> {
        let mut marks = vec![self.distances(self.idx(self.f.entrance), pass)];
        let mut nearest = marks[0].clone();
        while marks.len() < LANDMARKS {
            let far = (0..nearest.len())
                .filter(|&t| nearest[t] != NONE)
                .max_by_key(|&t| (nearest[t], std::cmp::Reverse(t)));
            let Some(far) = far.filter(|&t| nearest[t] > 0) else {
                break;
            };
            let from = self.distances(far as u32, pass);
            for (n, &d) in nearest.iter_mut().zip(&from) {
                *n = (*n).min(d);
            }
            marks.push(from);
        }
        marks
    }

    /// Digs the shorter ways round. Each is the way that most shortens the
    /// walk it takes to see the whole floor and leave it ([`Tour`]), with
    /// those already dug counted in, and is dug only if it shortens that
    /// walk by [`LINK_MIN_SAVING`] steps; until none does or the floor has
    /// its share. Each is shut at once, by a door barred on the side
    /// farther from the entrance or by a gate whose lever is on that side.
    pub(crate) fn links(&mut self) {
        let rooms: Vec<usize> = (0..self.f.rooms.len())
            .filter(|&i| !self.f.rooms[i].secret)
            .collect();
        let want = rooms.len() as u32 / ROOMS_PER_LINK;
        let digs = self.digs();
        if want == 0 || digs.is_empty() {
            return;
        }
        // The floor with every door shut, and the places a walk of it goes
        // to: the middle of every ordinary room, the entrance's first, then
        // the stairs, then where each vault's lever is pulled from.
        let shut = self.ground();
        let mut places: Vec<u32> = vec![self.idx(self.f.entrance)];
        let mut vault_rooms: Vec<(usize, usize)> = Vec::new();
        for &i in &rooms {
            let middle = self.idx(self.f.rooms[i].center());
            if !places.contains(&middle) {
                places.push(middle);
            }
            if let Some(g) = self.f.gates.iter().position(|g| g.vault == Some(i)) {
                vault_rooms.push((g, places.len() - 1));
            }
        }
        let errands = places.len();
        let stairs = self.idx(self.f.stairs);
        let stairs_at = places.iter().position(|&p| p == stairs).unwrap_or_else(|| {
            places.push(stairs);
            places.len() - 1
        });
        let mut vaults = Vec::new();
        for (gate, room) in vault_rooms {
            places.push(self.idx(self.f.gates[gate].lever.at));
            vaults.push((places.len() - 1, room));
        }
        if places.len() * shut.len() > SURVEY_MOST {
            return self.links_by_distance(&digs, want, &shut);
        }
        // Steps are counted as if the vaults stood open: nothing passes
        // through one, so it changes no other distance.
        let mut open = shut.clone();
        for g in &self.f.gates {
            open[self.idx(g.door) as usize] = true;
        }
        let mut from: Vec<Vec<u32>> = places.iter().map(|&p| self.distances(p, &open)).collect();
        // The ways dug so far: where in `places` their far and near ends
        // are, and the steps through.
        let mut dug: Vec<(usize, usize, u32)> = Vec::new();
        for _ in 0..want {
            let n = places.len();
            let mut table = vec![0u32; n * n];
            for i in 0..n {
                for j in 0..n {
                    table[i * n + j] = from[i][places[j] as usize];
                }
            }
            let tour = Tour {
                errands,
                stairs: stairs_at,
                vaults: vaults.clone(),
            };
            let now = tour.walk(&table, n, &dug, None);
            // The likeliest ways: those whose ends are farthest apart on
            // foot for the rock between them, one for each pair of
            // neighbourhoods.
            let mut likely: Vec<(u32, &Dig)> = digs
                .iter()
                .filter(|dig| self.can_dig(dig))
                .map(|dig| {
                    let apart = from
                        .iter()
                        .map(|d| d[dig.a as usize].abs_diff(d[dig.b as usize]))
                        .max()
                        .unwrap_or(0);
                    (apart.saturating_sub(dig.tiles.len() as u32 + 1), dig)
                })
                .filter(|&(saved, _)| saved >= LINK_APART)
                .collect();
            likely.sort_by_key(|&(saved, dig)| (std::cmp::Reverse(saved), dig.a, dig.dir));
            let mut seen: Vec<(u32, u32)> = Vec::new();
            likely.retain(|&(_, dig)| {
                let key = (self.neighbourhood(dig.a), self.neighbourhood(dig.b));
                let new = !seen.contains(&key);
                if new {
                    seen.push(key);
                }
                new
            });
            likely.truncate(LINKS_TRIED as usize);
            let mut best: Option<(u32, &Dig)> = None;
            for &(_, dig) in &likely {
                let (far, near) = self.far_and_near(dig, &from[0]);
                let ends = [far, near]
                    .map(|end| (0..n).map(|i| from[i][end as usize]).collect::<Vec<u32>>());
                let steps = dig.tiles.len() as u32 + 1;
                let with = tour.walk(&table, n, &dug, Some((&ends, steps)));
                if best.is_none_or(|(least, _)| with < least) {
                    best = Some((with, dig));
                }
            }
            let Some((with, dig)) = best else { break };
            if with + LINK_MIN_SAVING > now {
                break;
            }
            let (far, near) = self.far_and_near(dig, &from[0]);
            for end in [far, near] {
                places.push(end);
                from.push(self.distances(end, &open));
            }
            dug.push((
                places.len() - 2,
                places.len() - 1,
                dig.tiles.len() as u32 + 1,
            ));
            self.dig(dig, &shut, &from[0]);
        }
    }

    /// The ends of `dig`, the farther from the entrance first.
    fn far_and_near(&self, dig: &Dig, from_entrance: &[u32]) -> (u32, u32) {
        if from_entrance[dig.b as usize] > from_entrance[dig.a as usize] {
            (dig.b, dig.a)
        } else {
            (dig.a, dig.b)
        }
    }

    /// A number for the part of the floor `t` is in: its room, or for a
    /// tile of a passage the block of tiles it falls in.
    fn neighbourhood(&self, t: u32) -> u32 {
        let room = self.room_of[t as usize];
        if room != NONE {
            return room;
        }
        let (x, y) = self.xy(t);
        (1 << 24) | ((y / 6) << 12) | (x / 6)
    }

    /// The shorter ways round on a floor too big to walk in the mind for
    /// every way that might be dug: again and again the way whose two ends
    /// are farthest apart on foot, with those already dug counted as open,
    /// until none saves [`LINK_MIN_SAVING`] steps between its ends or the
    /// floor has its share.
    fn links_by_distance(&mut self, digs: &[Dig], want: u32, shut: &[bool]) {
        let from_entrance = self.distances(self.idx(self.f.entrance), shut);
        // The same ground with the ways dug so far open.
        let mut pass = shut.to_vec();
        for _ in 0..want {
            let marks = self.landmarks(&pass);
            let saving = |dig: &Dig| {
                let apart = marks
                    .iter()
                    .map(|d| d[dig.a as usize].abs_diff(d[dig.b as usize]))
                    .max()
                    .unwrap_or(0);
                apart.saturating_sub(dig.tiles.len() as u32 + 1)
            };
            let best = digs
                .iter()
                .filter(|dig| self.can_dig(dig))
                .map(|dig| (saving(dig), dig))
                .filter(|&(saved, _)| saved >= LINK_MIN_SAVING)
                // The first of the best, so that the choice is the layout's.
                .max_by_key(|&(saved, dig)| (saved, std::cmp::Reverse(dig.a)));
            let Some((_, dig)) = best else {
                break;
            };
            for &t in &dig.tiles {
                pass[t as usize] = true;
            }
            self.dig(dig, shut, &from_entrance);
        }
    }

    /// Digs `dig` and shuts it. `shut` is the open ground before any way
    /// was dug and `from_entrance` the steps over it from the entrance.
    fn dig(&mut self, dig: &Dig, shut: &[bool], from_entrance: &[u32]) {
        // The line from end to end, the ends included, far end first.
        let mut line: Vec<u32> = Vec::with_capacity(dig.tiles.len() + 2);
        line.push(dig.a);
        line.extend(&dig.tiles);
        line.push(dig.b);
        if from_entrance[dig.b as usize] > from_entrance[dig.a as usize] {
            line.reverse();
        }
        // The door is at the far end, where it is opened from: in the
        // far room's wall, or the side of the far passage.
        let (far, door) = (line[0], line[1]);
        let from = far;
        for &t in &dig.tiles {
            // A room is always entered through a doorway: where the way
            // meets a second room, an open one.
            self.f.tiles[t as usize] = if self.ring[t as usize] {
                Tile::Door
            } else {
                Tile::Floor
            };
        }
        // Shut before its lever is placed, so that the lever keeps clear
        // of it as of any doorway.
        self.f.tiles[door as usize] = Tile::Barred;
        let lever = (self.rng.range(1, 100) <= LINK_GATE_PERCENT)
            .then(|| {
                let reach = self.distances(far, shut);
                self.lever(&reach, 0, LINK_LEVER_REACH, None)
            })
            .flatten();
        match lever {
            Some(lever) => {
                self.f.tiles[door as usize] = Tile::Gate;
                self.f.gates.push(Gate {
                    door: self.xy(door),
                    lever,
                    vault: None,
                });
            }
            None => {
                self.f.barred.push(Barred {
                    door: self.xy(door),
                    from: self.xy(from),
                });
            }
        }
    }

    // ---- levers -------------------------------------------------------------

    /// A place for a lever, picked at random from every wall face that
    /// someone standing `near..=far` steps along `reach` could pull one on:
    /// plain floor nothing else is pulled or opened from and no boss holds,
    /// facing solid rock with no doorway beside it along the wall. With
    /// `before` (steps from somewhere, and a number of them), from those
    /// of them no more than that many steps from there, if there are any.
    fn lever(
        &mut self,
        reach: &[u32],
        near: u32,
        far: u32,
        before: Option<(&[u32], u32)>,
    ) -> Option<Lever> {
        let mut spots = Vec::new();
        let mut on_the_way = Vec::new();
        for t in 0..reach.len() as u32 {
            let steps = reach[t as usize];
            if steps == NONE
                || steps < near
                || steps > far
                || self.tile(t) != Tile::Floor
                || self.xy(t) == self.f.entrance
                || self.stood_on(t)
                || self.f.boss_room.map(|r| r as u32) == Some(self.room_of[t as usize])
            {
                continue;
            }
            for (dir, &face) in DIRS.iter().enumerate() {
                let plain = self.step(t, dir).is_some_and(|wall| {
                    self.tile(wall) == Tile::Wall
                        && [(dir + 1) % 4, (dir + 3) % 4].iter().all(|&along| {
                            self.step(wall, along)
                                .is_none_or(|n| !self.tile(n).is_doorway())
                        })
                });
                if plain {
                    let lever = Lever {
                        at: self.xy(t),
                        face,
                    };
                    spots.push(lever);
                    if before.is_some_and(|(steps, most)| steps[t as usize] <= most) {
                        on_the_way.push(lever);
                    }
                }
            }
        }
        let spots = if on_the_way.is_empty() {
            spots
        } else {
            on_the_way
        };
        (!spots.is_empty()).then(|| spots[self.rng.index(spots.len())])
    }

    // ---- vaults -------------------------------------------------------------

    /// Shuts some of the rooms that have one door and lead nowhere behind a
    /// gate, each with its lever somewhere outside: never the entrance's
    /// room, the stairs', a boss's, a secret one, or one another vault's
    /// lever is in. Before any shorter way round is dug, so that those are
    /// dug for the floor as its vaults leave it.
    pub(crate) fn vaults(&mut self) {
        let most = if self.f.depth >= VAULTS_DEEPER_FROM {
            VAULTS_DEEP
        } else {
            VAULTS_SHALLOW
        };
        let stairs_room = self.room_of[self.idx(self.f.stairs) as usize];
        let mut rooms: Vec<(usize, u32)> = Vec::new();
        for (i, r) in self.f.rooms.iter().enumerate() {
            if r.secret
                || i == self.entrance_room
                || i as u32 == stairs_room
                || Some(i) == self.f.boss_room
            {
                continue;
            }
            let mut ways = Vec::new();
            for y in r.y - 1..=r.y + r.h {
                for x in r.x - 1..=r.x + r.w {
                    let t = self.idx((x, y));
                    if !r.contains(x, y) && self.tile(t) != Tile::Wall {
                        ways.push(t);
                    }
                }
            }
            if let [door] = ways[..]
                && self.tile(door) == Tile::Door
            {
                rooms.push((i, door));
            }
        }
        self.rng.shuffle(&mut rooms);
        let mut made = 0;
        for (room, door) in rooms {
            if made == most {
                break;
            }
            // Asked of each in its turn: the lever of the vault just made
            // may be in here.
            let holds_a_lever =
                |g: &Gate| self.room_of[self.idx(g.lever.at) as usize] == room as u32;
            if self.f.gates.iter().any(holds_a_lever) {
                continue;
            }
            if self.rng.range(1, 100) > VAULT_PERCENT {
                made += 1;
                continue;
            }
            // The tile outside the door, and what can be walked to from it
            // with the door shut.
            let outside = (0..4)
                .filter_map(|d| self.step(door, d))
                .find(|&n| self.open_ground(n) && self.room_of[n as usize] == NONE);
            let Some(outside) = outside else { continue };
            self.f.tiles[door as usize] = Tile::Gate;
            let ground = self.ground();
            let reach = self.distances(outside, &ground);
            // Somewhere the player comes by before they come to the gate,
            // if there is such a place: no farther from the entrance.
            let from_entrance = self.distances(self.idx(self.f.entrance), &ground);
            let before = Some((&from_entrance[..], from_entrance[outside as usize]));
            match self.lever(&reach, VAULT_LEVER_NEAR, VAULT_LEVER_FAR, before) {
                Some(lever) => {
                    self.f.gates.push(Gate {
                        door: self.xy(door),
                        lever,
                        vault: Some(room),
                    });
                    made += 1;
                }
                // Nowhere to put its lever: it stays a room like any other.
                None => self.f.tiles[door as usize] = Tile::Door,
            }
        }
    }

    // ---- dart traps -----------------------------------------------------------

    /// Lays the dart traps, on a floor that has its spawns: see
    /// [`DartTrap`] for where one may go.
    pub(crate) fn traps(&mut self) {
        let rooms = self.f.rooms.iter().filter(|r| !r.secret).count() as u32;
        let mut want =
            (rooms / ROOMS_PER_TRAP + (self.f.depth - 1) / DEPTH_PER_TRAP).min(TRAPS_MOST);
        if self.f.depth == 1 {
            want = want.min(TRAPS_FIRST_FLOOR);
        }
        if want == 0 {
            return;
        }
        let from_entrance = self.distances(self.idx(self.f.entrance), &self.ground());
        let (mut in_rooms, mut in_passages) = (Vec::new(), Vec::new());
        for slit in 0..self.f.tiles.len() as u32 {
            if self.tile(slit) != Tile::Wall {
                continue;
            }
            for dir in 0..4 {
                self.traps_from(slit, dir, &from_entrance, &mut in_rooms, &mut in_passages);
            }
        }
        self.rng.shuffle(&mut in_rooms);
        self.rng.shuffle(&mut in_passages);
        // Turn and turn about, a passage's first, while either has any.
        let mut lists = [in_passages.into_iter(), in_rooms.into_iter()];
        let mut turn = 0;
        let mut spent = [false; 2];
        while (self.f.traps.len() as u32) < want && spent != [true; 2] {
            let which = turn % 2;
            turn += 1;
            let Some(trap) = lists[which].next() else {
                spent[which] = true;
                continue;
            };
            let crowded = self.f.traps.iter().any(|o| {
                o.slit == trap.slit
                    || (o.plate.0.abs_diff(trap.plate.0) < TRAP_SPACING
                        && o.plate.1.abs_diff(trap.plate.1) < TRAP_SPACING)
            });
            if !crowded && !self.behind_a_chest(&trap) {
                self.f.traps.push(trap);
            }
        }
    }

    /// Whether a chest stands between the slit of `trap` and its plate: a
    /// dart stops at one, and none would ever come to the plate.
    fn behind_a_chest(&self, trap: &DartTrap) -> bool {
        let mut at = trap.slit;
        while at != trap.plate {
            at = (
                at.0.wrapping_add_signed(trap.dir.0),
                at.1.wrapping_add_signed(trap.dir.1),
            );
            let spawn = self.f.spawn_at(at.0, at.1);
            if spawn.is_some_and(|s| s.kind.blocks_movement()) {
                return true;
            }
        }
        false
    }

    /// Every trap whose slit is in wall tile `slit` looking along `dir`,
    /// onto `in_rooms` or `in_passages` by where its plate lies.
    fn traps_from(
        &mut self,
        slit: u32,
        dir: usize,
        from_entrance: &[u32],
        in_rooms: &mut Vec<DartTrap>,
        in_passages: &mut Vec<DartTrap>,
    ) {
        let Some(first) = self.step(slit, dir) else {
            return;
        };
        if self.tile(first) != Tile::Floor || !self.open_ground(first) {
            return;
        }
        // A plain stretch of wall: no doorway beside the slit along it, and
        // no lever on its face.
        let sides = [(dir + 1) % 4, (dir + 3) % 4];
        let doorway_beside = sides.iter().any(|&along| {
            self.step(slit, along)
                .is_some_and(|n| self.tile(n).is_doorway())
        });
        let back = DIRS[(dir + 2) % 4];
        let lever_on_it = self
            .f
            .gates
            .iter()
            .any(|g| g.lever.at == self.xy(first) && g.lever.face == back);
        if doorway_beside || lever_on_it {
            return;
        }
        let room = self.room_of[first as usize];
        let keep_out = [
            Some(self.entrance_room),
            self.f.boss_room,
            self.f.sub_boss_room,
        ];
        if room != NONE && keep_out.contains(&Some(room as usize)) {
            return;
        }
        let mut t = first;
        for away in 1..=TRAP_FAR {
            if away > 1 {
                match self.step(t, dir) {
                    Some(n) => t = n,
                    None => return,
                }
            }
            // The line runs over plain floor, all in the one room or all in
            // passages.
            if self.tile(t) != Tile::Floor
                || !self.open_ground(t)
                || self.room_of[t as usize] != room
            {
                return;
            }
            if away < TRAP_NEAR {
                continue;
            }
            let (x, y) = self.xy(t);
            let steps = from_entrance[t as usize];
            let by_stairs = (0..4).any(|d| {
                self.step(t, d)
                    .is_some_and(|n| self.tile(n) == Tile::StairsDown)
            });
            if steps == NONE
                || steps < SAFE_DISTANCE
                || (x, y) == self.f.entrance
                || by_stairs
                || self.f.spawn_at(x, y).is_some()
                || self.stood_on(t)
                || self.beside_a_doorway(t)
            {
                continue;
            }
            let slit_at = self.xy(slit);
            let trap = |against| DartTrap {
                plate: (x, y),
                slit: slit_at,
                dir: DIRS[dir],
                against,
            };
            if room != NONE {
                in_rooms.push(trap((0, 0)));
            } else if self.walled_across(t, dir) {
                // A straight run one tile wide: against one wall or the
                // other.
                let side = sides[self.rng.index(2)];
                in_passages.push(trap(DIRS[side]));
            }
        }
    }
}
