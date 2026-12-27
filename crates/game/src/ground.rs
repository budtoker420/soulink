//! Things lying on the floor: what enemies drop, what spills out of chests
//! and what the player throws out of their pack, waiting to be picked up.
//! Pure logic, no graphics.

use engine::glam::Vec2;

use crate::{
    collision,
    grid::TileGrid,
    interact,
    items::{BELT_SIZE, Inventory, Item, Place},
};

/// How far an item lying on the floor keeps from any wall, in tiles: as far
/// as it reaches across the floor when drawn, so it never shows through one.
pub const CLEARANCE: f32 = 0.35;
/// How far apart items are laid when several land together, so each can be
/// seen and taken on its own.
pub const SPACING: f32 = 0.45;
/// How far the player can reach for an item on the floor, from the centre of
/// their body.
pub const PICKUP_REACH: f32 = interact::REACH;
/// Rings of places tried around where items fall before giving up on
/// spacing them out.
const RINGS: u32 = 8;

/// One item lying on the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundItem {
    pub item: Item,
    /// Where it lies, in tile units on the ground plane.
    pub pos: Vec2,
}

/// Everything lying on one floor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ground {
    items: Vec<GroundItem>,
}

impl Ground {
    pub fn new() -> Self {
        Self::default()
    }

    /// Everything on the floor, oldest first.
    pub fn items(&self) -> &[GroundItem] {
        &self.items
    }

    /// Sweeps the floor clean, for a new floor or a new run.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Lays `items` on the floor around `origin`, spread out and clear of
    /// walls and of the `solids` (the chests and whatever else stands
    /// there, each a centre and a radius), favouring the side `toward`
    /// points to. Returns where each landed.
    pub fn scatter(
        &mut self,
        grid: &impl TileGrid,
        solids: &[(Vec2, f32)],
        origin: Vec2,
        toward: Vec2,
        items: Vec<Item>,
    ) -> Vec<Vec2> {
        let taken: Vec<Vec2> = self.items.iter().map(|g| g.pos).collect();
        let spots = spots(grid, solids, &taken, origin, toward, items.len());
        for (item, &pos) in items.into_iter().zip(&spots) {
            self.items.push(GroundItem { item, pos });
        }
        spots
    }

    /// Puts one item back where it was, e.g. when there was no room for it.
    pub fn put(&mut self, ground_item: GroundItem) {
        self.items.push(ground_item);
    }

    /// The item the player at `pos`, looking along `forward`, would pick up:
    /// in reach, roughly in front, in plain sight. Returns its index.
    pub fn in_reach(&self, grid: &impl TileGrid, pos: Vec2, forward: Vec2) -> Option<usize> {
        interact::reaching_for(
            grid,
            pos,
            forward,
            PICKUP_REACH,
            self.items.iter().map(|g| (g.pos, 0.0)),
        )
    }

    /// The item at `index`, if there is one.
    pub fn get(&self, index: usize) -> Option<&GroundItem> {
        self.items.get(index)
    }

    /// Lifts the item at `index` off the floor.
    pub fn take(&mut self, index: usize) -> Option<GroundItem> {
        (index < self.items.len()).then(|| self.items.remove(index))
    }
}

/// Puts a picked-up `item` where it belongs: a consumable in the first free
/// belt cell, else the first free pack cell; anything else in the pack.
/// Gives it back if there is no room. Returns where it went.
pub fn stow(inv: &mut Inventory, item: Item) -> Result<Place, Item> {
    let free_belt = (0..BELT_SIZE)
        .map(Place::Belt)
        .find(|&p| inv.get(p).is_none());
    let Some(cell) = free_belt.filter(|_| item.is_consumable()) else {
        return inv.add(item);
    };
    // Items only come in through the pack, so a full pack lends its first
    // cell for a moment while the consumable passes through to the belt.
    let parked = if inv.free_backpack_cells() == 0 {
        inv.take(Place::Backpack(0)).ok()
    } else {
        None
    };
    let outcome = match inv.add(item) {
        Ok(at) if inv.move_item(at, cell).is_ok() => Ok(cell),
        // It would not go on the belt after all: keep it in the pack if the
        // pack had room of its own, else hand it back.
        Ok(at) if parked.is_none() => Ok(at),
        Ok(at) => inv.take(at).map_or(Ok(at), Err),
        Err(item) => Err(item),
    };
    if let Some(parked) = parked {
        // Its cell is free again whichever way that went.
        let restored = inv.add(parked);
        debug_assert!(restored.is_ok(), "lost a pack item while stowing");
    }
    outcome
}

/// Whether an item may lie at `p`: on open ground clear of walls and of
/// the `solids`, and in plain sight of `origin`, so nothing lands on the far side
/// of a wall from where it fell.
fn open_spot(grid: &impl TileGrid, solids: &[(Vec2, f32)], origin: Vec2, p: Vec2) -> bool {
    let tile = (p.x.floor() as i32, p.y.floor() as i32);
    !grid.blocks(tile.0, tile.1)
        && !collision::overlaps_wall(grid, p, CLEARANCE)
        && solids.iter().all(|&(c, r)| c.distance(p) >= r + CLEARANCE)
        && (origin.distance(p) < 1e-5
            || interact::facing_tile(grid, origin, p - origin, origin.distance(p)).is_none())
}

/// Up to `count` places to lay items around `origin`: the nearest open ones,
/// at least [`SPACING`] from each other and from everything already `taken`,
/// favouring the side `toward` points to. Always `count` places: when the
/// floor around is too crowded to space them all, some share a place.
pub fn spots(
    grid: &impl TileGrid,
    solids: &[(Vec2, f32)],
    taken: &[Vec2],
    origin: Vec2,
    toward: Vec2,
    count: usize,
) -> Vec<Vec2> {
    if count == 0 {
        return Vec::new();
    }
    // Start from open ground, even if what fell was pressed against a wall.
    let origin = if origin.is_finite() {
        collision::resolve(grid, origin, CLEARANCE)
    } else {
        Vec2::ZERO
    };
    let base = toward.try_normalize().map_or(0.0, |d| d.y.atan2(d.x));
    let mut chosen: Vec<Vec2> = Vec::with_capacity(count);
    let mut fallback: Option<Vec2> = None;
    let mut consider = |p: Vec2, chosen: &mut Vec<Vec2>| {
        if !open_spot(grid, solids, origin, p) {
            return;
        }
        fallback.get_or_insert(p);
        let spaced = chosen
            .iter()
            .chain(taken)
            .all(|&q| q.distance(p) >= SPACING * 0.99);
        if spaced {
            chosen.push(p);
        }
    };
    consider(origin, &mut chosen);
    'rings: for ring in 1..=RINGS {
        let r = SPACING * ring as f32;
        let n = 6 * ring;
        let step = std::f32::consts::TAU / n as f32;
        // Straight towards `toward` first, then alternately either side.
        for k in 0..n {
            let m = k.div_ceil(2) as f32;
            let side = if k % 2 == 1 { 1.0 } else { -1.0 };
            let angle = base + side * m * step;
            if chosen.len() >= count {
                break 'rings;
            }
            consider(
                origin + Vec2::new(angle.cos(), angle.sin()) * r,
                &mut chosen,
            );
        }
    }
    // Too crowded to space them all: double up on the places found.
    let fill = fallback.unwrap_or(origin);
    let mut i = 0;
    while chosen.len() < count {
        let p = if i < chosen.len() { chosen[i] } else { fill };
        chosen.push(p);
        i += 1;
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        grid::AsciiGrid,
        items::{Attributes, Consumable, ItemId, ItemKind, Rarity},
    };

    /// A plain item for placing tests.
    fn trinket(id: u32) -> Item {
        Item {
            id: ItemId(id),
            name: format!("Trinket {id}"),
            rarity: Rarity::Common,
            kind: ItemKind::Trinket,
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    fn potion(id: u32) -> Item {
        Item {
            kind: ItemKind::Consumable(Consumable::HealthPotion(40)),
            name: "Health Potion".to_string(),
            ..trinket(id)
        }
    }

    fn room() -> AsciiGrid {
        AsciiGrid::new(&[
            "##########",
            "#........#",
            "#........#",
            "#........#",
            "#........#",
            "##########",
        ])
    }

    fn assert_on_open_ground(grid: &impl TileGrid, solids: &[(Vec2, f32)], spots: &[Vec2]) {
        for &p in spots {
            assert!(
                !grid.blocks(p.x.floor() as i32, p.y.floor() as i32),
                "{p} is in a wall"
            );
            assert!(
                !collision::overlaps_wall(grid, p, CLEARANCE),
                "{p} is against a wall"
            );
            for &(c, r) in solids {
                assert!(c.distance(p) >= r + CLEARANCE, "{p} is in the chest at {c}");
            }
        }
    }

    #[test]
    fn one_item_lands_where_it_fell() {
        let g = room();
        let at = Vec2::new(4.5, 2.5);
        assert_eq!(spots(&g, &[], &[], at, Vec2::X, 1), vec![at]);
        assert!(spots(&g, &[], &[], at, Vec2::X, 0).is_empty());
    }

    #[test]
    fn several_items_spread_out_on_open_ground() {
        let g = room();
        for count in 1..=crate::loot::MAX_DROP {
            for at in [
                Vec2::new(4.5, 2.5),
                Vec2::new(1.2, 1.2),
                Vec2::new(8.7, 4.6),
            ] {
                let s = spots(&g, &[], &[], at, Vec2::Y, count);
                assert_eq!(s.len(), count);
                assert_on_open_ground(&g, &[], &s);
                for (i, a) in s.iter().enumerate() {
                    for b in &s[i + 1..] {
                        assert!(a.distance(*b) >= SPACING * 0.98, "{a} and {b} crowd");
                    }
                    assert!(a.distance(at) < 2.0, "{a} is far from {at}");
                }
            }
        }
    }

    #[test]
    fn items_keep_clear_of_chests_and_of_what_already_lies_there() {
        let g = room();
        let chest = Vec2::new(4.5, 2.5);
        let solids = [(chest, crate::combat::CHEST_RADIUS)];
        let s = spots(&g, &solids, &[], chest, Vec2::Y, 4);
        assert_on_open_ground(&g, &solids, &s);
        // They favour the side asked for.
        let mean = s.iter().sum::<Vec2>() / s.len() as f32;
        assert!(mean.y > chest.y, "spilled away from the player: {mean}");

        let lying = [Vec2::new(2.5, 2.5)];
        let s = spots(&g, &[], &lying, lying[0], Vec2::X, 3);
        for p in &s {
            assert!(p.distance(lying[0]) >= SPACING * 0.98);
        }
    }

    #[test]
    fn nothing_lands_through_a_wall() {
        // A thin wall splits the room; what falls beside it stays on its side.
        let g = AsciiGrid::new(&["#######", "#..#..#", "#..#..#", "#..#..#", "#######"]);
        let at = Vec2::new(2.6, 2.5);
        let s = spots(&g, &[], &[], at, Vec2::X, crate::loot::MAX_DROP);
        assert_on_open_ground(&g, &[], &s);
        assert!(s.iter().all(|p| p.x < 3.0), "{s:?}");
    }

    #[test]
    fn a_crowded_corner_still_takes_everything() {
        // One open tile: no room to space six items, but all six land on it.
        let g = AsciiGrid::new(&["###", "#.#", "###"]);
        let s = spots(&g, &[], &[], Vec2::new(1.5, 1.5), Vec2::X, 6);
        assert_eq!(s.len(), 6);
        assert_on_open_ground(&g, &[], &s);
        // And something pressed into a wall is laid clear of it.
        let s = spots(&g, &[], &[], Vec2::new(1.05, 1.5), Vec2::X, 1);
        assert_on_open_ground(&g, &[], &s);
    }

    #[test]
    fn stowing_fills_the_belt_with_consumables_and_the_pack_with_the_rest() {
        let mut inv = Inventory::new();
        assert_eq!(stow(&mut inv, potion(1)), Ok(Place::Belt(0)));
        assert_eq!(stow(&mut inv, trinket(2)), Ok(Place::Backpack(0)));
        assert_eq!(stow(&mut inv, potion(3)), Ok(Place::Belt(1)));
        // A gap on the belt is filled first.
        assert!(inv.take(Place::Belt(0)).is_ok());
        assert_eq!(stow(&mut inv, potion(4)), Ok(Place::Belt(0)));
        for id in 5..9 {
            assert!(matches!(stow(&mut inv, potion(id)), Ok(Place::Belt(_))));
        }
        // The belt is full: the next potion goes in the pack.
        assert_eq!(stow(&mut inv, potion(9)), Ok(Place::Backpack(1)));

        // A full pack refuses gear and leaves everything as it was...
        let mut id = 10;
        while inv.free_backpack_cells() > 0 {
            assert!(inv.add(trinket(id)).is_ok());
            id += 1;
        }
        let full = inv.clone();
        assert_eq!(stow(&mut inv, trinket(100)), Err(trinket(100)));
        assert_eq!(stow(&mut inv, potion(101)), Err(potion(101)));
        assert_eq!(inv, full);
        // ...but a potion still goes on a free belt cell.
        assert!(inv.take(Place::Belt(3)).is_ok());
        let without = inv.clone();
        assert_eq!(stow(&mut inv, potion(102)), Ok(Place::Belt(3)));
        assert_eq!(inv.get(Place::Belt(3)).map(|i| i.id), Some(ItemId(102)));
        for i in 0..crate::items::BACKPACK_SIZE {
            assert_eq!(inv.get(Place::Backpack(i)), without.get(Place::Backpack(i)));
        }
    }

    #[test]
    fn scatter_then_take_what_is_in_front() {
        let g = room();
        let mut ground = Ground::new();
        let at = Vec2::new(4.5, 2.5);
        let landed = ground.scatter(&g, &[], at, Vec2::X, vec![trinket(1), potion(2)]);
        assert_eq!(landed.len(), 2);
        assert_eq!(ground.items().len(), 2);
        assert_eq!(ground.items()[0].pos, at);

        // Standing back from them and facing them, the nearer one is taken.
        let player = at - Vec2::new(0.9, 0.0);
        let i = ground
            .in_reach(&g, player, Vec2::X)
            .expect("nothing in reach");
        assert_eq!(ground.get(i).unwrap().item.id, ItemId(1));
        // Facing away, nothing is.
        assert_eq!(ground.in_reach(&g, player, Vec2::NEG_X), None);
        // Too far, nothing is.
        assert_eq!(ground.in_reach(&g, at - Vec2::new(3.0, 0.0), Vec2::X), None);

        let taken = ground.take(i).unwrap();
        assert_eq!(taken.item.id, ItemId(1));
        assert_eq!(ground.items().len(), 1);
        assert!(ground.take(5).is_none());
        ground.put(taken);
        assert_eq!(ground.items().len(), 2);
        ground.clear();
        assert!(ground.items().is_empty());
    }
}
