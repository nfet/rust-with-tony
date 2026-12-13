# Vec

Code for **Rust for Beginners #15: `Vec`**.

## Run it

From inside this folder:

```sh
cargo run
```

A `Vec` of scores made with `vec!`, grown with `push`, read by position
(`scores[0]`) and with `len`, looped over with `for score in &scores`, and
asked for a position that isn't there with `get`, which returns an
`Option` (`Nothing at 10`).

## Your turn

Make a `Vec` of two names, `push` a third, loop over it to greet each
one, then print how many there are. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/loop_moves_vec.rs` loops with `for score in scores` (no `&`),
which moves the `Vec` into the loop, then uses `scores` again. To see the
error from the video, copy it over `src/main.rs` and run:

```sh
cp mistakes/loop_moves_vec.rs src/main.rs
cargo run
```

The fix: borrow it, `for score in &scores`. Then put the original back
with `git checkout src/main.rs`.
