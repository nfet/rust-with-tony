#[derive(Debug)]
struct Player {
    name: String,
    lives: i32,
}

fn main() {
    let mut player = Player {
        name: String::from("Ferris"),
        lives: 3,
    };

    println!("{} has {} lives", player.name, player.lives);

    player.lives -= 1;
    println!("{} has {} lives", player.name, player.lives);
    println!("{player:?}");
}
