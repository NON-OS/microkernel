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

//! The file manager modules, each mounted public by `#[path]` from the
//! capsule, where its mod.rs keeps them private: the tests build a state
//! and paint it, and never run the window's own refresh, whose store calls
//! have no server on the host. `tests/screens/census.rs` holds this list to
//! the one in mod.rs.

include!("part_a.rs");
include!("part_b.rs");
include!("part_c.rs");
include!("part_d.rs");

pub use app::FileManager;
