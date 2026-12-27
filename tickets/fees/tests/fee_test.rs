use fees::booking_fee;

#[test]
fn booking_fee_is_two() {
    assert_eq!(booking_fee(), 2);
}
