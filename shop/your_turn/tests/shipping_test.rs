mod common;

use common::dollars;
use shop::shipping;

#[test]
fn small_order_pays_shipping() {
    assert_eq!(shipping::cost(dollars(30)), dollars(5));
}

#[test]
fn big_order_ships_free() {
    assert_eq!(shipping::cost(dollars(60)), 0);
}
