//! What each enchant and modifier is worth in a fight, and what a random kit
//! deals and withstands, measured (spec 4.5, docs/DESIGN.md section 5).
//!
//! It fights as `what_the_rules_are_worth_table` (shop.rs) does, but wears
//! what it measures, drinks when it is low in place of dying, walks no faster
//! than a player, and can hunt packs that have not noticed it. Every table is
//! tab-separated, for a spreadsheet or a script. `FIGHTS` sets how many fights
//! go into each figure, and `WITHOUT` names enchants, by commas, that the random
//! kits are to be fought without.

use std::{
    cell::RefCell,
    sync::atomic::{AtomicUsize, Ordering},
};

use engine::glam::Vec2;

use crate::{
    classes::Wearer,
    collision,
    combat::{
        Attack, BLOCK_COST, Combat, Controls, DODGE_COST, Enemy, EnemyKind, Event, Fighter,
        LIGHT_COST, Mind, Swing, enemy_stats,
        rules::{Twist, UNBOWED_COST},
        turned,
    },
    enchants::{Enchant, Enchantment},
    grid::AsciiGrid,
    items::{
        AttackKind, Attribute, Attributes, Character, Class, Consumable, ItemIds, ItemKind,
        PerkState, Place, Rarity, Slot,
    },
    loot::{Smith, class_backs, class_off_hand},
    modifiers::{Modification, Modifier, balance},
    player,
    poison::OILED_HITS,
    potions::{self, Effects},
    relics::Relic,
    rng::Rng,
    run::Run,
    shop::in_the_world::matched,
    skills::{SLOTS, Skill},
    training::{self, PICK_LEVELS},
    traits::Trait,
    world::World,
};

const DT: f32 = 1.0 / 60.0;
const SECONDS: f32 = 60.0;
const DEPTH: u32 = 12;
/// How many different kept-up characters the fights share between them.
const KITS: u64 = 24;
/// The share of health at which a potion is drunk.
const LOW: f32 = 0.35;

fn fights() -> usize {
    let asked = std::env::var("FIGHTS").ok().and_then(|n| n.parse().ok());
    asked.unwrap_or(24)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Scene {
    /// Four at a time that have all noticed the player, for the whole minute.
    Siege,
    /// Packs of three that have not, 12 tiles off, one after another.
    Hunt,
    /// As [`Scene::Siege`], two at a time and every one an elite.
    Elites,
    /// One Brute that outlasts the minute.
    Boss,
}

/// What came of one fight, a minute each but for the shares.
const N: usize = 19;
const NAMES: [&str; N] = [
    "dealt/s",
    "lost",
    "potions",
    "deaths",
    "kills",
    "procs",
    "hit",
    "blocked",
    "parried",
    "dodged",
    "broken",
    "health%",
    "reeling%",
    "dry%",
    "finishers",
    "heavies",
    "skills",
    "warded%",
    "chilled%",
];
type Tally = [f32; N];
const DEALT: usize = 0;
const LOST: usize = 1;
const POTIONS: usize = 2;
const PROCS: usize = 5;

fn potion(depth: u32) -> Consumable {
    let (mut rng, mut ids) = (Rng::new(1), ItemIds::new());
    let item = Smith::new(&mut rng, &mut ids, Class::Barbarian, depth).health_potion();
    match item.kind {
        ItemKind::Consumable(potion) => potion,
        _ => unreachable!(),
    }
}

/// The share more that what `ch` wears has a potion restore.
fn mending(ch: &Character) -> f32 {
    crate::traits::boons(ch).potions - 1.0
}

/// `ch` as the fight sees them. A world lays out a whole floor as it is made,
/// so each thread keeps one a class.
fn fighter(ch: &Character) -> Fighter {
    thread_local! {
        static WORLDS: RefCell<Vec<(World, Fighter)>> = const { RefCell::new(Vec::new()) };
    }
    WORLDS.with_borrow_mut(|worlds| {
        let at = worlds
            .iter()
            .position(|(w, _)| w.character.class == ch.class);
        let at = at.unwrap_or_else(|| {
            let world = World::with_class(Run::new(1), ch.class);
            let fresh = world.combat.fighter.clone();
            worlds.push((world, fresh));
            worlds.len() - 1
        });
        let (world, fresh) = &mut worlds[at];
        world.character = ch.clone();
        world.combat.fighter = fresh.clone();
        world.apply_gear();
        world.combat.fighter.toll = crate::purse::toll(ch);
        world.combat.fighter.clone()
    })
}

/// A minute of `ch` against `scene` on the floor at `depth`, by someone who
/// swings when they can, every fourth swing a heavy, meets half the blows they
/// see coming with a dodge, a fifth with the guard and a tenth with a parry
/// (whoever shoots or casts has no guard, and takes those), uses both skills
/// whenever there is a use for them and drinks at [`LOW`] health.
fn fight(ch: &Character, scene: Scene, told: Option<Enchant>, seed: u64, depth: u32) -> Tally {
    fight_oiled(ch, scene, told, seed, depth, 0)
}

/// [`fight`] with `oils` flasks of Barbed Oil, each run along the weapon as
/// the last is spent.
fn fight_oiled(
    ch: &Character,
    scene: Scene,
    told: Option<Enchant>,
    seed: u64,
    depth: u32,
    mut oils: u32,
) -> Tally {
    let side = if scene == Scene::Hunt { 36 } else { 17 };
    let wall = "#".repeat(side);
    let floor = format!("#{}#", ".".repeat(side - 2));
    let mut rows = vec![floor.as_str(); side];
    (rows[0], rows[side - 1]) = (&wall, &wall);
    let grid = AsciiGrid::new(&rows);
    let inside = |p: Vec2| p.clamp(Vec2::splat(1.6), Vec2::splat(side as f32 - 1.6));

    let mut c = Combat::new();
    c.fighter = fighter(ch);
    c.fighter.captain = crate::traits::has_deckhand(ch).then_some(depth);
    c.fighter.rise();
    let agility = crate::derived::movement(ch);
    let mending = mending(ch);
    let drink = potion(depth);

    let mut rng = Rng::new(seed ^ 0x5eed);
    let mut pos = Vec2::splat(side as f32 / 2.0);
    let (mut out, mut events) = ([0.0; N], Vec::new());
    let (mut swings, mut held, mut answers, mut lull) =
        (0u32, 0.0, Vec::<(u64, f32)>::new(), 0.0f32);
    let ticks = (SECONDS / DT) as u32;
    let mut living_ticks = 0.0f32;
    let mut breath = false;
    for tick in 0..ticks {
        if c.fighter.oiled == 0 && oils > 0 {
            (c.fighter.oiled, oils) = (OILED_HITS, oils - 1);
        }
        let alive = c.enemies.iter().filter(|e| e.is_alive()).count();
        let (most, elites) = match scene {
            Scene::Elites => (2, 1.0),
            Scene::Boss => (1, 0.0),
            Scene::Hunt => (3, 0.1),
            Scene::Siege => (4, 0.1),
        };
        lull = if alive == 0 { lull + DT } else { 0.0 };
        let wanted = match scene {
            Scene::Hunt if alive > 0 || lull < 1.0 && tick > 0 => alive,
            _ => most,
        };
        if wanted > alive {
            // Turned back towards the middle, so that a pack is never put
            // down nearer than it should be.
            let middle = Vec2::splat(side as f32 / 2.0);
            let way = if scene == Scene::Hunt && pos.distance(middle) > 4.0 {
                (middle - pos).normalize()
            } else {
                Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU))
            };
            for i in alive..wanted {
                let kind = *rng.pick(&[
                    EnemyKind::Skeleton,
                    EnemyKind::Ghoul,
                    EnemyKind::Skeleton,
                    EnemyKind::Wight,
                ]);
                let at = match scene {
                    Scene::Hunt => pos + way * 12.0 + Vec2::from_angle(i as f32 * 1.57) * 1.2,
                    _ => pos + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * 5.0,
                };
                let kind = if scene == Scene::Boss {
                    EnemyKind::Brute
                } else {
                    kind
                };
                let mut e = Enemy::new(kind, rng.chance(elites), depth, inside(at));
                if scene == Scene::Boss {
                    e.stats.max_health *= 100.0;
                    e.health = e.stats.max_health;
                }
                e.loot_seed = rng.next_u64();
                if scene != Scene::Hunt {
                    e.mind = Mind::Chasing;
                }
                c.enemies.push(e);
            }
        }
        let living = c.enemies.iter().filter(|e| e.is_alive());
        let near = living
            .min_by(|a, b| {
                a.pos
                    .distance_squared(pos)
                    .total_cmp(&b.pos.distance_squared(pos))
            })
            .map(|e| (e.pos, e.stats.radius));
        let (at, radius) = near.unwrap_or((pos + Vec2::NEG_Y * 30.0, 0.0));
        let toward = (at - pos).normalize_or(Vec2::NEG_Y);
        let far = at.distance(pos) - radius;
        // What is done about each blow is settled as the enemy begins it: half
        // are dodged, a tenth parried, a fifth blocked and the rest let land.
        let begun = |id: u64| {
            c.enemies.iter().any(|e| {
                e.loot_seed == id && e.is_alive() && matches!(e.mind, Mind::WindingUp { .. })
            })
        };
        answers.retain(|&(id, _)| begun(id));
        let mut due: Option<(f32, f32, Vec2, f32)> = None;
        for e in c.enemies.iter().filter(|e| e.is_alive()) {
            let Mind::WindingUp { t } = e.mind else {
                continue;
            };
            let known = answers.iter().find(|a| a.0 == e.loot_seed);
            let answer = known.map(|a| a.1).unwrap_or_else(|| {
                let answer = rng.unit();
                answers.push((e.loot_seed, answer));
                answer
            });
            let left = e.stats.windup - t;
            let near = e.pos.distance(pos) < 2.5;
            if near && answer < 0.8 && due.is_none_or(|d| left < d.0) {
                due = Some((left, answer, e.pos - pos, e.stats.damage));
            }
        }
        let melee = c.fighter.weapon.attack == Attack::Melee;
        let guards = c.fighter.can_guard();
        // What the guard would have parried, hands that raise none parry with
        // a dodge.
        let dodged = if melee && !guards { 0.6 } else { 0.5 };
        let ready = c.fighter.swing == Swing::Ready;
        let reach = if melee {
            c.fighter.weapon.reach
        } else {
            c.fighter.weapon.shot_range
        };
        // Nobody who means to answer a blow begins one of their own just before
        // it comes. Whoever cannot guard has only the dodge, and nobody puts up
        // a guard that would only break.
        let blow = due.map_or(0.0, |d| d.3);
        let cost = if c.fighter.has(Twist::Unbowed) {
            (BLOCK_COST * blow).min(UNBOWED_COST * c.fighter.max_stamina)
        } else {
            BLOCK_COST * blow
        };
        let holds = c.fighter.stamina >= cost;
        let due = due.filter(|d| d.1 < dodged || guards && (d.1 < 0.6 || holds));
        let begins = 0.3;
        let free = due.is_none_or(|d| d.0 > begins);
        // Whoever is careful keeps a dodge in hand and stops for breath.
        let left = c.fighter.stamina;
        breath = scene != Scene::Siege
            && c.fighter.weapon.attack != Attack::Magic
            && (left < DODGE_COST + LIGHT_COST || breath && left < 1.5 * DODGE_COST);
        let mut controls = Controls::tap(ready && held == 0.0 && free && !breath && far < reach);
        out[13] += f32::from(ready && !melee && c.fighter.mana < c.fighter.weapon.mana_cost);
        // Every fourth swing is a heavy, held well into its charge.
        swings += u32::from(controls.attack_pressed);
        if melee && (held > 0.0 || controls.attack_pressed && swings % 4 == 0) {
            held += DT;
            controls.attack_held = held < 0.6;
            if !controls.attack_held {
                held = 0.0;
            }
        }
        let mut facing = toward;
        match due {
            Some((left, answer, ..)) if answer < dodged && left < 0.12 => {
                controls = Controls {
                    dodge: true,
                    move_dir: toward.perp(),
                    ..Controls::default()
                };
                held = 0.0;
            }
            // A guard up early blocks, and one up late parries.
            Some((left, answer, from, _))
                if answer >= 0.6 && left < 0.4 || answer >= 0.5 && left < 0.12 =>
            {
                controls = Controls {
                    guard: true,
                    ..Controls::default()
                };
                facing = from;
                held = 0.0;
            }
            _ if tick % 7 == 0 && free => {
                let slot = (tick as usize / 7) % SLOTS;
                let usable = c.fighter.skills[slot].is_some_and(|skill| {
                    let flies = matches!(
                        skill,
                        Skill::Volley | Skill::PiercingShot | Skill::DeathMark
                    );
                    c.fighter.cooldowns[slot] <= 0.0
                        && far < if flies { reach } else { 3.0 }
                        && !c.lacking(&grid, skill, pos, toward)
                });
                controls.skill = usable.then_some(slot);
            }
            _ => {}
        }
        // Steel closes in, and everyone else goes no nearer than they must.
        let stop = if melee { 0.7 } else { reach - 0.3 };
        if near.is_some() && far > stop && controls.move_dir == Vec2::ZERO && !controls.guard {
            controls.move_dir = toward;
            controls.sprint = far > 3.0
                && c.fighter.can_sprint()
                && c.fighter.stamina > 0.5 * c.fighter.max_stamina;
            let pace = if controls.sprint {
                player::RUN_SPEED
            } else {
                player::WALK_SPEED
            };
            let step = toward * pace * agility * c.fighter.move_scale() * DT;
            pos = collision::move_circle(&grid, pos, step, player::RADIUS);
        }
        let before: Vec<(u64, f32)> = c
            .enemies
            .iter()
            .map(|e| (e.loot_seed, e.health.max(0.0)))
            .collect();
        let health = c.fighter.health;
        c.tick(&grid, &mut pos, facing, controls, DT, &mut events);
        for e in events.drain(..) {
            let at = match e {
                Event::EnemyDied { .. } => 4,
                Event::Proc { enchant } if Some(enchant) == told => PROCS,
                Event::PlayerHit { .. } => 6,
                Event::Blocked { .. } => 7,
                Event::Parried => 8,
                Event::Evaded => 9,
                Event::GuardBroken => 10,
                Event::Finisher => 14,
                Event::HeavySwing { .. } => 15,
                Event::SkillStarted { .. } => 16,
                _ => continue,
            };
            out[at] += 1.0;
        }
        // By name and not by place: the tick clears the dead away.
        for (id, was) in before {
            let now = c.enemies.iter().find(|e| e.loot_seed == id);
            let now = now.map_or(0.0, |e| e.health.max(0.0));
            out[DEALT] += (was - now).max(0.0) / SECONDS;
        }
        let f = &mut c.fighter;
        // Healing counts for as much as not being hurt.
        out[17] += f32::from(f.knack.ward > 0.0);
        out[LOST] += (health - f.health.max(0.0)) / f.max_health;
        out[11] += 100.0 * f.health.max(0.0) / f.max_health / ticks as f32;
        for e in c.enemies.iter().filter(|e| e.is_alive()) {
            living_ticks += 1.0;
            out[12] += f32::from(e.is_staggered());
            out[18] += f32::from(e.chilled > 0.0);
        }
        if f.is_dead() {
            out[3] += 1.0;
            f.rise();
        } else if f.health < LOW * f.max_health {
            out[POTIONS] += 1.0;
            let braced = potions::braces(drink, f) && told == Some(Enchant::Bracing);
            out[PROCS] += f32::from(braced);
            potions::drink(drink, "", mending, f, &mut Effects::default()).expect("a drink");
        }
    }
    out[12] *= 100.0 / living_ticks.max(1.0);
    out[18] *= 100.0 / living_ticks.max(1.0);
    out[13] *= 100.0 / ticks as f32;
    out[17] *= 100.0 / ticks as f32;
    out
}

/// A line on a piece of gear.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Line {
    E(Enchant),
    M(Modifier),
}
use Line::{E, M};

/// What counts with nothing in the hand alone, and is measured so.
const BARE_HANDS: Line = M(Modifier::BareHands);
/// What cashes a state in, and a line that makes it.
const BESIDE: &[(Line, Line)] = &[
    (E(Enchant::Defiant), E(Enchant::Bracing)),
    (E(Enchant::Brittle), E(Enchant::Rimed)),
    (E(Enchant::Contagion), E(Enchant::Rending)),
    (M(Modifier::Poison), E(Enchant::Rending)),
];

impl Line {
    fn all() -> impl Iterator<Item = Line> {
        let enchants = Enchant::ALL.into_iter().map(E);
        enchants.chain(Modifier::ALL.into_iter().map(M))
    }

    fn name(self) -> &'static str {
        match self {
            E(e) => e.name(),
            M(m) => m.def().name,
        }
    }

    fn power(self, rarity: Rarity, t: f32) -> u32 {
        match self {
            E(e) => e.power(rarity, t),
            M(m) => m.power(rarity, DEPTH, t),
        }
    }

    /// How many pieces `who` wears at once that may carry it, with none
    /// where nobody of theirs could ever use it.
    fn slots(self, who: Wearer) -> u32 {
        let weapon = matched::wields(who)[0];
        let mut kinds = vec![ItemKind::Weapon {
            kind: weapon,
            min_damage: 1,
            max_damage: 2,
        }];
        if let Some(kind) = class_off_hand(who.kin()).filter(|_| !weapon.two_handed()) {
            kinds.push(ItemKind::OffHand { kind, armour: 0 });
        }
        kinds.extend(Slot::ARMOUR.map(|slot| ItemKind::Armour { slot, armour: 1 }));
        kinds.extend([
            ItemKind::Amulet,
            ItemKind::Ring,
            ItemKind::Ring,
            ItemKind::Trinket,
        ]);
        let fits = |kind: &ItemKind| match self {
            E(e) => e.fits(kind) && e.works_for(who),
            M(m) => m.fits(kind) && m.works_for(who),
        };
        let back = class_backs(who.kin())
            .iter()
            .any(|&kind| fits(&ItemKind::Back { kind, armour: 0 }));
        kinds.iter().filter(|k| fits(k)).count() as u32 + u32::from(back)
    }

    fn cap(self) -> u32 {
        match self {
            E(e) => e.cap(),
            M(m) => m.def().cap,
        }
    }

    /// The most `who` can wear of it: the best roll on every piece, to the cap.
    fn reach(self, who: Wearer) -> u32 {
        (self.slots(who) * self.power(Rarity::Legendary, 1.0)).min(self.cap())
    }
}

/// Someone measured.
#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    who: Wearer,
    run_trait: Option<Trait>,
}

fn cases() -> Vec<Case> {
    let of = |name, class, run_trait| Case {
        name,
        who: Wearer::picked(class, run_trait, None),
        run_trait,
    };
    let names = Class::ALL.map(|class| of(class.name(), class, None));
    let mut all = names.to_vec();
    // The two whose traits decide whether a line can do anything.
    all.push(of("Captain", Class::Swashbuckler, Some(Trait::Captain)));
    all.push(of("Ironfist", Class::Monk, Some(Trait::Ironfist)));
    all
}

/// Which perks are trained: the passives and skills of the first nine levels,
/// and of each pick none, the first or the second.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Build {
    Plain,
    Firsts,
    Seconds,
    One(&'static str),
}

/// `case` kept up to [`DEPTH`] on `seed`, with no enchant nor modifier on
/// anything they wear.
fn character(case: Case, seed: u64) -> Character {
    let weapon = matched::wields(case.who)[0];
    let mut ch = matched::kept_up_with(case.who, weapon, seed, DEPTH);
    ch.run_trait = case.run_trait;
    ch.level = ch.level.max(PICK_LEVELS[3]);
    training::refresh(&mut ch);
    for slot in Slot::ALL {
        if let Ok(mut item) = ch.inventory.take(Place::Equipped(slot)) {
            item.enchants.clear();
            item.modifiers.clear();
            if !(slot == Slot::MainHand && crate::traits::weaponless(&ch)) {
                assert!(ch.inventory.restore(Place::Equipped(slot), item));
            }
        }
    }
    ch
}

fn trained(mut ch: Character, build: Build) -> Character {
    for i in 0..ch.perks.len() {
        let def = training::def_of(&ch, i).unwrap();
        let second = training::rival(ch.class, i).is_some_and(|r| r < i);
        let known = def.level < PICK_LEVELS[0]
            || match build {
                Build::Plain => false,
                Build::Firsts => !second,
                Build::Seconds => second,
                Build::One(key) => def.key == key,
            };
        ch.perks[i].state = if known {
            PerkState::Trained
        } else {
            PerkState::Trainable
        };
    }
    ch
}

/// `ch` wearing `lines` on their chest and nothing else that answers. For
/// bare hands to count, `bare` takes the weapon out of them.
fn wearing(mut ch: Character, lines: &[(Line, u32)], bare: bool) -> Character {
    if bare {
        let _ = ch.inventory.take(Place::Equipped(Slot::MainHand));
    }
    let chest = Place::Equipped(Slot::Chest);
    let mut item = ch.inventory.take(chest).expect("a chest piece");
    for &(line, power) in lines {
        match line {
            M(Modifier::AllAttributes) => {
                let mut more = Attributes::ZERO;
                for a in Attribute::ALL {
                    more.set(a, power as i32);
                }
                item.bonuses = item.bonuses.plus(more);
            }
            E(kind) => item.enchants.push(Enchantment { kind, power }),
            M(kind) => item.modifiers.push(Modification { kind, power }),
        }
    }
    assert!(ch.inventory.restore(chest, item));
    ch
}

/// Something to measure: whose kits, how trained, wearing what, where.
#[derive(Clone)]
struct Job {
    case: usize,
    build: Build,
    scene: Scene,
    lines: Vec<(Line, u32)>,
    bare: bool,
}

/// `f` of each of `0..n`, over every core.
fn spread<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut all: Vec<(usize, T)> = std::thread::scope(|s| {
        let work = || {
            let mut done = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    return done;
                }
                done.push((i, f(i)));
            }
        };
        let threads: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, t)| t).collect()
}

fn kits(cases: &[Case]) -> Vec<Vec<Character>> {
    let all = spread(cases.len() * KITS as usize, |i| {
        character(cases[i / KITS as usize], 1 + i as u64 % KITS)
    });
    all.chunks(KITS as usize).map(<[_]>::to_vec).collect()
}

fn run(kits: &[Vec<Character>], jobs: &[Job]) -> Vec<Vec<Tally>> {
    let n = fights();
    let all = spread(jobs.len() * n, |i| {
        let (job, seed) = (&jobs[i / n], i % n);
        let kit = kits[job.case][seed % KITS as usize].clone();
        let ch = wearing(trained(kit, job.build), &job.lines, job.bare);
        let told = job.lines.iter().find_map(|&(line, _)| match line {
            E(e) => Some(e),
            M(_) => None,
        });
        fight(&ch, job.scene, told, seed as u64 + 1, DEPTH)
    });
    all.chunks(n).map(<[_]>::to_vec).collect()
}

fn mean(x: &[Tally], what: usize) -> f32 {
    x.iter().map(|t| t[what]).sum::<f32>() / x.len() as f32
}

/// How much more of `what` there is in `x` than in `y`, in percent, and the
/// standard error of that, fight against fight with the same kit.
fn more(x: &[Tally], y: &[Tally], what: usize) -> (f32, f32) {
    let (mx, my, n) = (mean(x, what), mean(y, what), x.len() as f32);
    if my.abs() < 1e-6 {
        return (0.0, 0.0);
    }
    let r = mx / my;
    let off = x
        .iter()
        .zip(y)
        .map(|(x, y)| (x[what] - r * y[what]).powi(2));
    let sd = (off.sum::<f32>() / (n - 1.0)).sqrt();
    ((r - 1.0) * 100.0, sd / my.abs() / n.sqrt() * 100.0)
}

#[test]
#[ignore = "prints what each enchant and modifier is worth in a fight; run it by name with --ignored --nocapture"]
fn what_each_line_is_worth_table() {
    let cases = cases();
    let kits = kits(&cases);
    // Each job, and the one it is measured against.
    let mut jobs: Vec<Job> = Vec::new();
    let mut against = Vec::new();
    for (case, of) in cases.iter().enumerate() {
        for (scene, build) in [
            (Scene::Siege, Build::Plain),
            (Scene::Hunt, Build::Plain),
            (Scene::Elites, Build::Plain),
            (Scene::Siege, Build::Firsts),
            (Scene::Siege, Build::Seconds),
        ] {
            let mut add = |lines: &[(Line, u32)], bare, base: Option<usize>| {
                jobs.push(Job {
                    case,
                    build,
                    scene,
                    lines: lines.to_vec(),
                    bare,
                });
                let at = jobs.len() - 1;
                against.push(base.unwrap_or(at));
                at
            };
            let base = [add(&[], false, None), add(&[], true, None)];
            for line in Line::all().filter(|l| l.slots(of.who) > 0) {
                let bare = line == BARE_HANDS;
                let one = line.power(Rarity::Epic, 0.5);
                let base = base[usize::from(bare)];
                add(&[(line, one)], bare, Some(base));
                if build == Build::Plain {
                    add(&[(line, line.reach(of.who))], bare, Some(base));
                }
            }
            // What cashes in a state, beside gear that makes it.
            for &(line, maker) in BESIDE {
                if line.slots(of.who) > 0 && maker.slots(of.who) > 0 {
                    let [line, maker] = [line, maker].map(|l| (l, l.power(Rarity::Epic, 0.5)));
                    let base = add(&[maker], false, None);
                    add(&[line, maker], false, Some(base));
                }
            }
        }
    }
    let found = run(&kits, &jobs);
    println!(
        "\nscene\tbuild\tcase\tline\tpower\tpieces\tdealt%\t+-\tlost%\t+-\tpotions%\t+-\t{}",
        NAMES.join("\t")
    );
    for (i, (job, x)) in jobs.iter().zip(&found).enumerate() {
        if against[i] == i && !job.lines.is_empty() {
            continue;
        }
        let of = &cases[job.case];
        let y = &found[against[i]];
        let mut name = job.lines.first().map_or("-", |(l, _)| l.name()).to_string();
        if let Some((maker, _)) = job.lines.get(1) {
            name += &format!(" beside {}", maker.name());
        }
        if job.bare {
            name += " (bare)";
        }
        let (power, pieces) = job
            .lines
            .first()
            .map_or((0, 0), |(l, p)| (*p, l.slots(of.who)));
        print!(
            "{:?}\t{:?}\t{}\t{name}\t{power}\t{pieces}",
            job.scene, job.build, of.name
        );
        for what in [DEALT, LOST, POTIONS] {
            let (by, noise) = more(x, y, what);
            print!("\t{by:.1}\t{noise:.1}");
        }
        for what in 0..N {
            print!("\t{:.2}", mean(x, what));
        }
        println!();
    }
}

/// What Barbed Oil is worth to a Barbarian with Butcher, which heals on every
/// bleeding kill, and to one without: a flask a minute, and never without.
#[test]
#[ignore = "prints what Barbed Oil is worth beside Butcher; run it by name with --ignored --nocapture"]
fn what_oil_is_worth_beside_butcher_table() {
    let cases = cases();
    let barbarian = cases.iter().position(|c| c.name == "Barbarian").unwrap();
    let kits = &kits(&cases[barbarian..=barbarian])[0];
    let n = fights();
    println!("\nscene\tbuild\toils\tdealt%\t+-\tlost%\t+-\tdealt/s\tlost\tpotions\tdeaths\tkills");
    for scene in [Scene::Siege, Scene::Hunt, Scene::Elites] {
        for build in [Build::Plain, Build::One("butcher")] {
            let fought = |oils: u32| {
                spread(n, |i| {
                    let ch = trained(kits[i % KITS as usize].clone(), build);
                    fight_oiled(&ch, scene, None, i as u64 + 1, DEPTH, oils)
                })
            };
            let dry = fought(0);
            for (name, x) in [
                ("none", dry.clone()),
                ("one", fought(1)),
                ("always", fought(u32::MAX)),
            ] {
                let ((dealt, a), (lost, b)) = (more(&x, &dry, DEALT), more(&x, &dry, LOST));
                print!("{scene:?}\t{build:?}\t{name}\t{dealt:.1}\t{a:.1}\t{lost:.1}\t{b:.1}");
                for what in 0..5 {
                    print!("\t{:.2}", mean(&x, what));
                }
                println!();
            }
        }
    }
}

/// Everything two of `first` and `second` are worth together over what each
/// is worth alone, both at the most that can be worn.
#[test]
#[ignore = "prints what each two lines are worth together; run it by name with --ignored --nocapture"]
fn what_two_lines_make_together_table() {
    let cases = cases();
    let kits = kits(&cases);
    let mut jobs = Vec::new();
    for case in 0..cases.len() {
        let who = cases[case].who;
        let lines: Vec<(Line, u32)> = Line::all()
            .filter(|&l| l.slots(who) > 0 && l != BARE_HANDS)
            .map(|l| (l, l.reach(who)))
            .collect();
        let mut add = |lines: Vec<(Line, u32)>| {
            jobs.push(Job {
                case,
                build: Build::Plain,
                scene: Scene::Siege,
                lines,
                bare: false,
            })
        };
        add(Vec::new());
        lines.iter().for_each(|&a| add(vec![a]));
        for (i, &a) in lines.iter().enumerate() {
            lines[i + 1..].iter().for_each(|&b| add(vec![a, b]));
        }
    }
    let found = run(&kits, &jobs);
    println!(
        "\ncase\ta\tb\tdealt%\t+-\talone a\talone b\tover%\tlost%\t+-\talone a\talone b\tover%"
    );
    for (job, x) in jobs.iter().zip(&found) {
        let &[a, b] = &job.lines[..] else { continue };
        let of = |lines: &[(Line, u32)]| {
            let at = jobs
                .iter()
                .position(|j| j.case == job.case && j.lines == lines);
            &found[at.unwrap()]
        };
        print!("{}\t{}\t{}", cases[job.case].name, a.0.name(), b.0.name());
        for what in [DEALT, LOST] {
            let y = of(&[]);
            let (both, noise) = more(x, y, what);
            let (one, two) = (more(of(&[a]), y, what).0, more(of(&[b]), y, what).0);
            let over = (1.0 + both / 100.0) / ((1.0 + one / 100.0) * (1.0 + two / 100.0));
            print!(
                "\t{both:.1}\t{noise:.1}\t{one:.1}\t{two:.1}\t{:.1}",
                (over - 1.0) * 100.0
            );
        }
        println!();
    }
}

#[test]
#[ignore = "prints what each enchant is worth beside each pick; run it by name with --ignored --nocapture"]
fn what_lines_make_of_the_picks_table() {
    let cases = cases();
    let kits = kits(&cases);
    let mut jobs = Vec::new();
    for (case, of) in cases.iter().enumerate() {
        let picks = training::catalogue(of.who.class).iter();
        let picks = picks.filter(|def| def.level >= PICK_LEVELS[0]);
        let picks = picks.map(|def| Build::One(def.key));
        for build in [Build::Plain].into_iter().chain(picks) {
            let worn = Line::all().filter(|&l| l.slots(of.who) > 0 && l != BARE_HANDS);
            let worn = worn.map(|l| vec![(l, l.reach(of.who))]);
            for lines in [Vec::new()].into_iter().chain(worn) {
                jobs.push(Job {
                    case,
                    build,
                    scene: Scene::Siege,
                    lines,
                    bare: false,
                });
            }
        }
    }
    let found = run(&kits, &jobs);
    println!("\ncase\tpick\tline\tdealt%\t+-\twithout\tlost%\t+-\twithout\tprocs\twithout");
    let of = |case, build, lines: &[(Line, u32)]| {
        let same = |j: &Job| j.case == case && j.build == build && j.lines == lines;
        &found[jobs.iter().position(same).unwrap()]
    };
    for (job, x) in jobs.iter().zip(&found) {
        let (Build::One(pick), Some(line)) = (job.build, job.lines.first()) else {
            continue;
        };
        print!("{}\t{pick}\t{}", cases[job.case].name, line.0.name());
        let y = of(job.case, job.build, &[]);
        let (px, py) = (
            of(job.case, Build::Plain, &job.lines),
            of(job.case, Build::Plain, &[]),
        );
        for what in [DEALT, LOST] {
            let ((by, noise), (plain, _)) = (more(x, y, what), more(px, py, what));
            print!("\t{by:.1}\t{noise:.1}\t{plain:.1}");
        }
        println!("\t{:.1}\t{:.1}", mean(x, PROCS), mean(px, PROCS));
    }
}

/// `ch` without the enchants that `WITHOUT` names.
fn without(mut ch: Character) -> Character {
    let names = std::env::var("WITHOUT").unwrap_or_default();
    for slot in Slot::ALL {
        if let Ok(mut item) = ch.inventory.take(Place::Equipped(slot)) {
            item.enchants
                .retain(|e| names.split(',').all(|name| name != e.kind.name()));
            assert!(ch.inventory.restore(Place::Equipped(slot), item));
        }
    }
    ch
}

/// What a full random kit of each rarity deals and withstands: by the sheet,
/// on a character of the first level with nothing trained, as it was measured
/// when modifiers went in; and in the fight, on one who has the level, the
/// points and the passives of someone who has kept up to that floor.
#[test]
#[ignore = "prints what a random kit deals and withstands; run it by name with --ignored --nocapture"]
fn what_a_random_kit_comes_to_table() {
    const FLOORS: [u32; 5] = [1, 5, 10, 15, 20];
    const SHEETS: u64 = 200;
    let grown = spread(Class::ALL.len() * FLOORS.len(), |i| {
        let (class, depth) = (Class::ALL[i / FLOORS.len()], FLOORS[i % FLOORS.len()]);
        matched::kept_up_character(class, 1, depth)
    });
    let n = fights();
    let rows = spread(grown.len() * Rarity::ALL.len(), |i| {
        let ch = &grown[i / Rarity::ALL.len()];
        let depth = FLOORS[i / Rarity::ALL.len() % FLOORS.len()];
        let rarity = Rarity::ALL[i % Rarity::ALL.len()];
        let mut sheet = [0.0; 3];
        let blow = enemy_stats(EnemyKind::Skeleton, false, depth).damage;
        for seed in 0..SHEETS {
            let kit = balance::kitted(ch.class, rarity, depth, seed);
            let (deals, health) = balance::power(&kit);
            let through = 1.0 - turned(kit.inventory.armour() as f32, blow);
            for (sum, x) in sheet
                .iter_mut()
                .zip([deals, health, health / through / blow])
            {
                *sum += x / SHEETS as f32;
            }
        }
        let mut row = format!(
            "{}\t{rarity:?}\t{depth}\t{}\t{:.2}\t{:.1}\t{:.2}",
            ch.class.name(),
            ch.level,
            sheet[0],
            sheet[1],
            sheet[2],
        );
        for scene in [Scene::Siege, Scene::Hunt] {
            let fought: Vec<Tally> = (0..n as u64)
                .map(|seed| {
                    let kit = balance::kitted(ch.class, rarity, depth, seed);
                    let mut ch = ch.clone();
                    ch.inventory = without(kit).inventory;
                    fight(&ch, scene, None, seed + 1, depth)
                })
                .collect();
            for what in [DEALT, LOST] {
                let m = mean(&fought, what);
                let off = fought.iter().map(|t| (t[what] - m).powi(2)).sum::<f32>();
                let error = (off / (n as f32 - 1.0) / n as f32).sqrt();
                row += &format!("\t{m:.3}\t{error:.3}");
            }
        }
        row
    });
    println!(
        "\nclass\trarity\tfloor\tlevel\tsheet dmg/s\tsheet health\tskeleton blows stood\tsiege dealt/s\t+-\tsiege lost\t+-\thunt dealt/s\t+-\thunt lost\t+-"
    );
    println!("{}", rows.join("\n"));
}

/// What `wants` puts on the pieces of `ch`, each at its middle roll in place
/// of the last line of its sort the piece came with.
fn hunted(mut ch: Character, wants: &[(Slot, Line)]) -> Character {
    fn put<T>(on: &mut Vec<T>, new: T, same: impl Fn(&T) -> bool) {
        if !on.iter().any(same) {
            on.truncate(on.len().saturating_sub(1));
            on.push(new);
        }
    }
    for &(slot, line) in wants {
        let at = Place::Equipped(slot);
        let Ok(mut item) = ch.inventory.take(at) else {
            continue;
        };
        let power = line.power(item.rarity, 0.5);
        match line {
            E(kind) => put(&mut item.enchants, Enchantment { kind, power }, |e| {
                e.kind == kind
            }),
            M(kind) => put(&mut item.modifiers, Modification { kind, power }, |m| {
                m.kind == kind
            }),
        }
        assert!(ch.inventory.restore(at, item));
    }
    ch
}

/// The three builds of docs/DESIGN.md, against the random kit each was made
/// from and against the same kit hunted for the wearer's own attack alone.
#[test]
#[ignore = "prints what DESIGN.md's three builds are worth; run it by name with --ignored --nocapture"]
fn what_the_three_builds_are_worth_table() {
    use Modifier::*;
    let jewels = [Slot::Neck, Slot::RingLeft, Slot::RingRight, Slot::Trinket];
    let attack = [
        (Slot::MainHand, M(MeleeDamage)),
        (Slot::Shoulders, M(MeleeDamage)),
        (Slot::Hands, M(AttackSpeed)),
        (jewels[0], M(MeleeDamage)),
        (jewels[1], M(MeleeDamage)),
        (jewels[2], M(MeleeDamage)),
        (jewels[3], M(MeleeDamage)),
    ];
    let builds: [(&str, Class, Option<Trait>, Vec<(Slot, Line)>); 3] = [
        (
            "Venom scholar",
            Class::Rogue,
            None,
            vec![
                (Slot::MainHand, M(MagicOnHit)),
                (jewels[0], M(SpellPower)),
                (jewels[1], M(SpellPower)),
                (jewels[2], M(Poison)),
                (jewels[3], M(Poison)),
            ],
        ),
        (
            "First mate",
            Class::Swashbuckler,
            Some(Trait::Captain),
            vec![
                (Slot::MainHand, M(MeleeDamage)),
                (Slot::Shoulders, M(Companions)),
                (jewels[0], M(MeleeDamage)),
                (jewels[1], M(MeleeDamage)),
                (jewels[2], M(Companions)),
                (jewels[3], M(Companions)),
            ],
        ),
        (
            "War drum",
            Class::Barbarian,
            None,
            vec![
                (Slot::Head, M(Cooldown)),
                (Slot::Shoulders, M(Cooldown)),
                (Slot::MainHand, E(Enchant::Cruel)),
            ],
        ),
    ];
    let n = fights();
    println!("\nbuild\trarity\tscene\tkit\tdealt%\t+-\tlost%\t+-\tdealt/s\tlost/min");
    for (name, class, run_trait, wants) in &builds {
        let mut grown = matched::kept_up_character(*class, 1, DEPTH);
        grown.run_trait = *run_trait;
        for rarity in [Rarity::Epic, Rarity::Legendary] {
            for scene in [Scene::Siege, Scene::Hunt] {
                let fought = |wants: &[(Slot, Line)]| {
                    spread(n, |i| {
                        let kit = balance::kitted(*class, rarity, DEPTH, i as u64);
                        let mut ch = grown.clone();
                        ch.inventory = kit.inventory;
                        fight(&hunted(ch, wants), scene, None, i as u64 + 1, DEPTH)
                    })
                };
                let came = fought(&[]);
                for (kit, x) in [
                    ("the build", fought(wants)),
                    ("own attack", fought(&attack)),
                ] {
                    print!("{name}\t{rarity:?}\t{scene:?}\t{kit}");
                    for what in [DEALT, LOST] {
                        let (by, noise) = more(&x, &came, what);
                        print!("\t{by:.1}\t{noise:.1}");
                    }
                    println!("\t{:.1}\t{:.2}", mean(&x, DEALT), mean(&x, LOST));
                }
            }
        }
    }
}

/// Each relic against the legendary piece it would have been without its
/// name, the rest of the kit epic, on everyone who can use it. `RELIC` names
/// one to print alone, and `COIN` sets what is in the purse: half of what
/// counts to a Tollkeeper unless told.
#[test]
#[ignore = "prints what each relic is worth beside a legendary; run it by name with --ignored --nocapture"]
fn what_each_relic_is_worth_table() {
    let only = std::env::var("RELIC").ok();
    let coin = std::env::var("COIN").ok().and_then(|n| n.parse().ok());
    let coin = coin.unwrap_or(crate::purse::TOLL_FULL / 2);
    let relics = Relic::ALL.into_iter();
    let relics = relics.filter(|r| only.as_deref().is_none_or(|key| key == r.def().key));
    let jobs: Vec<(Relic, Class, Scene)> = relics
        .flat_map(|relic| Class::ALL.map(|class| (relic, class)))
        .filter(|(relic, class)| relic.suits(Wearer::from(*class)))
        .flat_map(|(relic, class)| {
            [Scene::Siege, Scene::Hunt, Scene::Elites, Scene::Boss].map(|s| (relic, class, s))
        })
        .collect();
    let grown = Class::ALL.map(|class| matched::kept_up_character(class, 1, DEPTH));
    let n = fights();
    let all = spread(jobs.len() * n * 2, |i| {
        let (relic, class, scene) = jobs[i / (2 * n)];
        let seed = (i / 2 % n) as u64;
        let mut ch = grown[Class::ALL.iter().position(|c| *c == class).unwrap()].clone();
        ch.inventory = balance::kitted(class, Rarity::Epic, DEPTH, seed).inventory;
        ch.currency = coin;
        let (mut rng, mut ids) = (Rng::new(seed), ItemIds::new());
        let item = if i % 2 == 0 {
            crate::loot::relic(relic, class, DEPTH, &mut rng, &mut ids)
        } else {
            Smith::new(&mut rng, &mut ids, class, DEPTH).legendary_as(relic.def().made)
        };
        let slot = item.slots()[0];
        let both = matches!(item.kind, ItemKind::Weapon { kind, .. } if kind.two_handed());
        for off in [Some(slot), both.then_some(Slot::OffHand)]
            .into_iter()
            .flatten()
        {
            let _ = ch.inventory.take(Place::Equipped(off));
        }
        assert!(ch.inventory.restore(Place::Equipped(slot), item));
        fight(&ch, scene, None, seed + 1, DEPTH)
    });
    println!("\nrelic\tclass\tscene\tdealt%\t+-\tlost%\t+-\tdealt/s\tlost/min\tdeaths");
    for ((relic, class, scene), x) in jobs.iter().zip(all.chunks(2 * n)) {
        let of = |which| {
            x.iter()
                .skip(which)
                .step_by(2)
                .copied()
                .collect::<Vec<Tally>>()
        };
        let (with, without) = (of(0), of(1));
        print!("{}\t{}\t{scene:?}", relic.def().key, class.name());
        for what in [DEALT, LOST] {
            let (by, noise) = more(&with, &without, what);
            print!("\t{by:.1}\t{noise:.1}");
        }
        let [dealt, lost, deaths] = [DEALT, LOST, 3].map(|what| mean(&with, what));
        println!("\t{dealt:.1}\t{lost:.2}\t{deaths:.2}");
    }
}

#[test]
fn what_is_dealt_is_counted_once() {
    // Four at a time are never dealt more than what has fallen and what still
    // stands had between them.
    let mut ch = Character::new("Test", Class::Barbarian);
    ch.inventory = balance::kitted(Class::Barbarian, Rarity::Rare, 1, 1).inventory;
    let out = fight(&ch, Scene::Siege, None, 1, 1);
    let most = [EnemyKind::Skeleton, EnemyKind::Ghoul, EnemyKind::Wight]
        .map(|kind| enemy_stats(kind, true, 1).max_health);
    let most = most.into_iter().fold(0.0, f32::max);
    assert!(
        out[4] > 0.0 && out[DEALT] * SECONDS <= most * (out[4] + 4.0),
        "{out:?}"
    );
    assert!(matches!(ch.class.def().weapon.attack(), AttackKind::Melee));
}
