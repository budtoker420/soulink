//! The Apprentice's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// The outline of a sword's blade, its point up at `top` and its foot at
/// `foot`, `half` as wide, down the middle of the square.
fn blade(top: f32, foot: f32, half: f32) -> Shape {
    plate(&[
        (50.0, top), (50.0 + half, top + half * 1.9), (50.0 + half * 1.15, foot),
        (50.0 - half * 1.15, foot), (50.0 - half, top + half * 1.9),
    ])
}

/// The guard, the grip and the pommel below a blade whose foot is at
/// `foot`, laid as `lay` lays them.
fn hilt(foot: f32, lay: impl Fn(Shape) -> Shape) -> Vec<Piece> {
    vec![
        lay(stroke(&[(50.0, foot + 3.0, 4.0), (50.0, foot + 20.0, 4.0)])).domed(3.6, LEATHER),
        lay([7.0, 11.0, 15.0]
            .into_iter()
            .map(|y| stroke(&[(45.0, foot + y + 1.0, 0.7), (55.0, foot + y - 1.0, 0.7)]))
            .reduce(Shape::and)
            .expect("there are turns"))
        .cut(),
        lay(stroke(&[
            (33.0, foot - 2.0, 2.8), (42.0, foot + 1.0, 3.4), (50.0, foot + 1.0, 4.6),
            (58.0, foot + 1.0, 3.4), (67.0, foot - 2.0, 2.8),
        ]))
        .domed(3.6, BRASS),
        lay(disc(50.0, foot + 23.0, 5.4)).domed(5.0, BRASS),
    ]
}

/// A sword laid across a shut tome: leather boards with brass corners and a
/// brass star, the edges of its leaves showing.
pub fn emblem() -> Vec<Piece> {
    // The tome leans a little one way, and the sword lies well over the other.
    let tome = |s: Shape| s.turned(-9.0, 50.0, 50.0);
    let lay = |s: Shape| s.turned(45.0, 50.0, 50.0);
    let each = |at: &[f32], one: &dyn Fn(f32) -> Shape| {
        at.iter()
            .map(|&k| one(k))
            .reduce(Shape::and)
            .expect("there are some")
    };
    let corner = |y: &dyn Fn(f32) -> f32| {
        plate(&[
            (57.0, y(5.2)), (79.6, y(5.2)), (79.6, y(26.0)), (75.0, y(20.0)), (73.5, y(14.4)),
            (70.0, y(11.2)), (63.0, y(9.6)),
        ])
    };
    vec![
        // The back board, the edges of the leaves, and the front board.
        tome(plate(&[
            (70.0, 9.4), (82.0, 9.4), (90.0, 18.0), (90.0, 95.6), (29.0, 95.6), (19.0, 85.0),
        ]))
        .domed(2.2, LEATHER)
        .shaded(0.7),
        tome(plate(&[
            (70.0, 10.4), (77.0, 10.4), (87.0, 20.4), (87.0, 92.4), (32.0, 92.4), (22.0, 82.4),
        ]))
        .flat(0.6, PAPER)
        .shaded(1.05),
        tome(each(&[2.4, 4.6, 6.4, 8.4], &|k| {
            jag(&[(77.0 + k, 10.4 + k, 0.3), (77.0 + k, 82.4 + k, 0.4), (22.0 + k, 82.4 + k, 0.3)])
        }))
        .cut(),
        tome(plate(&[(18.0, 6.6), (78.0, 6.6), (78.0, 84.0), (18.0, 84.0)])).domed(2.6, LEATHER),
        // The panel sunk in the front board.
        tome(plate(&[(33.0, 13.6), (71.0, 13.6), (71.0, 77.0), (33.0, 77.0)])).cut(),
        tome(plate(&[(34.6, 15.2), (69.4, 15.2), (69.4, 75.4), (34.6, 75.4)]))
            .flat(1.4, LEATHER)
            .shaded(0.5),
        // The spine, the cords it is sewn on, and its two caps.
        tome(
            stroke(&[(19.5, -4.0, 7.0), (19.5, 94.0, 7.0)])
                .within(plate(&[(5.0, 7.6), (40.0, 7.6), (40.0, 83.0), (5.0, 83.0)])),
        )
        .domed(6.5, LEATHER),
        tome(each(&[22.0, 38.0, 54.0, 69.0], &|y| stroke(&[(13.0, y, 2.3), (26.0, y, 2.3)])))
            .domed(2.3, LEATHER)
            .shaded(1.25),
        tome(each(&[8.8, 81.6], &|y| stroke(&[(12.6, y, 3.4), (26.4, y, 3.4)])))
            .domed(2.6, LEATHER)
            .shaded(1.1),
        // The star, square to the sword, and the brass at the corners.
        tome(disc(52.0, 45.0, 14.6).less(disc(52.0, 45.0, 11.6))).domed(1.6, BRASS),
        tome(
            plate(&[(52.0, 23.0), (54.6, 36.0), (52.0, 45.0), (49.4, 36.0)])
                .round(8, 52.0, 45.0)
                .turned(9.0, 52.0, 45.0),
        )
        .ridged(BRASS),
        tome(corner(&|y| y).and(corner(&|y| 90.6 - y))).domed(2.0, BRASS),
        // The sword: its shade, the blade and its fuller, and the hilt.
        lay(plate(&[(50.0, -12.0), (60.0, 4.0), (62.0, 80.0), (40.0, 80.0), (40.0, 4.0)]))
            .shadow(7.0),
        lay(plate(&[(50.0, -16.0), (57.0, 0.0), (58.4, 80.0), (41.6, 80.0), (43.0, 0.0)]))
            .ridged(STEEL)
            .shaded(1.2),
        lay(plate(&[(50.0, 8.0), (51.8, 24.0), (52.4, 80.0), (47.6, 80.0), (48.2, 24.0)])).cut(),
        lay(stroke(&[(50.0, 80.0, 4.2), (50.0, 100.0, 3.6)]))
            .domed(4.0, LEATHER)
            .shaded(0.75),
        lay(each(&[86.5, 90.0, 93.5, 97.0], &|y| {
            stroke(&[(46.4, y + 1.0, 0.9), (53.6, y - 1.0, 0.9)])
        }))
        .domed(0.9, BRASS),
        lay(plate(&[
            (50.0, 74.0), (62.0, 75.0), (72.0, 69.0), (77.0, 71.0), (76.0, 77.0), (64.0, 83.0),
            (50.0, 84.0),
        ])
        .mirrored())
        .ridged(BRASS),
        lay(plate(&[(50.0, 69.0), (57.0, 78.5), (50.0, 88.0), (43.0, 78.5)])).ridged(BRASS),
        lay(disc(50.0, 105.6, 6.6)).domed(2.6, BRASS),
        lay(disc(50.0, 105.6, 3.4)).cut(),
        lay(disc(50.0, 105.6, 2.8)).domed(2.8, BRASS),
    ]
}

/// A sack of straw on a post, a ring painted on it to be hit.
pub fn hard_knocks() -> Vec<Piece> {
    let straw = |x: f32, y: f32, tips: &[(f32, f32)]| {
        tips.iter()
            .map(|&(dx, dy)| stroke(&[(x, y, 2.4), (x + dx, y + dy, 0.5)]))
            .reduce(Shape::and)
            .expect("there is straw")
            .turned(5.0, 50.0, 90.0)
            .domed(2.0, HAIR)
            .dyed([134, 106, 52])
    };
    let lean = |s: Shape| s.turned(5.0, 50.0, 90.0);
    let paint = |s: Shape| lean(s).flat(0.6, CLOTH).dyed([112, 22, 16]).inlaid();
    vec![
        stroke(&[(50.0, 60.0, 5.0), (50.0, 91.0, 5.6)]).domed(5.0, WOOD),
        stroke(&[(50.0, 86.0, 3.4), (30.0, 93.0, 3.4)])
            .and(stroke(&[(50.0, 86.0, 3.4), (70.0, 93.0, 3.4)]))
            .domed(3.0, WOOD)
            .shaded(0.7),
        lean(stroke(&[(5.0, 38.0, 4.4), (86.0, 35.0, 4.4)])).domed(4.4, WOOD).shaded(0.8),
        straw(15.0, 37.0, &[(-7.0, -10.0), (-11.0, 0.0), (-6.0, 11.0)]),
        straw(80.0, 35.0, &[(7.0, -10.0), (11.0, 0.0), (6.0, 11.0)]),
        straw(50.0, 80.0, &[(-15.0, 6.0), (-6.0, 11.0), (4.0, 11.0), (14.0, 7.0)]),
        // The sleeves of the sack, tied off.
        lean(
            stroke(&[(32.0, 38.0, 9.0), (18.0, 37.5, 6.4)])
                .and(stroke(&[(68.0, 36.0, 9.0), (78.0, 35.0, 6.4)])),
        )
        .domed(6.0, HIDE)
        .shaded(0.75),
        lean(soft(&[
            (37.0, 27.0), (63.0, 27.0), (75.0, 40.0), (73.0, 62.0), (69.0, 79.0), (50.0, 83.0),
            (31.0, 79.0), (27.0, 62.0), (25.0, 40.0),
        ]))
        .domed(12.0, HIDE)
        .shaded(0.95),
        lean(soft(&[
            (50.0, 3.0), (62.0, 7.0), (65.0, 18.0), (59.0, 29.0), (41.0, 29.0), (35.0, 18.0),
            (38.0, 7.0),
        ]))
        .domed(10.0, HIDE)
        .shaded(1.1),
        lean(stroke(&[(39.0, 28.0, 2.2), (50.0, 30.0, 2.6), (61.0, 28.0, 2.2)]))
            .domed(2.2, BONE)
            .shaded(0.6),
        paint(disc(50.0, 55.0, 19.0).less(disc(50.0, 55.0, 13.0))),
        paint(disc(50.0, 55.0, 6.6)),
        // It has been hit, and leaks.
        lean(jag(&[(38.0, 33.0, 0.4), (34.0, 40.0, 2.4), (37.0, 47.0, 2.4), (33.0, 54.0, 0.4)]))
            .hole(),
        straw(35.0, 43.0, &[(-9.0, 6.0), (-4.0, 11.0), (-10.0, -1.0)]),
        lean(jag(&[(62.0, 62.0, 0.3), (67.0, 67.0, 1.6), (66.0, 75.0, 0.4)])).cut(),
        lean(
            stroke(&[(41.0, 12.0, 1.0), (59.0, 21.0, 1.0)])
                .and(stroke(&[(58.0, 11.0, 1.0), (42.0, 22.0, 1.0)])),
        )
        .cut(),
    ]
}

/// A slate, and a tally kept on it: the same stroke, over and over, and the
/// fourth struck home.
pub fn by_rote() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-8.0, 50.0, 50.0);
    let bar = |a: (f32, f32), b: (f32, f32)| {
        lean(stroke(&[(a.0, a.1, 5.0), (b.0, b.1, 5.0)])).domed(4.6, WOOD)
    };
    let chalk = |x: f32| {
        lean(stroke(&[(x + 1.5, 26.0, 2.4), (x, 48.0, 3.2), (x - 1.0, 71.0, 2.4)]))
            .domed(1.6, BONE)
            .shaded(1.2)
    };
    vec![
        lean(plate(&[(13.0, 14.0), (87.0, 14.0), (87.0, 86.0), (13.0, 86.0)]))
            .flat(1.0, STONE)
            .dyed([54, 58, 62])
            .shaded(0.6),
        lean(soft(&[(20.0, 60.0), (60.0, 70.0), (82.0, 50.0), (80.0, 78.0), (40.0, 82.0)]))
            .shadow(16.0),
        bar((15.0, 11.0), (15.0, 89.0)).shaded(1.05),
        bar((85.0, 11.0), (85.0, 89.0)).shaded(0.75),
        bar((11.0, 16.0), (89.0, 16.0)),
        bar((11.0, 84.0), (89.0, 84.0)).shaded(0.85),
        chalk(29.0),
        chalk(43.0),
        chalk(57.0),
        lean(stroke(&[(76.0, 21.0, 1.0), (72.0, 47.0, 4.6), (69.0, 76.0, 0.6)])).lit(EMBER),
        lean(jag(&[(18.0, 71.0, 1.4), (26.0, 76.0, 1.2), (24.0, 83.0, 0.8)])).cut(),
        lean(disc(15.0, 16.0, 2.2).and(disc(85.0, 16.0, 2.2)).and(disc(15.0, 84.0, 2.2))
            .and(disc(85.0, 84.0, 2.2)))
        .domed(2.0, IRON),
    ]
}

/// An iron lantern still burning under an old moon.
pub fn long_hours() -> Vec<Piece> {
    vec![
        disc(66.0, 34.0, 29.0).less(disc(54.0, 27.0, 25.0)).domed(9.0, BONE),
        disc(88.0, 42.0, 2.4).and(disc(78.0, 55.0, 3.0)).and(disc(90.0, 30.0, 1.6)).cut(),
        // The ring it is carried by.
        disc(37.0, 18.0, 13.0).less(disc(37.0, 18.0, 8.6)).domed(2.2, IRON).shaded(1.3),
        plate(&[(37.0, 24.0), (47.0, 31.0), (62.0, 45.0), (12.0, 45.0), (27.0, 31.0)])
            .domed(4.0, IRON)
            .shaded(1.2),
        plate(&[(14.0, 45.0), (60.0, 45.0), (58.0, 86.0), (16.0, 86.0)]).flat(1.0, DARK),
        fire(37.0, 82.0, 37.0, 12.0, 28),
        stroke(&[(37.0, 84.0, 3.0), (37.0, 78.0, 2.0)]).domed(2.0, BONE).shaded(0.6),
        // Its cage.
        stroke(&[(15.0, 44.0, 3.4), (17.0, 88.0, 3.4)])
            .and(stroke(&[(59.0, 44.0, 3.4), (57.0, 88.0, 3.4)]))
            .domed(3.0, IRON)
            .shaded(1.3),
        stroke(&[(26.0, 45.0, 1.4), (27.0, 86.0, 1.4)])
            .and(stroke(&[(48.0, 45.0, 1.4), (47.0, 86.0, 1.4)]))
            .domed(1.4, IRON),
        stroke(&[(10.0, 45.0, 3.2), (64.0, 45.0, 3.2)]).domed(3.0, BRASS),
        plate(&[(14.0, 85.0), (60.0, 85.0), (66.0, 96.0), (8.0, 96.0)])
            .domed(4.0, IRON)
            .shaded(1.2),
        stroke(&[(12.0, 90.0, 1.0), (62.0, 90.0, 1.0)]).cut(),
    ]
}

/// An anvil, and the last stroke falling bright on it.
pub fn masterpiece() -> Vec<Piece> {
    let swung = |s: Shape| s.turned(-24.0, 50.0, 44.0);
    let spark = |a: f32, from: f32, to: f32, wide: f32| {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        stroke(&[
            (43.0 + from * c, 48.0 + from * s, wide), (43.0 + to * c, 48.0 + to * s, 0.3),
        ])
    };
    vec![
        // The block it stands on, the waist, the horn and the face.
        plate(&[(22.0, 84.0), (80.0, 84.0), (84.0, 97.0), (18.0, 97.0)]).domed(3.0, WOOD),
        mixed(&[
            (35.0, 60.0, true), (71.0, 60.0, true), (64.0, 72.0, false), (68.0, 80.0, false),
            (80.0, 87.0, true), (24.0, 87.0, true), (36.0, 80.0, false), (41.0, 72.0, false),
        ])
        .domed(6.0, IRON)
        .shaded(0.8),
        mixed(&[
            (3.0, 53.0, true), (30.0, 51.0, true), (94.0, 51.0, true), (92.0, 64.0, true),
            (74.0, 68.0, false), (40.0, 70.0, false), (20.0, 63.0, false),
        ])
        .domed(6.0, IRON)
        .shaded(1.1),
        plate(&[(28.0, 49.0), (95.0, 49.0), (94.0, 55.0), (29.0, 55.0)]).flat(1.6, STEEL),
        plate(&[(82.0, 49.5), (88.0, 49.5), (87.0, 53.0), (83.0, 53.0)]).hole(),
        spark(182.0, 6.0, 38.0, 3.6)
            .and(spark(206.0, 6.0, 42.0, 3.6))
            .and(spark(230.0, 6.0, 34.0, 3.2))
            .and(spark(-4.0, 6.0, 36.0, 3.6))
            .and(spark(-28.0, 6.0, 34.0, 3.0))
            .and(oval(43.0, 48.0, 15.0, 5.0))
            .lit(EMBER),
        // The hammer.
        swung(stroke(&[(50.0, 25.0, 3.6), (94.0, 22.4, 4.2)])).domed(4.0, WOOD),
        swung(plate(&[
            (36.0, 10.0), (56.0, 10.0), (57.0, 16.0), (54.0, 22.0), (54.0, 30.0), (59.0, 36.0),
            (59.0, 44.0), (33.0, 44.0), (33.0, 36.0), (38.0, 30.0), (38.0, 22.0), (35.0, 16.0),
        ]))
        .domed(5.0, STEEL),
        swung(stroke(&[(37.0, 22.0, 1.0), (55.0, 22.0, 1.0)])
            .and(stroke(&[(37.0, 31.0, 1.0), (55.0, 31.0, 1.0)])))
        .cut(),
    ]
}

/// One stroke, brought down out of a sweep of light through an iron helm.
pub fn master_stroke() -> Vec<Piece> {
    let lay = |s: Shape| s.turned(214.0, 50.0, 50.0).moved(6.0, -4.0);
    let mut pieces = vec![
        arc(34.0, 58.0, 50.0, (-104.0, 0.4), 5.4, (6.0, 0.4)).lit(EMBER),
        soft(&[
            (32.0, 43.0), (50.0, 48.0), (60.0, 62.0), (61.0, 80.0), (57.0, 95.0), (34.0, 97.0),
            (12.0, 95.0), (7.0, 80.0), (8.0, 62.0), (16.0, 48.0),
        ])
        .domed(12.0, IRON),
        stroke(&[(6.0, 71.0, 3.2), (32.0, 75.0, 4.0), (62.0, 71.0, 3.2)]).domed(3.4, BRASS),
        plate(&[(12.0, 79.0), (29.0, 82.0), (29.0, 87.0), (13.0, 85.0)])
            .and(plate(&[(38.0, 82.0), (55.0, 79.0), (54.0, 85.0), (38.0, 87.0)]))
            .hole(),
        stroke(&[(33.5, 73.0, 3.0), (33.5, 95.0, 3.4)]).domed(3.2, BRASS),
        disc(13.0, 71.5, 1.8).and(disc(55.0, 71.5, 1.8)).domed(1.8, IRON),
        // Split down from the crown.
        plate(&[
            (44.0, 42.0), (56.0, 50.0), (42.0, 66.0), (36.0, 80.0), (30.0, 76.0), (31.0, 60.0),
        ])
        .hole(),
        lay(blade(8.0, 70.0, 7.4)).ridged(STEEL).shaded(1.15),
        jag(&[(28.0, 60.0, 2.0), (22.0, 64.0, 1.4), (24.0, 70.0, 0.4)]).cut(),
    ];
    pieces.extend(hilt(70.0, lay));
    pieces
}

/// One blade, and the round that never stops, coming back on itself.
pub fn second_nature() -> Vec<Piece> {
    let half_round = |from: f32| {
        arc(50.0, 50.0, 36.0, (from, 0.3), 5.0, (from + 158.0, 9.0))
    };
    let mut pieces = vec![
        half_round(100.0).ridged(BRASS).shaded(1.1),
        half_round(280.0).ridged(BRASS).shaded(0.8),
    ];
    pieces.push(blade(2.0, 68.0, 7.0).ridged(STEEL));
    pieces.extend(hilt(68.0, |s| s));
    pieces
}

/// A sword with a serpent wound tight up it: one weapon, and nothing else
/// let near.
pub fn weapon_specialization() -> Vec<Piece> {
    const SCALE: [u8; 3] = [62, 64, 34];
    let lay = |s: Shape| s.turned(180.0, 50.0, 51.5);
    let coil = |knots: &[(f32, f32, f32)]| stroke(knots).domed(5.6, HIDE).dyed(SCALE);
    let mut pieces = vec![
        // What of it goes behind.
        coil(&[(30.0, 48.0, 5.6), (50.0, 41.0, 5.4), (70.0, 34.0, 5.6)]).shaded(0.45),
        coil(&[(32.0, 70.0, 5.0), (50.0, 64.0, 5.0), (69.0, 57.0, 5.4)]).shaded(0.45),
        lay(blade(3.0, 72.0, 7.4)).ridged(STEEL),
    ];
    pieces.extend(hilt(72.0, lay));
    pieces.extend([
        coil(&[(36.0, 91.0, 0.4), (54.0, 86.0, 3.2), (43.0, 78.0, 4.4), (30.0, 74.0, 4.8),
            (32.0, 68.0, 4.8)]),
        coil(&[(68.0, 57.0, 5.4), (74.0, 61.0, 5.6), (66.0, 67.0, 5.0), (48.0, 60.0, 4.8),
            (32.0, 54.0, 5.0), (27.0, 49.0, 5.6), (32.0, 47.0, 5.4)]),
        // The neck comes over the guard, and the head out to one side.
        coil(&[(68.0, 34.0, 5.6), (76.0, 38.0, 6.0), (68.0, 44.0, 5.6), (50.0, 38.0, 5.4),
            (33.0, 34.0, 5.6), (20.0, 24.0, 5.8), (22.0, 13.0, 5.4)]),
        mixed(&[
            (16.0, 6.0, false), (26.0, 3.0, false), (36.0, 9.0, false), (47.0, 11.0, true),
            (38.0, 16.0, false), (46.0, 21.0, true), (32.0, 23.0, false), (19.0, 20.0, false),
        ])
        .domed(5.0, HIDE)
        .dyed(SCALE)
        .shaded(1.25),
        plate(&[(46.0, 13.0), (30.0, 15.0), (44.0, 19.0)]).hole(),
        oval(29.0, 9.5, 2.6, 1.8).turned(20.0, 29.0, 9.5).lit(VENOM),
    ]);
    pieces
}

/// A plain leather jerkin, laced to the neck and belted.
pub fn well_disciplined() -> Vec<Piece> {
    let lace = |y: f32| {
        stroke(&[(43.0, y, 1.5), (57.0, y + 7.0, 1.5)])
            .and(stroke(&[(57.0, y, 1.5), (43.0, y + 7.0, 1.5)]))
    };
    vec![
        // The back of the collar.
        oval(50.0, 14.0, 15.0, 7.0).flat(1.0, LEATHER).shaded(0.35),
        mixed(&[
            (35.0, 9.0, true), (50.0, 25.0, true), (65.0, 9.0, true), (82.0, 15.0, false),
            (80.0, 32.0, false), (79.0, 50.0, false), (77.0, 66.0, false), (86.0, 94.0, true),
            (58.0, 97.0, false), (50.0, 90.0, true), (42.0, 97.0, false), (14.0, 94.0, true),
            (23.0, 66.0, false), (21.0, 50.0, false), (20.0, 32.0, false), (18.0, 15.0, false),
        ])
        .domed(8.0, LEATHER)
        .shaded(1.35),
        plate(&[(58.0, 30.0), (80.0, 24.0), (86.0, 94.0), (62.0, 97.0)]).shadow(16.0),
        // Caps over the shoulders.
        soft(&[(34.0, 9.0), (31.0, 22.0), (22.0, 36.0), (8.0, 39.0), (6.0, 27.0), (17.0, 12.0)])
            .mirrored()
            .domed(6.0, LEATHER)
            .shaded(1.15),
        stroke(&[(27.0, 31.0, 0.7), (18.0, 35.0, 0.9), (8.0, 36.0, 0.6)]).mirrored().cut(),
        stroke(&[(50.0, 26.0, 2.0), (50.0, 62.0, 1.6)]).hole(),
        lace(28.0).and(lace(39.0)).and(lace(50.0)).domed(1.6, BONE),
        stroke(&[(35.0, 9.0, 2.4), (42.0, 18.0, 2.6), (50.0, 26.0, 2.4)])
            .mirrored()
            .domed(2.4, LEATHER)
            .shaded(1.7),
        stroke(&[(33.0, 28.0, 0.7), (35.0, 60.0, 0.7)]).mirrored().cut(),
        stroke(&[(21.0, 67.0, 4.4), (50.0, 71.0, 4.8), (79.0, 67.0, 4.4)])
            .domed(4.0, LEATHER)
            .shaded(0.7),
        plate(&[(41.0, 62.0), (59.0, 62.0), (59.0, 80.0), (41.0, 80.0)])
            .less(plate(&[(46.0, 67.0), (54.0, 67.0), (54.0, 75.0), (46.0, 75.0)]))
            .domed(2.4, BRASS),
        stroke(&[(50.0, 71.0, 1.6), (60.0, 71.0, 1.6)]).domed(1.6, BRASS),
        stroke(&[(32.0, 78.0, 0.4), (30.0, 94.0, 1.2)]).mirrored().cut(),
    ]
}

/// The head of a staff, a cold light held in its fork.
pub fn spell_specialization() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(12.0, 50.0, 50.0);
    vec![
        lean(stroke(&[(44.0, 66.0, 5.0), (31.0, 47.0, 5.4), (36.0, 26.0, 4.4), (52.0, 14.0, 0.5)]))
            .domed(5.0, WOOD)
            .shaded(0.5),
        lean(plate(&[(50.0, 12.0), (66.0, 24.0), (67.0, 42.0), (52.0, 56.0), (36.0, 44.0),
            (35.0, 26.0)]))
        .lit(FROST),
        lean(plate(&[(50.0, 12.0), (54.0, 30.0), (52.0, 56.0), (36.0, 44.0), (35.0, 26.0)]))
            .flat(2.0, ICE)
            .shaded(1.0),
        lean(plate(&[(50.0, 12.0), (66.0, 24.0), (67.0, 42.0), (52.0, 56.0), (54.0, 30.0)]))
            .flat(2.0, ICE)
            .shaded(0.5),
        lean(jag(&[(46.0, 22.0, 0.6), (45.0, 34.0, 3.6), (48.0, 47.0, 0.6)])).lit(FROST),
        // The fork grew round it.
        lean(stroke(&[(50.0, 90.0, 6.0), (49.0, 78.0, 6.4), (36.0, 63.0, 6.4), (20.0, 47.0, 6.0),
            (17.0, 28.0, 4.6), (28.0, 8.0, 0.5)]))
        .domed(5.6, WOOD),
        lean(stroke(&[(51.0, 82.0, 6.0), (64.0, 66.0, 6.4), (81.0, 52.0, 6.0), (85.0, 34.0, 4.8),
            (75.0, 12.0, 0.5)]))
        .domed(5.6, WOOD)
        .shaded(0.85),
        lean(stroke(&[(20.0, 45.0, 3.4), (30.0, 42.0, 2.6), (39.0, 45.0, 0.5)]))
            .domed(3.0, WOOD),
        lean(stroke(&[(80.0, 48.0, 3.4), (70.0, 48.0, 2.6), (60.0, 52.0, 0.5)]))
            .domed(3.0, WOOD)
            .shaded(0.8),
        lean(stroke(&[(42.0, 82.0, 3.0), (50.0, 84.0, 3.2), (59.0, 82.0, 3.0)]))
            .domed(3.0, BRASS),
        lean(stroke(&[(43.0, 90.0, 2.4), (50.0, 91.5, 2.6), (57.0, 90.0, 2.4)]))
            .domed(2.4, BRASS)
            .shaded(0.9),
    ]
}

/// A pair of dividers, stepped out to the inch along a rule.
pub fn measured_blow() -> Vec<Piece> {
    let tick = |x: f32, long: f32| stroke(&[(x, 77.0, 1.1), (x, 77.0 + long, 1.1)]);
    vec![
        plate(&[(3.0, 76.0), (97.0, 76.0), (97.0, 95.0), (3.0, 95.0)]).domed(2.6, WOOD),
        [(10.0, 6.0), (20.0, 9.0), (30.0, 6.0), (40.0, 9.0), (50.0, 6.0), (60.0, 9.0), (70.0, 6.0),
            (80.0, 9.0), (90.0, 6.0)]
        .into_iter()
        .map(|(x, long)| tick(x, long))
        .reduce(Shape::and)
        .expect("there are marks")
        .cut(),
        // The arc that keeps them open.
        arc(50.0, 12.0, 38.0, (52.0, 2.2), 2.2, (128.0, 2.2)).domed(2.2, STEEL).shaded(0.7),
        plate(&[(52.0, 12.0), (60.0, 18.0), (79.0, 56.0), (71.0, 58.0), (48.0, 22.0)])
            .ridged(BRASS)
            .shaded(0.7),
        plate(&[(72.0, 56.0), (79.0, 54.0), (81.0, 82.0)]).ridged(STEEL),
        plate(&[(48.0, 12.0), (40.0, 18.0), (21.0, 56.0), (29.0, 58.0), (52.0, 22.0)])
            .ridged(BRASS)
            .shaded(1.2),
        plate(&[(28.0, 56.0), (21.0, 54.0), (19.0, 82.0)]).ridged(STEEL),
        stroke(&[(19.0, 53.0, 2.4), (31.0, 58.0, 2.4)]).domed(2.4, BRASS),
        stroke(&[(81.0, 53.0, 2.4), (69.0, 58.0, 2.4)]).domed(2.4, BRASS),
        stroke(&[(50.0, 7.0, 3.0), (50.0, 12.0, 3.6)]).domed(3.0, STEEL),
        disc(50.0, 18.0, 11.0).domed(4.0, BRASS),
        disc(50.0, 18.0, 4.6).domed(3.0, STEEL),
        stroke(&[(47.0, 16.0, 0.8), (53.0, 20.0, 0.8)]).cut(),
    ]
}

/// A pawn of old bone, sent out two squares.
pub fn opening_move() -> Vec<Piece> {
    // Three ranks of the board, going away.
    let square = |a: f32, b: f32, near: f32, far: f32| {
        let at = |t: f32, y: f32| (50.0 + (t - 0.5) * (28.0 + (y - 56.0) * 0.72), y);
        plate(&[at(a, near), at(b, near), at(b, far), at(a, far)])
    };
    vec![
        square(-0.35, 1.35, 97.0, 55.0).flat(1.6, WOOD).shaded(0.5),
        square(-0.25, 0.25, 94.0, 80.0)
            .and(square(0.75, 1.25, 94.0, 80.0))
            .and(square(0.25, 0.75, 80.0, 69.0))
            .and(square(-0.25, 0.25, 69.0, 60.0))
            .and(square(0.75, 1.25, 69.0, 60.0))
            .flat(0.8, BONE)
            .shaded(0.55),
        soft(&[(40.0, 74.0), (70.0, 76.0), (96.0, 84.0), (80.0, 92.0), (50.0, 90.0)]).shadow(9.0),
        mixed(&[
            (28.0, 88.0, true), (31.0, 79.0, false), (69.0, 79.0, false), (72.0, 88.0, true),
            (62.0, 93.0, false), (38.0, 93.0, false),
        ])
        .domed(4.0, BONE)
        .shaded(0.85),
        mixed(&[
            (43.0, 38.0, true), (57.0, 38.0, true), (58.0, 54.0, false), (62.0, 68.0, false),
            (68.0, 80.0, true), (50.0, 84.0, false), (32.0, 80.0, true), (38.0, 68.0, false),
            (42.0, 54.0, false),
        ])
        .domed(9.0, BONE),
        oval(50.0, 41.0, 17.0, 5.0).domed(3.6, BONE).shaded(1.1),
        stroke(&[(33.0, 78.0, 1.0), (50.0, 82.0, 1.0), (67.0, 78.0, 1.0)]).cut(),
        disc(50.0, 21.0, 16.5).domed(15.0, BONE),
        soft(&[(58.0, 8.0), (72.0, 20.0), (60.0, 38.0), (64.0, 74.0), (54.0, 80.0), (54.0, 30.0)])
            .shadow(9.0),
        jag(&[(42.0, 4.0, 1.6), (45.0, 12.0, 1.2), (40.0, 18.0, 1.0), (43.0, 26.0, 0.2)]).cut(),
    ]
}

/// An arm flayed to the muscle, as the anatomists draw it, with the sword
/// still in its fist.
pub fn muscle_memory() -> Vec<Piece> {
    let flesh = |s: Shape| s.domed(6.0, BLOOD).dyed([66, 24, 19]);
    let muscle = |knots: &[(f32, f32, f32)], shade: f32| {
        stroke(knots).domed(5.0, LEATHER).dyed([104, 40, 28]).shaded(shade)
    };
    // The grip runs across the forearm.
    let along = |s: Shape| s.turned(-36.0, 50.0, 72.0).moved(30.0, -31.0);
    let mut pieces = vec![
        // The bone it was parted at.
        stroke(&[(17.0, 12.0, 4.6), (22.0, 30.0, 4.6)]).domed(4.0, BONE),
        disc(13.0, 12.0, 5.6).and(disc(22.0, 10.0, 5.0)).domed(4.6, BONE),
        flesh(stroke(&[(22.0, 26.0, 9.0), (25.0, 50.0, 13.0), (27.0, 78.0, 9.0)])),
        muscle(&[(15.0, 22.0, 0.6), (13.0, 48.0, 7.0), (20.0, 80.0, 1.0)], 0.9),
        flesh(stroke(&[(26.0, 82.0, 10.0), (48.0, 75.0, 12.0), (74.0, 48.0, 7.0)])),
        muscle(&[(26.0, 90.0, 1.0), (50.0, 83.0, 6.6), (77.0, 53.0, 1.0)], 0.7),
        muscle(&[(26.0, 84.0, 2.0), (48.0, 74.0, 6.6), (74.0, 48.0, 1.2)], 1.0),
        muscle(&[(34.0, 72.0, 1.0), (50.0, 62.0, 6.4), (70.0, 43.0, 1.0)], 1.25),
        muscle(&[(26.0, 20.0, 0.8), (33.0, 44.0, 8.6), (37.0, 72.0, 1.0)], 1.2),
        disc(21.0, 85.0, 5.6).domed(5.0, BONE).shaded(0.9),
        // Where muscle runs out to sinew.
        stroke(&[(62.0, 53.0, 1.0), (72.0, 42.0, 2.0)])
            .and(stroke(&[(66.0, 60.0, 1.0), (77.0, 49.0, 2.0)]))
            .and(stroke(&[(36.0, 64.0, 0.6), (38.0, 73.0, 2.0)]))
            .domed(2.0, BONE),
        along(blade(22.0, 65.0, 6.6)).ridged(STEEL).shaded(1.1),
        along(stroke(&[(50.0, 66.0, 3.8), (50.0, 92.0, 3.8)])).domed(3.6, LEATHER),
        along(stroke(&[(38.0, 63.0, 3.0), (50.0, 64.0, 3.6), (62.0, 63.0, 3.0)]))
            .domed(3.0, BRASS),
        along(disc(50.0, 94.0, 5.0)).domed(4.6, BRASS),
    ];
    for (i, y) in [71.0, 76.8, 82.6, 88.0].into_iter().enumerate() {
        let shade = 1.2 - 0.12 * i as f32;
        pieces.extend([
            along(stroke(&[(42.0, y, 3.6), (57.0, y, 3.8)]))
                .domed(3.4, LEATHER)
                .dyed([104, 40, 28])
                .shaded(shade),
            along(disc(57.0, y, 2.6)).domed(2.6, BONE).shaded(shade),
        ]);
    }
    pieces
}

/// A steel shield with not a scratch on it.
pub fn unbroken() -> Vec<Piece> {
    let face = |inset: f32| {
        mixed(&[
            (12.0 + inset, 10.0 + inset, true), (31.0, 13.0 + inset, false),
            (50.0, 5.0 + inset, true), (69.0, 13.0 + inset, false),
            (88.0 - inset, 10.0 + inset, true), (89.0 - inset, 42.0, false),
            (76.0 - inset * 0.8, 74.0 - inset * 0.4, false), (50.0, 97.0 - inset * 1.4, true),
            (24.0 + inset * 0.8, 74.0 - inset * 0.4, false), (11.0 + inset, 42.0, false),
        ])
    };
    let half = |x: f32| plate(&[(50.0, 0.0), (x, 0.0), (x, 100.0), (50.0, 100.0)]);
    vec![
        face(0.0).domed(5.0, BRASS),
        face(8.0).flat(1.0, DARK),
        face(8.6).within(half(0.0)).flat(1.6, STEEL).shaded(1.15),
        face(8.6).within(half(100.0)).flat(1.6, STEEL).shaded(0.5),
        stroke(&[(50.0, 9.0, 3.4), (50.0, 90.0, 2.6)]).domed(3.0, BRASS),
        stroke(&[(16.0, 40.0, 3.0), (50.0, 42.0, 3.6), (84.0, 40.0, 3.0)]).domed(3.0, BRASS),
        disc(50.0, 42.0, 13.0).domed(4.0, BRASS).shaded(1.1),
        disc(50.0, 42.0, 9.0).domed(9.0, STEEL).shaded(1.25),
        disc(18.0, 17.0, 2.4)
            .and(disc(15.6, 58.0, 2.0))
            .mirrored()
            .and(disc(50.0, 89.0, 2.2))
            .domed(2.2, STEEL),
    ]
}

/// A sword's stroke, and after it the ghost of the same.
pub fn echoing_stroke() -> Vec<Piece> {
    let lay = |s: Shape| s.turned(33.0, 50.0, 92.0).moved(-8.0, 0.0);
    let ghost = |s: Shape| s.turned(-16.0, 50.0, 92.0).moved(-8.0, 0.0);
    let mut pieces = vec![
        ghost(blade(8.0, 68.0, 7.0)).lit(EMBER).shaded(0.6),
        ghost(stroke(&[(35.0, 67.0, 3.0), (50.0, 70.0, 4.0), (65.0, 67.0, 3.0)]))
            .and(ghost(stroke(&[(50.0, 72.0, 3.6), (50.0, 90.0, 3.6)])))
            .lit(EMBER)
            .shaded(0.45),
        // The way it came down.
        arc(42.0, 92.0, 76.0, (-98.0, 0.3), 2.2, (-64.0, 3.6)).lit(EMBER),
        lay(blade(1.0, 68.0, 8.4)).ridged(STEEL).shaded(1.1),
    ];
    pieces.extend(hilt(68.0, lay));
    pieces
}

/// One blade driven into the flags, and the blow of it going out all round.
pub fn wide_lesson() -> Vec<Piece> {
    let lay = |s: Shape| s.turned(180.0, 50.0, 50.0).moved(0.0, 1.0);
    let slab = |points: &[(f32, f32)]| plate(points).flat(2.0, STONE);
    let mut pieces = vec![
        soft(&[
            (4.0, 76.0), (18.0, 60.0), (50.0, 55.0), (82.0, 60.0), (96.0, 76.0), (82.0, 92.0),
            (50.0, 97.0), (18.0, 92.0),
        ])
        .flat(2.0, STONE)
        .shaded(0.35),
        hoop(50.0, 76.0, 36.0, 15.0, 9.0).lit(EMBER),
        slab(&[(18.0, 62.0), (8.0, 48.0), (22.0, 44.0), (32.0, 58.0)]).shaded(0.75),
        slab(&[(82.0, 62.0), (93.0, 50.0), (80.0, 43.0), (68.0, 58.0)]).shaded(0.6),
        lay(blade(12.0, 70.0, 7.4)).ridged(STEEL),
        jag(&[(50.0, 80.0, 3.0), (36.0, 78.0, 1.6), (26.0, 84.0, 0.4)])
            .and(jag(&[(50.0, 80.0, 3.0), (64.0, 78.0, 1.6), (75.0, 83.0, 0.4)]))
            .and(jag(&[(50.0, 80.0, 3.0), (48.0, 88.0, 1.8), (54.0, 97.0, 0.4)]))
            .hole(),
        slab(&[(3.0, 88.0), (2.0, 70.0), (15.0, 66.0), (20.0, 84.0)]).shaded(1.1),
        slab(&[(97.0, 88.0), (97.0, 70.0), (86.0, 66.0), (80.0, 84.0)]).shaded(0.7),
        slab(&[(24.0, 97.0), (18.0, 83.0), (36.0, 82.0), (42.0, 96.0)]).shaded(1.2),
        slab(&[(76.0, 97.0), (82.0, 83.0), (66.0, 82.0), (59.0, 96.0)]).shaded(0.9),
    ];
    pieces.extend(hilt(70.0, lay));
    pieces
}

/// A trimmed ribbon with neither end nor beginning, turning over as it goes
/// round and crossing itself.
pub fn flow_state() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-20.0, 50.0, 50.0);
    // Edge on at the two ends, and `more` broader than the cloth.
    let strand = |up: f32, more: f32| {
        let y = |off: f32| 50.0 + off * up;
        lean(stroke(&[
            (7.0, 50.0, 2.6 + more), (15.0, y(-20.0), 6.0 + more), (32.0, y(-18.0), 10.0 + more),
            (50.0, 50.0, 11.0 + more), (68.0, y(18.0), 10.0 + more), (85.0, y(20.0), 6.0 + more),
            (93.0, 50.0, 2.6 + more),
        ]))
    };
    let fold = |up: f32, off: f32| {
        let y = |at: f32| 50.0 + at * up;
        lean(stroke(&[
            (22.0, y(-23.0) + off, 0.3), (34.0, y(-16.0) + off, 1.0), (50.0, 50.0 + off, 1.4),
            (66.0, y(16.0) + off, 1.0), (78.0, y(23.0) + off, 0.3),
        ]))
    };
    vec![
        strand(1.0, 0.0).domed(2.0, BRASS).shaded(0.6),
        strand(1.0, -3.0).domed(7.0, CLOTH).shaded(0.42).inlaid(),
        fold(1.0, 0.0).cut(),
        strand(-1.0, 0.0).domed(2.0, BRASS),
        strand(-1.0, -3.0).domed(7.0, CLOTH).shaded(0.85).inlaid(),
        fold(-1.0, -3.0).and(fold(-1.0, 4.0)).cut(),
    ]
}

/// The guild's seal in blood-red wax, a skull pressed in it: work passed,
/// and a death signed for.
pub fn perfected() -> Vec<Piece> {
    let wax = |s: Shape, bevel: f32| s.domed(bevel, SKIN).dyed([88, 20, 15]);
    vec![
        plate(&[(30.0, 60.0), (48.0, 66.0), (38.0, 97.0), (30.0, 88.0), (18.0, 93.0)])
            .domed(2.4, PAPER)
            .shaded(0.9),
        plate(&[(70.0, 60.0), (52.0, 66.0), (62.0, 97.0), (70.0, 88.0), (82.0, 93.0)])
            .domed(2.4, PAPER)
            .shaded(0.6),
        wax(
            soft(&[
                (50.0, 3.0), (66.0, 8.0), (80.0, 14.0), (86.0, 30.0), (92.0, 46.0), (81.0, 60.0),
                (74.0, 74.0), (54.0, 77.0), (34.0, 78.0), (20.0, 65.0), (8.0, 52.0), (13.0, 32.0),
                (18.0, 13.0), (34.0, 9.0),
            ]),
            8.0,
        ),
        disc(50.0, 41.0, 30.0).cut(),
        wax(disc(50.0, 41.0, 28.5), 2.0).shaded(0.5),
        wax(
            soft(&[
                (50.0, 17.0), (63.0, 21.0), (69.0, 34.0), (65.0, 48.0), (59.0, 53.0), (58.0, 63.0),
                (50.0, 65.0), (42.0, 63.0), (41.0, 53.0), (35.0, 48.0), (31.0, 34.0), (37.0, 21.0),
            ]),
            9.0,
        )
        .shaded(1.35),
        soft(&[(36.0, 38.0), (43.0, 36.0), (47.5, 42.0), (44.0, 48.0), (37.0, 46.0)])
            .mirrored()
            .hole(),
        plate(&[(50.0, 46.0), (54.0, 54.0), (46.0, 54.0)]).hole(),
        stroke(&[(46.5, 57.0, 0.7), (46.5, 65.0, 0.9)])
            .mirrored()
            .and(stroke(&[(50.0, 57.0, 0.7), (50.0, 65.0, 0.9)]))
            .cut(),
        jag(&[(12.0, 28.0, 1.6), (21.0, 32.0, 1.2), (22.0, 40.0, 0.3)]).cut(),
    ]
}
