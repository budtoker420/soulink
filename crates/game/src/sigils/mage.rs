//! The Mage's emblem, and the sigils of the skills, the perks, the
//! passive and the traits.

use crate::relief::*;

/// A spike standing on (`x`, `y`), `half` as wide, its point at `tip`.
fn spike(x: f32, y: f32, half: f32, tip: (f32, f32)) -> Shape {
    let (dx, dy) = (tip.0 - x, tip.1 - y);
    let long = dx.hypot(dy);
    let (ax, ay) = (-dy / long * half, dx / long * half);
    let (sx, sy) = (x + dx * 0.55, y + dy * 0.55);
    plate(&[
        (x - ax * 0.8, y - ay * 0.8),
        (sx - ax, sy - ay),
        tip,
        (sx + ax, sy + ay),
        (x + ax * 0.8, y + ay * 0.8),
    ])
}

/// A single open eye of old bone, held on a rayed brass ring, old and
/// unblinking. Its iris is a cut crystal, awake with one cold light.
pub fn emblem() -> Vec<Piece> {
    let ray = |angle: f32, long: f32, half: f32| {
        plate(&[
            (50.0 - half, 19.0), (50.0, 50.0 - long), (50.0 + half, 19.0), (50.0, 30.0),
        ])
        .turned(angle, 50.0, 50.0)
    };
    // A stone or a ring with `n` sides, `r` to its corners.
    let cut = |n: u32, r: f32, turn: f32| {
        let points: Vec<_> = (0..n)
            .map(|i| {
                let a = (i as f32 * 360.0 / n as f32 + turn).to_radians();
                (50.0 + r * a.sin(), 50.5 - r * a.cos())
            })
            .collect();
        plate(&points)
    };
    vec![
        // The plate and the ring that hold it, the short rays under the ring
        // and the long over.
        disc(50.0, 50.0, 35.0).flat(1.0, IRON).shaded(0.6),
        ray(21.0, 46.5, 5.2)
            .and(ray(64.0, 50.0, 5.2))
            .and(ray(116.0, 50.0, 5.2))
            .and(ray(159.0, 46.5, 5.2))
            .mirrored()
            .ridged(BRASS)
            .shaded(0.7),
        cut(16, 38.0, 0.0).less(cut(16, 30.5, 0.0)).ridged(BRASS).shaded(0.85),
        ray(0.0, 48.5, 7.6)
            .and(ray(43.0, 57.5, 7.4))
            .and(ray(137.0, 57.5, 7.4))
            .and(ray(180.0, 48.5, 7.6))
            .mirrored()
            .ridged(BRASS)
            .shaded(1.2),
        // The ball, wet and dark in its socket, darker still in the corners.
        mixed(&[
            (5.0, 52.0, true), (24.0, 34.0, false), (50.0, 26.0, false), (76.0, 34.0, false),
            (95.0, 52.0, true), (76.0, 68.0, false), (50.0, 75.0, false), (24.0, 68.0, false),
        ])
        .flat(1.0, DARK),
        oval(50.0, 51.0, 43.0, 25.0)
            .domed(18.0, BLOOD)
            .dyed([104, 88, 62])
            .shaded(0.7),
        disc(8.0, 51.0, 24.0).mirrored().shadow(12.0),
        // The iris: cut crystal in a brass setting, a cold light in its pupil.
        disc(50.0, 50.5, 17.6).domed(2.6, BRASS).shaded(0.8),
        disc(50.0, 50.5, 15.2).flat(1.0, DARK),
        plate(&[(50.0, 36.0), (55.6, 38.0), (52.0, 48.0), (48.0, 48.0), (44.4, 38.0)])
            .round(8, 50.0, 50.5)
            .ridged(ICE)
            .dyed([46, 62, 78])
            .shaded(0.8),
        cut(8, 8.0, 22.5).flat(1.0, DARK),
        cut(8, 8.0, 22.5).hole(),
        plate(&[(50.0, 45.6), (52.4, 50.5), (50.0, 55.4), (47.6, 50.5)]).lit(FROST).shaded(1.35),
        // The upper lid's shade on it.
        mixed(&[
            (8.0, 52.0, true), (26.0, 30.0, false), (50.0, 24.0, false), (74.0, 30.0, false),
            (92.0, 52.0, true), (72.0, 50.0, false), (50.0, 48.0, false), (28.0, 50.0, false),
        ])
        .shadow(9.0),
        // The lower lid, then the upper, the heavier, hung out over it.
        mixed(&[
            (3.0, 51.0, true), (15.0, 54.0, false), (32.0, 63.0, false), (50.0, 66.5, false),
            (68.0, 63.0, false), (85.0, 54.0, false), (97.0, 51.0, true), (80.0, 69.0, false),
            (50.0, 79.0, false), (20.0, 69.0, false),
        ])
        .ridged(BONE)
        .shaded(0.7),
        stroke(&[(14.0, 54.0, 0.6), (32.0, 64.0, 1.7), (50.0, 67.6, 2.1), (68.0, 64.0, 1.7),
            (86.0, 54.0, 0.6)])
        .domed(2.0, BONE)
        .shaded(0.9),
        mixed(&[
            (2.0, 53.0, true), (18.0, 34.0, false), (50.0, 20.0, false), (82.0, 34.0, false),
            (98.0, 53.0, true), (84.0, 49.0, false), (68.0, 40.5, false), (50.0, 37.0, false),
            (32.0, 40.5, false), (16.0, 49.0, false),
        ])
        .ridged(BONE),
        stroke(&[(7.0, 52.5, 0.6), (30.0, 40.0, 2.8), (50.0, 36.5, 3.6), (70.0, 40.0, 2.8),
            (93.0, 52.5, 0.6)])
        .domed(2.4, BONE)
        .shaded(1.15),
        // Cracks.
        jag(&[(64.0, 22.0, 1.8), (62.0, 28.0, 1.4), (66.0, 32.0, 1.0), (64.0, 38.0, 0.2)]).cut(),
        jag(&[(35.0, 67.0, 0.2), (33.0, 71.0, 1.1), (36.0, 78.0, 1.5)]).cut(),
    ]
}

/// A roofed well, the water far down in it the colour of mana.
pub fn deep_well() -> Vec<Piece> {
    let joint = |a: (f32, f32), b: (f32, f32)| stroke(&[(a.0, a.1, 0.9), (b.0, b.1, 0.9)]);
    vec![
        stroke(&[(20.0, 22.0, 3.8), (18.0, 62.0, 4.2)])
            .and(stroke(&[(80.0, 22.0, 3.8), (82.0, 62.0, 4.2)]))
            .domed(4.0, WOOD)
            .shaded(0.8),
        stroke(&[(12.0, 37.0, 3.0), (90.0, 37.0, 3.0)])
            .domed(3.0, WOOD)
            .shaded(0.7),
        stroke(&[(38.0, 37.0, 5.4), (62.0, 37.0, 5.4)]).domed(5.0, HIDE),
        stroke(&[(43.0, 32.0, 0.6), (45.0, 42.0, 0.6)])
            .and(stroke(&[(49.0, 32.0, 0.6), (51.0, 42.0, 0.6)]))
            .and(stroke(&[(55.0, 32.0, 0.6), (57.0, 42.0, 0.6)]))
            .cut(),
        plate(&[(50.0, 3.0), (97.0, 25.0), (90.0, 35.0), (50.0, 16.0)])
            .flat(1.6, WOOD)
            .shaded(0.6),
        plate(&[(50.0, 3.0), (3.0, 25.0), (10.0, 35.0), (50.0, 16.0)]).flat(1.6, WOOD),
        joint((35.0, 9.0), (38.0, 23.0))
            .and(joint((21.0, 15.0), (25.0, 30.0)))
            .and(joint((66.0, 9.0), (63.0, 23.0)))
            .and(joint((80.0, 15.0), (76.0, 30.0)))
            .cut(),
        // The shaft, and the ring of stones round its mouth.
        mixed(&[
            (12.0, 62.0, true), (15.0, 88.0, false), (31.0, 95.0, false), (50.0, 97.0, false),
            (69.0, 95.0, false), (85.0, 88.0, false), (88.0, 62.0, true),
        ])
        .domed(9.0, STONE)
        .shaded(0.7),
        stroke(&[(12.0, 81.0, 0.9), (32.0, 87.0, 0.9), (50.0, 88.5, 0.9), (68.0, 87.0, 0.9),
            (88.0, 81.0, 0.9)])
            .and(joint((29.0, 86.0), (30.0, 97.0)))
            .and(joint((54.0, 88.0), (54.0, 98.0)))
            .and(joint((72.0, 85.0), (71.0, 96.0)))
            .and(joint((41.0, 76.0), (41.0, 88.0)))
            .and(joint((65.0, 75.0), (65.0, 87.0)))
            .and(joint((21.0, 72.0), (21.0, 84.0)))
            .cut(),
        oval(50.0, 62.0, 43.0, 15.5).domed(4.0, STONE).shaded(1.15),
        oval(50.0, 62.0, 32.0, 9.6).flat(1.0, DARK),
        oval(50.0, 65.0, 26.0, 5.6).lit(FROST),
        joint((50.0, 71.0), (51.0, 79.0))
            .and(joint((27.0, 68.0), (22.0, 75.0)))
            .and(joint((73.0, 68.0), (79.0, 75.0)))
            .and(joint((5.0, 61.0), (18.0, 62.0)))
            .and(joint((82.0, 62.0), (95.0, 61.0)))
            .and(joint((32.0, 47.0), (35.0, 54.0)))
            .and(joint((66.0, 47.0), (64.0, 54.0)))
            .cut(),
        stroke(&[(50.0, 41.0, 1.8), (50.0, 62.0, 1.8)]).domed(1.8, BONE).shaded(0.7),
    ]
}

/// A stone face in profile, and its tongue a forked lick of cold light.
pub fn quick_tongue() -> Vec<Piece> {
    vec![
        mixed(&[
            (30.0, 5.0, false), (48.0, 8.0, false), (57.0, 20.0, false), (59.0, 32.0, false),
            (57.0, 38.0, false), (68.0, 53.0, true), (59.0, 56.0, true), (66.0, 63.0, false),
            (60.0, 67.0, false), (42.0, 69.0, true), (57.0, 77.0, false), (62.0, 81.0, false),
            (58.0, 85.0, true), (58.0, 94.0, false), (46.0, 95.0, false), (30.0, 87.0, true),
            (28.0, 96.0, true), (10.0, 92.0, true), (14.0, 74.0, false), (5.0, 52.0, false),
            (6.0, 26.0, false), (16.0, 10.0, false),
        ])
        .domed(10.0, STONE),
        soft(&[
            (28.0, 48.0), (40.0, 58.0), (38.0, 70.0), (46.0, 80.0), (40.0, 90.0), (28.0, 80.0),
            (20.0, 62.0),
        ])
        .shadow(9.0),
        // A deep eye under a hard brow.
        soft(&[(38.0, 37.0), (50.0, 36.0), (55.0, 41.0), (48.0, 46.0), (39.0, 44.0)]).hole(),
        stroke(&[(32.0, 36.0, 1.6), (46.0, 32.0, 3.6), (59.0, 35.0, 2.8)]).domed(3.4, STONE),
        stroke(&[(55.0, 50.0, 0.4), (51.0, 56.0, 1.0), (47.0, 63.0, 0.3)]).cut(),
        // The circlet it was carved in.
        stroke(&[(4.0, 32.0, 3.0), (24.0, 25.0, 3.8), (44.0, 21.0, 3.8), (59.0, 22.0, 3.0)])
            .domed(3.6, BRASS),
        soft(&[(15.0, 43.0), (22.0, 41.0), (26.0, 47.0), (21.0, 57.0), (15.0, 55.0)])
            .domed(3.0, STONE)
            .shaded(1.1),
        soft(&[(18.0, 46.0), (22.0, 46.0), (21.0, 52.0), (18.0, 52.0)]).cut(),
        jag(&[(26.0, 3.0, 2.0), (30.0, 11.0, 1.5), (24.0, 18.0, 1.0), (27.0, 23.0, 0.2)]).cut(),
        jag(&[(8.0, 74.0, 0.3), (17.0, 70.0, 1.4), (22.0, 77.0, 1.2), (31.0, 76.0, 0.2)]).cut(),
        stroke(&[
            (46.0, 71.0, 1.5), (62.0, 73.0, 4.6), (77.0, 68.0, 5.0), (84.0, 56.0, 4.0),
            (94.0, 48.0, 0.3),
        ])
        .and(stroke(&[(74.0, 69.0, 4.0), (86.0, 66.0, 3.4), (96.0, 70.0, 0.3)]))
        .lit(FROST),
    ]
}

/// A spring bursting up out of its basin.
pub fn wellspring() -> Vec<Piece> {
    vec![
        plate(&[(41.0, 78.0), (59.0, 78.0), (61.0, 88.0), (71.0, 96.0), (29.0, 96.0), (39.0, 88.0)])
            .domed(5.0, STONE)
            .shaded(0.7),
        mixed(&[
            (5.0, 64.0, true), (95.0, 64.0, true), (84.0, 78.0, false), (62.0, 86.0, false),
            (38.0, 86.0, false), (16.0, 78.0, false),
        ])
        .domed(9.0, STONE)
        .shaded(0.8),
        stroke(&[(29.0, 73.0, 0.5), (32.0, 79.0, 1.0), (40.0, 85.0, 0.4)])
            .mirrored()
            .and(stroke(&[(50.0, 75.0, 0.6), (50.0, 87.0, 0.8)]))
            .cut(),
        oval(50.0, 64.0, 47.0, 10.5).domed(3.4, STONE).shaded(1.15),
        oval(50.0, 63.0, 38.0, 6.4).flat(1.0, DARK),
        oval(50.0, 64.0, 35.0, 4.8).lit(FROST).shaded(0.75),
        // Each tongue of it breaks and curls over at its own height.
        stroke(&[
            (59.0, 64.0, 5.0), (65.0, 46.0, 5.6), (77.0, 33.0, 5.0), (90.0, 37.0, 3.6),
            (90.0, 48.0, 0.3),
        ])
        .ridged(ICE)
        .shaded(0.8),
        stroke(&[
            (41.0, 64.0, 5.0), (35.0, 45.0, 6.0), (23.0, 29.0, 5.6), (8.0, 33.0, 4.0),
            (9.0, 46.0, 0.3),
        ])
        .ridged(ICE),
        stroke(&[
            (50.0, 66.0, 10.0), (47.0, 42.0, 8.6), (50.0, 22.0, 7.6), (63.0, 8.0, 6.0),
            (77.0, 13.0, 4.0), (74.0, 23.0, 0.3),
        ])
        .ridged(ICE)
        .shaded(1.1),
        stroke(&[(50.0, 66.0, 4.6), (46.5, 44.0, 3.4), (49.0, 24.0, 2.0), (58.0, 12.0, 0.3)])
            .lit(FROST),
        disc(32.0, 13.0, 3.6)
            .and(disc(24.0, 48.0, 3.0))
            .and(disc(86.0, 22.0, 3.0))
            .domed(3.0, ICE),
    ]
}

/// A ragged star of ice with a cold light at its heart, held in the brass
/// claw of a staff.
pub fn arcane_mastery() -> Vec<Piece> {
    let point = |angle: f32, long: f32, half: f32| {
        plate(&[
            (50.0 - half, 32.0), (50.0, 40.0 - long), (50.0 + half, 32.0), (50.0, 48.0),
        ])
        .turned(angle, 50.0, 40.0)
    };
    vec![
        stroke(&[(50.0, 76.0, 5.4), (50.0, 91.0, 5.0)]).domed(5.0, WOOD),
        stroke(&[(50.0, 80.0, 6.0), (50.0, 58.0, 5.0)]).domed(4.0, BRASS).shaded(0.45),
        point(40.0, 32.0, 9.0)
            .and(point(112.0, 35.0, 9.0))
            .and(point(248.0, 35.0, 9.0))
            .and(point(322.0, 35.0, 9.0))
            .ridged(ICE)
            .shaded(0.6),
        point(4.0, 38.0, 10.5)
            .and(point(76.0, 46.0, 9.5))
            .and(point(284.0, 45.0, 9.5))
            .and(point(150.0, 33.0, 9.5))
            .and(point(210.0, 33.0, 9.5))
            .ridged(ICE)
            .shaded(1.05),
        plate(&[
            (50.0, 29.0), (57.0, 35.0), (61.0, 41.0), (55.0, 47.0), (50.0, 52.0), (43.0, 47.0),
            (39.0, 40.0), (44.0, 35.0),
        ])
        .lit(FROST),
        // The claw, its tips shut on the ice.
        stroke(&[
            (46.0, 86.0, 5.0), (27.0, 78.0, 6.0), (17.0, 60.0, 5.0), (22.0, 47.0, 3.4),
            (35.0, 45.0, 0.4),
        ])
        .mirrored()
        .domed(4.6, BRASS),
        plate(&[(39.0, 80.0), (61.0, 80.0), (57.0, 93.0), (43.0, 93.0)]).domed(4.0, BRASS),
        stroke(&[(43.0, 86.5, 0.8), (57.0, 86.5, 0.8)]).cut(),
    ]
}

/// A staff struck on the flags, and a ring of ice breaking up out of them
/// all round it.
pub fn nova() -> Vec<Piece> {
    vec![
        soft(&[
            (6.0, 72.0), (16.0, 56.0), (38.0, 50.0), (64.0, 50.0), (86.0, 57.0), (95.0, 73.0),
            (84.0, 88.0), (60.0, 95.0), (36.0, 95.0), (14.0, 87.0),
        ])
        .flat(2.0, STONE)
        .shaded(0.5),
        spike(36.0, 60.0, 5.0, (29.0, 27.0))
            .and(spike(64.0, 60.0, 5.0, (72.0, 25.0)))
            .ridged(ICE)
            .shaded(0.6),
        hoop(50.0, 72.0, 37.0, 17.0, 8.0).lit(FROST),
        jag(&[(50.0, 72.0, 1.6), (38.0, 80.0, 1.2), (34.0, 92.0, 0.4)])
            .and(jag(&[(50.0, 72.0, 1.6), (62.0, 82.0, 1.2), (72.0, 86.0, 0.3)]))
            .and(jag(&[(50.0, 72.0, 1.6), (34.0, 70.0, 1.0), (24.0, 73.0, 0.3)]))
            .and(jag(&[(50.0, 72.0, 1.6), (66.0, 70.0, 1.0), (76.0, 73.0, 0.3)]))
            .cut(),
        stroke(&[(51.0, 20.0, 3.4), (50.0, 74.0, 3.4)]).domed(3.4, WOOD),
        stroke(&[(43.0, 22.0, 1.0), (41.0, 12.0, 3.0), (50.0, 4.0, 3.0), (59.0, 11.0, 3.0),
            (57.0, 18.0, 0.6)])
            .domed(3.0, BRASS),
        disc(50.0, 13.0, 3.8).lit(FROST),
        stroke(&[(46.0, 26.0, 2.0), (55.0, 26.0, 2.0)])
            .and(stroke(&[(46.0, 71.0, 2.2), (54.0, 71.0, 2.2)]))
            .domed(2.0, BRASS),
        spike(20.0, 72.0, 6.0, (5.0, 34.0))
            .and(spike(80.0, 72.0, 6.0, (95.0, 36.0)))
            .ridged(ICE),
        spike(31.0, 86.0, 5.4, (18.0, 56.0))
            .and(spike(70.0, 86.0, 5.4, (83.0, 57.0)))
            .ridged(ICE)
            .shaded(1.15),
        spike(44.0, 92.0, 5.0, (37.0, 68.0))
            .and(spike(58.0, 92.0, 4.6, (64.0, 71.0)))
            .ridged(ICE)
            .shaded(1.2),
    ]
}

/// Someone cloaked, striding out of a rent in the air with the cloak still
/// in it.
pub fn blink() -> Vec<Piece> {
    vec![
        mixed(&[
            (30.0, 3.0, true), (39.0, 22.0, false), (47.0, 48.0, false), (41.0, 76.0, false),
            (31.0, 97.0, true), (21.0, 78.0, false), (15.0, 52.0, false), (21.0, 24.0, false),
        ])
        .lit(FROST),
        spike(20.0, 32.0, 3.0, (4.0, 23.0))
            .and(spike(18.0, 54.0, 3.4, (3.0, 55.0)))
            .and(spike(21.0, 75.0, 3.0, (6.0, 86.0)))
            .lit(FROST),
        stroke(&[(62.0, 66.0, 8.0), (73.0, 80.0, 6.0), (73.0, 91.0, 4.6)])
            .domed(5.0, LEATHER)
            .shaded(0.8),
        mixed(&[
            (67.0, 88.0, false), (78.0, 87.0, false), (91.0, 94.0, false), (90.0, 97.0, true),
            (67.0, 97.0, true),
        ])
        .domed(3.0, LEATHER),
        // The cloak, blown back into the light.
        mixed(&[
            (52.0, 22.0, false), (70.0, 28.0, false), (80.0, 44.0, false), (78.0, 62.0, false),
            (76.0, 84.0, true), (66.0, 74.0, true), (61.0, 92.0, true), (52.0, 79.0, true),
            (44.0, 95.0, true), (39.0, 78.0, true), (26.0, 88.0, true), (31.0, 66.0, false),
            (37.0, 44.0, false), (42.0, 28.0, false),
        ])
        .domed(7.0, CLOTH)
        .shaded(0.62),
        stroke(&[(50.0, 32.0, 0.4), (44.0, 56.0, 3.0), (34.0, 78.0, 2.0), (28.0, 86.0, 0.4)])
            .and(stroke(&[(58.0, 34.0, 0.4), (55.0, 56.0, 3.2), (46.0, 90.0, 0.6)]))
            .and(stroke(&[(70.0, 56.0, 0.4), (68.0, 68.0, 2.4), (62.0, 88.0, 0.6)]))
            .ridged(CLOTH)
            .shaded(0.95)
            .inlaid(),
        // The hood, its peak dragged after it.
        mixed(&[
            (40.0, 4.0, true), (58.0, 4.0, false), (71.0, 11.0, false), (77.0, 25.0, true),
            (71.0, 34.0, false), (59.0, 37.0, false), (48.0, 31.0, false), (47.0, 17.0, false),
        ])
        .domed(7.0, CLOTH)
        .shaded(0.8),
        mixed(&[
            (66.0, 12.0, false), (74.0, 19.0, false), (75.0, 26.0, false), (69.0, 31.0, false),
            (62.0, 27.0, false), (61.0, 18.0, false),
        ])
        .hole(),
        stroke(&[(48.0, 9.0, 0.3), (54.0, 18.0, 1.4), (55.0, 34.0, 0.4)]).cut(),
        // The staff goes before.
        stroke(&[(92.0, 15.0, 3.0), (89.0, 56.0, 3.2), (86.0, 84.0, 2.8)]).domed(3.0, WOOD),
        stroke(&[(60.0, 47.0, 7.0), (74.0, 56.0, 6.4), (85.0, 51.0, 5.4)])
            .domed(5.0, CLOTH)
            .shaded(0.75),
        stroke(&[(87.0, 47.0, 3.4), (90.0, 52.0, 3.4)]).domed(3.0, SKIN).shaded(0.7),
        plate(&[(92.0, 3.0), (97.0, 12.0), (92.0, 21.0), (87.0, 12.0)]).ridged(BRASS),
    ]
}

/// A great book lying open, its spine cracked and its leaves coming loose.
pub fn cracked_the_books() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(-7.0, 50.0, 50.0);
    let line = |x: f32, y: f32, long: f32| stroke(&[(x, y, 1.0), (x + long, y + 0.8, 1.0)]);
    vec![
        lean(plate(&[
            (8.0, 23.0), (45.0, 20.0), (50.0, 24.0), (55.0, 20.0), (92.0, 23.0), (92.0, 83.0),
            (55.0, 87.0), (50.0, 91.0), (45.0, 87.0), (8.0, 83.0),
        ]))
        .domed(4.0, LEATHER),
        // A leaf that has had enough.
        plate(&[(66.0, 8.0), (91.0, 17.0), (80.0, 48.0), (56.0, 40.0)])
            .flat(1.0, PAPER)
            .shaded(0.6),
        // The leaves under, then the two it lies open at.
        lean(plate(&[(10.0, 26.0), (48.0, 23.0), (48.0, 85.0), (10.0, 81.0)]))
            .flat(1.0, PAPER)
            .shaded(0.6),
        lean(plate(&[(90.0, 26.0), (52.0, 23.0), (52.0, 85.0), (90.0, 81.0)]))
            .flat(1.0, PAPER)
            .shaded(0.45),
        lean(mixed(&[
            (12.0, 21.0, true), (26.0, 15.0, false), (40.0, 16.0, false), (50.0, 23.0, true),
            (50.0, 82.0, true), (40.0, 75.0, false), (26.0, 73.0, false), (12.0, 77.0, true),
        ]))
        .domed(5.0, PAPER)
        .shaded(1.15),
        lean(mixed(&[
            (88.0, 21.0, true), (74.0, 15.0, false), (60.0, 16.0, false), (50.0, 23.0, true),
            (50.0, 82.0, true), (60.0, 75.0, false), (74.0, 73.0, false), (84.0, 76.0, true),
            (85.0, 69.0, true), (89.0, 65.0, true),
        ]))
        .domed(5.0, PAPER),
        lean(plate(&[(44.0, 18.0), (50.0, 23.0), (56.0, 18.0), (56.0, 78.0), (50.0, 82.0),
            (44.0, 78.0)]))
        .shadow(6.0),
        lean(
            [(18.0, 27.0, 24.0), (18.0, 35.0, 20.0), (18.0, 43.0, 25.0), (18.0, 51.0, 22.0),
                (18.0, 59.0, 25.0), (18.0, 67.0, 14.0), (59.0, 59.0, 22.0), (59.0, 67.0, 18.0)]
            .into_iter()
            .map(|(x, y, long)| line(x, y, long))
            .reduce(Shape::and)
            .expect("there are lines"),
        )
        .cut(),
        // What it was all in aid of.
        lean(
            disc(70.0, 39.0, 13.0)
                .less(disc(70.0, 39.0, 9.4))
                .and(plate(&[(70.0, 28.0), (78.0, 46.0), (62.0, 46.0)])
                    .less(plate(&[(70.0, 35.0), (74.0, 43.6), (66.0, 43.6)]))),
        )
        .lit(FROST),
        lean(plate(&[(6.0, 20.0), (19.0, 19.0), (7.0, 34.0)])
            .and(plate(&[(6.0, 86.0), (19.0, 85.5), (6.0, 71.0)]))
            .and(plate(&[(94.0, 86.0), (81.0, 86.0), (93.5, 71.0)])))
        .domed(2.6, BRASS),
        lean(stroke(&[(50.0, 78.0, 2.0), (47.0, 88.0, 2.8), (51.0, 95.0, 2.4)]))
            .ridged(CLOTH)
            .dyed([112, 24, 18]),
    ]
}

/// An iron gauntlet shut on a stroke of lightning.
pub fn powersurge() -> Vec<Piece> {
    let lean = |s: Shape| s.turned(14.0, 50.0, 50.0);
    let mut pieces = vec![
        lean(plate(&[
            (70.0, -2.0), (30.0, 21.0), (43.0, 25.0), (30.0, 42.0), (46.0, 70.0), (28.0, 77.0),
            (41.0, 81.0), (33.0, 103.0), (70.0, 73.0), (57.0, 69.0), (62.0, 30.0), (72.0, 15.0),
            (58.0, 13.0),
        ]))
        .lit(FROST),
        // The cuff flares, and the arm goes off behind.
        plate(&[(66.0, 52.0), (84.0, 58.0), (98.0, 76.0), (80.0, 95.0), (64.0, 80.0), (56.0, 66.0)])
            .domed(8.0, IRON),
        stroke(&[(77.0, 93.0, 3.4), (90.0, 86.0, 3.8), (96.0, 72.0, 3.4)]).domed(3.6, BRASS),
        lean(soft(&[
            (52.0, 32.0), (68.0, 32.0), (77.0, 44.0), (76.0, 60.0), (66.0, 68.0), (50.0, 68.0),
        ]))
        .domed(8.0, IRON)
        .shaded(0.8),
    ];
    // Little finger first, each lying over the last.
    for (y, from) in [(61.0, 33.0), (51.5, 29.5), (42.0, 28.5), (32.5, 31.0)] {
        let block = |a: f32, b: f32, half: f32| {
            lean(plate(&[
                (a + 3.0, y - half), (b - 3.0, y - half), (b, y - half + 3.0),
                (b, y + half - 3.0), (b - 3.0, y + half), (a + 3.0, y + half),
                (a, y + half - 3.0), (a, y - half + 3.0),
            ]))
        };
        pieces.extend([
            block(from, from + 18.0, 5.2).domed(4.0, IRON).shaded(1.15),
            block(from + 15.0, from + 33.0, 5.6).domed(4.0, STEEL).shaded(0.9),
            lean(disc(from + 38.0, y, 3.4)).domed(3.0, STEEL),
        ]);
    }
    pieces.extend([
        lean(stroke(&[(72.0, 60.0, 6.0), (62.0, 70.0, 6.0), (46.0, 69.0, 5.0)]))
            .domed(4.4, STEEL)
            .shaded(0.8),
        lean(stroke(&[(57.0, 63.0, 0.9), (58.0, 77.0, 0.9)])).cut(),
    ]);
    pieces
}

/// One candle kept burning, between two that were let go out.
pub fn believer() -> Vec<Piece> {
    const TALLOW: [u8; 3] = [150, 128, 88];
    let wax = |s: Shape, bevel: f32| s.domed(bevel, BONE).dyed(TALLOW);
    vec![
        oval(50.0, 86.0, 46.0, 10.5).domed(4.0, IRON).shaded(1.1),
        oval(50.0, 84.0, 39.0, 7.0).flat(1.0, IRON).shaded(0.5),
        stroke(&[(20.0, 58.0, 1.2), (22.0, 50.0, 1.2), (18.0, 46.0, 1.0)]).domed(1.2, IRON),
        stroke(&[(81.0, 68.0, 1.2), (80.0, 62.0, 1.2)]).domed(1.2, IRON),
        wax(plate(&[(10.0, 59.0), (31.0, 57.0), (33.0, 87.0), (9.0, 87.0)]), 8.0).shaded(0.6),
        wax(plate(&[(68.0, 70.0), (91.0, 68.0), (92.0, 87.0), (67.0, 88.0)]), 8.0).shaded(0.5),
        oval(20.5, 59.0, 9.0, 3.0).cut(),
        oval(79.5, 70.0, 10.0, 3.0).cut(),
        wax(
            mixed(&[
                (33.0, 36.0, false), (50.0, 41.0, false), (67.0, 35.0, false), (66.0, 60.0, false),
                (69.0, 84.0, false), (74.0, 91.0, false), (50.0, 94.0, false), (25.0, 91.0, false),
                (31.0, 82.0, false), (34.0, 60.0, false),
            ]),
            12.0,
        ),
        oval(50.0, 38.0, 14.0, 4.0).cut(),
        wax(
            stroke(&[(35.0, 38.0, 3.4), (32.0, 52.0, 3.6), (32.0, 67.0, 4.6)])
                .and(stroke(&[(45.0, 42.0, 2.6), (44.0, 52.0, 2.8), (44.5, 58.0, 3.8)]))
                .and(stroke(&[(62.0, 41.0, 3.2), (65.0, 56.0, 3.2), (65.0, 75.0, 4.6)])),
            3.4,
        )
        .shaded(1.15),
        fire(50.0, 37.0, 34.0, 10.0, 16),
        stroke(&[(50.0, 40.0, 1.6), (50.5, 33.0, 1.4), (49.0, 30.0, 1.0)]).flat(0.6, DARK),
    ]
}

/// A great crystal of ice snapped across, the cold light let out of the
/// break and the splinters flying from it.
pub fn shatter() -> Vec<Piece> {
    const COLD: [u8; 3] = [86, 122, 158];
    let high = |points: &[(f32, f32)], shade: f32| {
        let s = plate(points).moved(6.0, -3.0).turned(20.0, 50.0, 50.0);
        s.flat(1.4, ICE).dyed(COLD).shaded(shade)
    };
    let low = |points: &[(f32, f32)], shade: f32| {
        let s = plate(points).moved(-3.0, 3.0).turned(11.0, 50.0, 50.0);
        s.flat(1.4, ICE).dyed(COLD).shaded(shade)
    };
    vec![
        jag(&[(17.0, 45.0, 2.0), (32.0, 50.0, 6.0), (52.0, 48.0, 8.0), (72.0, 58.0, 6.0),
            (86.0, 57.0, 2.0)])
        .lit(FROST),
        // Three faces to each half, the last turned from the fire.
        high(&[(50.0, 0.0), (26.0, 19.0), (26.0, 46.0), (33.0, 52.0), (42.0, 42.0), (42.0, 21.0)],
            0.85),
        high(&[(50.0, 0.0), (42.0, 21.0), (42.0, 42.0), (49.0, 52.0), (60.0, 44.0), (60.0, 22.0)],
            1.5),
        high(&[(50.0, 0.0), (60.0, 22.0), (60.0, 44.0), (67.0, 50.0), (75.0, 40.0), (75.0, 19.0)],
            0.38),
        low(&[(26.0, 55.0), (33.0, 61.0), (42.0, 51.0), (42.0, 79.0), (50.0, 99.0), (26.0, 80.0)],
            0.75),
        low(&[(42.0, 51.0), (49.0, 61.0), (60.0, 53.0), (60.0, 78.0), (50.0, 99.0), (42.0, 79.0)],
            1.3),
        low(&[(60.0, 53.0), (67.0, 59.0), (75.0, 49.0), (75.0, 80.0), (50.0, 99.0), (60.0, 78.0)],
            0.33),
        // Splinters.
        spike(17.0, 40.0, 6.0, (3.0, 18.0))
            .and(spike(13.0, 54.0, 4.4, (3.0, 66.0)))
            .and(spike(87.0, 66.0, 6.0, (95.0, 88.0)))
            .and(spike(89.0, 51.0, 4.0, (97.0, 41.0)))
            .ridged(ICE)
            .dyed(COLD)
            .shaded(1.2),
    ]
}

/// A bust in dark glass, broken open at the temple, with mana where the
/// blood would be.
pub fn glass_skin() -> Vec<Piece> {
    const GLASS: [u8; 3] = [66, 84, 66];
    let glass = |s: Shape, bevel: f32| s.domed(bevel, ICE).dyed(GLASS);
    vec![
        glass(
            mixed(&[
                (33.0, 64.0, false), (67.0, 64.0, false), (70.0, 75.0, false), (89.0, 81.0, false),
                (96.0, 96.0, true), (4.0, 96.0, true), (11.0, 81.0, false), (30.0, 75.0, false),
            ]),
            8.0,
        )
        .shaded(0.8),
        // Shoulders draped, as the old busts are.
        stroke(&[(12.0, 82.0, 4.0), (32.0, 88.0, 5.0), (56.0, 95.0, 2.4)])
            .and(stroke(&[(29.0, 76.0, 3.0), (46.0, 86.0, 4.0), (70.0, 95.0, 2.4)]))
            .ridged(ICE)
            .dyed(GLASS),
        soft(&[(32.0, 58.0), (68.0, 58.0), (66.0, 76.0), (50.0, 82.0), (34.0, 76.0)]).shadow(7.0),
        glass(
            mixed(&[
                (50.0, 8.0, false), (68.0, 12.0, false), (76.0, 27.0, false), (75.0, 45.0, false),
                (72.0, 59.0, false), (60.0, 71.0, false), (50.0, 73.0, false), (40.0, 71.0, false),
                (28.0, 59.0, false), (25.0, 45.0, false), (24.0, 27.0, false), (32.0, 12.0, false),
            ]),
            12.0,
        ),
        soft(&[(60.0, 28.0), (80.0, 28.0), (76.0, 52.0), (62.0, 72.0), (55.0, 60.0)]).shadow(14.0),
        // Lids shut, and sunk.
        oval(38.0, 41.0, 8.0, 5.6).mirrored().shadow(5.0),
        glass(oval(38.0, 42.0, 6.0, 3.4).mirrored(), 3.0).shaded(0.8),
        stroke(&[(32.0, 43.0, 0.4), (38.0, 45.6, 1.2), (44.0, 43.0, 0.4)]).mirrored().cut(),
        glass(
            stroke(&[(27.0, 37.0, 1.8), (37.0, 33.6, 3.4), (47.0, 37.0, 2.6)]).mirrored(),
            3.0,
        )
        .shaded(1.2),
        glass(
            plate(&[(47.0, 32.0), (53.0, 32.0), (54.0, 47.0), (58.0, 54.0), (50.0, 58.0),
                (42.0, 54.0), (46.0, 47.0)]),
            4.0,
        )
        .shaded(1.2),
        stroke(&[(40.0, 63.6, 0.6), (50.0, 62.4, 1.5), (60.0, 63.6, 0.6)]).cut(),
        // Hair, combed forward.
        stroke(&[(26.0, 40.0, 1.0), (20.0, 26.0, 5.0), (30.0, 12.0, 5.4), (44.0, 6.0, 1.4)])
            .and(stroke(&[(30.0, 27.0, 0.6), (33.0, 17.0, 5.0), (46.0, 8.0, 4.4)]))
            .and(stroke(&[(40.0, 26.0, 0.6), (43.0, 16.0, 5.0), (56.0, 6.0, 4.0)]))
            .and(stroke(&[(50.0, 25.0, 0.6), (54.0, 15.0, 5.0), (66.0, 9.0, 3.4)]))
            .and(stroke(&[(74.0, 42.0, 1.0), (79.0, 28.0, 4.6), (74.0, 14.0, 3.0)]))
            .ridged(ICE)
            .dyed(GLASS)
            .shaded(0.95),
        // What is let out by the break.
        plate(&[
            (58.0, -2.0), (54.0, 11.0), (62.0, 17.0), (58.0, 27.0), (67.0, 30.0), (70.0, 40.0),
            (77.0, 33.0), (88.0, 34.0), (84.0, 4.0),
        ])
        .within(oval(50.0, 39.0, 28.0, 36.0))
        .lit(FROST)
        .inlaid(),
        jag(&[(66.0, 28.0, 2.2), (62.0, 40.0, 2.0), (68.0, 50.0, 1.9), (58.0, 60.0, 1.8),
            (62.0, 70.0, 1.6), (54.0, 82.0, 1.6), (60.0, 97.0, 1.2)])
            .and(jag(&[(54.0, 82.0, 1.4), (38.0, 84.0, 1.4), (24.0, 95.0, 0.6)]))
            .lit(FROST)
            .inlaid(),
        glass(plate(&[(87.0, 3.0), (97.0, 12.0), (92.0, 26.0), (83.0, 16.0)]), 2.0).shaded(1.2),
    ]
}

/// A bolt of ice in flight, and the same bolt again behind it.
pub fn echo() -> Vec<Piece> {
    let bolt = |x: f32, y: f32, k: f32, shade: f32| {
        // `k` as long and as broad, its point held where it is.
        let lay = move |s: Shape| s.moved(x, y).turned(-40.0, 50.0, 50.0);
        let at = move |px: f32, py: f32| (100.0 - (100.0 - px) * k, 50.0 + (py - 50.0) * k);
        let run = move |knots: &[(f32, f32, f32)]| {
            let knots: Vec<_> = knots
                .iter()
                .map(|&(px, py, wide)| (at(px, py).0, at(px, py).1, wide * k))
                .collect();
            stroke(&knots)
        };
        [
            lay(run(&[
                (-7.0, 48.0, 0.3), (14.0, 43.0, 5.6), (40.0, 48.0, 11.0), (60.0, 50.0, 13.0),
            ])
                .and(run(&[(2.0, 64.0, 0.3), (26.0, 60.0, 5.0), (52.0, 54.0, 9.0)])))
            .lit(FROST)
            .shaded(shade),
            lay(plate(&[
                at(100.0, 50.0), at(74.0, 36.0), at(48.0, 41.0), at(34.0, 50.0), at(48.0, 59.0),
                at(74.0, 64.0),
            ]))
            .ridged(ICE)
            .shaded(shade * 1.1),
        ]
    };
    let mut pieces = Vec::from(bolt(-7.0, 24.0, 0.76, 0.5));
    pieces.extend(bolt(4.0, -8.0, 1.0, 1.0));
    pieces
}

/// A heart torn from its place, and the lightning wrung out of it.
pub fn overchannel() -> Vec<Piece> {
    const FLESH: [u8; 3] = [104, 26, 20];
    vec![
        // The great vessels, cut short.
        stroke(&[(66.0, 42.0, 7.0), (71.0, 28.0, 6.0), (82.0, 22.0, 5.4)])
            .domed(5.6, BLOOD)
            .dyed([62, 24, 34]),
        stroke(&[(34.0, 40.0, 7.0), (31.0, 14.0, 6.6)])
            .domed(6.0, BLOOD)
            .dyed([62, 24, 34]),
        oval(31.0, 9.0, 4.6, 2.6).hole(),
        stroke(&[(48.0, 40.0, 8.5), (47.0, 22.0, 8.0), (57.0, 11.0, 7.4), (68.0, 13.0, 6.8)])
            .domed(7.0, BLOOD)
            .dyed([106, 34, 26]),
        oval(73.0, 13.0, 2.6, 4.6).turned(8.0, 73.0, 13.0).hole(),
        soft(&[
            (32.0, 31.0), (50.0, 32.0), (70.0, 33.0), (83.0, 47.0), (81.0, 66.0), (66.0, 84.0),
            (49.0, 96.0), (32.0, 86.0), (18.0, 68.0), (16.0, 46.0),
        ])
        .domed(16.0, BLOOD)
        .dyed(FLESH)
        .shaded(0.85),
        stroke(&[(24.0, 38.0, 4.0), (44.0, 41.0, 5.0), (62.0, 38.0, 4.0), (76.0, 44.0, 2.0)])
            .domed(4.4, BONE)
            .dyed([134, 82, 48]),
        stroke(&[(34.0, 44.0, 1.8), (28.0, 60.0, 1.6), (34.0, 76.0, 0.4)])
            .and(stroke(&[(28.0, 60.0, 1.4), (22.0, 68.0, 0.4)]))
            .and(stroke(&[(70.0, 44.0, 1.8), (74.0, 58.0, 1.4), (68.0, 74.0, 0.4)]))
            .domed(1.8, BLOOD)
            .dyed([56, 22, 36]),
        // Split, and it all coming out at once.
        plate(&[
            (47.0, 40.0), (58.0, 50.0), (53.0, 57.0), (62.0, 68.0), (50.0, 84.0), (49.0, 70.0),
            (40.0, 62.0), (47.0, 54.0),
        ])
        .hole(),
        jag(&[(48.0, 42.0, 1.4), (53.0, 51.0, 3.4), (47.0, 59.0, 3.6), (56.0, 69.0, 3.4),
            (51.0, 80.0, 0.6)])
            .and(jag(&[(56.0, 68.0, 3.4), (72.0, 73.0, 3.2), (76.0, 84.0, 2.8), (96.0, 92.0, 0.3)]))
            .and(jag(&[(47.0, 59.0, 3.4), (32.0, 56.0, 3.0), (23.0, 66.0, 2.8), (3.0, 60.0, 0.3)]))
            .and(jag(&[(53.0, 51.0, 3.0), (68.0, 48.0, 2.8), (78.0, 55.0, 2.4), (96.0, 44.0, 0.3)]))
            .lit(FROST),
    ]
}

/// The shape of someone gone, burnt on the wall where they stood, and a ring
/// of cold light opening from it.
pub fn afterimage() -> Vec<Piece> {
    let shade = || {
        mixed(&[
            (46.0, 13.0, true), (56.0, 19.0, false), (60.0, 30.0, false), (60.0, 38.0, false),
            (69.0, 45.0, false), (72.0, 58.0, true), (66.0, 60.0, true), (69.0, 78.0, false),
            (74.0, 92.0, true), (62.0, 88.0, true), (52.0, 93.0, true), (42.0, 88.0, true),
            (29.0, 92.0, true), (34.0, 74.0, false), (34.0, 58.0, false), (32.0, 46.0, false),
            (40.0, 38.0, false), (39.0, 28.0, false), (41.0, 19.0, false),
        ])
        .and(stroke(&[(73.0, 21.0, 2.6), (71.0, 56.0, 2.6), (73.0, 88.0, 2.4)]))
        .and(disc(73.0, 20.0, 5.0))
    };
    vec![
        plate(&[
            (12.0, 11.0), (38.0, 5.0), (52.0, 9.0), (85.0, 6.0), (90.0, 40.0), (86.0, 62.0),
            (91.0, 91.0), (60.0, 96.0), (36.0, 93.0), (10.0, 95.0), (13.0, 58.0), (8.0, 36.0),
        ])
        .flat(2.4, STONE),
        stroke(&[(8.0, 33.0, 0.9), (92.0, 30.0, 0.9)])
            .and(stroke(&[(10.0, 63.0, 0.9), (92.0, 66.0, 0.9)]))
            .and(stroke(&[(66.0, 5.0, 0.9), (67.0, 31.0, 0.9)]))
            .and(stroke(&[(30.0, 5.0, 0.9), (29.0, 32.0, 0.9)]))
            .and(stroke(&[(18.0, 33.0, 0.9), (17.0, 63.0, 0.9)]))
            .and(stroke(&[(81.0, 31.0, 0.9), (82.0, 65.0, 0.9)]))
            .and(stroke(&[(26.0, 64.0, 0.9), (26.0, 95.0, 0.9)]))
            .and(stroke(&[(80.0, 66.0, 0.9), (81.0, 95.0, 0.9)]))
            .cut(),
        soft(&[(50.0, 4.0), (82.0, 20.0), (90.0, 60.0), (74.0, 97.0), (26.0, 97.0), (10.0, 60.0),
            (18.0, 20.0)])
        .shadow(34.0),
        disc(50.0, 52.0, 45.0).less(disc(50.0, 52.0, 38.6)).lit(FROST),
        shade().flat(1.0, DARK),
        shade().hole(),
    ]
}

/// A flake of snow as heavy as iron, one of its arms snapped.
pub fn deep_freeze() -> Vec<Piece> {
    const COLD: [u8; 3] = [62, 102, 156];
    let lean = |s: Shape| s.turned(8.0, 50.0, 50.0);
    let barbs = |y: f32, out: f32, up: f32, half: f32| {
        plate(&[
            (50.0, y + half), (50.0, y - half), (50.0 - out, y - up - half),
            (50.0 - out - 3.0, y - up + half * 0.6),
        ])
        .mirrored()
    };
    let hexagon = |r: f32| {
        let (x, y) = (r * 0.866, r * 0.5);
        lean(plate(&[(50.0, 50.0 - r), (50.0 + x, 50.0 - y), (50.0 + x, 50.0 + y),
            (50.0, 50.0 + r), (50.0 - x, 50.0 + y), (50.0 - x, 50.0 - y)]))
    };
    vec![
        hexagon(27.0).flat(2.0, ICE).dyed(COLD).shaded(0.4),
        lean(barbs(28.0, 14.0, 11.0, 5.4).round(6, 50.0, 50.0))
            .ridged(ICE)
            .dyed(COLD)
            .shaded(0.75),
        lean(
            plate(&[(43.0, 50.0), (43.5, 17.0), (50.0, 3.0), (56.5, 17.0), (57.0, 50.0)])
                .round(6, 50.0, 50.0),
        )
        .ridged(ICE)
        .dyed(COLD),
        hexagon(18.0).domed(4.0, ICE).dyed(COLD),
        hexagon(11.0).lit(FROST),
        jag(&[(69.0, 26.0, 2.4), (76.0, 32.0, 1.8), (74.0, 40.0, 2.6)]).cut(),
        jag(&[(38.0, 60.0, 0.3), (33.0, 64.0, 1.4), (34.0, 70.0, 0.4)]).cut(),
    ]
}

/// A black thunderhead, and three bolts out of it at once into the rocks.
pub fn spellstorm() -> Vec<Piece> {
    const SLATE: [u8; 3] = [76, 82, 98];
    let bank = |puffs: &[(f32, f32, f32)]| {
        puffs
            .iter()
            .map(|&(x, y, r)| disc(x, y, r))
            .reduce(Shape::and)
            .expect("there are puffs")
    };
    vec![
        plate(&[
            (5.0, 97.0), (9.0, 87.0), (19.0, 83.0), (29.0, 90.0), (39.0, 84.0), (53.0, 87.0),
            (62.0, 91.0), (74.0, 82.0), (87.0, 85.0), (95.0, 97.0),
        ])
        .flat(2.4, STONE)
        .shaded(0.7),
        // The tower of it, then the shelf, then the low black belly.
        bank(&[(44.0, 20.0, 16.5), (66.0, 22.0, 14.0), (28.0, 28.0, 12.0)])
            .domed(15.0, SKIN)
            .dyed(SLATE)
            .shaded(0.8),
        bank(&[(17.0, 40.0, 13.5), (80.0, 36.0, 15.5), (56.0, 37.0, 13.0)])
            .domed(14.0, SKIN)
            .dyed(SLATE)
            .shaded(0.55),
        mixed(&[
            (6.0, 47.0, false), (22.0, 39.0, false), (36.0, 35.0, false), (52.0, 40.0, false),
            (68.0, 41.0, false), (82.0, 42.0, false), (95.0, 46.0, false), (84.0, 54.0, false),
            (66.0, 55.0, false), (48.0, 58.0, false), (30.0, 54.0, false), (14.0, 54.0, false),
        ])
        .domed(8.0, SKIN)
        .dyed(SLATE)
        .shaded(0.45),
        // It turns over on itself.
        arc(44.0, 21.0, 9.0, (170.0, 0.3), 1.5, (400.0, 0.3)).cut(),
        arc(80.0, 35.0, 8.0, (200.0, 0.3), 1.4, (410.0, 0.3)).cut(),
        arc(18.0, 39.0, 7.0, (150.0, 0.3), 1.3, (350.0, 0.3)).cut(),
        jag(&[(29.0, 45.0, 0.3), (25.0, 53.0, 4.6), (15.0, 68.0, 4.8), (27.0, 70.0, 4.2),
            (18.0, 88.0, 0.4)])
            .and(jag(&[(58.0, 42.0, 0.3), (53.0, 54.0, 5.8), (41.0, 71.0, 5.6), (55.0, 73.0, 5.0),
                (45.0, 92.0, 0.4)]))
            .and(jag(&[(83.0, 43.0, 0.3), (80.0, 52.0, 4.6), (72.0, 66.0, 4.8), (85.0, 69.0, 4.2),
                (79.0, 87.0, 0.4)]))
            .lit(FROST),
    ]
}

/// A bronze bowl of water without a breath on it, and one drop to send the
/// ring wide.
pub fn still_waters() -> Vec<Piece> {
    vec![
        plate(&[(34.0, 86.0), (66.0, 86.0), (70.0, 96.0), (30.0, 96.0)])
            .domed(4.0, BRASS)
            .shaded(0.6),
        mixed(&[
            (4.0, 58.0, true), (12.0, 76.0, false), (32.0, 89.0, false), (50.0, 91.0, false),
            (68.0, 89.0, false), (88.0, 76.0, false), (96.0, 58.0, true),
        ])
        .domed(9.0, BRASS)
        .shaded(0.75),
        oval(50.0, 57.0, 47.0, 21.0).domed(4.0, BRASS).shaded(1.15),
        oval(50.0, 57.0, 39.5, 15.6).flat(1.0, DARK),
        oval(50.0, 58.5, 37.0, 13.6).flat(2.0, CLOTH).dyed([26, 42, 62]),
        hoop(50.0, 58.5, 31.0, 11.0, 4.4).lit(FROST).shaded(0.7),
        hoop(50.0, 58.5, 17.0, 6.0, 4.6).lit(FROST),
        mixed(&[
            (50.0, 5.0, true), (56.0, 20.0, false), (59.0, 29.0, false), (50.0, 38.0, false),
            (41.0, 29.0, false), (44.0, 20.0, false),
        ])
        .domed(8.0, ICE),
        stroke(&[(46.0, 26.0, 0.6), (46.0, 30.0, 1.4), (49.0, 33.0, 0.6)]).lit(FROST),
        hoop(50.0, 80.0, 6.0, 6.0, 2.4).domed(2.0, BRASS),
    ]
}
