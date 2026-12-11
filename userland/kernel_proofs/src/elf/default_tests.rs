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

//! The default of every ELF record the loader fills in place: symbol,
//! RELA entry, program header, section header and dynamic entry each start
//! with every field 0. The patterns name every field, so a field added
//! later fails to build here until its default is stated.

use super::types::{DynamicEntry, ProgramHeader, RelaEntry, SectionHeader, Symbol};

#[test]
fn a_default_symbol_is_all_zero() {
    let Symbol { st_name, st_info, st_other, st_shndx, st_value, st_size } = Symbol::default();
    assert_eq!((st_name, st_info, st_other, st_shndx), (0, 0, 0, 0));
    assert_eq!((st_value, st_size), (0, 0));
}

#[test]
fn a_default_rela_entry_is_all_zero() {
    let RelaEntry { r_offset, r_info, r_addend } = RelaEntry::default();
    assert_eq!((r_offset, r_info, r_addend), (0, 0, 0));
}

#[test]
fn a_default_program_header_is_all_zero() {
    let ProgramHeader { p_type, p_flags, p_offset, p_vaddr, p_paddr, p_filesz, p_memsz, p_align } =
        ProgramHeader::default();
    assert_eq!((p_type, p_flags), (0, 0));
    assert_eq!([p_offset, p_vaddr, p_paddr, p_filesz, p_memsz, p_align], [0; 6]);
}

#[test]
fn a_default_section_header_is_all_zero() {
    let SectionHeader {
        sh_name,
        sh_type,
        sh_flags,
        sh_addr,
        sh_offset,
        sh_size,
        sh_link,
        sh_info,
        sh_addralign,
        sh_entsize,
    } = SectionHeader::default();
    assert_eq!([sh_name, sh_type, sh_link, sh_info], [0; 4]);
    assert_eq!([sh_flags, sh_addr, sh_offset, sh_size, sh_addralign, sh_entsize], [0; 6]);
}

#[test]
fn a_default_dynamic_entry_is_all_zero() {
    let DynamicEntry { d_tag, value } = DynamicEntry::default();
    assert_eq!((d_tag, value), (0, 0));
}
