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

//! The errno each ask outcome answers with.

use super::super::errnos::{
    ERRNO_ACCES, ERRNO_AGAIN, ERRNO_BUSY, ERRNO_INPROGRESS, ERRNO_INVAL, ERRNO_IO, ERRNO_NODEV,
    ERRNO_NOENT, ERRNO_NOSPC, ERRNO_STALE,
};
use crate::security::workbench::ask::AskError;
use crate::security::workbench::registry::RegistryError;

pub(super) fn asked(r: Result<u64, AskError>) -> i64 {
    match r {
        Ok(ticket) => ticket as i64,
        Err(e) => errno(e),
    }
}

pub(super) fn errno(e: AskError) -> i64 {
    match e {
        AskError::Busy => ERRNO_BUSY,
        AskError::Wait => ERRNO_AGAIN,
        AskError::NoTrustedDisplay => ERRNO_NODEV,
        AskError::NoEntropy => ERRNO_IO,
        AskError::Refused => ERRNO_INVAL,
        AskError::Unknown => ERRNO_NOENT,
        AskError::Pending => ERRNO_INPROGRESS,
        AskError::Declined => ERRNO_ACCES,
        AskError::Failed(RegistryError::Unknown) => ERRNO_NOENT,
        AskError::Failed(RegistryError::Exhausted) => ERRNO_NOSPC,
        AskError::Failed(RegistryError::NoEntropy) => ERRNO_IO,
        AskError::Failed(RegistryError::Stale) => ERRNO_STALE,
        AskError::Failed(RegistryError::Refused(_)) => ERRNO_INVAL,
        AskError::Enrol(e) => super::roots::release_errno(e),
    }
}
