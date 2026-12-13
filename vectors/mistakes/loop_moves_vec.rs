fn main() {
    let mut scores = vec![10, 20, 30];
    scores.push(40);

    for score in scores {
        println!("Score: {score}");
    }

    println!("Count: {}", scores.len());
}
