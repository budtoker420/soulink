//! The Rogue's skills: Shadowstep and Coup de Grace (spec 4.6): what each does as it
//! lands and whatever it leaves running after, with its tests. The fight
//! calls in here from its own seams ([`Combat::land_skill`] and
//! [`Combat::lacking`] first of all).
//!
//! The two are a builder and a spender on the poison of the Rogue's passive
//! ([`crate::poison`]): a step to behind someone, whose next blow leaves two
//! doses, and a stab that takes at once what all the doses had still to take.

use super::*;
use crate::poison::Lasting;

/// Shadowstep: how far off, to their edge, the enemy stepped behind may be,
/// in tiles.
pub const SHADOWSTEP_RANGE: f32 = 3.5;
/// Shadowstep: seconds the one stepped behind loses the player for (see
/// [`Enemy::lose`]). A sub-boss or a boss does not.
pub const SHADOWSTEP_LOST: f32 = 1.0;
/// Shadowstep: seconds in which the next blow to land is the one from
/// behind (see [`Fighter::unseen`]).
pub const UNSEEN_TIME: f32 = 1.5;
/// Shadowstep: how many doses of poison that blow leaves, where any other
/// leaves one.
pub const UNSEEN_DOSES: usize = 2;
/// Coup de Grace: what the poison had still to take is multiplied by this,
/// and taken at once.
pub const COUP_SHARE: f32 = 1.5;

/// Shadowstep: how far clear of the enemy's body the player is put down, in
/// tiles: the first of these with room for them.
const BEHIND_GAPS: [f32; 2] = [0.05, 0.3];
/// Shadowstep: how far round from straight behind the enemy, in degrees,
/// the player may be put down where there is no room there. Tried in this
/// order, and never further round than its flanks.
const BEHIND_TURNS: [f32; 9] = [0.0, 22.5, -22.5, 45.0, -45.0, 67.5, -67.5, 90.0, -90.0];

impl Fighter {
    /// How many doses of poison a hit leaves now, if there is venom on the
    /// weapon at all: [`UNSEEN_DOSES`] in a Shadowstep's wake, else one.
    pub fn doses(&self) -> usize {
        if self.unseen > 0.0 { UNSEEN_DOSES } else { 1 }
    }

    /// Runs down what a Shadowstep left ([`Fighter::unseen`]), and tells of
    /// it when it runs out with no blow landed.
    pub(super) fn tick_unseen(&mut self, dt: f32, events: &mut Vec<Event>) {
        if self.unseen <= 0.0 {
            return;
        }
        self.unseen = (self.unseen - dt).max(0.0);
        if self.unseen <= 0.0 {
            events.push(Event::SkillEnded {
                skill: Skill::Shadowstep,
            });
        }
    }
}

impl Combat {
    /// Who a Shadowstep from `from`, looking along `forward`, would be done
    /// to ([`Combat::aimed_at`], within [`SHADOWSTEP_RANGE`]), and where it
    /// would put the player down: just clear of that enemy on the side away
    /// from where it faces, or as near to straight behind it as there is
    /// room to stand ([`BEHIND_TURNS`]). Never in a wall or on the far side
    /// of one, nor inside anything solid. `None` with no one there, or no
    /// room at their back.
    pub(super) fn behind(
        &self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
    ) -> Option<(usize, Vec2)> {
        let index = self.aimed_at(grid, from, forward, SHADOWSTEP_RANGE)?;
        let enemy = &self.enemies[index];
        let back = -enemy.facing();
        let clear = enemy.stats.radius + player::RADIUS;
        BEHIND_GAPS
            .iter()
            .flat_map(|gap| BEHIND_TURNS.iter().map(move |turn| (gap, turn)))
            .map(|(gap, turn)| {
                let away = Vec2::from_angle(turn.to_radians()).rotate(back);
                enemy.pos + away * (clear + gap)
            })
            .find(|&spot| {
                !collision::overlaps_wall(grid, spot, player::RADIUS)
                    && !self.crowded(spot)
                    && line_of_sight(grid, enemy.pos, spot)
            })
            .map(|spot| (index, spot))
    }

    /// Shadowstep lands: the player is put down behind the enemy they look
    /// at (see [`Combat::behind`]) and left facing its back
    /// ([`Fighter::turned`]). It loses them for [`SHADOWSTEP_LOST`] seconds,
    /// as it would in smoke, unless it is a sub-boss or a boss, and nobody
    /// else does. For [`UNSEEN_TIME`] the next blow leaves more poison.
    ///
    /// It was refused if there was no one to step behind, so there is no one
    /// now only if the one there was fell, or the room at its back was
    /// taken, in the tick since. Then nothing is done, and the skill is
    /// given back: its cost, and its cooldown.
    pub(super) fn shadowstep(
        &mut self,
        grid: &impl TileGrid,
        player_pos: &mut Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let skill = Skill::Shadowstep;
        let Some((index, spot)) = self.behind(grid, *player_pos, forward) else {
            let def = skill.def();
            let f = &mut self.fighter;
            if let Cost::Stamina(cost) = def.cost {
                f.stamina = (f.stamina + cost).min(f.max_stamina);
            }
            f.cooldowns[def.slot] = 0.0;
            f.cooldown_lengths[def.slot] = 0.0;
            events.push(Event::SkillRefused {
                skill,
                why: Refusal::Target,
            });
            return;
        };
        let enemy = &mut self.enemies[index];
        *player_pos = spot;
        self.fighter.turned = (enemy.pos - spot).try_normalize();
        self.fighter.unseen = UNSEEN_TIME;
        self.fighter.practise(events);
        if !enemy.kind.is_boss_tier() {
            enemy.lose(SHADOWSTEP_LOST);
        }
    }

    /// Coup de Grace lands, from `from` along `forward`: a stab at the one
    /// enemy looked at within the weapon's reach ([`Combat::aimed_at`]).
    ///
    /// What the poison in it had still to take ([`crate::poison::Ail::owed`])
    /// is taken first, [`COUP_SHARE`] times over, and the poison is gone
    /// from it. That part is the poison's and no blow's: no enchant adds to
    /// it, a stagger does not make it more nor a shield less, and no health
    /// comes back for it. Then the stab lands, a plain blow of the weapon's
    /// own damage, knockback and impact, which the worn enchants take for a
    /// finisher ([`strike_as`]) and which leaves its dose as any hit does.
    /// Where the poison took all the health there was, the stab is what
    /// fells it.
    ///
    /// With no one to stab it is a narrow swing: it may break a prop, or
    /// knock on a boss that is beyond harm, and is otherwise a miss.
    pub(super) fn coup_de_grace(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let weapon = self.fighter.weapon;
        let stroke = Stroke::Finisher;
        let mut blow = Blow {
            damage: weapon.damage,
            dir: Vec2::ZERO,
            knockback: weapon.knockback,
            impact: weapon.impact,
        };
        let Some(index) = self.aimed_at(grid, from, forward, weapon.reach) else {
            self.sweep(grid, from, forward, AIM_ARC, blow, stroke, events);
            return;
        };
        let enemy = &mut self.enemies[index];
        blow.dir = (enemy.pos - from).try_normalize().unwrap_or(forward);
        if let Some(poison) = enemy.ails.take(Lasting::Poison) {
            events.push(Event::PoisonSpent {
                kind: enemy.kind,
                pos: enemy.pos,
                share: poison.share,
            });
            let taken = (poison.owed() * COUP_SHARE).min(enemy.health);
            enemy.health -= taken;
            // The stab's own share of the wound is added to this.
            let share = enemy.wound.map_or(0.0, |w| w.share);
            enemy.wound = Some(Wound {
                dir: blow.dir,
                share: share + taken / enemy.stats.max_health.max(1.0),
            });
        }
        let how = Hit::Swing(stroke);
        strike_as(&mut self.fighter, grid, enemy, blow, how, events);
        // What a swing that landed does, as [`Combat::sweep`] has it.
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        grid::AsciiGrid,
        items::{Class, ItemIds},
        loot::starting_character,
        poison::{Ail, COATING},
    };

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;
    const SOUTH: Vec2 = Vec2::Y;
    /// The middle of the [`hall`].
    const HERE: Vec2 = Vec2::new(6.5, 6.5);
    /// Health a second one dose of the poison in these tests takes.
    const VENOM: f32 = 1.0;

    /// An open hall, eleven tiles each way inside its walls.
    fn hall() -> AsciiGrid {
        let wall = "#############";
        let mut rows = vec![wall];
        rows.extend(["#...........#"; 11]);
        rows.push(wall);
        AsciiGrid::new(&rows)
    }

    /// One of `kind` at `pos`, after the player and facing along `facing`,
    /// with more health than any of these tests takes from it.
    fn foe(kind: EnemyKind, pos: Vec2, facing: Vec2) -> Enemy {
        let mut e = Enemy::new(kind, false, 1, pos);
        e.stats.max_health = 1000.0;
        e.health = 1000.0;
        e.mind = Mind::Chasing;
        e.face(facing);
        e
    }

    /// A Rogue with a dagger, both skills and poison on the blade.
    fn rogue(enemies: Vec<Enemy>) -> Combat {
        let mut c = Combat::new();
        c.fighter.weapon = Weapon::of(WeaponKind::Dagger, 10.0);
        c.fighter.blade = true;
        c.fighter.venom = VENOM;
        c.fighter.max_health = 1e6;
        c.fighter.health = 1e6;
        c.fighter
            .learn([Some(Skill::Shadowstep), Some(Skill::CoupDeGrace)]);
        c.enemies = enemies;
        c
    }

    fn press(skill: Skill) -> Controls {
        Controls {
            skill: Some(skill.def().slot),
            ..Controls::default()
        }
    }

    /// One tick with `controls`, then `seconds` more with none, the player
    /// looking along `forward` from `pos` until a skill turns them.
    fn go(
        c: &mut Combat,
        g: &AsciiGrid,
        pos: &mut Vec2,
        forward: &mut Vec2,
        controls: Controls,
        seconds: f32,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        for i in 0..=(seconds / DT).round() as u32 {
            let controls = if i == 0 {
                controls
            } else {
                Controls::default()
            };
            c.tick(g, pos, *forward, controls, DT, &mut events);
            if let Some(to) = c.fighter.turned.take() {
                *forward = to;
            }
        }
        events
    }

    /// Lands `skill` this instant, from [`HERE`] looking north.
    fn land(c: &mut Combat, g: &AsciiGrid, skill: Skill) -> (Vec2, Vec<Event>) {
        let (mut pos, mut events) = (HERE, Vec::new());
        let still = Controls::default();
        c.land_skill(g, skill, &mut pos, NORTH, still, &mut events);
        (pos, events)
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    fn refused(events: &[Event]) -> bool {
        events.contains(&Event::SkillRefused {
            skill: Skill::Shadowstep,
            why: Refusal::Target,
        })
    }

    fn ended(events: &[Event]) -> usize {
        count(events, |e| {
            matches!(
                e,
                Event::SkillEnded {
                    skill: Skill::Shadowstep
                }
            )
        })
    }

    fn poison(e: &Enemy) -> Option<Ail> {
        e.ails.get(Lasting::Poison)
    }

    /// Leaves `doses` of [`VENOM`] in `e`.
    fn dose(e: &mut Enemy, doses: usize) {
        for _ in 0..doses {
            e.ails.dose(Lasting::Poison, VENOM);
        }
    }

    // ----- Shadowstep -----

    #[test]
    fn a_shadowstep_ends_at_the_back_of_whoever_is_looked_at_facing_it() {
        let g = hall();
        for facing in [SOUTH, NORTH, Vec2::X, Vec2::new(0.6, 0.8)] {
            let at = HERE + NORTH * 3.0;
            let beside = HERE + Vec2::new(2.0, -1.0);
            let mut c = rogue(vec![
                foe(EnemyKind::Skeleton, beside, SOUTH),
                foe(EnemyKind::Skeleton, at, facing),
            ]);
            let (pos, events) = land(&mut c, &g, Skill::Shadowstep);
            assert_eq!(
                events,
                [Event::SkillLanded {
                    skill: Skill::Shadowstep,
                    pos: HERE
                }]
            );
            let off = pos - at;
            // Straight behind it, clear of it, and near enough to stab.
            assert!(off.normalize().dot(-facing) > 0.999, "{facing}: {off}");
            let edge = off.length() - c.enemies[1].stats.radius;
            assert!(edge > player::RADIUS && edge < c.fighter.weapon.reach);
            let looks = c.fighter.turned.expect("the view turns");
            assert!(looks.dot(facing) > 0.999, "{facing}: {looks}");
            assert_eq!(c.fighter.unseen, UNSEEN_TIME);
            // Only the one stepped behind loses them.
            assert_eq!(c.enemies[1].mind, Mind::Idle);
            assert_eq!(c.enemies[1].lost, SHADOWSTEP_LOST);
            assert_eq!(c.enemies[0].mind, Mind::Chasing);
            assert_eq!(c.enemies[0].lost, 0.0);
        }
    }

    #[test]
    fn with_no_one_there_a_shadowstep_is_refused_and_costs_nothing() {
        let g = hall();
        let range = SHADOWSTEP_RANGE + Enemy::new(EnemyKind::Skeleton, false, 1, HERE).stats.radius;
        let (wall, row) = ("#############", "#...........#");
        let mut rows = [row; 13];
        for y in [0, 5, 12] {
            rows[y] = wall;
        }
        let walled = AsciiGrid::new(&rows);
        let ahead = |d: f32| foe(EnemyKind::Skeleton, HERE + NORTH * d, SOUTH);
        let mut dying = ahead(2.0);
        dying.mind = Mind::Dying { t: 0.0 };
        for (what, g, foes) in [
            ("nobody", &g, vec![]),
            ("too far", &g, vec![ahead(range + 0.05)]),
            (
                "behind the player",
                &g,
                vec![foe(EnemyKind::Skeleton, HERE - NORTH * 2.0, NORTH)],
            ),
            ("dead", &g, vec![dying]),
            ("past a wall", &walled, vec![ahead(2.5)]),
        ] {
            let mut c = rogue(foes);
            let stamina = c.fighter.stamina;
            let (mut pos, mut forward) = (HERE, NORTH);
            let events = go(
                &mut c,
                g,
                &mut pos,
                &mut forward,
                press(Skill::Shadowstep),
                0.0,
            );
            assert!(refused(&events), "{what}: {events:?}");
            assert_eq!(c.fighter.stamina, stamina, "{what}");
            assert_eq!(c.fighter.cooldown_progress(0), 1.0, "{what}");
            assert_eq!((pos, c.fighter.unseen), (HERE, 0.0), "{what}");
        }
        // And one just in range is stepped behind.
        assert!(!rogue(vec![ahead(range - 0.05)]).lacking(&g, Skill::Shadowstep, HERE, NORTH));
    }

    #[test]
    fn with_no_room_at_its_back_or_its_sides_a_shadowstep_is_refused() {
        let g = AsciiGrid::new(&["###", "#.#", "#.#", "#.#", "#.#", "###"]);
        let from = Vec2::new(1.5, 4.5);
        let radius = Enemy::new(EnemyKind::Skeleton, false, 1, from).stats.radius;
        // Its back to the wall, and a wall close on either side.
        let c = rogue(vec![foe(
            EnemyKind::Skeleton,
            Vec2::new(1.5, 1.0 + radius),
            SOUTH,
        )]);
        assert!(
            c.aimed_at(&g, from, NORTH, SHADOWSTEP_RANGE).is_some(),
            "it is there to be seen"
        );
        assert!(c.lacking(&g, Skill::Shadowstep, from, NORTH));
        // Turned round, its back is to the open passage.
        let mut c = c;
        c.enemies[0].face(NORTH);
        assert!(!c.lacking(&g, Skill::Shadowstep, from, NORTH));
    }

    #[test]
    fn a_shadowstep_with_its_way_blocked_ends_close_round_the_back() {
        let g = hall();
        let at = HERE + NORTH * 2.0;
        let radius = Enemy::new(EnemyKind::Skeleton, false, 1, at).stats.radius;
        // Another of them stands right at its back.
        let mut c = rogue(vec![
            foe(EnemyKind::Skeleton, at, SOUTH),
            foe(
                EnemyKind::Skeleton,
                at + NORTH * (2.0 * radius + 0.05),
                SOUTH,
            ),
        ]);
        let (pos, _) = land(&mut c, &g, Skill::Shadowstep);
        assert_ne!(pos, HERE);
        assert!(!c.crowded(pos));
        assert!(pos.distance(at) < radius + player::RADIUS + 0.31);
        assert!((pos - at).dot(NORTH) > -1e-3, "not before its face");
    }

    #[test]
    fn a_shadowstep_never_ends_in_a_wall_or_beyond_one() {
        // Thin walls, corners and pillars, with one of them in every place
        // there is room for it, facing every way.
        let g = AsciiGrid::new(&[
            "##########",
            "#...#....#",
            "#.#.#.##.#",
            "#.#......#",
            "#...##.#.#",
            "#.#..#...#",
            "##########",
        ]);
        let radius = Enemy::new(EnemyKind::Skeleton, false, 1, HERE).stats.radius;
        let (mut stepped, mut refusals) = (0, 0);
        for i in 0..90 * 60 {
            let at = Vec2::new((i % 90) as f32, (i / 90) as f32) * 0.1 + Vec2::splat(0.5);
            if collision::overlaps_wall(&g, at, radius) {
                continue;
            }
            for k in 0..8 {
                let facing = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
                let from = at + facing * 0.9;
                let mut c = rogue(vec![foe(EnemyKind::Skeleton, at, facing)]);
                if c.aimed_at(&g, from, -facing, SHADOWSTEP_RANGE).is_none() {
                    continue;
                }
                let lacking = c.lacking(&g, Skill::Shadowstep, from, -facing);
                let (mut pos, mut events) = (from, Vec::new());
                c.shadowstep(&g, &mut pos, -facing, &mut events);
                // What was said beforehand is what comes of it.
                assert_eq!(lacking, refused(&events));
                if lacking {
                    refusals += 1;
                    assert_eq!(pos, from);
                    continue;
                }
                stepped += 1;
                assert!(!collision::overlaps_wall(&g, pos, player::RADIUS), "{pos}");
                assert!(line_of_sight(&g, at, pos), "{at} to {pos}");
                assert!(!c.crowded(pos), "{pos}");
                assert!((pos - at).dot(facing) < 1e-3, "never before its face");
            }
        }
        assert!(stepped > 1000 && refusals > 0, "{stepped} {refusals}");
    }

    #[test]
    fn a_shadowstep_whose_mark_falls_as_it_starts_is_given_back() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Skeleton, HERE + NORTH * 2.0, SOUTH)]);
        let stamina = c.fighter.stamina;
        let (mut pos, mut forward) = (HERE, NORTH);
        let press = press(Skill::Shadowstep);
        let started = go(&mut c, &g, &mut pos, &mut forward, press, 0.0);
        assert!(!refused(&started));
        assert!(c.fighter.stamina < stamina);
        c.enemies.clear();
        let still = Controls::default();
        let events = go(&mut c, &g, &mut pos, &mut forward, still, 0.0);
        assert!(refused(&events), "{events:?}");
        assert_eq!((c.fighter.stamina, pos), (stamina, HERE));
        assert_eq!(c.fighter.cooldown_progress(0), 1.0);
        assert_eq!(c.fighter.unseen, 0.0);
    }

    #[test]
    fn practised_sharpens_a_shadowstep_that_was_taken_and_not_one_given_back() {
        let g = hall();
        let told = Event::Proc {
            enchant: Enchant::Practised,
        };
        for gone in [false, true] {
            let mut c = rogue(vec![foe(EnemyKind::Skeleton, HERE + NORTH * 2.0, SOUTH)]);
            c.fighter.gear.practised = 0.3;
            let (mut pos, mut forward) = (HERE, NORTH);
            let press = press(Skill::Shadowstep);
            let mut events = go(&mut c, &g, &mut pos, &mut forward, press, 0.0);
            if gone {
                c.enemies.clear();
            }
            let still = Controls::default();
            events.extend(go(&mut c, &g, &mut pos, &mut forward, still, 0.0));
            assert_eq!(refused(&events), gone);
            assert_eq!(count(&events, |e| *e == told), usize::from(!gone));
            assert_eq!(c.fighter.knack.edge, if gone { 0.0 } else { 0.3 });
            // Nor is the wait spent on nothing.
            assert_eq!(c.fighter.honed > 0.0, !gone);
        }
    }

    #[test]
    fn whoever_is_stepped_behind_finds_the_player_again_in_about_a_second() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Skeleton, HERE + NORTH * 2.0, SOUTH)]);
        let (mut pos, mut forward) = (HERE, NORTH);
        let step = press(Skill::Shadowstep);
        let noticed = |events: &[Event]| count(events, |e| matches!(e, Event::EnemyNoticed { .. }));
        let quiet = go(
            &mut c,
            &g,
            &mut pos,
            &mut forward,
            step,
            SHADOWSTEP_LOST - 0.1,
        );
        assert_eq!(noticed(&quiet), 0);
        assert_eq!(c.enemies[0].mind, Mind::Idle);
        let still = Controls::default();
        let found = go(&mut c, &g, &mut pos, &mut forward, still, 0.3);
        assert_eq!(noticed(&found), 1);
        assert!(c.enemies[0].is_after_the_player());
    }

    #[test]
    fn a_sub_boss_or_a_boss_is_stepped_behind_and_not_fooled() {
        let g = hall();
        for kind in EnemyKind::ALL.into_iter().filter(|k| k.is_boss_tier()) {
            let at = HERE + NORTH * 2.5;
            let mut c = rogue(vec![foe(kind, at, SOUTH)]);
            let (pos, _) = land(&mut c, &g, Skill::Shadowstep);
            assert!(pos.y < at.y, "{kind:?}: {pos}");
            assert_eq!(c.enemies[0].mind, Mind::Chasing, "{kind:?}");
            assert_eq!(c.enemies[0].lost, 0.0, "{kind:?}");
            assert_eq!(c.fighter.unseen, UNSEEN_TIME, "{kind:?}");
        }
    }

    #[test]
    fn the_blow_from_behind_is_at_one_unawares_and_leaves_two_doses_once() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Skeleton, HERE + NORTH * 2.0, SOUTH)]);
        c.fighter.gear.ambush = 0.5;
        c.fighter.venom = VENOM;
        let (mut pos, mut forward) = (HERE, NORTH);
        let step = press(Skill::Shadowstep);
        go(&mut c, &g, &mut pos, &mut forward, step, 0.3);
        let swing = Controls::tap(true);
        let events = go(&mut c, &g, &mut pos, &mut forward, swing, 0.12);
        let struck = |e: &Event| matches!(e, Event::Struck { .. });
        assert_eq!(count(&events, struck), 1, "{events:?}");
        let ambush = Event::Proc {
            enchant: Enchant::Ambush,
        };
        assert!(events.contains(&ambush));
        let lost = c.enemies[0].stats.max_health - c.enemies[0].health;
        assert!((lost - 15.0).abs() < 1e-3, "{lost}");
        let on = poison(&c.enemies[0]).expect("poisoned");
        assert_eq!(on.strength, 2.0 * VENOM);
        assert!(on.left > 3.8, "two doses' time: {}", on.left);
        // Told once, as one blow, and the moment is spent without a word.
        assert_eq!(count(&events, |e| matches!(e, Event::Poisoned { .. })), 1);
        assert_eq!((c.fighter.unseen, ended(&events)), (0.0, 0));
        // The next leaves one.
        let still = Controls::default();
        go(&mut c, &g, &mut pos, &mut forward, still, 0.2);
        go(&mut c, &g, &mut pos, &mut forward, swing, 0.12);
        assert_eq!(poison(&c.enemies[0]).unwrap().strength, 3.0 * VENOM);
        assert_eq!(ended(&events), 0);
    }

    #[test]
    fn without_a_blade_the_blow_from_behind_leaves_no_poison() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Brute, HERE + NORTH, SOUTH)]);
        c.fighter.weapon = Weapon::of(WeaponKind::Mace, 10.0);
        c.fighter.blade = false;
        c.fighter.venom = 0.0;
        c.fighter.unseen = UNSEEN_TIME;
        let mut events = Vec::new();
        c.land_swing(&g, HERE, NORTH, &mut events);
        assert_eq!(poison(&c.enemies[0]), None);
        assert_eq!(c.fighter.unseen, 0.0, "it was the next blow all the same");
    }

    #[test]
    fn a_coated_blade_spends_one_hit_on_both_doses() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Brute, HERE + NORTH, SOUTH)]);
        c.fighter.coated = 3;
        c.fighter.unseen = UNSEEN_TIME;
        c.land_swing(&g, HERE, NORTH, &mut Vec::new());
        let on = poison(&c.enemies[0]).unwrap();
        assert_eq!(on.strength, 2.0 * COATING * VENOM);
        assert_eq!(c.fighter.coated, 2);
    }

    #[test]
    fn the_moment_unseen_outlasts_a_miss_and_is_told_of_as_it_runs_out() {
        let g = hall();
        let mut c = rogue(vec![]);
        c.fighter.unseen = UNSEEN_TIME;
        c.land_swing(&g, HERE, NORTH, &mut Vec::new());
        assert_eq!(c.fighter.unseen, UNSEEN_TIME);
        let (mut pos, mut forward) = (HERE, NORTH);
        let still = Controls::default();
        let events = go(&mut c, &g, &mut pos, &mut forward, still, UNSEEN_TIME - 0.1);
        assert_eq!(ended(&events), 0);
        assert!(c.fighter.unseen > 0.0);
        let events = go(&mut c, &g, &mut pos, &mut forward, still, 0.5);
        assert_eq!((c.fighter.unseen, ended(&events)), (0.0, 1));
        assert_eq!(c.fighter.doses(), 1);
    }

    /// The fight does not hold the view: the world turns it as it is told.
    #[test]
    fn the_view_goes_round_with_a_shadowstep() {
        use crate::{run::Run, world::World};
        let mut world = World::with_class(Run::new(3), Class::Rogue);
        world.give_skills();
        let forward = world.player.forward();
        let at = world.player.pos + forward * 1.5;
        world.combat.enemies = vec![foe(EnemyKind::Skeleton, at, -forward)];
        let mut input = engine::InputState::default();
        input.key(crate::world::SKILL_KEYS[0], true);
        world.tick(&input, DT);
        input.end_tick();
        world.tick(&input, DT);
        let foe = &world.combat.enemies[0];
        let toward = (foe.pos - world.player.pos).normalize();
        assert!((world.player.pos - foe.pos).dot(forward) > 0.0);
        assert!(world.player.forward().dot(toward) > 0.999);
        assert!(world.player.forward().dot(forward) < -0.9);
        assert_eq!(world.combat.fighter.turned, None);
        // It is there at once, and not smeared across the way between.
        assert_eq!(world.player.prev_pos, world.player.pos);
    }

    // ----- Coup de Grace -----

    #[test]
    fn a_coup_de_grace_takes_all_the_poison_at_once_and_leaves_a_fresh_dose() {
        let g = hall();
        for doses in 1..=5 {
            let mut c = rogue(vec![foe(EnemyKind::Brute, HERE + NORTH, SOUTH)]);
            dose(&mut c.enemies[0], doses);
            let had = poison(&c.enemies[0]).unwrap();
            let (pos, events) = land(&mut c, &g, Skill::CoupDeGrace);
            assert_eq!(pos, HERE);
            let e = &c.enemies[0];
            let want = c.fighter.weapon.damage + had.strength * had.left * COUP_SHARE;
            let lost = e.stats.max_health - e.health;
            assert!((lost - want).abs() < 1e-3, "{doses}: {lost} for {want}");
            assert!((e.wound.unwrap().share - want / 1000.0).abs() < 1e-5);
            let place = |f: fn(&Event) -> bool| events.iter().position(f).expect("told");
            let spent = place(|e| matches!(e, Event::PoisonSpent { .. }));
            let struck = place(|e| matches!(e, Event::Struck { .. }));
            let fresh = place(|e| matches!(e, Event::Poisoned { .. }));
            assert!(spent + 1 == struck && struck < fresh, "{events:?}");
            assert_eq!(
                events[spent],
                Event::PoisonSpent {
                    kind: EnemyKind::Brute,
                    pos: HERE + NORTH,
                    share: had.share
                }
            );
            // The build starts again from one.
            let on = poison(e).unwrap();
            assert_eq!((on.strength, on.left), (VENOM, Lasting::Poison.def().first));
            assert_eq!(
                events.last(),
                Some(&Event::SwingHit {
                    damage: 10.0,
                    stroke: Stroke::Finisher
                })
            );
        }
    }

    #[test]
    fn with_no_poison_a_coup_de_grace_is_only_the_stab_at_the_one_in_front() {
        let g = hall();
        let mut c = rogue(vec![
            foe(EnemyKind::Skeleton, HERE + Vec2::new(0.4, -0.9), SOUTH),
            foe(EnemyKind::Skeleton, HERE + NORTH, SOUTH),
        ]);
        let (_, events) = land(&mut c, &g, Skill::CoupDeGrace);
        assert_eq!(
            count(&events, |e| matches!(e, Event::PoisonSpent { .. })),
            0
        );
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 1);
        assert_eq!(c.enemies[0].health, 1000.0, "one only");
        assert_eq!(c.enemies[1].health, 990.0);
        assert_eq!(poison(&c.enemies[1]).unwrap().strength, VENOM);
    }

    #[test]
    fn a_coup_de_grace_at_nobody_is_a_miss_and_still_paid_for() {
        let g = hall();
        let reach = Weapon::of(WeaponKind::Dagger, 10.0).reach;
        let radius = Enemy::new(EnemyKind::Skeleton, false, 1, HERE).stats.radius;
        let far = HERE + NORTH * (reach + radius + 0.1);
        let mut away = foe(EnemyKind::Skeleton, far, NORTH);
        away.lose(10.0);
        dose(&mut away, 5);
        let mut c = rogue(vec![away]);
        assert!(!c.lacking(&g, Skill::CoupDeGrace, HERE, NORTH));
        let stamina = c.fighter.stamina;
        let (mut pos, mut forward) = (HERE, NORTH);
        let stab = press(Skill::CoupDeGrace);
        let events = go(&mut c, &g, &mut pos, &mut forward, stab, 0.12);
        assert!(events.contains(&Event::SwingMissed), "{events:?}");
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 0);
        assert!(poison(&c.enemies[0]).is_some(), "it keeps its poison");
        assert!(c.fighter.stamina < stamina);
        assert!(c.fighter.cooldowns[1] > 0.0);
    }

    #[test]
    fn a_coup_de_grace_needs_a_blade() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Skeleton, HERE + NORTH, SOUTH)]);
        c.fighter.weapon = Weapon::of(WeaponKind::Mace, 10.0);
        c.fighter.blade = false;
        assert_eq!(c.fighter.skill_refusal(1), Some(Refusal::Weapon));
        let (_, events) = land(&mut c, &g, Skill::CoupDeGrace);
        assert_eq!(events, []);
    }

    #[test]
    fn a_blow_s_own_shares_are_the_stab_s_and_never_the_poison_s() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Brute, HERE + NORTH, SOUTH)]);
        dose(&mut c.enemies[0], 5);
        c.enemies[0].mind = Mind::Staggered {
            t: 0.0,
            length: 1.0,
        };
        c.fighter.gear.cruel = 1.0;
        c.fighter.gear.riposte = 0.5;
        c.fighter.riposte = 1.0;
        let (_, events) = land(&mut c, &g, Skill::CoupDeGrace);
        let stab = 10.0 * (1.0 + 1.0 + 0.5) * STAGGERED_DAMAGE;
        let lost = 1000.0 - c.enemies[0].health;
        assert!((lost - stab - 35.0 * COUP_SHARE).abs() < 1e-3, "{lost}");
        let riposte = Event::Proc {
            enchant: Enchant::Riposte,
        };
        assert_eq!(count(&events, |e| *e == riposte), 1);
        assert_eq!(c.fighter.riposte, 0.0);
    }

    #[test]
    fn a_shield_turns_the_stab_and_not_the_poison() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Wight, HERE + NORTH, SOUTH)]);
        assert!(c.enemies[0].guarding());
        dose(&mut c.enemies[0], 5);
        land(&mut c, &g, Skill::CoupDeGrace);
        let lost = 1000.0 - c.enemies[0].health;
        assert!(lost >= 35.0 * COUP_SHARE - 1e-3, "{lost}");
        assert!(lost < 35.0 * COUP_SHARE + 10.0, "{lost}");
    }

    #[test]
    fn what_a_coup_de_grace_kills_the_player_has_killed_once() {
        let g = hall();
        // Of the stab alone, and of the poison before the stab is in.
        for (health, doses) in [(5.0, 0), (30.0, 5), (55.0, 5)] {
            let mut c = rogue(vec![foe(EnemyKind::Brute, HERE + NORTH, SOUTH)]);
            c.enemies[0].health = health;
            dose(&mut c.enemies[0], doses);
            c.fighter.gear.reaver = 10.0;
            c.fighter.gear.plunder = 0.5;
            c.fighter.stamina = 5.0;
            let (_, events) = land(&mut c, &g, Skill::CoupDeGrace);
            let died = |e: &Event| matches!(e, Event::EnemyDied { .. });
            assert_eq!(count(&events, died), 1, "{health}");
            assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 1);
            assert_eq!(c.enemies[0].health, 0.0);
            assert_eq!(c.fighter.stamina, 15.0, "one kill's worth: {health}");
            let plunder = Event::Proc {
                enchant: Enchant::Plunder,
            };
            assert_eq!(count(&events, |e| *e == plunder), 1, "a finisher's kill");
            assert_eq!(poison(&c.enemies[0]), None, "nothing is left in the dead");
        }
    }

    #[test]
    fn a_vial_and_a_strong_brew_make_a_coup_de_grace_worth_more() {
        let g = hall();
        // What the poison's part of one comes to, with five hits first.
        let worth = |venom: f32, coated: u8| {
            let mut c = rogue(vec![foe(EnemyKind::Brute, HERE + NORTH, SOUTH)]);
            c.fighter.venom = venom;
            c.fighter.coated = coated;
            for _ in 0..5 {
                c.land_swing(&g, HERE, NORTH, &mut Vec::new());
            }
            let before = c.enemies[0].health;
            land(&mut c, &g, Skill::CoupDeGrace);
            before - c.enemies[0].health - 10.0
        };
        let plain = worth(VENOM, 0);
        assert!((plain - 35.0 * COUP_SHARE).abs() < 1e-3, "{plain}");
        let vial = worth(VENOM, crate::poison::COATED_HITS);
        assert!((vial - COATING * plain).abs() < 1e-2, "{vial}");
        let brew = worth(1.25 * VENOM, 0);
        assert!((brew - 1.25 * plain).abs() < 1e-2, "{brew}");
    }

    #[test]
    fn a_coup_de_grace_from_behind_leaves_two_fresh_doses() {
        let g = hall();
        let mut c = rogue(vec![foe(EnemyKind::Brute, HERE + NORTH, SOUTH)]);
        dose(&mut c.enemies[0], 3);
        c.fighter.unseen = UNSEEN_TIME;
        land(&mut c, &g, Skill::CoupDeGrace);
        assert_eq!(poison(&c.enemies[0]).unwrap().strength, 2.0 * VENOM);
        assert_eq!(c.fighter.unseen, 0.0);
    }

    #[test]
    fn a_boss_beyond_harm_keeps_its_poison_and_a_barrel_is_broken() {
        let g = hall();
        let mut boss = foe(EnemyKind::Lord, HERE + NORTH, SOUTH);
        dose(&mut boss, 5);
        boss.warded = true;
        let mut c = rogue(vec![boss]);
        let (_, events) = land(&mut c, &g, Skill::CoupDeGrace);
        assert_eq!(count(&events, |e| matches!(e, Event::Unharmed { .. })), 1);
        assert_eq!(c.enemies[0].health, 1000.0);
        assert_eq!(poison(&c.enemies[0]).unwrap().strength, 5.0 * VENOM);
        // Nor is it one to step behind.
        assert!(c.lacking(&g, Skill::Shadowstep, HERE, NORTH));
    }

    /// Whether to burst the poison on a boss or let it tick: worked in
    /// seconds of the weapon's own damage before attributes, for a Rogue as
    /// they start, with the stamina a stab costs reckoned as the light blows
    /// it would have paid for.
    #[test]
    fn a_coup_de_grace_is_worth_waiting_five_doses_for_and_not_much_sooner() {
        let ch = starting_character(Class::Rogue, 3, &mut ItemIds::new());
        let weapon = crate::derived::base_weapon(&ch);
        let blow = weapon.windup + weapon.recover;
        let second = weapon.damage / blow;
        let venom = crate::poison::venom(&ch);
        let Cost::Stamina(cost) = Skill::CoupDeGrace.def().cost else {
            panic!("it costs stamina");
        };
        let blows = cost / LIGHT_COST * blow;
        let held = |doses: usize| {
            let mut e = foe(EnemyKind::Lord, HERE, SOUTH);
            for _ in 0..doses {
                e.ails.dose(Lasting::Poison, venom);
            }
            poison(&e).unwrap().owed() / second
        };
        // Backing off from it for a while: the stab and the burst, against
        // the blows its stamina is worth and the poison left to run.
        let burst = |doses| blow + COUP_SHARE * held(doses);
        let tick = |doses| blows + held(doses);
        for doses in 1..=3 {
            assert!(burst(doses) < tick(doses), "{doses}");
        }
        let edge = burst(5) / tick(5);
        assert!((0.9..1.15).contains(&edge), "a near thing at five: {edge}");
        // Staying on it, the poison would only have been topped up, and the
        // burst is well worth its stamina.
        assert!(burst(5) > 1.7 * blows, "{} {blows}", burst(5));
    }
}

/// The passives.
#[cfg(test)]
mod passives {
    use super::{
        rules::tests::{DT, HERE, NORTH, fight, foe, go, nearly, told},
        *,
    };
    use crate::poison::LONG_DOSES;

    /// Seconds in which a dagger strikes and is ready again.
    const STAB: f32 = 0.5;

    fn press(skill: Skill) -> Controls {
        Controls {
            skill: Some(skill.def().slot),
            ..Controls::default()
        }
    }

    /// A Rogue with the perks `keys`, both skills and a dagger with no
    /// poison on it, a skeleton within its reach that looks at them, and
    /// another at each of `at` from them.
    fn prowl(keys: &[&str], at: &[Vec2]) -> Combat {
        let mut c = fight(keys, WeaponKind::Dagger);
        c.fighter.blade = true;
        c.fighter
            .learn([Some(Skill::Shadowstep), Some(Skill::CoupDeGrace)]);
        let stands = |off: Vec2| foe(EnemyKind::Skeleton, HERE + off);
        c.enemies.push(stands(NORTH * 0.8));
        c.enemies.extend(at.iter().map(|&off| stands(off)));
        c
    }

    /// Lets the enemy at `i` have lost the player, as in smoke.
    fn unaware(c: &mut Combat, i: usize) {
        c.enemies[i].lose(60.0);
    }

    fn stab(c: &mut Combat) -> Vec<Event> {
        go(c, Controls::tap(true), STAB)
    }

    fn lost(c: &Combat, i: usize) -> f32 {
        1000.0 - c.enemies[i].health
    }

    /// Dodges, and has a blow of 5 pass through it.
    fn slip(c: &mut Combat) {
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        go(c, dodge, DT);
        let outcome = c.fighter.receive(5.0, NORTH, NORTH, &mut Vec::new());
        assert_eq!(outcome, Outcome::Dodged);
        go(c, Controls::default(), 0.5);
    }

    #[test]
    fn soft_soles_rouse_no_one_by_a_kill_of_the_unaware() {
        // Whether one who has not seen the player hears of it.
        let heard = |keys: &[&str], aware: bool, health: f32| {
            let mut c = prowl(keys, &[NORTH * 4.0]);
            c.enemies[0].health = health;
            if !aware {
                unaware(&mut c, 0);
            }
            c.enemies[1].mind = Mind::Idle;
            c.enemies[1].stats.notice = 0.0;
            let events = stab(&mut c);
            (c.enemies[1].mind != Mind::Idle, told(&events, "soft-soles"))
        };
        assert_eq!(heard(&["soft-soles"], false, 5.0), (false, 1));
        assert_eq!(heard(&[], false, 5.0), (true, 0));
        // One that lives cries out.
        assert_eq!(heard(&["soft-soles"], false, 50.0), (true, 0));
        assert_eq!(heard(&["soft-soles"], true, 5.0), (false, 0));
    }

    #[test]
    fn knife_work_is_harder_from_behind() {
        for (facing, want) in [(NORTH, 16.0), (-NORTH, 10.0), (Vec2::X, 10.0)] {
            let mut c = prowl(&["knife-work"], &[]);
            c.enemies[0].face(facing);
            stab(&mut c);
            nearly(lost(&c, 0), want);
        }
    }

    #[test]
    fn catch_breath_is_for_those_dead_of_poison() {
        for (what, breath) in [(Lasting::Poison, 1), (Lasting::Bleed, 0)] {
            let mut c = prowl(&["catch-breath"], &[]);
            c.fighter.stamina = 10.0;
            c.fighter.stamina_regen = 0.0;
            c.enemies[0].health = 1.0;
            c.enemies[0].ails.dose(what, 10.0);
            let events = go(&mut c, Controls::default(), 1.0);
            assert!(!c.enemies[0].is_alive());
            assert_eq!(told(&events, "catch-breath"), breath, "{what:?}");
            nearly(c.fighter.stamina, 10.0 + 20.0 * breath as f32);
        }
        // Nor for one a blade felled.
        let mut c = prowl(&["catch-breath"], &[]);
        c.enemies[0].health = 5.0;
        c.enemies[0].ails.dose(Lasting::Poison, 1.0);
        assert_eq!(told(&stab(&mut c), "catch-breath"), 0);
    }

    #[test]
    fn a_strong_brew_chills_once_an_enemy_holds_all_the_poison_it_can() {
        let mut c = prowl(&["strong-brew"], &[]);
        c.fighter.venom = 1.0;
        for n in 1..=6 {
            let events = stab(&mut c);
            let e = &c.enemies[0];
            assert_eq!(e.chilled > 0.0, n >= 5, "dose {n}");
            assert_eq!(told(&events, "strong-brew"), usize::from(n == 5));
        }
        // For as long as the poison lasts.
        while c.enemies[0].ails.get(Lasting::Poison).is_some() {
            assert!(c.enemies[0].chilled > 0.0);
            go(&mut c, Controls::default(), DT);
        }
    }

    #[test]
    fn twist_the_knife_is_for_the_poisoned() {
        let mut c = prowl(&["twist-the-knife"], &[]);
        stab(&mut c);
        nearly(lost(&c, 0), 10.0);
        c.enemies[0].health = 1000.0;
        // Too little to matter, but poisoned all the same.
        c.enemies[0].ails.dose(Lasting::Poison, 1.0e-4);
        stab(&mut c);
        nearly(lost(&c, 0), 11.5);
    }

    #[test]
    fn vanish_loses_all_but_bosses_once_in_a_while_below_three_tenths() {
        let mut c = prowl(&["vanish"], &[]);
        let mut boss = foe(EnemyKind::TombGuardian, HERE + Vec2::X * 3.0);
        boss.mind = Mind::Chasing;
        c.enemies.push(boss);
        let mut hurt = |health: f32| {
            c.enemies[0].mind = Mind::Chasing;
            c.enemies[0].lost = 0.0;
            c.fighter.health = health;
            c.fighter.receive(10.0, NORTH, NORTH, &mut Vec::new());
            go(&mut c, Controls::default(), DT);
            assert!(!matches!(c.enemies[1].mind, Mind::Idle));
            c.enemies[0].lost
        };
        assert_eq!(hurt(100.0), 0.0, "not yet low");
        assert_eq!(hurt(65.0), 2.0);
        assert_eq!(hurt(65.0), 0.0, "not twice running");
    }

    #[test]
    fn opportunist_makes_the_next_blow_one_on_the_unaware() {
        let mut c = prowl(&["opportunist"], &[]);
        c.fighter.gear.ambush = 0.5;
        stab(&mut c);
        nearly(lost(&c, 0), 10.0);
        slip(&mut c);
        stab(&mut c);
        nearly(lost(&c, 0), 27.5);
        stab(&mut c);
        nearly(lost(&c, 0), 37.5);
        // It does not keep.
        slip(&mut c);
        go(&mut c, Controls::default(), rules::EDGE_TIME);
        stab(&mut c);
        nearly(lost(&c, 0), 47.5);
        // And is told of to the picks that ask for the unaware.
        let mut c = prowl(&["opportunist", "assassin"], &[]);
        c.enemies[0].health = 400.0;
        slip(&mut c);
        stab(&mut c);
        assert!(!c.enemies[0].is_alive());
    }

    #[test]
    fn a_chain_of_shadows_goes_on_from_a_kill_of_the_unaware() {
        for (aware, health, ready) in [(false, 5.0, true), (true, 5.0, false), (false, 50.0, false)]
        {
            let mut c = prowl(&["chain-of-shadows"], &[]);
            c.fighter.cooldowns[0] = 8.0;
            c.enemies[0].health = health;
            if !aware {
                unaware(&mut c, 0);
            }
            let events = stab(&mut c);
            assert_eq!(c.fighter.cooldowns[0] <= 0.0, ready, "{aware} {health}");
            assert_eq!(told(&events, "chain-of-shadows"), usize::from(ready));
        }
    }

    #[test]
    fn a_plague_bearer_s_coup_poisons_all_about_it() {
        // One within two tiles of the one stabbed, and one not.
        let at = [NORTH * 2.5, NORTH * 4.5];
        let coup = |keys: &[&str], controls: Controls, health: f32| {
            let mut c = prowl(keys, &at);
            c.enemies[0].health = health;
            go(&mut c, controls, 0.4);
            let doses = |i: usize| {
                let on = c.enemies[i].ails.get(Lasting::Poison);
                on.map_or(0.0, |on| on.strength / (crate::poison::DOSE * 20.0))
            };
            [doses(1).round(), doses(2)]
        };
        let bearer: &[&str] = &["plague-bearer"];
        let press = press(Skill::CoupDeGrace);
        assert_eq!(coup(bearer, press, 1000.0), [2.0, 0.0]);
        assert_eq!(coup(bearer, press, 5.0), [2.0, 0.0], "over its body too");
        assert_eq!(coup(bearer, Controls::tap(true), 1000.0), [0.0, 0.0]);
        assert_eq!(coup(&[], press, 1000.0), [0.0, 0.0]);
    }

    #[test]
    fn an_assassin_kills_the_unaware_below_half_health_but_for_bosses() {
        for (kind, aware, health, kills) in [
            (EnemyKind::Skeleton, false, 490.0, true),
            (EnemyKind::Skeleton, false, 510.0, false),
            (EnemyKind::Skeleton, true, 490.0, false),
            (EnemyKind::TombGuardian, false, 490.0, false),
        ] {
            let mut c = prowl(&["assassin"], &[]);
            c.enemies[0] = foe(kind, HERE + NORTH * 0.8);
            c.enemies[0].health = health;
            if !aware {
                unaware(&mut c, 0);
            }
            let events = stab(&mut c);
            assert_eq!(!c.enemies[0].is_alive(), kills, "{kind:?} {health}");
            assert_eq!(told(&events, "assassin"), usize::from(kills));
        }
    }

    #[test]
    fn a_long_goodbye_builds_to_eight_doses_and_a_coup_takes_them_all() {
        let mut c = prowl(&["long-goodbye", "strong-brew"], &[]);
        c.fighter.venom = 1.0;
        for n in 1..=9 {
            let events = stab(&mut c);
            let on = c.enemies[0].ails.get(Lasting::Poison).unwrap();
            nearly(on.strength, (n as f32).min(LONG_DOSES));
            nearly(on.share, on.strength / LONG_DOSES);
            assert_eq!(
                told(&events, "long-goodbye"),
                usize::from((6..=8).contains(&n))
            );
            // It is not all it can hold before the eighth.
            assert_eq!(c.enemies[0].chilled > 0.0, n >= 8, "dose {n}");
        }
        // Back from where nine blows have shoved it.
        c.enemies[0].pos = HERE + NORTH * 0.8;
        let before = lost(&c, 0);
        let on = c.enemies[0].ails.get(Lasting::Poison).unwrap();
        let mut events = Vec::new();
        c.coup_de_grace(&rules::tests::hall(), HERE, NORTH, &mut events);
        nearly(lost(&c, 0) - before, on.owed() * COUP_SHARE + 10.0);
        // The stab leaves the first of the next.
        nearly(
            c.enemies[0].ails.get(Lasting::Poison).unwrap().strength,
            1.0,
        );
    }
}
