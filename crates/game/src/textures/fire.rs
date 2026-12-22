//! Fire: the pictures a flame is put together from, one layer cut into
//! patches.
//!
//! The period drew fire as a few small pictures of light on black, turned to
//! the eye and added one over another (see [`crate::fire`], which does the
//! burning). So this layer is not a surface but light: black is nothing at
//! all, and a dim edge is a soft one. It holds the frames of a tongue of
//! flame, which run round without a break, two torn licks that come away
//! from its top, a puff of smoke with the fire's light on it, a spark, and,
//! the one patch that is solid, a bed of coals.

use super::*;

/// How many pictures a tongue of flame runs through before the first again.
pub const FRAMES: usize = 8;

/// The tongue's pictures, four to a row, the foot of the flame at the
/// bottom.
pub const TONGUES: [Rect; FRAMES] = {
    let mut out = [Rect::new(0.0, 0.0, 0.0, 0.0); FRAMES];
    let mut i = 0;
    while i < FRAMES {
        let (x, y) = ((i % 4) as f32 * 32.0, (i / 4) as f32 * 48.0);
        out[i] = Rect::new(x, y, x + 32.0, y + 48.0);
        i += 1;
    }
    out
};
/// Torn scraps of flame that have come away.
pub const LICKS: [Rect; 2] = [
    Rect::new(0.0, 96.0, 32.0, 128.0),
    Rect::new(32.0, 96.0, 64.0, 128.0),
];
pub const SMOKE: Rect = Rect::new(64.0, 96.0, 88.0, 120.0);
pub const SPARK: Rect = Rect::new(88.0, 96.0, 96.0, 104.0);
/// Coals seen from over them: black crust broken by fire.
pub const COALS: Rect = Rect::new(96.0, 96.0, 128.0, 128.0);

/// The colour of flame at heat `t`, nothing at 0: a dull red at the torn
/// edge, orange, amber, and the pale yellow heart.
fn flame(t: f32) -> [f32; 3] {
    const RAMP: [(f32, [f32; 3]); 6] = [
        (0.0, [0.0, 0.0, 0.0]),
        (0.26, [0.36, 0.09, 0.02]),
        (0.44, [0.78, 0.27, 0.06]),
        (0.62, [0.95, 0.50, 0.13]),
        (0.80, [1.0, 0.74, 0.30]),
        (1.0, [1.0, 0.90, 0.58]),
    ];
    let t = t.clamp(0.0, 1.0);
    let i = RAMP.iter().rposition(|&(at, _)| at <= t).unwrap_or(0);
    let Some(&(end, to)) = RAMP.get(i + 1) else {
        return RAMP[i].1;
    };
    let (start, from) = RAMP[i];
    mix(from, to, (t - start) / (end - start))
}

/// How hot a tongue is `s` across (-1 to 1) and `h` up it (0 to 1), in the
/// frame a fraction `turn` of the way round. The fire is noise that climbs:
/// it goes up by the whole of its own repeat in one round of the frames,
/// so the last runs on into the first.
fn tongue(s: f32, h: f32, turn: f32) -> f32 {
    // The noise is laid out in the texture's units and climbs through it.
    let (x, y) = (s * 14.0 + 40.0, (1.0 - h) * 46.0 + turn * S);
    // Pushed from side to side, more the higher it goes.
    let sway = (fbm2(x, y, 3, 4, 2, 0xf14e) - 0.5) * 1.25 * h.powf(0.8);
    let s = s + sway;
    // The body: an egg, gathered in and rounded at the foot, widest a
    // third of the way up, drawn out to nothing at the tip.
    let foot = (1.0 - (1.0 - (h / 0.34).min(1.0)).powi(2)).max(0.0).sqrt();
    let wide = 0.70 * (0.22 + 0.78 * foot) * (1.0 - h).max(0.0).powf(0.8);
    let core = 1.0 - (s.abs() / wide.max(0.02)).powf(1.5);
    // Torn: streaks drawn out along the way it climbs eat into it, hardly
    // at all by the foot and right through towards the tip, and finer ones
    // ruffle it all over.
    let streak = fbm2(x + 9.0 * sway, y, 13, 5, 3, 0x71c4);
    let torn = smoothstep(0.34, 0.66, streak);
    let ruffle = fbm2(x + 6.0 * sway, y, 26, 9, 2, 0x38b1) - 0.5;
    let heat = core.max(-1.0) * (1.25 - 0.4 * h) + 0.36 + 0.55 * ruffle * (0.4 + h)
        - (1.0 - torn) * (0.26 + 1.1 * h);
    // Kept off the patch's edges, whatever the noise says.
    let clear = smoothstep(0.98, 0.8, s.abs()) * smoothstep(1.0, 0.86, h);
    heat.clamp(0.0, 1.0) * clear * smoothstep(0.01, 0.06, h)
}

/// How hot a torn scrap is at (`s`, `t`) from its middle, -1 to 1 each way.
fn lick(s: f32, t: f32, seed: u32) -> f32 {
    let (x, y) = (s * 18.0 + 64.0, t * 18.0 + 64.0);
    let bend = (fbm(x, y, 5, 2, seed) - 0.5) * 1.1;
    let off = (s + bend).hypot(0.72 * t);
    let streak = fbm2(x + 7.0 * bend, y, 12, 6, 3, seed + 7);
    let rim = smoothstep(1.0, 0.7, s.abs().max(t.abs()));
    ((0.95 - 1.5 * off) * 0.8 - 1.3 * (0.52 - streak).max(-0.12)).clamp(0.0, 1.0) * rim
}

/// The fire layer.
pub fn fire() -> Image {
    paint(|x, y| {
        for (i, patch) in TONGUES.iter().enumerate() {
            if let Some((s, t)) = patch.inside(x, y) {
                return flame(tongue(2.0 * s - 1.0, 1.0 - t, i as f32 / FRAMES as f32));
            }
        }
        for (patch, seed) in LICKS.iter().zip([0x11cc, 0x22dd]) {
            if let Some((s, t)) = patch.inside(x, y) {
                return flame(0.8 * lick(2.0 * s - 1.0, 2.0 * t - 1.0, seed));
            }
        }
        if let Some((s, t)) = SMOKE.inside(x, y) {
            let (s, t) = (2.0 * s - 1.0, 2.0 * t - 1.0);
            let puff = (1.0 - s.hypot(t)).max(0.0) * (0.35 + 1.3 * fbm(x, y, 14, 3, 0x540));
            return scale([0.62, 0.50, 0.40], puff.min(1.0));
        }
        if let Some((s, t)) = SPARK.inside(x, y) {
            let off = (2.0 * s - 1.0).hypot(2.0 * t - 1.0);
            return flame(1.25 * (0.88 - off).max(0.0));
        }
        if COALS.inside(x, y).is_some() {
            return coals(x, y);
        }
        [0.0; 3]
    })
}

/// Lumps of charcoal, grey with ash on their crowns, and the fire in the
/// gaps between them and in the cracks across them.
fn coals(x: f32, y: f32) -> [f32; 3] {
    let lump = world::worley(x, y, 22, 0xc0a1);
    let gap = lump.f2 - lump.f1;
    let grain = fbm(x, y, 40, 3, 0xc0a2);
    let glow = fbm(x, y, 10, 3, 0xc0a3);
    let crust = mix([0.075, 0.05, 0.04], [0.23, 0.17, 0.14], grain * gap / 3.0);
    let crack = world::vein(x, y, 18, 0xc0a4, 0.55) * smoothstep(0.45, 0.6, glow);
    let heat = (1.0 - smoothstep(0.2, 1.9, gap)).max(0.8 * crack);
    let hot = flame(0.2 + 0.75 * heat * (0.45 + 0.9 * glow));
    mix(crust, hot, smoothstep(0.12, 0.55, heat))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(p: [u8; 4]) -> f32 {
        f32::from(p[0].max(p[1]).max(p[2]))
    }

    /// The pixels of a patch, row by row from the top.
    fn cut(img: &Image, r: Rect) -> Vec<Vec<[u8; 4]>> {
        let px = |v: f32| (v / UNIT) as u32;
        (px(r.y0)..px(r.y1))
            .map(|y| (px(r.x0)..px(r.x1)).map(|x| img.get(x, y)).collect())
            .collect()
    }

    #[test]
    fn a_flame_is_light_on_black_soft_at_its_edges_and_never_white() {
        let img = fire();
        for patch in TONGUES.into_iter().chain(LICKS).chain([SMOKE, SPARK]) {
            let rows = cut(&img, patch);
            // Black all round, so no card shows its edge.
            let (h, w) = (rows.len(), rows[0].len());
            for (y, row) in rows.iter().enumerate() {
                for (x, &p) in row.iter().enumerate() {
                    if y == 0 || x == 0 || y == h - 1 || x == w - 1 {
                        assert!(light(p) < 26.0, "{patch:?} lit at its edge: {p:?}");
                    }
                    // Redder than it is yellow, yellower than it is blue.
                    assert!(p[0] >= p[1] && p[1] >= p[2], "{p:?}");
                    assert!(p[2] < 200, "white: {p:?}");
                }
            }
        }
        // Between its heart and the black lie plenty of pixels that are
        // neither: the edge is soft.
        for patch in TONGUES {
            let all: Vec<f32> = cut(&img, patch).concat().into_iter().map(light).collect();
            let share = |lo: f32, hi: f32| {
                all.iter().filter(|&&l| l >= lo && l < hi).count() as f32 / all.len() as f32
            };
            assert!(share(230.0, 256.0) > 0.08, "no heart: {patch:?}");
            assert!(share(25.0, 200.0) > 0.08, "hard edges: {patch:?}");
            assert!(share(0.0, 25.0) > 0.35, "it fills its card: {patch:?}");
        }
    }

    #[test]
    fn a_tongue_is_hottest_low_down_and_no_two_frames_are_alike() {
        let img = fire();
        let frames: Vec<_> = TONGUES.map(|p| cut(&img, p)).into();
        for rows in &frames {
            let sum = |rows: &[Vec<[u8; 4]>]| rows.concat().into_iter().map(light).sum::<f32>();
            let (top, foot) = rows.split_at(rows.len() / 2);
            assert!(sum(foot) > 1.8 * sum(top));
        }
        for i in 0..FRAMES {
            let next = &frames[(i + 1) % FRAMES];
            assert_ne!(&frames[i], next);
        }
    }
}
