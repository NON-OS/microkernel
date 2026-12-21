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

//! A completion the device makes up is no sign it moved: an id it was
//! never handed, or one past every buffer, frees nothing, wipes nothing
//! and does not tell the stall watch the device is alive.

use super::harness::Dev;

#[test]
fn a_made_up_completion_neither_frees_nor_counts_as_progress() {
    let dev = Dev::tx();
    let mut tx = dev.tx_queue();
    tx.post(&[3; 60]).unwrap();
    // One id never posted, one past every buffer and every in-flight bit.
    for (n, id) in [5u32, 40].into_iter().enumerate() {
        dev.complete(n as u16, id, 0);
    }
    tx.reclaim();
    assert_eq!(tx.in_flight, 0b1, "buffer 0 is still the device's");
    assert!(!tx.completed, "a made-up completion is not the device moving");
}
