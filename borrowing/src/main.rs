fn main() {
    let mut name = String::from("Ferris");
    greet(&name);

    add_title(&mut name);
    greet(&name);
}

fn greet(name: &String) {
    println!("Hello, {name}!");
}

fn add_title(name: &mut String) {
    name.push_str(" the Crab");
}
