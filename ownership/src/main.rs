fn main() {
    let lives = 3;
    let saved = lives;
    println!("Lives: {lives}, saved: {saved}");

    let name = String::from("Ferris");
    let pet = name;
    println!("Pet: {pet}");

    greet(pet);
}

fn greet(name: String) {
    println!("Hello, {name}!");
}
