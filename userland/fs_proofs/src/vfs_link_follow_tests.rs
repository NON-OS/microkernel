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

//! Following a link (link_follow.rs): absolute and relative targets, `..`,
//! chains, loops, another process's link, the gate on each link passed,
//! and the length a result may reach.

use super::link_follow::{fold, follow, MAX_HOPS};
use crate::protocol::{EACCES, ELOOP, ENAMETOOLONG, ENOENT};
use crate::store::{CallerRoot::Unrooted, OneRoot};

const MAKER: u32 = 7;

/// `follow` over the links `table` holds, all made by MAKER unless named.
fn run(table: &[(&str, &str, u32)], path: &str, last: bool, caller: u32) -> Result<String, i32> {
    let link = |p: &str| {
        let hit = table.iter().find(|(at, _, _)| *at == p);
        hit.map(|(_, target, maker)| (String::from(*target), *maker, None))
    };
    follow(path, last, caller, &OneRoot::new(&|| Unrooted), &mut MAX_HOPS.clone(), link, |_| None)
}

#[test]
fn targets_absolute_and_relative() {
    let t = [("/tmp/a/abs", "/tmp/d", MAKER), ("/tmp/a/rel", "../e/./f", MAKER)];
    assert_eq!(run(&t, "/tmp/a/abs/x", true, MAKER), Ok(String::from("/tmp/d/x")));
    assert_eq!(run(&t, "/tmp/a/rel", true, MAKER), Ok(String::from("/tmp/e/f")));
    assert_eq!(run(&t, "/tmp/a/none", true, MAKER), Ok(String::from("/tmp/a/none")));
}

#[test]
fn the_last_component_is_followed_only_when_asked() {
    let t = [("/tmp/l", "/tmp/d", MAKER)];
    assert_eq!(run(&t, "/tmp/l", false, MAKER), Ok(String::from("/tmp/l")));
    assert_eq!(run(&t, "/tmp/l/x", false, MAKER), Ok(String::from("/tmp/d/x")));
}

#[test]
fn a_chain_is_followed_and_a_loop_ends_at_40() {
    let chain = [("/tmp/a", "/tmp/b", MAKER), ("/tmp/b", "c", MAKER)];
    assert_eq!(run(&chain, "/tmp/a/x", true, MAKER), Ok(String::from("/tmp/c/x")));
    let ring = [("/tmp/a", "/tmp/b", MAKER), ("/tmp/b", "/tmp/a", MAKER)];
    assert_eq!(run(&ring, "/tmp/a", true, MAKER), Err(ELOOP));
    let names: Vec<String> = (0..=41).map(|i| format!("/tmp/n{i}")).collect();
    let long: Vec<(&str, &str, u32)> =
        (0..41).map(|i| (names[i].as_str(), names[i + 1].as_str(), MAKER)).collect();
    assert_eq!(run(&long[..40], "/tmp/n0", true, MAKER), Ok(String::from("/tmp/n40")));
    assert_eq!(run(&long, "/tmp/n0", true, MAKER), Err(ELOOP));
}

#[test]
fn another_process_link_is_never_followed() {
    let t = [("/tmp/l", "/tmp/d", MAKER + 1)];
    assert_eq!(run(&t, "/tmp/l/x", true, MAKER), Err(EACCES));
    assert_eq!(run(&t, "/tmp/l", false, MAKER), Ok(String::from("/tmp/l")));
}

#[test]
fn the_gate_answers_before_anything_else() {
    let link = |p: &str| (p == "/tmp/l").then(|| (String::from("/x"), MAKER + 1, None));
    let gate = |p: &str| (p == "/tmp/l").then_some(ENOENT);
    let root = OneRoot::new(&|| Unrooted);
    assert_eq!(follow("/tmp/l/y", true, MAKER, &root, &mut 40, link, gate), Err(ENOENT));
}

#[test]
fn a_result_past_255_bytes_is_refused() {
    let long = format!("/{}", "a".repeat(250));
    let t = [("/tmp/l", long.as_str(), MAKER)];
    assert_eq!(run(&t, "/tmp/l/bbbb", true, MAKER), Err(ENAMETOOLONG));
    assert_eq!(run(&t, "/tmp/l", true, MAKER), Ok(long.clone()));
}

#[test]
fn fold_reads_dots_and_never_climbs_above_root() {
    assert_eq!(fold("/a/./b//../c"), "/a/c");
    assert_eq!(fold("/a/../../.."), "/");
    assert_eq!(fold("/"), "/");
    let t = [("/tmp/l", "../../../..", MAKER)];
    assert_eq!(run(&t, "/tmp/l/x", true, MAKER), Ok(String::from("/x")));
}

#[test]
fn the_links_of_one_request_share_one_budget_of_40() {
    let names: Vec<String> = (0..=40).map(|i| format!("/tmp/n{i}")).collect();
    let link = |p: &str| {
        let i = names.iter().position(|n| n == p)?;
        (i < 40).then(|| (names[i + 1].clone(), MAKER, None))
    };
    let (mut hops, root) = (MAX_HOPS, OneRoot::new(&|| Unrooted));
    assert_eq!(
        follow("/tmp/n10", true, MAKER, &root, &mut hops, link, |_| None),
        Ok(names[40].clone())
    );
    assert_eq!(hops, 10);
    assert_eq!(follow("/tmp/n0", true, MAKER, &root, &mut hops, link, |_| None), Err(ELOOP));
}
