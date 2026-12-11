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
//! The chain: a seal every SEAL_EVERY records carries the chain before it;
//! a log ending in a seal refuses any one byte changed; a record out of
//! order or back in time is refused.

mod common;

use nonos_eventlog::*;

fn log_of(n: u64) -> LogWriter {
    let events = common::every_kind();
    let mut w = LogWriter::new(common::HEADER);
    for i in 0..n {
        w.append(i * 3, &events[i as usize % events.len()]).unwrap();
    }
    w
}

fn read_all(bytes: &[u8]) -> Result<Vec<RecordHead>, LogError> {
    LogReader::new(bytes)?.map(|r| r.map(|r| r.head)).collect()
}

#[test]
fn a_seal_follows_every_stretch_and_holds_the_chain_before_it() {
    let w = log_of(SEAL_EVERY * 2);
    let mut reader = LogReader::new(w.bytes()).unwrap();
    let mut seals = Vec::new();
    while let Some(r) = reader.next() {
        let r = r.unwrap();
        if let Event::Seal(hash) = r.event().unwrap() {
            seals.push(r.head.seq);
            assert_ne!(hash, reader.chain_so_far().bytes(), "the seal is folded in after");
        }
    }
    assert_eq!(seals, vec![SEAL_EVERY, SEAL_EVERY * 2 + 1]);
    assert_eq!(reader.chain_so_far().bytes(), w.chain());
}

#[test]
fn any_byte_changed_before_the_last_seal_is_refused() {
    let mut w = log_of(40);
    w.seal().unwrap();
    let good = w.bytes().to_vec();
    assert!(read_all(&good).is_ok());
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] ^= 0x01;
        assert!(read_all(&bad).is_err(), "byte {i} flipped was read");
    }
}

#[test]
fn a_record_cut_short_is_refused() {
    let w = log_of(3);
    let bytes = w.bytes();
    assert_eq!(read_all(&bytes[..bytes.len() - 1]), Err(LogError::Truncated));
    assert_eq!(read_all(&bytes[..HEADER_LEN - 1]), Err(LogError::Truncated));
}

#[test]
fn time_never_runs_back_and_sequence_never_skips() {
    let mut w = LogWriter::new(common::HEADER);
    let e = common::every_kind()[6];
    w.append(500, &e).unwrap();
    w.append(200, &e).unwrap();
    let heads = read_all(w.bytes()).unwrap();
    assert_eq!(heads[1].t_ms, 500, "an earlier time is raised to the last");
    let mut bytes = w.bytes().to_vec();
    let second = HEADER_LEN + RECORD_HEAD_LEN + heads[0].len as usize;
    bytes[second] = 5;
    assert_eq!(read_all(&bytes), Err(LogError::SeqGap));
    let mut bytes = w.bytes().to_vec();
    bytes[second + 8..second + 16].copy_from_slice(&100u64.to_le_bytes());
    assert_eq!(read_all(&bytes), Err(LogError::TimeBackwards));
}

#[test]
fn a_seal_or_a_fork_is_never_the_callers_to_append() {
    let mut w = LogWriter::new(common::HEADER);
    assert_eq!(w.append(1, &Event::Seal([0; 32])), Err(LogError::Misplaced));
    let fork = Fork { parent: [1; 16], parent_seq: 0, parent_chain: [0; 32] };
    assert_eq!(w.append(1, &Event::Fork(fork)), Err(LogError::Misplaced));
}
