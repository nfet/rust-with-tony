use order::coupon::apply;

#[test]
fn no_coupon() {
    assert_eq!(apply(30, "none"), 30);
}

#[test]
fn save_one() {
    assert_eq!(apply(30, "SAVE1"), 29);
}

#[test]
fn save_five() {
    assert_eq!(apply(30, "SAVE5"), 25);
}

#[test]
fn half_off() {
    assert_eq!(apply(30, "HALF"), 15);
}

#[test]
fn free_mugs() {
    assert_eq!(apply(30, "FREE"), 0);
}
