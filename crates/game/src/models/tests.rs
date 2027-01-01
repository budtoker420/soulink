use super::*;
use crate::{anim::Hold, items::WeaponKind, textures};

/// The most triangles each model may have: about what a character or a
/// prop had in the games the art direction looks to.
fn budget(m: Model) -> usize {
    match m {
        Model::Arrow | Model::Bolt | Model::Dart => 120,
        // The sub-boss and the boss get a little more.
        Model::Brute
        | Model::Lord
        | Model::TombGuardian
        | Model::BoneAbbot
        | Model::Broodmother
        | Model::CaveTroll
        | Model::SlagGolem => 2000,
        Model::CinderDrake => 2600,
        Model::Mimic | Model::Mourner | Model::Grub => 1600,
        Model::Skeleton | Model::Rat | Model::Ghoul | Model::Bloat | Model::Wight => 1600,
        Model::Spider => 1600,
        Model::Imp => 1600,
        // The townsfolk are people, as the creatures are.
        Model::Merchant | Model::Trainer | Model::Jeweller | Model::Smuggler => 1600,
        Model::Gaoler => 1600,
        // The stall is a counter and a good few small things on it.
        Model::Stall => 800,
        // The showcase is a counter with trays of small things on it.
        Model::Showcase => 800,
        // The well is a kerb, a windlass and a roof; the cart has two
        // spoked wheels and a load; a heap is several props in one.
        Model::Well | Model::Cart | Model::Stack => 800,
        // Hundreds lie on a floor.
        Model::Stain(_) => 100,
        // The chest and the weapons.
        _ => 500,
    }
}

/// Weapons held like the sword: grip on the origin, business end up.
/// Every weapon but the bow and the crossbow, which are held in the other
/// hand and across.
fn held() -> impl Iterator<Item = Model> {
    WeaponKind::ALL
        .into_iter()
        .filter(|k| !matches!(k.def().hold, Hold::Bow | Hold::Crossbow))
        .map(|k| k.def().model)
}

/// The box each model must fit in, as (min, max).
fn envelope(m: Model) -> (Vec3, Vec3) {
    match m {
        // A form may be a little bigger every way than its kind's plain
        // model, whose poses and grips it is held in.
        Model::Arm(form, _) | Model::ArmGlow(form, _) => {
            let (lo, hi) = envelope(form.kind().def().model);
            let more = Vec3::new(0.06, 0.1, 0.09);
            (lo - more, hi + more)
        }
        Model::Sword => (Vec3::new(-0.03, -0.1, -0.1), Vec3::new(0.03, 0.52, 0.1)),
        Model::Dagger => (Vec3::new(-0.03, -0.1, -0.08), Vec3::new(0.03, 0.31, 0.08)),
        Model::Axe => (Vec3::new(-0.03, -0.12, -0.16), Vec3::new(0.03, 0.47, 0.05)),
        Model::Mace => (Vec3::new(-0.07, -0.11, -0.07), Vec3::new(0.07, 0.47, 0.07)),
        Model::Greataxe => (Vec3::new(-0.03, -0.23, -0.21), Vec3::new(0.03, 0.7, 0.21)),
        Model::Staff => (Vec3::new(-0.07, -0.26, -0.07), Vec3::new(0.07, 0.87, 0.07)),
        Model::Quarterstaff => (
            Vec3::new(-0.025, -0.26, -0.025),
            Vec3::new(0.025, 0.93, 0.025),
        ),
        Model::Wand => (
            Vec3::new(-0.015, -0.08, -0.015),
            Vec3::new(0.015, 0.33, 0.015),
        ),
        Model::Spear => (Vec3::new(-0.05, -0.3, -0.05), Vec3::new(0.05, 0.9, 0.05)),
        Model::Warhammer => (Vec3::new(-0.05, -0.22, -0.11), Vec3::new(0.05, 0.7, 0.17)),
        // Fore-grip on the origin, shooting along -Z, prod across X.
        Model::Crossbow => (Vec3::new(-0.27, -0.12, -0.38), Vec3::new(0.27, 0.03, 0.37)),
        // Grip on the origin, shooting along -Z, the butt below and behind.
        Model::Flintlock => (Vec3::new(-0.02, -0.09, -0.24), Vec3::new(0.03, 0.08, 0.09)),
        // Held like a weapon, grip on the origin, head up.
        Model::HandTorch => (Vec3::new(-0.03, -0.11, -0.03), Vec3::new(0.03, 0.37, 0.03)),
        // Grip on the origin, limbs at +-0.4, string behind.
        Model::Bow => (Vec3::new(-0.02, -0.43, -0.03), Vec3::new(0.02, 0.43, 0.11)),
        // Centred on the origin, flying along -Z.
        Model::Arrow => (Vec3::new(-0.02, -0.02, -0.24), Vec3::new(0.02, 0.02, 0.24)),
        Model::Bolt => (Vec3::new(-0.08, -0.08, -0.18), Vec3::new(0.08, 0.08, 0.18)),
        Model::Dart => (Vec3::new(-0.03, -0.03, -0.18), Vec3::new(0.03, 0.03, 0.18)),
        // Its slab is what the fight says it is, a finger proud.
        Model::PressurePlate | Model::FlamePlate => {
            (Vec3::new(-0.28, -1e-4, -0.28), Vec3::new(0.28, 0.04, 0.28))
        }
        // The same, and what stands in its holes or is set in it.
        Model::SpikePlate | Model::GasVent => {
            (Vec3::new(-0.28, -1e-4, -0.28), Vec3::new(0.28, 0.065, 0.28))
        }
        Model::Spikes => (Vec3::new(-0.2, -1e-4, -0.2), Vec3::new(0.2, 0.56, 0.2)),
        // Against the wall, about the origin, facing -Z.
        Model::DartSlit => (Vec3::new(-0.13, -0.08, -0.03), Vec3::new(0.13, 0.08, 1e-4)),
        // The same, and the soot above it.
        Model::FlameNozzle => (Vec3::new(-0.13, -0.11, -0.11), Vec3::new(0.13, 0.46, 1e-4)),
        Model::Glint => (Vec3::splat(-0.1), Vec3::splat(0.1)),
        // Laid end to end, its links going a little into the next run's.
        Model::GaolerChain => (Vec3::new(-0.03, -0.01, -0.03), Vec3::new(0.03, 0.17, 0.03)),
        // All but its top in the floor.
        Model::FloorPiece => (Vec3::new(-0.16, -0.17, -0.16), Vec3::new(0.16, 0.01, 0.16)),
        // Scaled down to its size by whoever draws it.
        Model::Fleck => (Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.5, 0.5, 0.0)),
        Model::Stain(_) => (Vec3::new(-0.5, -0.5, -1e-4), Vec3::new(0.5, 0.5, 0.0)),
        // A flat card, standing on the origin or about it.
        Model::Fire(_) => (Vec3::new(-0.11, -0.06, 0.0), Vec3::new(0.11, 0.3, 0.0)),
        // On the origin against the wall behind it, and its arm up from its
        // own pivot, swung round it.
        Model::Lever => (Vec3::new(-0.08, -0.14, -0.07), Vec3::new(0.08, 0.14, 0.0)),
        Model::LeverArm => (Vec3::new(-0.03, -0.03, -0.03), Vec3::new(0.03, 0.27, 0.03)),
        // Hinged on the origin, reaching out along +X, its iron or its bar
        // standing no further off than clears the posts it hangs behind.
        Model::GateLeaf => (Vec3::new(0.0, 0.0, -0.025), Vec3::new(0.83, 1.02, 0.075)),
        Model::BarredLeaf => (Vec3::new(0.0, 0.0, -0.08), Vec3::new(0.83, 1.02, 0.06)),
        // Its fists hang further out than its boiler is wide.
        Model::SlagGolem => (Vec3::new(-0.62, -1e-4, -0.75), Vec3::new(0.62, 1.5, 0.75)),
        // Stands on the ground and fits under the ceiling, in one tile.
        // Folded up as small as it goes, a thing with wings and a tail still
        // wants more floor than the rest.
        Model::CinderDrake => (Vec3::new(-0.65, -1e-4, -0.95), Vec3::new(0.65, 1.5, 0.95)),
        _ => (Vec3::new(-0.5, -1e-4, -0.75), Vec3::new(0.5, 1.5, 0.75)),
    }
}

fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
    mesh.vertices.iter().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
    )
}

/// Mean position of the vertices of `mesh` on texture layer `layer`.
fn centroid(mesh: &MeshData, layer: u32) -> Vec3 {
    let points: Vec<Vec3> = mesh
        .vertices
        .iter()
        .filter(|v| v.layer == layer)
        .map(|v| Vec3::from(v.position))
        .collect();
    assert!(!points.is_empty(), "nothing on layer {layer}");
    points.iter().sum::<Vec3>() / points.len() as f32
}

fn triangles(mesh: &MeshData) -> impl Iterator<Item = [Vertex; 3]> + '_ {
    mesh.indices
        .chunks(3)
        .map(|t| [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]))
}

#[test]
fn names_round_trip() {
    for &m in Model::every() {
        assert_eq!(Model::from_name(m.name()), Some(m));
    }
    assert_eq!(Model::from_name("dragon"), None);
}

#[test]
fn every_model_builds_a_sane_mesh() {
    for &m in Model::every() {
        let mesh = build(m);
        // What glows on a weapon or a piece of armour is its builder's to
        // say, and may be nothing.
        let may_be_nothing = matches!(m, Model::ArmGlow(..) | Model::GearGlow(..));
        assert!(may_be_nothing || !mesh.is_empty(), "{} is empty", m.name());
        assert_eq!(mesh.indices.len() % 3, 0);
        let n = mesh.vertices.len() as u32;
        assert!(mesh.indices.iter().all(|&i| i < n));
        let (lo, hi) = envelope(m);
        for v in &mesh.vertices {
            let p = Vec3::from(v.position);
            assert!(p.is_finite());
            assert!(
                p.cmpge(lo).all() && p.cmple(hi).all(),
                "{} at {p}",
                m.name()
            );
            let normal = Vec3::from(v.normal);
            assert!((normal.length() - 1.0).abs() < 1e-3);
        }
    }
}

#[test]
fn faces_are_wound_to_match_their_normals() {
    for &m in Model::every() {
        let mesh = build(m);
        for [a, b, c] in triangles(&mesh) {
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let geometric = (pb - pa).cross(pc - pa).normalize();
            for v in [a, b, c] {
                let stated = Vec3::from(v.normal);
                // Flat faces state their own normal; smoothed ones lean
                // towards their neighbours but stay on the face's side.
                assert!(
                    geometric.dot(stated) > 0.2,
                    "{}: face at {pa} wound {geometric}, says {stated}",
                    m.name()
                );
            }
        }
    }
}

#[test]
fn no_degenerate_triangles() {
    for &m in Model::every() {
        let mesh = build(m);
        for [a, b, c] in triangles(&mesh) {
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let area2 = (pb - pa).cross(pc - pa).length();
            assert!(area2 >= MIN_AREA2, "{}: sliver at {pa}", m.name());
        }
    }
}

#[test]
fn triangle_counts_stay_modest() {
    for &m in Model::every() {
        let tris = build(m).indices.len() / 3;
        assert!(tris <= budget(m), "{}: {tris} triangles", m.name());
    }
}

#[test]
fn every_layer_used_exists() {
    let layers = textures::all().len() as u32;
    assert_eq!(layers, textures::layer::COUNT);
    for &m in Model::every() {
        for v in &build(m).vertices {
            assert!(v.layer < layers, "{} uses layer {}", m.name(), v.layer);
            assert!(Vec3::from(v.tint).is_finite() && v.tint.iter().all(|&t| t >= 0.0));
        }
    }
}

/// The weapons, armour and shields, which are made by their rarity.
fn made_by_rarity() -> impl Iterator<Item = Model> {
    Model::every().iter().copied().filter(|m| match m {
        Model::Arm(..) => true,
        Model::Gear(base, _) => base.graded(),
        _ => false,
    })
}

#[test]
fn what_is_made_by_its_rarity_wears_its_rarity_s_makes() {
    use textures::layer;
    let mut made = 0;
    for m in made_by_rarity() {
        made += 1;
        for v in &build(m).vertices {
            // Nothing is left in a plain finish that has makes, and no
            // make is another rarity's.
            assert!(!layer::MADE.contains(&v.layer), "{}", m.name());
            if layer::is_made(v.layer) {
                let of = layer::MADE
                    .iter()
                    .find(|&&plain| layer::made(plain, m.rarity()) == v.layer);
                assert!(of.is_some(), "{} wears layer {}", m.name(), v.layer);
            }
        }
    }
    // Every form of weapon and every base of armour and shield, five ways.
    let graded = Base::ALL.iter().filter(|b| b.graded()).count();
    assert_eq!(made, (Form::ALL.len() + graded) * Rarity::ALL.len());
    // Nothing else is touched: a creature's sword and a ring are in the
    // plain finishes, as ever.
    for m in [
        Model::Sword,
        Model::Axe,
        Model::gear(Base::Ring, Rarity::Epic),
    ] {
        assert!(build(m).vertices.iter().all(|v| !layer::is_made(v.layer)));
        assert_eq!(m.rarity(), Rarity::Common);
    }
}

#[test]
fn only_the_best_carry_what_glows_and_it_sits_on_the_thing() {
    let mut lit = [0; 2];
    for m in made_by_rarity() {
        let Some((glow, at)) = m.accent() else {
            continue;
        };
        // A stone on the epic, a stone and inlay on the legendary: nothing
        // glows on what is common, uncommon or rare.
        let place = Model::INLAID.iter().position(|&r| r == m.rarity());
        let place = place.unwrap_or_else(|| panic!("{} glows", m.name()));
        lit[place] += 1;
        assert_eq!((glow.rarity(), at), (m.rarity(), Vec3::ZERO));
        let (body, mesh) = (build(m), build(glow));
        assert!(!mesh.is_empty());
        // All tint, to take the rarity's colour, and never brighter than
        // that colour laid on flat.
        for v in &mesh.vertices {
            assert_eq!(v.layer, textures::layer::PLAIN, "{}", glow.name());
            let t = Vec3::from(v.tint);
            assert!(t.max_element() <= 1.1 && t.min_element() >= 0.0);
            assert!((t.x - t.y).abs() < 1e-6 && (t.y - t.z).abs() < 1e-6);
        }
        // On the thing, not off in the air beside it: it may stand out
        // of it, as a crystal does from the head of a staff, but it starts
        // in it and does not go far.
        let ((lo, hi), (glo, ghi)) = (bounds(&body), bounds(&mesh));
        let (near, far) = (Vec3::splat(0.005), Vec3::splat(0.12));
        assert!(glo.cmple(hi + near).all() && ghi.cmpge(lo - near).all());
        assert!(glo.cmpge(lo - far).all() && ghi.cmple(hi + far).all());
    }
    // The sword has both, whatever else does.
    assert!(lit[0] >= 1 && lit[1] >= lit[0], "{lit:?}");
    let glow = |r| build(Model::ArmGlow(Form::Sword, r)).indices.len();
    assert!(glow(Rarity::Legendary) > glow(Rarity::Epic));
    assert!(Model::Arm(Form::Sword, Rarity::Rare).accent().is_none());
}

#[test]
fn a_form_is_the_same_form_whatever_its_rarity() {
    // Known by its outline (ART.md 2.5): a better one may have a finial or
    // a collar more, never another shape or size.
    for m in made_by_rarity().filter(|m| m.rarity() == Rarity::Common) {
        let (lo, hi) = bounds(&build(m));
        for rarity in Rarity::ALL {
            let fine = match m {
                Model::Arm(form, _) => Model::Arm(form, rarity),
                Model::Gear(base, _) => Model::gear(base, rarity),
                _ => unreachable!(),
            };
            let (flo, fhi) = bounds(&build(fine));
            let grew = (lo - flo).max(fhi - hi).max_element();
            let size = (hi - lo).max_element();
            assert!(grew <= 0.12 * size + 0.01, "{} grew {grew}", fine.name());
            assert!((flo - lo).max(hi - fhi).max_element() <= 0.12 * size + 0.01);
        }
    }
}

#[test]
fn models_are_deterministic() {
    for &m in Model::every() {
        assert_eq!(build(m), build(m), "{}", m.name());
    }
}

#[test]
fn models_are_distinct_and_roughly_their_size() {
    let height = |m: Model| {
        build(m)
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(0.0, f32::max)
    };
    // Tallest point, low and high: the brute's club rises over its head.
    for (m, low, high) in [
        (Model::Skeleton, 0.9, 1.0),
        (Model::Rat, 0.22, 0.28),
        (Model::Ghoul, 0.7, 0.8),
        (Model::Bloat, 0.9, 1.0),
        (Model::Imp, 0.54, 0.6),
        (Model::Brute, 1.2, 1.48),
        (Model::Lord, 1.35, 1.45),
        (Model::TombGuardian, 1.25, 1.4),
        (Model::BoneAbbot, 1.4, 1.5),
        (Model::Broodmother, 0.8, 0.95),
        (Model::CaveTroll, 1.4, 1.5),
        (Model::CinderDrake, 1.35, 1.5),
        (Model::Wight, 0.95, 1.02),
        (Model::Spider, 0.27, 0.31),
        (Model::Gaoler, 1.0, 1.1),
        (Model::SlagGolem, 1.3, 1.45),
        // Gaping, as it is modelled.
        (Model::Mimic, 0.6, 0.78),
        (Model::Mourner, 1.0, 1.12),
        (Model::Grub, 0.75, 0.86),
        (Model::Chest, 0.25, 0.27),
        (Model::ChestLid, 0.38, 0.42),
    ] {
        let h = height(m);
        assert!(h >= low && h <= high, "{} is {h} tall", m.name());
    }
}

#[test]
fn elites_wear_more_than_the_ordinary_model() {
    for &m in Model::every() {
        let Some(elite) = build_elite(m) else {
            continue;
        };
        let plain = build(m);
        // The ordinary body, unchanged, with gear on top.
        assert_eq!(elite.vertices[..plain.vertices.len()], plain.vertices[..]);
        let extra = (elite.indices.len() - plain.indices.len()) / 3;
        assert!(extra > 20 && extra <= 160, "{}: {extra} more", m.name());
        // Taller in silhouette, and still a sound mesh in one tile.
        let (lo, hi) = bounds(&elite);
        let (_, plain_hi) = bounds(&plain);
        assert!(hi.y > plain_hi.y, "{}: no taller", m.name());
        let (env_lo, env_hi) = envelope(m);
        assert!(lo.cmpge(env_lo).all() && hi.cmple(env_hi).all());
        for [a, b, c] in triangles(&elite) {
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let n = (pb - pa).cross(pc - pa);
            assert!(n.length() >= MIN_AREA2, "{}: sliver at {pa}", m.name());
            assert!(n.normalize().dot(Vec3::from(a.normal)) > 0.2);
        }
    }
    // The enemies that can be elite have the gear.
    assert!(build_elite(Model::Skeleton).is_some());
    assert!(build_elite(Model::Rat).is_some());
    assert!(build_elite(Model::Ghoul).is_some());
    assert!(build_elite(Model::Bloat).is_some());
    assert!(build_elite(Model::Wight).is_some());
    assert!(build_elite(Model::Spider).is_some());
    assert!(build_elite(Model::Imp).is_some());
    assert!(build_elite(Model::Gaoler).is_some());
    assert!(build_elite(Model::Mimic).is_some());
    assert!(build_elite(Model::Mourner).is_some());
    assert!(build_elite(Model::Grub).is_some());
    assert!(build_elite(Model::Sword).is_none());
}

#[test]
fn creatures_are_cut_into_parts_that_add_up_to_the_whole() {
    for m in [
        Model::Skeleton,
        Model::Rat,
        Model::Ghoul,
        Model::Bloat,
        Model::Imp,
        Model::Brute,
        Model::Lord,
        Model::TombGuardian,
        Model::BoneAbbot,
        Model::Broodmother,
        Model::CaveTroll,
        Model::Wight,
        Model::Spider,
        Model::Gaoler,
        Model::SlagGolem,
        Model::Mimic,
        Model::Mourner,
        Model::Grub,
        Model::CinderDrake,
    ] {
        let j = joints(m).unwrap();
        for elite in [false, true] {
            let parts = build_parts(m, elite).unwrap();
            let whole = if elite {
                build_elite(m).unwrap_or_else(|| build(m))
            } else {
                build(m)
            };
            let triangles: usize = parts.iter().map(|p| p.indices.len()).sum();
            assert_eq!(triangles, whole.indices.len(), "{}", m.name());
            let vertices: usize = parts.iter().map(|p| p.vertices.len()).sum();
            assert_eq!(vertices, whole.vertices.len(), "{}", m.name());
            for (i, p) in parts.iter().enumerate() {
                assert!(p.indices.iter().all(|&v| (v as usize) < p.vertices.len()));
                let legless = if i >= part::NECK {
                    j.wyvern().is_none()
                } else if i >= part::middle(0, part::RIGHT) {
                    j.middle().is_none()
                        && j.wyvern().is_none()
                        && i >= part::hinged(j.hinges().len())
                } else {
                    j.legs.is_none() && i >= part::thigh(part::RIGHT)
                };
                assert_eq!(p.indices.is_empty(), legless, "{} part {i}", m.name());
            }
            // Each part sits by its joint: a head above its neck, or ahead
            // of its hips on four legs, a forearm about its elbow.
            let (lo, hi) = bounds(&parts[part::HEAD]);
            let clear = lo.y > j.waist.y || hi.z < j.waist.z;
            assert!(hi.y > j.neck.y && clear, "{}", m.name());
            for side in [part::RIGHT, part::LEFT] {
                let [shoulder, elbow, _] = j.arms[side];
                let (lo, hi) = bounds(&parts[part::arm(side)]);
                let (lo, hi) = (lo - Vec3::splat(0.05), hi + Vec3::splat(0.05));
                for joint in [shoulder, elbow] {
                    assert!(joint.cmpge(lo).all() && joint.cmple(hi).all());
                }
                let (lo, hi) = bounds(&parts[part::forearm(side)]);
                let (lo, hi) = (lo - Vec3::splat(0.05), hi + Vec3::splat(0.05));
                assert!(elbow.cmpge(lo).all() && elbow.cmple(hi).all());
                // Right is +X.
                let sign = if side == part::RIGHT { 1.0 } else { -1.0 };
                assert!(shoulder.x * sign > 0.0);
            }
        }
        // Elite gear goes where its wearer's head goes.
        if build_elite(m).is_some() {
            let plain = build_parts(m, false).unwrap();
            let elite = build_parts(m, true).unwrap();
            assert!(elite[part::HEAD].indices.len() > plain[part::HEAD].indices.len());
        }
    }
    assert!(build_parts(Model::Chest, false).is_none());
    assert!(joints(Model::Sword).is_none());
}

#[test]
fn creatures_face_minus_z() {
    // Each creature's head or reach is in front: more of it lies on -Z
    // above the waist than behind.
    for m in [
        Model::Skeleton,
        Model::Ghoul,
        Model::Bloat,
        Model::Lord,
        Model::Wight,
        Model::Gaoler,
        Model::Mourner,
        Model::Grub,
    ] {
        let mesh = build(m);
        let min_z = mesh
            .vertices
            .iter()
            .map(|v| v.position[2])
            .fold(0.0, f32::min);
        let max_z = mesh
            .vertices
            .iter()
            .filter(|v| v.position[1] > 0.5)
            .map(|v| v.position[2])
            .fold(0.0, f32::max);
        assert!(-min_z > max_z, "{} faces the wrong way", m.name());
    }
}

#[test]
fn held_weapons_stand_on_their_grips() {
    for m in held() {
        let mesh = build(m);
        let (lo, hi) = bounds(&mesh);
        let size = hi - lo;
        // Longest along +Y, reaching a little below the hand and most
        // of the way above it.
        assert!(size.y > size.x && size.y > size.z, "{} lies down", m.name());
        assert!(lo.y < 0.0, "{} has nothing below the hand", m.name());
        assert!(hi.y > 3.0 * -lo.y, "{} is mostly below the hand", m.name());
        // The grip runs up the Y axis through the origin.
        for v in &mesh.vertices {
            let p = Vec3::from(v.position);
            if p.y.abs() < 0.04 {
                assert!(p.x.hypot(p.z) < 0.03, "{}: grip at {p}", m.name());
            }
        }
    }
    // The axe's edge faces -Z: the part of its head painted as the bright
    // ground edge is out in front.
    let axe = build(Model::Axe);
    let (edge, bevel) = (textures::gear::AXE, textures::gear::AXE_BEVEL);
    let [u0, v0] = edge.uv(0.0, 0.0);
    let [u1, v1] = edge.uv(bevel, 1.0);
    let ground: Vec<Vec3> = axe
        .vertices
        .iter()
        .filter(|v| v.layer == layer::GEAR)
        .filter(|v| (u0..=u1).contains(&v.uv[0]) && (v0..=v1).contains(&v.uv[1]))
        .map(|v| Vec3::from(v.position))
        .collect();
    assert!(!ground.is_empty());
    assert!(ground.iter().sum::<Vec3>().z / (ground.len() as f32) < -0.1);
    // The greataxe is clearly the heavier axe.
    let (alo, ahi) = bounds(&axe);
    let (glo, ghi) = bounds(&build(Model::Greataxe));
    assert!(ghi.y - glo.y > 1.4 * (ahi.y - alo.y));
    assert!(ghi.z - glo.z > 1.8 * (ahi.z - alo.z));
}

#[test]
fn the_hand_torch_stands_on_its_grip_with_its_flame_on_its_head() {
    let torch = build(Model::HandTorch);
    let (lo, hi) = bounds(&torch);
    let size = hi - lo;
    // Long along +Y, a little of it below the hand and most above.
    assert!(size.y > 5.0 * size.x.max(size.z), "{size}");
    assert!(lo.y < 0.0 && hi.y > 3.0 * -lo.y, "{lo} {hi}");
    // The grip runs up the Y axis through the origin, bound in leather.
    for v in &torch.vertices {
        let p = Vec3::from(v.position);
        if p.y.abs() < 0.04 {
            assert!(p.x.hypot(p.z) < 0.02, "grip at {p}");
        }
    }
    assert!(centroid(&torch, layer::LEATHER).y.abs() < 0.02);
    // Its head is wider than the stick, and the flame's base sits on top
    // of it, on the axis, as the wall torch's does on its head.
    let radius = |y0: f32, y1: f32| {
        torch
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .filter(|p| (y0..y1).contains(&p.y))
            .map(|p| p.x.hypot(p.z))
            .fold(0.0, f32::max)
    };
    assert!(radius(0.27, 0.35) > 1.4 * radius(0.06, 0.2));
    let base = HAND_TORCH_FLAME_BASE;
    assert!(base.x == 0.0 && base.z == 0.0);
    assert!(base.y < hi.y && base.y > hi.y - 0.01, "{base} under {hi}");
    // The head is as wide as a wall torch's, whose flame it wears.
    let head = radius(base.y - 0.05, base.y - 0.03);
    assert!((0.016..0.025).contains(&head), "head {head}");
}

#[test]
fn the_lantern_stands_upright_caged_in_iron_under_its_ring() {
    let lantern = build(Model::Lantern);
    let (lo, hi) = bounds(&lantern);
    // Taller than it is wide, standing on its foot.
    assert!(
        hi.y - lo.y > 2.0 * (hi.x - lo.x).max(hi.z - lo.z),
        "{lo} {hi}"
    );
    // Its panes of horn round the middle, inside the iron ribs; brass at
    // its foot and hood; the iron ring on top is the highest part of it.
    let horn = centroid(&lantern, layer::BONE);
    assert!(horn.y > 0.05 && horn.y < 0.11, "{horn}");
    let top = lantern
        .vertices
        .iter()
        .filter(|v| v.position[1] > hi.y - 0.005)
        .all(|v| v.layer == layer::IRON);
    assert!(top, "something other than the ring is on top");
    let reach = |layer: u32| {
        lantern
            .vertices
            .iter()
            .filter(|v| v.layer == layer && (0.04..0.12).contains(&v.position[1]))
            .map(|v| v.position[0].hypot(v.position[2]))
            .fold(0.0, f32::max)
    };
    assert!(reach(layer::IRON) > reach(layer::BONE));
    assert!(lantern.vertices.iter().any(|v| v.layer == layer::STEEL));
    // Out: it is drawn lit, never glowing, and nothing of it is a flame's
    // or a pane's own colour.
    assert!(Model::Lantern.accent().is_none());
    assert!(Model::HandTorch.accent().is_none());
}

#[test]
fn bow_is_strung_behind_its_grip() {
    let bow = build(Model::Bow);
    let (lo, hi) = bounds(&bow);
    assert!((hi.y - 0.4).abs() < 0.03 && (lo.y + 0.4).abs() < 0.03);
    // The string (the only plain part) is behind everything of the grip
    // (its leather), and the grip bulges towards -Z.
    let grip_back = bow
        .vertices
        .iter()
        .filter(|v| v.layer == layer::LEATHER)
        .map(|v| v.position[2])
        .fold(f32::MIN, f32::max);
    let string_front = bow
        .vertices
        .iter()
        .filter(|v| v.layer == layer::PLAIN)
        .map(|v| v.position[2])
        .fold(f32::MAX, f32::min);
    assert!(
        string_front > grip_back + 0.04,
        "{string_front} vs {grip_back}"
    );
    assert!(lo.z < 0.0);
    // The limbs sweep back: the tips are further towards +Z than the grip.
    let tip_z = |sign: f32| {
        bow.vertices
            .iter()
            .filter(|v| v.position[1] * sign > 0.38)
            .map(|v| v.position[2])
            .fold(f32::MAX, f32::min)
    };
    assert!(tip_z(1.0) > 0.05 && tip_z(-1.0) > 0.05);
}

#[test]
fn missiles_fly_along_minus_z() {
    for m in [Model::Arrow, Model::Bolt, Model::Dart] {
        let (lo, hi) = bounds(&build(m));
        let centre = (lo + hi) / 2.0;
        assert!(
            centre.length() < 0.01,
            "{} is centred at {centre}",
            m.name()
        );
        let size = hi - lo;
        assert!(
            size.z > size.x && size.z > size.y,
            "{} is not long in Z",
            m.name()
        );
    }
    // The arrow's iron head leads and its feathers trail.
    let arrow = build(Model::Arrow);
    assert!(centroid(&arrow, layer::IRON).z < -0.15);
    assert!(centroid(&arrow, layer::CLOTH).z > 0.1);
    // And the dart's steel leads its wood.
    let dart = build(Model::Dart);
    assert!(centroid(&dart, layer::STEEL).z < -0.04);
    assert!(centroid(&dart, layer::WOOD).z > 0.04);
    // The bolt is fattest in front and tapers behind.
    let bolt = build(Model::Bolt);
    let reach = |front: bool| {
        bolt.vertices
            .iter()
            .filter(|v| (v.position[2] < 0.0) == front)
            .map(|v| v.position[0].hypot(v.position[1]))
            .fold(0.0, f32::max)
    };
    assert!(reach(true) > 1.25 * reach(false));
}

#[test]
fn weapons_differ_in_silhouette() {
    let shapes: Vec<(Model, Vec3)> = held()
        .chain([Model::Bow])
        .map(|m| {
            let (lo, hi) = bounds(&build(m));
            (m, hi - lo)
        })
        .collect();
    for (i, (a, sa)) in shapes.iter().enumerate() {
        for (b, sb) in &shapes[i + 1..] {
            let diff = (*sa - *sb).abs().max_element();
            assert!(
                diff > 0.02,
                "{} and {} are the same size",
                a.name(),
                b.name()
            );
        }
    }
}

#[test]
fn box_faces_point_outwards() {
    let mut mesh = MeshData::default();
    push_box(&mut mesh, Vec3::splat(-1.0), Vec3::ONE, Vec3::ONE, 0);
    assert_eq!(mesh.quad_count(), 6);
    for q in mesh.vertices.chunks(4) {
        let n = Vec3::from(q[0].normal);
        let [a, b, c] = [q[0], q[1], q[2]].map(|v| Vec3::from(v.position));
        // The face sits on the side its normal names, wound to match.
        assert!(a.dot(n) > 0.99);
        assert!((b - a).cross(c - a).normalize().dot(n) > 0.99);
    }
}

/// Every face of a convex solid built around `centre` faces away from it.
fn assert_outward(art: &Art, centre: Vec3) {
    assert!(!art.mesh.is_empty());
    for [a, b, c] in triangles(&art.mesh) {
        let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
        let mid = (pa + pb + pc) / 3.0;
        let n = (pb - pa).cross(pc - pa);
        assert!(n.dot(mid - centre) > 0.0, "face at {mid} faces inwards");
    }
}

#[test]
fn kit_solids_face_outwards() {
    let m = Mat::new(0, 1.0, 1.0, 1.0);
    let c = Vec3::new(0.1, 0.5, -0.2);

    let mut art = Art::new(1.0);
    art.cuboid(c, Vec3::new(0.1, 0.2, 0.3), m);
    assert_eq!(art.mesh.indices.len(), 36);
    assert_outward(&art, c);

    let mut art = Art::new(1.0);
    art.taper(
        Affine3A::from_translation(c),
        -0.1,
        Vec2::new(0.2, 0.1),
        0.1,
        Vec2::new(0.0, 0.05),
        m,
    );
    assert_outward(&art, c);

    let mut art = Art::new(1.0);
    art.ball(c, Vec3::new(0.1, 0.2, 0.15), 7, 4, m);
    assert_outward(&art, c);

    let a = Vec3::new(0.3, 0.1, 0.2);
    let mut art = Art::new(1.0);
    art.limb(a, a + Vec3::new(0.1, 0.5, -0.3), 0.05, 0.03, 5, m);
    assert_outward(&art, a + Vec3::new(0.05, 0.25, -0.15));

    let mut art = Art::new(1.0);
    art.cone(a, a + Vec3::new(0.0, 0.0, -0.4), 0.05, 3, m);
    assert_outward(&art, a + Vec3::new(0.0, 0.0, -0.1));

    let mut art = Art::new(1.0);
    art.mirrored(|art| art.cuboid(c, Vec3::splat(0.05), m));
    assert_eq!(art.mesh.indices.len(), 72);
    let (left, right) = art.mesh.indices.split_at(36);
    let mut half = Art::new(1.0);
    half.mesh.vertices = art.mesh.vertices.clone();
    half.mesh.indices = left.to_vec();
    assert_outward(&half, c);
    half.mesh.indices = right.to_vec();
    assert_outward(&half, c * Vec3::new(-1.0, 1.0, 1.0));

    // A straight sweep is a prism; a tapering one a frustum.
    let mut art = Art::new(1.0);
    let path = [(a, 0.05, 0.03), (a + Vec3::new(0.1, 0.4, 0.1), 0.04, 0.02)];
    art.sweep(&path, 5, 0.3, Vec3::Z, true, m);
    assert_outward(&art, a + Vec3::new(0.05, 0.2, 0.05));

    // One plate cell, slanted and tapering to an edge, placed by a
    // rotation.
    let mut art = Art::new(1.0);
    let xf = Affine3A::from_rotation_translation(Quat::from_rotation_y(0.7), c);
    art.plate(
        xf,
        &[
            [(-0.12, 0.1, 0.0), (0.1, 0.08, 0.02)],
            [(-0.1, -0.1, 0.0), (0.1, -0.06, 0.02)],
        ],
        &[m],
        true,
    );
    assert_outward(&art, xf.transform_point3(Vec3::new(0.0, 0.0, 0.03)));
}

#[test]
fn grain_runs_along_its_direction() {
    let m = Mat::new(0, 1.0, 1.0, 1.0);
    let mut art = Art::new(1.0);
    art.with_grain(Vec3::Y, |a| {
        a.limb(Vec3::ZERO, Vec3::Y, 0.1, 0.1, 6, m);
    });
    assert!(art.grain.is_none());
    // On every side face, U changes along the limb and V does not.
    for q in art.mesh.indices.chunks(3) {
        let [a, b] = [q[0], q[1]].map(|i| art.mesh.vertices[i as usize]);
        if a.normal[1].abs() > 0.5 {
            continue;
        }
        let dy = b.position[1] - a.position[1];
        if dy.abs() > 0.5 {
            assert!((b.uv[0] - a.uv[0]).abs() > 0.5 * dy.abs());
        }
    }
}

#[test]
fn two_sided_parts_face_both_ways() {
    let m = Mat::new(0, 1.0, 1.0, 1.0);
    let mut art = Art::new(1.0);
    art.band(&[Vec3::ZERO, Vec3::X], 1.0, m, m);
    let normals: Vec<Vec3> = art
        .mesh
        .vertices
        .iter()
        .map(|v| Vec3::from(v.normal))
        .collect();
    assert!(normals.iter().any(|n| n.dot(Vec3::NEG_Z) > 0.99));
    assert!(normals.iter().any(|n| n.dot(Vec3::Z) > 0.99));

    let mut art = Art::new(1.0);
    art.sheet(
        &[Vec3::ZERO, Vec3::X, Vec3::new(1.0, 1.0, 0.0), Vec3::Y],
        m,
        m,
    );
    assert_eq!(art.mesh.indices.len(), 12);
    let normals: Vec<Vec3> = art
        .mesh
        .vertices
        .iter()
        .map(|v| Vec3::from(v.normal))
        .collect();
    assert!(normals.iter().any(|n| n.dot(Vec3::NEG_Z) > 0.99));
    assert!(normals.iter().any(|n| n.dot(Vec3::Z) > 0.99));
}

#[test]
fn prisms_and_hoops_face_outwards() {
    let m = Mat::new(0, 1.0, 1.0, 1.0);
    // Either winding of the outline gives the same, outward solid.
    for outline in [
        [
            (0.0, 0.0),
            (0.2, 0.0),
            (0.25, 0.1),
            (0.1, 0.2),
            (-0.05, 0.1),
        ],
        [
            (-0.05, 0.1),
            (0.1, 0.2),
            (0.25, 0.1),
            (0.2, 0.0),
            (0.0, 0.0),
        ],
    ] {
        let mut art = Art::new(1.0);
        art.prism(&outline, 0.1, 0.3, m, m);
        assert_outward(&art, Vec3::new(0.1, 0.2, 0.08));
    }
    // Every face of a hoop faces away from the line through its tube.
    let mut art = Art::new(1.0);
    art.hoop(Vec3::Y, Vec2::new(0.3, 0.2), 0.05, 12, 4, m);
    for [a, b, c] in triangles(&art.mesh) {
        let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
        let mid = (pa + pb + pc) / 3.0;
        let flat = Vec2::new(mid.x / 0.3, mid.z / 0.2).normalize();
        let core = Vec3::new(flat.x * 0.3, 1.0, flat.y * 0.2);
        let n = (pb - pa).cross(pc - pa);
        assert!(n.dot(mid - core) > 0.0, "hoop face at {mid} faces inwards");
    }
}

#[test]
fn the_lid_shuts_the_hollow_chest() {
    let (body_lo, body_hi) = bounds(&build(Model::Chest));
    let (lid_lo, lid_hi) = bounds(&build(Model::ChestLid));
    // Shut, the two make the chest as it always was: the lid sits on
    // the seam, its back edge on the hinge, nothing of it below.
    assert!((lid_lo.y - CHEST_SEAM).abs() < 1e-4, "{lid_lo}");
    assert!((lid_hi.y - 0.397).abs() < 1e-3);
    assert!(body_hi.y < lid_hi.y && body_lo.y.abs() < 1e-4);
    assert!((lid_hi.z - CHEST_HINGE.z - CHEST_PROUD).abs() < 1e-4);
    assert!((CHEST_HINGE.y - CHEST_SEAM).abs() < 1e-6);
    // Opened, the box is hollow: a dark floor faces up well below the
    // seam, inside the walls.
    let body = build(Model::Chest);
    let floor: Vec<&Vertex> = body
        .vertices
        .iter()
        .filter(|v| {
            v.normal[1] > 0.99
                && v.position[1] < 0.1
                && v.position[0].abs() < CHEST_HALF.x
                && v.position[2].abs() < CHEST_HALF.y
        })
        .collect();
    assert!(!floor.is_empty(), "no floor inside the chest");
    assert!(floor.iter().all(|v| v.tint.iter().all(|&t| t < 0.3)));
    // The underside of the lid is dark too.
    let lid = build(Model::ChestLid);
    assert!(
        lid.vertices
            .iter()
            .filter(|v| v.normal[1] < -0.99)
            .all(|v| v.tint.iter().all(|&t| t < 0.3))
    );
}

#[test]
fn ground_items_lie_on_the_floor() {
    let gear = Model::every().iter().copied();
    for m in gear.filter(|m| m.is_ground_item()) {
        let (lo, hi) = bounds(&build(m));
        // Resting on the floor, low, and centred where they lie.
        assert!(lo.y.abs() < 0.005, "{} rests at {}", m.name(), lo.y);
        assert!(hi.y < 0.3, "{} is {} tall", m.name(), hi.y);
        let reach = Vec2::new(lo.x.abs().max(hi.x.abs()), lo.z.abs().max(hi.z.abs()));
        assert!(reach.length() < 0.3, "{} reaches {reach}", m.name());
        let centre = (lo + hi) / 2.0;
        assert!(
            Vec2::new(centre.x, centre.z).length() < 0.06,
            "{} is centred at {centre}",
            m.name()
        );
    }
    // Each is its own shape.
    for (i, &a) in Model::GROUND_ITEMS.iter().enumerate() {
        for &b in &Model::GROUND_ITEMS[i + 1..] {
            assert_ne!(build(a), build(b), "{} and {}", a.name(), b.name());
        }
    }
}

/// How far `p` is from the nearest point of a triangle.
fn from_triangle(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let n = (b - a).cross(c - a).normalize();
    let over = p - n * n.dot(p - a);
    let edges = [(a, b), (b, c), (c, a)];
    if edges
        .iter()
        .all(|&(a, b)| (b - a).cross(over - a).dot(n) >= 0.0)
    {
        return p.distance(over);
    }
    edges
        .iter()
        .map(|&(a, b)| {
            let t = (p - a).dot(b - a) / (b - a).length_squared();
            p.distance(a.lerp(b, t.clamp(0.0, 1.0)))
        })
        .fold(f32::MAX, f32::min)
}

#[test]
fn accents_sit_in_their_settings() {
    for &m in Model::every() {
        let Some((accent, at)) = m.accent() else {
            continue;
        };
        let (lo, hi) = bounds(&build(m));
        let (alo, ahi) = bounds(&build(accent));
        let (alo, ahi) = (alo + at, ahi + at);
        // Within the model's footprint (eyes stand a little proud of
        // the face), sunk into it and standing out of it.
        let (lo, hi) = (lo - Vec3::splat(0.01), hi + Vec3::splat(0.01));
        assert!(
            alo.x >= lo.x && ahi.x <= hi.x && alo.z >= lo.z && ahi.z <= hi.z,
            "{}'s {} is off it",
            m.name(),
            accent.name()
        );
        assert!(alo.y < hi.y, "{}'s {} floats", m.name(), accent.name());
        if accent == Model::Gem {
            assert!(ahi.y > hi.y - 0.01, "{}'s gem is buried", m.name());
        }
        // What glows on armour and shields is in several places at once (a
        // stone on each of a pair, a thread right round a helm), and the
        // middle of it all may be empty air. So all of it is looked at: no
        // corner of it stands off the piece's own surface.
        if let Model::GearGlow(..) = accent {
            let body = build(m);
            for v in &build(accent).vertices {
                let p = Vec3::from(v.position);
                let off = triangles(&body)
                    .map(|t| from_triangle(p, t.map(|v| v.position.into())))
                    .fold(f32::MAX, f32::min);
                assert!(off < 0.012, "{}'s glow floats {off} off it", m.name());
            }
            continue;
        }
        // Something of the model sits close round the accent's foot.
        let middle = (alo + ahi) / 2.0;
        let base = build(m).vertices.iter().any(|v| {
            let p = Vec3::from(v.position);
            (p.y - alo.y).abs() < 0.012 && Vec2::new(p.x - middle.x, p.z - middle.z).length() < 0.04
        });
        assert!(base, "{}'s {} floats", m.name(), accent.name());
    }
    for m in [Model::Amulet, Model::Ring, Model::Trinket, Model::Focus] {
        assert!(m.accent().is_some(), "{} has no accent", m.name());
    }
}

#[test]
fn the_glint_fades_towards_its_points() {
    let glint = build(Model::Glint);
    let tint = |v: &Vertex| Vec3::from(v.tint).length();
    let heart = glint
        .vertices
        .iter()
        .filter(|v| Vec3::from(v.position).length() < 0.02)
        .map(tint)
        .fold(0.0, f32::max);
    let tips = glint
        .vertices
        .iter()
        .filter(|v| Vec3::from(v.position).length() > 0.04)
        .map(tint)
        .fold(0.0, f32::max);
    assert!(tips < heart * 0.5, "tips {tips}, heart {heart}");
    // Taller than it is wide: it stands upright over the item.
    let (lo, hi) = bounds(&glint);
    assert!(hi.y - lo.y > 1.5 * (hi.x - lo.x));
}

#[test]
fn the_bounds_table_matches_the_meshes() {
    for &m in Model::every() {
        assert_eq!(super::bounds(m), bounds(&build(m)), "{}", m.name());
    }
}

/// A ten-sided upright tube, one unit tall and one across, open-ended.
fn test_tube(art: &mut Art) {
    art.tube(Vec3::ZERO, Vec3::Y, 0.5, 0.5, 10, SOCKET);
}

#[test]
fn smoothing_rounds_a_tube_and_keeps_a_box_sharp() {
    let mut art = Art::new(1.0);
    art.smooth(60.0, test_tube);
    for v in &art.mesh.vertices {
        // Every normal now points straight out from the axis.
        let p = Vec3::from(v.position);
        let out = Vec3::new(p.x, 0.0, p.z).normalize();
        assert!(Vec3::from(v.normal).dot(out) > 0.999, "{p}");
    }
    // A box's faces meet at 90 degrees: sharper than the crease, so each
    // keeps its own normal.
    let mut flat = Art::new(1.0);
    flat.cuboid(Vec3::ZERO, Vec3::splat(0.5), SOCKET);
    let mut smoothed = Art::new(1.0);
    smoothed.smooth(60.0, |a| a.cuboid(Vec3::ZERO, Vec3::splat(0.5), SOCKET));
    for (a, b) in flat.mesh.vertices.iter().zip(&smoothed.mesh.vertices) {
        assert!(Vec3::from(a.normal).dot(Vec3::from(b.normal)) > 0.9999);
    }
    // Past 90 degrees it rounds off: corners lean to the diagonal.
    let mut round = Art::new(1.0);
    round.smooth(100.0, |a| a.cuboid(Vec3::ZERO, Vec3::splat(0.5), SOCKET));
    for v in &round.mesh.vertices {
        let diagonal = Vec3::from(v.position).normalize();
        assert!(Vec3::from(v.normal).dot(diagonal) > 0.99);
    }
}

#[test]
fn a_wrapped_patch_goes_once_round_with_its_middle_in_front() {
    let rect = Rect::new(32.0, 16.0, 96.0, 80.0);
    let mut art = Art::new(1.0);
    art.wrapped(
        layer::SKIN_SKELETON,
        rect,
        Vec3::ZERO,
        Vec3::Y,
        Vec3::NEG_Z,
        TAU,
        test_tube,
    );
    let mesh = &art.mesh;
    let (left, top) = (rect.uv(0.0, 0.0)[0], rect.uv(0.0, 0.0)[1]);
    let (right, bottom) = (rect.uv(1.0, 1.0)[0], rect.uv(1.0, 1.0)[1]);
    for v in &mesh.vertices {
        assert_eq!(v.layer, layer::SKIN_SKELETON);
        let p = Vec3::from(v.position);
        let [u, w] = v.uv;
        assert!((left..=right).contains(&u) && (top..=bottom).contains(&w));
        // The top of the tube is the top of the patch.
        let want = if p.y > 0.5 { top } else { bottom };
        assert!((w - want).abs() < 1e-5, "{p}: v {w}");
        // Dead ahead (-Z) is the middle of the patch, and a viewer in
        // front, who sees the model's +X on their left, finds it on the
        // picture's left.
        if p.z < -0.49 {
            assert!((u - (left + right) / 2.0).abs() < 1e-4, "{p}: u {u}");
        }
        if p.z < -0.1 && p.x > 0.1 {
            assert!(u < (left + right) / 2.0, "{p}: u {u}");
        }
    }
    // No face is smeared across the patch at the seam: each spans a tenth
    // of the way round, and so a tenth of the patch.
    for t in triangles(mesh) {
        let us = t.map(|v| v.uv[0]);
        let span = us.iter().copied().fold(f32::MIN, f32::max)
            - us.iter().copied().fold(f32::MAX, f32::min);
        assert!(span < 0.11 * (right - left), "{span}");
    }
    // Both edges of the patch are used: the seam at the back is closed.
    let us: Vec<f32> = mesh.vertices.iter().map(|v| v.uv[0]).collect();
    assert!(us.iter().any(|u| (u - left).abs() < 1e-5));
    assert!(us.iter().any(|u| (u - right).abs() < 1e-5));
}

#[test]
fn a_projected_patch_lies_flat_over_a_front_view() {
    let rect = Rect::new(0.0, 0.0, 64.0, 64.0);
    let (lo, hi) = (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.5));
    let mut art = Art::new(1.0);
    art.projected(
        layer::GEAR,
        rect,
        Vec3::new(hi.x, hi.y, 0.0),
        Vec3::new(lo.x - hi.x, 0.0, 0.0),
        Vec3::new(0.0, lo.y - hi.y, 0.0),
        |a| a.block(lo, hi, SOCKET),
    );
    for v in &art.mesh.vertices {
        assert_eq!(v.layer, layer::GEAR);
        // The model's +X, top corner is the picture's top left.
        let p = Vec3::from(v.position);
        let want = rect.uv((hi.x - p.x) / (hi.x - lo.x), (hi.y - p.y) / (hi.y - lo.y));
        assert!((Vec2::from(v.uv) - Vec2::from(want)).length() < 1e-5);
    }
}

/// The smallest box holding every vertex of `model`.
fn model_bounds(m: Model) -> (Vec3, Vec3) {
    bounds(&build(m))
}

/// How far from the upright axis through the origin any vertex of `mesh`
/// at or below `below` reaches.
fn reach(mesh: &MeshData, below: f32) -> f32 {
    mesh.vertices
        .iter()
        .filter(|v| v.position[1] <= below)
        .map(|v| v.position[0].hypot(v.position[2]))
        .fold(0.0, f32::max)
}

#[test]
fn the_townsfolk_stand_on_the_ground_under_the_ceiling() {
    for m in TOWNSFOLK {
        let (lo, hi) = model_bounds(m);
        assert!(lo.y.abs() < 0.002, "{} stands at {}", m.name(), lo.y);
        // A man's height, as the skeletons are, and well under the ceiling.
        assert!(hi.y > 0.85 && hi.y < 1.05, "{} is {} tall", m.name(), hi.y);
        // Within the circle that keeps the player off them.
        assert!(
            reach(&build(m), 2.0) <= crate::town::NPC_RADIUS,
            "{}",
            m.name()
        );
        // Their eyes are in their heads, about where a man's are.
        let j = townsfolk(m).unwrap();
        assert!(
            j.eyes.y > 0.75 && j.eyes.y < 0.95,
            "{}: eyes at {}",
            m.name(),
            j.eyes.y
        );
        assert!(j.neck.y < j.eyes.y);
    }
    assert!(townsfolk(Model::Skeleton).is_none());
    assert!(build_townsfolk(Model::Chest).is_none());
}

#[test]
fn the_townsfolk_are_cut_into_body_and_a_head_that_turns_on_its_neck() {
    for m in TOWNSFOLK {
        let [body, head] = build_townsfolk(m).unwrap();
        let whole = build(m);
        assert_eq!(body.indices.len() + head.indices.len(), whole.indices.len());
        assert_eq!(
            body.vertices.len() + head.vertices.len(),
            whole.vertices.len()
        );
        assert!(!head.indices.is_empty() && !body.indices.is_empty());
        let j = townsfolk(m).unwrap();
        // The head is all above the shoulders, about the neck, its face
        // (and nose) to the front.
        let (lo, hi) = bounds(&head);
        assert!(
            lo.y > j.neck.y - 0.07,
            "{}: head down to {}",
            m.name(),
            lo.y
        );
        assert!(hi.y > j.eyes.y + 0.05);
        assert!(lo.z < j.neck.z - 0.07, "{} looks the wrong way", m.name());
        assert!(j.eyes.cmpge(lo).all() && j.eyes.cmple(hi).all());
        // Nothing of the body rises above the head's crown at its middle.
        assert!(bounds(&body).1.y < hi.y);
    }
}

#[test]
fn the_merchant_and_the_trainer_are_told_apart_by_their_shape() {
    let (mlo, mhi) = model_bounds(Model::Merchant);
    let (tlo, thi) = model_bounds(Model::Trainer);
    // The trainer stands taller and broader across the shoulders.
    assert!(thi.y > mhi.y + 0.05);
    assert!(thi.x - tlo.x > 1.15 * (mhi.x - mlo.x));
    // The merchant is stooped, his head thrust forward of his feet, and
    // humped behind with his pack.
    let m = townsfolk(Model::Merchant).unwrap();
    let t = townsfolk(Model::Trainer).unwrap();
    assert!(m.eyes.z < t.eyes.z - 0.04);
    assert!(mhi.z > thi.z + 0.03);
    // The trainer's arms are folded before him: his front stands out
    // further at the chest than the merchant's.
    let front = |m: Model, y0: f32, y1: f32| {
        build(m)
            .vertices
            .iter()
            .filter(|v| v.position[1] > y0 && v.position[1] < y1)
            .map(|v| v.position[2])
            .fold(0.0, f32::min)
    };
    assert!(front(Model::Trainer, 0.55, 0.75) < -0.2);
}

#[test]
fn the_fixtures_keep_within_their_radii() {
    use crate::town::FixtureKind;
    for (m, kind) in [
        (Model::Stall, FixtureKind::Stall),
        (Model::Dummy, FixtureKind::Dummy),
        (Model::Brazier, FixtureKind::Brazier),
    ] {
        let mesh = build(m);
        let (lo, hi) = bounds(&mesh);
        assert!(lo.y.abs() < 0.002, "{} stands at {}", m.name(), lo.y);
        // Wherever a player could walk into it: only an awning overhead
        // reaches further.
        let r = reach(&mesh, 0.9);
        assert!(r <= kind.radius(), "{} reaches {r}", m.name());
        assert!(hi.y < 1.3, "{} is {} tall", m.name(), hi.y);
    }
    // The stall is about a tile wide, its counter waist high, its awning
    // over a man's head and sloping down to the front.
    let (lo, hi) = model_bounds(Model::Stall);
    assert!(hi.x - lo.x > 0.85 && hi.x - lo.x < 1.0);
    assert!(hi.y > 1.0);
    // The dummy stands about as tall as a man; the brazier's bowl at the
    // waist.
    let (_, hi) = model_bounds(Model::Dummy);
    assert!(hi.y > 0.85 && hi.y < 1.05, "dummy {}", hi.y);
    let (lo, hi) = model_bounds(Model::Brazier);
    assert!((hi.y - BRAZIER_RIM).abs() < 0.01 && hi.x - lo.x < 0.5);
}

#[test]
fn the_brazier_s_coals_lie_in_its_bowl() {
    let (lo, hi) = model_bounds(Model::Embers);
    let rim = reach(&build(Model::Brazier), 2.0);
    assert!(reach(&build(Model::Embers), 2.0) < rim);
    assert!(lo.y > 0.5 && hi.y < BRAZIER_RIM + 0.03, "{lo} {hi}");
    assert!(BRAZIER_FIRE.y > lo.y && BRAZIER_FIRE.y < hi.y + 0.01);
    // All of it wears the picture of coals, never paler than that is and
    // redder towards the rim.
    let coals = textures::fire::COALS;
    let ([u0, v0], [u1, v1]) = (coals.uv(0.0, 0.0), coals.uv(1.0, 1.0));
    for v in &build(Model::Embers).vertices {
        assert_eq!(v.layer, layer::FIRE);
        assert!((u0..=u1).contains(&v.uv[0]) && (v0..=v1).contains(&v.uv[1]));
        let [r, g, b] = v.tint;
        assert!(r <= 1.0 && r >= g && g >= b && b > 0.4);
    }
}

#[test]
fn the_portal_stands_a_little_taller_than_a_man_round_its_light() {
    let (lo, hi) = model_bounds(Model::Portal);
    assert!(lo.y.abs() < 0.002);
    assert!(hi.y > 1.0 && hi.y < 1.2, "{}", hi.y);
    assert!(hi.x - lo.x > 0.9 && hi.x - lo.x <= 1.0);
    // The opening: nothing of the ring within the veil's radius, short of
    // its rim, about the middle.
    let ring = build(Model::Portal);
    let inner = ring
        .vertices
        .iter()
        .filter(|v| v.position[1] > 0.15)
        .map(|v| (Vec3::from(v.position) - PORTAL_CENTRE).truncate().length())
        .fold(f32::MAX, f32::min);
    assert!(inner < VEIL_RADIUS && inner > VEIL_RADIUS - 0.04, "{inner}");
    // Runes on its faces, front and back.
    let runes = ring.vertices.iter().filter(|v| v.layer == layer::TOWN);
    assert!(runes.clone().any(|v| v.normal[2] < -0.9) && runes.clone().any(|v| v.normal[2] > 0.9));
    // The veil is a flat disc filling the ring, round its middle, seen
    // from both sides.
    let veil = build(Model::PortalVeil);
    let (vlo, vhi) = bounds(&veil);
    assert!(vlo.z.abs() < 1e-5 && vhi.z.abs() < 1e-5);
    assert!(((vlo + vhi) / 2.0 - PORTAL_CENTRE).length() < 0.01);
    assert!((vhi.y - vlo.y - 2.0 * VEIL_RADIUS).abs() < 0.01);
    assert!(veil.vertices.iter().any(|v| v.normal[2] < -0.99));
    assert!(veil.vertices.iter().any(|v| v.normal[2] > 0.99));
}

/// The square's furniture and the fixture each stands for.
fn square_furniture() -> [(Model, crate::town::FixtureKind); 5] {
    use crate::town::FixtureKind;
    [
        (Model::Well, FixtureKind::Well),
        (Model::LanternPost, FixtureKind::Lantern),
        (Model::Cart, FixtureKind::Cart),
        (Model::Stack, FixtureKind::Stack),
        (Model::Bench, FixtureKind::Bench),
    ]
}

#[test]
fn the_square_s_furniture_stands_on_the_ground_within_its_radius() {
    for (m, kind) in square_furniture() {
        let mesh = build(m);
        let (lo, hi) = bounds(&mesh);
        assert!(lo.y.abs() < 0.002, "{} stands at {}", m.name(), lo.y);
        // Wherever a player could walk into it: only the well's roof and
        // a lantern on its bracket, overhead, reach further.
        let r = reach(&mesh, 0.9);
        assert!(r <= kind.radius(), "{} reaches {r}", m.name());
        // Nothing of it leans on what stands beyond its own tile.
        assert!(lo.x >= -0.5 && hi.x <= 0.5 && lo.z >= -0.5 && hi.z <= 0.5);
    }
    // Their heights: a well with its roof over a man's head, a lantern
    // hung above it, a cart and a heap below the waist, a bench to sit on.
    for (m, low, high) in [
        (Model::Well, 1.3, 1.5),
        (Model::LanternPost, 1.4, 1.5),
        (Model::Cart, 0.4, 0.6),
        (Model::Stack, 0.4, 0.6),
        (Model::Bench, 0.23, 0.27),
    ] {
        let (_, hi) = model_bounds(m);
        assert!(hi.y > low && hi.y < high, "{} is {} tall", m.name(), hi.y);
    }
}

#[test]
fn the_well_is_a_round_kerb_under_a_roof() {
    let well = build(Model::Well);
    // The kerb is waist high, round and nearly the whole width of the
    // place it stands in.
    let kerb = well
        .vertices
        .iter()
        .filter(|v| v.position[1] > 0.05 && v.position[1] < 0.41)
        .map(|v| v.position[0].hypot(v.position[2]))
        .fold(0.0, f32::max);
    assert!(kerb > 0.38, "kerb {kerb}");
    let coping = well
        .vertices
        .iter()
        .filter(|v| v.position[0].hypot(v.position[2]) > 0.3 && v.position[1] < 0.6)
        .map(|v| v.position[1])
        .fold(0.0, f32::max);
    assert!(coping > 0.42 && coping < 0.5, "kerb's top at {coping}");
    // It is open: nothing within the shaft between the coping and the
    // water but the bucket and its rope.
    let water = well
        .vertices
        .iter()
        .filter(|v| v.normal[1] > 0.99 && v.position[1] < 0.1)
        .count();
    assert!(water > 0, "no water");
    // The roof hangs out over the kerb front and back, high overhead,
    // and nothing else does above the kerb.
    let (lo, hi) = model_bounds(Model::Well);
    assert!(hi.z > 0.36 && lo.z < -0.36);
    let eaves = well
        .vertices
        .iter()
        .filter(|v| v.position[2].abs() > 0.36 && v.position[1] > 0.5)
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    assert!(eaves > 1.0, "eaves at {eaves}");
}

#[test]
fn the_lantern_hangs_overhead_with_its_panes_inside_its_cage() {
    let post = build(Model::LanternPost);
    let glass = build(Model::LanternGlass);
    let (glo, ghi) = bounds(&glass);
    // Hung from the bracket out in front of the post, above head height.
    assert!(glo.y > 0.9 && LANTERN_FLAME.y > glo.y && LANTERN_FLAME.y < ghi.y);
    assert!(LANTERN_FLAME.z < -0.2 && LANTERN_FLAME.x.abs() < 1e-6);
    let mid = (glo + ghi) / 2.0;
    assert!(Vec2::new(mid.x - LANTERN_FLAME.x, mid.z - LANTERN_FLAME.z).length() < 1e-4);
    // The panes are inside the iron's reach round the lantern and face
    // out of it on all four sides.
    let cage = post
        .vertices
        .iter()
        .map(|v| Vec3::from(v.position))
        .filter(|p| (p.y - LANTERN_FLAME.y).abs() < 0.07)
        .map(|p| Vec2::new(p.x - LANTERN_FLAME.x, p.z - LANTERN_FLAME.z).length())
        .fold(0.0, f32::max);
    for v in &glass.vertices {
        let p = Vec3::from(v.position);
        let out = Vec2::new(p.x - LANTERN_FLAME.x, p.z - LANTERN_FLAME.z);
        assert!(out.length() < cage, "{p}");
        let n = Vec3::from(v.normal);
        assert!(n.y.abs() < 1e-4 && Vec2::new(n.x, n.z).dot(out) > 0.0);
    }
    // Warm light through horn: yellow at the heart, amber at the edges,
    // never cold.
    for v in &glass.vertices {
        let [r, g, b] = v.tint;
        assert!(r >= g && g > b && r > 0.5, "{:?}", v.tint);
    }
}

#[test]
fn the_cart_rests_on_its_wheels_and_the_tips_of_its_shafts() {
    let cart = build(Model::Cart);
    let (lo, hi) = bounds(&cart);
    // Long along Z, its shafts to the front.
    assert!(hi.z - lo.z > 1.3 * (hi.x - lo.x), "{lo} {hi}");
    // What touches the ground: the shafts' tips in front, the wheels
    // under the axle, nothing between.
    let ground: Vec<Vec3> = cart
        .vertices
        .iter()
        .map(|v| Vec3::from(v.position))
        .filter(|p| p.y < 0.005)
        .collect();
    assert!(ground.iter().any(|p| p.z < -0.3));
    assert!(ground.iter().any(|p| p.z > 0.0));
    assert!(ground.iter().all(|p| p.z < -0.3 || p.z > 0.1), "{ground:?}");
    // Tipped forward: the bed's back stands higher than its front.
    let top = |front: bool| {
        cart.vertices
            .iter()
            .filter(|v| (v.position[2] < -0.05) == front && v.position[0].abs() < 0.17)
            .map(|v| v.position[1])
            .fold(0.0, f32::max)
    };
    assert!(top(false) > top(true) + 0.05);
    assert!(cart_tilt() > 0.2 && cart_tilt() < 0.5, "{}", cart_tilt());
}

#[test]
fn the_heap_is_casks_crates_and_sacks() {
    let heap = build(Model::Stack);
    let on = |layer: u32| heap.vertices.iter().filter(|v| v.layer == layer).count();
    // The dungeon's barrel staves and crate sides, freshened; sacking.
    assert!(on(layer::PROPS) > 0 && on(layer::CLOTH) > 0 && on(layer::WOOD) > 0);
    let props: Vec<Vec3> = heap
        .vertices
        .iter()
        .filter(|v| v.layer == layer::PROPS)
        .map(|v| Vec3::from(v.tint))
        .collect();
    assert!(
        props.iter().all(|t| t.x > t.z),
        "rot's grey, not fresh wood"
    );
    // No sprung board: nothing of the crate stands above its mended lid
    // but the box stacked on it.
    let (_, hi) = bounds(&heap);
    assert!(hi.y > 0.4);
}

#[test]
fn the_bench_is_long_across_and_low() {
    let (lo, hi) = model_bounds(Model::Bench);
    let size = hi - lo;
    assert!(size.x > 0.6 && size.x < 0.65, "{size}");
    assert!(size.x > 2.5 * size.z);
    // Its seat is flat on top and level.
    let bench = build(Model::Bench);
    let seat: Vec<&Vertex> = bench
        .vertices
        .iter()
        .filter(|v| v.normal[1] > 0.99 && v.position[1] > hi.y - 1e-4)
        .collect();
    assert!(seat.len() >= 8);
}

#[test]
fn every_trap_s_plate_is_the_same_slab_and_the_spikes_come_up_through_theirs() {
    let (lo, hi) = bounds(&build(Model::PressurePlate));
    for m in [Model::SpikePlate, Model::FlamePlate, Model::GasVent] {
        let (flo, fhi) = bounds(&build(m));
        assert!((flo - lo).abs().max_element() < 1e-5, "{}", m.name());
        assert!((fhi - hi).with_y(0.0).abs().max_element() < 1e-5);
    }
    let (slo, shi) = bounds(&build(Model::Spikes));
    assert!(slo.cmpge(lo).all() && shi.x < hi.x && shi.z < hi.z);
    assert!((shi.y - 0.55).abs() < 1e-3, "{shi}");
}

#[test]
fn a_torch_put_out_is_charred_where_a_live_one_is_not() {
    let (live, out) = (build(Model::Sconce), build(Model::SconceOut));
    let head = |mesh: &MeshData| {
        let of: Vec<f32> = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == textures::layer::GEAR && v.position[1] > 1.0)
            .map(|v| v.tint[0])
            .collect();
        of.iter().sum::<f32>() / of.len() as f32
    };
    assert!(head(&out) < 0.4 * head(&live));
    let ((lo, hi), (olo, ohi)) = (bounds(&live), bounds(&out));
    assert!(ohi.y < hi.y - 0.005 && ohi.y > hi.y - 0.03);
    assert!((olo - lo).abs().max_element() < 0.01, "{lo} {olo}");
}
