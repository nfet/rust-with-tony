# When a Test Fails

Code for **Testing in Rust: When a Test Fails**.

## Run the tests

From inside this folder:

```sh
cargo test
```

`sale_price` takes a price and a percent off, and hands back what you
pay. Its three tests pass.

## Your turn

`change_due(15, 20)` should be 5, and the test said `left: -5`,
`right: 5`. Name the bug, then write `change_due(price: i32, paid: i32)
-> i32` with a test and a message of your own. One solution:

```sh
cargo test --example your_turn
```

## The cases

Each file in `mistakes/` fails the way it does in the video. Copy one
over `src/main.rs` and run the tests:

```sh
cp mistakes/case_one_jacket.rs src/main.rs
cargo test
```

- `case_one_jacket.rs`: the function hands back the discount, not the
  price.
- `hidden_numbers.rs`: the same bug, checked with `assert!`, so the
  numbers don't show. To compare two values, use `assert_eq!`.
- `case_two_shoes.rs`: the code is right, and the test is wrong.

Put the original back with `git checkout src/main.rs`.
