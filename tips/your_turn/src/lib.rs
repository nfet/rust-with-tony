/// Works out the tip on a bill, in dollars.
///
/// # Examples
///
/// ```
/// let tip = tips::tip(40);
/// assert_eq!(tip, 10);
/// ```
pub fn tip(bill: i32) -> i32 {
    bill * 25 / 100
}

/// Adds the tip to the bill, in dollars.
///
/// # Examples
///
/// ```
/// let total = tips::total(40);
/// assert_eq!(total, 50);
/// ```
pub fn total(bill: i32) -> i32 {
    bill + tip(bill)
}
