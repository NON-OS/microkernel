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

//! Any bytes as a PROPERTIES reply. The reader never panics, and a tree it
//! reads the writer writes back to the very bytes it was read from: one
//! layout per tree, so a client and the capsule cannot read the same reply
//! two ways.

#![no_main]

use capsule_acpi_proofs::props::wire_read::decode;
use capsule_acpi_proofs::props::wire_write::encode;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some(tree) = decode(data) else { return };
    assert_eq!(encode(&tree).as_deref(), Some(data), "read, then written back");
});
