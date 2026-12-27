use mugs::amount_due;

#[test]
fn three_mugs_pay_shipping() {
    assert_eq!(amount_due(3), 35);
}

#[test]
fn six_mugs_ship_free() {
    assert_eq!(amount_due(6), 60);
}
