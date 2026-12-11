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
//! A poll of a waiting publish with the kernel call stood in: only the
//! asker polls, only an approval of exactly the asked digest and nonce
//! seals, it seals the kept proposal, and any other answer signs nothing.

use devkey_proofs::flow::{ask, done, Done, EINPROGRESS};
use devkey_proofs::pending::Pending;

const SUM: Option<(&str, &str, [u8; 32])> = Some(("app", "app-0011223344556677", [9; 32]));

fn asked(t: &mut Pending, pid: u32, ticket: u64) -> Result<u64, i32> {
    ask(t, pid, b"kept", SUM, b"app", [4; 16], 1_000, |_, _, _, _| Ok(ticket))
}

#[test]
fn only_the_asker_polls_and_only_an_approval_seals_the_kept_proposal() {
    let mut t = Pending::new();
    asked(&mut t, 7, 5).unwrap();
    let never = |_: &[u8]| -> Option<Vec<u8>> { panic!("sealed without approval") };
    assert!(matches!(done(&mut t, 8, 5, |_, _, _| 0, never), Err(-13)), "another pid");
    assert!(t.find(5).is_some(), "a foreign poll leaves the ask");
    assert!(matches!(done(&mut t, 7, 5, |_, _, _| EINPROGRESS, never), Ok(Done::Pending)));
    let mut bound = None;
    let apply = |k: u64, d: &[u8; 32], n: &[u8; 16]| {
        bound = Some((k, *d, *n));
        0
    };
    let sealed = done(&mut t, 7, 5, apply, |doc| Some(doc.to_vec()));
    assert!(matches!(sealed, Ok(Done::Sealed(ref b)) if b == b"kept"));
    assert_eq!(bound, Some((5, [9; 32], [4; 16])), "applied for exactly what was asked");
    assert!(matches!(done(&mut t, 7, 5, |_, _, _| 0, never), Err(-2)), "answered once");
}

#[test]
fn a_decline_or_lapse_drops_the_ask_and_signs_nothing() {
    let never = |_: &[u8]| -> Option<Vec<u8>> { panic!("sealed without approval") };
    for (rc, want) in [(-13i64, -13), (-2, -2), (-5, -13)] {
        let mut t = Pending::new();
        asked(&mut t, 7, 5).unwrap();
        assert!(matches!(done(&mut t, 7, 5, |_, _, _| rc, never), Err(e) if e == want), "{rc}");
        assert!(t.find(5).is_none());
    }
}
