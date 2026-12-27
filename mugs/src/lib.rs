pub fn amount_due(quantity: i32) -> i32 {
    let total = quantity * 10;
    if total >= 50 {
        total
    } else {
        total + 5
    }
}
