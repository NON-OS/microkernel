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

//! The host tests of the store, apart from its mounts so the mount list
//! stays within the bound on file length.

#[path = "budget_start_tests.rs"]
mod budget_start_tests;
#[path = "children_pkg_tests.rs"]
mod children_pkg_tests;
#[path = "children_tests.rs"]
pub(crate) mod children_tests;
#[path = "grow_tests.rs"]
mod grow_tests;
#[path = "staged_tests.rs"]
mod staged_tests;
