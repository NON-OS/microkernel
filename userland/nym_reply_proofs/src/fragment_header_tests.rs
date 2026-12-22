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

//! A fragment header reads back as the one written: the set id without
//! its marker bit, the total and the position, and the payload after it.

use crate::message::{parse, Fragment, UNLINKED_HEADER_LEN};

#[test]
fn a_header_reads_back_as_it_was_written() {
    for set_id in [0, 1, 0x1234, 0x7FFF_FFFF] {
        for (total, current) in [(1u8, 1u8), (5, 3), (255, 255)] {
            let bytes = Fragment { set_id, total, current }.into_bytes(b"payload");
            let Some((h, payload)) = parse(&bytes) else { panic!("{set_id} {total} {current}") };
            assert_eq!((h.set_id, h.total, h.current), (set_id, total, current));
            assert_eq!(payload, b"payload");
            assert_eq!(bytes.len(), UNLINKED_HEADER_LEN + payload.len());
        }
    }
}
