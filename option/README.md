# Option

Code for **Rust for Beginners #13: `Option`**.

## Run it

From inside this folder:

```sh
cargo run
```

`bonus` returns `Some(points)` for levels 3 and 5 and `None` for the rest.
A `match` handles both (`Level 3: 50 bonus points`, `Level 4: no bonus`),
and `unwrap_or(0)` turns `None` into 0 (`Points: 100`, `Points: 0`).

## Your turn

Write `price(item: &str) -> Option<i32>`: `Some(2)` for `"apple"`,
`Some(3)` for `"bread"`, `None` for anything else. Use `match` on the
result for an item that's sold and one that isn't. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/option_as_number.rs` stores `bonus(5)` in an `i32`, but it's an
`Option<i32>`. To see the error from the video, copy it over
`src/main.rs` and run:

```sh
cp mistakes/option_as_number.rs src/main.rs
cargo run
```

The fix: say what happens when there's nothing, with
`bonus(5).unwrap_or(0)` (or a `match`). Then put the original back with
`git checkout src/main.rs`.
