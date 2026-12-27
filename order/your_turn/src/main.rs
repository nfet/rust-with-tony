use order::checkout;
use std::env;

fn main() {
    let words: Vec<String> = env::args().collect();
    let mugs: i32 = match words[1].parse() {
        Ok(number) => number,
        Err(_) => {
            eprintln!("How many mugs? Type a number, like 3.");
            std::process::exit(1);
        }
    };
    println!("You owe ${}", checkout::amount_due(mugs, &words[2], &words[3]));
}
