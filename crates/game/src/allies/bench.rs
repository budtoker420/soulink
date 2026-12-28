//! How well those on the player's side fight, measured: how many of their
//! blows land, how many a second, and how long they go without striking.
//!
//! Whole fights are run and watched from outside, by [`Event::AllyBlow`] and
//! where everybody stands, so the same yardstick fits whatever mind an ally
//! has. The player never strikes, and nobody dies.

use engine::glam::Vec2;

use super::test_support::raise;
use crate::{
    bestiary::EnemyKind::{self, *},
    collision,
    combat::{Chest, Combat, Controls, Enemy, Event, Mind},
    decor::{Prop, PropKind},
    grid::AsciiGrid,
    items::WeaponKind,
    player::{RADIUS, RUN_SPEED, WALK_SPEED},
};

const DT: f32 = 1.0 / 60.0;
/// Seconds each fight is watched for.
const LENGTH: f32 = 20.0;
/// How far from the player a foe is still an ally's business. The bench's
/// own, so that it measures the same whatever leash the allies are given.
const NEAR: f32 = 9.0;
/// An ally with a foe that near who goes longer than this between blows is
/// stuck or idle, all that while.
const DRY: f32 = 3.0;
/// Health that no fight here gets through; everybody's is made good at every
/// tick all the same.
const PLENTY: f32 = 1.0e6;

/// The least that may land in the short bench, of all blows and a second. The
/// allies of version 0.8.0 reach 0.866 and 0.606 there, and no better; to be
/// raised as they learn.
const LEAST_SHARE: f32 = 0.86;
const LEAST_RATE: f32 = 0.6;

const OPEN: &[&str] = &[
    "################",
    "#..............#",
    "#..............#",
    "#..............#",
    "#..............#",
    "#..............#",
    "#..............#",
    "################",
];
/// The same with a block of wall in the middle to go round.
const BLOCK: &[&str] = &[
    "################",
    "#..............#",
    "#..............#",
    "#....######....#",
    "#....######....#",
    "#..............#",
    "#..............#",
    "################",
];
/// Once round either room.
const ROUND: &[(f32, f32)] = &[(2.5, 1.9), (13.5, 1.9), (13.5, 6.1), (2.5, 6.1)];

struct Scene {
    name: &'static str,
    room: &'static [&'static str],
    /// Where the player goes, round and round; one spot to stand on.
    path: &'static [(f32, f32)],
    speed: f32,
    allies: [(f32, f32); 3],
    foes: [(f32, f32); 4],
    /// The foes have eyes for the player alone, and so are on the move for as
    /// long as the player is; else they turn on an ally that is nearer.
    after_the_player: bool,
    /// A chest in the middle of this tile, in every other fight with a barrel
    /// on either side of it.
    chest: Option<(i32, i32)>,
}

const STANDING: Scene = Scene {
    name: "Player standing",
    room: OPEN,
    path: &[(4.5, 4.0)],
    speed: 0.0,
    allies: [(4.5, 5.2), (3.4, 4.6), (3.4, 3.2)],
    foes: [(10.0, 4.0), (10.5, 2.5), (10.5, 5.5), (12.0, 4.0)],
    after_the_player: false,
    chest: None,
};
const WALKING: Scene = Scene {
    name: "Player walking round the room",
    path: ROUND,
    speed: WALK_SPEED,
    allies: [(2.0, 2.8), (1.8, 3.6), (2.6, 3.6)],
    foes: [(2.5, 6.0), (4.0, 6.0), (5.5, 6.0), (7.0, 6.0)],
    ..STANDING
};
const CHASED: Scene = Scene {
    name: "Player walking, foes after nobody else",
    after_the_player: true,
    ..WALKING
};
const RUNNING: Scene = Scene {
    name: "Player running, foes after nobody else",
    speed: RUN_SPEED,
    ..CHASED
};
const CHEST: Scene = Scene {
    name: "A chest between ally and foe",
    path: &[(8.5, 6.1)],
    allies: [(7.2, 2.5), (6.4, 2.0), (6.4, 3.0)],
    foes: [(10.6, 2.5), (11.4, 2.0), (11.4, 3.0), (12.0, 2.5)],
    chest: Some((8, 2)),
    ..STANDING
};
const CORNER: Scene = Scene {
    name: "Round a corner, player standing",
    room: BLOCK,
    path: &[(4.4, 1.8)],
    allies: [(4.4, 5.6), (3.4, 5.6), (2.4, 5.6)],
    foes: [(9.5, 1.6), (10.5, 1.6), (11.5, 1.6), (12.5, 1.6)],
    ..STANDING
};
const CORNERS: Scene = Scene {
    name: "Round corners, player walking",
    room: BLOCK,
    ..WALKING
};

/// Who fights for the player.
#[derive(Clone, Copy)]
enum Who {
    Raised(EnemyKind),
    Deckhand,
}

impl Who {
    fn name(self) -> &'static str {
        match self {
            Who::Raised(kind) => kind.def().name,
            Who::Deckhand => "Deckhand",
        }
    }
}

/// Whom they fight: a kind, and what it carries.
type Foe = (EnemyKind, Option<WeaponKind>);

const ARCHER: Foe = (Skeleton, Some(WeaponKind::Bow));

/// Ordinary kinds, the last two slow and heavy: a Brute never gets up.
const RAISED: [&[Who]; 5] = [
    &[Who::Raised(Skeleton)],
    &[Who::Raised(Rat)],
    &[Who::Raised(Ghoul)],
    &[Who::Raised(Wight)],
    &[Who::Raised(Gaoler)],
];
/// Two that walk up and fight, one that pounces, one that skirmishes, and two
/// that shoot and back away.
const FOES: [&[Foe]; 6] = [
    &[(Skeleton, None)],
    &[(Rat, None)],
    &[(Ghoul, None)],
    &[(Spider, None)],
    &[(Imp, None)],
    &[ARCHER],
];
const THREES: [&[Who]; 3] = [
    &[Who::Raised(Skeleton), Who::Raised(Rat), Who::Raised(Ghoul)],
    &[
        Who::Raised(Skeleton),
        Who::Raised(Skeleton),
        Who::Raised(Gaoler),
    ],
    &[Who::Raised(Ghoul), Who::Raised(Wight), Who::Raised(Rat)],
];
const CROWDS: [&[Foe]; 3] = [
    &[(Skeleton, None), (Rat, None), (Spider, None), ARCHER],
    &[(Ghoul, None), (Skeleton, None), (Imp, None), (Rat, None)],
    &[(Spider, None), (Spider, None), ARCHER, (Gaoler, None)],
];

/// What became of some allies' fights.
#[derive(Clone, Copy, Default)]
struct Tally {
    allies: u32,
    blows: u32,
    landed: u32,
    seconds: f32,
    /// Seconds with a foe [`NEAR`], and those of them in a [`DRY`] spell.
    fighting: f32,
    dry: f32,
    /// Seconds to each one's first landed blow, the whole fight for one that
    /// never landed any, and how many never did.
    first: f32,
    never: u32,
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.allies += o.allies;
        self.blows += o.blows;
        self.landed += o.landed;
        self.seconds += o.seconds;
        self.fighting += o.fighting;
        self.dry += o.dry;
        self.first += o.first;
        self.never += o.never;
    }

    fn share(&self) -> f32 {
        self.landed as f32 / self.blows.max(1) as f32
    }

    fn rate(&self) -> f32 {
        self.landed as f32 / self.seconds.max(DT)
    }

    fn print(&self, name: &str) {
        println!(
            "  {name:<38}{:>7}{:>9.1}%{:>12.3}{:>9.1}%{:>9.1}{:>5}/{}",
            self.blows,
            100.0 * self.share(),
            self.rate(),
            100.0 * self.dry / self.fighting.max(DT),
            self.first / self.allies.max(1) as f32,
            self.never,
            self.allies,
        );
    }
}

/// `scene` fought by `who` against `foes`, everybody starting a little
/// elsewhere for every `take`: how each ally did.
fn fight(scene: &Scene, who: &[Who], foes: &[Foe], take: usize) -> Vec<Tally> {
    let grid = AsciiGrid::new(scene.room);
    let at = |(x, y): (f32, f32), i: usize| {
        let off = if take == 0 { 0.05 } else { 0.3 };
        Vec2::new(x, y) + Vec2::from_angle((take * 5 + i) as f32 * 2.4) * off
    };
    let mut me = Vec2::from(scene.path[0]);
    let mut c = Combat::new();
    c.fighter.max_health = PLENTY;
    if let Some((x, y)) = scene.chest {
        c.chests.push(Chest::new((x, y), 0));
        if take % 2 == 1 {
            for y in [y - 1, y + 1] {
                let beside = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                c.props.push(Prop::new(PropKind::Barrel, beside));
            }
        }
    }
    let mut events = Vec::new();
    for (i, &w) in who.iter().enumerate() {
        let start = at(scene.allies[i], i);
        match w {
            Who::Raised(kind) => raise(&mut c, kind, start, PLENTY),
            Who::Deckhand => {
                c.fighter.captain = Some(1);
                for _ in 0..90 {
                    let still = Controls::default();
                    c.tick(&grid, &mut me, Vec2::X, still, DT, &mut events);
                }
            }
        }
        let body = &mut c.crew.allies[i].body;
        body.pos = start;
        body.stats.max_health = PLENTY;
    }
    for (i, &(kind, weapon)) in foes.iter().enumerate() {
        let mut e = Enemy::new(kind, false, 1, at(scene.foes[i], i + who.len()));
        if let Some(w) = weapon {
            e = e.wielding(w);
        }
        e.stats.max_health = PLENTY;
        if scene.after_the_player {
            e.stats.notice = 0.0;
        }
        e.mind = Mind::Chasing;
        e.loot_seed = (take * 389 + i * 149 + 100) as u64;
        c.enemies.push(e);
    }

    let mut tallies = vec![
        Tally {
            allies: 1,
            never: 1,
            first: LENGTH,
            seconds: LENGTH,
            ..Tally::default()
        };
        who.len()
    ];
    let mut spells = vec![0.0; who.len()];
    let mut next = 0;
    for tick in 1..=(LENGTH / DT).round() as u32 {
        c.fighter.health = PLENTY;
        let bodies = c.crew.allies.iter_mut().map(|a| &mut a.body);
        for body in bodies.chain(&mut c.enemies) {
            body.health = PLENTY;
        }
        let mut way = c.enemies[0].pos - me;
        if scene.path.len() > 1 {
            if me.distance(scene.path[next].into()) < 0.3 {
                next = (next + 1) % scene.path.len();
            }
            way = Vec2::from(scene.path[next]) - me;
            let step = way.normalize_or_zero() * scene.speed * DT;
            me = collision::move_circle(&grid, me, step, RADIUS);
        }
        events.clear();
        c.tick(&grid, &mut me, way, Controls::default(), DT, &mut events);

        let allies = &c.crew.allies;
        assert_eq!(allies.len(), who.len());
        let mut struck = vec![false; who.len()];
        for event in &events {
            let &Event::AllyBlow { kind, pos, landed } = event else {
                continue;
            };
            let far = |i: usize| allies[i].body.pos.distance(pos);
            let by = (0..who.len())
                .filter(|&i| allies[i].body.kind == kind)
                .min_by(|&a, &b| far(a).total_cmp(&far(b)))
                .expect("a blow is somebody's");
            let t = &mut tallies[by];
            struck[by] = true;
            t.blows += 1;
            t.landed += u32::from(landed);
            if landed && t.never == 1 {
                t.never = 0;
                t.first = tick as f32 * DT;
            }
        }
        for (i, t) in tallies.iter_mut().enumerate() {
            // A deckhand rightly leaves alone what has noticed nobody.
            let busy = c.enemies.iter().any(|e| {
                e.pos.distance(me) <= NEAR
                    && (e.mind != Mind::Idle || matches!(who[i], Who::Raised(_)))
            });
            if busy {
                t.fighting += DT;
                spells[i] += DT;
            }
            if !busy || struck[i] || tick as f32 * DT >= LENGTH - 0.5 * DT {
                let spell = std::mem::take(&mut spells[i]);
                if spell > DRY {
                    t.dry += spell;
                }
            }
        }
    }
    tallies
}

/// Every one of `parties` against every one of `foes` in `scene`, `takes`
/// times over: what each kind of ally did, what was done against each lot of
/// foes, and all of it together.
fn measure(
    scene: &Scene,
    parties: &[&[Who]],
    foes: &[&[Foe]],
    takes: usize,
) -> (Vec<(String, Tally)>, Tally) {
    let mut rows: Vec<(String, Tally)> = Vec::new();
    let mut total = Tally::default();
    let mut count = |name: String, t: &Tally| match rows.iter_mut().find(|r| r.0 == name) {
        Some(row) => row.1.add(t),
        None => rows.push((name, *t)),
    };
    for party in parties {
        for lot in foes {
            let names: Vec<_> = lot
                .iter()
                .map(|&(kind, w)| match w {
                    Some(_) => "Archer",
                    None => kind.def().name,
                })
                .collect();
            for take in 0..takes {
                for (w, t) in party.iter().zip(fight(scene, party, lot, take)) {
                    count(w.name().into(), &t);
                    count(format!("against {}", names.join(", ")), &t);
                    total.add(&t);
                }
            }
        }
    }
    rows.sort_by_key(|r| r.0.starts_with("against"));
    (rows, total)
}

#[test]
#[ignore = "prints how well the allies fight; run it by name with --ignored --nocapture"]
fn how_well_the_allies_fight() {
    const TAKES: usize = 4;
    let mate: &[&[Who]] = &[&[Who::Deckhand]];
    let mut all = Tally::default();
    for (scene, parties, foes) in [
        (&STANDING, &RAISED[..], &FOES[..]),
        (&WALKING, &RAISED, &FOES),
        (&CHASED, &RAISED, &FOES),
        (&RUNNING, &RAISED, &FOES),
        (&STANDING, &THREES, &CROWDS),
        (&WALKING, &THREES, &CROWDS),
        (&CHEST, &RAISED, &FOES),
        (&CORNER, &RAISED, &FOES),
        (&CORNERS, &RAISED, &FOES),
        (&STANDING, mate, &FOES),
        (&CHASED, mate, &FOES),
        (&RUNNING, mate, &FOES),
    ] {
        let (rows, total) = measure(scene, parties, foes, TAKES);
        println!(
            "\n{}, {} against {}\n  {:<38}{:>7}{:>10}{:>12}{:>10}{:>9}{:>7}",
            scene.name,
            parties[0].len(),
            foes[0].len(),
            "",
            "blows",
            "landed",
            "landed/s",
            "dry >3s",
            "first s",
            "never",
        );
        for (name, t) in &rows {
            t.print(name);
        }
        total.print("TOTAL");
        all.add(&total);
    }
    println!();
    all.print("EVERYTHING");
}

#[test]
fn allies_land_as_many_of_their_blows_as_they_did() {
    let mut all = Tally::default();
    for (scene, parties, foes) in [
        (&STANDING, &RAISED[..3], &FOES[2..]),
        (&CHASED, &RAISED[..3], &FOES[2..]),
        (&STANDING, &THREES[..1], &CROWDS[..2]),
        (&CHEST, &RAISED[..1], &FOES[..1]),
    ] {
        all.add(&measure(scene, parties, foes, 1).1);
    }
    let (share, rate) = (all.share(), all.rate());
    assert!(
        share >= LEAST_SHARE && rate >= LEAST_RATE,
        "{share} of their blows landed, {rate} a second"
    );
}
