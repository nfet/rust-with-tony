mod common;

use common::dollars;
use shop::{checkout, gift};

#[test]
fn wrapping_adds_three_dollars() {
    assert_eq!(gift::wrap(dollars(10)), dollars(13));
}

#[test]
fn three_mugs_shipped_and_wrapped() {
    let due = checkout::amount_due(dollars(10), 3);
    assert_eq!(gift::wrap(due), dollars(38));
}
