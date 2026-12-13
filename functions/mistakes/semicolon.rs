fn main() {
    say_hello();

    let total = add(2, 3);
    println!("Total: {total}");
}

fn say_hello() {
    println!("Hello!");
}

fn add(a: i32, b: i32) -> i32 {
    a + b;
}
