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

// The real rollback-floor rule by profile, unchanged (REVIEW R8).
#[path = "../../../../src/security/anti_rollback/floor_rule.rs"]
pub mod floor_rule;
// The rule for a floor that was not raised, unchanged (NKA-2026-006).
#[path = "../../../../src/security/anti_rollback/raise_rule.rs"]
pub mod raise_rule;
// How far a boot raises the TPM floor, unchanged.
#[path = "../../../../src/security/anti_rollback/raise_target.rs"]
pub mod raise_target;
// What a TPM without a floor means, unchanged.
#[path = "../../../../src/security/anti_rollback/tpm_floor.rs"]
pub mod tpm_floor;

pub use floor_rule::{disk_alone, floor_rule, Floor};
pub use raise_rule::{raise_rule, Raise};
pub use raise_target::raise_target;
pub use tpm_floor::TpmFloor;
