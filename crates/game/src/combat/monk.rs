//! The Monk's skills: Palm Strike and Iron Body (spec 4.6): what each does as it
//! lands and whatever it leaves running after, with its tests. The fight
//! calls in here from its own seams ([`Combat::land_skill`] and
//! [`Combat::lacking`] first of all).
//!
//! The two make a loop. Blows taken on Iron Body
//! ([`Fighter::withstand`]) leave half their force with the Monk, and the
//! next blow of the Monk's to land takes it back out
//! ([`Fighter::loose_force`]), a Palm Strike as well as any other. A Palm
//! Strike ([`Combat::palm_strike`]) drives its mark back, tick by tick
//! ([`Combat::tick_hurled`]), and hurts it again if something solid stops
//! it on the way ([`Combat::slam`]).
//!
//! What the Monk's own passives change ([`Twist`]) is here too: a parried
//! shot that flies back, a stance that has taken root, the ground a slam
//! breaks and what Iron Body leaves behind it.

use super::{rules::Twist, *};

/// Palm Strike: the weapon's damage is multiplied by this.
pub const PALM_DAMAGE: f32 = 1.2;
/// Palm Strike: how hard it lands against its mark's footing, whatever is
/// in hand: enough to break any ordinary enemy's outright, an elite's or
/// one behind its shield too, and about half of what a boss has.
pub const PALM_IMPACT: f32 = 65.0;
/// Palm Strike: how far it drives its mark, in tiles, if nothing stops it.
/// A sub-boss or boss is never moved.
pub const PALM_DRIVE: f32 = 2.0;
/// Open Palm: how far the third blow of a chain drives its mark: not so far
/// that the next chain has to go after it.
pub const HURL_DRIVE: f32 = 1.0;
/// Palm Strike: one stopped short is dealt this many times the strike's
/// own damage again (and it is reeling, which makes that more).
pub const SLAM_DAMAGE: f32 = 1.0;
/// Palm Strike: an enemy another is driven into takes this share of what
/// the driven one takes, with the whole of [`PALM_IMPACT`] on its footing.
pub const SLAM_SHARE: f32 = 0.5;
/// Palm Strike: how far an enemy another is driven into is shoved on, in
/// tiles.
pub const SLAM_SHOVE: f32 = 0.4;
/// How finely what a Palm Strike drives is moved, in tiles, so that it is
/// brought right up to what stops it.
const DRIVE_STEP: f32 = 0.05;
/// A step shorter than this, in tiles, is none at all.
const CRUMB: f32 = 1e-3;
/// A wall stops what is driven into it when it lets it make less than this
/// share of its way; one met more aslant than that is slid along.
const WALL_STOPS: f32 = 0.5;

/// Iron Body: seconds it lasts.
pub const IRON_TIME: f32 = 4.0;
/// Iron Body: the share of a blow that it keeps from the player and holds.
pub const IRON_SHARE: f32 = 0.5;
/// Iron Body: seconds what it holds is still held for once it is over.
pub const PENT_TIME: f32 = 6.0;
/// Iron Body: the most it holds, in times the damage of the weapon in hand.
pub const PENT_CAP: f32 = 3.0;

/// Returning Tide: how far a shot flies back, in tiles: past the furthest
/// any was loosed from.
const RETURN_RANGE: f32 = 14.0;
/// Rooted: the share of its stamina a block costs one who has stood still
/// for [`STEADY_TIME`].
pub(super) const ROOTED_COST: f32 = 0.5;
/// Falling Stones: how wide the ground bursts round a slam, in tiles, and
/// how many seconds of the weapon's attacking it deals.
const STONES_RADIUS: f32 = 2.0;
const STONES_CASTING: f32 = 0.5;
/// Empty Vessel: the share of what Iron Body holds that heals as it ends.
const VESSEL_SHARE: f32 = 0.5;

/// What stopped an enemy a Palm Strike was driving back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// A wall, or something that stands on the floor as solid as one.
    Wall,
    /// The enemy at this index.
    Enemy(usize),
}

impl Fighter {
    /// Iron Body begins: for [`IRON_TIME`] seconds a blow is felt half as
    /// hard and no guard breaks. Whatever is held already stays held.
    pub(super) fn iron_body(&mut self) {
        self.iron = IRON_TIME;
    }

    /// Iron Body's clocks: how much of it is left, and, once it is over,
    /// how long what it held is still held for.
    pub(super) fn tick_iron(&mut self, dt: f32, events: &mut Vec<Event>) {
        if self.iron > 0.0 {
            self.iron -= dt;
            if self.iron <= 1e-4 {
                self.iron = 0.0;
                events.push(Event::SkillEnded {
                    skill: Skill::IronBody,
                });
                let held = self.pent;
                if held > 0.0 && self.has(Twist::EmptyVessel) && self.heal(VESSEL_SHARE * held) {
                    self.tell(Twist::EmptyVessel, None, events);
                }
            }
        } else if self.pent_left > 0.0 {
            self.pent_left -= dt;
            if self.pent_left <= 1e-4 {
                self.pent = 0.0;
                self.pent_left = 0.0;
            }
        }
    }

    /// Whether a block costs less for the ground the player has held.
    pub(super) fn is_rooted(&self) -> bool {
        self.has(Twist::Rooted) && self.still >= STEADY_TIME
    }

    /// The player has met `shot`, an enemy's or a trap's, as `outcome`. With
    /// Returning Tide one parried turns about and is theirs, and with
    /// Mirrorwall one blocked too. Whether it did.
    pub(crate) fn returns(
        &mut self,
        outcome: Outcome,
        shot: &mut Shot,
        events: &mut Vec<Event>,
    ) -> bool {
        let twist = if outcome == Outcome::Parried && self.has(Twist::ReturningTide) {
            Twist::ReturningTide
        } else if self.mirrors(outcome, shot) {
            Twist::Relic(crate::relics::Relic::Mirrorwall)
        } else {
            return false;
        };
        shot.side = Side::Player;
        shot.dir = -shot.dir;
        shot.left = RETURN_RANGE;
        self.tell(twist, Some(shot.pos), events);
        true
    }

    /// The most Iron Body holds with the weapon now in hand.
    pub fn pent_most(&self) -> f32 {
        self.weapon.damage.max(0.0) * PENT_CAP
    }

    /// What the player feels of a blow that would have cost them `damage`,
    /// armour and guard already counted. While Iron Body is up it keeps
    /// [`IRON_SHARE`] of it and holds that, up to [`Fighter::pent_most`].
    pub(super) fn withstand(&mut self, damage: f32) -> f32 {
        if self.iron <= 0.0 || damage <= 0.0 {
            return damage;
        }
        let kept = damage * IRON_SHARE;
        self.pent = (self.pent + kept).min(self.pent_most());
        self.pent_left = PENT_TIME;
        damage - kept
    }

    /// What Iron Body holds goes out in a swing about to land on `enemy`,
    /// driving it along `dir`: the damage it adds, told of with an
    /// [`Event::ForceLoosed`]. It all goes into the one blow. A shield that
    /// turns the blow does not draw it out: it is kept for the next.
    pub(super) fn loose_force(&mut self, enemy: &Enemy, dir: Vec2, events: &mut Vec<Event>) -> f32 {
        if self.pent <= 0.0 || enemy.kind.guard().is_some_and(|g| enemy.turns(&g, dir)) {
            return 0.0;
        }
        let damage = self.pent.min(self.pent_most());
        self.pent = 0.0;
        self.pent_left = 0.0;
        events.push(Event::ForceLoosed { damage });
        damage
    }
}

impl Combat {
    /// Palm Strike lands: the one enemy the player looks at within the
    /// weapon's reach (see [`Combat::aimed_at`]) takes a blow of
    /// [`PALM_DAMAGE`] times the weapon's damage and [`PALM_IMPACT`], and is
    /// driven [`PALM_DRIVE`] tiles straight back whether or not it kept its
    /// feet. To the worn enchants it is a heavy swing. With no one there it
    /// is a swing at the air, though it smashes a prop that stands there.
    pub(super) fn palm_strike(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let weapon = self.fighter.weapon;
        let stroke = Stroke::Heavy { charge: 0.0 };
        let blow = Blow {
            damage: weapon.damage * PALM_DAMAGE,
            dir: Vec2::ZERO,
            knockback: PALM_DRIVE,
            impact: PALM_IMPACT,
        };
        let Some(i) = self.aimed_at(grid, from, forward, weapon.reach) else {
            // No one it could harm is there, so this finds only props, one
            // that is beyond harm, or nothing at all.
            self.sweep(grid, from, forward, AIM_ARC, blow, stroke, events);
            return;
        };
        let e = &mut self.enemies[i];
        let dir = (e.pos - from).try_normalize().unwrap_or(forward);
        let blow = Blow { dir, ..blow };
        strike_as(&mut self.fighter, grid, e, blow, Hit::Swing(stroke), events);
        if e.is_alive() && !e.kind.is_boss_tier() {
            // The whole way, even for one that was reeling already.
            e.knock = dir * PALM_DRIVE;
            e.knock_left = KNOCK_TIME;
            e.hurled = blow.damage * SLAM_DAMAGE;
        }
        // One hit to Flurry, and it spends the edge a parry gave, as any
        // swing that lands does.
        self.fighter.flurry_hit(events);
        if self.fighter.riposte > 0.0 && self.fighter.gear.riposte > 0.0 {
            events.push(Event::Proc {
                enchant: Enchant::Riposte,
            });
        }
        self.fighter.riposte = 0.0;
        events.push(Event::SwingHit {
            damage: blow.damage,
            stroke,
        });
    }

    /// Carries every enemy a Palm Strike is driving a little further, in
    /// place of [`Combat::tick_knockback`] and at the same pace. One that is
    /// stopped short is slammed (see [`Combat::slam`]); one that goes the
    /// whole way takes nothing more.
    pub(super) fn tick_hurled(&mut self, grid: &impl TileGrid, dt: f32, events: &mut Vec<Event>) {
        for i in 0..self.enemies.len() {
            let e = &mut self.enemies[i];
            if e.hurled <= 0.0 {
                continue;
            }
            if !e.is_alive() || e.knock_left <= 0.0 {
                e.hurled = 0.0;
                continue;
            }
            // Slowing evenly to a stop, as any knockback does.
            let left = (e.knock_left - dt).max(0.0);
            let still = (left / e.knock_left).powi(2);
            let step = e.knock * (1.0 - still);
            e.knock *= still;
            e.knock_left = left;
            let (to, stop) = self.driven(grid, i, step);
            self.enemies[i].pos = to;
            match stop {
                Some(stop) => self.slam(grid, i, step, stop, events),
                None if left <= 0.0 => {
                    self.enemies[i].knock = Vec2::ZERO;
                    self.enemies[i].hurled = 0.0;
                }
                None => {}
            }
        }
    }

    /// Where the enemy at `index` gets to when driven by `step`, and what
    /// stopped it, if anything did: a wall met more squarely than aslant,
    /// another living enemy in its way, or a chest, a prop or whatever else
    /// is solid on the floor.
    fn driven(&self, grid: &impl TileGrid, index: usize, step: Vec2) -> (Vec2, Option<Stop>) {
        let radius = self.enemies[index].stats.radius;
        let mut at = self.enemies[index].pos;
        // The last crumbs of the way are too small to tell stopped from
        // moving by, and too small to miss.
        let Some(dir) = step.try_normalize().filter(|_| step.length() > CRUMB) else {
            return (at, None);
        };
        let parts = (step.length() / DRIVE_STEP).ceil().max(1.0);
        let part = step / parts;
        for _ in 0..parts as usize {
            let to = collision::move_circle(grid, at, part, radius);
            // Only what it comes nearer to is in its way, not what it
            // already leans on and is leaving.
            let meets = |centre: Vec2, other: f32| {
                let gap = to.distance(centre);
                gap < radius + other && gap < at.distance(centre)
            };
            let met = self
                .enemies
                .iter()
                .enumerate()
                .position(|(j, e)| j != index && e.is_alive() && meets(e.pos, e.stats.radius));
            if let Some(j) = met {
                return (at, Some(Stop::Enemy(j)));
            }
            if (to - at).dot(dir) < part.length() * WALL_STOPS {
                return (to, Some(Stop::Wall));
            }
            if self.solids().any(|(centre, solid)| meets(centre, solid)) {
                return (at, Some(Stop::Wall));
            }
            at = to;
        }
        (at, None)
    }

    /// The enemy at `index`, driven along `way` by a Palm Strike, has been
    /// stopped short: it goes no further and takes what [`Enemy::hurled`]
    /// says. If it was another enemy that stopped it, that one takes
    /// [`SLAM_SHARE`] of as much and the strike's impact, which throws an
    /// ordinary one off its feet and wears at a sub-boss or a boss. What
    /// this slays the player has slain, with a heavy. With Falling Stones
    /// the ground bursts there besides ([`Combat::blast`]).
    fn slam(
        &mut self,
        grid: &impl TileGrid,
        index: usize,
        way: Vec2,
        stop: Stop,
        events: &mut Vec<Event>,
    ) {
        let dir = way.try_normalize().unwrap_or(Vec2::NEG_Y);
        let e = &mut self.enemies[index];
        let damage = std::mem::take(&mut e.hurled);
        e.knock = Vec2::ZERO;
        e.knock_left = 0.0;
        events.push(Event::Slammed {
            kind: e.kind,
            pos: e.pos,
        });
        // What stopped it strikes it from behind.
        let into_it = Blow {
            damage,
            dir: -dir,
            knockback: 0.0,
            impact: 0.0,
        };
        self.strike_and_reap(grid, index, into_it, events);
        if let Stop::Enemy(other) = stop {
            let into_other = Blow {
                damage: damage * SLAM_SHARE,
                dir,
                knockback: SLAM_SHOVE,
                impact: PALM_IMPACT,
            };
            self.strike_and_reap(grid, other, into_other, events);
        }
        if self.fighter.has(Twist::FallingStones) {
            let at = self.enemies[index].pos;
            self.fighter.tell(Twist::FallingStones, Some(at), events);
            let damage = self.fighter.weapon_for(STONES_CASTING);
            self.blast(grid, at, STONES_RADIUS, damage, events);
        }
    }

    /// Lands `blow` on the enemy at `index` with nothing of the weapon in
    /// it, no enchant and no pent force; but if it is the death of it, the
    /// player has what a kill with a heavy gives.
    pub(super) fn strike_and_reap(
        &mut self,
        grid: &impl TileGrid,
        index: usize,
        blow: Blow,
        events: &mut Vec<Event>,
    ) {
        let e = &mut self.enemies[index];
        strike(grid, e, blow, events);
        if !e.is_alive() {
            self.fighter.reap(e.kind.kill_share(e.elite), true, events);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;
    const EAST: Vec2 = Vec2::X;
    /// The middle of the [`hall`].
    const HERE: Vec2 = Vec2::new(6.5, 6.5);

    /// An open hall, eleven tiles each way inside its walls.
    fn hall() -> AsciiGrid {
        let wall = "#############";
        let mut rows = vec![wall];
        rows.extend(["#...........#"; 11]);
        rows.push(wall);
        AsciiGrid::new(&rows)
    }

    fn staff() -> Weapon {
        Weapon::of(WeaponKind::Quarterstaff, 10.0)
    }

    /// The Monk with both skills and `weapon`, among `enemies`, each with
    /// more health than anything here takes.
    fn fight(weapon: Weapon, enemies: &[(EnemyKind, Vec2)]) -> Combat {
        let mut c = Combat::new();
        c.fighter.weapon = weapon;
        c.fighter
            .learn([Some(Skill::PalmStrike), Some(Skill::IronBody)]);
        for &(kind, pos) in enemies {
            let mut e = Enemy::new(kind, false, 1, pos);
            (e.health, e.stats.max_health) = (5000.0, 5000.0);
            c.enemies.push(e);
        }
        c
    }

    /// Lands `skill` this instant with the player at [`HERE`], facing north.
    fn land(c: &mut Combat, g: &AsciiGrid, skill: Skill) -> Vec<Event> {
        let mut pos = HERE;
        let mut events = Vec::new();
        let none = Controls::default();
        c.land_skill(g, skill, &mut pos, NORTH, none, &mut events);
        assert_eq!(pos, HERE);
        events
    }

    /// A Palm Strike this instant, and all that comes of it.
    fn palm(c: &mut Combat, g: &AsciiGrid) -> Vec<Event> {
        let mut events = land(c, g, Skill::PalmStrike);
        for _ in 0..(2.0 * KNOCK_TIME / DT).ceil() as u32 + 2 {
            c.tick_knockback(g, DT);
            c.tick_hurled(g, DT, &mut events);
        }
        events
    }

    fn swing(c: &mut Combat, g: &AsciiGrid) -> Vec<Event> {
        let mut events = Vec::new();
        c.land_swing(g, HERE, NORTH, &mut events);
        events
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    fn struck(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::Struck { .. }))
    }

    fn slams(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::Slammed { .. }))
    }

    fn loosed(events: &[Event]) -> Vec<f32> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::ForceLoosed { damage } => Some(*damage),
                _ => None,
            })
            .collect()
    }

    fn lost(e: &Enemy) -> f32 {
        5000.0 - e.health
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 2e-3
    }

    #[test]
    fn a_palm_strike_drives_the_one_before_it_two_tiles_back() {
        let g = hall();
        let mut c = fight(
            staff(),
            &[
                (EnemyKind::Skeleton, HERE + NORTH),
                // One close by to the side, whom a swing would have caught.
                (EnemyKind::Ghoul, HERE + Vec2::new(0.8, -0.8)),
            ],
        );
        let events = palm(&mut c, &g);
        let driven = &c.enemies[0];
        assert!(near(lost(driven), staff().damage * PALM_DAMAGE));
        assert!(near(driven.pos.distance(HERE), 1.0 + PALM_DRIVE));
        assert!(near(driven.pos.x, HERE.x), "straight back");
        assert!(driven.is_staggered());
        assert_eq!((driven.hurled, driven.knock_left), (0.0, 0.0));
        assert_eq!(lost(&c.enemies[1]), 0.0);
        // It went the whole way, so there was no slam.
        assert_eq!((struck(&events), slams(&events)), (1, 0));
        assert_eq!(
            events.last(),
            Some(&Event::SwingHit {
                damage: staff().damage * PALM_DAMAGE,
                stroke: Stroke::Heavy { charge: 0.0 },
            })
        );
    }

    #[test]
    fn a_palm_strike_breaks_the_footing_of_every_ordinary_enemy() {
        let g = hall();
        for kind in EnemyKind::ALL.iter().copied().filter(|k| !k.is_boss_tier()) {
            for elite in [false, true] {
                let mut c = fight(FISTS, &[]);
                let mut e = Enemy::new(kind, elite, 1, HERE + NORTH * 0.9);
                e.health = 5000.0;
                // Awake and facing the player, its shield up if it has one.
                e.mind = Mind::Chasing;
                e.face(-NORTH);
                c.enemies.push(e);
                land(&mut c, &g, Skill::PalmStrike);
                assert!(c.enemies[0].is_staggered(), "{kind:?} elite {elite}");
                assert!(near(c.enemies[0].knock.length(), PALM_DRIVE));
            }
        }
    }

    #[test]
    fn one_already_reeling_is_driven_as_far() {
        let g = hall();
        let mut c = fight(staff(), &[(EnemyKind::Skeleton, HERE + NORTH)]);
        c.enemies[0].stagger(1.0, &mut Vec::new());
        palm(&mut c, &g);
        assert!(near(c.enemies[0].pos.y, HERE.y - 1.0 - PALM_DRIVE));
    }

    #[test]
    fn the_great_take_the_blow_on_their_poise_and_are_not_moved() {
        let g = hall();
        for kind in EnemyKind::ALL.iter().copied().filter(|k| k.is_boss_tier()) {
            let at = HERE + NORTH * 1.2;
            let mut c = fight(staff(), &[(kind, at)]);
            let poise = c.enemies[0].poise;
            let events = palm(&mut c, &g);
            let e = &c.enemies[0];
            assert_eq!((e.pos, e.hurled), (at, 0.0), "{kind:?}");
            assert!(near(e.poise, poise - PALM_IMPACT), "{kind:?}");
            assert!(!e.is_staggered(), "{kind:?} falls to one");
            assert_eq!((struck(&events), slams(&events)), (1, 0));
        }
    }

    #[test]
    fn a_wall_behind_slams_it() {
        let g = AsciiGrid::new(&[
            "#############",
            "#############",
            "#############",
            "#############",
            "#...........#",
            "#...........#",
            "#...........#",
            "#...........#",
            "#############",
        ]);
        let mut c = fight(staff(), &[(EnemyKind::Skeleton, HERE + NORTH)]);
        let events = palm(&mut c, &g);
        let e = &c.enemies[0];
        let blow = staff().damage * PALM_DAMAGE;
        // Reeling as it met the wall, it felt that the more.
        let hurt = blow + blow * SLAM_DAMAGE * STAGGERED_DAMAGE;
        assert!(near(lost(e), hurt), "{}", lost(e));
        // Flat against the wall, and staying there.
        assert!((e.pos.y - e.stats.radius - 4.0).abs() < 0.01, "{}", e.pos);
        assert_eq!((e.hurled, e.knock, e.knock_left), (0.0, Vec2::ZERO, 0.0));
        assert_eq!((struck(&events), slams(&events)), (2, 1));
        let at = events
            .iter()
            .position(|e| matches!(e, Event::Slammed { .. }));
        let slam = at.expect("slammed");
        assert_eq!(
            events[slam],
            Event::Slammed {
                kind: EnemyKind::Skeleton,
                pos: e.pos
            }
        );
        assert!(matches!(events[slam + 1], Event::Struck { .. }));
    }

    #[test]
    fn a_wall_met_aslant_is_slid_along_and_does_not_slam() {
        // The passage runs north, and it is driven a little east of that.
        let g = AsciiGrid::new(&["###", "#.#", "#.#", "#.#", "#.#", "#.#", "#.#", "###"]);
        let from = Vec2::new(1.4, 6.5);
        let mut c = fight(staff(), &[(EnemyKind::Rat, Vec2::new(1.6, 5.6))]);
        let mut events = Vec::new();
        c.palm_strike(&g, from, NORTH, &mut events);
        for _ in 0..12 {
            c.tick_hurled(&g, DT, &mut events);
        }
        assert_eq!(slams(&events), 0);
        assert!(c.enemies[0].pos.y < 5.6 - PALM_DRIVE * 0.9);
    }

    #[test]
    fn a_chest_stops_it_as_a_wall_does() {
        let g = hall();
        let mut c = fight(staff(), &[(EnemyKind::Skeleton, HERE + NORTH)]);
        c.chests.push(Chest::new((6, 4), 1));
        let events = palm(&mut c, &g);
        assert_eq!(slams(&events), 1);
        let gap = c.enemies[0].pos.distance(c.chests[0].pos);
        assert!(gap >= CHEST_RADIUS + c.enemies[0].stats.radius - 1e-3);
    }

    #[test]
    fn one_driven_into_another_throws_that_one_off_its_feet() {
        let g = hall();
        let mut c = fight(
            staff(),
            &[
                (EnemyKind::Skeleton, HERE + NORTH),
                (EnemyKind::Ghoul, HERE + NORTH * 2.2),
            ],
        );
        let events = palm(&mut c, &g);
        let blow = staff().damage * PALM_DAMAGE;
        assert_eq!((struck(&events), slams(&events)), (3, 1));
        let [first, second] = &c.enemies[..] else {
            panic!("two of them");
        };
        assert!(near(lost(first), blow * (1.0 + STAGGERED_DAMAGE)));
        assert!(near(lost(second), blow * SLAM_SHARE), "{}", lost(second));
        assert!(second.is_staggered());
        // The one in the way is shoved on; the first stops against it.
        assert!(near(second.pos.y, HERE.y - 2.2 - SLAM_SHOVE));
        let touching = first.stats.radius + second.stats.radius;
        let gap = HERE.y - 2.2 - first.pos.y;
        assert!((-gap - touching).abs() < DRIVE_STEP + 1e-3, "{gap}");
    }

    #[test]
    fn a_boss_one_is_driven_into_loses_poise_and_keeps_its_place() {
        let g = hall();
        let at = HERE + NORTH * 2.4;
        let mut c = fight(
            staff(),
            &[(EnemyKind::Ghoul, HERE + NORTH), (EnemyKind::Lord, at)],
        );
        let poise = c.enemies[1].poise;
        let events = palm(&mut c, &g);
        assert_eq!(slams(&events), 1);
        let lord = &c.enemies[1];
        assert!(near(lord.poise, poise - PALM_IMPACT) && !lord.is_staggered());
        assert!(near(lost(lord), staff().damage * PALM_DAMAGE * SLAM_SHARE));
        assert_eq!(lord.pos, at);
    }

    #[test]
    fn what_a_slam_slays_is_the_player_s_kill() {
        let g = hall();
        let mut c = fight(
            staff(),
            &[
                (EnemyKind::Skeleton, HERE + NORTH),
                (EnemyKind::Ghoul, HERE + NORTH * 2.0),
            ],
        );
        c.enemies[0].health = staff().damage * PALM_DAMAGE + 1.0;
        c.enemies[1].health = 1.0;
        c.fighter.gear.reaver = 5.0;
        c.fighter.stamina = 10.0;
        let events = palm(&mut c, &g);
        assert_eq!(count(&events, |e| matches!(e, Event::EnemyDied { .. })), 2);
        let shares: f32 = [EnemyKind::Skeleton, EnemyKind::Ghoul]
            .map(|k| k.kill_share(false))
            .iter()
            .sum();
        assert!(near(c.fighter.stamina, 10.0 + 5.0 * shares));
        // One the blow itself slays is not slammed after.
        let mut c = fight(staff(), &[(EnemyKind::Skeleton, HERE + NORTH)]);
        c.enemies[0].health = 1.0;
        let events = palm(&mut c, &g);
        assert_eq!((slams(&events), c.enemies[0].hurled), (0, 0.0));
    }

    #[test]
    fn a_palm_strike_at_the_air_is_a_miss() {
        let g = hall();
        // Behind, out of reach, and too far to the side.
        let mut c = fight(
            staff(),
            &[
                (EnemyKind::Skeleton, HERE - NORTH),
                (EnemyKind::Skeleton, HERE + NORTH * 2.5),
                (EnemyKind::Skeleton, HERE + EAST * 1.2 + NORTH * 0.8),
            ],
        );
        let events = land(&mut c, &g, Skill::PalmStrike);
        assert_eq!(events[1..], [Event::SwingMissed]);
        assert!(c.enemies.iter().all(|e| lost(e) == 0.0));
        // It is no refusal: the key pays for it and it is spent.
        assert!(!c.lacking(&g, Skill::PalmStrike, HERE, NORTH));
        // A barrel in the way is smashed, and that is no miss.
        c.props
            .push(Prop::new(PropKind::Barrel, HERE + NORTH * 0.9));
        let events = land(&mut c, &g, Skill::PalmStrike);
        assert_eq!(count(&events, |e| matches!(e, Event::PropBroken { .. })), 1);
        assert_eq!(count(&events, |e| *e == Event::SwingMissed), 0);
    }

    #[test]
    fn both_skills_go_bare_handed() {
        let g = hall();
        let mut c = fight(FISTS, &[(EnemyKind::Skeleton, HERE + NORTH * 0.8)]);
        for slot in 0..SLOTS {
            assert_eq!(c.fighter.skill_refusal(slot), None);
        }
        land(&mut c, &g, Skill::IronBody);
        assert_eq!(c.fighter.iron, IRON_TIME);
        palm(&mut c, &g);
        assert!(near(lost(&c.enemies[0]), FISTS.damage * PALM_DAMAGE));
        assert!(near(c.enemies[0].pos.y, HERE.y - 0.8 - PALM_DRIVE));
    }

    #[test]
    fn a_palm_strike_is_a_heavy_swing_to_the_worn_enchants() {
        let g = hall();
        let mut c = fight(staff(), &[(EnemyKind::Ghoul, HERE + NORTH)]);
        c.enemies[0].health = 1.0;
        c.fighter.gear.plunder = 0.5;
        c.fighter.gear.riposte = 0.5;
        c.fighter.gear.flurry = 0.05;
        c.fighter.riposte = 1.0;
        let events = land(&mut c, &g, Skill::PalmStrike);
        for enchant in [Enchant::Plunder, Enchant::Riposte] {
            assert_eq!(count(&events, |e| *e == Event::Proc { enchant }), 1);
        }
        assert_eq!((c.fighter.riposte, c.fighter.flurry), (0.0, 1));
        assert!(!c.enemies[0].is_alive());
    }

    #[test]
    fn iron_body_halves_what_is_felt_and_holds_the_rest() {
        let mut plain = Fighter {
            armour: 20.0,
            weapon: staff(),
            ..Fighter::default()
        };
        let mut iron = plain.clone();
        iron.iron_body();
        let health = plain.health;
        for f in [&mut plain, &mut iron] {
            f.receive(12.0, NORTH, NORTH, &mut Vec::new());
        }
        // After the armour.
        let felt = health - plain.health;
        assert!(felt < 12.0);
        assert!(near(health - iron.health, felt * (1.0 - IRON_SHARE)));
        assert!(near(iron.pent, felt * IRON_SHARE));
        assert_eq!((plain.pent, plain.pent_left), (0.0, 0.0));
        // On the guard, half of what comes through it.
        for f in [&mut plain, &mut iron] {
            f.stance = Stance::Guarding { t: 1.0 };
        }
        let (a, b, pent) = (plain.health, iron.health, iron.pent);
        let mut events = Vec::new();
        plain.receive(12.0, NORTH, NORTH, &mut Vec::new());
        iron.receive(12.0, NORTH, NORTH, &mut events);
        let through = a - plain.health;
        assert!(near(b - iron.health, through * (1.0 - IRON_SHARE)));
        assert!(near(iron.pent - pent, through * IRON_SHARE));
        let [Event::Blocked { damage }] = events[..] else {
            panic!("{events:?}");
        };
        assert!(near(damage, b - iron.health));
        // A blow parried or dodged costs nothing and leaves nothing.
        let pent = iron.pent;
        iron.stance = Stance::Guarding { t: 0.0 };
        iron.receive(12.0, NORTH, NORTH, &mut Vec::new());
        iron.stance = Stance::Dodging { t: 0.0, dir: EAST };
        iron.receive(12.0, NORTH, NORTH, &mut Vec::new());
        assert_eq!(iron.pent, pent);
    }

    #[test]
    fn no_guard_breaks_while_iron_body_is_up() {
        let mut f = Fighter {
            weapon: staff(),
            stamina: 1.0,
            stance: Stance::Guarding { t: 1.0 },
            ..Fighter::default()
        };
        let mut spent = f.clone();
        f.iron_body();
        let mut events = Vec::new();
        let outcome = f.receive(40.0, NORTH, NORTH, &mut events);
        assert_eq!(outcome, Outcome::Blocked);
        assert_eq!(count(&events, |e| *e == Event::GuardBroken), 0);
        assert!(matches!(f.stance, Stance::Guarding { .. }));
        // It still takes whatever stamina there was.
        assert_eq!(f.stamina, 0.0);
        // Without it the same blow breaks through.
        assert_eq!(
            spent.receive(40.0, NORTH, NORTH, &mut Vec::new()),
            Outcome::Hit
        );
        assert!(matches!(spent.stance, Stance::Broken { .. }));
    }

    #[test]
    fn what_is_held_has_a_most_to_it() {
        let mut f = Fighter {
            weapon: staff(),
            max_health: 1000.0,
            health: 1000.0,
            ..Fighter::default()
        };
        f.iron_body();
        for _ in 0..10 {
            f.receive(40.0, NORTH, NORTH, &mut Vec::new());
        }
        assert!(near(f.pent, staff().damage * PENT_CAP));
        // Felt half as hard all the same.
        assert!(near(f.health, 1000.0 - 10.0 * 20.0));
        // A lighter weapon taken up since looses no more than its own most.
        f.weapon = FISTS;
        let e = Enemy::new(EnemyKind::Skeleton, false, 1, HERE);
        let out = f.loose_force(&e, NORTH, &mut Vec::new());
        assert!(near(out, FISTS.damage * PENT_CAP));
        assert_eq!(f.pent, 0.0);
    }

    #[test]
    fn the_force_goes_out_in_one_blow_and_once() {
        let g = hall();
        for skill in [None, Some(Skill::PalmStrike)] {
            let mut c = fight(
                staff(),
                &[
                    (EnemyKind::Skeleton, HERE + NORTH),
                    (EnemyKind::Skeleton, HERE + Vec2::new(0.6, -0.8)),
                ],
            );
            for e in &mut c.enemies {
                (e.stats.poise, e.poise) = (500.0, 500.0);
            }
            c.fighter.pent = 12.0;
            c.fighter.pent_left = PENT_TIME;
            let (events, own) = match skill {
                Some(skill) => (land(&mut c, &g, skill), staff().damage * PALM_DAMAGE),
                None => (swing(&mut c, &g), staff().damage),
            };
            assert_eq!(loosed(&events), [12.0], "{skill:?}");
            assert!(near(lost(&c.enemies[0]), own + 12.0), "{skill:?}");
            // Told of just before the blow it went into.
            let told = events
                .iter()
                .position(|e| matches!(e, Event::ForceLoosed { .. }));
            let next = events[told.expect("told of") + 1];
            assert!(matches!(next, Event::Struck { .. }), "{next:?}");
            assert_eq!((c.fighter.pent, c.fighter.pent_left), (0.0, 0.0));
            // Whoever else that swing caught took the plain blow, and so
            // does the next.
            if skill.is_none() {
                assert!(near(lost(&c.enemies[1]), own));
            }
            assert!(loosed(&swing(&mut c, &g)).is_empty());
        }
    }

    #[test]
    fn the_force_waits_for_a_blow_that_lands() {
        let g = hall();
        let mut c = fight(staff(), &[]);
        c.fighter.pent = 12.0;
        c.fighter.pent_left = PENT_TIME;
        // Not at the air.
        assert!(loosed(&swing(&mut c, &g)).is_empty());
        assert_eq!(c.fighter.pent, 12.0);
        // Not on a raised shield, which would take most of it.
        let mut wight = Enemy::new(EnemyKind::Wight, false, 1, HERE + NORTH);
        wight.health = 5000.0;
        wight.mind = Mind::Chasing;
        wight.face(-NORTH);
        assert!(wight.guarding());
        c.enemies.push(wight);
        assert!(loosed(&swing(&mut c, &g)).is_empty());
        assert_eq!(c.fighter.pent, 12.0);
        // Past it, yes.
        c.enemies[0].stagger(1.0, &mut Vec::new());
        assert_eq!(loosed(&swing(&mut c, &g)), [12.0]);
    }

    #[test]
    fn iron_body_runs_out_and_then_what_it_held_does() {
        let g = hall();
        let mut c = fight(staff(), &[]);
        let mut pos = HERE;
        let mut events = Vec::new();
        let press = Controls {
            skill: Some(1),
            ..Controls::default()
        };
        c.tick(&g, &mut pos, NORTH, press, DT, &mut events);
        let mut wait = |c: &mut Combat, seconds: f32| {
            let mut events = Vec::new();
            for _ in 0..(seconds / DT).round() as u32 {
                c.tick(&g, &mut pos, NORTH, Controls::default(), DT, &mut events);
            }
            let over = Event::SkillEnded {
                skill: Skill::IronBody,
            };
            count(&events, |e| *e == over)
        };
        // Not before its windup is done.
        assert_eq!(c.fighter.iron, 0.0);
        wait(&mut c, 0.25);
        assert!(c.fighter.iron > IRON_TIME - 0.1);
        c.fighter.receive(10.0, NORTH, NORTH, &mut Vec::new());
        let pent = c.fighter.pent;
        assert!(pent > 0.0);
        assert_eq!(wait(&mut c, IRON_TIME - 0.2), 0);
        assert_eq!(wait(&mut c, 0.3), 1);
        assert_eq!(c.fighter.iron, 0.0);
        // A blow now is felt in full, and what was held still is, for its
        // own while.
        let health = c.fighter.health;
        c.fighter.receive(10.0, NORTH, NORTH, &mut Vec::new());
        assert!(near(health - c.fighter.health, 10.0));
        assert_eq!(wait(&mut c, PENT_TIME - 0.4), 0);
        assert_eq!(c.fighter.pent, pent);
        assert_eq!(wait(&mut c, 0.5), 0);
        assert_eq!((c.fighter.pent, c.fighter.pent_left), (0.0, 0.0));
    }

    #[test]
    fn in_a_whole_fight_the_slam_follows_the_blow() {
        // By the key and through the fight's own ticks.
        let g = AsciiGrid::new(&["#####", "#...#", "#...#", "#...#", "#####"]);
        let mut pos = Vec2::new(2.5, 3.2);
        let mut c = fight(staff(), &[(EnemyKind::Skeleton, Vec2::new(2.5, 2.2))]);
        let mut events = Vec::new();
        for i in 0..40 {
            let controls = Controls {
                skill: (i == 0).then_some(0),
                ..Controls::default()
            };
            c.tick(&g, &mut pos, NORTH, controls, DT, &mut events);
        }
        let find = |f: fn(&Event) -> bool| events.iter().position(f);
        let hit = find(|e| matches!(e, Event::SwingHit { .. })).expect("it lands");
        let slam = find(|e| matches!(e, Event::Slammed { .. })).expect("it is slammed");
        assert!(hit < slam);
        assert_eq!((slams(&events), struck(&events)), (1, 2));
    }
}

/// What each of the Monk's passives does in the fight, and when it does
/// nothing.
#[cfg(test)]
mod passives {
    use super::{super::rules::tests::*, *};

    const LIGHT: Stroke = Stroke::Light { step: 1 };

    /// A Monk's fight with the perks `keys` and both skills, among
    /// skeletons at `at`.
    fn among(keys: &[&str], at: &[Vec2]) -> Combat {
        let mut c = fight(keys, WeaponKind::Quarterstaff);
        c.fighter
            .learn([Some(Skill::PalmStrike), Some(Skill::IronBody)]);
        c.enemies
            .extend(at.iter().map(|&pos| foe(EnemyKind::Skeleton, pos)));
        c
    }

    fn lost(e: &Enemy) -> f32 {
        1000.0 - e.health
    }

    #[test]
    fn stone_body_wards_for_a_parry_and_not_for_a_block() {
        let mut c = among(&["stone-body"], &[before(0.9)]);
        struck(&mut c, 0, 5.0, Some(1.0));
        assert_eq!(c.fighter.knack.ward, 0.0);
        struck(&mut c, 0, 5.0, Some(0.0));
        nearly(c.fighter.knack.ward, 0.06 * 200.0);
    }

    #[test]
    fn open_palm_hurls_with_the_third_blow_of_a_chain() {
        let far = |keys: &[&str], stroke, kind| {
            let mut c = among(keys, &[]);
            c.enemies.push(foe(kind, before(1.0)));
            let events = swing(&mut c, stroke);
            go(&mut c, Controls::default(), 2.0 * KNOCK_TIME);
            (c.enemies[0].pos.distance(HERE) - 1.0, events)
        };
        let (driven, events) = far(&["open-palm"], Stroke::Finisher, EnemyKind::Skeleton);
        assert!((driven - HURL_DRIVE).abs() < 0.01, "{driven}");
        assert_eq!(told(&events, "open-palm"), 1);
        for (keys, stroke, kind) in [
            (&["open-palm"][..], LIGHT, EnemyKind::Skeleton),
            (&[], Stroke::Finisher, EnemyKind::Skeleton),
            (&["open-palm"], Stroke::Finisher, EnemyKind::TombGuardian),
        ] {
            let (driven, events) = far(keys, stroke, kind);
            assert!(driven < 0.5, "{kind:?} {stroke:?}: {driven}");
            assert_eq!(told(&events, "open-palm"), 0);
        }
        // Into another, and it takes the blow again and the other half of
        // it.
        let mut c = among(&["open-palm"], &[before(0.9), before(2.1)]);
        swing(&mut c, Stroke::Finisher);
        let blow = lost(&c.enemies[0]);
        let events = go(&mut c, Controls::default(), 2.0 * KNOCK_TIME);
        let slam = |e: &&Event| matches!(e, Event::Slammed { .. });
        assert_eq!(events.iter().filter(slam).count(), 1);
        nearly(lost(&c.enemies[0]) - blow, blow * SLAM_DAMAGE);
        nearly(lost(&c.enemies[1]), blow * SLAM_SHARE);
    }

    #[test]
    fn light_step_quickens_only_for_a_blow_that_passed_through() {
        let mut c = among(&["light-step"], &[before(0.9)]);
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        let mut events = go(&mut c, dodge, DT);
        assert_eq!(c.fighter.quickness(), 0.0);
        let stance = c.fighter.stance;
        for _ in 0..2 {
            let f = &mut c.fighter;
            f.stance = stance;
            assert_eq!(f.receive(5.0, NORTH, NORTH, &mut events), Outcome::Dodged);
        }
        nearly(c.fighter.quickness(), 0.2);
        // Once a dodge, and for three seconds.
        assert_eq!(told(&events, "light-step"), 1);
        go(&mut c, Controls::default(), 3.0 + DT);
        assert_eq!(c.fighter.quickness(), 0.0);
    }

    #[test]
    fn unmoved_puts_a_sixth_of_a_blow_blocked_into_the_next_swing() {
        let mut c = among(&["unmoved"], &[before(0.9)]);
        struck(&mut c, 0, 30.0, None);
        struck(&mut c, 0, 30.0, Some(0.0));
        assert_eq!(c.fighter.pent, 0.0);
        c.enemies[0].mind = Mind::Recovering { t: 0.0 };
        struck(&mut c, 0, 30.0, Some(1.0));
        nearly(c.fighter.pent, 5.0);
        swing(&mut c, LIGHT);
        nearly(lost(&c.enemies[0]), 10.0 + 5.0);
        // All of it, in the one.
        assert_eq!(c.fighter.pent, 0.0);
    }

    #[test]
    fn returning_tide_sends_a_parried_shot_back() {
        for side in [Side::Enemy, Side::Trap] {
            for (keys, guard, back) in [
                (&["returning-tide"][..], Some(0.0), true),
                (&["returning-tide"], Some(1.0), false),
                (&[], Some(0.0), false),
            ] {
                let mut c = among(keys, &[before(5.0)]);
                c.fighter.stance = guard.map_or(Stance::Open, |t| Stance::Guarding { t });
                let from = before(2.0);
                c.shots.push(Shot {
                    kind: ShotKind::Arrow,
                    side,
                    passed: false,
                    pos: from,
                    prev_pos: from,
                    dir: -NORTH,
                    speed: 20.0,
                    damage: 12.0,
                    knockback: 0.0,
                    impact: 0.0,
                    splash: 0.0,
                    left: 2.0,
                    pierce: 0,
                    practised: false,
                    skill: None,
                    unbidden: false,
                    homeward: false,
                    by: None,
                });
                let (g, mut pos, mut events) = (hall(), HERE, Vec::new());
                let hold = Controls {
                    guard: true,
                    ..Controls::default()
                };
                for _ in 0..40 {
                    c.tick(&g, &mut pos, NORTH, hold, DT, &mut events);
                }
                assert_eq!(told(&events, "returning-tide"), usize::from(back));
                nearly(lost(&c.enemies[0]), if back { 12.0 } else { 0.0 });
                assert!(c.shots.is_empty());
            }
        }
    }

    #[test]
    fn rooted_halves_what_a_block_costs_one_who_stands() {
        let cost = |keys: &[&str], still: f32| {
            let mut c = among(keys, &[before(0.9)]);
            go(&mut c, Controls::default(), still);
            let had = c.fighter.stamina;
            struck(&mut c, 0, 20.0, Some(1.0));
            had - c.fighter.stamina
        };
        let whole = 20.0 * BLOCK_COST;
        nearly(cost(&["rooted"], STEADY_TIME + DT), whole * ROOTED_COST);
        nearly(cost(&["rooted"], STEADY_TIME - 0.1), whole);
        nearly(cost(&[], STEADY_TIME + DT), whole);
        // So a guard holds that would have broken.
        let mut c = among(&["rooted"], &[before(0.9)]);
        go(&mut c, Controls::default(), STEADY_TIME + DT);
        c.fighter.stamina = whole * 0.6;
        assert_eq!(struck(&mut c, 0, 20.0, Some(1.0)).0, Outcome::Blocked);
    }

    #[test]
    fn hundred_hands_bring_the_palm_nearer_by_the_hit() {
        let mut c = among(&["hundred-hands"], &[]);
        c.fighter.cooldowns = [7.0, 20.0];
        swing(&mut c, LIGHT);
        nearly(c.fighter.cooldowns[0], 7.0);
        // However many the one swing reached.
        for x in [-0.3, 0.3] {
            let at = before(0.9) + Vec2::X * x;
            c.enemies.push(foe(EnemyKind::Skeleton, at));
        }
        swing(&mut c, LIGHT);
        nearly(c.fighter.cooldowns[0], 6.7);
        nearly(c.fighter.cooldowns[1], 20.0);
    }

    #[test]
    fn pressure_point_marks_whom_the_palm_strikes() {
        let mut c = among(&["pressure-point"], &[before(0.9), before(4.5)]);
        c.enemies[1].marked = 8.0;
        swing(&mut c, Stroke::Heavy { charge: 0.0 });
        assert!(!c.enemies[0].is_marked());
        skill(&mut c, 0);
        assert!((7.5..=8.0).contains(&c.enemies[0].marked));
        assert!(!c.enemies[1].is_marked(), "one mark at a time");
    }

    #[test]
    fn falling_stones_strike_all_near_a_slam() {
        let aside = |c: &Combat| lost(&c.enemies[1]);
        // Driven into the wall three tiles off, with one a step aside of it.
        let slammed = |keys: &[&str], wall: bool| {
            let at = if wall { 2.2 } else { 5.0 };
            let mut c = among(keys, &[HERE, HERE]);
            let from = Vec2::new(6.5, at + 0.9);
            c.enemies[0].pos = Vec2::new(6.5, at);
            c.enemies[1].pos = Vec2::new(8.0, 1.5);
            let mut events = Vec::new();
            c.palm_strike(&hall(), from, NORTH, &mut events);
            for _ in 0..20 {
                c.tick_hurled(&hall(), DT, &mut events);
            }
            (aside(&c), events)
        };
        let (hurt, events) = slammed(&["falling-stones"], true);
        let w = Weapon::of(WeaponKind::Quarterstaff, 10.0);
        nearly(hurt, 10.0 / (w.windup + w.recover) * STONES_CASTING);
        assert_eq!(told(&events, "falling-stones"), 1);
        assert_eq!(slammed(&["falling-stones"], false).0, 0.0);
        assert_eq!(slammed(&[], true).0, 0.0);
    }

    #[test]
    fn empty_vessel_mends_by_what_is_held_as_iron_body_ends() {
        for (keys, pent, mended) in [
            (&["empty-vessel"][..], 20.0, 10.0),
            (&["empty-vessel"], 0.0, 0.0),
            (&[], 20.0, 0.0),
        ] {
            let mut c = among(keys, &[]);
            (c.fighter.health, c.fighter.iron) = (100.0, 0.5);
            (c.fighter.pent, c.fighter.pent_left) = (pent, PENT_TIME);
            go(&mut c, Controls::default(), 0.4);
            nearly(c.fighter.health, 100.0);
            let events = go(&mut c, Controls::default(), 0.2);
            nearly(c.fighter.health, 100.0 + mended);
            assert_eq!(told(&events, "empty-vessel") > 0, mended > 0.0);
            // It is still there for the next blow.
            nearly(c.fighter.pent, pent);
        }
    }

    #[test]
    fn a_perfect_moment_readies_the_palm_once_in_a_while() {
        let mut c = among(&["perfect-moment"], &[before(0.9)]);
        c.fighter.cooldowns = [7.0, 20.0];
        struck(&mut c, 0, 5.0, Some(1.0));
        nearly(c.fighter.cooldowns[0], 7.0);
        struck(&mut c, 0, 5.0, Some(0.0));
        assert_eq!(c.fighter.cooldowns, [0.0, 20.0]);
        c.fighter.cooldowns[0] = 7.0;
        struck(&mut c, 0, 5.0, Some(0.0));
        nearly(c.fighter.cooldowns[0], 7.0);
        c.fighter.tick_knack(6.0 + DT);
        struck(&mut c, 0, 5.0, Some(0.0));
        assert_eq!(c.fighter.cooldowns[0], 0.0);
    }

    #[test]
    fn whoever_strikes_the_mountain_loses_their_footing() {
        for (iron, guard, falls) in [
            (0.0, None, false),
            (IRON_TIME, None, true),
            (IRON_TIME, Some(1.0), true),
        ] {
            let mut c = among(&["mountain"], &[before(0.9)]);
            c.fighter.iron = iron;
            let (_, events) = struck(&mut c, 0, 5.0, guard);
            assert_eq!(c.enemies[0].is_staggered(), falls, "{iron} {guard:?}");
            assert_eq!(told(&events, "mountain"), usize::from(falls));
        }
    }
}
