# Integration Tests

Code for **Testing in Rust: Integration Tests**.

Prices are in cents. `tests/common/mod.rs` is the helper that all the test
files share.

## Run it

From inside this folder:

```sh
cargo test
cargo test --test checkout_test
```

## Your turn

Add `gift.rs` with `wrap(total: i32) -> i32`, which adds three dollars.
Test it alone, then together: three mugs, shipped and wrapped.

One solution is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The mistake

The bug between the parts: in `src/shipping.rs`, use `50` and `5`
(dollars) instead of `5000` and `500` (cents). `checkout_test` fails with
`left: 3000`, `right: 3500`.

The helper as `tests/common.rs`: it works, but it shows up as a test file
with `running 0 tests`.
