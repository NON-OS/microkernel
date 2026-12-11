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

//! Surface release: drop one reference, release every surface a pid
//! registered, or free a slot whose window was unmapped whole.

mod release_owned_by_pid;
mod release_surface;
mod release_unmapped;

pub use release_owned_by_pid::release_owned_by_pid;
pub use release_surface::release_surface;
pub use release_unmapped::release_unmapped;
