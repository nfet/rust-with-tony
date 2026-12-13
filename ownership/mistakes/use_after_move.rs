fn main() {
    let name = String::from("Ferris");
    greet(name);
    greet(name);
}

fn greet(name: String) {
    println!("Hello, {name}!");
}
