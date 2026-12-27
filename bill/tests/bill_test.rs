use bill::{split, try_split};

#[test]
fn sixty_dollars_three_ways() {
    assert_eq!(split(60, 3), 20);
}

#[test]
#[should_panic(expected = "at least one person")]
fn nobody_at_the_table() {
    split(60, 0);
}

#[test]
fn try_split_works() {
    assert_eq!(try_split(60, 3), Ok(20));
}

#[test]
fn try_split_says_no() {
    assert_eq!(
        try_split(60, 0),
        Err("need at least one person".to_string())
    );
}
