//! The Swashbuckler's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// Cloth dyed as red as it goes, linen left as it was woven, and a captain's
/// blue.
const MADDER: [u8; 3] = [98, 24, 20];
const LINEN: [u8; 3] = [146, 132, 104];
const NAVY: [u8; 3] = [42, 58, 98];

/// A straight blade out from its hilt at `at`, `half` its width.
fn blade(at: (f32, f32), degrees: f32, long: f32, half: f32) -> Shape {
    put(
        plate(&[
            (-3.0, -half), (long - half * 3.4, -half * 0.8), (long, 0.0),
            (long - half * 3.4, half * 0.8), (-3.0, half),
        ]),
        degrees,
        at,
    )
}

/// A cutlass blade out from its hilt at `at`, about 75 units long at a
/// `size` of 1 and bending the other way below 0.
fn curved(at: (f32, f32), degrees: f32, size: f32) -> Shape {
    let p = |x: f32, y: f32, corner: bool| (x * size.abs(), y * size, corner);
    put(
        mixed(&[
            p(-3.0, -5.0, true), p(25.0, -4.0, false), p(48.0, -9.0, false), p(60.0, -15.0, true),
            p(76.0, -25.0, true), p(70.0, -7.0, false), p(52.0, 5.0, false), p(28.0, 8.0, false),
            p(-3.0, 6.0, true),
        ]),
        degrees,
        at,
    )
}

/// The groove along the back of a [`curved`] blade.
fn groove(at: (f32, f32), degrees: f32, size: f32) -> Piece {
    let p = |x: f32, y: f32, half: f32| (x * size.abs(), y * size, half);
    put(
        stroke(&[p(4.0, -0.6, 0.8), p(26.0, 0.0, 1.0), p(46.0, -4.0, 0.9), p(58.0, -10.0, 0.2)]),
        degrees,
        at,
    )
    .cut()
}

/// A cutlass's hilt, its bow on the side the edge is.
fn hilt(at: (f32, f32), degrees: f32, size: f32) -> Vec<Piece> {
    let k = size.abs();
    let p = |x: f32, y: f32, half: f32| (x * k, y * size, half * k);
    vec![
        put(stroke(&[p(0.0, 0.0, 4.0), p(-18.0, 0.0, 4.0)]), degrees, at)
            .domed(4.0 * k, LEATHER),
        put(
            stroke(&[
                p(1.0, 9.0, 3.4), p(-9.0, 13.0, 2.8), p(-19.0, 8.0, 2.4), p(-21.0, 0.0, 2.4),
            ]),
            degrees,
            at,
        )
        .domed(2.8 * k, BRASS),
        put(stroke(&[p(0.0, -11.0, 3.4), p(1.0, 0.0, 3.6), p(1.0, 11.0, 3.8)]), degrees, at)
            .domed(3.4 * k, BRASS),
        put(oval(-22.0 * k, 0.0, 4.6 * k, 5.0 * k), degrees, at).domed(4.4 * k, BRASS),
    ]
}

/// A rapier's hilt: a cup, the quillons through it, the grip and a pommel.
fn cup(at: (f32, f32), degrees: f32, k: f32) -> Vec<Piece> {
    let p = |x: f32, y: f32, half: f32| (x * k, y * k, half * k);
    vec![
        put(stroke(&[p(0.0, 0.0, 3.6), p(-22.0, 0.0, 3.4)]), degrees, at).domed(3.4 * k, LEATHER),
        put(oval(-24.0 * k, 0.0, 4.8 * k, 4.8 * k), degrees, at).domed(4.4 * k, BRASS),
        put(stroke(&[p(-7.0, -17.0, 2.6), p(-5.0, 0.0, 2.4), p(-7.0, 17.0, 2.6)]), degrees, at)
            .domed(2.4 * k, BRASS)
            .shaded(0.8),
        put(
            mixed(&[
                (-6.0 * k, -13.0 * k, true), (3.0 * k, -9.0 * k, false), (6.0 * k, 0.0, false),
                (3.0 * k, 9.0 * k, false), (-6.0 * k, 13.0 * k, true), (-4.0 * k, 0.0, false),
            ]),
            degrees,
            at,
        )
        .domed(4.0 * k, BRASS),
    ]
}

/// The forged hilt of a cutlass, its blade running along `degrees` from `at`,
/// the bow over the knuckles on the side `bow` is signed for.
fn cutlass_hilt(at: (f32, f32), degrees: f32, bow: f32) -> Vec<Piece> {
    let lay = |points: &[(f32, f32)]| {
        let points: Vec<_> = points.iter().map(|p| (p.0, p.1 * bow)).collect();
        put(plate(&points), degrees, at)
    };
    let strap = lay(&[
        (1.0, 11.4), (-7.0, 12.8), (-15.6, 9.6), (-20.4, 2.0), (-17.0, -1.0), (-13.0, 5.0),
        (-6.6, 7.4), (0.0, 6.6),
    ]);
    vec![
        lay(&[(1.0, -3.6), (1.0, 3.6), (-9.0, 4.0), (-17.0, 3.0), (-17.0, -3.0), (-9.0, -4.0)])
            .domed(3.4, LEATHER)
            .shaded(0.9),
        // The wire round the grip.
        lay(&[(-4.6, -5.0), (-3.4, -5.0), (-4.6, 5.0), (-5.8, 5.0)])
            .and(lay(&[(-8.6, -5.0), (-7.4, -5.0), (-8.6, 5.0), (-9.8, 5.0)]))
            .and(lay(&[(-12.6, -5.0), (-11.4, -5.0), (-12.6, 5.0), (-13.8, 5.0)]))
            .cut(),
        strap.ridged(BRASS).shaded(1.05),
        lay(&[
            (-2.6, -8.6), (0.6, -12.6), (4.0, -8.8), (4.6, 0.0), (4.2, 9.0), (1.0, 13.0),
            (-2.6, 9.0), (-1.6, 0.0),
        ])
        .ridged(BRASS)
        .shaded(1.2),
        lay(&[
            (-15.6, -2.4), (-15.6, 2.4), (-18.2, 4.8), (-21.6, 3.2), (-23.0, 0.0), (-21.6, -3.2),
            (-18.2, -4.8),
        ])
        .ridged(BRASS)
        .shaded(1.2),
    ]
}

/// A skull in a tricorne laced with brass, two blades crossed behind it.
pub fn emblem() -> Vec<Piece> {
    let sockets = || {
        mixed(&[
            (28.4, 53.0, false), (38.0, 55.0, false), (46.8, 63.0, true), (45.4, 68.6, false),
            (38.0, 71.4, false), (30.4, 66.6, false),
        ])
        .mirrored()
    };
    let nose = || {
        mixed(&[
            (50.0, 65.0, true), (54.0, 71.0, false), (55.6, 77.4, false), (50.0, 75.0, true),
            (44.4, 77.4, false), (46.0, 71.0, false),
        ])
    };
    let tooth = |points: &[(f32, f32)], tone: f32| plate(points).domed(2.2, BONE).shaded(tone);
    let brim = || {
        mixed(&[
            (50.0, 51.0, true), (34.5, 45.0, false), (22.5, 43.0, false), (11.3, 37.0, true),
            (18.2, 25.0, false), (31.1, 18.0, false), (43.1, 21.0, false), (50.0, 30.0, true),
        ])
        .mirrored()
    };
    let mut pieces = vec![
        blade((19.0, 82.0), -45.5, 111.0, 8.6).ridged(STEEL),
        blade((81.0, 82.0), -134.5, 111.0, 8.6).ridged(STEEL),
    ];
    pieces.extend(cutlass_hilt((19.0, 82.0), -45.5, 1.0));
    pieces.extend(cutlass_hilt((81.0, 82.0), -134.5, -1.0));
    pieces.extend([
        // The mouth: teeth set in a hard grin, one lost and one gold.
        soft(&[
            (33.0, 72.0), (67.0, 72.0), (65.0, 86.0), (58.0, 92.0), (50.0, 94.0), (42.0, 92.0),
            (35.0, 86.0),
        ])
        .flat(1.0, DARK),
        tooth(&[(45.8, 87.8), (49.7, 88.2), (49.5, 95.0), (46.2, 95.0)], 0.78),
        tooth(&[(50.3, 88.2), (54.2, 87.8), (53.8, 95.0), (50.5, 95.0)], 0.78),
        tooth(&[(41.4, 87.0), (45.2, 87.8), (45.4, 94.0), (42.0, 93.0)], 0.72),
        tooth(&[(62.6, 85.4), (59.2, 86.8), (58.4, 92.0), (61.4, 91.0)], 0.66),
        tooth(&[(37.4, 85.4), (40.8, 86.8), (41.6, 92.0), (38.6, 91.0)], 0.66),
        tooth(&[(45.4, 76.0), (49.8, 76.0), (49.7, 87.0), (45.8, 86.6)], 0.98),
        tooth(&[(50.2, 76.0), (54.6, 76.0), (54.2, 86.6), (50.3, 87.0)], 0.98),
        tooth(&[(40.8, 76.0), (45.0, 76.0), (45.2, 86.5), (41.4, 85.8)], 0.9),
        plate(&[(55.0, 76.0), (59.2, 76.0), (58.6, 85.8), (54.8, 86.5)]).domed(2.2, BRASS)
            .shaded(2.2),
        tooth(&[(36.6, 75.0), (40.4, 75.0), (40.8, 85.5), (37.4, 84.2)], 0.8),
        tooth(&[(59.6, 75.0), (63.4, 75.0), (62.6, 84.2), (59.2, 85.5)], 0.8),
        // The jaw, over the roots of the lower ones.
        mixed(&[
            (28.0, 64.0, false), (31.0, 80.0, false), (35.6, 91.0, true), (43.0, 97.0, false),
            (57.0, 97.0, false), (64.4, 91.0, true), (69.0, 80.0, false), (72.0, 64.0, false),
            (66.0, 74.0, false), (64.0, 86.0, false), (58.6, 91.0, false), (50.0, 91.8, false),
            (41.4, 91.0, false), (36.0, 86.0, false), (34.0, 74.0, false),
        ])
        .domed(4.0, BONE)
        .shaded(0.78),
        mixed(&[
            (50.0, 30.0, false), (68.0, 34.0, false), (74.0, 48.0, false), (73.4, 56.0, false),
            (75.2, 62.0, false), (72.4, 71.0, false), (65.6, 75.6, true), (63.6, 78.6, false),
            (50.0, 81.4, false), (36.4, 78.6, false), (34.4, 75.6, true), (27.6, 71.0, false),
            (24.8, 62.0, false), (26.6, 56.0, false), (26.0, 48.0, false), (32.0, 34.0, false),
        ])
        .domed(11.0, BONE)
        .shaded(0.82),
        sockets().flat(1.0, DARK),
        sockets().hole(),
        nose().hole(),
        // Cheekbones and brow.
        mixed(&[
            (25.0, 58.0, true), (29.0, 66.6, false), (36.0, 72.0, false), (43.0, 73.0, true),
            (39.8, 76.0, false), (33.4, 77.4, false), (26.6, 70.6, false),
        ])
        .mirrored()
        .domed(3.4, BONE),
        mixed(&[
            (25.2, 47.6, false), (36.0, 48.6, false), (45.0, 54.2, false), (50.0, 54.0, true),
            (50.0, 68.0, true), (46.4, 64.0, false), (38.0, 58.0, false), (25.6, 53.6, true),
        ])
        .mirrored()
        .domed(4.4, BONE)
        .shaded(0.94),
        // The hat: its crown, then the brim turned up in two flaps that meet in
        // a peak over the brow.
        brim().moved(1.0, 11.0).shadow(10.0),
        soft(&[
            (50.0, 5.0), (65.0, 8.0), (72.0, 20.0), (74.0, 34.0), (50.0, 38.0), (26.0, 34.0),
            (28.0, 20.0), (35.0, 8.0),
        ])
        .domed(9.0, LEATHER)
        .shaded(0.85),
        brim()
        .domed(7.0, LEATHER)
        .shaded(1.05),
        stroke(&[
            (12.2, 36.5, 1.6), (18.2, 25.5, 2.2), (31.1, 18.5, 2.4), (43.1, 21.5, 2.4),
            (50.0, 30.0, 2.2),
        ])
        .mirrored()
        .ridged(BRASS)
        .shaded(1.1),
        stroke(&[(50.0, 30.0, 0.4), (50.0, 41.0, 1.0), (50.0, 51.0, 0.4)]).cut(),
        disc(32.0, 32.0, 7.0).ridged(BRASS),
        disc(32.0, 32.0, 3.6).domed(3.0, CLOTH).dyed(MADDER),
    ]);
    pieces
}

/// A sea boot, planted while the water moves under it.
pub fn sea_legs() -> Vec<Piece> {
    vec![
        // The sea getting up behind.
        mixed(&[
            (4.0, 88.0, true), (6.0, 60.0, false), (12.0, 38.0, false), (28.0, 27.0, false),
            (42.0, 33.0, true), (32.0, 36.0, false), (30.0, 46.0, false), (42.0, 56.0, false),
            (70.0, 62.0, false), (97.0, 54.0, true), (96.0, 88.0, true),
        ])
        .domed(8.0, CLOTH)
        .shaded(1.1),
        stroke(&[(12.0, 84.0, 0.4), (14.0, 58.0, 1.6), (24.0, 38.0, 0.4)])
            .and(stroke(&[(22.0, 84.0, 0.4), (22.0, 62.0, 1.6), (28.0, 48.0, 0.4)]))
            .and(stroke(&[(76.0, 72.0, 0.4), (86.0, 70.0, 1.4), (95.0, 64.0, 0.4)]))
            .cut(),
        stroke(&[
            (6.0, 54.0, 1.0), (12.0, 36.0, 3.0), (27.0, 25.0, 4.2), (39.0, 29.0, 3.6),
            (42.0, 36.0, 1.4),
        ])
        .domed(4.0, BONE),
        plate(&[(3.0, 84.0), (97.0, 78.0), (97.0, 92.0), (3.0, 97.0)])
            .domed(3.0, WOOD),
        stroke(&[(30.0, 80.0, 0.9), (30.0, 97.0, 0.9)])
            .and(stroke(&[(74.0, 78.0, 0.9), (74.0, 95.0, 0.9)]))
            .cut(),
        soft(&[
            (47.0, 28.0), (79.0, 26.0), (77.0, 44.0), (80.0, 60.0), (83.0, 78.0), (72.0, 82.0),
            (42.0, 84.0), (20.0, 85.0), (17.0, 77.0), (24.0, 69.0), (40.0, 63.0), (48.0, 52.0),
        ])
        .domed(9.0, LEATHER)
        .shaded(0.95),
        plate(&[
            (17.0, 81.0), (60.0, 80.0), (84.0, 76.0), (85.0, 86.0), (63.0, 87.0), (60.0, 84.0),
            (18.0, 87.0),
        ])
        .domed(2.6, LEATHER)
        .shaded(0.45),
        // A bucket top, turned down.
        mixed(&[
            (39.0, 6.0, true), (62.0, 3.0, false), (88.0, 5.0, true), (84.0, 26.0, false),
            (87.0, 37.0, true), (64.0, 38.0, false), (41.0, 41.0, true), (45.0, 25.0, false),
        ])
        .domed(6.0, HIDE),
        oval(63.5, 8.0, 19.0, 4.0).turned(-2.0, 63.0, 8.0).hole(),
        stroke(&[(43.0, 60.0, 3.0), (60.0, 64.0, 3.4), (80.0, 60.0, 3.0)]).domed(3.0, HIDE),
        plate(&[(51.0, 55.0), (64.0, 57.0), (63.0, 71.0), (50.0, 69.0)])
            .less(plate(&[(55.0, 60.0), (60.0, 61.0), (59.0, 67.0), (54.0, 66.0)]))
            .domed(2.4, BRASS),
    ]
}

/// A cutlass to cut with and a rapier to thrust with, crossed.
pub fn cut_and_thrust() -> Vec<Piece> {
    let mut pieces = vec![blade((76.0, 78.0), -133.0, 96.0, 4.8).ridged(STEEL).shaded(1.1)];
    pieces.extend(cup((76.0, 78.0), -133.0, 0.95));
    pieces.extend([
        curved((25.0, 74.0), -36.0, 1.12).ridged(STEEL).shaded(0.85),
        groove((25.0, 74.0), -36.0, 1.12),
    ]);
    pieces.extend(hilt((25.0, 74.0), -36.0, 1.05));
    pieces
}

/// A square sail with the wind in it.
pub fn full_sails() -> Vec<Piece> {
    let sail = || {
        mixed(&[
            (14.0, 17.0, true), (50.0, 21.0, false), (86.0, 14.0, true), (91.0, 40.0, false),
            (96.0, 70.0, true), (74.0, 78.0, false), (48.0, 80.0, false), (22.0, 78.0, false),
            (5.0, 72.0, true), (7.0, 44.0, false),
        ])
    };
    vec![
        stroke(&[(50.0, 4.0, 3.4), (50.0, 92.0, 4.2)]).domed(4.0, WOOD).shaded(0.8),
        stroke(&[(6.0, 70.0, 1.3), (22.0, 90.0, 1.3)])
            .and(stroke(&[(95.0, 68.0, 1.3), (78.0, 88.0, 1.3)]))
            .domed(1.3, HAIR),
        mixed(&[
            (8.0, 82.0, true), (30.0, 87.0, false), (60.0, 87.0, false), (92.0, 79.0, true),
            (82.0, 95.0, false), (66.0, 97.0, false), (34.0, 97.0, false), (18.0, 95.0, false),
        ])
        .domed(5.0, WOOD)
        .shaded(0.75),
        stroke(&[(9.0, 83.5, 1.6), (50.0, 88.5, 1.8), (91.0, 81.0, 1.6)]).domed(1.8, BRASS),
        sail().domed(17.0, HIDE).dyed(LINEN),
        // Broad stripes, following the belly of it.
        mixed(&[
            (28.0, 10.0, true), (40.0, 10.0, true), (36.0, 48.0, false), (36.0, 88.0, true),
            (18.0, 88.0, true), (20.0, 48.0, false),
        ])
        .and(mixed(&[
            (60.0, 10.0, true), (72.0, 10.0, true), (81.0, 48.0, false), (83.0, 88.0, true),
            (65.0, 88.0, true), (64.0, 48.0, false),
        ]))
        .within(sail())
        .flat(0.2, HIDE)
        .dyed(MADDER)
        .inlaid(),
        // The shade under the belly, and creases from where it is tied.
        soft(&[(2.0, 68.0), (30.0, 62.0), (70.0, 62.0), (99.0, 64.0), (96.0, 90.0), (4.0, 90.0)])
            .within(sail())
            .shadow(26.0),
        stroke(&[(16.0, 20.0, 0.4), (20.0, 34.0, 1.3), (15.0, 54.0, 0.2)])
            .and(stroke(&[(50.0, 20.0, 0.4), (52.0, 34.0, 1.2), (50.0, 50.0, 0.2)]))
            .and(stroke(&[(84.0, 18.0, 0.4), (80.0, 32.0, 1.3), (86.0, 50.0, 0.2)]))
            .cut(),
        stroke(&[(7.0, 17.0, 2.8), (50.0, 15.0, 4.2), (93.0, 11.0, 2.8)]).domed(4.0, WOOD),
        stroke(&[(27.0, 12.0, 1.8), (28.0, 20.0, 1.8)])
            .and(stroke(&[(50.0, 9.0, 2.2), (50.0, 21.0, 2.2)]))
            .and(stroke(&[(72.0, 9.0, 1.8), (73.0, 17.0, 1.8)]))
            .domed(1.8, HAIR),
    ]
}

/// A blow come down on a blade held across it, and turned aside in sparks.
pub fn turned_blade() -> Vec<Piece> {
    let spark = |degrees: f32, long: f32| {
        put(stroke(&[(0.0, 0.0, 3.4), (long, 0.0, 0.2)]), degrees, (58.0, 48.0))
    };
    let mut pieces = vec![
        spark(-15.0, 34.0)
            .and(spark(-42.0, 44.0))
            .and(spark(-75.0, 30.0))
            .and(spark(-150.0, 26.0))
            .lit(EMBER),
        stroke(&[(17.0, 6.0, 3.8), (28.0, 17.0, 3.8)]).domed(3.8, LEATHER),
        blade((27.0, 16.0), 47.0, 50.0, 7.4).ridged(IRON).shaded(1.25),
        stroke(&[(17.0, 27.0, 3.4), (36.0, 8.0, 3.4)]).domed(3.4, IRON),
        plate(&[(33.0, 34.0), (40.0, 34.0), (38.0, 40.0)])
            .and(plate(&[(50.0, 27.0), (45.0, 32.0), (52.0, 34.0)]))
            .cut(),
        blade((28.0, 72.0), -22.0, 74.0, 7.2).ridged(STEEL).shaded(1.1),
        disc(60.0, 53.0, 6.0).lit(EMBER),
    ];
    pieces.extend(cup((29.0, 71.6), -22.0, 1.02));
    pieces
}

/// A blade at the end of a long, low thrust, and the arm it is at the end of.
pub fn lunge() -> Vec<Piece> {
    let turn = 160.0;
    let lay = |s: Shape| put(s, turn, (65.0, 43.0));
    let mut pieces = vec![
        lay(stroke(&[(8.0, -26.0, 0.2), (28.0, -20.0, 3.2), (56.0, -11.0, 0.2)])).lit(EMBER),
        lay(stroke(&[(8.0, 26.0, 0.2), (28.0, 20.0, 3.2), (56.0, 11.0, 0.2)])).lit(EMBER),
        // Sleeve, cuff and glove.
        lay(mixed(&[
            (-12.0, -11.0, true), (-22.0, -16.0, false), (-33.0, -14.0, true),
            (-29.0, 19.0, true), (-20.0, 16.0, false), (-12.0, 11.0, true),
        ]))
        .domed(8.0, CLOTH)
        .dyed(MADDER),
        lay(stroke(&[(-19.0, -10.0, 0.4), (-24.0, 0.0, 1.4), (-20.0, 13.0, 0.4)])
            .and(stroke(&[(-27.0, -14.0, 0.4), (-30.0, 0.0, 1.2), (-25.0, 17.0, 0.4)])))
        .cut(),
        lay(stroke(&[(-12.0, -13.0, 4.0), (-15.0, 0.0, 4.4), (-12.0, 13.0, 4.0)]))
            .domed(4.0, BONE)
            .shaded(0.85),
        lay(oval(-5.0, 0.0, 10.0, 11.0)).domed(8.0, LEATHER),
        lay(stroke(&[(-10.0, -5.0, 0.7), (0.0, -4.0, 0.9)])
            .and(stroke(&[(-10.0, 2.0, 0.7), (0.0, 2.0, 0.9)])))
        .cut(),
    ];
    pieces.push(blade((61.0, 44.5), turn, 58.0, 7.0).ridged(STEEL).shaded(1.15));
    pieces.extend([
        lay(stroke(&[(3.0, -21.0, 2.8), (4.0, 0.0, 3.0), (3.0, 21.0, 2.8)])).domed(2.8, BRASS),
        lay(mixed(&[
            (2.0, -16.0, true), (11.0, -10.0, false), (14.0, 0.0, false), (11.0, 10.0, false),
            (2.0, 16.0, true), (3.0, 0.0, false),
        ]))
        .domed(6.0, BRASS),
    ]);
    pieces
}

/// A blade held up on guard, and the hand behind its shell.
pub fn en_garde() -> Vec<Piece> {
    vec![
        mixed(&[
            (56.0, 80.0, true), (74.0, 70.0, true), (88.0, 82.0, false), (95.0, 96.0, true),
            (66.0, 96.0, true),
        ])
        .domed(8.0, CLOTH)
        .shaded(0.95),
        stroke(&[(52.0, 80.0, 5.0), (64.0, 76.0, 5.4), (73.0, 66.0, 5.0)])
            .domed(5.0, BONE)
            .shaded(0.9),
        // Blade first, then the fist its hilt is shut in.
        blade((47.0, 58.0), -99.0, 56.0, 8.0).ridged(STEEL).shaded(1.1),
        soft(&[
            (40.0, 58.0), (54.0, 50.0), (68.0, 54.0), (72.0, 64.0), (64.0, 76.0), (50.0, 82.0),
            (40.0, 74.0),
        ])
        .domed(8.0, LEATHER)
        .shaded(1.3),
        stroke(&[(50.0, 58.0, 0.6), (62.0, 55.0, 1.0), (70.0, 58.0, 0.5)])
            .and(stroke(&[(52.0, 66.0, 0.6), (62.0, 62.0, 1.0), (71.0, 65.0, 0.5)]))
            .and(stroke(&[(54.0, 73.0, 0.6), (61.0, 69.0, 1.0), (68.0, 71.0, 0.5)]))
            .cut(),
        stroke(&[(57.0, 46.0, 2.6), (74.0, 52.0, 2.8), (76.0, 70.0, 2.6), (62.0, 85.0, 2.6)])
            .domed(2.6, BRASS),
        disc(58.0, 87.0, 5.0).domed(4.6, BRASS),
        stroke(&[(18.0, 58.0, 3.0), (42.0, 53.0, 3.0), (66.0, 44.0, 3.0)]).domed(3.0, BRASS),
        // The shell, its flutes running out to the rim.
        soft(&[
            (24.0, 56.0), (40.0, 50.0), (54.0, 50.0), (58.0, 62.0), (52.0, 78.0), (40.0, 85.0),
            (27.0, 80.0), (19.0, 68.0),
        ])
        .domed(9.0, BRASS)
        .shaded(1.05),
        stroke(&[(46.0, 54.0, 0.3), (32.0, 60.0, 1.2), (23.0, 64.0, 0.6)])
            .and(stroke(&[(47.0, 56.0, 0.3), (36.0, 68.0, 1.2), (28.0, 77.0, 0.6)]))
            .and(stroke(&[(49.0, 57.0, 0.3), (46.0, 70.0, 1.2), (42.0, 82.0, 0.6)]))
            .cut(),
    ]
}

/// A cutlass and the arcs of its swing, one after another.
pub fn seadog() -> Vec<Piece> {
    let mut pieces = vec![
        arc(20.0, 78.0, 73.0, (-66.0, 1.0), 6.0, (10.0, 0.2)).lit(EMBER),
        arc(20.0, 78.0, 55.0, (-62.0, 1.0), 5.0, (12.0, 0.2)).lit(EMBER),
        arc(20.0, 78.0, 38.0, (-56.0, 1.0), 4.2, (16.0, 0.2)).lit(EMBER),
        curved((22.0, 74.0), -62.0, 0.94).ridged(STEEL),
        groove((22.0, 74.0), -62.0, 0.94),
    ];
    pieces.extend(hilt((22.0, 74.0), -62.0, 1.0));
    pieces
}

/// A captain's hat, his colours on the front of it.
pub fn captain() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-8.0, 50.0, 50.0);
    vec![
        // The back leaf, then the front one, lower.
        lean(soft(&[
            (12.0, 58.0), (22.0, 26.0), (38.0, 11.0), (50.0, 8.0), (62.0, 11.0), (78.0, 26.0),
            (88.0, 58.0), (50.0, 70.0),
        ]))
        .domed(5.0, HIDE)
        .dyed(NAVY)
        .shaded(0.35),
        lean(mixed(&[
            (4.0, 64.0, true), (17.0, 56.0, false), (27.0, 30.0, false), (50.0, 18.0, false),
            (73.0, 30.0, false), (83.0, 56.0, false), (96.0, 64.0, true), (92.0, 86.0, true),
            (74.0, 80.0, false), (50.0, 77.0, false), (26.0, 80.0, false), (8.0, 86.0, true),
        ]))
        .domed(9.0, HIDE)
        .dyed(NAVY)
        .shaded(0.55),
        lean(stroke(&[
            (5.0, 66.0, 2.8), (17.0, 57.0, 3.0), (27.0, 31.0, 3.4), (50.0, 19.0, 3.6),
            (73.0, 31.0, 3.4), (83.0, 57.0, 3.0), (95.0, 66.0, 2.8),
        ]))
        .domed(3.2, BRASS),
        lean(stroke(&[(6.0, 66.0, 3.4), (9.0, 85.0, 3.4)]).mirrored()).domed(3.4, BRASS),
        // Crossed bones, and a cockade over where they cross.
        lean(
            stroke(&[(31.0, 43.0, 3.0), (69.0, 67.0, 3.0)])
                .and(disc(28.0, 45.0, 4.2))
                .and(disc(31.5, 39.5, 4.2))
                .and(disc(68.5, 70.5, 4.2))
                .and(disc(72.0, 65.5, 4.2))
                .mirrored(),
        )
        .domed(3.4, BONE),
        lean(disc(50.0, 55.0, 13.0)).domed(4.0, HIDE).dyed(MADDER),
        lean(stroke(&[(50.0, 43.0, 0.8), (50.0, 48.0, 0.8)]).round(10, 50.0, 55.0)).cut(),
        lean(disc(50.0, 55.0, 6.6)).domed(5.0, BRASS),
    ]
}

/// A flintlock, and its bell mouth turned on you.
pub fn parrrley() -> Vec<Piece> {
    // Down the barrel, from the mouth back.
    let turn = -32.0;
    let lay = |s: Shape| put(s, turn, (22.0, 58.0));
    vec![
        // The butt, dropping away behind.
        stroke(&[(58.0, 42.0, 8.0), (76.0, 38.0, 9.0), (86.0, 54.0, 8.4), (88.0, 76.0, 8.0)])
            .domed(8.0, WOOD),
        soft(&[(77.0, 77.0), (87.0, 73.0), (97.0, 76.0), (97.0, 88.0), (88.0, 94.0), (78.0, 89.0)])
            .domed(6.0, BRASS),
        stroke(&[(54.0, 56.0, 2.8), (58.0, 72.0, 2.8), (72.0, 71.0, 2.8), (78.0, 58.0, 2.6)])
            .domed(2.8, BRASS),
        stroke(&[(65.0, 50.0, 2.6), (64.0, 64.0, 2.0)]).domed(2.2, STEEL),
        lay(stroke(&[(16.0, 9.0, 8.0), (52.0, 10.0, 8.0)])).domed(7.0, WOOD).shaded(0.85),
        lay(stroke(&[(16.0, 0.0, 12.5), (58.0, 0.0, 9.5)])).domed(10.0, IRON).shaded(1.35),
        lay(plate(&[
            (0.0, -28.0), (9.0, -19.0), (20.0, -12.5), (20.0, 12.5), (9.0, 19.0), (0.0, 28.0),
        ]))
        .domed(9.0, BRASS)
        .shaded(0.95),
        lay(stroke(&[(20.0, -12.0, 2.6), (22.0, 0.0, 2.8), (20.0, 12.0, 2.6)])
            .and(stroke(&[(34.0, -10.5, 2.0), (35.5, 0.0, 2.2), (34.0, 10.5, 2.0)])))
        .domed(2.6, BRASS)
        .shaded(1.2),
        // The lock: a plate, the pan, and the cock drawn back with its flint.
        lay(plate(&[(42.0, -4.0), (64.0, -5.0), (68.0, 4.0), (62.0, 12.0), (42.0, 10.0)]))
            .domed(3.0, STEEL),
        stroke(&[(74.0, 28.0, 5.0), (86.0, 20.0, 4.6), (84.0, 8.0, 4.0), (74.0, 6.0, 3.6)])
            .domed(4.0, STEEL),
        plate(&[(62.0, 3.0), (74.0, 1.0), (75.0, 12.0), (65.0, 14.0)]).ridged(STONE),
        disc(74.0, 29.0, 3.0).domed(3.0, BRASS),
        // The mouth of it.
        lay(oval(0.0, 0.0, 16.0, 30.0)).domed(5.0, BRASS).shaded(1.15),
        lay(oval(-1.0, 0.0, 10.5, 22.5)).hole(),
        lay(oval(-1.0, 0.0, 10.0, 22.0)).flat(0.4, DARK),
    ]
}

/// The glove thrown down, and a rapier through it: one against one.
pub fn duellist() -> Vec<Piece> {
    let finger = |knots: [(f32, f32, f32); 3], shade: f32| {
        stroke(&knots).domed(5.0, HIDE).shaded(shade)
    };
    let mut pieces = vec![
        mixed(&[
            (62.0, 48.0, true), (78.0, 40.0, false), (95.0, 40.0, true), (92.0, 64.0, false),
            (96.0, 93.0, true), (78.0, 86.0, false), (62.0, 82.0, true),
        ])
        .domed(7.0, HIDE)
        .dyed(MADDER),
        stroke(&[(94.0, 42.0, 2.6), (90.5, 64.0, 3.0), (94.5, 91.0, 2.6)]).domed(3.0, BRASS),
        finger([(46.0, 52.0, 5.6), (36.0, 40.0, 5.6), (24.0, 34.0, 4.8)], 0.95),
        finger([(44.0, 82.0, 5.4), (32.0, 90.0, 5.2), (22.0, 92.0, 4.4)], 0.85),
        finger([(42.0, 75.0, 5.8), (24.0, 80.0, 5.8), (10.0, 82.0, 5.0)], 0.95),
        finger([(42.0, 67.0, 6.0), (22.0, 67.0, 6.0), (6.0, 68.0, 5.0)], 1.0),
        finger([(42.0, 59.0, 6.0), (24.0, 55.0, 5.8), (9.0, 53.0, 5.0)], 1.05),
        soft(&[
            (40.0, 53.0), (54.0, 46.0), (68.0, 50.0), (70.0, 64.0), (68.0, 80.0), (52.0, 86.0),
            (39.0, 82.0), (36.0, 68.0),
        ])
        .domed(7.0, HIDE),
        stroke(&[(66.0, 46.0, 2.6), (68.0, 64.0, 2.8), (66.0, 84.0, 2.6)]).domed(2.6, BRASS),
        stroke(&[(42.0, 63.0, 0.8), (54.0, 63.0, 0.3)])
            .and(stroke(&[(42.0, 71.5, 0.8), (54.0, 70.0, 0.3)]))
            .and(stroke(&[(43.0, 79.0, 0.8), (54.0, 76.0, 0.3)]))
            .cut(),
        disc(52.0, 67.0, 5.4).hole(),
        plate(&[(53.0, 26.0), (61.0, 27.0), (55.0, 67.0), (49.0, 66.0)])
            .ridged(STEEL)
            .shaded(1.15),
    ];
    pieces.extend(cup((58.0, 28.0), 98.0, 0.95));
    pieces
}

/// A bottle broken off at the body, a rag round its neck to hold it by.
pub fn brawler() -> Vec<Piece> {
    let glass = [32, 50, 30];
    let lean = |s: Shape| s.turned(38.0, 50.0, 50.0);
    vec![
        // The far side, seen through the break.
        lean(plate(&[
            (29.0, 40.0), (29.0, 22.0), (37.0, 24.0), (45.0, 11.0), (53.0, 24.0), (61.0, 16.0),
            (69.0, 24.0), (69.0, 40.0),
        ]))
        .flat(1.0, ICE)
        .dyed(glass)
        .shaded(0.35),
        lean(mixed(&[
            (26.0, 10.0, true), (34.0, 29.0, true), (41.0, 23.0, true), (51.0, 36.0, true),
            (60.0, 25.0, true), (65.0, 28.0, true), (74.0, 3.0, true), (77.0, 52.0, false),
            (73.0, 65.0, false), (60.0, 74.0, false), (58.0, 84.0, false), (58.0, 101.0, true),
            (42.0, 101.0, true), (42.0, 84.0, false), (40.0, 74.0, false), (27.0, 65.0, false),
            (23.0, 52.0, false),
        ]))
        .domed(11.0, ICE)
        .dyed(glass)
        .shaded(1.3),
        // What is left of the label, and a long gleam beside it.
        lean(plate(&[
            (36.0, 38.0), (78.0, 37.0), (78.0, 57.0), (66.0, 59.0), (58.0, 55.0), (36.0, 58.0),
        ]))
        .domed(2.0, PAPER)
        .inlaid(),
        lean(stroke(&[(44.0, 44.0, 1.1), (71.0, 43.0, 1.1)])
            .and(stroke(&[(44.0, 51.0, 1.1), (64.0, 50.0, 1.1)])))
        .cut(),
        lean(stroke(&[(29.5, 24.0, 0.4), (29.0, 42.0, 1.9), (32.0, 61.0, 0.4)]))
            .domed(1.6, ICE)
            .inlaid(),
        lean(soft(&[
            (75.0, -2.0), (80.0, 28.0), (74.0, 38.0), (70.0, 29.0), (66.0, 34.0), (69.0, 14.0),
        ]))
        .domed(4.0, BLOOD)
        .inlaid(),
        // A rag bound round the neck, to hold it by, and the lip below.
        lean(stroke(&[(43.0, 84.0, 3.6), (57.0, 81.0, 3.6)])
            .and(stroke(&[(43.0, 91.0, 3.8), (57.0, 88.0, 3.8)]))
            .and(stroke(&[(43.0, 95.5, 3.2), (57.0, 93.0, 3.2)])))
        .domed(3.4, CLOTH)
        .dyed(LINEN)
        .shaded(0.9),
        lean(stroke(&[(57.0, 88.0, 3.0), (68.0, 89.0, 3.2), (72.0, 96.0, 0.6)]))
            .domed(3.0, CLOTH)
            .dyed(LINEN)
            .shaded(0.75),
        lean(stroke(&[(43.0, 101.0, 3.6), (57.0, 101.0, 3.6)]))
            .domed(3.4, ICE)
            .dyed(glass)
            .shaded(1.3),
    ]
}

/// A spiked knuckle duster, kept up a sleeve and wet from use.
pub fn dirty_fighting() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-14.0, 50.0, 50.0);
    let rings = [(17.0, 47.0), (39.0, 40.0), (61.0, 40.0), (83.0, 47.0)];
    let all = |make: &dyn Fn((f32, f32)) -> Shape| {
        rings.map(make).into_iter().reduce(Shape::and).expect("there are rings")
    };
    let ring = |r: f32| all(&|(x, y)| disc(x, y, r));
    let spike = |(x, y): (f32, f32)| {
        plate(&[(x - 8.0, y - 8.0), (x + (x - 50.0) * 0.1, y - 33.0), (x + 8.0, y - 8.0)])
    };
    vec![
        lean(all(&spike)).ridged(STEEL),
        lean(all(&|(x, y)| {
            plate(&[(x - 9.0, y - 21.0), (x, y - 36.0), (x + 9.0, y - 24.0), (x, y - 17.0)])
        }))
        .domed(3.0, BLOOD)
        .inlaid(),
        lean(
            soft(&[
                (12.0, 54.0), (28.0, 46.0), (50.0, 43.0), (72.0, 46.0), (88.0, 54.0), (87.0, 68.0),
                (74.0, 79.0), (50.0, 84.0), (26.0, 79.0), (13.0, 68.0),
            ])
            .and(ring(14.0))
            .less(ring(8.2)),
        )
        .domed(5.0, BRASS)
        .shaded(1.1),
        lean(stroke(&[
            (16.0, 64.0, 0.4), (34.0, 71.0, 1.3), (50.0, 73.0, 1.3), (66.0, 71.0, 1.3),
            (84.0, 64.0, 0.4),
        ]))
        .cut(),
    ]
}

/// A hat swept off, and the plume on it.
pub fn flourish() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-16.0, 50.0, 50.0);
    vec![
        lean(oval(46.0, 74.0, 45.0, 14.5)).domed(5.0, LEATHER).shaded(0.75),
        lean(oval(46.0, 71.0, 27.0, 8.0)).shadow(6.0),
        lean(mixed(&[
            (22.0, 70.0, true), (26.0, 48.0, false), (32.0, 34.0, false), (46.0, 37.0, false),
            (62.0, 33.0, false), (67.0, 48.0, false), (71.0, 70.0, true), (46.0, 77.0, false),
        ]))
        .domed(9.0, LEATHER)
        .shaded(1.2),
        lean(stroke(&[(35.0, 38.0, 0.4), (46.0, 43.0, 1.6), (60.0, 37.0, 0.4)])).cut(),
        lean(stroke(&[(24.0, 63.0, 4.4), (46.0, 69.0, 4.6), (70.0, 63.0, 4.4)])).domed(4.0, BRASS),
        // The plume, out of the band and back over the crown.
        mixed(&[
            (30.0, 66.0, true), (22.0, 46.0, false), (26.0, 24.0, false), (44.0, 8.0, false),
            (66.0, 5.0, false), (84.0, 13.0, false), (96.0, 34.0, true), (82.0, 32.0, true),
            (80.0, 40.0, true), (68.0, 32.0, true), (64.0, 40.0, true), (54.0, 32.0, true),
            (49.0, 42.0, true), (42.0, 38.0, true), (40.0, 50.0, true), (35.0, 50.0, false),
        ])
        .domed(8.0, CLOTH)
        .dyed([158, 146, 118]),
        stroke(&[
            (31.0, 66.0, 1.6), (31.0, 42.0, 1.5), (46.0, 23.0, 1.3), (68.0, 18.0, 0.9),
            (90.0, 28.0, 0.2),
        ])
        .domed(1.6, BONE)
        .shaded(0.6),
        stroke(&[(34.0, 32.0, 0.3), (30.0, 22.0, 1.0)])
            .and(stroke(&[(46.0, 22.0, 0.3), (46.0, 10.0, 1.0)]))
            .and(stroke(&[(60.0, 18.0, 0.3), (66.0, 7.0, 1.0)]))
            .and(stroke(&[(72.0, 19.0, 0.3), (82.0, 13.0, 1.0)]))
            .and(stroke(&[(44.0, 26.0, 0.3), (52.0, 33.0, 1.0)]))
            .and(stroke(&[(56.0, 21.0, 0.3), (67.0, 32.0, 1.0)]))
            .and(stroke(&[(70.0, 19.0, 0.3), (81.0, 32.0, 1.0)]))
            .and(stroke(&[(36.0, 36.0, 0.3), (41.0, 41.0, 1.0)]))
            .cut(),
        disc(32.0, 67.0, 6.0).domed(4.0, BRASS),
        disc(32.0, 67.0, 3.0).domed(3.0, BLOOD),
    ]
}

/// A letter answered with the knife that came back through it.
pub fn quick_reply() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-9.0, 50.0, 50.0);
    let turn = 124.0;
    vec![
        put(
            plate(&[(40.0, -7.0), (60.0, -7.0), (81.0, 0.0), (60.0, 7.0), (40.0, 7.0)]),
            turn,
            (68.0, 28.0),
        )
        .ridged(STEEL),
        lean(plate(&[(6.0, 28.0), (93.0, 26.0), (94.0, 76.0), (7.0, 78.0)])).domed(3.0, PAPER),
        // The flap folded over, and the seams of the fold behind it.
        lean(stroke(&[(8.0, 77.0, 0.9), (38.0, 54.0, 0.9)]))
            .cut(),
        lean(stroke(&[(93.0, 75.0, 0.9), (62.0, 54.0, 0.9)])).cut(),
        lean(plate(&[(5.0, 27.0), (94.0, 25.0), (50.0, 63.0)])).domed(2.6, PAPER).shaded(1.1),
        lean(soft(&[
            (50.0, 50.0), (60.0, 52.0), (66.0, 61.0), (61.0, 71.0), (52.0, 76.0), (41.0, 72.0),
            (36.0, 62.0), (40.0, 53.0),
        ]))
        .domed(5.0, BLOOD)
        .shaded(0.8),
        lean(disc(51.0, 62.5, 9.0).less(disc(51.0, 62.5, 7.6))).cut(),
        put(oval(42.0, 0.0, 4.4, 11.0), turn, (70.0, 28.0)).hole(),
        put(
            plate(&[(4.0, -8.0), (42.0, -7.4), (44.0, 0.0), (42.0, 7.4), (4.0, 8.0)]),
            turn,
            (70.0, 28.0),
        )
        .ridged(STEEL)
        .shaded(1.1),
        put(stroke(&[(0.0, 0.0, 4.6), (-24.0, 0.0, 4.0)]), turn, (72.0, 26.0))
            .domed(4.4, LEATHER),
        put(stroke(&[(4.0, -17.0, 3.0), (0.0, 0.0, 4.4), (4.0, 17.0, 3.0)]), turn, (72.0, 26.0))
            .domed(3.8, BRASS),
        disc(86.5, 6.6, 4.6).domed(4.4, BRASS),
    ]
}

/// Four blades wheeling round one still point.
pub fn blade_dance() -> Vec<Piece> {
    let blade = mixed(&[
        (60.0, 43.5, true), (75.0, 42.0, false), (85.0, 36.0, false), (93.0, 25.0, true),
        (92.0, 42.0, false), (80.0, 53.0, false), (60.0, 56.0, true),
    ]);
    vec![
        arc(50.0, 50.0, 42.0, (-82.0, 0.2), 3.0, (-46.0, 0.4)).round(4, 50.0, 50.0).lit(EMBER),
        blade.round(4, 50.0, 50.0).ridged(STEEL),
        stroke(&[(64.0, 40.5, 2.8), (65.0, 60.0, 2.8)])
            .round(4, 50.0, 50.0)
            .domed(2.8, BRASS),
        disc(50.0, 50.0, 11.5).domed(4.0, IRON),
        disc(50.0, 50.0, 6.0).domed(5.0, BRASS),
    ]
}

/// The curtain up, and one star between.
pub fn showstopper() -> Vec<Piece> {
    let star = |r: f32, x: f32, y: f32| {
        let points: Vec<_> = (0..10)
            .map(|i| {
                let a = (i as f32 * 36.0 - 90.0).to_radians();
                let r = if i % 2 == 0 { r } else { r * 0.44 };
                (x + r * a.cos(), y + r * a.sin())
            })
            .collect();
        plate(&points)
    };
    let fold = |knots: [(f32, f32, f32); 4], shade: f32| {
        stroke(&knots).mirrored().ridged(HIDE).dyed(MADDER).shaded(shade)
    };
    vec![
        plate(&[(10.0, 10.0), (90.0, 10.0), (90.0, 84.0), (10.0, 84.0)]).flat(1.0, DARK),
        plate(&[(5.0, 84.0), (95.0, 84.0), (97.0, 96.0), (3.0, 96.0)]).domed(2.6, WOOD),
        stroke(&[(28.0, 84.0, 0.8), (25.0, 97.0, 0.8)])
            .and(stroke(&[(50.0, 84.0, 0.8), (50.0, 97.0, 0.8)]))
            .and(stroke(&[(72.0, 84.0, 0.8), (75.0, 97.0, 0.8)]))
            .cut(),
        star(29.0, 50.0, 54.0).lit(EMBER),
        star(24.0, 50.0, 54.0).ridged(BRASS).shaded(1.15),
        stroke(&[(56.0, 36.0, 1.6), (52.0, 45.0, 1.0), (56.0, 52.0, 0.2)]).cut(),
        fold([(34.0, 16.0, 6.0), (30.0, 36.0, 6.0), (18.0, 54.0, 4.0), (16.0, 86.0, 5.0)], 0.7),
        fold([(24.0, 16.0, 6.4), (21.0, 36.0, 6.4), (13.0, 54.0, 4.0), (22.0, 88.0, 4.6)], 0.95),
        fold([(12.0, 16.0, 7.0), (11.0, 36.0, 6.4), (10.0, 54.0, 4.6), (9.0, 88.0, 6.0)], 1.1),
        stroke(&[(5.0, 55.0, 3.0), (13.0, 58.0, 3.4), (22.0, 54.0, 3.0)])
            .mirrored()
            .domed(3.0, BRASS),
        mixed(&[
            (4.0, 6.0, true), (96.0, 6.0, true), (96.0, 26.0, true), (81.0, 32.0, false),
            (66.0, 24.0, true), (50.0, 32.0, false), (34.0, 24.0, true), (19.0, 32.0, false),
            (4.0, 26.0, true),
        ])
        .domed(5.0, HIDE)
        .dyed(MADDER)
        .shaded(1.2),
        stroke(&[
            (4.0, 25.0, 1.8), (12.0, 30.0, 1.8), (26.0, 30.0, 1.8), (34.0, 24.0, 1.8),
        ])
        .mirrored()
        .and(stroke(&[(34.0, 24.0, 1.8), (43.0, 30.0, 1.8), (57.0, 30.0, 1.8), (66.0, 24.0, 1.8)]))
        .domed(1.8, BRASS),
        stroke(&[(6.0, 7.0, 3.4), (94.0, 7.0, 3.4)]).domed(3.4, BRASS),
    ]
}

/// A linen shirt, and cut after cut after cut in it.
pub fn thousand_cuts() -> Vec<Piece> {
    let slash = |a: (f32, f32), b: (f32, f32), half: f32| {
        let m = ((a.0 + b.0) / 2.0 + 1.5, (a.1 + b.1) / 2.0 + 1.5);
        stroke(&[(a.0, a.1, 0.2), (m.0, m.1, half), (b.0, b.1, 0.2)])
    };
    let cuts = |grow: f32| {
        [
            slash((70.0, 20.0), (32.0, 42.0), 2.6 * grow),
            slash((74.0, 34.0), (28.0, 60.0), 3.4 * grow),
            slash((73.0, 52.0), (34.0, 76.0), 3.0 * grow),
            slash((72.0, 70.0), (44.0, 88.0), 2.4 * grow),
            slash((22.0, 32.0), (6.0, 48.0), 2.4 * grow),
            slash((95.0, 48.0), (79.0, 60.0), 2.4 * grow),
        ]
        .into_iter()
        .reduce(Shape::and)
        .expect("there are cuts")
    };
    vec![
        mixed(&[
            (38.0, 5.0, true), (50.0, 12.0, false), (62.0, 5.0, true), (76.0, 11.0, false),
            (87.0, 25.0, false), (93.0, 48.0, false), (97.0, 74.0, true), (84.0, 78.0, true),
            (79.0, 56.0, false), (73.0, 42.0, true), (74.0, 70.0, false), (76.0, 94.0, true),
            (68.0, 86.0, true), (62.0, 97.0, true), (54.0, 88.0, true), (46.0, 97.0, true),
            (38.0, 87.0, true), (31.0, 96.0, true), (24.0, 91.0, true), (26.0, 70.0, false),
            (27.0, 42.0, true), (21.0, 56.0, false), (16.0, 78.0, true), (3.0, 74.0, true),
            (7.0, 48.0, false), (13.0, 25.0, false), (24.0, 11.0, false),
        ])
        .domed(7.0, CLOTH)
        .dyed(LINEN),
        plate(&[(41.0, 7.0), (50.0, 13.0), (59.0, 7.0), (51.0, 32.0)]).hole(),
        stroke(&[(15.0, 70.0, 0.8), (4.0, 67.0, 0.8)])
            .and(stroke(&[(84.0, 70.0, 0.8), (97.0, 67.0, 0.8)]))
            .cut(),
        stroke(&[(27.0, 24.0, 0.3), (29.0, 40.0, 1.2), (26.0, 52.0, 0.3)])
            .and(stroke(&[(73.0, 24.0, 0.3), (71.0, 36.0, 1.2), (74.0, 50.0, 0.3)]))
            .cut(),
        // What has soaked into it, and the cuts themselves.
        cuts(2.0).flat(0.4, CLOTH).dyed([86, 18, 14]).inlaid(),
        cuts(1.2).cut(),
        cuts(1.0).domed(2.0, BLOOD).inlaid(),
        stroke(&[(42.0, 54.0, 1.4), (42.0, 60.0, 1.0), (42.0, 64.0, 2.0)])
            .and(stroke(&[(64.0, 60.0, 1.4), (64.0, 65.0, 1.0), (64.0, 69.0, 1.8)]))
            .and(stroke(&[(52.0, 84.0, 1.4), (52.0, 87.0, 1.2), (52.0, 90.0, 1.8)]))
            .domed(1.8, BLOOD)
            .inlaid(),
    ]
}
