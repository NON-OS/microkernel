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

//! The rollback floor by profile. The floor itself is the TPM counter in
//! `security::tpm_nv`; the legacy NVRAM version state it replaced was never
//! defined on any TPM and is gone (REVIEW R20).

mod floor_rule;
mod raise_rule;
mod raise_target;
mod tpm_floor;

pub use floor_rule::{disk_alone, floor_rule, Floor};
pub use raise_rule::{raise_rule, Raise};
pub use raise_target::raise_target;
pub use tpm_floor::{NoFloor, TpmFloor};
