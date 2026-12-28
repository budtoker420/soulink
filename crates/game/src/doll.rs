//! The paper doll: a cloaked figure in plain cloth with a gold line round
//! it, one arm held out, that the inventory's equipment cells are laid
//! over. It is the same whoever the hero is and whatever they wear.
//!
//! It is drawn from two outlines, the cloak and the body over it. Each is
//! filled with cloth that darkens towards its edge, and has a thin gold
//! line along the edge and a soft dark one outside, to part it from the
//! leather.

use engine::{Color, Image, Ui, glam::Vec2};

use crate::{inventory_ui::Rect, races::Race, textures::SIZE, trim};

/// How many texture layers it fills: two across and two down.
pub const LAYERS: u32 = 4;
/// Texels round each layer that repeat its neighbour's, so that smoothing
/// across the joins has what it needs on both sides.
const SHARED: u32 = 4;
/// Texels of the picture itself across one layer.
const INNER: u32 = SIZE - 2 * SHARED;
/// The side of the square the outlines are drawn in: a unit is a pixel of
/// the 1280 x 720 design.
const SIDE: f32 = 372.0;
/// Units to a texel.
const TEXEL: f32 = SIDE / (2 * INNER) as f32;
/// How far from an outline anything still changes, in units.
const REACH: f32 = 12.0;

/// A point an outline passes through, and whether it turns a corner there.
type Knot = (f32, f32, bool);

/// The cloak, from the near shoulder down and round by its hem.
const CLOAK: [Knot; 25] = [
    (158.0, 68.0, false),
    (140.0, 85.7, false),
    (131.0, 121.2, false),
    (125.0, 170.4, false),
    (117.0, 229.5, false),
    (106.0, 288.6, false),
    (92.0, 332.0, true),
    (108.0, 324.1, false),
    (124.0, 337.9, true),
    (142.0, 324.1, false),
    (164.0, 335.9, true),
    (188.0, 322.1, false),
    (214.0, 338.9, true),
    (236.0, 324.1, false),
    (262.0, 340.9, true),
    (284.0, 320.2, false),
    (312.0, 326.1, true),
    (326.0, 302.4, false),
    (356.0, 288.6, true),
    (330.0, 253.2, false),
    (306.0, 205.9, false),
    (284.0, 150.8, false),
    (262.0, 103.5, false),
    (238.0, 77.9, false),
    (214.0, 68.0, false),
];

/// The body, from the neck over the hood, down the far arm, round the legs
/// and back along the arm held out.
const BODY: [Knot; 89] = [
    (166.0, 72.0, true),
    (161.0, 64.1, false),
    (156.0, 46.3, false),
    (158.0, 26.6, false),
    (168.0, 13.0, false),
    (190.0, 5.0, true),
    (204.0, 15.0, false),
    (214.0, 30.6, false),
    (216.0, 48.3, false),
    (211.0, 64.1, false),
    (206.0, 72.0, true),
    (222.0, 75.9, false),
    (243.0, 81.8, false),
    (258.0, 95.6, false),
    (265.0, 117.3, false),
    (270.0, 140.9, false),
    (278.0, 160.6, false),
    (284.0, 178.3, true),
    (278.0, 182.3, false),
    (281.0, 194.1, false),
    (281.0, 207.9, false),
    (275.0, 219.7, false),
    (268.0, 221.7, false),
    (261.0, 211.8, false),
    (259.0, 198.0, false),
    (261.0, 184.2, true),
    (254.0, 184.2, true),
    (246.0, 162.6, false),
    (239.0, 140.9, false),
    (230.0, 121.2, true),
    (227.0, 144.8, false),
    (219.0, 172.4, false),
    (214.0, 188.2, false),
    (220.0, 213.8, false),
    (231.0, 245.3, true),
    (219.0, 249.2, true),
    (219.0, 274.9, false),
    (216.0, 302.4, true),
    (222.0, 302.4, true),
    (219.0, 328.1, false),
    (222.0, 343.8, false),
    (238.0, 353.7, false),
    (246.0, 364.5, true),
    (222.0, 367.4, false),
    (202.0, 365.5, true),
    (201.0, 337.9, false),
    (199.0, 303.4, true),
    (203.0, 302.4, true),
    (198.0, 278.8, false),
    (188.0, 251.2, true),
    (178.0, 278.8, false),
    (170.0, 302.4, true),
    (174.0, 304.4, true),
    (169.0, 337.9, false),
    (167.0, 365.5, true),
    (146.0, 367.4, false),
    (122.0, 364.5, true),
    (129.0, 353.7, false),
    (146.0, 343.8, false),
    (150.0, 328.1, false),
    (149.0, 302.4, true),
    (155.0, 302.4, true),
    (154.0, 274.9, false),
    (155.0, 249.2, true),
    (142.0, 245.3, true),
    (153.0, 213.8, false),
    (160.0, 188.2, false),
    (154.0, 172.4, false),
    (147.0, 144.8, false),
    (144.0, 123.2, true),
    (128.0, 123.2, false),
    (108.0, 133.0, false),
    (84.0, 146.8, true),
    (76.0, 125.1, false),
    (64.0, 101.5, true),
    (54.0, 96.6, false),
    (44.0, 93.6, false),
    (32.0, 89.7, false),
    (22.0, 80.8, false),
    (17.0, 70.0, false),
    (21.0, 61.1, false),
    (30.0, 60.1, false),
    (42.0, 68.0, false),
    (56.0, 75.9, false),
    (67.0, 76.9, true),
    (88.0, 79.8, false),
    (112.0, 80.8, false),
    (132.0, 77.9, false),
    (150.0, 74.9, false),
];

/// How one outline is filled and lined.
struct Cloth {
    colour: [f32; 3],
    line: [f32; 3],
    /// Half the line's width, in units.
    width: f32,
    /// How deep the folds are that fan out from the shoulders.
    folds: f32,
}

const CLOAK_CLOTH: Cloth = Cloth {
    colour: [22.0, 34.0, 69.0],
    line: [150.0, 112.0, 52.0],
    width: 0.75,
    folds: 0.17,
};
const BODY_CLOTH: Cloth = Cloth {
    colour: [39.0, 63.0, 120.0],
    line: [196.0, 152.0, 74.0],
    width: 0.9,
    folds: 0.0,
};

/// The outline through `knots`, as short straight lines.
fn outline(knots: &[Knot]) -> Vec<Vec2> {
    const STEPS: usize = 6;
    let n = knots.len();
    let knot = |i: usize| {
        let (x, y, corner) = knots[i % n];
        (Vec2::new(x, y), corner)
    };
    let mut points = Vec::with_capacity(n * STEPS);
    for i in 0..n {
        let ((before, _), (a, a_corner)) = (knot(i + n - 1), knot(i));
        let ((b, b_corner), (after, _)) = (knot(i + 1), knot(i + 2));
        // Straight away from a corner; elsewhere the way its neighbours lie.
        let straight = (b - a) * 0.8;
        let out = if a_corner {
            straight
        } else {
            (b - before) / 2.0
        };
        let into = if b_corner {
            straight
        } else {
            (after - a) / 2.0
        };
        points.extend((0..STEPS).map(|s| {
            let t = s as f32 / STEPS as f32;
            let (t2, t3) = (t * t, t * t * t);
            a * (2.0 * t3 - 3.0 * t2 + 1.0)
                + out * (t3 - 2.0 * t2 + t)
                + b * (3.0 * t2 - 2.0 * t3)
                + into * (t3 - t2)
        }));
    }
    points
}

/// How far `p` is outside `outline`, in units; inside it is below 0.
fn outside(outline: &[Vec2], p: Vec2) -> f32 {
    let mut nearest = f32::MAX;
    let mut inside = false;
    let mut a = outline[outline.len() - 1];
    for &b in outline {
        let (side, to) = (b - a, p - a);
        let along = (to.dot(side) / side.length_squared().max(1e-9)).clamp(0.0, 1.0);
        nearest = nearest.min((to - side * along).length_squared());
        if (a.y <= p.y) != (b.y <= p.y) && p.x < a.x + to.y / side.y * side.x {
            inside = !inside;
        }
        a = b;
    }
    let d = nearest.sqrt();
    if inside { -d } else { d }
}

/// A speck of the cloth's grain, -0.5 to 0.5, for each few texels.
fn grain(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0xC2B2_AE35);
    (h >> 16) as f32 / 65536.0 - 0.5
}

/// Lays `colour` over `under` (straight colour, then alpha) at `alpha`.
fn over(under: &mut [f32; 4], colour: [f32; 3], alpha: f32) {
    let all = alpha + under[3] * (1.0 - alpha);
    if all <= 0.0 {
        return;
    }
    let held = under[3];
    for (u, c) in under.iter_mut().zip(colour) {
        *u = (c * alpha + *u * held * (1.0 - alpha)) / all;
    }
    under[3] = all;
}

impl Cloth {
    /// Lays this cloth over `under` at `p`, `d` outside its outline.
    fn lay(&self, under: &mut [f32; 4], p: Vec2, d: f32) {
        // Soft and dark round the outside.
        if d > 0.0 {
            over(under, [8.0; 3], (3.2 - d).clamp(0.0, 1.0) * 0.65);
        }
        let edge = (1.0 + d / 9.0).clamp(0.0, 1.0);
        let fan = (p.x - 190.0) / (40.0 + p.y * 0.42);
        let fold = (fan * 17.0 + (p.y / 60.0).sin() * 0.5).sin();
        let light = (1.0 - 0.38 * edge * edge)
            * (1.0 + self.folds * ((p.y - 70.0) / 150.0).clamp(0.0, 1.0) * fold)
            * (1.0 + 0.05 * grain((p.x / 3.0) as i32, (p.y / 3.0) as i32))
            * (1.0 + 0.05 * (p.x * 2.6).sin() * (p.y * 2.6).sin())
            * (1.1 - 0.28 * p.y / SIDE);
        let fill = (0.5 - d * 1.3).clamp(0.0, 1.0);
        over(under, self.colour.map(|c| c * light), fill);
        let line = (self.width + 0.5 - (d + 0.3).abs() * 1.3).clamp(0.0, 1.0);
        over(under, self.line, line);
    }
}

/// The picture, as whole layers, row by row.
pub fn layers() -> Vec<Image> {
    let shapes = [(outline(&CLOAK), CLOAK_CLOTH), (outline(&BODY), BODY_CLOTH)];
    let shapes = &shapes;
    std::thread::scope(|scope| {
        let hands: Vec<_> = (0..LAYERS)
            .map(|i| scope.spawn(move || layer(shapes, i % 2, i / 2)))
            .collect();
        hands
            .into_iter()
            .map(|h| h.join().expect("painting the doll panicked"))
            .collect()
    })
}

/// The layer `col` across and `row` down.
fn layer(shapes: &[(Vec<Vec2>, Cloth)], col: u32, row: u32) -> Image {
    // Most of the picture is far from any line, so whole blocks of it are
    // measured from their middle first.
    const BLOCK: u32 = 8;
    const BLOCKS: u32 = SIZE / BLOCK;
    let at = |tile: u32, texel: f32| ((tile * INNER) as f32 + texel - SHARED as f32) * TEXEL;
    let far: Vec<Vec<f32>> = shapes
        .iter()
        .map(|(line, _)| {
            (0..BLOCKS * BLOCKS)
                .map(|b| {
                    let middle = |n: u32| (n * BLOCK + BLOCK / 2) as f32;
                    let p = Vec2::new(at(col, middle(b % BLOCKS)), at(row, middle(b / BLOCKS)));
                    outside(line, p)
                })
                .collect()
        })
        .collect();
    Image::from_fn(SIZE, SIZE, |x, y| {
        let p = Vec2::new(at(col, x as f32 + 0.5), at(row, y as f32 + 0.5));
        let mut texel = [8.0, 8.0, 8.0, 0.0];
        for ((line, cloth), far) in shapes.iter().zip(&far) {
            let near = far[(y / BLOCK * BLOCKS + x / BLOCK) as usize];
            let clear = REACH + BLOCK as f32 * TEXEL;
            let d = if near.abs() > clear {
                near
            } else {
                outside(line, p)
            };
            cloth.lay(&mut texel, p, d);
        }
        let [r, g, b, a] = texel;
        [r, g, b, a * 255.0].map(|v| v.round().clamp(0.0, 255.0) as u8)
    })
}

/// The doll of `race` over `r`, which should be square.
pub fn draw(ui: &mut Ui, _race: Race, r: Rect) {
    let (w, h) = (r.w / 2.0, r.h / 2.0);
    let (lo, hi) = (
        SHARED as f32 / SIZE as f32,
        (SIZE - SHARED) as f32 / SIZE as f32,
    );
    for i in 0..LAYERS {
        let (x, y) = (r.x + (i % 2) as f32 * w, r.y + (i / 2) as f32 * h);
        let uv = [lo, lo, hi, hi];
        ui.picture([x, y, w, h], trim::doll_layer() + i, uv, Color::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How solid the picture is at a point of the outlines' square.
    fn alpha(layers: &[Image], x: f32, y: f32) -> u8 {
        let (tx, ty) = ((x / TEXEL) as u32, (y / TEXEL) as u32);
        let (col, row) = (tx / INNER, ty / INNER);
        layers[(row * 2 + col) as usize].get(tx % INNER + SHARED, ty % INNER + SHARED)[3]
    }

    #[test]
    fn it_is_a_whole_figure_clear_of_the_picture_s_edge() {
        let layers = layers();
        assert_eq!(layers.len(), LAYERS as usize);
        for i in 0..SIDE as u32 {
            let i = i as f32 + 0.5;
            for (x, y) in [(i, 0.4), (i, SIDE - 0.4), (0.4, i), (SIDE - 0.4, i)] {
                assert_eq!(alpha(&layers, x, y), 0, "cut off at {x}, {y}");
            }
        }
        // One piece, with nothing missing in the middle of it.
        for y in 10..240 {
            assert_eq!(alpha(&layers, 187.0, y as f32), 255, "a hole at {y}");
        }
    }

    #[test]
    fn its_layers_agree_where_they_meet() {
        let layers = layers();
        for t in 0..SIZE {
            for s in 0..2 * SHARED {
                let (near, far) = (INNER + s, s);
                for (a, b) in [(0, 1), (2, 3)] {
                    assert_eq!(layers[a].get(near, t), layers[b].get(far, t));
                }
                for (a, b) in [(0, 2), (1, 3)] {
                    assert_eq!(layers[a].get(t, near), layers[b].get(t, far));
                }
            }
        }
    }

    #[test]
    fn it_has_a_part_under_every_cell_worn_on_the_body() {
        use crate::{
            inventory_ui::{DESIGN_H, DESIGN_W, DOLL_PICTURE, Layout},
            items::Slot,
        };
        let layers = layers();
        let l = Layout::new(DESIGN_W, DESIGN_H);
        for slot in Slot::ALL {
            let cell = l.equipment[slot.index()];
            let steps = 0..cell.w as u32;
            let solid = steps
                .clone()
                .flat_map(|x| steps.clone().map(move |y| (x, y)))
                .filter(|&(x, y)| {
                    let (x, y) = (
                        cell.x - DOLL_PICTURE.x + x as f32,
                        cell.y - DOLL_PICTURE.y + y as f32,
                    );
                    let inside = (0.0..SIDE).contains(&x) && (0.0..SIDE).contains(&y);
                    inside && alpha(&layers, x, y) == 255
                })
                .count() as f32
                / (cell.w * cell.w);
            let on_the_body = !matches!(
                slot,
                Slot::Neck | Slot::RingLeft | Slot::RingRight | Slot::Trinket | Slot::OffHand
            );
            if on_the_body {
                assert!(solid > 0.2, "{slot:?} is over {solid} of the doll");
            }
        }
    }
}
