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

//! The NUMA tables: SLIT distances, SRAT affinities and HMAT matrices, each
//! read as far as its table holds and refused where it says what cannot be.

use super::build::{le16, le32, le64, table};
use crate::arch::x86_64::acpi::parser::other::hmat_entry::structures;
use crate::arch::x86_64::acpi::parser::other::slit_matrix::matrix;
use crate::arch::x86_64::acpi::parser::other::srat_entry::entries;
use crate::arch::x86_64::acpi::parser::other::srat_entry::SratEntry;
use crate::check;

fn slit(n: u64, m: &[u8]) -> alloc::vec::Vec<u8> {
    let mut body = le64(n).to_vec();
    body.extend_from_slice(m);
    table(b"SLIT", &body)
}

#[test]
fn slit_reads_a_square_matrix_with_ten_on_its_diagonal() {
    let t = slit(2, &[10, 21, 21, 10]);
    assert_eq!(matrix(&t), Some((2, [10, 21, 21, 10].to_vec())));
    check::slit(&t);
}

#[test]
fn slit_refuses_a_short_matrix_a_bad_diagonal_or_a_reserved_distance() {
    assert_eq!(matrix(&slit(2, &[10, 21, 21])), None);
    assert_eq!(matrix(&slit(2, &[11, 21, 21, 10])), None);
    assert_eq!(matrix(&slit(2, &[10, 9, 21, 10])), None);
    assert_eq!(matrix(&slit(0, &[])), None);
}

#[test]
fn slit_refuses_a_distance_of_ten_between_two_localities() {
    assert_eq!(matrix(&slit(2, &[10, 10, 10, 10])), None);
}

fn srat_memory(domain: u32, base: u64, len: u64, flags: u32) -> [u8; 40] {
    let mut e = [0u8; 40];
    (e[0], e[1]) = (1, 40);
    e[2..6].copy_from_slice(&le32(domain));
    e[8..16].copy_from_slice(&le64(base));
    e[16..24].copy_from_slice(&le64(len));
    e[28..32].copy_from_slice(&le32(flags));
    e
}

#[test]
fn srat_keeps_an_enabled_memory_affinity_and_skips_a_disabled_one() {
    let mut body = [0u8; 12].to_vec();
    body.extend_from_slice(&srat_memory(1, 0x1_0000_0000, 0x4000_0000, 1 | 2));
    body.extend_from_slice(&srat_memory(2, 0x2_0000_0000, 0x4000_0000, 0));
    let want = SratEntry::Memory {
        domain: 1,
        base: 0x1_0000_0000,
        len: 0x4000_0000,
        hot_pluggable: true,
        non_volatile: false,
    };
    assert_eq!(entries(&table(b"SRAT", &body)), [want]);
}

#[test]
fn hmat_reads_one_entry_for_each_initiator_and_target_pair() {
    let mut s = le16(1).to_vec();
    s.extend_from_slice(&[0, 0]);
    s.extend_from_slice(&le32(32 + 8 + 8 + 8));
    s.extend_from_slice(&[0, 1, 0, 0]);
    s.extend_from_slice(&le32(2));
    s.extend_from_slice(&le32(2));
    s.extend_from_slice(&[0; 4]);
    s.extend_from_slice(&le64(100));
    s.extend_from_slice(&[0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
    s.extend_from_slice(&[10, 0, 20, 0, 20, 0, 10, 0]);
    let mut body = [0u8; 4].to_vec();
    body.extend_from_slice(&s);
    let t = table(b"HMAT", &body);
    let h = structures(&t);
    assert_eq!(h.matrices.len(), 1);
    assert_eq!(h.matrices[0].entries, [10, 20, 20, 10]);
    check::bounded(&t);
}

#[test]
fn hmat_keeps_the_initiator_of_an_attribute_only_when_it_is_valid() {
    let attribute = |flags: u16, initiator: u32, memory: u32| {
        [le16(0).as_slice(), &[0, 0], &le32(40), &le16(flags), &[0, 0]]
            .concat()
            .into_iter()
            .chain(le32(initiator))
            .chain(le32(memory))
            .chain([0u8; 20])
            .collect::<alloc::vec::Vec<u8>>()
    };
    let body = [[0u8; 4].as_slice(), &attribute(1, 1, 3), &attribute(0, 2, 4)].concat();
    let t = table(b"HMAT", &body);
    check::bounded(&t);
    let got: alloc::vec::Vec<_> =
        structures(&t).attributes.iter().map(|a| (a.memory, a.initiator)).collect();
    assert_eq!(got, [(3, Some(1)), (4, None)]);
}
