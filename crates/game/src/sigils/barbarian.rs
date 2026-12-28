//! The Barbarian's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// A scarred hide stretched out on its pegs.
pub fn thick_hide() -> Vec<Piece> {
    let peg = |x: f32, y: f32| disc(x, y, 5.4);
    vec![
        // The pegs, one to a leg.
        peg(8.5, 8.5).and(peg(91.5, 8.5)).and(peg(8.5, 91.5)).and(peg(91.5, 91.5))
            .domed(4.0, IRON)
            .shaded(1.4),
        // Neck, legs and tail are each pulled out to a point.
        soft(&[
            (40.0, 5.0), (60.0, 5.0), (67.0, 17.0), (84.0, 12.0), (89.0, 20.0), (81.0, 37.0),
            (81.0, 62.0), (89.0, 80.0), (84.0, 88.0), (66.0, 83.0), (57.0, 87.0), (50.0, 97.0),
            (43.0, 87.0), (34.0, 83.0), (16.0, 88.0), (11.0, 80.0), (19.0, 62.0), (19.0, 37.0),
            (11.0, 20.0), (16.0, 12.0), (33.0, 17.0),
        ])
        .domed(6.0, HIDE)
        .shaded(0.8),
        // Scraped down to the pale side, but for the fur left round the edge.
        soft(&[
            (43.0, 12.0), (57.0, 12.0), (64.0, 24.0), (79.0, 20.0), (81.0, 25.0), (74.0, 39.0),
            (74.0, 60.0), (81.0, 75.0), (78.0, 80.0), (64.0, 75.0), (54.0, 80.0), (50.0, 86.0),
            (46.0, 80.0), (36.0, 75.0), (22.0, 80.0), (19.0, 75.0), (26.0, 60.0), (26.0, 39.0),
            (19.0, 25.0), (21.0, 20.0), (36.0, 24.0),
        ])
        .domed(3.0, BONE)
        .shaded(0.8)
        .inlaid(),
        // One old wound, sewn shut.
        soft(&[
            (27.0, 28.0), (43.0, 36.0), (58.0, 47.0), (68.0, 59.0), (73.0, 73.0), (57.0, 64.0),
            (43.0, 53.0), (33.0, 41.0),
        ])
        .flat(1.0, BLOOD)
        .shaded(0.7)
        .inlaid(),
        stroke(&[(28.0, 29.0, 0.4), (45.0, 45.0, 2.4), (56.0, 56.0, 2.4),
            (72.0, 72.0, 0.4)]).cut(),
        stitch(39.0, 38.0)
            .and(stitch(51.0, 50.0))
            .and(stitch(63.0, 62.0))
            .domed(2.6, LEATHER)
            .shaded(0.8),
    ]
}

/// One stitch across the wound.
fn stitch(x: f32, y: f32) -> Shape {
    stroke(&[(x - 8.0, y + 8.0, 2.8), (x + 8.0, y - 8.0, 2.8)])
}

/// A plated fist coming straight on, a stud on every knuckle and the thumb
/// shut across the fingers.
pub fn heavy_hands() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(9.0, 50.0, 50.0);
    let mut pieces = vec![
        lean(plate(&[
            (33.0, 66.0), (69.0, 66.0), (80.0, 90.0), (23.0, 90.0),
        ]))
        .domed(9.0, LEATHER),
        lean(stroke(&[
            (22.0, 89.0, 3.6), (50.0, 92.0, 4.0), (80.0, 89.0, 3.6),
        ]))
        .domed(4.0, STEEL)
        .shaded(0.8),
        lean(stroke(&[
            (33.0, 72.0, 3.0), (50.0, 75.0, 3.2), (70.0, 72.0, 3.0),
        ]))
        .domed(3.0, BRASS),
        // The back of the hand, going away behind the knuckles.
        lean(soft(&[
            (15.0, 30.0), (24.0, 12.0), (48.0, 5.0), (74.0, 11.0), (86.0, 30.0), (84.0, 58.0),
            (72.0, 71.0), (32.0, 73.0), (16.0, 58.0),
        ]))
        .domed(9.0, IRON)
        .shaded(0.75),
        // The lames it bends on.
        lean(stroke(&[
            (22.0, 17.0, 0.6), (48.0, 9.5, 1.1), (77.0, 15.0, 0.6),
        ]))
        .cut(),
    ];
    // Little finger first, each lying over the last.
    for (x, top, half) in [
        (77.0, 22.0, 8.6), (60.5, 15.0, 9.4), (42.0, 13.0, 9.8), (23.5, 18.0, 9.6),
    ] {
        let block = |from: f32, to: f32, half: f32| {
            lean(plate(&[
                (x - half + 3.0, from),
                (x + half - 3.0, from),
                (x + half, from + 4.0),
                (x + half - 1.0, to - 3.0),
                (x + half - 4.0, to),
                (x - half + 4.0, to),
                (x - half + 1.0, to - 3.0),
                (x - half, from + 4.0),
            ]))
        };
        pieces.extend([
            block(top + 18.0, top + 45.0, half - 0.6)
                .domed(5.0, IRON)
                .shaded(1.2),
            block(top, top + 22.0, half).domed(5.0, STEEL),
            lean(plate(&[
                (x, top + 3.0),
                (x + 5.4, top + 11.0),
                (x, top + 19.0),
                (x - 5.4, top + 11.0),
            ]))
            .ridged(STEEL)
            .shaded(1.2),
        ]);
    }
    pieces.extend([
        lean(plate(&[
            (12.0, 50.0), (22.0, 49.0), (34.0, 54.0), (58.0, 51.0), (66.0, 56.0), (65.0, 64.0),
            (57.0, 68.0), (36.0, 73.0), (22.0, 70.0), (12.0, 60.0),
        ]))
        .domed(6.0, STEEL)
        .shaded(0.85),
        lean(
            stroke(&[(33.0, 48.0, 1.0), (37.0, 62.0, 1.0), (34.0, 76.0, 1.0)]).and(stroke(&[
                (50.0, 48.0, 1.0), (53.0, 60.0, 1.0), (51.0, 72.0, 1.0),
            ])),
        )
        .cut(),
        lean(disc(27.0, 60.0, 2.4)).domed(2.4, BRASS),
    ]);
    pieces
}

/// Three gusts wrought in brass, each curling over on itself with a streak of
/// firelight blown along under it.
pub fn second_wind() -> Vec<Piece> {
    vec![
        stroke(&[
            (6.0, 44.0, 0.2), (30.0, 40.0, 2.2), (52.0, 38.0, 2.6), (66.0, 30.0, 1.6),
            (68.0, 18.0, 0.2),
        ])
        .lit(EMBER),
        stroke(&[
            (12.0, 24.0, 0.2), (30.0, 25.0, 4.0), (46.0, 25.0, 6.0), (56.0, 16.0, 5.6),
            (47.0, 7.5, 4.0), (38.0, 12.0, 2.6), (42.0, 17.0, 0.4),
        ])
        .ridged(BRASS)
        .shaded(1.3),
        stroke(&[
            (10.0, 70.0, 0.2), (30.0, 71.0, 4.4), (50.0, 71.0, 6.2), (64.0, 80.0, 6.2),
            (57.0, 92.0, 4.6), (45.0, 89.0, 3.2), (48.0, 82.0, 0.4),
        ])
        .ridged(BRASS)
        .shaded(1.3),
        stroke(&[
            (24.0, 63.0, 0.2), (46.0, 61.0, 2.2), (66.0, 63.0, 2.8), (78.0, 70.0, 1.8),
            (82.0, 80.0, 0.2),
        ])
        .lit(EMBER),
        stroke(&[
            (3.0, 53.0, 0.2), (28.0, 50.0, 5.0), (58.0, 51.0, 8.0), (82.0, 47.0, 8.6),
            (88.0, 28.0, 7.0), (75.0, 18.0, 5.0), (66.0, 27.0, 3.6), (73.0, 33.0, 0.4),
        ])
        .ridged(BRASS)
        .shaded(1.3),
    ]
}

/// The corner of a squat battlement, its stones cracked and one tooth broken.
pub fn bulwark() -> Vec<Piece> {
    let line = |a: (f32, f32), b: (f32, f32)| stroke(&[(a.0, a.1, 0.9), (b.0, b.1, 0.9)]);
    type Line = ((f32, f32), (f32, f32));
    let joints = |lines: &[Line]| {
        lines
            .iter()
            .map(|&(a, b)| line(a, b))
            .reduce(Shape::and)
            .expect("there are joints")
            .cut()
    };
    vec![
        plate(&[(17.0, 40.0), (60.0, 40.0), (60.0, 95.0), (13.0, 91.0)])
            .flat(1.6, STONE)
            .shaded(0.9),
        plate(&[
            (60.0, 40.0), (83.0, 40.0), (84.7, 65.0), (80.0, 71.0), (82.5, 77.0), (78.0, 84.0),
            (80.0, 92.0), (60.0, 95.0),
        ])
        .flat(1.6, STONE)
        .shaded(0.24),
        // Blocks that stand proud of the rest, or have weathered paler.
        plate(&[(16.0, 58.0), (31.0, 58.0), (31.0, 69.0), (15.5, 69.0)])
            .flat(1.6, STONE)
            .shaded(1.15),
        plate(&[(45.0, 71.0), (60.0, 71.5), (60.0, 83.0), (45.0, 82.0)])
            .flat(1.6, STONE)
            .shaded(1.2),
        plate(&[(73.0, 58.0), (84.5, 58.0), (85.4, 69.0), (73.0, 70.0)])
            .flat(1.6, STONE)
            .shaded(0.4),
        joints(&[
            ((10.0, 57.5), (60.0, 57.5)),
            ((60.0, 57.5), (90.0, 57.5)),
            ((10.0, 69.5), (60.0, 71.0)),
            ((60.0, 71.0), (90.0, 69.5)),
            ((10.0, 80.5), (60.0, 83.5)),
            ((60.0, 83.5), (90.0, 80.5)),
            ((31.0, 58.0), (31.0, 70.0)),
            ((45.0, 71.0), (45.0, 82.0)),
            ((24.0, 70.0), (23.5, 81.0)),
            ((33.0, 82.0), (33.0, 94.0)),
            ((73.0, 58.0), (73.0, 70.0)),
            ((68.0, 71.0), (68.0, 83.0)),
            ((77.0, 82.0), (78.0, 94.0)),
        ]),
        plate(&[(35.0, 58.0), (42.0, 58.0), (42.0, 81.5), (35.0, 81.0)]).flat(1.0, DARK),
        plate(&[(37.6, 62.0), (40.4, 62.0), (40.4, 79.0), (37.6, 78.6)]).lit(EMBER),
        // Corbels, standing in the shade of the overhang.
        plate(&[(10.0, 40.0), (60.0, 40.0), (60.0, 52.0), (10.0, 52.0)])
            .flat(0.1, STONE)
            .shaded(0.12)
            .inlaid(),
        plate(&[(60.0, 40.0), (90.0, 40.0), (90.0, 52.0), (60.0, 52.0)])
            .flat(0.1, STONE)
            .shaded(0.06)
            .inlaid(),
        plate(&[(13.0, 42.0), (21.0, 42.0), (21.0, 51.0), (17.0, 54.0)])
            .and(plate(&[
                (27.0, 42.0), (35.0, 42.0), (35.0, 51.0), (29.0, 54.0),
            ]))
            .and(plate(&[
                (41.0, 42.0), (49.0, 42.0), (49.0, 51.0), (43.0, 54.0),
            ]))
            .flat(1.6, STONE),
        plate(&[(66.0, 42.0), (72.0, 42.0), (71.0, 54.0), (66.0, 51.0)])
            .and(plate(&[
                (79.0, 42.0), (86.0, 42.0), (84.0, 53.0), (79.0, 51.0),
            ]))
            .flat(1.4, STONE)
            .shaded(0.3),
        plate(&[
            (7.0, 25.0), (13.0, 21.0), (16.0, 14.0), (22.0, 15.0), (29.0, 11.0), (29.0, 27.0),
            (43.0, 25.0), (43.0, 8.5), (60.0, 6.0), (60.0, 43.0), (7.0, 46.0),
        ])
        .flat(2.0, STONE),
        plate(&[
            (60.0, 6.0), (72.0, 8.5), (72.0, 25.5), (80.0, 27.0), (80.0, 10.5), (93.0, 13.5),
            (93.0, 45.0), (60.0, 43.0),
        ])
        .flat(2.0, STONE)
        .shaded(0.27),
        joints(&[
            ((4.0, 36.5), (60.0, 33.0)),
            ((60.0, 33.0), (95.0, 36.5)),
            ((20.0, 36.0), (20.0, 47.0)),
            ((46.0, 34.0), (46.0, 45.0)),
            ((76.0, 35.0), (76.0, 46.0)),
            ((43.0, 21.0), (60.0, 19.0)),
        ]),
        stroke(&[
            (54.0, 2.0, 3.4), (50.0, 13.0, 2.4), (56.0, 23.0, 2.2), (50.0, 33.0, 2.0),
            (54.0, 46.0, 1.7), (50.0, 58.0, 1.2), (53.0, 68.0, 0.2),
        ])
        .cut(),
        soft(&[
            (5.0, 95.0), (7.0, 87.0), (15.0, 85.0), (21.0, 90.0), (20.0, 96.0),
        ])
        .domed(4.0, STONE),
        soft(&[(22.0, 96.0), (24.0, 91.0), (30.0, 91.0), (32.0, 96.0)])
            .domed(3.0, STONE)
            .shaded(0.8),
    ]
}

/// A blade's path all the way round: the sword, and the bright arc of its
/// swing thinning away behind it.
pub fn whirl() -> Vec<Piece> {
    vec![
        arc(50.0, 50.0, 40.0, (-15.0, 0.0), 5.6, (292.0, 0.6)).lit(EMBER),
        plate(&[
            (90.0, 10.0), (85.0, 25.0), (42.0, 68.0), (32.0, 58.0), (75.0, 15.0),
        ])
        .ridged(STEEL),
        stroke(&[(24.0, 48.0, 3.0), (36.0, 63.0, 4.2), (52.0, 76.0, 3.0)]).domed(4.0, BRASS),
        stroke(&[(34.0, 66.0, 4.0), (20.0, 80.0, 3.6)]).domed(4.0, LEATHER),
        disc(16.0, 84.0, 5.6).domed(5.0, BRASS),
    ]
}

/// A horned helm with its mouth wide open, and the bellow going out from it
/// either side.
pub fn war_cry() -> Vec<Piece> {
    vec![
        arc(50.0, 62.0, 36.0, (-32.0, 0.6), 3.0, (32.0, 0.6))
            .mirrored()
            .lit(RAGE),
        arc(50.0, 62.0, 46.0, (-28.0, 0.4), 2.6, (28.0, 0.4))
            .mirrored()
            .lit(RAGE),
        stroke(&[
            (27.0, 36.0, 7.5), (12.0, 31.0, 6.0), (7.0, 16.0, 3.4), (13.0, 3.0, 0.4),
        ])
        .mirrored()
        .domed(7.0, BONE),
        soft(&[
            (50.0, 12.0), (68.0, 18.0), (77.0, 38.0), (76.0, 64.0), (68.0, 88.0), (50.0, 95.0),
            (32.0, 88.0), (24.0, 64.0), (23.0, 38.0), (32.0, 18.0),
        ])
        .domed(16.0, IRON),
        oval(50.0, 73.0, 14.0, 16.0).flat(2.0, DARK),
        plate(&[(41.0, 60.0), (47.0, 60.0), (44.0, 70.0)])
            .mirrored()
            .domed(3.0, BONE),
        plate(&[(41.0, 88.0), (47.0, 89.0), (44.0, 79.0)])
            .mirrored()
            .domed(3.0, BONE),
        soft(&[(28.0, 45.0), (44.0, 51.0), (43.0, 57.0), (30.0, 54.0)])
            .mirrored()
            .flat(1.0, DARK),
        oval(37.0, 52.0, 3.0, 2.0).mirrored().lit(RAGE),
        stroke(&[(24.0, 42.0, 3.6), (50.0, 48.0, 4.6), (76.0, 42.0, 3.6)]).domed(4.0, BRASS),
        stroke(&[(50.0, 10.0, 3.6), (50.0, 30.0, 4.4), (50.0, 58.0, 3.4)]).domed(4.0, BRASS),
        disc(31.0, 32.0, 2.4).mirrored().domed(2.4, BRASS),
        disc(29.0, 66.0, 2.4).mirrored().domed(2.4, BRASS),
        stroke(&[(38.0, 20.0, 0.8), (34.0, 30.0, 0.8), (36.0, 38.0, 0.8)]).cut(),
        disc(50.0, 48.0, 3.0).domed(3.0, BLOOD),
    ]
}

/// A horned skull without its jaw, the horns capped and collared in brass.
pub fn emblem() -> Vec<Piece> {
    let sockets = || {
        mixed(&[
            (26.6, 46.6, false), (37.4, 48.3, false), (47.3, 56.0, true), (46.4, 63.0, false),
            (39.2, 68.0, false), (30.2, 64.0, false),
        ])
        .mirrored()
    };
    let nose = || {
        mixed(&[
            (50.0, 59.0, true), (54.0, 66.0, false), (57.2, 75.0, false), (53.6, 77.5, false),
            (50.0, 73.0, true), (46.4, 77.5, false), (42.8, 75.0, false), (46.0, 66.0, false),
        ])
    };
    vec![
        stroke(&[
            (36.0, 34.0, 9.6), (21.0, 38.0, 8.4), (10.4, 30.0, 6.6), (8.6, 17.0, 4.4),
            (16.0, 4.0, 0.6),
        ])
        .mirrored()
        .domed(7.0, BONE)
        .shaded(0.66),
        stroke(&[(14.0, 45.0, 0.4), (17.5, 38.0, 0.8), (21.0, 32.0, 0.3)])
            .mirrored()
            .cut(),
        stroke(&[(6.0, 39.0, 0.4), (12.0, 34.0, 0.8), (16.0, 27.0, 0.3)])
            .mirrored()
            .cut(),
        stroke(&[(3.0, 28.0, 0.3), (9.0, 26.6, 0.7), (14.0, 23.0, 0.3)])
            .mirrored()
            .cut(),
        stroke(&[(8.4, 17.0, 4.8), (10.6, 10.0, 3.4), (16.4, 4.0, 0.8)])
            .mirrored()
            .domed(4.0, BRASS),
        stroke(&[(4.2, 17.6, 1.4), (8.6, 19.4, 1.9), (13.6, 18.4, 1.4)])
            .mirrored()
            .domed(2.0, BRASS),
        stroke(&[(25.4, 25.0, 1.8), (23.0, 36.0, 2.8), (25.4, 48.0, 1.8)])
            .mirrored()
            .domed(3.0, BRASS),
        // The teeth, set up into the skull.
        plate(&[
            (43.3, 78.0), (49.8, 78.0), (49.5, 92.6), (47.3, 93.4), (44.4, 92.2),
        ])
        .mirrored()
        .domed(3.0, BONE)
        .shaded(0.85),
        plate(&[
            (37.9, 78.0), (43.5, 78.0), (43.5, 90.6), (41.4, 91.6), (39.2, 90.0),
        ])
        .mirrored()
        .domed(3.0, BONE)
        .shaded(0.8),
        stroke(&[(34.9, 77.0, 4.0), (34.3, 86.0, 3.5), (35.8, 93.4, 1.2)])
            .mirrored()
            .domed(3.4, BONE)
            .shaded(0.9),
        soft(&[
            (50.0, 14.3), (63.5, 16.9), (72.5, 27.1), (74.3, 41.5), (72.5, 51.0), (78.8, 57.0),
            (77.0, 67.0), (68.0, 73.0), (65.3, 82.0), (50.0, 84.0), (34.7, 82.0), (32.0, 73.0),
            (23.0, 67.0), (21.2, 57.0), (27.5, 51.0), (25.7, 41.5), (27.5, 27.1), (36.5, 16.9),
        ])
        .domed(16.0, BONE)
        .shaded(0.82),
        sockets().cut(),
        soft(&[
            (29.3, 50.0), (37.4, 51.0), (44.6, 57.5), (43.7, 62.0), (38.3, 65.0), (32.0, 61.0),
        ])
        .mirrored()
        .flat(1.0, DARK),
        sockets().cut(),
        nose().cut(),
        nose().cut(),
        // Cheekbones and a heavy brow.
        stroke(&[(23.0, 58.0, 2.4), (29.3, 68.0, 3.8), (39.2, 72.0, 1.4)])
            .mirrored()
            .domed(4.0, BONE)
            .shaded(0.92),
        stroke(&[(24.8, 46.6, 2.6), (35.6, 44.6, 4.8), (48.2, 54.0, 3.6)])
            .mirrored()
            .domed(5.0, BONE)
            .shaded(0.95),
        // Where the roots run up from the teeth.
        stroke(&[(50.0, 79.0, 0.2), (50.0, 85.0, 0.7)]).cut(),
        stroke(&[(43.2, 78.0, 0.2), (43.4, 85.0, 0.8)])
            .mirrored()
            .cut(),
        stroke(&[(37.4, 75.0, 0.2), (38.1, 85.0, 0.9)])
            .mirrored()
            .cut(),
        // An old blow.
        stroke(&[
            (59.0, 13.0, 2.0), (57.0, 20.0, 1.5), (60.0, 25.0, 1.3), (57.0, 32.0, 0.9),
            (57.5, 39.0, 0.2),
        ])
        .cut(),
        stroke(&[(60.0, 25.0, 1.0), (65.0, 27.5, 0.7), (69.0, 26.5, 0.2)]).cut(),
    ]
}

/// A drop of blood held in an iron claw, a fire lit in it: rage, stored.
pub fn bloodinfused() -> Vec<Piece> {
    vec![
        mixed(&[
            (50.0, 3.0, true), (57.0, 19.0, false), (70.0, 36.0, false), (79.0, 55.0, false),
            (76.0, 73.0, false), (64.0, 85.0, false), (50.0, 88.0, false), (36.0, 85.0, false),
            (24.0, 73.0, false), (21.0, 55.0, false), (30.0, 36.0, false), (43.0, 19.0, false),
        ])
        .domed(20.0, BLOOD)
        .shaded(0.75),
        mixed(&[
            (52.0, 26.0, true), (54.0, 40.0, false), (59.0, 47.0, false), (64.0, 40.0, true),
            (67.0, 54.0, false), (65.0, 68.0, false), (56.0, 78.0, false), (44.0, 78.0, false),
            (34.0, 69.0, false), (33.0, 56.0, false), (34.0, 46.0, true), (41.0, 55.0, false),
            (45.0, 42.0, false),
        ])
        .lit(RAGE),
        // The claw.
        stroke(&[
            (50.0, 91.0, 6.0), (28.0, 88.0, 6.4), (12.0, 72.0, 5.4), (12.0, 54.0, 3.6),
            (22.0, 40.0, 0.4),
        ])
        .mirrored()
        .ridged(IRON)
        .shaded(1.5),
        plate(&[(43.0, 97.0), (50.0, 68.0), (57.0, 97.0)]).ridged(IRON).shaded(1.7),
    ]
}

/// A mask of iron with nothing written on it but the kills, tallied on the
/// brow.
pub fn alexithymia() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(8.0, 50.0, 50.0);
    vec![
        // Its strap, going round behind.
        lean(plate(&[(3.0, 36.0), (24.0, 34.0), (24.0, 48.0), (5.0, 46.0)])).domed(3.0, LEATHER),
        lean(plate(&[(76.0, 34.0), (96.0, 36.0), (94.0, 46.0), (76.0, 48.0)]))
            .domed(3.0, LEATHER)
            .shaded(0.7),
        lean(soft(&[
            (50.0, 5.0), (70.0, 8.0), (84.0, 22.0), (86.0, 44.0), (80.0, 66.0), (67.0, 87.0),
            (50.0, 96.0), (33.0, 87.0), (20.0, 66.0), (14.0, 44.0), (16.0, 22.0), (30.0, 8.0),
        ]))
        .domed(20.0, STEEL)
        .shaded(0.78),
        // The side away from the fire.
        lean(mixed(&[
            (50.0, 5.0, true), (70.0, 8.0, false), (84.0, 22.0, false), (86.0, 44.0, false),
            (80.0, 66.0, false), (67.0, 87.0, false), (50.0, 96.0, true), (52.0, 76.0, false),
            (58.0, 72.0, false), (51.0, 44.0, false),
        ]))
        .domed(14.0, STEEL)
        .shaded(0.4),
        lean(plate(&[(50.0, 38.0), (59.0, 71.0), (50.0, 76.0), (42.0, 71.0)]))
            .ridged(STEEL)
            .shaded(0.85),
        lean(stroke(&[(22.0, 42.0, 2.6), (34.0, 38.0, 4.2), (48.0, 46.0, 2.6)]).mirrored())
            .domed(4.0, STEEL)
            .shaded(0.8),
        lean(plate(&[(23.0, 48.0), (36.0, 45.0), (46.0, 52.0), (45.0, 55.0),
            (34.0, 54.0)]).mirrored())
            .hole(),
        lean(plate(&[(25.0, 48.6), (36.0, 46.4), (44.6, 52.4), (34.0, 53.0)]).mirrored())
            .flat(0.5, DARK),
        lean(
            stroke(&[(28.0, 16.0, 1.6), (27.0, 32.0, 1.6)])
                .and(stroke(&[(35.0, 14.0, 1.6), (34.0, 31.0, 1.6)]))
                .and(stroke(&[(42.0, 13.0, 1.6), (41.0, 31.0, 1.6)]))
                .and(stroke(&[(21.0, 30.0, 1.6), (49.0, 16.0, 1.6)])),
        )
        .cut(),
        lean(stroke(&[(24.0, 60.0, 0.4), (32.0, 66.0, 1.4), (34.0, 78.0, 0.4)])).cut(),
    ]
}

/// A maul brought down, and the ground split every way from under it.
pub fn earthshaker() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(17.0, 50.0, 64.0);
    vec![
        lean(stroke(&[(50.0, 6.0, 4.6), (50.0, 34.0, 4.8)])).domed(4.4, WOOD),
        lean(stroke(&[(50.0, 4.0, 5.6), (50.0, 9.0, 5.6)])).domed(4.4, BRASS),
        // Slabs thrown up either side.
        plate(&[(2.0, 48.0), (13.0, 42.0), (27.0, 70.0), (15.0, 80.0)]).flat(3.0, STONE),
        plate(&[(98.0, 46.0), (88.0, 40.0), (76.0, 68.0), (86.0, 80.0)])
            .flat(3.0, STONE)
            .shaded(0.5),
        plate(&[
            (3.0, 78.0), (22.0, 68.0), (50.0, 65.0), (80.0, 68.0), (97.0, 78.0), (90.0, 90.0),
            (68.0, 97.0), (30.0, 97.0), (9.0, 90.0),
        ])
        .domed(6.0, STONE)
        .shaded(0.6),
        // The way it split.
        stroke(&[(48.0, 73.0, 5.0), (28.0, 77.0, 3.0), (18.0, 84.0, 2.6), (4.0, 85.0, 0.3)])
            .and(stroke(&[(49.0, 74.0, 5.0), (42.0, 86.0, 3.4), (32.0, 98.0, 0.6)]))
            .and(stroke(&[(51.0, 74.0, 5.0), (59.0, 85.0, 3.4), (64.0, 98.0, 0.6)]))
            .and(stroke(&[(52.0, 73.0, 5.0), (72.0, 76.0, 3.0), (82.0, 83.0, 2.6),
                (96.0, 83.0, 0.3)]))
            .lit(EMBER),
        // The head of it.
        lean(plate(&[
            (23.0, 30.0), (77.0, 30.0), (83.0, 37.0), (83.0, 62.0), (77.0, 69.0), (23.0, 69.0),
            (17.0, 62.0), (17.0, 37.0),
        ]))
        .domed(7.0, STEEL)
        .shaded(0.72),
        lean(plate(&[(30.0, 27.5), (39.0, 27.5), (39.0, 71.0), (30.0, 71.0)]).mirrored())
            .domed(3.0, BRASS),
        lean(plate(&[(50.0, 37.0), (57.0, 49.5), (50.0, 62.0), (43.0, 49.5)])).ridged(STEEL),
    ]
}

/// A cleaver, wet along its edge.
pub fn butcher() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-38.0, 50.0, 50.0);
    vec![
        lean(stroke(&[(76.0, 40.0, 5.6), (92.0, 40.0, 5.0), (106.0, 43.0, 6.4)])).domed(5.0, WOOD),
        lean(disc(88.0, 40.2, 1.8).and(disc(99.0, 41.6, 1.8))).domed(1.8, BRASS),
        lean(plate(&[(70.0, 32.0), (78.0, 33.0), (78.0, 48.0), (70.0, 49.0)])).domed(3.0, BRASS),
        lean(mixed(&[
            (2.0, 30.0, true), (40.0, 27.0, false), (72.0, 30.0, true), (72.0, 53.0, true),
            (66.0, 74.0, true), (36.0, 78.0, false), (0.0, 72.0, true),
        ]))
        .flat(2.4, STEEL)
        .shaded(0.9),
        // The bevel ground on it.
        lean(mixed(&[
            (0.6, 62.0, true), (36.0, 66.0, false), (68.4, 63.0, true), (66.0, 74.0, true),
            (36.0, 78.0, false), (0.0, 72.0, true),
        ]))
        .flat(1.0, STEEL)
        .shaded(1.35),
        lean(disc(12.0, 40.0, 4.6)).hole(),
        // Wet.
        lean(mixed(&[
            (0.0, 74.0, true), (0.6, 56.0, false), (10.0, 58.0, false), (18.0, 50.0, false),
            (25.0, 60.0, false), (36.0, 56.0, false), (44.0, 66.0, false), (56.0, 64.0, false),
            (66.0, 75.0, true), (36.0, 79.0, false),
        ]))
        .domed(4.0, BLOOD)
        .inlaid(),
        mixed(&[
            (42.0, 78.0, true), (46.0, 87.0, false), (42.0, 95.0, false), (37.0, 87.0, false),
        ])
        .domed(5.0, BLOOD),
    ]
}

/// A war drum, and the two bones that beat it.
pub fn drumbeat() -> Vec<Piece> {
    let bone = |from: (f32, f32), to: (f32, f32), tone: f32| {
        stroke(&[(from.0, from.1, 4.0), (to.0, to.1, 3.6)])
            .and(disc(from.0 - 2.6, from.1 + 2.6, 4.6))
            .and(disc(from.0 + 2.6, from.1 - 1.0, 4.6))
            .and(disc(to.0, to.1, 6.0))
            .domed(4.0, BONE)
            .shaded(tone)
    };
    vec![
        mixed(&[
            (8.0, 46.0, true), (92.0, 46.0, true), (88.0, 72.0, false), (74.0, 90.0, true),
            (62.0, 95.0, false), (50.0, 96.0, false), (38.0, 95.0, false), (26.0, 90.0, true),
            (12.0, 72.0, false),
        ])
        .domed(18.0, WOOD)
        .shaded(0.62),
        // Laced down tight.
        stroke(&[
            (10.0, 50.0, 2.2), (29.0, 90.0, 2.2), (39.0, 59.0, 2.2), (50.0, 95.0, 2.2),
            (61.0, 59.0, 2.2), (71.0, 90.0, 2.2), (90.0, 50.0, 2.2),
        ])
        .domed(2.0, HIDE)
        .shaded(1.35),
        stroke(&[(27.0, 89.0, 3.6), (50.0, 95.0, 3.8), (73.0, 89.0, 3.6)])
            .domed(3.4, IRON)
            .shaded(1.3),
        oval(50.0, 45.0, 45.0, 17.5).domed(4.0, IRON).shaded(1.3),
        oval(50.0, 43.0, 40.0, 14.0).domed(5.0, HIDE).dyed([146, 118, 82]),
        // Old blood, where it is struck.
        soft(&[(34.0, 42.0), (48.0, 36.0), (66.0, 38.0), (68.0, 46.0), (54.0, 51.0), (40.0, 49.0)])
            .flat(0.4, HIDE)
            .dyed([110, 34, 24])
            .inlaid(),
        stroke(&[(26.0, 36.0, 3.0), (43.0, 46.0, 4.0)]).shadow(4.0),
        bone((13.0, 9.0), (43.0, 40.0), 1.0),
        bone((89.0, 8.0), (62.0, 36.0), 0.85),
    ]
}

/// A coin with a skull struck on it, paid in blood.
pub fn blood_price() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-10.0, 50.0, 48.0);
    let around = |a: f32| {
        let (s, c) = a.to_radians().sin_cos();
        (46.0 + 41.0 * c, 48.0 + 43.0 * s)
    };
    // Notched round its rim.
    let notches = (0..14)
        .map(|i| around(i as f32 * 360.0 / 14.0))
        .map(|(x, y)| disc(x, y, 2.4))
        .reduce(Shape::and)
        .expect("there are notches");
    vec![
        lean(oval(55.0, 50.0, 41.0, 43.0)).domed(4.0, BRASS).shaded(0.45),
        lean(oval(46.0, 48.0, 41.0, 43.0)).domed(5.0, BRASS).shaded(1.25),
        lean(notches).cut(),
        lean(oval(46.0, 48.0, 31.0, 33.0)).cut(),
        lean(oval(46.0, 48.0, 31.0, 33.0)).flat(1.0, BRASS).shaded(0.45),
        lean(mixed(&[
            (46.0, 23.0, false), (62.0, 28.0, false), (68.0, 43.0, false), (64.0, 55.0, false),
            (57.0, 60.0, true), (56.0, 73.0, true), (36.0, 73.0, true), (35.0, 60.0, true),
            (28.0, 55.0, false), (24.0, 43.0, false), (30.0, 28.0, false),
        ]))
        .domed(8.0, BRASS)
        .shaded(1.25),
        lean(oval(37.0, 47.0, 6.0, 6.6).and(oval(55.0, 47.0, 6.0, 6.6))).hole(),
        lean(plate(&[(46.0, 54.0), (49.0, 61.0), (43.0, 61.0)])).hole(),
        lean(stroke(&[(42.6, 65.0, 0.9), (42.6, 74.0, 1.1)])
            .and(stroke(&[(49.4, 65.0, 0.9), (49.4, 74.0, 1.1)])))
        .cut(),
        // It has run down from the rim, and off it.
        soft(&[
            (38.0, 6.0), (54.0, 3.0), (72.0, 9.0), (86.0, 22.0), (92.0, 38.0), (90.0, 50.0),
            (85.0, 46.0), (82.0, 36.0), (77.0, 34.0), (74.0, 42.0), (74.0, 66.0), (73.0, 84.0),
            (68.0, 95.0), (63.0, 84.0), (63.0, 60.0), (61.0, 38.0), (56.0, 30.0), (52.0, 34.0),
            (50.0, 43.0), (45.0, 45.0), (42.0, 38.0), (42.0, 24.0), (36.0, 15.0),
        ])
        .domed(5.0, BLOOD),
    ]
}

/// A standard in rags, still up on its heap of stones.
pub fn last_stand() -> Vec<Piece> {
    const RED: [u8; 3] = [116, 28, 20];
    let rock = |points: &[(f32, f32)], tone: f32| plate(points).domed(5.0, STONE).shaded(tone);
    vec![
        stroke(&[(47.0, 90.0, 3.6), (36.0, 14.0, 3.2)]).domed(3.4, WOOD),
        plate(&[(33.0, 1.0), (41.0, 12.0), (37.4, 24.0), (29.6, 13.0)]).ridged(STEEL).shaded(1.1),
        // The cloth, streaming and torn.
        mixed(&[
            (37.0, 20.0, true), (54.0, 15.0, false), (70.0, 23.0, false), (95.0, 14.0, true),
            (87.0, 26.0, false), (92.0, 34.0, true), (82.0, 38.0, false), (94.0, 50.0, true),
            (78.0, 51.0, false), (80.0, 64.0, true), (66.0, 55.0, false), (56.0, 56.0, false),
            (54.0, 66.0, true), (48.0, 60.0, false), (43.0, 62.0, true),
        ])
        .domed(7.0, CLOTH)
        .dyed(RED),
        stroke(&[(42.0, 26.0, 0.3), (56.0, 24.0, 2.6), (70.0, 32.0, 3.2), (90.0, 24.0, 0.3)])
            .and(stroke(&[(44.0, 46.0, 0.3), (58.0, 42.0, 2.6), (72.0, 46.0, 2.8),
                (90.0, 46.0, 0.3)]))
            .ridged(CLOTH)
            .dyed(RED)
            .shaded(1.3)
            .inlaid(),
        soft(&[(58.0, 29.0), (66.0, 32.0), (66.0, 39.0), (59.0, 38.0)]).hole(),
        stroke(&[(33.0, 22.0, 2.0), (42.0, 20.0, 2.0)])
            .and(stroke(&[(38.0, 57.0, 2.0), (47.0, 55.0, 2.0)]))
            .domed(2.0, LEATHER),
        rock(&[(30.0, 76.0), (44.0, 68.0), (62.0, 71.0), (68.0, 84.0), (46.0, 90.0),
            (32.0, 88.0)], 0.9),
        rock(&[(4.0, 90.0), (12.0, 80.0), (28.0, 79.0), (38.0, 88.0), (36.0, 97.0),
            (6.0, 97.0)], 1.0),
        rock(&[(34.0, 90.0), (46.0, 83.0), (60.0, 85.0), (67.0, 97.0), (34.0, 97.0)], 0.8),
        rock(&[(62.0, 86.0), (74.0, 78.0), (90.0, 82.0), (96.0, 97.0), (64.0, 97.0)], 0.6),
    ]
}

/// A headsman's axe, let fall in the block.
pub fn executioner() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(28.0, 46.0, 62.0);
    vec![
        // The block, its rings to the fire.
        mixed(&[
            (12.0, 66.0, true), (88.0, 66.0, true), (86.0, 82.0, false), (90.0, 94.0, true),
            (70.0, 97.0, false), (30.0, 97.0, false), (10.0, 94.0, true), (14.0, 82.0, false),
        ])
        .domed(9.0, WOOD)
        .shaded(0.65),
        stroke(&[(24.0, 76.0, 0.4), (25.0, 86.0, 1.4), (23.0, 96.0, 0.6)])
            .and(stroke(&[(42.0, 80.0, 0.4), (43.0, 88.0, 1.4), (42.0, 97.0, 0.6)]))
            .and(stroke(&[(66.0, 79.0, 0.4), (65.0, 88.0, 1.4), (67.0, 97.0, 0.6)]))
            .cut(),
        oval(50.0, 67.0, 39.0, 12.0).domed(3.0, WOOD).shaded(1.35),
        oval(50.0, 67.0, 28.0, 8.0).less(oval(50.0, 67.0, 26.0, 6.4)).cut(),
        soft(&[(22.0, 68.0), (40.0, 62.0), (60.0, 66.0), (66.0, 72.0), (56.0, 77.0), (53.0, 88.0),
            (49.0, 90.0), (47.0, 78.0), (30.0, 75.0)])
        .domed(3.0, BLOOD),
        lean(stroke(&[(53.0, -8.0, 3.8), (54.0, 20.0, 4.2), (53.0, 44.0, 4.2)])).domed(4.0, WOOD),
        lean(stroke(&[(53.0, -9.0, 5.0), (53.0, -5.0, 5.0)])).domed(4.0, BRASS),
        // The blade, driven in.
        lean(mixed(&[
            (47.0, 26.0, true), (60.0, 26.0, true), (62.0, 40.0, false), (76.0, 60.0, true),
            (52.0, 68.0, false), (24.0, 62.0, true), (42.0, 42.0, false),
        ]))
        .flat(2.4, STEEL)
        .shaded(0.8),
        lean(mixed(&[
            (71.0, 52.6, true), (76.0, 60.0, true), (52.0, 68.0, false), (24.0, 62.0, true),
            (30.0, 55.0, true), (50.0, 59.0, false),
        ]))
        .flat(1.0, STEEL)
        .shaded(1.35),
        lean(plate(&[(45.0, 24.0), (62.0, 24.0), (62.0, 36.0), (45.0, 36.0)]))
            .domed(3.0, IRON)
            .shaded(1.4),
    ]
}

/// Boulders coming down a slope, one over another.
pub fn avalanche() -> Vec<Piece> {
    // A boulder, by its middle: the whole of it, the face to the fire, the
    // face away from it.
    let boulder = |x: f32, y: f32, r: f32, turn: f32, tone: f32| {
        let at = |points: &[(f32, f32)]| {
            let points: Vec<_> = points.iter().map(|p| (x + p.0 * r, y + p.1 * r)).collect();
            plate(&points).turned(turn, x, y)
        };
        [
            at(&[
                (-0.5, -0.9), (0.3, -1.0), (0.9, -0.5), (1.0, 0.3), (0.5, 0.9), (-0.4, 1.0),
                (-1.0, 0.4), (-0.9, -0.4),
            ])
            .domed(r * 0.3, STONE)
            .shaded(tone * 0.6),
            at(&[(-0.45, -0.75), (0.25, -0.85), (0.1, 0.0), (-0.75, 0.25), (-0.75, -0.35)])
                .flat(1.2, STONE)
                .shaded(tone * 1.2),
            at(&[(0.25, 0.1), (0.85, 0.2), (0.45, 0.75), (-0.3, 0.85), (-0.6, 0.4)])
                .flat(1.2, STONE)
                .shaded(tone * 0.6),
        ]
    };
    let mut pieces = vec![
        // What is left of the slope.
        plate(&[(3.0, 40.0), (18.0, 48.0), (28.0, 64.0), (54.0, 80.0), (74.0, 85.0), (97.0, 96.0),
            (58.0, 97.0), (40.0, 92.0), (28.0, 95.0), (16.0, 80.0), (5.0, 76.0)])
        .flat(3.0, HIDE)
        .shaded(0.6),
    ];
    pieces.extend(boulder(83.0, 16.0, 11.0, 70.0, 0.9));
    pieces.extend(boulder(19.0, 27.0, 17.0, -20.0, 0.95));
    pieces.extend(boulder(82.0, 71.0, 15.0, 40.0, 0.9));
    pieces.extend(boulder(54.0, 47.0, 30.0, 4.0, 1.3));
    pieces.extend(boulder(21.0, 76.0, 8.0, 10.0, 1.1));
    pieces
}

/// A helmed warrior, axe up, standing in a red mist with their eyes alight.
pub fn red_mist() -> Vec<Piece> {
    vec![
        // The mist, burning behind.
        disc(50.0, 34.0, 27.0)
            .and(disc(26.0, 42.0, 19.0))
            .and(disc(77.0, 44.0, 17.0))
            .and(disc(18.0, 66.0, 14.0))
            .and(disc(83.0, 68.0, 13.0))
            .and(stroke(&[(20.0, 30.0, 9.0), (12.0, 18.0, 5.0), (20.0, 7.0, 0.4)]))
            .and(stroke(&[(50.0, 12.0, 8.0), (62.0, 6.0, 4.0), (72.0, 9.0, 0.4)]))
            .and(stroke(&[(20.0, 74.0, 9.0), (50.0, 82.0, 12.0), (80.0, 76.0, 9.0)]))
            .lit(RAGE)
            .shaded(0.3),
        // The axe.
        stroke(&[(75.0, 94.0, 3.2), (85.0, 9.0, 3.2)]).domed(3.0, WOOD).shaded(0.8),
        mixed(&[(84.0, 14.0, true), (76.0, 15.0, false), (66.0, 5.0, true), (62.0, 24.0, false),
            (68.0, 45.0, true), (75.0, 34.0, false), (82.0, 33.0, true)])
        .flat(2.4, STEEL),
        // Furs, a beard, and the helm.
        mixed(&[
            (28.0, 56.0, false), (60.0, 56.0, false), (80.0, 62.0, false), (88.0, 76.0, false),
            (88.0, 94.0, true), (4.0, 94.0, true), (5.0, 74.0, false), (12.0, 62.0, false),
        ])
        .domed(9.0, HAIR)
        .shaded(0.45),
        soft(&[(26.0, 42.0), (62.0, 42.0), (62.0, 60.0), (52.0, 74.0), (44.0, 84.0), (36.0, 74.0),
            (26.0, 60.0)])
        .domed(8.0, HAIR)
        .shaded(0.7),
        mixed(&[
            (44.0, 14.0, false), (58.0, 19.0, false), (66.0, 34.0, false), (67.0, 54.0, true),
            (56.0, 58.0, false), (49.0, 53.0, true), (44.0, 62.0, true), (39.0, 53.0, true),
            (32.0, 58.0, false), (21.0, 54.0, true), (22.0, 34.0, false), (30.0, 19.0, false),
        ])
        .domed(9.0, IRON)
        .shaded(0.85),
        mixed(&[(24.0, 40.0, true), (34.0, 42.0, false), (42.0, 51.0, true), (30.0, 53.0, false)])
            .and(mixed(&[
                (64.0, 40.0, true), (54.0, 42.0, false), (46.0, 51.0, true), (58.0, 53.0, false),
            ]))
            .lit(RAGE),
        stroke(&[(22.0, 36.0, 2.4), (44.0, 40.0, 3.4), (66.0, 36.0, 2.4)])
            .domed(3.0, BRASS)
            .shaded(0.8),
        // And drifting across in front.
        stroke(&[(3.0, 74.0, 0.3), (24.0, 80.0, 5.0), (52.0, 75.0, 5.6), (76.0, 80.0, 5.0),
            (97.0, 72.0, 0.3)])
        .and(stroke(&[(5.0, 93.0, 0.3), (30.0, 93.0, 4.0), (56.0, 90.0, 5.6), (78.0, 93.0, 4.0),
            (95.0, 90.0, 0.3)]))
        .lit(RAGE)
        .shaded(0.55),
    ]
}
