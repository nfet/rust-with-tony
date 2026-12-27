mod common;

use common::dollars;
use shop::cart;

#[test]
fn three_mugs() {
    assert_eq!(cart::total(dollars(10), 3), dollars(30));
}
