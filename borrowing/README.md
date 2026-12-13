# Borrowing

Code for **Rust for Beginners #8: Borrowing**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see `greet` borrow the name to read it (`Hello, Ferris!`), then
`add_title` borrow it to change it, and `greet` read the new name
(`Hello, Ferris the Crab!`).

## Your turn

Make `let mut greeting = String::from("Hello");`. Write a function
`add_world` that takes `&mut String` and adds `, world!` to the end. Call
it, then print `greeting`. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/read_and_change.rs` keeps a read-only borrow (`first`) alive
while it tries to change `name`. To see the error from the video, copy it
over `src/main.rs` and run:

```sh
cp mistakes/read_and_change.rs src/main.rs
cargo run
```

The fix: finish using `first` (print it) before changing `name`. Then put
the original back with `git checkout src/main.rs`.
