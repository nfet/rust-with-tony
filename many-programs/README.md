# Run more than one program in a project

Code for **Rust Tips and Tricks #1: Run More Than One Program in a Rust Project**.

## Run it

From inside this folder:

```sh
cargo run                         # the main program, src/main.rs
cargo run --example greeting      # examples/greeting.rs
cargo run --example farewell      # examples/farewell.rs
cargo run --example               # no name: lists the examples
cargo build --examples            # builds every example
```

Each file in `examples/` is its own program with its own `main`.
`--example` (one) runs one program; `--examples` (plural) works with
`build`, `check` and `test`, not `run`.

## More cargo tricks

```sh
cargo check            # checks the main program only
cargo check --examples # checks the examples too
cargo test             # builds the examples as well
cargo clean            # removes target/
```

To see the typo from the video, copy `mistakes/broken_example.rs` over
`examples/farewell.rs` and run `cargo check`, then `cargo check --examples`.
Restore it with `git checkout examples/farewell.rs`.

## Your turn

Make `examples/mine.rs` with a `main` that prints a line, then run it
with `cargo run --example mine`. One solution:

```sh
cargo run --example mine
```
