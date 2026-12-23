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

//! A FileSystem holder without ForeignExec learns nothing of the guarded
//! trees from any answer that sums, sorts or caps over more than the path it
//! named (NKA-2026-015, NKA-2026-049). The production gate, handlers and
//! store, included by path.

use super::dirstat::dirstat;
use super::reach::reaches;
use super::search::search;
use crate::files_fixture::{put, SEARCH_CONTENT};
use crate::protocol::{Request, HDR_LEN, OP_DIRSTAT, OP_SEARCH};
use crate::store::Store;

const CALLER: u32 = 9;
const SECRET: &str = "pass=Tr0ub4dor&3";

fn guarded_store() -> Store {
    let mut s = Store::new();
    // The guarded trees first, so a walk in store order meets them first.
    for d in ["/linux-home", "/linux-home/0f", "/linux-private", "/linux-private/run1", "/docs"] {
        s.mkdir(d, crate::files_fixture::PID).unwrap();
    }
    put(&mut s, "/docs/a.txt", b"0123456789");
    put(&mut s, "/linux-home/0f/wallet.dat", &[b'w'; 777]);
    put(&mut s, "/linux-home/0f/pass.txt", SECRET.as_bytes());
    put(&mut s, "/linux-private/run1/k", &[b'k'; 31]);
    s
}

fn caller_payload(rest: &[u8]) -> Vec<u8> {
    let mut p = CALLER.to_le_bytes().to_vec();
    p.extend_from_slice(rest);
    p
}

/// The number of hits a content search for `query`, capped at `max`, returns.
fn hits(s: &mut Store, query: &str, max: u32) -> u32 {
    let mut rest = SEARCH_CONTENT.to_le_bytes().to_vec();
    rest.extend_from_slice(&max.to_le_bytes());
    rest.push(query.len() as u8);
    rest.extend_from_slice(query.as_bytes());
    let payload = caller_payload(&rest);
    assert!(reaches(OP_SEARCH, &payload[4..], crate::normalize, || false), "gate refused");
    let req = Request { op: OP_SEARCH, flags: 0, request_id: 1, payload: &payload };
    let rx = search(s, req, CALLER);
    u32::from_le_bytes(rx[HDR_LEN + 4..HDR_LEN + 8].try_into().unwrap())
}

/// The published attack: a decoy that sorts after the guarded trees holds
/// the guess, and a search capped at one hit comes back empty exactly when a
/// guarded file matched first. Returns what the attacker recovers.
fn recover(s: &mut Store) -> String {
    let alphabet: Vec<char> = (0x21u8..0x7f).map(char::from).collect();
    let mut known = String::from("pass=");
    'grow: for _ in 0..SECRET.len() {
        for c in &alphabet {
            let guess = format!("{known}{c}");
            put(s, "/zzz-decoy", guess.as_bytes());
            if hits(s, &guess, 1) == 0 {
                known = guess;
                continue 'grow;
            }
        }
        break;
    }
    known
}

#[test]
fn a_capped_search_does_not_tell_a_decoy_from_a_guarded_hit() {
    let mut s = guarded_store();
    let found = recover(&mut s);
    assert_eq!(found, "pass=", "recovered {found:?} from a guarded file");
    put(&mut s, "/zzz-decoy", b"pass=T");
    assert_eq!(hits(&mut s, "pass=T", 1), 1, "the decoy is the one hit");
}

fn stat_of(s: &mut Store, path: &str) -> (u32, u32, u64) {
    let mut rest = vec![path.len() as u8];
    rest.extend_from_slice(path.as_bytes());
    let payload = caller_payload(&rest);
    assert!(reaches(OP_DIRSTAT, &payload[4..], crate::normalize, || false), "gate refused {path}");
    let req = Request { op: OP_DIRSTAT, flags: 0, request_id: 1, payload: &payload };
    let rx = dirstat(s, req, CALLER);
    let b = &rx[HDR_LEN + 4..];
    (
        u32::from_le_bytes(b[0..4].try_into().unwrap()),
        u32::from_le_bytes(b[4..8].try_into().unwrap()),
        u64::from_le_bytes(b[8..16].try_into().unwrap()),
    )
}

#[test]
fn dirstat_of_the_root_is_the_sum_of_the_visible_trees() {
    let mut s = guarded_store();
    let docs = stat_of(&mut s, "/docs");
    assert_eq!(docs, (1, 0, 10));
    for root in ["/", "//", "/./"] {
        assert_eq!(stat_of(&mut s, root), (1, 1, 10), "{root}");
    }
}

#[test]
fn a_root_listing_spends_none_of_its_budget_on_guarded_names() {
    let s = guarded_store();
    let budget = 1 + "/docs/".len() + 1 + "/docs/a.txt".len();
    let listing = s.list("/", budget, CALLER, false);
    assert_eq!(listing.len(), budget, "a visible name was dropped for a guarded one");
}

#[test]
fn the_recent_files_cap_counts_only_what_it_shows() {
    let mut s = guarded_store();
    s.journal_touch("/docs/a.txt");
    s.journal_touch("/linux-home/0f/pass.txt");
    let listed = s.journal_list(1);
    assert_eq!(listed.iter().map(|(_, p)| *p).collect::<Vec<_>>(), ["/docs/a.txt"]);
}

/// Every op number the protocol defines, read from its source.
fn protocol_ops() -> Vec<u16> {
    let src = include_str!("../../capsule_vfs/src/protocol/types.rs");
    src.lines()
        .filter_map(|l| l.trim().strip_prefix("pub const OP_"))
        .filter_map(|l| l.split_once(": u16 = "))
        .map(|(_, n)| n.trim_end_matches(';').parse().unwrap())
        .collect()
}

#[test]
fn an_op_the_gate_does_not_know_is_refused_whatever_it_names() {
    let known = protocol_ops();
    assert!(known.len() >= 26, "read {} ops", known.len());
    let named =
        caller_payload(&[11, b'/', b'l', b'i', b'n', b'u', b'x', b'-', b'h', b'o', b'm', b'e']);
    for op in (0..=u16::MAX).filter(|op| !known.contains(op)) {
        assert!(!reaches(op, &named[4..], crate::normalize, || false), "unknown op {op} served");
    }
}

#[test]
fn every_protocol_op_has_a_scope_and_every_named_one_yields_its_paths() {
    use super::paths::named;
    use super::scope::{scope, Scope};
    let two = [&super::guard_tests::pair("/a")[..], &super::guard_tests::pair("/b")[..]].concat();
    for op in protocol_ops() {
        match scope(op) {
            None => panic!("op {op} has no scope"),
            Some(Scope::Named | Scope::Subtree) => {
                assert!(named(op, &two)[0].is_some(), "op {op} names a path the gate does not read")
            }
            Some(Scope::Handle | Scope::Whole) => {
                assert_eq!(named(op, &two), [None, None], "op {op} names a path")
            }
        }
    }
}

/// The known residual of NKA-2026-049, kept passing on purpose: usage counts
/// every node, the guarded trees included, so usage minus the visible
/// dirstat of "/" is the guarded totals (store/fdtable/usage.rs). When the
/// guarded trees move to a store of their own, this test flips.
#[test]
fn usage_still_counts_the_guarded_trees() {
    let mut s = guarded_store();
    let (files, bytes, _) = s.usage();
    let (vis_files, vis_dirs, vis_bytes) = stat_of(&mut s, "/");
    assert_eq!(bytes - vis_bytes, (777 + SECRET.len() + 31) as u64);
    assert!(files > vis_files + vis_dirs);
}
