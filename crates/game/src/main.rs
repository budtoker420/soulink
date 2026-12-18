fn main() {
    let floor = dungeon::generate(1, &dungeon::GenParams::default());
    println!("generated a {}x{} floor", floor.width, floor.height);
}
