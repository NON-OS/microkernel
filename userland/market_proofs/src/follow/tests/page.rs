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
//! The pages of a release join only in order and under one total.

use nonos_settle_proto::{Fetch, Page};

use super::fixture::{listed, listing, prove, row, NOW};
use crate::follow::{Ask, Paged, Plan};
use crate::work::WorkCache;

/// A plan with the release of the fixture in fetch.
fn fetching() -> ([u8; 32], Plan) {
    let (entry, release) = listing();
    let f = super::fixture::followed(&entry);
    let (mut plan, mut work) = (Plan::default(), WorkCache::default());
    let l = listed(&entry, &release);
    plan.on_listing(&f, Some(vec![l.clone()]), NOW);
    plan.next(&[], &mut work, NOW);
    prove(&mut work, &row(l.release_hash, false));
    assert!(matches!(plan.next(&[], &mut work, NOW), Some(Ask::Fetch(_))));
    (l.release_hash, plan)
}

fn page(total: u32, offset: u32, bytes: &[u8]) -> Option<Page> {
    Some(Page { total, offset, bytes: bytes.to_vec() })
}

#[test]
fn pages_in_order_join_into_the_release() {
    let (hash, mut plan) = fetching();
    let next = Ask::Fetch(Fetch::Page { release_hash: hash, offset: 6 });
    assert_eq!(plan.on_page(page(10, 0, b"abcdef")), Paged::More(next));
    match plan.on_page(page(10, 6, b"ghij")) {
        Paged::Whole(row, bytes) => {
            assert_eq!(bytes, b"abcdefghij");
            assert_eq!(row.listed.release_hash, hash);
        }
        other => panic!("not whole: {other:?}"),
    }
}

#[test]
fn a_page_out_of_place_ends_the_fetch() {
    let (_, mut plan) = fetching();
    assert!(matches!(plan.on_page(page(10, 0, b"abcdef")), Paged::More(_)));
    assert_eq!(plan.on_page(page(10, 5, b"fghij")), Paged::Ended);
    assert_eq!(plan.on_page(page(10, 6, b"ghij")), Paged::Ended, "nothing in fetch");
}

#[test]
fn a_total_that_moves_ends_the_fetch() {
    let (_, mut plan) = fetching();
    assert!(matches!(plan.on_page(page(10, 0, b"abcdef")), Paged::More(_)));
    assert_eq!(plan.on_page(page(12, 6, b"ghijkl")), Paged::Ended);
}

#[test]
fn a_failed_or_empty_page_ends_the_fetch() {
    let (_, mut plan) = fetching();
    assert_eq!(plan.on_page(page(10, 0, b"")), Paged::Ended);
    let (_, mut plan) = fetching();
    assert_eq!(plan.on_page(None), Paged::Ended);
}
