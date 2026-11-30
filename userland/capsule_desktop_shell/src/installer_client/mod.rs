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

//! Small client for the installer service. The desktop uses it to learn which
//! capsule-store apps are installed, speaking the wire protocol directly over
//! IPC.

mod admissible;
mod available;
mod call;
mod constants;
mod decode;
mod frame;
mod list_installed;
mod load;
mod load_wire;
mod pkg;
mod pkg_decode;
mod pkg_wire;
mod port;
mod probe;

pub use available::available;
pub use list_installed::list_installed;
pub use load::issue_load;
pub use load_wire::Issued;
pub use pkg::pkg_commit;
#[cfg(feature = "desktop-dock")]
pub use pkg::pkg_query;
pub use pkg_decode::PkgSummary;
pub use probe::probe;
