// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

mod action;
mod approval;
mod boot;
mod boot_disk;
mod boot_evidence;
mod dev;
mod firmware_package;
mod floor_approval;
mod handoff_params;
mod init;
mod install_source;
mod late;
mod loader_path;
mod mode;
mod pipeline;
mod proofs;
mod room;

pub use boot::boot_entry;
