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

//! Whether a parent may start a copy, and with what. A copy is admitted only
//! as its parent re-running itself: its measurement must be the parent
//! admitted measurement, so no parent starts the copy of another program, such as
//! an extra instance of a system service it read from the store. The copy
//! answers a service endpoint only when the parent itself holds
//! RegisterService; otherwise it runs with none. Pure, so kernel_proofs
//! holds it.

use super::table::copy_caps;

/// Why a copy is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// Its measurement is the this boot of no admitted program.
    Unknown,
    /// It is an admitted program, but not the parent.
    NotSelf,
    /// The parent lacks a cap the program requires.
    MissingCap,
}

/// What a copy is started with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CopyGrant {
    pub(crate) caps: u64,
    /// Whether it registers the service endpoint of its program.
    pub(crate) endpoint: bool,
}

/// The facts of the parent, as the kernel holds them for the calling process.
pub(crate) struct Parent {
    pub(crate) measured: [u8; 32],
    pub(crate) holds: u64,
    pub(crate) registers_service: bool,
}

/// `copy` is the measurement of the ELF asked for; `admitted` the installed
/// and required caps the table holds for it, or None when it holds none.
pub(crate) fn admit_copy(
    parent: &Parent,
    copy: &[u8; 32],
    admitted: Option<(u64, u64)>,
) -> Result<CopyGrant, Refused> {
    let (installed, required) = admitted.ok_or(Refused::Unknown)?;
    if *copy != parent.measured {
        return Err(Refused::NotSelf);
    }
    let caps = copy_caps(installed, required, parent.holds).ok_or(Refused::MissingCap)?;
    Ok(CopyGrant { caps, endpoint: parent.registers_service })
}
