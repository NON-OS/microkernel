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

//! The record `MkInstallSource` serves for the boot disk state
//! (disk_state.rs): four bytes, the version, the state, why
//! saving is off, and zero. Pure, so `kernel_proofs` holds it against the
//! desktop that reads it (capsule_desktop_shell state/disk_word.rs).

/// The kind; libc install_source.rs names it INSTALL_SOURCE_DISK_STATE.
pub(crate) const KIND_DISK_STATE: u32 = 0x102;
pub(crate) const DISK_STATE_LEN: usize = 4;
const VERSION: u8 = 1;

pub(crate) const WAITING: u8 = 0;
pub(crate) const KEPT: u8 = 1;
pub(crate) const OFF: u8 = 2;
pub(crate) const NO_BOOT: u8 = 3;

pub(crate) const WHY_NONE: u8 = 0;
pub(crate) const WHY_DIFFERS: u8 = 1;
pub(crate) const WHY_DRIVER_ENDED: u8 = 2;
pub(crate) const WHY_NO_PLACES: u8 = 3;
pub(crate) const WHY_DEPARTED: u8 = 4;

pub(crate) const fn disk_state_record(state: u8, why: u8) -> [u8; DISK_STATE_LEN] {
    [VERSION, state, why, 0]
}
