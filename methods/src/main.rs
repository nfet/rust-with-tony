struct Player {
    name: String,
    lives: i32,
}

impl Player {
    fn new(name: &str) -> Player {
        Player {
            name: String::from(name),
            lives: 3,
        }
    }

    fn describe(&self) {
        println!("{} has {} lives", self.name, self.lives);
    }

    fn lose_life(&mut self) {
        self.lives -= 1;
    }
}

fn main() {
    let mut player = Player::new("Ferris");
    player.describe();

    player.lose_life();
    player.describe();
}
