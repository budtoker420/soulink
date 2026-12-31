//! The Necromancer's skills: Death Mark and Unbind (spec 4.6): what each does as it
//! lands and whatever it leaves running after, with its tests. The fight
//! calls in here from its own seams ([`Combat::land_skill`] and
//! [`Combat::lacking`] first of all).
//!
//! Both are about the raised ([`crate::allies`]). A Death Mark chooses who
//! gets up: the one marked is hurt more by every blow, the raised go for it
//! before anyone else, and when it falls it rises for certain, by whoever's
//! hand it fell. Unbind spends them: every one of the raised bursts where
//! it stands, and what that slays is the Necromancer's own kill, so it may
//! rise in its turn.

use super::rules::{Deed, Does, Twist};
use super::*;
use crate::allies::{Ally, Bond, Slain};

/// Death Mark: how far off the one marked may stand, in tiles (to its
/// edge): as far as a staff's bolt flies.
pub const DEATH_MARK_RANGE: f32 = 9.0;
/// Death Mark: seconds the mark stays on one who does not fall.
pub const DEATH_MARK_TIME: f32 = 8.0;
/// Death Mark: what every blow on the one marked is multiplied by, the
/// player's and the raised's alike. Poison is no blow.
pub const DEATH_MARK_HARM: f32 = 1.2;
/// Unbind: how far round one of the raised its burst reaches, in tiles (to
/// an enemy's edge).
pub const UNBIND_RADIUS: f32 = 1.8;
/// Unbind: each burst deals what this many seconds of attacking with the
/// weapon in hand would (as a Nova's is measured, see [`NOVA_CASTING`]).
pub const UNBIND_CASTING: f32 = 1.5;
/// Unbind: how many times as hard one raised as an elite bursts.
pub const UNBIND_ELITE: f32 = 1.5;
/// Unbind: tiles a burst drives an ordinary enemy whose footing it breaks,
/// and how hard it lands against that footing.
pub const UNBIND_KNOCKBACK: f32 = 0.8;
pub const UNBIND_IMPACT: f32 = 30.0;
/// Last Rites: how hard one whose time runs out bursts, as a share of an
/// Unbind's.
pub const RITES_SHARE: f32 = 0.5;
/// Champion: how many times the health and the blows of any other the one
/// that may stand has.
pub const CHAMPION: f32 = 3.0;
/// Blood Tithe: the share of what the raised deal that heals the player.
pub const TITHE: f32 = 0.25;
/// Procession: seconds each kill of theirs keeps all of the raised up.
pub const PROCESSION: f32 = 5.0;
/// Second Burial: the share of its health one gets up again with.
pub const REBURIED: f32 = 0.5;

impl Enemy {
    /// Whether a Death Mark is on it.
    pub fn is_marked(&self) -> bool {
        self.marked > 0.0
    }

    /// What a blow on it is multiplied by for the mark on it: 1 with none.
    pub(super) fn marked_harm(&self) -> f32 {
        if self.is_marked() {
            DEATH_MARK_HARM
        } else {
            1.0
        }
    }
}

impl Fighter {
    /// What the health and the blows of the raised are multiplied by.
    pub(crate) fn champion(&self) -> f32 {
        if self.has(Twist::Champion) {
            CHAMPION
        } else {
            1.0
        }
    }

    /// The time of one of the raised has run out at `at`: with Last Rites it
    /// bursts.
    pub(crate) fn last_rites(&mut self, at: Vec2, events: &mut Vec<Event>) {
        if self.has(Twist::LastRites) {
            self.tell(Twist::LastRites, Some(at), events);
            self.knack.deeds.push(Deed {
                does: Does::Burst(UNBIND_RADIUS, UNBIND_CASTING * RITES_SHARE),
                at: Some(at),
                dir: Vec2::ZERO,
                delay: 0.0,
            });
        }
    }

    /// A blow of one of the raised has taken `dealt` health from `enemy`,
    /// which stood as `foe` before it: what the rules make of that. Returns
    /// the seconds it keeps all of the raised up for.
    pub(crate) fn served(
        &mut self,
        enemy: &mut Enemy,
        foe: Foe,
        dealt: f32,
        events: &mut Vec<Event>,
    ) -> f32 {
        let slew = !enemy.is_alive();
        let at = Some(enemy.pos);
        if self.has(Twist::BloodTithe) && self.heal(dealt * TITHE) {
            self.tell(Twist::BloodTithe, at, events);
        }
        for (when, so) in [(When::RaisedHit, true), (When::RaisedSlew, slew)] {
            if so {
                let told = Told {
                    foe: Some((&mut *enemy, foe)),
                    damage: dealt,
                    ..Told::ALONE
                };
                self.moment(when, told, events);
            }
        }
        if slew && self.has(Twist::Procession) {
            self.tell(Twist::Procession, at, events);
            return PROCESSION;
        }
        0.0
    }
}

impl Combat {
    /// Whether a Death Mark has no one to fall on: nobody looked at within
    /// [`DEATH_MARK_RANGE`] (see [`Combat::aimed_at`]).
    pub(super) fn death_mark_lacking(
        &self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
    ) -> bool {
        self.aimed_at(grid, from, forward, DEATH_MARK_RANGE)
            .is_none()
    }

    /// A Death Mark lands: the enemy looked at is marked for
    /// [`DEATH_MARK_TIME`], and whoever bore the mark before bears it no
    /// longer, for there is one mark at a time. It is no blow: it does no
    /// harm, and one that had not noticed the player has not noticed this.
    /// If the one looked at has gone since the key was pressed it comes to
    /// nothing.
    pub(crate) fn death_mark(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let Some(i) = self.aimed_at(grid, from, forward, DEATH_MARK_RANGE) else {
            return;
        };
        for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
            e.marked = 0.0;
        }
        let e = &mut self.enemies[i];
        e.marked = DEATH_MARK_TIME;
        events.push(Event::Marked {
            kind: e.kind,
            pos: e.pos,
        });
    }

    /// Runs every mark `dt` seconds on. One on a body already fallen keeps
    /// until it has been called for ([`Combat::claim_the_marked`]).
    pub(super) fn tick_marks(&mut self, dt: f32) {
        for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
            e.marked = (e.marked - dt).max(0.0);
        }
    }

    /// Calls for every enemy that has fallen with a mark on it, by whoever's
    /// hand: the player's own blow, one of the raised's, or anything else
    /// that was the death of it. Each is one of the slain who rises for
    /// certain ([`Slain::certain`]), if it is one that can get up at all and
    /// the player is one who raises. A blow of the player's own has already
    /// put it among the slain, and it is not put there twice.
    ///
    /// With Contagion worn, that share of the time the mark had left goes on
    /// to whoever is nearest ([`crate::poison::next_to_catch`]): the sooner
    /// one falls the longer the next bears it, and less each time.
    pub(crate) fn claim_the_marked(&mut self, grid: &impl TileGrid, events: &mut Vec<Event>) {
        for i in 0..self.enemies.len() {
            let e = &mut self.enemies[i];
            if e.is_alive() || !e.is_marked() {
                continue;
            }
            let (pos, left) = (e.pos, std::mem::take(&mut e.marked));
            let share = self.fighter.gear.contagion;
            if share > 0.0
                && let Some(next) = crate::poison::next_to_catch(&self.enemies, grid, pos)
            {
                let next = &mut self.enemies[next];
                next.marked = left * share;
                events.push(Event::Proc {
                    enchant: Enchant::Contagion,
                });
                events.push(Event::Marked {
                    kind: next.kind,
                    pos: next.pos,
                });
            }
            let e = &self.enemies[i];
            if self.fighter.raises.is_none() {
                continue;
            }
            let Some(body) = Slain::of(e) else {
                continue;
            };
            let same = |s: &Slain| s.seed == body.seed && s.pos == body.pos;
            match self.fighter.slain.iter_mut().find(|s| same(s)) {
                Some(already) => already.certain = true,
                None => self.fighter.slain.push(Slain {
                    certain: true,
                    ..body
                }),
            }
        }
    }

    /// Whether an Unbind has no one to be done to: none of the raised
    /// standing.
    pub(super) fn unbind_lacking(&self) -> bool {
        !self.crew.allies.iter().any(bound)
    }

    /// An Unbind lands: every one of the raised bursts where it stands, and
    /// is gone. Each burst reaches [`UNBIND_RADIUS`] round it: every enemy
    /// there and in its plain sight takes what [`UNBIND_CASTING`] seconds
    /// of attacking with the weapon in hand would deal
    /// ([`UNBIND_ELITE`] times that from one raised as an elite), and is
    /// driven straight away from it. One caught by two takes both. To the
    /// worn enchants each is a blast, as a Nova's is, and what it slays the
    /// player has slain by their own blow, so it may rise. Props in a burst
    /// are struck as a bolt's blast strikes them. A deckhand is not one of
    /// the raised and is left as it is.
    pub(super) fn unbind(&mut self, grid: &impl TileGrid, events: &mut Vec<Event>) {
        let weapon = self.fighter.weapon;
        let attack = (weapon.windup + weapon.recover).max(0.05);
        let damage = weapon.damage / attack * UNBIND_CASTING;
        let mut bursts = Vec::new();
        // Second Burial: an elite of them if there is one, else whoever had
        // longest to go.
        let left = |a: &Ally| match a.bond {
            Bond::Raised { left } => left,
            Bond::Deckhand { .. } => 0.0,
        };
        let again = (self.fighter.has(Twist::SecondBurial))
            .then(|| {
                let standing = self.crew.allies.iter().filter(|a| bound(a));
                standing.max_by(|a, b| {
                    let rank = a.body.elite.cmp(&b.body.elite);
                    rank.then(left(a).total_cmp(&left(b)))
                })
            })
            .flatten()
            .cloned();
        if let Some(ally) = again {
            self.crew.bury_again(&ally, REBURIED);
            self.fighter
                .tell(Twist::SecondBurial, Some(ally.body.pos), events);
        }
        let slain = self.fighter.slain.len();
        for ally in self.crew.allies.iter_mut().filter(|a| bound(a)) {
            let body = &mut ally.body;
            body.mind = Mind::Dying { t: 0.0 };
            let share = if body.elite { UNBIND_ELITE } else { 1.0 };
            bursts.push((body.kind, body.pos, damage * share));
        }
        let mut caught = false;
        for (kind, at, damage) in bursts {
            events.push(Event::AllyBurst { kind, pos: at });
            for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                let offset = e.pos - at;
                if offset.length() - e.stats.radius > UNBIND_RADIUS
                    || !line_of_sight(grid, at, e.pos)
                {
                    continue;
                }
                let blow = Blow {
                    damage,
                    dir: offset.try_normalize().unwrap_or(Vec2::NEG_Y),
                    knockback: UNBIND_KNOCKBACK,
                    impact: UNBIND_IMPACT,
                };
                caught |= !e.is_beyond_harm();
                strike_as(&mut self.fighter, grid, e, blow, Hit::Blast, events);
            }
            for i in 0..self.props.len() {
                let prop = &self.props[i];
                if prop.stands()
                    && prop.pos.distance(at) - prop.radius() <= UNBIND_RADIUS
                    && line_of_sight(grid, at, prop.pos)
                {
                    self.strike_prop(i, 1, events);
                }
            }
        }
        // To Grave Cold, one unbound has fallen.
        self.fighter.moment(When::RaisedFell, Told::ALONE, events);
        // No Rest: each it slew gets up, as many as there is room for.
        if self.fighter.has(Twist::NoRest) {
            let most = self.fighter.raises.map_or(0, |r| r.most);
            let room = most.saturating_sub(self.crew.raised());
            for body in self.fighter.slain.iter_mut().skip(slain).take(room) {
                body.certain = true;
            }
            if self.fighter.slain.len() > slain && room > 0 {
                self.fighter.tell(Twist::NoRest, None, events);
            }
        }
        // All of it is one hit to Flurry, however many burst and whoever
        // they caught; bursts that caught nobody are no miss.
        if caught {
            self.fighter.flurry_hit(events);
        }
    }
}

/// Whether `ally` is one of the raised and still standing: what an Unbind
/// bursts.
pub(super) fn bound(ally: &crate::allies::Ally) -> bool {
    ally.body.is_alive() && matches!(ally.bond, Bond::Raised { .. })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        allies::{Harm, Raising, test_support::raise},
        combat::rules::{self, tests::told},
        grid::AsciiGrid,
        poison::Lasting,
    };

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;
    /// The middle of the [`hall`].
    const HERE: Vec2 = Vec2::new(6.5, 6.5);
    /// One who raises whatever they slay, three at a time, for ten seconds.
    const RAISING: Raising = Raising {
        chance: 1.0,
        most: 3,
        life: 10.0,
        elite: 0.0,
    };
    /// One whose slain never get up of themselves.
    const BARREN: Raising = Raising {
        chance: 0.0,
        ..RAISING
    };

    /// An open hall, eleven tiles each way inside its walls.
    fn hall() -> AsciiGrid {
        let wall = "#############";
        let row = "#...........#";
        let mut rows = vec![wall];
        rows.extend([row; 11]);
        rows.push(wall);
        AsciiGrid::new(&rows)
    }

    fn staff() -> Weapon {
        Weapon::of(WeaponKind::Staff, 12.0)
    }

    /// A Necromancer's fight, staff in hand, against `enemies`.
    fn fight(raising: Raising, enemies: &[(EnemyKind, Vec2)]) -> Combat {
        let mut c = Combat::new();
        c.fighter.weapon = staff();
        c.fighter.raises = Some(raising);
        for (n, &(kind, pos)) in enemies.iter().enumerate() {
            let mut e = Enemy::new(kind, false, 1, pos);
            e.loot_seed = 100 + n as u64;
            c.enemies.push(e);
        }
        c
    }

    /// Lands `skill` this instant with the player at [`HERE`], facing north.
    fn land(c: &mut Combat, g: &AsciiGrid, skill: Skill) -> Vec<Event> {
        let (mut pos, mut events) = (HERE, Vec::new());
        c.land_skill(g, skill, &mut pos, NORTH, Controls::default(), &mut events);
        assert_eq!(pos, HERE, "{skill:?} moved the player");
        events
    }

    /// `seconds` of the fight with the player standing at [`HERE`] and
    /// touching nothing.
    fn wait(c: &mut Combat, g: &AsciiGrid, seconds: f32) -> Vec<Event> {
        let (mut pos, mut events) = (HERE, Vec::new());
        for _ in 0..(seconds / DT).round() as u32 {
            c.tick(g, &mut pos, NORTH, Controls::default(), DT, &mut events);
        }
        events
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    fn rose(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::AllyRose { .. }))
    }

    /// A blow of `damage` on the enemy at `index`, from the south.
    fn hit(c: &mut Combat, g: &AsciiGrid, index: usize, damage: f32) -> f32 {
        let blow = Blow {
            damage,
            dir: NORTH,
            knockback: 0.0,
            impact: 0.0,
        };
        strike(g, &mut c.enemies[index], blow, &mut Vec::new())
    }

    #[test]
    fn a_death_mark_falls_on_the_one_looked_at_and_on_one_at_a_time() {
        let g = hall();
        let (ahead, aside) = (HERE + NORTH * 4.0, HERE + Vec2::X * 3.0);
        let mut c = fight(
            RAISING,
            &[(EnemyKind::Skeleton, ahead), (EnemyKind::Ghoul, aside)],
        );
        assert!(!c.lacking(&g, Skill::DeathMark, HERE, NORTH));
        let events = land(&mut c, &g, Skill::DeathMark);
        assert_eq!(
            events,
            [
                Event::SkillLanded {
                    skill: Skill::DeathMark,
                    pos: HERE
                },
                Event::Marked {
                    kind: EnemyKind::Skeleton,
                    pos: ahead
                },
            ]
        );
        assert_eq!(c.enemies[0].marked, DEATH_MARK_TIME);
        assert!(!c.enemies[1].is_marked());
        // It is no blow: no harm done, and nobody roused.
        assert_eq!(c.enemies[0].health, c.enemies[0].stats.max_health);
        assert_eq!(c.enemies[0].mind, Mind::Idle);
        // Looking at the other, the mark moves to it.
        let (mut pos, mut events) = (HERE, Vec::new());
        let east = Controls::default();
        c.land_skill(&g, Skill::DeathMark, &mut pos, Vec2::X, east, &mut events);
        assert!(!c.enemies[0].is_marked() && c.enemies[1].is_marked());
    }

    #[test]
    fn a_black_candle_marks_whoever_is_looked_at_for_anyone() {
        use crate::{
            items::{Class, Consumable, Place},
            potions::{Drink, on_the_belt},
            run::Run,
            world::World,
        };
        for class in Class::ALL {
            let mut world = World::with_class(Run::new(1), class);
            let fighter = &mut world.combat.fighter;
            (fighter.mana, fighter.cooldowns) = (0.0, [5.0; SLOTS]);
            let (pos, forward) = (world.player.pos, world.player.forward());
            let light = |world: &mut World| {
                on_the_belt(world, Consumable::BlackCandle);
                let got = world.drink_belt(0);
                let left = world.character.inventory.get(Place::Belt(0));
                assert_eq!(left.is_none(), matches!(got, Drink::Drank(_)), "{got:?}");
                got
            };
            world.combat.enemies.clear();
            let nobody = Drink::Refused("There is no one there to mark");
            assert_eq!(light(&mut world), nobody);
            // A boss, whom nothing about it spares, and another behind them.
            world.combat.enemies = [
                (EnemyKind::Lord, pos + forward * 0.8),
                (EnemyKind::Skeleton, pos - forward * 0.8),
            ]
            .map(|(kind, at)| Enemy::new(kind, false, 1, at))
            .to_vec();
            world.combat.enemies[1].marked = 3.0;
            assert!(matches!(light(&mut world), Drink::Drank(_)), "{class:?}");
            let marks: Vec<f32> = world.combat.enemies.iter().map(|e| e.marked).collect();
            assert_eq!(marks, [DEATH_MARK_TIME, 0.0], "one mark at a time");
            assert_eq!(world.combat.enemies[0].mind, Mind::Idle);
            let marked = Drink::Refused("They are marked already");
            assert_eq!(light(&mut world), marked);
            // The skill waits as long as it did, and no mana was asked for.
            let fighter = &mut world.combat.fighter;
            assert_eq!((fighter.mana, fighter.cooldowns), (0.0, [5.0; SLOTS]));
            // Whoever falls with it rises for a Necromancer and no one else.
            world.combat.enemies[1].marked = DEATH_MARK_TIME;
            world.combat.enemies[1].mind = Mind::Dying { t: 0.0 };
            let floor = &world.floor;
            world.combat.claim_the_marked(floor, &mut Vec::new());
            let slain = &world.combat.fighter.slain;
            let rises = slain.iter().filter(|s| s.certain).count();
            assert_eq!(rises, usize::from(class == Class::Necromancer), "{class:?}");
            world.combat.enemies[0].marked = 0.0;
            world.combat.fighter.health = 0.0;
            assert_eq!(light(&mut world), Drink::Refused("You are dead"));
        }
    }

    #[test]
    fn a_death_mark_with_no_one_looked_at_is_lacking() {
        let g = hall();
        // Nobody at all; somebody behind; somebody too far off; somebody
        // behind a wall.
        let mut c = fight(RAISING, &[]);
        assert!(c.lacking(&g, Skill::DeathMark, HERE, NORTH));
        c.enemies.push(Enemy::new(
            EnemyKind::Skeleton,
            false,
            1,
            HERE - NORTH * 3.0,
        ));
        assert!(c.lacking(&g, Skill::DeathMark, HERE, NORTH));
        assert!(!c.lacking(&g, Skill::DeathMark, HERE, -NORTH));
        let long = AsciiGrid::new(&[
            "##################",
            "#................#",
            "#........#.......#",
            "##################",
        ]);
        let at = Vec2::new(1.5, 1.5);
        let mut c = fight(RAISING, &[(EnemyKind::Skeleton, at + Vec2::X * 12.0)]);
        assert!(c.lacking(&long, Skill::DeathMark, at, Vec2::X));
        c.enemies[0].pos = at + Vec2::X * (DEATH_MARK_RANGE - 0.5);
        assert!(!c.lacking(&long, Skill::DeathMark, at, Vec2::X));
        let low = Vec2::new(1.5, 2.5);
        c.enemies[0].pos = Vec2::new(12.5, 2.5);
        assert!(c.lacking(&long, Skill::DeathMark, low, Vec2::X));
        // Landed with nobody there, it comes to nothing and says only that
        // it landed.
        c.enemies.clear();
        assert_eq!(land(&mut c, &g, Skill::DeathMark).len(), 1);
    }

    #[test]
    fn the_marked_are_hurt_more_by_every_blow_until_the_mark_runs_out() {
        let g = hall();
        let mut c = fight(RAISING, &[(EnemyKind::Brute, HERE + NORTH * 3.0)]);
        // Roused by the first blow, it must not be the death of the player
        // before the mark has run out.
        (c.fighter.health, c.fighter.max_health) = (1e6, 1e6);
        let plain = hit(&mut c, &g, 0, 10.0);
        land(&mut c, &g, Skill::DeathMark);
        let marked = hit(&mut c, &g, 0, 10.0);
        assert!((marked - plain * DEATH_MARK_HARM).abs() < 1e-4, "{marked}");
        // The mark runs down, and is gone when its time is.
        wait(&mut c, &g, DEATH_MARK_TIME - 1.0);
        assert!(c.enemies[0].is_marked());
        wait(&mut c, &g, 1.5);
        assert!(!c.enemies[0].is_marked());
        let after = hit(&mut c, &g, 0, 10.0);
        assert!((after - plain).abs() < 1e-4, "{after}");
    }

    #[test]
    fn one_slain_with_the_mark_on_it_rises_for_certain_by_whoever_s_hand() {
        let g = hall();
        let at = HERE + NORTH * 3.0;
        // Unmarked, one whose slain never get up stays down.
        let mut c = fight(BARREN, &[(EnemyKind::Skeleton, at)]);
        let blow = Blow {
            damage: 1e6,
            dir: NORTH,
            knockback: 0.0,
            impact: 0.0,
        };
        let how = Hit::Shot;
        strike_as(
            &mut c.fighter,
            &g,
            &mut c.enemies[0],
            blow,
            how,
            &mut vec![],
        );
        assert_eq!(rose(&wait(&mut c, &g, 2.0)), 0);
        // Marked, it gets up: slain by the player's own blow,
        let mut c = fight(BARREN, &[(EnemyKind::Skeleton, at)]);
        land(&mut c, &g, Skill::DeathMark);
        strike_as(
            &mut c.fighter,
            &g,
            &mut c.enemies[0],
            blow,
            how,
            &mut vec![],
        );
        assert_eq!(rose(&wait(&mut c, &g, 2.0)), 1);
        assert_eq!(c.crew.allies.len(), 1);
        // or by anything else that was the death of it, and once only.
        let mut c = fight(BARREN, &[(EnemyKind::Skeleton, at)]);
        land(&mut c, &g, Skill::DeathMark);
        strike(&g, &mut c.enemies[0], blow, &mut vec![]);
        assert_eq!(rose(&wait(&mut c, &g, 2.0)), 1);
        assert_eq!(c.crew.allies.len(), 1);
        // Nobody rises for one who does not raise.
        let mut c = fight(BARREN, &[(EnemyKind::Skeleton, at)]);
        c.fighter.raises = None;
        land(&mut c, &g, Skill::DeathMark);
        strike(&g, &mut c.enemies[0], blow, &mut vec![]);
        assert_eq!(rose(&wait(&mut c, &g, 2.0)), 0);
    }

    #[test]
    fn contagion_hands_the_mark_on_and_the_next_rises_too() {
        let g = hall();
        let (first, second) = (HERE + NORTH * 3.0, HERE + NORTH * 3.0 + Vec2::X * 1.5);
        let foes = [(EnemyKind::Skeleton, first), (EnemyKind::Skeleton, second)];
        let mut c = fight(BARREN, &foes);
        c.fighter.gear.contagion = 0.5;
        land(&mut c, &g, Skill::DeathMark);
        assert!(c.enemies[0].is_marked() && !c.enemies[1].is_marked());
        hit(&mut c, &g, 0, 1e6);
        let events = wait(&mut c, &g, DT);
        let left = c.enemies[1].marked;
        assert!((left - 0.5 * DEATH_MARK_TIME).abs() < 0.05, "{left}");
        // Told once, just before the mark it left is.
        let at = events.iter().position(|e| {
            *e == Event::Proc {
                enchant: Enchant::Contagion,
            }
        });
        let marked = &events[at.expect("told of") + 1];
        assert!(matches!(marked, Event::Marked { pos, .. } if pos.distance(second) < 0.1));
        hit(&mut c, &g, 1, 1e6);
        assert_eq!(rose(&wait(&mut c, &g, 2.0)), 2);
        // Without it, the mark dies with whoever bore it.
        let mut c = fight(BARREN, &foes);
        land(&mut c, &g, Skill::DeathMark);
        hit(&mut c, &g, 0, 1e6);
        wait(&mut c, &g, DT);
        assert!(!c.enemies[1].is_marked());
    }

    #[test]
    fn a_marked_boss_is_hurt_more_but_stays_down() {
        let g = hall();
        let mut c = fight(RAISING, &[(EnemyKind::Lord, HERE + NORTH * 3.0)]);
        let plain = hit(&mut c, &g, 0, 10.0);
        land(&mut c, &g, Skill::DeathMark);
        assert!(c.enemies[0].is_marked());
        assert!(hit(&mut c, &g, 0, 10.0) > plain);
        hit(&mut c, &g, 0, 1e6);
        assert_eq!(rose(&wait(&mut c, &g, 2.0)), 0);
        assert!(c.crew.allies.is_empty());
    }

    #[test]
    fn a_marked_one_rises_past_the_most_that_may_stand_and_the_oldest_makes_room() {
        let g = hall();
        let one = Raising { most: 1, ..BARREN };
        let mut c = fight(one, &[(EnemyKind::Skeleton, HERE + NORTH * 3.0)]);
        raise(&mut c, EnemyKind::Ghoul, HERE + Vec2::X * 2.0, 6.0);
        assert_eq!(c.crew.allies.len(), 1);
        land(&mut c, &g, Skill::DeathMark);
        hit(&mut c, &g, 0, 1e6);
        let events = wait(&mut c, &g, 2.0);
        assert_eq!(rose(&events), 1);
        // The ghoul fell to make room for it.
        assert_eq!(count(&events, |e| matches!(e, Event::AllyFell { .. })), 1);
        let kinds: Vec<EnemyKind> = c.crew.allies.iter().map(|a| a.body.kind).collect();
        assert_eq!(kinds, [EnemyKind::Skeleton]);
    }

    #[test]
    fn the_raised_go_for_the_marked_before_a_nearer_enemy() {
        let g = hall();
        let (near, far) = (HERE + Vec2::new(2.0, -1.0), HERE + Vec2::new(-1.0, -4.0));
        let mut c = fight(BARREN, &[(EnemyKind::Brute, near), (EnemyKind::Brute, far)]);
        for e in &mut c.enemies {
            e.mind = Mind::Chasing;
        }
        raise(&mut c, EnemyKind::Skeleton, HERE + Vec2::X * 1.5, 10.0);
        c.enemies[1].marked = DEATH_MARK_TIME;
        wait(&mut c, &g, 0.5);
        let ally = &c.crew.allies[0].body;
        let toward = (c.enemies[1].pos - ally.pos).normalize();
        assert!(ally.facing().dot(toward) > 0.9, "{:?}", ally.facing());
    }

    #[test]
    fn unbind_bursts_every_one_of_the_raised_and_what_it_slays_may_rise() {
        let g = hall();
        let (left, right) = (HERE + Vec2::new(-3.0, -2.0), HERE + Vec2::new(3.0, -2.0));
        let off = Vec2::new(0.0, -1.0);
        let mut c = fight(
            RAISING,
            &[
                (EnemyKind::Skeleton, left + off),
                (EnemyKind::Skeleton, right + off),
                (EnemyKind::Skeleton, HERE + NORTH * 5.0),
            ],
        );
        assert!(c.lacking(&g, Skill::Unbind, HERE, NORTH));
        raise(&mut c, EnemyKind::Skeleton, left, 5.0);
        raise(&mut c, EnemyKind::Ghoul, right, 5.0);
        assert!(!c.lacking(&g, Skill::Unbind, HERE, NORTH));
        for e in &mut c.enemies[..2] {
            e.health = 1.0;
        }
        let events = land(&mut c, &g, Skill::Unbind);
        let burst = |e: &Event| matches!(e, Event::AllyBurst { .. });
        assert_eq!(count(&events, burst), 2);
        assert_eq!(count(&events, |e| matches!(e, Event::EnemyDied { .. })), 2);
        // Out of both bursts, the third is not touched.
        assert_eq!(c.enemies[2].health, c.enemies[2].stats.max_health);
        // They are gone, with nothing left to unbind,
        assert!(c.lacking(&g, Skill::Unbind, HERE, NORTH));
        // and what they slew was the player's own kill, and gets up.
        let events = wait(&mut c, &g, 2.0);
        assert_eq!(rose(&events), 2);
        assert!(!c.lacking(&g, Skill::Unbind, HERE, NORTH));
    }

    #[test]
    fn a_burst_deals_a_while_of_the_weapon_s_work_and_an_elite_s_more() {
        let g = hall();
        let at = HERE + NORTH * 3.0;
        let dealt = |elite: bool, weapon: Weapon| {
            let mut c = fight(BARREN, &[(EnemyKind::Brute, at + Vec2::X)]);
            c.fighter.weapon = weapon;
            raise(&mut c, EnemyKind::Skeleton, at, 5.0);
            c.crew.allies[0].body.elite = elite;
            land(&mut c, &g, Skill::Unbind);
            c.enemies[0].stats.max_health - c.enemies[0].health
        };
        let weapon = staff();
        let want = weapon.damage / (weapon.windup + weapon.recover) * UNBIND_CASTING;
        assert!((dealt(false, weapon) - want).abs() < 1e-3);
        assert!((dealt(true, weapon) - want * UNBIND_ELITE).abs() < 1e-3);
        // Whatever is in hand will do, and it goes by that.
        assert!(dealt(false, SWORD) > 0.0);
        // Out of its reach, or behind a wall from it, nothing is caught.
        let mut c = fight(BARREN, &[(EnemyKind::Brute, at + Vec2::X * 3.5)]);
        raise(&mut c, EnemyKind::Skeleton, at, 5.0);
        land(&mut c, &g, Skill::Unbind);
        assert_eq!(c.enemies[0].health, c.enemies[0].stats.max_health);
    }

    #[test]
    fn unbind_leaves_a_deckhand_be_and_is_one_hit_to_flurry() {
        let g = hall();
        let at = HERE + NORTH * 3.0;
        let mut c = fight(
            BARREN,
            &[
                (EnemyKind::Brute, at + Vec2::X),
                (EnemyKind::Brute, at - Vec2::X),
            ],
        );
        c.fighter.gear.flurry = 0.05;
        c.fighter.captain = Some(1);
        wait(&mut c, &g, 0.1);
        assert_eq!(c.crew.allies.len(), 1, "the deckhand");
        assert!(c.lacking(&g, Skill::Unbind, HERE, NORTH));
        raise(&mut c, EnemyKind::Skeleton, at, 5.0);
        land(&mut c, &g, Skill::Unbind);
        assert_eq!(c.fighter.flurry, 1);
        let standing: Vec<bool> = c.crew.allies.iter().map(|a| a.body.is_alive()).collect();
        assert_eq!(standing, [true, false]);
    }

    /// A Necromancer's fight with the perks `keys`, staff in hand.
    fn with(keys: &[&str], raising: Raising) -> Combat {
        let mut c = rules::tests::fight(keys, WeaponKind::Staff);
        c.fighter.raises = Some(raising);
        (c.fighter.mana_regen, c.fighter.mana) = (0.0, 10.0);
        c.fighter.health = 100.0;
        c
    }

    fn standing(c: &Combat) -> Vec<&Ally> {
        c.crew.allies.iter().filter(|a| bound(a)).collect()
    }

    #[test]
    fn one_whose_time_runs_out_bursts_and_its_fall_heals() {
        let fall = |keys: &[&str]| {
            let mut c = with(keys, BARREN);
            raise(&mut c, EnemyKind::Skeleton, HERE + NORTH * 3.0, 0.1);
            let at = HERE + NORTH * 4.0;
            c.enemies.push(rules::tests::foe(EnemyKind::Skeleton, at));
            let events = rules::tests::go(&mut c, Controls::default(), 0.2);
            (c, events)
        };
        let (c, events) = fall(&["last-rites", "grave-cold"]);
        assert_eq!(told(&events, "last-rites"), 1);
        assert_eq!(told(&events, "grave-cold"), 1);
        assert!((c.fighter.health - 110.0).abs() < 1e-3);
        // Half of what an Unbind's burst deals.
        let half = c.fighter.weapon_for(UNBIND_CASTING) * RITES_SHARE;
        let took = 1000.0 - c.enemies[0].health;
        assert!((took - half).abs() < 0.01, "{took}, not {half}");
        // Nobody bursts whose time was not up when they were cut down.
        let mut c = with(&["last-rites", "grave-cold"], BARREN);
        raise(&mut c, EnemyKind::Skeleton, HERE + NORTH * 3.0, 60.0);
        let wound = Harm {
            id: c.crew.allies[0].id,
            damage: 1.0e6,
        };
        c.crew.wound(wound, &mut Vec::new());
        let events = rules::tests::go(&mut c, Controls::default(), 0.2);
        assert_eq!(told(&events, "last-rites"), 0);
    }

    #[test]
    fn what_the_raised_do_pays_the_one_who_raised_them() {
        let keys = ["black-well", "blood-tithe", "grave-rot", "procession"];
        let serve = |keys: &[&str], health: f32| {
            let mut c = with(keys, BARREN);
            raise(&mut c, EnemyKind::Skeleton, HERE + NORTH * 3.0, 30.0);
            raise(&mut c, EnemyKind::Skeleton, HERE - NORTH * 3.0, 30.0);
            let at = HERE + NORTH * 4.0;
            let mut e = rules::tests::foe(EnemyKind::Skeleton, at);
            e.health = health;
            c.enemies.push(e);
            let mut events = Vec::new();
            let mut seconds = 0.0;
            while !events.iter().any(|e| matches!(e, Event::AllyBlow { .. })) {
                events.extend(rules::tests::go(&mut c, Controls::default(), DT));
                seconds += DT;
                assert!(seconds < 10.0, "it never struck");
            }
            let left = match c.crew.allies[1].bond {
                Bond::Raised { left } => left + seconds,
                Bond::Deckhand { .. } => unreachable!(),
            };
            (c, events, left)
        };
        // A blow that does not kill: a quarter of it heals, and it poisons.
        let (c, events, left) = serve(&keys, 1000.0);
        let dealt = 1000.0 - c.enemies[0].health;
        assert!(dealt > 0.0);
        let healed = c.fighter.health - 100.0;
        assert!((healed - dealt * TITHE).abs() < 0.05, "{healed} of {dealt}");
        assert!(c.enemies[0].ails.get(Lasting::Poison).is_some());
        assert_eq!(told(&events, "black-well") + told(&events, "procession"), 0);
        assert!((left - 30.0).abs() < 0.05, "{left}");
        // One that does: mana, and both of them stay the longer.
        let (c, events, left) = serve(&keys, 0.5);
        assert_eq!(told(&events, "black-well"), 1);
        assert!((c.fighter.mana - 20.0).abs() < 1e-3);
        assert!((left - 30.0 - PROCESSION).abs() < 0.05, "{left}");
        // And nothing of the kind untrained.
        let (c, _, _) = serve(&[], 1000.0);
        assert_eq!((c.fighter.health, c.fighter.mana), (100.0, 10.0));
        assert!(c.enemies[0].ails.get(Lasting::Poison).is_none());
    }

    #[test]
    fn black_tongue_poisons_the_marked_and_no_one_else() {
        for marked in [0.0, 8.0] {
            let mut c = with(&["black-tongue"], BARREN);
            c.fighter.mana = 100.0;
            let at = HERE + NORTH * 3.0;
            let mut e = rules::tests::foe(EnemyKind::Skeleton, at);
            e.marked = marked;
            c.enemies.push(e);
            rules::tests::go(&mut c, Controls::tap(true), 1.5);
            assert!(c.enemies[0].health < 1000.0);
            let poisoned = c.enemies[0].ails.get(Lasting::Poison).is_some();
            assert_eq!(poisoned, marked > 0.0);
        }
    }

    #[test]
    fn a_champion_has_the_health_and_the_blows_of_three() {
        let risen = |keys: &[&str]| {
            let mut c = with(keys, RAISING);
            let at = HERE + NORTH * 3.0;
            c.enemies
                .push(Enemy::new(EnemyKind::Skeleton, false, 1, at));
            c.enemies[0].marked = 1.0;
            hit(&mut c, &hall(), 0, 1.0e6);
            wait(&mut c, &hall(), DEATH_TIME + 0.1);
            let health = standing(&c)[0].body.stats.max_health;
            c.enemies.clear();
            c.enemies
                .push(rules::tests::foe(EnemyKind::Skeleton, HERE + NORTH * 4.0));
            for _ in 0..600 {
                wait(&mut c, &hall(), DT);
                if c.enemies[0].health < 1000.0 {
                    break;
                }
            }
            (health, 1000.0 - c.enemies[0].health)
        };
        let (plain, champion) = (risen(&[]), risen(&["champion"]));
        assert!(plain.1 > 0.0);
        assert!((champion.0 / plain.0 - CHAMPION).abs() < 0.01);
        assert!((champion.1 / plain.1 - CHAMPION).abs() < 0.05);
    }

    #[test]
    fn with_no_rest_what_unbind_slays_gets_up_while_there_is_room() {
        for (keys, most, up) in [(&["no-rest"][..], 3, 2), (&["no-rest"], 1, 1), (&[], 3, 0)] {
            let mut c = with(keys, Raising { most, ..BARREN });
            raise(&mut c, EnemyKind::Skeleton, HERE + NORTH * 3.0, 60.0);
            for x in [-0.8, 0.8] {
                let at = HERE + NORTH * 3.0 + Vec2::X * x;
                let mut e = rules::tests::foe(EnemyKind::Skeleton, at);
                e.health = 0.1;
                e.loot_seed = (x * 10.0 + 20.0) as u64;
                c.enemies.push(e);
            }
            let events = land(&mut c, &hall(), Skill::Unbind);
            assert_eq!(told(&events, "no-rest"), up.min(1));
            wait(&mut c, &hall(), DEATH_TIME + 0.2);
            assert_eq!(standing(&c).len(), up, "{keys:?}, {most} at most");
        }
    }

    #[test]
    fn a_second_burial_gives_one_of_the_unbound_back_at_half_health() {
        for (keys, up) in [(&["second-burial"][..], 1), (&[], 0)] {
            let mut c = with(keys, BARREN);
            for x in [-1.0, 1.0] {
                let at = HERE + NORTH * 3.0 + Vec2::X * x;
                raise(&mut c, EnemyKind::Skeleton, at, 60.0);
            }
            let events = land(&mut c, &hall(), Skill::Unbind);
            assert_eq!(told(&events, "second-burial"), up);
            wait(&mut c, &hall(), DEATH_TIME + 0.2);
            let back = standing(&c);
            assert_eq!(back.len(), up);
            for ally in back {
                let share = ally.body.health / ally.body.stats.max_health;
                assert!((share - REBURIED).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn a_marked_kill_takes_the_place_of_one_still_to_rise() {
        let mut c = with(&["second-burial"], Raising { most: 1, ..BARREN });
        raise(&mut c, EnemyKind::Skeleton, HERE + NORTH * 3.0, 60.0);
        let mut e = rules::tests::foe(EnemyKind::Skeleton, HERE + NORTH * 3.8);
        (e.health, e.marked) = (0.1, 5.0);
        c.enemies.push(e);
        let events = land(&mut c, &hall(), Skill::Unbind);
        assert_eq!(told(&events, "second-burial"), 1);
        assert!(!c.enemies[0].is_alive());
        wait(&mut c, &hall(), DEATH_TIME + 0.2);
        assert_eq!(standing(&c).len(), 1);
    }

    #[test]
    fn a_scapegoat_falls_in_the_player_s_place_if_there_is_one() {
        let mut c = with(&["scapegoat"], BARREN);
        raise(&mut c, EnemyKind::Skeleton, HERE + NORTH * 3.0, 60.0);
        rules::tests::go(&mut c, Controls::default(), DT);
        let mut events = Vec::new();
        c.fighter.receive(1.0e4, NORTH, NORTH, &mut events);
        assert_eq!((c.fighter.health, told(&events, "scapegoat")), (1.0, 1));
        rules::tests::go(&mut c, Controls::default(), 2.0 * DT);
        assert!(standing(&c).is_empty());
        // With nobody to stand in for them they die of it.
        let mut c = with(&["scapegoat"], BARREN);
        rules::tests::go(&mut c, Controls::default(), DT);
        c.fighter.receive(1.0e4, NORTH, NORTH, &mut events);
        assert!(c.fighter.is_dead());
    }

    #[test]
    fn legion_lets_one_more_stand_and_champion_only_one() {
        use crate::items::{Character, Class};
        let most = |key: &str| {
            let mut ch = Character::new("Test", Class::Necromancer);
            ch.level = 20;
            crate::training::refresh(&mut ch);
            for i in 0..ch.perks.len() {
                if crate::training::def_of(&ch, i).is_some_and(|d| d.key == key) {
                    ch.perks[i].state = crate::items::PerkState::Trained;
                }
            }
            crate::traits::raising(&ch).unwrap().most
        };
        assert_eq!(most("legion"), most("grave-cold") + 1);
        assert_eq!(most("champion"), 1);
    }
}
