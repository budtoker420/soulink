//! The Swashbuckler's skills: Lunge and En Garde (spec 4.6): what each does as it
//! lands and whatever it leaves running after, with its tests. The fight
//! calls in here from its own seams ([`Combat::land_skill`] and
//! [`Combat::lacking`] first of all).
//!
//! The two are one idea. Lunge carries the player in behind the point and
//! starts the chain; En Garde turns the answer to it aside and ends the
//! chain with a thrust of its own. Neither is a step of the chain, but each
//! may leave it further on than it was: [`Fighter::combo`] is set as the
//! skill does its work, and opens again as the skill's recovery ends (see
//! [`Fighter::carry_chain`]).
//!
//! What the Swashbuckler's own passives change ([`Twist`]) is here too: a
//! dodge that keeps the chain, and a stance that answers more than one.

use super::{rules::Twist, *};

/// Lunge: how far it carries the player on open floor, in tiles, over the
/// whole of its windup.
pub const LUNGE_DISTANCE: f32 = 3.0;
/// Lunge: what the weapon's damage and impact are multiplied by.
pub const LUNGE_DAMAGE: f32 = 1.5;
pub const LUNGE_IMPACT: f32 = 2.0;
/// Lunge: half the arc of the thrust, either side of where the player
/// looks: a point, not an edge.
pub const LUNGE_ARC: f32 = 20.0 * std::f32::consts::PI / 180.0;
/// Lunge: how far inside the weapon's reach an enemy has to be for the dash
/// to stop, in tiles, so that one stepping back is still struck.
pub const LUNGE_WITHIN: f32 = 0.1;

/// En Garde: what the weapon's damage is multiplied by in the answer.
pub const COUNTER_DAMAGE: f32 = 2.0;
/// En Garde: how far off the edge of an enemy may be, in tiles, for its
/// blow to be answered: as far as the widest slam comes down, and short of
/// one who throws a hook from across the room.
pub const COUNTER_REACH: f32 = 2.4;
/// En Garde: seconds from the answer until the weapon is free again. A
/// stance that turned nothing takes the row's own, longer time.
pub const COUNTER_RECOVER: f32 = 0.2;

/// The step the chain stands at after a Lunge that landed, and after an
/// answer: the second, and the finisher.
const AFTER_LUNGE: u8 = 2;
const AFTER_ANSWER: u8 = 3;

impl Fighter {
    /// Whether Lunge's dash is under way: the whole of its windup.
    pub fn is_lunging(&self) -> bool {
        self.acting == Some(Skill::Lunge) && self.is_poised()
    }

    /// Whether En Garde's blade is up: the whole of its windup.
    pub fn is_on_guard(&self) -> bool {
        self.acting == Some(Skill::EnGarde) && self.is_poised()
    }

    /// Whether the skill under way is still in its windup, with something
    /// in hand to do it with.
    fn is_poised(&self) -> bool {
        matches!(self.swing, Swing::WindingUp { .. }) && self.is_melee()
    }

    /// Whether the recovery under way is that of an En Garde that answered
    /// a blow.
    pub fn has_answered(&self) -> bool {
        self.acting == Some(Skill::EnGarde)
            && matches!(self.swing, Swing::Recovering { .. })
            && self.combo == AFTER_ANSWER
    }

    /// The most of their full speed the player may move at for these two:
    /// none of their own while a Lunge carries them, and a raised guard's
    /// while En Garde is held.
    pub(super) fn poised_pace(&self) -> f32 {
        if self.is_lunging() {
            0.0
        } else if self.is_on_guard() {
            BRACED_PACE
        } else {
            1.0
        }
    }

    /// The recovery of `skill` in seconds, where its row would have it take
    /// `row`: a Lunge that landed saves the share a light blow would
    /// ([`Fighter::flow`]), and an En Garde that answered is over quickly.
    pub(super) fn skill_recovery(&self, skill: Skill, row: f32) -> f32 {
        match skill {
            Skill::Lunge => row * self.saved(),
            Skill::EnGarde if self.has_answered() => COUNTER_RECOVER,
            _ => row,
        }
    }

    /// A skill's recovery is over. A skill is no step of the chain, which
    /// starts afresh after it, unless the skill left it standing further
    /// on: then the window for that step opens, as after a light swing.
    pub(super) fn carry_chain(&mut self) {
        if self.is_melee() && self.combo > 1 {
            self.combo_window = CHAIN_WINDOW;
        } else {
            self.combo = 1;
            self.combo_window = 0.0;
        }
    }

    /// A dodge has cut a recovery short, a skill's or a swing's, and the
    /// chain goes on from it as if it had run its course (Sea Legs). The
    /// window for its next step waits for the dodge to end.
    pub(super) fn keep_chain(&mut self, skill: bool, events: &mut Vec<Event>) {
        if skill {
            self.carry_chain();
        } else {
            self.swing_done();
        }
        if self.combo > 1 {
            self.tell(Twist::SeaLegs, None, events);
        }
    }

    /// Whether En Garde turns a blow that comes from the way the unit
    /// vector `from` points, with the player looking along `facing`: any
    /// from within the guard's arc, at any moment the blade is up.
    pub(super) fn turns_aside(&self, from: Vec2, facing: Vec2) -> bool {
        let facing = facing.try_normalize().unwrap_or(Vec2::NEG_Y);
        let from = from.try_normalize().unwrap_or(facing);
        self.is_on_guard() && from.dot(facing) >= GUARD_ARC.cos() - 1e-5
    }

    /// `enemy`, whom the player stands `offset` from, has just had its blow
    /// parried. If En Garde turned it, it is answered at once with a thrust
    /// for [`COUNTER_DAMAGE`] times the weapon's damage, a finisher to the
    /// worn enchants, and the stance is over: a short recovery, and then
    /// the chain stands at its finisher. One too far off to be reached
    /// ([`COUNTER_REACH`]) is not answered, and the blade stays up. With
    /// Blade Dance it stays up after an answer too, for its whole second.
    pub(super) fn answer(
        &mut self,
        grid: &impl TileGrid,
        enemy: &mut Enemy,
        offset: Vec2,
        events: &mut Vec<Event>,
    ) {
        if !self.is_on_guard() || offset.length() - enemy.stats.radius > COUNTER_REACH {
            return;
        }
        events.push(Event::Countered {
            kind: enemy.kind,
            pos: enemy.pos,
        });
        let toward = (-offset).try_normalize().unwrap_or(Vec2::NEG_Y);
        let blow = Blow {
            damage: self.weapon.damage * COUNTER_DAMAGE,
            ..self.weapon.blow(Stroke::Finisher, toward)
        };
        let harmed = !enemy.is_beyond_harm();
        self.knack.dealing = Some(Skill::EnGarde);
        strike_as(
            self,
            grid,
            enemy,
            blow,
            Hit::Swing(Stroke::Finisher),
            events,
        );
        // A blow that landed, like any swing's: one more to Flurry, and it
        // spends the edge its own parry gave.
        if harmed {
            self.flurry_hit(events);
            if self.riposte > 0.0 && self.gear.riposte > 0.0 {
                events.push(Event::Proc {
                    enchant: Enchant::Riposte,
                });
            }
            self.riposte = 0.0;
        }
        self.knack.dealing = None;
        self.stroke = Stroke::Finisher;
        if !self.has(Twist::BladeDance) {
            self.swing = Swing::Recovering { t: 0.0 };
        } else if self.combo == AFTER_ANSWER {
            // Not the first of this stance.
            self.tell(Twist::BladeDance, Some(enemy.pos), events);
        }
        self.combo = AFTER_ANSWER;
    }
}

impl Combat {
    /// Carries the player along with a Lunge under way, the way they looked
    /// as it began, [`LUNGE_DISTANCE`] over the whole of its windup. Walls
    /// stop it as they stop a dodge, and so does anything solid; and it goes
    /// no further while an enemy ahead is close enough for the thrust to
    /// come. What it covers is told of as a dodge's is
    /// ([`Fighter::dashed`]).
    pub(super) fn tick_lunge(
        &mut self,
        grid: &impl TileGrid,
        player_pos: &mut Vec2,
        forward: Vec2,
        dt: f32,
    ) {
        // Short steps, so that it stops where it should.
        const STEP: f32 = 0.05;
        let (true, Swing::WindingUp { t }) = (self.fighter.is_lunging(), self.fighter.swing) else {
            self.fighter.lunge = None;
            return;
        };
        let ahead = forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        let dir = *self.fighter.lunge.get_or_insert(ahead);
        let (windup, _) = self.fighter.swing_times();
        let time = dt.min((windup - t).max(0.0));
        let mut left = LUNGE_DISTANCE / windup.max(1e-3) * time;
        let before = *player_pos;
        while left > 0.0 && !self.met_ahead(grid, *player_pos, dir) {
            let step = left.min(STEP);
            left -= step;
            let to = collision::move_circle(grid, *player_pos, dir * step, player::RADIUS);
            if self.runs_into(*player_pos, to) {
                break;
            }
            *player_pos = to;
        }
        self.fighter.dashed += *player_pos - before;
    }

    /// Whether an enemy is close enough to a player at `at`, dashing along
    /// `dir`, for the thrust to be made from there.
    fn met_ahead(&self, grid: &impl TileGrid, at: Vec2, dir: Vec2) -> bool {
        let reach = self.fighter.weapon.reach - LUNGE_WITHIN;
        self.enemies.iter().filter(|e| e.is_alive()).any(|e| {
            let offset = e.pos - at;
            let toward = offset.try_normalize().unwrap_or(dir);
            offset.length() - e.stats.radius <= reach
                && dir.dot(toward) >= LUNGE_ARC.cos()
                && line_of_sight(grid, at, e.pos)
        })
    }

    /// Whether a step from `from` to `to` takes the player into an enemy or
    /// anything else solid, or deeper into one they already touch.
    fn runs_into(&self, from: Vec2, to: Vec2) -> bool {
        self.enemies
            .iter()
            .filter(|e| e.is_alive())
            .map(|e| (e.pos, e.stats.radius))
            .chain(self.solids())
            .any(|(centre, radius)| {
                let gap = centre.distance(to);
                gap < radius + player::RADIUS && gap < centre.distance(from)
            })
    }

    /// The moment a Lunge lands, with the player at `from` looking along
    /// `forward`: a thrust at what is within the weapon's reach and
    /// [`LUNGE_ARC`] of straight ahead, for [`LUNGE_DAMAGE`] times the
    /// weapon's damage. To the worn enchants it is a light swing. With a
    /// blade in hand one that lands on an enemy is a light blow in all else
    /// too: its recovery is cut short as theirs is, and the chain goes on
    /// from it.
    pub(super) fn land_lunge(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let stroke = Stroke::Light { step: 1 };
        let f = &mut self.fighter;
        f.lunge = None;
        f.stroke = stroke;
        // Its cost was all there, or it would not have started.
        f.fresh = true;
        f.flowing = false;
        let plain = f.weapon.blow(stroke, Vec2::ZERO);
        let blow = Blow {
            damage: plain.damage * LUNGE_DAMAGE,
            impact: plain.impact * LUNGE_IMPACT,
            ..plain
        };
        let told = events.len();
        self.sweep(grid, from, forward, LUNGE_ARC, blow, stroke, events);
        let landed = |e: &Event| matches!(e, Event::Struck { .. } | Event::EnemyGuarded { .. });
        if self.fighter.blade && events[told..].iter().any(landed) {
            self.fighter.combo = AFTER_LUNGE;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{grid::AsciiGrid, mastery::FLOW};

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;
    const EAST: Vec2 = Vec2::X;
    /// The middle of the [`hall`].
    const HERE: Vec2 = Vec2::new(6.5, 6.5);

    /// An open hall, eleven tiles each way inside its walls.
    fn hall() -> AsciiGrid {
        let wall = "#############";
        let row = "#...........#";
        let mut rows = vec![wall];
        rows.extend([row; 11]);
        rows.push(wall);
        AsciiGrid::new(&rows)
    }

    /// A Swashbuckler's fight, a sword in hand and both skills on their
    /// keys, with `enemies` standing dazed: they neither move nor strike.
    fn fight(enemies: &[(EnemyKind, Vec2)]) -> Combat {
        let mut c = Combat::new();
        c.fighter.blade = true;
        c.fighter.flow = FLOW;
        c.fighter.learn([Some(Skill::Lunge), Some(Skill::EnGarde)]);
        for &(kind, pos) in enemies {
            c.enemies.push(dazed(kind, pos));
        }
        c
    }

    /// An enemy with a blow of its own to recover from that will not be
    /// over in this test, and too much health to fell.
    fn dazed(kind: EnemyKind, pos: Vec2) -> Enemy {
        let mut e = Enemy::new(kind, false, 1, pos);
        e.stats.recover = 1.0e6;
        e.mind = Mind::Recovering { t: 0.0 };
        e.health = 1.0e4;
        e.stats.max_health = 1.0e4;
        e.stats.poise = 1.0e4;
        e.poise = 1.0e4;
        e
    }

    fn press(skill: Skill) -> Controls {
        Controls {
            skill: Some(skill.def().slot),
            ..Controls::default()
        }
    }

    /// One tick with `controls`, then `seconds` more with none, the player
    /// at `pos` looking along `forward`.
    fn go(
        c: &mut Combat,
        pos: &mut Vec2,
        forward: Vec2,
        controls: Controls,
        seconds: f32,
    ) -> Vec<Event> {
        let g = hall();
        let mut events = Vec::new();
        c.tick(&g, pos, forward, controls, DT, &mut events);
        for _ in 0..(seconds / DT).round() as u32 {
            c.tick(&g, pos, forward, Controls::default(), DT, &mut events);
        }
        events
    }

    /// Presses the key of `skill` and lets `seconds` go by, looking north.
    fn use_skill(c: &mut Combat, pos: &mut Vec2, skill: Skill, seconds: f32) -> Vec<Event> {
        go(c, pos, NORTH, press(skill), seconds)
    }

    /// Lets the skill under way run until the weapon is free, and returns
    /// how long that took.
    fn until_free(c: &mut Combat, pos: &mut Vec2) -> f32 {
        let mut ticks = 0;
        while c.fighter.swing != Swing::Ready {
            go(c, pos, NORTH, Controls::default(), 0.0);
            ticks += 1;
            assert!(ticks < 200, "it never ended");
        }
        ticks as f32 * DT
    }

    /// The stroke a click makes now.
    fn click(c: &mut Combat, pos: &mut Vec2) -> Stroke {
        let events = go(c, pos, NORTH, Controls::tap(true), 0.0);
        assert!(events.contains(&Event::SwingStarted), "{events:?}");
        c.fighter.stroke
    }

    /// A blow of `damage` from enemy `index` reaches the player at `pos`.
    fn struck_by(c: &mut Combat, index: usize, pos: Vec2) -> (Outcome, Vec<Event>) {
        let mut events = Vec::new();
        let e = &mut c.enemies[index];
        let offset = pos - e.pos;
        let outcome = land_on_player(&hall(), e, &mut c.fighter, 9.0, offset, NORTH, &mut events);
        (outcome, events)
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    fn windup(skill: Skill) -> f32 {
        skill.def().windup.seconds(0.0)
    }

    #[test]
    fn a_lunge_carries_the_player_the_way_they_looked_as_it_began() {
        let g = hall();
        let mut c = fight(&[]);
        let mut pos = HERE;
        let mut events = Vec::new();
        c.tick(&g, &mut pos, NORTH, press(Skill::Lunge), DT, &mut events);
        // None of their own steps while it carries them, and no sprint.
        assert_eq!(c.fighter.move_scale(), 0.0);
        assert!(!c.fighter.can_sprint());
        let mut dashed = Vec2::ZERO;
        let mut looking = NORTH;
        while !matches!(c.fighter.swing, Swing::Recovering { .. }) {
            let before = pos;
            c.tick(&g, &mut pos, looking, Controls::default(), DT, &mut events);
            // All of it told of as a dodge's is, and no tick a jump.
            assert_eq!(c.fighter.dashed, pos - before);
            assert!(c.fighter.dashed.length() < 0.25);
            dashed += c.fighter.dashed;
            looking = EAST;
        }
        assert!(
            (dashed - NORTH * LUNGE_DISTANCE).length() < 1e-3,
            "{dashed}"
        );
        assert_eq!(c.fighter.lunge, None);
        // Once it has landed it carries them no further.
        let there = pos;
        until_free(&mut c, &mut pos);
        assert_eq!(pos, there);
        assert_eq!(c.fighter.dashed, Vec2::ZERO);
    }

    #[test]
    fn a_wall_or_anything_solid_stops_a_lunge() {
        // The wall, two tiles off.
        let mut c = fight(&[]);
        let mut pos = Vec2::new(6.5, 3.0);
        use_skill(&mut c, &mut pos, Skill::Lunge, 0.4);
        assert!((pos.y - (1.0 + player::RADIUS)).abs() < 0.06, "{pos}");
        assert!(!collision::overlaps_wall(&hall(), pos, player::RADIUS));

        // A chest in the way.
        let mut c = fight(&[]);
        c.chests.push(Chest::new((6, 4), 1));
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::Lunge, 0.4);
        let gap = pos.distance(c.chests[0].pos) - CHEST_RADIUS - player::RADIUS;
        assert!((0.0..0.06).contains(&gap), "{gap}");
        assert_eq!(pos.x, HERE.x);

        // One already beside them does not hold them back.
        let beside = HERE + EAST * (dazed(EnemyKind::Skeleton, HERE).stats.radius + player::RADIUS);
        let mut c = fight(&[(EnemyKind::Skeleton, beside)]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::Lunge, 0.4);
        assert!(pos.distance(HERE) > LUNGE_DISTANCE - 0.05, "{pos}");
    }

    #[test]
    fn a_lunge_stops_at_an_enemy_and_runs_it_through() {
        let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH * 3.2)]);
        let foe = c.enemies[0].clone();
        let mut pos = HERE;
        let events = use_skill(&mut c, &mut pos, Skill::Lunge, 0.4);
        let edge = pos.distance(foe.pos) - foe.stats.radius;
        let reach = SWORD.reach - LUNGE_WITHIN;
        assert!(edge <= reach + 1e-4 && edge > reach - 0.06, "{edge}");
        let damage = SWORD.damage * LUNGE_DAMAGE;
        let lost = foe.health - c.enemies[0].health;
        assert!((lost - damage).abs() < 1e-2, "{lost}");
        let poise = foe.poise - c.enemies[0].poise;
        assert!((poise - SWORD.impact * LUNGE_IMPACT).abs() < 1e-2);
        // Told in order: it started, it landed, it struck.
        let told: Vec<&Event> = events
            .iter()
            .filter(|e| !matches!(e, Event::Proc { .. }))
            .collect();
        assert!(matches!(
            told[..],
            [
                Event::SkillStarted {
                    skill: Skill::Lunge
                },
                Event::SkillLanded {
                    skill: Skill::Lunge,
                    ..
                },
                Event::Struck { .. },
                Event::SwingHit {
                    stroke: Stroke::Light { step: 1 },
                    ..
                }
            ]
        ));

        // From three tiles and a sword's reach away it still gets there; from
        // any further it is a thrust at the air.
        for (off, hit) in [(4.3, true), (4.8, false)] {
            let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH * off)]);
            let mut pos = HERE;
            let events = use_skill(&mut c, &mut pos, Skill::Lunge, 0.4);
            assert_eq!(events.contains(&Event::SwingMissed), !hit, "{off}");
        }
    }

    #[test]
    fn a_lunge_is_a_point_and_not_an_edge() {
        let aside = Vec2::from_angle(0.7).rotate(NORTH);
        let mut c = fight(&[
            (EnemyKind::Skeleton, HERE + NORTH * 1.2),
            (EnemyKind::Skeleton, HERE + aside * 1.2),
        ]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::Lunge, 0.4);
        assert!(c.enemies[0].health < 1.0e4);
        assert_eq!(c.enemies[1].health, 1.0e4);
        // A plain cut from there takes both.
        let mut events = Vec::new();
        c.land_swing(&hall(), HERE, NORTH, &mut events);
        assert!(c.enemies[1].health < 1.0e4);
    }

    #[test]
    fn a_blow_finds_a_player_in_a_lunge() {
        let mut c = fight(&[(EnemyKind::Ghoul, HERE + EAST)]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::Lunge, 0.05);
        assert!(c.fighter.is_lunging());
        let (outcome, _) = struck_by(&mut c, 0, pos);
        assert_eq!(outcome, Outcome::Hit);
        // And it goes on all the same.
        assert!(c.fighter.is_lunging());
    }

    #[test]
    fn with_a_blade_the_chain_goes_on_from_a_lunge_that_landed() {
        let foe = [(EnemyKind::Skeleton, HERE + NORTH)];
        let own = SWORD.recover;
        // With a blade: a light blow's saving, and then the second step and
        // the finisher.
        let mut c = fight(&foe);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::Lunge, windup(Skill::Lunge) + DT);
        assert!(c.fighter.flowing);
        assert!((c.fighter.swing_times().1 - own * (1.0 - FLOW)).abs() < 1e-5);
        until_free(&mut c, &mut pos);
        assert_eq!(click(&mut c, &mut pos), Stroke::Light { step: 2 });
        until_free(&mut c, &mut pos);
        assert_eq!(click(&mut c, &mut pos), Stroke::Finisher);

        // A press made just before it ends is kept, as in any chain.
        let mut c = fight(&foe);
        use_skill(&mut c, &mut pos, Skill::Lunge, windup(Skill::Lunge) + 0.1);
        go(&mut c, &mut pos, NORTH, Controls::tap(true), 0.25);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });

        // Too late, and the chain has lapsed.
        let mut c = fight(&foe);
        use_skill(&mut c, &mut pos, Skill::Lunge, 1.2);
        assert_eq!(click(&mut c, &mut pos), Stroke::Light { step: 1 });
    }

    #[test]
    fn a_lunge_that_misses_or_with_no_blade_starts_no_chain() {
        for (blade, foes) in [
            (true, vec![]),
            (false, vec![(EnemyKind::Skeleton, HERE + NORTH)]),
        ] {
            let mut c = fight(&foes);
            c.fighter.blade = blade;
            // What goes with the blade (see [`crate::mastery::flow`]).
            c.fighter.flow = if blade { FLOW } else { 0.0 };
            // As after a blow that had landed, just before.
            c.fighter.flowing = true;
            let mut pos = HERE;
            use_skill(&mut c, &mut pos, Skill::Lunge, windup(Skill::Lunge) + DT);
            assert!(!c.fighter.flowing);
            assert_eq!(c.fighter.swing_times().1, SWORD.recover);
            until_free(&mut c, &mut pos);
            assert_eq!(c.fighter.combo_window, 0.0);
            assert_eq!(click(&mut c, &mut pos), Stroke::Light { step: 1 });
        }
        // A barrel is no enemy.
        let mut c = fight(&[]);
        let barrel = Prop::new(PropKind::Barrel, HERE + NORTH * 0.9);
        c.props.push(barrel);
        let mut pos = HERE;
        let events = use_skill(&mut c, &mut pos, Skill::Lunge, windup(Skill::Lunge) + DT);
        assert_eq!(count(&events, |e| matches!(e, Event::SwingHit { .. })), 1);
        assert!(!c.fighter.flowing && c.fighter.combo == 1);
    }

    #[test]
    fn to_the_worn_enchants_a_lunge_is_a_light_swing_and_an_answer_a_finisher() {
        let slain = |c: &mut Combat| c.enemies[0].health = 1.0;
        let plunder = |e: &Event| {
            *e == Event::Proc {
                enchant: Enchant::Plunder,
            }
        };
        let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH)]);
        slain(&mut c);
        c.fighter.gear.plunder = 0.5;
        c.fighter.gear.flurry = 0.05;
        let mut pos = HERE;
        let events = use_skill(&mut c, &mut pos, Skill::Lunge, 0.4);
        assert!(!c.enemies[0].is_alive());
        assert_eq!(count(&events, plunder), 0);
        assert_eq!(c.fighter.flurry, 1);

        let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH)]);
        slain(&mut c);
        c.fighter.gear.plunder = 0.5;
        c.fighter.gear.flurry = 0.05;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.2);
        let (_, events) = struck_by(&mut c, 0, HERE);
        assert!(!c.enemies[0].is_alive());
        assert_eq!(count(&events, plunder), 1);
        assert_eq!(c.fighter.flurry, 1);
    }

    #[test]
    fn en_garde_parries_a_blow_from_the_front_at_any_time_in_its_second() {
        for waited in [0.0, 0.3, 0.6, 0.95] {
            let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH)]);
            let mut pos = HERE;
            use_skill(&mut c, &mut pos, Skill::EnGarde, waited);
            assert_eq!(c.fighter.move_scale(), BRACED_PACE);
            let (health, stamina) = (c.fighter.health, c.fighter.stamina);
            let foe = c.enemies[0].clone();
            let (outcome, events) = struck_by(&mut c, 0, pos);
            assert_eq!(outcome, Outcome::Parried, "after {waited}");
            assert_eq!((c.fighter.health, c.fighter.stamina), (health, stamina));
            // Thrown open, and then run through: a staggered enemy's harm.
            assert!(matches!(
                events[..],
                [
                    Event::Parried,
                    Event::EnemyStaggered { .. },
                    Event::Countered { .. },
                    Event::Struck { .. }
                ]
            ));
            let lost = foe.health - c.enemies[0].health;
            let thrust = SWORD.damage * COUNTER_DAMAGE * STAGGERED_DAMAGE;
            assert!((lost - thrust).abs() < 1e-2, "{lost}");
            assert_eq!(pos, HERE);
        }
        // The guard's own arc and no wider.
        for (degrees, turned) in [(55.0_f32, true), (65.0, false)] {
            let way = Vec2::from_angle(degrees.to_radians()).rotate(NORTH);
            let mut c = fight(&[(EnemyKind::Skeleton, HERE + way)]);
            let mut pos = HERE;
            use_skill(&mut c, &mut pos, Skill::EnGarde, 0.5);
            let parried = struck_by(&mut c, 0, pos).0 == Outcome::Parried;
            assert_eq!(parried, turned, "{degrees}");
        }
    }

    #[test]
    fn an_answer_ends_the_stance_and_leaves_the_chain_at_its_finisher() {
        let mut c = fight(&[
            (EnemyKind::Skeleton, HERE + NORTH),
            (EnemyKind::Ghoul, HERE + Vec2::new(0.5, -0.8)),
        ]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.3);
        struck_by(&mut c, 0, pos);
        assert!(c.fighter.has_answered() && !c.fighter.is_on_guard());
        assert_eq!(c.fighter.swing_times().1, COUNTER_RECOVER);
        // It was for one blow: the next lands.
        assert_eq!(struck_by(&mut c, 1, pos).0, Outcome::Hit);
        let took = until_free(&mut c, &mut pos);
        assert!((took - COUNTER_RECOVER).abs() <= 1.5 * DT, "{took}");
        assert_eq!(click(&mut c, &mut pos), Stroke::Finisher);
        // And the chain is over with it.
        until_free(&mut c, &mut pos);
        assert_eq!(click(&mut c, &mut pos), Stroke::Light { step: 1 });
    }

    #[test]
    fn an_answer_spends_the_riposte_its_own_parry_gave() {
        let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH)]);
        c.fighter.gear.riposte = 0.5;
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.3);
        let (_, events) = struck_by(&mut c, 0, pos);
        let lost = 1.0e4 - c.enemies[0].health;
        let thrust = SWORD.damage * COUNTER_DAMAGE * STAGGERED_DAMAGE * 1.5;
        assert!((lost - thrust).abs() < 1e-2, "{lost}");
        assert_eq!(c.fighter.riposte, 0.0);
        let riposte = Event::Proc {
            enchant: Enchant::Riposte,
        };
        assert_eq!(events.last(), Some(&riposte));
    }

    #[test]
    fn a_boss_is_answered_but_keeps_its_feet() {
        let mut c = fight(&[(EnemyKind::Brute, HERE + NORTH * 1.4)]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.3);
        let (_, events) = struck_by(&mut c, 0, pos);
        assert!(!c.enemies[0].is_staggered());
        assert!(matches!(
            events[..],
            [
                Event::Parried,
                Event::Countered { .. },
                Event::Struck { .. }
            ]
        ));
        let lost = 1.0e4 - c.enemies[0].health;
        assert!((lost - SWORD.damage * COUNTER_DAMAGE).abs() < 1e-2);
    }

    #[test]
    fn a_shot_is_turned_aside_and_not_answered_and_the_blade_stays_up() {
        let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH)]);
        // Out of the way of the shots, for now.
        c.enemies[0].pos = HERE + EAST * 4.0;
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.1);
        let health = c.fighter.health;
        for kind in [ShotKind::Arrow, ShotKind::Bolt] {
            let start = HERE + NORTH * 0.8;
            c.shots.push(Shot {
                kind,
                side: Side::Enemy,
                passed: false,
                pos: start,
                prev_pos: start,
                dir: -NORTH,
                speed: 8.0,
                damage: 9.0,
                knockback: 0.0,
                impact: 0.0,
                splash: 0.8,
                left: 5.0,
                pierce: 0,
                practised: false,
                skill: None,
                unbidden: false,
                homeward: false,
                by: None,
            });
            let events = go(&mut c, &mut pos, NORTH, Controls::default(), 0.2);
            assert!(events.contains(&Event::Parried), "{kind:?}");
            assert_eq!(count(&events, |e| matches!(e, Event::Countered { .. })), 0);
            assert!(c.shots.is_empty());
            assert!(c.fighter.is_on_guard());
        }
        assert!(c.fighter.health >= health);
        // The blow that comes after them is still answered.
        c.enemies[0].pos = HERE + NORTH;
        let (_, events) = struck_by(&mut c, 0, pos);
        assert_eq!(count(&events, |e| matches!(e, Event::Countered { .. })), 1);
    }

    #[test]
    fn a_blow_from_across_the_room_is_turned_and_not_answered() {
        // A thrown hook, whose thrower no thrust would reach.
        let mut c = fight(&[(EnemyKind::Gaoler, HERE + NORTH * 4.0)]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.1);
        let (outcome, events) = struck_by(&mut c, 0, pos);
        assert_eq!(outcome, Outcome::Parried);
        assert_eq!(count(&events, |e| matches!(e, Event::Countered { .. })), 0);
        assert!(c.fighter.is_on_guard());
        assert_eq!(c.enemies[0].health, 1.0e4);
        // Every blow struck and every slam comes from nearer than that.
        for kind in EnemyKind::ALL {
            let s = enemy_stats(kind, false, 1);
            let slam = kind.slam().map_or(0.0, |slam| slam.radius - s.radius);
            let far = player::RADIUS + LUNGE.max(CHARGE_REACH) + s.reach;
            assert!(far <= COUNTER_REACH, "{kind:?}");
            assert!(slam + player::RADIUS <= COUNTER_REACH, "{kind:?}");
        }
    }

    #[test]
    fn a_blow_from_behind_lands_and_the_blade_stays_up() {
        let mut c = fight(&[(EnemyKind::Skeleton, HERE - NORTH)]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.3);
        let health = c.fighter.health;
        let (outcome, events) = struck_by(&mut c, 0, pos);
        assert_eq!(outcome, Outcome::Hit);
        assert_eq!(events.len(), 1);
        assert!(c.fighter.health < health);
        assert!(c.fighter.is_on_guard());
    }

    #[test]
    fn an_en_garde_that_turns_nothing_is_a_long_time_over() {
        let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH)]);
        let mut pos = HERE;
        let second = windup(Skill::EnGarde);
        let events = use_skill(&mut c, &mut pos, Skill::EnGarde, second + DT);
        let ends = |e: &Event| {
            matches!(
                e,
                Event::SkillLanded {
                    skill: Skill::EnGarde,
                    ..
                }
            )
        };
        assert_eq!(count(&events, ends), 1);
        assert!(matches!(c.fighter.swing, Swing::Recovering { .. }));
        // The blade is down: a blow lands, however well it is faced.
        assert_eq!(struck_by(&mut c, 0, pos).0, Outcome::Hit);
        let row = Skill::EnGarde.def().recover.seconds(0.0);
        assert!(row >= 2.0 * COUNTER_RECOVER);
        let took = until_free(&mut c, &mut pos);
        assert!((took - row).abs() <= 2.5 * DT, "{took}");
        assert_eq!(click(&mut c, &mut pos), Stroke::Light { step: 1 });
    }

    #[test]
    fn no_dodge_and_no_guard_cuts_en_garde_short() {
        let mut c = fight(&[]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.3);
        let wants = Controls {
            dodge: true,
            guard: true,
            attack_pressed: true,
            ..Controls::default()
        };
        go(&mut c, &mut pos, NORTH, wants, 0.0);
        assert!(c.fighter.is_on_guard());
        assert_eq!(c.fighter.stance, Stance::Open);
        assert_eq!(pos, HERE);
    }

    #[test]
    fn a_blade_changed_for_a_bow_turns_nothing_and_carries_no_one() {
        let bow = Weapon::of(WeaponKind::Bow, 5.0);
        let mut c = fight(&[(EnemyKind::Skeleton, HERE + NORTH)]);
        let mut pos = HERE;
        use_skill(&mut c, &mut pos, Skill::EnGarde, 0.3);
        c.fighter.weapon = bow;
        assert_eq!(struck_by(&mut c, 0, pos).0, Outcome::Hit);
        let mut c = fight(&[]);
        use_skill(&mut c, &mut pos, Skill::Lunge, 0.05);
        let there = pos;
        c.fighter.weapon = bow;
        let events = go(&mut c, &mut pos, NORTH, Controls::default(), 0.5);
        assert_eq!(pos, there);
        assert!(events.is_empty(), "{events:?}");
    }

    #[test]
    fn a_skeleton_that_comes_to_strike_is_met_with_the_answer() {
        // The whole of it as the game plays it: it walks up, strikes, is
        // parried and run through, and the finisher follows.
        let mut c = fight(&[]);
        c.enemies.push(Enemy::new(
            EnemyKind::Skeleton,
            false,
            1,
            HERE + NORTH * 1.3,
        ));
        let mut pos = HERE;
        let g = hall();
        let mut events = Vec::new();
        while !matches!(c.enemies[0].mind, Mind::WindingUp { .. }) {
            let idle = Controls::default();
            c.tick(&g, &mut pos, NORTH, idle, DT, &mut events);
        }
        let health = c.fighter.health;
        let events = use_skill(&mut c, &mut pos, Skill::EnGarde, 0.9);
        assert_eq!(count(&events, |e| *e == Event::Parried), 1);
        assert_eq!(count(&events, |e| matches!(e, Event::Countered { .. })), 1);
        assert_eq!(count(&events, |e| matches!(e, Event::PlayerHit { .. })), 0);
        assert!(c.fighter.health >= health);
        assert!(c.enemies[0].health < c.enemies[0].stats.max_health);
    }

    #[test]
    fn a_lunge_that_lands_and_an_answer_hearten_a_deckhand() {
        for skill in [Skill::Lunge, Skill::EnGarde] {
            for lands in [true, false] {
                let mut c = fight(&[]);
                c.fighter.captain = Some(1);
                let mut pos = HERE;
                go(&mut c, &mut pos, NORTH, Controls::default(), 1.5);
                assert_eq!(c.crew.allies.len(), 1);
                if lands {
                    let mut foe = dazed(EnemyKind::Skeleton, HERE + NORTH);
                    if skill == Skill::EnGarde {
                        // It strikes a moment into the stance.
                        foe.mind = Mind::WindingUp { t: 0.0 };
                        foe.face(-NORTH);
                    }
                    c.enemies.push(foe);
                }
                let heartened = |c: &Combat| {
                    matches!(
                        c.crew.allies[0].bond,
                        crate::allies::Bond::Deckhand { inspired: true }
                    )
                };
                let mut ever = false;
                go(&mut c, &mut pos, NORTH, press(skill), 0.0);
                for _ in 0..60 {
                    go(&mut c, &mut pos, NORTH, Controls::default(), 0.0);
                    ever |= heartened(&c);
                }
                assert_eq!(ever, lands, "{skill:?}");
            }
        }
    }

    /// In the running game a dash is smeared between two ticks like
    /// walking, and neither jumps nor is taken for a shove.
    #[test]
    fn a_lunge_is_ordinary_movement_to_the_eye() {
        use crate::{items::Class, run::Run, training, world::SKILL_KEYS, world::World};
        let mut world = World::with_class(Run::new(1), Class::Swashbuckler);
        world.combat.enemies.clear();
        world.combat.props.clear();
        world.character.level = 7;
        world.character.currency = 100_000;
        for (i, def) in training::catalogue(Class::Swashbuckler).iter().enumerate() {
            if def.skill.is_some() {
                training::train(&mut world.character, i).unwrap();
            }
        }
        world.apply_gear();
        assert!(world.combat.fighter.blade && world.combat.fighter.flow > 0.0);
        let from = world.player.pos;
        let mut input = engine::InputState::default();
        input.key(SKILL_KEYS[0], true);
        for _ in 0..12 {
            let before = world.player.pos;
            world.tick(&input, DT);
            input.end_tick();
            assert!(world.player.prev_pos.distance(before) < 1e-5);
        }
        assert!(world.player.pos.distance(from) > 1.0);
    }
}

/// What each of the Swashbuckler's passives does in the fight, and when it
/// does nothing.
#[cfg(test)]
mod passives {
    use super::{super::rules::tests::*, *};
    use crate::poison::Lasting;

    const LIGHT: Stroke = Stroke::Light { step: 1 };

    /// A Swashbuckler's fight with the perks `keys` and both skills, among
    /// skeletons at `at`.
    fn among(keys: &[&str], at: &[Vec2]) -> Combat {
        let mut c = fight(keys, WeaponKind::Sword);
        c.fighter.blade = true;
        c.fighter.learn([Some(Skill::Lunge), Some(Skill::EnGarde)]);
        c.enemies
            .extend(at.iter().map(|&pos| foe(EnemyKind::Skeleton, pos)));
        c
    }

    fn lost(e: &Enemy) -> f32 {
        1000.0 - e.health
    }

    /// The share of the most there can be that `e` bleeds with.
    fn wound(e: &Enemy) -> f32 {
        e.ails.get(Lasting::Bleed).map_or(0.0, |on| on.share)
    }

    fn bleed(c: &mut Combat, index: usize) {
        let e = &mut c.enemies[index];
        assert!(c.fighter.lace(e, Lasting::Bleed, 1, 1.0, &mut Vec::new()));
    }

    #[test]
    fn sea_legs_keep_the_chain_through_a_dodge() {
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        // Each click, but for the last, is cut short in its recovery.
        let strokes = |keys: &[&str]| {
            let mut c = among(keys, &[before(0.9)]);
            (c.fighter.max_stamina, c.fighter.stamina) = (1000.0, 1000.0);
            let mut made = Vec::new();
            for _ in 0..4 {
                go(&mut c, Controls::tap(true), 0.25);
                assert!(matches!(c.fighter.swing, Swing::Recovering { .. }));
                made.push(c.fighter.stroke);
                go(&mut c, dodge, DODGE_TIME + DODGE_COOLDOWN + 2.0 * DT);
            }
            made
        };
        let second = Stroke::Light { step: 2 };
        assert_eq!(
            strokes(&["sea-legs"]),
            [LIGHT, second, Stroke::Finisher, LIGHT]
        );
        assert_eq!(strokes(&[]), [LIGHT; 4]);
        // Nor is it kept for ever.
        let mut c = among(&["sea-legs"], &[before(0.9)]);
        go(&mut c, Controls::tap(true), 0.25);
        go(&mut c, dodge, DODGE_TIME + CHAIN_WINDOW + 3.0 * DT);
        go(&mut c, Controls::tap(true), DT);
        assert_eq!(c.fighter.stroke, LIGHT);
        // Out of a Lunge that landed it goes on from the second step.
        let mut c = among(&["sea-legs"], &[before(0.9)]);
        skill(&mut c, 0);
        assert_eq!(told(&go(&mut c, dodge, DODGE_TIME + DT), "sea-legs"), 1);
        go(&mut c, Controls::tap(true), DT);
        assert_eq!(c.fighter.stroke, second);
    }

    #[test]
    fn cut_and_thrust_bleeds_with_the_third_blow_of_a_chain() {
        let mut c = among(&["cut-and-thrust"], &[before(0.9)]);
        for stroke in [LIGHT, Stroke::Light { step: 2 }] {
            swing(&mut c, stroke);
            assert_eq!(wound(&c.enemies[0]), 0.0);
        }
        swing(&mut c, Stroke::Finisher);
        assert!(wound(&c.enemies[0]) > 0.0);
    }

    #[test]
    fn full_sails_fill_with_a_parry() {
        let mut c = among(&["full-sails"], &[before(0.9)]);
        c.fighter.stamina = 50.0;
        struck(&mut c, 0, 5.0, Some(1.0));
        nearly(c.fighter.stamina, 50.0 - BLOCK_COST_MIN);
        struck(&mut c, 0, 5.0, Some(0.0));
        nearly(c.fighter.stamina, 50.0 - BLOCK_COST_MIN + 15.0);
    }

    #[test]
    fn a_turned_blade_quickens() {
        let mut c = among(&["turned-blade"], &[before(0.9)]);
        struck(&mut c, 0, 5.0, Some(1.0));
        assert_eq!(c.fighter.quickness(), 0.0);
        struck(&mut c, 0, 5.0, Some(0.0));
        nearly(c.fighter.quickness(), 0.25);
        c.fighter.tick_knack(2.0 + DT);
        assert_eq!(c.fighter.quickness(), 0.0);
    }

    /// What a light blow takes off the first of `at`, with the perk `key`.
    fn dealt(key: &str, at: &[Vec2]) -> f32 {
        let mut c = among(&[key], at);
        go(&mut c, Controls::default(), DT);
        swing(&mut c, LIGHT);
        lost(&c.enemies[0])
    }

    #[test]
    fn a_duellist_is_at_their_best_against_one() {
        nearly(dealt("duellist", &[before(0.9)]), 12.0);
        nearly(dealt("duellist", &[before(0.9), before(4.0)]), 10.0);
        // One across the room is not near.
        let off = Vec2::new(1.5, 11.5);
        nearly(dealt("duellist", &[before(0.9), off]), 12.0);
    }

    #[test]
    fn a_brawler_is_at_their_best_in_a_press() {
        let at = [0.9, 1.6, 2.3, 3.0, 3.3, 4.8].map(before);
        for (near, damage) in [(1, 10.6), (2, 11.2), (4, 12.4), (5, 12.4)] {
            nearly(dealt("brawler", &at[..near]), damage);
        }
        nearly(dealt("brawler", &[at[0], at[5]]), 10.6);
    }

    #[test]
    fn dirty_fighting_trips_the_bleeding_with_the_third_blow() {
        for (stroke, bled, falls) in [
            (Stroke::Finisher, true, true),
            (Stroke::Finisher, false, false),
            (LIGHT, true, false),
        ] {
            // The wound the blow itself opens is not one it finds there.
            let mut c = among(&["dirty-fighting", "cut-and-thrust"], &[before(0.9)]);
            if bled {
                bleed(&mut c, 0);
            }
            swing(&mut c, stroke);
            assert_eq!(c.enemies[0].is_staggered(), falls, "{stroke:?} {bled}");
        }
    }

    #[test]
    fn flourish_readies_a_lunge_for_a_kill_with_the_third_blow() {
        for (stroke, health, ready) in [
            (Stroke::Finisher, 1.0, true),
            (Stroke::Finisher, 1000.0, false),
            (LIGHT, 1.0, false),
        ] {
            let mut c = among(&["flourish"], &[before(0.9)]);
            c.fighter.cooldowns = [6.0, 12.0];
            c.enemies[0].health = health;
            swing(&mut c, stroke);
            let left = if ready { 0.0 } else { 6.0 };
            assert_eq!(c.fighter.cooldowns, [left, 12.0], "{stroke:?}");
        }
    }

    #[test]
    fn a_quick_reply_is_ready_for_a_blow_dodged() {
        let mut c = among(&["quick-reply"], &[]);
        let mut events = Vec::new();
        let mut dodged = |c: &mut Combat, dodging: bool| {
            let f = &mut c.fighter;
            f.cooldowns = [6.0, 12.0];
            f.slipped = false;
            f.stance = if dodging {
                Stance::Dodging { t: 0.0, dir: NORTH }
            } else {
                Stance::Open
            };
            f.receive(5.0, NORTH, NORTH, &mut events);
            f.cooldowns
        };
        assert_eq!(dodged(&mut c, false), [6.0, 12.0]);
        assert_eq!(dodged(&mut c, true), [0.0, 12.0]);
        assert_eq!(dodged(&mut c, true), [6.0, 12.0]);
        c.fighter.tick_knack(5.0 + DT);
        assert_eq!(dodged(&mut c, true), [0.0, 12.0]);
    }

    #[test]
    fn a_blade_dance_answers_everyone_in_its_second() {
        for (keys, answers) in [(&["blade-dance"][..], 2), (&[], 1)] {
            let at = [before(0.9), before(0.9) + Vec2::X * 0.6];
            let mut c = among(keys, &at);
            let press = Controls {
                skill: Some(1),
                ..Controls::default()
            };
            go(&mut c, press, 0.2);
            let mut events = Vec::new();
            for i in 0..2 {
                events.extend(struck(&mut c, i, 5.0, None).1);
                events.extend(go(&mut c, Controls::default(), 0.1));
            }
            let answered = |e: &&Event| matches!(e, Event::Countered { .. });
            assert_eq!(events.iter().filter(answered).count(), answers);
            assert_eq!(told(&events, "blade-dance"), answers - 1);
            assert_eq!(c.fighter.is_on_guard(), answers == 2);
            // Its second over, it is over as quickly, and the chain stands
            // at its finisher.
            while c.fighter.is_on_guard() {
                go(&mut c, Controls::default(), DT);
            }
            while c.fighter.swing != Swing::Ready {
                assert_eq!(c.fighter.swing_times().1, COUNTER_RECOVER);
                go(&mut c, Controls::default(), DT);
            }
            go(&mut c, Controls::tap(true), DT);
            assert_eq!(c.fighter.stroke, Stroke::Finisher);
        }
    }

    #[test]
    fn a_showstopper_staggers_everyone_near_the_one_it_kills() {
        for (stroke, health, falls) in [
            (Stroke::Finisher, 1.0, true),
            (Stroke::Finisher, 1000.0, false),
            (LIGHT, 1.0, false),
        ] {
            let mut c = among(&["showstopper"], &[before(0.9), before(3.0), before(5.2)]);
            c.enemies[0].health = health;
            swing(&mut c, stroke);
            go(&mut c, Controls::default(), DT);
            assert_eq!(c.enemies[1].is_staggered(), falls, "{stroke:?}");
            assert!(!c.enemies[2].is_staggered());
        }
    }

    #[test]
    fn a_thousand_cuts_open_a_wound_that_is_there() {
        let mut c = among(&["thousand-cuts"], &[before(0.9)]);
        swing(&mut c, LIGHT);
        assert_eq!(wound(&c.enemies[0]), 0.0);
        bleed(&mut c, 0);
        let was = wound(&c.enemies[0]);
        swing(&mut c, LIGHT);
        assert!(wound(&c.enemies[0]) > was);
    }
}
