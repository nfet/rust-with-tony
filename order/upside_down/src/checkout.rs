use crate::{coupon, price, shipping};

pub fn amount_due(mugs: i32, code: &str, speed: &str) -> i32 {
    let total = price::total(mugs);
    let total = coupon::apply(total, code);
    total + shipping::cost(speed)
}
