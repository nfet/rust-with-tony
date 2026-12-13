# Functions

Code for **Rust for Beginners #5: Functions**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see `Hello!` from `say_hello`, then `Total: 5` from `add(2, 3)`.

## Your turn

Write a function `square` that takes an `i32` and returns that number
times itself. Call it with 4 and print the result. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/semicolon.rs` puts a semicolon after `a + b`, the last line of
`add`, so the function no longer returns the sum. To see the error from
the video, copy it over `src/main.rs` and run:

```sh
cp mistakes/semicolon.rs src/main.rs
cargo run
```

The fix: remove that semicolon. Then put the original back with
`git checkout src/main.rs`.
