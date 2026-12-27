# Doc Tests

Code for **Testing in Rust: Doc Tests**.

There are no test functions here. The test is the example in the comment
above `tip`, in `src/lib.rs`.

## Run it

From inside this folder:

```sh
cargo test
cargo doc --open
```

## Your turn

Add `total(bill: i32) -> i32`, the bill plus the tip, with a doc comment
and an example of its own. Then open the page.

One solution is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The mistake

- `tip(40)` in the example, without `tips::`: "cannot find function".
- An old number in the example: change `25` to `20` in `tip`, and the
  comment's test fails.
- Two slashes instead of three: `running 0 tests`, and no warning.
