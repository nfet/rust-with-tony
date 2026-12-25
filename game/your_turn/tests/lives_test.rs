use game::lives;

#[test]
fn takes_one_life() {
    assert_eq!(lives::lose_life(3), 2);
}
