# Structs

Code for **Rust for Beginners #10: Structs**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see a `Player` struct's fields printed (`Ferris has 3 lives`), one
field changed (`Ferris has 2 lives`), and the whole struct printed with
`{player:?}` thanks to `#[derive(Debug)]`.

## Your turn

Make a `Book` struct with a `title` (`String`) and `pages` (`i32`).
Create one, print its two fields, then add `#[derive(Debug)]` and print
the whole book with `{book:?}`. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/print_whole_struct.rs` prints the whole struct with `{player}`.
To see the errors from the video, copy it over `src/main.rs` and run:

```sh
cp mistakes/print_whole_struct.rs src/main.rs
cargo run
```

Change `{player}` to `{player:?}` and run again for the second error. The
fix: add `#[derive(Debug)]` above `struct Player`. Then put the original
back with `git checkout src/main.rs`.
