//! The signs on the info tiles, and those of the two rests.

use crate::relief::*;

/// Experience: a four-pointed star of old brass.
pub fn star() -> Vec<Piece> {
    vec![
        plate(&[
            (76.0, 24.0), (68.0, 50.0), (76.0, 76.0), (50.0, 68.0), (24.0, 76.0), (32.0, 50.0),
            (24.0, 24.0), (50.0, 32.0),
        ])
        .ridged(BRASS)
        .shaded(0.8),
        plate(&[
            (50.0, 2.0), (63.0, 37.0), (98.0, 50.0), (63.0, 63.0), (50.0, 98.0), (37.0, 63.0),
            (2.0, 50.0), (37.0, 37.0),
        ])
        .ridged(BRASS)
        .shaded(1.4),
    ]
}

/// Health: a heart, wet and dark.
pub fn heart() -> Vec<Piece> {
    vec![
        mixed(&[
            (50.0, 24.0, true), (60.0, 11.0, false), (78.0, 8.0, false), (93.0, 20.0, false),
            (95.0, 40.0, false), (84.0, 62.0, false), (66.0, 82.0, false), (47.0, 95.0, true),
            (28.0, 78.0, false), (13.0, 60.0, false), (5.0, 40.0, false), (7.0, 20.0, false),
            (22.0, 8.0, false), (40.0, 11.0, false),
        ])
        .domed(26.0, BLOOD)
        .shaded(0.9),
        stroke(&[(50.0, 18.0, 4.0), (53.0, 34.0, 2.8), (47.0, 52.0, 0.3)]).cut(),
        stroke(&[(20.0, 26.0, 0.4), (17.0, 37.0, 3.2), (22.0, 50.0, 0.4)])
            .domed(3.0, BLOOD)
            .dyed([190, 84, 70]),
    ]
}

/// Mana: a drop of cold light.
pub fn drop() -> Vec<Piece> {
    vec![
        mixed(&[
            (50.0, 3.0, true), (60.0, 24.0, false), (76.0, 44.0, false), (82.0, 66.0, false),
            (72.0, 87.0, false), (50.0, 96.0, false), (28.0, 87.0, false), (18.0, 66.0, false),
            (24.0, 44.0, false), (40.0, 24.0, false),
        ])
        .domed(20.0, ICE)
        .dyed([44, 78, 140]),
        disc(48.0, 65.0, 22.0).less(disc(39.0, 56.0, 22.0)).lit(FROST),
        stroke(&[(43.0, 32.0, 0.4), (34.0, 48.0, 2.8), (32.0, 60.0, 0.4)])
            .domed(2.8, ICE)
            .shaded(1.5),
    ]
}

/// Coin: two fat ones, one lying over the other.
pub fn coins() -> Vec<Piece> {
    vec![
        disc(67.0, 32.0, 29.0).domed(6.0, BRASS).shaded(1.0),
        disc(67.0, 32.0, 21.0).flat(1.0, BRASS).shaded(0.7),
        disc(41.0, 59.0, 40.0).cut(),
        disc(38.0, 62.0, 35.0).domed(6.0, BRASS).shaded(1.6),
        disc(38.0, 62.0, 25.0).cut(),
        disc(38.0, 62.0, 25.0).flat(1.0, BRASS).shaded(0.9),
        plate(&[(38.0, 42.0), (54.0, 62.0), (38.0, 82.0), (22.0, 62.0)]).ridged(BRASS).shaded(1.7),
    ]
}

/// The short rest: a low fire on crossed logs, enough to sit by.
pub fn low_fire() -> Vec<Piece> {
    // A log leaning by `turn`, the pale cut of its near end down at the ground.
    let log = |turn: f32, x: f32, tone: f32| {
        [
            put(plate(&[(-42.0, -8.5), (42.0, -8.5), (42.0, 8.5), (-42.0, 8.5)]), turn, (x, 74.0))
                .domed(8.0, WOOD)
                .shaded(tone),
            put(oval(-42.0, 0.0, 5.0, 8.5), turn, (x, 74.0))
                .domed(2.0, HIDE)
                .dyed([176, 132, 84])
                .shaded(1.2),
        ]
    };
    let mut pieces = Vec::from(log(198.0, 48.0, 0.8));
    pieces.push(fire(50.0, 75.0, 70.0, 15.0, 16));
    pieces.extend(log(-18.0, 52.0, 1.0));
    pieces
}

/// The long rest: the moon and a star, a night slept through.
pub fn night() -> Vec<Piece> {
    vec![
        // Paler than bone, to part it from the brass.
        disc(48.0, 52.0, 43.0)
            .less(disc(70.0, 31.0, 36.0))
            .domed(8.0, BONE)
            .dyed([164, 156, 134])
            .shaded(1.1),
        // Craters: two broad, one of them broken into by a lesser, and two small.
        disc(23.0, 51.0, 8.0).and(disc(29.0, 59.0, 4.4)).cut(),
        disc(46.0, 79.0, 6.8).cut(),
        disc(21.0, 33.0, 2.8).cut(),
        disc(66.0, 80.0, 3.0).cut(),
        plate(&[
            (74.5, 5.0), (82.0, 19.5), (96.5, 27.0), (82.0, 34.5), (74.5, 49.0), (67.0, 34.5),
            (52.5, 27.0), (67.0, 19.5),
        ])
        .ridged(BRASS)
        .shaded(1.5),
    ]
}
