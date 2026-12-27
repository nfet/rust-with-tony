use std::env;

fn main() {
    // Nothing typed becomes an empty text, and that isn't a number
    let typed = env::args().nth(1).unwrap_or_default();
    let quantity: i32 = match typed.parse() {
        Ok(number) if number > 0 => number,
        _ => {
            eprintln!("How many mugs? Type a number, like 3.");
            std::process::exit(1);
        }
    };
    println!("You owe ${}", mugs::amount_due(quantity));
}
