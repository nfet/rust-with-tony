use order::checkout::amount_due;

#[test]
fn coupon_is_for_the_mugs_only() {
    assert_eq!(amount_due(3, "HALF", "overnight"), 40);
}

#[test]
fn ten_mugs_with_a_coupon() {
    assert_eq!(amount_due(10, "SAVE5", "slow"), 78);
}

#[test]
fn free_mugs_still_ship() {
    assert_eq!(amount_due(1, "FREE", "normal"), 5);
}
