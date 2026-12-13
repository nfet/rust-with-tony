fn main() {
    let mut name = String::from("Ferris");
    name.push_str(" the Crab");

    greet("world");
    greet(&name);
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}
