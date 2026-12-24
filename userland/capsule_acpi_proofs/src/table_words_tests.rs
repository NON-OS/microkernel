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

//! A firmware table the kernel would not load, in plain words
//! (host/table_words.rs): which table, and what its refusal costs.

#[path = "../../capsule_acpi/src/host/table_words.rs"]
mod table_words;

use table_words::{REFUSED, REFUSED_END};

#[test]
fn a_refused_table_is_named_and_what_it_costs_is_said() {
    let line = [REFUSED, b"SSDT", REFUSED_END].concat();
    assert_eq!(
        core::str::from_utf8(&line).unwrap(),
        "The firmware asked to load another of its tables (SSDT) and the kernel refused it, \
         so the devices that table describes are not used"
    );
    for word in ["errno", "MkAcpi", "Load"] {
        assert!(!core::str::from_utf8(&line).unwrap().contains(word), "{word}");
    }
}
