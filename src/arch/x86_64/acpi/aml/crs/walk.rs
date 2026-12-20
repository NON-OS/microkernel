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

//! The two ways a `_CRS` descriptor list is walked: by each descriptor's
//! declared length from the start, or, when the start cannot be found, by
//! trying every offset for a large descriptor that fits. Both stop at a
//! fixed number of steps so a malformed template cannot spin.

/// Small resource descriptor EndTag: byte0 = 0x79 (bit7 clear, name 0x0F).
const END_TAG: u8 = 0x79;

/// Large resource descriptor lead byte has bit7 set; low seven bits are type.
const LARGE_BIT: u8 = 0x80;

/// Cap on descriptors walked, defending against a malformed template.
const MAX_DESCRIPTORS: usize = 4096;

/// Walk a descriptor byte list, honouring each descriptor's declared length,
/// and invoke `cb(lead, data)` for every large descriptor, where `lead` is the
/// full lead byte (bit7 set) and `data` is the payload after the three-byte
/// header. `cb` returns true to stop the walk early. Small descriptors are
/// skipped by their embedded length; an EndTag or any truncation ends the walk.
pub(in crate::arch::x86_64::acpi::aml) fn walk_large_descriptors(
    bytes: &[u8],
    mut cb: impl FnMut(u8, &[u8]) -> bool,
) {
    let mut i = 0usize;
    let mut steps = 0usize;

    while i < bytes.len() {
        steps += 1;
        if steps > MAX_DESCRIPTORS {
            return;
        }

        let lead = bytes[i];
        if lead == END_TAG {
            return;
        }

        if lead & LARGE_BIT != 0 {
            // Large descriptor: lead, len_lo, len_hi, then `len` data bytes.
            let (Some(&len_lo), Some(&len_hi)) = (bytes.get(i + 1), bytes.get(i + 2)) else {
                return;
            };
            let data_len = usize::from(u16::from_le_bytes([len_lo, len_hi]));
            let data_start = i + 3;
            let data_end = match data_start.checked_add(data_len) {
                Some(e) if e <= bytes.len() => e,
                _ => return,
            };
            if cb(lead, &bytes[data_start..data_end]) {
                return;
            }
            i = data_end;
        } else {
            // Small descriptor: lead byte encodes a 3-bit length in bits 0..2.
            let small_len = (lead & 0x07) as usize;
            i = match i.checked_add(1 + small_len) {
                Some(next) if next > i => next,
                _ => return,
            };
        }
    }
}

/// Byte-pattern fallback: scan every offset for a large descriptor lead byte
/// and invoke `cb(lead, data)` when its declared length fits the region. `cb`
/// returns true to stop. A Buffer wrapper at an unexpected offset does not
/// defeat it: each large descriptor carries its own length and a type byte
/// the callback checks, so a lead that fits the region can be read.
pub(in crate::arch::x86_64::acpi::aml) fn scan_large_descriptors(
    region: &[u8],
    mut cb: impl FnMut(u8, &[u8]) -> bool,
) {
    let mut i = 0usize;
    let mut steps = 0usize;

    while i + 3 <= region.len() {
        steps += 1;
        if steps > MAX_DESCRIPTORS {
            return;
        }

        let lead = region[i];
        if lead & LARGE_BIT != 0 {
            let data_len = usize::from(u16::from_le_bytes([region[i + 1], region[i + 2]]));
            let data_start = i + 3;
            if let Some(data_end) = data_start.checked_add(data_len) {
                if data_end <= region.len() && cb(lead, &region[data_start..data_end]) {
                    return;
                }
            }
        }
        i += 1;
    }
}
