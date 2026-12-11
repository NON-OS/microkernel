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
//! A receipt the city holds for a program (abi/receipt_chain.md): its id,
//! the last link of the chain `L7`, the BLAKE3 of the ELF of the program, and the
//! admission kind from the PCR 14 event body, exactly as it is.

use alloc::vec::Vec;

use super::byte_enum::byte_enum;
use crate::bytes::Cursor;
use crate::error::LogError;

byte_enum!(
    /// How the kernel admitted the program (receipt_chain.md §4, link 5).
    Admission {
        /// Signed by a vendor key.
        Vendor = 1,
        /// Admitted by its path alone.
        PathOnly = 2,
        /// Signed by a developer root.
        DeveloperRoot = 3,
        /// Built on this machine. Never shown as vendor software.
        LocalBuild = 4,
    }
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub id: [u8; 32],
    pub elf_digest: [u8; 32],
    pub admission: Admission,
}

impl Receipt {
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.id);
        out.extend_from_slice(&self.elf_digest);
        out.push(self.admission as u8);
    }

    pub fn decode(c: &mut Cursor<'_>) -> Result<Receipt, LogError> {
        Ok(Receipt {
            id: c.array()?,
            elf_digest: c.array()?,
            admission: Admission::from_u8(c.u8()?)?,
        })
    }
}
