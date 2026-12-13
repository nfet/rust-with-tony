fn main() {
    for _ in 1..=3 {
        let roll = rand::random_range(1..=6);
        println!("You rolled a {roll}");
    }
}
