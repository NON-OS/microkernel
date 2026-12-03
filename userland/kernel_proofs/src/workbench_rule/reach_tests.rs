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

//! The send decision with the registry's answers in hand: what a member
//! reaches, and that nothing reaches a stopped workbench.

use super::rule::record::{allow, revoke, Record};
use super::rule::send::{may_reach, may_send};

const NET_SOCKETS: u32 = 4104;
const DESKTOP_SHELL: u32 = 4001;

fn allowing(ports: &[u32]) -> Record {
    ports.iter().fold(Record::fresh(), |r, &p| allow(r, p).unwrap())
}

#[test]
fn outside_every_workbench_the_rule_says_nothing() {
    assert!(may_reach(None, None, None, None, &[]));
    assert!(may_reach(None, None, None, None, &[DESKTOP_SHELL]));
}

#[test]
fn a_member_reaches_its_own_workbench() {
    let r = Record::fresh();
    assert!(may_reach(Some(7), Some(7), Some(&r), Some(&r), &[]));
}

#[test]
fn a_member_reaches_outside_only_on_its_list() {
    let r = allowing(&[NET_SOCKETS]);
    assert!(may_reach(Some(7), None, Some(&r), None, &[NET_SOCKETS]));
    assert!(!may_reach(Some(7), None, Some(&r), None, &[DESKTOP_SHELL]));
    assert!(!may_reach(Some(7), None, Some(&r), None, &[]));
    // Any port the receiver serves is enough: one inbox reads them all.
    assert!(may_reach(Some(7), None, Some(&r), None, &[DESKTOP_SHELL, NET_SOCKETS]));
    // Port 0 is never on a list, so a process serving nothing is unreachable.
    assert!(!may_reach(Some(7), None, Some(&r), None, &[0]));
}

#[test]
fn a_member_reaches_no_other_workbench_unless_listed() {
    let a = Record::fresh();
    let b = Record::fresh();
    assert!(!may_reach(Some(7), Some(8), Some(&a), Some(&b), &[NET_SOCKETS]));
    let listed = allowing(&[NET_SOCKETS]);
    assert!(may_reach(Some(7), Some(8), Some(&listed), Some(&b), &[NET_SOCKETS]));
}

#[test]
fn a_sender_whose_record_is_gone_reaches_only_its_own_label() {
    assert!(!may_reach(Some(7), None, None, None, &[NET_SOCKETS]));
}

#[test]
fn nothing_reaches_a_revoked_or_vanished_workbench() {
    let dead = revoke(Record::fresh());
    assert!(!may_reach(None, Some(8), None, Some(&dead), &[]));
    assert!(!may_reach(Some(8), Some(8), Some(&dead), Some(&dead), &[]));
    assert!(!may_reach(None, Some(8), None, None, &[]));
    // Not even a sender that would otherwise reach it.
    let r = allowing(&[NET_SOCKETS]);
    assert!(!may_reach(Some(7), Some(8), Some(&r), Some(&dead), &[NET_SOCKETS]));
}

#[test]
fn may_reach_is_may_send_over_the_registry_answers() {
    let list = allowing(&[NET_SOCKETS]);
    let dead = revoke(Record::fresh());
    let recs = [None, Some(Record::fresh()), Some(list), Some(dead)];
    let labels = [None, Some(7u64), Some(8u64)];
    for &from in &labels {
        for &to in &labels {
            for fr in &recs {
                for tr in &recs {
                    for ports in [&[][..], &[NET_SOCKETS][..], &[DESKTOP_SHELL][..]] {
                        let revoked = to.is_some() && tr.is_none_or(|r| r.revoked);
                        let allowed = from.is_some()
                            && fr.is_some_and(|r| {
                                ports.iter().any(|&p| super::rule::record::allows(&r, p))
                            });
                        assert_eq!(
                            may_reach(from, to, fr.as_ref(), tr.as_ref(), ports),
                            may_send(from, to, allowed, revoked),
                        );
                    }
                }
            }
        }
    }
}
