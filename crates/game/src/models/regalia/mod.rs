//! Everything worn or carried that is neither a weapon nor armour, as it
//! lies on the floor and is pictured in the inventory: shields, foci, what
//! goes on the back, and jewellery, a model for each base
//! ([`crate::gear`]); the prizes that are only for selling
//! ([`crate::valuables`]); and what a hunter takes off a boss
//! ([`crate::trophies`]).
//!
//! Each is a [`Work`]: what builds it, what glows on it, how it is put down
//! and where its picture is taken from. It is modelled upright with its
//! front to -Z, whatever it is, because that is how a person thinks of it,
//! and then put down ([`Pose`]) to rest on y = 0 about the origin.
//!
//! - [`shields`], [`foci`], [`backs`], [`necks`], [`rings`] and
//!   [`trinkets`] hold the bases, by where they are worn;
//! - [`prizes`] the valuables and [`trophies`] the trophies;
//! - [`hung`] what goes on the back as it hangs on a body;
//! - [`bench`] the tools they are all made with.
//!
//! To add one: its row in its table, and then a [`Work`] for it in the
//! `work` of the file it belongs to. The compiler asks for it.

use super::*;
use crate::items::{BackKind, OffHandKind};

mod backs;
mod bench;
mod foci;
mod hung;
mod necks;
mod prizes;
mod rings;
mod shields;
mod trinkets;
mod trophies;

pub use self::hung::{Hung, as_worn};

/// How a thing modelled upright is put down.
#[derive(Debug, Clone, Copy)]
pub(super) enum Pose {
    /// It stands as it was modelled.
    Stood,
    /// It lies on its back: its front up, its foot to -Z.
    Laid,
    /// A ring, modelled as it is drawn, its stone at the top: it lies on
    /// the side of its hoop, the stone to -Z and its front up.
    Ring,
    /// Tipped over about X, Y and then Z, in degrees.
    Tipped(f32, f32, f32),
}

impl Pose {
    fn turn(self) -> Affine3A {
        match self {
            Pose::Stood => Affine3A::IDENTITY,
            Pose::Laid => Affine3A::from_rotation_x(PI / 2.0),
            Pose::Ring => Affine3A::from_rotation_x(-PI / 2.0) * Affine3A::from_rotation_y(PI),
            Pose::Tipped(x, y, z) => {
                Affine3A::from_rotation_z(z.to_radians())
                    * Affine3A::from_rotation_y(y.to_radians())
                    * Affine3A::from_rotation_x(x.to_radians())
            }
        }
    }
}

/// One thing: how it is made, what glows on it in the item's rarity colour,
/// how it is put down and how it is pictured.
#[derive(Debug, Clone, Copy)]
pub(super) struct Work {
    body: fn(&mut Art),
    glow: Option<fn(&mut Art)>,
    pose: Pose,
    view: IconView,
}

impl Work {
    const fn new(body: fn(&mut Art), pose: Pose, view: IconView) -> Work {
        Work {
            body,
            glow: None,
            pose,
            view,
        }
    }

    /// The same, with `glow` lit on it, built in the body's own space.
    const fn lit(self, glow: fn(&mut Art)) -> Work {
        Work {
            glow: Some(glow),
            ..self
        }
    }

    /// Where its upright model goes when it is put down: turned, and then
    /// moved so that it and what glows on it rest on the floor in the middle.
    fn placed(&self) -> Affine3A {
        let turn = self.pose.turn();
        let mut art = Art::new(SWORD_DENSITY);
        (self.body)(&mut art);
        if let Some(glow) = self.glow {
            glow(&mut art);
        }
        let (lo, hi) = art.mesh.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| {
                let p = turn.transform_point3(Vec3::from(v.position));
                (lo.min(p), hi.max(p))
            },
        );
        let rest = Vec3::new(-(lo.x + hi.x) / 2.0, -lo.y, -(lo.z + hi.z) / 2.0);
        Affine3A::from_translation(rest) * turn
    }

    fn build(&self, art: &mut Art) {
        art.transformed(self.placed(), |a| {
            let first = a.mesh.vertices.len();
            (self.body)(a);
            polish(a, first);
        });
    }

    /// What glows on it, where it sits on the body, shaded for drawing
    /// glowing.
    fn build_glow(&self, art: &mut Art) {
        if let Some(glow) = self.glow {
            art.transformed(self.placed(), glow);
            art.bake(0, |n, _| 0.74 + 0.26 * n.y + 0.08 * n.x);
        }
    }
}

/// Paints on bare metal what a polished thing shows of the room it stands
/// in: light from over the viewer's left shoulder, a dark line where the
/// walls meet the floor, and the floor under that. Without it turned brass
/// under its brushed grain is taken for pale wood. What is dark is also
/// deeper in colour, as gold is where it reflects itself.
///
/// It is painted once, for a thing seen from its front, as everything in
/// this engine that shines is.
fn polish(art: &mut Art, first: usize) {
    const EYE: Vec3 = Vec3::new(0.0, 0.32, -0.947);
    /// How bright the room is from its floor to its ceiling, by the height
    /// a glance off the metal goes to.
    const ROOM: [(f32, f32); 7] = [
        (-1.0, 0.5),
        (-0.45, 0.74),
        (-0.1, 0.4),
        (0.2, 0.8),
        (0.55, 1.25),
        (0.8, 1.6),
        (1.0, 1.1),
    ];
    for v in &mut art.mesh.vertices[first..] {
        let much = match v.layer {
            layer::STEEL => 1.0,
            layer::IRON => 0.5,
            _ => continue,
        };
        // The brushing is as fine as the thing is small.
        if v.layer == layer::STEEL {
            v.uv = v.uv.map(|c| c * 2.5);
        }
        let n = Vec3::from(v.normal);
        let glance = n * (2.0 * n.dot(EYE)) - EYE;
        let up = (glance.y + 0.25 * glance.x).clamp(-1.0, 1.0);
        let i = ROOM.windows(2).position(|w| up <= w[1].0).unwrap_or(5);
        let (a, b) = (ROOM[i], ROOM[i + 1]);
        let k = a.1 + (b.1 - a.1) * (up - a.0) / (b.0 - a.0);
        let k = 1.0 + (k - 1.0) * much;
        let tint = Vec3::from(v.tint);
        let most = tint.max_element().max(1e-4);
        let deep = (tint / most).powf(1.0 + 0.6 * (1.0 - k).max(0.0));
        v.tint = (deep * most * k).to_array();
    }
}

/// Whose glow a [`Model::Glow`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lit {
    Gear(Base),
    Prize(Valuable),
    Trophy(Trophy),
}

impl Lit {
    /// Everything here that has something glowing on it, in table order.
    pub(super) fn all() -> impl Iterator<Item = Lit> {
        let gear = Base::ALL.iter().map(|&b| Lit::Gear(b));
        let prizes = Valuable::ALL.into_iter().map(Lit::Prize);
        let trophies = Trophy::ALL.into_iter().map(Lit::Trophy);
        gear.chain(prizes)
            .chain(trophies)
            .filter(|l| l.work().is_some_and(|w| w.glow.is_some()))
    }

    /// The thing itself.
    pub(super) fn model(self) -> Model {
        match self {
            Lit::Gear(base) => Model::Gear(base),
            Lit::Prize(what) => Model::Prize(what),
            Lit::Trophy(what) => Model::Trophy(what),
        }
    }

    /// How it is made; `None` for armour, which is made elsewhere.
    fn work(self) -> Option<Work> {
        Some(match self {
            Lit::Gear(base) => match base.def().piece {
                Piece::OffHand(OffHandKind::Focus) => foci::work(base),
                Piece::OffHand(_) => shields::work(base),
                Piece::Back(BackKind::Cloak | BackKind::Quiver) => backs::work(base),
                Piece::Amulet => necks::work(base),
                Piece::Ring => rings::work(base),
                Piece::Trinket => trinkets::work(base),
                Piece::Armour(_) => return None,
            },
            Lit::Prize(what) => prizes::work(what),
            Lit::Trophy(what) => trophies::work(what),
        })
    }

    pub(super) fn build(self, art: &mut Art) {
        if let Some(work) = self.work() {
            work.build(art);
        }
    }

    pub(super) fn build_glow(self, art: &mut Art) {
        if let Some(work) = self.work() {
            work.build_glow(art);
        }
    }

    /// How it is shown.
    pub(super) fn look(self) -> Look {
        let Some(work) = self.work() else {
            return Look::plain(IconView::LAID);
        };
        match work.glow {
            Some(_) => Look::lit(Model::Glow(self), Vec3::ZERO, work.view),
            None => Look::plain(work.view),
        }
    }
}

/// Builds `base`, which is not a piece of armour.
pub(super) fn build(base: Base, art: &mut Art) {
    Lit::Gear(base).build(art);
}

/// How `base` is shown.
pub(super) fn look(base: Base) -> Look {
    Lit::Gear(base).look()
}
