//! Those who fight on the player's side (spec 4.6): what a Necromancer has
//! raised from the slain, and a Captain's deckhand.
//!
//! An [`Ally`] is a body like any enemy's ([`Enemy`]: a kind, its stats,
//! where it stands, what it is in the middle of), kept in a list of its own
//! ([`Crew::allies`]) and with a mind of its own ([`think`]), so nothing
//! that goes through the floor's enemies takes one for an enemy: the
//! player's blows and shots pass it by, it is no kill, it drops nothing, and
//! nothing waits on its death.
//!
//! What it does is simple. It runs at the nearest enemy it can see, or that
//! the player is in a fight with, that is not too far from the player: round
//! whatever is in the way, striking when it is in reach and following whom
//! it strikes at till the blow lands. With nothing to fight it keeps to the
//! player's heels. Its blows are worth a share
//! of what the player's own weapon deals ([`RAISED_BLOW`],
//! [`DECKHAND_BLOW`]), so it keeps up with the character and the depth.
//! Whatever it slays is the player's kill for experience, coin and loot.
//!
//! An enemy goes for whichever is nearer, the player or an ally it can see
//! (see [`nearest_ally`] and [`Enemy::quarrel`]).

use engine::glam::Vec2;

use crate::{
    bestiary::EnemyKind,
    collision,
    combat::{
        Blow, Combat, DEATH_TIME, Enemy, Event, Flow, LUNGE, Lair, Mind, RISE_TIME, clear_walk,
        enemy_stats, line_of_sight,
        rules::{Foe, Twist},
        solid_in_the_way, strike, tile_centre, tile_of,
    },
    enchants::Enchant,
    grid::TileGrid,
    items::{AttackKind, WeaponKind},
    player,
    relics::Relic,
    rng::Rng,
    traps::{self, Trap},
};

/// The share of the player's weapon's damage a blow of the raised deals (of
/// a skeleton's size: a stronger kind's is as much more as it hits harder
/// alive), and of a deckhand's.
pub const RAISED_BLOW: f32 = 0.6;
pub const DECKHAND_BLOW: f32 = 0.45;
/// How much harder or softer than a skeleton's a kind's blows can count.
const BLOW_RANGE: (f32, f32) = (0.5, 1.6);
/// The share of what its kind has alive that the raised stand up with, and
/// what a deckhand has against a skeleton of the floor.
const RAISED_HEALTH: f32 = 0.6;
const DECKHAND_HEALTH: f32 = 1.5;
/// Seconds a kill of its own adds to the time the raised have left.
pub const KILL_LIFE: f32 = 1.0;
/// Seconds before a slain deckhand is back.
pub const DECKHAND_WAIT: f32 = 40.0;
/// How far an ally sees an enemy to fight, in tiles, and how far from the
/// player it will go for one. It sees further than a bow shoots.
const SEEK: f32 = 9.0;
const LEASH: f32 = 9.0;
/// How much further off one that has noticed nobody counts: those already
/// in the fight come first.
const UNROUSED: f32 = 5.0;
/// How near the player it is content to stand, and how far off it runs to
/// catch up.
const HEEL: f32 = 1.6;
const CATCH_UP: f32 = 2.6;
/// The least it runs at, whatever its kind, as a share of what a player
/// runs at: enough to catch one who is after a player that runs.
const HASTE: f32 = 1.2;
/// How far round to the front of the player counts as in their view (the
/// cosine of it).
const IN_VIEW: f32 = 0.45;
/// A deckhand further off than this, or with no way to the player, turns up
/// beside them.
const LOST: f32 = 13.0;
/// How far into its windup an inspired blow starts.
const INSPIRED: f32 = 0.55;
/// Keeps the roll for who gets up apart from every other made from an
/// enemy's own seed.
const RAISE_SALT: u64 = 0x4A15_ED00;

/// What a Necromancer's kills may bring back (see
/// [`crate::traits::raising`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Raising {
    /// The chance that one slain by the player's own blow gets up.
    pub chance: f32,
    /// The most that stand at once.
    pub most: usize,
    /// Seconds one lasts, before any kills of its own.
    pub life: f32,
    /// The chance that one that gets up is an elite.
    pub elite: f32,
}

/// One slain by the player's own hand, that may yet get up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slain {
    pub kind: EnemyKind,
    pub depth: u32,
    pub weapon: Option<WeaponKind>,
    pub pos: Vec2,
    pub yaw: f32,
    pub seed: u64,
    /// It fell with a Death Mark on it (see
    /// [`crate::skills::Skill::DeathMark`]): it gets up whatever the chance,
    /// and whatever the number already standing.
    pub certain: bool,
}

impl Slain {
    /// `enemy` as it falls, if it is one that could get up again: a boss or
    /// a sub-boss is beyond anyone's calling, and one that bursts leaves
    /// nothing to call.
    pub fn of(enemy: &Enemy) -> Option<Slain> {
        (!enemy.kind.is_boss_tier() && enemy.kind.burst().is_none()).then_some(Slain {
            kind: enemy.kind,
            depth: enemy.depth,
            weapon: enemy.weapon,
            pos: enemy.pos,
            yaw: enemy.yaw,
            seed: enemy.loot_seed,
            certain: enemy.is_marked(),
        })
    }
}

/// What holds an ally to the player's side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bond {
    /// Raised from the slain, with this many seconds left.
    Raised { left: f32 },
    /// A Captain's deckhand. `inspired` once the player has landed a blow
    /// and its own next one has yet to be followed by another.
    Deckhand { inspired: bool },
}

/// One fighting on the player's side.
#[derive(Debug, Clone, PartialEq)]
pub struct Ally {
    /// Tells it from every other this run; an enemy after it knows it by
    /// this ([`Enemy::quarrel`]).
    pub id: u32,
    pub body: Enemy,
    pub bond: Bond,
    /// The way to the one it is after, worked out only while there is no
    /// walking straight at them.
    way: Flow,
}

/// Everyone on the player's side on this floor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Crew {
    pub allies: Vec<Ally>,
    /// Those about to get up, once the body has settled: seconds to go,
    /// whether as an elite, and with what share of its health.
    due: Vec<(f32, Slain, bool, f32)>,
    /// Seconds before a Captain's deckhand turns up.
    deckhand_wait: f32,
    /// How many there have been.
    count: u32,
}

/// An ally as the enemies see it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    pub id: u32,
    pub pos: Vec2,
    pub radius: f32,
}

/// A blow an enemy has landed on an ally.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Harm {
    pub id: u32,
    pub damage: f32,
}

/// The ally an enemy at `pos` turns on: the nearest it can see within
/// `notice`, if that is nearer than the player `player_dist` away.
pub fn nearest_ally(
    grid: &impl TileGrid,
    standing: &[Standing],
    pos: Vec2,
    notice: f32,
    player_dist: f32,
) -> Option<Standing> {
    standing
        .iter()
        .map(|&s| (s, s.pos.distance(pos)))
        .filter(|&(s, d)| d <= notice && d < player_dist && line_of_sight(grid, pos, s.pos))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(s, _)| s)
}

impl Crew {
    /// Clears them all away, as the floor under them changes. A deckhand
    /// comes along at once.
    pub fn dismiss(&mut self) {
        *self = Crew {
            count: self.count,
            ..Crew::default()
        };
    }

    /// Every ally an enemy could go for.
    pub fn standing(&self) -> Vec<Standing> {
        self.allies
            .iter()
            .filter(|a| a.body.is_alive() && a.body.rising <= 0.0)
            .map(|a| Standing {
                id: a.id,
                pos: a.body.pos,
                radius: a.body.stats.radius,
            })
            .collect()
    }

    /// Runs on what is only for show, whatever else is going on: bodies
    /// finish falling and are gone.
    pub fn settle(&mut self, dt: f32) {
        self.hold_still();
        for a in &mut self.allies {
            a.body.hurt = (a.body.hurt - dt).max(0.0);
            if let Mind::Dying { t } = &mut a.body.mind {
                *t += dt;
            }
        }
        self.allies
            .retain(|a| !matches!(a.body.mind, Mind::Dying { t } if t >= DEATH_TIME));
    }

    /// The player has landed a swing: a deckhand's next blow is followed
    /// straight by another.
    pub fn inspire(&mut self) {
        for a in &mut self.allies {
            if let Bond::Deckhand { inspired } = &mut a.bond {
                *inspired = true;
            }
        }
    }

    /// Lands `wound` on the ally it is for, if they still stand.
    pub fn wound(&mut self, wound: Harm, events: &mut Vec<Event>) {
        let hurt = self.allies.iter_mut().find(|a| a.id == wound.id);
        let Some(ally) = hurt.filter(|a| a.body.is_alive()) else {
            return;
        };
        let body = &mut ally.body;
        body.health = (body.health - wound.damage.max(0.0)).max(0.0);
        body.hurt = crate::combat::HURT_TIME;
        events.push(Event::AllyStruck {
            kind: body.kind,
            pos: body.pos,
        });
        if body.health <= 0.0 {
            fall(body, events);
        }
    }

    /// `ally` gets up once more after it has fallen, with `health` a share of
    /// what it had when it first did.
    pub(crate) fn bury_again(&mut self, ally: &Ally, health: f32) {
        if let Some(body) = Slain::of(&ally.body) {
            let elite = ally.body.elite;
            self.due.push((DEATH_TIME, body, elite, health));
        }
    }

    /// How many of the raised stand or are about to.
    pub(crate) fn raised(&self) -> usize {
        let up = |a: &&Ally| a.body.is_alive() && matches!(a.bond, Bond::Raised { .. });
        self.allies.iter().filter(up).count() + self.due.len()
    }

    /// The one of the raised with the least time left falls where it
    /// stands, to make room for another. With none standing nobody does.
    pub(crate) fn make_way(&mut self, events: &mut Vec<Event>) {
        let left = |a: &Ally| match a.bond {
            Bond::Raised { left } if a.body.is_alive() => Some(left),
            _ => None,
        };
        let oldest = self
            .allies
            .iter_mut()
            .filter_map(|a| left(a).map(|left| (left, a)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, ally)) = oldest {
            fall(&mut ally.body, events);
        }
    }

    /// Keeps every ally where it is as the game is held, so it is not drawn
    /// moving.
    pub fn hold_still(&mut self) {
        for a in &mut self.allies {
            a.body.prev_pos = a.body.pos;
        }
    }

    /// The floor's tiles have changed: whoever has worked out a way over
    /// them does so afresh.
    pub(crate) fn ground_changed(&mut self) {
        for a in &mut self.allies {
            a.way = Flow::default();
        }
    }

    /// Adds `body` to the crew. Whatever its kind, it runs fast enough to
    /// keep up with a player who runs ([`HASTE`]).
    fn join(&mut self, mut body: Enemy, bond: Bond) {
        body.stats.run = body.stats.run.max(player::RUN_SPEED * HASTE);
        self.count += 1;
        self.allies.push(Ally {
            id: self.count,
            body,
            bond,
            way: Flow::default(),
        });
    }
}

/// `body` drops where it stands, and is gone once it has settled.
fn fall(body: &mut Enemy, events: &mut Vec<Event>) {
    body.mind = Mind::Dying { t: 0.0 };
    events.push(Event::AllyFell {
        kind: body.kind,
        pos: body.pos,
    });
}

/// A body of `kind` climbing out of the floor at `pos`, with `weapon` in
/// hand if it is one that is swung: a bow or a staff is left where it fell.
fn climbing(
    kind: EnemyKind,
    elite: bool,
    depth: u32,
    pos: Vec2,
    yaw: f32,
    weapon: Option<WeaponKind>,
) -> Enemy {
    let mut body = Enemy::new(kind, elite, depth, pos);
    if let Some(w) = weapon.filter(|w| w.attack() == AttackKind::Melee) {
        body = body.wielding(w);
    }
    body.yaw = yaw;
    body.rising = RISE_TIME;
    body.mind = Mind::Recovering {
        t: body.stats.recover - RISE_TIME,
    };
    body
}

/// What a blow of `ally`'s deals, with the player's weapon dealing `weapon`.
fn blow_of(ally: &Ally, weapon: f32) -> f32 {
    let body = &ally.body;
    match ally.bond {
        Bond::Deckhand { .. } => weapon * DECKHAND_BLOW,
        Bond::Raised { .. } => {
            let of = |kind, elite| enemy_stats(kind, elite, body.depth).damage;
            let heft = of(body.kind, body.elite) / of(EnemyKind::Skeleton, false);
            weapon * RAISED_BLOW * heft.clamp(BLOW_RANGE.0, BLOW_RANGE.1)
        }
    }
}

impl Combat {
    /// One tick of everyone on the player's side: those due get up, the
    /// deckhand turns up, and each does what it does.
    pub(crate) fn tick_crew(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let forward = player_forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        let mut crew = std::mem::take(&mut self.crew);
        self.claim_the_marked(grid, events);
        self.call_the_slain(&mut crew, events);
        self.send_up_the_due(&mut crew, dt, events);
        self.keep_the_deckhand(grid, &mut crew, player_pos, dt, events);

        let weapon = self.fighter.weapon.damage;
        let solids: Vec<(Vec2, f32)> = self.solids().collect();
        let blocked = self.blocked();
        let mut kept = 0.0;
        for ally in &mut crew.allies {
            if !ally.body.is_alive() {
                continue;
            }
            ally.body.rising = (ally.body.rising - dt).max(0.0);
            if let Bond::Raised { left } = &mut ally.bond {
                *left -= dt;
                if *left <= 0.0 {
                    fall(&mut ally.body, events);
                    self.fighter.last_rites(ally.body.pos, events);
                    continue;
                }
            }
            let around = Around {
                grid,
                flow: &self.flow,
                solids: &solids,
                blocked: &blocked,
                traps: &self.traps,
                player_pos,
                lair: self.lair,
                forward,
                dt,
            };
            let raised = matches!(ally.bond, Bond::Raised { .. });
            let might = if raised { self.fighter.champion() } else { 1.0 };
            let blow = blow_of(ally, weapon) * self.fighter.companions * might;
            let pack = self.fighter.gear.pack;
            let landed = think(ally, &mut self.enemies, &around, blow, pack, events);
            if raised && let Some((i, foe, dealt)) = landed {
                let e = &mut self.enemies[i];
                kept += self.fighter.served(e, foe, dealt, events);
            }
        }
        // Procession: what one of them kills keeps every one of them up.
        for ally in &mut crew.allies {
            if let Bond::Raised { left } = &mut ally.bond
                && ally.body.is_alive()
            {
                *left += kept;
            }
        }
        crew.make_room(grid, &self.enemies, &solids, player_pos);
        self.crew = crew;
    }

    /// Rolls for each the player has just slain, whether it gets up. One
    /// that fell with a Death Mark on it ([`Slain::certain`]) gets up
    /// whatever the roll, and with as many standing as may, the one of them
    /// with the least time left falls to make room for it.
    fn call_the_slain(&mut self, crew: &mut Crew, events: &mut Vec<Event>) {
        let slain = std::mem::take(&mut self.fighter.slain);
        let Some(raising) = self.fighter.raises else {
            return;
        };
        for body in slain {
            let mut rng = Rng::for_floor(body.seed, body.depth, RAISE_SALT);
            let (rises, elite) = (rng.chance(raising.chance), rng.chance(raising.elite));
            if body.certain && crew.raised() >= raising.most {
                crew.make_way(events);
                // With nobody standing it is one still to rise that gives way.
                if crew.raised() >= raising.most && !crew.due.is_empty() {
                    crew.due.remove(0);
                }
            }
            if body.certain || (rises && crew.raised() < raising.most) {
                // The body falls and settles first.
                crew.due.push((DEATH_TIME, body, elite, 1.0));
            }
        }
    }

    /// Gets up each of those due whose time has come.
    fn send_up_the_due(&mut self, crew: &mut Crew, dt: f32, events: &mut Vec<Event>) {
        let life = self.fighter.raises.map_or(0.0, |r| r.life);
        let mut up = Vec::new();
        crew.due.retain_mut(|(wait, body, elite, health)| {
            *wait -= dt;
            if *wait <= 0.0 {
                up.push((*body, *elite, *health));
            }
            *wait > 0.0
        });
        let might = self.fighter.champion();
        for (s, elite, health) in up {
            let mut body = climbing(s.kind, elite, s.depth, s.pos, s.yaw, s.weapon);
            body.stats.max_health *= RAISED_HEALTH * might;
            body.health = body.stats.max_health * health;
            crew.join(
                body,
                Bond::Raised {
                    left: life + RISE_TIME,
                },
            );
            events.push(Event::AllyRose {
                kind: s.kind,
                pos: s.pos,
            });
            let crown = Twist::Relic(Relic::UnburiedCrown);
            self.fighter.tell(crown, Some(s.pos), events);
        }
    }

    /// A Captain has a deckhand: at once on a new floor, and a while after
    /// the last one fell. Nobody else has.
    fn keep_the_deckhand(
        &self,
        grid: &impl TileGrid,
        crew: &mut Crew,
        player_pos: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let is_mate = |a: &Ally| matches!(a.bond, Bond::Deckhand { .. });
        let Some(depth) = self.fighter.captain else {
            crew.allies.retain(|a| !is_mate(a));
            crew.deckhand_wait = 0.0;
            return;
        };
        if let Some(i) = crew.allies.iter().position(is_mate) {
            let mate = &mut crew.allies[i];
            crew.deckhand_wait = DECKHAND_WAIT;
            // Left behind, it finds its own way back.
            let lost = mate.body.is_alive()
                && mate.body.pos.distance(player_pos) > LOST
                && !line_of_sight(grid, mate.body.pos, player_pos);
            if lost && let Some(pos) = self.spot_beside(grid, player_pos, mate.body.stats.radius) {
                mate.body.pos = pos;
                mate.body.prev_pos = pos;
                mate.body.mind = Mind::Idle;
            }
            return;
        }
        crew.deckhand_wait -= dt;
        if crew.deckhand_wait > 0.0 {
            return;
        }
        let radius = enemy_stats(EnemyKind::Skeleton, false, depth).radius;
        let Some(pos) = self.spot_beside(grid, player_pos, radius) else {
            return;
        };
        let sword = Some(WeaponKind::Sword);
        let mut body = climbing(EnemyKind::Skeleton, false, depth, pos, 0.0, sword);
        body.stats.max_health *= DECKHAND_HEALTH;
        body.health = body.stats.max_health;
        crew.join(body, Bond::Deckhand { inspired: false });
        events.push(Event::AllyRose {
            kind: EnemyKind::Skeleton,
            pos,
        });
    }

    /// Open floor beside `at` for a body of `radius`.
    fn spot_beside(&self, grid: &impl TileGrid, at: Vec2, radius: f32) -> Option<Vec2> {
        const WAYS: usize = 12;
        [1.1, 0.8, 1.6]
            .into_iter()
            .flat_map(|out| {
                (0..WAYS).map(move |i| {
                    at + Vec2::from_angle(std::f32::consts::TAU * i as f32 / WAYS as f32) * out
                })
            })
            .find(|&p| {
                !collision::overlaps_wall(grid, p, radius)
                    && line_of_sight(grid, at, p)
                    && !self.solids().any(|(c, r)| c.distance(p) < r + radius)
                    && !self
                        .enemies
                        .iter()
                        .any(|e| e.is_alive() && e.pos.distance(p) < e.stats.radius + radius)
                    && !self.on_a_slab(p)
            })
    }
}

/// What an ally has to go by.
struct Around<'a, G: TileGrid> {
    grid: &'a G,
    /// The way to the player from everywhere.
    flow: &'a Flow,
    solids: &'a [(Vec2, f32)],
    /// The tiles those close.
    blocked: &'a [(i32, i32)],
    /// The floor's traps, whose armed plates it keeps off where it can.
    traps: &'a [Trap],
    player_pos: Vec2,
    /// The room the floor's boss keeps to, if it has one.
    lair: Option<Lair>,
    /// The way the player looks.
    forward: Vec2,
    dt: f32,
}

/// Whether an ally leaves `e` alone whatever its bond: a boss on its way
/// home, whom nothing harms, and one the player is out of the room of. Left
/// to itself, one of the raised would go in after it, and it would turn for
/// home again at every blow.
fn let_be<G: TileGrid>(e: &Enemy, at: &Around<G>) -> bool {
    let out_of_its_room = || at.lair.is_some_and(|lair| !lair.holds(at.player_pos));
    e.is_returning() || (e.kind.is_boss() && out_of_its_room())
}

/// Whether an ally held by `bond` may fight `e` at all.
fn fair<G: TileGrid>(bond: Bond, e: &Enemy, at: &Around<G>) -> bool {
    e.is_alive()
        && e.rising <= 0.0
        && !e.disguised()
        && !let_be(e, at)
        // A deckhand starts nothing: it leaves alone what has not noticed
        // anybody, so the player can still pass unseen.
        && (e.mind != Mind::Idle || matches!(bond, Bond::Raised { .. }))
        && e.pos.distance(at.player_pos) <= LEASH
}

/// The enemy an ally at `pos` goes for, if there is one: the nearest it may
/// fight, but one with a Death Mark on it before any other. One already in
/// the fight it knows of by the player's eyes as well as its own.
fn quarry<G: TileGrid>(bond: Bond, pos: Vec2, enemies: &[Enemy], at: &Around<G>) -> Option<usize> {
    let known = |e: &Enemy| {
        line_of_sight(at.grid, pos, e.pos)
            || (e.mind != Mind::Idle && line_of_sight(at.grid, at.player_pos, e.pos))
    };
    enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| fair(bond, e, at))
        .map(|(i, e)| {
            let off = if e.mind == Mind::Idle { UNROUSED } else { 0.0 };
            (i, e.pos.distance(pos), off)
        })
        .filter(|&(i, d, _)| d <= SEEK && known(&enemies[i]))
        .min_by(|a, b| {
            let marked = |i: usize| !enemies[i].is_marked();
            (marked(a.0).cmp(&marked(b.0))).then((a.1 + a.2).total_cmp(&(b.1 + b.2)))
        })
        .map(|(i, ..)| i)
}

/// The enemy a blow of `body`'s would land on as it stands: of those it
/// reaches, the one most nearly ahead. Whom it is already striking at, that
/// is, whoever else has come nearer since.
fn ahead<G: TileGrid>(
    bond: Bond,
    body: &Enemy,
    enemies: &[Enemy],
    at: &Around<G>,
) -> Option<usize> {
    let square = |e: &Enemy| {
        let way = (e.pos - body.pos).try_normalize();
        way.map_or(1.0, |d| body.facing().dot(d))
    };
    enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| fair(bond, e, at) && in_reach(at.grid, body, e, LUNGE))
        .max_by(|a, b| square(a.1).total_cmp(&square(b.1)))
        .map(|(i, _)| i)
}

/// What `ally` does this tick; a blow of its deals `damage`, and `pack` of
/// that more to the staggered ([`Enchant::Pack`]). Returns whom
/// a blow of its landed on, how that one stood before it, and the health it
/// took.
fn think<G: TileGrid>(
    ally: &mut Ally,
    enemies: &mut [Enemy],
    at: &Around<G>,
    damage: f32,
    pack: f32,
    events: &mut Vec<Event>,
) -> Option<(usize, Foe, f32)> {
    let mut told = None;
    let foe = quarry(ally.bond, ally.body.pos, enemies, at);
    let side = if ally.id.is_multiple_of(2) { 1.0 } else { -1.0 };
    let body = &mut ally.body;
    match body.mind {
        Mind::WindingUp { t } => {
            // With nobody left to strike it does not waste the blow.
            let Some(i) = ahead(ally.bond, body, enemies, at).or(foe) else {
                body.mind = Mind::Chasing;
                return None;
            };
            // It follows them, and steps into its blow, till it lands: there
            // is no fairness owed to an enemy as there is to the player.
            let offset = enemies[i].pos - body.pos;
            body.face(offset);
            let room = offset.length() - body.stats.radius - enemies[i].stats.radius;
            walk(body, offset, room, at);
            let t = t + at.dt;
            if t < body.stats.windup {
                body.mind = Mind::WindingUp { t };
                return None;
            }
            let landed = in_reach(at.grid, body, &enemies[i], LUNGE);
            events.push(Event::AllyBlow {
                kind: body.kind,
                pos: body.pos,
                landed,
            });
            body.mind = Mind::Recovering { t: 0.0 };
            body.running = false;
            if landed {
                let e = &mut enemies[i];
                let mut blow = Blow {
                    damage,
                    dir: (e.pos - body.pos).try_normalize().unwrap_or(body.facing()),
                    knockback: 0.1,
                    impact: 5.0,
                };
                let was = Foe::of(e, blow.dir);
                let packed = was.staggered && pack > 0.0;
                if packed {
                    blow.damage *= 1.0 + pack;
                }
                told = Some((i, was, strike(at.grid, e, blow, events)));
                if packed {
                    events.push(Event::Proc {
                        enchant: Enchant::Pack,
                    });
                }
                if !e.is_alive()
                    && let Bond::Raised { left } = &mut ally.bond
                {
                    *left += KILL_LIFE;
                }
            }
            // An inspired deckhand follows one blow straight with another.
            if let Bond::Deckhand { inspired } = &mut ally.bond
                && std::mem::take(inspired)
            {
                ally.body.mind = Mind::WindingUp {
                    t: ally.body.stats.windup * INSPIRED,
                };
            }
        }
        Mind::Recovering { t } => {
            let t = t + at.dt;
            body.mind = if t >= body.stats.recover {
                Mind::Chasing
            } else {
                Mind::Recovering { t }
            };
        }
        _ => {
            let Some(e) = foe.map(|i| &enemies[i]) else {
                follow(body, side, at);
                return None;
            };
            let offset = e.pos - body.pos;
            let was = body.yaw;
            body.face(offset);
            if in_reach(at.grid, body, e, 0.0) {
                body.mind = Mind::WindingUp { t: 0.0 };
                return None;
            }
            body.yaw = was;
            let Some(way) = way_to(body, &mut ally.way, e, side, at) else {
                // No getting at them from here.
                follow(body, side, at);
                return None;
            };
            body.mind = Mind::Chasing;
            body.running = true;
            body.face(way);
            walk(body, way, way.length(), at);
        }
    }
    told
}

/// The way `body` sets off to get at `foe`: straight at them, round the
/// player if they stand between, or round whatever else is by `flow`, which
/// is worked out afresh when `foe` has changed tile. `None` if there is no
/// way there.
fn way_to<G: TileGrid>(
    body: &Enemy,
    flow: &mut Flow,
    foe: &Enemy,
    side: f32,
    at: &Around<G>,
) -> Option<Vec2> {
    let radius = body.stats.radius;
    let offset = foe.pos - body.pos;
    let ahead = offset.normalize_or_zero();
    let room = (offset.length() - radius - foe.stats.radius).max(0.0);
    let stop = body.pos + ahead * room;
    let plates = traps::armed_tiles(at.traps);
    let straight = clear_walk(at.grid, body.pos, foe.pos, radius)
        && !solid_in_the_way(at.solids, body.pos, stop, radius);
    if !straight {
        let goal = tile_of(foe.pos);
        flow.lead_to(at.grid, at.blocked, &plates, goal);
        return match flow.next_step(at.solids, body.pos, radius) {
            Some(next) => {
                Some(traps::down_the_lane(at.traps, body.pos, tile_centre(next), radius) - body.pos)
            }
            None => (tile_of(body.pos) == goal).then_some(offset),
        };
    }
    if solid_in_the_way(&[(at.player_pos, player::RADIUS)], body.pos, stop, radius) {
        // Past the player on the side it is already on, if there is one.
        let off = ahead.perp_dot(body.pos - at.player_pos);
        let side = if off.abs() > 0.05 { off.signum() } else { side };
        let berth = ahead.perp() * side * (radius + player::RADIUS + 0.1);
        let past = [berth, -berth].map(|b| at.player_pos + b);
        let open = |p: &Vec2| {
            clear_walk(at.grid, body.pos, *p, radius)
                && !solid_in_the_way(at.solids, body.pos, *p, radius)
                && !traps::crosses(&plates, body.pos, *p)
        };
        if let Some(p) = past.into_iter().find(open) {
            return Some(p - body.pos);
        }
    }
    Some(traps::way_round(at.grid, &plates, body.pos, stop, radius).unwrap_or(ahead * room))
}

/// Whether a blow of `body`'s, as it stands and faces, reaches `foe` with
/// `lunge` tiles to spare it.
fn in_reach(grid: &impl TileGrid, body: &Enemy, foe: &Enemy, lunge: f32) -> bool {
    let offset = foe.pos - body.pos;
    let far = body.stats.radius + foe.stats.radius + body.stats.reach + lunge;
    offset.length() <= far
        && offset
            .try_normalize()
            .is_none_or(|d| body.facing().dot(d) >= body.stats.half_arc.cos())
        && line_of_sight(grid, body.pos, foe.pos)
}

/// Moves `body` along `way` for a tick, no further than `room`.
fn walk<G: TileGrid>(body: &mut Enemy, way: Vec2, room: f32, at: &Around<G>) {
    let step = (body.pace() * at.dt).min(room.max(0.0));
    if let Some(dir) = way.try_normalize() {
        body.pos = collision::move_circle(at.grid, body.pos, dir * step, body.stats.radius);
    }
}

/// Keeps `body` at the player's heels: beside them and a little behind, on
/// its own side, and never standing in front of them, where it would hide
/// what they look at.
fn follow<G: TileGrid>(body: &mut Enemy, side: f32, at: &Around<G>) {
    let offset = at.player_pos - body.pos;
    let dist = offset.length();
    let radius = body.stats.radius;
    let clear = clear_walk(at.grid, body.pos, at.player_pos, radius);
    let ahead = -offset.try_normalize().unwrap_or(Vec2::ZERO).dot(at.forward);
    let in_view = ahead > IN_VIEW && dist < HEEL * 1.6;
    if clear && dist <= HEEL && !in_view {
        body.mind = Mind::Idle;
        body.running = false;
        return;
    }
    let across = Vec2::new(-at.forward.y, at.forward.x) * side;
    let heel = at.player_pos - at.forward * 0.5 + across * 0.95;
    let heel = if collision::overlaps_wall(at.grid, heel, radius) {
        at.player_pos - at.forward
    } else {
        heel
    };
    let plates = traps::armed_tiles(at.traps);
    let straight = clear
        && !solid_in_the_way(at.solids, body.pos, at.player_pos, radius)
        && !traps::crosses(&plates, body.pos, heel);
    let way = if in_view {
        // Round the player's side and not through them: the other side, if
        // there is a plate on this one.
        let aside = [across, -across].map(|a| at.player_pos + a);
        let safe = aside
            .into_iter()
            .find(|&p| !traps::crosses(&plates, body.pos, p));
        safe.unwrap_or(aside[0]) - body.pos
    } else if straight {
        heel - body.pos
    } else {
        match at.flow.next_step(at.solids, body.pos, radius) {
            // Past a plate there is no way round by the lane beside it, as
            // the player went.
            Some(next) => {
                traps::down_the_lane(at.traps, body.pos, tile_centre(next), radius) - body.pos
            }
            None => offset,
        }
    };
    if way.length() < 0.05 {
        body.mind = Mind::Idle;
        return;
    }
    body.mind = Mind::Chasing;
    body.running = dist > CATCH_UP;
    body.face(way);
    walk(body, way, way.length(), at);
}

impl Crew {
    /// Keeps every ally out of the enemies, each other, whatever is solid,
    /// and the player's way: it is always the ally that yields.
    fn make_room(
        &mut self,
        grid: &impl TileGrid,
        enemies: &[Enemy],
        solids: &[(Vec2, f32)],
        player_pos: Vec2,
    ) {
        for i in 0..self.allies.len() {
            let body = &self.allies[i].body;
            if !body.is_alive() {
                continue;
            }
            let (pos, radius) = (body.pos, body.stats.radius);
            let foes = enemies
                .iter()
                .filter(|e| e.is_alive())
                .map(|e| (e.pos, e.stats.radius));
            let mates = self
                .allies
                .iter()
                .enumerate()
                .filter(|&(j, a)| j != i && a.body.is_alive())
                .map(|(_, a)| (a.body.pos, a.body.stats.radius));
            let mut push = Vec2::ZERO;
            let everything = foes
                .chain(mates)
                .chain(solids.iter().copied())
                .chain([(player_pos, player::RADIUS)]);
            for (centre, r) in everything {
                let (offset, min) = (pos - centre, radius + r);
                let d = offset.length();
                if d < min {
                    let way = offset.try_normalize().unwrap_or(Vec2::X);
                    push += way * (min - d);
                }
            }
            if push != Vec2::ZERO {
                let push = push.clamp_length_max(radius);
                let body = &mut self.allies[i].body;
                body.pos = collision::move_circle(grid, pos, push, radius);
            }
        }
    }
}

#[cfg(test)]
mod bench;

/// For the tests of whatever is done to the raised.
#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    /// Stands one of the raised, of `kind`, at `pos` in `c`, on its feet
    /// and with `left` seconds to go.
    pub fn raise(c: &mut Combat, kind: EnemyKind, pos: Vec2, left: f32) {
        let mut body = Enemy::new(kind, false, 1, pos);
        body.stats.max_health *= RAISED_HEALTH;
        body.health = body.stats.max_health;
        c.crew.join(body, Bond::Raised { left });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{Attack, Controls, SWORD, Side},
        grid::AsciiGrid,
        items::{Attribute, Class},
        run::Run,
        traits::Trait,
        world::World,
    };

    const DT: f32 = 1.0 / 60.0;
    const RAISING: Raising = Raising {
        chance: 1.0,
        most: 2,
        life: 10.0,
        elite: 0.0,
    };

    fn room() -> AsciiGrid {
        AsciiGrid::new(&[
            "################",
            "#..............#",
            "#..............#",
            "#..............#",
            "#..............#",
            "#..............#",
            "#..............#",
            "################",
        ])
    }

    fn foe(pos: Vec2) -> Enemy {
        Enemy::new(EnemyKind::Skeleton, false, 1, pos)
    }

    /// Runs the fight on for `seconds` with the player standing at `at`.
    fn wait(c: &mut Combat, at: Vec2, seconds: f32) -> Vec<Event> {
        let mut events = Vec::new();
        let mut pos = at;
        for _ in 0..(seconds / DT).round() as u32 {
            c.tick(
                &room(),
                &mut pos,
                Vec2::NEG_Y,
                Controls::default(),
                DT,
                &mut events,
            );
        }
        events
    }

    /// A fight in which the player has just slain a skeleton at `pos` that
    /// was sure to get up.
    fn slain_at(pos: Vec2) -> Combat {
        let mut c = Combat::new();
        c.fighter.raises = Some(RAISING);
        c.fighter.slain.extend(Slain::of(&foe(pos)));
        c
    }

    const ME: Vec2 = Vec2::new(2.5, 3.5);

    #[test]
    fn the_slain_get_up_fight_and_fall_when_their_time_is_up() {
        let mut c = slain_at(Vec2::new(5.0, 3.5));
        let events = wait(&mut c, ME, 2.0);
        assert!(events.iter().any(|e| matches!(e, Event::AllyRose { .. })));
        assert_eq!(c.crew.allies.len(), 1);
        // With nothing to fight it comes to heel, and out of the way.
        wait(&mut c, ME, 4.0);
        let d = c.crew.allies[0].body.pos.distance(ME);
        assert!((0.4..=HEEL + 0.1).contains(&d), "{d}");
        // It takes no part in what counts the floor's enemies.
        assert!(c.enemies.is_empty() && c.unnoticed());
        let events = wait(&mut c, ME, 7.0);
        assert!(events.iter().any(|e| matches!(e, Event::AllyFell { .. })));
        assert!(!events.iter().any(|e| matches!(e, Event::EnemyDied { .. })));
        assert!(c.crew.allies.is_empty());
    }

    #[test]
    fn an_idle_ally_keeps_out_of_the_player_s_view() {
        for x in [2.5, 4.0, 6.0] {
            for y in [1.5, 2.5, 5.5] {
                let mut c = Combat::new();
                c.fighter.raises = Some(Raising {
                    life: 60.0,
                    ..RAISING
                });
                c.fighter.slain.extend(Slain::of(&foe(Vec2::new(x, y))));
                let me = Vec2::new(4.5, 3.5);
                wait(&mut c, me, 6.0);
                // The player looks north.
                let body = &c.crew.allies[0].body;
                let d = body.pos - me;
                assert!(
                    d.normalize().dot(Vec2::NEG_Y) <= IN_VIEW + 0.02,
                    "{x} {y}: {d}"
                );
                assert!(
                    d.length() <= HEEL + 0.1 && body.mind == Mind::Idle,
                    "{x} {y}: {d}"
                );
            }
        }
    }

    #[test]
    fn an_ally_strikes_down_an_enemy_and_lasts_longer_for_it() {
        let mut c = slain_at(Vec2::new(6.0, 3.5));
        wait(&mut c, ME, 1.4);
        let mut weak = foe(Vec2::new(7.0, 3.5));
        weak.health = 1.0;
        weak.mind = Mind::Chasing;
        c.enemies.push(weak);
        let left = |c: &Combat| match c.crew.allies[0].bond {
            Bond::Raised { left } => left,
            Bond::Deckhand { .. } => unreachable!(),
        };
        let before = left(&c);
        let events = wait(&mut c, ME, 3.0);
        assert!(events.iter().any(|e| matches!(e, Event::EnemyDied { .. })));
        let gone = before - left(&c);
        assert!((gone - (3.0 - KILL_LIFE)).abs() < 0.05, "{gone}");
        // What it slays does not get up in its turn.
        assert!(c.fighter.slain.is_empty() && c.crew.raised() == 1);
    }

    /// Seconds till one of the raised, from `from`, lands a blow on an enemy
    /// that stands rooted at `to`, with the player at `me`; `chest` stands
    /// on a tile of its own.
    fn gets_at(
        grid: &AsciiGrid,
        [from, to, me]: [Vec2; 3],
        chest: Option<(i32, i32)>,
    ) -> Option<f32> {
        let mut c = Combat::new();
        c.chests
            .extend(chest.map(|tile| crate::combat::Chest::new(tile, 0)));
        test_support::raise(&mut c, EnemyKind::Skeleton, from, 60.0);
        let mut e = foe(to);
        e.health = 1.0e6;
        e.mind = Mind::Staggered {
            t: 0.0,
            length: 60.0,
        };
        c.enemies.push(e);
        let mut pos = me;
        (0..360).find_map(|tick| {
            let mut events = Vec::new();
            let still = Controls::default();
            c.tick(grid, &mut pos, Vec2::X, still, DT, &mut events);
            let landed = |e: &Event| matches!(e, Event::AllyBlow { landed: true, .. });
            events.iter().any(landed).then_some(tick as f32 * DT)
        })
    }

    #[test]
    fn an_ally_gets_round_a_chest_a_corner_and_the_player() {
        let at = Vec2::new;
        // A chest square between them.
        let took = gets_at(
            &room(),
            [at(3.5, 3.5), at(7.5, 3.5), at(2.5, 1.5)],
            Some((5, 3)),
        );
        assert!(took.is_some_and(|t| t < 5.0), "{took:?}");
        // The player square between them, the enemy upon them.
        let took = gets_at(&room(), [at(3.5, 3.5), at(6.5, 3.5), at(5.0, 3.5)], None);
        assert!(took.is_some_and(|t| t < 4.0), "{took:?}");
        // Round a corner, where only the player sees the enemy.
        let bend = AsciiGrid::new(&[
            "########", //
            "#......#", "####...#", "####...#", "########",
        ]);
        let (from, to, me) = (at(2.5, 1.5), at(5.5, 3.5), at(6.5, 1.5));
        assert!(!line_of_sight(&bend, from, to) && line_of_sight(&bend, me, to));
        let took = gets_at(&bend, [from, to, me], None);
        assert!(took.is_some_and(|t| t < 5.0), "{took:?}");
    }

    #[test]
    fn a_blow_follows_the_one_it_is_struck_at() {
        // One that makes off the moment the blow is begun, and another that
        // comes nearer behind the ally's back.
        let mut c = Combat::new();
        test_support::raise(&mut c, EnemyKind::Skeleton, Vec2::new(5.0, 3.5), 60.0);
        for x in [5.9, 4.0] {
            let mut e = foe(Vec2::new(x, 3.5));
            e.health = 1.0e6;
            e.mind = Mind::Staggered {
                t: 0.0,
                length: 60.0,
            };
            c.enemies.push(e);
        }
        let mut events = Vec::new();
        while !events.iter().any(|e| matches!(e, Event::AllyBlow { .. })) {
            events.extend(wait(&mut c, Vec2::new(2.5, 1.5), DT));
            if matches!(c.crew.allies[0].body.mind, Mind::WindingUp { .. }) {
                c.enemies[0].pos.x += 1.4 * DT;
                c.enemies[1].pos.x = 4.45;
            }
        }
        let landed = |e: &Event| matches!(e, Event::AllyBlow { landed: true, .. });
        assert!(events.iter().any(landed));
        assert!(c.enemies[0].health < 1.0e6 && c.enemies[1].health == 1.0e6);
    }

    #[test]
    fn a_blow_with_nobody_left_to_take_it_is_not_struck() {
        let mut c = Combat::new();
        test_support::raise(&mut c, EnemyKind::Skeleton, Vec2::new(5.0, 3.5), 60.0);
        c.crew.allies[0].body.mind = Mind::WindingUp { t: 0.0 };
        let events = wait(&mut c, ME, 1.0);
        assert!(!events.iter().any(|e| matches!(e, Event::AllyBlow { .. })));
    }

    #[test]
    fn no_more_get_up_than_may_stand_at_once() {
        let mut c = slain_at(Vec2::new(5.0, 2.5));
        for x in 6..12 {
            let more = Slain::of(&foe(Vec2::new(x as f32, 5.0)));
            c.fighter.slain.extend(more);
        }
        wait(&mut c, ME, 1.0);
        assert_eq!(c.crew.allies.len(), RAISING.most);
    }

    #[test]
    fn bosses_and_what_bursts_stay_down() {
        for kind in EnemyKind::ALL {
            let e = Enemy::new(kind, false, 5, ME);
            let stays = kind.is_boss_tier() || kind.burst().is_some();
            assert_eq!(Slain::of(&e).is_none(), stays, "{kind:?}");
        }
    }

    #[test]
    fn an_enemy_goes_for_the_nearer_and_a_shot_stops_in_an_ally() {
        let mut c = slain_at(Vec2::new(8.0, 3.5));
        wait(&mut c, ME, 1.4);
        c.fighter.weapon.damage = 0.0;
        let mut e = foe(Vec2::new(9.5, 3.5));
        e.mind = Mind::Chasing;
        c.enemies.push(e);
        let health = c.fighter.health;
        let events = wait(&mut c, ME, 2.5);
        assert!(events.iter().any(|e| matches!(e, Event::AllyStruck { .. })));
        assert_eq!(c.fighter.health, health);
        // With the ally gone it turns on the player.
        c.crew.dismiss();
        c.enemies[0].mind = Mind::Chasing;
        wait(&mut c, ME, 0.1);
        assert_eq!(c.enemies[0].quarrel, None);

        // An arrow on its way to the player.
        let mut c = slain_at(Vec2::new(6.0, 3.5));
        wait(&mut c, ME, 1.4);
        let at = c.crew.allies[0].body.pos;
        c.shots.push(crate::combat::Shot {
            kind: crate::combat::ShotKind::Arrow,
            side: Side::Enemy,
            passed: false,
            pos: at + Vec2::new(2.0, 0.0),
            prev_pos: at,
            dir: Vec2::NEG_X,
            speed: 12.0,
            damage: 5.0,
            knockback: 0.0,
            impact: 0.0,
            splash: 0.0,
            left: 10.0,
            pierce: 0,
            practised: false,
            skill: None,
            unbidden: false,
            homeward: false,
            by: None,
        });
        let events = wait(&mut c, ME, 0.5);
        assert!(events.iter().any(|e| matches!(e, Event::AllyStruck { .. })));
        assert!(!events.iter().any(|e| matches!(e, Event::PlayerHit { .. })));
    }

    #[test]
    fn a_deckhand_comes_leaves_sleepers_be_and_is_back_after_a_while() {
        let mut c = Combat::new();
        c.fighter.captain = Some(1);
        c.enemies.push(foe(Vec2::new(13.5, 1.5)));
        c.enemies[0].stats.notice = 0.0;
        wait(&mut c, ME, 3.0);
        assert_eq!(c.crew.allies.len(), 1);
        assert_eq!(c.enemies[0].mind, Mind::Idle);
        let id = c.crew.allies[0].id;
        let mut events = Vec::new();
        c.crew.wound(Harm { id, damage: 1.0e6 }, &mut events);
        assert!(matches!(events.last(), Some(Event::AllyFell { .. })));
        wait(&mut c, ME, DECKHAND_WAIT - 2.0);
        assert!(c.crew.allies.is_empty());
        wait(&mut c, ME, 4.0);
        assert_eq!(c.crew.allies.len(), 1);
        // Nobody else has one.
        c.fighter.captain = None;
        wait(&mut c, ME, 0.1);
        assert!(c.crew.allies.is_empty());
    }

    #[test]
    fn allies_leave_a_boss_alone_that_has_let_the_player_go() {
        let grid = room();
        let flow = Flow::default();
        // The room it keeps to is the east half of this one.
        let lair = Lair {
            tile: (6, 1),
            size: (9, 6),
            home: Vec2::new(10.5, 3.5),
        };
        let beside = Vec2::new(9.0, 3.5);
        let goes = |bond: Bond, kind: EnemyKind, mind: Mind, player_pos: Vec2| {
            let mut e = Enemy::new(kind, false, 1, lair.home);
            e.mind = mind;
            let at = Around {
                grid: &grid,
                flow: &flow,
                solids: &[],
                blocked: &[],
                traps: &[],
                player_pos,
                lair: Some(lair),
                forward: Vec2::X,
                dt: DT,
            };
            quarry(bond, beside, &[e], &at).is_some()
        };
        let (inside, outside) = (Vec2::new(8.0, 3.5), Vec2::new(4.0, 3.5));
        assert!(lair.holds(inside) && !lair.holds(outside));
        let raised = Bond::Raised { left: 9.0 };
        let deckhand = Bond::Deckhand { inspired: false };
        let home = Mind::Returning { t: 1.0 };
        for bond in [raised, deckhand] {
            for boss in EnemyKind::ALL.into_iter().filter(|k| k.is_boss()) {
                // In its room with the player it is an enemy like any other,
                // until it is on its way back.
                assert!(goes(bond, boss, Mind::Chasing, inside), "{boss:?}");
                assert!(!goes(bond, boss, home, inside), "{boss:?}");
                for mind in [Mind::Idle, Mind::Chasing, home] {
                    assert!(!goes(bond, boss, mind, outside), "{boss:?} {mind:?}");
                }
            }
            // What it called up is not held to the room, nor are they.
            assert!(goes(bond, EnemyKind::Skeleton, Mind::Chasing, outside));
        }
        // The raised will still wake one that waits, with the player there.
        assert!(goes(raised, EnemyKind::Lord, Mind::Idle, inside));
        assert!(!goes(deckhand, EnemyKind::Lord, Mind::Idle, inside));
    }

    #[test]
    fn what_the_player_wears_has_the_raised_and_a_deckhand_hit_harder() {
        use crate::modifiers::{Modifier, test_support as worn};
        // What the first blow of an ally's takes from an enemy.
        let blow = |class: Class, t: Option<Trait>, power: u32| {
            let mut world = World::with_trait(Run::new(3), class, t);
            worn::wear(&mut world.character, &[(Modifier::Companions, power)]);
            world.apply_gear();
            let mut c = Combat::new();
            c.fighter = world.combat.fighter;
            if t == Some(Trait::Captain) {
                c.fighter.captain = Some(1);
                wait(&mut c, ME, 1.5);
            } else {
                test_support::raise(&mut c, EnemyKind::Skeleton, ME + Vec2::X, 60.0);
            }
            assert_eq!(c.crew.allies.len(), 1);
            let mut e = foe(Vec2::new(5.5, 3.5));
            e.mind = Mind::Chasing;
            e.stats.damage = 0.0;
            e.health = 1.0e4;
            c.enemies.push(e);
            for _ in 0..600 {
                wait(&mut c, ME, DT);
                if c.enemies[0].health < 1.0e4 {
                    break;
                }
            }
            1.0e4 - c.enemies[0].health
        };
        let cap = Modifier::Companions.def().cap;
        let share = 1.0 + worn::most(Modifier::Companions);
        for (class, t) in [
            (Class::Necromancer, None),
            (Class::Swashbuckler, Some(Trait::Captain)),
        ] {
            let (plain, harder) = (blow(class, t, 0), blow(class, t, cap));
            assert!(plain > 0.0, "{class:?}");
            let grown = harder / plain;
            assert!((grown - share).abs() < 0.01, "{class:?}: {grown}");
        }
    }

    #[test]
    fn a_pack_hits_the_staggered_harder_and_is_told_of_only_then() {
        // What the first blow of an ally's takes, and how often Pack was told
        // of by then.
        let blow = |captain: bool, pack: f32, reeling: bool| {
            let mut c = Combat::new();
            c.fighter.gear.pack = pack;
            c.fighter.companions = 1.5;
            if captain {
                c.fighter.captain = Some(1);
                wait(&mut c, ME, 1.5);
            } else {
                test_support::raise(&mut c, EnemyKind::Skeleton, ME + Vec2::X, 60.0);
            }
            let mut e = foe(Vec2::new(5.5, 3.5));
            (e.health, e.stats.damage) = (1.0e4, 0.0);
            e.mind = if reeling {
                Mind::Staggered {
                    t: 0.0,
                    length: 60.0,
                }
            } else {
                Mind::Chasing
            };
            c.enemies.push(e);
            let mut events = Vec::new();
            for _ in 0..600 {
                events.extend(wait(&mut c, ME, DT));
                if c.enemies[0].health < 1.0e4 {
                    break;
                }
            }
            let enchant = Enchant::Pack;
            let told = events.iter().filter(|e| **e == Event::Proc { enchant });
            (1.0e4 - c.enemies[0].health, told.count())
        };
        for captain in [false, true] {
            let (plain, silent) = blow(captain, 0.0, true);
            let (harder, told) = blow(captain, 0.5, true);
            assert!(plain > 0.0 && (harder / plain - 1.5).abs() < 0.01);
            assert_eq!((silent, told), (0, 1));
            // One on its feet is hit no harder.
            assert_eq!(blow(captain, 0.5, false), blow(captain, 0.0, false));
            assert_eq!(blow(captain, 0.5, false).1, 0);
        }
    }

    #[test]
    fn a_landed_swing_has_the_deckhand_strike_twice() {
        // From one blow of its to the next, inspired or not.
        let gap = |inspired: bool| {
            let mut c = Combat::new();
            c.fighter.captain = Some(1);
            wait(&mut c, ME, 1.5);
            let mut e = foe(Vec2::new(5.5, 3.5));
            e.mind = Mind::Staggered {
                t: 0.0,
                length: 60.0,
            };
            e.health = 1.0e6;
            c.enemies.push(e);
            let mut blows = Vec::new();
            for tick in 0..600 {
                let events = wait(&mut c, ME, DT);
                if events.iter().any(|e| matches!(e, Event::AllyBlow { .. })) {
                    blows.push(tick);
                }
                if inspired && blows.is_empty() {
                    c.crew.inspire();
                }
            }
            (blows[1] - blows[0]) as f32 * DT
        };
        let (plain, inspired) = (gap(false), gap(true));
        assert!(inspired < plain * 0.5, "{inspired} against {plain}");
    }

    #[test]
    fn only_a_necromancer_raises_and_only_a_captain_has_a_deckhand() {
        for class in Class::ALL {
            let world = World::with_class(Run::new(3), class);
            let raises = world.combat.fighter.raises;
            assert_eq!(raises.is_some(), class == Class::Necromancer, "{class:?}");
        }
        for t in Trait::ALL {
            let mut world = World::with_trait(Run::new(3), t.class(), Some(t));
            world.combat.enemies.clear();
            for _ in 0..90 {
                world.tick(&engine::InputState::default(), DT);
            }
            let has = world.combat.crew.allies.len();
            assert_eq!(has, usize::from(t == Trait::Captain), "{t:?}");
        }
    }

    #[test]
    fn a_gravelord_commands_elites_and_meets_more_of_them_for_less_intelligence() {
        let of = |t| World::with_trait(Run::at_depth(9, 6), Class::Necromancer, t);
        let (plain, lord) = (of(None), of(Some(Trait::Gravelord)));
        let mind = |w: &World| w.character.attributes().get(Attribute::Intelligence);
        assert_eq!(mind(&plain) - mind(&lord), 7);
        let raises = |w: &World| w.combat.fighter.raises.unwrap();
        assert_eq!((raises(&plain).most, raises(&plain).elite), (3, 0.0));
        assert_eq!((raises(&lord).most, raises(&lord).elite), (1, 0.25));
        let elites = |t| -> usize {
            (0..20)
                .map(|seed| {
                    let w = World::with_trait(Run::at_depth(seed, 6), Class::Necromancer, t);
                    w.combat.enemies.iter().filter(|e| e.elite).count()
                })
                .sum()
        };
        let (few, many) = (elites(None), elites(Some(Trait::Gravelord)));
        assert!(many as f32 > few as f32 * 1.2, "{many} against {few}");
    }

    #[test]
    fn a_necromancer_s_own_blow_calls_the_slain() {
        let mut c = Combat::new();
        c.fighter.raises = Some(RAISING);
        c.fighter.weapon = SWORD;
        assert_eq!(c.fighter.weapon.attack, Attack::Melee);
        let mut weak = foe(ME + Vec2::new(0.0, -0.9));
        weak.health = 1.0;
        c.enemies.push(weak);
        let (mut pos, mut events) = (ME, Vec::new());
        for i in 0..150 {
            let controls = if i == 0 {
                Controls::tap(true)
            } else {
                Controls::default()
            };
            c.tick(&room(), &mut pos, Vec2::NEG_Y, controls, DT, &mut events);
        }
        assert!(events.iter().any(|e| matches!(e, Event::EnemyDied { .. })));
        assert!(events.iter().any(|e| matches!(e, Event::AllyRose { .. })));
    }
}
