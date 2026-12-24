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

//! A payload sized by a capsule is taken from the heap fallibly: a length
//! the heap cannot hold is refused, never an allocation that fails into the
//! OOM path and powers the machine off (ledger H-06).

use super::message::IpcMessage;
use super::wipe::Payload;

#[test]
fn a_payload_the_heap_cannot_hold_is_refused_not_fatal() {
    assert!(Payload::try_zeroed(usize::MAX / 2).is_none(), "no heap holds half the address space");
    assert!(Payload::try_zeroed(isize::MAX as usize).is_none());
}

#[test]
fn a_payload_that_fits_is_all_zeros_and_its_length() {
    for len in [0, 1, 4095, 4096, 1 << 20] {
        let p = Payload::try_zeroed(len).expect("it fits");
        assert_eq!(p.len(), len);
        assert!(p.iter().all(|&b| b == 0));
    }
}

#[test]
fn a_message_still_carries_its_bytes_exactly() {
    let data: Vec<u8> = (0..=255u8).cycle().take(70_000).collect();
    let m = IpcMessage::with_timestamp("proc.7", "stdin.9", &data, 1).expect("a message");
    assert_eq!(m.data, data);
}

// With the heap spent, a message cannot be built: its names and its payload
// are each taken fallibly, so the build is refused, never an allocation that
// fails into the OOM path.
#[test]
fn at_low_memory_a_message_is_refused_not_fatal() {
    use super::watch::with_heap_left;
    let data = [7u8; 64];
    for left in [0, 1, 7, 8, 15, 16, 40] {
        let built = with_heap_left(left, || IpcMessage::new("proc.7", "stdin.9", &data).is_ok());
        assert!(!built, "built with {left} bytes left");
    }
    let built = with_heap_left(4096, || IpcMessage::new("proc.7", "stdin.9", &data).is_ok());
    assert!(built, "with room for its names and payload it builds");
}
