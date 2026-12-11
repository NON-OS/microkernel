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

//! The memory proof types: audit records and stats, capsules and their
//! permissions, proofs and regions, and the tag and audit enums.

mod audit;
mod capsule;
mod region;
mod tags;

pub use audit::{AuditEntry, ProofStats};
pub use capsule::{CapsuleInfo, CapsulePermissions, CryptographicCapsule};
pub use region::{MemoryProof, MemoryRegion};
pub use tags::{AuditOperation, AuditResult, CapTag};
