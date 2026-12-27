use fees::total;

#[test]
fn adult_pays_seventeen_in_total() {
    assert_eq!(total(15), 17);
}
