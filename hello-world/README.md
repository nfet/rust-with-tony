# Hello, World with Cargo

Code for **Rust for Beginners #2: Hello, World with Cargo**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see `Hello, world!`. Run `cargo` from inside the project folder,
where `Cargo.toml` is; anywhere else it can't find the project.

## Your turn

Change the message to your own name, add a second `println!` line, and
run it. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/missing_bang.rs` leaves out the `!` in `println!`. To see the
error from the video, copy it over `src/main.rs` and run:

```sh
cp mistakes/missing_bang.rs src/main.rs
cargo run
```

Then put the `!` back (or `git checkout src/main.rs`).
