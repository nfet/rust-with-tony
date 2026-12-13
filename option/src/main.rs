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

    let points: i32 = bonus(5).unwrap_or(0);
    println!("Points: {points}");

    let none_points: i32 = bonus(4).unwrap_or(0);
    println!("Points: {none_points}");
}
