fn sale_price(price: i32, percent_off: i32) -> i32 {
    price * percent_off / 100
}

fn main() {
    let price = sale_price(100, 20);
    println!("Sale price: {price}");
}

#[test]
fn twenty_percent_off_costs_eighty() {
    assert_eq!(sale_price(100, 20), 80);
}
