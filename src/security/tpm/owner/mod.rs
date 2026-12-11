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

//! The TPM owner and lockout authorisations (NKA-2026-006, step 1 of
//! docs/security/rollback-floor-authorisation.md). While both are the empty
//! password, any program that can reach the TPM can delete the floor pair
//! or clear the TPM. STATE reports where they stand, and SEAL sets both to
//! values nobody keeps.

mod hierarchy;
/// The definitions of the floor pair, which the TPM tests hold a real TPM
/// answer to.
pub(in crate::security::tpm) mod pair_names;
mod permanent;
mod read_public;
/// `seal_with` takes the probe, for the tests that make the probes differ.
pub(in crate::security::tpm) mod seal;
mod seal_plan;
mod state;
mod supported;

pub(in crate::security::tpm) use permanent::owner_auth_set;
pub use seal::{plan, seal, Plan, PlanRefusal, SealError, LOCKOUT_SEALED, OWNER_SEALED, POLICY_SET, PROBE_AGREED, SEALED};
pub use state::{state, OwnerState};
