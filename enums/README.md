# Enums and match

Code for **Rust for Beginners #12: Enums and `match`**.

## Run it

From inside this folder:

```sh
cargo run
```

A `Pickup` enum (`Heart`, `Key`, or `Coin` with an amount) and a `match`
that handles every one: `You gain a life!`, `A door opens.`,
`You found 5 coins!`.

## Your turn

Make an enum `Light` with `Red`, `Yellow` and `Green`, and a function
that uses `match` to print `Stop`, `Slow down` or `Go`. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/missing_arm.rs` adds `Coin(i32)` to the enum but not to the
`match`. To see the error from the video, copy it over `src/main.rs` and
run:

```sh
cp mistakes/missing_arm.rs src/main.rs
cargo run
```

The fix: add an arm, `Pickup::Coin(amount) => ...`. Then put the original
back with `git checkout src/main.rs`.
