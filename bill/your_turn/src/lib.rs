pub fn split(total: i32, people: i32) -> i32 {
    if people < 1 {
        panic!("need at least one person");
    }

    total / people
}

pub fn try_split(total: i32, people: i32) -> Result<i32, String> {
    if people < 1 {
        return Err("need at least one person".to_string());
    }

    Ok(total / people)
}

pub fn seats_left(seats: i32, booked: i32) -> i32 {
    if booked > seats {
        panic!("overbooked");
    }

    seats - booked
}
