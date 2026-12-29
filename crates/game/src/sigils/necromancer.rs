//! The Necromancer's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// Black cloth, as the dead are put away in.
const SHROUD: [u8; 3] = [54, 48, 62];
/// Grave earth.
const EARTH: [u8; 3] = [74, 54, 38];

/// A skull facing out of the picture.
struct Skull {
    /// Between its eyes, and how many units its sixty across are drawn to.
    at: (f32, f32),
    size: f32,
    /// Degrees it leans, with the clock.
    lean: f32,
    /// How far its jaw hangs, if it has one.
    jaw: Option<f32>,
    tone: f32,
    /// What burns in its eyes.
    eyes: Option<Finish>,
}

impl Skull {
    fn pieces(&self) -> Vec<Piece> {
        let ((x, y), k, tone) = (self.at, self.size / 60.0, self.tone);
        let round = |points: &[(f32, f32)], side: f32| {
            let points: Vec<_> =
                points.iter().map(|p| (x + side * p.0 * k, y + p.1 * k)).collect();
            soft(&points).turned(self.lean, x, y)
        };
        let line = |knots: &[(f32, f32, f32)], side: f32| {
            let knots: Vec<_> =
                knots.iter().map(|p| (x + side * p.0 * k, y + p.1 * k, p.2 * k)).collect();
            stroke(&knots).turned(self.lean, x, y)
        };
        // From half of it, top to foot, the two halves of one whole.
        let whole = |half: &[(f32, f32)]| {
            let other = half.iter().rev().map(|p| (-p.0, p.1));
            round(&half.iter().copied().chain(other).collect::<Vec<_>>(), 1.0)
        };
        let rounds = |points: &[(f32, f32)]| round(points, 1.0).and(round(points, -1.0));
        let lines = |knots: &[(f32, f32, f32)]| line(knots, 1.0).and(line(knots, -1.0));
        let mut pieces = Vec::new();
        if let Some(gap) = self.jaw {
            let low = |points: &[(f32, f32)]| -> Vec<(f32, f32)> {
                points.iter().map(|p| (p.0, p.1 + gap)).collect()
            };
            pieces.extend([
                round(&[(-20.0, 14.0), (20.0, 14.0), (16.0, 44.0 + gap), (-16.0, 44.0 + gap)], 1.0)
                    .flat(1.0, DARK),
                rounds(&[(28.0, 8.0), (27.0, 28.0 + gap), (19.0, 42.0 + gap), (13.0, 34.0 + gap),
                    (18.0, 18.0)])
                .and(whole(&[(12.0, 38.0 + gap), (20.0, 42.0 + gap), (13.0, 51.0 + gap)]))
                .domed(6.0 * k, BONE)
                .shaded(0.72 * tone),
                round(&low(&[(-14.0, 32.0), (0.0, 31.0), (14.0, 32.0), (13.0, 41.0),
                    (-13.0, 41.0)]), 1.0)
                    .domed(3.0 * k, BONE)
                    .shaded(0.8 * tone),
                lines(&[(4.2, 30.0 + gap, 0.9), (4.0, 41.0 + gap, 0.6)])
                    .and(lines(&[(9.6, 30.0 + gap, 0.9), (9.0, 41.0 + gap, 0.6)]))
                    .cut(),
            ]);
        }
        pieces.extend([
            whole(&[
                (6.0, -39.0), (19.0, -34.0), (28.0, -22.0), (30.0, -6.0), (26.0, 3.0), (30.0, 9.0),
                (28.0, 18.0), (18.0, 23.0), (15.0, 32.0),
            ])
            .domed(15.0 * k, BONE)
            .shaded(0.86 * tone),
            // The upper teeth.
            round(&[(-15.0, 25.0), (0.0, 23.0), (15.0, 25.0), (13.0, 37.0), (0.0, 39.0),
                (-13.0, 37.0)], 1.0)
                .domed(3.4 * k, BONE)
                .shaded(0.95 * tone),
            line(&[(0.0, 27.0, 0.5), (0.0, 41.0, 1.1)], 1.0)
                .and(lines(&[(5.2, 27.0, 0.5), (5.0, 41.0, 1.1)]))
                .and(lines(&[(10.2, 27.0, 0.5), (9.6, 41.0, 1.1)]))
                .cut(),
            rounds(&[(24.0, -3.0), (14.0, -3.0), (4.0, 4.0), (4.5, 11.0), (13.0, 16.0),
                (22.0, 11.0)])
                .hole(),
            rounds(&[(0.0, 9.0), (3.6, 14.0), (5.6, 21.0), (2.0, 22.0), (-1.0, 19.0)]).hole(),
            // Cheekbones and brow.
            lines(&[(28.0, 8.0, 2.4), (22.0, 17.6, 3.4), (12.0, 20.6, 1.4)])
                .domed(3.6 * k, BONE)
                .shaded(0.95 * tone),
            lines(&[(27.0, -5.0, 2.4), (15.0, -7.0, 4.4), (3.0, 1.6, 3.2)])
                .domed(4.4 * k, BONE)
                .shaded(tone),
        ]);
        if let Some(fire) = self.eyes {
            pieces.push(rounds(&[(18.0, 4.6), (12.0, 6.0), (8.4, 9.4), (13.0, 9.0)]).lit(fire));
        }
        pieces
    }
}

/// A skull sunk in the shadow of a heavy peaked cowl, the lip of it turned
/// back thick, and a soul in the brass that clasps it under the jaw.
pub fn emblem() -> Vec<Piece> {
    let opening = || {
        mixed(&[
            (50.0, 15.0, true), (60.0, 23.0, false), (70.0, 36.0, false), (75.0, 52.0, false),
            (75.0, 70.0, false), (71.0, 86.0, false), (66.0, 100.0, true), (34.0, 100.0, true),
            (29.0, 86.0, false), (25.0, 70.0, false), (25.0, 52.0, false), (30.0, 36.0, false),
            (40.0, 23.0, false),
        ])
    };
    let sockets = || {
        mixed(&[
            (30.4, 49.0, false), (38.6, 49.4, false), (47.0, 55.6, true), (46.0, 62.0, false),
            (39.4, 65.6, false), (32.4, 61.6, false),
        ])
        .mirrored()
    };
    let nose = || {
        mixed(&[
            (50.0, 59.0, true), (53.8, 65.0, false), (55.6, 71.4, false), (50.0, 69.0, true),
            (44.4, 71.4, false), (46.2, 65.0, false),
        ])
    };
    let mantle = || {
        soft(&[
            (50.0, 36.0), (80.0, 51.0), (92.0, 64.0), (97.5, 82.0), (98.5, 104.0), (1.5, 104.0),
            (2.5, 82.0), (8.0, 64.0), (20.0, 51.0),
        ])
        .within(plate(&[
            (0.0, 0.0), (100.0, 0.0), (100.0, 90.0), (93.0, 94.5), (90.0, 92.5), (85.0, 95.0),
            (76.0, 98.5), (72.0, 95.5), (50.0, 99.0), (30.0, 95.0), (22.0, 98.5), (16.0, 94.0),
            (9.0, 96.0), (6.0, 92.0), (0.0, 94.0),
        ]))
    };
    let fold = |knots: &[(f32, f32, f32)], tone: f32| {
        stroke(knots).mirrored().ridged(CLOTH).dyed(SHROUD).shaded(tone)
    };
    let tooth = |points: &[(f32, f32)], tone: f32| {
        plate(points).mirrored().domed(2.4, BONE).shaded(tone)
    };
    vec![
        // The mantle on its shoulders, in folds down to a ragged hem.
        mantle().domed(6.0, CLOTH).dyed(SHROUD).shaded(0.72),
        fold(&[(81.0, 56.0, 0.4), (89.0, 70.0, 3.6), (91.5, 86.0, 5.2), (92.0, 108.0, 6.0)], 1.0)
            .inlaid(),
        fold(&[(72.0, 80.0, 2.0), (75.0, 91.0, 4.4), (78.0, 108.0, 6.4)], 1.0).inlaid(),
        opening().less(plate(&[(0.0, 74.0), (50.0, 91.0), (100.0, 74.0), (100.0, 110.0),
            (0.0, 110.0)])).flat(1.0, DARK),
        fold(&[(22.0, 75.0, 2.6), (36.0, 85.0, 3.0), (50.0, 90.0, 3.2)], 0.8),
        // The jaw, hung a little open.
        mixed(&[
            (30.6, 60.0, false), (33.4, 76.0, false), (38.0, 86.0, true), (45.0, 90.0, false),
            (55.0, 90.0, false), (62.0, 86.0, true), (66.6, 76.0, false), (69.4, 60.0, false),
            (62.6, 72.0, false), (61.4, 81.0, true), (50.0, 79.4, false), (38.6, 81.0, true),
            (37.4, 72.0, false),
        ])
        .domed(4.4, BONE)
        .shaded(0.66),
        [2.3, 6.6, 10.2]
            .into_iter()
            .map(|x| stroke(&[(50.0 + x, 78.0, 0.6), (50.0 + x * 0.94, 84.6, 0.3)]).mirrored())
            .reduce(Shape::and)
            .expect("there are teeth")
            .cut(),
        // The upper teeth, set up into the skull.
        tooth(&[(45.2, 68.0), (49.8, 68.0), (49.6, 78.0), (45.7, 78.2)], 0.92),
        tooth(&[(41.0, 68.0), (45.0, 68.0), (45.1, 78.2), (41.8, 78.6)], 0.84),
        tooth(&[(37.4, 67.0), (40.8, 67.0), (41.2, 78.6), (39.0, 79.0)], 0.74),
        mixed(&[
            (50.0, 22.0, false), (62.0, 26.0, false), (70.0, 37.0, false), (70.0, 48.0, false),
            (72.0, 56.0, false), (69.0, 65.0, false), (63.0, 69.0, true), (61.4, 73.0, false),
            (50.0, 74.4, false), (38.6, 73.0, false), (37.0, 69.0, true), (31.0, 65.0, false),
            (28.0, 56.0, false), (30.0, 48.0, false), (30.0, 37.0, false), (38.0, 26.0, false),
        ])
        .domed(12.0, BONE)
        .shaded(0.72),
        sockets().flat(1.0, DARK),
        sockets().hole(),
        nose().hole(),
        // Cheekbones and a heavy brow.
        mixed(&[
            (28.0, 53.0, true), (31.6, 61.0, false), (37.6, 66.0, false), (43.4, 66.4, true),
            (40.6, 69.6, false), (35.0, 71.6, false), (29.0, 65.0, false),
        ])
        .mirrored()
        .domed(3.4, BONE)
        .shaded(0.95),
        mixed(&[
            (28.6, 44.6, false), (38.0, 43.0, false), (46.0, 47.6, false), (50.0, 47.0, true),
            (50.0, 61.0, true), (47.0, 57.4, false), (39.4, 52.4, false), (28.6, 51.4, true),
        ])
        .mirrored()
        .domed(4.6, BONE)
        .shaded(0.92),
        // The cowl's shade.
        oval(50.0, 45.0, 42.0, 50.0).less(oval(51.0, 86.0, 27.0, 40.0)).shadow(15.0),
        // The cowl itself, over it all.
        mixed(&[
            (50.0, 1.0, true), (59.0, 8.0, false), (74.0, 20.0, false), (84.0, 37.0, false),
            (88.0, 56.0, false), (86.0, 71.0, false), (74.0, 86.0, true), (26.0, 86.0, true),
            (14.0, 72.0, false), (12.0, 56.0, false), (16.0, 37.0, false), (26.0, 20.0, false),
            (41.0, 8.0, false),
        ])
        .less(opening())
        .domed(9.0, CLOTH)
        .dyed(SHROUD)
        .shaded(0.95),
        // A broad fold, and the lip turned back.
        fold(&[(60.0, 11.0, 0.3), (77.0, 29.0, 3.4), (84.0, 50.0, 5.0), (82.0, 68.0, 4.6),
            (74.0, 83.0, 1.4)], 1.1)
        .inlaid(),
        fold(&[(50.0, 11.0, 4.8), (62.0, 20.0, 5.2), (73.0, 36.0, 5.4), (78.0, 53.0, 5.6),
            (77.4, 69.0, 5.0), (73.0, 83.0, 3.0)], 1.45),
        // The clasp, and the chain it hangs by.
        [0.0, 1.0, 2.0, 3.0, 4.0]
            .into_iter()
            .map(|i| put(oval(0.0, 0.0, 2.6, 1.7), 25.0, (28.0 + i * 4.2, 83.0 + i * 1.96)))
            .reduce(Shape::and)
            .expect("there are links")
            .mirrored()
            .domed(1.6, BRASS),
        disc(25.6, 81.0, 4.6).mirrored().domed(2.0, BRASS),
        disc(25.6, 81.0, 2.4).mirrored().domed(2.4, BRASS).shaded(1.2),
        plate(&[(50.0, 85.6), (56.4, 92.0), (50.0, 99.0), (43.6, 92.0)]).ridged(BRASS).shaded(1.2),
        plate(&[(50.0, 89.0), (53.0, 92.0), (50.0, 95.4), (47.0, 92.0)]).lit(SOUL).shaded(0.8),
    ]
}

/// A leaning headstone under hoarfrost, ice hung from its shoulders and the
/// cold alight in the cross cut into it.
pub fn grave_cold() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-8.0, 50.0, 90.0).moved(0.0, 2.0);
    vec![
        lean(mixed(&[
            (28.0, 92.0, true), (28.0, 36.0, false), (37.0, 14.0, false), (56.0, 6.0, false),
            (76.0, 13.0, false), (88.0, 36.0, false), (89.0, 92.0, true),
        ]))
        .flat(2.0, STONE)
        .shaded(0.4),
        lean(mixed(&[
            (18.0, 88.0, true), (19.0, 36.0, false), (28.0, 14.0, false), (48.0, 5.0, false),
            (67.0, 14.0, false), (77.0, 36.0, false), (78.0, 93.0, true),
        ]))
        .domed(4.0, STONE)
        .shaded(0.8),
        lean(plate(&[
            (43.0, 31.0), (53.0, 31.0), (53.0, 42.0), (65.0, 42.0), (65.0, 51.6), (53.0, 51.6),
            (52.4, 78.0), (43.6, 78.0), (43.0, 51.6), (31.0, 51.6), (31.0, 42.0), (43.0, 42.0),
        ]))
        .lit(FROST),
        // The rime on it, run down into icicles.
        lean(mixed(&[
            (15.0, 34.0, false), (18.0, 20.0, false), (30.0, 5.0, false), (52.0, 1.0, false),
            (76.0, 7.0, false), (91.0, 27.0, false), (93.0, 52.0, true), (87.0, 34.0, false),
            (81.0, 27.0, false), (77.0, 58.0, true), (71.0, 27.0, false), (65.0, 17.0, false),
            (59.0, 31.0, true), (54.0, 15.0, false), (47.0, 13.0, false), (39.0, 34.0, true),
            (35.0, 18.0, false), (30.0, 22.0, false), (25.0, 60.0, true), (22.0, 36.0, false),
            (16.0, 72.0, true),
        ]))
        .domed(4.0, ICE)
        .shaded(1.05),
        soft(&[
            (4.0, 95.0), (12.0, 87.0), (26.0, 89.0), (38.0, 86.0), (56.0, 89.0), (76.0, 85.0),
            (92.0, 89.0), (97.0, 95.0), (70.0, 97.0), (30.0, 97.0),
        ])
        .domed(5.0, ICE)
        .shaded(0.8),
    ]
}

/// A hand bell swung over, rung for the dead, and the cold light of them
/// under it.
pub fn last_rites() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(24.0, 50.0, 50.0);
    vec![
        lean(stroke(&[(50.0, 7.0, 6.6), (50.0, 16.0, 4.8), (50.0, 30.0, 5.4)])).domed(5.0, WOOD),
        lean(disc(50.0, 4.0, 6.4)).domed(5.0, BRASS),
        lean(oval(50.0, 79.0, 37.0, 13.0)).domed(4.0, BRASS).shaded(0.8),
        lean(oval(50.0, 80.0, 30.0, 9.0)).lit(SOUL),
        lean(stroke(&[(50.0, 70.0, 3.0), (54.0, 86.0, 3.4)])).domed(3.0, IRON).shaded(0.8),
        lean(disc(55.0, 91.0, 8.6)).domed(8.0, IRON).shaded(1.4),
        lean(mixed(&[
            (38.0, 26.0, false), (50.0, 23.0, false), (62.0, 26.0, false), (70.0, 40.0, false),
            (74.0, 60.0, false), (87.0, 77.0, true), (50.0, 69.0, false), (13.0, 77.0, true),
            (26.0, 60.0, false), (30.0, 40.0, false),
        ]))
        .domed(18.0, BRASS)
        .shaded(1.05),
        lean(stroke(&[(27.0, 58.0, 1.0), (50.0, 54.0, 1.3), (73.0, 58.0, 1.0)])
            .and(stroke(&[(32.0, 36.0, 1.0), (50.0, 33.0, 1.3), (68.0, 36.0, 1.0)])))
        .cut(),
        lean(stroke(&[(39.0, 26.0, 3.2), (50.0, 23.0, 3.6), (61.0, 26.0, 3.2)])).domed(3.0, BRASS),
        // Cracked, from the lip up.
        lean(stroke(&[(30.0, 76.0, 1.8), (35.0, 65.0, 1.5), (31.0, 57.0, 1.2), (37.0, 46.0, 0.3)]))
            .cut(),
    ]
}

/// A well under its windlass, and a glint of mana far down in the black of it.
pub fn black_well() -> Vec<Piece> {
    vec![
        stroke(&[(20.0, 62.0, 5.4), (18.0, 8.0, 4.8)]).domed(4.4, WOOD).shaded(0.8),
        stroke(&[(80.0, 62.0, 5.4), (82.0, 8.0, 4.8)]).domed(4.4, WOOD).shaded(0.6),
        stroke(&[(5.0, 17.0, 5.0), (50.0, 19.0, 6.0), (95.0, 15.0, 5.0)]).domed(5.0, WOOD)
            .shaded(0.85),
        soft(&[
            (7.0, 58.0), (93.0, 58.0), (89.0, 82.0), (74.0, 93.0), (50.0, 97.0), (26.0, 93.0),
            (11.0, 82.0),
        ])
        .domed(9.0, STONE)
        .shaded(0.6),
        stroke(&[(9.0, 76.0, 1.1), (30.0, 83.5, 1.2), (50.0, 85.0, 1.2), (70.0, 83.5, 1.2),
            (91.0, 76.0, 1.1)])
        .and(stroke(&[(34.0, 68.0, 1.1), (34.0, 84.0, 1.1)]))
        .and(stroke(&[(62.0, 68.0, 1.1), (62.0, 84.0, 1.1)]))
        .and(stroke(&[(20.0, 80.0, 1.1), (22.0, 95.0, 1.1)]))
        .and(stroke(&[(46.0, 85.0, 1.1), (46.0, 98.0, 1.1)]))
        .and(stroke(&[(78.0, 82.0, 1.1), (76.0, 95.0, 1.1)]))
        .cut(),
        oval(50.0, 56.0, 46.0, 21.0).domed(6.0, STONE).shaded(1.1),
        stroke(&[(10.0, 46.0, 1.1), (20.0, 51.0, 1.1)])
            .and(stroke(&[(22.0, 74.0, 1.1), (29.0, 65.0, 1.1)]))
            .and(stroke(&[(34.0, 36.0, 1.1), (38.0, 44.0, 1.1)]))
            .and(stroke(&[(74.0, 76.0, 1.1), (69.0, 66.0, 1.1)]))
            .and(stroke(&[(90.0, 46.0, 1.1), (80.0, 51.0, 1.1)]))
            .and(stroke(&[(48.0, 80.0, 1.1), (49.0, 68.0, 1.1)]))
            .cut(),
        oval(50.0, 56.0, 35.0, 14.0).hole(),
        oval(50.0, 56.0, 34.0, 13.4).flat(0.5, DARK),
        oval(50.0, 61.0, 17.0, 4.6).lit(FROST),
        stroke(&[(50.0, 20.0, 2.6), (50.0, 60.0, 2.4)]).domed(2.0, BONE).shaded(0.7),
        stroke(&[(42.0, 12.0, 2.4), (43.0, 26.0, 2.4)])
            .and(stroke(&[(48.4, 12.0, 2.4), (49.4, 26.0, 2.4)]))
            .and(stroke(&[(54.8, 12.0, 2.4), (55.8, 26.0, 2.4)]))
            .domed(2.0, BONE)
            .shaded(0.7),
    ]
}

/// A skull from the side, its jaws wide, and the long forked tongue it still
/// speaks with.
pub fn black_tongue() -> Vec<Piece> {
    vec![
        soft(&[(38.0, 50.0), (74.0, 48.0), (68.0, 74.0), (48.0, 82.0)]).flat(1.0, DARK),
        // The jaw, swung down from its hinge.
        soft(&[
            (76.0, 44.0), (85.0, 52.0), (82.0, 72.0), (70.0, 90.0), (54.0, 97.0), (45.0, 94.0),
            (47.0, 87.0), (60.0, 82.0), (68.0, 70.0), (69.0, 52.0),
        ])
        .domed(6.0, BONE)
        .shaded(0.7),
        stroke(&[(47.0, 84.0, 3.0), (48.0, 92.0, 2.8)])
            .and(stroke(&[(55.0, 80.0, 3.0), (57.0, 88.0, 2.8)]))
            .and(stroke(&[(62.0, 73.0, 3.0), (65.0, 81.0, 2.8)]))
            .domed(2.6, BONE)
            .shaded(0.9),
        stroke(&[
            (68.0, 60.0, 6.0), (54.0, 66.0, 7.4), (36.0, 66.0, 7.0), (22.0, 74.0, 6.0),
            (14.0, 80.0, 3.6), (3.5, 78.0, 0.4),
        ])
        .and(stroke(&[(30.0, 68.0, 6.0), (20.0, 78.0, 5.0), (17.0, 87.0, 3.4), (22.0, 97.0, 0.4)]))
        .domed(5.0, BLOOD)
        .dyed([58, 34, 66]),
        stroke(&[(62.0, 62.0, 0.3), (50.0, 66.0, 1.3), (36.0, 66.5, 1.2), (25.0, 73.0, 0.3)])
            .cut(),
        soft(&[
            (64.0, 3.0), (84.0, 9.0), (96.0, 25.0), (95.0, 41.0), (85.0, 51.0), (70.0, 51.0),
            (54.0, 55.0), (36.0, 58.0), (27.0, 56.0), (24.0, 49.0), (20.0, 44.0), (27.0, 35.0),
            (28.0, 25.0), (36.0, 11.0), (48.0, 4.0),
        ])
        .domed(18.0, BONE)
        .shaded(0.88),
        stroke(&[(28.5, 54.0, 3.4), (28.5, 63.0, 2.4)])
            .and(stroke(&[(36.0, 55.0, 3.4), (36.0, 64.0, 2.4)]))
            .and(stroke(&[(43.5, 55.0, 3.4), (44.0, 63.0, 2.4)]))
            .and(stroke(&[(51.0, 53.0, 3.4), (51.5, 60.0, 2.4)]))
            .domed(2.8, BONE),
        soft(&[(33.0, 30.0), (46.0, 28.0), (55.0, 35.0), (50.0, 44.0), (39.0, 45.0), (32.0, 38.0)])
            .hole(),
        soft(&[(21.0, 43.0), (28.0, 38.0), (30.0, 46.0), (25.0, 50.0)]).hole(),
        soft(&[(38.0, 36.0), (44.0, 37.0), (50.0, 39.0), (43.0, 40.0)]).lit(VENOM),
        stroke(&[(28.0, 27.0, 2.6), (40.0, 26.0, 4.2), (56.0, 32.0, 2.4)]).domed(3.6, BONE),
        stroke(&[(37.0, 49.0, 2.6), (54.0, 47.0, 3.6), (76.0, 40.0, 2.2)]).domed(3.4, BONE),
        stroke(&[(73.0, 5.0, 0.3), (68.0, 14.0, 1.5), (75.0, 21.0, 1.3), (71.0, 32.0, 0.3)]).cut(),
    ]
}

/// A skull with a brand burning on its brow: the one chosen to get up.
pub fn death_mark() -> Vec<Piece> {
    let mut pieces =
        Skull { at: (50.0, 54.0), size: 74.0, lean: -7.0, jaw: None, tone: 0.8, eyes: None }
            .pieces();
    let lean = |s: Shape| s.turned(-7.0, 50.0, 54.0);
    pieces.extend([
        lean(disc(50.0, 28.0, 13.6).less(disc(50.0, 28.0, 7.6))).lit(RAGE),
        lean(plate(&[(50.0, 4.0), (54.6, 28.0), (50.0, 62.0), (45.4, 28.0)])).lit(RAGE),
    ]);
    pieces
}

/// A cage of ribs burst open, and the light that held it together going out of
/// it every way.
pub fn unbind() -> Vec<Piece> {
    let rib = |y: f32, out: f32, side: f32| {
        let x = |d: f32| 50.0 + side * d;
        stroke(&[
            (x(2.0), y, 3.6), (x(out * 0.45), y - 8.0, 4.8), (x(out * 0.86), y - 4.0, 4.8),
            (x(out), y + 8.0, 4.0), (x(out * 0.96), y + 17.0, 1.4),
        ])
    };
    vec![
        plate(&[
            (50.0, 3.0), (58.0, 30.0), (86.0, 5.0), (70.0, 38.0), (97.0, 42.0), (72.0, 56.0),
            (92.0, 92.0), (60.0, 68.0), (50.0, 97.0), (40.0, 68.0), (8.0, 92.0), (28.0, 56.0),
            (3.0, 42.0), (30.0, 38.0), (14.0, 5.0), (42.0, 30.0),
        ])
        .lit(SOUL),
        stroke(&[(52.0, 10.0, 5.0), (49.0, 40.0, 5.6), (50.0, 66.0, 5.6), (53.0, 91.0, 4.6)])
            .domed(4.6, BONE)
            .shaded(0.7),
        rib(27.0, 31.0, -1.0).domed(4.2, BONE),
        rib(27.0, 31.0, 1.0).domed(4.2, BONE).shaded(0.85),
        rib(47.0, 39.0, -1.0).domed(4.2, BONE),
        // This one has gone.
        stroke(&[(52.0, 47.0, 3.6), (66.0, 40.0, 4.8), (75.0, 40.0, 4.0), (79.0, 37.0, 0.6)])
            .domed(4.2, BONE)
            .shaded(0.85),
        stroke(&[(84.0, 47.0, 0.6), (88.0, 50.0, 4.4), (95.0, 60.0, 4.0), (94.0, 72.0, 1.0)])
            .domed(4.2, BONE)
            .shaded(0.95),
        rib(67.0, 33.0, -1.0).domed(4.2, BONE),
        rib(67.0, 33.0, 1.0).domed(4.2, BONE).shaded(0.85),
        stroke(&[(42.0, 19.0, 1.3), (60.0, 19.0, 1.3)])
            .and(stroke(&[(42.0, 37.0, 1.3), (60.0, 37.0, 1.3)]))
            .and(stroke(&[(42.0, 57.0, 1.3), (60.0, 57.0, 1.3)]))
            .and(stroke(&[(42.0, 78.0, 1.3), (60.0, 78.0, 1.3)]))
            .cut(),
    ]
}

/// An hourglass framed in bone, the dead's own light running through it: a
/// while longer, for them.
pub fn putrid_magic() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(14.0, 50.0, 50.0);
    let post = |x: f32| {
        lean(
            stroke(&[(x, 16.0, 4.4), (x, 50.0, 2.8), (x, 84.0, 4.4)])
                .and(disc(x - 3.0, 17.0, 4.6))
                .and(disc(x + 3.0, 17.0, 4.6))
                .and(disc(x - 3.0, 83.0, 4.6))
                .and(disc(x + 3.0, 83.0, 4.6)),
        )
    };
    let glass = |inset: f32| {
        lean(soft(&[
            (32.0 + inset, 16.0 + inset), (68.0 - inset, 16.0 + inset), (70.0 - inset, 30.0),
            (60.0 - inset, 42.0), (54.0 - inset * 0.4, 50.0), (60.0 - inset, 58.0),
            (70.0 - inset, 70.0), (68.0 - inset, 84.0 - inset), (32.0 + inset, 84.0 - inset),
            (30.0 + inset, 70.0), (40.0 + inset, 58.0), (46.0 + inset * 0.4, 50.0),
            (40.0 + inset, 42.0), (30.0 + inset, 30.0),
        ]))
    };
    vec![
        glass(0.0).domed(5.0, ICE).shaded(0.55),
        glass(3.4).flat(0.6, DARK),
        lean(soft(&[(34.0, 30.0), (50.0, 33.0), (66.0, 29.0), (60.0, 40.0), (51.8, 50.0),
            (52.0, 64.0), (62.0, 72.0), (66.0, 81.0), (34.0, 81.0), (38.0, 72.0), (48.0, 64.0),
            (48.2, 50.0), (40.0, 40.0)]))
        .lit(SOUL),
        post(22.0).domed(4.4, BONE),
        post(78.0).domed(4.4, BONE).shaded(0.75),
        lean(plate(&[(14.0, 8.0), (86.0, 8.0), (84.0, 19.0), (16.0, 19.0)])).domed(4.0, IRON)
            .shaded(1.3),
        lean(plate(&[(16.0, 81.0), (84.0, 81.0), (86.0, 92.0), (14.0, 92.0)])).domed(4.0, IRON)
            .shaded(1.1),
    ]
}

/// A skull that wears a crown, and the cold light of rule in its eyes.
pub fn gravelord() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(8.0, 50.0, 60.0);
    let mut pieces = vec![
        // The far side of the crown.
        lean(plate(&[
            (22.0, 36.0), (30.0, 14.0), (38.0, 26.0), (62.0, 26.0), (70.0, 14.0), (78.0, 36.0),
        ]))
        .flat(1.6, BRASS)
        .shaded(0.4),
    ];
    pieces.extend(
        Skull { at: (50.0, 60.0), size: 60.0, lean: 8.0, jaw: None, tone: 0.85, eyes: Some(SOUL) }
            .pieces(),
    );
    pieces.extend([
        lean(plate(&[
            (15.0, 48.0), (9.0, 14.0), (26.0, 29.0), (33.0, 4.0), (43.0, 27.0), (50.0, 0.0),
            (57.0, 27.0), (62.0, 16.0), (66.0, 13.0), (74.0, 29.0), (91.0, 14.0), (85.0, 48.0),
            (68.0, 53.0), (50.0, 55.0), (32.0, 53.0),
        ]))
        .domed(4.0, BRASS)
        .shaded(1.1),
        lean(stroke(&[(16.0, 38.0, 1.1), (50.0, 44.0, 1.2), (84.0, 38.0, 1.1)])).cut(),
        lean(plate(&[(50.0, 27.0), (56.0, 36.0), (50.0, 46.0), (44.0, 36.0)])).ridged(BLOOD),
    ]);
    pieces
}

/// Three skulls and their spears, where another would have two.
pub fn legion() -> Vec<Piece> {
    let spear = |x: f32, top: f32, foot: f32| {
        [
            stroke(&[(x, top + 14.0, 2.6), (foot, 92.0, 2.6)]).domed(2.6, WOOD).shaded(0.7),
            plate(&[(x, top), (x + 6.5, top + 14.0), (x, top + 25.0), (x - 6.5, top + 14.0)])
                .ridged(STEEL),
        ]
    };
    let skull = |x: f32, y: f32, size: f32, lean: f32, tone: f32| {
        Skull { at: (x, y), size, lean, jaw: None, tone, eyes: None }.pieces()
    };
    let mut pieces = Vec::new();
    pieces.extend(spear(10.0, 6.0, 20.0));
    pieces.extend(spear(90.0, 6.0, 80.0));
    pieces.extend(spear(50.0, 2.0, 50.0));
    pieces.extend(skull(26.0, 50.0, 40.0, -9.0, 0.6));
    pieces.extend(skull(74.0, 50.0, 40.0, 9.0, 0.5));
    pieces.extend(skull(50.0, 65.0, 50.0, 0.0, 1.05));
    pieces
}

/// One dead warrior, great in the shoulder, in a great horned helm.
pub fn champion() -> Vec<Piece> {
    let mut pieces = vec![
        stroke(&[
            (32.0, 32.0, 8.0), (16.0, 34.0, 7.4), (7.0, 22.0, 5.4), (12.0, 5.0, 0.6),
        ])
        .mirrored()
        .domed(7.0, BONE)
        .shaded(0.7),
        stroke(&[(27.0, 22.0, 2.0), (25.0, 33.0, 2.6), (28.0, 42.0, 2.0)]).mirrored()
            .domed(2.4, BRASS),
        // Shoulders.
        soft(&[(36.0, 74.0), (64.0, 74.0), (70.0, 97.0), (30.0, 97.0)]).domed(6.0, IRON)
            .shaded(0.6),
        soft(&[
            (4.0, 92.0), (6.0, 74.0), (18.0, 64.0), (32.0, 68.0), (42.0, 84.0), (40.0, 96.0),
            (10.0, 97.0),
        ])
        .mirrored()
        .domed(9.0, IRON),
        stroke(&[(6.0, 88.0, 2.0), (18.0, 79.0, 2.4), (34.0, 84.0, 2.2), (41.0, 95.0, 1.8)])
            .mirrored()
            .domed(2.4, BRASS),
    ];
    pieces.extend(
        Skull {
            at: (50.0, 47.0), size: 44.0, lean: 0.0, jaw: Some(2.0), tone: 0.8, eyes: Some(SOUL),
        }
        .pieces(),
    );
    pieces.extend([
        mixed(&[
            (50.0, 7.0, false), (64.0, 12.0, false), (74.0, 27.0, false), (76.0, 48.0, false),
            (73.0, 74.0, true), (66.0, 66.0, false), (65.0, 50.0, true), (55.0, 45.0, true),
            (54.0, 60.0, true), (50.0, 65.0, true), (46.0, 60.0, true), (45.0, 45.0, true),
            (35.0, 50.0, true), (34.0, 66.0, false), (27.0, 74.0, true), (24.0, 48.0, false),
            (26.0, 27.0, false), (36.0, 12.0, false),
        ])
        .domed(6.0, IRON)
        .shaded(1.35),
        stroke(&[(25.0, 44.0, 2.4), (36.0, 43.0, 3.2), (50.0, 41.0, 3.4), (64.0, 43.0, 3.2),
            (75.0, 44.0, 2.4)])
        .domed(3.0, BRASS),
        stroke(&[(50.0, 5.0, 2.8), (50.0, 24.0, 3.4), (50.0, 42.0, 3.0)]).domed(3.0, BRASS),
    ]);
    pieces
}

/// A cup held out, brimming, and one more drop to fill it.
pub fn blood_tithe() -> Vec<Piece> {
    vec![
        soft(&[(50.0, 72.0), (57.0, 81.0), (77.0, 89.0), (73.0, 96.0), (27.0, 96.0), (23.0, 89.0),
            (43.0, 81.0)])
        .domed(8.0, BRASS)
        .shaded(0.85),
        disc(50.0, 78.0, 8.0).domed(7.0, BRASS),
        mixed(&[
            (9.0, 44.0, true), (91.0, 44.0, true), (87.0, 58.0, false), (74.0, 70.0, false),
            (50.0, 76.0, false), (26.0, 70.0, false), (13.0, 58.0, false),
        ])
        .domed(16.0, BRASS)
        .shaded(1.05),
        stroke(&[(13.0, 60.0, 1.0), (32.0, 66.0, 1.3), (50.0, 68.0, 1.3), (68.0, 66.0, 1.3),
            (87.0, 60.0, 1.0)])
        .cut(),
        oval(50.0, 44.0, 43.0, 13.0).domed(4.0, BRASS).shaded(1.1),
        oval(50.0, 44.5, 36.0, 9.0).cut(),
        oval(50.0, 45.0, 35.0, 8.6).domed(3.0, BLOOD),
        // It has run over.
        soft(&[
            (20.0, 48.0), (36.0, 51.0), (56.0, 52.0), (57.0, 60.0), (53.0, 69.0), (49.0, 63.0),
            (43.0, 62.0), (41.0, 78.0), (36.0, 86.0), (31.0, 78.0), (30.0, 63.0), (23.0, 60.0),
        ])
        .domed(5.0, BLOOD),
        mixed(&[
            (50.0, 1.0, true), (54.0, 11.0, false), (59.0, 18.0, false), (59.5, 25.0, false),
            (55.0, 30.5, false), (45.0, 30.5, false), (40.5, 25.0, false), (41.0, 18.0, false),
            (46.0, 11.0, false),
        ])
        .domed(11.0, BLOOD)
        .shaded(1.15),
    ]
}

/// Old bones crossed, split along their marrow by the poison that eats them.
pub fn grave_rot() -> Vec<Piece> {
    const ROT: [u8; 3] = [70, 94, 36];
    vec![
        long_bone((83.0, 17.0), (17.0, 83.0), 7.6).domed(7.0, BONE).shaded(0.6),
        stroke(&[(86.0, 13.0, 0.4), (77.0, 26.0, 2.6), (68.0, 30.0, 3.0), (32.0, 68.0, 3.0),
            (25.0, 72.0, 2.6), (16.0, 85.0, 0.4)])
        .lit(VENOM)
        .shaded(0.8),
        long_bone((17.0, 17.0), (83.0, 83.0), 8.0)
            // Gnawed.
            .less(disc(82.0, 62.0, 7.0))
            .domed(7.0, BONE)
            .shaded(0.95),
        stroke(&[(13.0, 15.0, 0.4), (23.0, 26.0, 2.8), (32.0, 30.0, 3.2), (66.0, 68.0, 3.2),
            (76.0, 73.0, 2.8), (86.0, 87.0, 0.4)])
        .lit(VENOM),
        // It wells up where they cross, and hangs down.
        soft(&[
            (24.0, 35.0), (33.0, 31.0), (42.0, 37.0), (52.0, 40.0), (64.0, 38.0), (69.0, 47.0),
            (66.0, 56.0), (70.0, 65.0), (68.0, 78.0), (64.0, 84.0), (60.0, 77.0), (58.0, 66.0),
            (52.0, 63.0), (47.0, 67.0), (46.0, 80.0), (42.0, 94.0), (37.0, 81.0), (37.0, 66.0),
            (31.0, 58.0), (33.0, 48.0), (25.0, 43.0),
        ])
        .domed(9.0, BLOOD)
        .dyed(ROT)
        .shaded(1.1),
    ]
}

/// A black goat with the rope already round its neck, and it does not know
/// yet.
pub fn scapegoat() -> Vec<Piece> {
    const PELT: [u8; 3] = [72, 60, 54];
    vec![
        // Horns, up and away to either side.
        stroke(&[
            (39.0, 34.0, 7.6), (30.0, 18.0, 7.0), (17.0, 9.0, 5.4), (5.0, 14.0, 3.0),
            (4.0, 26.0, 0.4),
        ])
        .mirrored()
        .domed(6.0, BONE)
        .shaded(0.75),
        stroke(&[(28.0, 27.0, 1.0), (41.0, 22.0, 1.0)])
            .and(stroke(&[(21.0, 20.0, 1.0), (33.0, 11.0, 1.0)]))
            .and(stroke(&[(14.0, 16.0, 1.0), (22.0, 4.0, 1.0)]))
            .mirrored()
            .cut(),
        soft(&[(32.0, 70.0), (68.0, 70.0), (80.0, 97.0), (20.0, 97.0)])
            .domed(9.0, HAIR)
            .dyed(PELT)
            .shaded(0.7),
        stroke(&[(26.0, 84.0, 4.2), (50.0, 91.0, 5.0), (74.0, 84.0, 4.2)]).domed(4.4, BONE)
            .shaded(0.8),
        stroke(&[(32.0, 82.0, 0.8), (36.0, 92.0, 0.8)])
            .and(stroke(&[(42.0, 85.0, 0.8), (45.0, 96.0, 0.8)]))
            .and(stroke(&[(55.0, 85.0, 0.8), (57.0, 96.0, 0.8)]))
            .and(stroke(&[(64.0, 84.0, 0.8), (67.0, 92.0, 0.8)]))
            .cut(),
        // Ears.
        soft(&[(35.0, 38.0), (20.0, 36.0), (6.0, 46.0), (12.0, 53.0), (26.0, 52.0), (36.0, 48.0)])
            .mirrored()
            .domed(5.0, HAIR)
            .dyed(PELT),
        soft(&[(28.0, 43.0), (18.0, 42.0), (11.0, 47.0), (20.0, 48.0)]).mirrored().shadow(3.0),
        // The beard, under a long face.
        stroke(&[(50.0, 78.0, 8.0), (50.0, 88.0, 5.0), (48.0, 97.0, 0.4)])
            .domed(6.0, HAIR)
            .dyed(PELT)
            .shaded(1.1),
        soft(&[
            (50.0, 25.0), (62.0, 28.0), (70.0, 40.0), (68.0, 52.0), (62.0, 64.0), (61.0, 76.0),
            (50.0, 84.0), (39.0, 76.0), (38.0, 64.0), (32.0, 52.0), (30.0, 40.0), (38.0, 28.0),
        ])
        .domed(13.0, HAIR)
        .dyed(PELT),
        // The bone of the nose, and a pale blaze down it.
        soft(&[(50.0, 27.0), (57.0, 38.0), (56.0, 60.0), (50.0, 70.0), (44.0, 60.0), (43.0, 38.0)])
            .domed(6.0, HAIR)
            .dyed([128, 114, 96]),
        soft(&[(50.0, 68.0), (58.0, 68.0), (57.0, 75.0), (50.0, 78.0), (43.0, 75.0), (42.0, 68.0)])
            .domed(4.0, LEATHER)
            .shaded(0.8),
        stroke(&[(44.0, 70.0, 1.6), (47.4, 73.0, 1.0)]).mirrored().hole(),
        soft(&[(33.0, 44.0), (40.0, 43.0), (43.0, 49.0), (36.0, 51.0)]).mirrored().hole(),
        soft(&[(34.0, 45.0), (39.6, 44.4), (41.6, 48.4), (36.6, 49.4)]).mirrored().lit(EMBER),
        stroke(&[(35.0, 46.6, 1.0), (41.0, 47.2, 1.0)]).mirrored().hole(),
        stroke(&[(31.0, 40.0, 2.0), (38.0, 38.6, 3.4), (45.0, 45.0, 1.6)])
            .mirrored()
            .domed(3.0, HAIR)
            .dyed(PELT)
            .shaded(1.15),
    ]
}

/// A hand of bone, clawing up out of its grave.
pub fn no_rest() -> Vec<Piece> {
    vec![
        soft(&[(10.0, 88.0), (28.0, 78.0), (50.0, 74.0), (74.0, 78.0), (90.0, 88.0), (50.0, 95.0)])
            .lit(SOUL),
        // The wrist.
        stroke(&[(43.0, 92.0, 5.4), (44.0, 74.0, 4.6), (45.0, 62.0, 5.6)]).domed(5.0, BONE)
            .shaded(0.8),
        stroke(&[(57.0, 92.0, 5.0), (56.0, 74.0, 4.2), (54.0, 62.0, 5.2)]).domed(5.0, BONE)
            .shaded(0.6),
        // Fingers, bent at every joint.
        finger(&[(36.0, 42.0), (27.0, 26.0), (18.0, 13.0), (8.0, 14.0)], 5.2).domed(4.6, BONE),
        finger(&[(46.0, 39.0), (43.0, 20.0), (39.0, 5.0), (28.0, 3.0)], 5.4).domed(4.6, BONE),
        finger(&[(57.0, 40.0), (61.0, 22.0), (62.0, 8.0), (52.0, 3.0)], 5.2).domed(4.6, BONE)
            .shaded(0.92),
        finger(&[(65.0, 45.0), (76.0, 31.0), (82.0, 18.0), (75.0, 10.0)], 4.8).domed(4.4, BONE)
            .shaded(0.85),
        finger(&[(36.0, 60.0), (19.0, 53.0), (10.0, 41.0), (14.0, 31.0)], 5.2).domed(4.6, BONE),
        // The back of the hand.
        stroke(&[(43.0, 63.0, 5.4), (36.0, 42.0, 5.6)])
            .and(stroke(&[(48.0, 62.0, 5.4), (46.0, 39.0, 5.6)]))
            .and(stroke(&[(53.0, 62.0, 5.2), (57.0, 40.0, 5.4)]))
            .and(stroke(&[(57.0, 63.0, 5.0), (65.0, 45.0, 5.2)]))
            .domed(4.6, BONE)
            .shaded(0.92),
        stroke(&[(47.0, 58.0, 0.3), (43.0, 47.0, 1.5), (41.0, 38.0, 1.6)])
            .and(stroke(&[(51.0, 58.0, 0.3), (51.0, 47.0, 1.5), (52.0, 37.0, 1.6)]))
            .and(stroke(&[(55.0, 58.0, 0.3), (59.0, 49.0, 1.5), (62.0, 41.0, 1.6)]))
            .cut(),
        // Broken ground.
        mixed(&[
            (3.0, 96.0, true), (6.0, 87.0, false), (16.0, 83.0, false), (24.0, 76.0, true),
            (32.0, 86.0, false), (40.0, 83.0, true), (46.0, 91.0, false), (55.0, 90.0, false),
            (60.0, 82.0, true), (68.0, 86.0, false), (78.0, 77.0, true), (88.0, 85.0, false),
            (95.0, 88.0, false), (97.0, 96.0, true),
        ])
        .domed(6.0, STONE)
        .dyed(EARTH),
    ]
}

/// A coffin with its lid heaved aside by the hand inside, and a light on in
/// it.
pub fn second_burial() -> Vec<Piece> {
    let long = |inset: f32| {
        plate(&[
            (34.0 + inset * 0.6, 4.0 + inset), (62.0 - inset * 0.6, 4.0 + inset),
            (78.0 - inset, 30.0), (66.0 - inset, 96.0 - inset), (30.0 + inset, 96.0 - inset),
            (18.0 + inset, 30.0),
        ])
    };
    let lean = |s: Shape| s.turned(-10.0, 50.0, 50.0).moved(-13.0, 0.0);
    let lid = |s: Shape| s.turned(15.0, 50.0, 80.0).moved(10.0, 0.0);
    let grip = |x: f32, y: f32| {
        finger(&[(x - 12.0, y - 2.0), (x - 2.0, y - 3.0), (x + 9.0, y + 2.0)], 3.9)
    };
    vec![
        lean(long(0.0)).domed(4.0, WOOD).shaded(0.8),
        lean(long(6.0)).hole(),
        lean(long(7.0)).lit(SOUL),
        lid(long(0.0)).flat(3.0, WOOD).shaded(0.42),
        lid(long(0.0)).moved(-3.0, -1.0).domed(3.0, WOOD).shaded(1.05),
        lid(long(6.0)).moved(-3.0, -1.0).less(lid(long(8.4)).moved(-3.0, -1.0)).cut(),
        lid(plate(&[
            (44.0, 20.0), (52.0, 20.0), (52.0, 32.0), (62.0, 32.0), (62.0, 40.0), (52.0, 40.0),
            (51.0, 68.0), (45.0, 68.0), (44.0, 40.0), (34.0, 40.0), (34.0, 32.0), (44.0, 32.0),
        ]))
        .moved(-3.0, -1.0)
        .domed(3.0, BRASS),
        grip(43.0, 38.0)
            .and(grip(41.0, 47.0))
            .and(grip(39.0, 56.0))
            .and(grip(37.0, 65.0))
            .domed(3.4, BONE),
    ]
}

/// Hooded dead in file, a lantern carried before them.
pub fn procession() -> Vec<Piece> {
    // One of them, by the peak of its hood: robe, the folds in it, and nobody
    // home.
    let dead = |x: f32, y: f32, k: f32, tone: f32| {
        let at = |points: &[(f32, f32, bool)]| -> Vec<(f32, f32, bool)> {
            points.iter().map(|p| (x + p.0 * k, y + p.1 * k, p.2)).collect()
        };
        let foot = (95.0 - y) / k;
        [
            mixed(&at(&[
                (2.0, 0.0, true), (13.0, 8.0, false), (17.0, 22.0, false), (17.0, 33.0, false),
                (26.0, 46.0, false), (28.0, foot, true), (-24.0, foot, true), (-23.0, 46.0, false),
                (-15.0, 33.0, false), (-16.0, 20.0, false), (-9.0, 7.0, false),
            ]))
            .domed(7.0 * k, CLOTH)
            .dyed([92, 84, 88])
            .shaded(tone),
            stroke(&[
                (x + 12.0 * k, y + 38.0 * k, 0.3), (x + 17.0 * k, y + 56.0 * k, 2.0),
                (x + 16.0 * k, 96.0, 2.6),
            ])
            .and(stroke(&[
                (x - 2.0 * k, y + 40.0 * k, 0.3), (x + 2.0 * k, y + 58.0 * k, 2.0), (x, 96.0, 2.6),
            ]))
            .ridged(CLOTH)
            .dyed([92, 84, 88])
            .shaded(tone * 0.8)
            .inlaid(),
            mixed(&at(&[
                (-3.0, 8.0, false), (7.0, 13.0, false), (9.0, 24.0, false), (4.0, 34.0, false),
                (-3.0, 38.0, false), (-10.0, 33.0, false), (-13.0, 22.0, false),
                (-10.0, 12.0, false),
            ]))
            .hole(),
        ]
    };
    let mut pieces = Vec::new();
    pieces.extend(dead(84.0, 28.0, 0.56, 0.5));
    pieces.extend(dead(67.0, 18.0, 0.76, 0.72));
    pieces.extend(dead(42.0, 5.0, 1.0, 1.0));
    pieces.extend([
        // The staff, the sleeve that holds it, and the lantern hung from it.
        stroke(&[(20.0, 95.0, 2.6), (19.0, 24.0, 2.8), (15.0, 13.0, 2.6), (8.0, 14.0, 1.6)])
            .domed(2.6, WOOD),
        stroke(&[(44.0, 58.0, 7.6), (32.0, 64.0, 7.0), (22.0, 62.0, 6.0)])
            .domed(6.0, CLOTH)
            .dyed([92, 84, 88]),
        stroke(&[(18.0, 58.0, 2.4), (22.0, 59.0, 2.6)])
            .and(stroke(&[(17.0, 63.0, 2.4), (22.0, 64.0, 2.6)]))
            .domed(2.4, BONE),
        plate(&[(6.0, 22.0), (14.0, 22.0), (18.0, 30.0), (2.0, 30.0)]).domed(2.0, IRON),
        plate(&[(4.0, 30.0), (16.0, 30.0), (15.0, 46.0), (5.0, 46.0)]).lit(EMBER),
        plate(&[(2.0, 46.0), (18.0, 46.0), (16.0, 51.0), (4.0, 51.0)]).domed(2.0, IRON),
    ]);
    pieces
}

/// A long bone from one end to the other, `half` its middle's half width.
fn long_bone(a: (f32, f32), b: (f32, f32), half: f32) -> Shape {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx.hypot(dy);
    let (ax, ay) = (-dy / long * half, dx / long * half);
    let knobs = |p: (f32, f32)| {
        disc(p.0 + ax, p.1 + ay, half * 1.25).and(disc(p.0 - ax, p.1 - ay, half * 1.25))
    };
    stroke(&[
        (a.0, a.1, half * 1.3), (a.0 + dx * 0.25, a.1 + dy * 0.25, half),
        (a.0 + dx * 0.75, a.1 + dy * 0.75, half), (b.0, b.1, half * 1.3),
    ])
    .and(knobs(a))
    .and(knobs(b))
}

/// The bones of a finger from its knuckle to its tip, `half` as wide as the
/// first.
fn finger(joints: &[(f32, f32)], half: f32) -> Shape {
    joints
        .windows(2)
        .enumerate()
        .map(|(i, ends)| {
            let (a, b, half) = (ends[0], ends[1], half * (1.0 - 0.1 * i as f32));
            let end = if i + 2 == joints.len() { 0.5 } else { half };
            stroke(&[
                (a.0, a.1, half * 1.1),
                ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, half * 0.78),
                (b.0 + (a.0 - b.0) * 0.14, b.1 + (a.1 - b.1) * 0.14, end),
            ])
        })
        .reduce(Shape::and)
        .expect("a finger has bones")
}
