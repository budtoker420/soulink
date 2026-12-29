//! The Rogue's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// Leather blacked with soot, to be worn at night.
const DUSK: [u8; 3] = [58, 56, 62];

/// A thief's mask with a dagger driven aslant through it, and a drop of venom
/// falling from the point.
pub fn emblem() -> Vec<Piece> {
    let hang = |s: Shape| s.turned(5.0, 50.0, 54.0).moved(0.0, 3.0);
    let stab = |s: Shape| s.turned(-35.0, 50.0, 50.0);
    let mask = |inset: f32| {
        let i = inset;
        mixed(&[
            (50.0, 40.0 + i, false), (38.0, 33.0 + i, false), (22.0, 28.0 + i, false),
            (3.0 + i * 1.5, 24.0 + i * 1.6, true), (4.0 + i, 42.0, false),
            (9.0 + i, 58.0 - i * 0.4, false), (20.0 + i * 0.4, 71.0 - i, false),
            (34.0, 73.0 - i, false), (44.0 - i * 0.4, 65.0 - i, false), (50.0, 60.0 - i, false),
        ])
        .mirrored()
    };
    let eyes = || {
        mixed(&[
            (12.0, 41.0, true), (24.0, 43.0, false), (35.0, 49.0, false), (41.0, 57.0, true),
            (30.0, 59.0, false), (18.6, 53.0, false),
        ])
        .mirrored()
    };
    vec![
        // Its ties, hanging loose behind.
        mixed(&[
            (7.0, 50.0, true), (17.0, 56.0, true), (19.0, 70.0, false), (16.0, 82.0, false),
            (25.0, 96.0, true), (15.0, 92.0, true), (6.0, 96.0, true), (7.0, 80.0, false),
            (9.0, 66.0, false),
        ])
        .ridged(LEATHER)
        .shaded(0.85),
        mixed(&[
            (12.0, 58.0, true), (22.0, 60.0, true), (29.0, 72.0, false), (31.0, 82.0, false),
            (42.0, 92.0, true), (31.0, 91.0, true), (25.0, 97.0, true), (22.0, 84.0, false),
            (18.0, 72.0, false),
        ])
        .ridged(LEATHER)
        .shaded(0.6),
        // The mask: blacked leather, bound round its edge in hide.
        hang(mask(0.0)).domed(3.0, HIDE).shaded(0.9),
        hang(mask(4.2)).domed(9.0, LEATHER).dyed(DUSK),
        hang(stroke(&[(10.0, 35.6, 0.5), (24.0, 37.0, 3.0), (41.0, 48.0, 2.2)]).mirrored())
            .domed(3.4, LEATHER)
            .dyed(DUSK)
            .shaded(1.5),
        hang(stroke(&[(17.0, 60.0, 0.4), (28.0, 65.0, 2.2), (40.0, 62.0, 0.4)]).mirrored())
            .domed(2.4, LEATHER)
            .dyed(DUSK)
            .shaded(1.35),
        hang(eyes()).hole(),
        hang(eyes()).hole(),
        // Where the dagger has gone in, and the leather split by it.
        stab(plate(&[(37.0, 14.0), (63.0, 14.0), (63.0, 78.0), (50.0, 98.0), (37.0, 78.0)]))
            .shadow(8.0),
        stab(plate(&[
            (41.8, 20.0), (58.2, 20.0), (56.8, 78.0), (50.0, 101.0), (43.2, 78.0),
        ]))
        .ridged(STEEL)
        .shaded(1.3),
        stab(plate(&[(47.4, 28.0), (52.6, 28.0), (51.4, 66.0), (50.0, 74.0), (48.6, 66.0)])).cut(),
        stab(plate(&[(59.4, 58.0), (54.6, 60.6), (59.4, 63.0)])).cut(),
        // The grip, bound in wire, its pommel, and the guard forged to points.
        stab(plate(&[(44.4, -4.0), (55.6, -4.0), (56.2, 16.0), (43.8, 16.0)]))
            .domed(4.6, LEATHER),
        stab(
            stroke(&[(43.6, 3.0, 1.3), (56.4, 0.4, 1.3)])
                .and(stroke(&[(43.6, 8.4, 1.3), (56.4, 5.8, 1.3)]))
                .and(stroke(&[(43.6, 13.8, 1.3), (56.4, 11.2, 1.3)])),
        )
        .domed(1.3, BRASS),
        stab(plate(&[(50.0, -13.0), (58.0, -7.0), (55.0, 0.0), (45.0, 0.0), (42.0, -7.0)]))
            .ridged(BRASS),
        stab(
            plate(&[
                (50.0, 12.0), (62.0, 14.0), (71.0, 11.0), (78.0, 16.0), (70.0, 22.0),
                (60.0, 24.0), (50.0, 26.0),
            ])
            .mirrored(),
        )
        .ridged(BRASS)
        .shaded(1.1),
        stab(plate(&[(50.0, 9.0), (57.6, 18.0), (50.0, 31.0), (42.4, 18.0)]))
            .ridged(BRASS)
            .shaded(1.3),
        drop(79.0, 95.0, 3.6).lit(VENOM),
    ]
}

/// A cat's print pressed into a flagstone: here, and not heard.
pub fn soft_soles() -> Vec<Piece> {
    let pad = || {
        soft(&[
            (50.0, 47.0), (61.0, 51.0), (68.0, 62.0), (75.0, 71.0), (71.0, 82.0), (60.0, 82.0),
            (50.0, 79.0), (40.0, 82.0), (29.0, 82.0), (25.0, 71.0), (32.0, 62.0), (39.0, 51.0),
        ])
    };
    let toes = || {
        oval(39.0, 27.0, 8.4, 12.0)
            .turned(-6.0, 39.0, 27.0)
            .and(oval(20.6, 44.0, 7.6, 11.0).turned(-24.0, 20.6, 44.0))
            .mirrored()
    };
    let walk = |s: Shape| s.turned(12.0, 50.0, 52.0);
    vec![
        plate(&[
            (6.0, 12.0), (18.0, 6.0), (60.0, 8.0), (92.0, 5.0), (95.0, 40.0), (93.0, 74.0),
            (84.0, 80.0), (86.0, 92.0), (44.0, 95.0), (8.0, 93.0), (5.0, 50.0),
        ])
        .flat(3.0, STONE)
        .shaded(1.1),
        stroke(&[(95.0, 18.0, 1.6), (86.0, 24.0, 1.3), (82.0, 20.0, 1.0), (74.0, 6.0, 0.3)]).cut(),
        stroke(&[(5.0, 74.0, 1.6), (13.0, 77.0, 1.2), (17.0, 95.0, 0.4)]).cut(),
        walk(pad()).hole(),
        walk(toes()).hole(),
        // Soft dark skin's grain, at the bottom of it.
        walk(soft(&[
            (50.0, 54.0), (60.0, 60.0), (68.0, 71.0), (64.0, 77.0), (50.0, 74.0), (36.0, 77.0),
            (32.0, 71.0), (40.0, 60.0),
        ]))
        .domed(8.0, LEATHER)
        .shaded(0.75),
        walk(
            oval(39.0, 28.0, 4.6, 7.6)
                .turned(-6.0, 39.0, 28.0)
                .and(oval(21.0, 45.0, 4.0, 7.0).turned(-24.0, 21.0, 45.0))
                .mirrored(),
        )
        .domed(4.0, LEATHER)
        .shaded(0.75),
    ]
}

/// Two knives, one turned each way.
pub fn knife_work() -> Vec<Piece> {
    let mut pieces = Vec::new();
    for (half, tone) in [(180.0, 0.85), (0.0, 1.05)] {
        let at = |s: Shape| s.moved(-17.6, 0.0).turned(38.0 + half, 50.0, 50.0);
        pieces.extend([
            // A single edge, clipped at the point.
            at(mixed(&[
                (43.0, 56.0, true), (42.0, 26.0, false), (44.0, 13.0, true), (52.0, 4.0, true),
                (59.0, 20.0, false), (60.0, 40.0, false), (57.0, 56.0, true),
            ]))
            .ridged(STEEL)
            .shaded(tone),
            at(stroke(&[(47.0, 18.0, 0.4), (46.6, 34.0, 1.5), (47.0, 52.0, 1.0)])).cut(),
            at(stroke(&[(50.0, 60.0, 5.4), (51.0, 74.0, 6.0), (47.0, 90.0, 5.0)]))
                .domed(5.0, WOOD)
                .shaded(tone * 0.8),
            at(stroke(&[(38.0, 60.0, 2.6), (50.0, 57.0, 3.8), (64.0, 57.0, 3.0)]))
                .domed(3.4, BRASS)
                .shaded(tone),
            at(disc(50.6, 69.0, 2.0).and(disc(50.0, 79.0, 2.0))).domed(1.8, BRASS),
            at(stroke(&[(41.0, 90.0, 2.4), (47.0, 92.0, 3.4), (53.0, 89.0, 2.4)]))
                .domed(3.0, BRASS)
                .shaded(tone),
        ]);
    }
    pieces
}

/// A chest full of air: the ribs, and breath burning behind them.
pub fn catch_breath() -> Vec<Piece> {
    let lung = |s: Shape| s.mirrored().lit(EMBER);
    let mut pieces = vec![
        lung(soft(&[
            (45.0, 26.0), (46.0, 50.0), (43.0, 74.0), (29.0, 88.0), (14.0, 84.0), (13.0, 58.0),
            (22.0, 32.0), (35.0, 18.0),
        ]))
        .shaded(0.34),
        lung(soft(&[
            (39.0, 32.0), (40.0, 52.0), (37.0, 70.0), (28.0, 78.0), (21.0, 74.0), (22.0, 56.0),
            (30.0, 36.0),
        ])),
        stroke(&[(50.0, 8.0, 5.0), (50.0, 40.0, 5.0), (50.0, 92.0, 4.6)])
            .domed(4.0, BONE)
            .shaded(0.6),
        (0..4)
            .map(|i| stroke(&[
                (43.0, 73.0 + 6.0 * i as f32, 1.0), (57.0, 73.0 + 6.0 * i as f32, 1.0),
            ]))
            .reduce(Shape::and)
            .expect("there are joints")
            .cut(),
    ];
    // Lowest first, so that each hangs over the one below it.
    for (y, out, fall, end) in [
        (59.0, 39.0, 21.0, 24.0), (42.0, 42.0, 18.0, 27.0), (26.0, 37.0, 14.0, 26.0),
    ] {
        pieces.push(
            stroke(&[
                (48.0, y, 3.4), (50.0 - out * 0.6, y - 3.0, 3.6), (50.0 - out, y + fall * 0.5, 3.6),
                (50.0 - out * 0.92, y + fall, 3.0), (50.0 - end, y + fall * 1.2, 0.4),
            ])
            .mirrored()
            .domed(3.2, BONE),
        );
    }
    pieces.extend([
        // Collarbones and breastbone.
        stroke(&[(48.0, 15.0, 4.0), (32.0, 9.0, 3.6), (13.0, 13.0, 4.8)])
            .mirrored()
            .domed(4.0, BONE)
            .shaded(1.05),
        mixed(&[
            (42.0, 12.0, true), (58.0, 12.0, true), (55.0, 24.0, false), (56.0, 50.0, false),
            (50.0, 69.0, true), (44.0, 50.0, false), (45.0, 24.0, false),
        ])
        .domed(4.0, BONE)
        .shaded(1.1),
        stroke(&[(43.0, 27.0, 0.9), (57.0, 27.0, 0.9)]).cut(),
    ]);
    pieces
}

/// A pot on the boil with a bone left in it, and nothing you would drink.
pub fn strong_brew() -> Vec<Piece> {
    let boil = |s: Shape, tone: f32| s.lit(VENOM).shaded(tone);
    vec![
        stroke(&[(26.0, 80.0, 5.0), (20.0, 95.0, 3.0)]).mirrored().domed(4.0, IRON).shaded(0.8),
        soft(&[
            (14.0, 44.0), (86.0, 44.0), (93.0, 60.0), (87.0, 78.0), (70.0, 91.0), (50.0, 94.0),
            (30.0, 91.0), (13.0, 78.0), (7.0, 60.0),
        ])
        .domed(15.0, IRON)
        .shaded(1.15),
        oval(50.0, 42.0, 44.0, 13.0).domed(4.0, IRON).shaded(1.5),
        oval(50.0, 41.0, 36.0, 8.6).flat(0.6, DARK),
        boil(oval(50.0, 42.0, 35.0, 7.6), 0.34),
        // What went into it.
        stroke(&[(54.0, 44.0, 4.6), (66.0, 26.0, 4.0), (76.0, 11.0, 4.6)])
            .and(disc(73.0, 7.6, 4.8))
            .and(disc(81.0, 12.0, 4.8))
            .domed(4.0, BONE),
        // It heaves, and goes over the rim.
        boil(
            disc(32.0, 37.0, 9.0)
                .and(disc(48.0, 40.0, 10.0))
                .and(disc(65.0, 42.0, 7.0))
                .and(stroke(&[(27.0, 43.0, 7.0), (26.0, 58.0, 4.6), (27.0, 74.0, 5.4)]))
                .and(stroke(&[(42.0, 48.0, 5.0), (43.0, 58.0, 3.4), (42.0, 63.0, 4.0)])),
            0.45,
        ),
        boil(
            oval(30.0, 34.0, 5.4, 4.2)
                .and(oval(46.0, 37.0, 6.0, 4.6))
                .and(stroke(&[(26.0, 48.0, 2.6), (25.0, 60.0, 2.0), (26.0, 74.0, 3.2)])),
            1.0,
        ),
        // The reek of it.
        boil(stroke(&[
            (32.0, 25.0, 0.4), (24.0, 17.0, 3.6), (33.0, 9.0, 2.8), (28.0, 3.5, 0.3),
        ]), 0.4),
        boil(stroke(&[
            (48.0, 27.0, 0.4), (54.0, 18.0, 3.0), (47.0, 11.0, 2.2), (51.0, 5.0, 0.3),
        ]), 0.3),
        // Rings to hang it by.
        arc(10.0, 62.0, 8.0, (60.0, 2.0), 2.8, (300.0, 2.0))
            .moved(3.0, 0.0)
            .mirrored()
            .domed(2.4, BRASS),
        disc(63.0, 74.0, 2.8).and(disc(78.0, 69.0, 2.8)).domed(2.4, IRON).shaded(1.8),
    ]
}

/// Someone standing, and someone hooded at their back with a blade already
/// across their throat.
pub fn shadowstep() -> Vec<Piece> {
    let night = [46, 44, 58];
    vec![
        // The gap in the air it came through.
        mixed(&[
            (3.0, 95.0, true), (8.0, 60.0, false), (5.0, 32.0, false), (20.0, 3.0, true),
            (30.0, 16.0, false), (44.0, 40.0, false), (46.0, 70.0, false), (50.0, 95.0, true),
        ])
        .lit(SOUL)
        .shaded(0.42),
        // The one in front, helmed, looking the other way.
        mixed(&[
            (60.0, 62.0, false), (74.0, 54.0, false), (88.0, 58.0, false), (96.0, 74.0, false),
            (97.0, 95.0, true), (54.0, 95.0, true), (55.0, 76.0, false),
        ])
        .domed(8.0, LEATHER)
        .shaded(1.3),
        soft(&[(78.0, 60.0), (90.0, 60.0), (97.0, 71.0), (94.0, 82.0), (84.0, 80.0), (77.0, 70.0)])
            .domed(6.0, STEEL)
            .shaded(0.7),
        stroke(&[(78.0, 74.0, 0.5), (87.0, 72.0, 1.1), (96.0, 74.0, 0.5)]).cut(),
        stroke(&[(74.0, 44.0, 8.0), (74.0, 60.0, 8.0)]).domed(6.0, SKIN).shaded(0.5),
        mixed(&[
            (75.0, 12.0, false), (87.0, 17.0, false), (92.0, 30.0, false), (92.0, 47.0, true),
            (82.0, 51.0, true), (66.0, 48.0, true), (59.0, 40.0, false), (60.0, 24.0, false),
        ])
        .domed(8.0, STEEL)
        .shaded(0.85),
        plate(&[(77.0, 30.0), (94.0, 28.0), (94.0, 34.0), (79.0, 35.5)]).hole(),
        stroke(&[(70.0, 12.0, 1.8), (76.0, 28.0, 2.4), (76.0, 50.0, 2.0)]).domed(2.0, BRASS),
        // The one behind.
        mixed(&[
            (25.0, 9.0, true), (40.0, 20.0, false), (46.0, 36.0, false), (45.0, 47.0, false),
            (54.0, 60.0, false), (56.0, 78.0, false), (51.0, 95.0, true), (7.0, 95.0, true),
            (8.0, 66.0, false), (16.0, 48.0, false), (13.0, 28.0, false),
        ])
        .domed(8.0, CLOTH)
        .dyed(night),
        stroke(&[(22.0, 48.0, 0.4), (16.0, 68.0, 3.4), (18.0, 95.0, 2.0)])
            .and(stroke(&[(34.0, 74.0, 0.4), (36.0, 84.0, 3.0), (34.0, 95.0, 2.0)]))
            .ridged(CLOTH)
            .dyed(night)
            .shaded(0.7)
            .inlaid(),
        soft(&[(32.0, 19.0), (42.0, 26.0), (45.0, 38.0), (37.0, 46.0), (28.0, 39.0), (26.0, 28.0)])
            .flat(1.0, DARK),
        stroke(&[(32.0, 33.0, 2.0), (40.0, 34.6, 1.4)]).lit(SOUL),
        // The blade, and the arm that has it there.
        plate(&[(56.0, 58.0), (59.0, 49.0), (82.0, 48.0), (95.0, 52.0), (82.0, 57.0)])
            .ridged(STEEL)
            .shaded(1.35),
        stroke(&[(24.0, 60.0, 8.0), (36.0, 68.0, 7.6), (52.0, 57.0, 5.6)])
            .domed(5.0, CLOTH)
            .dyed(night)
            .shaded(1.4),
        disc(54.0, 54.6, 5.4).domed(4.0, LEATHER).shaded(1.1),
        stroke(&[(58.6, 46.0, 2.2), (59.6, 61.0, 2.2)]).domed(2.2, BRASS),
    ]
}

/// A knife driven down through a skull to the hilt, and the venom bursting
/// out of it.
pub fn coup_de_grace() -> Vec<Piece> {
    let socket = || {
        mixed(&[
            (27.0, 55.0, false), (35.0, 50.0, false), (45.0, 55.0, false), (45.0, 66.0, false),
            (36.0, 70.0, false), (27.0, 65.0, false),
        ])
        .mirrored()
    };
    let spurt = |knots: &[(f32, f32, f32)]| stroke(knots);
    vec![
        // What leaps from the split.
        spurt(&[(46.0, 44.0, 9.0), (31.0, 31.0, 5.4), (17.0, 27.0, 3.4), (5.0, 30.0, 0.3)])
            .and(spurt(&[(40.0, 44.0, 7.0), (24.0, 42.0, 4.4), (11.0, 47.0, 0.3)]))
            .and(spurt(&[
                (54.0, 44.0, 9.0), (70.0, 33.0, 5.4), (82.0, 23.0, 3.4), (94.0, 21.0, 0.3),
            ]))
            .and(spurt(&[(60.0, 44.0, 7.0), (77.0, 42.0, 4.4), (92.0, 41.0, 0.3)]))
            .lit(VENOM)
            .shaded(0.75),
        // What it is lying in by now.
        soft(&[
            (4.0, 90.0), (16.0, 85.0), (32.0, 84.0), (50.0, 86.0), (70.0, 83.0), (86.0, 86.0),
            (96.0, 91.0), (80.0, 96.0), (56.0, 94.5), (34.0, 97.0), (14.0, 95.0),
        ])
        .lit(VENOM)
        .shaded(0.6),
        soft(&[
            (50.0, 33.0), (64.0, 35.0), (75.0, 45.0), (77.0, 59.0), (74.0, 70.0), (66.0, 75.0),
            (64.0, 87.0), (50.0, 90.0), (36.0, 87.0), (34.0, 75.0), (26.0, 70.0), (23.0, 59.0),
            (25.0, 45.0), (36.0, 35.0),
        ])
        .domed(13.0, BONE)
        .shaded(0.9),
        socket().hole(),
        // It runs out of the eyes.
        stroke(&[(37.0, 62.0, 4.4), (36.0, 72.0, 2.8), (37.0, 90.0, 3.0)])
            .and(stroke(&[(63.0, 62.0, 4.4), (65.0, 70.0, 2.8), (64.0, 76.0, 2.4)]))
            .lit(VENOM),
        plate(&[(50.0, 62.0), (55.0, 74.0), (50.0, 71.5), (45.0, 74.0)]).hole(),
        stroke(&[(50.0, 79.0, 0.5), (50.0, 91.0, 1.1)])
            .and(stroke(&[(43.0, 79.0, 0.5), (43.4, 91.0, 1.1)]).mirrored())
            .cut(),
        stroke(&[(25.0, 53.0, 1.6), (35.0, 48.0, 3.4), (46.0, 53.0, 2.0)])
            .mirrored()
            .domed(4.0, BONE)
            .shaded(1.05),
        // It has split where the blade went in.
        stroke(&[(56.0, 35.0, 2.2), (63.0, 40.0, 1.7), (62.0, 46.0, 1.2), (72.0, 52.0, 0.2)])
            .and(stroke(&[(44.0, 35.0, 2.2), (37.0, 39.0, 1.6), (36.0, 47.0, 0.3)]))
            .and(stroke(&[(50.0, 42.0, 2.4), (48.0, 52.0, 1.5), (51.0, 61.0, 0.3)]))
            .lit(VENOM)
            .shaded(0.8),
        plate(&[(41.0, 32.0), (59.0, 32.0), (56.0, 42.0), (50.0, 47.0), (44.0, 42.0)]).hole(),
        // Hilt.
        plate(&[(43.0, 27.0), (57.0, 27.0), (55.0, 40.0), (45.0, 40.0)]).ridged(STEEL),
        stroke(&[(50.0, 24.0, 5.8), (50.0, 10.0, 5.2)]).domed(4.6, LEATHER),
        stroke(&[(43.0, 19.6, 1.2), (57.0, 16.6, 1.2)])
            .and(stroke(&[(43.0, 14.0, 1.2), (57.0, 11.0, 1.2)]))
            .cut(),
        stroke(&[(29.0, 24.0, 3.6), (50.0, 28.0, 5.0), (71.0, 24.0, 3.6)]).domed(4.0, BRASS),
        disc(50.0, 8.0, 5.8).domed(4.6, BRASS),
    ]
}

/// A curved dagger lifted out of its bowl of poison, coated and dripping.
pub fn poisoned_weapon() -> Vec<Piece> {
    let at = |s: Shape| s.turned(-72.0, 50.0, 50.0).moved(2.8, -19.0);
    let blade = || {
        mixed(&[
            (38.0, 40.0, true), (62.0, 40.0, true), (62.0, 60.0, false), (55.0, 80.0, false),
            (39.0, 97.0, true), (40.0, 80.0, false), (39.0, 60.0, false),
        ])
    };
    vec![
        // The bowl.
        stroke(&[(52.0, 92.0, 4.0), (80.0, 92.0, 4.0)])
        .domed(3.6, HIDE)
        .dyed([84, 60, 46])
        .shaded(0.6),
        soft(&[
            (37.0, 74.0), (95.0, 74.0), (92.0, 85.0), (78.0, 94.0), (54.0, 94.0), (40.0, 85.0),
        ])
        .domed(9.0, HIDE)
        .dyed([84, 60, 46]),
        oval(66.0, 74.0, 30.0, 8.0).domed(3.0, HIDE).dyed([84, 60, 46]).shaded(1.3),
        oval(66.0, 74.0, 25.4, 5.2).lit(VENOM).shaded(0.6),
        // What runs off the steel into it.
        stroke(&[(60.0, 38.0, 4.0), (60.0, 50.0, 2.2), (60.0, 57.0, 3.0)])
            .and(stroke(&[(73.0, 42.0, 4.4), (73.0, 60.0, 2.4), (73.0, 74.0, 3.8)]))
            .and(stroke(&[(86.0, 46.0, 3.6), (86.0, 54.0, 2.0), (86.0, 59.0, 2.8)]))
            .lit(VENOM),
        oval(73.0, 74.0, 9.0, 2.8).lit(VENOM),
        at(blade()).ridged(STEEL).shaded(1.1),
        at(stroke(&[(51.0, 46.0, 1.8), (52.0, 60.0, 1.6), (49.0, 76.0, 0.3)])).cut(),
        at(blade().within(mixed(&[
            (30.0, 44.0, true), (42.0, 50.0, false), (45.0, 60.0, false), (50.0, 66.0, false),
            (48.0, 76.0, false), (70.0, 80.0, true), (70.0, 104.0, true), (30.0, 104.0, true),
        ])))
        .lit(VENOM)
        .shaded(0.62),
        // Hilt.
        at(stroke(&[(50.0, 36.0, 6.0), (52.0, 22.0, 6.6), (47.0, 9.0, 5.4)]))
            .domed(5.0, HIDE)
            .shaded(0.75),
        at(stroke(&[(43.0, 29.0, 1.2), (59.0, 27.0, 1.2)])
            .and(stroke(&[(43.0, 22.0, 1.2), (60.0, 19.0, 1.2)]))
            .and(stroke(&[(42.0, 15.0, 1.2), (57.0, 11.0, 1.2)])))
        .cut(),
        at(stroke(&[(29.0, 34.0, 3.4), (40.0, 39.0, 4.2), (60.0, 38.0, 4.2), (71.0, 45.0, 3.4)]))
            .domed(4.0, BRASS),
        at(disc(46.0, 7.0, 7.0)).domed(5.0, BRASS),
    ]
}

/// A merchant's scales, a stone in one pan and a flask in the other.
pub fn barter() -> Vec<Piece> {
    let pan = |x: f32, y: f32| {
        [
            stroke(&[(x, y - 33.0, 1.3), (x - 16.0, y, 1.3)])
                .and(stroke(&[(x, y - 33.0, 1.3), (x + 16.0, y, 1.3)]))
                .domed(1.4, BRASS)
                .shaded(0.7),
            mixed(&[
                (x - 20.0, y, true), (x + 20.0, y, true), (x + 12.0, y + 10.0, false),
                (x, y + 13.0, false), (x - 12.0, y + 10.0, false),
            ])
            .domed(6.0, BRASS),
        ]
    };
    let ([left_cords, left_pan], [right_cords, right_pan]) = (pan(24.0, 72.0), pan(76.0, 56.0));
    vec![
        // The post and its foot.
        plate(&[(32.0, 95.0), (38.0, 87.0), (62.0, 87.0), (68.0, 95.0)])
        .domed(4.0, BRASS)
        .shaded(0.8),
        stroke(&[(50.0, 88.0, 5.0), (50.0, 60.0, 3.6), (50.0, 20.0, 4.0)])
        .domed(4.0, BRASS)
        .shaded(0.85),
        left_cords,
        right_cords,
        // A stone.
        plate(&[
            (11.0, 66.0), (14.0, 54.0), (25.0, 48.0), (36.0, 55.0), (38.0, 67.0), (32.0, 76.0),
            (15.0, 76.0),
        ])
        .domed(6.0, STONE)
        .shaded(1.1),
        stroke(&[(25.0, 49.0, 1.2), (23.0, 60.0, 1.2), (30.0, 70.0, 0.3)]).cut(),
        left_pan,
        // And a flask.
        soft(&[
            (72.0, 38.0), (80.0, 38.0), (87.0, 47.0), (86.0, 58.0), (66.0, 58.0), (65.0, 47.0),
        ])
        .domed(6.0, ICE)
        .shaded(0.45),
        soft(&[(67.0, 47.0), (76.0, 48.6), (85.0, 47.0), (85.0, 58.0), (67.0, 58.0)])
            .lit(RAGE)
            .shaded(0.8)
            .inlaid(),
        stroke(&[(76.0, 40.0, 4.0), (76.0, 31.0, 3.8)]).domed(3.6, ICE).shaded(0.6),
        stroke(&[(76.0, 31.0, 4.4), (76.0, 26.0, 3.6)]).domed(3.0, WOOD),
        right_pan,
        // The beam.
        stroke(&[
            (20.0, 38.0, 3.0), (34.0, 28.0, 4.0), (50.0, 24.0, 5.0), (66.0, 20.0, 4.0),
            (80.0, 23.0, 3.0),
        ])
            .domed(4.0, BRASS)
            .shaded(1.1),
        disc(50.0, 24.0, 7.0).domed(5.0, BRASS),
        disc(50.0, 24.0, 2.6).hole(),
        plate(&[(50.0, 3.0), (55.0, 12.0), (50.0, 19.0), (45.0, 12.0)]).ridged(BRASS),
    ]
}

/// A hood, and nothing under it but the eyes.
pub fn thief() -> Vec<Piece> {
    let cloth = [52, 50, 52];
    let fold = |knots: &[(f32, f32, f32)], tone: f32| {
        stroke(knots).ridged(CLOTH).dyed(cloth).shaded(tone).inlaid()
    };
    vec![
        // The cloak on the shoulders.
        mixed(&[
            (26.0, 62.0, false), (50.0, 66.0, false), (74.0, 62.0, false), (92.0, 76.0, false),
            (96.0, 95.0, true), (4.0, 95.0, true), (8.0, 76.0, false),
        ])
        .domed(8.0, CLOTH)
        .dyed(cloth)
        .shaded(0.75),
        fold(&[(16.0, 72.0, 0.4), (20.0, 84.0, 3.4), (18.0, 96.0, 3.0)], 0.6),
        fold(&[(84.0, 72.0, 0.4), (80.0, 84.0, 3.4), (82.0, 96.0, 3.0)], 0.5),
        // The hood, drawn to a point that hangs over the brow.
        mixed(&[
            (44.0, 4.0, true), (62.0, 8.0, false), (78.0, 24.0, false), (84.0, 48.0, false),
            (80.0, 70.0, false), (62.0, 88.0, false), (50.0, 93.0, true), (38.0, 88.0, false),
            (20.0, 70.0, false), (16.0, 48.0, false), (22.0, 24.0, false),
        ])
        .domed(10.0, CLOTH)
        .dyed(cloth)
        .shaded(1.35),
        fold(&[(46.0, 5.0, 0.3), (66.0, 18.0, 3.0), (77.0, 42.0, 3.8), (72.0, 72.0, 2.0)], 1.0),
        fold(&[(43.0, 5.0, 0.3), (27.0, 26.0, 3.0), (22.0, 48.0, 3.8), (27.0, 72.0, 2.0)], 1.5),
        // Nothing.
        mixed(&[
            (47.0, 20.0, true), (62.0, 32.0, false), (70.0, 50.0, false), (66.0, 68.0, false),
            (50.0, 80.0, true), (34.0, 68.0, false), (30.0, 50.0, false), (35.0, 32.0, false),
        ])
        .hole(),
        mixed(&[
            (47.0, 22.0, true), (61.0, 33.0, false), (68.5, 50.0, false), (64.5, 67.0, false),
            (50.0, 78.0, true), (35.5, 67.0, false), (31.5, 50.0, false), (36.0, 33.0, false),
        ])
        .flat(1.0, DARK),
        // But the eyes.
        plate(&[(34.0, 46.0), (47.0, 53.0), (45.0, 56.0), (38.0, 54.0)]).mirrored().lit(EMBER),
        // A brass pin at the throat.
        stroke(&[(40.0, 87.0, 2.0), (60.0, 91.0, 2.0)]).domed(2.0, BRASS),
        disc(50.0, 89.0, 5.0).domed(4.0, BRASS).shaded(1.1),
    ]
}

/// An arm half out of its bandage, and the wound under it gone bad.
pub fn festering() -> Vec<Piece> {
    let sick = [120, 98, 74];
    let limb = |s: Shape, tone: f32| s.domed(9.0, HIDE).dyed(sick).shaded(tone);
    let finger = |knots: &[(f32, f32, f32)], tone: f32| {
        stroke(knots).domed(4.6, HIDE).dyed(sick).shaded(tone)
    };
    let band = |a: (f32, f32), b: (f32, f32), c: (f32, f32), tone: f32| {
        stroke(&[(a.0, a.1, 4.6), (b.0, b.1, 5.4), (c.0, c.1, 4.6)]).domed(3.0, PAPER).shaded(tone)
    };
    vec![
        // The hand, hanging.
        finger(&[(84.0, 66.0, 5.0), (91.0, 76.0, 4.6), (91.0, 88.0, 3.2)], 0.65),
        finger(&[(79.0, 70.0, 5.2), (83.0, 82.0, 4.8), (81.0, 94.0, 3.2)], 0.75),
        finger(&[(72.0, 72.0, 5.2), (74.0, 84.0, 4.8), (70.0, 95.0, 3.2)], 0.85),
        finger(&[(65.0, 72.0, 5.0), (64.0, 82.0, 4.6), (59.0, 91.0, 3.0)], 0.95),
        limb(
            stroke(&[
                (17.5, 17.5, 15.0), (36.0, 34.0, 16.5), (60.0, 55.0, 12.0), (74.0, 66.0, 13.0),
            ]),
            1.0,
        ),
        finger(&[(62.0, 62.0, 6.4), (52.0, 72.0, 5.2), (48.0, 82.0, 3.4)], 1.05),
        // Black veins running out of it, up and down the arm.
        stroke(&[(50.0, 50.0, 1.6), (62.0, 53.0, 1.4), (70.0, 63.0, 1.1), (80.0, 66.0, 0.3)])
            .and(stroke(&[(52.0, 56.0, 1.6), (60.0, 63.0, 1.2), (68.0, 73.0, 0.3)]))
            .and(stroke(&[(32.0, 24.0, 1.6), (26.0, 14.0, 1.3), (16.0, 10.0, 0.3)]))
            .and(stroke(&[(28.0, 34.0, 1.6), (18.0, 27.0, 1.3), (8.0, 25.0, 0.3)]))
            .cut(),
        // The wound: dark lips, and what is in it.
        soft(&[
            (24.0, 18.0), (38.0, 21.0), (51.0, 34.0), (59.0, 52.0), (45.0, 50.0), (31.0, 39.0),
        ])
        .domed(4.0, BLOOD)
        .shaded(0.6)
        .inlaid(),
        soft(&[
            (28.0, 22.0), (38.0, 25.0), (48.0, 36.0), (54.0, 47.0), (45.0, 45.0), (34.0, 36.0),
        ])
        .hole(),
        soft(&[
            (30.0, 24.0), (38.0, 27.0), (46.5, 37.0), (52.0, 45.0), (45.0, 43.0), (35.0, 35.0),
        ])
        .lit(VENOM),
        stroke(&[(40.0, 42.0, 3.4), (36.0, 54.0, 2.4), (36.0, 62.0, 3.4)]).lit(VENOM),
        // The bandage, above and below, and the end that has come away.
        band((7.4, 28.0), (15.0, 19.0), (23.6, 7.4), 0.95),
        band((13.0, 34.0), (21.5, 24.0), (31.0, 11.5), 0.8),
        band((54.0, 64.0), (62.0, 57.0), (68.0, 46.0), 0.95),
        stroke(&[
            (11.0, 34.0, 4.6), (12.0, 50.0, 4.2), (21.0, 62.0, 4.4), (17.0, 78.0, 3.4),
            (22.0, 88.0, 0.8),
        ])
            .ridged(PAPER)
            .shaded(0.7),
    ]
}

/// A knife in, and turned: the venom winds down the blade with it.
pub fn twist_the_knife() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(14.0, 50.0, 60.0);
    // Half a turn about the blade, from one side of it to the other.
    let coil = |from: (f32, f32), to: (f32, f32), half: f32| {
        let y = (from.1 + to.1) / 2.0 + 7.0;
        lean(stroke(&[
            (from.0, from.1, half * 0.6), (from.0 + 7.0, from.1 + 7.0, half * 0.9), (50.0, y, half),
            (to.0 - 7.0, to.1 + 5.0, half * 0.9), (to.0, to.1, half * 0.6),
        ]))
        .lit(VENOM)
    };
    let far = |from: (f32, f32), to: (f32, f32), half: f32| {
        let y = (from.1 + to.1) / 2.0 - 5.0;
        lean(stroke(&[
            (from.0, from.1, half), (from.0 - 6.0, from.1 - 3.0, half * 0.8), (50.0, y, half * 0.7),
            (to.0 + 5.0, to.1 - 4.0, half * 0.8), (to.0, to.1, half),
        ]))
        .lit(VENOM)
        .shaded(0.45)
    };
    vec![
        // Where it has gone in.
        oval(42.0, 86.0, 38.0, 10.0).domed(5.0, BLOOD).dyed([64, 12, 10]),
        oval(41.0, 86.0, 26.0, 5.6).hole(),
        far((86.0, 47.0), (23.0, 61.0), 3.6),
        far((76.0, 65.0), (33.0, 76.0), 3.2),
        lean(plate(&[(40.0, 32.0), (60.0, 32.0), (58.0, 68.0), (50.0, 90.0), (42.0, 68.0)]))
            .ridged(STEEL)
            .shaded(1.1),
        lean(stroke(&[(50.0, 40.0, 1.8), (50.0, 74.0, 0.8)])).cut(),
        coil((12.0, 42.0), (86.0, 47.0), 5.4).shaded(0.75),
        coil((12.0, 42.0), (86.0, 47.0), 2.3).shaded(1.05),
        coil((23.0, 61.0), (76.0, 65.0), 4.8).shaded(0.75),
        coil((23.0, 61.0), (76.0, 65.0), 2.0).shaded(1.05),
        coil((33.0, 76.0), (64.0, 79.0), 4.0).shaded(0.75),
        coil((33.0, 76.0), (64.0, 79.0), 1.7).shaded(1.05),
        // Hilt.
        lean(stroke(&[(50.0, 26.0, 5.8), (50.0, 12.0, 6.4)])).domed(5.0, LEATHER),
        lean(
            stroke(&[(43.0, 22.0, 1.2), (57.0, 19.0, 1.2)])
                .and(stroke(&[(43.0, 16.0, 1.2), (57.0, 13.0, 1.2)])),
        )
        .cut(),
        lean(stroke(&[(31.0, 32.0, 3.6), (50.0, 29.0, 5.0), (69.0, 32.0, 3.6)])).domed(4.0, BRASS),
        lean(disc(50.0, 7.6, 6.4)).domed(5.0, BRASS),
    ]
}

/// Someone in a cloak, already half smoke.
pub fn vanish() -> Vec<Piece> {
    let cloth = [70, 62, 86];
    let fold = |knots: &[(f32, f32, f32)], tone: f32| {
        stroke(knots).ridged(CLOTH).dyed(cloth).shaded(tone).inlaid()
    };
    // Smoke has no edge the fire could catch, so it is a faint light.
    let smoke = |knots: &[(f32, f32, f32)], tone: f32| {
        stroke(knots).lit(FROST).dyed([92, 94, 122]).shaded(tone)
    };
    vec![
        smoke(
            &[
                (46.0, 40.0, 8.0), (62.0, 34.0, 8.0), (72.0, 20.0, 5.6), (84.0, 12.0, 4.0),
                (90.0, 4.0, 0.3),
            ],
            0.3,
        ),
        smoke(
            &[
                (54.0, 84.0, 8.0), (76.0, 78.0, 8.0), (86.0, 60.0, 6.4), (82.0, 45.0, 4.6),
                (90.0, 30.0, 3.6), (94.0, 20.0, 0.3),
            ],
            0.26,
        ),
        // What is still there of the cloak, its far side in tatters.
        mixed(&[
            (37.0, 5.0, true), (51.0, 14.0, false), (57.0, 28.0, false), (55.0, 40.0, false),
            (63.0, 50.0, true), (56.0, 58.0, true), (67.0, 64.0, true), (55.0, 72.0, true),
            (64.0, 82.0, true), (52.0, 86.0, true), (54.0, 95.0, true), (7.0, 95.0, true),
            (11.0, 66.0, false), (24.0, 44.0, false), (20.0, 24.0, false),
        ])
        .domed(9.0, CLOTH)
        .dyed(cloth),
        fold(&[(28.0, 44.0, 0.4), (20.0, 66.0, 4.4), (16.0, 96.0, 3.4)], 1.25),
        fold(&[(39.0, 46.0, 0.4), (35.0, 70.0, 4.6), (34.0, 96.0, 3.4)], 0.95),
        fold(&[(47.0, 46.0, 0.4), (50.0, 66.0, 4.0), (48.0, 96.0, 3.0)], 0.7),
        // Hood, and the dark in it.
        soft(&[(42.0, 14.0), (52.0, 21.0), (54.0, 34.0), (46.0, 44.0), (35.0, 37.0), (33.0, 23.0)])
            .flat(1.0, DARK),
        stroke(&[(23.0, 45.0, 2.2), (40.0, 51.0, 3.2), (57.0, 44.0, 2.2)])
            .ridged(CLOTH)
            .dyed(cloth)
            .shaded(1.3),
        disc(41.0, 50.0, 4.4).domed(3.4, BRASS),
        // The smoke it is turning into.
        smoke(
            &[
                (40.0, 93.0, 0.4), (56.0, 88.0, 5.0), (76.0, 91.0, 6.0), (90.0, 82.0, 5.0),
                (87.0, 70.0, 3.6), (95.0, 58.0, 0.3),
            ],
            0.6,
        ),
        smoke(
            &[
                (44.0, 76.0, 0.4), (58.0, 73.0, 4.6), (71.0, 66.0, 6.0), (73.0, 52.0, 4.4),
                (82.0, 42.0, 2.8), (80.0, 30.0, 0.3),
            ],
            0.75,
        ),
        smoke(
            &[
                (46.0, 60.0, 0.4), (58.0, 54.0, 4.4), (66.0, 42.0, 4.8), (64.0, 29.0, 3.0),
                (72.0, 16.0, 0.3),
            ],
            0.6,
        ),
    ]
}

/// An eye that has seen its moment, a blade for its pupil.
pub fn opportunist() -> Vec<Piece> {
    let ball = || {
        mixed(&[
            (8.0, 50.0, true), (26.0, 33.0, false), (50.0, 27.0, false), (74.0, 33.0, false),
            (92.0, 50.0, true), (74.0, 66.0, false), (50.0, 71.0, false), (26.0, 66.0, false),
        ])
    };
    vec![
        // The lids, heavy, and creased from watching.
        mixed(&[
            (3.0, 51.0, true), (20.0, 27.0, false), (50.0, 16.0, false), (80.0, 27.0, false),
            (97.0, 51.0, true), (78.0, 74.0, false), (50.0, 82.0, false), (22.0, 74.0, false),
        ])
        .domed(8.0, HIDE)
        .dyed([110, 74, 52]),
        stroke(&[(13.0, 38.0, 0.3), (30.0, 25.0, 1.4), (50.0, 21.0, 1.6), (72.0, 26.0, 0.3)])
            .and(stroke(&[(24.0, 71.0, 0.3), (50.0, 77.0, 1.4), (76.0, 71.0, 0.3)]))
            .cut(),
        ball().hole(),
        ball().domed(12.0, BONE).shaded(0.8),
        stroke(&[(12.0, 50.0, 1.0), (22.0, 47.0, 0.9), (30.0, 50.0, 0.2)])
            .and(stroke(&[(88.0, 50.0, 1.0), (79.0, 53.0, 0.9), (71.0, 51.0, 0.2)]))
            .and(stroke(&[(18.0, 57.0, 0.9), (27.0, 58.0, 0.2)]))
            .flat(0.8, BLOOD)
            .inlaid(),
        disc(50.0, 49.0, 20.5).within(ball()).flat(1.0, DARK),
        disc(50.0, 49.0, 18.5).within(ball()).lit(EMBER).shaded(0.6),
        disc(50.0, 49.0, 12.0).lit(EMBER),
        // The shade the upper lid casts.
        stroke(&[
            (10.0, 46.0, 2.0), (28.0, 32.0, 5.0), (50.0, 27.0, 6.0), (72.0, 32.0, 5.0),
            (90.0, 46.0, 2.0),
        ])
            .shadow(5.0),
        // The blade.
        plate(&[
            (50.0, 3.0), (54.6, 16.0), (56.6, 46.0), (55.0, 73.0), (45.0, 73.0), (43.4, 46.0),
            (45.4, 16.0),
        ])
            .ridged(STEEL)
            .shaded(1.1),
        stroke(&[(50.0, 78.0, 4.4), (50.0, 90.0, 4.4)]).domed(4.0, LEATHER),
        stroke(&[(33.0, 71.0, 3.0), (50.0, 75.0, 4.0), (67.0, 71.0, 3.0)]).domed(3.4, BRASS),
        disc(50.0, 92.0, 4.8).domed(4.0, BRASS),
    ]
}

/// A dark chain running from one knife to the next.
pub fn chain_of_shadows() -> Vec<Piece> {
    // A throwing knife, a ring at its end, point up before it is turned.
    let knife = |at: &dyn Fn(Shape) -> Shape| {
        vec![
            at(disc(50.0, 58.0, 7.0).less(disc(50.0, 58.0, 3.4))).domed(2.4, BRASS),
            at(stroke(&[(50.0, 50.0, 4.0), (50.0, 38.0, 4.4)])).domed(3.6, LEATHER).shaded(1.2),
            at(plate(&[(50.0, 0.0), (60.0, 26.0), (54.0, 38.0), (46.0, 38.0), (40.0, 26.0)]))
                .ridged(STEEL)
                .shaded(1.1),
        ]
    };
    let mut pieces = Vec::new();
    // The links, every other one seen edge on.
    let path = [
        (28.0, 70.0), (36.0, 80.0), (47.0, 82.0), (54.0, 73.0), (53.5, 61.0), (49.0, 50.0),
        (45.5, 39.0), (46.0, 27.0), (53.0, 18.0), (64.0, 20.0), (72.0, 30.0),
    ];
    pieces.push(
        stroke(&path.map(|(x, y)| (x, y, 5.0))).lit(SOUL).shaded(0.36),
    );
    for flat in [true, false] {
        for (i, w) in path.windows(2).enumerate() {
            if (i % 2 == 0) != flat {
                continue;
            }
            let (a, b) = (w[0], w[1]);
            let past = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let ((ax, ay), (bx, by)) = (past(-0.18), past(1.18));
            let link = |half: f32| stroke(&[(ax, ay, half), (bx, by, half)]);
            pieces.push(if flat {
                link(6.2).less(link(2.4)).domed(2.4, IRON).shaded(1.25)
            } else {
                link(2.7).domed(2.4, IRON).shaded(1.7)
            });
        }
    }
    pieces.extend(knife(&|s| s.turned(-8.0, 50.0, 50.0).moved(-29.0, 5.0)));
    pieces.extend(knife(&|s| s.turned(172.0, 50.0, 50.0).moved(29.0, -5.0)));
    pieces
}

/// The long beak of a plague mask, under a black hat.
pub fn plague_bearer() -> Vec<Piece> {
    let black = [50, 47, 48];
    vec![
        // The hood behind it.
        mixed(&[
            (56.0, 28.0, false), (80.0, 28.0, false), (93.0, 46.0, false), (91.0, 70.0, false),
            (96.0, 95.0, true), (50.0, 95.0, true), (54.0, 76.0, false), (48.0, 50.0, false),
        ])
        .domed(9.0, CLOTH)
        .dyed(black),
        stroke(&[(86.0, 36.0, 0.4), (82.0, 60.0, 3.6), (86.0, 95.0, 3.0)])
            .and(stroke(&[(74.0, 66.0, 0.4), (68.0, 80.0, 3.4), (68.0, 95.0, 3.0)]))
            .ridged(CLOTH)
            .dyed(black)
            .shaded(0.8)
            .inlaid(),
        // The mask, and its beak hooking down.
        mixed(&[
            (44.0, 30.0, false), (62.0, 26.0, false), (76.0, 34.0, false), (77.0, 56.0, false),
            (68.0, 70.0, false), (54.0, 71.0, false), (38.0, 74.0, false), (20.0, 82.0, false),
            (4.0, 93.0, true), (8.0, 74.0, false), (20.0, 54.0, false), (33.0, 41.0, false),
        ])
        .domed(11.0, HIDE)
        .dyed([116, 86, 58]),
        // The seam along the beak, and its stitches.
        stroke(&[(6.0, 90.0, 0.3), (22.0, 70.0, 1.3), (40.0, 61.0, 1.3), (54.0, 60.0, 0.3)]).cut(),
        [(18.0, 74.0), (26.0, 67.6), (35.0, 63.4), (44.0, 61.0)]
            .map(|(x, y)| stroke(&[(x - 1.6, y - 4.0, 1.2), (x + 1.6, y + 4.0, 1.2)]))
            .into_iter()
            .reduce(Shape::and)
            .expect("there are stitches")
            .domed(1.2, LEATHER)
            .shaded(0.6),
        stroke(&[(14.0, 78.0, 1.4), (22.0, 77.0, 0.3)])
            .and(stroke(&[(26.0, 73.0, 1.4), (34.0, 71.0, 0.3)]))
            .hole(),
        // The strap, and the glass.
        stroke(&[(62.0, 48.0, 3.4), (78.0, 46.0, 3.4), (93.0, 50.0, 3.4)])
            .domed(2.4, LEATHER)
            .shaded(1.1),
        disc(57.0, 46.0, 12.4).domed(4.0, BRASS),
        disc(57.0, 46.0, 8.6).hole(),
        disc(57.0, 46.0, 7.8).lit(VENOM).shaded(0.8),
        // The hat.
        mixed(&[
            (40.0, 24.0, true), (44.0, 6.0, false), (60.0, 3.5, false), (76.0, 7.0, false),
            (84.0, 26.0, true), (62.0, 32.0, false),
        ])
        .domed(7.0, CLOTH)
        .dyed(black)
        .shaded(1.3),
        stroke(&[(41.0, 20.0, 3.0), (61.0, 25.0, 3.4), (82.0, 21.0, 3.0)])
            .flat(1.2, BLOOD)
            .shaded(0.8)
            .inlaid(),
        stroke(&[
            (20.0, 29.0, 2.0), (40.0, 28.0, 4.6), (64.0, 31.0, 5.2), (84.0, 28.0, 4.6),
            (97.0, 22.0, 1.6),
        ])
            .domed(4.0, CLOTH)
            .dyed(black)
            .shaded(1.6),
    ]
}

/// A heart, and the thin blade that knew where it was.
pub fn assassin() -> Vec<Piece> {
    const MEAT: [u8; 3] = [104, 26, 20];
    let at = |s: Shape| s.turned(42.0, 50.0, 50.0);
    let tube = |knots: &[(f32, f32, f32)], tone: f32| {
        stroke(knots).domed(5.0, HIDE).dyed(MEAT).shaded(tone)
    };
    vec![
        // The point, out the far side.
        at(plate(&[(46.0, 70.0), (54.0, 70.0), (53.0, 92.0), (50.0, 108.0), (47.0, 92.0)]))
            .ridged(STEEL),
        // The great vessels.
        tube(
            &[
                (60.0, 40.0, 7.0), (64.0, 24.0, 6.4), (54.0, 12.0, 6.4), (43.0, 16.0, 6.0),
                (40.0, 28.0, 6.0),
            ],
            0.75,
        ),
        tube(&[(55.0, 14.0, 4.4), (56.0, 7.0, 4.0)], 0.75),
        tube(&[(45.0, 14.0, 4.0), (41.0, 6.6, 3.6)], 0.75),
        tube(&[(30.0, 44.0, 6.4), (25.0, 26.0, 5.6), (27.0, 12.0, 5.2)], 0.55),
        mixed(&[
            (28.0, 36.0, false), (42.0, 27.0, false), (60.0, 30.0, false), (76.0, 38.0, false),
            (84.0, 54.0, false), (80.0, 72.0, false), (68.0, 86.0, false), (56.0, 95.0, false),
            (42.0, 86.0, false), (27.0, 70.0, false), (20.0, 52.0, false),
        ])
        .domed(17.0, HIDE)
        .dyed(MEAT)
        .shaded(1.05),
        // The groove down it, and the vessels in the wall.
        stroke(&[(40.0, 29.0, 0.4), (50.0, 48.0, 1.7), (52.0, 70.0, 1.5), (60.0, 90.0, 0.3)]).cut(),
        stroke(&[(46.0, 38.0, 0.6), (56.0, 54.0, 2.2), (58.0, 72.0, 1.8), (64.0, 84.0, 0.4)])
            .and(stroke(&[(57.0, 58.0, 1.8), (68.0, 64.0, 1.5), (75.0, 62.0, 0.3)]))
            .and(stroke(&[(50.0, 60.0, 1.6), (40.0, 68.0, 1.4), (38.0, 78.0, 0.3)]))
            .domed(2.0, HIDE)
            .dyed([128, 66, 44]),
        // The blade going in.
        at(oval(50.0, 41.0, 9.4, 3.6)).hole(),
        at(plate(&[(45.4, 8.0), (54.6, 8.0), (53.6, 41.0), (46.4, 41.0)]))
        .ridged(STEEL)
        .shaded(1.2),
        at(stroke(&[(37.0, 6.0, 2.8), (50.0, 5.0, 3.8), (63.0, 6.0, 2.8)])).domed(3.4, BRASS),
        at(stroke(&[(50.0, 1.0, 3.8), (50.0, -8.0, 3.8)])).domed(3.4, LEATHER),
        // What came out with it.
        at(stroke(&[(47.0, 42.0, 2.6), (44.0, 47.0, 2.0)])).domed(2.0, BLOOD).shaded(1.6),
        drop(9.0, 92.0, 3.6).domed(3.4, BLOOD).shaded(1.8),
    ]
}

/// A tall bottle of it, and all eight drops to come.
pub fn long_goodbye() -> Vec<Piece> {
    let glass = [52, 74, 58];
    let body = || {
        mixed(&[
            (42.0, 24.0, true), (58.0, 24.0, true), (59.0, 34.0, false), (68.0, 44.0, false),
            (69.0, 56.0, false), (69.0, 94.0, true), (31.0, 94.0, true), (31.0, 56.0, false),
            (32.0, 44.0, false), (41.0, 34.0, false),
        ])
    };
    let mut pieces = vec![
        body().domed(8.0, ICE).dyed(glass),
        mixed(&[
            (36.0, 54.0, true), (50.0, 56.6, false), (64.0, 54.0, true), (64.0, 89.0, true),
            (36.0, 89.0, true),
        ])
        .lit(VENOM)
        .shaded(0.55),
        // Ribs in the glass, so that a hand knows it in the dark.
        stroke(&[(37.0, 44.0, 0.6), (36.0, 60.0, 1.7), (36.0, 90.0, 1.4)])
            .domed(1.6, ICE)
            .dyed([140, 160, 130])
            .shaded(1.1),
        stroke(&[(64.0, 48.0, 0.4), (64.4, 90.0, 1.6)]).domed(1.6, ICE).dyed(glass).shaded(0.8),
        // A paper on it with a mark there is no mistaking.
        plate(&[(37.0, 60.0), (63.0, 58.0), (64.0, 82.0), (52.0, 83.0), (38.0, 82.0)])
            .flat(1.0, PAPER)
            .shaded(1.1),
        soft(&[
            (50.0, 61.0), (57.0, 64.0), (58.0, 71.0), (54.0, 75.0), (53.0, 79.0), (47.0, 79.0),
            (46.0, 75.0), (42.0, 71.0), (43.0, 64.0),
        ])
        .flat(0.6, DARK),
        disc(46.6, 69.0, 2.1).and(disc(53.4, 69.0, 2.1)).flat(0.6, PAPER).shaded(1.1),
        // Neck, wax and cork.
        stroke(&[(50.0, 13.0, 5.0), (50.0, 8.2, 5.4)]).domed(3.0, WOOD),
        stroke(&[(41.0, 18.0, 3.6), (59.0, 18.0, 3.6)]).domed(3.2, ICE).dyed(glass).shaded(1.4),
        stroke(&[(42.0, 27.0, 2.4), (50.0, 28.4, 2.6), (58.0, 27.0, 2.4)]).domed(2.2, BRASS),
    ];
    let fall = |x: f32, y: f32| drop(x, y, 4.6);
    pieces.push(
        fall(18.0, 18.0)
            .and(fall(11.0, 40.0))
            .and(fall(18.0, 62.0))
            .and(fall(11.0, 85.0))
            .mirrored()
            .lit(VENOM),
    );
    pieces
}

/// A drop, its point upward, `r` across its half and hung at (`x`, `y`).
fn drop(x: f32, y: f32, r: f32) -> Shape {
    mixed(&[
        (x, y - r * 2.1, true), (x + r * 0.62, y - r * 0.7, false), (x + r, y + r * 0.25, false),
        (x + r * 0.55, y + r * 0.95, false), (x, y + r * 1.15, false),
        (x - r * 0.55, y + r * 0.95, false), (x - r, y + r * 0.25, false),
        (x - r * 0.62, y - r * 0.7, false),
    ])
}
