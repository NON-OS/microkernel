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

//! SMM hardening steps: SMI source mitigations, Intel SMM runtime checks,
//! and SMEP/SMAP enabling.

mod mitigations;
mod runtime;
mod sandboxing;

pub use mitigations::{apply_mitigations, minimize_smi_surface};
pub use runtime::enable_runtime_protection;
pub use sandboxing::enable_smm_sandboxing;
