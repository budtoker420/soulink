//! The dungeon's own surfaces: walls, floor, ceiling, doors and stairs.

use super::*;

/// Big, irregular hand-cut stone blocks in courses of differing height:
/// slate-to-ash grey with a slight drift of ochre and olive, separated by
/// narrow shadowed seams, with lit top edges and blotchy damp and moss
/// gathering low down. The colour stays cool: the torches bring the warmth.
pub fn stone_wall() -> Image {
    let courses = Courses::new(4, 0.4, (2, 3), 0.45, 1);
    paint(|x, y| {
        // Hand-cut joints wander a little rather than running ruler-straight.
        let wx = x + 8.0 * (noise(x, y, 4, 2) - 0.5) + 3.0 * (noise(x, y, 16, 14) - 0.5);
        let wy = y + 5.0 * (noise(x, y, 4, 3) - 0.5) + 2.0 * (noise(x, y, 16, 15) - 0.5);
        let cell = courses.locate(wx, wy);
        // Chipped arrises bite a little, unevenly, into each block's edge.
        let chip = smoothstep(0.5, 0.8, fbm(x, y, 16, 2, 4));
        let inner = cell.inner(1.5) - chip;
        let joint = 1.0 - smoothstep(-0.2, 1.1, inner);

        // Colour: each block its own shade of slate-to-ash, with slight slow
        // drifts of ochre and olive across the whole wall.
        let tone = rand(cell.id, 0, 5);
        let drift = fbm(x, y, 2, 2, 6) - 0.5;
        let mut col = mix(SLATE, ASH, 0.15 + 0.35 * tone + 0.45 * drift);
        col = mix(col, OCHRE, 0.14 * smoothstep(0.5, 0.72, fbm(x, y, 2, 3, 7)));
        col = mix(col, OLIVE, 0.2 * smoothstep(0.5, 0.72, fbm(x, y, 4, 3, 8)));

        // Painted relief: a lumpy, blotchily weathered face with a few soft
        // pits, a lit top edge and shaded underside, and a little shadow
        // gathering along the seams.
        let mut k = 0.72 + 0.4 * fbm(wx, wy, 8, 4, 9);
        k *= 0.9 + 0.2 * fbm(wx, wy, 4, 3, 16);
        k *= 1.0 - 0.15 * smoothstep(0.6, 0.74, fbm(x, y, 8, 3, 10));
        let bevel = |d: f32| 1.0 - smoothstep(0.5, 5.0, d - chip);
        k += 0.12 * bevel(cell.dt) + 0.05 * bevel(cell.dl)
            - 0.14 * bevel(cell.db)
            - 0.06 * bevel(cell.dr);
        k *= 0.85 + 0.15 * smoothstep(0.0, 5.0, inner);

        // Damp creeps up from below in blotches; moss takes hold where it is
        // wettest. Kept moderate: the texture also repeats up the upper part
        // of the wall.
        let low = smoothstep(0.55, 1.0, y / S);
        let blotch = smoothstep(0.45, 0.7, fbm(x, y, 4, 3, 11));
        let damp = 0.7 * low * (0.3 + 0.7 * blotch);
        k *= 1.0 - 0.25 * damp;
        let moss = damp * smoothstep(0.45, 0.65, fbm(x, y, 8, 3, 12));
        col = mix(col, MOSS, 0.45 * moss);

        // The seam: the same stone in shadow, a little browner, not black.
        let face = scale(col, k);
        let seam = scale(
            mix(col, UMBER, 0.35),
            0.55 * (0.9 + 0.2 * fbm(x, y, 8, 2, 13)),
        );
        mix(face, seam, joint)
    })
}

/// Big, worn, irregular flagstones of dark slate with grime in the hollows,
/// slightly rounded worn edges and narrow grimy seams. A little darker than
/// the walls.
pub fn flagstone_floor() -> Image {
    let slabs = Courses::new(3, 0.35, (2, 3), 0.4, 21);
    paint(|x, y| {
        let wx = x + 9.0 * (noise(x, y, 4, 22) - 0.5) + 3.0 * (noise(x, y, 16, 36) - 0.5);
        let wy = y + 9.0 * (noise(x, y, 4, 23) - 0.5) + 3.0 * (noise(x, y, 16, 37) - 0.5);
        let cell = slabs.locate(wx, wy);
        let chip = smoothstep(0.5, 0.8, fbm(x, y, 16, 2, 24));
        let inner = cell.inner(2.0) - chip;
        let joint = 1.0 - smoothstep(-0.2, 1.3, inner);

        let tone = rand(cell.id, 0, 25);
        let drift = fbm(x, y, 2, 2, 26) - 0.5;
        let mut col = mix(SLATE, ASH, 0.08 + 0.3 * tone + 0.4 * drift);
        col = mix(col, OCHRE, 0.1 * smoothstep(0.5, 0.72, fbm(x, y, 2, 3, 27)));

        // Grime settles in the hollows; feet polish the rest.
        let relief = fbm(wx, wy, 8, 4, 28);
        let grime = smoothstep(0.5, 0.75, fbm(x, y, 4, 4, 29));
        col = mix(col, mix(scale(SLATE, 0.6), UMBER, 0.5), 0.45 * grime);
        let mut k = (0.62 + 0.4 * relief) * (1.0 - 0.15 * grime);
        // Worn, rounded edges catch a little light before dropping into the
        // seam.
        k += 0.08 * (1.0 - smoothstep(1.0, 6.0, inner)) * noise(x, y, 8, 30);
        k *= 0.85 + 0.15 * smoothstep(0.0, 5.0, inner);

        // Faint old cracks wandering across some slabs.
        let field = fbm(x + 12.0 * (noise(x, y, 4, 31) - 0.5), y, 2, 3, 32);
        let crack = (1.0 - smoothstep(0.004, 0.016, (field - 0.5).abs()))
            * smoothstep(0.5, 0.62, noise(x, y, 4, 33))
            * if rand(cell.id, 1, 34) > 0.5 { 1.0 } else { 0.0 };
        k *= 1.0 - 0.25 * crack;

        let face = scale(col, k);
        let seam = scale(
            mix(col, UMBER, 0.4),
            0.5 * (0.9 + 0.2 * fbm(x, y, 8, 2, 35)),
        );
        mix(face, seam, joint)
    })
}

/// Dark, rough, layered rock, low in contrast so it recedes.
pub fn ceiling() -> Image {
    paint(|x, y| {
        let rock = fbm(x, y, 4, 5, 41);
        // Layered, broken strata: ridged noise stretched sideways, only
        // faintly marked.
        let strata = 1.0 - (2.0 * fbm2(x, y, 2, 6, 3, 42) - 1.0).abs();
        let breaks = smoothstep(0.82, 0.95, strata);
        let mut col = mix(SLATE, UMBER, 0.35 + 0.3 * (fbm(x, y, 2, 2, 43) - 0.5));
        col = mix(col, OLIVE, 0.1 * smoothstep(0.5, 0.7, fbm(x, y, 4, 2, 44)));
        let k = (0.68 + 0.3 * rock + 0.04 * (strata - 0.5)) * (1.0 - 0.07 * breaks);
        scale(col, k)
    })
}

/// Heavy weathered vertical planks held by two dull iron bands with rivets:
/// doors, jambs and lintels.
pub fn wooden_door() -> Image {
    const BANDS: [f32; 2] = [28.0, 96.0];
    const HALF: f32 = 8.0;
    const RIVET: f32 = 3.5;
    let planks = Courses::new(1, 0.0, (5, 5), 0.3, 51);
    // Light falling from the upper left, for the rivet heads.
    let light = {
        let l = [-0.45f32, -0.6, 0.66];
        let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        [l[0] / n, l[1] / n, l[2] / n]
    };
    paint(|x, y| {
        let cell = planks.locate(x, y);
        let mut c = timber(y, x, cell.dl, cell.dr, cell.id, 52);

        let dy = BANDS
            .iter()
            .map(|&b| y - b)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(S);
        // The band's shadow on the wood just beneath it.
        let below = dy - HALF;
        if below > 0.0 {
            c = scale(c, 1.0 - 0.45 * (1.0 - smoothstep(0.0, 5.0, below)));
        }
        let ragged = 0.8 * (noise(x, y, 16, 53) - 0.5);
        let band = 1.0 - smoothstep(HALF - 1.0, HALF + 0.5, dy.abs() + ragged);
        if band > 0.0 {
            let rust = smoothstep(0.5, 0.72, fbm(x, y, 8, 3, 54));
            let iron = mix([0.25, 0.25, 0.26], [0.36, 0.22, 0.13], 0.6 * rust);
            let t = dy + HALF; // 0 at the band's top edge
            let mut k = 0.85 + 0.3 * fbm(x, y, 16, 2, 55);
            k += 0.35 * (1.0 - smoothstep(0.0, 3.0, t))
                - 0.35 * smoothstep(2.0 * HALF - 3.0, 2.0 * HALF, t);
            // A domed rivet across the middle of each plank.
            let rx = (cell.dl - cell.w * 0.5) / RIVET;
            let ry = dy / RIVET;
            let r = rx.hypot(ry);
            let head = 1.0 - smoothstep(0.8, 1.05, r);
            if head > 0.0 {
                let h = (1.0 - r * r).max(0.0).sqrt();
                let lit = (rx * light[0] + ry * light[1] + h * light[2]).max(0.0);
                k = lerp(k, 0.45 + 0.9 * lit, head);
            }
            k *= 1.0 - 0.3 * (1.0 - smoothstep(1.0, 1.5, r)) * (1.0 - head);
            c = mix(c, scale(iron, k), band);
        }
        c
    })
}

/// Steps descending into darkness inside a pale stone kerb, so the stairs
/// read clearly against the ordinary floor.
pub fn stairs_down() -> Image {
    const KERB: f32 = 12.0;
    const STEPS: [f32; 5] = [1.15, 0.82, 0.58, 0.38, 0.22];
    let well = S - 2.0 * KERB;
    let step = well / STEPS.len() as f32;
    paint(|x, y| {
        let (x, y) = (x + 0.5, y + 0.5);
        let rough = fbm(x, y, 8, 4, 61);
        let col = mix(SLATE, ASH, 0.7 + 0.6 * (fbm(x, y, 2, 2, 62) - 0.5));
        let col = mix(col, OCHRE, 0.25 * smoothstep(0.5, 0.7, fbm(x, y, 4, 2, 63)));
        let edge = x.min(y).min(S - x).min(S - y);

        // The kerb: worn pale stone with a rounded lip at the drop.
        let lip = smoothstep(KERB - 5.0, KERB - 1.0, edge);
        let kerb = (1.15 + 0.35 * (rough - 0.5)) * (1.0 + 0.15 * lip);

        // The well: each step darker the further down it is, with a lit
        // nosing and the next step's riser in shadow below it, and the side
        // walls of the well shading in.
        let ly = (y - KERB).clamp(0.0, well - 0.01);
        let depth = ((ly / step) as usize).min(STEPS.len() - 1);
        let in_step = ly - depth as f32 * step;
        let mut k = STEPS[depth] * (0.85 + 0.3 * rough);
        k *= 1.0 + 0.35 * (1.0 - smoothstep(0.0, 3.5, in_step));
        k *= 1.0 - 0.5 * smoothstep(step - 7.0, step, in_step);
        let side = (x - KERB).min(S - KERB - x);
        k *= 0.6 + 0.4 * smoothstep(0.0, 12.0, side);

        let inside = smoothstep(KERB - 1.0, KERB + 1.0, edge);
        let joint = 1.0 - smoothstep(0.5, 2.5, (edge - KERB).abs());
        let k = lerp(kerb, k, inside) * (1.0 - 0.6 * joint);
        scale(col, k)
    })
}
