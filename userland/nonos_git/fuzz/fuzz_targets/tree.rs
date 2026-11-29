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
//! A tree object. A tree may carry a zero-padded mode (`040000`), which
//! upstream git also reads (fsck only warns, zeroPaddedFilemode), so one that
//! parses need not encode back to the same bytes. What must hold: encoding
//! keeps every name, mode and id, and encoding again changes nothing.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::{encode_tree, parse_tree};

fuzz_target!(|data: &[u8]| {
    if let Ok(mut entries) = parse_tree(data) {
        let once = encode_tree(&mut entries.clone());
        let again = parse_tree(&once).expect("a tree this wrote does not read back");
        assert_eq!(again, entries, "encoding changed a name, mode or id");
        assert_eq!(encode_tree(&mut entries), once, "encoding is not stable");
    }
});
