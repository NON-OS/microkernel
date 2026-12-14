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
//! The receipt quoted at publish (ADR 0003) leaves the keyring only after
//! the person approved the publish that names it, to its asker, once; a
//! refusal, a withdrawal, a stale ask, another anchor 3 or another asker
//! gets nothing, and the shipping handler follows the same steps.

use devkey_proofs::kept::KeptTable;
use devkey_proofs::pending::{SLOTS, STALE_MS};

const QUOTE: &str = include_str!("../../capsule_keyring/src/devkey/quote.rs");
const ASKED: &str = include_str!("../../capsule_keyring/src/devkey/handle_publish.rs");
const HANDLE: &str = include_str!("../../capsule_keyring/src/devkey/handle.rs");
const H: [u8; 32] = [7; 32];

fn held(pid: u32) -> KeptTable {
    let mut k = KeptTable::new();
    assert!(k.put(pid, H, b"quoted receipt".to_vec(), 0));
    k
}

#[test]
fn an_approved_receipt_is_handed_to_its_asker_once() {
    let mut k = held(20);
    assert_eq!(k.take(20, 1), None, "held, not asked");
    assert!(k.matches(20, Some(H), 1));
    k.asked(20, 5, 1);
    assert_eq!(k.take(20, 2), None, "asked, not answered");
    k.answered(5, true, 3);
    assert_eq!(k.take(21, 4), None, "another asker");
    assert_eq!(k.take(20, 4), Some(b"quoted receipt".to_vec()));
    assert_eq!(k.take(20, 4), None, "a second take");
}

#[test]
fn a_refusal_a_withdrawal_or_another_ticket_leaves_nothing() {
    for (answer, approved) in [(5, false), (6, true), (6, false)] {
        let mut k = held(20);
        assert!(k.matches(20, Some(H), 1));
        k.asked(20, 5, 1);
        k.answered(answer, approved, 2);
        assert_eq!(k.take(20, 3), None, "ticket {answer} approved {approved}");
    }
    let mut k = held(20);
    k.answered(0, true, 1);
    assert_eq!(k.take(20, 1), None, "never asked, never approved");
}

#[test]
fn another_anchor_wipes_the_kept_receipt_and_asks_without_the_quote() {
    for anchor in [Some([8; 32]), None] {
        let mut k = held(20);
        assert!(!k.matches(20, anchor, 1));
        assert!(!k.matches(20, Some(H), 1), "it is gone");
    }
    let mut k = held(20);
    assert!(!k.matches(21, Some(H), 1), "another asker holds none");
    assert!(k.matches(20, Some(H), 1));
    k.asked(20, 5, 1);
    assert!(!k.matches(20, Some(H), 1), "asked once only");
}

#[test]
fn a_stale_receipt_is_wiped_and_a_full_table_refuses() {
    let mut k = held(20);
    assert!(!k.matches(20, Some(H), STALE_MS + 1));
    let mut k = held(20);
    assert!(k.matches(20, Some(H), 1));
    k.asked(20, 5, 1);
    k.answered(5, true, 2);
    assert_eq!(k.take(20, STALE_MS + 3), None, "an approval not taken in time");
    let mut k = KeptTable::new();
    for pid in 0..SLOTS as u32 {
        assert!(k.put(pid, H, vec![1], 0));
    }
    assert!(!k.put(99, H, vec![1], 1), "every slot taken");
    assert!(k.put(0, H, vec![2], 1), "an asker replaces its own");
    assert!(k.put(99, H, vec![1], STALE_MS + 1), "the stale make room");
}

#[test]
fn the_handler_answers_a_hash_and_follows_each_answer() {
    assert!(QUOTE.contains("encode_response(seq, 0, &hash)"), "64 answers 32 bytes");
    assert!(!QUOTE.contains("encode_response(seq, 0, doc") && !QUOTE.contains("&doc)"));
    assert!(QUOTE.contains("None => encode_response(seq, EACCES, &[]),"));
    assert!(ASKED.contains("let quoted = table::kept(|k| k.matches(w.pid, anchor, now));"));
    assert!(ASKED.contains("table::kept(|k| k.answered(ticket, sealed, at));"));
    assert!(ASKED.contains("table::kept(|k| k.answered(ticket, false, at));"));
    assert!(HANDLE.contains("Body::Quoted => return taken(req.seq, sender),"));
}
