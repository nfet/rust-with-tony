fn ticket_price(age: i32) -> i32 {
    if age < 12 {
        return 5;
    }
    10
}

fn main() {
    let price = ticket_price(8);
    println!("Ticket: {price}");
}

#[test]
fn child_pays_five() {
    assert_eq!(ticket_price(8), 5);
}

#[test]
fn twelve_year_old_pays_ten() {
    assert_eq!(ticket_price(12), 10);
}

#[test]
fn adult_pays_ten() {
    assert_eq!(ticket_price(30), 10);
}
