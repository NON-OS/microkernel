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

//! The publish document, `NONOSPUB` version 1 (ADR 0003): link 7 of the
//! receipt of a build, made by the TPM of the publishing machine with a key
//! of its own for each app. It is read here and checked against the head
//! of the receipt and the developer key it names; nothing else of the
//! machine is in it.

/// The binding of the kernel, compiled from its source.
#[path = "../../../../src/security/attest_doc/publish_binding.rs"]
mod binding;
mod check;
mod consts;
mod name;
mod parse;

pub use binding::{qualifying, PUB_CONTEXT};
pub use check::check_publish;
pub use consts::{MAX_PUB, PUB_ATTRIBUTES, PUB_MAGIC, PUB_PCRS, PUB_VERSION, TPM_RH_OWNER};
pub use name::{public_area, qualified_name};
pub use parse::Publish;
