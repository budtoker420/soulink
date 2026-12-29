//! The Monk's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// Skin that has been out in all weathers.
const FLESH: [u8; 3] = [134, 93, 67];

/// A fist of old bone held up in a ring of brass prayer beads, its wrist bound
/// in leather.
pub fn emblem() -> Vec<Piece> {
    let cord = arc(50.0, 48.0, 40.5, (0.0, 1.3), 1.3, (360.0, 1.3));
    let mut pieces = vec![cord.domed(1.0, LEATHER)];
    for i in 0..16 {
        let (sin, cos) = (i as f32 * 22.5 + 11.25).to_radians().sin_cos();
        pieces.push(disc(50.0 + 40.5 * cos, 48.0 + 40.5 * sin, 7.0).domed(6.0, BRASS).shaded(0.75));
    }
    let bone = |points: &[(f32, f32)], round: f32, tone: f32| {
        soft(points).domed(round, BONE).shaded(tone)
    };
    pieces.extend([
        plate(&[(33.0, 74.0), (67.0, 74.0), (67.0, 93.0), (33.0, 93.0)])
            .domed(9.0, LEATHER)
            .shaded(0.5),
        // The hand behind the fingers, in their shadow.
        soft(&[
            (22.0, 34.0), (34.0, 24.0), (52.0, 20.0), (72.0, 26.0), (80.0, 40.0), (78.0, 60.0),
            (67.0, 76.0), (34.0, 78.0), (23.0, 64.0),
        ])
        .domed(5.0, BONE)
        .shaded(0.25),
    ]);
    // Little finger first. They fan out of the palm, each shut over at its
    // middle joint, which takes the light, and its tip pressed into the palm.
    for (x, top, half, lean) in [
        (71.6, 23.0, 7.4, 7.0),
        (58.8, 15.0, 8.0, 3.0),
        (43.8, 12.0, 8.6, -1.5),
        (28.6, 16.0, 8.4, -6.0),
    ] {
        let finger = |s: Shape| s.turned(lean, x, 54.0);
        let joint = top + 23.0;
        pieces.extend([
            finger(mixed(&[
                (x - half + 1.0, joint - 2.0, false), (x + half - 1.0, joint - 2.0, false),
                (x + half - 1.0, joint + 10.0, false), (x + 3.0, joint + 17.0, false),
                (x - 3.0, joint + 17.0, false), (x - half + 1.0, joint + 10.0, false),
            ]))
            .domed(6.0, BONE)
            .shaded(0.62),
            finger(mixed(&[
                (x - half + 3.0, top + 0.8, false), (x + half - 3.0, top + 0.8, false),
                (x + half, top + 5.0, false), (x + half - 0.2, top + 14.0, false),
                (x + half - 1.0, joint, false), (x + half - 3.4, joint + 2.6, false),
                (x - half + 3.4, joint + 2.6, false), (x - half + 1.0, joint, false),
                (x - half + 0.2, top + 14.0, false), (x - half, top + 5.0, false),
            ]))
            .domed(6.4, BONE)
            .shaded(1.04),
            finger(stroke(&[
                (x - half + 2.0, joint - 3.4, 0.3), (x, joint - 2.6, 0.8),
                (x + half - 2.0, joint - 3.4, 0.3),
            ]))
            .cut(),
        ]);
    }
    pieces.extend([
        // The heel of the hand, on the little finger's side.
        bone(&[
            (58.0, 60.0), (68.0, 56.0), (79.0, 53.0), (78.0, 64.0), (69.0, 77.0), (56.0, 80.0),
            (50.0, 70.0),
        ], 8.0, 0.8),
        // The ball of the thumb, then the thumb bent across the fingers.
        bone(&[
            (18.0, 50.0), (32.0, 50.0), (46.0, 58.0), (54.0, 69.0), (50.0, 80.0), (34.0, 79.0),
            (22.0, 68.0),
        ], 9.0, 0.84),
        oval(44.0, 57.0, 24.0, 5.0).shadow(8.0),
        mixed(&[
            (17.4, 52.0, false), (18.6, 44.0, false), (26.0, 38.6, false), (36.0, 37.4, false),
            (43.0, 40.0, false), (43.0, 53.0, false), (34.0, 54.6, false), (27.0, 57.0, false),
            (21.0, 57.0, false),
        ])
        .domed(7.0, BONE),
        mixed(&[
            (36.0, 38.6, false), (44.0, 37.6, false), (55.0, 40.0, false), (64.0, 44.0, false),
            (68.0, 49.0, false), (65.0, 54.0, false), (56.0, 55.4, false), (44.0, 54.0, false),
            (36.0, 52.0, false), (33.6, 45.0, false),
        ])
        .domed(6.4, BONE)
        .shaded(1.12),
        // Its joint, and its nail.
        stroke(&[(38.6, 39.0, 0.3), (37.0, 45.0, 1.0), (38.6, 51.4, 0.3)]).cut(),
        stroke(&[(42.4, 40.4, 0.2), (41.2, 45.0, 0.7), (42.2, 49.6, 0.2)]).cut(),
        soft(&[(55.4, 41.8), (62.0, 44.4), (65.0, 48.0), (61.6, 49.8), (55.4, 48.6)]).cut(),
        soft(&[(56.0, 42.6), (61.6, 45.0), (64.0, 48.0), (61.2, 49.0), (56.0, 47.8)])
            .flat(1.0, BONE)
            .shaded(1.2),
        // An old break.
        jag(&[(48.0, 12.0, 1.5), (45.4, 18.0, 1.2), (48.4, 23.0, 0.9), (46.6, 30.0, 0.2)]).cut(),
        jag(&[(74.0, 74.0, 1.2), (68.0, 68.0, 0.9), (69.0, 63.0, 0.2)]).cut(),
    ]);
    // The binding, wound up the wrist, each turn over the last.
    for (y, slant) in [(92.0, 2.0), (84.0, -2.0), (76.0, 2.0)] {
        pieces.push(
            mixed(&[
                (31.0, y - 5.4 + slant, true), (50.0, y - 3.4, false),
                (69.0, y - 5.4 - slant, true), (69.0, y + 3.6 - slant, true),
                (50.0, y + 5.6, false), (31.0, y + 3.6 + slant, true),
            ])
            .domed(2.4, LEATHER)
            .shaded(1.1),
        );
    }
    pieces
}

/// A cairn of stones: harder to bring down.
pub fn stone_body() -> Vec<Piece> {
    vec![
        soft(&[
            (8.0, 84.0), (14.0, 75.0), (34.0, 70.0), (66.0, 71.0), (88.0, 77.0), (94.0, 87.0),
            (84.0, 95.0), (50.0, 96.0), (16.0, 95.0),
        ])
        .domed(11.0, STONE)
        .shaded(0.8),
        soft(&[
            (18.0, 60.0), (28.0, 51.0), (52.0, 48.0), (76.0, 53.0), (84.0, 63.0), (76.0, 72.0),
            (48.0, 76.0), (24.0, 71.0),
        ])
        .domed(10.0, STONE)
        .shaded(1.15)
        .dyed([112, 96, 76]),
        soft(&[
            (30.0, 42.0), (36.0, 34.0), (56.0, 31.0), (73.0, 36.0), (77.0, 45.0), (68.0, 52.0),
            (46.0, 54.0), (33.0, 50.0),
        ])
        .domed(9.0, STONE)
        .shaded(0.75),
        soft(&[
            (32.0, 25.0), (42.0, 18.0), (58.0, 18.0), (66.0, 26.0), (60.0, 34.0), (44.0, 36.0),
            (34.0, 32.0),
        ])
        .domed(8.0, STONE)
        .shaded(1.2),
        soft(&[
            (43.0, 11.0), (50.0, 4.0), (58.0, 7.0), (60.0, 16.0), (53.0, 21.0), (45.0, 19.0),
        ])
        .domed(6.0, STONE)
        .shaded(0.85),
        // Splits, and the bands in the stone.
        stroke(&[(60.0, 47.0, 1.8), (57.0, 57.0, 1.4), (62.0, 64.0, 1.2), (59.0, 77.0, 0.3)])
            .cut(),
        stroke(&[(22.0, 72.0, 1.4), (28.0, 81.0, 1.2), (25.0, 88.0, 0.2)]).cut(),
        stroke(&[(12.0, 86.0, 0.4), (48.0, 88.0, 1.0), (88.0, 85.0, 0.4)]).cut(),
        stroke(&[(34.0, 43.0, 0.3), (54.0, 41.0, 1.0), (74.0, 44.0, 0.3)]).cut(),
    ]
}

/// An open hand, raised, with the force of the blow gathered behind it.
pub fn open_palm() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(8.0, 50.0, 60.0);
    let mut pieces = vec![
        arc(50.0, 52.0, 40.0, (150.0, 0.3), 3.6, (392.0, 0.3)).lit(SOUL),
        lean(stroke(&[(49.0, 74.0, 13.0), (49.0, 83.0, 12.0)]))
            .domed(9.0, HIDE).dyed(FLESH)
            .shaded(0.6),
    ];
    for (root, bend, tip, half) in [
        ((68.0, 56.0), (74.5, 38.0), (78.0, 24.0), 5.6),
        ((59.5, 52.0), (62.5, 28.0), (64.0, 11.0), 6.3),
        ((48.0, 51.0), (48.0, 25.0), (48.0, 7.5), 6.7),
        ((36.5, 53.0), (33.0, 30.0), (31.0, 13.5), 6.3),
    ] {
        let part = |t: f32| (bend.0 + (tip.0 - bend.0) * t, bend.1 + (tip.1 - bend.1) * t);
        let crease = |x: f32, y: f32| {
            lean(stroke(&[(x - 7.0, y - 1.0, 0.8), (x, y + 0.6, 1.1), (x + 7.0, y - 1.0, 0.8)]))
        };
        let end = part(0.46);
        pieces.extend([
            lean(stroke(&[
                (root.0, root.1, half), (bend.0, bend.1, half - 0.4), (tip.0, tip.1, half - 1.9),
            ]))
            .domed(5.5, HIDE).dyed(FLESH),
            crease(bend.0 + 0.4, bend.1 + 3.0).and(crease(end.0, end.1)).cut(),
        ]);
    }
    pieces.extend([
        lean(soft(&[
            (30.0, 50.0), (42.0, 46.0), (56.0, 46.0), (72.0, 51.0), (74.0, 62.0), (68.0, 78.0),
            (61.0, 86.0), (40.0, 86.0), (33.0, 77.0), (28.0, 62.0),
        ]))
        .domed(8.0, HIDE).dyed(FLESH)
        .shaded(0.86),
        // The hollow of it.
        lean(oval(52.0, 65.0, 10.0, 9.0)).shadow(12.0),
        lean(soft(&[
            (62.0, 60.0), (72.0, 58.0), (72.0, 70.0), (64.0, 82.0), (57.0, 82.0), (58.0, 70.0),
        ]))
        .domed(7.0, HIDE).dyed(FLESH)
        .shaded(0.9)
        .inlaid(),
        // The thumb, and the thick of the hand at its root.
        lean(stroke(&[
            (42.0, 76.0, 10.0), (30.0, 66.0, 8.4), (18.0, 53.0, 6.4), (12.0, 42.0, 4.4),
        ]))
        .domed(8.0, HIDE).dyed(FLESH),
        lean(stroke(&[(27.0, 50.0, 0.6), (22.0, 57.0, 1.2), (15.0, 61.0, 0.6)])).cut(),
        lean(stroke(&[(32.0, 58.5, 1.0), (46.0, 60.0, 1.3), (54.0, 70.0, 1.2), (53.0, 82.0, 0.3)]))
            .cut(),
        lean(stroke(&[(71.0, 60.0, 0.8), (58.0, 58.5, 1.2), (48.0, 53.0, 0.3)])).cut(),
    ]);
    for (y, tone) in [(91.6, 0.8), (84.5, 1.0)] {
        pieces.push(
            lean(stroke(&[(35.0, y - 2.0, 4.0), (49.0, y + 1.0, 4.6), (63.0, y - 2.6, 4.0)]))
                .domed(4.0, CLOTH)
                .dyed([112, 34, 24])
                .shaded(tone),
        );
    }
    pieces
}

/// The sole of a bare foot, and the gust that carries it: lighter feet.
pub fn light_step() -> Vec<Piece> {
    let sole = |s: Shape| s.turned(20.0, 50.0, 55.0);
    vec![
        stroke(&[
            (4.0, 74.0, 0.3), (22.0, 90.0, 2.6), (54.0, 95.0, 3.0), (80.0, 80.0, 4.4),
            (92.0, 58.0, 4.0), (86.0, 45.0, 2.8), (77.0, 50.0, 1.6), (79.0, 57.0, 0.3),
        ])
        .lit(SOUL),
        stroke(&[(6.0, 60.0, 0.3), (7.0, 38.0, 2.8), (18.0, 18.0, 3.2), (36.0, 6.0, 0.3)])
            .lit(SOUL),
        sole(soft(&[
            (29.0, 35.0), (40.0, 27.0), (56.0, 27.0), (69.0, 37.0), (70.0, 50.0), (62.0, 62.0),
            (60.0, 74.0), (61.0, 88.0), (53.0, 98.0), (41.0, 97.0), (35.0, 86.0), (39.0, 72.0),
            (36.0, 58.0), (28.0, 46.0),
        ]))
        .domed(8.0, HIDE).dyed(FLESH)
        .shaded(0.85),
        // The arch, and the two ends that bear the weight.
        sole(soft(&[
            (36.0, 54.0), (50.0, 53.0), (56.0, 66.0), (50.0, 80.0), (38.0, 80.0), (36.0, 66.0),
        ]))
        .shadow(9.0),
        sole(soft(&[
            (31.0, 38.0), (42.0, 31.0), (56.0, 31.0), (66.0, 40.0), (65.0, 50.0), (52.0, 53.0),
            (36.0, 51.0),
        ]))
        .domed(7.0, HIDE).dyed(FLESH),
        sole(oval(48.5, 86.5, 9.4, 8.6)).domed(8.0, HIDE).dyed(FLESH),
        sole(stroke(&[(43.0, 32.0, 0.3), (46.0, 42.0, 1.1), (42.0, 52.0, 0.3)])).cut(),
        sole(oval(32.5, 19.0, 8.6, 10.6).turned(-6.0, 32.5, 19.0)).domed(7.0, HIDE).dyed(FLESH),
        sole(oval(45.6, 16.0, 5.7, 8.6)).domed(5.4, HIDE).dyed(FLESH),
        sole(oval(56.2, 18.6, 5.2, 7.6).turned(10.0, 56.0, 18.0)).domed(5.0, HIDE).dyed(FLESH),
        sole(oval(65.2, 24.0, 4.8, 6.6).turned(20.0, 65.0, 24.0)).domed(4.6, HIDE).dyed(FLESH),
        sole(oval(72.6, 32.0, 4.4, 5.8).turned(30.0, 72.6, 32.0)).domed(4.4, HIDE).dyed(FLESH),
    ]
}

/// A mountain under snow: a guard that does not give.
pub fn unmoved() -> Vec<Piece> {
    vec![
        // A lower peak behind.
        plate(&[(56.0, 92.0), (68.0, 46.0), (78.0, 32.0), (86.0, 50.0), (95.0, 72.0), (96.0, 92.0)])
            .ridged(STONE)
            .shaded(0.5),
        plate(&[
            (69.0, 45.0), (78.0, 32.0), (86.0, 50.0), (81.0, 55.0), (77.0, 48.0), (73.0, 53.0),
        ])
        .flat(1.6, BONE)
        .dyed([150, 156, 162])
        .shaded(0.6),
        // The lit face and the dark one.
        plate(&[
            (4.0, 93.0), (12.0, 70.0), (22.0, 58.0), (28.0, 36.0), (38.0, 22.0), (45.0, 5.0),
            (52.0, 34.0), (46.0, 58.0), (54.0, 76.0), (48.0, 93.0),
        ])
        .flat(2.6, STONE),
        plate(&[
            (45.0, 5.0), (55.0, 19.0), (62.0, 38.0), (74.0, 53.0), (80.0, 72.0), (91.0, 93.0),
            (46.0, 93.0), (54.0, 76.0), (46.0, 58.0), (52.0, 34.0),
        ])
        .flat(2.6, STONE)
        .shaded(0.32),
        // Buttresses that stand out of either.
        plate(&[(22.0, 58.0), (30.0, 48.0), (33.0, 70.0), (26.0, 93.0), (12.0, 93.0), (20.0, 74.0)])
            .ridged(STONE)
            .shaded(0.9),
        plate(&[(62.0, 48.0), (71.0, 66.0), (76.0, 93.0), (58.0, 93.0), (65.0, 74.0)])
            .ridged(STONE)
            .shaded(0.42),
        // Snow, run down into the gullies.
        plate(&[
            (45.0, 4.0), (52.0, 34.0), (47.0, 46.0), (42.0, 37.0), (37.0, 52.0), (33.0, 40.0),
            (25.0, 48.0), (28.0, 36.0), (38.0, 22.0),
        ])
        .flat(2.2, BONE)
        .dyed([172, 178, 184]),
        plate(&[
            (45.0, 4.0), (55.0, 19.0), (62.0, 38.0), (68.0, 46.0), (61.0, 45.0), (58.0, 53.0),
            (52.0, 40.0), (49.0, 46.0), (52.0, 34.0),
        ])
        .flat(2.0, BONE)
        .dyed([120, 132, 152])
        .shaded(0.55),
        // Rubble at its foot.
        soft(&[(4.0, 95.0), (10.0, 86.0), (24.0, 85.0), (32.0, 95.0)])
            .domed(4.0, STONE)
            .shaded(0.8),
        soft(&[(28.0, 96.0), (36.0, 88.0), (52.0, 87.0), (62.0, 96.0)])
            .domed(4.0, STONE)
            .shaded(0.65),
        soft(&[(58.0, 96.0), (70.0, 87.0), (88.0, 87.0), (96.0, 96.0)])
            .domed(4.0, STONE)
            .shaded(0.45),
    ]
}

/// An arm in its sleeve and the heel of the open hand driven straight out,
/// what it struck flying apart before it.
pub fn palm_strike() -> Vec<Piece> {
    let shard = |points: &[(f32, f32)], tone: f32| plate(points).ridged(STONE).shaded(tone);
    let sleeve = [96, 46, 26];
    vec![
        arc(44.0, 47.0, 40.0, (-52.0, 0.3), 5.0, (52.0, 0.3)).lit(SOUL),
        shard(&[(79.0, 5.0), (91.0, 9.0), (93.0, 20.0), (82.0, 19.0)], 1.1),
        shard(&[(87.0, 28.0), (97.0, 33.0), (96.0, 52.0), (90.0, 56.0), (86.0, 42.0)], 1.0),
        shard(&[(86.0, 66.0), (95.0, 64.0), (94.0, 77.0), (83.0, 79.0)], 0.9),
        shard(&[(70.0, 86.0), (80.0, 83.0), (83.0, 93.0), (73.0, 95.0)], 0.9),
        // The far fingers.
        stroke(&[(67.0, 38.0, 6.0), (72.0, 22.0, 5.4), (70.0, 11.0, 4.0)])
            .domed(5.0, HIDE).dyed(FLESH)
            .shaded(0.45),
        stroke(&[(61.0, 38.0, 6.6), (63.0, 19.0, 6.0), (59.0, 7.5, 4.2)])
            .domed(5.0, HIDE).dyed(FLESH)
            .shaded(0.68),
        // Forearm, hand and near finger.
        stroke(&[(20.0, 65.0, 13.0), (42.0, 62.0, 11.0), (54.0, 56.0, 10.0)])
            .domed(8.0, HIDE).dyed(FLESH)
            .shaded(0.8),
        soft(&[
            (43.0, 47.0), (45.0, 34.0), (54.0, 29.0), (68.0, 31.0), (75.0, 44.0), (80.0, 58.0),
            (76.0, 69.0), (62.0, 72.0), (48.0, 64.0),
        ])
        .domed(8.0, HIDE).dyed(FLESH)
        .shaded(0.9),
        stroke(&[(51.0, 41.0, 7.4), (50.0, 23.0, 6.8), (43.0, 9.6, 4.8)])
        .domed(5.6, HIDE)
        .dyed(FLESH),
        stroke(&[(43.0, 25.0, 0.8), (50.0, 26.0, 1.2), (58.0, 24.0, 0.8)]).cut(),
        // The heel of it, and the thumb laid along the edge.
        soft(&[(58.0, 54.0), (70.0, 50.0), (80.0, 57.0), (77.0, 68.0), (64.0, 71.0), (56.0, 64.0)])
            .domed(8.0, HIDE).dyed(FLESH)
            .shaded(1.05)
            .inlaid(),
        stroke(&[(57.0, 58.0, 7.6), (68.0, 46.0, 6.8), (71.0, 32.0, 4.4)])
        .domed(6.0, HIDE)
        .dyed(FLESH),
        stroke(&[(61.0, 41.0, 0.4), (67.0, 45.0, 1.2), (75.0, 46.0, 0.4)]).cut(),
        // The sleeve, blown back.
        mixed(&[
            (4.0, 46.0, true), (18.0, 42.0, false), (32.0, 44.0, true), (36.0, 62.0, false),
            (34.0, 80.0, true), (28.0, 88.0, false), (13.0, 95.0, true), (12.0, 86.0, false),
            (4.0, 82.0, true),
        ])
        .domed(8.0, CLOTH)
        .dyed(sleeve),
        stroke(&[(5.0, 56.0, 0.6), (16.0, 60.0, 4.0), (32.0, 78.0, 0.6)])
            .ridged(CLOTH)
            .dyed(sleeve)
            .shaded(0.6)
            .inlaid(),
        stroke(&[(4.0, 72.0, 0.6), (12.0, 76.0, 4.0), (18.0, 92.0, 0.6)])
            .ridged(CLOTH)
            .dyed(sleeve)
            .shaded(0.5)
            .inlaid(),
        stroke(&[(31.0, 45.0, 3.8), (36.0, 61.0, 4.2), (32.0, 80.0, 3.8)]).domed(3.6, BRASS),
    ]
}

/// One sitting cross-legged, made of iron, with what it has taken glowing in
/// its chest.
pub fn iron_body() -> Vec<Piece> {
    vec![
        // Arms, held a little out, their fists on the knees.
        stroke(&[(31.0, 40.0, 9.0), (20.0, 56.0, 7.0), (25.0, 72.0, 6.0)])
            .mirrored()
            .domed(7.0, IRON)
            .shaded(1.1),
        stroke(&[(44.0, 24.0, 5.6), (44.0, 34.0, 7.0)])
            .mirrored()
            .domed(6.0, IRON)
            .shaded(0.7),
        soft(&[
            (50.0, 30.0), (64.0, 31.0), (76.0, 36.0), (73.0, 52.0), (66.0, 66.0), (65.0, 82.0),
            (35.0, 82.0), (34.0, 66.0), (27.0, 52.0), (24.0, 36.0), (36.0, 31.0),
        ])
        .domed(9.0, IRON),
        // The head, bowed, with its topknot.
        disc(50.0, 7.6, 4.6).domed(4.0, IRON),
        soft(&[
            (50.0, 9.0), (59.0, 12.0), (61.0, 21.0), (57.0, 30.0), (50.0, 34.0), (43.0, 30.0),
            (39.0, 21.0), (41.0, 12.0),
        ])
        .domed(8.0, IRON)
        .shaded(1.35),
        stroke(&[(42.5, 21.5, 0.8), (46.0, 23.0, 1.2), (48.4, 21.8, 0.6)]).mirrored().cut(),
        stroke(&[(50.0, 18.0, 0.8), (50.0, 26.5, 1.8)]).ridged(IRON).shaded(1.7),
        // Crossed legs.
        stroke(&[(58.0, 80.0, 8.0), (80.0, 78.0, 8.6), (88.0, 85.0, 7.6), (62.0, 90.0, 6.6)])
            .domed(7.0, IRON)
            .shaded(0.8),
        stroke(&[(42.0, 80.0, 8.0), (20.0, 78.0, 8.6), (12.0, 85.0, 7.6), (38.0, 89.0, 7.0)])
            .domed(7.0, IRON)
            .shaded(1.15),
        stroke(&[(20.0, 87.0, 6.6), (46.0, 88.0, 7.0), (66.0, 91.0, 5.0)])
            .domed(6.0, IRON)
            .shaded(1.25),
        disc(25.5, 73.0, 6.4).mirrored().domed(5.0, IRON).shaded(1.3),
        // What it has taken.
        plate(&[
            (45.0, 33.0), (57.0, 40.0), (59.0, 51.0), (58.0, 60.0), (50.0, 73.0), (44.0, 60.0),
            (39.0, 52.0), (45.0, 42.0),
        ])
        .hole(),
        stroke(&[
            (47.0, 35.0, 0.6), (52.0, 42.0, 3.6), (48.0, 50.0, 6.6), (53.0, 59.0, 4.0),
            (49.0, 71.0, 0.6),
        ])
        .lit(EMBER),
        stroke(&[(55.0, 50.0, 1.8), (64.0, 43.0, 1.5), (72.0, 44.0, 0.3)])
            .and(stroke(&[(43.0, 54.0, 1.8), (35.0, 58.0, 1.5), (37.0, 67.0, 0.3)]))
            .lit(EMBER),
        disc(31.0, 37.5, 2.4).mirrored().domed(2.2, BRASS),
    ]
}

/// A bare fist, its knuckles banded in spiked iron.
pub fn ironfist() -> Vec<Piece> {
    let thrown = |s: Shape| s.turned(-24.0, 50.0, 50.0);
    let mut pieces = vec![
        thrown(stroke(&[(12.0, 52.0, 12.0), (22.0, 52.0, 12.0), (42.0, 50.0, 14.0)]))
            .domed(9.0, HIDE).dyed(FLESH)
            .shaded(0.65),
        thrown(soft(&[
            (34.0, 34.0), (50.0, 21.0), (76.0, 17.0), (86.0, 30.0), (87.0, 66.0), (78.0, 82.0),
            (54.0, 80.0), (38.0, 68.0),
        ]))
        .domed(9.0, HIDE).dyed(FLESH)
        .shaded(0.5),
        // The heel of the hand.
        thrown(soft(&[
            (36.0, 52.0), (48.0, 48.0), (57.0, 58.0), (56.0, 78.0), (47.0, 76.0), (37.0, 66.0),
        ]))
        .domed(8.0, HIDE).dyed(FLESH)
        .shaded(0.75),
    ];
    // The shut fingers, the last of them first.
    for (y, from, half) in [
        (75.0, 60.0, 6.6), (62.0, 57.0, 7.8), (46.5, 57.0, 8.4), (30.0, 58.0, 8.4),
    ] {
        pieces.push(
            thrown(stroke(&[(from, y + 0.6, half - 1.6), (72.0, y, half), (83.0, y, half)]))
                .domed(6.0, HIDE).dyed(FLESH)
                .shaded(0.85),
        );
    }
    pieces.extend([
        // The iron, over all four, and its spikes.
        thrown(
            plate(&[(88.0, 21.0), (98.0, 29.5), (88.0, 38.0)])
                .and(plate(&[(90.0, 38.0), (99.5, 46.5), (90.0, 54.0)]))
                .and(plate(&[(88.0, 54.0), (98.0, 62.0), (88.0, 69.0)])),
        )
        .ridged(STEEL),
        thrown(mixed(&[
            (75.0, 19.0, true), (88.0, 18.0, true), (93.0, 34.0, false), (94.0, 48.0, false),
            (92.0, 66.0, false), (88.0, 83.0, true), (76.0, 82.0, true), (79.0, 66.0, false),
            (80.0, 48.0, false), (79.0, 34.0, false),
        ]))
        .domed(4.0, IRON)
        .shaded(1.4),
        thrown(
            stroke(&[(78.0, 38.0, 1.0), (94.0, 38.4, 1.0)])
                .and(stroke(&[(78.0, 54.0, 1.0), (94.0, 54.0, 1.0)]))
                .and(stroke(&[(77.0, 69.0, 1.0), (93.0, 69.0, 1.0)])),
        )
        .cut(),
        thrown(
            disc(86.0, 29.0, 2.8).and(disc(87.0, 46.4, 2.8)).and(disc(86.0, 61.6, 2.8)),
        )
        .domed(2.6, BRASS),
        thrown(
            stroke(&[(58.0, 38.4, 0.8), (77.0, 38.0, 1.5)])
                .and(stroke(&[(52.0, 54.6, 0.8), (78.0, 54.0, 1.5)]))
                .and(stroke(&[(55.0, 69.0, 0.8), (77.0, 69.0, 1.5)])),
        )
        .cut(),
        // The thumb, shut down over the first two.
        thrown(stroke(&[(42.0, 50.0, 9.0), (47.0, 36.0, 9.0), (58.0, 30.0, 8.0)]))
            .domed(7.0, HIDE).dyed(FLESH)
            .shaded(1.15),
        thrown(stroke(&[(55.0, 29.0, 8.0), (62.0, 39.0, 7.6), (64.0, 51.0, 5.6)]))
            .domed(6.2, HIDE).dyed(FLESH)
            .shaded(1.3),
        thrown(stroke(&[(48.0, 36.0, 0.4), (56.0, 34.0, 1.2), (66.0, 30.0, 0.4)])).cut(),
    ]);
    // Strips of cloth round the wrist.
    for (x, tone) in [(13.0, 0.75), (22.5, 0.6), (32.0, 0.85)] {
        pieces.push(
            thrown(stroke(&[(x + 3.0, 37.0, 4.4), (x, 52.0, 5.2), (x + 4.0, 67.0, 4.4)]))
                .domed(4.0, PAPER)
                .shaded(tone),
        );
    }
    pieces
}

/// An empty begging bowl, mended in brass, under a small flame: the soul
/// within, and no coin.
pub fn masters_disciple() -> Vec<Piece> {
    let bowl = || {
        mixed(&[
            (9.0, 58.0, true), (91.0, 58.0, true), (87.0, 74.0, false), (74.0, 87.0, false),
            (60.0, 91.0, false), (40.0, 91.0, false), (26.0, 87.0, false), (13.0, 74.0, false),
        ])
    };
    vec![
        plate(&[(34.0, 86.0), (66.0, 86.0), (69.0, 96.0), (31.0, 96.0)])
            .domed(3.0, WOOD)
            .shaded(0.55),
        bowl().domed(13.0, WOOD).shaded(0.95),
        // Mended, and more than once.
        stroke(&[
            (31.0, 62.0, 1.6), (36.0, 70.0, 1.9), (31.0, 77.0, 1.7), (37.0, 90.0, 1.0),
        ])
        .and(stroke(&[(36.0, 70.0, 1.7), (47.0, 74.0, 1.5), (54.0, 71.0, 0.5)]))
        .domed(1.8, BRASS)
        .shaded(1.3)
        .inlaid(),
        // The rim and the empty dark in it.
        oval(50.0, 57.0, 43.0, 11.5).domed(3.0, WOOD).shaded(1.15),
        oval(50.0, 57.5, 37.0, 7.6).hole(),
        oval(50.0, 57.5, 37.0, 7.6).flat(0.5, DARK),
        oval(50.0, 62.0, 22.0, 2.6).lit(SOUL).shaded(0.35).inlaid(),
        mixed(&[
            (54.0, 4.0, true), (57.0, 14.0, false), (66.0, 25.0, false), (67.0, 37.0, false),
            (59.0, 47.0, false), (49.0, 49.0, false), (38.0, 45.0, false), (34.0, 34.0, false),
            (37.0, 24.0, true), (42.0, 28.0, false), (47.0, 20.0, false),
        ])
        .lit(SOUL)
        .shaded(0.42),
        mixed(&[
            (54.0, 17.0, true), (56.0, 25.0, false), (60.0, 34.0, false), (56.0, 43.0, false),
            (49.0, 45.0, false), (42.0, 41.0, false), (42.0, 33.0, false), (50.0, 27.0, false),
        ])
        .lit(SOUL),
    ]
}

/// A wave rearing back the way it came, and the arrow it sends home.
pub fn returning_tide() -> Vec<Piece> {
    let sea = [34, 60, 72];
    let curl = |knots: &[(f32, f32, f32)], tone: f32| {
        stroke(knots).ridged(ICE).dyed([56, 92, 102]).shaded(tone).inlaid()
    };
    vec![
        mixed(&[
            (4.0, 95.0, true), (6.0, 86.0, false), (20.0, 82.0, false), (40.0, 81.0, false),
            (56.0, 72.0, false), (64.0, 56.0, false), (61.0, 38.0, false), (48.0, 29.0, false),
            (34.0, 32.0, false), (22.0, 42.0, true), (24.0, 24.0, false), (40.0, 8.0, false),
            (62.0, 5.0, false), (80.0, 18.0, false), (87.0, 42.0, false), (88.0, 70.0, false),
            (97.0, 95.0, true),
        ])
        .domed(9.0, ICE)
        .dyed(sea),
        // The water climbing through it.
        curl(
            &[
                (14.0, 91.0, 0.4), (48.0, 88.0, 3.0), (72.0, 72.0, 4.2), (75.0, 46.0, 4.2),
                (62.0, 26.0, 3.4), (42.0, 21.0, 0.4),
            ],
            1.0,
        ),
        curl(
            &[
                (46.0, 95.0, 0.4), (74.0, 87.0, 3.4), (82.0, 66.0, 3.4), (80.0, 38.0, 3.0),
                (70.0, 18.0, 0.4),
            ],
            0.7,
        ),
        // Foam, along the lip and dripping off it.
        stroke(&[
            (22.0, 42.0, 0.6), (24.0, 32.0, 4.0), (32.0, 20.0, 5.0), (46.0, 11.0, 5.0),
            (62.0, 9.0, 3.6), (76.0, 15.0, 0.4),
        ])
        .domed(4.0, BONE)
        .dyed([150, 164, 164]),
        stroke(&[(33.0, 24.0, 4.0), (35.0, 34.0, 3.6), (31.0, 44.0, 0.4)])
            .and(stroke(&[(45.0, 16.0, 4.0), (48.0, 29.0, 3.4), (45.0, 38.0, 0.4)]))
            .domed(4.0, BONE)
            .dyed([150, 164, 164])
            .shaded(0.9),
        soft(&[
            (4.0, 95.0), (5.0, 86.0), (13.0, 82.0), (20.0, 86.0), (28.0, 82.0), (37.0, 86.0),
            (44.0, 90.0), (40.0, 95.0),
        ])
        .domed(4.0, BONE)
        .dyed([150, 164, 164])
        .shaded(0.85),
        // The arrow, turned round.
        stroke(&[(18.0, 60.0, 2.3), (68.0, 52.0, 2.3)]).domed(2.3, WOOD).shaded(1.3),
        plate(&[
            (58.0, 53.0), (66.0, 43.0), (81.0, 41.0), (75.0, 51.0), (79.0, 60.0), (65.0, 61.0),
        ])
        .ridged(CLOTH)
        .dyed([100, 30, 22]),
        plate(&[(3.0, 62.5), (25.0, 49.0), (22.0, 59.5), (28.0, 68.0)]).ridged(STEEL).shaded(1.2),
    ]
}

/// A tree, and as much of it under the ground as over.
pub fn rooted() -> Vec<Piece> {
    let leaf = |x: f32, y: f32, s: f32, turn: f32, tone: f32| {
        plate(&[
            (x - s, y + s * 0.1), (x - s * 0.5, y - s * 0.5), (x - s * 0.1, y - s * 0.4),
            (x + s * 0.3, y - s * 0.7), (x + s, y - s * 0.2), (x + s * 0.8, y + s * 0.3),
            (x + s * 0.3, y + s * 0.4), (x, y + s * 0.7), (x - s * 0.5, y + s * 0.4),
        ])
        .turned(turn, x, y)
        .domed(6.0, HIDE)
        .dyed([56, 64, 36])
        .shaded(tone)
    };
    let root = |knots: &[(f32, f32, f32)], tone: f32| stroke(knots).domed(4.0, WOOD).shaded(tone);
    vec![
        root(&[(46.0, 54.0, 5.0), (38.0, 70.0, 4.4), (41.0, 82.0, 3.0), (32.0, 95.0, 0.4)], 0.6),
        root(&[(55.0, 54.0, 5.0), (63.0, 69.0, 4.4), (59.0, 82.0, 3.0), (68.0, 95.0, 0.4)], 0.45),
        root(&[(42.0, 56.0, 6.4), (26.0, 61.0, 5.4), (16.0, 73.0, 3.8), (4.0, 77.0, 0.4)], 0.9),
        root(&[(24.0, 63.0, 4.4), (25.0, 78.0, 3.2), (15.0, 90.0, 0.4)], 0.8),
        root(&[(58.0, 56.0, 6.4), (74.0, 61.0, 5.4), (84.0, 73.0, 3.8), (96.0, 77.0, 0.4)], 0.65),
        root(&[(76.0, 63.0, 4.4), (76.0, 78.0, 3.2), (86.0, 90.0, 0.4)], 0.55),
        root(&[(50.0, 54.0, 7.0), (53.0, 71.0, 5.0), (47.0, 84.0, 3.4), (52.0, 97.0, 0.4)], 1.0),
        // The ground's line, thin either side.
        stroke(&[(4.0, 56.0, 0.6), (22.0, 53.0, 3.0), (40.0, 54.0, 2.4)])
            .and(stroke(&[(60.0, 54.0, 2.4), (78.0, 53.0, 3.0), (96.0, 56.0, 0.6)]))
            .domed(2.6, STONE)
            .shaded(0.9),
        leaf(74.0, 18.0, 17.0, 20.0, 0.5),
        leaf(50.0, 17.0, 18.0, 160.0, 0.55),
        leaf(84.0, 33.0, 12.5, 200.0, 0.55),
        leaf(18.0, 34.0, 13.0, 30.0, 0.8),
        // Trunk, twisted and forked into it.
        stroke(&[(50.0, 58.0, 10.5), (46.0, 44.0, 7.4), (53.0, 31.0, 5.4), (49.0, 16.0, 1.6)])
            .and(stroke(&[(49.0, 40.0, 5.0), (64.0, 35.0, 4.0), (74.0, 22.0, 1.4)]))
            .and(stroke(&[(65.0, 35.0, 3.4), (76.0, 36.0, 2.8), (86.0, 31.0, 1.0)]))
            .and(stroke(&[(48.0, 45.0, 5.0), (33.0, 37.0, 4.0), (27.0, 22.0, 1.4)]))
            .domed(6.0, WOOD),
        stroke(&[(50.0, 32.0, 0.3), (44.0, 46.0, 1.4), (44.0, 60.0, 0.3)])
            .and(stroke(&[(54.0, 38.0, 0.3), (51.0, 48.0, 1.3), (57.0, 60.0, 0.3)]))
            .cut(),
        leaf(27.0, 19.0, 16.0, -10.0, 1.2),
        leaf(13.0, 30.0, 10.0, 80.0, 1.0),
        leaf(47.0, 11.0, 12.0, -5.0, 1.3),
        leaf(66.0, 12.0, 11.0, 30.0, 1.0),
        leaf(85.0, 24.0, 10.5, 10.0, 0.9),
        leaf(61.0, 24.0, 7.5, 100.0, 0.9),
    ]
}

/// Someone of brass sitting still, with more arms than anyone should have,
/// and a light in every hand.
pub fn hundred_hands() -> Vec<Piece> {
    let mut pieces = Vec::new();
    for (i, (elbow, hand)) in [
        ((25.0, 24.0), (30.0, 7.0)),
        ((17.0, 35.0), (12.0, 20.0)),
        ((18.0, 48.0), (6.0, 38.0)),
        ((22.0, 58.0), (7.0, 58.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let tone = 0.75 + 0.14 * i as f32;
        pieces.extend([
            stroke(&[(42.0, 42.0, 5.6), (elbow.0, elbow.1, 4.8)])
                .mirrored()
                .domed(4.0, BRASS)
                .shaded(tone * 0.8),
            stroke(&[(elbow.0, elbow.1, 5.0), (hand.0, hand.1, 3.0)])
                .mirrored()
                .domed(4.0, BRASS)
                .shaded(tone),
            disc(hand.0, hand.1, 4.8).mirrored().lit(SOUL),
        ]);
    }
    pieces.extend([
        soft(&[
            (50.0, 34.0), (62.0, 36.0), (70.0, 42.0), (66.0, 56.0), (62.0, 78.0), (38.0, 78.0),
            (34.0, 56.0), (30.0, 42.0), (38.0, 36.0),
        ])
        .domed(9.0, BRASS),
        // A sash across it.
        stroke(&[(35.0, 40.0, 2.4), (50.0, 54.0, 3.0), (63.0, 70.0, 2.4)])
            .ridged(BRASS)
            .shaded(0.6)
            .inlaid(),
        stroke(&[(57.0, 80.0, 6.0), (76.0, 77.0, 7.4), (88.0, 85.0, 6.4), (62.0, 91.0, 5.4)])
            .domed(6.0, BRASS)
            .shaded(0.7),
        stroke(&[(43.0, 80.0, 6.0), (24.0, 77.0, 7.4), (12.0, 85.0, 6.4), (38.0, 90.0, 6.4)])
            .domed(6.0, BRASS)
            .shaded(0.95),
        stroke(&[(20.0, 88.0, 5.6), (44.0, 88.0, 6.2), (64.0, 91.0, 4.4)])
            .domed(5.0, BRASS)
            .shaded(1.05),
        // The two hands it was born with, laid together.
        stroke(&[(35.0, 46.0, 5.4), (31.0, 62.0, 4.8), (46.0, 74.0, 4.6)])
            .mirrored()
            .domed(5.0, BRASS)
            .shaded(1.1),
        stroke(&[(50.0, 8.0, 0.6), (50.0, 15.0, 4.4)]).domed(4.0, BRASS),
        soft(&[
            (50.0, 13.0), (59.0, 17.0), (60.0, 27.0), (56.0, 36.0), (50.0, 39.0), (44.0, 36.0),
            (40.0, 27.0), (41.0, 17.0),
        ])
        .domed(8.0, BRASS)
        .shaded(1.15),
        stroke(&[(43.0, 26.0, 0.8), (46.0, 27.6, 1.2), (48.4, 26.4, 0.6)]).mirrored().cut(),
        stroke(&[(47.0, 34.0, 0.5), (50.0, 34.4, 0.9), (53.0, 34.0, 0.5)]).cut(),
    ]);
    pieces
}

/// One finger, and the one place it needs to touch.
pub fn pressure_point() -> Vec<Piece> {
    let aimed = |s: Shape| s.turned(-40.0, 50.0, 50.0).moved(-0.6, -2.4);
    vec![
        // What is touched, giving way in rings.
        arc(20.0, 79.0, 14.0, (0.0, 1.0), 2.0, (360.0, 1.0)).lit(RAGE).shaded(0.75),
        arc(20.0, 79.0, 23.0, (-82.0, 0.3), 2.0, (55.0, 0.3)).lit(RAGE).shaded(0.6),
        disc(20.0, 79.0, 8.0).lit(RAGE),
        aimed(stroke(&[(76.0, 48.0, 13.0), (88.0, 49.0, 12.0)]))
            .domed(9.0, HIDE)
            .dyed(FLESH)
            .shaded(0.6),
        aimed(soft(&[
            (54.0, 32.0), (68.0, 28.0), (86.0, 34.0), (90.0, 50.0), (86.0, 66.0), (70.0, 72.0),
            (58.0, 66.0), (52.0, 48.0),
        ]))
        .domed(9.0, HIDE)
        .dyed(FLESH)
        .shaded(0.75),
        // The other three, shut.
        aimed(stroke(&[(76.0, 71.0, 6.0), (61.0, 71.0, 6.4), (62.0, 65.0, 4.0)]))
            .domed(5.0, HIDE)
            .dyed(FLESH)
            .shaded(0.6),
        aimed(stroke(&[(78.0, 62.0, 6.4), (57.0, 62.0, 7.2), (60.0, 56.0, 4.0)]))
            .domed(5.6, HIDE)
            .dyed(FLESH)
            .shaded(0.8),
        aimed(stroke(&[(78.0, 51.0, 6.8), (54.0, 51.0, 7.6), (58.0, 45.0, 4.0)]))
            .domed(5.6, HIDE)
            .dyed(FLESH)
            .shaded(0.95),
        // The one that is not.
        aimed(stroke(&[
            (76.0, 40.0, 9.0), (56.0, 38.0, 8.4), (36.0, 40.0, 7.0), (14.0, 42.0, 4.6),
        ]))
        .domed(6.4, HIDE)
        .dyed(FLESH)
        .shaded(1.1),
        aimed(
            stroke(&[(34.0, 32.0, 0.5), (36.0, 39.0, 1.2), (35.0, 47.0, 0.5)])
                .and(stroke(&[(54.0, 29.0, 0.5), (57.0, 37.0, 1.2), (55.0, 46.0, 0.5)])),
        )
        .cut(),
        aimed(soft(&[(11.0, 37.6), (21.0, 35.0), (24.0, 38.0), (19.0, 41.0), (11.0, 41.0)]))
            .flat(1.2, BONE),
        // The thumb, folded over.
        aimed(stroke(&[(84.0, 58.0, 8.0), (72.0, 50.0, 7.0), (60.0, 52.0, 5.2)]))
            .domed(6.0, HIDE)
            .dyed(FLESH)
            .shaded(1.15),
        // A dark sleeve.
        aimed(mixed(&[
            (86.0, 32.0, true), (89.0, 48.0, false), (86.0, 68.0, true), (97.0, 70.0, true),
            (100.0, 50.0, false), (98.0, 31.0, true),
        ]))
        .domed(5.0, CLOTH)
        .dyed([58, 62, 84]),
        aimed(stroke(&[(86.0, 32.0, 2.8), (89.0, 49.0, 3.2), (86.0, 68.0, 2.8)]))
            .domed(3.0, BRASS),
    ]
}

/// A great stone come down, two more after it, and the ground it struck
/// burst open.
pub fn falling_stones() -> Vec<Piece> {
    let line = |knots: &[(f32, f32, f32)]| stroke(knots).cut();
    vec![
        // The ground, broken in plates.
        plate(&[(3.0, 80.0), (22.0, 68.0), (78.0, 68.0), (97.0, 80.0), (82.0, 95.0), (18.0, 95.0)])
            .flat(2.6, STONE)
            .shaded(0.6),
        // Slabs thrown up on edge either side of the blow.
        plate(&[(6.0, 78.0), (9.0, 50.0), (18.0, 47.0), (31.0, 74.0), (24.0, 82.0)])
            .ridged(STONE)
            .shaded(0.95),
        plate(&[(94.0, 78.0), (93.0, 53.0), (84.0, 49.0), (71.0, 74.0), (77.0, 82.0)])
            .ridged(STONE)
            .shaded(0.6),
        // Split from under it.
        stroke(&[(44.0, 74.0, 6.0), (30.0, 82.0, 3.0), (24.0, 87.0, 2.0), (6.0, 90.0, 0.3)])
            .and(stroke(&[
                (50.0, 74.0, 6.4), (47.0, 85.0, 3.4), (52.0, 90.0, 2.0), (48.0, 97.0, 0.3),
            ]))
            .and(stroke(&[
                (56.0, 74.0, 6.0), (71.0, 81.0, 3.0), (77.0, 87.0, 2.0), (95.0, 88.0, 0.3),
            ]))
            .lit(EMBER),
        // The stone.
        plate(&[
            (24.0, 48.0), (33.0, 29.0), (54.0, 23.0), (72.0, 34.0), (77.0, 54.0), (66.0, 74.0),
            (48.0, 82.0), (31.0, 70.0),
        ])
        .domed(6.0, STONE),
        plate(&[(72.0, 34.0), (77.0, 54.0), (66.0, 74.0), (48.0, 82.0), (56.0, 53.0)])
            .flat(2.4, STONE)
            .shaded(0.4)
            .inlaid(),
        plate(&[(33.0, 29.0), (54.0, 23.0), (72.0, 34.0), (56.0, 53.0), (36.0, 47.0)])
            .flat(2.4, STONE)
            .shaded(1.35)
            .inlaid(),
        line(&[(44.0, 25.0, 1.6), (47.0, 36.0, 1.4), (42.0, 49.0, 1.2), (47.0, 62.0, 0.3)]),
        // Two more on their way.
        plate(&[
            (68.0, 11.0), (80.0, 4.0), (94.0, 10.0), (95.0, 27.0), (84.0, 36.0), (72.0, 27.0),
        ])
        .domed(5.0, STONE)
        .shaded(0.85),
        line(&[(82.0, 5.0, 1.4), (79.0, 18.0, 1.4), (90.0, 31.0, 0.3)]),
        plate(&[(22.0, 9.0), (31.0, 3.0), (40.0, 7.0), (40.0, 17.0), (31.0, 22.0), (22.0, 18.0)])
            .domed(5.0, STONE)
            .shaded(1.1),
        line(&[(23.0, 13.0, 1.0), (31.0, 13.0, 1.2), (38.0, 8.0, 0.3)]),
    ]
}

/// A jar tipped out, and what was in it still warm.
pub fn empty_vessel() -> Vec<Piece> {
    let tipped = |s: Shape| s.turned(-112.0, 50.0, 50.0).moved(4.6, -12.0);
    let clay = [100, 60, 42];
    vec![
        // The far handle.
        tipped(stroke(&[(60.0, 24.0, 3.2), (73.0, 25.0, 3.6), (73.0, 40.0, 3.2)]))
            .domed(3.6, HIDE)
            .dyed(clay)
            .shaded(0.6),
        tipped(soft(&[
            (41.0, 14.0), (59.0, 14.0), (60.0, 25.0), (76.0, 38.0), (80.0, 56.0), (71.0, 76.0),
            (61.0, 88.0), (39.0, 88.0), (29.0, 76.0), (20.0, 56.0), (24.0, 38.0), (40.0, 25.0),
        ]))
        .domed(15.0, HIDE)
        .dyed(clay),
        tipped(stroke(&[(38.0, 88.0, 3.2), (62.0, 88.0, 3.2)]))
            .domed(3.0, HIDE)
            .dyed(clay)
            .shaded(0.8),
        // Bands of brass and of dark glaze.
        tipped(stroke(&[(21.0, 48.0, 3.0), (50.0, 53.0, 3.4), (79.0, 48.0, 3.0)]))
            .domed(3.0, BRASS)
            .inlaid(),
        tipped(stroke(&[(24.0, 66.0, 2.4), (50.0, 71.0, 2.6), (76.0, 66.0, 2.4)]))
            .flat(0.8, LEATHER)
            .shaded(0.7)
            .inlaid(),
        tipped(stroke(&[
            (56.0, 86.0, 1.4), (52.0, 76.0, 1.2), (60.0, 66.0, 1.0), (58.0, 58.0, 0.2),
        ]))
            .cut(),
        // The mouth, and the near handle.
        tipped(oval(50.0, 12.0, 17.0, 8.0)).domed(3.0, HIDE).dyed(clay).shaded(1.2),
        tipped(oval(50.0, 11.0, 12.4, 5.0)).flat(0.5, DARK),
        tipped(stroke(&[(40.0, 25.0, 3.4), (26.0, 25.0, 3.8), (27.0, 41.0, 3.4)]))
            .domed(3.8, HIDE)
            .dyed(clay)
            .shaded(1.1),
        // What was in it.
        stroke(&[(22.0, 53.0, 4.0), (16.0, 60.0, 4.6), (14.0, 76.0, 4.4), (15.0, 88.0, 5.0)])
            .and(soft(&[
                (5.0, 88.0), (16.0, 82.0), (32.0, 85.0), (52.0, 84.0), (72.0, 88.0), (66.0, 94.0),
                (40.0, 95.0), (14.0, 95.0),
            ]))
            .lit(EMBER),
        disc(83.0, 91.0, 3.4).lit(EMBER),
    ]
}

/// A dial, its one shadow on the one hour.
pub fn perfect_moment() -> Vec<Piece> {
    let mut pieces = vec![
        oval(50.0, 62.0, 46.0, 33.5).domed(5.0, STONE).shaded(0.45),
        oval(50.0, 54.0, 46.0, 34.0).domed(3.0, STONE).shaded(0.9),
        oval(50.0, 54.0, 41.0, 29.6).less(oval(50.0, 54.0, 24.0, 16.0)).flat(1.6, IRON).shaded(0.8),
        oval(50.0, 54.0, 43.0, 31.4).less(oval(50.0, 54.0, 39.4, 28.4)).domed(1.8, BRASS),
        oval(50.0, 54.0, 25.0, 17.0).less(oval(50.0, 54.0, 21.6, 14.0)).domed(1.8, BRASS),
        // The shadow it throws.
        plate(&[(38.0, 47.0), (52.0, 54.0), (76.0, 74.0), (70.0, 77.0), (47.0, 60.0)])
            .flat(0.3, DARK),
    ];
    // The hours round its edge, the one it has come to burning.
    for i in 0..10 {
        let a = (i as f32 * 36.0 + 48.0).to_radians();
        let at = |r: f32| (50.0 + 32.4 * r * a.cos(), 54.0 + 22.8 * r * a.sin());
        let ((ax, ay), (bx, by)) = (at(0.86), at(1.12));
        pieces.push(if i == 0 {
            stroke(&[(ax, ay, 4.2), (bx, by, 5.6)]).lit(SOUL)
        } else {
            stroke(&[(ax, ay, 2.0), (bx, by, 2.8)]).domed(2.0, BRASS)
        });
    }
    pieces.extend([
        // The fin that throws it.
        plate(&[(25.0, 34.0), (33.0, 7.0), (42.0, 5.0), (62.0, 60.0), (56.0, 65.0)])
            .flat(2.0, BRASS)
            .shaded(0.42),
        plate(&[(25.0, 34.0), (33.0, 7.0), (56.0, 65.0)]).flat(2.0, BRASS).shaded(1.25),
        // Chipped, for all that.
        stroke(&[(5.0, 70.0, 2.0), (12.0, 66.0, 1.4), (15.0, 60.0, 0.3)]).cut(),
        stroke(&[(40.0, 97.0, 2.2), (42.0, 87.0, 1.4), (38.0, 81.0, 0.3)]).cut(),
    ]);
    pieces
}

/// A crag of iron, hot at its heart, and a blade broken on it.
pub fn mountain() -> Vec<Piece> {
    let blade = |s: Shape| s.turned(38.0, 78.0, 30.0).moved(-1.4, 0.0);
    vec![
        plate(&[
            (3.0, 95.0), (8.0, 74.0), (16.0, 66.0), (17.0, 46.0), (28.0, 34.0), (32.0, 14.0),
            (41.0, 22.0), (47.0, 40.0), (46.0, 64.0), (52.0, 95.0),
        ])
        .flat(3.0, IRON)
        .shaded(1.35),
        plate(&[
            (41.0, 22.0), (52.0, 26.0), (58.0, 44.0), (68.0, 54.0), (74.0, 72.0), (88.0, 80.0),
            (94.0, 95.0), (46.0, 95.0), (46.0, 64.0), (47.0, 40.0),
        ])
        .flat(3.0, IRON)
        .shaded(0.6),
        plate(&[(16.0, 66.0), (24.0, 58.0), (29.0, 76.0), (24.0, 95.0), (4.0, 95.0), (12.0, 78.0)])
            .ridged(IRON)
            .shaded(1.2),
        plate(&[(62.0, 60.0), (72.0, 74.0), (76.0, 95.0), (58.0, 95.0), (64.0, 80.0)])
            .ridged(IRON)
            .shaded(0.8),
        // Its heart, seen through the split.
        plate(&[
            (37.0, 30.0), (43.0, 42.0), (41.0, 52.0), (50.0, 62.0), (47.0, 74.0), (55.0, 95.0),
            (36.0, 95.0), (40.0, 80.0), (33.0, 68.0), (38.0, 54.0), (34.0, 44.0),
        ])
        .hole(),
        plate(&[
            (37.6, 33.0), (41.0, 43.0), (39.6, 52.0), (48.0, 63.0), (45.0, 74.0), (52.0, 93.0),
            (39.0, 93.0), (43.0, 80.0), (36.0, 68.0), (40.0, 56.0), (36.0, 44.0),
        ])
        .lit(EMBER),
        stroke(&[(47.0, 64.0, 1.8), (56.0, 57.0, 1.4), (59.0, 48.0, 0.3)])
            .and(stroke(&[(38.0, 70.0, 1.8), (30.0, 77.0, 1.6), (31.0, 90.0, 0.3)]))
            .lit(EMBER),
        // The blade, and the end of it that flew.
        blade(plate(&[
            (72.0, 24.0), (84.0, 24.0), (84.0, 56.0), (80.0, 51.0), (77.0, 59.0), (72.0, 53.0),
        ]))
        .ridged(STEEL),
        blade(stroke(&[(65.0, 23.0, 3.2), (78.0, 21.0, 4.0), (91.0, 23.0, 3.2)]))
            .domed(3.6, BRASS),
        blade(stroke(&[(78.0, 17.0, 3.6), (78.0, 7.0, 3.4)])).domed(3.4, LEATHER),
        blade(disc(78.0, 3.0, 4.6)).domed(4.0, BRASS),
        plate(&[(57.0, 5.0), (68.0, 15.0), (65.0, 20.0), (62.0, 29.0), (58.0, 22.0), (54.0, 20.0)])
            .ridged(STEEL)
            .shaded(1.1),
    ]
}
