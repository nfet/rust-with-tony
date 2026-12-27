# Test Coverage

Code for **Testing in Rust: Test Coverage**.

## Run it

From inside this folder:

```sh
cargo test
cargo install cargo-llvm-cov   # once
cargo llvm-cov
cargo llvm-cov --text
cargo llvm-cov --open
```

## Your turn

Add `popcorn_price(people: i32) -> i32`: 5 for one person, 7 for two, 9
for three or more. Test only one person, and guess which lines the report
marks with a zero. Then cover them.

One solution is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The mistake

Stopping at 100%. In `src/lib.rs`, change `age >= 65` to `age > 65` and
take out the test `senior_price_starts_at_65`. Coverage is still 100%,
and a 65-year-old pays the wrong price.

## Tests that break too easily

`fees/` is a small project of its own. Both of its tests pass, and
`total_test` alone already gives 100% coverage. Now tidy up: write
`price + 2` in `total`, and delete `booking_fee`. The total is still 17,
but `fee_test` no longer builds, because it was tied to the inside.
