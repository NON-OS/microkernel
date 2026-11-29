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

//! The installer capsule: the signed artifacts baked into the kernel and
//! the on-demand spawn that admits them when a person opens Install.

mod embed;
mod identity;
mod instance;
mod spawn;
mod state;

pub use identity::{installer_measurement, record_cli};
pub use instance::{install_running, spawn_install_instance};
pub use spawn::CLI_CAPS;
