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

//! Request body for a device proof bound to a verifier challenge.

/// Wire operation for a device proof bound to a challenge.
pub const MACHINE: u16 = 8;
/// Fixed width of the challenge in bytes.
pub const MACHINE_BODY: usize = 32;

/// Borrowed verifier challenge for one proof request.
pub struct MachineRequest<'a> {
    /// Challenge selected by the verifier.
    pub nonce: &'a [u8; MACHINE_BODY],
}

impl<'a> MachineRequest<'a> {
    /// Return the exact request body.
    pub fn encode(&self) -> [u8; MACHINE_BODY] {
        *self.nonce
    }

    /// Exactly MACHINE_BODY bytes, or nothing.
    pub fn decode(b: &'a [u8]) -> Option<MachineRequest<'a>> {
        Some(MachineRequest { nonce: b.try_into().ok()? })
    }
}
