# if and loops

Code for **Rust for Beginners #6: `if` and loops**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see the `if` choose `Keep playing!`, the `for` loop print three
levels, the `while` loop count down to `Go!`, and the `loop` stop after
three tries.

## Your turn

Loop over the numbers 1 to 5 with `for`. For each one, print
`<n> is big` if it's more than 3, and `<n> is small` if it isn't. One
solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/number_condition.rs` writes `if lives` with a number, where
Rust needs `true` or `false`. To see the error from the video, copy it
over `src/main.rs` and run:

```sh
cp mistakes/number_condition.rs src/main.rs
cargo run
```

The fix: ask a true-or-false question, `if lives > 0`. Then put the
original back with `git checkout src/main.rs`.
