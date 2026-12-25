use game::scores;

#[test]
fn doubles_the_score() {
    assert_eq!(scores::double_points(4), 8);
}

#[test]
fn zero_stays_zero() {
    assert_eq!(scores::double_points(0), 0);
}
