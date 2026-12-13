fn main() {
    let flip = rand::random_range(1..=2);

    match flip {
        1 => println!("Heads"),
        _ => println!("Tails"),
    }
}
