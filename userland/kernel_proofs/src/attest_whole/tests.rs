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

//! Against a kernel that writes min(room, entries), with a table that grows
//! between reads: a read taken is always the whole table as it stood at
//! that read, never a prefix; and a snapshot of more than MAX_PROCS gives no
//! verdict.

use std::cell::Cell;

use super::whole::{read_whole, SLACK, TRIES};

const READ: &str = include_str!("../../../capsule_attest/src/state/live/read.rs");
const IDENTITY: &str = include_str!("../../../capsule_attest/src/state/live/identity.rs");

/// The table holds `start` entries and grows by `grow` before each read.
fn run(start: usize, grow: usize) -> (Option<Vec<usize>>, usize) {
    let size = Cell::new(start);
    let read = |room: usize| {
        size.set(size.get() + grow);
        Some((0..room.min(size.get())).collect::<Vec<_>>())
    };
    let got = read_whole(|| Some(size.get()), read);
    (got, size.get())
}

#[test]
fn a_taken_read_is_the_whole_table_for_every_start_and_growth() {
    for start in 0..300 {
        for grow in 0..100 {
            let (got, size) = run(start, grow);
            if let Some(entries) = got {
                assert_eq!(entries.len(), size, "start {start} grow {grow}");
            }
            if grow < SLACK {
                assert!(run(start, grow).0.is_some(), "start {start} grow {grow}");
            }
        }
    }
}

#[test]
fn the_audit_table_of_a_thousand_threads_is_read_whole() {
    let (got, size) = run(1_000, 0);
    assert_eq!(got.map(|e| e.len()), Some(size));
}

#[test]
fn a_table_outgrowing_every_read_is_given_up() {
    let fast = (SLACK + 1) << TRIES;
    assert_eq!(run(0, fast * 4).0, None);
    assert_eq!(read_whole::<usize>(|| None, |_| Some(Vec::new())), None);
}

#[test]
fn a_snapshot_over_max_procs_gives_no_verdict_and_identity_searches_all() {
    let refuse = READ.find("if entries.len() > MAX_PROCS {\n        return None;").expect("the refusal");
    let fill = READ.find("for e in &entries {").expect("the fill");
    assert!(refuse < fill);
    assert!(IDENTITY.contains("table()?.into_iter().find(|e| e.pid == pid)?"));
    assert!(!IDENTITY.contains("MAX_PROCS as u32"));
}
