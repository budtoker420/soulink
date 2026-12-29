//! The paper doll's drawing, piece over piece from the back: a wayfarer in a
//! blue cloak and tunic, with plain leather gloves, belt and boots. The weight
//! is on the leg to the right, the other turned out; the cloak blows that way
//! too. Its square is 372 units a side, a unit to a pixel of the 1280 x 720
//! design.

use crate::relief::*;

/// The cloak's wool and its lining, the tunic's cloth and the hose under it.
const WOOL: [u8; 3] = [23, 36, 80];
const LINING: [u8; 3] = [20, 26, 48];
const TUNIC: [u8; 3] = [38, 56, 96];
const HOSE: [u8; 3] = [31, 39, 68];
/// Leather, worn dark.
const TAN: [u8; 3] = [43, 30, 23];

/// Cloth, rounded over `bevel` units of its edge.
fn cloth(shape: Shape, bevel: f32, dye: [u8; 3]) -> Piece {
    shape.domed(bevel, SKIN).dyed(dye)
}

/// Strokes, each through its knots.
type Runs<'a> = &'a [&'a [(f32, f32, f32)]];

fn strokes(runs: Runs) -> Shape {
    runs.iter().map(|knots| stroke(knots)).reduce(Shape::and).expect("there are strokes")
}

/// The folds in a garment of `dye`: the hollows, deepening into the cloth,
/// and over those the sides turned to the fire, facets that keep to its hem.
fn folds(garment: impl Fn() -> Shape, dye: [u8; 3], hollow: Runs, lit: Runs) -> [Piece; 2] {
    [
        strokes(hollow).within(garment()).shadow(8.0),
        strokes(lit).within(garment()).flat(0.2, SKIN).dyed(dye).shaded(1.2),
    ]
}

fn leather(shape: Shape, bevel: f32) -> Piece {
    shape.domed(bevel, LEATHER).dyed(TAN)
}

fn brass(shape: Shape, bevel: f32) -> Piece {
    shape.flat(bevel, BRASS).shaded(0.38)
}

fn cloak() -> Vec<Piece> {
    let outer = || {
        mixed(&[
            (190.0, 81.0, false), (246.0, 83.0, false), (260.0, 133.0, false),
            (286.0, 193.6, false), (310.0, 217.0, false), (338.0, 227.6, false),
            (366.0, 221.2, true), (364.0, 242.5, false), (352.0, 259.6, false),
            (337.0, 265.9, false),
            (330.0, 287.2, false), (316.0, 304.0, false), (298.0, 306.0, false),
            (286.0, 324.0, false),
            (268.0, 336.0, false), (252.0, 330.0, false), (238.0, 320.0, false),
            (222.0, 328.0, false),
            (204.0, 318.0, false), (192.0, 300.0, false), (172.0, 285.1, true),
            (170.0, 193.6, false),
        ])
    };
    let inside = mixed(&[
        (250.0, 193.6, false), (330.0, 236.1, false), (365.0, 227.6, true), (366.0, 253.2, false),
        (352.0, 276.6, false), (336.0, 289.4, false), (322.0, 306.0, false), (304.0, 318.0, false),
        (290.0, 328.0, false), (270.0, 336.0, false), (246.0, 340.0, false), (226.0, 334.0, false),
        (200.0, 316.0, false), (200.0, 246.8, false),
    ]);
    let mut pieces = vec![
        cloth(inside, 4.0, LINING),
        cloth(outer(), 5.0, WOOL).shaded(0.85),
    ];
    pieces.extend(folds(outer, WOOL, &[
        &[(263.0, 172.3, 4.0), (290.0, 221.2, 6.0), (326.0, 245.7, 6.0), (374.0, 244.7, 8.0)],
        &[(256.0, 189.3, 4.0), (284.0, 251.0, 7.0), (310.0, 274.5, 7.0), (344.0, 289.4, 8.0)],
        &[(244.0, 121.0, 2.0), (250.0, 225.5, 4.0), (267.0, 276.6, 6.0), (284.0, 304.0, 7.0), (302.0, 336.0, 8.0)],
        &[(231.0, 97.0, 3.0), (235.0, 231.9, 4.0), (242.0, 289.4, 6.0), (252.0, 344.0, 8.0)],
        &[(206.0, 193.6, 20.0), (200.0, 268.1, 16.0), (206.0, 340.0, 12.0)],
    ], &[
        &[(268.0, 159.5, 5.0), (296.0, 208.5, 7.0), (332.0, 231.9, 8.0), (376.0, 225.5, 9.0)],
        &[(263.0, 182.9, 5.0), (294.0, 236.1, 8.0), (326.0, 259.6, 9.0), (362.0, 265.9, 9.0)],
        &[(254.0, 200.0, 2.0), (272.0, 248.9, 3.0), (294.0, 283.0, 4.0), (326.0, 316.0, 5.0)],
        &[(238.0, 97.0, 4.0), (243.0, 221.2, 5.0), (254.0, 278.7, 8.0), (268.0, 312.0, 9.0), (282.0, 350.0, 10.0)],
        &[(224.0, 97.0, 3.0), (227.0, 225.5, 4.0), (230.0, 283.0, 7.0), (234.0, 340.0, 9.0)],
    ]));
    // A thin edging, along the hem alone.
    let hem = plate(&[(200.0, 246.8), (372.0, 172.3), (372.0, 372.0), (200.0, 372.0)]);
    pieces.push(brass(outer().less(outer().moved(-1.5, -3.2)).within(hem), 0.6));
    pieces
}

fn legs() -> Vec<Piece> {
    // The one he stands on, and the free one, bent a little and turned out.
    let hose = soft(&[
        (190.0, 176.0), (228.0, 172.0), (231.0, 200.0), (227.0, 226.0), (221.0, 250.0),
        (219.0, 266.0), (221.0, 290.0), (196.0, 292.0), (197.0, 266.0), (194.0, 244.0),
        (189.0, 214.0),
    ])
    .and(soft(&[
        (154.0, 176.0), (194.0, 178.0), (191.0, 212.0), (182.0, 240.0), (174.0, 264.0),
        (171.0, 292.0), (143.0, 288.0), (149.0, 264.0), (148.0, 240.0), (150.0, 206.0),
    ]));
    let soles = mixed(&[
        (194.0, 354.0, false), (210.0, 350.0, false), (232.0, 358.5, false), (232.0, 365.5, true),
        (216.0, 366.5, false), (212.0, 363.5, false), (207.0, 365.5, true), (194.0, 365.5, true),
    ])
    .and(mixed(&[
        (104.0, 358.0, false), (130.0, 352.0, false), (149.0, 354.0, false), (149.0, 364.5, true),
        (138.0, 364.5, true), (135.0, 361.5, false), (126.0, 365.5, false), (107.0, 366.5, false),
    ]));
    let boots = || {
        mixed(&[
            (194.0, 278.0, true), (222.0, 278.0, true), (224.0, 298.0, false),
            (218.0, 320.0, false), (212.0, 338.0, false), (217.0, 349.0, false),
            (229.0, 356.0, false), (232.0, 361.5, true), (212.0, 361.5, false),
            (194.0, 360.5, true), (194.0, 350.0, false), (196.0, 336.0, false),
            (193.0, 312.0, false), (192.0, 294.0, false),
        ])
        .and(mixed(&[
            (144.0, 276.0, true), (172.0, 280.0, true), (170.0, 300.0, false),
            (160.0, 322.0, false), (151.0, 340.0, false), (149.0, 359.5, true),
            (136.0, 358.5, false), (120.0, 362.5, false), (105.0, 361.5, true),
            (106.0, 355.0, false), (120.0, 346.0, false), (132.0, 335.0, false),
            (137.0, 314.0, false), (140.0, 294.0, false),
        ]))
    };
    let cuffs = || {
        mixed(&[
            (192.0, 266.0, false), (207.0, 269.0, false), (222.0, 265.0, false),
            (226.0, 274.0, false), (228.0, 283.0, true), (209.0, 288.0, false),
            (188.0, 283.0, true), (190.0, 274.0, false),
        ])
        .and(mixed(&[
            (147.0, 262.0, false), (160.0, 268.0, false), (175.0, 267.0, false),
            (177.0, 276.0, false), (176.0, 285.0, true), (157.0, 287.0, false),
            (138.0, 278.0, true), (143.0, 269.0, false),
        ]))
    };
    // Where the leather gives at the ankles.
    let creases = strokes(&[
        &[(128.0, 341.0, 0.5), (141.0, 341.0, 2.4), (156.0, 334.0, 1.0)],
        &[(132.0, 328.0, 0.5), (145.0, 330.0, 2.0), (160.0, 322.0, 1.0)],
        &[(192.0, 332.0, 0.5), (204.0, 338.0, 2.4), (216.0, 335.0, 1.0)],
        &[(192.0, 320.0, 0.5), (205.0, 326.0, 2.0), (219.0, 321.0, 1.0)],
    ]);
    // Between the thighs, and behind each knee.
    let hollows = strokes(&[
        &[(192.0, 190.0, 7.0), (188.0, 226.0, 7.0), (181.0, 262.0, 4.0)],
        &[(234.0, 190.0, 7.0), (230.0, 236.0, 7.0), (222.0, 266.0, 3.0)],
        &[(150.0, 246.0, 1.0), (160.0, 262.0, 4.0), (178.0, 262.0, 4.0)],
        &[(198.0, 254.0, 1.0), (208.0, 264.0, 4.0), (222.0, 260.0, 4.0)],
    ]);
    vec![
        cloth(hose, 13.0, HOSE),
        hollows.shadow(7.0),
        leather(soles, 2.0).shaded(0.45),
        leather(boots(), 11.0),
        creases.within(boots()).shadow(3.0),
        cuffs().moved(2.0, 5.0).shadow(6.0),
        leather(cuffs(), 5.0).shaded(1.15),
    ]
}

fn trunk() -> Vec<Piece> {
    let skirt = || {
        mixed(&[
            (160.0, 141.0, false), (220.0, 137.0, false), (230.0, 165.2, false),
            (244.0, 194.1, true),
            (232.0, 199.4, false), (220.0, 196.1, false), (206.0, 202.2, false),
            (190.0, 198.2, false),
            (174.0, 205.5, false), (158.0, 201.5, false), (142.0, 204.9, true),
            (149.0, 182.6, false),
            (157.0, 165.2, false),
        ])
    };
    let chest = || {
        mixed(&[
            (160.0, 63.0, false), (212.0, 65.0, false), (234.0, 83.0, false), (234.0, 107.0, false),
            (225.0, 129.0, false), (220.0, 147.0, false), (190.0, 150.8, false),
            (160.0, 150.8, false),
            (158.0, 141.0, false), (151.0, 125.0, false), (140.0, 101.0, false),
            (142.0, 75.0, false),
        ])
    };
    let mut pieces = vec![
        skirt().moved(3.0, 8.0).shadow(10.0),
        cloth(skirt(), 4.0, TUNIC).shaded(0.85),
    ];
    pieces.extend(folds(skirt, TUNIC, &[
        &[(176.0, 141.0, 2.0), (171.0, 179.6, 4.0), (163.0, 222.8, 5.0)],
        &[(195.0, 141.0, 2.0), (197.0, 179.6, 6.0), (198.0, 222.8, 9.0)],
        &[(218.0, 141.0, 2.0), (226.0, 171.6, 5.0), (242.0, 211.6, 7.0)],
    ], &[
        &[(168.0, 141.0, 3.0), (161.0, 176.4, 7.0), (150.0, 222.8, 10.0)],
        &[(187.0, 141.0, 3.0), (185.0, 176.4, 7.0), (178.0, 222.8, 11.0)],
        &[(208.0, 141.0, 3.0), (215.0, 174.8, 5.0), (227.0, 214.8, 8.0)],
    ]));
    // The chest, one side of it lapped over the other.
    pieces.push(cloth(chest(), 14.0, TUNIC).shaded(0.9));
    pieces.extend(folds(chest, TUNIC, &[
        &[(228.0, 91.0, 6.0), (222.0, 121.0, 6.0), (216.0, 150.8, 6.0)],
        &[(200.0, 91.0, 5.0), (190.0, 125.0, 4.0), (178.0, 154.0, 2.0)],
    ], &[
        &[(220.0, 75.0, 6.0), (200.0, 117.0, 5.0), (186.0, 154.0, 3.0)],
        &[(152.0, 87.0, 6.0), (162.0, 121.0, 5.0), (168.0, 154.0, 3.0)],
    ]));
    pieces.extend([
        // Belt, its end, and the buckle.
        leather(mixed(&[
            (200.0, 143.0, true), (209.0, 142.0, true), (215.0, 165.2, false),
            (214.0, 181.2, true), (209.0, 186.0, true), (204.0, 182.0, true),
            (204.0, 165.2, false),
        ]), 2.5),
        leather(mixed(&[
            (160.0, 139.0, false), (188.0, 142.0, false), (222.0, 134.0, false),
            (225.0, 139.0, false), (222.0, 145.0, false), (190.0, 152.4, false),
            (160.0, 150.8, false), (157.0, 145.0, false),
        ]), 3.0).shaded(1.1),
        // The side of him turned from the light.
        stroke(&[
            (236.0, 91.0, 12.0), (227.0, 141.0, 13.0), (238.0, 186.0, 13.0), (244.0, 198.0, 4.0),
        ]).shadow(15.0),
        brass(plate(&[(182.0, 139.0), (197.0, 137.5), (198.0, 153.6), (183.0, 154.8)])
            .less(plate(&[(185.4, 142.6), (194.0, 141.6), (194.6, 151.0), (186.0, 151.9)])), 1.4),
    ]);
    pieces
}

fn arm_down() -> Vec<Piece> {
    let sleeve = || {
        mixed(&[
            (226.0, 75.0, false), (246.0, 79.0, false), (259.0, 97.0, false),
            (265.0, 123.0, false),
            (273.0, 143.0, false), (277.0, 163.0, false), (279.0, 177.0, true),
            (264.0, 182.0, false),
            (249.0, 179.0, true), (249.0, 159.0, false), (243.0, 139.0, false),
            (236.0, 113.0, false),
        ])
    };
    let mut pieces = vec![
        sleeve().moved(5.0, 5.0).shadow(9.0),
        // His left hand, the palm this way: so the thumb is on the far side
        // from the body. The fingers, little one first; the palm, its
        // hollow; the thumb and the ball of it.
        leather(strokes(&[
            &[(255.0, 189.0, 3.1), (254.0, 199.0, 3.0), (257.0, 207.0, 2.4)],
            &[(260.0, 189.0, 3.4), (259.5, 203.0, 3.3), (262.0, 212.0, 2.6)],
            &[(265.5, 189.0, 3.5), (265.5, 205.0, 3.4), (267.0, 214.5, 2.7)],
            &[(271.0, 189.0, 3.4), (271.5, 202.0, 3.3), (271.5, 211.0, 2.6)],
        ]), 3.4),
        leather(mixed(&[
            (254.0, 170.0, true), (275.0, 170.0, true), (276.0, 184.0, false),
            (274.5, 194.0, false), (264.0, 197.0, false), (252.5, 194.0, false),
            (252.0, 183.0, false),
        ]), 6.0),
        oval(262.0, 187.0, 6.0, 7.0).shadow(7.0),
        leather(stroke(&[
            (271.0, 178.0, 4.6), (277.5, 187.0, 4.2), (281.0, 197.0, 3.3), (280.5, 204.0, 2.4),
        ]), 4.2).shaded(1.15),
        cloth(sleeve(), 13.0, TUNIC),
    ];
    pieces.extend(folds(sleeve, TUNIC, &[
        &[(238.0, 141.0, 7.0), (250.0, 143.0, 5.0), (258.0, 138.0, 1.0)],
        &[(276.0, 139.0, 3.0), (270.0, 161.0, 5.0), (268.0, 191.0, 6.0)],
    ], &[
        &[(236.0, 81.0, 6.0), (248.0, 113.0, 5.0), (257.0, 141.0, 4.0), (259.0, 163.0, 5.0), (258.0, 191.0, 6.0)],
    ]));
    pieces
}

fn arm_up() -> Vec<Piece> {
    let sleeve = || {
        mixed(&[
            (156.0, 65.0, false), (132.0, 71.0, false), (108.0, 85.0, false), (86.0, 97.0, false),
            (74.0, 91.0, false), (62.0, 78.0, true), (50.0, 97.0, false), (54.0, 115.0, false),
            (58.0, 137.0, false),
            (66.0, 153.0, false), (81.0, 143.0, false), (98.0, 127.0, false), (124.0, 119.0, false),
            (152.0, 111.0, false),
        ])
    };
    let mut pieces = vec![
        // The far side of the sleeve's mouth.
        cloth(mixed(&[
            (64.0, 79.0, true), (44.0, 89.0, false), (40.0, 107.0, false), (47.0, 133.0, false),
            (64.0, 153.0, true),
            (70.0, 121.0, false),
        ]), 3.0, LINING),
        // The wrist, the fist's four fingers, the thumb over them.
        leather(mixed(&[
            (26.0, 71.0, false), (42.0, 57.0, false), (52.0, 69.0, false), (70.0, 85.0, false),
            (52.0, 103.0, false), (36.0, 85.0, false),
        ]), 9.0),
        leather(soft(&[
            (16.0, 45.0), (30.0, 42.0), (42.0, 47.0), (44.0, 61.0), (38.0, 75.0), (24.0, 78.0),
            (15.0, 71.0), (12.0, 57.0),
        ]), 8.0).shaded(0.8),
        leather(strokes(&[
            &[(16.0, 48.0, 4.2), (24.0, 46.5, 4.6), (33.0, 47.5, 4.0)],
            &[(15.0, 56.0, 4.4), (24.0, 55.0, 4.8), (32.0, 56.0, 4.0)],
            &[(16.0, 64.0, 4.2), (24.0, 63.5, 4.6), (31.0, 64.0, 3.8)],
            &[(18.0, 71.5, 3.6), (24.0, 71.5, 4.0), (30.0, 71.0, 3.2)],
        ]), 2.8),
        leather(stroke(&[
            (42.0, 65.0, 5.0), (36.0, 57.0, 4.6), (25.0, 54.0, 3.6),
        ]), 4.6).shaded(1.15),
        cloth(sleeve(), 12.0, TUNIC),
    ];
    pieces.extend(folds(sleeve, TUNIC, &[
        &[(70.0, 83.0, 1.0), (61.0, 105.0, 4.0), (62.0, 137.0, 4.0), (70.0, 171.0, 4.0)],
        &[(87.0, 95.0, 2.0), (85.0, 117.0, 5.0), (76.0, 139.0, 4.0), (71.0, 167.0, 4.0)],
        &[(140.0, 83.0, 4.0), (122.0, 105.0, 5.0), (100.0, 121.0, 4.0), (84.0, 143.0, 4.0)],
    ], &[
        &[(78.0, 89.0, 1.0), (74.0, 111.0, 5.0), (69.0, 137.0, 4.0), (66.0, 173.0, 3.0)],
        &[(108.0, 87.0, 3.0), (103.0, 107.0, 5.0), (90.0, 129.0, 4.0), (76.0, 157.0, 3.0)],
    ]));
    pieces
}

fn mantle() -> Vec<Piece> {
    let right = || {
        mixed(&[
            (180.0, 51.0, false), (212.0, 53.0, false), (238.0, 66.0, false), (256.0, 83.0, false),
            (266.0, 110.0, true), (254.0, 116.0, false), (240.0, 110.0, false),
            (226.0, 114.0, false),
            (212.0, 105.0, false), (186.0, 99.0, true),
        ])
    };
    let left = || {
        mixed(&[
            (190.0, 51.0, false), (162.0, 53.0, false), (136.0, 66.0, false), (119.0, 83.0, false),
            (110.0, 108.0, true), (124.0, 114.0, false), (138.0, 108.0, false),
            (152.0, 115.0, false),
            (168.0, 109.0, false), (182.0, 113.0, false), (199.0, 105.0, true),
            (194.0, 87.0, false), (190.0, 69.0, false),
        ])
    };
    let mut pieces = vec![
        left().and(right()).moved(3.0, 6.0).shadow(9.0),
        cloth(right(), 5.0, WOOL).shaded(0.9),
    ];
    pieces.extend(folds(right, WOOL, &[
        &[(200.0, 69.0, 1.0), (226.0, 81.0, 4.0), (240.0, 97.0, 5.0), (250.0, 123.0, 6.0)],
        &[(192.0, 71.0, 2.0), (204.0, 87.0, 6.0), (214.0, 121.0, 8.0)],
    ], &[
        &[(200.0, 61.0, 3.0), (232.0, 71.0, 6.0), (252.0, 89.0, 7.0), (264.0, 121.0, 8.0)],
        &[(196.0, 69.0, 2.0), (216.0, 83.0, 5.0), (230.0, 99.0, 6.0), (238.0, 121.0, 7.0)],
    ]));
    pieces.push(cloth(left(), 5.0, WOOL).shaded(0.9));
    pieces.extend(folds(left, WOOL, &[
        &[(174.0, 69.0, 1.0), (148.0, 83.0, 4.0), (136.0, 99.0, 4.0), (130.0, 123.0, 5.0)],
        &[(180.0, 73.0, 1.0), (166.0, 89.0, 4.0), (160.0, 103.0, 5.0), (156.0, 125.0, 6.0)],
        &[(187.0, 75.0, 1.0), (187.0, 91.0, 4.0), (188.0, 121.0, 6.0)],
    ], &[
        &[(176.0, 63.0, 3.0), (142.0, 73.0, 6.0), (126.0, 89.0, 6.0), (116.0, 121.0, 8.0)],
        &[(180.0, 69.0, 2.0), (158.0, 83.0, 5.0), (148.0, 99.0, 5.0), (142.0, 125.0, 6.0)],
        &[(184.0, 73.0, 2.0), (176.0, 89.0, 5.0), (173.0, 121.0, 8.0)],
    ]));
    pieces
}

fn hood() -> Vec<Piece> {
    let crown = || {
        mixed(&[
            (169.4, 17.6, true), (174.1, 10.5, false), (176.5, 5.6, true), (188.2, 7.4, false),
            (200.0, 18.4, false), (207.8, 37.2, false), (210.9, 52.8, false), (205.4, 66.9, false),
            (185.9, 73.2, false), (167.9, 65.3, false), (162.4, 51.2, false), (162.4, 37.2, false),
            (165.5, 25.4, false),
        ])
    };
    let opening = || {
        mixed(&[
            (176.5, 25.4, true), (188.2, 28.5, false), (196.0, 38.7, false), (197.6, 51.2, false),
            (192.1, 65.3, false), (184.3, 70.0, false), (173.3, 62.2, false), (168.6, 49.7, false),
            (170.2, 35.6, false),
        ])
    };
    vec![
        crown().moved(4.0, 6.0).shadow(9.0),
        cloth(crown(), 9.0, WOOL),
        stroke(&[
            (187.6, 6.0, 1.0), (204.1, 24.3, 5.0), (209.4, 45.2, 8.0), (208.5, 62.6, 3.0),
        ]).shadow(8.0),
        // The dark in it, its lining just caught on the far side.
        opening().flat(1.0, SKIN).dyed(LINING).shaded(0.6),
        opening().moved(-4.0, 2.0).shadow(5.0),
        // Cloth drawn across the throat.
        mixed(&[
            (167.1, 52.8, true), (174.9, 58.3, false), (185.9, 59.9, false), (200.0, 52.8, true),
            (198.4, 65.3, false), (186.7, 74.7, false), (171.8, 66.9, false),
        ]).domed(7.0, SKIN).dyed(WOOL).shaded(0.6),
        // The lip, broadest over the brow, its two ends drawn to the clasp.
        mixed(&[
            (169.4, 16.0, true), (182.7, 16.8, false), (196.0, 26.2, false), (203.9, 40.3, false),
            (204.7, 54.4, false), (197.6, 66.9, false), (185.9, 75.5, true), (192.1, 62.2, false),
            (196.0, 51.2, false), (192.1, 38.7, false), (176.5, 29.3, true), (171.8, 38.7, false),
            (170.2, 49.7, false), (174.9, 62.2, false), (184.3, 75.5, true), (170.2, 67.7, false),
            (163.2, 55.9, false), (162.4, 41.9, false), (164.7, 27.8, false),
        ]).ridged(SKIN).dyed(WOOL).shaded(1.2),
        brass(disc(185.0, 73.0, 5.6), 2.0),
        disc(185.0, 73.0, 3.2).domed(3.4, BRASS).shaded(0.5),
    ]
}

pub fn pieces() -> Vec<Piece> {
    let parts = [cloak(), legs(), trunk(), arm_down(), arm_up(), mantle(), hood()];
    parts.into_iter().flatten().collect()
}
