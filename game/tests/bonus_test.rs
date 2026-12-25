use game::bonus;

#[test]
fn bonus_adds_ten() {
    assert_eq!(bonus::add_bonus(5), 15);
}
