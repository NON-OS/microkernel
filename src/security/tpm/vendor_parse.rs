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

//! The answer of TPM2_GetCapability for the vendor properties, read without the
//! TPM: pure, held in kernel_proofs.

pub(super) const TPM_CAP_TPM_PROPERTIES: u32 = 0x0000_0006;
pub const TPM_PT_MANUFACTURER: u32 = 0x0000_0105;
pub const COUNT: usize = 8;

/// The values from a checked response: after the 10-byte header, moreData,
/// then TPMS_CAPABILITY_DATA, the capability, a count and (property, value)
/// pairs. Each property must be the one after the last, from
/// TPM_PT_MANUFACTURER; a count over COUNT is read only as far as COUNT.
pub(super) fn parse(r: &[u8]) -> Option<[u32; COUNT]> {
    let word = |at: usize| r.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    if word(11)? != TPM_CAP_TPM_PROPERTIES || (word(15)? as usize) < COUNT {
        return None;
    }
    let mut out = [0u32; COUNT];
    for (i, slot) in out.iter_mut().enumerate() {
        let at = 19 + i * 8;
        if word(at)? != TPM_PT_MANUFACTURER + i as u32 {
            return None;
        }
        *slot = word(at + 4)?;
    }
    Some(out)
}
