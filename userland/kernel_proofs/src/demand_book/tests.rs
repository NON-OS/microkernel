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

use super::book::{Book, Charge, MAX_DEMAND_PAGES, MAX_TRACKED};

fn live(_: u32) -> bool {
    true
}

/// Charge `pages` pages to `group`; how many were admitted.
fn fill(book: &mut Book, group: u32, pages: u64) -> u64 {
    (0..pages).filter(|_| book.charge(group, live) == Charge::Admitted).count() as u64
}

#[test]
fn the_audits_nine_threads_share_one_budget() {
    // Nine threads of one capsule, each filling 4000 pages: 36,096 were
    // filled when each thread had its own budget. The kernel charges the
    // group each thread belongs to, so together they get 4096.
    const GROUP: u32 = 0x40;
    let mut book = Book::new();
    let filled: u64 = (0..9).map(|_| fill(&mut book, GROUP, 4000)).sum();
    assert_eq!(filled, MAX_DEMAND_PAGES);
}

#[test]
fn the_charge_that_spends_the_budget_says_so_once() {
    let mut book = Book::new();
    assert_eq!(fill(&mut book, 7, MAX_DEMAND_PAGES), MAX_DEMAND_PAGES);
    assert_eq!(book.charge(7, live), Charge::Spent { first: true });
    assert_eq!(book.charge(7, live), Charge::Spent { first: false });
    assert_eq!(book.charge(7, live), Charge::Spent { first: false });
}

#[test]
fn groups_have_budgets_of_their_own() {
    let mut book = Book::new();
    assert_eq!(fill(&mut book, 1, MAX_DEMAND_PAGES + 10), MAX_DEMAND_PAGES);
    assert_eq!(fill(&mut book, 2, 100), 100);
}

#[test]
fn a_spent_group_stays_spent_while_any_thread_lives() {
    // Its leader may be gone; a thread of the group still in the table keeps
    // the slot, so the group cannot start again at zero.
    let mut book = Book::new();
    fill(&mut book, 3, MAX_DEMAND_PAGES);
    for other in 100..100 + MAX_TRACKED as u32 {
        book.charge(other, |g| g == 3 || g >= 100);
    }
    assert!(matches!(book.charge(3, live), Charge::Spent { .. }));
}

#[test]
fn a_gone_groups_slot_is_taken_again() {
    let mut book = Book::new();
    for g in 1..=MAX_TRACKED as u32 {
        assert_eq!(book.charge(g, live), Charge::Admitted);
    }
    // Group 5 has no thread left: a new group takes its slot, from zero.
    let gone = |g: u32| g != 5;
    assert_eq!(book.charge(999, gone), Charge::Admitted);
    assert_eq!(fill(&mut book, 999, MAX_DEMAND_PAGES), MAX_DEMAND_PAGES - 1);
}

#[test]
fn a_full_table_meters_every_untracked_group_together() {
    let mut book = Book::new();
    for g in 1..=MAX_TRACKED as u32 {
        book.charge(g, live);
    }
    let mut admitted = 0;
    for g in 1000..1100u32 {
        admitted += fill(&mut book, g, 100);
    }
    assert_eq!(admitted, MAX_DEMAND_PAGES);
    assert_eq!(book.charge(5000, live), Charge::OverflowSpent { first: false });
}

#[test]
fn a_fault_with_no_group_is_refused() {
    // A user fault with no current process has no budget to charge, and
    // fails closed (zero-holes on the first version, which admitted it).
    let mut book = Book::new();
    assert_eq!(book.charge(0, live), Charge::NoGroup);
    assert_eq!(fill(&mut book, 1, 10), 10);
}

#[test]
fn a_freed_slot_does_not_give_the_overflow_back() {
    // The overflow's pages can still be mapped in groups that live on, so
    // a slot freeing never refunds it: refilling the table and starting
    // new groups gets no more than one budget's pages in all.
    let mut book = Book::new();
    for g in 1..=MAX_TRACKED as u32 {
        book.charge(g, live);
    }
    let mut overflowed = 0;
    for g in 10_000..10_050u32 {
        overflowed += fill(&mut book, g, 100);
    }
    assert_eq!(overflowed, MAX_DEMAND_PAGES);
    // Group 1 ends; a new group takes its slot, and then the table is full
    // again for everyone else.
    let gone = |g: u32| g != 1;
    assert_eq!(book.charge(20_000, gone), Charge::Admitted);
    let mut again = 0;
    for g in 30_000..30_050u32 {
        again += (0..100).filter(|_| book.charge(g, live) == Charge::Admitted).count() as u64;
    }
    assert_eq!(again, 0, "the overflow came back");
}
