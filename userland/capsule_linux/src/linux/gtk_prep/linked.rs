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

//! The libraries a 64-bit ELF program names as needed (DT_NEEDED), read from
//! its dynamic section: a few entries, not a search of every byte. Pure. None
//! when the program has no dynamic section or one that does not read.

use alloc::vec::Vec;

const PT_LOAD: u32 = 1;
const PT_DYNAMIC: u32 = 2;
const DT_NEEDED: u64 = 1;
const DT_STRTAB: u64 = 5;

fn u16_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?)))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at.checked_add(8)?)?.try_into().ok()?))
}

/// Every program header: its type, file offset, address and size in the file.
fn headers(elf: &[u8]) -> Option<Vec<(u32, u64, u64, u64)>> {
    if elf.get(..5)? != b"\x7fELF\x02" || elf.get(5) != Some(&1) {
        return None;
    }
    let (at, size, count) = (u64_at(elf, 0x20)?, u16_at(elf, 0x36)?, u16_at(elf, 0x38)?);
    (0..count)
        .map(|i| {
            let h = usize::try_from(at.checked_add(i * size)?).ok()?;
            Some((u32_at(elf, h)?, u64_at(elf, h + 8)?, u64_at(elf, h + 16)?, u64_at(elf, h + 32)?))
        })
        .collect()
}

/// The names the program needs, in its dynamic section's order.
pub fn needed(elf: &[u8]) -> Option<Vec<&[u8]>> {
    let all = headers(elf)?;
    let &(_, dynamic, _, len) = all.iter().find(|h| h.0 == PT_DYNAMIC)?;
    let entry = |i: u64| -> Option<(u64, u64)> {
        let at = usize::try_from(dynamic.checked_add(i * 16)?).ok()?;
        Some((u64_at(elf, at)?, u64_at(elf, at + 8)?))
    };
    let entries: Vec<(u64, u64)> =
        (0..len / 16).map_while(entry).take_while(|e| e.0 != 0).collect();
    let strtab = entries.iter().find(|e| e.0 == DT_STRTAB)?.1;
    let load = all.iter().find(|h| h.0 == PT_LOAD && h.2 <= strtab && strtab - h.2 < h.3)?;
    let strings = usize::try_from(strtab - load.2 + load.1).ok()?;
    let name = |off: u64| -> Option<&[u8]> {
        let from = strings.checked_add(usize::try_from(off).ok()?)?;
        let rest = elf.get(from..)?;
        Some(&rest[..rest.iter().position(|&b| b == 0)?])
    };
    entries.iter().filter(|e| e.0 == DT_NEEDED).map(|e| name(e.1)).collect()
}
