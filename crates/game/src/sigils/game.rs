//! The game's own mark.

use crate::relief::*;

const SPARK: Finish = light([250, 150, 50], [255, 226, 140]);

/// Where the fire burns, which lights the wall behind it.
const FIRE: (f32, f32) = (50.0, 42.0);

/// A square with its corners taken off, `edge` in from the picture's own.
fn square(edge: f32, corner: f32) -> Shape {
    let (a, b) = (edge, 100.0 - edge);
    plate(&[
        (a + corner, a), (b - corner, a), (b, a + corner), (b, b - corner), (b - corner, b),
        (a + corner, b), (a, b - corner), (a, a + corner),
    ])
}

/// The blocks of the wall, warm and bright by the fire and black away from
/// it.
fn wall() -> Vec<Piece> {
    let rows: [(f32, f32, &[f32]); 5] = [
        (8.0, 24.0, &[8.0, 33.0, 64.0, 92.0]),
        (24.0, 41.0, &[8.0, 20.0, 50.0, 80.0, 92.0]),
        (41.0, 58.0, &[8.0, 31.0, 67.0, 92.0]),
        (58.0, 75.0, &[8.0, 22.0, 48.0, 77.0, 92.0]),
        (75.0, 92.0, &[8.0, 35.0, 66.0, 92.0]),
    ];
    let mut blocks = vec![square(7.0, 3.0).flat(0.5, DARK)];
    for (top, foot, joints) in rows {
        for ends in joints.windows(2) {
            let (left, right) = (ends[0] + 0.9, ends[1] - 0.9);
            let (x, y) = ((left + right) / 2.0, (top + foot) / 2.0);
            let far = ((x - FIRE.0).powi(2) + (y - FIRE.1).powi(2)).sqrt();
            let warm = (1.0 - far / 56.0).clamp(0.0, 1.0);
            let hue = |cold: f32, hot: f32| (cold + (hot - cold) * warm) as u8;
            blocks.push(
                plate(&[
                    (left, top + 0.9), (right, top + 0.9), (right, foot - 0.9), (left, foot - 0.9),
                ])
                .domed(3.2, STONE)
                .dyed([hue(66.0, 148.0), hue(62.0, 98.0), hue(62.0, 54.0)])
                .shaded(0.1 + 0.75 * warm * warm),
            );
        }
    }
    blocks
}

/// A torch burning in the dark, in a brass frame.
pub fn torch() -> Vec<Piece> {
    let mut pieces = wall();
    pieces.extend([
        // The haft.
        plate(&[(45.0, 62.0), (57.0, 62.0), (54.5, 97.0), (47.0, 97.0)]).domed(6.0, WOOD),
        fire(50.5, 63.0, 55.0, 15.0, 8),
        // Sparks off it.
        stroke(&[(33.0, 27.0, 1.2), (35.0, 22.0, 0.3)]).lit(SPARK),
        stroke(&[(67.0, 22.0, 1.4), (65.5, 16.5, 0.3)]).lit(SPARK),
        // The iron cup that holds it, ribbed and banded.
        plate(&[(37.0, 62.0), (64.0, 62.0), (57.0, 81.0), (45.0, 81.0)]).domed(7.0, IRON),
        stroke(&[(43.0, 63.0, 1.6), (47.0, 80.0, 1.3)]).domed(1.6, IRON).shaded(1.5),
        stroke(&[(50.8, 63.0, 1.7), (51.0, 80.0, 1.4)]).domed(1.6, IRON).shaded(1.5),
        stroke(&[(58.5, 63.0, 1.6), (55.0, 80.0, 1.3)]).domed(1.6, IRON).shaded(1.2),
        stroke(&[(35.0, 62.0, 2.8), (50.5, 63.0, 3.3), (66.0, 62.0, 2.8)])
            .domed(3.0, IRON)
            .shaded(1.6),
        stroke(&[(44.5, 81.0, 2.6), (57.5, 81.0, 2.6)]).domed(2.6, BRASS),
        // The frame: iron without, brass within.
        square(1.0, 8.0).less(square(8.0, 5.0)).domed(3.0, IRON).shaded(0.8),
        square(4.0, 7.0).less(square(9.5, 4.0)).domed(2.8, BRASS).shaded(1.15),
    ]);
    // A bracket and its rivet at each corner.
    pieces.push(
        mixed(&[
            (1.5, 9.0, true), (9.0, 1.5, true), (25.0, 1.5, true), (22.0, 10.5, true),
            (14.0, 14.0, false), (10.5, 22.0, true), (1.5, 25.0, true),
        ])
        .round(4, 50.0, 50.0)
        .domed(2.4, BRASS),
    );
    pieces.push(disc(8.6, 8.6, 2.9).round(4, 50.0, 50.0).domed(2.8, STEEL).shaded(0.8));
    pieces
}
