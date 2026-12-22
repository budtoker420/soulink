//! How the moving things are posed and drawn: enemies, chests, loot on the
//! floor and the player's held sword. Chests, loot and weapons are rigid
//! models, so their life comes from moving, tilting and tinting the whole
//! thing; creatures are jointed, and [`anim`] poses them.

use std::f32::consts::{PI, TAU};

use engine::{
    Color, Gpu, MeshId, Renderer, Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    anim::{self, HURT_TINT},
    combat::{
        Attack, Combat, EnemyKind, Fighter, GUARD_BREAK_TIME, HURT_TIME, Outcome, Shot, ShotKind,
        Stance, Stroke, Swing,
    },
    fire::{Flame, Seen},
    forms::Form,
    gear::Base,
    inventory_ui::rarity_color,
    items::{Consumable, Item, ItemId, ItemKind, OffHandKind, WeaponKind},
    models::{self, Model, part},
    skills::Skill,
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
/// How far from its middle a burst's rings set off, and how high: one at
/// the belly that stays up, and one that falls to the floor.
const BURST_RING_START: f32 = 0.25;
const BURST_RING_HIGH: f32 = 0.55;

/// What went off where a burst of light is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashKind {
    /// A bolt landing.
    Bolt,
    /// A Nova bursting round the mage: far bigger and brighter than a
    /// bolt's, longer to fade, with a ring of light flying out to the edge
    /// of the blast.
    Nova,
    /// Either end of a Blink: small and quick.
    Blink,
    /// A slain enemy of this kind bursting (see [`crate::bestiary::Burst`]):
    /// a sickly yellow-green, thrown out as a nova is, to the edge of what
    /// it hurts.
    Burst(EnemyKind),
    /// An enemy of this kind slamming the floor (see
    /// [`crate::combat::Slam`]): dust and grit thrown out along it, to the
    /// edge of what it hurts, with hardly a light.
    Slam(EnemyKind),
}

impl FlashKind {
    /// Seconds it lingers.
    pub fn life(self) -> f32 {
        match self {
            FlashKind::Bolt => FLASH_TIME,
            FlashKind::Nova => NOVA_FLASH_TIME,
            FlashKind::Blink => BLINK_FLASH_TIME,
            FlashKind::Burst(_) => BURST_FLASH_TIME,
            FlashKind::Slam(_) => SLAM_FLASH_TIME,
        }
    }

    /// Its light at its brightest, and how far that reaches.
    fn light(self) -> (Vec3, f32) {
        match self {
            FlashKind::Bolt => (BOLT_LIGHT * 2.0, BOLT_LIGHT_RADIUS * 1.3),
            FlashKind::Nova => (BOLT_LIGHT * 3.5, crate::combat::NOVA_RADIUS * 2.6),
            FlashKind::Blink => (BOLT_LIGHT * 1.2, 2.2),
            FlashKind::Burst(_) => (BURST_LIGHT, 3.0 * self.blast().unwrap_or(1.0)),
            FlashKind::Slam(_) => (SLAM_LIGHT, 2.0 * self.blast().unwrap_or(1.0)),
        }
    }

    /// How far from its middle what went off reaches, for one that throws
    /// a ring of light out to there.
    fn blast(self) -> Option<f32> {
        match self {
            FlashKind::Nova => Some(crate::combat::NOVA_RADIUS),
            FlashKind::Burst(kind) => kind.burst().map(|b| b.radius),
            FlashKind::Slam(kind) => kind.slam().map(|s| s.radius),
            FlashKind::Bolt | FlashKind::Blink => None,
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
/// burst throws out two such rings, one along the floor and one at the
/// height of its belly.
fn draw_flash(scene: &mut Scene, models: &ModelSet, flash: &Flash) {
    let x = (flash.age / flash.kind.life()).clamp(0.0, 1.0);
    let fade = 1.0 - x;
    if fade <= 0.0 {
        return;
    }
    let (color, radius) = flash.kind.light();
    let at = Vec3::new(flash.pos.x, SHOT_HEIGHT, flash.pos.y);
    scene.light(at, color * fade, radius);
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

/// How the player's view shows a weapon held: swung, drawn or cast. Each
/// kind of weapon names its own (see [`crate::weapons`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewPose {
    /// Swung through an arc (see [`melee_pose`]).
    Swung,
    /// Drawn and loosed like a bow (see [`bow_pose`]).
    Bow,
    /// A long caster, gripped low (see [`caster_pose`]).
    Staff,
    /// A short caster, held up at the side (see [`caster_pose`]).
    Wand,
}

/// A held weapon's transform in view space, posed as `view` says.
pub fn view_pose(view: ViewPose, fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    match view {
        ViewPose::Swung => melee_pose(fighter, time, moving),
        ViewPose::Bow => bow_pose(fighter, time, moving),
        ViewPose::Staff | ViewPose::Wand => caster_pose(view, fighter, time, moving),
    }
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
        let ids = Model::every()
            .iter()
            .map(|&m| upload(&models::build(m)))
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
        let townsfolk = models::TOWNSFOLK.map(|model| {
            models::build_townsfolk(model)
                .expect("every one of the townsfolk can be cut")
                .map(|mesh| upload(&mesh))
        });
        Self {
            ids,
            creatures,
            townsfolk,
        }
    }

    /// A model set whose ids draw nothing, for counting what is drawn.
    #[cfg(test)]
    pub fn empty() -> Self {
        Self {
            ids: vec![MeshId::INVALID; Model::every().len()],
            creatures: [[[MeshId::INVALID; part::COUNT]; 2]; EnemyKind::ALL.len()],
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

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A model standing at ground position `pos` (tile units), turned to `yaw`
/// (0 faces north, positive turns east), in world space.
pub fn standing(pos: Vec2, yaw: f32) -> Mat4 {
    // Models face -Z; a turn of -yaw about Y points that at (sin yaw, -cos yaw).
    Mat4::from_translation(Vec3::new(pos.x, 0.0, pos.y)) * Mat4::from_rotation_y(-yaw)
}

/// Where a held weapon is and how it is turned, in view space (camera at the
/// origin looking down -Z, +X right, +Y up): the grip's position, then turns
/// about Y (`yaw`), Z (`roll`, positive tips the blade left) and X (`pitch`,
/// positive tips it back towards the eye), applied in that order to a model
/// standing upright with its grip at the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grip {
    pub pos: Vec3,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
}

impl Grip {
    const fn new(x: f32, y: f32, z: f32, pitch: f32, roll: f32, yaw: f32) -> Self {
        Self {
            pos: Vec3::new(x, y, z),
            pitch,
            roll,
            yaw,
        }
    }

    /// `k` of the way from this grip to `other`.
    pub fn lerp(self, other: Grip, k: f32) -> Grip {
        let mix = |a: f32, b: f32| a + (b - a) * k;
        Grip {
            pos: self.pos.lerp(other.pos, k),
            pitch: mix(self.pitch, other.pitch),
            roll: mix(self.roll, other.roll),
            yaw: mix(self.yaw, other.yaw),
        }
    }

    pub fn matrix(self) -> Mat4 {
        Mat4::from_translation(self.pos)
            * Mat4::from_rotation_y(self.yaw)
            * Mat4::from_rotation_z(self.roll)
            * Mat4::from_rotation_x(self.pitch)
    }
}

/// At rest: low on the right, tip tilted forward and a little inward.
const REST: Grip = Grip::new(0.26, -0.27, -0.52, -0.55, 0.22, 0.0);

/// One cut: drawn back to `back`, then through to `end`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cut {
    back: Grip,
    end: Grip,
}

/// The chain's first step, and the cut of a plain swing: drawn back up and
/// to the right, down and across to the left.
const CUT: Cut = Cut {
    back: Grip::new(0.34, -0.08, -0.5, 0.25, -0.75, 0.0),
    end: Grip::new(-0.16, -0.34, -0.6, -1.35, 1.15, 0.5),
};
/// The chain's second step: a backhand, drawn back across to the left and
/// returned out to the right.
const BACKHAND: Cut = Cut {
    back: Grip::new(-0.14, -0.1, -0.48, 0.2, 0.95, -0.25),
    end: Grip::new(0.44, -0.3, -0.6, -1.3, -1.25, -0.5),
};
/// The chain's third step: raised high overhead and chopped straight down.
const CHOP: Cut = Cut {
    back: Grip::new(0.1, 0.04, -0.5, 0.55, 0.08, 0.0),
    end: Grip::new(0.04, -0.42, -0.62, -1.8, 0.1, 0.0),
};
/// The heavy: hauled back over the right shoulder while it charges, then
/// brought through big, right down and across to the left.
const HEAVY: Cut = Cut {
    back: Grip::new(0.38, 0.02, -0.46, 0.6, -1.0, 0.1),
    end: Grip::new(-0.26, -0.42, -0.62, -1.6, 1.35, 0.65),
};
/// The guard: raised across the body, the blade level and pointing left.
const GUARD: Grip = Grip::new(0.04, -0.12, -0.48, -0.15, 1.4, 0.1);
/// A broken guard: knocked down low to the right.
const BROKEN: Grip = Grip::new(0.32, -0.5, -0.42, -1.25, -0.45, 0.0);

/// Where the swing's three beats fall, as fractions of the whole: drawn back
/// by the first, through by the second, home again at the end.
const BACK_AT: f32 = 0.22;
const THROUGH_AT: f32 = 0.5;
/// Where the blow lands, as a fraction of the whole swing: mid-cut.
const LANDS_AT: f32 = 0.36;

/// The grip `p` of the way (0 to 1) through `cut`, starting from rest.
fn cut_grip(cut: &Cut, p: f32) -> Grip {
    let p = p.clamp(0.0, 1.0);
    if p < BACK_AT {
        REST.lerp(cut.back, smooth(p / BACK_AT))
    } else if p < THROUGH_AT {
        cut.back
            .lerp(cut.end, smooth((p - BACK_AT) / (THROUGH_AT - BACK_AT)))
    } else {
        cut.end
            .lerp(REST, smooth((p - THROUGH_AT) / (1.0 - THROUGH_AT)))
    }
}

/// The held sword's transform in view space for the plain cut. `swing` is
/// how far through a swing it is, 0 to 1, or `None` at rest; `time` and
/// `moving` drive the idle sway.
#[cfg(test)]
pub fn sword_pose(swing: Option<f32>, time: f32, moving: bool) -> Mat4 {
    // The sword model stands upright: grip at the origin, blade along +Y,
    // flats facing +-X.
    match swing {
        None => Grip {
            pos: REST.pos + sway(time, moving),
            ..REST
        }
        .matrix(),
        Some(p) => cut_grip(&CUT, p).matrix(),
    }
}

/// How far through the windup the attack is (0 to 1) and how far through
/// the recovery after it (0 to 1). Both 0 at rest.
fn attack_phases(fighter: &Fighter) -> (f32, f32) {
    let (windup, recover) = fighter.swing_times();
    match fighter.swing {
        Swing::Ready => (0.0, 0.0),
        Swing::WindingUp { t } => ((t / windup.max(1e-3)).clamp(0.0, 1.0), 0.0),
        Swing::Recovering { t } => (1.0, (t / recover.max(1e-3)).clamp(0.0, 1.0)),
    }
}

/// The cut a stroke makes.
fn cut_of(stroke: Stroke) -> &'static Cut {
    match stroke {
        Stroke::Light { step: 2 } => &BACKHAND,
        Stroke::Light { step: 3 } | Stroke::Finisher => &CHOP,
        Stroke::Heavy { .. } => &HEAVY,
        Stroke::Light { .. } => &CUT,
    }
}

/// A sharp rise and a quick fall over `age` seconds: 0, up to 1 after
/// `rise`, back towards 0 with time constant `fall`.
fn snap(age: f32, rise: f32, fall: f32) -> f32 {
    if age < rise {
        age / rise
    } else {
        (-(age - rise) / fall).exp()
    }
}

/// Where a swung weapon is held right now. A swing's beats are timed so the
/// cut crosses the middle of the view as the blow lands, whatever the
/// weapon's windup; a heavy has already drawn back while it charged, so its
/// windup is all cut. A charge holds the weapon back, deeper and shaking as
/// it fills. The guard eases the weapon across the body; a parry snaps it
/// out, a block jolts it back towards the eye, and a broken guard drops it
/// low for as long as the break lasts.
pub fn melee_grip(fighter: &Fighter, time: f32, moving: bool) -> Grip {
    let (windup, recover) = attack_phases(fighter);
    let at_rest = Grip {
        pos: REST.pos + sway(time, moving),
        ..REST
    };
    let mut grip = match (fighter.swing, fighter.charge()) {
        (Swing::Ready, Some(charge)) => {
            let into = fighter.held.unwrap_or(0.0) - crate::combat::CHARGE_START;
            let back = HEAVY.back;
            let tremble = 0.004 * charge * (time * 47.0).sin();
            let deeper = Grip {
                pos: back.pos + Vec3::new(0.03, 0.03 + tremble, 0.03) * charge,
                pitch: back.pitch + 0.15 * charge,
                ..back
            };
            at_rest.lerp(deeper, smooth(into / 0.12))
        }
        (Swing::Ready, None) => at_rest,
        // A skill moves the weapon its own way: Whirl round the whole view;
        // the rest move the body, the weapon carried with it (see
        // [`skill_overlay`]).
        (_, _) if fighter.acting == Some(Skill::Whirl) => whirl_grip(windup, recover),
        (_, _) if fighter.acting.is_some() => at_rest,
        (swing, _) => {
            let cut = cut_of(fighter.stroke);
            let heavy = matches!(fighter.stroke, Stroke::Heavy { .. });
            let p = match swing {
                Swing::WindingUp { .. } if heavy => BACK_AT + (LANDS_AT - BACK_AT) * windup,
                Swing::WindingUp { .. } => LANDS_AT * windup,
                _ => LANDS_AT + (1.0 - LANDS_AT) * recover,
            };
            cut_grip(cut, p)
        }
    };

    if fighter.guard_ease > 0.0 {
        grip = grip.lerp(GUARD, smooth(fighter.guard_ease));
    }
    match fighter.recoil {
        Some((Outcome::Parried, age)) => {
            let s = snap(age, 0.03, 0.05);
            grip.pos += Vec3::new(0.05, 0.06, -0.06) * s;
            grip.roll -= 0.55 * s;
            grip.pitch += 0.2 * s;
        }
        Some((Outcome::Blocked, age)) => {
            let s = snap(age, 0.02, 0.07);
            grip.pos += Vec3::new(0.0, -0.03, 0.07) * s;
            grip.pitch += 0.25 * s;
        }
        _ => {}
    }
    if let Stance::Broken { t } = fighter.stance {
        let age = GUARD_BREAK_TIME - t;
        let k = smooth(age / 0.06) * smooth(t / 0.12);
        grip = grip.lerp(BROKEN, k);
    }
    grip
}

/// Whirl: drawn far back out to the right, the blade lying level, swept
/// across the whole view to cross its middle as the blow lands, and on
/// round out to the left and away; then let drop out of sight below and
/// brought back up to rest. The camera stays where it is: the blade alone
/// goes round.
const WHIRL_BACK: Grip = Grip::new(0.36, -0.1, -0.36, -1.35, 0.0, -1.75);
const WHIRL_ACROSS: Grip = Grip::new(0.04, -0.2, -0.46, -1.57, 0.0, 0.0);
const WHIRL_ROUND: Grip = Grip::new(-0.38, -0.24, -0.34, -1.57, 0.0, 1.75);
const WHIRL_DOWN: Grip = Grip::new(-0.12, -0.62, -0.42, -2.5, 0.0, 0.6);
/// Where Whirl's beats fall: drawn back by this share of the windup; gone
/// round out to the left, and then dropped, by these shares of the
/// recovery.
const WHIRL_DRAWN: f32 = 0.55;
const WHIRL_GONE: f32 = 0.35;
const WHIRL_DROPPED: f32 = 0.55;

/// The grip `windup` (0 to 1) of the way through a whirl's windup, or
/// `recover` of the way through its recovery. Quickening into the middle
/// and slowing out of it, so it sweeps through rather than stopping there.
fn whirl_grip(windup: f32, recover: f32) -> Grip {
    if windup < 1.0 {
        if windup < WHIRL_DRAWN {
            REST.lerp(WHIRL_BACK, smooth(windup / WHIRL_DRAWN))
        } else {
            let x = (windup - WHIRL_DRAWN) / (1.0 - WHIRL_DRAWN);
            WHIRL_BACK.lerp(WHIRL_ACROSS, x * x)
        }
    } else if recover < WHIRL_GONE {
        let x = recover / WHIRL_GONE;
        WHIRL_ACROSS.lerp(WHIRL_ROUND, 1.0 - (1.0 - x) * (1.0 - x))
    } else if recover < WHIRL_DROPPED {
        let x = (recover - WHIRL_GONE) / (WHIRL_DROPPED - WHIRL_GONE);
        WHIRL_ROUND.lerp(WHIRL_DOWN, smooth(x))
    } else {
        let x = (recover - WHIRL_DROPPED) / (1.0 - WHIRL_DROPPED);
        WHIRL_DOWN.lerp(REST, smooth(x))
    }
}

/// How far through the skill under way the body is, 0 to 1 and back to
/// 0: the windup's share of it, then held, then let go over the rest of
/// the recovery. `hold` is the share of the recovery it is held for.
fn skill_ease(windup: f32, recover: f32, hold: f32) -> f32 {
    if windup < 1.0 {
        smooth(windup)
    } else if recover < hold {
        1.0
    } else {
        1.0 - smooth((recover - hold) / (1.0 - hold))
    }
}

/// `pose` turned by `turn` about its own grip and moved by `shift`, both in
/// view space.
fn about_grip(pose: Mat4, shift: Vec3, turn: Mat4) -> Mat4 {
    let grip = pose.transform_point3(Vec3::ZERO);
    Mat4::from_translation(grip + shift) * turn * Mat4::from_translation(-grip) * pose
}

/// What a skill that moves the body does to whatever is held, laid over
/// the weapon's own pose. War Cry throws it out wide and up as the chest
/// opens, top tipped outward, shaking with the bellow while it is held,
/// then brings it back; Blink dips it quickly as the body drops through
/// the air, and lets it come back up. Anything else leaves it as it is.
fn skill_overlay(fighter: &Fighter, pose: Mat4, time: f32) -> Mat4 {
    let (windup, recover) = attack_phases(fighter);
    match fighter.acting {
        Some(Skill::WarCry) => {
            let k = skill_ease(windup, recover, 0.3);
            let shake = 0.005 * k * (time * 41.0).sin();
            about_grip(
                pose,
                Vec3::new(0.12, 0.13 + shake, 0.03) * k,
                Mat4::from_rotation_z(-0.5 * k) * Mat4::from_rotation_x(0.3 * k),
            )
        }
        Some(Skill::Blink) => {
            // No windup: it drops at once and comes back over the recovery.
            let k = if recover < 0.3 {
                smooth(recover / 0.3)
            } else {
                1.0 - smooth((recover - 0.3) / 0.7)
            };
            about_grip(
                pose,
                Vec3::new(0.0, -0.08, 0.03) * k,
                Mat4::from_rotation_x(-0.25 * k),
            )
        }
        _ => pose,
    }
}

/// How far through its own attack the weapon is, as [`attack_phases`];
/// but a skill that moves the body leaves the weapon at rest in the hand.
fn weapon_phases(fighter: &Fighter) -> (f32, f32) {
    match fighter.acting {
        Some(Skill::WarCry | Skill::Blink) => (0.0, 0.0),
        _ => attack_phases(fighter),
    }
}

/// The idle sway of anything held, in view space. On the move it bobs
/// about as often as a sprinting player's feet land (see the footsteps in
/// [`crate::sound`]).
fn sway(time: f32, moving: bool) -> Vec3 {
    let rate = if moving { 8.5 } else { 1.6 };
    let size = if moving { 0.012 } else { 0.004 };
    Vec3::new(
        (time * rate * 0.5).sin() * size,
        (time * rate).sin().abs() * size,
        0.0,
    )
}

/// A swung weapon's transform in view space (see [`melee_grip`]).
pub fn melee_pose(fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    skill_overlay(fighter, melee_grip(fighter, time, moving).matrix(), time)
}

/// A bow's transform in view space: canted, raised and steadied as it is
/// drawn, kicking a little on release. A Volley is drawn canted far over,
/// for the fan of arrows; a Piercing Shot is drawn in tighter to the eye
/// and more upright, held longer and straining as it nears full draw, and
/// kicks harder as it goes.
pub fn bow_pose(fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let (windup, recover) = weapon_phases(fighter);
    let drawn = if recover > 0.0 {
        1.0 - smooth(recover)
    } else {
        smooth(windup)
    };
    // Held well out in front: a longbow is tall, and has to fit in view.
    let rest = Vec3::new(0.3, -0.2, -0.8);
    let piercing = fighter.acting == Some(Skill::PiercingShot);
    let (aimed, cant, punch) = match fighter.acting {
        Some(Skill::Volley) => (Vec3::new(0.19, -0.1, -0.72), -0.5, 1.0),
        Some(Skill::PiercingShot) => (Vec3::new(0.13, -0.1, -0.66), 0.3, 2.2),
        _ => (Vec3::new(0.19, -0.1, -0.72), 0.22, 1.0),
    };
    let kick = if recover > 0.0 && recover < 0.3 {
        Vec3::new(0.0, 0.008 * (punch - 1.0), -0.03 * punch) * (1.0 - recover / 0.3)
    } else {
        Vec3::ZERO
    };
    let strain = if piercing && recover == 0.0 {
        Vec3::new(0.0, 0.003 * (time * 61.0).sin(), 0.0) * drawn.powi(4)
    } else {
        Vec3::ZERO
    };
    let pos = rest.lerp(aimed, drawn) + kick + strain + sway(time, moving) * (1.0 - drawn);
    // Cant the top of the bow out to the right, less so when aiming.
    // Turned in across the view as well, so the limbs' curve and the string
    // show rather than a thin line, and nearly straight ahead when aiming.
    let pose = Mat4::from_translation(pos)
        * Mat4::from_rotation_z(-0.4 + cant * drawn)
        * Mat4::from_rotation_y(0.65 - 0.55 * drawn);
    skill_overlay(fighter, pose, time)
}

/// Where each arrow on the string sits on the bow (in the bow's own space)
/// while it is drawn: one for a plain shot or a Piercing Shot, drawn
/// further back for the latter; three for a Volley, fanned in the plane of
/// the bow about their nocks. None while the bow is not being drawn.
fn nocked_arrows(fighter: &Fighter) -> Vec<Mat4> {
    if fighter.weapon.attack != Attack::Ranged {
        return Vec::new();
    }
    let Swing::WindingUp { .. } = fighter.swing else {
        return Vec::new();
    };
    let reach = match fighter.acting {
        None | Some(Skill::Volley) => 0.15,
        Some(Skill::PiercingShot) => 0.2,
        Some(_) => return Vec::new(),
    };
    let (windup, _) = attack_phases(fighter);
    // The arrow is 0.46 long and centred; the string sits 0.086 behind the
    // grip. Start with the nock on the string and draw it back.
    let centre = Vec3::new(0.018, 0.0, -0.14 + reach * smooth(windup));
    let nocked = Mat4::from_translation(centre);
    if fighter.acting != Some(Skill::Volley) {
        return vec![nocked];
    }
    let nock = centre + Vec3::new(0.0, 0.0, 0.23);
    let spread = crate::combat::VOLLEY_SPREAD;
    [-spread, 0.0, spread]
        .into_iter()
        .map(|a| {
            Mat4::from_translation(nock)
                * Mat4::from_rotation_x(a)
                * Mat4::from_translation(-nock)
                * nocked
        })
        .collect()
}

/// A staff's or wand's transform in view space: held upright at the side,
/// thrust forward as the spell leaves. A Nova is raised high as it
/// gathers and brought down and out hard as it bursts, held there a
/// moment, then lowered back.
pub fn caster_pose(view: ViewPose, fighter: &Fighter, time: f32, moving: bool) -> Mat4 {
    let (windup, recover) = weapon_phases(fighter);
    let thrust = if recover > 0.0 {
        1.0 - smooth(recover)
    } else {
        smooth(windup)
    };
    let (rest, cast, rest_pitch, cast_pitch) = if view == ViewPose::Staff {
        // Long, gripped low: sits lower so its head is in view.
        (
            Vec3::new(0.27, -0.5, -0.6),
            Vec3::new(0.2, -0.42, -0.74),
            -0.22,
            -0.7,
        )
    } else {
        (
            Vec3::new(0.24, -0.24, -0.46),
            Vec3::new(0.17, -0.16, -0.58),
            -0.45,
            -1.15,
        )
    };
    let (pos, pitch) = if fighter.acting == Some(Skill::Nova) {
        nova_hold(
            (rest, rest_pitch),
            (cast, cast_pitch),
            windup,
            recover,
            time,
        )
    } else {
        (
            rest.lerp(cast, thrust),
            rest_pitch + (cast_pitch - rest_pitch) * thrust,
        )
    };
    let pose = Mat4::from_translation(pos + sway(time, moving))
        * Mat4::from_rotation_z(0.12)
        * Mat4::from_rotation_x(pitch);
    skill_overlay(fighter, pose, time)
}

/// When a Nova's staff is raised, as a share of the gathering, and how
/// long it is held down and out after it bursts, as a share of the
/// recovery.
const NOVA_RAISED: f32 = 0.75;
const NOVA_HELD: f32 = 0.25;

/// Where a caster is held through a Nova, and its pitch, from its own
/// `rest` and `cast` holds: raised high and tipped back as it gathers,
/// brought down and thrust out further than a cast as it bursts, held
/// there trembling a moment, then lowered back to rest.
fn nova_hold(
    rest: (Vec3, f32),
    cast: (Vec3, f32),
    windup: f32,
    recover: f32,
    time: f32,
) -> (Vec3, f32) {
    let raised = (rest.0 + Vec3::new(-0.05, 0.2, 0.06), rest.1 + 0.3);
    let slammed = (cast.0 + Vec3::new(0.0, -0.06, -0.03), cast.1 - 0.15);
    let mix = |a: (Vec3, f32), b: (Vec3, f32), k: f32| (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k);
    if windup < 1.0 {
        if windup < NOVA_RAISED {
            mix(rest, raised, smooth(windup / NOVA_RAISED))
        } else {
            let x = (windup - NOVA_RAISED) / (1.0 - NOVA_RAISED);
            mix(raised, slammed, x * x)
        }
    } else if recover < NOVA_HELD {
        let tremble = 0.004 * (1.0 - recover / NOVA_HELD) * (time * 53.0).sin();
        (slammed.0 + Vec3::new(0.0, tremble, 0.0), slammed.1)
    } else {
        mix(
            slammed,
            rest,
            smooth((recover - NOVA_HELD) / (1.0 - NOVA_HELD)),
        )
    }
}

/// A shot's transform in the world, `alpha` of the way through its last tick.
pub fn shot_pose(shot: &Shot, alpha: f32, time: f32) -> Mat4 {
    let p = shot.prev_pos.lerp(shot.pos, alpha.clamp(0.0, 1.0));
    let yaw = shot.dir.x.atan2(-shot.dir.y);
    let base =
        Mat4::from_translation(Vec3::new(p.x, SHOT_HEIGHT, p.y)) * Mat4::from_rotation_y(-yaw);
    match shot.kind {
        ShotKind::Arrow => base,
        // Bolts tumble about their line of flight.
        ShotKind::Bolt => base * Mat4::from_rotation_z(time * 9.0),
    }
}

/// Adds everything that moves to `scene`. `held` is the kind of weapon in
/// the player's hand, if any, and `torch` whether a torch burns in their
/// off hand; `flashes` are the bursts of light where bolts have just
/// landed and skills gone off. `brightness` (0 to 1) dims what glows in
/// the player's hands, for fades.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    combat: &Combat,
    held: Option<Form>,
    torch: bool,
    flashes: &[Flash],
    alpha: f32,
    time: f32,
    player_moving: bool,
    brightness: f32,
) {
    for (index, enemy) in combat.enemies.iter().enumerate() {
        let (transforms, tint) = anim::enemy_parts(enemy, alpha, time, index);
        let meshes = models.creature(enemy.kind, enemy.elite);
        for (&mesh, transform) in meshes.iter().zip(transforms) {
            scene.draw(mesh, transform, tint);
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
        }
    }
    for flash in flashes {
        draw_flash(scene, models, flash);
    }
    draw_held(scene, models, &combat.fighter, held, time, player_moving);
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
fn linear(c: Color) -> Vec3 {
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
/// both read from its name. A torch or a lantern on the floor is out: it
/// neither burns nor throws light.
pub fn ground_model(item: &Item) -> Model {
    if let Some(form) = Form::of_item(item) {
        return Model::Arm(form);
    }
    if let Some(base) = Base::of_item(item) {
        return Model::Gear(base);
    }
    match item.kind {
        ItemKind::Lantern => Model::Lantern,
        ItemKind::Consumable(c) => match c {
            Consumable::HealthPotion(_) => Model::HealthPotion,
            Consumable::ManaPotion(_) => Model::ManaPotion,
            Consumable::SightElixir => Model::SightElixir,
            Consumable::Waystone => Model::Waystone,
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

    let shine = item.rarity.def().shine;
    let colour = linear(rarity_color(item.rarity));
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

/// How far a weapon is turned about its own length in the hand at rest, in
/// radians, so that the flat of it shows: the wide side of an axe, the bend
/// of a crook. A bow is turned by its own pose, which a crossbow shares and
/// is turned back from, to point ahead.
fn shown_turn(kind: WeaponKind) -> f32 {
    match kind {
        WeaponKind::Bow => 0.0,
        WeaponKind::Crossbow => -0.4,
        WeaponKind::Sword => 0.55,
        _ => 0.95,
    }
}

/// How much of [`shown_turn`] is left to a weapon right now, 0 to 1: all of
/// it at rest, none once it is drawn back, so that a cut always leads with
/// the edge, and all of it again as it comes home.
fn at_ease(fighter: &Fighter) -> f32 {
    let (windup, recover) = weapon_phases(fighter);
    let swing = if recover > 0.0 {
        smooth((recover - 0.3) / 0.7)
    } else {
        1.0 - smooth(windup * LANDS_AT / BACK_AT)
    };
    let charge = match (fighter.swing, fighter.charge()) {
        (Swing::Ready, Some(_)) => {
            let into = fighter.held.unwrap_or(0.0) - crate::combat::CHARGE_START;
            1.0 - smooth(into / 0.12)
        }
        // A heavy has drawn back already as it charged.
        (Swing::WindingUp { .. }, _) if matches!(fighter.stroke, Stroke::Heavy { .. }) => 0.0,
        _ => 1.0,
    };
    swing.min(charge)
}

/// A weapon of `kind` turned about its length as it is held right now.
fn turned(kind: WeaponKind, fighter: &Fighter) -> Mat4 {
    Mat4::from_rotation_y(shown_turn(kind) * at_ease(fighter))
}

/// Adds the player's held weapon, unless they are dead or bare-handed.
pub fn draw_held(
    scene: &mut Scene,
    models: &ModelSet,
    fighter: &Fighter,
    held: Option<Form>,
    time: f32,
    player_moving: bool,
) {
    let Some(form) = held else { return };
    if fighter.is_dead() {
        return;
    }
    let tint = held_tint(fighter);
    let pose = view_pose(form.kind().def().view, fighter, time, player_moving);
    let turn = turned(form.kind(), fighter);
    scene.draw_held(models.id(Model::Arm(form)), pose * turn, tint);

    // The arrows on the string while the bow is being drawn.
    for nocked in nocked_arrows(fighter) {
        scene.draw_held(models.id(Model::Arrow), pose * nocked, tint);
    }
}

/// What anything in the player's hands is tinted with: reddened for a
/// moment when they are hurt.
fn held_tint(fighter: &Fighter) -> Vec3 {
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
    use crate::combat::{CHARGE_FULL, CHARGE_START, Swing};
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
    fn the_sword_rests_low_on_the_right_and_cuts_across() {
        let grip = |swing| at(sword_pose(swing, 0.0, false), Vec3::ZERO);
        let tip = |swing| at(sword_pose(swing, 0.0, false), Vec3::Y * 0.5);
        // At rest: in front of the camera, right of centre, below eye level,
        // tip above the grip and further forward.
        let (g, t) = (grip(None), tip(None));
        assert!(g.x > 0.1 && g.y < -0.1 && g.z < -0.3, "{g}");
        assert!(t.y > g.y && t.z < g.z, "tip {t} grip {g}");
        // Drawn back, the tip is up and to the right; at the end of the cut
        // it has crossed to the left and dropped.
        let back = tip(Some(0.22));
        let cut = tip(Some(0.5));
        assert!(back.x > 0.3 && back.y > 0.2, "{back}");
        assert!(cut.x < back.x - 0.5 && cut.y < back.y - 0.3, "{cut}");
        // And it comes home.
        assert!((tip(Some(1.0)) - t).length() < 1e-3);
        assert!((tip(Some(0.0)) - t).length() < 1e-3);
        // Always in front of the camera.
        for i in 0..=20 {
            let p = i as f32 / 20.0;
            assert!(grip(Some(p)).z < -0.2 && tip(Some(p)).z < -0.2);
        }
    }

    #[test]
    fn the_sword_follows_the_fighter_s_swing() {
        let mut f = Fighter::default();
        let rest = sword_pose(f.swing_progress(), 0.0, false);
        f.swing = Swing::Recovering { t: 0.0 };
        assert_ne!(sword_pose(f.swing_progress(), 0.0, false), rest);
    }

    /// The sword's grip and the tip of its blade, as `fighter` holds it.
    fn grip_and_tip(fighter: &Fighter) -> (Vec3, Vec3) {
        let m = melee_pose(fighter, 0.0, false);
        (at(m, Vec3::ZERO), at(m, Vec3::Y * 0.5))
    }

    /// A sword fighter `p` of the way (0 to 1) through a swing of `stroke`.
    fn mid_stroke(stroke: Stroke, p: f32) -> Fighter {
        let f = Fighter {
            stroke,
            ..Fighter::default()
        };
        let (windup, recover) = f.swing_times();
        let t = p * (windup + recover);
        Fighter {
            swing: if t < windup {
                Swing::WindingUp { t }
            } else {
                Swing::Recovering { t: t - windup }
            },
            ..f
        }
    }

    #[test]
    fn the_chain_s_three_steps_cut_three_different_ways() {
        let steps = [
            Stroke::Light { step: 1 },
            Stroke::Light { step: 2 },
            Stroke::Finisher,
        ];
        // Where the tip is drawn back to, and where it is as the blow lands.
        let back_and_landing = |s: Stroke| {
            let (windup, recover) = mid_stroke(s, 0.0).swing_times();
            let total = windup + recover;
            let drawn = grip_and_tip(&mid_stroke(s, windup * 0.6 / total)).1;
            let lands = grip_and_tip(&Fighter {
                stroke: s,
                swing: Swing::WindingUp { t: windup },
                ..Fighter::default()
            })
            .1;
            (drawn, lands)
        };
        let [(b1, l1), (b2, l2), (b3, l3)] = steps.map(back_and_landing);
        // The first cuts from right to left, the backhand from left to right.
        assert!(b1.x > l1.x + 0.2, "{b1} {l1}");
        assert!(b2.x < l2.x - 0.2, "{b2} {l2}");
        // The finisher comes from high overhead and chops down the middle.
        assert!(b3.y > b1.y && b3.y > b2.y, "{b3}");
        assert!(b3.y > l3.y + 0.2 && l3.x.abs() < 0.25, "{b3} {l3}");
        // Their poses differ at every point of the swing but its ends.
        for p in [0.15, 0.3, 0.45, 0.6] {
            let poses = steps.map(|s| melee_pose(&mid_stroke(s, p), 0.0, false));
            assert!(!poses[0].abs_diff_eq(poses[1], 0.05), "{p}");
            assert!(!poses[1].abs_diff_eq(poses[2], 0.05), "{p}");
            assert!(!poses[0].abs_diff_eq(poses[2], 0.05), "{p}");
        }
        // A third step without the stamina for the finisher still chops.
        let plain = melee_pose(&mid_stroke(Stroke::Light { step: 3 }, 0.3), 0.0, false);
        let fin = melee_pose(&mid_stroke(Stroke::Finisher, 0.3), 0.0, false);
        assert!(plain.abs_diff_eq(fin, 1e-4));
    }

    #[test]
    fn a_heavy_draws_back_and_holds_then_comes_through_big() {
        let rest = grip_and_tip(&Fighter::default());
        let charging = |charge: f32| Fighter {
            held: Some(CHARGE_START + 0.12 + charge * (CHARGE_FULL - CHARGE_START - 0.12)),
            ..Fighter::default()
        };
        let (g0, t0) = grip_and_tip(&charging(0.0));
        let (_, t1) = grip_and_tip(&charging(1.0));
        // Drawn back: up, to the right and pulled well back towards the eye.
        assert!(t0.y > rest.1.y + 0.05 && g0.x > rest.0.x, "{g0} {t0}");
        assert!(t0.z > rest.1.z + 0.3, "{t0} vs {}", rest.1);
        // Deeper as it fills.
        assert!(t1.z > t0.z && t1.y >= t0.y - 0.01, "{t0} {t1}");
        // Held: the same pose a moment later, bar a tremble.
        let later = Fighter {
            held: charging(0.5).held.map(|h| h + 0.05),
            ..Fighter::default()
        };
        assert!((grip_and_tip(&later).0 - grip_and_tip(&charging(0.5)).0).length() < 0.05);
        // Loosed, it starts where the charge held it and lands further
        // across than a light.
        let heavy = Stroke::Heavy { charge: 1.0 };
        let loosed = grip_and_tip(&Fighter {
            stroke: heavy,
            swing: Swing::WindingUp { t: 0.0 },
            ..Fighter::default()
        });
        assert!((loosed.1 - t0).length() < 0.15, "{loosed:?} vs {t0}");
        // Right through, it ends further across and lower than a light.
        let through = |s: Stroke| {
            let f = mid_stroke(s, 0.0);
            let (_, recover) = f.swing_times();
            let r = (THROUGH_AT - LANDS_AT) / (1.0 - LANDS_AT);
            grip_and_tip(&Fighter {
                swing: Swing::Recovering { t: r * recover },
                ..f
            })
            .1
        };
        let (big, light) = (through(heavy), through(Stroke::Light { step: 1 }));
        assert!(big.x < light.x && big.y < light.y, "{big} {light}");
    }

    #[test]
    fn the_guard_raises_the_weapon_across_the_body() {
        let rest = grip_and_tip(&Fighter::default());
        let up = Fighter {
            stance: crate::combat::Stance::Guarding { t: 0.5 },
            guard_ease: 1.0,
            ..Fighter::default()
        };
        let (g, t) = grip_and_tip(&up);
        // Level, pointing left across the middle, higher than at rest.
        assert!(t.x < g.x - 0.3, "{g} {t}");
        assert!((t.y - g.y).abs() < 0.1, "{g} {t}");
        assert!(g.y > rest.0.y + 0.1);
        // Half raised is between the two.
        let half = Fighter {
            guard_ease: 0.5,
            ..up.clone()
        };
        let (_, mid) = grip_and_tip(&half);
        assert!(mid.x < rest.1.x && mid.x > t.x);
        // A parry snaps it out sharply; a block jolts it back towards the eye.
        let parried = Fighter {
            recoil: Some((Outcome::Parried, 0.03)),
            ..up.clone()
        };
        let blocked = Fighter {
            recoil: Some((Outcome::Blocked, 0.02)),
            ..up.clone()
        };
        let (pg, _) = grip_and_tip(&parried);
        let (bg, _) = grip_and_tip(&blocked);
        assert!((pg - g).length() > 0.05, "{pg} {g}");
        assert!(pg.y > g.y);
        assert!(bg.z > g.z + 0.04, "{bg} {g}");
        // Both settle back into the guard.
        let settled = Fighter {
            recoil: Some((Outcome::Parried, 0.24)),
            ..up.clone()
        };
        assert!((grip_and_tip(&settled).0 - g).length() < 0.02);
    }

    #[test]
    fn a_broken_guard_drops_the_weapon_low_until_it_passes() {
        let rest = grip_and_tip(&Fighter::default());
        let broken = |left: f32| Fighter {
            stance: crate::combat::Stance::Broken { t: left },
            ..Fighter::default()
        };
        let (g, t) = grip_and_tip(&broken(GUARD_BREAK_TIME * 0.5));
        assert!(g.y < rest.0.y - 0.15 && t.y < rest.1.y - 0.2, "{g} {t}");
        // Back at rest as it ends.
        let (g, _) = grip_and_tip(&broken(0.001));
        assert!((g - rest.0).length() < 0.02);
    }

    #[test]
    fn every_held_pose_stays_in_front_of_the_eye() {
        let mut fighters = Vec::new();
        for stroke in [
            Stroke::Light { step: 1 },
            Stroke::Light { step: 2 },
            Stroke::Light { step: 3 },
            Stroke::Finisher,
            Stroke::Heavy { charge: 1.0 },
        ] {
            for i in 0..=20 {
                fighters.push(mid_stroke(stroke, i as f32 / 20.0));
            }
        }
        for i in 0..=10 {
            fighters.push(Fighter {
                held: Some(CHARGE_START + i as f32 * 0.06),
                ..Fighter::default()
            });
            fighters.push(Fighter {
                stance: crate::combat::Stance::Broken {
                    t: GUARD_BREAK_TIME * i as f32 / 10.0,
                },
                ..Fighter::default()
            });
            fighters.push(Fighter {
                guard_ease: i as f32 / 10.0,
                recoil: Some((Outcome::Parried, i as f32 * 0.02)),
                ..Fighter::default()
            });
        }
        for f in &fighters {
            let (g, t) = grip_and_tip(f);
            assert!(g.z < -0.15 && t.z < -0.1, "{g} {t} for {f:?}");
        }
    }

    fn fighter_with(kind: WeaponKind, swing: Swing) -> Fighter {
        Fighter {
            weapon: crate::combat::Weapon::of(kind, 5.0),
            swing,
            ..Fighter::default()
        }
    }

    #[test]
    fn a_weapon_shows_its_flat_at_rest_and_leads_with_its_edge() {
        for kind in WeaponKind::ALL {
            let w = crate::combat::Weapon::of(kind, 5.0);
            let turn = |swing| turned(kind, &fighter_with(kind, swing));
            // Where the edge points, in the hand: forward is -z.
            let edge = |swing| turn(swing).transform_vector3(Vec3::NEG_Z);
            let rest = edge(Swing::Ready);
            match kind {
                WeaponKind::Bow => assert_eq!(turn(Swing::Ready), Mat4::IDENTITY),
                WeaponKind::Crossbow => assert!(rest.x > 0.2, "{rest}"),
                _ => assert!(rest.x < -0.4, "{kind:?} {rest}"),
            }
            let lands = edge(Swing::WindingUp { t: w.windup });
            assert!((lands - Vec3::NEG_Z).length() < 1e-3, "{kind:?} {lands}");
            let home = edge(Swing::Recovering { t: w.recover });
            assert!((home - rest).length() < 1e-3, "{kind:?} {home}");
        }
        // No jump as a charge begins, or as it is let go.
        let held = |t| Fighter {
            held: Some(t),
            ..Fighter::default()
        };
        assert!((at_ease(&held(CHARGE_START + 1e-4)) - 1.0).abs() < 1e-3);
        assert!(at_ease(&held(CHARGE_START + 0.2)) < 1e-3);
        assert!(at_ease(&mid_stroke(Stroke::Heavy { charge: 1.0 }, 0.0)) < 1e-3);
    }

    #[test]
    fn a_melee_blow_lands_mid_cut_whatever_the_weapon() {
        for kind in [WeaponKind::Sword, WeaponKind::Mace, WeaponKind::Greataxe] {
            let w = crate::combat::Weapon::of(kind, 5.0);
            let tip = |swing| {
                at(
                    melee_pose(&fighter_with(kind, swing), 0.0, false),
                    Vec3::Y * 0.5,
                )
            };
            let rest = tip(Swing::Ready);
            let landing = tip(Swing::WindingUp { t: w.windup });
            let after = tip(Swing::Recovering { t: 0.0 });
            // As the blow lands the blade is crossing in front, left of rest.
            assert!(landing.x < rest.x - 0.15, "{kind:?}: {landing} vs {rest}");
            assert!((landing - after).length() < 1e-3);
            let done = tip(Swing::Recovering { t: w.recover });
            assert!((done - rest).length() < 1e-3);
        }
    }

    #[test]
    fn the_bow_comes_up_as_it_is_drawn_and_settles_after() {
        let bow = crate::combat::Weapon::of(WeaponKind::Bow, 5.0);
        let grip = |swing| {
            at(
                bow_pose(&fighter_with(WeaponKind::Bow, swing), 0.0, false),
                Vec3::ZERO,
            )
        };
        let rest = grip(Swing::Ready);
        let drawn = grip(Swing::WindingUp { t: bow.windup });
        assert!(drawn.y > rest.y && drawn.x < rest.x, "{drawn} vs {rest}");
        assert!(rest.z < -0.3 && drawn.z < -0.3);
        let settled = grip(Swing::Recovering { t: bow.recover });
        assert!((settled - rest).length() < 1e-3);
    }

    #[test]
    fn casters_thrust_forward_on_the_cast() {
        for kind in [WeaponKind::Staff, WeaponKind::Wand] {
            let w = crate::combat::Weapon::of(kind, 5.0);
            let grip = |swing| {
                at(
                    caster_pose(kind.def().view, &fighter_with(kind, swing), 0.0, false),
                    Vec3::ZERO,
                )
            };
            let tip = |swing| {
                at(
                    caster_pose(kind.def().view, &fighter_with(kind, swing), 0.0, false),
                    Vec3::Y * 0.3,
                )
            };
            let (rest, cast) = (grip(Swing::Ready), grip(Swing::WindingUp { t: w.windup }));
            assert!(cast.z < rest.z - 0.08, "{kind:?} did not thrust");
            // The head tips further forward too.
            assert!(
                tip(Swing::WindingUp { t: w.windup }).z - cast.z < tip(Swing::Ready).z - rest.z
            );
            let back = grip(Swing::Recovering { t: w.recover });
            assert!((back - rest).length() < 1e-3);
        }
    }

    /// A fighter holding `kind` (fists for `None`), `p` of the way (0 to 1)
    /// through `skill`, its windup then its recovery.
    fn mid_skill(skill: Skill, kind: Option<WeaponKind>, p: f32) -> Fighter {
        let f = Fighter {
            weapon: kind.map_or(crate::combat::FISTS, |k| crate::combat::Weapon::of(k, 5.0)),
            acting: Some(skill),
            ..Fighter::default()
        };
        let (windup, recover) = f.swing_times();
        let t = p.clamp(0.0, 1.0) * (windup + recover);
        Fighter {
            swing: if t < windup {
                Swing::WindingUp { t }
            } else {
                Swing::Recovering { t: t - windup }
            },
            ..f
        }
    }

    /// The same fighter at rest, or swinging its weapon in the ordinary way
    /// `p` of the way through.
    fn at_rest(f: &Fighter) -> Fighter {
        Fighter {
            acting: None,
            swing: Swing::Ready,
            ..f.clone()
        }
    }
    fn swinging(f: &Fighter, p: f32) -> Fighter {
        let plain = at_rest(f);
        let (windup, recover) = plain.swing_times();
        let t = p * (windup + recover);
        Fighter {
            swing: if t < windup {
                Swing::WindingUp { t }
            } else {
                Swing::Recovering { t: t - windup }
            },
            ..plain
        }
    }

    /// The held pose of `f` with `kind` in hand, as the view draws it.
    fn held_pose(kind: WeaponKind, f: &Fighter, time: f32) -> Mat4 {
        view_pose(kind.def().view, f, time, false)
    }

    /// Every skill with each weapon it can be used with.
    fn skills_in_hand() -> Vec<(Skill, WeaponKind)> {
        let mut all = Vec::new();
        for skill in Skill::ALL {
            for kind in WeaponKind::ALL {
                if skill
                    .def()
                    .needs
                    .met_by(&crate::combat::Weapon::of(kind, 5.0))
                {
                    all.push((skill, kind));
                }
            }
        }
        all
    }

    #[test]
    fn a_skill_shows_in_the_hand_and_not_as_a_swing() {
        let all = skills_in_hand();
        // Every skill can be pictured with every kind of weapon it takes.
        for skill in Skill::ALL {
            assert!(all.iter().any(|&(s, _)| s == skill), "{skill:?}");
        }
        for (skill, kind) in all {
            let rest = held_pose(kind, &at_rest(&mid_skill(skill, Some(kind), 0.0)), 0.0);
            let mut moved = false;
            for i in 0..=40 {
                let p = i as f32 / 40.0;
                let f = mid_skill(skill, Some(kind), p);
                let pose = held_pose(kind, &f, 0.0);
                // Finite all through, and never inside the eye.
                assert!(pose.is_finite(), "{skill:?} {kind:?} at {p}");
                let grip = at(pose, Vec3::ZERO);
                let tip = at(pose, Vec3::Y * 0.5);
                assert!(
                    grip.z < -0.15 && tip.z < -0.1,
                    "{skill:?} {kind:?} at {p}: {grip} {tip}"
                );
                moved |= !pose.abs_diff_eq(rest, 0.05);
                // Not an ordinary swing at the same point: a skill that
                // moves the body leaves the weapon's own swing alone, and
                // the weapon's own skills move it their own way.
                if (0.3..=0.6).contains(&p) {
                    let plain = held_pose(kind, &swinging(&f, p), 0.0);
                    assert!(!pose.abs_diff_eq(plain, 0.02), "{skill:?} {kind:?} at {p}");
                }
            }
            assert!(moved, "{skill:?} {kind:?} never leaves rest");
            // It starts and ends at rest, so nothing pops.
            for p in [0.0, 1.0] {
                let pose = held_pose(kind, &mid_skill(skill, Some(kind), p), 0.0);
                assert!(pose.abs_diff_eq(rest, 1e-3), "{skill:?} {kind:?} at {p}");
            }
        }
    }

    #[test]
    fn a_whirl_sweeps_the_blade_across_the_whole_view_and_on_round() {
        for kind in [WeaponKind::Sword, WeaponKind::Mace, WeaponKind::Greataxe] {
            let f = |p| mid_skill(Skill::Whirl, Some(kind), p);
            let (windup, recover) = f(0.0).swing_times();
            let total = windup + recover;
            let tip = |p: f32| at(melee_pose(&f(p), 0.0, false), Vec3::Y * 0.5);
            let rest = tip(0.0);
            // Drawn far back out to the right...
            let back = tip(WHIRL_DRAWN * windup / total);
            assert!(back.x > rest.x + 0.3, "{kind:?}: {back} vs {rest}");
            // ...crossing the middle as the blow lands...
            let lands = tip(windup / total);
            assert!(lands.x.abs() < 0.2, "{kind:?}: {lands}");
            // ...and on round out to the left, out of sight at either end.
            let round = tip((windup + WHIRL_GONE * recover) / total);
            assert!(round.x < -0.6, "{kind:?}: {round}");
            for (end, side) in [(back, 1.0), (round, -1.0)] {
                let seen = on_screen(end, 4.0 / 3.0);
                assert!(seen.x * side > 1.0, "{kind:?}: {end} is {seen} on screen");
            }
            // Through the middle it never stops: the windup's last stretch
            // and the recovery's first both move it far.
            let just_before = tip((windup * 0.9) / total);
            let just_after = tip((windup + 0.1 * recover) / total);
            assert!(just_before.x > lands.x + 0.05 && just_after.x < lands.x - 0.05);
        }
    }

    #[test]
    fn a_war_cry_throws_whatever_is_held_wide_and_up() {
        for kind in [
            WeaponKind::Sword,
            WeaponKind::Bow,
            WeaponKind::Staff,
            WeaponKind::Wand,
        ] {
            let f = |p| mid_skill(Skill::WarCry, Some(kind), p);
            let (windup, recover) = f(0.0).swing_times();
            let grip = |p: f32| at(held_pose(kind, &f(p), 0.0), Vec3::ZERO);
            let rest = grip(0.0);
            let cried = grip(windup / (windup + recover));
            assert!(
                cried.y > rest.y + 0.08 && cried.x > rest.x + 0.08,
                "{kind:?}: {cried} vs {rest}"
            );
        }
    }

    #[test]
    fn a_blink_dips_the_hand_and_lets_it_come_back() {
        for kind in [WeaponKind::Sword, WeaponKind::Bow, WeaponKind::Staff] {
            let f = |p| mid_skill(Skill::Blink, Some(kind), p);
            let grip = |p: f32| at(held_pose(kind, &f(p), 0.0), Vec3::ZERO);
            let rest = grip(0.0);
            let dipped = grip(0.3);
            assert!(dipped.y < rest.y - 0.05, "{kind:?}: {dipped} vs {rest}");
        }
    }

    #[test]
    fn the_bow_s_skills_are_drawn_their_own_ways() {
        let bow = Some(WeaponKind::Bow);
        let full = |skill: Option<Skill>| {
            let f = match skill {
                Some(skill) => mid_skill(skill, bow, 0.0),
                None => at_rest(&mid_skill(Skill::Volley, bow, 0.0)),
            };
            let (windup, _) = f.swing_times();
            let f = Fighter {
                swing: Swing::WindingUp { t: windup },
                ..f
            };
            let pose = bow_pose(&f, 0.0, false);
            (f, pose, pose.transform_vector3(Vec3::Y))
        };
        let (plain, plain_pose, plain_up) = full(None);
        let (volley, _, volley_up) = full(Some(Skill::Volley));
        let (piercing, piercing_pose, piercing_up) = full(Some(Skill::PiercingShot));
        // A volley is canted far over; a piercing shot drawn upright and in
        // tighter towards the eye.
        assert!(volley_up.x > plain_up.x + 0.3, "{volley_up} {plain_up}");
        assert!(piercing_up.x < plain_up.x, "{piercing_up} {plain_up}");
        let (g, p) = (at(plain_pose, Vec3::ZERO), at(piercing_pose, Vec3::ZERO));
        assert!(p.x < g.x && p.z > g.z, "{p} {g}");
        // A piercing shot takes longer to draw.
        assert!(piercing.swing_times().0 > plain.swing_times().0 * 1.4);
        // Three arrows on the string for a volley, fanned; one otherwise,
        // drawn further back for a piercing shot; none for a war cry.
        let arrows = nocked_arrows(&volley);
        assert_eq!(arrows.len(), 3);
        let dirs: Vec<Vec3> = arrows
            .iter()
            .map(|m| m.transform_vector3(Vec3::NEG_Z))
            .collect();
        assert!(dirs[0].angle_between(dirs[2]) > 0.25, "{dirs:?}");
        assert_eq!(nocked_arrows(&plain).len(), 1);
        let back = |f: &Fighter| nocked_arrows(f)[0].transform_point3(Vec3::ZERO).z;
        assert!(back(&piercing) > back(&plain) + 0.03);
        let cry = mid_skill(Skill::WarCry, bow, 0.2);
        assert!(nocked_arrows(&cry).is_empty());
    }

    #[test]
    fn a_nova_is_raised_as_it_gathers_and_thrust_down_as_it_bursts() {
        for kind in [WeaponKind::Staff, WeaponKind::Wand] {
            let f = |p| mid_skill(Skill::Nova, Some(kind), p);
            let (windup, recover) = f(0.0).swing_times();
            let total = windup + recover;
            let grip = |p: f32| at(held_pose(kind, &f(p), 0.0), Vec3::ZERO);
            let rest = grip(0.0);
            let raised = grip(NOVA_RAISED * windup / total);
            assert!(raised.y > rest.y + 0.15, "{kind:?}: {raised} vs {rest}");
            let burst = grip(windup / total);
            assert!(burst.z < rest.z - 0.08 && burst.y < raised.y - 0.1);
            // Held out a moment after it bursts.
            let held = grip((windup + 0.5 * NOVA_HELD * recover) / total);
            assert!(
                (held - burst).length() < 0.02,
                "{kind:?}: {held} vs {burst}"
            );
        }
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
    fn shots_fly_at_the_chest_and_leave_in_view() {
        use crate::player::EYE_HEIGHT;
        // Through a skeleton between its elbows and its shoulders, where
        // its ribs are, and through a crouching ghoul's body.
        for m in [Model::Skeleton, Model::Ghoul, Model::Bloat] {
            let j = models::joints(m).unwrap();
            let (shoulder, elbow) = (j.arms[0][0].y, j.arms[0][1].y);
            assert!(
                SHOT_HEIGHT > elbow && SHOT_HEIGHT < shoulder,
                "{}",
                m.name()
            );
            assert!(SHOT_HEIGHT > j.waist.y, "{}", m.name());
        }
        // Under the player's eyes, and seen leaving: where a shot starts,
        // in front of the body, it is inside the bottom of the view.
        let camera = engine::Camera::default();
        let below = (EYE_HEIGHT - SHOT_HEIGHT).atan2(crate::combat::MUZZLE);
        assert!(below > 0.1 && below < camera.fov_y / 2.0 - 0.05, "{below}");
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
                        assert!(p.y < crate::player::EYE_HEIGHT - 0.1);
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
            assert_eq!(ground_model(&thing), Model::Arm(Form::plain(weapon)));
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
    fn the_torch_is_drawn_burning_only_when_held_and_not_by_the_dead() {
        let models = no_models();
        let combat = Combat::default();
        let count = |torch: bool, combat: &Combat| {
            let mut scene = Scene::new();
            draw(
                &mut scene,
                &models,
                combat,
                Some(Form::Sword),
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
