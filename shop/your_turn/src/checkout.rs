use crate::cart;
use crate::shipping;

pub fn amount_due(price: i32, quantity: i32) -> i32 {
    let total = cart::total(price, quantity);
    total + shipping::cost(total)
}
