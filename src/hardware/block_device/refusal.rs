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

//! Which refusals are of the caller and not of the disk, pure, so
//! `kernel_proofs` holds it.

use super::BlockDeviceError;

/// A refusal of the caller: it lacks the rights to ask, or has no pid. It
/// says nothing of the disk, so it starts no wait for the boot disk
/// (select.rs, settle.rs) and spends no line (gave_up.rs).
pub(super) fn of_caller(e: BlockDeviceError) -> bool {
    matches!(e, BlockDeviceError::AccessDenied | BlockDeviceError::NoCallerPid)
}

/// Whether a disk asked is said on the log, given the refusal it answered
/// with, if any: a refusal of the caller says nothing of the disk, so it is
/// no line about the disk (boot_row.rs), and the walk ends as the caller
/// refused (boot_walk_rule.rs).
pub(super) fn of_the_disk(refused: Option<BlockDeviceError>) -> bool {
    !refused.is_some_and(of_caller)
}
