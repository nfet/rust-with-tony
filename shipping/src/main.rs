fn shipping_cost(total: i32) -> i32 {
    if total == 0 {
        return 0;
    }
    if total >= 50 {
        return 0;
    }
    5
}

fn main() {
    let cost = shipping_cost(20);
    println!("Shipping: {cost}");
}

#[test]
fn small_order_pays_shipping() {
    assert_eq!(shipping_cost(20), 5);
}

#[test]
fn order_of_exactly_fifty_ships_free() {
    assert_eq!(shipping_cost(50), 0);
}

#[test]
fn large_order_ships_free() {
    assert_eq!(shipping_cost(80), 0);
}

#[test]
fn empty_cart_costs_nothing_to_ship() {
    assert_eq!(shipping_cost(0), 0);
}
