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

//! The NTGE codec: every kind round-trips, every malformed body is refused,
//! and a log with any one byte changed does not read back as the same log.

use agent_graph::event::{read_log, Event, Log, Record, Spent, Verdict, What, Why, HEAD_LEN};
use agent_graph::Unit;

use crate::fixture::{bytes, graph, shipping};

fn every_kind() -> Vec<Event> {
    let h = [3u8; 32];
    vec![
        Event::Sealed { root: h },
        Event::Approved { root: h, key: [4; 32] },
        Event::Ready,
        Event::Attempt { base: h, box_hash: [5; 32] },
        Event::Refused { what: What::Write, path: b"/tmp/wt/tests/sealed/test_add.py".to_vec() },
        Event::Refused { what: What::Other, path: Vec::new() },
        Event::Tested {
            tree: h,
            sealed_passed: 1,
            sealed_failed: 2,
            added_passed: 3,
            added_failed: 4,
        },
        Event::Reviewed { diff: h, verdict: Verdict::Reject },
        Event::Merged { tree: h },
        Event::Rewound { tree: h, why: Why::Stuck },
        Event::Repeat { diff: h },
        Event::Exhausted { spent: Spent::Unit(Unit::Wall) },
        Event::Exhausted { spent: Spent::Loop },
        Event::Blocked { dep: 9 },
        Event::Spend { amount: u64::MAX, recipient: h, granted: false },
        Event::Used { tokens: 1, wall_ms: 2 },
        Event::Example { hash: h },
        Event::Shipped { tree: h, package: [6; 32] },
    ]
}

#[test]
fn every_kind_round_trips() {
    let mut log = Log::new([1; 32]);
    for e in every_kind() {
        let r = log.append(2, 3, e);
        let b = r.bytes();
        assert_eq!(Record::read(&b), Ok((r, b.len())));
    }
    let kinds: Vec<u8> = every_kind().iter().map(Event::kind).collect();
    assert!((1..=16).all(|k| kinds.contains(&k)));
}

fn with_body(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; HEAD_LEN];
    b[40] = kind;
    b[45..47].copy_from_slice(&(body.len() as u16).to_be_bytes());
    b.extend_from_slice(body);
    b
}

#[test]
fn malformed_records_are_refused() {
    let cases: &[(u8, &[u8], &str)] = &[
        (0, b"", "the event kind is not one NTGE v1 has"),
        (17, b"", "the event kind is not one NTGE v1 has"),
        (1, &[0; 31], "an event body is too short"),
        (1, &[0; 33], "an event body is too long"),
        (3, &[0], "an event body is too long"),
        (5, &[9], "a refused event names write, network, exec or other"),
        (5, &[1; 257], "a refused event's path is at most 255 bytes"),
        (7, &[0; 33], "a verdict is approve or reject"),
        (9, &[0; 33], "a rewind is red, rejected, outside or stuck"),
        (11, &[6], "an exhausted event names a unit or the loop guard"),
        (11, &[0], "an exhausted event names a unit or the loop guard"),
        (13, &[0; 41], "a spend is granted or refused"),
    ];
    for (kind, body, why) in cases {
        assert_eq!(Record::read(&with_body(*kind, body)).err(), Some(*why), "kind {kind}");
    }
    assert_eq!(Record::read(&[0; HEAD_LEN - 1]).err(), Some("a record is cut short in its header"));
    let mut cut = with_body(1, &[0; 32]);
    cut.pop();
    assert_eq!(Record::read(&cut).err(), Some("a record is cut short in its body"));
}

#[test]
fn a_log_reads_back_whole() {
    let g = graph();
    let records = shipping(&g);
    let head = records[0].prev;
    assert_eq!(read_log(head, &bytes(&records)), Ok(records));
}

#[test]
fn any_flipped_byte_changes_what_the_log_says() {
    let g = graph();
    let records = shipping(&g);
    let whole = bytes(&records);
    let head = records[0].prev;
    for i in 0..whole.len() {
        let mut b = whole.clone();
        b[i] ^= 0x01;
        assert_ne!(read_log(head, &b).as_ref(), Ok(&records), "byte {i}");
    }
}

#[test]
fn records_out_of_order_or_off_the_chain_are_refused() {
    let g = graph();
    let records = shipping(&g);
    let head = records[0].prev;
    let swapped = bytes(&[records[1].clone(), records[0].clone()]);
    assert_eq!(read_log(head, &swapped), Err((0, "a record is out of sequence")));
    assert_eq!(
        read_log([0; 32], &bytes(&records)),
        Err((0, "a record does not follow the one before it"))
    );
    let dropped = bytes(&[records[0].clone(), records[2].clone()]);
    assert_eq!(read_log(head, &dropped), Err((1, "a record is out of sequence")));
}
