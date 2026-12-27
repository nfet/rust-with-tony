# Testing Errors

Code for **Testing in Rust: Testing Errors**.

## Run it

From inside this folder:

```sh
cargo test
```

## Your turn

Add `seats_left(seats: i32, booked: i32) -> i32`, which panics with
"overbooked" when more seats are booked than there are. Test both sides.
Then take out the check, and see if your test notices.

One solution is in `your_turn/`, a complete project of its own:

```sh
cd your_turn
cargo test
```

## The mistake

Take the check out of `split`, and change the label to a plain
`#[should_panic]`. The test is still green, because dividing by zero
crashes, too. With `expected = "at least one person"`, it turns red.
