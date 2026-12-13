# Basic types

Code for **Rust for Beginners #4: Basic types**.

## Run it

From inside this folder:

```sh
cargo run
```

You'll see one value of each basic type: `Lives: 3`, `Speed: 2.5`,
`Ready: true` and `Grade: A`.

## Your turn

Make four variables about yourself: a whole number (`i32`), a number with
a decimal point (`f64`), a true or false (`bool`) and a single letter
(`char`). Print each one. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/int_then_float.rs` starts `speed` as a whole number, then tries
to give it `2.5`. To see the error from the video, copy it over
`src/main.rs` and run:

```sh
cp mistakes/int_then_float.rs src/main.rs
cargo run
```

The fix: start with `2.0`, so `speed` is a float from the beginning. Then
put the original back with `git checkout src/main.rs`.
