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

//! A child fork made but the family never adopts, because its copy or its
//! start failed, is ended there (call/spawn/fork_child.rs): its pages go with
//! it rather than staying with a process nothing serves.

const FORK: &str = include_str!("../../../capsule_linux/src/linux/call/spawn/fork_child.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn a_child_whose_copy_fails_is_ended() {
    let f = flat(FORK);
    assert!(f.contains("if!copy_spans(guest,child){returnErr(unmade(child));}"), "the copy");
}

#[test]
fn a_child_that_does_not_start_is_ended() {
    let f = flat(FORK);
    assert!(f.contains("guest.forked.pop();returnErr(unmade(child));"), "the resume");
}

#[test]
fn ending_it_kills_it_and_answers_enomem() {
    let f = flat(FORK);
    assert!(f.contains("fnunmade(child:u32)->u64{let_=mk_kill(u64::from(child),u64::from(SIGKILL));errno::fail(errno::ENOMEM)}"));
    // Only before a child exists: the box's ceiling refused the copy, or the
    // kernel refused the fork.
    assert_eq!(f.matches("returnErr(errno::fail(errno::ENOMEM));").count(), 2);
}
