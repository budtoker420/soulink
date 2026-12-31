//! How the moving things are posed and drawn: enemies, chests, loot on the
//! floor and the player's held sword. Chests, loot and weapons are rigid
//! models, so their life comes from moving, tilting and tinting the whole
//! thing; creatures are jointed, and [`anim`] poses them.

use std::f32::consts::{PI, TAU};

use engine::{
    Color, Gpu, MeshId, Renderer, Scene,
    glam::{Mat4, Quat, Vec2, Vec3, Vec4},
};

use crate::{
    allies::{Ally, Bond},
    anim::{self, HURT_TINT},
    combat::{
        Combat, DEATH_MARK_TIME, Enemy, EnemyKind, Fighter, HURT_TIME, Shot, ShotKind,
        UNBIND_RADIUS,
    },
    enchants::Enchant,
    fire::{Flame, Seen},
    forms::Form,
    gear::Base,
    hook,
    inventory_ui::{RELIC, item_color, rarity_color},
    items::{Consumable, Item, ItemId, ItemKind, OffHandKind, Rarity, Shine, WeaponKind},
    models::{self, Model, part},
    moves::{Grip, arrows_in_hand, gathered, smooth, sway, turned, view_pose},
    relics::Relic,
    trophies::Trophy,
};

/// Height above the floor at which shots fly: about chest height, a little
/// under where the player holds a drawn bow or a staff, so their own shots
/// leave from just under the eyes, low in the view, and strike a skeleton
/// in the ribs and a crouching ghoul in the body.
pub const SHOT_HEIGHT: f32 = 0.62;
/// A bolt's own colour, far brighter than anything lit.
const BOLT_GLOW: Vec3 = Vec3::new(2.0, 2.4, 3.0);
/// The light a flying bolt throws on the walls around it.
const BOLT_LIGHT: Vec3 = Vec3::new(0.6, 1.2, 3.0);
const BOLT_LIGHT_RADIUS: f32 = 4.0;
/// Seconds a burst of light lingers where a bolt landed.
pub const FLASH_TIME: f32 = 0.22;
/// Seconds a Nova's burst of light lingers, and how many motes of it race
/// out along the floor to the edge of its blast.
const NOVA_FLASH_TIME: f32 = 0.45;
const NOVA_MOTES: usize = 32;
/// How thick a Nova's motes are as they set off, against a bolt's; each
/// is laid along the ring and drawn out to nearly meet the next, so they
/// read as one ring, and they shrink to nothing as they go.
const NOVA_MOTE_SIZE: f32 = 0.25;
/// A bolt's length, along its line of flight.
const BOLT_LENGTH: f32 = 0.35;
/// How far from the mage the ring sets off, so nothing is drawn against the
/// eye, and how high: about the knee, sinking to the floor as it goes.
const NOVA_RING_START: f32 = 0.5;
const NOVA_RING_HIGH: f32 = 0.3;
const NOVA_RING_LOW: f32 = 0.04;
/// Seconds the light lingers at either end of a Blink.
const BLINK_FLASH_TIME: f32 = 0.18;
/// Seconds the fire at a flintlock's muzzle lights the room, its colour and
/// how far it reaches: a whole room, and hotter than any other flash. Most
/// of it is gone in a blink; [`MUZZLE_TAIL`] of it fades evenly.
const MUZZLE_FLASH_TIME: f32 = 0.28;
const MUZZLE_LIGHT: Vec3 = Vec3::new(18.0, 12.0, 5.5);
const MUZZLE_LIGHT_RADIUS: f32 = 12.0;
const MUZZLE_TAIL: f32 = 0.12;
/// A bullet's glow in flight: hot lead, a short streak of orange, once it
/// is laid on a bolt's blue. What it is against a bolt, whose shape it
/// takes: far thinner.
const BULLET_GLOW: Vec3 = Vec3::new(8.0, 2.0, 0.25);
const BULLET_SIZE: Vec3 = Vec3::new(0.09, 0.09, 0.5);
/// Seconds the light of an enemy's burst lingers, its colour, and its
/// motes' own, far brighter than anything lit.
const BURST_FLASH_TIME: f32 = 0.4;
const BURST_LIGHT: Vec3 = Vec3::new(4.2, 4.6, 1.0);
const BURST_GLOW: Vec3 = Vec3::new(2.2, 2.4, 0.7);
/// Seconds the dust of an enemy's slam takes to run out, the faint light
/// that shows it, and the dust's own colour: warm and pale, no brighter than
/// a torch would have it.
const SLAM_FLASH_TIME: f32 = 0.45;
const SLAM_LIGHT: Vec3 = Vec3::new(0.9, 0.72, 0.5);
const SLAM_GLOW: Vec3 = Vec3::new(0.62, 0.5, 0.36);
/// Seconds one of the raised bursting on an Unbind is seen for, the light of
/// it, how far that reaches against the burst itself, and its motes' own
/// colour: the grave-light green the raised are washed in ([`RAISED_WASH`]),
/// where a bloat's burst is yellow.
const UNBOUND_FLASH_TIME: f32 = 0.45;
const UNBOUND_LIGHT: Vec3 = Vec3::new(1.2, 4.0, 2.1);
const UNBOUND_LIGHT_REACH: f32 = 2.0;
const UNBOUND_GLOW: Vec3 = Vec3::new(1.3, 2.4, 0.7);
/// Seconds the light of a Death Mark settling lingers, that light and how
/// far it reaches: the same green, and only enough to be seen by whoever is
/// looking there.
const MARK_FLASH_TIME: f32 = 0.35;
const MARK_LIGHT: Vec3 = Vec3::new(0.6, 1.9, 1.0);
const MARK_LIGHT_RADIUS: f32 = 1.8;
/// Seconds an enemy a Palm Strike has driven into something is lit by, and
/// how far round it: by the faint warm light a slam's dust is shown in
/// ([`SLAM_LIGHT`]), so that the dust and the chips are seen in the dark.
/// The dust itself goes out along the floor in one small ring as far as
/// [`SLAMMED_REACH`], in tiles, for the eye alone, in the glow that brings a
/// bolt's blue to the brown of dust.
const SLAMMED_FLASH_TIME: f32 = 0.35;
const SLAMMED_REACH: f32 = 0.8;
const SLAMMED_GLOW: Vec3 = Vec3::new(1.4, 0.7, 0.26);
const SLAMMED_LIGHT_RADIUS: f32 = 1.7;
/// Seconds the light of poison taken all at once lingers, that light, dull
/// and more yellow than the raised's, and how far it reaches.
const VENOM_FLASH_TIME: f32 = 0.3;
const VENOM_LIGHT: Vec3 = Vec3::new(1.2, 1.6, 0.35);
const VENOM_LIGHT_RADIUS: f32 = 1.8;
/// Seconds the light of an enemy that blinks lingers where it went from and
/// where it comes out, those lights and how far they reach: the orange of
/// embers, dull and close about the first, and at the second bright enough
/// to be caught at the edge of the view from across a room.
const VANISHED_FLASH_TIME: f32 = 0.14;
const VANISHED_LIGHT: Vec3 = Vec3::new(1.4, 0.6, 0.16);
const VANISHED_LIGHT_RADIUS: f32 = 1.8;
const APPEARED_FLASH_TIME: f32 = 0.26;
const APPEARED_LIGHT: Vec3 = Vec3::new(4.4, 2.0, 0.5);
const APPEARED_LIGHT_RADIUS: f32 = 4.5;
/// Seconds a blast that a passive sets off is seen for, its light, how far
/// that reaches against the blast itself, and its motes' own colour: pale,
/// for it may be ice or stone or a blow, and only as much as says how far it
/// went.
const BLAST_FLASH_TIME: f32 = 0.35;
const BLAST_LIGHT: Vec3 = Vec3::new(2.2, 2.1, 2.0);
const BLAST_LIGHT_REACH: f32 = 1.8;
const BLAST_GLOW: Vec3 = Vec3::new(3.0, 1.8, 1.0);
/// Seconds a mourner's keening is seen going out, its light, how far that
/// reaches against how far she is heard, and its motes' own colour: the
/// pale violet that those who hear it turn ([`anim::KEENED_TINT`]). Slower
/// than a blast, for it hurts nobody.
const KEEN_FLASH_TIME: f32 = 0.7;
const KEEN_LIGHT: Vec3 = Vec3::new(1.7, 1.45, 2.1);
const KEEN_LIGHT_REACH: f32 = 0.9;
const KEEN_GLOW: Vec3 = Vec3::new(1.9, 1.0, 0.75);
/// How far from its middle a burst's rings set off, and how high: one at
/// the belly that stays up, and one that falls to the floor.
const BURST_RING_START: f32 = 0.25;
const BURST_RING_HIGH: f32 = 0.55;

/// What went off where a burst of light is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlashKind {
    /// A bolt landing.
    Bolt,
    /// A Nova bursting round the mage: far bigger and brighter than a
    /// bolt's, longer to fade, with a ring of light flying out to the edge
    /// of the blast.
    Nova,
    /// Either end of a Blink: small and quick.
    Blink,
    /// The fire at the muzzle of the Swashbuckler's flintlock: it lights
    /// the room, and is all but gone at once.
    Muzzle,
    /// A slain enemy of this kind bursting (see [`crate::bestiary::Burst`]):
    /// a sickly yellow-green, thrown out as a nova is, to the edge of what
    /// it hurts.
    Burst(EnemyKind),
    /// An enemy of this kind slamming the floor (see
    /// [`crate::combat::Slam`]), or breaking up through it (see
    /// [`crate::combat::Burrow`]): dust and grit thrown out along it, to the
    /// edge of what it hurts, with hardly a light.
    Slam(EnemyKind),
    /// One of a Necromancer's raised bursting on an Unbind: green, thrown
    /// out as an enemy's burst is, to the edge of what it hurts.
    Unbound,
    /// A Death Mark settling on an enemy: a small green light.
    Mark,
    /// An enemy driven into a wall or another by a Palm Strike: a small,
    /// faint, warm light, and one ring of dust along the floor.
    Slammed,
    /// The poison in an enemy taken all at once by a Coup de Grace: a small,
    /// dull, yellow-green light.
    Venom,
    /// Where an enemy that blinks (see [`crate::combat::Blink`]) went from:
    /// a small, dull, orange light.
    Vanished,
    /// Where it comes out: the same orange, far brighter.
    Appeared,
    /// A blast that a passive of the player's sets off, which reaches this
    /// many tiles: pale, with one ring along the floor out to there.
    Blast(f32),
    /// A mourner's keening let go (see [`crate::combat::Keen`]), heard this
    /// many tiles off: one pale ring along the floor out to there.
    Keen(f32),
}

impl FlashKind {
    /// Seconds it lingers.
    pub fn life(self) -> f32 {
        match self {
            FlashKind::Bolt => FLASH_TIME,
            FlashKind::Nova => NOVA_FLASH_TIME,
            FlashKind::Blink => BLINK_FLASH_TIME,
            FlashKind::Muzzle => MUZZLE_FLASH_TIME,
            FlashKind::Burst(_) => BURST_FLASH_TIME,
            FlashKind::Slam(_) => SLAM_FLASH_TIME,
            FlashKind::Unbound => UNBOUND_FLASH_TIME,
            FlashKind::Mark => MARK_FLASH_TIME,
            FlashKind::Slammed => SLAMMED_FLASH_TIME,
            FlashKind::Venom => VENOM_FLASH_TIME,
            FlashKind::Vanished => VANISHED_FLASH_TIME,
            FlashKind::Appeared => APPEARED_FLASH_TIME,
            FlashKind::Blast(_) => BLAST_FLASH_TIME,
            FlashKind::Keen(_) => KEEN_FLASH_TIME,
        }
    }

    /// Its light at its brightest, and how far that reaches.
    fn light(self) -> (Vec3, f32) {
        match self {
            FlashKind::Bolt => (BOLT_LIGHT * 2.0, BOLT_LIGHT_RADIUS * 1.3),
            FlashKind::Nova => (BOLT_LIGHT * 3.5, crate::combat::NOVA_RADIUS * 2.6),
            FlashKind::Blink => (BOLT_LIGHT * 1.2, 2.2),
            FlashKind::Muzzle => (MUZZLE_LIGHT, MUZZLE_LIGHT_RADIUS),
            FlashKind::Burst(_) => (BURST_LIGHT, 3.0 * self.blast().unwrap_or(1.0)),
            FlashKind::Slam(_) => (SLAM_LIGHT, 2.0 * self.blast().unwrap_or(1.0)),
            FlashKind::Unbound => (UNBOUND_LIGHT, UNBOUND_LIGHT_REACH * UNBIND_RADIUS),
            FlashKind::Mark => (MARK_LIGHT, MARK_LIGHT_RADIUS),
            FlashKind::Slammed => (SLAM_LIGHT, SLAMMED_LIGHT_RADIUS),
            FlashKind::Venom => (VENOM_LIGHT, VENOM_LIGHT_RADIUS),
            FlashKind::Vanished => (VANISHED_LIGHT, VANISHED_LIGHT_RADIUS),
            FlashKind::Appeared => (APPEARED_LIGHT, APPEARED_LIGHT_RADIUS),
            FlashKind::Blast(radius) => (BLAST_LIGHT, BLAST_LIGHT_REACH * radius),
            FlashKind::Keen(radius) => (KEEN_LIGHT, KEEN_LIGHT_REACH * radius),
        }
    }

    /// How far from its middle what went off reaches, for one that throws
    /// a ring of light, or of dust, out to there.
    fn blast(self) -> Option<f32> {
        match self {
            FlashKind::Nova => Some(crate::combat::NOVA_RADIUS),
            FlashKind::Burst(kind) => kind.burst().map(|b| b.radius),
            FlashKind::Slam(kind) => {
                let slam = kind.slam().map(|s| s.radius);
                slam.or(kind.burrow().map(|b| b.radius))
            }
            FlashKind::Unbound => Some(UNBIND_RADIUS),
            FlashKind::Slammed => Some(SLAMMED_REACH),
            FlashKind::Blast(radius) | FlashKind::Keen(radius) => Some(radius),
            FlashKind::Bolt
            | FlashKind::Blink
            | FlashKind::Muzzle
            | FlashKind::Mark
            | FlashKind::Venom
            | FlashKind::Vanished
            | FlashKind::Appeared => None,
        }
    }
}

/// A burst of light where something went off, and how long ago.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flash {
    pub kind: FlashKind,
    pub pos: Vec2,
    /// Seconds since it went off.
    pub age: f32,
}

impl Flash {
    /// A burst of `kind` going off at `pos` now.
    pub fn new(kind: FlashKind, pos: Vec2) -> Self {
        Self {
            kind,
            pos,
            age: 0.0,
        }
    }

    /// Whether it is still to be seen.
    pub fn alive(&self) -> bool {
        self.age < self.kind.life()
    }
}

/// Adds `flash` to `scene`: its light, and for a Nova a wave of force
/// racing out along the floor from the mage: a close ring of small motes
/// setting off half a tile out at knee height, sinking to the floor as
/// they reach the edge of the blast with the end of the flash, shrinking
/// and dimming to nothing as they go, fastest at the start. An enemy's
/// burst, and one of the raised's, throws out two such rings, one along the
/// floor and one at the height of its belly.
fn draw_flash(scene: &mut Scene, models: &ModelSet, flash: &Flash) {
    let x = (flash.age / flash.kind.life()).clamp(0.0, 1.0);
    let fade = 1.0 - x;
    if fade <= 0.0 {
        return;
    }
    let (color, radius) = flash.kind.light();
    let at = Vec3::new(flash.pos.x, SHOT_HEIGHT, flash.pos.y);
    let left = if flash.kind == FlashKind::Muzzle {
        // Down at once and then slowly, reddening.
        let left = MUZZLE_TAIL * fade + (1.0 - MUZZLE_TAIL) * fade.powi(6);
        Vec3::new(left, left.powf(1.2), left.powf(1.5))
    } else {
        Vec3::splat(fade)
    };
    scene.light(at, color * left, radius);
    let Some(edge) = flash.kind.blast() else {
        return;
    };
    let (start, glow, rings): (f32, Vec3, &[(f32, f32)]) = match flash.kind {
        FlashKind::Burst(_) => (
            BURST_RING_START,
            BURST_GLOW,
            &[
                (BURST_RING_HIGH, NOVA_RING_LOW),
                (BURST_RING_HIGH, BURST_RING_HIGH),
            ],
        ),
        FlashKind::Unbound => (
            BURST_RING_START,
            UNBOUND_GLOW,
            &[
                (BURST_RING_HIGH, NOVA_RING_LOW),
                (BURST_RING_HIGH, BURST_RING_HIGH),
            ],
        ),
        FlashKind::Slammed => (
            BURST_RING_START,
            SLAMMED_GLOW,
            &[(NOVA_RING_LOW, NOVA_RING_HIGH)],
        ),
        FlashKind::Blast(_) => (
            BURST_RING_START,
            BLAST_GLOW,
            &[(BURST_RING_HIGH, NOVA_RING_LOW)],
        ),
        FlashKind::Keen(_) => (
            BURST_RING_START,
            KEEN_GLOW,
            &[(BURST_RING_HIGH, NOVA_RING_LOW)],
        ),
        FlashKind::Slam(_) => (
            BURST_RING_START,
            SLAM_GLOW,
            &[
                (NOVA_RING_LOW, NOVA_RING_LOW),
                (NOVA_RING_LOW, NOVA_RING_HIGH),
            ],
        ),
        _ => (
            NOVA_RING_START,
            BOLT_GLOW,
            &[(NOVA_RING_HIGH, NOVA_RING_LOW)],
        ),
    };
    for &(high, low) in rings {
        // Quick off the mark, slowing as it reaches the edge; shrinking and
        // dimming fastest at the start, gone by the end.
        let out = 1.0 - fade * fade;
        let reach = start + (edge - start) * out;
        let height = high + (low - high) * out;
        let left = fade * fade;
        for i in 0..NOVA_MOTES {
            let a = TAU * i as f32 / NOVA_MOTES as f32;
            let dir = Vec2::new(a.sin(), -a.cos());
            let p = flash.pos + dir * reach;
            // Laid along the ring, flat, and as long as most of the gap to
            // the next.
            let yaw = dir.x.atan2(-dir.y) + PI / 2.0;
            let gap = TAU * reach / NOVA_MOTES as f32;
            let thick = NOVA_MOTE_SIZE * left;
            let transform = Mat4::from_translation(Vec3::new(p.x, height, p.y))
                * Mat4::from_rotation_y(-yaw)
                * Mat4::from_scale(Vec3::new(
                    thick,
                    0.5 * thick,
                    0.9 * gap / BOLT_LENGTH * left,
                ));
            scene.draw_glow(models.id(Model::Bolt), transform, glow * left);
        }
    }
}
/// How far the light gathering on an enemy's staff or wand reaches as its
/// cast comes to a head: the warning that a bolt is coming, seen across a
/// dark room.
const CAST_LIGHT_RADIUS: f32 = 2.6;

/// The model held for a weapon kind.
pub fn held_model(kind: WeaponKind) -> Model {
    kind.def().model
}

/// The uploaded mesh of every model.
#[derive(Debug, Clone)]
pub struct ModelSet {
    /// By [`Model::index`].
    ids: Vec<MeshId>,
    /// Each enemy kind's mesh cut into its [`part`]s, ordinary then elite,
    /// in the order of [`EnemyKind::ALL`]. A part the kind lacks is invalid, and
    /// drawing it draws nothing.
    creatures: [[[MeshId; part::COUNT]; 2]; EnemyKind::ALL.len()],
    /// What glows on each kind by its own light, cut the same way, for the
    /// kinds with any in them.
    glows: [Option<[MeshId; part::COUNT]>; EnemyKind::ALL.len()],
    /// Each of the townsfolk cut into body and head, in the order of
    /// [`models::TOWNSFOLK`].
    townsfolk: [[MeshId; 2]; models::TOWNSFOLK.len()],
}

impl ModelSet {
    /// Builds and uploads every model.
    pub fn upload(gpu: &Gpu, renderer: &mut Renderer) -> Self {
        renderer.clear_dynamic_meshes();
        // Measure every model now, not on the first frame that shows loot.
        models::bounds(Model::Chest);
        let mut upload = |mesh: &engine::MeshData| {
            if mesh.indices.is_empty() {
                MeshId::INVALID
            } else {
                renderer.add_mesh(gpu, mesh)
            }
        };
        let ids = models::build_every(|_, mesh| mesh)
            .iter()
            .map(&mut upload)
            .collect();
        let creatures = EnemyKind::ALL.map(|kind| {
            let rig = kind.def().rig;
            let mut cut = |elite: bool| rig.parts(elite).map(|mesh| upload(&mesh));
            let plain = cut(false);
            // Only some kinds have elites that wear more.
            let elite = if rig.has_elite_gear() {
                cut(true)
            } else {
                plain
            };
            [plain, elite]
        });
        let glows = EnemyKind::ALL.map(|kind| {
            let parts = kind.def().rig.glow_parts()?;
            Some(parts.map(|mesh| upload(&mesh)))
        });
        let townsfolk = models::TOWNSFOLK.map(|model| {
            models::build_townsfolk(model)
                .expect("every one of the townsfolk can be cut")
                .map(|mesh| upload(&mesh))
        });
        Self {
            ids,
            creatures,
            glows,
            townsfolk,
        }
    }

    /// A model set whose ids draw nothing, for counting what is drawn.
    #[cfg(test)]
    pub fn empty() -> Self {
        Self {
            ids: vec![MeshId::INVALID; Model::every().len()],
            creatures: [[[MeshId::INVALID; part::COUNT]; 2]; EnemyKind::ALL.len()],
            glows: EnemyKind::ALL.map(|kind| {
                let lit = kind.def().rig.glow_parts().is_some();
                lit.then_some([MeshId::INVALID; part::COUNT])
            }),
            townsfolk: [[MeshId::INVALID; 2]; models::TOWNSFOLK.len()],
        }
    }

    pub fn id(&self, model: Model) -> MeshId {
        self.ids[model.index()]
    }

    /// The meshes of an enemy of `kind`, one for each [`part`].
    pub fn creature(&self, kind: EnemyKind, elite: bool) -> &[MeshId; part::COUNT] {
        &self.creatures[kind.index()][usize::from(elite)]
    }

    /// What glows on an enemy of `kind`, one mesh for each [`part`], if
    /// anything does.
    pub fn creature_glow(&self, kind: EnemyKind) -> Option<&[MeshId; part::COUNT]> {
        self.glows[kind.index()].as_ref()
    }

    /// The body and the head of one of the townsfolk (see
    /// [`models::build_townsfolk`]).
    pub fn townsfolk(&self, model: Model) -> [MeshId; 2] {
        let index = models::TOWNSFOLK
            .iter()
            .position(|&m| m == model)
            .expect("every one of the townsfolk is listed in TOWNSFOLK");
        self.townsfolk[index]
    }
}

/// A model standing at ground position `pos` (tile units), turned to `yaw`
/// (0 faces north, positive turns east), in world space.
pub fn standing(pos: Vec2, yaw: f32) -> Mat4 {
    // Models face -Z; a turn of -yaw about Y points that at (sin yaw, -cos yaw).
    Mat4::from_translation(Vec3::new(pos.x, 0.0, pos.y)) * Mat4::from_rotation_y(-yaw)
}

/// A shot's transform in the world, `alpha` of the way through its last tick.
pub fn shot_pose(shot: &Shot, alpha: f32, time: f32) -> Mat4 {
    let p = shot.prev_pos.lerp(shot.pos, alpha.clamp(0.0, 1.0));
    let yaw = shot.dir.x.atan2(-shot.dir.y);
    let base =
        Mat4::from_translation(Vec3::new(p.x, SHOT_HEIGHT, p.y)) * Mat4::from_rotation_y(-yaw);
    match shot.kind {
        ShotKind::Arrow | ShotKind::Dart => base,
        ShotKind::Bullet => base * Mat4::from_scale(BULLET_SIZE),
        // Bolts tumble about their line of flight.
        ShotKind::Bolt => base * Mat4::from_rotation_z(time * 9.0),
    }
}

/// The colour laid over one on the player's side, so that nobody takes it
/// for a foe: grave-light green on the raised, failing in its last seconds,
/// and drowned blue on a Captain's deckhand.
const RAISED_WASH: Vec3 = Vec3::new(0.5, 1.5, 0.8);
const DECKHAND_WASH: Vec3 = Vec3::new(0.55, 1.0, 1.6);
/// The light about one, against its wash: how bright, how far it reaches and
/// how high up it hangs.
const ALLY_LIGHT: f32 = 0.55;
const ALLY_LIGHT_RADIUS: f32 = 1.7;
const ALLY_LIGHT_HEIGHT: f32 = 0.55;
/// Seconds before the raised fall that the light in them begins to fail.
const FAILING: f32 = 2.5;

/// The colour laid over `ally` at `time`.
fn ally_wash(ally: &Ally, time: f32) -> Vec3 {
    match ally.bond {
        Bond::Raised { left } if left < FAILING => {
            let beat = 0.5 + 0.5 * (time * 14.0).sin();
            RAISED_WASH * (1.0 - 0.55 * beat * (1.0 - (left / FAILING).max(0.0)))
        }
        Bond::Raised { .. } => RAISED_WASH,
        Bond::Deckhand { .. } => DECKHAND_WASH,
    }
}

/// A Death Mark's brand: how many slivers of light it is made of, how long
/// and how thick each is, how far out from the middle they lean at the top
/// and at the bottom, where they all but meet, and how far over the head
/// that point hangs, all in tiles.
const BRAND_SLIVERS: usize = 3;
const BRAND_LENGTH: f32 = 0.14;
const BRAND_THICK: f32 = 0.02;
const BRAND_WIDE: f32 = 0.06;
const BRAND_POINT: f32 = 0.012;
const BRAND_OVER: f32 = 0.03;
/// The brand never reaches higher than this, for the ceiling's sake: over
/// the tallest it hangs about the crown instead.
const BRAND_HIGHEST: f32 = 1.42;
/// How fast it turns, in radians a second: just enough to be alive.
const BRAND_TURN: f32 = 0.9;
/// Seconds it takes to come down onto the head, and from how far up.
const BRAND_SETTLES: f32 = 0.2;
const BRAND_DROP: f32 = 0.18;
/// Its slivers' own colour (over a bolt's blue), a deep green a long way from
/// white, and the light it throws on the head and
/// shoulders under it, which is all the light a marked enemy has: the raised
/// have theirs about the whole body.
const BRAND_GLOW: Vec3 = Vec3::new(0.45, 1.15, 0.28);
const BRAND_LIGHT: Vec3 = Vec3::new(0.25, 0.8, 0.42);
const BRAND_LIGHT_RADIUS: f32 = 1.1;

/// Draws the Death Mark over `enemy`'s head, if one is on it: three thin
/// slivers of the Necromancer's green standing on one point, a spike's
/// hollow shape from whichever side it is seen, turning slowly, with a
/// faint light under it. It comes down onto the head as it settles, goes
/// where the head goes, and in its last seconds fades and draws in to
/// nothing (see [`anim::mark_strength`]). `parts` are the enemy's own, as
/// [`anim::enemy_parts`] gives them.
fn draw_brand(
    scene: &mut Scene,
    models: &ModelSet,
    enemy: &Enemy,
    parts: &[Mat4; part::COUNT],
    time: f32,
) {
    let strength = anim::mark_strength(enemy);
    if strength <= 0.0 {
        return;
    }
    let settled = smooth((DEATH_MARK_TIME - enemy.marked) / BRAND_SETTLES);
    let crown = anim::crown(enemy, parts);
    let lowest = (crown.y + BRAND_OVER).min(BRAND_HIGHEST - BRAND_LENGTH);
    let tip = Vec3::new(crown.x, lowest + BRAND_DROP * (1.0 - settled), crown.z);
    let lit = strength * settled;
    // Slivers are a bolt's spindle, thinner, laid from the point up and out.
    let (lo, hi) = models::bounds(Model::Bolt);
    let size = Vec3::new(
        BRAND_THICK / (hi.x - lo.x),
        BRAND_THICK / (hi.y - lo.y),
        BRAND_LENGTH / BOLT_LENGTH,
    ) * (0.5 + 0.5 * strength);
    for i in 0..BRAND_SLIVERS {
        let turn = time * BRAND_TURN + TAU * i as f32 / BRAND_SLIVERS as f32;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let foot = tip + out * BRAND_POINT;
        let head = tip + out * BRAND_WIDE + Vec3::Y * BRAND_LENGTH;
        // The thick end of a bolt is its nose, along -Z: put uppermost.
        let along = Quat::from_rotation_arc(Vec3::NEG_Z, (head - foot).normalize());
        let transform = Mat4::from_translation(foot.lerp(head, 0.5))
            * Mat4::from_quat(along)
            * Mat4::from_scale(size);
        scene.draw_glow(models.id(Model::Bolt), transform, BRAND_GLOW * lit);
    }
    scene.light(tip, BRAND_LIGHT * lit, BRAND_LIGHT_RADIUS);
}

/// Adds everything that moves to `scene`, seen from `eye`. `held` is the
/// weapon in the player's hand, if any, as its rarity is made, `charm` what
/// is magic about it, and `torch` whether a torch burns in their off hand; `flashes` are the bursts of light where bolts have just
/// landed and skills gone off. `brightness` (0 to 1) dims what glows in
/// the player's hands, for fades.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    combat: &Combat,
    eye: Vec3,
    held: Option<(Form, Rarity)>,
    charm: &Charm,
    torch: bool,
    flashes: &[Flash],
    alpha: f32,
    time: f32,
    player_moving: bool,
    brightness: f32,
) {
    let foes = combat
        .enemies
        .iter()
        .enumerate()
        .map(|(i, e)| (i, e, Vec3::ONE));
    let friends = combat
        .crew
        .allies
        .iter()
        .map(|a| (a.id as usize, &a.body, ally_wash(a, time)));
    // A faint light of their own sets them apart in the dark.
    for ally in combat.crew.allies.iter().filter(|a| a.body.is_alive()) {
        let at = ally
            .body
            .prev_pos
            .lerp(ally.body.pos, alpha.clamp(0.0, 1.0));
        let up = Vec3::new(at.x, ALLY_LIGHT_HEIGHT, at.y);
        scene.light(up, ally_wash(ally, time) * ALLY_LIGHT, ALLY_LIGHT_RADIUS);
    }
    for (index, enemy, wash) in foes.chain(friends) {
        let (transforms, tint) = anim::enemy_parts(enemy, alpha, time, index);
        let tint = tint * wash;
        let meshes = models.creature(enemy.kind, enemy.elite);
        for (&mesh, transform) in meshes.iter().zip(transforms) {
            scene.draw(mesh, transform, tint);
        }
        // What glows on it lies over that, whatever light it stands in.
        if let Some(meshes) = models.creature_glow(enemy.kind) {
            let glow = anim::glow_of(enemy, time, index) * wash;
            for (part, (&mesh, transform)) in meshes.iter().zip(transforms).enumerate() {
                // At nothing it would be drawn black: a bloat's, all its life.
                let glow = glow * anim::glow_in(enemy, part);
                if glow != Vec3::ZERO {
                    scene.draw_glow(mesh, transform, glow);
                }
            }
        }
        draw_brand(scene, models, enemy, &transforms, time);
        // The hook and chain of one who throws them, in his hand or out.
        if let Some(irons) = hook::of(enemy, &transforms, alpha, time, index) {
            scene.draw(models.id(Model::GaolerHook), irons.hook, tint);
            for run in irons.runs {
                scene.draw(models.id(Model::GaolerChain), run, tint);
            }
        }
        // What it carries rides on the forearm that holds it.
        let Some(weapon) = enemy.weapon else {
            continue;
        };
        let Some((part, grip)) = anim::held(enemy.kind, weapon) else {
            continue;
        };
        let model = held_model(weapon);
        let at = transforms[part] * grip;
        scene.draw(models.id(model), at, tint);
        // A cast gathers light at the head of the staff or wand.
        let casting = enemy
            .volley()
            .is_some_and(|v| v.shot == ShotKind::Bolt)
            .then(|| enemy.windup_progress())
            .flatten();
        if let Some(p) = casting {
            let head = Vec3::Y * models::bounds(model).1.y * 0.92;
            scene.light(
                at.transform_point3(head),
                BOLT_LIGHT * (p * p),
                CAST_LIGHT_RADIUS,
            );
        }
    }
    for chest in &combat.chests {
        draw_chest(scene, models, chest.pos, chest.yaw, chest.open_amount());
    }
    for shot in &combat.shots {
        let transform = shot_pose(shot, alpha, time);
        match shot.kind {
            ShotKind::Arrow => scene.draw(models.id(Model::Arrow), transform, Vec3::ONE),
            ShotKind::Bolt => {
                scene.draw_glow(models.id(Model::Bolt), transform, BOLT_GLOW);
                scene.light(
                    transform.transform_point3(Vec3::ZERO),
                    BOLT_LIGHT,
                    BOLT_LIGHT_RADIUS,
                );
            }
            ShotKind::Bullet => {
                let weapon = held.map(|(form, _)| form.kind());
                let flown = crate::flintlock::RANGE - shot.left;
                let off = crate::flintlock::from_the_hand(weapon, eye.y, flown, shot.dir);
                let seen = Mat4::from_translation(off) * transform;
                scene.draw_glow(models.id(Model::Bolt), seen, BULLET_GLOW);
            }
            ShotKind::Dart => scene.draw(models.id(Model::Dart), transform, Vec3::ONE),
        }
    }
    for flash in flashes {
        draw_flash(scene, models, flash);
    }
    draw_held(
        scene,
        models,
        &combat.fighter,
        held,
        charm,
        time,
        player_moving,
    );
    if torch {
        draw_held_torch(
            scene,
            models,
            &combat.fighter,
            time,
            player_moving,
            brightness,
        );
    }
}

/// How far a fully opened chest's lid is thrown back from shut, in radians:
/// past upright, so it leans back on its hinge and the chest reads as open
/// (and emptied) from across a room.
pub const LID_OPEN_ANGLE: f32 = 1.95;

/// How far the lid stands open, in radians, `open` of the way (0 to 1)
/// through opening: flung up fast and slowing as it comes to rest, never
/// going back on itself.
pub fn lid_angle(open: f32) -> f32 {
    let t = if open.is_nan() {
        0.0
    } else {
        open.clamp(0.0, 1.0)
    };
    LID_OPEN_ANGLE * (1.0 - (1.0 - t).powi(3))
}

/// The lid's transform in the chest's model space, `open` of the way open:
/// turned up about its hinge at the back of the seam.
pub fn lid_pose(open: f32) -> Mat4 {
    let hinge = models::CHEST_HINGE;
    Mat4::from_translation(hinge)
        * Mat4::from_rotation_x(lid_angle(open))
        * Mat4::from_translation(-hinge)
}

/// Adds the chest standing at `pos` with its front turned to `yaw`. `open`
/// runs from 0 (shut) to 1 (the lid thrown right back).
pub fn draw_chest(scene: &mut Scene, models: &ModelSet, pos: Vec2, yaw: f32, open: f32) {
    let at = standing(pos, yaw);
    scene.draw(models.id(Model::Chest), at, Vec3::ONE);
    scene.draw(models.id(Model::ChestLid), at * lid_pose(open), Vec3::ONE);
}

/// How far from where it lies any part of an item on the floor reaches,
/// across the floor. Long weapons are drawn smaller to fit, so an item at
/// least this far from a wall never shows through it.
pub const GROUND_REACH: f32 = crate::ground::CLEARANCE;
/// Items lie this far above the floor, so nothing flat on them flickers
/// against it.
const GROUND_LIFT: f32 = 0.002;
/// How far a glint's points reach up and down from its heart, at size 1
/// (see [`Model::Glint`]), and the clear gap left between them and the item.
const GLINT_HALF_HEIGHT: f32 = 0.09;
const GLINT_GAP: f32 = 0.05;
/// How far the faint light of the rarest items reaches.
const GLINT_LIGHT_RADIUS: f32 = 1.4;

/// How bright a waystone's rune glows on the floor, times its own colour
/// (a portal's sea-green, whatever the stone's rarity), and how far that
/// swells and ebbs as it breathes, as a fraction of it.
const RUNE_GLOW: f32 = 1.2;
const RUNE_BREATH: f32 = 0.2;

/// An sRGB colour in the linear light the scene works in.
pub fn linear(c: Color) -> Vec3 {
    let f = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec3::new(f(c.r), f(c.g), f(c.b))
}

/// The model an item is: what lies on the floor, what is held and what the
/// inventory pictures. A weapon is its form's, a piece of gear its base's,
/// both read from its name, and a weapon, a piece of armour or a shield
/// is made as its rarity is (`docs/ART.md`, 2.5). A torch or a lantern on the floor is out: it
/// neither burns nor throws light.
pub fn ground_model(item: &Item) -> Model {
    if let Some(form) = Form::of_item(item) {
        return Model::Arm(form, item.rarity);
    }
    if let Some(base) = Base::of_item(item) {
        return Model::gear(base, item.rarity);
    }
    match item.kind {
        ItemKind::Lantern => Model::Lantern,
        ItemKind::Consumable(c) => match c {
            Consumable::HealthPotion(_) => Model::HealthPotion,
            Consumable::ManaPotion(_) => Model::ManaPotion,
            Consumable::SightElixir => Model::SightElixir,
            Consumable::Waystone => Model::Waystone,
            Consumable::SmokeBomb => Model::SmokeBomb,
            Consumable::VenomVial => Model::VenomVial,
            Consumable::FightersTonic => Model::FightersTonic,
            Consumable::FrostFlask => Model::FrostFlask,
            Consumable::BarbedOil => Model::BarbedOil,
            Consumable::BlackCandle => Model::BlackCandle,
            Consumable::FloorChart => Model::FloorChart,
        },
        ItemKind::Valuable(what) => Model::Prize(what),
        ItemKind::Trophy => Model::Trophy(Trophy::of_item(item)),
        ItemKind::OffHand { .. } => Model::HandTorch,
        // Everything else has a form or a base.
        _ => Model::Trinket,
    }
}

/// The way an item lies, from its id: a turn about the vertical (radians)
/// and a phase for its glint's bob and pulse, so no two items lie or shine
/// in step.
fn item_turn(id: ItemId) -> (f32, f32) {
    let mut h = id.0.wrapping_mul(0x9E37_79B9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    let unit = |bits: u32| bits as f32 / 65536.0;
    (unit(h & 0xFFFF) * TAU, unit(h >> 16) * TAU)
}

/// One mesh to draw: which model, where, its tint, and whether it glows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub model: Model,
    pub transform: Mat4,
    pub tint: Vec3,
    /// Drawn with [`Scene::draw_glow`]: unlit, showing its own colour.
    pub glow: bool,
}

/// How an item on the floor is drawn at one moment: at most three parts
/// (the item, a glowing gem or eyes on it, the glint over it) and, for the
/// rarest, one faint light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundLook {
    pub parts: [Option<Part>; 3],
    /// Position, colour and radius, as for [`Scene::light`].
    pub light: Option<(Vec3, Vec3, f32)>,
}

impl GroundLook {
    /// The parts there are.
    pub fn parts(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().flatten()
    }
}

/// The smallest box holding the box `lo`..`hi` once moved by `m`.
fn moved_box(m: Mat4, lo: Vec3, hi: Vec3) -> (Vec3, Vec3) {
    (0..8).fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(a, b), i| {
            let corner = Vec3::new(
                if i & 1 == 0 { lo.x } else { hi.x },
                if i & 2 == 0 { lo.y } else { hi.y },
                if i & 4 == 0 { lo.z } else { hi.z },
            );
            let p = m.transform_point3(corner);
            (a.min(p), b.max(p))
        },
    )
}

/// How a relic shows on the floor: a touch more of everything than a
/// legendary, in its own darker colour, which is pushed harder for it.
const RELIC_SHINE: Shine = Shine {
    size: 1.35,
    brightness: 3.0,
    pulse: 0.2,
    accent: 2.3,
    light: 0.6,
};

/// How `item` lying on the floor at `pos` is drawn at `time` (seconds).
/// The item rests on the floor centred on `pos`, turned a way that comes
/// from its id, within [`GROUND_REACH`] of it; weapons lie flat. Over it a
/// glint in its rarity colour bobs and, for better tiers, pulses (see
/// [`shine`]).
pub fn ground_item_look(item: &Item, pos: Vec2, time: f32) -> GroundLook {
    let model = ground_model(item);
    // Held weapons stand on their grips with their flats to the sides:
    // tipped over onto a flat. A torch is held the same way, and lies down
    // the same way.
    let laid = match item.kind {
        // A crossbow rests on its belly, its prod level, as it stands.
        ItemKind::Weapon {
            kind: WeaponKind::Crossbow,
            ..
        } => Mat4::IDENTITY,
        ItemKind::Weapon { .. }
        | ItemKind::OffHand {
            kind: OffHandKind::Torch,
            ..
        } => Mat4::from_rotation_z(-PI / 2.0),
        _ => Mat4::IDENTITY,
    };
    let (lo, hi) = models::bounds(model);
    let (lo, hi) = moved_box(laid, lo, hi);
    let centre = (lo + hi) / 2.0;
    let across = Vec2::new(hi.x - lo.x, hi.z - lo.z).length() / 2.0;
    let scale = (GROUND_REACH / across.max(1e-6)).min(1.0);
    let (turn, phase) = item_turn(item.id);
    let at = Mat4::from_translation(Vec3::new(pos.x, GROUND_LIFT, pos.y))
        * Mat4::from_rotation_y(turn)
        * Mat4::from_scale(Vec3::splat(scale))
        * Mat4::from_translation(Vec3::new(-centre.x, -lo.y, -centre.z))
        * laid;
    let top = GROUND_LIFT + (hi.y - lo.y) * scale;

    let shine = match Relic::of_item(item) {
        Some(_) => RELIC_SHINE,
        None => item.rarity.def().shine,
    };
    let colour = linear(item_color(item));
    let swell = 1.0 + shine.pulse * (time * 2.4 + phase).sin();
    let mut parts = [None; 3];
    parts[0] = Some(Part {
        model,
        transform: at,
        tint: Vec3::ONE,
        glow: false,
    });
    if let Some((accent, offset)) = model.accent() {
        // A waystone's rune keeps its own colour, breathing slowly.
        let tint = if accent.accent_is_its_own() {
            Vec3::splat(RUNE_GLOW * (1.0 + RUNE_BREATH * (time * 1.3 + phase).sin()))
        } else {
            colour * shine.accent * swell
        };
        parts[1] = Some(Part {
            model: accent,
            transform: at * Mat4::from_translation(offset),
            tint,
            glow: true,
        });
    }
    let bob = 0.012 * (time * 1.7 + phase).sin();
    let heart = Vec3::new(
        pos.x,
        top + GLINT_GAP + GLINT_HALF_HEIGHT * shine.size + bob,
        pos.y,
    );
    parts[2] = Some(Part {
        model: Model::Glint,
        transform: Mat4::from_translation(heart)
            * Mat4::from_rotation_y(time * 0.9 + phase)
            * Mat4::from_scale(Vec3::splat(shine.size)),
        tint: colour * shine.brightness * swell,
        glow: true,
    });
    let light =
        (shine.light > 0.0).then(|| (heart, colour * shine.light * swell, GLINT_LIGHT_RADIUS));
    GroundLook { parts, light }
}

/// Adds `item` lying on the floor at `pos`, so the player can tell at a
/// glance that it is a pickup, what kind of thing it is and how rare.
/// `time` is the world's running time in seconds. At most three draws and,
/// for epic and legendary items only, one small light.
pub fn draw_ground_item(scene: &mut Scene, models: &ModelSet, item: &Item, pos: Vec2, time: f32) {
    let look = ground_item_look(item, pos, time);
    for part in look.parts() {
        let mesh = models.id(part.model);
        if part.glow {
            scene.draw_glow(mesh, part.transform, part.tint);
        } else {
            scene.draw(mesh, part.transform, part.tint);
        }
    }
    if let Some((position, color, radius)) = look.light {
        scene.light(position, color, radius);
    }
}

/// How bright the gems and inlay of a held weapon glow, times its rarity's
/// colour and that rarity's own strength ([`crate::items::Shine::accent`]).
/// It is an arm's length from the eye and the brightest thing about the
/// weapon, so it is kept under what the same gem shows on the floor.
const HELD_INLAY: f32 = 0.62;
/// How fast a held weapon's inlay breathes, in radians a second: slowly,
/// as a waystone's rune does, and only as much as its rarity pulses.
const HELD_INLAY_BREATH: f32 = 1.3;

/// What the gems and inlay of a held weapon of `rarity` are tinted with at
/// `time`: its rarity's colour, breathing slowly.
pub fn held_inlay(rarity: Rarity, time: f32) -> Vec3 {
    let shine = rarity.def().shine;
    let breath = 1.0 + shine.pulse * (time * HELD_INLAY_BREATH).sin();
    linear(rarity_color(rarity)) * (HELD_INLAY * shine.accent * breath)
}

/// The most enchants one thing carries: a legendary one's.
const MOST_LIGHTS: usize = 3;

/// What is magic about the weapon in the player's hand, as it is seen
/// there: a relic's own light, and then that of each enchant it carries
/// ([`Enchant::light`]), in the order it carries them. A weapon with none is
/// plain steel and wood.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Charm {
    lights: [Vec3; MOST_LIGHTS],
    count: usize,
}

impl Charm {
    /// Nothing magic about it.
    pub const NONE: Charm = Charm {
        lights: [Vec3::ZERO; MOST_LIGHTS],
        count: 0,
    };

    /// What is magic about `item`.
    pub fn of(item: &Item) -> Charm {
        let mut charm = Charm::NONE;
        let own = Relic::of_item(item).map(|_| pure(RELIC));
        let enchants = item.enchants.iter().map(|e| enchant_light(e.kind));
        for light in own.into_iter().chain(enchants).take(MOST_LIGHTS) {
            charm.lights[charm.count] = light;
            charm.count += 1;
        }
        charm
    }

    /// The lights there are.
    pub fn lights(&self) -> &[Vec3] {
        &self.lights[..self.count]
    }
}

/// An enchant's light as a thing shimmers in it.
pub fn enchant_light(enchant: Enchant) -> Vec3 {
    let hex = enchant.light();
    pure(Color::rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8))
}

/// The hue of `color` with the brightest channel at 1, so that a deep red
/// shows as well as a pale blue, and how bright it is seen is the shimmer's
/// to say.
fn pure(color: Color) -> Vec3 {
    let c = linear(color);
    c / c.max_element().max(1e-3)
}

/// One shimmer on a held weapon: its colour, and where on the weapon it
/// lies (as [`Scene::draw_shimmer`] takes them).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shimmer {
    pub tint: Vec3,
    pub band: Vec4,
}

// How an enchanted weapon shimmers in the hand (docs/ART.md 2.4): it is an
// arm's length from the eye for the whole of the game, so all of this is
// faint. Two things: a wash of colour over the whole weapon that is always
// there, and a glint that runs its length now and then.

/// How strong the wash is at its middle: a tint on the steel, told from
/// plain steel beside it and never a lamp.
const CHARM_WASH: f32 = 0.03;
/// How far the wash breathes to either side of that, as a share of it, as
/// slowly as a held weapon's inlay does ([`HELD_INLAY_BREATH`]).
const CHARM_WASH_BREATH: f32 = 0.3;
/// Seconds the wash keeps the colour of one enchant before it turns to the
/// next one's, on a weapon that carries more than one.
const CHARM_WASH_TURN: f32 = 6.0;
/// Each enchant past the first makes the wash this much stronger.
const CHARM_MORE: f32 = 0.15;
/// How strong the glint is at its heart, on steel.
const CHARM_GLINT: f32 = 0.42;
/// Seconds the glint takes to run the weapon's length.
const CHARM_GLINT_TIME: f32 = 0.9;
/// Seconds from one glint to the next, by how many enchants the weapon
/// carries: each glint is in the colour of the next of them in turn, and
/// the more there are the less the wait. Most of the time there is none.
const CHARM_GLINT_EVERY: [f32; MOST_LIGHTS] = [4.6, 3.8, 3.1];
/// How wide the glint is, as a share of the weapon's length.
const CHARM_GLINT_WIDE: f32 = 0.07;
/// How far past either end of the weapon the glint starts and ends, in its
/// own widths: far enough to be gone (see [`Scene::draw_shimmer`]).
const CHARM_GLINT_RUN: f32 = 2.5;

/// The colour a spell gathers in at the head of a staff or a wand: a
/// bolt's ([`BOLT_GLOW`]), and how strong it is as the spell leaves.
const GATHER_LIGHT: Vec3 = Vec3::new(0.3, 0.55, 1.0);
const GATHER: f32 = 0.7;
/// Where along the caster it gathers (its head), and how wide, as shares
/// of its length.
const GATHER_AT: f32 = 0.93;
const GATHER_WIDE: f32 = 0.11;

/// A band of light across `model`'s length, as [`Scene::draw_shimmer`]
/// takes it: its middle `at` of the way from the model's foot to its tip
/// (which may be past either), `wide` of its length wide. A held weapon's
/// length is its longest side: +Y, or a crossbow's Z.
fn band_across(model: Model, at: f32, wide: f32) -> Vec4 {
    let (lo, hi) = models::bounds(model);
    let size = hi - lo;
    let (along, foot, length) = if size.z > size.y {
        (Vec3::Z, lo.z, size.z)
    } else {
        (Vec3::Y, lo.y, size.y)
    };
    let wide = (wide * length).max(1e-4);
    (along / wide).extend(-(foot + at * length) / wide)
}

/// The shimmers on the held weapon `arm` at `time`: the wash and the glint
/// of what it is enchanted with (`charm`), and the light of a spell
/// `gathered` (0 to 1) at its head. A plain weapon casting nothing has
/// none.
pub fn held_shimmers(charm: &Charm, arm: Model, gathered: f32, time: f32) -> [Option<Shimmer>; 3] {
    let lights = charm.lights();
    let (mut wash, mut glint) = (None, None);
    if let Some(n) = lights.len().checked_sub(1) {
        let time = time.max(0.0);
        // The wash: one enchant's colour, turning to the next one's over
        // the last of its time, and breathing.
        let turn = time / CHARM_WASH_TURN;
        let i = turn as usize % (n + 1);
        let colour = lights[i].lerp(
            lights[(i + 1) % (n + 1)],
            smooth((turn.fract() - 0.6) / 0.4),
        );
        let breath = 1.0 + CHARM_WASH_BREATH * (time * HELD_INLAY_BREATH).sin();
        let more = 1.0 + CHARM_MORE * n as f32;
        wash = Some(Shimmer {
            tint: colour * (CHARM_WASH * breath * more),
            band: Vec4::ZERO,
        });
        // The glint: from off the foot of the weapon to off its tip, at
        // the start of each beat, and nothing for the rest of it.
        let every = CHARM_GLINT_EVERY[n.min(MOST_LIGHTS - 1)];
        let beat = time / every;
        let run = beat.fract() * every / CHARM_GLINT_TIME;
        if run < 1.0 {
            let off = CHARM_GLINT_RUN * CHARM_GLINT_WIDE;
            glint = Some(Shimmer {
                tint: lights[beat as usize % (n + 1)] * CHARM_GLINT,
                band: band_across(arm, -off + (1.0 + 2.0 * off) * run, CHARM_GLINT_WIDE),
            });
        }
    }
    let gather = (gathered > 0.0).then(|| Shimmer {
        tint: GATHER_LIGHT * (GATHER * gathered.min(1.0)),
        band: band_across(arm, GATHER_AT, GATHER_WIDE),
    });
    [wash, glint, gather]
}

/// Adds the player's held weapon, unless they are dead or bare-handed: the
/// weapon as its rarity is made, whatever glows on it, and what shimmers
/// on it: its enchants (`charm`), and a spell gathering at its head.
pub fn draw_held(
    scene: &mut Scene,
    models: &ModelSet,
    fighter: &Fighter,
    held: Option<(Form, Rarity)>,
    charm: &Charm,
    time: f32,
    player_moving: bool,
) {
    let Some((form, rarity)) = held else { return };
    if fighter.is_dead() {
        return;
    }
    let tint = held_tint(fighter);
    let pose = view_pose(form.kind().def().view, fighter, time, player_moving);
    let turn = turned(form.kind(), fighter);
    let arm = Model::Arm(form, rarity);
    scene.draw_held(models.id(arm), pose * turn, tint);
    if let Some((glow, at)) = arm.accent() {
        let at = pose * turn * Mat4::from_translation(at);
        scene.draw_held_glow(models.id(glow), at, held_inlay(rarity, time) * tint);
    }
    for shimmer in held_shimmers(charm, arm, gathered(fighter), time)
        .into_iter()
        .flatten()
    {
        scene.draw_held_shimmer(
            models.id(arm),
            pose * turn,
            shimmer.tint * tint,
            shimmer.band,
        );
    }

    // The arrows on a bow's string, or the quarrel in a crossbow's groove.
    for arrow in arrows_in_hand(form, fighter, pose) {
        scene.draw_held(models.id(Model::Arrow), arrow, tint);
    }
}

/// What anything in the player's hands is tinted with: reddened for a
/// moment when they are hurt.
pub(crate) fn held_tint(fighter: &Fighter) -> Vec3 {
    Vec3::ONE.lerp(HURT_TINT, (fighter.hurt / HURT_TIME).clamp(0.0, 1.0) * 0.5)
}

/// How a torch in the off hand is held, in view space: low on the left,
/// across from the weapon, the grip out of sight below the view and the
/// head leaning forward and a little in, so that its flame burns in the
/// lower left of the view, clear of the middle and of the weapon.
const TORCH_REST: Grip = Grip::new(-0.4, -0.495, -0.43, -0.372, -0.12, 0.0);

/// Where the held torch's flame burns relative to the eye, at its bright
/// heart, with the torch at rest: in the terms of
/// [`crate::world::CarriedLight::hold`], to the player's right (so less
/// than nothing is to the left), ahead of them and below the eyes. The
/// carried light is hung at its height and on its side, but nearer (see
/// [`crate::world::HAND_TORCH`]).
pub const HELD_TORCH_FLAME: Vec3 = Vec3::new(-0.3604, 0.559, 0.1335);

/// The held flame's size against a wall torch's: it burns half an arm from
/// the eye, where a flame as big as one on a wall would fill a corner of
/// the view.
const HELD_FLAME_SIZE: f32 = 0.46;

/// How high a flame's bright heart is over its foot, at a wall torch's size.
#[cfg(test)]
const FLAME_HEART: f32 = 0.072;
/// How far the held flame is blown back towards the eye while the player
/// moves, in radians.
const FLAME_DRAG: f32 = 0.18;

/// The held torch's transform in view space at `time`: at rest (see
/// [`TORCH_REST`]), swaying as a held weapon does, mirrored, so that the
/// two hands swing against each other on the move.
pub fn torch_pose(time: f32, moving: bool) -> Mat4 {
    let sway = sway(time, moving);
    Grip {
        pos: TORCH_REST.pos + Vec3::new(-sway.x, sway.y, sway.z),
        ..TORCH_REST
    }
    .matrix()
}

/// How brightly the held flame burns at `time`, around 1: the waver of a
/// wall torch's (see [`crate::torches::Torch::flicker`]).
fn held_flicker(time: f32) -> f32 {
    1.0 + 0.07 * (time * 7.3).sin()
        + 0.045 * (time * 13.1 + 1.7).sin()
        + 0.025 * (time * 23.9 + 2.3).sin()
}

/// The held flame in view space, on the head of the torch posed by `torch`,
/// at `time`: standing upright however the torch leans, as fire does,
/// leaning this way and that as it burns, and blown back a little towards
/// the eye while the player moves.
pub fn held_flame(torch: Mat4, time: f32, moving: bool) -> Flame {
    let drag = if moving { FLAME_DRAG } else { 0.0 };
    let lean = Mat4::from_rotation_x(drag) * Mat4::from_rotation_z(0.1 * (time * 2.3).sin());
    Flame {
        foot: torch.transform_point3(models::HAND_TORCH_FLAME_BASE),
        up: lean.transform_vector3(Vec3::Y),
        size: HELD_FLAME_SIZE,
        phase: 0.0,
    }
}

/// Adds the torch in the player's off hand, burning, unless they are dead:
/// the torch low on the left and its flame glowing on its head.
/// `brightness` (0 to 1) dims the flame for fades, as the light is.
pub fn draw_held_torch(
    scene: &mut Scene,
    models: &ModelSet,
    fighter: &Fighter,
    time: f32,
    player_moving: bool,
    brightness: f32,
) {
    if fighter.is_dead() {
        return;
    }
    let pose = torch_pose(time, player_moving);
    scene.draw_held(models.id(Model::HandTorch), pose, held_tint(fighter));
    let glow = held_flicker(time) * brightness.clamp(0.0, 1.0);
    held_flame(pose, time, player_moving).draw(scene, models, Seen::InHand, time, glow);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Rarity;
    use crate::items::{BackKind, Slot};

    fn at(m: Mat4, p: Vec3) -> Vec3 {
        m.transform_point3(p)
    }

    #[test]
    fn standing_models_face_their_yaw() {
        let pos = Vec2::new(3.5, 7.5);
        // Model forward is -Z. Yaw 0 is north (-Z in the world), 90 degrees is east (+X).
        let north = standing(pos, 0.0).transform_vector3(Vec3::NEG_Z);
        assert!((north - Vec3::NEG_Z).length() < 1e-5);
        let east = standing(pos, PI / 2.0).transform_vector3(Vec3::NEG_Z);
        assert!((east - Vec3::X).length() < 1e-5, "{east}");
        let south = standing(pos, PI).transform_vector3(Vec3::NEG_Z);
        assert!((south - Vec3::Z).length() < 1e-5);
        assert_eq!(at(standing(pos, 1.0), Vec3::ZERO), Vec3::new(3.5, 0.0, 7.5));
    }

    #[test]
    fn a_nova_flashes_bigger_than_a_bolt_and_a_blink_smaller() {
        let pos = Vec2::new(4.5, 6.5);
        let drawn = |kind, age| {
            let mut scene = Scene::new();
            let flash = Flash { kind, pos, age };
            draw_flash(&mut scene, &no_models(), &flash);
            scene
        };
        let light = |kind| drawn(kind, 0.0).lights()[0];
        let (bolt, nova, blink) = (
            light(FlashKind::Bolt),
            light(FlashKind::Nova),
            light(FlashKind::Blink),
        );
        // A bolt's is as it always was.
        assert_eq!(bolt.radius, BOLT_LIGHT_RADIUS * 1.3);
        assert_eq!(bolt.color, BOLT_LIGHT * 2.0);
        assert_eq!(FlashKind::Bolt.life(), FLASH_TIME);
        // A nova's is bigger, brighter and longer; a blink's smaller and
        // quicker.
        assert!(nova.radius > bolt.radius * 1.2 && nova.color.z > bolt.color.z);
        assert!(FlashKind::Nova.life() > FLASH_TIME);
        assert!(blink.radius < bolt.radius && blink.color.z < bolt.color.z);
        assert!(FlashKind::Blink.life() < FLASH_TIME);
        // Only a nova throws out a ring of light, which spreads as it fades
        // and stops at the edge of the blast.
        assert_eq!(drawn(FlashKind::Bolt, 0.0).len(), 0);
        assert_eq!(drawn(FlashKind::Blink, 0.0).len(), 0);
        let ring = |age| {
            let scene = drawn(FlashKind::Nova, age);
            let far = scene
                .instances()
                .iter()
                .map(|i| {
                    let p = i.transform.transform_point3(Vec3::ZERO);
                    Vec2::new(p.x, p.z).distance(pos)
                })
                .fold(0.0f32, f32::max);
            (scene.len(), far, scene.instances().iter().all(|i| i.glow))
        };
        let (n, near, glow) = ring(0.0);
        assert_eq!(n, NOVA_MOTES);
        assert!(glow);
        assert!((near - NOVA_RING_START).abs() < 1e-3, "{near}");
        // Low, sinking, and shrinking and dimming to nothing, fastest at
        // the start.
        let mote = |age| {
            let scene = drawn(FlashKind::Nova, age);
            let i = scene.instances()[0];
            let (scale, _, at) = i.transform.to_scale_rotation_translation();
            // Each laid along the ring, never longer than the gap to the
            // next, so they never overlap into a blob.
            let reach = Vec2::new(at.x, at.z).distance(pos);
            assert!(scale.z * BOLT_LENGTH <= TAU * reach / NOVA_MOTES as f32);
            let along = i.transform.transform_vector3(Vec3::Z).normalize();
            let out = (Vec3::new(at.x, 0.0, at.z) - Vec3::new(pos.x, 0.0, pos.y)).normalize();
            assert!(along.dot(out).abs() < 1e-3, "{along} {out}");
            (scale.x, at.y, i.tint.z)
        };
        let (s0, h0, g0) = mote(0.0);
        let (s1, h1, g1) = mote(NOVA_FLASH_TIME * 0.3);
        let (s2, h2, g2) = mote(NOVA_FLASH_TIME * 0.99);
        assert!(
            h0 <= NOVA_RING_HIGH + 1e-4 && h1 < h0 && h2 < h1,
            "{h0} {h1} {h2}"
        );
        assert!(s0 <= NOVA_MOTE_SIZE + 1e-4 && s1 < 0.5 * s0 && s2 < 0.01 * s0);
        assert!(g1 < 0.5 * g0 && g2 < 0.01 * g0);
        let (_, mid, _) = ring(NOVA_FLASH_TIME * 0.5);
        let (_, late, _) = ring(NOVA_FLASH_TIME * 0.99);
        assert!(near < mid && mid < late, "{near} {mid} {late}");
        assert!(late <= crate::combat::NOVA_RADIUS + 1e-3);
        // Each fades to nothing as it ends, and is gone after.
        for kind in [FlashKind::Bolt, FlashKind::Nova, FlashKind::Blink] {
            let mut flash = Flash::new(kind, pos);
            assert!(flash.alive());
            let dim = drawn(kind, kind.life() * 0.95).lights()[0];
            assert!(dim.color.z < light(kind).color.z * 0.1, "{kind:?}");
            flash.age = kind.life();
            assert!(!flash.alive());
            let gone = drawn(kind, kind.life());
            assert_eq!((gone.light_count(), gone.len()), (0, 0), "{kind:?}");
        }
    }

    #[test]
    fn a_muzzle_lights_the_room_and_falls_at_once_to_embers() {
        let light = |age| {
            let mut scene = Scene::new();
            let mut flash = Flash::new(FlashKind::Muzzle, Vec2::new(4.5, 6.5));
            flash.age = age;
            draw_flash(&mut scene, &no_models(), &flash);
            scene.lights().first().map(|l| l.color)
        };
        let first = light(0.0).unwrap();
        assert_eq!(first, MUZZLE_LIGHT);
        // Not a quarter of it by a tenth of a second, dim and redder after.
        let (soon, late) = (light(0.1).unwrap(), light(0.2).unwrap());
        assert!(soon.x < 0.25 * first.x && late.x < soon.x && late.x > 0.0);
        assert!(late.z / late.x < 0.6 * first.z / first.x, "{late}");
        assert_eq!(light(MUZZLE_FLASH_TIME), None);
    }

    #[test]
    fn shots_point_where_they_fly() {
        let shot = |dir: Vec2| Shot {
            side: crate::combat::Side::Player,
            passed: false,
            kind: ShotKind::Arrow,
            pos: Vec2::new(4.0, 6.0),
            prev_pos: Vec2::new(4.0, 6.0) - dir,
            dir,
            speed: 10.0,
            damage: 1.0,
            knockback: 0.0,
            impact: 0.0,
            splash: 0.0,
            left: 5.0,
            pierce: 0,
            practised: false,
            skill: None,
            unbidden: false,
            homeward: false,
            by: None,
        };
        for dir in [Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::new(0.6, -0.8)] {
            let m = shot_pose(&shot(dir), 1.0, 0.0);
            // Models point along -Z; in the world that must be the flight direction.
            let nose = m.transform_vector3(Vec3::NEG_Z);
            assert!((nose - Vec3::new(dir.x, 0.0, dir.y)).length() < 1e-5);
            assert_eq!(at(m, Vec3::ZERO), Vec3::new(4.0, SHOT_HEIGHT, 6.0));
            // Halfway through the tick it is halfway along.
            let mid = at(shot_pose(&shot(dir), 0.5, 0.0), Vec3::ZERO);
            assert!(
                (mid - Vec3::new(4.0 - dir.x * 0.5, SHOT_HEIGHT, 6.0 - dir.y * 0.5)).length()
                    < 1e-5
            );
        }
    }

    #[test]
    fn a_burst_is_seen_as_far_as_it_hurts() {
        let kind = FlashKind::Burst(EnemyKind::Bloat);
        let pos = Vec2::new(4.5, 6.5);
        let edge = EnemyKind::Bloat.burst().unwrap().radius;
        let drawn = |age| {
            let mut scene = Scene::new();
            draw_flash(&mut scene, &no_models(), &Flash { kind, pos, age });
            scene
        };
        let far = |scene: &Scene| {
            scene
                .instances()
                .iter()
                .map(|i| {
                    let p = i.transform.transform_point3(Vec3::ZERO);
                    Vec2::new(p.x, p.z).distance(pos)
                })
                .fold(0.0f32, f32::max)
        };
        let (first, late) = (drawn(0.0), drawn(kind.life() * 0.99));
        assert_eq!(first.len(), 2 * NOVA_MOTES);
        assert!(first.instances().iter().all(|i| i.glow));
        assert!(far(&first) < edge * 0.5);
        assert!((far(&late) - edge).abs() < 0.02, "{}", far(&late));
        // Sickly, where all the player's own flashes are blue, and gone
        // once it is over.
        let light = first.lights()[0];
        assert!(light.color.y > 2.0 * light.color.z && light.radius > edge);
        let gone = drawn(kind.life());
        assert_eq!((gone.light_count(), gone.len()), (0, 0));
    }

    #[test]
    fn one_unbound_bursts_green_as_far_as_it_hurts() {
        let kind = FlashKind::Unbound;
        let pos = Vec2::new(4.5, 6.5);
        let drawn = |age| {
            let mut scene = Scene::new();
            draw_flash(&mut scene, &no_models(), &Flash { kind, pos, age });
            scene
        };
        let far = |scene: &Scene| {
            scene
                .instances()
                .iter()
                .map(|i| {
                    let p = i.transform.transform_point3(Vec3::ZERO);
                    Vec2::new(p.x, p.z).distance(pos)
                })
                .fold(0.0f32, f32::max)
        };
        let (first, late) = (drawn(0.0), drawn(kind.life() * 0.99));
        assert_eq!(first.len(), 2 * NOVA_MOTES);
        assert!(first.instances().iter().all(|i| i.glow));
        assert!(far(&first) < 0.5 * UNBIND_RADIUS);
        assert!((far(&late) - UNBIND_RADIUS).abs() < 0.02, "{}", far(&late));
        // The raised's own green, more than any other colour, with more
        // blue than red in it where a bloat's has more red than blue.
        let light = first.lights()[0];
        assert!(light.color.y > 1.5 * light.color.x && light.color.y > 1.5 * light.color.z);
        assert!(light.color.z > light.color.x && light.radius > UNBIND_RADIUS);
        let gone = drawn(kind.life());
        assert_eq!((gone.light_count(), gone.len()), (0, 0));
    }

    #[test]
    fn a_passive_s_blast_is_ringed_as_far_as_it_reaches() {
        let pos = Vec2::new(4.5, 6.5);
        for radius in [0.8, 1.5, 2.5] {
            let kind = FlashKind::Blast(radius);
            let age = kind.life() * 0.99;
            let mut scene = Scene::new();
            draw_flash(&mut scene, &no_models(), &Flash { kind, pos, age });
            assert_eq!(scene.len(), NOVA_MOTES);
            for i in scene.instances() {
                let p = i.transform.transform_point3(Vec3::ZERO);
                let far = Vec2::new(p.x, p.z).distance(pos);
                assert!((far - radius).abs() < 0.02, "{far} of {radius}");
            }
            assert!(scene.lights()[0].radius > radius);
        }
    }

    #[test]
    fn a_mark_a_slam_and_poison_drawn_are_each_a_small_light() {
        let bolt = FlashKind::Bolt.light();
        for kind in [FlashKind::Mark, FlashKind::Slammed, FlashKind::Venom] {
            let mut scene = Scene::new();
            let flash = Flash::new(kind, Vec2::new(4.5, 6.5));
            draw_flash(&mut scene, &no_models(), &flash);
            // The slam's has its ring of dust, close about it.
            let ring = usize::from(kind == FlashKind::Slammed) * NOVA_MOTES;
            assert_eq!((scene.light_count(), scene.len()), (1, ring), "{kind:?}");
            let light = scene.lights()[0];
            assert!(light.radius < 0.5 * bolt.1, "{kind:?}");
            assert!(light.color.max_element() < 0.4 * bolt.0.max_element());
            assert!(kind.life() < BURST_FLASH_TIME, "{kind:?}");
        }
        // On the blue of a bolt the ring of dust comes out brown.
        let dust = SLAMMED_GLOW * Vec3::new(0.2, 0.34, 0.62);
        assert!(dust.x > dust.y && dust.y > dust.z, "{dust}");
        // The dust's is warm; the mark's is a colder green than the poison's.
        let color = |kind: FlashKind| kind.light().0;
        assert!(color(FlashKind::Slammed).x > color(FlashKind::Slammed).z);
        assert!(color(FlashKind::Mark).z > color(FlashKind::Mark).x);
        assert!(color(FlashKind::Venom).z < 0.5 * color(FlashKind::Venom).x);
    }

    #[test]
    fn an_enemy_that_blinks_goes_in_a_dull_orange_light_and_comes_out_in_a_bright_one() {
        let drawn = |kind: FlashKind, age| {
            let mut scene = Scene::new();
            let pos = Vec2::new(4.5, 6.5);
            draw_flash(&mut scene, &no_models(), &Flash { kind, pos, age });
            scene
        };
        let light = |kind| {
            let scene = drawn(kind, 0.0);
            // A light and nothing else: its cinders are flecks.
            assert_eq!((scene.light_count(), scene.len()), (1, 0), "{kind:?}");
            assert_eq!(drawn(kind, kind.life()).light_count(), 0, "{kind:?}");
            let light = scene.lights()[0];
            assert!(light.color.x > 1.8 * light.color.y, "{kind:?}");
            assert!(light.color.y > 2.0 * light.color.z, "{kind:?}");
            light
        };
        let (gone, out) = (light(FlashKind::Vanished), light(FlashKind::Appeared));
        assert!(gone.color.x < 0.5 * out.color.x && gone.radius < 0.5 * out.radius);
        assert!(FlashKind::Vanished.life() < FlashKind::Appeared.life());
        assert!(FlashKind::Appeared.life() < BURST_FLASH_TIME);
    }

    #[test]
    fn a_death_mark_stands_over_the_head_of_whoever_has_it_and_fades_with_its_time() {
        let drawn = |enemy: &Enemy| {
            let (parts, _) = anim::enemy_parts(enemy, 1.0, 0.0, 0);
            let mut scene = Scene::new();
            draw_brand(&mut scene, &no_models(), enemy, &parts, 0.0);
            (scene, anim::crown(enemy, &parts))
        };
        for kind in EnemyKind::ALL {
            for elite in [false, true] {
                let mut enemy = Enemy::new(kind, elite, 3, Vec2::new(4.5, 6.5));
                let (none, _) = drawn(&enemy);
                assert_eq!((none.len(), none.light_count()), (0, 0));
                enemy.marked = DEATH_MARK_TIME - BRAND_SETTLES;
                let (scene, crown) = drawn(&enemy);
                assert_eq!((scene.len(), scene.light_count()), (BRAND_SLIVERS, 1));
                for i in scene.instances() {
                    assert!(i.glow && i.transform.is_finite());
                    let at = i.transform.transform_point3(Vec3::ZERO);
                    // Over the head, or about it on one that all but
                    // reaches the ceiling, and never through that.
                    let low = (crown.y + BRAND_OVER).min(BRAND_HIGHEST - BRAND_LENGTH);
                    assert!(at.y > low && at.y < low + BRAND_LENGTH, "{kind:?}");
                    for end in [-0.5, 0.5] {
                        let tip = Vec3::Z * end * BOLT_LENGTH;
                        let y = i.transform.transform_point3(tip).y;
                        assert!(y < crate::floor_mesh::WALL_HEIGHT - 0.05, "{kind:?} {y}");
                    }
                    let aside = Vec2::new(at.x - crown.x, at.z - crown.z).length();
                    assert!(aside < BRAND_WIDE, "{kind:?} {aside}");
                }
                // It fades and shrinks as it runs out.
                let glow = |marked| {
                    let mut enemy = enemy.clone();
                    enemy.marked = marked;
                    drawn(&enemy).0.instances()[0].tint.y
                };
                assert_eq!(glow(3.0), BRAND_GLOW.y);
                assert!(glow(1.0) < 0.6 * glow(3.0) && glow(0.1) < 0.1 * glow(3.0));
                // And comes down out of nothing as it is set.
                assert!(glow(DEATH_MARK_TIME - 0.02) < 0.2 * glow(3.0));
                // A fallen one bears none.
                enemy.mind = crate::combat::Mind::Dying { t: 0.0 };
                assert_eq!(drawn(&enemy).0.len(), 0);
            }
        }
    }

    #[test]
    fn shots_fly_at_the_chest_and_leave_in_view() {
        // Through a skeleton between its elbows and its shoulders, where
        // its ribs are, and through a crouching ghoul's body.
        for m in [
            Model::Skeleton,
            Model::Ghoul,
            Model::Bloat,
            Model::Wight,
            Model::Gaoler,
        ] {
            let j = models::joints(m).unwrap();
            let (shoulder, elbow) = (j.arms[0][0].y, j.arms[0][1].y);
            assert!(
                SHOT_HEIGHT > elbow && SHOT_HEIGHT < shoulder,
                "{}",
                m.name()
            );
            assert!(SHOT_HEIGHT > j.waist.y, "{}", m.name());
        }
        // Never over the player's eyes, whoever they are, and seen leaving:
        // where a shot starts, in front of the body, it is at the foot of
        // the view, and at once inside it.
        let camera = engine::Camera::default();
        for eyes in crate::player::every_eyes() {
            let below = (eyes - SHOT_HEIGHT).atan2(crate::combat::MUZZLE + 0.05);
            assert!(below >= 0.0 && below < camera.fov_y / 2.0, "{below}");
        }
    }

    #[test]
    fn every_enemy_kind_has_a_model() {
        let kinds = [
            EnemyKind::Skeleton,
            EnemyKind::Rat,
            EnemyKind::Ghoul,
            EnemyKind::Bloat,
            EnemyKind::Brute,
            EnemyKind::Lord,
            EnemyKind::TombGuardian,
            EnemyKind::BoneAbbot,
            EnemyKind::Broodmother,
            EnemyKind::CaveTroll,
            EnemyKind::Wight,
            EnemyKind::Imp,
            EnemyKind::Gaoler,
        ];
        let mut seen: Vec<Model> = kinds.map(anim::model_of).to_vec();
        seen.dedup();
        assert_eq!(seen.len(), kinds.len());
    }

    /// A model set whose ids draw nothing, for counting what is drawn.
    fn no_models() -> ModelSet {
        ModelSet::empty()
    }

    #[test]
    fn the_lid_is_shut_at_0_and_thrown_back_at_1() {
        assert_eq!(lid_angle(0.0), 0.0);
        assert!(lid_pose(0.0).abs_diff_eq(Mat4::IDENTITY, 1e-6));
        assert_eq!(lid_angle(1.0), LID_OPEN_ANGLE);
        // Out of range or nonsense stays shut or fully open.
        assert_eq!(lid_angle(-1.0), 0.0);
        assert_eq!(lid_angle(f32::NAN), 0.0);
        assert_eq!(lid_angle(3.0), LID_OPEN_ANGLE);

        // The lid's front edge, shut on the front of the seam.
        let front = Vec3::new(0.0, models::CHEST_HINGE.y, -models::CHEST_HINGE.z);
        // Fully open it stands high, leaning back past the hinge.
        let open = at(lid_pose(1.0), front);
        assert!(open.y > 0.5, "{open}");
        assert!(open.z > models::CHEST_HINGE.z, "{open}");
        // On the way it only ever swings up and back, and is quick off the
        // mark: half way through, it is more than half way open.
        let mut last = (lid_angle(0.0), at(lid_pose(0.0), front));
        for i in 1..=40 {
            let t = i as f32 / 40.0;
            let angle = lid_angle(t);
            let edge = at(lid_pose(t), front);
            assert!(angle > last.0, "angle went back at {t}");
            assert!(edge.z > last.1.z, "edge went forward at {t}");
            assert!(edge.y >= models::CHEST_HINGE.y - 1e-4);
            last = (angle, edge);
        }
        assert!(lid_angle(0.5) > 0.75 * LID_OPEN_ANGLE);
        // The hinge itself never moves.
        let hinge = at(lid_pose(0.6), models::CHEST_HINGE);
        assert!((hinge - models::CHEST_HINGE).length() < 1e-5);
    }

    #[test]
    fn a_chest_is_drawn_as_body_and_lid() {
        let mut scene = Scene::new();
        let pos = Vec2::new(4.5, 2.5);
        draw_chest(&mut scene, &no_models(), pos, 0.5 * PI, 1.0);
        let drawn = scene.instances();
        assert_eq!(drawn.len(), 2);
        let body = drawn[0].transform;
        assert_eq!(at(body, Vec3::ZERO), Vec3::new(4.5, 0.0, 2.5));
        assert!(body.abs_diff_eq(standing(pos, 0.5 * PI), 1e-6));
        // The lid turns with the body, opened about the hinge.
        assert!(drawn[1].transform.abs_diff_eq(body * lid_pose(1.0), 1e-6));
        // A shut chest's lid sits where it was built.
        let mut shut = Scene::new();
        draw_chest(&mut shut, &no_models(), pos, 0.5 * PI, 0.0);
        assert!(shut.instances()[1].transform.abs_diff_eq(body, 1e-6));
        assert_eq!(shut.light_count(), 0);
    }

    fn item(id: u32, rarity: Rarity, kind: ItemKind) -> Item {
        Item {
            id: ItemId(id),
            name: "Thing".to_string(),
            rarity,
            kind,
            bonuses: crate::items::Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    /// One item of every kind: each weapon, off-hand, back piece, armour slot, piece of
    /// jewellery and consumable.
    fn every_kind() -> Vec<ItemKind> {
        let mut kinds: Vec<ItemKind> = WeaponKind::ALL
            .into_iter()
            .map(|kind| ItemKind::Weapon {
                kind,
                min_damage: 1,
                max_damage: 2,
            })
            .collect();
        kinds.extend(OffHandKind::ALL.map(|kind| ItemKind::OffHand { kind, armour: 1 }));
        kinds.extend(BackKind::ALL.map(|kind| ItemKind::Back { kind, armour: 1 }));
        kinds.extend(Slot::ARMOUR.map(|slot| ItemKind::Armour { slot, armour: 1 }));
        kinds.extend([
            ItemKind::Amulet,
            ItemKind::Ring,
            ItemKind::Trinket,
            ItemKind::Lantern,
        ]);
        kinds.extend(
            [
                Consumable::HealthPotion(40),
                Consumable::ManaPotion(40),
                Consumable::SightElixir,
                Consumable::Waystone,
                Consumable::SmokeBomb,
                Consumable::VenomVial,
                Consumable::FightersTonic,
                Consumable::FrostFlask,
                Consumable::BarbedOil,
                Consumable::BlackCandle,
                Consumable::FloorChart,
            ]
            .map(ItemKind::Consumable),
        );
        kinds
    }

    /// Every vertex of `part`, where it is drawn.
    fn placed(part: &Part) -> Vec<Vec3> {
        models::build(part.model)
            .vertices
            .iter()
            .map(|v| at(part.transform, Vec3::from(v.position)))
            .collect()
    }

    #[test]
    fn every_item_kind_lies_low_where_it_dropped() {
        let pos = Vec2::new(6.5, 3.25);
        for (i, kind) in every_kind().into_iter().enumerate() {
            for time in [0.0, 1.3, 7.9] {
                let thing = item(i as u32 + 1, Rarity::Legendary, kind);
                let look = ground_item_look(&thing, pos, time);
                let solid: Vec<&Part> = look.parts().filter(|p| !p.glow).collect();
                assert_eq!(solid.len(), 1, "{kind:?}");
                assert_eq!(solid[0].model, ground_model(&thing));
                // The item rests on the floor, low, near where it lies.
                let points = placed(solid[0]);
                let floor = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                assert!((0.0..0.01).contains(&floor), "{kind:?} rests at {floor}");
                for p in &points {
                    assert!(p.y < 0.3, "{kind:?} stands {} high", p.y);
                }
                // Nothing of it, glint and gem included, reaches far enough
                // across the floor to show through a wall it lies beside.
                for part in look.parts() {
                    for p in placed(part) {
                        let off = Vec2::new(p.x, p.z).distance(pos);
                        assert!(
                            off <= GROUND_REACH + 1e-4,
                            "{kind:?}'s {} reaches {off}",
                            part.model.name()
                        );
                        // Glint and all, below the player's eyes.
                        assert!(
                            crate::player::every_eyes().iter().all(|e| p.y < e - 0.02),
                            "{kind:?} {p}"
                        );
                    }
                }
                // Over it, a glint.
                let glint = look.parts().find(|p| p.model == Model::Glint).unwrap();
                let heart = at(glint.transform, Vec3::ZERO);
                let top = points.iter().map(|p| p.y).fold(f32::MIN, f32::max);
                assert!(heart.y > top, "{kind:?}'s glint is buried");
            }
        }
    }

    #[test]
    fn weapons_lie_flat_as_themselves() {
        for (i, kind) in every_kind().into_iter().enumerate() {
            let ItemKind::Weapon { kind: weapon, .. } = kind else {
                continue;
            };
            let thing = item(i as u32 + 1, Rarity::Common, kind);
            assert_eq!(
                ground_model(&thing),
                Model::Arm(Form::plain(weapon), Rarity::Common)
            );
            let look = ground_item_look(&thing, Vec2::ZERO, 0.0);
            let part = look.parts().next().unwrap();
            // The held model's length (its longest side: +Y, or a
            // crossbow's Z) lies along the floor.
            let size = {
                let (lo, hi) = models::bounds(part.model);
                hi - lo
            };
            let along = if size.z > size.y { Vec3::Z } else { Vec3::Y };
            let length = part.transform.transform_vector3(along);
            assert!(length.y.abs() < 1e-4 * length.length(), "{weapon:?}");
        }
    }

    #[test]
    fn a_torch_lies_flat_as_itself_and_a_lantern_stands_and_neither_burns() {
        let torch = ItemKind::OffHand {
            kind: OffHandKind::Torch,
            armour: 0,
        };
        for (kind, model) in [
            (torch, Model::HandTorch),
            (ItemKind::Lantern, Model::Lantern),
        ] {
            let thing = item(7, Rarity::Common, kind);
            assert_eq!(ground_model(&thing), model);
            let look = ground_item_look(&thing, Vec2::new(4.5, 2.5), 1.0);
            let part = look.parts[0].unwrap();
            assert_eq!(part.model, model);
            // Out on the floor: only the glint glows, and nothing lights.
            assert!(look.parts().all(|p| !p.glow || p.model == Model::Glint));
            assert!(look.parts().all(|p| !matches!(p.model, Model::Fire(_))));
            assert!(look.light.is_none());
            let length = part.transform.transform_vector3(Vec3::Y);
            if model == Model::HandTorch {
                // Its length (+Y) along the floor, like a weapon's.
                assert!(length.y.abs() < 1e-4 * length.length());
            } else {
                // Upright.
                assert!(length.normalize().y > 0.999);
            }
        }
    }

    #[test]
    fn the_same_item_lies_the_same_way_and_others_vary() {
        let pos = Vec2::new(2.5, 9.5);
        let ring = item(17, Rarity::Rare, ItemKind::Ring);
        assert_eq!(
            ground_item_look(&ring, pos, 3.0),
            ground_item_look(&ring.clone(), pos, 3.0)
        );
        let (mut a, mut b) = (Scene::new(), Scene::new());
        draw_ground_item(&mut a, &no_models(), &ring, pos, 3.0);
        draw_ground_item(&mut b, &no_models(), &ring, pos, 3.0);
        assert_eq!(a.instances(), b.instances());
        // It lies still; only its glint and gem move with time.
        let still = |t| ground_item_look(&ring, pos, t).parts[0];
        assert_eq!(still(0.0), still(5.0));
        // Other items of the same kind lie turned other ways.
        let turns: Vec<Mat4> = (1..=8)
            .map(|id| {
                let other = item(id, Rarity::Rare, ItemKind::Ring);
                ground_item_look(&other, pos, 0.0).parts[0]
                    .unwrap()
                    .transform
            })
            .collect();
        for (i, t) in turns.iter().enumerate() {
            for u in &turns[i + 1..] {
                assert!(!t.abs_diff_eq(*u, 1e-3));
            }
        }
    }

    #[test]
    fn rarer_items_glow_more() {
        let pos = Vec2::new(1.5, 1.5);
        for kind in [
            ItemKind::Ring,
            ItemKind::Amulet,
            ItemKind::Armour {
                slot: Slot::Head,
                armour: 3,
            },
        ] {
            for time in [0.0, 0.7, 2.2] {
                // Brightness to the eye.
                let luma = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
                let mut last_glint = 0.0;
                let mut last_accent = 0.0;
                for rarity in Rarity::ALL {
                    let look = ground_item_look(&item(5, rarity, kind), pos, time);
                    let glint = look.parts().find(|p| p.model == Model::Glint).unwrap();
                    let size = glint.transform.transform_vector3(Vec3::Y).length();
                    let strength = luma(glint.tint) * size;
                    assert!(strength > last_glint, "{rarity:?} {kind:?} at {time}");
                    last_glint = strength;
                    if let Some(gem) = look.parts().find(|p| p.glow && p.model != Model::Glint) {
                        assert!(luma(gem.tint) > last_accent, "{rarity:?} {kind:?}");
                        last_accent = luma(gem.tint);
                    }
                    // Only the top two tiers light the floor.
                    let lit = matches!(rarity, Rarity::Epic | Rarity::Legendary);
                    assert_eq!(look.light.is_some(), lit, "{rarity:?}");
                }
            }
        }
        // Common items still show in the dark, without colour or pulse.
        let plain = item(9, Rarity::Common, ItemKind::Ring);
        let glint = |t| {
            ground_item_look(&plain, pos, t)
                .parts()
                .find(|p| p.model == Model::Glint)
                .unwrap()
                .tint
        };
        assert!(glint(0.0).min_element() > 0.03);
        assert_eq!(glint(0.0), glint(1.1));
        // The legendary's light stays small and faint.
        let best = ground_item_look(&item(9, Rarity::Legendary, ItemKind::Ring), pos, 0.0);
        let (_, colour, radius) = best.light.unwrap();
        assert!(radius < 2.0 && colour.max_element() < 0.5);
    }

    #[test]
    fn a_relic_is_told_from_a_legendary_on_the_floor_and_in_the_hand() {
        let mut ids = crate::items::ItemIds::starting_at(5);
        let mut rng = crate::rng::Rng::new(5);
        let class = crate::items::Class::Rogue;
        let relic = crate::loot::relic(Relic::OpenVein, class, 5, &mut rng, &mut ids);
        let mut plain = relic.clone();
        plain.name = "Dirk".to_string();
        let luma = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
        for time in [0.0, 0.7, 2.2] {
            let look = |item| {
                let look = ground_item_look(item, Vec2::new(1.5, 1.5), time);
                let glint = look.parts().find(|p| p.model == Model::Glint).unwrap();
                let size = glint.transform.transform_vector3(Vec3::Y).length();
                let (_, light, radius) = look.light.unwrap();
                assert!(radius < 2.0 && light.max_element() < 0.65);
                (luma(glint.tint) * size, luma(light), glint.tint.normalize())
            };
            let (a, b) = (look(&relic), look(&plain));
            assert!(a.0 > b.0 && a.1 > b.1, "{time}: {a:?}, {b:?}");
            assert!(a.0 < 1.6 * b.0, "{time}: a touch more: {a:?}, {b:?}");
            assert!(a.2.dot(b.2) < 0.95, "of its own colour");
        }
        // Its own light first, and then its enchant's.
        let (own, other) = (Charm::of(&relic), Charm::of(&plain));
        assert_eq!(own.lights()[1..], *other.lights());
        assert_eq!(own.lights()[0], pure(RELIC));
        assert!(
            Enchant::ALL
                .iter()
                .all(|&e| enchant_light(e) != pure(RELIC))
        );
    }

    #[test]
    fn an_item_on_the_floor_takes_a_few_draws() {
        for (i, kind) in every_kind().into_iter().enumerate() {
            for rarity in Rarity::ALL {
                let mut scene = Scene::new();
                let thing = item(i as u32 + 1, rarity, kind);
                draw_ground_item(&mut scene, &no_models(), &thing, Vec2::new(3.5, 3.5), 2.0);
                assert!((2..=3).contains(&scene.len()), "{kind:?}");
                assert!(scene.light_count() <= 1);
                // The item itself is lit like everything else; only its
                // glint and gem glow.
                assert!(!scene.instances()[0].glow);
                assert!(scene.instances()[1..].iter().all(|i| i.glow));
            }
        }
    }

    #[test]
    fn a_waystone_s_rune_glows_a_portal_s_green_whatever_its_rarity() {
        let stone = |rarity| item(4, rarity, ItemKind::Consumable(Consumable::Waystone));
        for time in [0.0, 0.9, 3.4] {
            let looks = Rarity::ALL.map(|r| ground_item_look(&stone(r), Vec2::ZERO, time));
            for look in &looks {
                assert_eq!(look.parts[0].unwrap().model, Model::Waystone);
                let rune = look.parts[1].expect("a rune");
                assert!(rune.glow && rune.model == Model::WaystoneRune);
                // The same at every rarity: its colour is its own.
                assert_eq!(rune.tint, looks[0].parts[1].unwrap().tint);
                let grey = rune.tint;
                assert!(grey.x == grey.y && grey.y == grey.z && grey.x > 0.5);
            }
        }
        // It breathes.
        let tint = |t| {
            ground_item_look(&stone(Rarity::Common), Vec2::ZERO, t).parts[1]
                .unwrap()
                .tint
        };
        assert_ne!(tint(0.0), tint(1.0));
        // And its own colour is the portal's: most green, then blue, least
        // red, as the veil is.
        let light = crate::town_art::PORTAL_LIGHT;
        for v in models::build(Model::WaystoneRune).vertices {
            let [r, g, b] = v.tint;
            assert!(g > b && b > r, "{:?}", v.tint);
            assert!(light.y > light.z && light.z > light.x);
        }
    }

    #[test]
    fn jewellery_and_the_focus_carry_their_rarity_on_them() {
        for kind in [
            ItemKind::Amulet,
            ItemKind::Ring,
            ItemKind::Trinket,
            ItemKind::OffHand {
                kind: OffHandKind::Focus,
                armour: 0,
            },
        ] {
            let look = ground_item_look(&item(3, Rarity::Epic, kind), Vec2::ZERO, 0.0);
            let accent = look.parts[1].expect("a gem or eyes");
            assert!(accent.glow);
            // Epic purple: more blue than green.
            assert!(accent.tint.z > accent.tint.y, "{kind:?}");
        }
    }

    /// Where `p` in view space falls in a picture of `aspect`, from -1 to 1
    /// across and up, through the game's camera.
    fn on_screen(p: Vec3, aspect: f32) -> Vec2 {
        let tan = (engine::Camera::default().fov_y / 2.0).tan();
        Vec2::new(p.x / (-p.z * tan * aspect), p.y / (-p.z * tan))
    }

    /// Every vertex of `model` placed by `pose`, in view space.
    fn posed(model: Model, pose: Mat4) -> Vec<Vec3> {
        models::build(model)
            .vertices
            .iter()
            .map(|v| at(pose, Vec3::from(v.position)))
            .collect()
    }

    /// The held torch and the tongues of its flame in view space, at
    /// `time`.
    fn held_torch(time: f32, moving: bool) -> Vec<Vec3> {
        let torch = torch_pose(time, moving);
        let mut points = posed(Model::HandTorch, torch);
        let tongue = |pose| {
            // The picture is black to a quarter of the way in from either
            // side of its card and a tenth down from its top.
            let seen = Mat4::from_scale(Vec3::new(0.5, 0.9, 1.0));
            posed(Model::Fire(models::Blaze::Tongue(0)), pose * seen)
        };
        for (card, pose, _) in held_flame(torch, time, moving).cards(time, Vec3::ZERO) {
            if matches!(card, models::Blaze::Tongue(_)) {
                points.extend(tongue(pose));
            }
        }
        points
    }

    #[test]
    fn the_held_torch_burns_low_on_the_left_clear_of_the_middle_and_the_weapon() {
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
            for moving in [false, true] {
                for i in 0..40 {
                    let time = i as f32 * 0.137;
                    let points = held_torch(time, moving);
                    // In front of the eye, well clear of the near plane.
                    assert!(points.iter().all(|p| p.z < -0.3), "at {time}");
                    let screen: Vec<Vec2> = points.iter().map(|&p| on_screen(p, aspect)).collect();
                    // All of it on the left, out of the middle of the view.
                    let right = screen.iter().map(|s| s.x).fold(f32::MIN, f32::max);
                    assert!(right < -0.25, "reaches {right} across at {aspect}");
                    // Its head and flame in view, low: the flame's tip
                    // not much above the middle's height, the grip below
                    // the bottom of the picture.
                    let flame = on_screen(
                        at(torch_pose(time, moving), models::HAND_TORCH_FLAME_BASE),
                        aspect,
                    );
                    assert!(
                        flame.x > -0.95 && flame.y > -0.9 && flame.y < 0.0,
                        "{flame}"
                    );
                    let top = screen.iter().map(|s| s.y).fold(f32::MIN, f32::max);
                    assert!(top < 0.35, "the flame rises to {top}");
                    let grip = on_screen(at(torch_pose(time, moving), Vec3::ZERO), aspect);
                    assert!(grip.y < -1.0, "the hand shows at {grip}");
                }
                // Every one-handed weapon at rest is wholly to its right.
                let left = held_torch(0.0, moving)
                    .iter()
                    .map(|&p| on_screen(p, aspect).x)
                    .fold(f32::MIN, f32::max);
                for kind in WeaponKind::ALL.into_iter().filter(|k| !k.two_handed()) {
                    let fighter = Fighter {
                        weapon: crate::combat::Weapon::of(kind, 5.0),
                        ..Fighter::default()
                    };
                    let pose = view_pose(kind.def().view, &fighter, 0.0, moving);
                    let nearest = posed(held_model(kind), pose)
                        .iter()
                        .map(|&p| on_screen(p, aspect).x)
                        .fold(f32::MAX, f32::min);
                    assert!(
                        nearest > left + 0.2,
                        "{kind:?} at {nearest}, torch to {left}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_held_flame_stands_upright_on_the_torch_s_head_and_flickers() {
        for moving in [false, true] {
            let torch = torch_pose(0.4, moving);
            let flame = held_flame(torch, 0.4, moving);
            // Its foot on the head, however the torch leans.
            assert!((flame.foot - at(torch, models::HAND_TORCH_FLAME_BASE)).length() < 1e-5);
            // It rises, leaning back towards the eye on the move.
            assert!(flame.up.y > 0.95, "{}", flame.up);
            assert_eq!(flame.up.z > 0.05, moving, "{}", flame.up);
        }
        // It stirs with time.
        let up = |t| held_flame(torch_pose(t, false), t, false).up;
        assert!(up(0.0).distance(up(0.3)) > 1e-3);
    }

    #[test]
    fn the_held_flame_constant_is_where_the_flame_burns() {
        // At rest (no sway at time 0), the heart of the flame as built.
        let torch = torch_pose(0.0, false);
        let heart =
            at(torch, models::HAND_TORCH_FLAME_BASE) + Vec3::Y * FLAME_HEART * HELD_FLAME_SIZE;
        // Right, ahead and below, as a carried light is held.
        let hold = Vec3::new(heart.x, -heart.z, -heart.y);
        assert!(
            (hold - HELD_TORCH_FLAME).length() < 1e-3,
            "the flame burns at {hold}"
        );
        // To the left, ahead and below the eyes.
        assert!(hold.x < 0.0 && hold.y > 0.0 && hold.z > 0.0);
    }

    #[test]
    fn a_held_weapon_is_made_as_its_rarity_is_and_the_best_glow() {
        let models = no_models();
        let fighter = Combat::default().fighter;
        let held = |rarity: Rarity, time: f32| {
            let mut scene = Scene::new();
            draw_held(
                &mut scene,
                &models,
                &fighter,
                Some((Form::Sword, rarity)),
                &Charm::NONE,
                time,
                false,
            );
            scene.instances().to_vec()
        };
        // Below epic there is the sword and nothing more; an epic and a
        // legendary one have a stone, and a legendary one inlay as well,
        // drawn glowing where the sword is.
        for rarity in Rarity::ALL {
            let drawn = held(rarity, 0.0);
            let glows = Model::INLAID.contains(&rarity);
            assert_eq!(drawn.len(), 1 + usize::from(glows), "{rarity:?}");
            assert!(drawn.iter().all(|i| i.held));
            assert!(!drawn[0].glow);
            if let Some(glow) = drawn.get(1) {
                assert!(glow.glow && !glow.fire);
                assert_eq!(glow.transform, drawn[0].transform);
                // In its rarity's colour, and never a lamp.
                let colour = linear(rarity_color(rarity));
                let (a, b) = (glow.tint.normalize(), colour.normalize());
                assert!(a.dot(b) > 0.999, "{rarity:?}: {a} is not {b}");
                assert!(glow.tint.max_element() < 1.4, "{rarity:?}: {}", glow.tint);
            }
        }
        // Each rarity is a model of its own, and so is what glows on it.
        let made: Vec<Model> = Rarity::ALL.map(|r| Model::Arm(Form::Sword, r)).to_vec();
        for (i, a) in made.iter().enumerate() {
            assert!(made[..i].iter().all(|b| a.index() != b.index()));
            assert_ne!(models::build(*a), models::build(made[(i + 1) % made.len()]));
        }
        // A legendary one's breathes; an epic one's is steady or nearly.
        let swing = |rarity: Rarity| {
            let lit = |t: f32| held_inlay(rarity, t).length();
            let seen = (0..40).map(|i| lit(i as f32 * 0.25));
            let (lo, hi) = seen.fold((f32::MAX, 0.0f32), |(lo, hi), v| (lo.min(v), hi.max(v)));
            (hi - lo) / hi
        };
        assert!(swing(Rarity::Legendary) > swing(Rarity::Epic));
        assert!(swing(Rarity::Legendary) < 0.6);
        // The hurt reddens what glows as it reddens the weapon.
        let mut hurt = fighter.clone();
        hurt.hurt = HURT_TIME;
        let mut scene = Scene::new();
        let arm = Some((Form::Sword, Rarity::Legendary));
        draw_held(&mut scene, &models, &hurt, arm, &Charm::NONE, 0.0, false);
        let calm = held(Rarity::Legendary, 0.0);
        assert!(scene.instances()[1].tint.y < calm[1].tint.y);
    }

    /// A sword carrying `enchants`.
    fn charmed(enchants: &[Enchant]) -> Item {
        let weapon = ItemKind::Weapon {
            kind: WeaponKind::Sword,
            min_damage: 1,
            max_damage: 2,
        };
        Item {
            enchants: enchants
                .iter()
                .map(|&kind| crate::enchants::Enchantment { kind, power: 10 })
                .collect(),
            ..item(1, Rarity::Legendary, weapon)
        }
    }

    #[test]
    fn an_enchanted_weapon_shimmers_in_the_hand_and_a_plain_one_does_not() {
        let arm = Model::Arm(Form::Sword, Rarity::Legendary);
        let plain = Charm::of(&charmed(&[]));
        assert_eq!(plain, Charm::NONE);
        for i in 0..200 {
            assert_eq!(held_shimmers(&plain, arm, 0.0, i as f32 * 0.1), [None; 3]);
        }
        let kinds = [Enchant::Leeching, Enchant::Brittle, Enchant::Plunder];
        let (lo, hi) = models::bounds(arm);
        let mut waits = Vec::new();
        for n in 1..=kinds.len() {
            let charm = Charm::of(&charmed(&kinds[..n]));
            let lights: Vec<Vec3> = kinds[..n].iter().map(|&e| enchant_light(e)).collect();
            assert_eq!(charm.lights(), &lights[..]);
            // A minute of it, a frame at a time.
            let (mut glints, mut seen, mut was, mut starts) = (0, vec![false; n], false, 0);
            let frames = 3600;
            for i in 0..frames {
                let [wash, glint, gather] = held_shimmers(&charm, arm, 0.0, i as f32 / 60.0);
                assert_eq!(gather, None);
                // The wash is always there, over the whole weapon, and
                // faint: a tint, never a coat of paint.
                let wash = wash.unwrap();
                assert_eq!(wash.band, Vec4::ZERO);
                let strong = wash.tint.max_element();
                assert!(strong > 0.01 && strong < 0.06, "{n}: wash {strong}");
                if let Some(glint) = glint {
                    glints += 1;
                    starts += usize::from(!was);
                    // In the colour of one of its enchants, and no lamp.
                    let which = lights
                        .iter()
                        .position(|l| (glint.tint - *l * CHARM_GLINT).length() < 1e-5)
                        .expect("a glint in no enchant's colour");
                    seen[which] = true;
                    assert!(glint.tint.max_element() <= 0.5);
                    // Across the blade's length and nothing else.
                    assert_eq!((glint.band.x, glint.band.z), (0.0, 0.0));
                    assert!(glint.band.y > 0.0);
                }
                was = glint.is_some();
            }
            // It runs now and then: most of the time there is none.
            let share = glints as f32 / frames as f32;
            assert!(share > 0.15 && share < 0.33, "{n}: {share}");
            // Every enchant has its turn.
            assert!(seen.iter().all(|&s| s), "{n}: {seen:?}");
            waits.push(60.0 / starts as f32);
        }
        // The more it carries, the less the wait from one glint to the next.
        assert!(waits.windows(2).all(|w| w[1] < w[0]), "{waits:?}");
        // A glint comes on from off the foot and goes off past the tip, at
        // nothing: no fragment of the weapon is lit as it comes or goes.
        let charm = Charm::of(&charmed(&kinds[..1]));
        let away = |time: f32, y: f32| {
            let band = held_shimmers(&charm, arm, 0.0, time)[1].unwrap().band;
            band.dot(Vec4::new(0.0, y, 0.0, 1.0))
        };
        assert!(away(0.0, lo.y) > 2.4);
        assert!(away(CHARM_GLINT_TIME - 1e-3, hi.y) < -2.4);
        // Half way through it lies on the middle of the blade.
        assert!(away(CHARM_GLINT_TIME / 2.0, (lo.y + hi.y) / 2.0).abs() < 0.05);
    }

    #[test]
    fn a_shimmer_is_drawn_on_the_weapon_itself_and_reddens_with_it() {
        let models = no_models();
        let fighter = Combat::default().fighter;
        let held = Some((Form::Sword, Rarity::Rare));
        let charm = Charm::of(&charmed(&[Enchant::Siphoning]));
        let drawn = |fighter: &Fighter, charm: &Charm, time: f32| {
            let mut scene = Scene::new();
            draw_held(&mut scene, &models, fighter, held, charm, time, false);
            scene.instances().to_vec()
        };
        // Plain, it is the sword and no more; charmed, the wash as well,
        // and the glint while it runs.
        assert_eq!(drawn(&fighter, &Charm::NONE, 0.3).len(), 1);
        let at_rest = drawn(&fighter, &charm, CHARM_GLINT_TIME + 0.5);
        let glinting = drawn(&fighter, &charm, CHARM_GLINT_TIME / 2.0);
        assert_eq!((at_rest.len(), glinting.len()), (2, 3));
        for laid in &glinting[1..] {
            assert!(laid.shimmer && laid.glow && laid.held && !laid.fire);
            assert_eq!(
                (laid.mesh, laid.transform),
                (glinting[0].mesh, glinting[0].transform)
            );
            // Frost, as runes are.
            assert!(laid.tint.z > laid.tint.x && laid.tint.z > laid.tint.y);
        }
        // The hurt reddens it as it reddens the weapon.
        let mut hurt = fighter.clone();
        hurt.hurt = HURT_TIME;
        let reddened = drawn(&hurt, &charm, CHARM_GLINT_TIME / 2.0);
        assert!(reddened[2].tint.z < glinting[2].tint.z);
        // The dead hold nothing that shimmers.
        let mut dead = fighter.clone();
        dead.health = 0.0;
        assert!(drawn(&dead, &charm, 0.3).is_empty());
    }

    #[test]
    fn a_spell_gathers_at_the_head_of_a_staff_as_it_is_cast() {
        use crate::combat::{Swing, Weapon};
        let caster = |kind: WeaponKind, swing: Swing| Fighter {
            weapon: Weapon::of(kind, 5.0),
            swing,
            ..Fighter::default()
        };
        for kind in [WeaponKind::Staff, WeaponKind::Wand] {
            let windup = Weapon::of(kind, 5.0).windup;
            let at = |share: f32| gathered(&caster(kind, Swing::WindingUp { t: windup * share }));
            // Nothing at rest, more and more through the windup, and gone
            // with the bolt.
            assert_eq!(gathered(&caster(kind, Swing::Ready)), 0.0);
            assert!(at(0.3) > 0.0 && at(0.3) < at(0.6) && at(0.6) < at(0.95));
            assert!(at(0.95) <= 1.0);
            assert_eq!(gathered(&caster(kind, Swing::Recovering { t: 0.0 })), 0.0);
            assert_eq!(gathered(&caster(kind, Swing::Recovering { t: 0.1 })), 0.0);
        }
        // Steel gathers nothing, however it is swung.
        let sword = caster(WeaponKind::Sword, Swing::WindingUp { t: 0.1 });
        assert_eq!(gathered(&sword), 0.0);
        // What gathers lies at the head, in a bolt's colour, the grip dark.
        let arm = Model::Arm(Form::plain(WeaponKind::Staff), Rarity::Common);
        let [wash, glint, gather] = held_shimmers(&Charm::NONE, arm, 0.5, 0.0);
        assert_eq!((wash, glint), (None, None));
        let gather = gather.unwrap();
        assert!(gather.tint.z > gather.tint.x);
        let (lo, hi) = models::bounds(arm);
        let away = |y: f32| gather.band.dot(Vec4::new(0.0, y, 0.0, 1.0)).abs();
        assert!(away(hi.y) < 1.0, "{}", away(hi.y));
        assert!(away(lo.y) > 2.5);
        assert!(away((lo.y + hi.y) / 2.0) > 2.5);
    }

    #[test]
    fn an_item_s_model_is_its_rarity_s_where_it_is_made_by_rarity() {
        let weapon = ItemKind::Weapon {
            kind: WeaponKind::Sword,
            min_damage: 1,
            max_damage: 2,
        };
        for rarity in Rarity::ALL {
            let sword = item(1, rarity, weapon);
            assert_eq!(ground_model(&sword), Model::Arm(Form::Sword, rarity));
            // A ring is one thing, whatever its rarity.
            let ring = ground_model(&item(2, rarity, ItemKind::Ring));
            assert_eq!(ring.rarity(), Rarity::Common);
            assert_eq!(ring, ground_model(&item(3, Rarity::Common, ItemKind::Ring)));
        }
        // Armour and shields are made by their rarity, as weapons are.
        for kind in every_kind() {
            let (plain, fine) = (
                ground_model(&item(4, Rarity::Common, kind)),
                ground_model(&item(5, Rarity::Legendary, kind)),
            );
            let graded = matches!(
                kind,
                ItemKind::Weapon { .. }
                    | ItemKind::Armour { .. }
                    | ItemKind::OffHand {
                        kind: OffHandKind::Shield,
                        ..
                    }
            );
            assert_eq!(plain != fine, graded, "{kind:?}");
        }
    }

    #[test]
    fn the_torch_is_drawn_burning_only_when_held_and_not_by_the_dead() {
        let models = no_models();
        let combat = Combat::default();
        let count = |torch: bool, combat: &Combat| {
            let mut scene = Scene::new();
            draw(
                &mut scene,
                &models,
                combat,
                Vec3::Y * crate::player::EYE_HEIGHT,
                Some((Form::Sword, Rarity::Common)),
                &Charm::NONE,
                torch,
                &[],
                1.0,
                0.5,
                false,
                1.0,
            );
            let held: Vec<_> = scene
                .instances()
                .iter()
                .filter(|i| i.held)
                .copied()
                .collect();
            held
        };
        // A sword alone; a sword and a burning torch, its flame glowing.
        let without = count(false, &combat);
        assert_eq!(without.len(), 1);
        let with = count(true, &combat);
        assert_eq!(with.iter().filter(|i| !i.glow).count(), 2);
        assert!(with.iter().filter(|i| i.fire).count() >= 6);
        assert!(with.iter().all(|i| i.fire == i.glow));
        // Nothing lights: the carried light is the world's to throw.
        let mut scene = Scene::new();
        draw_held_torch(&mut scene, &models, &combat.fighter, 0.5, false, 1.0);
        assert_eq!(scene.light_count(), 0);
        // The flame fades with the light.
        let mut dark = Scene::new();
        draw_held_torch(&mut dark, &models, &combat.fighter, 0.5, false, 0.0);
        assert!(dark.instances()[1..].iter().all(|i| i.tint == Vec3::ZERO));
        // The dead hold nothing.
        let mut dead = Scene::new();
        let mut fighter = combat.fighter.clone();
        fighter.health = 0.0;
        draw_held_torch(&mut dead, &models, &fighter, 0.5, false, 1.0);
        assert!(dead.is_empty());
    }
}
