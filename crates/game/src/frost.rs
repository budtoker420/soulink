//! The frost flask (spec 4.5): thrown at the enemy looked at, it bursts and
//! chills every enemy it can reach.
//!
//! It is no shot and no blow: it does no harm, no rule or enchant answers it,
//! and one that had not noticed the player has not noticed this. What it is
//! for is what the chilled are open to.

use engine::glam::Vec2;

use crate::combat::{Combat, Enemy, Event, line_of_sight};
use crate::grid::TileGrid;

/// How far from where it bursts the cold reaches, in tiles.
pub const REACH: f32 = 2.5;
/// Seconds what is caught in it is chilled for.
pub const CHILL_TIME: f32 = 5.0;
/// How far it can be thrown, in tiles.
pub const THROW: f32 = 7.0;

/// Where one thrown from `from` along `forward` bursts: on the enemy looked
/// at, or with nobody there as far off as it goes, short of the first wall.
pub fn lands(combat: &Combat, grid: &impl TileGrid, from: Vec2, forward: Vec2) -> Vec2 {
    if let Some(i) = combat.aimed_at(grid, from, forward, THROW) {
        return combat.enemies[i].pos;
    }
    /// How far short of a wall it may burst.
    const STEP: f32 = 0.1;
    (1..=(THROW / STEP).round() as u32)
        .map(|n| from + forward * (n as f32 * STEP))
        .take_while(|&at| line_of_sight(grid, from, at))
        .last()
        .unwrap_or(from)
}

/// Bursts one at `pos` among `enemies`: each that is near it, and that no
/// wall hides from it, is chilled, or keeps a longer chill it had. One that
/// passes for a chest is not, or the count would give it away. Returns how
/// many it caught.
pub fn burst(
    enemies: &mut [Enemy],
    grid: &impl TileGrid,
    pos: Vec2,
    events: &mut Vec<Event>,
) -> usize {
    let mut caught = 0;
    for e in enemies {
        if e.is_alive()
            && !e.is_beyond_harm()
            && !e.disguised()
            && e.pos.distance(pos) <= REACH
            && line_of_sight(grid, pos, e.pos)
        {
            e.chilled = e.chilled.max(CHILL_TIME);
            caught += 1;
        }
    }
    events.push(Event::FrostBurst { pos });
    caught
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{EnemyKind, Mind},
        grid::AsciiGrid,
        items::{Class, Consumable, Place},
        potions::{Drink, on_the_belt},
        run::Run,
        world::World,
    };

    const HERE: Vec2 = Vec2::new(1.5, 1.5);

    /// Two long halls with a wall between them.
    fn halls() -> AsciiGrid {
        AsciiGrid::new(&[
            "##############",
            "#............#",
            "##############",
            "#............#",
            "##############",
        ])
    }

    fn idle(pos: Vec2) -> Enemy {
        Enemy::new(EnemyKind::Skeleton, false, 1, pos)
    }

    #[test]
    fn it_bursts_on_the_one_looked_at_or_as_far_as_it_goes() {
        let g = halls();
        let mut c = Combat::new();
        let lands_at = |c: &Combat, forward| lands(c, &g, HERE, forward);
        let far = lands_at(&c, Vec2::X);
        assert!((far.x - HERE.x - THROW).abs() < 1e-3, "{far}");
        // Short of a wall, and never in it or past it.
        let short = lands_at(&c, -Vec2::X);
        assert!((1.0..1.11).contains(&short.x), "{short}");
        let near = lands_at(&c, Vec2::Y);
        assert!((1.89..=2.0).contains(&near.y), "{near}");
        // On an enemy in sight, on none out of reach or behind a wall.
        c.enemies = vec![idle(HERE + Vec2::X * 5.0)];
        assert_eq!(lands_at(&c, Vec2::X), c.enemies[0].pos);
        c.enemies = vec![idle(HERE + Vec2::X * 9.0)];
        assert_eq!(lands_at(&c, Vec2::X), far);
        c.enemies = vec![idle(HERE + Vec2::Y * 2.0)];
        assert_eq!(lands_at(&c, Vec2::Y), near);
    }

    #[test]
    fn it_chills_all_it_can_reach_and_does_nothing_else_to_them() {
        let g = halls();
        let at = Vec2::new(5.5, 1.5);
        let mut foes = vec![
            idle(at),
            idle(at + Vec2::X * (REACH - 0.1)),
            idle(at - Vec2::X),
            idle(at + Vec2::X * (REACH + 0.1)),
            // In the other hall, a wall between.
            idle(at + Vec2::Y * 2.0),
            idle(at),
            Enemy::new(EnemyKind::Lord, false, 1, at),
            Enemy::new(EnemyKind::Lord, false, 1, at),
            Enemy::new(EnemyKind::Mimic, false, 1, at),
        ];
        // One that is chilled for longer already, one dead, a boss on its
        // way home, and a mimic nobody has found out.
        foes[2].chilled = 9.0;
        foes[5].mind = Mind::Dying { t: 0.0 };
        foes[7].mind = Mind::Returning { t: 0.0 };
        let mut events = Vec::new();
        let was = foes.clone();
        assert_eq!(burst(&mut foes, &g, at, &mut events), 4);
        assert_eq!(events, [Event::FrostBurst { pos: at }]);
        let chilled: Vec<f32> = foes.iter().map(|e| e.chilled).collect();
        let t = CHILL_TIME;
        assert_eq!(chilled, [t, t, 9.0, 0.0, 0.0, 0.0, t, 0.0, 0.0]);
        // But for that they are as they were: unhurt, and none the wiser.
        for (mut e, mut was) in foes.into_iter().zip(was) {
            (e.chilled, was.chilled) = (0.0, 0.0);
            assert_eq!(e, was);
        }
    }

    #[test]
    fn a_flask_is_thrown_from_the_belt_by_anyone_and_used_up() {
        for class in Class::ALL {
            let mut world = World::with_class(Run::new(1), class);
            world.combat.enemies.clear();
            let ahead = world.player.pos + world.player.forward() * 0.8;
            for caught in [0, 1] {
                on_the_belt(&mut world, Consumable::FrostFlask);
                let Drink::Drank(told) = world.drink_belt(0) else {
                    panic!("{class:?}: not thrown");
                };
                assert_eq!(told.contains("1 enemy is chilled"), caught == 1);
                assert!(world.character.inventory.get(Place::Belt(0)).is_none());
                let e = world.combat.enemies.pop();
                assert_eq!(e.map(|e| (e.chilled, e.mind)), {
                    (caught == 1).then_some((CHILL_TIME, Mind::Idle))
                });
                // The burst is told to the ears and the eyes next tick.
                world.tick(&engine::InputState::default(), 1.0 / 60.0);
                let burst = |e: &Event| matches!(e, Event::FrostBurst { .. });
                assert!(world.events.iter().any(burst));
                world.combat.enemies = vec![idle(ahead)];
            }
            // The dead throw nothing.
            on_the_belt(&mut world, Consumable::FrostFlask);
            world.combat.fighter.health = 0.0;
            assert_eq!(world.drink_belt(0), Drink::Refused("You are dead"));
            assert!(world.character.inventory.get(Place::Belt(0)).is_some());
        }
    }
}
