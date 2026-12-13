fn withdraw(balance: i32, amount: i32) -> Result<i32, String> {
    if amount > balance {
        return Err(String::from("not enough money"));
    }
    Ok(balance - amount)
}

fn try_withdraw(balance: i32, amount: i32) {
    match withdraw(balance, amount) {
        Ok(left) => println!("Took {amount}. Left: {left}"),
        Err(message) => println!("Can't take {amount}: {message}"),
    }
}

fn main() {
    try_withdraw(100, 30);
    try_withdraw(100, 500);

    let left = withdraw(100, 500).unwrap_or(100);
    println!("Left: {left}");
    println!("Done!");
}
