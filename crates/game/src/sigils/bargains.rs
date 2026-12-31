//! The sigils of what is found and struck in the dungeon and trained by
//! nobody: a relic's, and an altar's bargain's.

use crate::relief::*;

/// A cut stone, lit from inside, in a broken brass setting.
pub fn relic() -> Vec<Piece> {
    vec![
        // The setting: a ring with a piece out of it, and four claws.
        hoop(50.0, 52.0, 41.0, 41.0, 8.0)
            .less(plate(&[(66.0, 2.0), (99.0, 2.0), (99.0, 40.0), (70.0, 30.0)]))
            .domed(4.0, BRASS),
        stroke(&[(50.0, 97.0, 5.0), (50.0, 82.0, 3.0)])
            .and(stroke(&[(5.0, 52.0, 5.0), (24.0, 52.0, 3.0)]))
            .and(stroke(&[(95.0, 52.0, 5.0), (76.0, 52.0, 3.0)]))
            .domed(3.0, BRASS)
            .shaded(1.2),
        // The stone, and the four faces the light comes through.
        plate(&[(50.0, 7.0), (75.0, 38.0), (68.0, 72.0), (50.0, 90.0), (32.0, 72.0), (25.0, 38.0)])
            .domed(7.0, DARK),
        plate(&[(49.0, 14.0), (49.0, 40.0), (31.0, 38.0)]).lit(SOUL),
        plate(&[(52.0, 14.0), (70.0, 38.0), (52.0, 40.0)]).lit(SOUL),
        plate(&[(31.0, 43.0), (49.0, 45.0), (49.0, 82.0), (36.0, 69.0)]).lit(SOUL),
        plate(&[(52.0, 45.0), (69.0, 43.0), (64.0, 69.0), (52.0, 82.0)]).lit(SOUL),
    ]
}

/// A stone altar with a fire burning on it and blood down its face.
pub fn bargain() -> Vec<Piece> {
    vec![
        fire(50.0, 47.0, 42.0, 32.0, 7),
        // The block, its foot and its slab.
        plate(&[(24.0, 56.0), (76.0, 56.0), (72.0, 86.0), (28.0, 86.0)]).domed(5.0, STONE).shaded(0.8),
        plate(&[(17.0, 84.0), (83.0, 84.0), (88.0, 96.0), (12.0, 96.0)]).domed(4.0, STONE),
        plate(&[(9.0, 45.0), (91.0, 45.0), (86.0, 58.0), (14.0, 58.0)]).domed(4.0, STONE).shaded(1.2),
        stroke(&[(40.0, 47.0, 4.0), (41.0, 66.0, 3.0), (40.0, 76.0, 3.6)])
            .and(stroke(&[(57.0, 47.0, 3.6), (57.0, 62.0, 2.6), (58.0, 69.0, 3.2)]))
            .domed(2.0, BLOOD),
    ]
}
