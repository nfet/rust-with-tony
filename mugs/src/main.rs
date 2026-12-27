use std::env;

fn main() {
    let words: Vec<String> = env::args().collect();
    let quantity: i32 = match words[1].parse() {
        Ok(number) => number,
        Err(_) => {
            eprintln!("How many mugs? Type a number, like 3.");
            std::process::exit(1);
        }
    };
    println!("You owe ${}", mugs::amount_due(quantity));
}
