pub fn cost(speed: &str) -> i32 {
    match speed {
        "pickup" => 0,
        "boat" => 2,
        "slow" => 3,
        "fast" => 12,
        "overnight" => 25,
        _ => 5,
    }
}
