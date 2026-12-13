# Crates

Code for **Rust for Beginners #16: Crates (using other people's code)**.

This project uses the [`rand`](https://crates.io/crates/rand) crate,
added with `cargo add rand`. The first build downloads it.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see three dice rolls, different every time, from
`rand::random_range(1..=6)`.

## Your turn

Flip a coin: pick 1 or 2 with `rand::random_range(1..=2)` and print
`Heads` or `Tails` with a `match`. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

Using `rand` in a project that hasn't added it. To see the error from the
video, make a fresh project, copy this `src/main.rs` into it, and run it
before `cargo add rand`:

```sh
cd ..
cargo new dice-test
cp dice/src/main.rs dice-test/src/main.rs
cd dice-test
cargo run          # error[E0433]: cannot find module or crate `rand`
cargo add rand     # the fix the compiler suggests
cargo run
```

Delete `dice-test` when you're done.
