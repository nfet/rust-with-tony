fn gallons(miles: i32) -> i32 {
    miles / 30
}

pub fn cost(miles: i32) -> i32 {
    gallons(miles) * 4
}
