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

//! Table::check over any bytes, under a header that names them: the first 8
//! bytes are the length of the data, the rest the table. A table it takes keeps
//! every rule, and each entry is found again by its own path, a directory
//! children are directly in it, and a file lies inside the data.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_pkg_drive::table_check::path_ok;
use nonos_pkg_drive::{digest, Header, Kind, Role, Table};

fuzz_target!(|data: &[u8]| {
    let Some((len, table)) = data.split_first_chunk::<8>() else { return };
    let data_bytes = u64::from_le_bytes(*len);
    let h = Header {
        role: Role::Packages,
        table_off: 4096,
        table_bytes: table.len() as u64,
        groups_off: 0,
        groups: 0,
        digests_off: 0,
        data_off: 0,
        data_bytes,
        image_bytes: 0,
        table_digest: digest::table(table),
        groups_digest: [0; 32],
        label: [0; 32],
        serial: 0,
    };
    let Ok(t) = Table::check(&h, table.to_vec()) else { return };
    let mut last: Option<Vec<u8>> = None;
    for i in 0..t.len() {
        let e = t.entry(i).expect("an entry of a checked table");
        assert!(path_ok(e.path));
        assert!(last.as_deref().is_none_or(|l| l < e.path));
        last = Some(e.path.to_vec());
        assert_eq!(t.find(e.path), Some(e));
        if e.kind == Kind::File {
            assert!(e.offset.checked_add(e.size).is_some_and(|end| end <= data_bytes));
        }
        if e.kind == Kind::Dir {
            for c in t.children(e.path) {
                assert_eq!(&c.path[..e.path.len() + 1], [e.path, b"/"].concat());
                assert!(!c.path[e.path.len() + 1..].contains(&b'/'));
            }
        }
    }
    assert!(t.entry(t.len()).is_err());
});
