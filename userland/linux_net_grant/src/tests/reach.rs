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

//! Where a grant reaches: a box only its destinations, a policy anywhere on
//! its network, and a sender with neither Network nor a grant nowhere.

use nonos_linux_policy::mask::NET_ANON;

use super::{boxed, family, policy, Kernel, PID};
use crate::{by_box, decide, names_destinations, Ask, Grant, Grants, Refusal};

#[test]
fn a_box_is_read_from_the_kernels_argv_and_carries_its_destinations() {
    let Ok(Grant::Boxed { dests }) =
        by_box(PID, &boxed(b"allow:/tmp/o,net:example.com:443,net:10.0.0.1:80"))
    else {
        panic!("a box with destinations is granted")
    };
    assert!(!dests.is_empty());
    assert_eq!(by_box(PID, &boxed(b"allow:/tmp/o")), Err(Refusal::NoBox), "no destination");
    assert_eq!(by_box(PID, &boxed(b"strict")), Err(Refusal::NoBox));
    let mut k = boxed(b"allow:net:x:1");
    k.argv = Some(b"linux\0curl\0--box\0allow:net:x:1".to_vec());
    assert_eq!(by_box(PID, &k), Err(Refusal::NoBox), "a --box later is the program's");
    k.argv = None;
    assert_eq!(by_box(PID, &k), Err(Refusal::NoBox));
    assert!(names_destinations(b"linux\0--box-key=ab\0--box\0allow:net:a:1"));
}

#[test]
fn a_box_grant_reaches_its_destinations_and_nothing_else() {
    let k = boxed(b"allow:net:Example.com:443,net:10.0.0.1:80");
    let (grant, g) = decide(PID, Ask::Box, &k).unwrap();
    let mut grants = Grants::new();
    grants.insert(PID, g, grant).unwrap();
    assert!(grants.may_reach(PID, b"example.com", 443, &k));
    assert!(grants.may_reach(PID, b"EXAMPLE.COM.", 443, &k), "as the personality matches names");
    assert!(grants.may_reach(PID, b"10.0.0.1", 80, &k));
    assert!(!grants.may_reach(PID, b"example.com", 80, &k), "another port");
    assert!(!grants.may_reach(PID, b"10.0.0.2", 80, &k), "another address");
    assert!(!grants.may_reach(PID, b"evil.example", 443, &k), "another name");
}

#[test]
fn a_policy_grant_reaches_anywhere_over_the_network_it_is_carried_on() {
    let p = policy(NET_ANON);
    let k = family(&p);
    let mut grants = Grants::new();
    let (grant, g) = decide(PID, Ask::Policy(&p), &k).unwrap();
    grants.insert(PID, g, grant).unwrap();
    assert!(grants.may_reach(PID, b"anything.example", 1, &k));
}

#[test]
fn a_sender_without_network_or_a_grant_is_not_served() {
    let mut grants = Grants::new();
    let mut k = Kernel::default();
    assert!(!grants.admits(PID, &k));
    assert!(!grants.may_reach(PID, b"example.com", 443, &k));
    k.network.insert(PID);
    assert!(grants.admits(PID, &k), "a Network holder is served as always");
    assert!(grants.may_reach(PID, b"example.com", 443, &k));
}
