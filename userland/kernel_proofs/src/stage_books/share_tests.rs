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

//! Conditions 4 and 7 of the reviews: a class draws entries and frames from its
//! own share alone, for every `usable` of a sweep, leaving the others whole;
//! one account holds no more than its class allows and `STAGE_GROUP` in all.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use super::bounds_tests::CLASSES;
use super::host::{pages, HostPromise};
use super::stage::account::StageAccount;
use super::stage::books::Books;
use super::stage::entry::Ticket;
use super::stage_bounds::{account_frames, share, stage_group, Class, Pages};

const RAM: [usize; 6] = [8_192, 65_536, 131_072, 262_144, 1 << 20, 1 << 24];

type Held = Books<HostPromise>;

/// An entry of `class` for `p` frames charged to `a`, holding their promise.
fn entry(b: &mut Held, pid: u32, a: &Arc<StageAccount>, (class, p): (Class, Pages)) -> Ticket {
    let t = b.admit(pid, a, (class, p)).expect("room");
    drop(b.keep_promise(&t, HostPromise::new(&Rc::new(Cell::new(0)), p)));
    t
}

/// Whether a new entry of `class` for `n` frames, of a new account, is charged.
fn charged(b: &mut Held, pid: u32, class: Class, n: usize, usable: usize) -> bool {
    let a = StageAccount::open().expect("a token");
    Pages::new(n).is_none_or(|p| {
        let t = entry(b, pid, &a, (class, p));
        b.charge(&t, usable).is_some()
    })
}

/// Every entry of `class`, from as many accounts as it takes.
fn fill(b: &mut Held, class: Class) -> usize {
    let (mut held, mut account) = (0, StageAccount::open().expect("a token"));
    for pid in 1000.. {
        let full = account.charge().entries[class.index()] == class.entries().1;
        match b.admit(pid, &account, (class, pages(1))) {
            Ok(_) => held += 1,
            Err(_) if full => account = StageAccount::open().expect("a token"),
            Err(_) => break,
        }
    }
    held
}

fn others(class: Class) -> impl Iterator<Item = Class> {
    CLASSES.into_iter().filter(move |&c| c != class)
}

#[test]
fn a_class_out_of_entries_leaves_the_others_whole() {
    for class in CLASSES {
        let mut b = Books::new();
        assert_eq!(fill(&mut b, class), class.entries().0);
        for other in others(class) {
            assert_eq!(fill(&mut b, other), other.entries().0, "{class:?} took {other:?}");
        }
        assert_eq!(b.entries(), 64);
    }
}

/// A class staged to its share refuses one frame more, and the other two
/// still stage their whole share.
#[test]
fn a_class_out_of_frames_never_passes_its_share_and_leaves_the_others_whole() {
    for usable in RAM {
        for class in CLASSES {
            let (mut b, mut left, mut pid) = (Books::new(), share(class, usable), 1);
            while let Some(p) = Pages::new(left.min(account_frames(class, usable)).min(65_536)) {
                assert!(charged(&mut b, pid, class, p.get(), usable), "{usable}");
                (left, pid) = (left - p.get(), pid + 1);
            }
            assert!(!charged(&mut b, pid, class, 1, usable), "{usable} {class:?} past its share");
            assert_eq!(b.class_frames[class.index()], share(class, usable));
            for other in others(class) {
                let want = share(other, usable).min(account_frames(other, usable)).min(65_536);
                assert!(charged(&mut b, pid + 1, other, want, usable), "{usable} {other:?}");
            }
        }
    }
}

#[test]
fn one_account_holds_its_class_and_the_group_bound_at_most() {
    for usable in RAM {
        let mut b = Books::new();
        let a = StageAccount::open().expect("a token");
        let (half, group) = (account_frames(Class::Open, usable), stage_group(usable));
        let mut charge = |pid, call| {
            let t = entry(&mut b, pid, &a, call);
            b.charge(&t, usable).is_some()
        };
        assert!(Pages::new(half).is_none_or(|p| charge(1, (Class::Open, p))));
        assert!(!charge(2, (Class::Open, pages(1))), "{usable}: past half the open share");
        let past = (Class::Broker, pages(group - half + 1));
        assert!(!charge(3, past), "{usable}: past the group bound");
        assert!(Pages::new(group - half).is_none_or(|p| charge(4, (Class::Broker, p))));
        assert_eq!(a.charge().frames.iter().sum::<usize>(), group);
    }
}
