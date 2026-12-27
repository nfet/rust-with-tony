# Running Only Some Tests

Code for **Testing in Rust: Running Only Some Tests**.

The slow test, `busy_night`, sleeps for ten seconds.

## Run it

From inside this folder:

```sh
cargo test
cargo test slices
cargo test -- --list
cargo test -- --ignored
cargo test -- --include-ignored
cargo test party -- --show-output
```

## Your turn

Add `drinks(pizzas: i32) -> i32`, two drinks per pizza, with the tests
`drinks_for_one_pizza` and `drinks_for_a_party`. Run only those two. Then
guess what `cargo test party` runs.

One solution is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The mistake

A word that matches no test name is still "ok":

```sh
cargo test slcies
```

Look for `0 passed`. Read the number, not the color.
