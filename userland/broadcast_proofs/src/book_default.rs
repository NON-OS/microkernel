// NONOS Operating System (AGPL-3.0-or-later)
//! The book `Default` (in the kernel book.rs) makes the book `new` makes.

#[cfg(test)]
mod tests {
    use crate::book::Book;

    #[test]
    fn the_default_book_is_the_one_new_makes_with_no_deadline() {
        let (mut d, mut n) = (Book::<4>::default(), Book::<4>::new());
        assert_eq!((d.earliest(), n.earliest()), (None, None));
        assert_eq!(d.sleep(3, Some(9)), n.sleep(3, Some(9)));
    }
}
