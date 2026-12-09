# Variables, and why they can't change

Code for **Rust for Beginners #3: Variables, and why they can't change**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see `Score: 10`, then `Score: 20`.

## Your turn

Make a variable called `lives` with the value 3 and print it. Change it
to 2 and print it again. Try it without `mut` first to see the error.
One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/no_mut.rs` changes a variable that wasn't declared with `mut`.
To see the error from the video, copy it over `src/main.rs` and run:

```sh
cp mistakes/no_mut.rs src/main.rs
cargo run
```

Then add `mut` back (or `git checkout src/main.rs`).
