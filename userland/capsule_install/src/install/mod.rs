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

//! Install NONOS onto a disk, from the image this machine is running.
//!
//! Seven screens in a fixed order: what this does, what this boot proved,
//! which disk, type its name, writing, reading back, done. The boot
//! partition's bytes come from the memory the bootloader left the image in,
//! so the disk boots exactly what booted here and was verified; the store's
//! come from this boot's vfs. The read-back is what says it all arrived.

mod app;
mod carry;
mod event;
mod format;
pub mod full;
mod handover;
mod job;
mod manifest;
mod proofs;
mod rescan;
mod said;
mod source;
mod state;
mod survey;
mod tpm_owner;
mod ui;

pub use app::Install;
