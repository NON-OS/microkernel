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

//! A painted line is cleared as it drops: the Wi-Fi row draws a passphrase
//! shown as typed into one, and it must not stay in memory after the frame.

use core::mem::{size_of, MaybeUninit};

use crate::text::valbuf::ValBuf;

const TYPED: &str = "correct horse battery";

/// The bytes left where a line holding `TYPED` was dropped.
fn left_after_drop() -> [u8; size_of::<ValBuf>()] {
    let mut slot = MaybeUninit::new(ValBuf::new());
    let line = slot.as_mut_ptr();
    // SAFETY: `slot` holds an initialised line until it is dropped in place
    // here, once; the storage stays valid after, and every byte of it was
    // written, so it is read back as plain bytes.
    unsafe {
        (*line).push_str(TYPED);
        assert_eq!((*line).as_str(), TYPED, "the line held the passphrase");
        core::ptr::drop_in_place(line);
        core::ptr::read(slot.as_ptr().cast::<[u8; size_of::<ValBuf>()]>())
    }
}

#[test]
fn a_dropped_line_keeps_none_of_what_it_held() {
    let left = left_after_drop();
    assert!(
        !left.windows(TYPED.len()).any(|w| w == TYPED.as_bytes()),
        "the passphrase is still in the dropped line"
    );
    assert!(left.iter().all(|&b| b == 0), "every byte is cleared");
}
