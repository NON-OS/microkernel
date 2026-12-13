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

use super::child_bounds::{depth, live_children, refused, Seen, MAX_DEPTH, MAX_LIVE_CHILDREN};
use std::collections::BTreeMap;

fn child(_pid: u32, parent: u32) -> Seen {
    Seen { parent, leader: true, ended: false }
}

#[test]
fn the_limits_are_sixty_four_live_and_sixteen_deep() {
    assert_eq!(MAX_LIVE_CHILDREN, 64);
    assert_eq!(MAX_DEPTH, 16);
}

#[test]
fn a_parent_is_refused_its_sixty_fifth_live_child() {
    let mut all: Vec<Seen> = (100..163).map(|p| child(p, 7)).collect();
    assert_eq!(live_children(all.clone(), 7), 63);
    assert!(!refused(63, 1, false));
    all.push(child(163, 7));
    assert_eq!(live_children(all.clone(), 7), 64);
    assert!(refused(64, 1, false));
}

#[test]
fn an_ended_child_frees_its_place_at_once() {
    let mut all: Vec<Seen> = (100..164).map(|p| child(p, 7)).collect();
    assert!(refused(live_children(all.clone(), 7), 1, false));
    all[0].ended = true;
    assert_eq!(live_children(all.clone(), 7), 63);
    assert!(!refused(63, 1, false));
}

#[test]
fn threads_and_other_parents_children_do_not_count() {
    let mut all: Vec<Seen> = (100..110).map(|p| child(p, 7)).collect();
    all.extend((200..300).map(|_| Seen { parent: 7, leader: false, ended: false }));
    all.extend((300..400).map(|p| child(p, 8)));
    assert_eq!(live_children(all, 7), 10);
}

#[test]
fn a_child_whose_parent_ends_first_leaves_no_count_behind() {
    // Parent 7 with a full allowance ends; its children are taken by init
    // (pid 1). Nothing is held for 7: a new process reusing pid 7 starts at
    // nothing, and the orphans count against the allowance of the init as they stand.
    let mut all: Vec<Seen> = (100..164).map(|p| child(p, 7)).collect();
    assert!(refused(live_children(all.clone(), 7), 1, false));
    for c in &mut all {
        c.parent = 1;
    }
    assert_eq!(live_children(all.clone(), 7), 0);
    assert!(!refused(live_children(all.clone(), 7), 1, false));
    assert_eq!(live_children(all.clone(), 1), 64);
    for c in &mut all {
        c.ended = true;
    }
    assert_eq!(live_children(all, 1), 0);
}

fn chain(len: u32) -> BTreeMap<u32, u32> {
    // the parent of pid n is n - 1, down to pid 1, whose parent is 0 (the root).
    (1..=len).map(|p| (p, p - 1)).collect()
}

#[test]
fn depth_counts_ancestors_to_the_root() {
    let parents = chain(5);
    let of = |p: u32| parents.get(&p).copied();
    assert_eq!(depth(of, 1), 0);
    assert_eq!(depth(of, 5), 4);
}

#[test]
fn a_process_sixteen_deep_is_refused_a_child() {
    let parents = chain(40);
    let of = |p: u32| parents.get(&p).copied();
    assert_eq!(depth(of, 16), 15);
    assert!(!refused(0, depth(of, 16), false));
    assert_eq!(depth(of, 17), 16);
    assert!(refused(0, depth(of, 17), false));
    // The walk stops at the bound, however deep the chain goes.
    assert_eq!(depth(of, 40), MAX_DEPTH);
}

#[test]
fn a_loop_in_the_parent_links_ends_the_walk() {
    let parents: BTreeMap<u32, u32> = [(5, 6), (6, 5)].into_iter().collect();
    let of = |p: u32| parents.get(&p).copied();
    assert_eq!(depth(of, 5), MAX_DEPTH);
    let own: BTreeMap<u32, u32> = [(9, 9)].into_iter().collect();
    assert_eq!(depth(|p| own.get(&p).copied(), 9), 0);
}

#[test]
fn a_reparented_chain_is_counted_as_it_now_stands() {
    // 10 -> 9 -> ... -> 1; 5 ends and its child 6 is taken by init.
    let mut parents = chain(10);
    parents.insert(6, 1);
    let of = |p: u32| parents.get(&p).copied();
    assert_eq!(depth(of, 10), 5);
}
