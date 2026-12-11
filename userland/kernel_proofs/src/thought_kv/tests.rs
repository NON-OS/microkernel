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

//! Fork shares and copies nothing, a write copies a shared page once and
//! never touches what another thought sees, release frees what nothing
//! holds, and a refused call changes nothing.

use super::kv_rule::{append, fork, release, write, Kv, KvError, Pool, Write, MAX_SHARE};

fn grown(pool: &mut Pool, pages: usize) -> Kv {
    let mut kv = Kv::EMPTY;
    for _ in 0..pages {
        append(pool, &mut kv).unwrap();
    }
    kv
}

#[test]
fn fork_shares_every_page_and_takes_none() {
    let mut pool = Pool::new(64);
    let parent = grown(&mut pool, 10);
    let free = pool.free_pages();
    let child = fork(&mut pool, &parent).unwrap();
    assert_eq!(child.pages(), parent.pages());
    assert_eq!(pool.free_pages(), free, "no page taken");
    assert!(parent.pages().iter().all(|&p| pool.shares(p) == 2));
}

#[test]
fn a_write_to_a_shared_page_copies_it_once_and_the_parent_keeps_its_own() {
    let mut pool = Pool::new(64);
    let parent = grown(&mut pool, 4);
    let mut child = fork(&mut pool, &parent).unwrap();
    let before = parent.pages()[2];
    let w = write(&mut pool, &mut child, 2).unwrap();
    let Write::Copy { from, to } = w else { panic!("{w:?}") };
    assert_eq!((from, parent.pages()[2]), (before, before));
    assert_ne!(to, before);
    assert_eq!((pool.shares(before), pool.shares(to)), (1, 1));
    assert_eq!(write(&mut pool, &mut child, 2), Ok(Write::InPlace(to)), "the copy is its own now");
    let mut empty = Kv::EMPTY;
    assert_eq!(write(&mut pool, &mut empty, 0), Err(KvError::Past));
}

#[test]
fn release_frees_exactly_what_nothing_holds() {
    let mut pool = Pool::new(16);
    let a = grown(&mut pool, 6);
    let mut b = fork(&mut pool, &a).unwrap();
    write(&mut pool, &mut b, 0).unwrap();
    assert_eq!(pool.free_pages(), 9);
    release(&mut pool, a);
    assert_eq!(pool.free_pages(), 10, "only a's own copy of page 0 is freed");
    release(&mut pool, b);
    assert_eq!(pool.free_pages(), 16);
    assert!((0..16).all(|p| pool.shares(p) == 0));
}

#[test]
fn a_full_pool_and_a_saturated_page_refuse_and_change_nothing() {
    let mut pool = Pool::new(2);
    let mut a = grown(&mut pool, 2);
    assert_eq!(append(&mut pool, &mut a), Err(KvError::Full));
    let mut b = fork(&mut pool, &a).unwrap();
    assert_eq!(write(&mut pool, &mut b, 1), Err(KvError::Full));
    assert_eq!(b.pages(), a.pages(), "a refused write leaves the child as it was");
    assert_eq!(pool.shares(a.pages()[1]), 2);
    pool.refs[a.pages()[0] as usize] = MAX_SHARE;
    assert_eq!(fork(&mut pool, &a), Err(KvError::Shared));
    assert_eq!(pool.shares(a.pages()[1]), 2, "a refused fork counts nothing");
}

#[test]
fn a_thousand_forks_of_one_prefix_hold_one_prefix() {
    let mut pool = Pool::new(2_048 + 1_000);
    let prefix = grown(&mut pool, 512);
    let mut kids: Vec<Kv> = (0..1_000).map(|_| fork(&mut pool, &prefix).unwrap()).collect();
    for k in kids.iter_mut() {
        append(&mut pool, k).unwrap();
    }
    assert_eq!(pool.refs.iter().filter(|&&r| r > 0).count(), 512 + 1_000);
    assert_eq!(pool.shares(prefix.pages()[0]), 1_001);
}
