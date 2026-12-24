fn sale_price(price: i32, percent_off: i32) -> i32 {
    if percent_off > 100 {
        return 0;
    }
    let discount = price * percent_off / 100;
    price - discount
}

fn main() {
    let price = sale_price(100, 20);
    println!("Sale price: {price}");
}

#[test]
fn twenty_percent_off_costs_eighty() {
    assert_eq!(sale_price(100, 20), 80);
}

#[test]
fn price_never_goes_below_zero() {
    let price = sale_price(100, 120);
    assert!(price >= 0, "price was {price}");
}

#[test]
fn quarter_off_sixty_dollar_shoes() {
    assert_eq!(sale_price(60, 25), 35);
}
