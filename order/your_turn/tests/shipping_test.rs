use order::shipping::cost;

#[test]
fn pickup() {
    assert_eq!(cost("pickup"), 0);
}

#[test]
fn slow() {
    assert_eq!(cost("slow"), 3);
}

#[test]
fn normal() {
    assert_eq!(cost("normal"), 5);
}

#[test]
fn fast() {
    assert_eq!(cost("fast"), 12);
}

#[test]
fn overnight() {
    assert_eq!(cost("overnight"), 25);
}

#[test]
fn boat() {
    assert_eq!(cost("boat"), 2);
}
