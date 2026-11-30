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
//! A pack index (`.idx`) as read from disk, asked for an id it names and one
//! it may not.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::{pack_lookup, ObjectId};

fuzz_target!(|data: &[u8]| {
    let mut id = [0u8; 20];
    let n = data.len().min(20);
    id[..n].copy_from_slice(&data[..n]);
    let _ = pack_lookup(data, &ObjectId::from_bytes(id));
    if data.len() >= 1052 {
        let mut named = [0u8; 20];
        named.copy_from_slice(&data[1032..1052]);
        let _ = pack_lookup(data, &ObjectId::from_bytes(named));
    }
});
