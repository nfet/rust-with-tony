use tickets::ticket_price;

#[test]
fn child_pays_eight() {
    assert_eq!(ticket_price(10), 8);
}

#[test]
fn adult_pays_fifteen() {
    assert_eq!(ticket_price(30), 15);
}

#[test]
fn toddler_gets_in_free() {
    assert_eq!(ticket_price(3), 0);
}

#[test]
fn senior_pays_nine() {
    assert_eq!(ticket_price(70), 9);
}

#[test]
fn senior_price_starts_at_65() {
    assert_eq!(ticket_price(65), 9);
}
