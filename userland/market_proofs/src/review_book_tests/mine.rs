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

//! The reviews written here: one per app, the latest, in a space of their
//! own that no flood of reviews from other machines reaches.

use super::fixture::{by, listed, signed};
use crate::reviews_book::{Book, NotPut, PER_LISTING};
use crate::reviews_mine::{Mine, NotMine, MINE_MAX};
use crate::reviews_pool::Pool;

fn written_at(mine: &Mine, listing: &str) -> Option<u64> {
    mine.of(listing.as_bytes()).map(|k| k.review.written_at)
}

#[test]
fn the_latest_review_of_an_app_takes_the_place_of_the_last() {
    let mut mine = Mine::default();
    assert_eq!(mine.put(&signed(1, "community.notes", 1, 100)), Ok(()));
    assert_eq!(mine.put(&signed(1, "community.notes", 1, 100)), Ok(()), "the same second");
    assert_eq!(mine.put(&signed(1, "community.notes", 1, 200)), Ok(()));
    assert_eq!(mine.records().len(), 1);
    assert_eq!(written_at(&mine, "community.notes"), Some(200));
    assert_eq!(
        mine.put(b"NRV1"),
        Err(NotMine::NotPut(NotPut::Refused(nonos_review::Refused::Length)))
    );
}

#[test]
fn a_write_the_disk_refused_leaves_what_was_kept_before_it() {
    let mut mine = Mine::default();
    let first = signed(1, "community.notes", 1, 100);
    assert_eq!(mine.put(&first), Ok(()));
    assert_eq!(mine.put(&signed(1, "community.notes", 1, 200)), Ok(()));
    mine.put_back(b"community.notes", Some(&first));
    assert_eq!(mine.records(), vec![&first[..]]);
    assert_eq!(mine.put(&signed(1, "community.other", 1, 300)), Ok(()));
    mine.put_back(b"community.other", None);
    assert_eq!(mine.records(), vec![&first[..]], "the first of its app: gone again");
}

#[test]
fn the_space_holds_one_review_for_each_of_its_apps_and_no_more() {
    let mut mine = Mine::default();
    for n in 0..MINE_MAX {
        assert_eq!(mine.put(&signed(1, &format!("community.a{n}"), 1, 9)), Ok(()), "{n}");
    }
    assert_eq!(mine.put(&signed(1, "community.more", 1, 9)), Err(NotMine::Full));
    assert_eq!(mine.put(&signed(1, "community.a0", 1, 10)), Ok(()), "a later one of a kept app");
}

#[test]
fn a_flood_from_other_machines_leaves_the_reviews_written_here() {
    let (mut book, mut mine) = (Book::default(), Mine::default());
    assert_eq!(mine.put(&signed(1, "community.notes", 1, 100)), Ok(()));
    for n in 0..PER_LISTING * 3 {
        assert!(book.put(&by(n, "community.notes"), listed).is_ok());
    }
    assert_eq!(written_at(&mine, "community.notes"), Some(100));
}

#[test]
fn the_file_comes_back_ahead_of_what_was_written_before_it_was_read() {
    let mut old = Mine::default();
    assert_eq!(old.put(&signed(1, "community.notes", 1, 100)), Ok(()));
    assert_eq!(old.put(&signed(1, "community.other", 1, 100)), Ok(()));
    let mut mine = Mine::default();
    assert!(!mine.loaded());
    assert_eq!(mine.put(&signed(1, "community.notes", 1, 300)), Ok(()));
    assert!(mine.reload(&old.records()).is_empty());
    assert!(mine.loaded());
    assert_eq!(written_at(&mine, "community.notes"), Some(300), "written this boot, so later");
    assert_eq!(written_at(&mine, "community.other"), Some(100));
}
