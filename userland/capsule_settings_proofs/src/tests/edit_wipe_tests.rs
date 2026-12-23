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
//! The passphrase as it is typed: a character taken back with backspace is
//! cleared from the buffer, not only left past its end.

use crate::text::edit_buffer::EditBuffer;

#[test]
fn backspace_clears_the_character_it_takes_back() {
    let mut text = EditBuffer::empty();
    for &b in b"secret!" {
        assert!(text.push(b));
    }
    assert!(text.pop());
    assert_eq!(text.as_slice(), b"secret");
    while text.pop() {}
    assert!(text.bytes.iter().all(|&b| b == 0), "every typed byte is cleared");
}
