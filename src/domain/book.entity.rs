enum book_status {
    Available,
    Borrowed,
    Reserved,
    Lost,
}
enum book_genre {
    Fiction,
    NonFiction,
    Science,
    History,
    Technical,
    Biography,
}
enum membership_type {
    Student,
    Regular,
    Premium,
}
pub struct book {
    id: u128,
    title: String,
    author: String,
    genre: String,
    year: u32,
    status: book_status,
    time_borrowed: u32,
}
pub struct member {
    member_id: String,
    name: String,
    membership_type: String,
    borrowed_books: Vec<book.id>,
}
impl book {
    fn is_available(&self) -> bool {
        match &self.status {
            book_status::Available => true,
            _ => false
        }
    }
    fn borrow() -> {

    }

    fn return_book() -> {}
    fn mark_lost() -> {}
    fn details() -> {}
}
impl member {
    fn can_borrow(){}
    fn borrow_book(){}
    fn return_book(){}
    fn borrowed_count(){}
}