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

//! The length field of an encoder is one the reader of its peer takes, and a body
//! one byte too long for the peer is refused before it is sent.

use super::stages::ALL;
use nsh_wire::{len_field, wire_len, WireError};

#[test]
fn len_field_agrees_with_wire_len() {
    for e in ALL {
        // The type byte, and on a padded stage the body length, come first.
        let head = if e.padded() { nsh_wire::pad::HEAD } else { 1 };
        let field = len_field(e.cap() - head, e).expect("largest body");
        assert!(wire_len(field, e).is_ok(), "{e:?}");
        assert_eq!(len_field(e.cap() - head + 1, e), Err(WireError::Oversize), "{e:?}");
    }
}
