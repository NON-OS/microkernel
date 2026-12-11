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

//! The namespace of the spawn gate glob, and the signing tool copy of it,
//! decide every name alike (NKA-2026-160). Both are included by path.

#[path = "../../../../src/security/nonos_id_cert/schema/glob_match.rs"]
mod kernel;
#[path = "../../../../nonos-sign/src/verify/glob.rs"]
mod tool;
#[cfg(test)]
mod tests;

pub(crate) fn kernel_match(glob: &str, name: &str) -> bool {
    kernel::glob_match(glob, name)
}

pub(crate) fn tool_match(glob: &str, name: &str) -> bool {
    tool::glob_match(glob, name)
}
