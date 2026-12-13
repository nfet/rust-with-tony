struct Book {
    title: String,
    pages: i32,
}

impl Book {
    fn is_long(&self) -> bool {
        self.pages > 300
    }
}

fn main() {
    let book = Book {
        title: String::from("The Rust Book"),
        pages: 560,
    };

    if book.is_long() {
        println!("{} is a long book", book.title);
    } else {
        println!("{} is a short book", book.title);
    }
}
