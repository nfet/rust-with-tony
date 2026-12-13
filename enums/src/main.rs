enum Pickup {
    Heart,
    Key,
    Coin(i32),
}

fn describe(pickup: Pickup) {
    match pickup {
        Pickup::Heart => println!("You gain a life!"),
        Pickup::Key => println!("A door opens."),
        Pickup::Coin(amount) => println!("You found {amount} coins!"),
    }
}

fn main() {
    describe(Pickup::Heart);
    describe(Pickup::Key);
    describe(Pickup::Coin(5));
}
