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

//! What a juror of a TPM challenge is shown, what it does next and how it
//! votes (juror.rs).

use crate::chain::EkRefusal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotGenuine {
    /// The EK shown is not the key the machine id was derived from.
    NotTheKey,
    /// The EK public area or its certificate chain is refused.
    Certificate(EkRefusal),
    /// The machine answered, and not with the credential.
    WrongAnswer,
    /// No answer by the time the vote must be committed.
    Silent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vote {
    Genuine,
    NotGenuine(NotGenuine),
}

/// What the machine shows, and what the chain says of it.
pub struct Evidence<'a> {
    pub ek_area: &'a [u8],
    pub ek_cert: &'a [u8],
    pub cas: &'a [&'a [u8]],
    /// machineIdOf(BLAKE3(ek_area)) on the bond is the machine challenged.
    pub registered: bool,
    /// The name of the attestation key the bond holds (ak.rs, ak_name).
    pub ak_name: &'a [u8; 34],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Send the credential to the machine now.
    Send,
    /// Nothing to do before this time.
    Wait(u64),
    Vote(Vote),
}
