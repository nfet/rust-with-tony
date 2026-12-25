# Organizing Tests

Code for **Testing in Rust: Organizing Tests**.

```
src/                 what you ship
  lib.rs             lists the modules
  scores.rs
  bonus.rs
  main.rs            a short program that uses them
tests/               how you check it
  scores_test.rs     tests for scores.rs
  bonus_test.rs      tests for bonus.rs
```

## Run it

From inside this folder:

```sh
cargo run
cargo test
```

You'll see `Score: 8`, then three passing tests. `src/lib.rs` and
`src/main.rs` each say `running 0 tests`: there's no test code in the
production code.

## Your turn

Add `lives.rs` with `lose_life(lives: i32) -> i32`, which takes one life
away. Give it its line in `lib.rs` and its own test file, where 3 becomes
2. Guess how many tests will pass, then run them. One solution is in
`your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The mistake

Put a test file in a folder of its own, and it stops running, without an
error or a warning:

```sh
mkdir tests/bonus
mv tests/bonus_test.rs tests/bonus/
cargo test
```

Everything is still green, but only two tests ran. Move it back:

```sh
mv tests/bonus/bonus_test.rs tests/
rmdir tests/bonus
```
