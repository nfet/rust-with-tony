fn price(item: &str) -> Option<i32> {
    match item {
        "apple" => Some(2),
        "bread" => Some(3),
        _ => None,
    }
}

fn main() {
    match price("apple") {
        Some(cost) => println!("apple costs {cost}"),
        None => println!("apple isn't sold here"),
    }

    match price("pizza") {
        Some(cost) => println!("pizza costs {cost}"),
        None => println!("pizza isn't sold here"),
    }
}
