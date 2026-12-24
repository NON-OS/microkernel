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

//! The firmware the first stage hands the kernel, as two modules of the
//! handoff: the manifest of the installer and the one file it is for. The
//! stage (nonos-apple-stage1) takes this file as it is. No other kind of
//! module (src/boot/handoff/types) has these numbers.

pub const MODULE_KIND_FIRMWARE_MANIFEST: u32 = 13;
pub const MODULE_KIND_PAD_FIRMWARE: u32 = 14;

/// The longest manifest, as its parser takes it (firmware_manifest_types.rs).
pub const MAX_MANIFEST: u64 = 4096;
/// The longest file: it is hashed in one step of the loop of init.
pub const MAX_FILE: u64 = 1 << 20;
