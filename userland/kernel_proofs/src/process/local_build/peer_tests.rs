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

//! The peer list: the file service alone, asked first at every way a
//! process names another.

use super::{at, body, CHECK, HELD, INBOX, LOOKUP, PEERS, REGISTER, SEND, TO_PID};

#[test]
fn the_local_peer_list_is_the_file_service_alone() {
    assert!(PEERS.contains("pub(crate) const LOCAL_PEERS: &[&str] = &[\"vfs_pool\"];"));
}

#[test]
fn every_way_to_name_a_peer_asks_the_mark_first() {
    // By name: the mark decides before any other rule does.
    let by_name = body(CHECK, "pub fn caller_may_reach(");
    assert!(at(by_name, "peers_local::held_from(target)") < at(by_name, "reaches(target,"));
    let held = body(HELD, "pub(super) fn held_from(");
    assert!(held.contains("is_some_and(crate::process::is_local_build)"));
    assert!(held.contains("!LOCAL_PEERS.contains(&target)"));
    // The list a process is held to: the mark, then its name.
    let peers = body(HELD, "pub(crate) fn caller_peers(");
    assert!(at(peers, "is_local_build(group)") < at(peers, "peers_of(&name)"));
    // By pid: held to the same list, through the check a reply also takes,
    // and then to the signed list (INT-2026-001).
    assert!(body(INBOX, "pub fn caller_may_reach_pid(").contains("caller_may_answer_pid(dest)"));
    assert!(body(INBOX, "pub fn caller_may_answer_pid(").contains("caller_peers()"));
    assert!(TO_PID.contains("caller_may_reach_pid(dest_pid as u32)"));
    // Every addressed send passes the name check.
    assert!(body(SEND, "pub(super) fn as_addressed(").contains("caller_may_reach(target)"));
    // A lookup answers only names on the list, before the registry is asked.
    let lookup = body(LOOKUP, "pub fn sys_service_lookup(");
    let gate = at(lookup, "caller_peers().is_some_and(|peers| !peers.contains(&name))");
    assert!(gate < at(lookup, "lookup_service(name)"));
    // A program this machine built registers nothing.
    let register = body(REGISTER, "pub fn sys_service_register(");
    assert!(at(register, "is_local_build(") < at(register, "register_endpoint("));
}
