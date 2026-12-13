fn bonus(level: i32) -> Option<i32> {
    match level {
        3 => Some(50),
        5 => Some(100),
        _ => None,
    }
}

fn show_bonus(level: i32) {
    match bonus(level) {
        Some(points) => println!("Level {level}: {points} bonus points"),
        None => println!("Level {level}: no bonus"),
    }
}

fn main() {
    show_bonus(3);
    show_bonus(4);

    let points: i32 = bonus(5);
    println!("Points: {points}");
}
