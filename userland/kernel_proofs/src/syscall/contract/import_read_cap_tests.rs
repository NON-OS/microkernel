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
//! A direct read of a plan import has the drive write into the caller
//! surface and reaches the disk plan as an import does: the table asks it
//! the rights MkDataImport asks, FileSystem and StoreWrite together.

use super::cap_table::is_allowed;
use crate::capabilities::{Capability, CapabilityToken};
use crate::syscall::numbers::SyscallNumber;

fn holding(caps: &[Capability]) -> CapabilityToken {
    CapabilityToken::with_caps(caps)
}

#[test]
fn a_direct_read_needs_file_system_and_store_write() {
    let read = SyscallNumber::MkDataImportRead;
    let both = [Capability::FileSystem, Capability::StoreWrite];
    assert!(is_allowed(&holding(&both), read, true));
    assert!(!is_allowed(&holding(&[Capability::FileSystem]), read, true));
    assert!(!is_allowed(&holding(&[Capability::StoreWrite]), read, true));
    assert!(!is_allowed(&holding(&[]), read, true));
}

#[test]
fn a_direct_read_asks_what_an_import_asks() {
    let every = [Capability::FileSystem, Capability::StoreWrite, Capability::IO];
    for mask in 0..1u32 << every.len() {
        let held: Vec<Capability> =
            every.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, c)| *c).collect();
        let t = holding(&held);
        let import = is_allowed(&t, SyscallNumber::MkDataImport, true);
        let read = is_allowed(&t, SyscallNumber::MkDataImportRead, true);
        assert_eq!(read, import, "{held:?}");
    }
}

#[test]
fn the_handler_names_the_rights_the_table_asks() {
    let handler = include_str!("../../../../../src/syscall/microkernel/data/import_read.rs");
    let head = handler.lines().find(|l| l.starts_with("//! `MkDataImportRead(")).unwrap();
    assert!(head.contains("(FileSystem and StoreWrite)"), "{head}");
}
