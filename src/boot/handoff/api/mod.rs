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

//! The boot handoff API: validated init, queries, the boot profile, the
//! seed wipe, error types and the content checks run on the loader
//! handoff.

mod chipset;
mod cleanup;
mod error;
mod init;
mod profile;
mod query;
mod rollback;
mod security;
mod setup;
mod setup_rule;

pub use chipset::{chipset_bridge, root_bus};
pub use cleanup::wipe_boot_seed;
pub use error::{FbGeometryReason, HandoffError};
pub use init::{init_handoff, plausible};
pub use profile::{boot_profile, BootProfile};
pub use query::{get_handoff, install_requested, is_initialized, total_memory};
pub use rollback::rollback_facts;
pub(crate) use setup::read_setup;
pub use setup::{hardened_boot, network_allowed, setup};
