fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("can't divide by zero"));
    }
    Ok(a / b)
}

fn main() {
    match divide(10, 2) {
        Ok(answer) => println!("10 / 2 = {answer}"),
        Err(message) => println!("Error: {message}"),
    }

    match divide(10, 0) {
        Ok(answer) => println!("10 / 0 = {answer}"),
        Err(message) => println!("Error: {message}"),
    }
}
