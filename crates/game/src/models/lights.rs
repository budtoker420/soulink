//! What the player carries for light: a torch for the off hand and a
//! lantern for the belt. Both are built unlit; a torch burns with a flame
//! as a wall torch's ([`crate::fire`]) set on its head, and a lantern hung at the belt
//! is never seen in first person.

use super::props::torch_stick;
use super::*;
use crate::textures::gear::TORCH_RAG;

/// The hand torch's foot, below the hand, and the top of its head, up its
/// length (+Y) from the grip on the origin.
pub(super) const HAND_TORCH_FOOT: f32 = -0.1;
pub(super) const HAND_TORCH_TOP: f32 = 0.36;
/// Where the torch's picture begins, under the binding: below it the stick
/// is plain wood.
const HAND_TORCH_WRAP: f32 = 0.03;

/// Where a flame's foot stands on a [`Model::HandTorch`], in the torch's
/// model space: on its charred crown, as on a wall torch.
pub const HAND_TORCH_FLAME_BASE: Vec3 = Vec3::new(0.0, HAND_TORCH_TOP - 0.005, 0.0);

/// A torch to carry, unlit: a rough wooden brand held like a weapon, its
/// grip on the origin bound in leather, its length up +Y, and its head
/// wound in pitch-soaked rag and charred at the crown, the wall torch's
/// stick and head on a longer stick. About 0.46 long.
pub(super) fn hand_torch(art: &mut Art) {
    let rag = 1.0 - TORCH_RAG;
    // The stick, then a head of rag about one and a half times as wide.
    let profile = [
        (0.0, 0.0118),
        (0.4, 0.0122),
        (rag - 0.02, 0.0128),
        (rag + 0.01, 0.0172),
        (rag + 0.05, 0.0182),
        (rag + 0.17, 0.0178),
        // The charred crown, a little wider and ragged.
        (rag + 0.21, 0.0202),
        (0.96, 0.0212),
        (0.985, 0.0175),
        (1.0, 0.0),
    ];
    torch_stick(
        art,
        Vec3::Y * HAND_TORCH_WRAP,
        Vec3::Y * HAND_TORCH_TOP,
        &profile,
    );
    // The butt of the stick, plain wood with the grain along it.
    art.with_grain(Vec3::Y, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (HAND_TORCH_FOOT, 0.0),
                (HAND_TORCH_FOOT + 0.006, 0.0105),
                (HAND_TORCH_WRAP + 0.006, 0.0116),
            ],
            8,
            PI / 8.0,
            Mat::new(layer::WOOD, 0.72, 0.62, 0.5),
        );
    });
    // A leather binding where the hand holds it, in a few raised turns.
    art.smooth(60.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (-0.055, 0.0122),
                (-0.05, 0.0142),
                (-0.03, 0.0136),
                (-0.01, 0.0143),
                (0.01, 0.0136),
                (0.03, 0.0143),
                (0.045, 0.0136),
                (0.05, 0.0124),
            ],
            8,
            PI / 8.0,
            Mat::new(layer::LEATHER, 0.55, 0.45, 0.36),
        );
    });
}

/// The lantern's body of horn: its bottom and top, and its radius out to
/// the corners of its eight sides.
const LANTERN_BODY: (f32, f32) = (0.022, 0.13);
const LANTERN_RADIUS: f32 = 0.041;

/// A hand lantern standing on the floor, unlit: a round brass foot, eight
/// panes of horn in a cage of iron ribs with a band round its middle, a
/// brass hood narrowing to a chimney, and an iron ring on top to hang it
/// by. About 0.23 tall.
pub(super) fn hand_lantern(art: &mut Art) {
    let brass = Mat::new(layer::STEEL, 0.62, 0.47, 0.25);
    let iron = Mat::new(layer::IRON, 0.62, 0.58, 0.54);
    // Horn: the bone layer's mottling, stained amber.
    let horn = Mat::new(layer::BONE, 0.72, 0.5, 0.26);
    let (y0, y1) = LANTERN_BODY;
    let r = LANTERN_RADIUS;
    let sides = 8;
    let phase = PI / sides as f32;

    art.smooth(40.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (0.0, 0.049),
                (0.007, 0.052),
                (0.015, 0.049),
                (y0 + 0.002, r + 0.004),
            ],
            sides,
            phase,
            brass,
        );
    });
    // The panes: a drum of horn, open at both ends where the foot and the
    // hood close it.
    art.revolve(
        Affine3A::IDENTITY,
        &[(y0, r), (y1, r)],
        sides,
        phase,
        false,
        horn,
    );
    // The ribs at the body's corners, and the band round its middle.
    for k in 0..sides {
        let a = phase + TAU * k as f32 / sides as f32;
        let out = Vec3::new(a.sin(), 0.0, -a.cos()) * (r + 0.001);
        art.beam(
            out + Vec3::Y * y0,
            out + Vec3::Y * y1,
            Vec2::splat(0.0042),
            Vec2::splat(0.0042),
            iron,
        );
    }
    art.hoop(
        Vec3::Y * ((y0 + y1) / 2.0),
        Vec2::splat(r + 0.001),
        0.003,
        sides,
        4,
        iron,
    );
    // The hood: a rim over the panes, then up and in to the chimney.
    art.smooth(40.0, |a| {
        a.lathe(
            Affine3A::IDENTITY,
            &[
                (y1 - 0.002, r + 0.004),
                (y1 + 0.006, 0.05),
                (y1 + 0.014, 0.047),
                (y1 + 0.02, 0.04),
                (y1 + 0.048, 0.016),
                (y1 + 0.056, 0.016),
                (y1 + 0.062, 0.0),
            ],
            sides,
            phase,
            brass,
        );
    });
    // The ring, upright in the plane x = 0, its foot in the chimney's cap.
    let ring = 0.022;
    let centre = Vec3::Y * (y1 + 0.058 + ring);
    art.transformed(
        Affine3A::from_rotation_translation(Quat::from_rotation_z(PI / 2.0), centre),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(ring), 0.0035, 10, 4, iron),
    );
}
