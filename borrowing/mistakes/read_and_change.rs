fn main() {
    let mut name = String::from("Ferris");
    let first = &name;

    add_title(&mut name);
    println!("First: {first}");
}

fn add_title(name: &mut String) {
    name.push_str(" the Crab");
}
