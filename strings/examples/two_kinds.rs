fn main() {
    let greeting: &str = "Hello";
    let mut name: String = String::from("Ferris");
    name.push_str(" the Crab");

    println!("{greeting}, {name}!");

    let first: &str = &name[0..6];
    println!("First word: {first}");
}
