//! The sigils of what is found and struck in the dungeon and trained by
//! nobody: a relic's, and an altar's bargain's.

use crate::relief::*;

/// The light in a relic's stone, of the colour its name is written in
/// ([`crate::inventory_ui::RELIC`]).
const GARNET: Finish = light([160, 30, 86], [242, 146, 188]);

/// A cut stone, lit from inside, in the claws of a broken brass ring.
pub fn relic() -> Vec<Piece> {
    // Its outline, its flat top, and the faces between them.
    let (rim, top) = (
        [(50.0, 13.0), (72.0, 30.0), (74.0, 55.0), (50.0, 87.0), (26.0, 55.0), (28.0, 30.0)],
        [(50.0, 29.0), (61.0, 37.0), (61.0, 51.0), (50.0, 64.0), (39.0, 51.0), (39.0, 37.0)],
    );
    let mut out = vec![
        // The ring, a piece gone out of it, and the foot it stood on.
        hoop(50.0, 50.0, 43.0, 43.0, 7.0)
            .less(jag(&[(76.0, 26.0, 16.0), (88.0, 10.0, 22.0), (99.0, 2.0, 26.0)]))
            .domed(4.0, BRASS),
        plate(&[(37.0, 90.0), (63.0, 90.0), (68.0, 99.0), (32.0, 99.0)]).domed(3.0, BRASS),
        plate(&rim).domed(3.0, DARK),
    ];
    for i in 0..6 {
        let (a, b, c, d) = (rim[i], rim[(i + 1) % 6], top[(i + 1) % 6], top[i]);
        // Drawn in from its edges, so that dark shows between the faces.
        let (x, y) = ((a.0 + b.0 + c.0 + d.0) / 4.0, (a.1 + b.1 + c.1 + d.1) / 4.0);
        let inner = [a, b, c, d].map(|p| (x + (p.0 - x) * 0.84, y + (p.1 - y) * 0.84));
        // The light comes from above and to the left, as on the rest.
        let shade = [0.7, 0.5, 0.42, 0.6, 0.95, 1.1][i];
        out.push(plate(&inner).lit(GARNET).shaded(shade));
    }
    out.push(plate(&top).lit(GARNET).shaded(1.15));
    // The claws, over its edge.
    out.push(
        stroke(&[(7.0, 36.0, 3.0), (21.0, 30.0, 3.6), (36.0, 38.0, 0.3)])
            .and(stroke(&[(19.0, 81.0, 3.0), (25.0, 70.0, 3.6), (40.0, 62.0, 0.3)]))
            .mirrored()
            .domed(3.0, BRASS)
            .shaded(1.25),
    );
    out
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
