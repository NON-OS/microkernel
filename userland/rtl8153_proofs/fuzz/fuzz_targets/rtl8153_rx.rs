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

//! Any bytes as a bulk IN transfer the RTL8153 sends, walked as the driver
//! walks it through its own source mounted by rtl8153_proofs: every frame
//! lies inside the transfer past its descriptor and is an Ethernet frame
//! without its FCS, and each step moves on to an 8-byte boundary, so the
//! walk always ends.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rtl8153_proofs::rtl::rx::{next, Next, DESC, FCS, SHORTEST};

fuzz_target!(|got: &[u8]| {
    let mut at = 0;
    loop {
        match next(got, at) {
            Next::Frame { start, len, next: after } => {
                assert!(
                    start == at + DESC && start + len + FCS <= got.len(),
                    "a frame lies inside"
                );
                assert!(len + FCS >= SHORTEST);
                assert!(after > at && after % 8 == 0, "the walk moves on to an 8-byte boundary");
                at = after;
            }
            Next::End | Next::Broken => break,
        }
    }
});
