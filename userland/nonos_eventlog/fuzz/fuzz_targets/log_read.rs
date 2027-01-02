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

//! Any bytes as an event log read back from disk, by the reader that walks it
//! and by the checker that proves it as it grows. Neither panics. Records
//! taken run in sequence from zero, never back in time, each body inside the
//! log, and every known event writes back to the body it was read from, save
//! a box run of v1, which is read and never written. The
//! checker proves through the last seal the reader takes, whether it is fed
//! the log whole or a prefix first. The first byte picks a header written well
//! formed, record heads renumbered in order, and a seal over the chain
//! appended, so mutations reach the checks behind each of those.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_eventlog::{
    source_of, Chain, Checker, Event, Kind, LogHeader, LogReader, RecordHead, HEADER_LEN,
    RECORD_HEAD_LEN,
};

fn shape(data: &[u8]) -> Vec<u8> {
    let Some((&mode, rest)) = data.split_first() else { return Vec::new() };
    let mut log = Vec::new();
    if mode & 1 != 0 {
        let mut id = [0u8; 16];
        id.iter_mut().zip(rest).for_each(|(d, s)| *d = *s);
        LogHeader { log_id: id, start_ms: 0 }.encode(&mut log);
    }
    log.extend_from_slice(rest);
    if mode & 2 == 0 || log.len() < HEADER_LEN {
        return log;
    }
    let mut chain = Chain::start(&log[..HEADER_LEN]);
    let (mut at, mut seq, mut t) = (HEADER_LEN, 0u64, 0u64);
    while let Some(h) = log.get(at..at + RECORD_HEAD_LEN) {
        let Ok(mut head) = RecordHead::decode(h) else { break };
        let end = at + RECORD_HEAD_LEN + head.len as usize;
        if end > log.len() {
            break;
        }
        (head.seq, head.t_ms) = (seq, head.t_ms.max(t));
        head.source = source_of(head.kind).map_or(head.source, |s| s as u16);
        log[at..at + RECORD_HEAD_LEN].copy_from_slice(&head.to_bytes());
        chain.fold(&log[at..end]);
        (at, seq, t) = (end, seq + 1, head.t_ms);
    }
    log.truncate(at);
    if mode & 4 != 0 {
        let seal = Event::Seal(chain.bytes());
        let mut body = Vec::new();
        seal.encode_body(&mut body).expect("a seal encodes");
        let len = body.len() as u32;
        RecordHead { seq, t_ms: t, kind: seal.kind_number(), source: 0, len }.encode(&mut log);
        log.extend_from_slice(&body);
    }
    log
}

/// The records and the bytes the last seal the reader takes covers.
fn read(log: &[u8]) -> (usize, u64) {
    let Ok(reader) = LogReader::new(log) else { return (0, 0) };
    let (mut at, mut sealed) = (HEADER_LEN, (0usize, 0u64));
    let mut last_t = 0u64;
    for (i, r) in reader.enumerate() {
        let Ok(r) = r else { break };
        assert_eq!(r.head.seq, i as u64, "a record out of sequence taken");
        assert!(r.head.t_ms >= last_t, "a record back in time taken");
        last_t = r.head.t_ms;
        let body_at = r.body.as_ptr() as usize - log.as_ptr() as usize;
        assert_eq!(body_at, at + RECORD_HEAD_LEN);
        at = body_at + r.body.len();
        let event = r.event().expect("a record taken whose event does not read");
        // A box run of v1 is read and written as v2, one count longer.
        let old = r.head.kind == Kind::BoxRun as u16;
        if !old && !matches!(event, Event::Unknown { .. }) {
            let mut again = Vec::new();
            event.encode_body(&mut again).expect("a known event read does not write");
            assert_eq!(again, r.body, "an event that writes back different bytes");
        }
        if matches!(event, Event::Seal(_)) {
            sealed = (at, i as u64 + 1);
        }
    }
    sealed
}

fuzz_target!(|data: &[u8]| {
    let log = shape(data);
    let sealed = read(&log);
    let mut whole = Checker::new();
    if let Ok(proven) = whole.feed(&log) {
        assert_eq!(proven, sealed, "the checker and the reader disagree");
    }
    let cut = usize::from(data.get(1).copied().unwrap_or(0)) * 16;
    let mut grown = Checker::new();
    if grown.feed(&log[..cut.min(log.len())]).is_ok() {
        if let (Ok(a), Ok(b)) = (grown.feed(&log), Checker::new().feed(&log)) {
            assert_eq!(a, b, "a log fed in two parts proves other than fed whole");
        }
    }
});
