fn double_points(score: i32) -> i32 {
    score * 2
}

fn main() {
    let score = double_points(4);
    println!("Score: {score}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubles_the_score() {
        assert_eq!(double_points(4), 8);
    }
}
