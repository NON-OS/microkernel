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

//! Any bytes as a backup file: the header reader never panics, a header it
//! takes is inside the bounds and reads back to the same bytes, and the
//! file it came from is exactly one header, its words and a tag.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_backup::format::{Header, HEADER_LEN, LANES, M_KIB, PASSES, TAG_LEN};

fuzz_target!(|data: &[u8]| {
    if let Ok(h) = Header::parse(data) {
        assert_eq!(h.bytes()[..], data[..HEADER_LEN]);
        assert!(M_KIB.contains(&h.params.m_kib) && PASSES.contains(&h.params.t));
        assert!(LANES.contains(&h.params.p));
        assert_eq!(data.len(), HEADER_LEN + usize::from(h.len) + TAG_LEN);
    }
});
