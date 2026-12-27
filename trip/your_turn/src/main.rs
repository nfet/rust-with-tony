use trip::drive;
use trip::fuel;
use trip::snacks;

fn main() {
    let time = drive::hours(300);
    println!("Drive: {time} hours");

    let fuel = fuel::cost(300);
    println!("Fuel: {fuel} dollars");

    let chips = snacks::bags(300);
    println!("Chips: {chips} bags");
}
