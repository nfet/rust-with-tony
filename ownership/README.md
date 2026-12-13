# Ownership

Code for **Rust for Beginners #7: Ownership**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see a number copied (`Lives: 3, saved: 3`), a `String` moved to a
new owner (`Pet: Ferris`), and then moved into a function
(`Hello, Ferris!`).

## Your turn

Make a `String` called `book`, give it to a second variable, and try to
print both. Read the error, then fix it with `.clone()`. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/use_after_move.rs` gives `name` to `greet`, then tries to use it
again. To see the error from the video, copy it over `src/main.rs` and
run:

```sh
cp mistakes/use_after_move.rs src/main.rs
cargo run
```

The fix in this video: `greet(name.clone())` on the first call. The next
video shows a way that needs no copy: borrowing. Put the original back with
`git checkout src/main.rs`.
