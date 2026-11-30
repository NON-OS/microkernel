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

//! The release's approvals of the rollback floor's writes,
//! `EFI/nonos/floor.approval` on the boot medium (security/tpm_nv/
//! approvals.rs), handed to the kernel as a module of kind
//! `MODULE_KIND_FLOOR_APPROVAL` so an installer copies them to the disk it
//! writes (NKA-2026-006). Without them an installed loader can neither start
//! nor raise the floor. Matches the kernel's `floor_approval.rs`.

pub const MODULE_KIND_FLOOR_APPROVAL: u32 = 10;
