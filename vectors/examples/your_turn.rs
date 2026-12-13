fn main() {
    let mut names = vec!["Ana", "Ben"];
    names.push("Cy");

    for name in &names {
        println!("Hi, {name}!");
    }

    println!("{} names", names.len());
}
