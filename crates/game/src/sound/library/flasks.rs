//! What is carried on the belt and not drunk (spec 4.8): a frost flask
//! breaking, a black candle lit, a floor chart unrolled and oil wiped along a
//! weapon.
//!
//! Only the flask happens out in the room. The rest are the player's own
//! hands at work, as small as the handling of anything else. The air in them
//! is short and falls away from the first: it never swells.

use super::materials::{breath, chafe, solid};
use super::world::tap;
use crate::sound::dsp::*;

/// Nothing here reaches above this: ice and not hiss.
const CEILING: f32 = 6500.0;

/// A thin curved piece of glass, its modes against its lowest: how high and
/// how strong. No one of them stands far over the rest.
const GLASS: [(f32, f32); 5] = [
    (1.0, 0.8),
    (1.47, 0.9),
    (2.09, 1.0),
    (2.56, 0.7),
    (3.39, 0.5),
];

/// What dry parchment answers with as it is drawn over itself.
const PARCHMENT: [(f32, f32); 4] = [(620.0, 2.0), (1250.0, 2.2), (2200.0, 2.2), (3600.0, 2.0)];
/// A greased rag on steel: duller than cloth, and closer.
const SLICK: [(f32, f32); 4] = [(340.0, 2.5), (760.0, 3.0), (1300.0, 3.0), (2100.0, 2.5)];

/// The last step of every recipe here: silence as long as the fade-in, so
/// the fade cannot blunt the start, and a steep cut above `top` Hz.
fn done(l: Layers, top: f32) -> Vec<f32> {
    let mut out = vec![0.0; samples(FADE_IN)];
    out.extend(lowpass4(&l.buf, top));
    out
}

/// A piece of glass struck: `f` Hz and up, gone in about `t60` seconds.
fn pane(d: &mut Dice, f: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = GLASS
        .iter()
        .map(|&(r, a)| {
            let f = f * r * d.vary(1.0, 0.03);
            (f, t60 * r.powf(-0.4), a * d.range(0.6, 1.0))
        })
        .filter(|p| p.0 < CEILING)
        .collect();
    modal(&tap(d, 0.0003, 9000.0), &partials, t60 * 1.3 + 0.01)
}

/// A frost flask bursting: the globe cracked across and its pieces flung,
/// the cold let out of it in one short breath that sinks as it spreads, and
/// frost creaking over the stones after it.
pub(super) fn frost_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The globe going: several cracks at once, and the shell of it knocked in.
    let mut crack = Layers::new();
    for k in 0..d.int(5, 7) {
        let (f, t60) = (d.range(950.0, 2100.0), d.range(0.05, 0.12));
        let at = if k == 0 { 0.0 } else { d.range(0.0, 0.028) };
        crack.add(&pane(d, f, t60), at, d.range(0.5, 1.0));
    }
    let hit = tap(d, 0.0015, 2500.0);
    let f = d.vary(310.0, 0.08);
    let shell = solid(d, &hit, f, &[1.0, 1.62, 2.4], 0.09, 2600.0);
    crack.add(&shell, 0.0, 0.8);
    drive(&mut crack.buf, 2.6);
    l.add(&crack.buf, 0.0, 1.0);
    l.add(&snap(d, 0.0018, 1500.0, 9000.0), 0.0, 0.5);
    // The cold: fullest at once, and sinking.
    let long = 0.5;
    let from = d.vary(1500.0, 0.08);
    let raw = pink(d, samples(long));
    let mut cold = sweep(
        &raw,
        Shape::BandPass,
        |t| 380.0 + from * (-t / 0.14).exp(),
        |_| 1.1,
    );
    shape(&mut cold, |t| ad(t, 0.012, 0.11));
    l.add(&cold, 0.008, 0.75);
    // The pieces coming down.
    let mut at = d.range(0.09, 0.13);
    for k in 0..d.int(4, 6) {
        let (f, t60) = (d.range(1500.0, 2900.0), d.range(0.05, 0.1));
        let piece = pane(d, f, t60);
        l.add(&piece, at, 0.34 * 0.8f32.powi(k as i32));
        at += d.range(0.03, 0.08);
    }
    // Frost taking on the stones.
    let creak = grains(d, 0.55, 70.0, (1300.0, 3800.0), 0.004, |t| {
        (-t / 0.22).exp()
    });
    l.add(&creak, 0.06, 0.3);
    done(l, CEILING)
}

/// A black candle lit: a match drawn and catching, and one low breath over
/// it. The mark's own toll is the loud part, and comes with it.
pub(super) fn candle_lit(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let long = d.range(0.09, 0.12);
    let body = [(1100.0, 2.5), (1900.0, 2.5), (3000.0, 2.2)];
    let drawn = chafe(d, long, 900.0, &body, |t| bump(t, 0.0, 0.3 * long, long));
    l.add(&drawn, 0.0, 1.0);
    // It catches: a soft puff, with a spit or two in it.
    let mut puff = band4(&pink(d, samples(0.3)), 260.0, 1500.0);
    shape(&mut puff, |t| ad(t, 0.012, 0.055));
    l.add(&puff, 0.8 * long, 0.6);
    let spit = grains(d, 0.22, 60.0, (1000.0, 2600.0), 0.004, |t| (-t / 0.1).exp());
    l.add(&spit, long, 0.4);
    let low = breath(d, 0.55, 170.0, 620.0, |t| bump(t, 0.0, 0.14, 0.55));
    l.add(&low, long + 0.12, 0.5);
    done(l, 4200.0)
}

/// A floor chart unrolled: the cord slipped, stiff parchment drawn open in
/// two pulls, crackling, and patted flat.
pub(super) fn chart_opened(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    for loud in [0.8, 1.0] {
        let long = d.range(0.2, 0.25);
        let pull = |t: f32| bump(t, 0.0, 0.25 * long, long);
        l.add(&chafe(d, long, 520.0, &PARCHMENT, pull), at, loud);
        let crackle = grains(d, long, 110.0, (1100.0, 3400.0), 0.004, pull);
        l.add(&crackle, at, 0.6 * loud);
        at += long * d.range(0.85, 1.0);
    }
    let hit = tap(d, 0.003, 1800.0);
    let f = d.vary(240.0, 0.08);
    let flat = solid(d, &hit, f, &[1.0, 1.7, 2.7], 0.05, 2400.0);
    l.add(&flat, at + 0.02, 0.45);
    drive(&mut l.buf, 1.8);
    done(l, 5000.0)
}

/// Oil wiped along a weapon: the rag drawn up it and back, slick and close,
/// with the wet in it, and the steel barely answering.
pub(super) fn oil_wiped(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    for (long, loud) in [(0.26, 1.0), (0.2, 0.75)] {
        let long = d.vary(long, 0.08);
        let stroke = |t: f32| bump(t, 0.0, 0.3 * long, long);
        l.add(&chafe(d, long, 620.0, &SLICK, stroke), at, loud);
        let wet = grains(d, long, 90.0, (420.0, 1300.0), 0.006, stroke);
        l.add(&wet, at, 0.5 * loud);
        at += long + d.range(0.02, 0.05);
    }
    let steel = pane(d, 900.0, 0.12);
    l.add(&steel, 0.02, 0.1);
    drive(&mut l.buf, 1.8);
    done(l, 3500.0)
}

#[cfg(test)]
mod tests {
    use super::super::{SoundId, mean};
    use crate::sound::{analysis::measure, dsp::samples};

    const HANDS: [SoundId; 3] = [SoundId::CandleLit, SoundId::ChartOpened, SoundId::OilWiped];

    #[test]
    fn they_are_short_and_nothing_hisses() {
        for id in HANDS.into_iter().chain([SoundId::FrostBurst]) {
            let m = mean(id);
            assert!(m.seconds < 1.0, "{id:?}: {m:?}");
            assert!((400.0..3200.0).contains(&m.centroid), "{id:?}: {m:?}");
        }
        // Glass is the brightest of them.
        for id in HANDS {
            assert!(
                mean(SoundId::FrostBurst).centroid > mean(id).centroid,
                "{id:?}"
            );
        }
    }

    #[test]
    fn the_flask_breaks_first_and_its_cold_dies_away() {
        for v in 0..SoundId::FrostBurst.variants() {
            let s = SoundId::FrostBurst.render(v);
            let rms = |a: f32, b: f32| measure(&s[samples(a)..samples(b).min(s.len())]).rms;
            let (crack, cold, last) = (rms(0.0, 0.05), rms(0.1, 0.2), rms(0.3, 0.4));
            assert!(crack > cold && cold > last, "{v}: {crack} {cold} {last}");
        }
    }
}
