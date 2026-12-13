fn main() {
    let lives = 2;

    if lives > 0 {
        println!("Keep playing!");
    } else {
        println!("Game over.");
    }

    for level in 1..=3 {
        println!("Level {level}");
    }

    let mut countdown = 3;
    while countdown > 0 {
        println!("{countdown}...");
        countdown -= 1;
    }
    println!("Go!");

    let mut tries = 0;
    loop {
        tries += 1;
        if tries == 3 {
            break;
        }
    }
    println!("Tries: {tries}");
}
