fn main() {
    let mut greeting = String::from("Hello");
    add_world(&mut greeting);
    println!("{greeting}");
}

fn add_world(text: &mut String) {
    text.push_str(", world!");
}
