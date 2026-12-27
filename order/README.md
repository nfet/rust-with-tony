# The Test Pyramid

Code for **Testing in Rust: The Test Pyramid**.

A mug shop with three steps: price, coupon, shipping. Twenty tests, in
three layers:

| Layer | Files | Tests |
|---|---|---|
| End-to-end | `tests/end_to_end.rs` | 2 |
| Integration | `tests/checkout_test.rs` | 3 |
| Small (unit) | `tests/price_test.rs`, `tests/coupon_test.rs`, `tests/shipping_test.rs` | 15 |

## Run it

From inside this folder:

```sh
cargo run -- 3 SAVE5 fast
cargo test
```

- Coupons: `SAVE1`, `SAVE5`, `HALF`, `FREE`. Any other word takes nothing off.
- Shipping: `pickup`, `slow`, `fast`, `overnight`. Any other word is normal
  shipping.

## Your turn

The shop adds shipping by boat, `"boat"`, for $2. Decide which tests you
need and in which layer, write them, watch them fail, then add the line to
`src/shipping.rs`.

One solution is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The upside-down pyramid

`upside_down/` is the same program with 125 end-to-end tests: 5 amounts x
5 coupons x 5 ways to ship. A small script wrote them.

```sh
cd upside_down
cargo test
```

## The bugs from the video

Make one change at a time, run `cargo test --no-fail-fast`, then undo it.

1. In `src/shipping.rs`, `"fast" => 21` instead of `12`. The small test
   `fast` names it (`end_to_end` fails too, since its order ships fast).
   In `upside_down/`, 25 tests fail.
2. In `src/checkout.rs`, add the shipping before the coupon. All the small
   tests stay green; `checkout_test` fails.
3. In `src/main.rs`, swap `&words[2]` and `&words[3]`. Only `end_to_end`
   fails.
