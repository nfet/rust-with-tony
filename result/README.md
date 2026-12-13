# Result

Code for **Rust for Beginners #14: `Result`**.

## Run it

From inside this folder:

```sh
cargo run
```

`withdraw` returns `Ok(left)` when there's enough money and
`Err(message)` when there isn't. A `match` handles both, and
`unwrap_or(100)` keeps the balance when the withdrawal fails.

## Your turn

Write `divide(a: i32, b: i32) -> Result<i32, String>` that returns an
`Err` when `b` is 0. Use `match` on `divide(10, 2)` and `divide(10, 0)`.
One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/unwrap_err.rs` calls `.unwrap()` on a withdrawal that fails. It
builds, then crashes when it runs. To see the crash from the video, copy
it over `src/main.rs` and run:

```sh
cp mistakes/unwrap_err.rs src/main.rs
cargo run
```

The fix: handle the error, with `match` or `unwrap_or`. Then put the
original back with `git checkout src/main.rs`.
