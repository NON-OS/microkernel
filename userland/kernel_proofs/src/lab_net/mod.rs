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

/*
 * Raw network access is a lab build's alone: the kernel's rule is included
 * by path, held to the kernel's bits, and the places that must carry it are
 * read back from the tree.
 */

#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/lab_net.rs"]
pub mod rule;
mod tests;
