//! Gates, the levers that open them, and doors barred on one side: how
//! they are opened, swung and drawn. (How a floor comes by them is the
//! generator's: see [`dungeon::Gate`] and [`dungeon::Barred`].)
//!
//! A shut door's tile blocks as a wall does until its leaf has swung right
//! back, and is an ordinary door from then on. The floor's mesh draws the
//! doorway of such a door, shut or open, and never a leaf in it
//! ([`crate::grid::TileGrid::hung`]): the leaf is a model, drawn here shut,
//! on its way or open, and so are the levers.

use std::f32::consts::PI;

use dungeon::{Floor, Gate, Lever};
use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{self, ModelSet},
    combat, interact, map_ui,
    models::{LEAF_WIDTH, LEVER_PIVOT, Model},
    particles::Effect,
    sound::{self, Listener},
    world::{FOG_END, Used, World},
};

/// A tile of the floor: that a door is on, here.
type DoorTile = (u32, u32);

/// Seconds a lever's arm takes to come down: its gate stirs once it has.
pub const LEVER_TIME: f32 = 0.4;
/// Seconds a door's leaf takes to swing open.
pub const SWING_TIME: f32 = 0.8;

/// What the player is offered.
const PULL_PROMPT: &str = "E  Pull the lever";
const UNBAR_PROMPT: &str = "E  Unbar the door";
/// What they are told: of a gate a lever has just set moving, of a door
/// that is barred on its other side, and of a gate they try by hand.
const GATE_OPENS: &str = "A gate grinds open";
const FAR_SIDE: &str = "Barred from the other side";
const NEEDS_LEVER: &str = "A lever somewhere opens this gate";

/// How high on its wall a lever's pivot is: about where the hand hangs.
const LEVER_HEIGHT: f32 = 0.62;
/// How far off its wall a lever is reached for.
const LEVER_OUT: f32 = 0.05;
/// A lever faces whoever looks this nearly straight at its wall (a cosine:
/// 60 degrees either side).
const FACING_WALL: f32 = 0.5;
/// How far a lever's arm leans out from straight up before it is pulled,
/// and after.
const ARM_UP: f32 = 25.0 * PI / 180.0;
const ARM_DOWN: f32 = 150.0 * PI / 180.0;

/// How far into its doorway a shut leaf hangs, right behind the posts of
/// the mouth it hangs at.
const LEAF_DEEP: f32 = 0.185;
/// How far a leaf swings: not quite square, so that it lies clear of the
/// posts at the other mouth.
const LEAF_OPEN: f32 = 82.0 * PI / 180.0;
/// How dark a leaf is against its model: as the timber round it.
const LEAF_SHADE: Vec3 = Vec3::splat(0.85);

/// Doors and levers further than this from the camera are not drawn: the
/// fog has swallowed them.
const DRAW_DISTANCE: f32 = FOG_END + 1.0;
/// Falls of grit a second off a door that is moving.
const GRIT: f32 = 9.0;

/// A door on its way open.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Swing {
    door: DoorTile,
    /// Seconds since its leaf stirred. Less than nothing while the lever
    /// that opens it is still coming down.
    age: f32,
}

/// The doors of the floor the player is on that are on their way open. All
/// the rest the floor says itself: a door it still has shut and that is not
/// here is shut, and any other is open.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Doors {
    swings: Vec<Swing>,
}

impl Doors {
    /// Sets the door on `door` swinging, `wait` seconds from now.
    fn open(&mut self, door: DoorTile, wait: f32) {
        if !self.is_opening(door) {
            self.swings.push(Swing { door, age: -wait });
        }
    }

    /// Whether the door on `door` is on its way open: its lever pulled or
    /// its bar off, though it still blocks.
    pub fn is_opening(&self, door: DoorTile) -> bool {
        self.swings.iter().any(|s| s.door == door)
    }

    /// Runs `dt` on. Gives back the doors whose leaves began to move in it,
    /// and takes out those that came to rest, open, and gives them back too.
    fn tick(&mut self, dt: f32) -> (Vec<DoorTile>, Vec<DoorTile>) {
        let (mut stirred, mut opened) = (Vec::new(), Vec::new());
        self.swings.retain_mut(|s| {
            let before = s.age;
            s.age += dt;
            if before <= 0.0 && s.age > 0.0 {
                stirred.push(s.door);
            }
            let done = s.age >= SWING_TIME;
            if done {
                opened.push(s.door);
            }
            !done
        });
        (stirred, opened)
    }

    /// How far open the leaf on `door` stands on `floor`, 0 to 1.
    fn leaf(&self, floor: &Floor, door: DoorTile) -> f32 {
        if !shut(floor, door) {
            return 1.0;
        }
        let swing = self.swings.iter().find(|s| s.door == door);
        swing.map_or(0.0, |s| eased(s.age / SWING_TIME))
    }

    /// How far down the arm of `gate`'s lever is on `floor`, 0 to 1.
    fn arm(&self, floor: &Floor, gate: &Gate) -> f32 {
        if !shut(floor, gate.door) {
            return 1.0;
        }
        let swing = self.swings.iter().find(|s| s.door == gate.door);
        swing.map_or(0.0, |s| eased(1.0 + s.age / LEVER_TIME))
    }

    /// Whether the lever of `gate` has been pulled.
    fn pulled(&self, floor: &Floor, gate: &Gate) -> bool {
        !shut(floor, gate.door) || self.is_opening(gate.door)
    }

    /// The levers of `floor` as the map marks them.
    pub fn marks(&self, floor: &Floor) -> Vec<map_ui::LeverMark> {
        let mark = |gate: &Gate| map_ui::LeverMark {
            at: gate.lever.at,
            face: gate.lever.face,
            pulled: self.pulled(floor, gate),
        };
        floor.gates.iter().map(mark).collect()
    }
}

/// Whether `door` still has its door shut in it (on its way open or not).
fn shut(floor: &Floor, (x, y): DoorTile) -> bool {
    floor.tile(x as i32, y as i32).is_shut_door()
}

fn eased(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The middle of a tile.
fn centre((x, y): DoorTile) -> Vec2 {
    Vec2::new(x as f32 + 0.5, y as f32 + 0.5)
}

fn step((dx, dy): (i32, i32)) -> Vec2 {
    Vec2::new(dx as f32, dy as f32)
}

/// The foot of the wall face `lever` is on, under its middle.
pub fn mount(lever: &Lever) -> Vec2 {
    centre(lever.at) + 0.5 * step(lever.face)
}

/// The step from `door` out of one of its two mouths; the other is the
/// opposite way.
fn way_through(floor: &Floor, door: DoorTile) -> (i32, i32) {
    let open = |(dx, dy): (i32, i32)| {
        let tile = floor.tile(door.0 as i32 + dx, door.1 as i32 + dy);
        tile.is_walkable() || tile.is_doorway()
    };
    if open((0, -1)) || open((0, 1)) {
        (0, -1)
    } else {
        (1, 0)
    }
}

/// The step from `door` to the mouth its leaf hangs at: the side its bar is
/// on, or for a gate the outside of the vault it closes.
fn hung_at(floor: &Floor, door: DoorTile) -> (i32, i32) {
    if let Some(barred) = floor.barred_at(door.0, door.1) {
        return (
            barred.from.0 as i32 - door.0 as i32,
            barred.from.1 as i32 - door.1 as i32,
        );
    }
    let (dx, dy) = way_through(floor, door);
    let vault = floor.gate_at(door.0, door.1).and_then(|g| g.vault);
    let (x, y) = (door.0 as i32 + dx, door.1 as i32 + dy);
    let inside = vault.is_some() && floor.room_index_at(x as u32, y as u32) == vault;
    if inside { (-dx, -dy) } else { (dx, dy) }
}

/// Where a leaf goes that hangs in `door` at the mouth `front` steps to,
/// `open` of the way open (0 to 1): shut, it closes that mouth, its -Z face
/// outwards, and it swings away from it into the doorway.
fn leaf_pose(door: DoorTile, front: (i32, i32), open: f32) -> Mat4 {
    let f = step(front);
    actors::standing(centre(door) + f * (0.5 - LEAF_DEEP), f.x.atan2(-f.y))
        * Mat4::from_translation(Vec3::X * (-0.5 * LEAF_WIDTH))
        * Mat4::from_rotation_y(-LEAF_OPEN * open)
}

/// Where a lever's plate goes on its wall, and its arm, `down` of the way
/// down (0 to 1).
fn lever_pose(lever: &Lever, down: f32) -> (Mat4, Mat4) {
    let out = -step(lever.face);
    let plate = Mat4::from_translation(Vec3::Y * LEVER_HEIGHT)
        * actors::standing(mount(lever), out.x.atan2(-out.y));
    let lean = ARM_UP + (ARM_DOWN - ARM_UP) * down;
    let arm = plate * Mat4::from_translation(LEVER_PIVOT) * Mat4::from_rotation_x(-lean);
    (plate, arm)
}

/// Adds the levers of `floor` and the leaves of its gates and barred doors
/// to `scene`, those near enough to `camera` (on the ground) to be seen.
pub fn draw(scene: &mut Scene, models: &ModelSet, floor: &Floor, doors: &Doors, camera: Vec2) {
    let near = |p: Vec2| p.distance(camera) <= DRAW_DISTANCE;
    let gates = floor.gates.iter().map(|g| (g.door, Model::GateLeaf));
    let barred = floor.barred.iter().map(|b| (b.door, Model::BarredLeaf));
    for (door, model) in gates.chain(barred).filter(|(door, _)| near(centre(*door))) {
        let at = leaf_pose(door, hung_at(floor, door), doors.leaf(floor, door));
        scene.draw(models.id(model), at, LEAF_SHADE);
    }
    for gate in floor.gates.iter().filter(|g| near(mount(&g.lever))) {
        let (plate, arm) = lever_pose(&gate.lever, doors.arm(floor, gate));
        scene.draw(models.id(Model::Lever), plate, Vec3::ONE);
        scene.draw(models.id(Model::LeverArm), arm, Vec3::ONE);
    }
}

/// What the use key finds of these before the player.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Found {
    /// A lever not yet pulled, in reach.
    Lever(Lever),
    /// A barred door, from the side its bar is on.
    Bar(DoorTile),
    /// A barred door from its other side, or a gate.
    Held(DoorTile, &'static str),
}

impl World {
    /// The gate, lever or barred door the player is using, if any. A door
    /// on its way open is nobody's to use.
    fn door_in_reach(&self) -> Option<Found> {
        let (pos, forward) = (self.player.pos, self.player.forward());
        let faced = interact::facing_tile(&self.floor, pos, forward, interact::REACH)
            .map(|(x, y)| (x as u32, y as u32))
            .filter(|&door| shut(&self.floor, door) && !self.doors.is_opening(door));
        let barred = faced.and_then(|(x, y)| self.floor.barred_at(x, y));
        // On the bar's side of the door: on `from`, or in line behind it.
        if let Some(b) = barred
            && (pos - centre(b.door)).dot(centre(b.from) - centre(b.door)) > 0.0
        {
            return Some(Found::Bar(b.door));
        }
        let levers: Vec<Lever> = self
            .floor
            .gates
            .iter()
            .filter(|gate| !self.doors.pulled(&self.floor, gate))
            .map(|gate| gate.lever)
            .filter(|lever| forward.dot(step(lever.face)) >= FACING_WALL)
            .collect();
        let spots = levers
            .iter()
            .map(|lever| (mount(lever) - LEVER_OUT * step(lever.face), 0.0));
        let lever = interact::reaching_for(&self.floor, pos, forward, interact::REACH, spots);
        if let Some(i) = lever {
            return Some(Found::Lever(levers[i]));
        }
        let why = if barred.is_some() {
            FAR_SIDE
        } else {
            NEEDS_LEVER
        };
        faced.map(|door| Found::Held(door, why))
    }

    /// What the use key would do to a lever or a barred door right now, as
    /// a prompt. A door that will not open from here never prompts.
    pub(crate) fn door_prompt(&self) -> Option<String> {
        match self.door_in_reach()? {
            Found::Lever(_) => Some(PULL_PROMPT.to_string()),
            Found::Bar(_) => Some(UNBAR_PROMPT.to_string()),
            Found::Held(..) => None,
        }
    }

    /// The use key's duty by these doors: pull the lever in reach, take the
    /// bar off a door from its own side, or be told why a door stays shut.
    /// `None` if there is none of that to do.
    pub(crate) fn use_door(&mut self) -> Option<Used> {
        Some(match self.door_in_reach()? {
            Found::Lever(lever) => {
                for gate in self.floor.gates.iter().filter(|g| g.lever == lever) {
                    if shut(&self.floor, gate.door) {
                        self.doors.open(gate.door, LEVER_TIME);
                    }
                }
                Used::PulledLever(lever.at.0, lever.at.1)
            }
            Found::Bar(door) => {
                self.doors.open(door, 0.0);
                Used::Unbarred(door.0, door.1)
            }
            Found::Held(door, why) => {
                self.notify(why);
                Used::Held(door.0, door.1)
            }
        })
    }

    /// One tick of the doors on their way open. One that has swung right
    /// back is a door like any other from here on.
    pub(crate) fn tick_doors(&mut self, dt: f32) {
        if self.doors.swings.is_empty() {
            return;
        }
        let (stirred, opened) = self.doors.tick(dt);
        for door in stirred {
            self.door_stirs(door);
        }
        for i in 0..self.doors.swings.len() {
            let Swing { door, age } = self.doors.swings[i];
            if age > 0.0 && self.particles.due(GRIT, dt) {
                let aside = self.particles.between(-0.35, 0.35);
                self.crumble(door, aside, 0.6);
            }
        }
        for door in opened {
            self.floor.open_door(door.0, door.1);
            self.floor_changed();
            // Whatever was shut in has a way out now.
            self.combat.ground_changed();
            self.kick_up(door);
        }
    }

    /// The leaf on `door` begins to move. A gate is heard doing it from
    /// where it is, and the player told, and shown it on their map: they
    /// may be anywhere on the floor.
    fn door_stirs(&mut self, door: DoorTile) {
        for aside in [-0.3, 0.0, 0.3] {
            self.crumble(door, aside, 1.0);
        }
        self.kick_up(door);
        if self.floor.gate_at(door.0, door.1).is_none() {
            return;
        }
        self.notify(GATE_OPENS);
        let (dx, dy) = way_through(&self.floor, door);
        for k in [-1, 0, 1] {
            let (x, y) = (door.0 as i32 + k * dx, door.1 as i32 + k * dy);
            self.explored.mark(x, y);
        }
        let me = Listener::of(&self.player);
        let hidden = self
            .mouths(door)
            .iter()
            .all(|&p| !combat::line_of_sight(&self.floor, me.pos, p));
        self.sfx
            .play(sound::gate_cue(centre(door), me.pos), me, hidden);
    }

    /// Just outside `door` at either mouth: where what falls off it falls,
    /// for its own tile is as good as wall until it is open.
    fn mouths(&self, door: DoorTile) -> [Vec2; 2] {
        let out = 0.55 * step(way_through(&self.floor, door));
        [centre(door) + out, centre(door) - out]
    }

    /// Lets grit fall from over `door`, either side of it, `aside` of its
    /// middle.
    fn crumble(&mut self, door: DoorTile, aside: f32, strength: f32) {
        let across = step(way_through(&self.floor, door)).perp();
        for p in self.mouths(door) {
            let p = p + across * aside;
            self.particles.burst(
                Effect::Grit,
                Vec3::new(p.x, crate::floor_mesh::DOOR_HEIGHT, p.y),
                Vec3::NEG_Y,
                strength,
            );
        }
    }

    /// Dust off the floor at the foot of `door`, either side of it.
    fn kick_up(&mut self, door: DoorTile) {
        for p in self.mouths(door) {
            self.particles
                .burst(Effect::Dust, Vec3::new(p.x, 0.1, p.y), Vec3::Y, 1.5);
        }
    }

    /// Opens every gate and barred door on the floor, for picturing them
    /// (`--open-doors`), not part of play.
    pub fn open_every_door(&mut self) {
        self.doors = Doors::default();
        for (x, y) in self.floor.shut_doors() {
            self.floor.open_door(x, y);
        }
        self.floor_changed();
        self.combat.ground_changed();
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use dungeon::{Barred, DartTrap, Room, Tile};
    use engine::{InputState, KeyCode, MeshData};

    use super::*;
    use crate::{
        collision,
        combat::{Enemy, EnemyKind, Mind},
        decor, floor_mesh,
        floor_mesh::{DOOR_HEIGHT, WALL_HEIGHT},
        models::{self, Model},
        player::{self, Player},
        rock::Rock,
        run::Run,
        strata,
        textures::layer,
        torches,
    };

    const DT: f32 = 1.0 / 60.0;
    const NORTH: f32 = 0.0;
    const EAST: f32 = FRAC_PI_2;
    const SOUTH: f32 = 2.0 * FRAC_PI_2;
    const WEST: f32 = 3.0 * FRAC_PI_2;

    /// Two gates, a door barred on its south side and an ordinary door.
    const HALLS: [&str; 8] = [
        "###############",
        "#.....#.......#",
        "#.@...G.......#",
        "#.....#.......#",
        "###=####G##+###",
        "#.............#",
        "#............>#",
        "###############",
    ];
    const EAST_GATE: (u32, u32) = (6, 2);
    const SOUTH_GATE: (u32, u32) = (8, 4);
    const BARRED: (u32, u32) = (3, 4);

    fn halls() -> Floor {
        let mut floor = Floor::from_ascii(&HALLS);
        let lever = |at, face| Lever { at, face };
        floor.gates = vec![
            Gate {
                door: EAST_GATE,
                lever: lever((1, 2), (-1, 0)),
                vault: Some(1),
            },
            Gate {
                door: SOUTH_GATE,
                lever: lever((4, 1), (0, -1)),
                vault: None,
            },
        ];
        floor.barred = vec![Barred {
            door: BARRED,
            from: (3, 5),
        }];
        floor.rooms = [(1, 1, 5, 3), (7, 1, 7, 3), (1, 5, 13, 2)]
            .map(|(x, y, w, h)| Room {
                x,
                y,
                w,
                h,
                secret: false,
            })
            .to_vec();
        floor
    }

    /// A game on [`halls`], with nobody and nothing standing about.
    fn in_the_halls() -> World {
        let mut world = World::new(Run::new(3));
        world.set_floor(halls());
        world.combat.enemies.clear();
        world.combat.props.clear();
        world
    }

    fn stand(world: &mut World, x: f32, y: f32, yaw: f32) {
        world.player = Player::new(Vec2::new(x, y), yaw);
    }

    /// Ticks `world` for `seconds` with `keys` pressed on the first tick
    /// and held.
    fn run(world: &mut World, keys: &[KeyCode], seconds: f32) {
        let mut input = InputState::default();
        for &key in keys {
            input.key(key, true);
        }
        for _ in 0..(seconds / DT).round() as u32 {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    fn tile(world: &World, (x, y): (u32, u32)) -> Tile {
        world.floor.tile(x as i32, y as i32)
    }

    /// Stands the player at the lever of the east gate, facing it.
    fn at_the_lever(world: &mut World) {
        stand(world, 1.5, 2.5, WEST);
    }

    #[test]
    fn a_lever_opens_its_own_gate_and_no_other() {
        let mut world = in_the_halls();
        at_the_lever(&mut world);
        assert_eq!(world.use_key(), Used::PulledLever(1, 2));
        // The lever comes down first, and the gate swings after it.
        run(&mut world, &[], LEVER_TIME + SWING_TIME - 0.05);
        assert_eq!(tile(&world, EAST_GATE), Tile::Gate);
        world.mesh_uploaded_for_test();
        run(&mut world, &[], 0.1);
        assert_eq!(tile(&world, EAST_GATE), Tile::Door);
        assert!(world.mesh_dirty());
        assert_eq!(world.doors, Doors::default());
        assert_eq!(world.floor.shut_doors(), [BARRED, SOUTH_GATE]);
        // The other lever is still up, and does the same for the other.
        stand(&mut world, 4.5, 1.5, NORTH);
        assert_eq!(world.use_key(), Used::PulledLever(4, 1));
        run(&mut world, &[], LEVER_TIME + SWING_TIME + 0.05);
        assert_eq!(world.floor.shut_doors(), [BARRED]);
    }

    #[test]
    fn the_use_key_pulls_a_lever_and_a_second_pull_does_nothing() {
        let mut world = in_the_halls();
        at_the_lever(&mut world);
        run(&mut world, &[KeyCode::KeyE], DT);
        assert!(world.doors.is_opening(EAST_GATE));
        let pulled = world.doors.clone();
        assert_eq!(world.use_key(), Used::Nothing);
        assert_eq!(world.doors, pulled, "pulled twice while it came down");
        assert_eq!(world.prompt(), None);
        run(&mut world, &[], 2.0);
        assert_eq!(world.use_key(), Used::Nothing);
        assert_eq!(world.prompt(), None);
        assert_eq!(tile(&world, EAST_GATE), Tile::Door);
    }

    #[test]
    fn a_lever_is_worked_only_by_someone_facing_its_wall_in_reach() {
        let mut world = in_the_halls();
        for (x, yaw, works) in [
            (1.5, WEST, true),
            (1.5, WEST + 0.6, true),
            // Hard up against it but looking along the wall, or away.
            (1.3, NORTH, false),
            (1.3, EAST, false),
            // From the next tile, as far as the hand goes.
            (2.2, WEST, true),
            (2.5, WEST, false),
        ] {
            stand(&mut world, x, 2.5, yaw);
            let expect = works.then_some("E  Pull the lever");
            assert_eq!(world.prompt().as_deref(), expect, "{x} {yaw}");
        }
    }

    #[test]
    fn a_barred_door_refuses_the_far_side_and_opens_from_its_own() {
        let mut world = in_the_halls();
        stand(&mut world, 3.5, 3.5, SOUTH);
        assert_eq!(world.prompt(), None);
        assert_eq!(world.use_key(), Used::Held(3, 4));
        assert_eq!(world.notice(), Some("Barred from the other side"));
        run(&mut world, &[], 2.0);
        assert_eq!(tile(&world, BARRED), Tile::Barred);
        // From where the bar is.
        stand(&mut world, 3.5, 5.5, NORTH);
        assert_eq!(world.prompt().as_deref(), Some("E  Unbar the door"));
        assert_eq!(world.use_key(), Used::Unbarred(3, 4));
        assert_eq!(world.prompt(), None);
        assert_eq!(world.use_key(), Used::Nothing, "it is already moving");
        run(&mut world, &[], SWING_TIME - 0.05);
        assert_eq!(tile(&world, BARRED), Tile::Barred);
        run(&mut world, &[], 0.1);
        assert_eq!(tile(&world, BARRED), Tile::Door);
        // No gate moved, and none was told of.
        assert_eq!(world.floor.shut_doors(), [EAST_GATE, SOUTH_GATE]);
        assert_eq!(world.notice(), None);
        assert_eq!(world.use_key(), Used::Nothing);
    }

    #[test]
    fn a_gate_tried_by_hand_says_a_lever_opens_it() {
        let mut world = in_the_halls();
        for (x, yaw) in [(5.5, EAST), (7.5, WEST)] {
            stand(&mut world, x, 2.5, yaw);
            assert_eq!(world.prompt(), None);
            assert_eq!(world.use_key(), Used::Held(6, 2));
            assert_eq!(world.notice(), Some("A lever somewhere opens this gate"));
        }
        assert_eq!(world.doors, Doors::default());
    }

    #[test]
    fn a_shut_door_blocks_the_body_and_the_eye_and_an_open_one_neither() {
        let mut world = in_the_halls();
        for (door, a, b) in [
            (EAST_GATE, Vec2::new(5.5, 2.5), Vec2::new(7.5, 2.5)),
            (BARRED, Vec2::new(3.5, 3.5), Vec2::new(3.5, 5.5)),
        ] {
            let across = |world: &World| {
                (
                    combat::line_of_sight(&world.floor, a, b),
                    collision::overlaps_wall(&world.floor, centre(door), player::RADIUS),
                )
            };
            assert_eq!(across(&world), (false, true));
            world.doors.open(door, 0.0);
            run(&mut world, &[], SWING_TIME * 0.9);
            assert_eq!(across(&world), (false, true), "still on its way");
            run(&mut world, &[], SWING_TIME * 0.2);
            assert_eq!(across(&world), (true, false));
        }
    }

    #[test]
    fn nothing_walks_through_a_door_still_swinging() {
        let mut world = in_the_halls();
        // Leaning on the door from the first moment it moves.
        stand(&mut world, 5.4, 2.5, EAST);
        world.doors.open(EAST_GATE, 0.0);
        let mut input = InputState::default();
        input.key(KeyCode::KeyW, true);
        let mut ticks = 0;
        while tile(&world, EAST_GATE) == Tile::Gate {
            world.tick(&input, DT);
            input.end_tick();
            assert!(world.player.pos.x <= 6.0 - player::RADIUS + 1e-3);
            ticks += 1;
        }
        assert!((47..=49).contains(&ticks), "{ticks} ticks");
        run(&mut world, &[KeyCode::KeyW], 1.0);
        assert!(world.player.pos.x > 7.0, "{}", world.player.pos);
    }

    #[test]
    fn what_is_shut_in_a_vault_knows_nothing_until_the_gate_opens() {
        let mut world = in_the_halls();
        world.combat.enemies.push(Enemy::new(
            EnemyKind::Skeleton,
            false,
            1,
            Vec2::new(7.5, 2.5),
        ));
        // As near as anyone can come, for a good while.
        stand(&mut world, 6.0 - player::RADIUS, 2.5, EAST);
        run(&mut world, &[], 3.0);
        assert_eq!(world.combat.enemies[0].mind, Mind::Idle);
        // One that is after them all the same does not get out.
        world.combat.enemies[0].mind = Mind::Chasing;
        for _ in 0..180 {
            run(&mut world, &[], DT);
            assert!(world.combat.enemies[0].pos.x > 7.0);
        }
        assert_eq!(world.combat.fighter.health, world.combat.fighter.max_health);
        // The gate opens, and it does.
        world.combat.enemies[0].mind = Mind::Idle;
        stand(&mut world, 3.5, 2.5, EAST);
        world.doors.open(EAST_GATE, 0.0);
        run(&mut world, &[], SWING_TIME + 3.0);
        assert_ne!(world.combat.enemies[0].mind, Mind::Idle);
        assert!(world.combat.enemies[0].pos.x < 6.0);
    }

    #[test]
    fn a_gate_that_opens_far_off_is_told_of_and_shown_on_the_map() {
        let mut world = in_the_halls();
        // The south gate's lever is out of sight of it.
        stand(&mut world, 4.5, 1.5, NORTH);
        world.look_around();
        let seen = |world: &World| {
            [(8, 3), (8, 4), (8, 5), (7, 3), (9, 5)].map(|(x, y)| world.explored.is_seen(x, y))
        };
        assert_eq!(seen(&world), [false; 5]);
        assert_eq!(world.use_key(), Used::PulledLever(4, 1));
        run(&mut world, &[], LEVER_TIME - 0.05);
        assert_eq!(world.notice(), None);
        assert_eq!(seen(&world), [false; 5]);
        run(&mut world, &[], 0.1);
        assert_eq!(world.notice(), Some("A gate grinds open"));
        // The gate and the tile either side of it, and no more.
        assert_eq!(seen(&world), [true, true, true, false, false]);
    }

    #[test]
    fn the_map_marks_levers_bright_until_they_are_pulled() {
        let mut world = in_the_halls();
        let pulled = |world: &World| -> Vec<bool> {
            let marks = world.doors.marks(&world.floor);
            assert_eq!(marks[0].at, (1, 2));
            assert_eq!(marks[0].face, (-1, 0));
            marks.iter().map(|m| m.pulled).collect()
        };
        assert_eq!(pulled(&world), [false, false]);
        at_the_lever(&mut world);
        world.use_key();
        assert_eq!(pulled(&world), [true, false]);
        run(&mut world, &[], 2.0);
        assert_eq!(pulled(&world), [true, false]);
        assert_eq!(map_ui::Mark::of(Tile::Gate), map_ui::Mark::Shut);
        assert_eq!(map_ui::Mark::of(Tile::Barred), map_ui::Mark::Shut);
    }

    #[test]
    fn grit_falls_from_a_door_as_it_opens() {
        let mut world = in_the_halls();
        stand(&mut world, 3.5, 5.5, NORTH);
        run(&mut world, &[], DT);
        assert_eq!(world.particles.count(Effect::Grit), 0);
        run(&mut world, &[KeyCode::KeyE], DT);
        assert!(world.particles.count(Effect::Grit) > 5);
        assert!(world.particles.count(Effect::Dust) > 0);
    }

    #[test]
    fn a_save_made_while_a_door_swings_has_it_open() {
        // With all that stands on the floor: a save counts it.
        let mut world = World::new(Run::new(3));
        world.set_floor(halls());
        stand(&mut world, 3.5, 5.5, NORTH);
        assert!(world.floor_state().doors_opened.is_empty());
        assert_eq!(world.use_key(), Used::Unbarred(3, 4));
        run(&mut world, &[], 0.2);
        assert_eq!(tile(&world, BARRED), Tile::Barred);
        // And one whose lever is still coming down.
        at_the_lever(&mut world);
        world.use_key();
        let state = world.floor_state();
        assert_eq!(state.doors_opened, [EAST_GATE, BARRED]);

        // The floor made again and brought to that.
        let mut back = World::new(Run::new(3));
        back.set_floor(halls());
        assert!(back.restore_floor(&state));
        assert_eq!(back.doors, Doors::default());
        assert_eq!(back.floor.shut_doors(), [SOUTH_GATE]);
        let marks = back.doors.marks(&back.floor);
        assert_eq!([marks[0].pulled, marks[1].pulled], [true, false]);
        at_the_lever(&mut back);
        assert_eq!(back.prompt(), None);
        assert_eq!(back.use_key(), Used::Nothing);
    }

    #[test]
    fn a_visit_to_town_leaves_the_doors_as_they_were() {
        let mut world = in_the_halls();
        stand(&mut world, 3.5, 5.5, NORTH);
        world.use_key();
        run(&mut world, &[], 2.0);
        at_the_lever(&mut world);
        world.use_key();
        run(&mut world, &[], LEVER_TIME + 0.2);
        let (doors, floor) = (world.doors.clone(), world.floor.clone());
        assert!(doors.is_opening(EAST_GATE));
        world.visit_town();
        assert!(world.town.is_some());
        assert_eq!(world.doors, Doors::default(), "nothing swings in town");
        let parked = world.parked.take().expect("the floor is kept");
        assert_eq!(parked.state.doors_opened, [EAST_GATE, BARRED]);
        world.come_back(parked);
        // The gate is where it was in its swing, and goes on from there.
        assert_eq!((&world.doors, &world.floor), (&doors, &floor));
        assert_eq!(tile(&world, BARRED), Tile::Door);
        run(&mut world, &[], SWING_TIME);
        assert_eq!(world.floor.shut_doors(), [SOUTH_GATE]);
        // A new floor starts with nothing on its way.
        world.doors.open(SOUTH_GATE, 0.0);
        world.set_floor(halls());
        assert_eq!(world.doors, Doors::default());
        assert_eq!(world.floor.shut_doors().len(), 3);
    }

    #[test]
    fn every_door_can_be_opened_for_a_picture() {
        let mut world = in_the_halls();
        world.open_every_door();
        assert!(world.floor.shut_doors().is_empty());
        assert!(world.mesh_dirty());
    }

    fn quads(mesh: &MeshData, layer: u32) -> usize {
        let of = |q: &&[engine::Vertex]| q[0].layer == layer;
        mesh.vertices.chunks(4).filter(of).count()
    }

    #[test]
    fn a_shut_door_is_built_as_a_doorway_with_no_leaf_in_it() {
        for mark in ['G', '='] {
            let row = format!("#..{mark}..#");
            let mut floor = Floor::from_ascii(&["#######", &row, "#######"]);
            let lever = Lever {
                at: (1, 1),
                face: (-1, 0),
            };
            let (door, vault) = ((3, 1), None);
            if mark == 'G' {
                floor.gates.push(Gate { door, lever, vault });
            } else {
                let from = (4, 1);
                floor.barred.push(Barred { door, from });
            }
            let mesh = floor_mesh::build(&floor);
            // An ordinary door's doorway: a frame of two posts and a lintel
            // at either mouth, but none of the leaf's boards.
            let plain = floor_mesh::build(&Floor::from_ascii(&["#######", "#..+..#", "#######"]));
            assert_eq!(quads(&plain, layer::DOOR), 1);
            assert_eq!(quads(&mesh, layer::DOOR), 0);
            assert_eq!(quads(&plain, layer::BEAM), 2 * 3 * 6 + 6);
            assert_eq!(quads(&mesh, layer::BEAM), 2 * 3 * 6);
            assert_eq!(plain.quad_count() - mesh.quad_count(), 7);
            // The rock overhead is as low as a doorway's, and nothing walls
            // it off.
            let blocked = mesh.vertices.chunks(4).any(|q| {
                layer::WALLS.contains(&q[0].layer)
                    && q.iter().all(|v| (3.0..=4.0).contains(&v.position[0]))
                    && q[0].normal[0].abs() > 0.9
                    && q.iter().any(|v| v.position[1] < DOOR_HEIGHT - 0.01)
            });
            assert!(!blocked, "{mark} is walled up");
            // Opened, it is built just the same: its leaf has swung, and is
            // not the mesh's to draw.
            assert!(floor.open_door(3, 1));
            assert_eq!(floor_mesh::build(&floor), mesh);
        }
    }

    /// The corners of every face of `model` put where `at` says.
    fn placed(model: Model, at: Mat4) -> Vec<Vec3> {
        let mesh = models::build(model);
        let at = |v: &engine::Vertex| at.transform_point3(Vec3::from(v.position));
        mesh.vertices.iter().map(at).collect()
    }

    #[test]
    fn a_leaf_shuts_behind_the_posts_of_its_mouth_with_the_bar_on_its_own_side() {
        let floor = halls();
        // Seen from south of the door, where its bar is, and from outside
        // the vault the gate closes.
        assert_eq!(hung_at(&floor, BARRED), (0, 1));
        assert_eq!(hung_at(&floor, EAST_GATE), (-1, 0));
        let bar = placed(Model::BarredLeaf, leaf_pose(BARRED, (0, 1), 0.0));
        let gate = placed(Model::GateLeaf, leaf_pose(EAST_GATE, (-1, 0), 0.0));
        // How far in from its mouth, and across the doorway from its left.
        let bar = bar.iter().map(|p| (5.0 - p.z, p.x - 3.0, p.y));
        let gate = gate.iter().map(|p| (p.x - 6.0, p.z - 2.0, p.y));
        for (name, points, proud) in [
            ("bar", bar.collect::<Vec<_>>(), 0.1),
            ("gate", gate.collect(), 0.16),
        ] {
            let span = |f: fn(&(f32, f32, f32)) -> f32| {
                let all = points.iter().map(f);
                all.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)))
            };
            let (near, far) = span(|p| p.0);
            // Its iron clears the posts, 0.16 deep; a bar goes between them.
            assert!(near > proud && far < 0.3, "{name}: {near} to {far}");
            let (left, right) = span(|p| p.1);
            // The posts leave 0.09 to 0.91 open, and the lintel up to 1.0.
            assert!(left < 0.089 && right > 0.911, "{name}: {left} to {right}");
            assert!(left > 0.05 && right < 0.95);
            let (foot, top) = span(|p| p.2);
            assert!((0.0..0.02).contains(&foot), "{name}");
            assert!(top > 1.005 && top < DOOR_HEIGHT, "{name}");
        }
    }

    #[test]
    fn a_leaf_swings_back_inside_its_doorway_and_clear_of_the_way_through() {
        for model in [Model::GateLeaf, Model::BarredLeaf] {
            for i in 0..=20 {
                let open = i as f32 / 20.0;
                // At the south mouth of tile (0, 0).
                let points = placed(model, leaf_pose((0, 0), (0, 1), open));
                for p in points {
                    assert!((0.0..1.0).contains(&p.x), "{open}: {p} in the wall");
                    assert!((-0.035..0.9).contains(&p.z), "{open}: {p}");
                    // The posts of the other mouth reach 0.09 in and 0.16
                    // deep, up to the lintel.
                    if open == 1.0 && p.z < 0.16 && p.y < 1.0 {
                        assert!(p.x > 0.09 && p.x < 0.91, "{p} in a post");
                    }
                    // Open, it leaves the player's body room to pass: they
                    // keep to the middle by the width of the walls.
                    if open == 1.0 {
                        let aside = p.x.min(1.0 - p.x);
                        assert!(aside < player::RADIUS + 0.01, "{p} is in the way");
                    }
                }
            }
        }
    }

    #[test]
    fn a_lever_is_on_its_wall_and_its_arm_comes_down_away_from_it() {
        // On the west wall of tile (1, 2): the wall's face is x = 1.
        let lever = halls().gates[0].lever;
        let span = |model, at| {
            let points = placed(model, at);
            points
                .iter()
                .fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)))
        };
        let (plate, _) = lever_pose(&lever, 0.0);
        let (lo, hi) = span(Model::Lever, plate);
        assert!((lo.x - 1.0).abs() < 1e-5 && hi.x < 1.1, "{lo} {hi}");
        assert!(((lo.z + hi.z) * 0.5 - 2.5).abs() < 1e-3);
        let mut last = f32::MAX;
        for i in 0..=10 {
            let (_, arm) = lever_pose(&lever, i as f32 / 10.0);
            let (lo, hi) = span(Model::LeverArm, arm);
            assert!(
                lo.x > 1.0 && hi.x < 1.0 + player::RADIUS + 0.03,
                "{lo} {hi}"
            );
            assert!(lo.y > 0.3 && hi.y < WALL_HEIGHT);
            let tip = arm.transform_point3(Vec3::Y * 0.24).y;
            assert!(tip < last);
            last = tip;
        }
        let up = lever_pose(&lever, 0.0).1.transform_point3(Vec3::Y * 0.24);
        assert!(up.y > LEVER_HEIGHT + 0.2 && last < LEVER_HEIGHT - 0.18);
    }

    #[test]
    fn a_torch_never_hangs_on_a_lever_or_a_slit_or_beside_a_shut_door() {
        let mut bare = halls();
        (bare.gates, bare.barred) = (Vec::new(), Vec::new());
        let mut floor = halls();
        // A slit in the south wall of the long hall, loosing north.
        floor.traps.push(DartTrap {
            plate: (7, 5),
            slit: (7, 7),
            dir: (0, -1),
            against: (0, 0),
        });
        let kept: Vec<((u32, u32), (i32, i32))> =
            vec![((1, 2), (-1, 0)), ((4, 1), (0, -1)), ((7, 6), (0, 1))];
        let fitted = crate::grid::TileGrid::fittings(&floor);
        assert_eq!(fitted.iter().map(|f| f.face).collect::<Vec<_>>(), kept);
        // Either side of each shut door, on the wall it is in.
        let beside: Vec<((u32, u32), (i32, i32))> = vec![
            ((5, 1), (1, 0)),
            ((5, 3), (1, 0)),
            ((7, 1), (-1, 0)),
            ((2, 3), (0, 1)),
            ((4, 3), (0, 1)),
            ((9, 5), (0, -1)),
        ];
        let mut would = 0;
        for seed in 0..400 {
            for t in torches::place(&floor, seed) {
                assert!(!kept.contains(&(t.tile, t.wall)), "{t:?}");
                assert!(!beside.contains(&(t.tile, t.wall)), "{t:?}");
            }
            let all = torches::place(&bare, seed);
            would += all
                .iter()
                .filter(|t| kept.contains(&(t.tile, t.wall)))
                .count();
        }
        assert!(would > 20, "only {would} would have hung there anyway");
    }

    #[test]
    fn nothing_is_stood_where_a_lever_is_pulled_or_before_a_shut_door() {
        let floor = halls();
        let clear = [
            (1, 2),
            (4, 1),
            (5, 2),
            (7, 2),
            (3, 3),
            (3, 5),
            (8, 3),
            (8, 5),
        ];
        let mut stood = 0;
        for seed in 0..200 {
            let decor = decor::place(&floor, &[], seed);
            stood += decor.props.len();
            for prop in &decor.props {
                assert!(!clear.contains(&prop.tile), "{prop:?}");
            }
        }
        assert!(stood > 200, "{stood}");
    }

    #[test]
    fn rock_is_flat_for_a_lever_and_round_a_shut_door() {
        let mut floor = halls();
        let rock = |floor: &Floor| Rock::new(floor, &[], |_, _| strata::finish(11, None));
        let lever = Vec3::new(1.0, LEVER_HEIGHT, 2.5);
        for up in [-0.2, 0.0, 0.25] {
            let p = lever + Vec3::Y * up;
            assert_eq!(rock(&floor).bend(p), p);
        }
        for z in [2.0, 2.5, 3.0] {
            let p = Vec3::new(6.0, 0.8, z);
            assert_eq!(rock(&floor).bend(p), p, "beside the gate");
        }
        floor.gates.clear();
        assert_ne!(rock(&floor).bend(lever), lever);
    }

    #[test]
    fn doors_and_levers_are_drawn_near_the_player_and_not_far_off() {
        let floor = halls();
        let drawn = |camera: Vec2| {
            let mut scene = Scene::default();
            let models = ModelSet::empty();
            draw(&mut scene, &models, &floor, &Doors::default(), camera);
            scene.instances().len()
        };
        // Three leaves, and two levers of two parts each.
        assert_eq!(drawn(Vec2::new(5.0, 3.0)), 3 + 4);
        assert_eq!(drawn(Vec2::new(60.0, 3.0)), 0);
    }
}
