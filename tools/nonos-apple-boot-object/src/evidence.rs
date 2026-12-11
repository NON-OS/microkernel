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

//! The boot evidence of the stage, appended after the kernel as the stage
//! reads it (nonos-apple-stage1/src/carry_evidence.rs): the v4 trailer that
//! proves the stage measurement enrolled, then the boot-root record signed
//! by the device policy key. Both come from outside: the trailer from
//! `nonos-stark-enroll apple-stage1`, the record from the signing of the
//! release. Neither is checked here; the kernel checks both.

use crate::carry::CarryError;
use crate::carry_evidence::{self, Evidence, MAX_BLOCK, RECORD, TRAILER};
use crate::compose::Refusal;

/// Append the trailer block, then the record block, each eight-aligned.
pub fn append(object: &mut Vec<u8>, trailer: &[u8], record: &[u8]) -> Result<(), Refusal> {
    for (magic, bytes) in [(TRAILER, trailer), (RECORD, record)] {
        if bytes.is_empty() || bytes.len() as u64 > MAX_BLOCK {
            return Err(Refusal::Carry(CarryError::BadLength));
        }
        object.resize(object.len().next_multiple_of(8), 0);
        object.extend_from_slice(&magic);
        object.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        object.extend_from_slice(bytes);
    }
    Ok(())
}

/// The blocks after `after`, the end of the kernel, as the stage finds
/// them; any byte past the last is refused.
pub fn read(object: &[u8], after: usize) -> Result<Evidence, Refusal> {
    let header = |at: u64| {
        let mut h = [0u8; 16];
        h.copy_from_slice(&object[at as usize..at as usize + 16]);
        h
    };
    let e =
        carry_evidence::find(after as u64, object.len() as u64, header).map_err(Refusal::Carry)?;
    if e.end != object.len() as u64 {
        return Err(Refusal::TrailingBytes);
    }
    Ok(e)
}
