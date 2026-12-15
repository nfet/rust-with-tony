fn shipping_cost(total: i32) -> i32 {
    if total > 50 {
        return 0;
    }
    5
}

fn main() {
    let cost = shipping_cost(20);
    println!("Shipping: {cost}");
}

#[test]
fn shipping_works() {
    assert_eq!(shipping_cost(20), 5);
    assert_eq!(shipping_cost(50), 0);
    assert_eq!(shipping_cost(80), 0);
}
