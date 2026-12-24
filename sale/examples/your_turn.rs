fn change_due(price: i32, paid: i32) -> i32 {
    paid - price
}

fn main() {
    let change = change_due(15, 20);
    println!("Change: {change}");
}

#[test]
fn twenty_pays_for_fifteen() {
    let change = change_due(15, 20);
    assert_eq!(change, 5, "paid 20 for a 15 dollar item");
}
