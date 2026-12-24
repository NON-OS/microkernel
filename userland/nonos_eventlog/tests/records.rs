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
//! Every kind written and read back is the same event, its kind number is
//! those of the registry, its source is the high byte of the kind, and a body has one
//! encoding: a byte more, a byte less or a flag that is neither 0 nor 1 is
//! refused.

mod common;

use nonos_eventlog::*;

#[test]
fn every_kind_reads_back_as_written() {
    let mut w = LogWriter::new(common::HEADER);
    let events = common::every_kind();
    for (i, e) in events.iter().enumerate() {
        assert_eq!(w.append(100 + i as u64, e).unwrap(), i as u64);
    }
    let reader = LogReader::new(w.bytes()).unwrap();
    assert_eq!(reader.header, common::HEADER);
    let back: Vec<_> = reader.map(|r| r.unwrap()).collect();
    assert_eq!(back.len(), events.len());
    for (r, e) in back.iter().zip(&events) {
        assert_eq!(r.event().unwrap(), *e);
        assert_eq!(r.head.kind, e.kind_number());
        assert_eq!(Some(r.head.source), source_of(r.head.kind).map(|s| s as u16));
    }
}

#[test]
fn every_registry_kind_but_the_logs_own_has_a_sample() {
    let sampled: Vec<u16> = common::every_kind().iter().map(|e| e.kind_number()).collect();
    for k in KINDS {
        // The log's own, and the v1 box run, which is read and never written.
        let own = matches!(k, Kind::Seal | Kind::Fork | Kind::BoxRun);
        assert_eq!(sampled.contains(&(k as u16)), !own, "{k:?}");
        assert_eq!(Kind::from_u16(k as u16), Some(k));
    }
}

#[test]
fn a_body_has_one_encoding() {
    for e in common::every_kind() {
        let mut body = Vec::new();
        e.encode_body(&mut body).unwrap();
        let mut longer = body.clone();
        longer.push(0);
        assert_eq!(Event::decode(e.kind_number(), &longer), Err(LogError::TrailingBytes));
        let shorter = &body[..body.len() - 1];
        assert!(Event::decode(e.kind_number(), shorter).is_err(), "{e:?}");
    }
}

#[test]
fn a_flag_or_a_closed_value_out_of_range_is_refused() {
    let e = Event::TaskClose(TaskClose { task: 1, agent: 1, outcome: Outcome::Done });
    let mut body = Vec::new();
    e.encode_body(&mut body).unwrap();
    let last = body.len() - 1;
    body[last] = 4;
    assert_eq!(Event::decode(e.kind_number(), &body), Err(LogError::BadValue));
    let mut load = Vec::new();
    Event::ComputeLoad(ComputeLoad { busy_permille: 1000, processes: 1, mem_kb: 1 })
        .encode_body(&mut load)
        .unwrap();
    load[..2].copy_from_slice(&1001u16.to_le_bytes());
    assert_eq!(Event::decode(Kind::ComputeLoad as u16, &load), Err(LogError::BadValue));
}

#[test]
fn text_past_the_limit_is_refused_before_anything_is_written() {
    let long = "x".repeat(MAX_TEXT + 1);
    let mut w = LogWriter::new(common::HEADER);
    let e = Event::Message(Message { inbound: true, peer: [0; 32], digest: [0; 32], text: &long });
    assert_eq!(w.append(1, &e), Err(LogError::TextTooLong));
    assert_eq!(w.bytes().len(), HEADER_LEN);
    assert!(w.is_empty());
}

#[test]
fn an_unknown_kind_is_kept_whole_and_not_written_again() {
    let e = Event::decode(0x0999, b"later").unwrap();
    assert_eq!(e, Event::Unknown { kind: 0x0999, body: b"later" });
    assert_eq!(e.kind(), None);
    let mut w = LogWriter::new(common::HEADER);
    assert_eq!(w.append(1, &e), Err(LogError::Misplaced));
}

#[test]
fn a_receipt_carries_its_admission_kind_exactly_and_no_other() {
    for (byte, admission) in [
        (1, Admission::Vendor),
        (2, Admission::PathOnly),
        (3, Admission::DeveloperRoot),
        (4, Admission::LocalBuild),
    ] {
        let mut body = [7u8; 65].to_vec();
        body[64] = byte;
        let read = Event::decode(Kind::Receipt as u16, &body);
        let want = Receipt { id: [7; 32], elf_digest: [7; 32], admission };
        assert_eq!(read, Ok(Event::Receipt(want)), "kind {byte}");
    }
    for byte in [0u8, 5, 0xFF] {
        let mut body = [7u8; 65].to_vec();
        body[64] = byte;
        assert_eq!(Event::decode(Kind::Receipt as u16, &body), Err(LogError::BadValue), "{byte}");
    }
}

/// A box run of BOX REPORT v1 (kind 0x0304), from a log written before the
/// memory kind, reads with its nine counts and no memory refusal, and
/// nothing writes that kind any more.
#[test]
fn a_v1_box_run_reads_with_no_memory_refusal() {
    let mut body = vec![1u8];
    body.extend_from_slice(&3u32.to_le_bytes());
    for n in 1..=9u32 {
        body.extend_from_slice(&n.to_le_bytes());
    }
    body.extend_from_slice(&[4; 32]);
    body.extend_from_slice(&6u16.to_le_bytes());
    body.extend_from_slice(b"strict");
    let Ok(Event::BoxRun(b)) = Event::decode(Kind::BoxRun as u16, &body) else {
        panic!("a v1 box run");
    };
    assert_eq!(b.refused, [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);
    assert_eq!((b.started, b.exit, b.preset), (true, 3, "strict"));
    assert_eq!(Event::BoxRun(b).kind_number(), Kind::BoxRunV2 as u16, "written as v2");
    // The same body read as v2 lacks its tenth count.
    assert!(Event::decode(Kind::BoxRunV2 as u16, &body).is_err());
}
