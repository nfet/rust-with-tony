pub fn ticket_price(age: i32) -> i32 {
    if age < 5 {
        0
    } else if age < 18 {
        8
    } else if age >= 65 {
        9
    } else {
        15
    }
}

pub fn popcorn_price(people: i32) -> i32 {
    if people == 1 {
        5
    } else if people == 2 {
        7
    } else {
        9
    }
}
