# Methods

Code for **Rust for Beginners #11: Methods**.

## Run it

From inside this folder:

```sh
cargo run
```

`Player::new` makes a player, `describe` prints it (`Ferris has 3
lives`), and `lose_life` changes it (`Ferris has 2 lives`).

## Your turn

Give the `Book` struct a method `is_long(&self) -> bool` that's true when
the book has more than 300 pages. Use it in an `if`. One solution:

```sh
cargo run --example your_turn
```

## The common mistake

`mistakes/forgot_self.rs` writes `lives -= 1;` inside a method, without
`self.`. To see the error from the video, copy it over `src/main.rs` and
run:

```sh
cp mistakes/forgot_self.rs src/main.rs
cargo run
```

The fix: `self.lives -= 1;`. Then put the original back with
`git checkout src/main.rs`.
