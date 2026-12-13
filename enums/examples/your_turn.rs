enum Light {
    Red,
    Yellow,
    Green,
}

fn action(light: Light) {
    match light {
        Light::Red => println!("Stop"),
        Light::Yellow => println!("Slow down"),
        Light::Green => println!("Go"),
    }
}

fn main() {
    action(Light::Red);
    action(Light::Yellow);
    action(Light::Green);
}
