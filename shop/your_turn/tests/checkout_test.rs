mod common;

use common::dollars;
use shop::checkout;

#[test]
fn three_mugs_plus_shipping() {
    assert_eq!(checkout::amount_due(dollars(10), 3), dollars(35));
}

#[test]
fn six_mugs_ship_free() {
    assert_eq!(checkout::amount_due(dollars(10), 6), dollars(60));
}
