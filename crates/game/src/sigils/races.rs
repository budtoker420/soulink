//! The races' sigils, each a head facing out of the picture.

use crate::relief::*;

/// A weathered face deep in a blue hood, a clasp at the throat.
pub fn human() -> Vec<Piece> {
    let opening = || {
        soft(&[
            (52.0, 16.0), (64.0, 23.0), (72.0, 40.0), (73.0, 58.0), (65.0, 77.0), (50.0, 87.0),
            (35.0, 77.0), (27.0, 58.0), (28.0, 40.0), (37.0, 23.0),
        ])
    };
    vec![
        // The hood, its peak fallen a little to one side.
        mixed(&[
            (60.0, 4.0, true), (70.0, 14.0, false), (81.0, 32.0, false), (84.0, 54.0, false),
            (85.0, 78.0, false), (70.0, 90.0, false), (30.0, 90.0, false), (15.0, 78.0, false),
            (16.0, 54.0, false), (19.0, 32.0, false), (33.0, 14.0, false), (46.0, 8.0, false),
        ])
        .domed(13.0, CLOTH)
        .shaded(0.68),
        // It hangs in folds from the peak.
        stroke(&[
            (60.0, 6.0, 0.3), (74.0, 26.0, 2.6), (79.0, 50.0, 3.6), (79.0, 80.0, 4.0),
        ])
        .ridged(CLOTH)
        .shaded(0.7)
        .inlaid(),
        stroke(&[
            (57.0, 7.0, 0.3), (34.0, 17.0, 2.2), (22.0, 40.0, 3.4), (20.0, 80.0, 4.4),
        ])
        .ridged(CLOTH)
        .shaded(0.8)
        .inlaid(),
        stroke(&[(59.0, 6.0, 0.3), (50.0, 11.0, 1.8), (38.0, 17.0, 0.3)])
            .ridged(CLOTH)
            .shaded(0.85)
            .inlaid(),
        // What is inside it.
        opening().flat(1.0, DARK),
        soft(&[
            (50.0, 21.8), (63.2, 29.4), (67.0, 45.6), (64.3, 61.8), (57.7, 75.8), (50.0, 80.2),
            (42.3, 75.8), (35.7, 61.8), (33.0, 45.6), (36.8, 29.4),
        ])
        .domed(9.0, SKIN)
        .shaded(0.7),
        soft(&[
            (52.2, 24.0), (65.4, 29.4), (68.7, 46.7), (65.4, 62.9), (57.7, 78.0), (51.1, 80.2),
            (52.2, 60.7), (54.4, 47.8),
        ])
        .domed(5.0, SKIN)
        .shaded(0.4)
        .inlaid(),
        soft(&[
            (33.5, 54.2), (39.0, 64.0), (50.0, 64.5), (61.0, 64.0), (66.5, 54.2), (64.3, 69.4),
            (57.7, 79.1), (50.0, 82.3), (42.3, 79.1), (35.7, 69.4),
        ])
        .domed(6.0, LEATHER)
        .shaded(0.7),
        stroke(&[(35.7, 52.1, 1.2), (40.1, 56.4, 3.0), (44.5, 61.8, 1.0)])
            .domed(3.0, SKIN)
            .shaded(0.85),
        stroke(&[(64.3, 52.1, 1.2), (59.9, 56.4, 3.0), (55.5, 61.8, 1.0)])
            .domed(3.0, SKIN)
            .shaded(0.5),
        oval(42.1, 48.2, 5.4, 3.2)
            .turned(8.0, 42.1, 48.2)
            .mirrored()
            .cut(),
        oval(42.4, 48.6, 4.2, 1.8)
            .turned(8.0, 42.4, 48.6)
            .mirrored()
            .flat(0.5, DARK),
        stroke(&[(34.6, 43.4, 1.2), (41.2, 42.4, 2.4), (47.8, 46.1, 1.6)])
            .mirrored()
            .domed(3.0, LEATHER)
            .shaded(0.8),
        plate(&[
            (50.0, 42.0), (52.6, 54.0), (54.6, 60.5), (50.0, 64.0), (45.4, 60.5), (47.4, 54.0),
        ])
        .ridged(SKIN)
        .shaded(0.68),
        stroke(&[(43.6, 70.8, 0.5), (50.0, 70.4, 1.0), (56.4, 71.0, 0.5)]).cut(),
        // The shade of the hood across the brow.
        oval(50.0, 20.0, 34.0, 27.0).within(opening()).shadow(9.0),
        stroke(&[
            (39.0, 84.0, 2.0), (28.0, 68.0, 3.0), (25.5, 46.0, 3.4), (32.0, 26.0, 3.0),
            (45.0, 16.5, 2.4), (54.0, 15.0, 3.0), (65.0, 23.0, 2.6), (74.0, 43.0, 3.4),
            (72.5, 66.0, 2.8), (61.0, 84.0, 2.0),
        ])
        .domed(4.0, CLOTH)
        .shaded(0.95),
        // The mantle, one side lapped over the other, creased towards the clasp.
        mixed(&[
            (44.0, 86.0, true), (62.0, 79.0, false), (78.0, 71.0, false), (90.0, 79.0, false),
            (96.0, 95.0, true), (74.0, 93.0, false), (48.0, 97.0, true),
        ])
        .domed(6.0, CLOTH)
        .shaded(0.6),
        mixed(&[
            (58.0, 88.0, true), (38.0, 79.0, false), (22.0, 71.0, false), (10.0, 79.0, false),
            (4.0, 95.0, true), (26.0, 93.0, false), (52.0, 97.0, true),
        ])
        .domed(6.0, CLOTH)
        .shaded(0.75),
        stroke(&[(47.0, 86.0, 0.3), (30.0, 81.0, 1.8), (13.0, 84.0, 2.4)])
            .ridged(CLOTH)
            .shaded(0.85),
        stroke(&[(47.0, 89.0, 0.3), (32.0, 88.0, 1.6), (20.0, 93.0, 2.2)])
            .ridged(CLOTH)
            .shaded(0.8)
            .inlaid(),
        stroke(&[(53.0, 86.0, 0.3), (70.0, 81.0, 1.8), (87.0, 84.0, 2.4)])
            .ridged(CLOTH)
            .shaded(0.7),
        stroke(&[(53.0, 89.0, 0.3), (68.0, 88.0, 1.6), (80.0, 93.0, 2.2)])
            .ridged(CLOTH)
            .shaded(0.65)
            .inlaid(),
        disc(50.0, 87.0, 6.0).domed(3.0, BRASS),
        disc(50.0, 87.0, 2.6).cut(),
    ]
}

/// An Elf: a long pale face between long ears, the hair held by a circlet.
pub fn elf() -> Vec<Piece> {
    let face = || {
        soft(&[
            (50.0, 14.0), (62.0, 19.0), (69.0, 34.0), (68.0, 52.0), (62.0, 68.0), (50.0, 84.0),
            (38.0, 68.0), (32.0, 52.0), (31.0, 34.0), (38.0, 19.0),
        ])
    };
    let pale = [172, 138, 108];
    let flax = [168, 150, 108];
    vec![
        // The hair behind, falling past the shoulders.
        soft(&[
            (50.0, 4.0), (68.0, 9.0), (79.0, 28.0), (81.0, 56.0), (87.0, 78.0), (82.0, 96.0),
            (50.0, 92.0), (18.0, 96.0), (13.0, 78.0), (19.0, 56.0), (21.0, 28.0), (32.0, 9.0),
        ])
        .domed(12.0, HAIR)
        .dyed(flax)
        .shaded(0.45),
        // A dark collar.
        mixed(&[
            (36.0, 74.0, true), (50.0, 88.0, true), (64.0, 74.0, true), (76.0, 84.0, false),
            (80.0, 97.0, true), (20.0, 97.0, true), (24.0, 84.0, false),
        ])
        .domed(5.0, CLOTH)
        .dyed([40, 66, 50]),
        soft(&[(41.0, 66.0), (59.0, 66.0), (59.0, 84.0), (50.0, 90.0), (41.0, 84.0)])
            .domed(8.0, SKIN)
            .dyed(pale)
            .shaded(0.35),
        // Ears, long and swept up.
        mixed(&[
            (34.0, 40.0, false), (22.0, 34.0, false), (3.5, 15.0, true), (9.0, 38.0, false),
            (20.0, 53.0, false), (34.0, 57.0, false),
        ])
        .mirrored()
        .domed(4.5, SKIN)
        .dyed(pale)
        .shaded(0.8),
        mixed(&[
            (31.0, 45.0, false), (22.0, 40.0, false), (10.0, 25.0, true), (15.0, 40.0, false),
            (24.0, 50.0, false),
        ])
        .mirrored()
        .shadow(3.0),
        face().domed(13.0, SKIN).dyed(pale).shaded(0.92),
        // The far side turned from the fire.
        soft(&[
            (54.0, 14.0), (70.0, 22.0), (72.0, 52.0), (62.0, 72.0), (50.0, 86.0), (53.0, 66.0),
            (57.0, 50.0),
        ])
        .within(face())
        .shadow(11.0),
        // Hollow cheeks.
        soft(&[(34.0, 54.0), (41.0, 60.0), (45.0, 72.0), (40.0, 72.0)]).mirrored().shadow(5.0),
        // Long eyes under level brows.
        mixed(&[
            (34.5, 42.0, true), (40.0, 42.5, false), (46.0, 48.0, true), (40.0, 49.0, false),
        ])
        .mirrored()
        .hole(),
        oval(40.8, 45.8, 1.7, 1.5).mirrored().flat(1.0, ICE).dyed([62, 88, 66]),
        stroke(&[(31.5, 36.5, 0.5), (39.0, 38.0, 1.9), (47.0, 44.0, 1.2)])
            .mirrored()
            .domed(2.0, HAIR)
            .dyed([112, 94, 62]),
        plate(&[
            (50.0, 40.0), (52.4, 54.0), (54.2, 60.0), (50.0, 63.0), (45.8, 60.0), (47.6, 54.0),
        ])
        .ridged(SKIN)
        .dyed(pale)
        .shaded(0.95),
        stroke(&[(43.5, 69.6, 0.5), (50.0, 69.0, 1.3), (56.5, 69.6, 0.5)]).cut(),
        soft(&[(45.0, 71.4), (50.0, 70.8), (55.0, 71.4), (50.0, 74.4)])
            .domed(2.0, SKIN)
            .dyed([140, 84, 68])
            .shaded(0.8),
        // Two locks over the temples, in front of the ears' roots.
        stroke(&[
            (49.0, 8.0, 3.0), (34.0, 16.0, 5.0), (28.0, 34.0, 4.4), (29.0, 58.0, 4.0),
            (24.0, 78.0, 3.6), (27.0, 95.0, 0.6),
        ])
        .mirrored()
        .ridged(HAIR)
        .dyed(flax),
        stroke(&[(46.0, 7.0, 2.0), (28.0, 17.0, 3.6), (22.0, 34.0, 2.0)])
            .mirrored()
            .ridged(HAIR)
            .dyed(flax)
            .shaded(0.8),
        // The circlet and its stone.
        stroke(&[(29.0, 25.0, 1.6), (41.0, 26.0, 1.8), (50.0, 31.0, 2.4)])
            .mirrored()
            .domed(1.8, BRASS),
        plate(&[(50.0, 23.0), (54.6, 30.0), (50.0, 38.0), (45.4, 30.0)]).lit(SOUL),
    ]
}

/// A Skeleton: a cracked skull on its neck, and a cold light in it.
pub fn skeleton() -> Vec<Piece> {
    let dome = || {
        soft(&[
            (52.0, 5.0), (70.0, 10.0), (81.0, 26.0), (80.0, 43.0), (74.0, 52.0), (73.0, 62.0),
            (62.0, 68.0), (50.0, 70.0), (38.0, 68.0), (27.0, 62.0), (26.0, 52.0), (20.0, 43.0),
            (20.0, 26.0), (33.0, 9.0),
        ])
    };
    vec![
        // Rags on its shoulders, and the neck out of them.
        mixed(&[
            (34.0, 76.0, false), (50.0, 82.0, false), (66.0, 76.0, false), (84.0, 82.0, false),
            (95.0, 96.0, true), (82.0, 92.0, true), (72.0, 97.0, true), (50.0, 93.0, false),
            (30.0, 97.0, true), (20.0, 91.0, true), (5.0, 96.0, true), (16.0, 82.0, false),
        ])
        .domed(6.0, CLOTH)
        .dyed([74, 58, 44])
        .shaded(0.9),
        stroke(&[(46.0, 84.0, 0.4), (28.0, 82.0, 2.4), (12.0, 91.0, 1.0)])
            .mirrored()
            .ridged(CLOTH)
            .dyed([92, 72, 54]),
        stroke(&[(50.0, 70.0, 6.0), (50.0, 95.0, 6.6)]).domed(6.0, BONE).shaded(0.4),
        stroke(&[(42.0, 84.0, 1.0), (58.0, 84.0, 1.0)]).cut(),
        stroke(&[(42.0, 91.0, 1.0), (58.0, 91.0, 1.0)]).cut(),
        // The jaw, hung a little open and askew.
        mixed(&[
            (26.0, 50.0, false), (30.0, 68.0, false), (38.0, 83.0, false), (52.0, 87.0, false),
            (65.0, 82.0, false), (72.0, 66.0, false), (75.0, 50.0, false), (67.0, 52.0, false),
            (62.0, 70.0, false), (50.0, 74.0, false), (39.0, 71.0, false), (34.0, 52.0, false),
        ])
        .domed(6.0, BONE)
        .shaded(0.72),
        soft(&[(38.0, 64.0), (50.0, 66.0), (62.0, 64.0), (62.0, 73.0), (51.0, 76.5), (39.0, 73.0)])
            .flat(0.5, DARK),
        stroke(&[(42.5, 71.5, 2.3), (43.0, 78.0, 1.8)]).domed(2.0, BONE).shaded(0.8),
        stroke(&[(48.4, 73.0, 2.3), (48.6, 79.5, 1.8)]).domed(2.0, BONE).shaded(0.85),
        stroke(&[(59.6, 71.5, 2.3), (59.0, 78.0, 1.8)]).domed(2.0, BONE).shaded(0.7),
        // The upper teeth, one gone.
        stroke(&[(41.0, 62.0, 2.8), (41.6, 70.0, 2.0)]).domed(2.4, BONE).shaded(0.9),
        stroke(&[(47.0, 62.0, 2.9), (47.0, 71.5, 2.2)]).domed(2.4, BONE).shaded(0.95),
        stroke(&[(53.0, 62.0, 2.9), (53.0, 71.5, 2.2)]).domed(2.4, BONE).shaded(0.9),
        dome().domed(17.0, BONE).shaded(0.95),
        // Hollow temples, and the side away from the fire.
        soft(&[(20.0, 34.0), (28.0, 36.0), (28.0, 50.0), (22.0, 50.0)]).mirrored().shadow(5.0),
        soft(&[(66.0, 8.0), (86.0, 24.0), (82.0, 60.0), (66.0, 66.0), (70.0, 40.0)])
            .within(dome())
            .shadow(12.0),
        soft(&[
            (27.0, 36.0), (38.0, 37.0), (47.0, 43.0), (45.0, 51.0), (36.0, 54.0), (27.5, 48.0),
        ])
        .mirrored()
        .hole(),
        oval(38.4, 45.6, 2.2, 1.7).mirrored().lit(FROST).shaded(0.6),
        mixed(&[
            (50.0, 47.0, true), (55.4, 58.0, false), (51.6, 58.0, false), (50.0, 55.0, true),
            (48.4, 58.0, false), (44.6, 58.0, false),
        ])
        .hole(),
        // Brow and cheekbones.
        stroke(&[(24.0, 33.0, 2.6), (35.0, 32.5, 3.8), (48.0, 41.0, 3.0)])
            .mirrored()
            .domed(4.0, BONE)
            .shaded(0.95),
        stroke(&[(24.0, 52.0, 2.2), (32.0, 58.0, 3.2), (42.0, 58.0, 1.4)])
            .mirrored()
            .domed(3.4, BONE)
            .shaded(0.9),
        // Where it was opened once.
        stroke(&[
            (36.0, 5.0, 2.4), (39.0, 13.0, 1.8), (34.0, 19.0, 1.5), (38.0, 27.0, 0.8),
            (37.0, 31.0, 0.3),
        ])
        .cut(),
        stroke(&[(34.0, 19.0, 1.2), (27.0, 22.0, 0.8), (23.0, 20.0, 0.3)]).cut(),
    ]
}

/// A Gnome: a tall red cap, patched, a great nose, and a beard to the chest.
pub fn gnome() -> Vec<Piece> {
    let hat = [94, 34, 24];
    let grey = [112, 82, 52];
    vec![
        // Ears, small and round.
        oval(20.0, 53.0, 7.0, 9.0).mirrored().domed(5.0, SKIN).shaded(0.75),
        oval(19.0, 53.0, 3.0, 5.0).mirrored().shadow(2.5),
        soft(&[(28.0, 34.0), (72.0, 34.0), (77.0, 54.0), (68.0, 72.0), (32.0, 72.0), (23.0, 54.0)])
            .domed(12.0, SKIN)
            .shaded(0.8),
        // The beard, in locks.
        soft(&[
            (24.0, 58.0), (36.0, 66.0), (50.0, 64.0), (64.0, 66.0), (76.0, 58.0), (79.0, 74.0),
            (68.0, 88.0), (52.0, 97.0), (34.0, 89.0), (21.0, 74.0),
        ])
        .domed(12.0, HAIR)
        .dyed(grey)
        .shaded(0.7),
        stroke(&[(25.0, 54.0, 3.0), (25.0, 72.0, 5.0), (36.0, 88.0, 0.8)])
            .ridged(HAIR)
            .dyed(grey),
        stroke(&[(75.0, 54.0, 3.0), (75.0, 72.0, 5.0), (65.0, 89.0, 0.8)])
            .ridged(HAIR)
            .dyed(grey)
            .shaded(0.6),
        stroke(&[(38.0, 72.0, 3.6), (38.0, 82.0, 4.4), (48.0, 96.0, 0.6)])
            .ridged(HAIR)
            .dyed(grey)
            .shaded(0.95),
        stroke(&[(61.0, 72.0, 3.6), (62.0, 82.0, 4.4), (53.0, 96.0, 0.6)])
            .ridged(HAIR)
            .dyed(grey)
            .shaded(0.7),
        // Mouth, lost under the moustache.
        oval(50.0, 74.0, 6.0, 2.6).hole(),
        stroke(&[(50.0, 66.0, 4.4), (38.0, 69.0, 5.4), (26.0, 65.0, 3.0), (17.0, 70.0, 0.4)])
            .mirrored()
            .ridged(HAIR)
            .dyed(grey)
            .shaded(1.05),
        // Eyes sunk under the brim.
        soft(&[(30.0, 47.0), (38.0, 46.0), (43.0, 50.0), (37.0, 53.5), (31.0, 52.0)])
            .mirrored()
            .hole(),
        oval(37.5, 50.0, 1.7, 1.4).mirrored().flat(0.8, BRASS),
        // A great nose.
        soft(&[
            (46.0, 44.0), (54.0, 44.0), (57.0, 54.0), (61.0, 61.0), (57.0, 68.0), (50.0, 69.5),
            (43.0, 68.0), (39.0, 61.0), (43.0, 54.0),
        ])
        .domed(9.0, SKIN)
        .dyed([150, 92, 66])
        .shaded(0.95),
        // Brows like a hedge.
        stroke(&[(47.0, 45.0, 1.6), (37.0, 42.0, 3.6), (25.0, 46.0, 0.5)])
            .mirrored()
            .ridged(HAIR)
            .dyed(grey)
            .shaded(1.05),
        // The cap, tall and bent at the tip.
        mixed(&[
            (15.0, 39.0, false), (24.0, 26.0, false), (36.0, 14.0, false), (52.0, 5.0, false),
            (72.0, 3.5, true), (66.0, 13.0, false), (72.0, 25.0, false), (85.0, 39.0, false),
            (50.0, 35.0, false),
        ])
        .domed(12.0, HIDE)
        .dyed(hat),
        stroke(&[(28.0, 27.0, 0.3), (42.0, 22.0, 1.3), (60.0, 24.0, 0.3)]).cut(),
        stroke(&[(46.0, 11.0, 0.3), (56.0, 14.0, 1.2), (65.0, 13.0, 0.3)]).cut(),
        plate(&[(52.0, 19.0), (67.0, 17.0), (71.0, 30.0), (55.0, 31.0)])
            .flat(1.6, LEATHER)
            .shaded(1.2)
            .inlaid(),
        stroke(&[(49.0, 23.0, 0.9), (56.0, 23.0, 0.9)]).domed(0.9, BONE),
        stroke(&[(59.0, 15.0, 0.9), (60.0, 21.0, 0.9)]).domed(0.9, BONE),
        // Its brim, rolled, and lower on one side.
        stroke(&[
            (11.0, 43.0, 3.2), (28.0, 38.0, 4.6), (50.0, 36.0, 5.0), (72.0, 36.0, 4.6),
            (89.0, 39.0, 3.2),
        ])
        .domed(4.8, HIDE)
        .dyed(hat)
        .shaded(0.8),
        stroke(&[(31.0, 34.0, 0.3), (33.0, 41.0, 1.0)]).cut(),
        stroke(&[(66.0, 32.0, 0.3), (65.0, 40.0, 1.0)]).cut(),
    ]
}

/// A Goblin: green, all ears and grin.
pub fn goblin() -> Vec<Piece> {
    let green = [84, 98, 46];
    let head = || {
        soft(&[
            (50.0, 13.0), (66.0, 17.0), (76.0, 31.0), (76.0, 47.0), (70.0, 64.0), (60.0, 80.0),
            (50.0, 89.0), (40.0, 80.0), (30.0, 64.0), (24.0, 47.0), (24.0, 31.0), (34.0, 17.0),
        ])
    };
    let grin = || {
        mixed(&[
            (28.0, 56.0, true), (38.0, 65.0, false), (50.0, 67.5, false), (62.0, 65.0, false),
            (72.0, 56.0, true), (66.0, 71.0, false), (50.0, 79.0, false), (34.0, 71.0, false),
        ])
    };
    let mut pieces = vec![
        // Ragged ears, as wide as the picture.
        mixed(&[
            (30.0, 28.0, false), (18.0, 24.0, false), (2.5, 14.0, true), (5.0, 32.0, false),
            (11.0, 40.0, true), (13.0, 47.0, true), (19.0, 53.0, false), (31.0, 57.0, false),
        ])
        .mirrored()
        .domed(5.0, SKIN)
        .dyed(green)
        .shaded(0.8),
        mixed(&[
            (28.0, 34.0, false), (18.0, 31.0, false), (7.5, 21.0, true), (12.0, 35.0, false),
            (26.0, 50.0, false),
        ])
        .mirrored()
        .flat(2.0, SKIN)
        .dyed([110, 66, 42])
        .shaded(0.45)
        .inlaid(),
        arc(12.0, 46.0, 5.4, (20.0, 1.3), 1.5, (300.0, 1.3)).domed(1.4, BRASS),
        head().domed(15.0, SKIN).dyed(green).shaded(1.05),
        soft(&[(62.0, 14.0), (82.0, 30.0), (74.0, 66.0), (52.0, 92.0), (60.0, 66.0), (66.0, 42.0)])
            .within(head())
            .shadow(12.0),
        grin().hole(),
    ];
    // Needle teeth, set any way they like.
    for (x, y, tip, to) in [
        (34.0, 60.5, 35.0, 69.0), (40.0, 63.5, 41.5, 73.0), (46.5, 65.0, 46.0, 73.0),
        (53.0, 65.0, 54.0, 75.0), (59.5, 63.5, 58.5, 71.0), (65.5, 60.5, 64.5, 69.0),
    ] {
        pieces.push(stroke(&[(x, y, 2.6), (tip, to, 0.4)]).ridged(BONE));
    }
    for (x, y, tip, to) in
        [(38.0, 74.5, 38.0, 67.0), (50.0, 79.0, 50.0, 70.5), (62.0, 74.5, 61.5, 66.5)]
    {
        pieces.push(stroke(&[(x, y, 2.4), (tip, to, 0.4)]).ridged(BONE).shaded(0.8));
    }
    pieces.extend([
        // The lip drawn back over them, and creased at the corners.
        stroke(&[(26.0, 53.0, 1.2), (37.0, 61.5, 2.2), (50.0, 64.5, 2.4)])
            .mirrored()
            .domed(2.2, SKIN)
            .dyed(green)
            .shaded(0.85),
        stroke(&[(24.5, 50.0, 0.4), (28.0, 57.0, 1.2), (27.0, 63.0, 0.3)]).mirrored().cut(),
        // Slanted eyes with a hot light in them.
        mixed(&[
            (27.0, 34.0, true), (37.0, 36.0, false), (45.0, 45.0, true), (35.0, 45.5, false),
        ])
        .mirrored()
        .hole(),
        mixed(&[
            (30.0, 37.0, true), (37.0, 38.5, false), (42.5, 44.0, true), (35.5, 43.8, false),
        ])
        .mirrored()
        .lit(EMBER),
        stroke(&[(36.4, 37.0, 0.9), (37.0, 45.0, 0.9)]).mirrored().flat(0.4, DARK),
        stroke(&[(24.0, 30.0, 1.6), (36.0, 32.0, 3.4), (47.0, 42.0, 2.6)])
            .mirrored()
            .domed(3.0, SKIN)
            .dyed(green),
        // A long hooked nose.
        mixed(&[
            (46.5, 36.0, false), (53.5, 36.0, false), (55.5, 49.0, false), (60.0, 57.0, false),
            (54.0, 59.0, false), (50.0, 68.0, true), (46.0, 59.0, false), (40.0, 57.0, false),
            (44.5, 49.0, false),
        ])
        .domed(6.0, SKIN)
        .dyed([98, 108, 50]),
        oval(44.8, 57.4, 1.6, 1.1).mirrored().hole(),
        // Creases over the brow.
        stroke(&[(40.0, 24.0, 0.3), (50.0, 27.0, 1.0), (60.0, 24.0, 0.3)]).cut(),
        disc(62.0, 24.0, 2.2).domed(2.0, SKIN).dyed(green),
    ]);
    pieces
}

/// An Orc: a heavy jaw, and the tusks up out of it.
pub fn orc() -> Vec<Piece> {
    let hide = [92, 94, 68];
    let head = || {
        soft(&[
            (50.0, 12.0), (64.0, 15.0), (72.0, 28.0), (75.0, 44.0), (83.0, 60.0), (81.0, 78.0),
            (66.0, 90.0), (50.0, 92.0), (34.0, 90.0), (19.0, 78.0), (17.0, 60.0), (25.0, 44.0),
            (28.0, 28.0), (36.0, 15.0),
        ])
    };
    vec![
        // A black topknot, bound.
        stroke(&[(50.0, 16.0, 5.0), (54.0, 7.0, 5.4), (70.0, 5.0, 4.4), (82.0, 15.0, 0.6)])
            .ridged(HAIR)
            .dyed([58, 50, 42]),
        // Ears, torn and folded back.
        mixed(&[
            (28.0, 34.0, false), (16.0, 30.0, false), (6.0, 24.0, true), (9.0, 38.0, false),
            (17.0, 49.0, false), (26.0, 53.0, false),
        ])
        .mirrored()
        .domed(4.0, SKIN)
        .dyed(hide)
        .shaded(0.65),
        head().domed(16.0, SKIN).dyed(hide),
        soft(&[(62.0, 12.0), (80.0, 34.0), (90.0, 66.0), (68.0, 94.0), (62.0, 72.0), (66.0, 44.0)])
            .within(head())
            .shadow(13.0),
        stroke(&[(43.0, 15.0, 2.4), (50.0, 17.0, 3.0), (57.0, 15.0, 2.4)]).domed(2.6, LEATHER),
        // Small eyes, deep under one brow.
        mixed(&[
            (28.0, 39.0, true), (38.0, 40.0, false), (45.0, 47.0, true), (36.0, 49.5, false),
            (29.0, 46.0, false),
        ])
        .mirrored()
        .hole(),
        oval(37.5, 44.8, 2.4, 1.6).mirrored().lit(RAGE),
        stroke(&[(24.0, 38.0, 2.6), (35.0, 36.0, 5.0), (50.0, 43.0, 4.6)])
            .mirrored()
            .domed(5.0, SKIN)
            .dyed(hide)
            .shaded(1.05),
        // Cheekbones.
        stroke(&[(24.0, 53.0, 2.0), (33.0, 57.0, 4.0), (42.0, 62.0, 1.4)])
            .mirrored()
            .domed(4.0, SKIN)
            .dyed(hide),
        // A flat broken nose.
        soft(&[
            (45.0, 44.0), (55.0, 44.0), (56.0, 53.0), (61.0, 59.0), (57.0, 63.5), (50.0, 62.0),
            (43.0, 63.5), (39.0, 59.0), (44.0, 53.0),
        ])
        .domed(6.0, SKIN)
        .dyed([104, 100, 72]),
        oval(45.0, 60.6, 2.4, 1.6).mirrored().hole(),
        // The mouth, turned down round the tusks.
        soft(&[
            (28.0, 77.0), (36.0, 70.0), (50.0, 67.5), (64.0, 70.0), (72.0, 77.0), (60.0, 76.5),
            (50.0, 74.5), (40.0, 76.5),
        ])
        .hole(),
        // The jaw thrust out under it.
        soft(&[
            (24.0, 80.0), (36.0, 78.5), (50.0, 76.5), (64.0, 78.5), (76.0, 80.0), (66.0, 91.0),
            (50.0, 93.5), (34.0, 91.0),
        ])
        .domed(7.0, SKIN)
        .dyed(hide)
        .shaded(0.85),
        stroke(&[(50.0, 82.0, 0.4), (50.0, 88.0, 1.4), (50.0, 92.0, 0.3)]).cut(),
        stroke(&[(43.5, 78.0, 2.4), (43.6, 71.0, 1.4)]).mirrored().domed(2.0, BONE).shaded(0.8),
        stroke(&[(33.5, 82.0, 5.0), (29.0, 70.0, 4.2), (28.0, 59.0, 2.8), (31.5, 49.0, 0.4)])
            .mirrored()
            .domed(4.4, BONE),
        stroke(&[(27.0, 77.0, 2.0), (33.0, 79.0, 2.4), (39.5, 77.5, 2.0)])
            .mirrored()
            .domed(2.2, BRASS),
        // An old scar down through the brow.
        stroke(&[(33.0, 20.0, 0.3), (37.0, 31.0, 1.3), (35.0, 43.0, 0.3)]).cut(),
    ]
}
