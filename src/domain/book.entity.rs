#[derive(Debug, Clone)]
enum book_status {
    Available,
    Borrowed,
    Reserved,
    Lost,
}
#[derive(Debug, Clone)]
enum book_genre {
    Fiction,
    NonFiction,
    Science,
    History,
    Technical,
    Biography,
}
#[derive(Debug)]
enum membership_type {
    Student,
    Regular {
        max_books: usize,
        borrow_duration_days: usize,
    },
    Premium,
}
#[derive(Debug, Clone)]
pub struct book {
    id: u128,
    title: String,
    author: String,
    genre: book_genre,
    year: u32,
    status: book_status,
    time_borrowed: u32,
}
#[derive(Debug)]
pub struct member {
    member_id: u128,
    name: String,
    membership_type: membership_type,
    borrowed_books: Vec<book>,
}
impl book {
    fn is_available(&self) -> bool {
        match &self.status {
            book_status::Available => true,
            _ => false,
        }
    }
    fn borrow(&mut self) {
        self.time_borrowed = self.time_borrowed + 1;
        self.status = book_status::Borrowed;
    }

    fn return_book(&mut self) {
        self.time_borrowed = self.time_borrowed - 1;
        self.status = book_status::Available;
    }
    // fn mark_lost() -> {}
    // fn details() -> {}
}
impl member {
    fn can_borrow(&self) -> bool {
        let total_borrowed_books = self.borrowed_books.len();
        let max_limit = match &self.membership_type {
            membership_type::Student => 2,
            membership_type::Regular { max_books, .. } => *max_books,
            membership_type::Premium => 10,
        };
        return total_borrowed_books < max_limit;
    }
    fn borrow_book(&mut self, book_details: book) {
        self.borrowed_books.push(book_details);
    }
    fn return_book(&mut self, book_id: u128) {
        if let Some(mut book) = self.borrowed_books.iter_mut().find(|b| b.id == book_id) {
            book.status = book_status::Available;
        }
    }

    fn borrowed_count(&mut self) -> usize {
        return self.borrowed_books.len();
    }
}
fn main() {
    let mut book_1 = book {
        id: 1,
        title: String::from("Rust by Ronit"),
        author: String::from("Ronit Roy"),
        genre: book_genre::Technical,
        year: 2028,
        status: book_status::Available,
        time_borrowed: 3,
    };
    let mut book_2 = book {
        id: 1,
        title: String::from("Scam of 2025"),
        author: String::from("Ronit Roy"),
        genre: book_genre::NonFiction,
        year: 2028,
        status: book_status::Borrowed,
        time_borrowed: 1,
    };
    let mut member_1 = member {
        member_id: 1,
        name: String::from("Sandipan Biswas"),
        membership_type: membership_type::Regular {
            max_books: 1,
            borrow_duration_days: 7,
        },
        borrowed_books: Vec::new(),
    };
    if book_2.is_available() {
        if member_1.can_borrow() {
            book_2.borrow();
            member_1.borrow_book(book_2.clone());
        }
    }

    println!("{}", member_1.borrowed_count());
    println!("{:?}", book_2);
    member_1.return_book(2);
    book_2.return_book(); 

    println!("{:?}", member_1);

    let u: i32 = -22222222;
    println!("{}", u)
}