// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The share each address space may hold through MkMmap: a charge past it
//! is refused and changes nothing, an unmap gives pages back, a freed space
//! gives back all it held, and one space at its share leaves every other
//! space free to map.

use super::book::Book;

const LIMIT: u64 = 100;

#[test]
fn a_space_holds_no_more_than_its_share() {
    let mut b: Book<4> = Book::new();
    assert!(b.charge(7, 60, LIMIT));
    assert!(b.charge(7, 40, LIMIT));
    assert_eq!(b.held(7), LIMIT);
    assert!(!b.charge(7, 1, LIMIT), "one page past the share");
    assert_eq!(b.held(7), LIMIT, "a refused charge changes nothing");
    assert!(!b.charge(8, LIMIT + 1, LIMIT), "a first map past the share");
    assert_eq!(b.held(8), 0);
}

#[test]
fn a_charge_that_would_wrap_is_refused() {
    let mut b: Book<2> = Book::new();
    assert!(b.charge(1, 5, u64::MAX));
    assert!(!b.charge(1, u64::MAX, u64::MAX));
    assert_eq!(b.held(1), 5);
}

#[test]
fn an_unmap_gives_its_pages_back() {
    let mut b: Book<4> = Book::new();
    assert!(b.charge(7, LIMIT, LIMIT));
    b.uncharge(7, 30);
    assert_eq!(b.held(7), 70);
    assert!(b.charge(7, 30, LIMIT), "what came back maps again");
    b.uncharge(7, 500);
    assert_eq!(b.held(7), 0, "never below none");
}

#[test]
fn a_freed_space_gives_back_all_it_held() {
    let mut b: Book<1> = Book::new();
    assert!(b.charge(7, LIMIT, LIMIT));
    b.forget(7);
    assert_eq!(b.held(7), 0);
    // Its slot is free again: a book of one takes the next space.
    assert!(b.charge(9, 10, LIMIT));
    assert_eq!(b.held(9), 10);
}

#[test]
fn a_space_at_its_share_leaves_the_others_free_to_map() {
    let mut b: Book<4> = Book::new();
    assert!(b.charge(7, LIMIT, LIMIT));
    assert!(!b.charge(7, 1, LIMIT));
    assert!(b.charge(8, LIMIT, LIMIT), "a second space maps its whole share");
    assert_eq!((b.held(7), b.held(8)), (LIMIT, LIMIT));
    b.uncharge(8, LIMIT);
    assert_eq!(b.held(7), LIMIT, "another's unmap is not this space's");
}

#[test]
fn nothing_charged_takes_no_slot() {
    let mut b: Book<1> = Book::new();
    assert!(b.charge(7, 0, LIMIT));
    assert!(b.charge(8, 1, LIMIT), "the one slot is still free");
}
