fn double_points(score: i32) -> i32 {
    score * 2
}

fn main() {
    let score = double_points(4);
    println!("Score: {score}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_score() -> i32 {
        "four"
    }

    #[test]
    fn doubles_the_score() {
        assert_eq!(double_points(sample_score()), 8);
    }

    #[test]
    fn zero_stays_zero() {
        assert_eq!(double_points(0), 0);
    }
}
