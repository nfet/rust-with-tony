fn add_bonus(score: i32) -> i32 {
    score + 10
}

fn main() {
    let score = add_bonus(5);
    println!("Score: {score}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start_score() -> i32 {
        5
    }

    #[test]
    fn bonus_adds_ten() {
        assert_eq!(add_bonus(start_score()), 15);
    }
}
