use trip::drive;
use trip::fuel;

fn main() {
    let time = drive::hours(300);
    println!("Drive: {time} hours");

    let fuel = fuel::cost(300);
    println!("Fuel: {fuel} dollars");
}
