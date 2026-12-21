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

//! The HMAT check: an independent walk of the structures, held against the
//! attributes and matrices the decoder keeps.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser::other::hmat_entry::{structures, MAX_STRUCTURES};

fn u32_at(s: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(s[at..at + 4].try_into().unwrap())
}

/// The domains of one matrix side, `k` of them from `at`, if the structure
/// holds them.
fn domains(s: &[u8], at: usize, k: usize) -> Option<Vec<u32>> {
    let b = s.get(at..at + 4 * k)?;
    Some(b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect())
}

/// HMAT keeps, in table order and from at most `MAX_STRUCTURES`, each
/// attribute structure of 20 bytes or more and each locality matrix whose
/// domains and entries it holds, every field at its offset.
pub(super) fn hmat(t: &[u8]) {
    let (mut at, mut n) = (40, 0);
    let (mut attributes, mut matrices) = (Vec::new(), Vec::new());
    while n < MAX_STRUCTURES && at + 8 <= t.len() {
        let len = u32_at(t, at + 4) as usize;
        if len < 8 || at + len > t.len() {
            break;
        }
        let s = &t[at..at + len];
        match u16::from_le_bytes([s[0], s[1]]) {
            0 if len >= 20 => {
                let valid = s[8] & 1 != 0;
                attributes.push((u32_at(s, 16), valid.then(|| u32_at(s, 12))));
            }
            1 if len >= 32 => {
                let (m, k) = (u32_at(s, 12) as usize, u32_at(s, 16) as usize);
                let at_entries = 32 + 4 * (m + k);
                let entries = (m <= 256 && k <= 256 && s[9] <= 5)
                    .then(|| s.get(at_entries..at_entries + 2 * m * k))
                    .flatten();
                let sides = (domains(s, 32, m), domains(s, 32 + 4 * m, k));
                if let (Some(e), (Some(i), Some(d))) = (entries, sides) {
                    let e: Vec<u16> =
                        e.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    let unit = u64::from_le_bytes(s[24..32].try_into().unwrap());
                    matrices.push((s[8] & 0x0F, s[9], unit, i, d, e));
                }
            }
            _ => {}
        }
        (at, n) = (at + len, n + 1);
    }
    let h = structures(t);
    let got: Vec<_> = h.attributes.iter().map(|a| (a.memory, a.initiator)).collect();
    assert_eq!(got, attributes, "an HMAT attribute lost, added or read from elsewhere");
    let got: Vec<_> = h
        .matrices
        .into_iter()
        .map(|m| (m.hierarchy, m.data_type, m.base_unit, m.initiators, m.targets, m.entries))
        .collect();
    assert_eq!(got, matrices, "an HMAT matrix lost, added or read from elsewhere");
}
