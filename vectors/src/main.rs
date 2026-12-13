fn main() {
    let mut scores = vec![10, 20, 30];
    scores.push(40);

    println!("First: {}", scores[0]);
    println!("Count: {}", scores.len());

    for score in &scores {
        println!("Score: {score}");
    }

    match scores.get(10) {
        Some(score) => println!("At 10: {score}"),
        None => println!("Nothing at 10"),
    }
}
