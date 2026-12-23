//! The makes: every finish and sheet that weapons and armour are made of
//! ([`layer::MADE`]), painted once more for each rarity.
//!
//! A better thing is of better stuff and has been better kept
//! (`docs/ART.md`, 2.5). A common piece is what the dungeon leaves lying
//! about: rust blooming on its steel, its edge gone dull, its wood grey and
//! its leather cracked and dark with old dirt. Each rarity up is cleaner
//! and finer made, until a legendary piece is as it left its maker's hand:
//! bright ground steel with a crisp bevel, oiled timber, new leather, and
//! its brass turned to gold.
//!
//! **Shine is painted too.** A make's alpha says how much each texel
//! shines ([`shine`], [`shone`]): nothing where it is opaque, as every
//! other layer is, and the most at [`CUTOUT`], below which the renderer
//! would cut a hole. The renderer gives a made layer a soft sheen by it,
//! from whatever lights are near, and the inventory's pictures do the same.
//! So polished steel catches a torch and rust beside it does not.
//!
//! What weapons, armour and shields wear is painted by hand for each make,
//! patch by patch, so that the notches are on the edge itself and the gold
//! is let into the flat beside the fuller: the finishes that tile and the
//! stuffs they are of in [`stuffs`], and the patches of each sheet beside
//! the plain ones (`gear::made`, `arsenal::made`, `wardrobe::made`,
//! `regalia::made`). The patches nobody has painted so, which nothing made
//! by rarity wears, are the plain ones worked over as a whole ([`kept`]):
//! told apart into metal, brass and the rest by their colour, and worn or
//! polished by their rarity's [`Make`].

mod stuffs;

pub(super) use self::stuffs::{
    GRIME, Texel, brass_by, chased, covered, fitting_by, hide_by, iron_by, linen_by, lit, notch,
    over, plait, rule, soiled, steel_by, timber_made, warmly_lit,
};
pub use self::stuffs::{bone_made, cloth_made, iron_made, leather_made, steel_made, wood_made};
pub use super::{
    arsenal::made::arsenal_made, gear::made::gear_made, regalia::made::regalia_made,
    wardrobe::made::wardrobe_made,
};
use super::{
    materials::{cells, grit, patches},
    *,
};
use crate::items::Rarity;

/// The least alpha a texel that is not a hole may have, as the renderer
/// has it: a texel at this shines the most.
pub const CUTOUT: u8 = 128;

/// How a thing of one rarity is made and kept, each measure 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Make {
    /// Whose make it is.
    pub rarity: Rarity,
    /// How much of it rust, rot, dirt and use have taken.
    pub wear: f32,
    /// How finely it is finished: how clean, even and bright.
    pub polish: f32,
    /// How much its bare metal shines at its brightest.
    pub sheen: f32,
    /// How much of its brass is gold.
    pub gilt: f32,
}

impl Make {
    /// The make of `rarity`: every step up is less worn, finer, shinier.
    pub const fn of(rarity: Rarity) -> Make {
        match rarity {
            Rarity::Common => Make {
                rarity,
                wear: 1.0,
                polish: 0.0,
                sheen: 0.0,
                gilt: 0.0,
            },
            Rarity::Uncommon => Make {
                rarity,
                wear: 0.5,
                polish: 0.25,
                sheen: 0.14,
                gilt: 0.0,
            },
            Rarity::Rare => Make {
                rarity,
                wear: 0.2,
                polish: 0.55,
                sheen: 0.32,
                gilt: 0.25,
            },
            Rarity::Epic => Make {
                rarity,
                wear: 0.06,
                polish: 0.8,
                sheen: 0.5,
                gilt: 0.65,
            },
            Rarity::Legendary => Make {
                rarity,
                wear: 0.0,
                polish: 1.0,
                sheen: 0.68,
                gilt: 1.0,
            },
        }
    }
}

impl Make {
    /// Whichever of five measures, one to a rarity, is this make's: how a
    /// painter says outright what a thing of each is like.
    pub(super) fn by<T: Copy>(self, each: [T; 5]) -> T {
        each[self.rarity as usize]
    }

    /// Whether it is the make of `rarity` or of anything better.
    pub(super) fn fine(self, rarity: Rarity) -> bool {
        self.rarity >= rarity
    }
}

/// The alpha that says a texel shines `sheen` (0 to 1) of the most there
/// is.
pub fn shine(sheen: f32) -> u8 {
    let span = f32::from(255 - CUTOUT);
    255 - (sheen.clamp(0.0, 1.0) * span).round() as u8
}

/// How much a texel of a made layer with alpha `alpha` shines, 0 to 1: the
/// other way round from [`shine`]. Must match `sheen_of` in the engine's
/// `shader.wgsl`.
pub fn shone(alpha: u8) -> f32 {
    f32::from(255 - alpha.max(CUTOUT)) / f32::from(255 - CUTOUT)
}

/// What a texel is made of, as far as [`kept`] can tell.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stuff {
    /// Bare steel or iron.
    Metal,
    /// Brass, bronze or gold.
    Brass,
    /// Wood, leather, cloth: taking next to no polish.
    Soft,
}

impl Stuff {
    /// What a texel of a sheet is, told by its colour (sRGB, 0 to 1), with
    /// how surely, 0 to 1. Steel and iron are the greys; brass is warm,
    /// strong in colour and bright; the rest is wood, hide and cloth,
    /// which are warm and dark or dull.
    fn of(c: [f32; 3]) -> (Stuff, f32) {
        let hi = c[0].max(c[1]).max(c[2]);
        let lo = c[0].min(c[1]).min(c[2]);
        let sat = (hi - lo) / hi.max(1e-3);
        let warm = c[0] >= c[1] && c[1] >= c[2];
        if warm && sat > 0.38 && hi > 0.43 {
            (
                Stuff::Brass,
                smoothstep(0.38, 0.5, sat) * smoothstep(0.43, 0.52, hi),
            )
        } else if sat < 0.26 {
            (Stuff::Metal, 1.0 - smoothstep(0.12, 0.26, sat))
        } else {
            (Stuff::Soft, 1.0)
        }
    }
}

const RUST: [f32; 3] = [0.19, 0.115, 0.075];
const RUST_PALE: [f32; 3] = [0.3, 0.2, 0.135];
const GOLD: [f32; 3] = [0.86, 0.64, 0.24];
const TARNISH: [f32; 3] = [0.3, 0.27, 0.17];

/// One texel of `stuff`, `c` at (`x`, `y`) in texture units and `soft` the
/// same texel with its grit smoothed away, as a thing made `make` has it.
fn kept(stuff: Stuff, c: [f32; 3], soft: [f32; 3], x: f32, y: f32, make: Make, seed: u32) -> Texel {
    let Make {
        wear,
        polish,
        sheen,
        gilt,
        ..
    } = make;
    let g = grit(x, y, seed ^ 0x77);
    match stuff {
        Stuff::Metal => {
            // Ground clean: the grit goes out of it, and it comes up
            // brighter and a little cool.
            let mut col = mix(c, soft, 0.7 * polish);
            col = [
                col[0] * (0.8 + 0.2 * polish),
                col[1] * (0.8 + 0.22 * polish),
                col[2] * (0.78 + 0.28 * polish),
            ];
            // Rust: blooms with ragged edges, deepest at their hearts, and
            // a brown breath over everything between them.
            let bloom = patches(x, y, 5, 1.06 - 0.46 * wear, seed) * wear.min(1.0);
            let heart = patches(x, y, 9, 1.1 - 0.5 * wear, seed ^ 0x3a) * wear;
            let rust = mix(RUST_PALE, RUST, heart);
            col = mix(col, scale(rust, 0.8 + 0.5 * g.abs()), 0.72 * bloom);
            col = mix(col, RUST_PALE, 0.1 * wear * (0.5 + g));
            // Pits: dark specks eaten into it.
            let pit = cells(x, y, 44, seed ^ 0x91);
            let eaten = (1.0 - smoothstep(0.1, 0.24, pit.f1))
                * f32::from(rand(pit.id, 3, seed) < 0.55 * wear);
            col = mix(col, GRIME, 0.6 * eaten);
            let clean = (1.0 - bloom) * (1.0 - eaten);
            (col, sheen * clean)
        }
        Stuff::Brass => {
            // Gone dull and green-brown, or turned to gold.
            let mut col = mix(c, soft, 0.5 * polish);
            let dull = patches(x, y, 6, 1.0 - 0.45 * wear, seed ^ 0x52) * wear;
            col = mix(col, TARNISH, 0.3 * wear + 0.4 * dull);
            let lum = (c[0] + c[1] + c[2]) / (0.66 + 0.5 + 0.26);
            col = mix(col, scale(GOLD, lum.min(1.25)), 0.8 * gilt);
            (col, (0.2 + 0.8 * sheen) * sheen.sqrt() * (1.0 - dull))
        }
        Stuff::Soft => {
            // Dirt, damp and handling, or oil and care.
            let stain = patches(x, y, 4, 1.0 - 0.42 * wear, seed ^ 0x18) * wear;
            let mut col = mix(c, GRIME, 0.22 * wear + 0.3 * stain);
            let grey = (col[0] + col[1] + col[2]) / 3.0;
            // Faded where it is worn, deep in colour where it is kept.
            let rich = 0.32 * polish - 0.3 * wear;
            col = [
                grey + (col[0] - grey) * (1.0 + rich),
                grey + (col[1] - grey) * (1.0 + rich),
                grey + (col[2] - grey) * (1.0 + rich),
            ];
            col = mix(col, soft, 0.25 * polish);
            col = scale(col, 0.92 + 0.2 * polish);
            (col, 0.1 * sheen * (1.0 - stain))
        }
    }
}

/// `image` with its grit smoothed away: each texel the mean of those
/// within `reach` of it, wrapping round the edges as a finish tiles.
fn softened(image: &Image, reach: i32) -> Vec<[f32; 3]> {
    let (w, h) = (image.width as i32, image.height as i32);
    let at = |x: i32, y: i32| image.get(x.rem_euclid(w) as u32, y.rem_euclid(h) as u32);
    let n = (2 * reach + 1) as f32;
    // Across, then down.
    let mut rows = vec![[0.0f32; 3]; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 3];
            for d in -reach..=reach {
                let p = at(x + d, y);
                for k in 0..3 {
                    sum[k] += f32::from(p[k]);
                }
            }
            rows[(y * w + x) as usize] = sum.map(|s| s / n);
        }
    }
    let mut out = vec![[0.0f32; 3]; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 3];
            for d in -reach..=reach {
                let p = rows[((y + d).rem_euclid(h) * w + x) as usize];
                for k in 0..3 {
                    sum[k] += p[k];
                }
            }
            out[(y * w + x) as usize] = sum.map(|s| s / (n * 255.0));
        }
    }
    out
}

/// Paints one patch of a sheet as a thing of some make wears it, given what
/// the patch's plain painter is: the fractions across and down it, and the
/// position in units.
pub(super) type ByHand = fn(f32, f32, f32, f32, Make) -> Texel;

/// A sheet of patches as a thing of `rarity` wears it: those `by_hand` as
/// they are painted for it, each with a band a unit wide round it in its
/// edge colours, and the rest `plain` worked over texel by texel by
/// [`kept`], as what its colour says it is.
pub(super) fn sheet_made(
    plain: impl Fn(f32, f32) -> [f32; 3],
    by_hand: &[(Rect, ByHand)],
    rarity: Rarity,
    seed: u32,
) -> Image {
    let make = Make::of(rarity);
    let patch = |x: f32, y: f32| {
        by_hand
            .iter()
            .find(|(r, _)| x >= r.x0 - 1.0 && x <= r.x1 + 1.0 && y >= r.y0 - 1.0 && y <= r.y1 + 1.0)
    };
    // The plain sheet, but for what would only be painted over.
    let under = paint(|x, y| match patch(x, y) {
        Some(_) => GRIME,
        None => plain(x, y),
    });
    let soft = softened(&under, 2);
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32 * UNIT, py as f32 * UNIT);
        let (col, sheen) = if let Some((r, painter)) = patch(x, y) {
            let (cx, cy) = (x.clamp(r.x0, r.x1), y.clamp(r.y0, r.y1));
            let (s, t) = ((cx - r.x0) / r.width(), (cy - r.y0) / r.height());
            painter(s, t, cx, cy, make)
        } else {
            let p = under.get(px, py);
            let c = [p[0], p[1], p[2]].map(|v| f32::from(v) / 255.0);
            let soft = soft[(py * SIZE + px) as usize];
            // What is half one thing and half another is worked as both, by
            // how surely it is the first.
            let (stuff, sure) = Stuff::of(c);
            let (a, sa) = kept(stuff, c, soft, x, y, make, seed);
            let (b, sb) = kept(Stuff::Soft, c, soft, x, y, make, seed);
            (mix(b, a, sure), lerp(sb, sa, sure))
        };
        let [r, g, b, _] = pixel(col);
        [r, g, b, shine(sheen)]
    })
}

/// One of [`layer::MADE`] in every rarity: what each make is called, and
/// what paints it.
type Makes = ([&'static str; 5], [fn() -> Image; 5]);

macro_rules! makes {
    ($name:literal, $paint:path) => {
        (
            [
                concat!($name, "-common"),
                concat!($name, "-uncommon"),
                concat!($name, "-rare"),
                concat!($name, "-epic"),
                concat!($name, "-legendary"),
            ],
            [
                || $paint(Rarity::Common),
                || $paint(Rarity::Uncommon),
                || $paint(Rarity::Rare),
                || $paint(Rarity::Epic),
                || $paint(Rarity::Legendary),
            ],
        )
    };
}

/// Every make, in the order of [`layer::MADE`] and then of
/// [`Rarity::ALL`].
pub(super) const MAKES: [Makes; layer::MADE.len()] = [
    makes!("steel", steel_made),
    makes!("iron", iron_made),
    makes!("wood", wood_made),
    makes!("leather", leather_made),
    makes!("cloth", cloth_made),
    makes!("bone", bone_made),
    makes!("gear", gear_made),
    makes!("arsenal", arsenal_made),
    makes!("wardrobe", wardrobe_made),
    makes!("regalia", regalia_made),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn luma(p: [u8; 4]) -> f32 {
        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
    }

    #[test]
    fn the_makes_are_in_the_order_the_layers_name_them() {
        assert_eq!(layer::MAKES as usize, Rarity::ALL.len());
        for (k, &of) in layer::MADE.iter().enumerate() {
            for (r, rarity) in Rarity::ALL.into_iter().enumerate() {
                assert_eq!(rarity as usize, r, "the rarities count up from 0");
                let at = layer::made(of, rarity);
                assert!(layer::is_made(at));
                assert_eq!(at, layer::ONCE + (k * Rarity::ALL.len() + r) as u32);
                // A make is not made again.
                assert_eq!(layer::made(at, Rarity::Legendary), at);
                let plain = LAYERS[of as usize].name;
                let name = LAYERS[at as usize].name;
                assert_eq!(
                    name,
                    format!("{plain}-{}", rarity.def().name.to_lowercase())
                );
                assert_eq!(LAYERS[at as usize].patched, LAYERS[of as usize].patched);
            }
        }
        assert_eq!(layer::made(layer::FLESH, Rarity::Epic), layer::FLESH);
        assert!(!layer::is_made(layer::STEEL));
    }

    #[test]
    fn shine_goes_into_the_alpha_and_comes_out_again() {
        assert_eq!(shine(0.0), 255);
        assert_eq!(shine(1.0), CUTOUT);
        for sheen in [0.0, 0.1, 0.33, 0.5, 0.9, 1.0] {
            assert!((shone(shine(sheen)) - sheen).abs() < 0.005, "{sheen}");
        }
    }

    #[test]
    fn every_rarity_up_steel_is_brighter_cleaner_and_shines_more() {
        let stats = |img: &Image| {
            let n = img.pixels.len() as f32;
            let mean = img.pixels.iter().map(|&p| luma(p)).sum::<f32>() / n;
            let sheen = img.pixels.iter().map(|p| shone(p[3])).sum::<f32>() / n;
            // How red it is over how blue: rust.
            let red = img.pixels.iter().map(|p| f32::from(p[0])).sum::<f32>()
                / img.pixels.iter().map(|p| f32::from(p[2])).sum::<f32>();
            (mean, sheen, red)
        };
        let bare: [fn(Rarity) -> Image; 2] = [steel_made, iron_made];
        let sheets: [fn(Rarity) -> Image; 2] = [gear_made, arsenal_made];
        for (paint, all_metal) in bare
            .map(|p| (p, true))
            .into_iter()
            .chain(sheets.map(|p| (p, false)))
        {
            let all = Rarity::ALL.map(|r| stats(&paint(r)));
            for pair in all.windows(2) {
                let ((m0, s0, r0), (m1, s1, r1)) = (pair[0], pair[1]);
                assert!(m1 > m0, "brighter: {m0} then {m1}");
                assert!(s1 > s0, "shinier: {s0} then {s1}");
                // A sheet's brass turns to gold as its steel loses its rust.
                assert!(!all_metal || r1 <= r0 + 0.01, "less rusted: {r0} then {r1}");
            }
            // A common piece does not shine at all.
            assert!(all[0].1 < 0.001);
        }
    }

    /// Every patch painted by hand, with its sheet's plain and made layers.
    type Hand = (fn() -> Image, fn(Rarity) -> Image, Vec<Rect>);

    fn by_hand() -> [Hand; 4] {
        use super::super::{arsenal, gear, regalia, wardrobe};
        let rects = |of: &[(Rect, ByHand)]| of.iter().map(|p| p.0).collect();
        [
            (gear::gear, gear_made, rects(&gear::made::BY_HAND)),
            (
                arsenal::arsenal,
                arsenal_made,
                rects(&arsenal::made::BY_HAND),
            ),
            (
                wardrobe::wardrobe,
                wardrobe_made,
                rects(&wardrobe::made::BY_HAND),
            ),
            (
                regalia::regalia,
                regalia_made,
                rects(&regalia::made::BY_HAND),
            ),
        ]
    }

    /// The mean brightness, spread of brightness and shine of the patch `r`
    /// of `img`.
    fn patch_stats(img: &Image, r: Rect) -> (f32, f32, f32) {
        let mut of = Vec::new();
        for y in (r.y0 / UNIT) as u32..(r.y1 / UNIT) as u32 {
            for x in (r.x0 / UNIT) as u32..(r.x1 / UNIT) as u32 {
                let p = img.get(x, y);
                of.push((luma(p), shone(p[3])));
            }
        }
        let n = of.len() as f32;
        let mean = of.iter().map(|p| p.0).sum::<f32>() / n;
        let spread = (of.iter().map(|p| (p.0 - mean).powi(2)).sum::<f32>() / n).sqrt();
        (mean, spread, of.iter().map(|p| p.1).sum::<f32>() / n)
    }

    #[test]
    fn every_patch_painted_by_hand_gets_better_with_its_rarity() {
        for (plain, made, rects) in by_hand() {
            let plain = plain();
            let made = Rarity::ALL.map(made);
            for r in rects {
                let (mean, _, _) = patch_stats(&plain, r);
                let each = made.each_ref().map(|img| patch_stats(img, r));
                println!("{r:?} plain {mean:.0}: {each:.2?}");
                for (k, (m, spread, shine)) in each.into_iter().enumerate() {
                    // Never a flat tint, nor so far from the plain patch that
                    // the tints and lights set by that one fail it.
                    assert!(spread > 6.0, "{r:?} {k}: spread {spread}");
                    assert!(
                        (0.55..1.45).contains(&(m / mean)),
                        "{r:?} {k}: {m} for {mean}"
                    );
                    if k > 0 {
                        assert!(m > each[k - 1].0, "{r:?} {k}: duller than the last");
                        assert!(shine >= each[k - 1].2, "{r:?} {k}: shines less");
                    }
                }
            }
        }
    }

    #[test]
    fn a_legendary_blade_is_bright_but_not_white() {
        let (plain, made) = (super::super::gear(), gear_made(Rarity::Legendary));
        let blade = super::super::gear::BLADE;
        let (was, is) = (patch_stats(&plain, blade).0, patch_stats(&made, blade).0);
        assert!(is < 1.25 * was, "{is} for {was}");
        for paint in [steel_made, iron_made, bone_made, cloth_made] {
            let img = paint(Rarity::Legendary);
            assert!(img.pixels.iter().all(|&p| luma(p) < 235.0));
        }
    }

    #[test]
    fn no_make_cuts_a_hole_that_was_not_there() {
        for (k, &of) in layer::MADE.iter().enumerate() {
            let plain = (LAYERS[of as usize].paint)();
            for paint in MAKES[k].1 {
                let made = paint();
                for (a, b) in plain.pixels.iter().zip(&made.pixels) {
                    assert_eq!(a[3] < CUTOUT, b[3] < CUTOUT);
                }
            }
        }
    }
}
