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
//! A publish in its two steps with the kernel calls stood in: the release
//! number the strip shows, the bounded table of waiting publishes, and the
//! rule that only the asker polls and only an approval seals, and seals the
//! proposal kept for the ticket.

use devkey_proofs::flow::ask;
use devkey_proofs::pending::{Entry, Pending, SLOTS, STALE_MS};
use devkey_proofs::release::release_number;

const SUM: Option<(&str, &str, [u8; 32])> = Some(("app", "app-0011223344556677", [9; 32]));

fn asked(t: &mut Pending, pid: u32, ticket: u64, now: u64) -> Result<u64, i32> {
    ask(t, pid, b"kept", SUM, b"app", [4; 16], now, |_, _, _, _| Ok(ticket))
}

#[test]
fn the_release_number_is_the_hex_after_the_app_name() {
    assert_eq!(release_number("app", "app-0011223344556677"), Some(0x0011_2233_4455_6677));
    for bad in [
        "app-001122334455667",
        "app-00112233445566778",
        "app-0011223344556G77",
        "app_0011223344556677",
        "other-0011223344556677",
        "app-0011223344556A77",
    ] {
        assert_eq!(release_number("app", bad), None, "{bad}");
    }
}

#[test]
fn an_ask_hands_the_kernel_the_digest_nonce_release_and_app() {
    let mut t = Pending::new();
    let mut seen = None;
    let got = ask(&mut t, 7, b"kept", SUM, b"app", [4; 16], 1_000, |d, n, r, a| {
        seen = Some((*d, *n, r, a.to_vec()));
        Ok(3)
    });
    assert_eq!(got, Ok(3));
    assert_eq!(seen, Some(([9; 32], [4; 16], 0x0011_2233_4455_6677, b"app".to_vec())));
    assert_eq!(t.find(3).map(|e| (e.pid, e.proposal.clone())), Some((7, b"kept".to_vec())));
}

#[test]
fn a_proposal_or_release_that_does_not_read_never_reaches_the_kernel() {
    let mut t = Pending::new();
    let mut asked_kernel = false;
    let r = ask(&mut t, 7, b"x", None, b"app", [0; 16], 1_000, |_, _, _, _| {
        asked_kernel = true;
        Ok(1)
    });
    assert_eq!(r, Err(-22));
    let odd = Some(("app", "app-1", [0; 32]));
    let r = ask(&mut t, 7, b"x", odd, b"app", [0; 16], 1_000, |_, _, _, _| {
        asked_kernel = true;
        Ok(1)
    });
    assert_eq!((r, asked_kernel), (Err(-22), false));
    let r = ask(&mut t, 7, b"x", SUM, b"app", [0; 16], 1_000, |_, _, _, _| Err(-19));
    assert_eq!(r, Err(-19), "no strip to ask on");
    assert!(t.find(1).is_none());
}

#[test]
fn a_full_table_of_fresh_asks_is_busy_and_the_kernel_is_not_asked_again() {
    let mut t = Pending::new();
    for i in 0..SLOTS as u64 {
        assert_eq!(asked(&mut t, 20 + i as u32, i, 10_000), Ok(i), "one ask an asker");
    }
    let mut kernel = 0;
    let r = ask(&mut t, 8, b"kept", SUM, b"app", [4; 16], 10_000 + STALE_MS, |_, _, _, _| {
        kernel += 1;
        Ok(9)
    });
    assert_eq!((r, kernel), (Err(-16), 0), "all four stand, nothing new is asked");
    assert!((0..SLOTS as u64).all(|i| t.find(i).is_some()));
}

#[test]
fn a_full_table_of_stale_asks_is_emptied_by_age_alone() {
    let mut t = Pending::new();
    for i in 0..SLOTS as u64 {
        assert_eq!(asked(&mut t, 20 + i as u32, i, 10_000), Ok(i), "one ask an asker");
    }
    let r = asked(&mut t, 8, 9, 10_001 + STALE_MS);
    assert_eq!(r, Ok(9), "older than the strip holds a code, so dropped");
    assert!((0..SLOTS as u64).all(|i| t.find(i).is_none()));
    assert_eq!(t.find(9).map(|e| (e.pid, e.at_ms)), Some((8, 10_001 + STALE_MS)));
    t.sweep(u64::MAX);
    assert!(t.find(9).is_none());
    let e = Entry {
        ticket: 1,
        pid: 1,
        proposal: Vec::new(),
        digest: [0; 32],
        nonce: [0; 16],
        app: Vec::new(),
        at_ms: 0,
    };
    assert!(t.put(e));
}
