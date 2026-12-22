//! The figure on the inventory screen: the hero standing in what they have
//! on, taken as the pictures of things are ([`crate::icon_sheet`]) from the
//! very models those things are, and taken again whenever that changes.
//!
//! Armour is modelled as it is worn and laid on its back
//! ([`models::wardrobe`]), so it is stood up again here and fitted to the
//! part of the body its slot is for ([`fit`]), or its own name is, where
//! that is more exact ([`worn`]): a vambrace is not worn where a glove is.
//! A pair is parted, one to each side. What is held goes in the hands.
//!
//! The picture is twice as tall as it is wide and fills two texture layers
//! of its own, one above the other.

use std::f32::consts::{FRAC_PI_2, PI};

use engine::{
    Color, Image, MeshData, Ui,
    glam::{Mat3, Vec2, Vec3},
};

use crate::{
    actors,
    gear::{Base, Piece},
    icon_sheet::{Frame, Plate, eye, lamplit},
    inventory_ui::{Rect, rarity_color},
    items::{BackKind, Character, Item, ItemKind, OffHandKind, Slot, WeaponKind},
    models::{self, Hung, IconView, Model},
    textures::SIZE,
};

/// How much of the figure's space the picture takes in: its height, twice
/// its width, and the floor's height above its foot.
const TALL: f32 = 1.16;
const FLOOR: f32 = 0.05;
/// The height of the chin, and half the width of the face above it, which
/// nothing held is to cover.
const CHIN: f32 = 0.85;
const FACE: f32 = 0.045;
/// How many layers it fills.
pub const LAYERS: u32 = 2;
/// Rows each half shares with the other, so smoothing across the join has
/// what it needs on both sides.
const SHARED: u32 = 4;

/// How big a shield is on the figure's arm, against its model.
const SHIELD_SCALE: f32 = 0.8;

/// One thing worn: where, what it is, and its rarity's colour.
type Wearing = (Slot, Model, [u8; 3]);

/// What someone has on, as far as the figure shows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Outfit(Vec<Wearing>);

impl Outfit {
    pub fn of(ch: &Character) -> Outfit {
        let piece = |slot: Slot| {
            let item: &Item = ch.inventory.equipped(slot)?;
            let c = rarity_color(item.rarity);
            let colour = [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8);
            Some((slot, model_of(item), colour))
        };
        Outfit(Slot::ALL.into_iter().filter_map(piece).collect())
    }
}

fn model_of(item: &Item) -> Model {
    match item.kind {
        ItemKind::OffHand {
            kind: OffHandKind::Torch,
            ..
        } => Model::HandTorch,
        _ => actors::ground_model(item),
    }
}

/// Where a slot's piece goes on the body, and how it is fitted.
struct Fit {
    /// The box it is fitted to, in the picture's directions (+X right, +Y
    /// up) and the figure's units: (left, bottom, right, top).
    room: [f32; 4],
    hold: Hold,
    /// What it lies over: pieces are laid one over another in this order,
    /// the body at 1.
    over: f32,
}

/// Which side of the box a piece is held to, at the size that fills the
/// box's width; how far it reaches the other way is its own affair, up to
/// the far side.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    Top,
    Middle,
    Bottom,
}

/// Where `slot`'s piece goes, or `None` for what is held or drawn some
/// other way.
fn fit(slot: Slot) -> Option<Fit> {
    let f = |room, hold, over| Some(Fit { room, hold, over });
    match slot {
        Slot::Head => f([-0.078, 0.78, 0.078, 1.025], Hold::Top, 8.0),
        Slot::Neck => f([-0.052, 0.69, 0.052, 0.85], Hold::Top, 7.0),
        Slot::Shoulders => f([-0.2, 0.68, 0.2, 0.86], Hold::Top, 6.0),
        Slot::Chest => f([-0.17, 0.08, 0.17, 0.85], Hold::Top, 4.0),
        Slot::Hands => f([-0.23, 0.4, 0.23, 0.58], Hold::Bottom, 9.0),
        Slot::Waist => f([-0.128, 0.44, 0.128, 0.58], Hold::Middle, 5.0),
        Slot::Legs => f([-0.128, 0.05, 0.128, 0.53], Hold::Top, 2.0),
        Slot::Feet => f([-0.14, 0.0, 0.14, 0.25], Hold::Bottom, 3.0),
        Slot::Trinket => f([0.075, 0.4, 0.125, 0.5], Hold::Top, 5.5),
        Slot::Lantern => f([-0.135, 0.33, -0.06, 0.5], Hold::Top, 5.6),
        Slot::RingLeft => f([0.195, 0.445, 0.217, 0.47], Hold::Middle, 9.5),
        Slot::RingRight => f([-0.217, 0.445, -0.195, 0.47], Hold::Middle, 9.5),
        Slot::MainHand | Slot::OffHand | Slot::Back => None,
    }
}

/// How one base of armour is worn, where its slot alone does not say.
struct Worn {
    fit: Fit,
    /// How far down it is looked at from, in degrees: 90 for what is
    /// modelled lying on its back.
    pitch: f32,
    /// How much longer it hangs on a body than laid out, for its width.
    drop: f32,
    /// For a pair, how far each stands from the middle; its box is then
    /// one's width, about 0.
    apart: Option<f32>,
    /// How far it is turned on the body, anticlockwise: gloves lie with
    /// their fingers up, and hang with them down.
    roll: f32,
}

/// How far to the one side of a baldric's middle the frog at its foot
/// reaches.
const FROG: f32 = -0.032;

/// How `base` is worn. Everything is measured against the bare figure: its
/// chin at 0.83, belt at 0.52, wrists at 0.48 and knees at 0.27, its arms
/// out to 0.21.
fn worn(base: Base) -> Option<Worn> {
    use Hold::{Bottom, Top};
    let one = |half: f32, foot: f32, top: f32, over: f32, pitch: f32| Worn {
        fit: Fit {
            room: [-half, foot, half, top],
            hold: Top,
            over,
        },
        pitch,
        drop: 1.0,
        apart: None,
        roll: 0.0,
    };
    let laid = |half, foot, top, over| one(half, foot, top, over, 90.0);
    let two = |x: f32, half, foot, top, over| Worn {
        apart: Some(x),
        ..laid(half, foot, top, over)
    };
    let long = |drop: f32, w: Worn| Worn { drop, ..w };
    // In the hand's place, held to its fingers' ends.
    let glove = |half, foot, top| {
        let mut w = two(0.19, half, foot, top, 9.0);
        w.fit.hold = Bottom;
        w.roll = PI;
        w
    };
    Some(match base {
        // Hoods and brims are wider than the head inside them.
        Base::Coif => one(0.128, 0.72, 1.04, 8.0, 6.0),
        Base::Hood => one(0.135, 0.72, 1.05, 8.0, 6.0),
        Base::Cowl => one(0.118, 0.72, 1.04, 8.0, 6.0),
        Base::Bascinet => one(0.12, 0.72, 1.065, 8.0, 6.0),
        Base::KettleHat => one(0.138, 0.8, 1.045, 8.0, 10.0),
        Base::Helm => one(0.09, 0.78, 1.05, 8.0, 4.0),
        Base::GreatHelm => one(0.09, 0.78, 1.045, 8.0, 6.0),
        Base::Sallet => one(0.09, 0.78, 1.04, 8.0, 4.0),
        Base::Skullcap => one(0.092, 0.78, 1.035, 8.0, 6.0),
        Base::Crown => one(0.09, 0.8, 1.06, 8.0, 10.0),

        Base::Pauldrons => two(0.15, 0.082, 0.6, 0.885, 6.0),
        Base::Spaulders => two(0.165, 0.056, 0.6, 0.89, 6.0),
        Base::Epaulettes => two(0.163, 0.06, 0.6, 0.87, 6.0),
        Base::Ailettes => two(0.158, 0.055, 0.6, 0.89, 6.0),
        Base::Mantlet => one(0.2, 0.55, 0.865, 6.0, 14.0),
        Base::Gorget => one(0.145, 0.55, 0.85, 6.0, 14.0),
        Base::Aventail => one(0.18, 0.55, 0.855, 6.0, 14.0),
        Base::Shawl => laid(0.2, 0.5, 0.87, 6.0),

        // Coats go by their sleeves, which must reach to the arms.
        Base::Cuirass => laid(0.158, 0.08, 0.845, 4.0),
        Base::Breastplate => laid(0.2, 0.08, 0.875, 4.0),
        Base::Brigandine => laid(0.165, 0.08, 0.85, 4.0),
        Base::Jerkin => laid(0.17, 0.08, 0.85, 4.0),
        Base::Hauberk => long(1.15, laid(0.222, 0.08, 0.855, 4.0)),
        Base::Haubergeon => laid(0.222, 0.08, 0.85, 4.0),
        Base::Gambeson => laid(0.215, 0.08, 0.87, 4.0),
        Base::Doublet => laid(0.215, 0.08, 0.87, 4.0),
        Base::Robe => long(1.2, laid(0.25, 0.08, 0.86, 4.0)),
        Base::Vestment => long(1.12, laid(0.225, 0.08, 0.86, 4.0)),
        Base::Habit => long(1.08, laid(0.205, 0.08, 0.9, 4.0)),

        Base::Gauntlets => glove(0.052, 0.395, 0.62),
        Base::Gloves => glove(0.048, 0.4, 0.6),
        Base::Mitts => glove(0.048, 0.4, 0.6),
        Base::Wraps => glove(0.044, 0.41, 0.6),
        Base::Cuffs => {
            let mut w = glove(0.044, 0.475, 0.62);
            w.apart = Some(0.183);
            w
        }
        // On the forearm, above the hand.
        Base::Bracers => two(0.18, 0.048, 0.47, 0.63, 9.0),
        Base::Vambraces => two(0.178, 0.05, 0.47, 0.67, 9.0),

        Base::Girdle | Base::Belt => one(0.136, 0.3, 0.55, 5.0, 12.0),
        Base::WarBelt => one(0.138, 0.3, 0.56, 5.0, 22.0),
        Base::Sash => one(0.14, 0.25, 0.56, 5.0, 22.0),
        Base::Cincture => one(0.138, 0.25, 0.56, 5.0, 40.0),
        Base::Fauld => one(0.165, 0.25, 0.55, 5.0, 8.0),
        Base::Tassets => laid(0.142, 0.2, 0.55, 5.0),
        Base::Baldric => Worn {
            roll: -0.62,
            ..laid(0.15, 0.4, 0.87, 5.0)
        },

        Base::Greaves => two(0.08, 0.055, 0.04, 0.325, 2.5),
        Base::Splints => two(0.08, 0.052, 0.04, 0.3, 2.5),
        Base::Cuisses => two(0.071, 0.066, 0.2, 0.55, 2.0),
        Base::Kilt => laid(0.155, 0.05, 0.545, 2.0),
        Base::Leggings => laid(0.14, 0.03, 0.54, 2.0),
        Base::Hose => laid(0.138, 0.015, 0.55, 2.0),
        Base::Breeches => laid(0.14, 0.05, 0.54, 2.0),
        _ => return None,
    })
}

/// `mesh` without what the body wearing it would hide: the far side of
/// anything that goes round it, seen from in front through its opening.
/// A cap's crown, which faces up, is kept.
fn round_a_body(mesh: &MeshData, belt: bool) -> MeshData {
    let (lo, hi) = bounds(mesh, Mat3::IDENTITY);
    let middle = (lo.z + hi.z) / 2.0;
    kept(mesh, |[a, b, c]| {
        let up = (b - a).cross(c - a).normalize_or_zero().y;
        (a.z + b.z + c.z) / 3.0 < middle || (up > 0.5 && !belt)
    })
}

/// The kind of weapon a held model is, if it is one.
fn kind_of(model: Model) -> Option<WeaponKind> {
    match model {
        Model::Arm(form) => Some(form.def().kind),
        _ => None,
    }
}

/// Things that come in twos, one for each side.
fn is_pair(slot: Slot) -> bool {
    matches!(slot, Slot::Hands | Slot::Feet)
}

/// The smallest box round `mesh`'s points, each put through `turn`.
fn bounds(mesh: &MeshData, turn: Mat3) -> (Vec3, Vec3) {
    mesh.vertices.iter().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(lo, hi), v| {
            let p = turn * Vec3::from(v.position);
            (lo.min(p), hi.max(p))
        },
    )
}

/// The part of `mesh` whose triangles lie to one side, once turned.
fn one_side(mesh: &MeshData, turn: Mat3, right: bool) -> MeshData {
    kept(mesh, |t| {
        (t.map(|p| (turn * p).x).iter().sum::<f32>() > 0.0) == right
    })
}

/// The triangles of `mesh` whose corners `keep` says to, and only the
/// points they use, so that the box round them is their own.
fn kept(mesh: &MeshData, keep: impl Fn([Vec3; 3]) -> bool) -> MeshData {
    let mut out = MeshData::default();
    for t in mesh.indices.as_chunks::<3>().0 {
        if keep(t.map(|i| Vec3::from(mesh.vertices[i as usize].position))) {
            for &i in t {
                out.indices.push(out.vertices.len() as u32);
                out.vertices.push(mesh.vertices[i as usize]);
            }
        }
    }
    out
}

/// A picture of the figure being taken.
struct Sitting<'a> {
    plate: Plate,
    frame: Frame,
    textures: &'a [Image],
}

impl Sitting<'_> {
    /// Lays `mesh` down: turned by `turn`, scaled by `scale`, and moved so
    /// that its point `from` (after turning) comes to `to`, at the depth
    /// that `over` stands for.
    fn lay(&mut self, mesh: &MeshData, turn: Mat3, scale: f32, from: Vec3, to: Vec2, over: f32) {
        self.lay_as(mesh, turn, scale, from, to, over, None);
    }

    #[allow(clippy::too_many_arguments)]
    fn lay_as(
        &mut self,
        mesh: &MeshData,
        turn: Mat3,
        scale: f32,
        from: Vec3,
        to: Vec2,
        over: f32,
        glow: Option<Vec3>,
    ) {
        let whole = turn * scale;
        let at = to.extend(over) - from * scale;
        // The plate moves a mesh before turning it.
        let at = whole.inverse() * at;
        let textures = self.textures;
        self.plate.mesh(mesh, at, whole, &self.frame, |v, uv, n| {
            let c = lamplit(textures, v, uv, n)?;
            Some(match glow {
                Some(g) => g * (0.35 + 0.5 * c.element_sum() / 3.0),
                None => c,
            })
        });
    }

    /// A thing and what glows on it.
    #[allow(clippy::too_many_arguments)]
    fn thing(
        &mut self,
        model: Model,
        turn: Mat3,
        scale: f32,
        from: Vec3,
        to: Vec2,
        over: f32,
        colour: [u8; 3],
    ) {
        self.lay(&models::build(model), turn, scale, from, to, over);
        if let Some((part, at)) = model.accent() {
            let glow = Vec3::from(colour.map(|v| (f32::from(v) / 255.0).powf(2.2))) * 1.5;
            let glow = (!part.accent_is_its_own()).then_some(glow);
            let mesh = models::build(part);
            self.lay_as(&mesh, turn, scale, from - turn * at, to, over + 0.02, glow);
        }
    }

    /// A piece of armour, fitted as its own kind is worn.
    fn dress(&mut self, base: Base, worn: Worn) {
        let Worn { fit, pitch, .. } = worn;
        let turn = Mat3::from_diagonal(Vec3::new(1.0, worn.drop, 1.0))
            * Mat3::from_rotation_z(worn.roll)
            * eye(IconView::new(0.0, pitch, 0.0));
        let mut mesh = models::build(Model::Gear(base));
        if pitch < 60.0 {
            let belt = base.def().piece == Piece::Armour(Slot::Waist);
            mesh = round_a_body(&mesh, belt);
        } else if base == Base::Baldric {
            // Half of the loop, and its frog, are in front.
            mesh = kept(&mesh, |t| t.map(|p| p.x).iter().sum::<f32>() / 3.0 > FROG);
        }
        let halves = match worn.apart {
            Some(x) => vec![
                (one_side(&mesh, turn, false), -x),
                (one_side(&mesh, turn, true), x),
            ],
            None => vec![(mesh, 0.0)],
        };
        let [left, foot, right, top] = fit.room;
        for (mesh, x) in halves {
            let (lo, hi) = bounds(&mesh, turn);
            let size = hi - lo;
            let scale = ((right - left) / size.x).min((top - foot) / size.y);
            let (y, held) = match fit.hold {
                Hold::Bottom => (foot, lo.y),
                _ => (top, hi.y),
            };
            let from = Vec3::new((lo.x + hi.x) / 2.0, held, lo.z);
            self.lay(&mesh, turn, scale, from, Vec2::new(x, y), fit.over);
        }
    }

    /// A worn piece, fitted to its place.
    fn wear(&mut self, slot: Slot, model: Model, colour: [u8; 3]) {
        if let Model::Gear(base) = model
            && let Some(worn) = worn(base)
        {
            return self.dress(base, worn);
        }
        let Some(Fit { room, hold, over }) = fit(slot) else {
            return;
        };
        // As it is pictured, but upright and square to the eye.
        let view = model.view();
        let turn = eye(IconView {
            yaw: 0.0,
            roll: 0.0,
            ..if view.pitch > 60.0 {
                IconView::new(0.0, 90.0, 0.0)
            } else {
                view
            }
        });
        let mesh = models::build(model);
        if is_pair(slot) {
            for right in [false, true] {
                let half = one_side(&mesh, turn, right);
                if half.indices.is_empty() {
                    continue;
                }
                let (lo, hi) = bounds(&half, turn);
                let wide = if slot == Slot::Hands { 0.074 } else { 0.105 };
                let scale = (wide / (hi.x - lo.x)).min((room[3] - room[1]) / (hi.y - lo.y));
                let side = if right { 1.0 } else { -1.0 };
                let x = side * if slot == Slot::Hands { 0.19 } else { 0.088 };
                let from = Vec3::new((lo.x + hi.x) / 2.0, lo.y, lo.z);
                self.lay(&half, turn, scale, from, Vec2::new(x, room[1]), over);
            }
            return;
        }
        let (lo, hi) = bounds(&mesh, turn);
        let size = hi - lo;
        let scale = ((room[2] - room[0]) / size.x).min((room[3] - room[1]) / size.y);
        let (y, held) = match hold {
            Hold::Top => (room[3], hi.y),
            Hold::Middle => ((room[1] + room[3]) / 2.0, (lo.y + hi.y) / 2.0),
            Hold::Bottom => (room[1], lo.y),
        };
        let from = Vec3::new((lo.x + hi.x) / 2.0, held, lo.z);
        let to = Vec2::new((room[0] + room[2]) / 2.0, y);
        self.thing(model, turn, scale, from, to, over, colour);
    }

    /// What is in a hand: upright in the fist, its flat to the eye and
    /// leaning out a little, slid through the hand if it would go through
    /// the floor or out at the top.
    fn hold(&mut self, slot: Slot, model: Model, colour: [u8; 3]) {
        let side = if slot == Slot::MainHand { -1.0 } else { 1.0 };
        let grip = Vec2::new(side * models::GRIP.x, models::GRIP.y);
        let shield = matches!(model, Model::Shield) || matches!(model, Model::Gear(_));
        if shield {
            // On the arm, or cupped in the hand: as it is pictured.
            let turn = if model.view().pitch > 60.0 {
                eye(IconView::new(0.0, 90.0, 0.0))
            } else {
                eye(model.view())
            };
            let (lo, hi) = bounds(&models::build(model), turn);
            let size = hi - lo;
            let small = model.accent().is_some() || size.max_element() < 0.16;
            // Whatever is held in the palm is brought to one size, but the
            // shields keep theirs against each other: a buckler is a hand
            // across and a pavise hides a leg.
            let scale = if small {
                0.15 / size.x.max(size.y)
            } else {
                SHIELD_SCALE
            };
            let from = (lo + hi) / 2.0;
            let up = if small { 0.05 } else { 0.03 };
            let to = grip + Vec2::new(-0.045 * side, up);
            self.thing(model, turn, scale, from.with_z(lo.z), to, 10.0, colour);
            return;
        }
        let turn = match kind_of(model) {
            // A bow's string is to the body, a crossbow's stock down.
            Some(WeaponKind::Bow) => eye(IconView::new(90.0 * side, 0.0, 0.0)),
            Some(WeaponKind::Crossbow) => eye(IconView::new(0.0, 90.0, 0.0)),
            _ => Mat3::from_rotation_z(-side * 0.05) * eye(IconView::new(90.0 * -side, 0.0, 0.0)),
        };
        let mesh = models::build(model);
        let (lo, hi) = bounds(&mesh, turn);
        let room = TALL / 4.0 - 0.012;
        // A broad head is brought in from the picture's edge, but not so
        // far that it hides the face: past that it is made smaller.
        let out = (side * if side > 0.0 { hi.x } else { lo.x }).max(1e-3);
        let most = (room - grip.x.abs() + 0.06) / out;
        // What reaches the height of the face has only the room beside it.
        let beside = grip.y + hi.y > CHIN;
        let fits = if beside {
            (room - FACE) / (hi.x - lo.x)
        } else {
            f32::MAX
        };
        let scale = (0.98 / (hi.y - lo.y)).min(1.0).min(most).min(fits);
        let top = grip.y + hi.y * scale;
        let foot = grip.y + lo.y * scale;
        let slide = (TALL - FLOOR - 0.03 - top).min(0.0) + (0.005 - foot).max(0.0);
        let left = (-room - (grip.x + lo.x * scale)).max(0.0);
        let right = (room - (grip.x + hi.x * scale)).min(0.0);
        let mut across = left + right;
        if beside {
            // Out from before the face, on whichever side it is held.
            let near = -side * (grip.x + across + if side > 0.0 { lo.x } else { hi.x } * scale);
            across += side * (near + FACE).max(0.0);
        }
        let to = grip + Vec2::new(across, slide);
        self.thing(model, turn, scale, Vec3::ZERO, to, 8.6, colour);
    }

    /// A cloak hanging behind the body, or a quiver over the shoulder.
    fn back(&mut self, model: Model, kind: BackKind, colour: [u8; 3]) {
        if let Model::Gear(base) = model
            && let Some(Hung { behind, before }) = models::as_worn(base)
        {
            // Made to hang on this very body, half of it behind and half
            // coming over the shoulders, under what is worn on them.
            let front = eye(IconView::new(0.0, 0.0, 0.0));
            self.lay(&behind, front, 1.0, Vec3::ZERO, Vec2::ZERO, -1.0);
            self.lay(&before, front, 1.0, Vec3::ZERO, Vec2::ZERO, 5.9);
            return;
        }
        let turn = eye(if model.view().pitch > 60.0 {
            IconView::new(0.0, 90.0, 0.0)
        } else {
            IconView::new(0.0, model.view().pitch, 0.0)
        });
        let (lo, hi) = bounds(&models::build(model), turn);
        let size = hi - lo;
        let middle = (lo + hi) / 2.0;
        match kind {
            BackKind::Cloak => {
                let scale = (0.5 / size.x).min(0.8 / size.y);
                let from = Vec3::new(middle.x, hi.y, lo.z);
                self.thing(model, turn, scale, from, Vec2::new(0.0, 0.87), -1.0, colour);
            }
            BackKind::Quiver => {
                // Stood on end, if it is pictured lying, and slung.
                let up = if size.x > size.y { FRAC_PI_2 } else { 0.0 };
                let lean = Mat3::from_rotation_z(0.3 + up);
                let scale = 0.4 / size.x.max(size.y);
                let to = Vec2::new(-0.13, 0.8);
                self.thing(model, lean * turn, scale, lean * middle, to, -1.0, colour);
            }
        }
    }
}

/// Takes the picture: the body in `outfit`, as [`LAYERS`] layers from the
/// top down.
pub fn paint(outfit: &Outfit, textures: &[Image]) -> Vec<Image> {
    let size = 2 * SIZE - SHARED;
    let mut sitting = Sitting {
        plate: Plate::new(size),
        frame: Frame::over(Vec2::new(0.0, TALL / 2.0 - FLOOR), TALL, size),
        textures,
    };
    let body = models::build_figure();
    sitting.lay(
        &body,
        eye(IconView::new(0.0, 0.0, 0.0)),
        1.0,
        Vec3::ZERO,
        Vec2::ZERO,
        1.0,
    );
    for &(slot, model, colour) in &outfit.0 {
        match slot {
            Slot::MainHand | Slot::OffHand => sitting.hold(slot, model, colour),
            Slot::Back => {
                let kind = match model {
                    Model::Quiver => BackKind::Quiver,
                    Model::Gear(b) => match b.def().piece {
                        Piece::Back(kind) => kind,
                        _ => BackKind::Cloak,
                    },
                    _ => BackKind::Cloak,
                };
                sitting.back(model, kind, colour);
            }
            _ => sitting.wear(slot, model, colour),
        }
    }
    let picture = sitting.plate.develop(&sitting.frame, true);
    // The middle half of it, across; the ends of each half repeated.
    let left = (size - SIZE) / 2;
    (0..LAYERS)
        .map(|i| {
            let top = i * (SIZE - SHARED);
            Image::from_fn(SIZE, SIZE, |x, y| picture.get(left + x, top + y))
        })
        .collect()
}

/// A picture of nobody, until the first is taken.
pub fn blank() -> Vec<Image> {
    vec![Image::new(SIZE, SIZE, [0, 0, 0, 0]); LAYERS as usize]
}

/// Draws the figure, whose first layer is `layer`, filling `r`, which
/// should be twice as tall as it is wide.
pub fn draw(ui: &mut Ui, layer: u32, r: Rect) {
    let rows = (2 * SIZE - SHARED) as f32;
    let half = (SIZE - SHARED / 2) as f32;
    let (s, margin) = (SIZE as f32, SHARED as f32 / 2.0);
    let h = r.h * half / rows;
    let white = Color::rgb8(255, 255, 255);
    ui.picture([r.x, r.y, r.w, h], layer, [0.0, 0.0, 1.0, half / s], white);
    ui.picture(
        [r.x, r.y + h, r.w, r.h - h],
        layer + 1,
        [0.0, margin / s, 1.0, 1.0],
        white,
    );
}

/// Where on the picture's rectangle `r` the point (`x`, `y`) of the figure
/// is, +X to the right and +Y up from the floor under it.
pub fn place(r: Rect, x: f32, y: f32) -> Vec2 {
    let unit = r.h / TALL;
    Vec2::new(r.x + r.w / 2.0 + x * unit, r.bottom() - (FLOOR + y) * unit)
}

/// The part of the figure `slot` is about, on the picture's rectangle `r`.
pub fn region(slot: Slot, r: Rect) -> Rect {
    let [x0, y0, x1, y1] = match slot {
        Slot::MainHand => [-0.27, 0.36, -0.14, 0.56],
        Slot::OffHand => [0.14, 0.36, 0.27, 0.56],
        Slot::Back => [-0.25, 0.1, 0.25, 0.87],
        Slot::Chest => [-0.17, 0.52, 0.17, 0.85],
        _ => fit(slot).expect("everything else is worn").room,
    };
    let (a, b) = (place(r, x0, y1), place(r, x1, y0));
    Rect::new(a.x, a.y, b.x - a.x, b.y - a.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{forms::Form, gear::Piece as Of, textures};

    /// Everything that can be worn or held, and where.
    fn wardrobe() -> Vec<(Slot, Model)> {
        let arms = Form::ALL.iter().map(|&f| (Slot::MainHand, Model::Arm(f)));
        let gear = Base::ALL.iter().map(|&b| {
            let slot = match b.def().piece {
                Of::Armour(slot) => slot,
                Of::OffHand(_) => Slot::OffHand,
                Of::Back(_) => Slot::Back,
                Of::Amulet => Slot::Neck,
                Of::Ring => Slot::RingLeft,
                Of::Trinket => Slot::Trinket,
            };
            (slot, Model::Gear(b))
        });
        let lights = [
            (Slot::OffHand, Model::HandTorch),
            (Slot::Lantern, Model::Lantern),
        ];
        arms.chain(gear).chain(lights).collect()
    }

    #[test]
    fn whatever_is_worn_shows_and_none_of_it_is_cut_off() {
        let textures = textures::kept();
        let bare = paint(&Outfit::default(), textures);
        let all = wardrobe();
        let faults: Vec<String> = std::thread::scope(|scope| {
            let hands: Vec<_> = all
                .chunks(all.len().div_ceil(8))
                .map(|some| {
                    let bare = &bare;
                    scope.spawn(move || {
                        let mut faults = Vec::new();
                        for &(slot, model) in some {
                            let outfit = Outfit(vec![(slot, model, [160, 90, 200])]);
                            let halves = paint(&outfit, textures);
                            let changed: usize = halves
                                .iter()
                                .zip(bare)
                                .map(|(a, b)| {
                                    let pairs = a.pixels.iter().zip(&b.pixels);
                                    pairs.filter(|(a, b)| a != b).count()
                                })
                                .sum();
                            let least = match slot {
                                Slot::RingLeft | Slot::RingRight => 12,
                                Slot::Neck | Slot::Trinket => 80,
                                _ => 500,
                            };
                            if changed < least {
                                faults.push(format!("{model:?} changes {changed} pixels"));
                            }
                            let last = SIZE - 1;
                            let solid = |i: &Image, x, y| i.get(x, y)[3] > 140;
                            let cut = (0..SIZE).any(|i| {
                                halves.iter().any(|h| solid(h, 0, i) || solid(h, last, i))
                                    || solid(&halves[0], i, 0)
                                    || solid(&halves[1], i, last)
                            });
                            if cut {
                                faults.push(format!("{model:?} runs off the picture"));
                            }
                        }
                        faults
                    })
                })
                .collect();
            hands
                .into_iter()
                .flat_map(|h| h.join().expect("painting panicked"))
                .collect()
        });
        assert!(faults.is_empty(), "{faults:#?}");
    }

    #[test]
    fn nothing_held_hides_the_face() {
        let textures = textures::kept();
        let bare = paint(&Outfit::default(), textures);
        let per = SIZE as f32 / (TALL / 2.0);
        // A little within the room kept, for the soft edge round a thing.
        let half = ((FACE - 0.01) * per) as u32;
        let chin = ((TALL - FLOOR - CHIN) * per) as u32;
        let hides = &|form: Form| {
            let outfit = Outfit(vec![(Slot::MainHand, Model::Arm(form), [160, 90, 200])]);
            let held = paint(&outfit, textures);
            (0..chin).any(|y| {
                (SIZE / 2 - half..SIZE / 2 + half).any(|x| held[0].get(x, y) != bare[0].get(x, y))
            })
        };
        let hiding: Vec<Form> = std::thread::scope(|scope| {
            let hands: Vec<_> = Form::ALL
                .chunks(Form::ALL.len().div_ceil(8))
                .map(|some| {
                    scope.spawn(move || {
                        some.iter()
                            .copied()
                            .filter(|&f| hides(f))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            let found = hands
                .into_iter()
                .map(|h| h.join().expect("painting panicked"));
            found.flatten().collect()
        });
        assert!(hiding.is_empty(), "{hiding:?}");
    }

    #[test]
    fn the_two_halves_meet() {
        let halves = paint(&Outfit::default(), textures::kept());
        for i in 0..SHARED {
            for x in 0..SIZE {
                let above = halves[0].get(x, SIZE - SHARED + i);
                assert_eq!(above, halves[1].get(x, i));
            }
        }
    }

    /// Every piece on the figure by itself, side by side, for looking over:
    /// `cargo test -p game every_piece_worn -- --ignored` writes
    /// `target/figures.png`.
    #[test]
    #[ignore = "writes a picture to look at"]
    fn every_piece_worn() {
        const ACROSS: u32 = 16;
        let textures = textures::kept();
        let all = wardrobe();
        let taken: Vec<Vec<Image>> = std::thread::scope(|scope| {
            let hands: Vec<_> = all
                .chunks(all.len().div_ceil(8))
                .map(|some| {
                    scope.spawn(move || {
                        some.iter()
                            .map(|&(s, m)| paint(&Outfit(vec![(s, m, [160, 90, 200])]), textures))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let rows = (all.len() as u32).div_ceil(ACROSS);
        let (w, h) = (SIZE / 2, SIZE);
        let sheet = Image::from_fn(ACROSS * w, rows * h, |x, y| {
            let i = (y / h * ACROSS + x / w) as usize;
            let Some(halves) = taken.get(i) else {
                return [26, 21, 17, 255];
            };
            let (px, py) = (x % w * 2, y % h * 2);
            let p = halves[(py / SIZE) as usize].get(px, py % SIZE);
            let a = f32::from(p[3]) / 255.0;
            let over = |c: u8, d: f32| (f32::from(c) * a + d * (1.0 - a)) as u8;
            let back = if px == 0 { 70.0 } else { 26.0 };
            [over(p[0], back), over(p[1], back), over(p[2], back), 255]
        });
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/figures.png");
        sheet.save_png(&path).unwrap();
    }
}
