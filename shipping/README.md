# Intro to Testing

Code for **Testing in Rust: Intro to Testing**.

## Run the tests

From inside this folder:

```sh
cargo test
```

`shipping_cost` has three rules: an empty cart costs nothing to ship,
orders of $50 or more ship free, and everything else pays $5. Each rule
has its own test, with a name that says the rule; $50 exactly gets one
too, because edges are where bugs hide.

## Your turn

Write `ticket_price(age: i32) -> i32`: under 12 pays 5, everyone else
pays 10. Then write three tests, one check in each: a child, an adult,
and someone who is exactly 12. One solution:

```sh
cargo test --example your_turn
```

## The common mistake

`mistakes/one_big_test.rs` checks every rule in one test called
`shipping_works`. It fails, but the name doesn't say which rule broke,
and the checks after the failure never run. To see it, copy it over
`src/main.rs` and run the tests:

```sh
cp mistakes/one_big_test.rs src/main.rs
cargo test
```

The fix: one test per rule, each named after its rule. The split tests
also point at the bug: `>` should be `>=`. Put the original back with
`git checkout src/main.rs`.
