use pizza::{drinks, price, slices};
use std::thread::sleep;
use std::time::Duration;

#[test]
fn slices_in_one_pizza() {
    assert_eq!(slices(1), 8);
}

#[test]
fn slices_for_a_party() {
    let total = slices(5);
    println!("Slices: {total}");
    assert_eq!(total, 40);
}

#[test]
fn price_of_two() {
    assert_eq!(price(2), 24);
}

#[test]
#[ignore = "takes ten seconds"]
fn busy_night() {
    sleep(Duration::from_secs(10));
    assert_eq!(price(100), 1200);
}

#[test]
fn drinks_for_one_pizza() {
    assert_eq!(drinks(1), 2);
}

#[test]
fn drinks_for_a_party() {
    assert_eq!(drinks(5), 10);
}
