# Where Tests Live

Code for **Testing in Rust: Where Tests Live**.

## Run it

From inside this folder:

```sh
cargo run
cargo test
```

You'll see `Score: 8`, then two passing tests. They live in their own
module at the bottom of `src/main.rs`:

- `#[cfg(test)]`: build this module only when testing
- `mod tests`: a module, in the same file, for the tests
- `use super::*`: bring in the code from outside the module

## Your turn

Write `add_bonus(score: i32) -> i32`, which adds 10. Give it a `tests`
module with a helper, `start_score`, that returns 5, and a test that 5
becomes 15. Then change the helper's 5 to `"five"`, and guess what
`cargo run` and `cargo test` will each do. One solution:

```sh
cargo test --example your_turn
```

## The mistakes

Copy one over `src/main.rs` to try it:

```sh
cp mistakes/broken_helper.rs src/main.rs
cargo run
cargo test
```

- `broken_helper.rs`: `cargo run` works, `cargo test` doesn't. Take
  `#[cfg(test)]` off, and `cargo run` stops too.
- `missing_use_super.rs`: the test can't find `double_points`. The fix is
  `use super::*;` at the top of the module.

Put the original back with `git checkout src/main.rs`.
