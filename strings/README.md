# String vs &str

Code for **Rust for Beginners #9: `String` vs `&str`**.

## Run it

From inside this folder:

```sh
cargo run
```

One `greet` function that takes `&str` greets text in quotes
(`Hello, world!`) and a borrowed `String` (`Hello, Ferris the Crab!`).

The first part of the video, a `&str`, a `String`, and a slice of it:

```sh
cargo run --example two_kinds
```

## Your turn

Write a function `shout` that takes a `&str` and prints it with an
exclamation mark. Call it once with text in quotes and once with a
borrowed `String`. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/quotes_into_string.rs` puts text in quotes (a `&str`) into a
variable of type `String`. To see the error from the video, copy it over
`src/main.rs` and run:

```sh
cp mistakes/quotes_into_string.rs src/main.rs
cargo run
```

The fix: turn it into a `String` with `.to_string()` (or
`String::from`). Then put the original back with
`git checkout src/main.rs`.
