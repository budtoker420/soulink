//! Prints a generated floor as text.
//!
//! `cargo run -p dungeon --example ascii -- [seed] [width] [height] [depth]`

fn main() {
    let args: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let arg = |i: usize, default: u64| args.get(i).copied().unwrap_or(default);
    let seed = arg(0, 1);
    let params = dungeon::GenParams {
        width: arg(1, 64) as u32,
        height: arg(2, 64) as u32,
        depth: arg(3, 1) as u32,
    };
    let floor = dungeon::generate(seed, &params);
    print!("{}", floor.to_ascii());
    let secret = floor.rooms.iter().filter(|r| r.secret).count();
    println!(
        "seed {seed}, {}x{}, depth {}: {} rooms ({secret} secret), entrance {:?}, stairs {:?}",
        floor.width,
        floor.height,
        params.depth,
        floor.rooms.len(),
        floor.entrance,
        floor.stairs
    );
}
