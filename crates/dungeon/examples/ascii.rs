//! Prints a generated floor as text, with spawns drawn over it: `e` enemy,
//! `E` elite, `c` chest, `b` sub-boss, `B` boss.
//!
//! `cargo run -p dungeon --example ascii -- [seed] [width] [height] [depth] [--plain]`
//!
//! `--plain` leaves the spawns out.

use dungeon::SpawnKind;

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let plain = raw.iter().any(|a| a == "--plain");
    let args: Vec<u64> = raw.iter().filter_map(|a| a.parse().ok()).collect();
    let arg = |i: usize, default: u64| args.get(i).copied().unwrap_or(default);
    let seed = arg(0, 1);
    let params = dungeon::GenParams {
        width: arg(1, 64) as u32,
        height: arg(2, 64) as u32,
        depth: arg(3, 1) as u32,
    };
    let floor = dungeon::generate(seed, &params);
    if plain {
        print!("{}", floor.to_ascii());
    } else {
        print!("{}", floor.to_ascii_with_spawns());
    }
    let secret = floor.rooms.iter().filter(|r| r.secret).count();
    println!(
        "seed {seed}, {}x{}, depth {} (layer {}, floor {} of {}): {:?} floor, {} rooms ({secret} secret), entrance {:?}, stairs {:?}",
        floor.width,
        floor.height,
        floor.depth,
        dungeon::layer_number(floor.depth),
        dungeon::layer_position(floor.depth),
        dungeon::LAYER_LENGTH,
        floor.kind,
        floor.rooms.len(),
        floor.entrance,
        floor.stairs
    );
    let count = |k: SpawnKind| floor.spawns_of(k).count();
    println!(
        "spawns: {} enemies, {} chests, {} sub-boss, {} boss; boss room {:?}, sub-boss room {:?}",
        count(SpawnKind::Enemy),
        count(SpawnKind::Chest),
        count(SpawnKind::SubBoss),
        count(SpawnKind::Boss),
        floor.boss_room.map(|i| floor.rooms[i]),
        floor.sub_boss_room.map(|i| floor.rooms[i]),
    );
}
