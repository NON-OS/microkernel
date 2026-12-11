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

//! The receipts of the fetch desk: anyone may hand one in, only its own sender
//! and the readers may ask after it, only a sealed hardware receipt is
//! kept, under its send digest, never served to a GET, and let go once
//! carried. Whether it may leave is the kernel (carry.rs takes consent).

use hwreport_seal::{digest, write, Sealed};
use nonos_proof_abi::wire::fetch::{get_body, put_bodies, receipt_bodies, Stage};
use nonos_proof_abi::wire::fetch::{CHUNK_MAX, GET, NOT_RECEIPT, PUT, RECEIPT, STATUS};

use super::fetch_desk_tests::{ask, INDEX, STORE};
use crate::fetch_desk::{Caller, Desk};

const SENDER: Caller = Caller { pid: 21, store: false, index: false };
const OTHER: Caller = Caller { pid: 22, store: false, index: false };
const NOBODY: Caller = Caller { pid: 0, store: false, index: false };

fn bundle(quote: usize) -> Vec<u8> {
    let report = b"NONOS-HWREPORT 1\nbuild c p\nend 2\n";
    let q: Vec<u8> = (0..quote).map(|i| (i * 31) as u8).collect();
    let mut out = vec![0u8; 28 + report.len() + quote];
    let n = write(&Sealed { report, quote: &q }, &mut out).expect("room");
    out.truncate(n);
    out
}

fn hand_in(d: &mut Desk, c: Caller, b: &[u8]) -> (i32, Vec<u8>) {
    let bodies = receipt_bodies(b);
    for body in &bodies[..bodies.len() - 1] {
        assert_eq!(ask(d, c, RECEIPT, body), (0, Vec::new()));
    }
    ask(d, c, RECEIPT, &bodies[bodies.len() - 1])
}

#[test]
fn a_receipt_is_kept_under_its_send_digest_and_let_go_once_carried() {
    for quote in [0, 40, CHUNK_MAX * 2] {
        let b = bundle(quote);
        let want = digest(&b);
        let mut d = Desk::default();
        assert_eq!(hand_in(&mut d, SENDER, &b), (0, want.to_vec()), "{quote}");
        assert_eq!(d.t.as_ref().map(|t| (t.stage, t.receipt)), Some((Stage::Uploading, true)));
        let n = (b.len() as u32).to_le_bytes();
        assert_eq!(ask(&mut d, SENDER, STATUS, &want), (0, [&[1][..], &n].concat()));
        assert_eq!(ask(&mut d, INDEX, STATUS, &want).0, 0, "the readers may ask");
        assert_eq!(ask(&mut d, OTHER, STATUS, &want).0, -1, "a stranger may not");
        assert_eq!(ask(&mut d, INDEX, GET, &get_body(&[0; 32], &want, 0)).0, -16, "never served");
        assert_eq!(ask(&mut d, OTHER, RECEIPT, &receipt_bodies(&b)[0]).0, -16, "one at a time");
        d.finish(Ok(Vec::new()));
        let t = d.t.as_ref().expect("held");
        assert_eq!((t.stage, t.status, t.bytes.len()), (Stage::Held, 0, 0), "sent, not held");
        assert_eq!(ask(&mut d, SENDER, STATUS, &want), (0, [&[3][..], &n].concat()));
        let get = ask(&mut d, INDEX, GET, &get_body(&[0; 32], &want, 0));
        assert_eq!(get.0, -1202, "a GET starts its own download, never the receipt");
        assert!(d.t.as_ref().is_some_and(|t| !t.receipt));
    }
}

#[test]
fn bytes_that_are_not_a_receipt_are_named_and_dropped() {
    let mut cut = bundle(10);
    cut.pop();
    let mut d = Desk::default();
    assert_eq!(hand_in(&mut d, SENDER, &cut), (NOT_RECEIPT, Vec::new()));
    let t = d.t.as_ref().expect("failed");
    assert_eq!((t.stage, t.status, t.bytes.len()), (Stage::Failed, NOT_RECEIPT, 0));
    let mut d = Desk::default();
    assert_eq!(
        hand_in(&mut d, SENDER, b"NONOS-HWREPORT 1\nend 0\n").0,
        NOT_RECEIPT,
        "a bare report"
    );
}

#[test]
fn chunks_come_in_order_from_their_sender_and_failures_carry_away() {
    let b = bundle(CHUNK_MAX * 2);
    let bodies = receipt_bodies(&b);
    let mut d = Desk::default();
    assert_eq!(ask(&mut d, NOBODY, RECEIPT, &bodies[0]).0, -1, "no pid, no receipt");
    assert_eq!(ask(&mut d, SENDER, RECEIPT, &bodies[1]).0, -22, "nothing opened");
    assert_eq!(ask(&mut d, SENDER, RECEIPT, &bodies[0]), (0, Vec::new()));
    assert_eq!(ask(&mut d, OTHER, RECEIPT, &bodies[1]).0, -16, "not its sender");
    assert_eq!(ask(&mut d, SENDER, RECEIPT, &bodies[2]).0, -22, "out of order");
    assert_eq!(ask(&mut d, STORE, PUT, &put_bodies(&[1; 32], &[1; 9])[0]).0, -16);
    assert_eq!(ask(&mut d, SENDER, RECEIPT, &bodies[0]), (0, Vec::new()), "its own, again");
    assert_eq!(ask(&mut d, SENDER, RECEIPT, &bodies[1]), (0, Vec::new()));
    let want = digest(&b);
    assert_eq!(ask(&mut d, SENDER, RECEIPT, &bodies[2]), (0, want.to_vec()));
    d.finish(Err(-1207));
    let t = d.t.as_ref().expect("failed");
    assert_eq!((t.stage, t.status, t.bytes.len()), (Stage::Failed, -1207, 0));
    assert_eq!(ask(&mut d, SENDER, STATUS, &want).0, -1207, "the refusal is named to it");
}
