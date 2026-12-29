//! The Ranger's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// What feathers are dyed: undyed grey goose, madder and moss.
const GOOSE: [u8; 3] = [122, 114, 98];
const MADDER: [u8; 3] = [92, 24, 18];
const MOSS: [u8; 3] = [54, 71, 37];

/// The way from one point to another, in degrees.
fn way(from: (f32, f32), to: (f32, f32)) -> f32 {
    (to.1 - from.1).atan2(to.0 - from.0).to_degrees()
}

/// A stave of an arrow, `half` its width.
fn shaft(from: (f32, f32), to: (f32, f32), half: f32) -> Piece {
    stroke(&[(from.0, from.1, half), (to.0, to.1, half)]).domed(half, WOOD).shaded(1.25)
}

/// A broad head with its tip at `at`, flying `degrees`.
fn head(at: (f32, f32), degrees: f32, fat: f32) -> Shape {
    let p = |x: f32, y: f32| (x * fat, y * fat);
    put(
        plate(&[p(0.0, 0.0), p(-23.0, -10.0), p(-17.5, 0.0), p(-23.0, 10.0)]),
        degrees,
        at,
    )
}

/// The feathers of an arrow that flies `degrees`, its nock at `at`.
fn flights(at: (f32, f32), degrees: f32, fat: f32, dye: [u8; 3]) -> Vec<Piece> {
    let p = |x: f32, y: f32| (x * fat, y * fat);
    let vane = |s: f32| {
        plate(&[
            p(27.0, s * 1.4), p(18.0, s * 8.6), p(-2.0, s * 9.4), p(3.0, s * 1.4),
        ])
    };
    let nick = |x: f32, s: f32| {
        stroke(&[
            (x * fat, s * 2.6 * fat, 0.3), ((x - 5.0) * fat, s * 9.5 * fat, 0.9),
        ])
    };
    vec![
        put(vane(-1.0).and(vane(1.0)), degrees, at).domed(3.0 * fat, CLOTH).dyed(dye),
        put(
            nick(18.0, 1.0).and(nick(10.0, -1.0)).and(nick(11.0, 1.0)).and(nick(19.0, -1.0)),
            degrees,
            at,
        )
        .cut(),
        put(
            stroke(&[(-2.0 * fat, 0.0, 1.9 * fat), (29.0 * fat, 0.0, 1.9 * fat)]),
            degrees,
            at,
        )
            .domed(1.9 * fat, WOOD)
            .shaded(1.25),
    ]
}

/// A whole arrow, `fat` times as heavy as a plain one.
fn arrow(nock: (f32, f32), tip: (f32, f32), fat: f32, dye: [u8; 3]) -> Vec<Piece> {
    let turn = way(nock, tip);
    let back = turn.to_radians();
    let neck = (tip.0 - 16.0 * fat * back.cos(), tip.1 - 16.0 * fat * back.sin());
    let mut pieces = vec![shaft(nock, neck, 2.2 * fat)];
    pieces.extend(flights(nock, turn, fat, dye));
    pieces.push(head(tip, turn, fat).ridged(STEEL));
    pieces
}

/// A bow of dark horn backed with bone, drawn to the full, forged brass at
/// its nocks, and a steel headed arrow on the string.
pub fn emblem() -> Vec<Piece> {
    // Drawn shooting straight up, and leant over to the right.
    let lean = |s: Shape| s.turned(45.0, 50.0, 50.0);
    let both = |s: Shape| lean(s.mirrored());
    let cord = [150, 146, 134];
    let bar = |x: f32, y: f32, turn: f32, half: f32, thick: f32| {
        both(put(
            plate(&[(-thick, -half), (thick, -half), (thick, half), (-thick, half)]),
            turn,
            (x, y),
        ))
    };
    // A turn round the arrow's shaft.
    let turn = |y: f32, half: f32, thick: f32| {
        lean(plate(&[
            (50.0 - half, y - thick), (50.0 + half, y - thick), (50.0 + half, y + thick),
            (50.0 - half, y + thick),
        ]))
    };
    let mut pieces = vec![
        // The string, and the thread it is served with where the arrow sits.
        both(stroke(&[(98.0, 66.0, 1.1), (50.0, 102.0, 1.1)]))
            .domed(1.1, CLOTH)
            .dyed(cord)
            .shaded(1.2),
        both(stroke(&[(62.0, 93.1, 1.9), (50.0, 102.0, 1.9)])).domed(1.9, CLOTH).dyed(MADDER),
        // The limbs: dark horn, and the bone that backs it.
        both(mixed(&[
            (48.0, 18.0, true), (66.0, 17.4, false), (82.0, 25.0, false), (93.0, 38.0, false),
            (99.0, 53.0, true), (88.6, 58.0, true), (81.0, 47.5, false), (72.0, 41.0, false),
            (62.0, 37.6, false), (48.0, 38.0, true),
        ]))
        .domed(4.0, HIDE)
        .dyed([70, 48, 32]),
        both(mixed(&[
            (48.0, 16.0, true), (66.0, 15.4, false), (83.0, 23.0, false), (94.0, 37.0, false),
            (100.0, 52.0, true), (93.0, 55.5, true), (86.0, 42.5, false), (76.0, 32.5, false),
            (64.0, 27.5, false), (48.0, 27.5, true),
        ]))
        .ridged(BONE),
        bar(83.8, 36.6, 38.0, 10.8, 2.3).domed(1.4, BRASS),
        bar(65.6, 26.6, 8.0, 12.4, 2.5).domed(1.4, BRASS),
        // The nocks, forged and hooked, and the loops of the string on them.
        both(plate(&[
            (86.4, 54.0), (99.4, 47.0), (102.4, 56.4), (112.5, 53.0), (108.0, 62.5), (99.5, 67.5),
            (91.6, 63.0),
        ]))
        .ridged(BRASS)
        .shaded(1.1),
        both(stroke(&[(97.6, 67.0, 1.2), (101.0, 61.6, 1.3), (101.6, 55.0, 1.0)]))
            .domed(1.2, CLOTH)
            .dyed(cord)
            .shaded(1.2),
        // The grip.
        both(plate(&[(50.0, 14.6), (63.6, 15.4), (63.6, 38.4), (50.0, 40.0)]))
            .domed(4.0, LEATHER)
            .shaded(0.9),
        both(
            stroke(&[(55.4, 12.0, 0.7), (56.6, 42.0, 0.7)])
                .and(stroke(&[(59.6, 12.0, 0.7), (60.4, 42.0, 0.7)])),
        )
        .cut(),
        both(plate(&[(50.0, 13.0), (59.0, 27.5), (50.0, 43.0)])).ridged(BRASS),
    ];
    // The arrow.
    pieces.extend(flights((16.2, 83.8), -45.0, 1.6, GOOSE));
    pieces.extend([
        lean(stroke(&[(50.0, 8.0, 3.3), (50.0, 103.0, 3.3)])).domed(3.3, WOOD).shaded(1.25),
        lean(plate(&[
            (45.6, 96.0), (54.4, 96.0), (55.0, 107.0), (52.0, 107.0), (50.0, 101.6), (48.0, 107.0),
            (45.0, 107.0),
        ]))
        .domed(1.6, BONE),
        turn(52.6, 3.7, 1.6).and(turn(47.0, 3.7, 1.0)).domed(1.2, CLOTH).dyed(MADDER).shaded(1.3),
        lean(plate(&[
            (50.0, -18.5), (66.0, 13.0), (54.4, 7.6), (54.4, 11.0), (45.6, 11.0), (45.6, 7.6),
            (34.0, 13.0),
        ]))
        .ridged(STEEL)
        .shaded(1.2),
        turn(12.0, 4.8, 2.0).domed(1.4, BRASS),
    ]);
    pieces
}

/// A straw butt with an arrow in the gold.
pub fn steady_aim() -> Vec<Piece> {
    let ring = |grow: f32| {
        oval(43.0, 53.0, 36.0 * grow, 40.0 * grow)
            .less(oval(43.0, 53.0, 36.0 * grow - 1.6, 40.0 * grow - 1.6))
    };
    let straw = [138, 104, 54];
    let mut pieces = vec![
        stroke(&[(24.0, 74.0, 4.0), (13.0, 95.0, 3.6)])
            .and(stroke(&[(62.0, 74.0, 4.0), (73.0, 95.0, 3.6)]))
            .domed(4.0, WOOD),
        oval(48.0, 55.0, 36.0, 40.0).domed(6.0, HAIR).dyed(straw).shaded(0.45),
        oval(43.0, 53.0, 36.0, 40.0).domed(5.0, HAIR).dyed(straw),
        ring(0.89).cut(),
        // The cord the coils of straw are sewn with.
        stroke(&[(43.0, 10.0, 0.9), (43.0, 21.0, 0.9)]).round(10, 43.0, 53.0).cut(),
        oval(43.0, 53.0, 27.0, 30.0).flat(1.6, CLOTH).dyed(MADDER),
        oval(43.0, 53.0, 18.5, 20.5).flat(1.6, BONE),
        oval(43.0, 53.0, 10.0, 11.0).domed(5.0, BRASS).shaded(1.15),
        stroke(&[(45.0, 55.0, 3.0), (58.0, 60.0, 4.0), (70.0, 63.0, 4.0)]).shadow(7.0),
        disc(43.0, 53.0, 4.6).hole(),
        shaft((43.5, 52.5), (86.0, 14.0), 3.2),
    ];
    pieces.extend(flights((87.0, 13.0), 137.6, 1.35, GOOSE));
    pieces
}

/// A boot with a wing at its heel.
pub fn fleet_foot() -> Vec<Piece> {
    let feather = |knots: [(f32, f32, f32); 4], shade: f32| {
        stroke(&knots).ridged(BONE).shaded(shade)
    };
    vec![
        // The leg, its foot flexed to run.
        soft(&[
            (46.0, 12.0), (74.0, 10.0), (73.0, 34.0), (72.0, 50.0), (82.0, 58.0), (93.0, 66.0),
            (96.0, 78.0), (88.0, 84.0), (64.0, 84.0), (46.0, 85.0), (38.0, 78.0), (42.0, 60.0),
            (47.0, 44.0), (46.0, 28.0),
        ])
        .domed(9.0, LEATHER)
        .shaded(1.25),
        stroke(&[(54.0, 34.0, 0.4), (62.0, 46.0, 1.2), (72.0, 50.0, 0.8)])
            .and(stroke(&[(50.0, 48.0, 0.4), (60.0, 56.0, 1.2), (74.0, 57.0, 0.8)]))
            .and(stroke(&[(78.0, 60.0, 0.5), (76.0, 70.0, 1.1), (82.0, 82.0, 0.5)]))
            .cut(),
        plate(&[
            (37.0, 80.0), (96.0, 80.0), (97.0, 86.0), (92.0, 90.0), (62.0, 89.0), (57.0, 95.0),
            (38.0, 95.0),
        ])
        .domed(3.0, WOOD)
        .shaded(0.6),
        mixed(&[
            (42.0, 8.0, true), (60.0, 5.0, false), (79.0, 7.0, true), (80.0, 24.0, true),
            (62.0, 23.0, false), (42.0, 28.0, true),
        ])
        .domed(5.0, HIDE),
        feather([(44.0, 74.0, 5.0), (30.0, 76.0, 6.4), (18.0, 72.0, 5.0), (8.0, 65.0, 0.4)], 0.62),
        feather([(45.0, 69.0, 5.0), (28.0, 66.0, 7.0), (13.0, 57.0, 5.6), (4.0, 45.0, 0.4)], 0.75),
        feather([(47.0, 63.0, 5.0), (28.0, 52.0, 7.4), (13.0, 38.0, 6.0), (5.0, 22.0, 0.4)], 0.9),
        feather([(51.0, 60.0, 6.0), (34.0, 42.0, 8.0), (20.0, 24.0, 6.4), (15.0, 4.0, 0.4)], 1.0),
        stroke(&[(38.0, 73.0, 4.0), (54.0, 70.0, 4.4), (72.0, 58.0, 3.4)]).domed(3.6, HIDE),
        disc(51.0, 68.0, 8.0).domed(4.0, BRASS),
        disc(51.0, 68.0, 3.0).cut(),
    ]
}

/// An arrow already on its way, the air burning behind it.
pub fn quick_draw() -> Vec<Piece> {
    let mut pieces = vec![
        stroke(&[(5.0, 60.0, 0.2), (26.0, 40.0, 3.0), (56.0, 12.0, 0.2)]).lit(EMBER),
        stroke(&[(40.0, 95.0, 0.2), (62.0, 74.0, 3.0), (90.0, 46.0, 0.2)]).lit(EMBER),
        stroke(&[(3.0, 97.0, 0.2), (14.0, 86.0, 4.4), (30.0, 70.0, 4.4)]).lit(EMBER),
    ];
    pieces.extend(arrow((25.0, 75.0), (96.0, 4.0), 1.75, MADDER));
    pieces
}

/// A hunting horn, and the long breath going out of it.
pub fn long_wind() -> Vec<Piece> {
    vec![
        stroke(&[
            (13.0, 34.0, 0.3), (16.0, 14.0, 3.6), (36.0, 6.0, 4.4), (60.0, 7.0, 4.0),
            (74.0, 15.0, 3.0), (68.0, 25.0, 2.0), (60.0, 20.0, 0.3),
        ])
        .lit(EMBER),
        stroke(&[
            (30.0, 34.0, 0.3), (33.0, 22.0, 2.8), (45.0, 18.0, 2.8), (53.0, 24.0, 1.8),
            (48.0, 30.0, 0.3),
        ])
        .lit(EMBER),
        // The strap it hangs by.
        stroke(&[(50.0, 78.0, 2.6), (62.0, 48.0, 2.8), (76.0, 40.0, 2.8), (88.0, 50.0, 2.6)])
            .domed(2.6, LEATHER),
        stroke(&[
            (26.0, 42.0, 15.5), (33.0, 62.0, 14.0), (50.0, 77.0, 11.5), (70.0, 76.0, 8.5),
            (84.0, 60.0, 5.8), (89.0, 40.0, 4.0), (89.0, 24.0, 3.0),
        ])
        .domed(11.0, BONE)
        .shaded(0.9),
        stroke(&[(37.0, 77.0, 0.3), (54.0, 82.0, 1.2), (74.0, 76.0, 0.3)])
            .and(stroke(&[(36.0, 54.0, 0.3), (46.0, 68.0, 1.0), (62.0, 73.0, 0.3)]))
            .cut(),
        put(stroke(&[(0.0, -13.0, 3.0), (0.0, 13.0, 3.0)]), 38.0, (49.0, 76.0)).domed(3.0, BRASS),
        put(stroke(&[(0.0, -7.0, 2.6), (0.0, 7.0, 2.6)]), -40.0, (82.0, 63.0)).domed(2.6, BRASS),
        stroke(&[(89.0, 34.0, 4.0), (89.0, 22.0, 3.6), (88.0, 13.0, 5.0)]).domed(3.6, BRASS),
        put(oval(0.0, 0.0, 21.0, 11.0), -14.0, (24.0, 38.0)).domed(4.0, BRASS),
        put(oval(0.0, 0.0, 15.5, 6.4), -14.0, (24.0, 37.0)).hole(),
    ]
}

/// Three arrows loosed together, fanned.
pub fn volley() -> Vec<Piece> {
    let mut pieces = arrow((38.0, 91.0), (7.0, 24.0), 1.35, GOOSE);
    pieces.extend(arrow((62.0, 91.0), (93.0, 24.0), 1.35, GOOSE));
    pieces.extend(arrow((50.0, 78.0), (50.0, 3.0), 1.55, MOSS));
    pieces
}

/// One arrow, clean through a cracked slab of stone and out the other
/// side.
pub fn piercing_shot() -> Vec<Piece> {
    let turn = way((3.0, 62.0), (97.0, 40.0));
    let mut pieces = vec![
        shaft((50.0, 51.0), (80.0, 44.0), 3.6),
        head((97.0, 40.0), turn, 1.55).ridged(STEEL),
        plate(&[
            (51.0, 9.0), (64.0, 14.0), (61.0, 24.0), (65.0, 33.0), (58.0, 41.0), (60.0, 51.0),
            (65.0, 58.0), (63.0, 94.0), (51.0, 96.0),
        ])
        .flat(2.0, STONE)
        .shaded(0.35),
        plate(&[
            (22.0, 13.0), (31.0, 5.0), (43.0, 7.0), (54.0, 9.0), (55.0, 95.0), (17.0, 93.0),
            (19.0, 60.0),
        ])
        .domed(4.0, STONE),
        soft(&[(32.0, 41.0), (44.0, 39.0), (50.0, 50.0), (45.0, 63.0), (33.0, 63.0), (28.0, 52.0)])
            .flat(2.0, STONE)
            .shaded(0.45)
            .inlaid(),
        stroke(&[(41.0, 44.0, 2.4), (36.0, 32.0, 1.8), (41.0, 20.0, 1.4), (37.0, 5.0, 0.8)])
            .and(stroke(&[
                (41.0, 60.0, 2.4), (46.0, 72.0, 1.8), (40.0, 82.0, 1.4), (44.0, 97.0, 0.9),
            ]))
            .and(stroke(&[(31.0, 58.0, 1.6), (25.0, 70.0, 1.1), (17.0, 76.0, 0.6)]))
            .and(stroke(&[(45.0, 46.0, 1.4), (49.0, 34.0, 1.1), (57.0, 28.0, 0.6)]))
            .cut(),
        disc(39.0, 51.5, 7.0).hole(),
        shaft((6.0, 61.0), (41.0, 52.8), 3.6),
        plate(&[(72.0, 62.0), (82.0, 60.0), (86.0, 69.0), (77.0, 74.0)])
            .and(plate(&[(71.0, 16.0), (80.0, 13.0), (83.0, 21.0), (75.0, 25.0)]))
            .and(plate(&[(80.0, 82.0), (88.0, 80.0), (91.0, 88.0), (82.0, 91.0)]))
            .domed(3.0, STONE),
    ];
    pieces.extend(flights((5.0, 61.4), turn, 1.45, MADDER));
    pieces
}

/// A stag's skull and antlers, up on a board: a trophy.
pub fn big_game_hunter() -> Vec<Piece> {
    let tine = |a: (f32, f32, f32), b: (f32, f32, f32), c: (f32, f32, f32)| stroke(&[a, b, c]);
    vec![
        plate(&[
            (22.0, 50.0), (50.0, 44.0), (78.0, 50.0), (76.0, 76.0), (64.0, 90.0), (50.0, 97.0),
            (36.0, 90.0), (24.0, 76.0),
        ])
        .domed(4.0, WOOD)
        .shaded(0.7),
        tine((30.0, 40.0, 4.0), (27.0, 26.0, 3.4), (33.0, 11.0, 0.4))
            .and(tine((14.0, 28.0, 4.0), (6.0, 24.0, 3.0), (3.0, 12.0, 0.4)))
            .and(tine((40.0, 45.0, 3.6), (41.0, 34.0, 3.0), (46.0, 24.0, 0.4)))
            .and(stroke(&[
                (45.0, 50.0, 5.0), (34.0, 44.0, 5.0), (20.0, 36.0, 4.8), (12.0, 22.0, 4.0),
                (19.0, 4.0, 0.5),
            ]))
            .mirrored()
            .domed(4.4, BONE)
            .shaded(0.7),
        soft(&[
            (50.0, 44.0), (62.0, 46.0), (69.0, 55.0), (64.0, 65.0), (59.0, 76.0), (58.0, 89.0),
            (50.0, 93.0), (42.0, 89.0), (41.0, 76.0), (36.0, 65.0), (31.0, 55.0), (38.0, 46.0),
        ])
        .domed(9.0, BONE),
        oval(36.5, 60.0, 4.2, 5.6).turned(-24.0, 36.5, 60.0).mirrored().hole(),
        oval(46.5, 83.0, 2.4, 6.4).turned(8.0, 46.5, 83.0).mirrored().hole(),
        stroke(&[(50.0, 47.0, 0.4), (49.0, 58.0, 1.0), (50.0, 74.0, 0.3)]).cut(),
        oval(42.0, 48.5, 5.0, 3.0)
            .turned(28.0, 42.0, 48.5)
            .mirrored()
            .domed(3.0, BONE)
            .shaded(0.8),
    ]
}

/// An arrowhead, barbed all the way back, and what it brings out with it.
pub fn barbed_arrows() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(28.0, 50.0, 50.0);
    vec![
        lean(stroke(&[(50.0, 60.0, 4.6), (50.0, 101.0, 4.6)])).domed(4.6, WOOD),
        lean(
            plate(&[
                (50.0, -4.0), (60.0, 18.0), (68.0, 32.0), (62.0, 32.0), (72.0, 50.0), (65.0, 50.0),
                (80.0, 78.0), (64.0, 68.0), (55.0, 60.0), (50.0, 66.0),
            ])
            .mirrored(),
        )
        .ridged(STEEL)
        .shaded(0.85),
        lean(stroke(&[(50.0, 20.0, 0.4), (50.0, 38.0, 1.8), (50.0, 56.0, 0.8)])).cut(),
        lean(
            stroke(&[(44.0, 72.0, 2.0), (56.0, 70.0, 2.0)])
                .and(stroke(&[(44.0, 79.0, 2.0), (56.0, 77.0, 2.0)])),
        )
        .domed(2.0, LEATHER),
        // Blood, run down the edge that is lower.
        lean(soft(&[
            (52.0, 2.0), (60.0, 18.0), (68.0, 32.0), (63.0, 34.0), (72.0, 50.0), (66.0, 52.0),
            (80.0, 78.0), (68.0, 70.0), (62.0, 56.0), (58.0, 40.0), (56.0, 24.0),
        ]))
        .domed(4.0, BLOOD)
        .inlaid(),
        mixed(&[(64.0, 73.0, true), (70.0, 84.0, false), (64.5, 91.0, false), (58.5, 84.0, false)])
            .domed(5.0, BLOOD),
        mixed(&[(80.0, 64.0, true), (84.0, 72.0, false), (80.0, 77.0, false), (76.0, 72.0, false)])
            .domed(4.0, BLOOD),
    ]
}

/// A skull, and the arrow that has gone in at its eye and out behind.
pub fn carry_through() -> Vec<Piece> {
    let turn = way((5.0, 83.0), (97.0, 9.0));
    let socket = |x: f32| {
        soft(&[
            (x - 8.0, 57.0), (x + 4.0, 57.0), (x + 8.0, 62.0), (x + 4.0, 71.0), (x - 6.0, 70.0),
        ])
    };
    let mut pieces = vec![
        shaft((50.0, 46.8), (84.0, 19.5), 3.4),
        head((97.0, 9.0), turn, 1.45).ridged(STEEL),
        // The back of the head, broken outward.
        plate(&[(58.4, 31.5), (63.6, 22.8), (67.1, 33.2), (77.5, 41.9), (68.8, 47.1)])
            .flat(1.6, BONE)
            .shaded(0.5),
        soft(&[
            (41.0, 26.3), (56.6, 29.8), (67.1, 41.9), (67.9, 57.6), (62.7, 68.0), (61.0, 76.7),
            (54.9, 82.0), (54.0, 92.4), (41.0, 95.0), (28.8, 91.5), (27.1, 81.1), (19.2, 74.1),
            (16.6, 62.8), (14.0, 50.6), (18.4, 36.7), (27.9, 28.0),
        ])
        .domed(14.0, BONE)
        .shaded(0.9),
        soft(&[(58.4, 47.1), (67.1, 47.1), (65.3, 62.8), (60.1, 73.2), (56.6, 62.8)])
            .shadow(5.0),
        socket(28.5).and(socket(49.0)).hole(),
        plate(&[(38.4, 68.9), (42.7, 79.3), (34.0, 79.3)]).hole(),
        stroke(&[(15.7, 55.9, 2.4), (27.1, 53.2, 4.0), (37.5, 59.3, 3.0)])
            .and(stroke(&[(38.4, 59.3, 3.0), (49.7, 53.2, 4.0), (61.0, 55.9, 2.4)]))
            .domed(4.0, BONE),
        [31.5, 37.5, 43.5, 49.5]
            .into_iter()
            .map(|x| stroke(&[(x, 84.0, 0.5), (x, 96.0, 1.1)]))
            .reduce(Shape::and)
            .expect("there are teeth")
            .cut(),
        stroke(&[(53.1, 28.0, 1.6), (47.9, 35.8, 1.3), (50.5, 41.9, 1.0), (45.3, 48.9, 0.2)])
            .and(stroke(&[(49.7, 39.3, 0.9), (56.6, 44.5, 0.9), (58.4, 50.6, 0.2)]))
            .cut(),
        shaft((8.0, 80.6), (30.0, 63.0), 3.4),
    ];
    pieces.extend(flights((5.0, 83.0), turn, 1.35, MADDER));
    pieces
}

/// An arrow driven down through a boot into the ice.
pub fn pinning_shot() -> Vec<Piece> {
    let shard = |points: &[(f32, f32)], shade: f32| plate(points).ridged(ICE).shaded(shade);
    let mut pieces = vec![
        shard(&[(86.0, 90.0), (76.0, 60.0), (90.0, 42.0), (96.0, 88.0)], 0.8),
        soft(&[
            (55.0, 20.0), (82.0, 22.0), (80.0, 44.0), (82.0, 62.0), (84.0, 80.0), (74.0, 87.0),
            (40.0, 87.0), (12.0, 86.0), (6.0, 77.0), (12.0, 66.0), (30.0, 60.0), (50.0, 54.0),
            (55.0, 40.0),
        ])
        .domed(9.0, LEATHER)
        .shaded(1.1),
        mixed(&[
            (50.0, 17.0, true), (68.0, 15.0, false), (87.0, 19.0, true), (86.0, 34.0, true),
            (68.0, 33.0, false), (51.0, 34.0, true),
        ])
        .domed(5.0, HIDE),
        stroke(&[(56.0, 52.0, 0.6), (68.0, 58.0, 1.3), (80.0, 55.0, 0.5)])
            .and(stroke(&[(18.0, 65.0, 0.5), (22.0, 74.0, 1.2), (18.0, 84.0, 0.5)]))
            .cut(),
        disc(37.0, 65.0, 6.0).hole(),
        shaft((28.0, 8.0), (37.0, 66.0), 3.4),
        soft(&[
            (3.0, 88.0), (20.0, 82.0), (40.0, 85.0), (64.0, 82.0), (84.0, 84.0), (97.0, 90.0),
            (90.0, 96.0), (10.0, 96.0),
        ])
        .domed(5.0, ICE),
        stroke(&[(23.0, 91.0, 0.2), (34.0, 88.0, 1.8), (41.0, 90.0, 1.8), (50.0, 87.0, 0.2)])
            .lit(FROST),
        shard(&[(4.0, 94.0), (8.0, 74.0), (13.0, 64.0), (20.0, 78.0), (22.0, 94.0)], 1.0),
        shard(&[(50.0, 95.0), (54.0, 76.0), (62.0, 66.0), (66.0, 80.0), (68.0, 95.0)], 1.1),
        shard(&[(66.0, 95.0), (72.0, 72.0), (82.0, 58.0), (86.0, 78.0), (86.0, 95.0)], 0.9),
    ];
    pieces.extend(flights((27.6, 8.0), way((28.0, 8.0), (37.0, 66.0)), 1.45, GOOSE));
    pieces
}

/// A wolf's head with a green brand on its brow.
pub fn quarry() -> Vec<Piece> {
    let pelt = [86, 80, 74];
    vec![
        plate(&[(15.0, 44.0), (14.0, 5.0), (42.0, 28.0), (36.0, 46.0)])
            .mirrored()
            .domed(5.0, HAIR)
            .dyed(pelt)
            .shaded(0.8),
        plate(&[(21.0, 36.0), (20.0, 16.0), (34.0, 28.0), (30.0, 40.0)])
            .mirrored()
            .flat(1.6, HIDE)
            .shaded(0.35),
        // The ruff, in points.
        plate(&[
            (50.0, 22.0), (34.0, 24.0), (18.0, 38.0), (10.0, 52.0), (16.0, 52.0), (8.0, 66.0),
            (17.0, 65.0), (13.0, 78.0), (24.0, 75.0), (24.0, 87.0), (34.0, 82.0), (40.0, 92.0),
            (50.0, 88.0),
        ])
        .mirrored()
        .domed(7.0, HAIR)
        .dyed(pelt),
        stroke(&[(20.0, 50.0, 0.3), (27.0, 58.0, 1.4), (30.0, 70.0, 0.3)])
            .and(stroke(&[(17.0, 60.0, 0.3), (23.0, 66.0, 1.2), (28.0, 78.0, 0.3)]))
            .mirrored()
            .cut(),
        // The muzzle, pale, coming forward.
        soft(&[
            (50.0, 48.0), (57.0, 52.0), (62.0, 64.0), (67.0, 76.0), (60.0, 88.0), (50.0, 94.0),
            (40.0, 88.0), (33.0, 76.0), (38.0, 64.0), (43.0, 52.0),
        ])
        .domed(9.0, BONE)
        .shaded(0.62),
        soft(&[(50.0, 72.0), (60.0, 71.0), (57.0, 79.0), (50.0, 83.0), (43.0, 79.0), (40.0, 71.0)])
            .domed(5.0, IRON)
            .shaded(0.4),
        stroke(&[(50.0, 82.0, 1.2), (43.0, 88.0, 1.6), (35.0, 80.0, 0.4)]).mirrored().cut(),
        plate(&[(38.0, 83.0), (43.0, 86.0), (40.0, 95.0)]).mirrored().domed(2.0, BONE),
        plate(&[(25.0, 48.0), (42.0, 57.0), (38.0, 62.0), (30.0, 59.0)]).mirrored().hole(),
        plate(&[(30.0, 53.0), (39.0, 58.0), (35.0, 60.0)]).mirrored().flat(0.6, BRASS).shaded(1.6),
        stroke(&[(20.0, 42.0, 1.6), (33.0, 47.0, 4.4), (45.0, 57.0, 2.0)])
            .mirrored()
            .domed(4.0, HAIR)
            .dyed(pelt)
            .shaded(1.1),
        // The mark.
        stroke(&[(50.0, 9.0, 0.3), (50.0, 28.0, 4.0), (50.0, 55.0, 0.3)])
            .and(arc(50.0, 30.0, 13.0, (-160.0, 0.4), 3.6, (-20.0, 0.4)))
            .and(arc(50.0, 30.0, 13.0, (20.0, 0.4), 3.6, (160.0, 0.4)))
            .lit(VENOM),
    ]
}

/// A quiver, and the five arrows that fill it.
pub fn full_quiver() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-32.0, 50.0, 50.0);
    // Drawn upright, the mouth at the top.
    let mut pieces = vec![];
    for (nock, foot, dye) in [
        ((24.0, 18.0), (42.0, 50.0), GOOSE),
        ((78.0, 14.0), (58.0, 50.0), GOOSE),
        ((37.0, 9.0), (46.0, 50.0), MADDER),
        ((63.0, 9.0), (54.0, 50.0), MADDER),
        ((50.0, 5.0), (50.0, 50.0), GOOSE),
    ] {
        let turn = |p: (f32, f32)| {
            let (s, c) = (-32f32).to_radians().sin_cos();
            let (x, y) = (p.0 - 50.0, p.1 - 50.0);
            (50.0 + x * c - y * s, 50.0 + x * s + y * c)
        };
        let (nock, foot) = (turn(nock), turn(foot));
        pieces.push(shaft(nock, foot, 2.8));
        pieces.extend(flights(nock, way(nock, foot), 1.15, dye));
    }
    pieces.extend([
        lean(mixed(&[
            (31.0, 38.0, true), (69.0, 38.0, true), (67.0, 72.0, false), (62.0, 100.0, false),
            (50.0, 107.0, false), (38.0, 100.0, false), (33.0, 72.0, false),
        ]))
        .domed(12.0, LEATHER)
        .shaded(1.25),
        // The strap, lapped round it and buckled.
        lean(stroke(&[(31.0, 77.0, 4.4), (50.0, 70.0, 4.8), (69.0, 58.0, 4.4)]))
            .domed(3.0, HIDE)
            .shaded(0.7)
            .inlaid(),
        lean(
            plate(&[(43.0, 63.0), (56.0, 57.0), (60.0, 73.0), (47.0, 79.0)])
                .less(plate(&[(48.0, 66.0), (54.0, 63.0), (56.0, 70.0), (50.0, 73.0)])),
        )
        .domed(2.4, BRASS),
        lean(stroke(&[(31.0, 40.0, 5.4), (50.0, 44.0, 5.4), (69.0, 40.0, 5.4)]))
            .domed(4.0, BRASS),
        lean(mixed(&[
            (33.0, 90.0, true), (50.0, 95.0, false), (67.0, 90.0, true), (62.0, 101.0, false),
            (50.0, 108.0, false), (38.0, 101.0, false),
        ]))
        .domed(5.0, BRASS)
        .shaded(0.9),
    ]);
    pieces
}

/// One arrow through three shields, and hotter for each.
pub fn through_and_through() -> Vec<Piece> {
    const OAK: [u8; 3] = [104, 72, 42];
    let (nock, tip) = ((11.0, 12.0), (96.0, 95.0));
    let turn = way(nock, tip);
    let along = |t: f32| (nock.0 + (tip.0 - nock.0) * t, nock.1 + (tip.1 - nock.1) * t);
    let mut pieces = vec![shaft(nock, along(0.35), 3.4)];
    pieces.extend(flights(nock, turn, 1.3, GOOSE));
    for (t, paint, hot) in [(0.29, OAK, 3.4), (0.48, MADDER, 5.6), (0.67, OAK, 7.6)] {
        let round = |rx: f32, ry: f32, off: f32| put(oval(off, 0.0, rx, ry), turn, along(t));
        let board = |y: f32| put(stroke(&[(-14.0, y, 0.8), (14.0, y, 0.8)]), turn, along(t));
        pieces.extend([
            round(11.0, 29.0, -3.4).domed(3.0, IRON).shaded(0.6),
            round(11.0, 29.0, 0.0).domed(3.0, STEEL).shaded(0.75),
            round(8.2, 25.0, 0.6).flat(1.0, WOOD).dyed(paint),
            board(-14.0).and(board(14.0)).within(round(8.2, 25.0, 0.6)).cut(),
            round(hot * 0.9, hot * 1.6, 1.0).lit(EMBER),
            shaft(along(t), along(t + 0.16), 3.4),
        ]);
    }
    pieces.push(head(tip, turn, 1.35).lit(EMBER));
    pieces
}

/// A bow held at full draw, so still that a spider has spun across it.
pub fn stillness() -> Vec<Piece> {
    let thread = |a: (f32, f32), b: (f32, f32)| stroke(&[(a.0, a.1, 0.7), (b.0, b.1, 0.7)]);
    let mut pieces = vec![
        [
            ((57.0, 16.0), (62.0, 47.0)),
            ((57.0, 16.0), (45.0, 47.0)),
            ((57.0, 16.0), (74.0, 34.0)),
            ((49.0, 22.0), (57.0, 27.0)),
            ((57.0, 27.0), (67.0, 22.0)),
            ((43.0, 28.0), (52.0, 36.0)),
            ((52.0, 36.0), (59.0, 35.0)),
            ((59.0, 35.0), (71.0, 28.0)),
        ]
        .into_iter()
        .map(|(a, b)| thread(a, b))
        .reduce(Shape::and)
        .expect("there are threads")
        .domed(0.7, BONE)
        .shaded(0.8),
        stroke(&[(55.0, 7.0, 1.4), (14.0, 50.0, 1.4)])
            .and(stroke(&[(55.0, 93.0, 1.4), (14.0, 50.0, 1.4)]))
            .domed(1.4, BONE),
        stroke(&[
            (48.0, 3.5, 1.6), (55.0, 6.0, 3.0), (66.0, 18.0, 5.0), (76.0, 35.0, 6.0),
            (73.0, 50.0, 5.0), (76.0, 65.0, 6.0), (66.0, 82.0, 5.0), (55.0, 94.0, 3.0),
            (48.0, 96.5, 1.6),
        ])
        .domed(5.0, WOOD)
        .shaded(1.2),
        stroke(&[(74.0, 39.0, 6.4), (73.0, 50.0, 6.0), (74.0, 61.0, 6.4)]).domed(5.0, LEATHER),
        stroke(&[(67.0, 40.0, 1.6), (81.0, 37.0, 1.6)])
            .and(stroke(&[(67.0, 60.0, 1.6), (81.0, 63.0, 1.6)]))
            .domed(1.6, BRASS),
        head((97.0, 50.0), 0.0, 1.4).lit(EMBER),
    ];
    pieces.extend(arrow((14.0, 50.0), (96.0, 50.0), 1.3, MOSS));
    pieces
}

/// An axe come down on nothing, and the arrow sent back for it.
pub fn skirmisher() -> Vec<Piece> {
    let mut pieces = vec![
        stroke(&[(70.0, 4.0, 3.6), (46.0, 32.0, 3.8), (20.0, 62.0, 3.6)]).domed(3.8, WOOD),
        stroke(&[(70.0, 4.0, 4.6), (62.0, 13.0, 4.6)]).domed(3.6, LEATHER),
        mixed(&[
            (34.0, 58.0, true), (22.0, 46.0, true), (10.0, 44.0, false), (3.0, 34.0, true),
            (3.0, 60.0, false), (12.0, 80.0, false), (32.0, 90.0, true), (30.0, 72.0, false),
        ])
        .domed(4.0, IRON)
        .shaded(1.1),
        stroke(&[(3.0, 36.0, 0.4), (4.5, 60.0, 2.6), (13.0, 78.0, 2.8), (31.0, 89.0, 0.4)])
            .domed(2.0, STEEL),
        plate(&[(1.0, 62.0), (10.0, 64.0), (4.0, 70.0)]).cut(),
        disc(24.0, 57.0, 2.4).domed(2.4, BRASS),
    ];
    pieces.extend(arrow((46.0, 91.0), (96.0, 30.0), 1.55, MADDER));
    pieces
}
