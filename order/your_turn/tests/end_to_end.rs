use std::process::{Command, Output};

fn order(words: [&str; 3]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_order"))
        .args(words)
        .output()
        .unwrap()
}

#[test]
fn a_whole_order() {
    let output = order(["3", "SAVE5", "fast"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.trim(), "You owe $37");
}

#[test]
fn a_word_is_refused() {
    let output = order(["three", "SAVE5", "fast"]);
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(message.trim(), "How many mugs? Type a number, like 3.");
    assert_eq!(output.status.code(), Some(1));
}
