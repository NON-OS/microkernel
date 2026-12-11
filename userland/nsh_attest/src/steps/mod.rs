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

//! The checks of the client, one function per step of docs/nsh/nsh-v1-attest.md, each
//! refusing with its own name. `check` runs them in order.

/// The binding of the kernel, compiled from its source: the client
/// recomputes exactly what the kernel handed the TPM as `qualifyingData`.
#[path = "../../../../src/security/attest_doc/binding.rs"]
pub mod binding;
/// The registry fold domain and entry width, from the file of the kernel.
#[path = "../../../../src/security/attest_registry/format.rs"]
mod format;
/// The kernel release-set rule, so the client recomputes it from the entries.
#[path = "../../../../src/security/attest_registry/release_set.rs"]
pub mod release_set;

mod capsules;
mod challenge;
mod dma;
mod enrol;
mod firmware;
mod log;
mod quote;
mod registry;
mod release;

pub use capsules::{capsules, not_vendor};
pub use challenge::challenge;
pub use dma::dma;
pub use enrol::enrol;
pub use firmware::firmware;
pub use log::log;
pub use quote::quote;
pub use registry::{fold, registry, set_of, NETWORK, VENDOR};
pub use release::release;
