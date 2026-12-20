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

//! Any bytes as a key's GetInfo answer. The reader never panics; the item
//! length it finds lies inside the bytes; what it reads comes only from an
//! answer whose status is success; it keeps at most MAX_VERSIONS names, and
//! every one is a slice of the input.

#![no_main]

use fido_proofs::cbor::item_len;
use fido_proofs::getinfo::{versions, MAX_VERSIONS};
use libfuzzer_sys::fuzz_target;

fn inside(name: &[u8], data: &[u8]) -> bool {
    let (start, end) = (data.as_ptr() as usize, data.as_ptr() as usize + data.len());
    let at = name.as_ptr() as usize;
    name.is_empty() || (at >= start && at + name.len() <= end)
}

fuzz_target!(|data: &[u8]| {
    if let Some(n) = item_len(data, 0) {
        assert!(n <= data.len());
    }
    if let Some(v) = versions(data) {
        assert_eq!(data.first(), Some(&0));
        assert!(v.n <= MAX_VERSIONS);
        assert!(v.list[..v.n].iter().all(|name| inside(name, data)));
    }
});
