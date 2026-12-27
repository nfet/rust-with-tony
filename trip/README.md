# Modules and Libraries

Code for **Rust for Beginners: Modules and Libraries**.

- `src/drive.rs` and `src/fuel.rs`: one module per file.
- `src/lib.rs`: lists the modules, so other code can use them.
- `src/main.rs`: the program you run.

## Run it

From inside this folder:

```sh
cargo run
```

## Your turn

Add `snacks.rs` with `bags(miles: i32) -> i32`: one bag of chips every
100 miles. Then print it from `main`.

One solution is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo run
```

## The mistakes

- Take `pub` off `cost` in `src/fuel.rs`: "function `cost` is private".
- Take `pub mod fuel;` out of `src/lib.rs`: "unresolved import
  `trip::fuel`".
