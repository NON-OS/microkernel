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
//! A whole pack as a server sends it. The trailer is made to match, as a
//! hostile server would make it, so the reader is driven past the checksum
//! into the header, the objects and their delta chains.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::{build_index_rows, pack_lookup, read_pack, write_pack_index, Sha1};

fuzz_target!(|body: &[u8]| {
    let mut pack = body.to_vec();
    pack.extend_from_slice(&Sha1::digest(body));
    let _ = read_pack(&pack);
    if let Ok(rows) = build_index_rows(&pack) {
        let sha = Sha1::digest(body);
        if let Some(idx) = write_pack_index(&rows, &sha) {
            for (id, offset, _) in &rows {
                assert_eq!(pack_lookup(&idx, id), Some(*offset), "an indexed object is found where it is");
            }
        }
    }
});
