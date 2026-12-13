#[derive(Debug)]
struct Book {
    title: String,
    pages: i32,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Book"),
        pages: 560,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("{book:?}");
}
