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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! The rows of the proof panel: every running program has one, carrying its
//! capabilities and the measurement it was started with.

use nonos_city::world::{digest_prefix, proof_rows};
use nonos_city::City;
use nonos_eventlog::{CapsuleExit, CapsuleStart, Event};

fn start(pid: u32, caps: u64, measurement: [u8; 32], capsule: &str) -> Event<'_> {
    Event::CapsuleStart(CapsuleStart { pid, caps, measurement, capsule })
}

#[test]
fn every_running_program_has_a_row_and_an_ended_one_has_none() {
    let mut c = City::new();
    c.apply_event(1, &start(9, 0x8000_1819, [7; 32], "wm"));
    c.apply_event(2, &start(4, 0x2, [0; 32], "init"));
    c.apply_event(3, &start(12, 0x1, [1; 32], "gone"));
    c.apply_event(4, &Event::CapsuleExit(CapsuleExit { pid: 12, code: 0 }));
    let rows = proof_rows(&c);
    assert_eq!(rows.iter().map(|r| r.pid).collect::<Vec<_>>(), [4, 9], "in pid order");
    assert_eq!((rows[1].name.as_str(), rows[1].caps), ("wm", 0x8000_1819));
    assert_eq!(rows[1].digest, Some([7; 32]));
    assert_eq!(rows[0].digest, None, "nothing measured is not a digest of zeros");
}

#[test]
fn a_restarted_program_shows_its_new_measurement() {
    let mut c = City::new();
    c.apply_event(1, &start(5, 1, [2; 32], "app"));
    c.apply_event(2, &start(5, 1, [3; 32], "app"));
    let rows = proof_rows(&c);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].digest, Some([3; 32]));
}

#[test]
fn a_digest_prefix_is_its_leading_bytes_in_hex() {
    let mut d = [0u8; 32];
    d[..3].copy_from_slice(&[0xab, 0x01, 0xf0]);
    assert_eq!(digest_prefix(&d, 3), "ab01f0");
    assert_eq!(digest_prefix(&d, 0), "");
}
