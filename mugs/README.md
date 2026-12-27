# End-to-End Testing

Code for **Testing in Rust: End-to-End Testing**.

`tests/end_to_end.rs` starts the finished program, types something, and
checks what it prints and its exit code.

## Run it

From inside this folder:

```sh
cargo run -- 3
cargo run -- three
cargo test
cargo test --test end_to_end
```

## Your turn

`cargo run -- -2` says `You owe $-15`. Write a test that says it must be
refused (same message, exit code 1), watch it fail, then fix `src/main.rs`.

Extra: type nothing at all (`cargo run`), and the program crashes. Test
that, and fix it, too.

One solution to both is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The mistakes

The wrong bill: in `src/main.rs`, read `words[0]` and use `.unwrap_or(1)`
instead of the `match`. `words[0]` is the program's own name, so every
order becomes one mug: `cargo run -- 3` says `You owe $15`.

The invisible new line: remove `.trim()` in `three_mugs`. It fails with
`left: "You owe $35\n"`, `right: "You owe $35"`.

The forgotten exit code: use `return;` instead of
`std::process::exit(1);`. The message is right, and the test fails with
`left: Some(0)`, `right: Some(1)`.
