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
