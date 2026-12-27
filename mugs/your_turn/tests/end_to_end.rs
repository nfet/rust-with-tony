use std::process::{Command, Output};

fn mugs(typed: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mugs"))
        .arg(typed)
        .output()
        .unwrap()
}

#[test]
fn three_mugs() {
    let output = mugs("3");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.trim(), "You owe $35");
}

#[test]
fn a_word_is_refused() {
    let output = mugs("three");
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(message.trim(), "How many mugs? Type a number, like 3.");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn minus_two_is_refused() {
    let output = mugs("-2");
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(message.trim(), "How many mugs? Type a number, like 3.");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn nothing_typed_is_refused() {
    let output = Command::new(env!("CARGO_BIN_EXE_mugs")).output().unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(message.trim(), "How many mugs? Type a number, like 3.");
    assert_eq!(output.status.code(), Some(1));
}
