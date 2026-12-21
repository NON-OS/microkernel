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

//! The checks the tests and the fuzz target share: any bytes, as they come
//! and sealed into a table that passes the header check, handed to each Arm
//! table parser, and what each returns held to what its table says.

mod dbg2;
mod gtdt;
mod madt;
mod pptt;
mod seal;

pub use dbg2::dbg2;
pub use gtdt::gtdt;
pub use madt::madt;
pub use pptt::pptt;
pub use seal::{all, header, seal};
