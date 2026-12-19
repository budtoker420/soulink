//! Finishes shared by models. Models project these at a fixed texel
//! density, so all of them tile; V runs down each face.

use super::*;

/// Old bone: tan with ochre and brown stains, fibres running along it, soft
/// pores and the odd faint hairline crack. Never white.
pub fn bone() -> Image {
    paint(|x, y| {
        let (wx, wy) = warp(x, y, 10.0, 70);
        let stain = fbm(wx, wy, 4, 4, 71);
        let mut col = mix(BONE, OCHRE, 0.1 + 0.7 * smoothstep(0.42, 0.75, stain));
        let dirt = smoothstep(0.58, 0.8, fbm(wx, wy, 4, 4, 72));
        col = mix(col, BARK, 0.4 * dirt);
        let fibres = fbm2(x, y, 16, 2, 3, 73);
        let mut k = 0.86 + 0.18 * fibres;
        k *= 1.0 - 0.1 * smoothstep(0.6, 0.75, fbm(x, y, 16, 3, 74));
        // Hairline cracks: faint, soft contour lines of a warped noise, in
        // places.
        let field = fbm(wx, y, 4, 3, 76);
        let crack = (1.0 - smoothstep(0.006, 0.03, (field - 0.5).abs()))
            * smoothstep(0.5, 0.62, noise(x, y, 4, 77));
        k *= 1.0 - 0.2 * crack;
        scale(col, k)
    })
}

/// Pale, near-neutral skin, mottled and bruised, with faint veins and old
/// stains. Near grey so each creature's tint decides its colour; the
/// mottling is fine enough that thin limbs come out mottled, not banded.
pub fn flesh() -> Image {
    const SKIN: [f32; 3] = [0.66, 0.655, 0.625];
    const BRUISE: [f32; 3] = [0.50, 0.47, 0.49];
    const SALLOW: [f32; 3] = [0.65, 0.62, 0.54];
    const VEIN: [f32; 3] = [0.44, 0.45, 0.51];
    const STAIN: [f32; 3] = [0.40, 0.31, 0.29];
    paint(|x, y| {
        let (wx, wy) = warp(x, y, 8.0, 80);
        let mut col = mix(
            SKIN,
            BRUISE,
            0.7 * smoothstep(0.5, 0.72, fbm(wx, wy, 8, 3, 81)),
        );
        col = mix(
            col,
            SALLOW,
            0.5 * smoothstep(0.5, 0.72, fbm(wx, wy, 4, 2, 82)),
        );
        let k = 0.9 + 0.18 * fbm(x, y, 16, 2, 83);
        // Veins: faint, soft contour lines of a warped noise.
        let (vx, vy) = warp(x, y, 14.0, 84);
        let field = fbm(vx, vy, 4, 2, 86);
        let vein = 1.0 - smoothstep(0.008, 0.03, (field - 0.5).abs());
        col = mix(col, VEIN, 0.3 * vein);
        // Old stains and sores.
        col = mix(
            col,
            STAIN,
            0.4 * smoothstep(0.66, 0.8, fbm(wx, wy, 8, 4, 87)),
        );
        scale(col, k)
    })
}

/// Dark, dull hammered slate-grey iron: soft dents, pitting, worn patches
/// and rust in scattered patches over a minority of the surface. No
/// direction to it, so it never bands.
pub fn iron() -> Image {
    const METAL: [f32; 3] = [0.29, 0.30, 0.31];
    const RUST: [f32; 3] = [0.34, 0.24, 0.17];
    paint(|x, y| {
        let (wx, wy) = warp(x, y, 12.0, 90);
        let mut col = mix(METAL, SLATE, 0.6 * fbm(x, y, 2, 2, 91));
        let rust = smoothstep(0.6, 0.74, fbm(wx, wy, 4, 4, 92));
        col = mix(col, RUST, 0.7 * rust);
        col = mix(
            col,
            UMBER,
            0.4 * rust * smoothstep(0.55, 0.7, fbm(wx, wy, 8, 3, 93)),
        );
        // Hammer dents: soft light and dark patches.
        let mut k = 0.92 + 0.5 * (fbm(x, y, 8, 2, 94) - 0.5);
        // Pitting.
        k *= 1.0 - 0.18 * smoothstep(0.62, 0.76, fbm(wx, wy, 16, 3, 95));
        // Worn, slightly brighter patches where nothing has rusted.
        k += 0.08 * smoothstep(0.6, 0.75, fbm(x, y, 8, 3, 96)) * (1.0 - rust);
        scale(col, k)
    })
}

/// Coarse woven cloth with soft hanging folds, uneven threads, threadbare
/// patches and stains. Near grey so a tint sets its colour.
pub fn cloth() -> Image {
    const WEAVE: [f32; 3] = [0.62, 0.60, 0.58];
    const STAIN: [f32; 3] = [0.50, 0.47, 0.43];
    paint(|x, y| {
        // Folds hang down: noise that changes slowly along V.
        let fold = fbm2(x, y, 6, 1, 3, 101);
        let mut k = 0.56 + 0.66 * fold;
        // Coarse basket weave and slubbed threads.
        let weave = (x * TAU / 4.0).cos() * (y * TAU / 4.0).cos();
        k *= 1.0 + 0.05 * weave;
        k *= 0.96 + 0.08 * noise2(x, y, 2, 48, 102);
        k *= 0.96 + 0.08 * noise2(x, y, 48, 2, 103);
        // Threadbare patches and stains.
        k += 0.08 * smoothstep(0.62, 0.8, fbm(x, y, 8, 3, 104));
        let stain = smoothstep(0.6, 0.78, fbm(x, y, 4, 3, 105));
        let col = mix(WEAVE, STAIN, 0.6 * stain);
        scale(col, k)
    })
}

/// Horizontal weathered planks with grain, splits, knots and dark seams.
pub fn wood() -> Image {
    let planks = Courses::new(1, 0.0, (4, 4), 0.3, 111);
    paint(|x, y| {
        // Planks stacked down the texture, grain running along U.
        let cell = planks.locate(y, x);
        timber(x, y, cell.dl, cell.dr, cell.id, 112)
    })
}

/// Grey steel with a soft sheen, the faintest brushing along U and patches
/// of dull grey tarnish; no mirror highlights and no banding, since dark
/// tints (the Lord's plate) make any stripes stand out.
pub fn steel() -> Image {
    const STEEL: [f32; 3] = [0.585, 0.595, 0.615];
    const TARNISH: [f32; 3] = [0.46, 0.46, 0.45];
    paint(|x, y| {
        let brushed = fbm2(x, y, 2, 16, 2, 121);
        let sheen = fbm(x, y, 2, 2, 122);
        let mut k = (0.97 + 0.06 * brushed) * (0.86 + 0.28 * sheen);
        k *= 1.0 - 0.08 * smoothstep(0.6, 0.75, fbm(x, y, 8, 3, 123));
        let (wx, wy) = warp(x, y, 10.0, 125);
        let tarnish = smoothstep(0.6, 0.78, fbm(wx, wy, 4, 3, 124));
        scale(mix(STEEL, TARNISH, 0.5 * tarnish), k)
    })
}

/// Dark worn hide with a pebbled grain, creases, lighter scuffs and a faint
/// diagonal wrap: reads as binding on a grip and as worn hide on anything
/// bigger.
pub fn leather() -> Image {
    paint(|x, y| {
        let mut col = mix(UMBER, BARK, 0.3 + 0.6 * fbm(x, y, 4, 3, 131));
        let mut k = 0.9 + 0.14 * fbm(x, y, 24, 2, 132);
        // Creases: soft contour lines.
        let (cx, cy) = warp(x, y, 10.0, 133);
        let field = fbm(cx, cy, 4, 2, 134);
        k *= 1.0 - 0.18 * (1.0 - smoothstep(0.008, 0.03, (field - 0.5).abs()));
        // Scuffs where the surface has worn pale.
        let scuff = smoothstep(0.62, 0.8, fbm(x, y, 8, 3, 135));
        col = mix(col, scale(OCHRE, 0.75), 0.35 * scuff);
        // The wrap: a soft groove every 16 px along the diagonal.
        let t = (x + y).rem_euclid(16.0);
        k *= 1.0 - 0.25 * (1.0 - smoothstep(0.0, 2.5, t.min(16.0 - t)));
        scale(col, k)
    })
}

/// Near-white with the faintest smooth variation: for parts that are all
/// tint.
pub fn plain() -> Image {
    paint(|x, y| {
        let k = 0.94 + 0.06 * fbm(x, y, 4, 2, 141);
        [k, k, k]
    })
}
