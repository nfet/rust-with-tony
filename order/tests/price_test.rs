use order::price::total;

#[test]
fn one_mug() {
    assert_eq!(total(1), 10);
}

#[test]
fn two_mugs() {
    assert_eq!(total(2), 20);
}

#[test]
fn three_mugs() {
    assert_eq!(total(3), 30);
}

#[test]
fn nine_mugs_full_price() {
    assert_eq!(total(9), 90);
}

#[test]
fn ten_mugs_cost_less() {
    assert_eq!(total(10), 80);
}
