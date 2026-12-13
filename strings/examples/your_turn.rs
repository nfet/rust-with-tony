fn main() {
    let word = String::from("Rust");
    shout("hello");
    shout(&word);
}

fn shout(text: &str) {
    println!("{text}!");
}
