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
//! A writer resumed from bytes appends exactly what one that never stopped
//! would have; the record of a fork is first or nowhere.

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
fn a_resumed_writer_writes_what_an_unbroken_one_would() {
    let whole = log_of(SEAL_EVERY + 30);
    let cut = log_of(SEAL_EVERY - 5);
    let mut resumed = LogWriter::resume(cut.bytes().to_vec()).unwrap();
    let events = common::every_kind();
    for i in SEAL_EVERY - 5..SEAL_EVERY + 30 {
        resumed.append(i * 3, &events[i as usize % events.len()]).unwrap();
    }
    assert_eq!(resumed.bytes(), whole.bytes());
    assert_eq!(resumed.chain(), whole.chain());
    let mut torn = cut.bytes().to_vec();
    torn.pop();
    assert!(LogWriter::resume(torn).is_err());
}

#[test]
fn a_fork_is_first_or_nowhere() {
    let fork = Fork { parent: [1; 16], parent_seq: 9, parent_chain: [2; 32] };
    let header = LogHeader { log_id: [3; 16], start_ms: 1 };
    let mut w = LogWriter::fork_from(header, fork).unwrap();
    w.append(4, &common::every_kind()[0]).unwrap();
    let first = LogReader::new(w.bytes()).unwrap().next().unwrap().unwrap();
    assert_eq!(first.event().unwrap(), Event::Fork(fork));
    let mut late = log_of(1).bytes().to_vec();
    let mut body = Vec::new();
    Event::Fork(fork).encode_body(&mut body).unwrap();
    let head =
        RecordHead { seq: 1, t_ms: 9, kind: Kind::Fork as u16, source: 0, len: body.len() as u32 };
    head.encode(&mut late);
    late.extend_from_slice(&body);
    assert_eq!(read_all(&late), Err(LogError::Misplaced));
}

#[test]
fn records_after_an_offset_are_the_ones_appended_since() {
    let mut w = log_of(10);
    let from = w.bytes().len();
    let events = common::every_kind();
    w.append(100, &events[3]).unwrap();
    w.append(101, &events[4]).unwrap();
    let mut after = records_after(w.bytes(), from);
    let got: Vec<_> = after.by_ref().map(|r| r.unwrap().event().unwrap()).collect();
    assert_eq!(got, vec![events[3], events[4]]);
    assert_eq!(after.offset(), w.bytes().len());
    let cut = &w.bytes()[..w.bytes().len() - 1];
    assert_eq!(records_after(cut, from).nth(1).map(|r| r.err()), Some(Some(LogError::Truncated)));
}
