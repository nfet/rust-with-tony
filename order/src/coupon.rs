pub fn apply(total: i32, code: &str) -> i32 {
    match code {
        "SAVE1" => total - 1,
        "SAVE5" => total - 5,
        "HALF" => total / 2,
        "FREE" => 0,
        _ => total,
    }
}
