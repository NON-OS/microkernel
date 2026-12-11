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

//! Kani harness: for every content of a 16-byte buffer and every window in
//! it, the kernel secure_zero zeroes exactly the window.

use crate::crypto::memory::secure_zero;

#[kani::proof]
#[kani::unwind(17)]
fn secure_zero_clears_exactly_its_window() {
    let before: [u8; 16] = kani::any();
    let start: usize = kani::any();
    let len: usize = kani::any();
    kani::assume(start <= 16 && len <= 16 - start);
    let mut buf = before;
    secure_zero(&mut buf[start..start + len]);
    for i in 0..16 {
        if i >= start && i < start + len {
            assert_eq!(buf[i], 0);
        } else {
            assert_eq!(buf[i], before[i]);
        }
    }
}
