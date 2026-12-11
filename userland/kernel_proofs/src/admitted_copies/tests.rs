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

use super::table::{copy_caps, Recorded, Table, CAPACITY};

/// The measurement the gate takes: BLAKE3 of the whole ELF.
fn measure(elf: &[u8]) -> [u8; 32] {
    *blake3::hash(elf).as_bytes()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Grant {
    installed: u64,
    required: u64,
}

fn elf() -> Vec<u8> {
    (0..4096u32).map(|i| (i * 31 % 251) as u8).collect()
}

#[test]
fn an_exact_copy_is_found_with_the_originals_grant() {
    let mut t = Table::new();
    let g = Grant { installed: 0x1059, required: 0x59 };
    assert_eq!(t.record(measure(&elf()), g), Recorded::Kept);
    let copy = elf();
    assert_eq!(t.find(&measure(&copy)), Some(&g));
    assert_eq!(t.record(measure(&copy), Grant { installed: 0xFFFF, required: 0 }), Recorded::Already);
    assert_eq!(t.find(&measure(&copy)), Some(&g), "the first admission's grant stands");
}

#[test]
fn one_changed_byte_another_length_or_an_unknown_program_finds_nothing() {
    let mut t = Table::new();
    t.record(measure(&elf()), Grant { installed: 0x59, required: 0x59 });
    for at in [0, 1, 2048, 4095] {
        let mut bad = elf();
        bad[at] ^= 1;
        assert_eq!(t.find(&measure(&bad)), None, "byte {at}");
    }
    let mut longer = elf();
    longer.push(0);
    assert_eq!(t.find(&measure(&longer)), None);
    assert_eq!(t.find(&measure(&elf()[..4095])), None);
    assert_eq!(t.find(&measure(b"another program")), None);
}

#[test]
fn a_copy_gets_the_originals_caps_inside_its_parents_and_never_wider() {
    let (installed, required) = (0x1000_0000_0159u64, 0x59u64);
    assert_eq!(copy_caps(installed, required, u64::MAX), Some(installed), "a parent holding all");
    assert_eq!(copy_caps(installed, required, 0x59 | 0x100), Some(0x159), "a narrower parent");
    assert_eq!(copy_caps(installed, required, 0x19), None, "a parent without a required cap");
    for held in [0u64, 0x59, 0xFFFF, u64::MAX] {
        if let Some(c) = copy_caps(installed, required, held) {
            assert_eq!(c & !installed, 0, "never more than the original");
            assert_eq!(c & !held, 0, "never more than the parent");
        }
    }
}

#[test]
fn a_full_table_records_nothing_more_and_its_copies_are_refused() {
    let mut t = Table::new();
    for i in 0..CAPACITY as u32 {
        assert_eq!(t.record(measure(&i.to_le_bytes()), i), Recorded::Kept);
    }
    assert_eq!(t.record(measure(&elf()), 9999), Recorded::Full);
    assert_eq!(t.find(&measure(&elf())), None, "not held, so a copy of it is refused");
    assert_eq!(t.len(), CAPACITY);
    assert_eq!(t.find(&measure(&7u32.to_le_bytes())), Some(&7), "what it holds still answers");
}
