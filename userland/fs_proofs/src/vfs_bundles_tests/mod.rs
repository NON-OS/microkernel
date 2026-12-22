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

//! /toolchains through the vfs store, as the capsule serves it
//! (capsule_vfs/src/bundles), over the shim calls that answer as the
//! kernel does.

pub(crate) mod fixture;
mod page_tests;
mod part_refusal_tests;
mod parts_tests;
mod refuse_tests;
mod review_tests;
mod serve_tests;
mod shelf_tests;
